//! Type ramp (ADR 0005, gate resolved 2026-07-16). The Phase 2 render test —
//! side-by-side 11px `tnum` tables in a real Brightfield window — FAILED for
//! Geist (Inter read better at 11px; harness: brightfield branch
//! `design/0002-font-gate`, evidence `validation/font-gate-2026-07-16.png`).
//! The named fallback locked in. Sizes are logical pixels.

/// The UI sans. Embed the upstream rsms builds, never a stripped webfont
/// build.
pub const SANS_FAMILY: &str = "Inter";

/// The data/code mono — editor, table cells, tick labels. JetBrains Mono
/// ships coding ligatures ON by default (`calt`) — Meridian turns them off
/// on every data/editor surface via [`CALT_OFF`].
pub const MONO_FAMILY: &str = "JetBrains Mono";

/// Brand display face — marketing/web display surfaces ONLY, never inside
/// the apps (ADR 0005).
pub const DISPLAY_FAMILY: &str = "Anybody";

/// Dense-by-default UI base size (the Rill posture: 12px body).
pub const UI_SIZE: f32 = 12.0;

/// Chart axis/tick labels sit one step below UI body.
pub const CHART_LABEL_SIZE: f32 = 11.0;

/// `24` — a claim: a sentence that is the point of the whole screen, such as a
/// dashboard's title. One on a screen, in place of [`TITLE_SIZE`].
pub const CLAIM_SIZE: f32 = 24.0;

/// `18` — the screen's title, readable from a step back. Half as large again as
/// [`UI_SIZE`], and one on a screen.
pub const TITLE_SIZE: f32 = 18.0;

/// `13` — the title of a sheet or card beside the one that leads. Weight does
/// the work, so it does not compete with [`TITLE_SIZE`].
pub const CARD_TITLE_SIZE: f32 = 13.0;

/// `600` — SemiBold, the weight of all three titles.
pub const TITLE_WEIGHT: u16 = 600;

/// `11` — the size of a section label, the small heading over a group.
pub const LABEL_SIZE: f32 = 11.0;

/// `0.06` — the letter-spacing of a section label, in em.
pub const LABEL_TRACKING_EM: f32 = 0.06;

/// Whether a section label is set in capitals.
pub const LABEL_UPPERCASE: bool = true;

/// An OpenType feature setting as a tag + value, so it maps to CSS
/// `font-feature-settings` and any OpenType-aware shaper alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontFeature {
    pub tag: [u8; 4],
    pub value: u16,
}

/// Tabular figures — mandatory wherever numbers align (tables, axis ticks),
/// applied at table scope, not globally.
pub const TNUM: FontFeature = FontFeature {
    tag: *b"tnum",
    value: 1,
};

/// Slashed zero — on wherever `TNUM` is on (0/O disambiguation at 11px).
pub const ZERO: FontFeature = FontFeature {
    tag: *b"zero",
    value: 1,
};

/// Ligatures off — REQUIRED alongside `MONO_FAMILY` (JetBrains Mono defaults
/// its coding ligatures on; `=>` must read as two glyphs in data surfaces).
pub const CALT_OFF: FontFeature = FontFeature {
    tag: *b"calt",
    value: 0,
};
