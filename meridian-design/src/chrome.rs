//! Chrome tokens — the surfaces, hairlines, and ink around the data
//! (Crisp Studio values, ADR 0004 / ADR 0007 2027-01-02 update, aligned with
//! the generated cool-neutral gray and Cobalt scales). Two deliberately
//! separate groups:
//!
//! - **ink** reaches the Vello scene and therefore rendered PNGs — changing
//!   it is a sanctioned example-PNG re-baseline event.
//! - **overlay** is app-side (egui) quads that never enter the Vello scene —
//!   safe to change with PNGs byte-identical.

use crate::colour::Rgba;

/// Colours that reach the rendered chart itself.
pub struct InkTokens {
    /// Chart surface (the plot background).
    pub surface: Rgba,
    /// Page plane behind the chart surface.
    pub page: Rgba,
    /// Titles, primary labels.
    pub ink_primary: Rgba,
    /// Secondary labels, legend text.
    pub ink_secondary: Rgba,
    /// Axis tick labels, muted annotations.
    pub ink_muted: Rgba,
    /// Gridline hairline.
    pub gridline: Rgba,
    /// Axis baseline / domain line.
    pub baseline: Rgba,
    /// Interactive emphasis inside the chart (hover crosshair, committed brush
    /// selection band; the in-progress drag uses [`OverlayTokens::brush_fill`]
    /// and [`OverlayTokens::brush_border`]).
    pub focus: Rgba,
}

pub const INK_LIGHT: InkTokens = InkTokens {
    surface: Rgba::from_u8(0xff, 0xff, 0xff, 0xff),
    page: Rgba::from_u8(0xff, 0xff, 0xff, 0xff),
    ink_primary: Rgba::from_u8(0x0f, 0x17, 0x2a, 0xff),
    ink_secondary: Rgba::from_u8(0x47, 0x55, 0x69, 0xff),
    ink_muted: Rgba::from_u8(0x7e, 0x84, 0x8b, 0xff),
    gridline: Rgba::from_u8(0xee, 0xf0, 0xf3, 0xff),
    baseline: Rgba::from_u8(0xd6, 0xda, 0xdf, 0xff),
    focus: Rgba::from_u8(0x25, 0x63, 0xeb, 0xff),
};

pub const INK_DARK: InkTokens = InkTokens {
    surface: Rgba::from_u8(0x17, 0x1a, 0x21, 0xff),
    page: Rgba::from_u8(0x11, 0x13, 0x17, 0xff),
    ink_primary: Rgba::from_u8(0xf3, 0xf4, 0xf6, 0xff),
    ink_secondary: Rgba::from_u8(0xa1, 0xa7, 0xb3, 0xff),
    ink_muted: Rgba::from_u8(0x69, 0x6f, 0x75, 0xff),
    gridline: Rgba::from_u8(0x21, 0x23, 0x25, 0xff),
    baseline: Rgba::from_u8(0x37, 0x3a, 0x3e, 0xff),
    focus: Rgba::from_u8(0x60, 0xa5, 0xfa, 0xff),
};

/// App-side (egui) interaction quads (never in the Vello scene).
///
/// `brush_fill` and `brush_border` are neutral transient inks for the
/// in-progress drag rectangle while the pointer is down. A committed selection
/// band belongs in the rendered chart scene in [`InkTokens::focus`] so the two
/// treatments stay distinct by hue.
pub struct OverlayTokens {
    /// In-progress brush drag interior wash; committed selections use
    /// [`InkTokens::focus`] in the chart scene.
    pub brush_fill: Rgba,
    /// In-progress brush drag border; committed selections use
    /// [`InkTokens::focus`] in the chart scene.
    pub brush_border: Rgba,
    /// Keyboard focus ring.
    pub focus_ring: Rgba,
}

pub const OVERLAY_LIGHT: OverlayTokens = OverlayTokens {
    brush_fill: Rgba::from_u8(0x0f, 0x17, 0x2a, 0x1a),
    brush_border: Rgba::from_u8(0x47, 0x55, 0x69, 0x99),
    focus_ring: Rgba::from_u8(0x25, 0x63, 0xeb, 0xff),
};

pub const OVERLAY_DARK: OverlayTokens = OverlayTokens {
    brush_fill: Rgba::from_u8(0xf3, 0xf4, 0xf6, 0x1a),
    brush_border: Rgba::from_u8(0xa1, 0xa7, 0xb3, 0x99),
    focus_ring: Rgba::from_u8(0x60, 0xa5, 0xfa, 0xff),
};
