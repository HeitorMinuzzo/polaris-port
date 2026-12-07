//! polaris-port: WDDM video-memory residency priorities (`ID3D12Device1::SetResidencyPriority`), after
//! larp's `residency.rs` (gamingwithhomie/larp, GPL-3.0-or-later).
//!
//! Every heap and committed resource starts at `D3D12_RESIDENCY_PRIORITY_NORMAL`. On an 8 GB card the world
//! fills the card's budget (2026-12-04 and 06 on the RX 580: 7,470 MB in use of a 7,402 MB budget, 6.7 GB more
//! in the PC's memory shared with the card), and the video memory manager then evicts the frame's render targets
//! as readily as a cold streamed texture: the card waits on the bus for them. With priorities it evicts the cold
//! ones first:
//!
//! - [`Priority::Critical`] (`HIGH`): committed render targets and depth textures, their twins, the emulated mesh
//!   programs' output buffers;
//! - [`Priority::Elevated`] (midway between `NORMAL` and `HIGH`): committed textures and buffers shaders write,
//!   card buffers the CPU maps;
//! - untouched (`NORMAL`): read-only textures, which stream;
//! - [`Priority::Low`] (`LOW`): upload, read-back and shared staging memory.
//!
//! Within D3D12's guaranteed range (`MAXIMUM` is not promised everywhere). A priority is set on a committed
//! resource or on a heap, never on a placed resource.
//!
//! Off by default until a run says it helps: `LEONIDA_RESIDENCY_PRIORITY=1` (`-ResidencyPriority`).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use windows::Win32::Foundation::{E_NOINTERFACE, E_NOTIMPL};
use windows::Win32::Graphics::Direct3D12::{
    D3D12_HEAP_TYPE_DEFAULT, D3D12_HEAP_TYPE_GPU_UPLOAD, D3D12_HEAP_TYPE, D3D12_RESIDENCY_PRIORITY,
    D3D12_RESIDENCY_PRIORITY_HIGH, D3D12_RESIDENCY_PRIORITY_LOW, D3D12_RESOURCE_FLAGS,
    D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
    D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, ID3D12Device, ID3D12Device1, ID3D12Pageable,
};
use windows::core::Interface;

/// Midway between `D3D12_RESIDENCY_PRIORITY_NORMAL` (`0x7800_0000`) and `HIGH` (`0xA001_0000`).
const ELEVATED: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY(0x9000_0000_u32 as i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Priority {
    Critical,
    Elevated,
    Low,
}

impl Priority {
    const fn raw(self) -> D3D12_RESIDENCY_PRIORITY {
        match self {
            Self::Critical => D3D12_RESIDENCY_PRIORITY_HIGH,
            Self::Elevated => ELEVATED,
            Self::Low => D3D12_RESIDENCY_PRIORITY_LOW,
        }
    }
}

/// Set since the last log line, by tier (`[Critical, Elevated, Low]`), and refusals.
static COUNTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
/// Cleared once if the runtime has no `SetResidencyPriority`.
static SUPPORTED: AtomicBool = AtomicBool::new(true);

fn switch_on(value: Option<&str>) -> bool {
    value.map(str::trim).is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true"))
}

/// `LEONIDA_RESIDENCY_PRIORITY=1`.
pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = switch_on(std::env::var("LEONIDA_RESIDENCY_PRIORITY").ok().as_deref());
        if on {
            tracing::info!("video memory residency priorities on (LEONIDA_RESIDENCY_PRIORITY)");
        }
        on
    })
}

/// The tier of a committed texture or buffer of `flags` in a heap of `kind`, if any: targets and depth
/// [`Priority::Critical`], what shaders write [`Priority::Elevated`] (in the card's memory only); read-only
/// ones stay `NORMAL`.
pub(crate) fn for_flags(kind: D3D12_HEAP_TYPE, flags: D3D12_RESOURCE_FLAGS) -> Option<Priority> {
    if kind != D3D12_HEAP_TYPE_DEFAULT && kind != D3D12_HEAP_TYPE_GPU_UPLOAD {
        return None;
    }
    if (flags & (D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL)).0 != 0 {
        Some(Priority::Critical)
    } else if (flags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS).0 != 0 {
        Some(Priority::Elevated)
    } else {
        None
    }
}

/// Sets `object`'s (a committed resource or a heap) priority, with the switch.
pub(crate) fn set(device: &ID3D12Device, object: &impl Interface, priority: Priority) {
    if enabled() && SUPPORTED.load(Ordering::Relaxed) {
        apply(device, object, priority);
    }
}

/// [`set`] without the switch.
fn apply(device: &ID3D12Device, object: &impl Interface, priority: Priority) {
    let Ok(pageable) = object.cast::<ID3D12Pageable>() else {
        return;
    };
    let Ok(device1) = device.cast::<ID3D12Device1>() else {
        if SUPPORTED.swap(false, Ordering::Relaxed) {
            tracing::info!("video memory residency priorities: no ID3D12Device1; left as they are");
        }
        return;
    };
    let objects = [Some(pageable)];
    let priorities = [priority.raw()];
    // SAFETY: one live pageable object and its priority.
    match unsafe { device1.SetResidencyPriority(1, objects.as_ptr(), priorities.as_ptr()) } {
        Ok(()) => {
            COUNTS[priority as usize].fetch_add(1, Ordering::Relaxed);
        }
        Err(e) if e.code() == E_NOTIMPL || e.code() == E_NOINTERFACE => {
            if SUPPORTED.swap(false, Ordering::Relaxed) {
                tracing::info!(error = %e, "video memory residency priorities unsupported; left as they are");
            }
        }
        Err(e) => {
            if COUNTS[3].fetch_add(1, Ordering::Relaxed) == 0 {
                tracing::warn!(error = %e, ?priority, "SetResidencyPriority refused (said once)");
            }
        }
    }
}

/// For the memory lines: the priorities set since the last (none said without the switch).
pub(crate) fn line() {
    if !enabled() {
        return;
    }
    let [c, e, l, refused] = std::array::from_fn::<u64, 4, _>(|i| COUNTS[i].swap(0, Ordering::Relaxed));
    if c + e + l + refused > 0 {
        tracing::info!("residency priorities set: {c} high, {e} elevated, {l} low, {refused} refused (LEONIDA_RESIDENCY_PRIORITY)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct3D12::{
        D3D12_HEAP_TYPE_CUSTOM, D3D12_HEAP_TYPE_READBACK, D3D12_HEAP_TYPE_UPLOAD, D3D12_RESIDENCY_PRIORITY_MAXIMUM,
        D3D12_RESIDENCY_PRIORITY_MINIMUM, D3D12_RESIDENCY_PRIORITY_NORMAL, D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE,
        D3D12_RESOURCE_FLAG_NONE,
    };

    /// The card (or WARP) takes each tier on a committed buffer and on a heap.
    #[test]
    fn the_device_takes_every_tier() {
        use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
        use windows::Win32::Graphics::Direct3D12::{
            D3D12_HEAP_DESC, D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS, D3D12_HEAP_FLAG_NONE, D3D12_HEAP_PROPERTIES,
            D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_BUFFER, D3D12_RESOURCE_STATE_COMMON,
            D3D12_TEXTURE_LAYOUT_ROW_MAJOR, D3D12CreateDevice, ID3D12Heap, ID3D12Resource,
        };
        use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: a plain device on the default adapter.
        if unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device) }.is_err() {
            eprintln!("no D3D12 device; skipped");
            return;
        }
        let device = device.unwrap();
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: 65536,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let props = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let mut buffer: Option<ID3D12Resource> = None;
        // SAFETY: a plain committed buffer.
        unsafe { device.CreateCommittedResource(&props, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut buffer) }
            .expect("a buffer");
        let heap_desc = D3D12_HEAP_DESC { SizeInBytes: 65536, Properties: props, Alignment: 0, Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS };
        let mut heap: Option<ID3D12Heap> = None;
        // SAFETY: a plain heap.
        unsafe { device.CreateHeap(&heap_desc, &mut heap) }.expect("a heap");
        let before: [u64; 4] = std::array::from_fn(|i| COUNTS[i].load(Ordering::Relaxed));
        for p in [Priority::Critical, Priority::Elevated, Priority::Low] {
            apply(&device, buffer.as_ref().unwrap(), p);
            apply(&device, heap.as_ref().unwrap(), p);
        }
        let after: [u64; 4] = std::array::from_fn(|i| COUNTS[i].load(Ordering::Relaxed));
        assert_eq!(after[3], before[3], "none refused");
        assert!((0..3).all(|i| after[i] >= before[i] + 2) || !SUPPORTED.load(Ordering::Relaxed));
    }

    #[test]
    fn the_switch_is_off_unless_asked() {
        assert!(!switch_on(None));
        for off in ["", "0", "off", "no"] {
            assert!(!switch_on(Some(off)), "{off:?}");
        }
        for on in ["1", " on ", "TRUE"] {
            assert!(switch_on(Some(on)), "{on:?}");
        }
    }

    #[test]
    fn the_tiers_stay_in_the_guaranteed_range_in_order() {
        let [min, low, normal, elevated, high, max] = [
            D3D12_RESIDENCY_PRIORITY_MINIMUM,
            Priority::Low.raw(),
            D3D12_RESIDENCY_PRIORITY_NORMAL,
            Priority::Elevated.raw(),
            Priority::Critical.raw(),
            D3D12_RESIDENCY_PRIORITY_MAXIMUM,
        ]
        .map(|p| p.0 as u32);
        assert!(min < low && low < normal && normal < elevated && elevated < high && high < max);
    }

    #[test]
    fn targets_are_high_written_elevated_read_only_untouched() {
        let rt = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
        let ds = D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL | D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE;
        let uav = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;
        assert_eq!(for_flags(D3D12_HEAP_TYPE_DEFAULT, rt), Some(Priority::Critical));
        assert_eq!(for_flags(D3D12_HEAP_TYPE_DEFAULT, ds), Some(Priority::Critical));
        assert_eq!(for_flags(D3D12_HEAP_TYPE_DEFAULT, rt | uav), Some(Priority::Critical));
        assert_eq!(for_flags(D3D12_HEAP_TYPE_DEFAULT, uav), Some(Priority::Elevated));
        assert_eq!(for_flags(D3D12_HEAP_TYPE_GPU_UPLOAD, uav), Some(Priority::Elevated));
        assert_eq!(for_flags(D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_FLAG_NONE), None);
        for kind in [D3D12_HEAP_TYPE_UPLOAD, D3D12_HEAP_TYPE_READBACK, D3D12_HEAP_TYPE_CUSTOM] {
            assert_eq!(for_flags(kind, rt | uav), None, "{kind:?}: not the card's own memory");
        }
    }
}
