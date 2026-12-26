//! `雪松` — the deodar cedar: conical, in whorled horizontal tiers that droop
//! at the tips.

use super::Architecture;

/// Long lower boughs, then progressively shorter tiers towards the tip.
/// The upper leader is narrower than a broadleaf crown.
pub(super) fn profile(t: f32) -> f32 {
    (1.0 - 0.97 * t * t).powf(1.35).max(0.05)
}

pub(super) fn architecture() -> Architecture {
    // Nine whorls of five long, nearly horizontal branches — the tiers — each
    // dropping at the tip (`droop` bows every branch's middle down hard), with
    // the table's low `clear_stem` letting the lowest tier hang near the lawn.
    Architecture::whorled(profile, 9, 5, 0.97, 0.10, 0.42, 2, 0.52)
}
