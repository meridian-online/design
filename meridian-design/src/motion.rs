//! Motion grammar - paired fast-out deceleration curves and bounded timing tiers.
//!
//! `guidelines/speed.md` (ADR 0010) defines the bounded motion grammar shared
//! across web and desktop:
//!
//! - Fast-out deceleration curves: [`EASE_OUT_CSS`]
//!   (`cubic-bezier(0.22, 1, 0.36, 1)`, brisk quint-like deceleration) on CSS
//!   and [`ease_out_cubic`] (`1 - (1 - t)^3`, a gentler fast-out approximation
//!   for immediate-mode desktop rendering) in Rust.
//! - Six timing tiers: [`MICRO_MS`] (`120 ms`, with [`PRESS_SCALE`] `0.975`),
//!   [`LEAD_MS`] (`160 ms`) and [`TRAIL_MS`] (`215 ms`) for active-indicator
//!   glide, [`SPATIAL_MS`] (`180 ms`) for standard spatial transitions and
//!   popover reveals, [`MORPH_MS`] (`200 ms`) for width/fold morphs, and
//!   [`COUNT_MS`] (`320 ms`) for rolling tabular count updates, plus
//!   [`SHIMMER_DELAY_MS`] (`100 ms`) for the honesty-line shimmer cue.
//! - Hard invariants: instant snap under reduced motion, strictly one animated
//!   item per visual area, and zero idle desktop repaints once settled
//!   (`t >= 1.0`).
//!
//! [`ANIMATION_TIME`] sets the immediate-mode desktop framework's global
//! animation duration explicitly so its stock `0.2` s value cannot overrun the
//! micro-feedback tier.

/// CSS fast-out deceleration curve (`cubic-bezier(0.22, 1, 0.36, 1)`), a brisk
/// quint-like deceleration paired with desktop's gentler [`ease_out_cubic`].
pub const EASE_OUT_CSS: &str = "cubic-bezier(0.22, 1, 0.36, 1)";

/// `120` ms - tactile hover and colour micro-feedback.
pub const MICRO_MS: u32 = 120;

/// `160` ms - active-indicator leading-edge glide.
pub const LEAD_MS: u32 = 160;

/// `180` ms - standard spatial transition and popover reveal.
pub const SPATIAL_MS: u32 = 180;

/// `200` ms - width and fold morph.
pub const MORPH_MS: u32 = 200;

/// `215` ms - active-indicator trailing-edge glide.
pub const TRAIL_MS: u32 = 215;

/// `320` ms - rolling tabular count updates.
pub const COUNT_MS: u32 = 320;

/// `100` ms - honesty-line delay before showing a calm shimmer or work cue.
pub const SHIMMER_DELAY_MS: u32 = 100;

/// `0.975` - tactile press scale factor for interactive controls.
pub const PRESS_SCALE: f32 = 0.975;

/// `0.12` s - the value a framework adapter writes into a global
/// animation-duration field, matching [`MICRO_MS`] and staying inside
/// [`SPATIAL_MS`] and under egui's stock `0.2` s value.
///
/// Seconds, not milliseconds, because that is the unit such fields use.
pub const ANIMATION_TIME: f32 = 0.12;

/// Fast-out cubic deceleration curve (`1 - (1 - t)^3`, clamped to `0.0..=1.0`),
/// a gentler immediate-mode desktop counterpart to [`EASE_OUT_CSS`].
#[must_use]
pub fn ease_out_cubic(t: f32) -> f32 {
    if t.is_nan() || t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let inv = 1.0 - t;
    1.0 - inv * inv * inv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_global_animation_time_sits_inside_the_spatial_budget() {
        assert!(
            ANIMATION_TIME * 1000.0 <= SPATIAL_MS as f32,
            "the value adapters set must not exceed the spatial tier"
        );
        assert_eq!((ANIMATION_TIME * 1000.0).round() as u32, MICRO_MS);
    }

    #[test]
    fn motion_tiers_match_the_settled_grammar() {
        assert_eq!(EASE_OUT_CSS, "cubic-bezier(0.22, 1, 0.36, 1)");
        assert_eq!(SHIMMER_DELAY_MS, 100);
        assert_eq!(MICRO_MS, 120);
        assert_eq!(LEAD_MS, 160);
        assert_eq!(SPATIAL_MS, 180);
        assert_eq!(MORPH_MS, 200);
        assert_eq!(TRAIL_MS, 215);
        assert_eq!(COUNT_MS, 320);
        assert_eq!(PRESS_SCALE, 0.975);
        assert_eq!(ANIMATION_TIME, 0.12);
    }

    #[test]
    fn ease_out_cubic_bounds_and_midpoint() {
        assert_eq!(ease_out_cubic(f32::NAN), 0.0);
        assert_eq!(ease_out_cubic(-0.5), 0.0);
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert!((ease_out_cubic(0.5) - 0.875).abs() < 1e-6);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert_eq!(ease_out_cubic(1.5), 1.0);
    }
}
