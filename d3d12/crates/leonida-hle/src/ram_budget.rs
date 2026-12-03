//! A budget for the RAM the process holds (`LEONIDA_RAM_MB`).
//!
//! The title's memory is RAM here, and much of what it holds was copied to
//! the card once and is not touched again. Windows only takes such pages out
//! of a process when RAM is short for the whole system; on a 16 GB PC that is
//! late, and the rest of the system (the browser, the launcher, Windows
//! itself) pays first. With a budget the process's working set has a hard
//! maximum: Windows takes out the pages used least as it grows past it. They
//! stay in RAM (the standby and modified lists) while nothing else needs it,
//! and a page touched again comes back with a soft fault. The process's
//! commit is as before.
//!
//! `LEONIDA_RAM_MB=<MB>`: that maximum (4096 at least).
//! `LEONIDA_RAM_MB=auto`: the maximum follows the RAM the system has
//! available, a second at a time, so that `LEONIDA_RAM_FREE_MB` stay
//! available (by default an eighth of the PC's RAM, 1024 to 6144 MB: 2048 on
//! a 16 GB PC). Unset: no budget.
//!
//! Ported from XCL's `ram_budget.rs` (https://github.com/xcl-dev/xcl,
//! GPL-3.0-or-later), with the reserve's default scaled to the PC's RAM.
//!
//! `LEONIDA_WORKING_SET_MB=<MB>`: a soft minimum of the working set. Windows
//! trims the other processes' working sets first when RAM is short, and ours
//! below it only when there is nothing else to take. Only a soft one: a hard
//! minimum of 10 GB on a 16 GB PC took free RAM down to 0.1 GB while loading
//! and the driver removed the card. With a maximum (`LEONIDA_RAM_MB`) it stays
//! 256 MB under it. After oliedevofc/WelcomeToVice `VICTORY_WORKING_SET_MB`
//! with `VICTORY_WORKING_SET_SOFT=1` (GPL-3.0-or-later), measured there on a
//! 16 GB PC; not measured here.

const MB: u64 = 1 << 20;
/// No budget under this: the title's own threads' pages alone are more.
const LEAST: u64 = 4096 * MB;
/// The most an automatic budget moves in one step (a second): pages taken
/// out are available only once they are written out, and the next step
/// would take them out again.
const STEP: u64 = 512 * MB;
/// The soft minimum the working set is given when nothing asks for one.
const PLAIN_MIN: u64 = 64 * MB;

/// The soft minimum of the working set (`LEONIDA_WORKING_SET_MB`), in bytes.
static SOFT_MIN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(PLAIN_MIN);

fn soft_min_of(value: Option<&str>) -> Option<u64> {
    value?
        .trim()
        .parse::<u64>()
        .ok()
        .filter(|&mb| mb > 0)
        .and_then(|mb| mb.checked_mul(MB))
}

/// The minimum to ask for beside the maximum `max` (None: none): `min`, kept
/// 256 MB under a maximum, and never under [`PLAIN_MIN`].
fn min_beside(min: u64, max: Option<u64>) -> u64 {
    max.map_or(min, |m| min.min(m.saturating_sub(256 * MB))).max(PLAIN_MIN)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Setting {
    Fixed(u64),
    /// Keep this many bytes available.
    Auto(u64),
}

/// The reserve an automatic budget keeps when `LEONIDA_RAM_FREE_MB` is not
/// given: an eighth of the PC's RAM, 1 to 6 GB.
fn default_reserve(total: u64) -> u64 {
    (total / 8).clamp(1024 * MB, 6144 * MB)
}

fn setting_of(ram: Option<&str>, free: Option<&str>, total: u64) -> Option<Setting> {
    let ram = ram?.trim();
    if ram.eq_ignore_ascii_case("auto") {
        // (a number of MB too large for bytes: the default)
        let free = free
            .and_then(|v| v.trim().parse::<u64>().ok())
            .and_then(|mb| mb.checked_mul(MB))
            .unwrap_or_else(|| default_reserve(total));
        return Some(Setting::Auto(free));
    }
    ram.parse::<u64>()
        .ok()
        .filter(|&mb| mb > 0)
        .and_then(|mb| mb.checked_mul(MB))
        .map(|bytes| Setting::Fixed(bytes.max(LEAST)))
}

/// The next maximum of an automatic budget: the working set `ws` may grow by
/// what is available beyond `keep`, and has to shrink by what is missing;
/// `before` (None: no maximum yet) moves by `STEP` at most. None: no maximum
/// is needed (more than `STEP` to spare), also when one was set before (RAM
/// came back).
fn next_max(before: Option<u64>, ws: u64, available: u64, keep: u64) -> Option<u64> {
    if available.saturating_sub(keep) > STEP {
        return None;
    }
    let want = ws.saturating_add(available).saturating_sub(keep).max(LEAST);
    match before {
        None => Some(want.max(ws.saturating_sub(STEP))),
        Some(b) => Some(
            want.clamp(b.saturating_sub(STEP), b.saturating_add(STEP))
                .max(LEAST),
        ),
    }
}

#[cfg(windows)]
mod os {
    use windows_sys::Win32::System::Memory::SetProcessWorkingSetSizeEx;
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    const QUOTA_LIMITS_HARDWS_MIN_DISABLE: u32 = 0x2;
    const QUOTA_LIMITS_HARDWS_MAX_ENABLE: u32 = 0x4;
    const QUOTA_LIMITS_HARDWS_MAX_DISABLE: u32 = 0x8;

    pub(super) fn working_set() -> u64 {
        // SAFETY: plain data the call fills in, with its size.
        let mut c: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
        c.cb = std::mem::size_of_val(&c) as u32;
        // SAFETY: the pseudo handle of this process and a sized structure.
        unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
        c.WorkingSetSize as u64
    }

    /// The RAM the system has available now and in all, in bytes.
    pub(super) fn memory() -> (u64, u64) {
        // SAFETY: plain data the call fills in.
        let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        m.dwLength = std::mem::size_of_val(&m) as u32;
        // SAFETY: a sized structure.
        unsafe { GlobalMemoryStatusEx(&mut m) };
        (m.ullAvailPhys, m.ullTotalPhys)
    }

    /// The hard maximum of the working set is `max` (None: none). False if
    /// Windows refuses.
    pub(super) fn set_max(max: Option<u64>) -> bool {
        let min = super::min_beside(super::SOFT_MIN.load(std::sync::atomic::Ordering::Relaxed), max);
        let min = usize::try_from(min).unwrap_or(usize::MAX >> 2);
        let (bytes, flags) = match max {
            Some(m) => (
                usize::try_from(m).unwrap_or(usize::MAX >> 1),
                QUOTA_LIMITS_HARDWS_MIN_DISABLE | QUOTA_LIMITS_HARDWS_MAX_ENABLE,
            ),
            None => (
                usize::MAX >> 1,
                QUOTA_LIMITS_HARDWS_MIN_DISABLE | QUOTA_LIMITS_HARDWS_MAX_DISABLE,
            ),
        };
        // (the minimum is not a hard one: a number below the maximum)
        // SAFETY: the pseudo handle of this process; sizes only.
        unsafe {
            SetProcessWorkingSetSizeEx(GetCurrentProcess(), min, bytes.max(min.saturating_add(128 << 20)), flags)
                != 0
        }
    }
}

/// Start the budget `LEONIDA_RAM_MB` asks for (nothing without it).
#[cfg(windows)]
pub fn start() {
    let ram = std::env::var("LEONIDA_RAM_MB").ok();
    let free = std::env::var("LEONIDA_RAM_FREE_MB").ok();
    let soft = soft_min_of(std::env::var("LEONIDA_WORKING_SET_MB").ok().as_deref());
    let setting = setting_of(ram.as_deref(), free.as_deref(), os::memory().1);
    if let Some(min) = soft {
        SOFT_MIN.store(min, std::sync::atomic::Ordering::Relaxed);
        // Without a maximum the minimum is set here; with one, beside it.
        let ok = setting.is_some() || os::set_max(None);
        tracing::info!(
            "RAM: a soft working set minimum of {} MB (LEONIDA_WORKING_SET_MB){}",
            min / MB,
            if ok { "" } else { " (Windows refused)" }
        );
    }
    let Some(setting) = setting else {
        return;
    };
    match setting {
        Setting::Fixed(max) => {
            let ok = os::set_max(Some(max));
            tracing::info!(
                "RAM budget: the working set is kept under {} MB{}",
                max / MB,
                if ok { "" } else { " (Windows refused)" }
            );
        }
        Setting::Auto(keep) => {
            tracing::info!(
                "RAM budget: the working set is kept so that {} MB of RAM stay available",
                keep / MB
            );
            let spawned = std::thread::Builder::new()
                .name("leonida-ram-budget".into())
                .spawn(move || follow(keep));
            if let Err(e) = spawned {
                tracing::warn!("RAM budget: no thread for it ({e})");
            }
        }
    }
}

#[cfg(windows)]
fn follow(keep: u64) {
    let mut max: Option<u64> = None;
    let mut ticks = 0u32;
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let (ws, avail) = (os::working_set(), os::memory().0);
        let next = next_max(max, ws, avail, keep);
        if next != max {
            if !os::set_max(next) {
                tracing::warn!(
                    "RAM budget: Windows refused a working set maximum of {:?} MB",
                    next.map(|m| m / MB)
                );
                return;
            }
            if max.is_none() || next.is_none() {
                tracing::info!(
                    "RAM budget: {} MB of RAM available with a working set of {} MB: {}",
                    avail / MB,
                    ws / MB,
                    next.map_or("no maximum".to_string(), |m| format!(
                        "a maximum of {} MB from here on",
                        m / MB
                    ))
                );
            }
            max = next;
        }
        ticks = ticks.wrapping_add(1);
        if ticks.is_multiple_of(20)
            && let Some(m) = max
        {
            tracing::info!(
                "RAM budget: working set {} MB under a maximum of {} MB, {} MB of RAM available",
                ws / MB,
                m / MB,
                avail / MB
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PC: u64 = 16_384 * MB;

    #[test]
    fn the_setting_is_a_number_of_megabytes_or_auto() {
        assert_eq!(setting_of(None, None, PC), None);
        assert_eq!(setting_of(Some("0"), None, PC), None);
        assert_eq!(setting_of(Some("lots"), None, PC), None);
        assert_eq!(setting_of(Some(" 10000 "), None, PC), Some(Setting::Fixed(10000 * MB)));
        assert_eq!(setting_of(Some("100"), None, PC), Some(Setting::Fixed(LEAST)), "not under the least");
        assert_eq!(setting_of(Some("auto"), None, PC), Some(Setting::Auto(2048 * MB)));
        assert_eq!(setting_of(Some("AUTO"), Some("3000"), PC), Some(Setting::Auto(3000 * MB)));
    }

    #[test]
    fn the_soft_minimum_is_a_number_of_megabytes_and_stays_under_a_maximum() {
        assert_eq!(soft_min_of(None), None);
        assert_eq!(soft_min_of(Some("0")), None);
        assert_eq!(soft_min_of(Some("lots")), None);
        assert_eq!(soft_min_of(Some(" 6000 ")), Some(6000 * MB));
        assert_eq!(soft_min_of(Some("17592186044416")), None);
        assert_eq!(min_beside(6000 * MB, None), 6000 * MB);
        assert_eq!(min_beside(6000 * MB, Some(10000 * MB)), 6000 * MB);
        assert_eq!(min_beside(6000 * MB, Some(LEAST)), LEAST - 256 * MB, "under the maximum");
        assert_eq!(min_beside(PLAIN_MIN, Some(LEAST)), PLAIN_MIN);
        assert_eq!(min_beside(6000 * MB, Some(0)), PLAIN_MIN, "never under the plain one");
    }

    #[test]
    fn the_default_reserve_follows_the_pcs_ram() {
        assert_eq!(default_reserve(8192 * MB), 1024 * MB);
        assert_eq!(default_reserve(16_384 * MB), 2048 * MB);
        assert_eq!(default_reserve(32_768 * MB), 4096 * MB);
        assert_eq!(default_reserve(131_072 * MB), 6144 * MB);
        assert_eq!(default_reserve(0), 1024 * MB);
    }

    #[test]
    fn an_automatic_maximum_follows_the_ram_available() {
        let keep = 6144 * MB;
        // plenty available: no maximum
        assert_eq!(next_max(None, 5000 * MB, 12000 * MB, keep), None);
        // what is available comes near what is kept: the working set may grow by the difference
        assert_eq!(next_max(None, 9000 * MB, 6500 * MB, keep), Some(9356 * MB));
        // less available than kept: the working set has to shrink by what is missing, a step at most
        assert_eq!(next_max(Some(12000 * MB), 12000 * MB, 5944 * MB, keep), Some(11800 * MB));
        assert_eq!(next_max(Some(12000 * MB), 12000 * MB, 4000 * MB, keep), Some(12000 * MB - STEP));
        assert_eq!(next_max(None, 12000 * MB, 4000 * MB, keep), Some(12000 * MB - STEP));
        // RAM comes back: the maximum goes up again, a step at a time
        assert_eq!(next_max(Some(10000 * MB), 10000 * MB, 6400 * MB, keep), Some(10256 * MB));
        assert_eq!(next_max(Some(8000 * MB), 10000 * MB, 6600 * MB, keep), Some(8000 * MB + STEP));
        // and more than a step to spare again: no maximum
        assert_eq!(next_max(Some(10000 * MB), 10000 * MB, 9000 * MB, keep), None);
        assert_eq!(next_max(Some(LEAST), LEAST, 16_384 * MB, keep), None);
        // never under the least
        assert_eq!(next_max(Some(LEAST), 4096 * MB, 1000 * MB, keep), Some(LEAST));
    }

    /// A number of MB too large for bytes is no setting (`LEONIDA_RAM_MB`) or
    /// the default reserve (`LEONIDA_RAM_FREE_MB`), and a reserve as large as
    /// can be does not overflow.
    #[test]
    fn oversized_megabyte_settings_do_not_overflow() {
        assert_eq!(setting_of(Some("17592186044416"), None, PC), None);
        assert_eq!(
            setting_of(Some("auto"), Some("17592186044416"), PC),
            Some(Setting::Auto(2048 * MB))
        );
        let largest = (u64::MAX / MB) * MB;
        assert_eq!(next_max(None, LEAST, 0, largest), Some(LEAST));
        assert_eq!(next_max(Some(u64::MAX), u64::MAX, 0, 0), Some(u64::MAX));
    }

    /// Windows takes a hard maximum for this process's working set, and lifts
    /// it again.
    #[cfg(windows)]
    #[test]
    fn windows_takes_a_working_set_maximum_and_lifts_it() {
        assert!(os::set_max(Some(os::working_set() + 4096 * MB)));
        assert!(os::set_max(None));
    }
}
