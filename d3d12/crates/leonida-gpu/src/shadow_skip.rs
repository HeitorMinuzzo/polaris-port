//! polaris-port: emulated mesh draws into the far cascades of a shadow map left out
//! (`LEONIDA_SKIP_SHADOW_MESH`). Ported from Vodka Legacy's `LARP_SKIP_SHADOW_MESH` (cgz12345,
//! GPL-3.0-or-later, a NoMesh fork of LARP and Vodka).
//!
//! On a card without mesh shaders every mesh draw is a compute pass and a draw
//! (`crate::pipeline::host::Emulated`), most of an RX 580's frame. A pass that draws depth alone
//! (no render target) into a square viewport is taken for a shadow cascade; its number is the
//! depth view's first array slice, or else the viewport's tile in the depth texture (cascades
//! side by side in one atlas). Cascades from `keep` on lose their mesh draws: the shadows of
//! what those draws draw are gone far off, the near ones stay. Plain draws are never left out.
//!
//! `LEONIDA_SKIP_SHADOW_MESH`: unset, `0`, `off`: nothing left out; `far` (`near`, `smart`): the
//! first two cascades kept; `keep=N` (`near=N`): the first N kept; `1`, `all`: every cascade.
//! `LEONIDA_EXP_SHADOW_MESH` among the `LEONIDA_AB` switches: the policy (`far` when the variable
//! is unset) only in the phases that switch is on, to measure both in one run (diagnostics builds).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::D3D12_VIEWPORT;

/// What is left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Policy {
    KeepAll,
    /// The cascades from this number on (0 = every one).
    KeepNear(u32),
}

#[cfg(feature = "diagnostics")]
const SWITCH: &str = "LEONIDA_EXP_SHADOW_MESH";

pub(crate) fn parse(text: Option<&str>) -> Policy {
    let Some(raw) = text else {
        return Policy::KeepAll;
    };
    let v = raw.trim().to_ascii_lowercase();
    match v.as_str() {
        "" | "0" | "off" | "false" | "none" => Policy::KeepAll,
        "1" | "all" | "true" | "on" => Policy::KeepNear(0),
        "far" | "near" | "smart" => Policy::KeepNear(2),
        _ => v
            .strip_prefix("keep=")
            .or_else(|| v.strip_prefix("near="))
            .and_then(|s| s.parse::<u32>().ok())
            .map_or(Policy::KeepAll, Policy::KeepNear),
    }
}

/// The policy now (the A/B switch's phase taken into account).
fn policy() -> Policy {
    static ASKED: OnceLock<(Policy, Option<u32>)> = OnceLock::new();
    let (policy, bit) = *ASKED.get_or_init(|| {
        let var = std::env::var("LEONIDA_SKIP_SHADOW_MESH").ok();
        #[cfg(feature = "diagnostics")]
        let bit = crate::ab::bit(SWITCH);
        #[cfg(not(feature = "diagnostics"))]
        let bit: Option<u32> = None;
        let policy = match (parse(var.as_deref()), bit) {
            (Policy::KeepAll, Some(_)) if var.is_none() => Policy::KeepNear(2),
            (p, _) => p,
        };
        if policy != Policy::KeepAll {
            tracing::info!(?policy, by_turns = bit.is_some(), "mesh draws into far shadow cascades are left out (LEONIDA_SKIP_SHADOW_MESH)");
        }
        (policy, bit)
    });
    match bit {
        #[cfg(feature = "diagnostics")]
        Some(bit) if !crate::ab::on(bit) => Policy::KeepAll,
        _ => policy,
    }
}

/// The depth texture of a pass without render targets: width, height, the view's first array
/// slice. `None` for a pass with render targets or no depth.
pub(crate) type DepthTarget = Option<(u32, u32, u32)>;

/// The cascade a depth-only draw into `vp` of `target` falls in, if it looks like a shadow one.
pub(crate) fn cascade(target: DepthTarget, vp: Option<&D3D12_VIEWPORT>) -> Option<u32> {
    let (w, h, slice) = target?;
    let vp = vp?;
    if !(vp.Width > 0.0 && vp.Width == vp.Height) {
        return None;
    }
    if slice > 0 {
        return Some(slice);
    }
    if w > 0 && h > 0 && (w as f32 > vp.Width + 0.5 || h as f32 > vp.Height + 0.5) {
        let cols = ((w as f32 / vp.Width).round() as u32).max(1);
        let col = (vp.TopLeftX / vp.Width).round().max(0.0) as u32;
        let row = (vp.TopLeftY / vp.Height).round().max(0.0) as u32;
        return Some(row.saturating_mul(cols).saturating_add(col));
    }
    Some(0)
}

pub(crate) fn skipped_by(policy: Policy, cascade: Option<u32>) -> bool {
    match (policy, cascade) {
        (Policy::KeepNear(keep), Some(c)) => c >= keep,
        _ => false,
    }
}

static SKIPPED: AtomicU64 = AtomicU64::new(0);
static SEEN: AtomicU64 = AtomicU64::new(0);

/// Whether an emulated mesh draw now, into `target` and `vp`, is left out. Counted.
pub(crate) fn skip(target: DepthTarget, vp: Option<&D3D12_VIEWPORT>) -> bool {
    let policy = policy();
    if policy == Policy::KeepAll {
        return false;
    }
    let cascade = cascade(target, vp);
    let skip = skipped_by(policy, cascade);
    if cascade.is_some() {
        let seen = SEEN.fetch_add(1, Relaxed) + 1;
        if skip {
            SKIPPED.fetch_add(1, Relaxed);
        }
        if seen.is_power_of_two() && seen >= 1024 {
            tracing::info!(
                shadow_mesh_draws = seen,
                left_out = SKIPPED.load(Relaxed),
                ?target,
                viewport = ?vp.map(|v| (v.TopLeftX, v.TopLeftY, v.Width)),
                cascade,
                "mesh draws into shadow cascades so far (LEONIDA_SKIP_SHADOW_MESH)"
            );
        }
    }
    skip
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vp(x: f32, y: f32, size: f32) -> D3D12_VIEWPORT {
        D3D12_VIEWPORT { TopLeftX: x, TopLeftY: y, Width: size, Height: size, MinDepth: 0.0, MaxDepth: 1.0 }
    }

    #[test]
    fn policies_read_as_vodka_legacy_reads_them() {
        assert_eq!(parse(None), Policy::KeepAll);
        assert_eq!(parse(Some("off")), Policy::KeepAll);
        assert_eq!(parse(Some(" Far ")), Policy::KeepNear(2));
        assert_eq!(parse(Some("all")), Policy::KeepNear(0));
        assert_eq!(parse(Some("keep=3")), Policy::KeepNear(3));
        assert_eq!(parse(Some("near=1")), Policy::KeepNear(1));
        assert_eq!(parse(Some("keep=x")), Policy::KeepAll);
    }

    #[test]
    fn cascades_come_from_the_slice_or_the_atlas_tile() {
        // An array slice says it.
        assert_eq!(cascade(Some((2048, 2048, 3)), Some(&vp(0.0, 0.0, 2048.0))), Some(3));
        // A 2x2 atlas of 1024s: row-major tiles.
        let atlas = Some((2048, 2048, 0));
        assert_eq!(cascade(atlas, Some(&vp(0.0, 0.0, 1024.0))), Some(0));
        assert_eq!(cascade(atlas, Some(&vp(1024.0, 0.0, 1024.0))), Some(1));
        assert_eq!(cascade(atlas, Some(&vp(0.0, 1024.0, 1024.0))), Some(2));
        assert_eq!(cascade(atlas, Some(&vp(1024.0, 1024.0, 1024.0))), Some(3));
        // A whole texture is cascade 0; not square, or with targets, is no cascade.
        assert_eq!(cascade(Some((1024, 1024, 0)), Some(&vp(0.0, 0.0, 1024.0))), Some(0));
        let wide = D3D12_VIEWPORT { Width: 1920.0, Height: 1080.0, ..vp(0.0, 0.0, 1.0) };
        assert_eq!(cascade(Some((1920, 1080, 0)), Some(&wide)), None);
        assert_eq!(cascade(None, Some(&vp(0.0, 0.0, 1024.0))), None);
    }

    #[test]
    fn only_the_far_cascades_are_left_out() {
        let far = Policy::KeepNear(2);
        assert!(!skipped_by(far, Some(0)));
        assert!(!skipped_by(far, Some(1)));
        assert!(skipped_by(far, Some(2)));
        assert!(skipped_by(far, Some(3)));
        assert!(!skipped_by(far, None));
        assert!(!skipped_by(Policy::KeepAll, Some(3)));
        assert!(skipped_by(Policy::KeepNear(0), Some(0)));
    }
}
