//! Polaris: the title's level-of-detail and culling settings, overridden at load and kept so for the run
//! (`LEONIDA_LOD_SCALE`, `LEONIDA_LOD_METRES`, `LEONIDA_SMALL_CULL`, `LEONIDA_VEHICLE_LOD_BIAS`; each off
//! without it): fewer and cheaper draws, which is fewer preludes and lists for the submitting thread too.
//!
//! The title reads these from its settings (`settings.xml`, `advancedGraphics`: `lodScale`,
//! `smallCullThreshold`, `vehicleLodBias`), but it does not leave the scale there: its LOD start-up stores 1.0
//! into it some 40 s into a run. So the places in `CSettingsManager::ApplySettings` (1.0.2.1) that copy each
//! value into the global the engine reads are made to store the value asked for, and a thread keeps the
//! globals at those values for the rest of the run, put back twice a second if the title stores another.
//!
//! The places, globals and code are after VIctory-xmem's `detail.rs` (GPL-3.0; places and globals from
//! ToLIManl/VIctory-Hydra), checked here byte for byte: the bytes compared at each place include the `rip`
//! displacement to its global, so a place that matches also names the global written. Another build of the
//! title is left alone, said so.
//!
//! What the picture loses: `lodScale` sets the distance to which detailed models are drawn,
//! `clamp(lodScale, 0, 1) * 950 + 50` metres, so lower-detail models and their pop come nearer.
//! `LEONIDA_LOD_METRES` sets that distance directly, under the 50 m the scale can reach (another port's
//! "cut at 50 m"). `smallCullThreshold` (1.0 as shipped) culls small objects sooner the higher it is;
//! `vehicleLodBias` (0.0) picks lower vehicle models the higher it is.
#![cfg_attr(not(windows), allow(dead_code))]

use std::ops::RangeInclusive;

/// The global the engine reads the world LOD scale from.
pub(crate) const LOD_SCALE_GLOBAL: usize = 0xa15e200;
/// The distance detailed models reach, in metres, made of the scale by the call after [`LOD_SCALE`].
pub(crate) const LOD_METRES_GLOBAL: usize = 0x6b520b0;
/// The small-object cull threshold's global.
pub(crate) const SMALL_CULL_GLOBAL: usize = 0x684984c;
/// The vehicle LOD bias's global, stored by its setter at +0x5eef340.
pub(crate) const VEHICLE_LOD_BIAS_GLOBAL: usize = 0x8fe0850;
#[cfg(test)]
const VEHICLE_LOD_BIAS_SETTER: usize = 0x5eef340;

/// A place in `ApplySettings` and its bytes in 1.0.2.1.
pub(crate) struct Place {
    pub(crate) what: &'static str,
    pub(crate) at: usize,
    pub(crate) bytes: &'static [u8],
}

/// `vmovss xmm0, [rsi+0xd4]` (`lodScale`) ; `vmovss [+0xa15e200], xmm0`.
pub(crate) const LOD_SCALE: Place = Place {
    what: "world LOD scale",
    at: 0x224360a,
    bytes: &[0xc5, 0xfa, 0x10, 0x86, 0xd4, 0x00, 0x00, 0x00, 0xc5, 0xfa, 0x11, 0x05, 0xe6, 0xab, 0xf1, 0x07],
};

/// `vmovss xmm0, [rsi+0x10c]` (`smallCullThreshold`) ; `vmovss [+0x684984c], xmm0`.
pub(crate) const SMALL_CULL: Place = Place {
    what: "small-object cull threshold",
    at: 0x2243651,
    bytes: &[0xc5, 0xfa, 0x10, 0x86, 0x0c, 0x01, 0x00, 0x00, 0xc5, 0xfa, 0x11, 0x05, 0xeb, 0x61, 0x60, 0x04],
};

/// `vmovss xmm0, [rsi+0x184]` (`vehicleLodBias`) ; `call +0x5eef340`.
pub(crate) const VEHICLE_LOD_BIAS: Place = Place {
    what: "vehicle LOD bias",
    at: 0x2243720,
    bytes: &[0xc5, 0xfa, 0x10, 0x86, 0x84, 0x01, 0x00, 0x00, 0xe8, 0x13, 0xbc, 0xca, 0x03],
};

pub(crate) const LOD_SCALE_ENV: &str = "LEONIDA_LOD_SCALE";
pub(crate) const LOD_METRES_ENV: &str = "LEONIDA_LOD_METRES";
pub(crate) const SMALL_CULL_ENV: &str = "LEONIDA_SMALL_CULL";
pub(crate) const VEHICLE_LOD_BIAS_ENV: &str = "LEONIDA_VEHICLE_LOD_BIAS";

/// `rel32` from the end of an instruction at image offset `next` to `to`.
fn rel(to: usize, next: usize) -> [u8; 4] {
    ((to as i64 - next as i64) as i32).to_le_bytes()
}

/// What goes at [`LOD_SCALE`] (16 bytes): `mov eax, scale ; mov [+0xa15e200], eax ; vmovd xmm0, eax ; nop`, so
/// the call after it, which makes the distance, is handed the same value in `xmm0`.
pub(crate) fn lod_scale_code(scale: f32) -> Vec<u8> {
    let mut c = vec![0xb8];
    c.extend(scale.to_bits().to_le_bytes());
    c.extend([0x89, 0x05]);
    c.extend(rel(LOD_SCALE_GLOBAL, LOD_SCALE.at + c.len() + 4));
    c.extend([0xc5, 0xf9, 0x6e, 0xc0, 0x90]);
    c
}

/// `mov dword [rip+d], value` storing to `global` from an instruction at `at`, padded with `nop` to `len`.
fn store_code(at: usize, global: usize, value: f32, len: usize) -> Vec<u8> {
    let mut c = vec![0xc7, 0x05];
    // The displacement counts from the end of the instruction, past its four bytes of value.
    c.extend(rel(global, at + c.len() + 8));
    c.extend(value.to_bits().to_le_bytes());
    c.resize(len, 0x90);
    c
}

/// What goes at [`SMALL_CULL`]: the threshold stored to its global.
pub(crate) fn small_cull_code(threshold: f32) -> Vec<u8> {
    store_code(SMALL_CULL.at, SMALL_CULL_GLOBAL, threshold, SMALL_CULL.bytes.len())
}

/// What goes at [`VEHICLE_LOD_BIAS`]: the bias stored to the global its setter writes, the setter not called.
pub(crate) fn vehicle_lod_bias_code(bias: f32) -> Vec<u8> {
    store_code(VEHICLE_LOD_BIAS.at, VEHICLE_LOD_BIAS_GLOBAL, bias, VEHICLE_LOD_BIAS.bytes.len())
}

fn is_off(spec: &str) -> bool {
    let s = spec.trim();
    s.is_empty() || s == "0" || s.eq_ignore_ascii_case("off")
}

/// A number in `range`; empty, `0` or `off` is `None` (the title's own value), as is anything outside it.
pub(crate) fn parse(spec: &str, range: RangeInclusive<f32>) -> Option<f32> {
    if is_off(spec) {
        return None;
    }
    spec.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v != 0.0 && range.contains(v))
}

/// The distance in metres a scale makes, as the title makes it.
pub(crate) fn metres_of(scale: f32) -> f32 {
    scale.clamp(0.0, 1.0) * 950.0 + 50.0
}

/// One change asked for: the place, its new code, and the globals then kept at their values.
pub(crate) struct Asked {
    pub(crate) place: &'static Place,
    pub(crate) code: Vec<u8>,
    /// Where in `code` its four bytes of value are: code that differs from it only there is this module's code
    /// with another value (as `-Patches low`'s `LEONIDA_PATCH` writes it), which may be written over too.
    pub(crate) value_at: usize,
    pub(crate) value: f32,
    pub(crate) held: Vec<(usize, f32)>,
}

/// What the switches ask, from `get` (the environment, or a test's table). `LEONIDA_LOD_METRES` alone patches
/// the scale's place to 0.05 (the nearest the scale reaches, 97 m) and keeps the distance at what was asked.
pub(crate) fn plan(get: impl Fn(&str) -> Option<String>) -> Vec<Asked> {
    let read = |var: &str, range: RangeInclusive<f32>| {
        get(var).and_then(|spec| {
            let v = parse(&spec, range.clone());
            if v.is_none() && !is_off(&spec) {
                tracing::warn!("{var}={spec}: expected {} to {}, or 0/off for the title's own", range.start(), range.end());
            }
            v
        })
    };
    let mut out = Vec::new();
    let scale = read(LOD_SCALE_ENV, 0.05..=1.0);
    let metres = read(LOD_METRES_ENV, 10.0..=1000.0);
    if scale.is_some() || metres.is_some() {
        let s = scale.unwrap_or(0.05);
        let m = metres.unwrap_or_else(|| metres_of(s));
        out.push(Asked {
            place: &LOD_SCALE,
            code: lod_scale_code(s),
            value_at: 1,
            value: m,
            held: vec![(LOD_SCALE_GLOBAL, s), (LOD_METRES_GLOBAL, m)],
        });
    }
    if let Some(t) = read(SMALL_CULL_ENV, 0.25..=16.0) {
        out.push(Asked {
            place: &SMALL_CULL,
            code: small_cull_code(t),
            value_at: 6,
            value: t,
            held: vec![(SMALL_CULL_GLOBAL, t)],
        });
    }
    if let Some(b) = read(VEHICLE_LOD_BIAS_ENV, -2.0..=4.0) {
        out.push(Asked {
            place: &VEHICLE_LOD_BIAS,
            code: vehicle_lod_bias_code(b),
            value_at: 6,
            value: b,
            held: vec![(VEHICLE_LOD_BIAS_GLOBAL, b)],
        });
    }
    out
}

/// Whether `now`, the bytes at `a`'s place, may be written over: the title's own (1.0.2.1), or this module's code
/// with any value (`-Patches low` writes that same code with its own values: 0.05, 3.5, 1.5).
pub(crate) fn may_write(a: &Asked, now: &[u8]) -> bool {
    let (code, v) = (&a.code, a.value_at);
    now == a.place.bytes || (now.len() == code.len() && now[..v] == code[..v] && now[v + 4..] == code[v + 4..])
}

/// Keeps the globals `held` (offsets in the image at `base`, and values) at those values: looked at four times
/// a second, put back if the title stored another, said the first times.
#[cfg(windows)]
fn hold(base: usize, held: Vec<(usize, f32)>) {
    let spawned = std::thread::Builder::new().name("polaris-lod".into()).spawn(move || {
        let mut said = 0;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(250));
            for &(offset, value) in &held {
                let at = (base + offset) as *mut u32;
                // SAFETY: an aligned global in the data of the title's image, which stays mapped; the title reads
                // and writes it with plain 32-bit loads and stores as well.
                let was = f32::from_bits(unsafe { at.read_volatile() });
                if was == value {
                    continue;
                }
                // SAFETY: as above.
                unsafe { at.write_volatile(value.to_bits()) };
                if said < 16 {
                    said += 1;
                    tracing::info!(global = format_args!("{offset:#x}"), was, now = value, "detail: put back to what was asked");
                }
            }
        }
    });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "detail: no thread to keep the values asked for");
    }
}

pub(crate) const AB_ENV: &str = "LEONIDA_DETAIL_AB";
/// How long each side of an A/B test lasts: some log lines of frame rate and draws each, after the streaming the
/// change starts.
pub(crate) const AB_SECONDS: u64 = 20;

/// One side of an A/B test: its name in the log and the globals' values while it lasts.
pub(crate) struct Side {
    pub(crate) name: &'static str,
    pub(crate) values: Vec<(usize, f32)>,
}

/// `LEONIDA_DETAIL_AB`: a test that swaps one setting between its ends every [`AB_SECONDS`], said in the log at
/// each swap, so a player standing still sees in the draws per frame what the setting is worth in one place
/// (the draws differ several times over from one view to the next, so runs on their own cannot tell).
/// `lod`: the detail distance at 50 m (scale 0.05) and 1000 m (scale 1); `lod10`: at 50 m and 10 m, the nearest
/// `LEONIDA_LOD_METRES` takes (on an RX 580 the card's time followed the draws, 11 Dec, and the small-object
/// threshold took none away there); `cull`: the small-object threshold at 1 (as shipped) and 16.
pub(crate) fn ab_sides(spec: &str) -> Option<[Side; 2]> {
    let near = || Side { name: "lod near (50 m)", values: vec![(LOD_SCALE_GLOBAL, 0.05), (LOD_METRES_GLOBAL, 50.0)] };
    match spec.trim().to_ascii_lowercase().as_str() {
        "lod" => Some([
            near(),
            Side { name: "lod far (1000 m)", values: vec![(LOD_SCALE_GLOBAL, 1.0), (LOD_METRES_GLOBAL, 1000.0)] },
        ]),
        "lod10" => Some([
            near(),
            Side { name: "lod nearest (10 m)", values: vec![(LOD_SCALE_GLOBAL, 0.05), (LOD_METRES_GLOBAL, 10.0)] },
        ]),
        "cull" => Some([
            Side { name: "small cull 1 (as shipped)", values: vec![(SMALL_CULL_GLOBAL, 1.0)] },
            Side { name: "small cull 16", values: vec![(SMALL_CULL_GLOBAL, 16.0)] },
        ]),
        _ => None,
    }
}

/// The side an A/B test is on `seconds` into it.
pub(crate) fn ab_side_at(seconds: u64) -> usize {
    ((seconds / AB_SECONDS) % 2) as usize
}

/// Runs the A/B test of `sides` on the image at `base`: the globals kept at the current side's values.
#[cfg(windows)]
fn alternate(base: usize, sides: [Side; 2]) {
    let spawned = std::thread::Builder::new().name("polaris-detail-ab".into()).spawn(move || {
        let start = std::time::Instant::now();
        let mut on = usize::MAX;
        loop {
            let side = ab_side_at(start.elapsed().as_secs());
            if side != on {
                on = side;
                tracing::info!(side = sides[side].name, "detail A/B: now");
            }
            for &(offset, value) in &sides[side].values {
                // SAFETY: an aligned global in the data of the title's image, which stays mapped; the title reads
                // and writes it with plain 32-bit loads and stores as well.
                unsafe { ((base + offset) as *mut u32).write_volatile(value.to_bits()) };
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "detail A/B: no thread");
    }
}

/// Applies what the switches ask for and keeps it so. Returns how many places were changed. Called after
/// `LEONIDA_PATCH`'s byte patches, which expect the title's own bytes at these places and are all left out if one
/// of them is not.
///
/// # Safety
/// The title's image of `size` bytes is mapped at `base` and no title code has run.
#[cfg(windows)]
pub(crate) unsafe fn apply_asked(base: usize, size: usize) -> usize {
    let mut held = Vec::new();
    let mut changed = 0;
    for a in plan(|var| std::env::var(var).ok()) {
        let place = a.place;
        if place.at + place.bytes.len() > size {
            tracing::warn!(what = place.what, "detail: not patched, the place is outside the image");
            continue;
        }
        // SAFETY: inside the mapped image (checked above); only read here.
        let now = unsafe { std::slice::from_raw_parts((base + place.at) as *const u8, place.bytes.len()) }.to_vec();
        if !may_write(&a, &now) {
            tracing::warn!(what = place.what, "detail: not patched, the title's bytes there are not 1.0.2.1's");
            continue;
        }
        let p = crate::hooks::Patch { what: place.what, rva: place.at, expect: &now, new: &a.code };
        // SAFETY: forwarded; the place lies inside the mapped image, and its bytes (checked) name the globals held
        // below.
        if unsafe { crate::hooks::apply(base, &p) } {
            changed += 1;
            tracing::info!(what = place.what, value = a.value, at = format_args!("{:#x}", place.at), "detail: patched");
            held.extend(a.held);
        } else {
            tracing::warn!(what = place.what, "detail: not patched");
        }
    }
    let ab = std::env::var(AB_ENV).ok().filter(|s| !is_off(s));
    match ab.as_deref().map(|s| (s, ab_sides(s))) {
        Some((_, Some(sides))) => {
            // The test owns its globals: nothing else keeps them.
            held.retain(|(g, _)| sides.iter().all(|s| s.values.iter().all(|(t, _)| t != g)));
            tracing::info!(seconds = AB_SECONDS, a = sides[0].name, b = sides[1].name, "detail A/B: swapping every");
            alternate(base, sides);
        }
        Some((spec, None)) => tracing::warn!("{AB_ENV}={spec}: expected lod, lod10 or cull"),
        None => {}
    }
    if !held.is_empty() {
        hold(base, held);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the `rel32` ending at `end` of `code` placed at `at` points.
    fn target(at: usize, code: &[u8], end: usize) -> usize {
        (at as i64 + end as i64 + i64::from(i32::from_le_bytes(code[end - 4..end].try_into().unwrap()))) as usize
    }

    fn f32_at(code: &[u8], at: usize) -> f32 {
        f32::from_bits(u32::from_le_bytes(code[at..at + 4].try_into().unwrap()))
    }

    #[test]
    fn the_places_store_to_their_globals() {
        assert_eq!(target(LOD_SCALE.at, LOD_SCALE.bytes, 16), LOD_SCALE_GLOBAL);
        assert_eq!(target(SMALL_CULL.at, SMALL_CULL.bytes, 16), SMALL_CULL_GLOBAL);
        assert_eq!(target(VEHICLE_LOD_BIAS.at, VEHICLE_LOD_BIAS.bytes, 13), VEHICLE_LOD_BIAS_SETTER);
    }

    #[test]
    fn the_codes_store_the_value_where_the_title_did() {
        let lod = lod_scale_code(0.35);
        assert_eq!(lod.len(), LOD_SCALE.bytes.len());
        assert_eq!((lod[0], f32_at(&lod, 1)), (0xb8, 0.35));
        assert_eq!(lod[5..7], [0x89, 0x05]);
        assert_eq!(target(LOD_SCALE.at, &lod, 11), LOD_SCALE_GLOBAL);
        assert_eq!(lod[11..], [0xc5, 0xf9, 0x6e, 0xc0, 0x90], "vmovd xmm0, eax ; nop");
        for (place, global, code, value) in [
            (&SMALL_CULL, SMALL_CULL_GLOBAL, small_cull_code(2.5), 2.5),
            (&VEHICLE_LOD_BIAS, VEHICLE_LOD_BIAS_GLOBAL, vehicle_lod_bias_code(-0.5), -0.5),
        ] {
            assert_eq!(code.len(), place.bytes.len());
            assert_eq!(code[..2], [0xc7, 0x05], "mov dword [rip+d], imm32");
            let disp = i32::from_le_bytes(code[2..6].try_into().unwrap());
            assert_eq!((place.at as i64 + 10 + i64::from(disp)) as usize, global);
            assert_eq!(f32_at(&code, 6), value);
            assert!(code[10..].iter().all(|&b| b == 0x90));
        }
    }

    #[test]
    fn the_titles_bytes_or_the_low_patches_may_be_written_over() {
        let p = plan_of(&[(LOD_SCALE_ENV, "0.3"), (SMALL_CULL_ENV, "2"), (VEHICLE_LOD_BIAS_ENV, "1")]);
        // -Patches low's own writes at these places (scripts/play-polaris.ps1).
        let low = [
            "b8cdcc4c3d8905ebabf107c5f96ec090",
            "c705f161600400006040909090909090",
            "c70526d1d9060000c03f909090",
        ];
        for (a, low) in p.iter().zip(low) {
            let low: Vec<u8> = (0..low.len()).step_by(2).map(|i| u8::from_str_radix(&low[i..i + 2], 16).unwrap()).collect();
            assert!(may_write(a, a.place.bytes), "{}", a.place.what);
            assert!(may_write(a, &low), "{}", a.place.what);
            let mut other = low.clone();
            other[0] ^= 1;
            assert!(!may_write(a, &other), "{}", a.place.what);
        }
    }

    #[test]
    fn switches_parse() {
        assert_eq!(parse("0.35", 0.05..=1.0), Some(0.35));
        assert_eq!(parse(" 1 ", 0.05..=1.0), Some(1.0));
        for off in ["0", "off", "", "1.5", "0.01", "nan"] {
            assert_eq!(parse(off, 0.05..=1.0), None, "{off}");
        }
        assert_eq!(parse("-0.5", -2.0..=4.0), Some(-0.5));
    }

    fn plan_of(pairs: &[(&str, &str)]) -> Vec<Asked> {
        let pairs: Vec<(String, String)> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        plan(move |var| pairs.iter().find(|(k, _)| k == var).map(|(_, v)| v.clone()))
    }

    #[test]
    fn nothing_asked_changes_nothing() {
        assert!(plan_of(&[]).is_empty());
        assert!(plan_of(&[(LOD_SCALE_ENV, "off"), (SMALL_CULL_ENV, "0")]).is_empty());
    }

    #[test]
    fn ab_tests_swap_one_setting_between_its_ends() {
        let [near, far] = ab_sides(" LOD ").unwrap();
        assert_eq!(near.values, vec![(LOD_SCALE_GLOBAL, 0.05), (LOD_METRES_GLOBAL, 50.0)]);
        assert_eq!(far.values, vec![(LOD_SCALE_GLOBAL, 1.0), (LOD_METRES_GLOBAL, metres_of(1.0))]);
        // `lod10`: the same near side against the nearest distance the switch takes, the scale left at its least.
        let [near10, nearest] = ab_sides("lod10").unwrap();
        assert_eq!(near10.values, near.values);
        assert_eq!(nearest.values, vec![(LOD_SCALE_GLOBAL, 0.05), (LOD_METRES_GLOBAL, 10.0)]);
        assert_eq!(parse("10", 10.0..=1000.0), Some(10.0));
        let [a, b] = ab_sides("cull").unwrap();
        assert_eq!((a.values[0].0, b.values[0].0), (SMALL_CULL_GLOBAL, SMALL_CULL_GLOBAL));
        assert!(ab_sides("shadows").is_none());
        let sides: Vec<usize> = [0, AB_SECONDS - 1, AB_SECONDS, 2 * AB_SECONDS - 1, 2 * AB_SECONDS].map(ab_side_at).into();
        assert_eq!(sides, [0, 0, 1, 1, 0]);
    }

    #[test]
    fn the_scale_holds_its_distance_and_metres_alone_go_under_it() {
        let p = plan_of(&[(LOD_SCALE_ENV, "0.25")]);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].held, vec![(LOD_SCALE_GLOBAL, 0.25), (LOD_METRES_GLOBAL, 287.5)]);

        let p = plan_of(&[(LOD_METRES_ENV, "50")]);
        assert_eq!(p[0].held, vec![(LOD_SCALE_GLOBAL, 0.05), (LOD_METRES_GLOBAL, 50.0)]);
        assert_eq!(p[0].code, lod_scale_code(0.05));

        let p = plan_of(&[(LOD_SCALE_ENV, "0.25"), (LOD_METRES_ENV, "120"), (SMALL_CULL_ENV, "3.5"), (VEHICLE_LOD_BIAS_ENV, "1.5")]);
        assert_eq!(p.len(), 3);
        assert_eq!(p[0].held[1], (LOD_METRES_GLOBAL, 120.0));
        assert_eq!(p[1].held, vec![(SMALL_CULL_GLOBAL, 3.5)]);
        assert_eq!(p[2].held, vec![(VEHICLE_LOD_BIAS_GLOBAL, 1.5)]);
    }
}
