//! Elevation - warm surface rings and diffused shadows.
//!
//! `guidelines/chrome.md` (ADR 0013):
//!
//! - Flat surfaces on the working plane (`Elevation::Flat`: data-grid rows,
//!   table cells, full-width bands, viewport-docked sheets) cast nothing and
//!   wear no surface ring.
//! - Distinct cards, sheets, interactive controls, overlays, and modals pair a
//!   whisper-thin `0.5 px` warm surface ring ([`SURFACE_RING`], separate from
//!   the `1 px` [`crate::control::HAIRLINE`] used for grid rules, dividers,
//!   field underlines, and distribution bars) with diffused elevation shadows.
//! - In light mode every ring and drop shadow uses the primary ink
//!   ([`INK_LIGHT`]) at low alpha. In dark mode the warm ring uses
//!   [`INK_DARK`] at subtle alpha (`0.11` to `0.18`) while drop shadows use
//!   true black, because a warm grey over a dark plane lightens rather than
//!   shades it.

use crate::chrome::{INK_DARK, INK_LIGHT};
use crate::colour::Rgba;

/// True black - the only paint that dims a dark plane, since every Meridian
/// grey is warm and a warm grey laid over a dark plane lightens it rather
/// than shading it. Named rather than spelled inline: a raw hex in new code
/// is the drift this crate exists to remove.
const BLACK: Rgba = Rgba::from_u8(0x00, 0x00, 0x00, 0xff);

/// `0.5` - the warm surface ring width worn by cards, sheets, controls,
/// overlays, and modals (`guidelines/chrome.md`, ADR 0013). Separate from
/// [`crate::control::HAIRLINE`] (`1.0`), which stays `1 px` for grid rules,
/// dividers, field underlines, and distribution bars.
pub const SURFACE_RING: f32 = 0.5;

/// One drop-shadow or surface-ring layer, framework-neutral: offsets, blur,
/// and spread in logical pixels, colour as straight-alpha sRGB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub colour: Rgba,
}

/// Complete surface elevation for one plane or control state: the separate
/// warm hairline ring and primary diffused drop shadow used by immediate-mode
/// renderers (`egui`), plus the multi-layer CSS `box-shadow` stack emitted by
/// `tokens_css`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceElevation {
    /// Warm surface ring colour drawn at [`SURFACE_RING`] (`0.5 px`).
    pub ring: Rgba,
    /// Primary diffused drop shadow for immediate-mode renderers.
    pub drop: Shadow,
    /// Ordered CSS `box-shadow` layers (0.5 px ring layer + diffused drops).
    pub css_layers: &'static [Shadow],
}

const fn ring_layer(colour: Rgba) -> Shadow {
    Shadow {
        x: 0.0,
        y: 0.0,
        blur: 0.0,
        spread: SURFACE_RING,
        colour,
    }
}

const CARD_LIGHT_LAYERS: [Shadow; 3] = [
    ring_layer(INK_LIGHT.ink_primary.with_alpha_u8(23)),
    Shadow {
        x: 0.0,
        y: 1.0,
        blur: 1.0,
        spread: -1.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(28),
    },
    Shadow {
        x: 0.0,
        y: 2.0,
        blur: 4.0,
        spread: 0.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(13),
    },
];

const CARD_DARK_LAYERS: [Shadow; 2] = [
    ring_layer(INK_DARK.ink_primary.with_alpha_u8(28)),
    Shadow {
        x: 0.0,
        y: 1.0,
        blur: 2.0,
        spread: 0.0,
        colour: BLACK.with_alpha_u8(112),
    },
];

const CARD_HOVER_LIGHT_LAYERS: [Shadow; 3] = [
    ring_layer(INK_LIGHT.ink_primary.with_alpha_u8(36)),
    Shadow {
        x: 0.0,
        y: 4.0,
        blur: 10.0,
        spread: -2.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(28),
    },
    Shadow {
        x: 0.0,
        y: 1.0,
        blur: 2.0,
        spread: 0.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(13),
    },
];

const CARD_HOVER_DARK_LAYERS: [Shadow; 2] = [
    ring_layer(INK_DARK.ink_primary.with_alpha_u8(43)),
    Shadow {
        x: 0.0,
        y: 3.0,
        blur: 8.0,
        spread: 0.0,
        colour: BLACK.with_alpha_u8(133),
    },
];

const CONTROL_LIGHT_LAYERS: [Shadow; 3] = [
    ring_layer(INK_LIGHT.ink_primary.with_alpha_u8(26)),
    Shadow {
        x: 0.0,
        y: 1.0,
        blur: 1.0,
        spread: -1.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(23),
    },
    Shadow {
        x: 0.0,
        y: 1.0,
        blur: 2.0,
        spread: 0.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(10),
    },
];

const CONTROL_DARK_LAYERS: [Shadow; 2] = [
    ring_layer(INK_DARK.ink_primary.with_alpha_u8(28)),
    Shadow {
        x: 0.0,
        y: 1.0,
        blur: 2.0,
        spread: 0.0,
        colour: BLACK.with_alpha_u8(102),
    },
];

const CONTROL_HOVER_LIGHT_LAYERS: [Shadow; 2] = [
    ring_layer(INK_LIGHT.ink_primary.with_alpha_u8(41)),
    Shadow {
        x: 0.0,
        y: 2.0,
        blur: 4.0,
        spread: 0.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(20),
    },
];

const CONTROL_HOVER_DARK_LAYERS: [Shadow; 2] = [
    ring_layer(INK_DARK.ink_primary.with_alpha_u8(46)),
    Shadow {
        x: 0.0,
        y: 1.0,
        blur: 3.0,
        spread: 0.0,
        colour: BLACK.with_alpha_u8(117),
    },
];

const FLOATING_PANEL_LIGHT_LAYERS: [Shadow; 2] = [
    ring_layer(INK_LIGHT.ink_primary.with_alpha_u8(20)),
    Shadow {
        x: 0.0,
        y: 4.0,
        blur: 16.0,
        spread: 0.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(15),
    },
];

const FLOATING_PANEL_DARK_LAYERS: [Shadow; 2] = [
    ring_layer(INK_DARK.ink_primary.with_alpha_u8(28)),
    Shadow {
        x: 0.0,
        y: 6.0,
        blur: 24.0,
        spread: 0.0,
        colour: BLACK.with_alpha_u8(115),
    },
];

const OVERLAY_LIGHT_LAYERS: [Shadow; 3] = [
    ring_layer(INK_LIGHT.ink_primary.with_alpha_u8(28)),
    Shadow {
        x: 0.0,
        y: 12.0,
        blur: 32.0,
        spread: -8.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(43),
    },
    Shadow {
        x: 0.0,
        y: 2.0,
        blur: 6.0,
        spread: -2.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(15),
    },
];

const OVERLAY_DARK_LAYERS: [Shadow; 2] = [
    ring_layer(INK_DARK.ink_primary.with_alpha_u8(36)),
    Shadow {
        x: 0.0,
        y: 12.0,
        blur: 32.0,
        spread: -8.0,
        colour: BLACK.with_alpha_u8(163),
    },
];

const MODAL_LIGHT_LAYERS: [Shadow; 3] = [
    ring_layer(INK_LIGHT.ink_primary.with_alpha_u8(31)),
    Shadow {
        x: 0.0,
        y: 24.0,
        blur: 52.0,
        spread: -12.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(61),
    },
    Shadow {
        x: 0.0,
        y: 4.0,
        blur: 12.0,
        spread: -2.0,
        colour: INK_LIGHT.ink_primary.with_alpha_u8(20),
    },
];

const MODAL_DARK_LAYERS: [Shadow; 2] = [
    ring_layer(INK_DARK.ink_primary.with_alpha_u8(41)),
    Shadow {
        x: 0.0,
        y: 24.0,
        blur: 56.0,
        spread: -12.0,
        colour: BLACK.with_alpha_u8(189),
    },
];

/// Card or sheet elevation at rest (`--m-shadow-card`, `Elevation::Raised`).
pub const fn card(dark: bool) -> SurfaceElevation {
    if dark {
        SurfaceElevation {
            ring: CARD_DARK_LAYERS[0].colour,
            drop: CARD_DARK_LAYERS[1],
            css_layers: &CARD_DARK_LAYERS,
        }
    } else {
        SurfaceElevation {
            ring: CARD_LIGHT_LAYERS[0].colour,
            drop: CARD_LIGHT_LAYERS[2],
            css_layers: &CARD_LIGHT_LAYERS,
        }
    }
}

/// Card or sheet elevation on hover (`--m-shadow-card-hover`).
pub const fn card_hover(dark: bool) -> SurfaceElevation {
    if dark {
        SurfaceElevation {
            ring: CARD_HOVER_DARK_LAYERS[0].colour,
            drop: CARD_HOVER_DARK_LAYERS[1],
            css_layers: &CARD_HOVER_DARK_LAYERS,
        }
    } else {
        SurfaceElevation {
            ring: CARD_HOVER_LIGHT_LAYERS[0].colour,
            drop: Shadow {
                x: 0.0,
                y: 4.0,
                blur: 10.0,
                spread: 0.0,
                colour: INK_LIGHT.ink_primary.with_alpha_u8(28),
            },
            css_layers: &CARD_HOVER_LIGHT_LAYERS,
        }
    }
}

/// Interactive chrome control elevation at rest (`--m-shadow-control`).
pub const fn control(dark: bool) -> SurfaceElevation {
    if dark {
        SurfaceElevation {
            ring: CONTROL_DARK_LAYERS[0].colour,
            drop: CONTROL_DARK_LAYERS[1],
            css_layers: &CONTROL_DARK_LAYERS,
        }
    } else {
        SurfaceElevation {
            ring: CONTROL_LIGHT_LAYERS[0].colour,
            drop: Shadow {
                x: 0.0,
                y: 1.0,
                blur: 2.0,
                spread: 0.0,
                colour: INK_LIGHT.ink_primary.with_alpha_u8(23),
            },
            css_layers: &CONTROL_LIGHT_LAYERS,
        }
    }
}

/// Interactive chrome control elevation on hover (`--m-shadow-control-hover`).
pub const fn control_hover(dark: bool) -> SurfaceElevation {
    if dark {
        SurfaceElevation {
            ring: CONTROL_HOVER_DARK_LAYERS[0].colour,
            drop: CONTROL_HOVER_DARK_LAYERS[1],
            css_layers: &CONTROL_HOVER_DARK_LAYERS,
        }
    } else {
        SurfaceElevation {
            ring: CONTROL_HOVER_LIGHT_LAYERS[0].colour,
            drop: Shadow {
                x: 0.0,
                y: 2.0,
                blur: 4.0,
                spread: 0.0,
                colour: INK_LIGHT.ink_primary.with_alpha_u8(28),
            },
            css_layers: &CONTROL_HOVER_LIGHT_LAYERS,
        }
    }
}

/// Lifted floating chrome rail elevation (`--m-shadow-floating-panel`,
/// `Elevation::FloatingPanel`): `0 4px 16px` light / `0 6px 24px` dark paired
/// with the `0.5 px` surface ring.
pub const fn floating_panel(dark: bool) -> SurfaceElevation {
    if dark {
        SurfaceElevation {
            ring: FLOATING_PANEL_DARK_LAYERS[0].colour,
            drop: FLOATING_PANEL_DARK_LAYERS[1],
            css_layers: &FLOATING_PANEL_DARK_LAYERS,
        }
    } else {
        SurfaceElevation {
            ring: FLOATING_PANEL_LIGHT_LAYERS[0].colour,
            drop: FLOATING_PANEL_LIGHT_LAYERS[1],
            css_layers: &FLOATING_PANEL_LIGHT_LAYERS,
        }
    }
}

/// Floating overlay elevation (`--m-shadow-overlay`, `Elevation::Overlay`).
pub const fn overlay(dark: bool) -> SurfaceElevation {
    if dark {
        SurfaceElevation {
            ring: OVERLAY_DARK_LAYERS[0].colour,
            drop: Shadow {
                x: 0.0,
                y: 10.0,
                blur: 28.0,
                spread: 0.0,
                colour: BLACK.with_alpha_u8(163),
            },
            css_layers: &OVERLAY_DARK_LAYERS,
        }
    } else {
        SurfaceElevation {
            ring: OVERLAY_LIGHT_LAYERS[0].colour,
            drop: Shadow {
                x: 0.0,
                y: 10.0,
                blur: 28.0,
                spread: 0.0,
                colour: INK_LIGHT.ink_primary.with_alpha_u8(43),
            },
            css_layers: &OVERLAY_LIGHT_LAYERS,
        }
    }
}

/// Floating modal or dialog elevation (`--m-shadow-modal`, `Elevation::Modal`).
pub const fn modal(dark: bool) -> SurfaceElevation {
    if dark {
        SurfaceElevation {
            ring: MODAL_DARK_LAYERS[0].colour,
            drop: Shadow {
                x: 0.0,
                y: 18.0,
                blur: 44.0,
                spread: 0.0,
                colour: BLACK.with_alpha_u8(189),
            },
            css_layers: &MODAL_DARK_LAYERS,
        }
    } else {
        SurfaceElevation {
            ring: MODAL_LIGHT_LAYERS[0].colour,
            drop: Shadow {
                x: 0.0,
                y: 18.0,
                blur: 44.0,
                spread: 0.0,
                colour: INK_LIGHT.ink_primary.with_alpha_u8(56),
            },
            css_layers: &MODAL_LIGHT_LAYERS,
        }
    }
}

/// Where a surface sits relative to the working plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elevation {
    /// Flush with the plane: the app background, data-grid rows, table cells,
    /// full-width bands, and viewport-docked sheets. No surface ring, no shadow.
    Flat,
    /// On the plane as a distinct card or sheet: `0.5 px` surface ring
    /// plus subtle diffused lift.
    Raised,
    /// Lifted floating chrome rail (Welcome sidebar, Protocol spine, Inspector):
    /// `0.5 px` surface ring plus soft wide lift over the working canvas.
    FloatingPanel,
    /// Above the plane and temporary: menus, popovers, tooltips, dropdowns.
    Overlay,
    /// Above everything, with a scrim beneath it: modals, dialogs, floating sheets.
    Modal,
}

impl Elevation {
    /// Full elevation specification (surface ring, primary drop, and CSS stack),
    /// or `None` for [`Self::Flat`].
    pub const fn style(self, dark: bool) -> Option<SurfaceElevation> {
        match self {
            Self::Flat => None,
            Self::Raised => Some(card(dark)),
            Self::FloatingPanel => Some(floating_panel(dark)),
            Self::Overlay => Some(overlay(dark)),
            Self::Modal => Some(modal(dark)),
        }
    }

    /// Primary diffused drop shadow for immediate-mode renderers, or `None`
    /// for [`Self::Flat`].
    pub const fn shadow(self, dark: bool) -> Option<Shadow> {
        match self.style(dark) {
            Some(s) => Some(s.drop),
            None => None,
        }
    }

    /// Warm `0.5 px` surface ring colour, or `None` for [`Self::Flat`].
    pub const fn ring(self, dark: bool) -> Option<Rgba> {
        match self.style(dark) {
            Some(s) => Some(s.ring),
            None => None,
        }
    }

    /// CSS `box-shadow` layers for this plane (empty for [`Self::Flat`]).
    pub const fn css_layers(self, dark: bool) -> &'static [Shadow] {
        match self.style(dark) {
            Some(s) => s.css_layers,
            None => &[],
        }
    }

    /// Whether this elevation wears a surface ring. Everything except the flat
    /// working plane does.
    pub const fn hairline(self) -> bool {
        !matches!(self, Self::Flat)
    }

    /// Whether a scrim dims what is behind. Modals only - an overlay that
    /// dims the app is a modal wearing an overlay's clothes.
    pub const fn scrim(self) -> bool {
        matches!(self, Self::Modal)
    }
}

/// Every elevation, in plane order.
pub const ELEVATIONS: [Elevation; 5] = [
    Elevation::Flat,
    Elevation::Raised,
    Elevation::FloatingPanel,
    Elevation::Overlay,
    Elevation::Modal,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_surfaces_cast_nothing_and_lifted_surfaces_cast_diffused_elevation() {
        for dark in [false, true] {
            assert!(Elevation::Flat.shadow(dark).is_none());
            assert!(Elevation::Flat.ring(dark).is_none());
            assert!(Elevation::Flat.css_layers(dark).is_empty());
            assert!(Elevation::Raised.shadow(dark).is_some());
            assert!(Elevation::FloatingPanel.shadow(dark).is_some());
            assert!(Elevation::Overlay.shadow(dark).is_some());
            assert!(Elevation::Modal.shadow(dark).is_some());
        }
    }

    /// The settled diffused shadows, pinned for floating panels, overlays, and modals.
    #[test]
    fn lifted_surfaces_cast_diffused_shadows_with_half_pixel_rings() {
        assert_eq!(SURFACE_RING, 0.5);
        for dark in [false, true] {
            let raised = Elevation::Raised.shadow(dark).unwrap();
            let floating = Elevation::FloatingPanel.shadow(dark).unwrap();
            let overlay_sh = Elevation::Overlay.shadow(dark).unwrap();
            let modal_sh = Elevation::Modal.shadow(dark).unwrap();
            assert_eq!(floating.x, 0.0);
            assert_eq!(floating.y, if dark { 6.0 } else { 4.0 });
            assert_eq!(floating.blur, if dark { 24.0 } else { 16.0 });
            assert_eq!(overlay_sh.x, 0.0);
            assert_eq!(overlay_sh.y, 10.0);
            assert_eq!(overlay_sh.blur, 28.0);
            assert_eq!(modal_sh.x, 0.0);
            assert_eq!(modal_sh.y, 18.0);
            assert_eq!(modal_sh.blur, 44.0);
            assert!(raised.blur > 0.0);
            assert!(floating.blur > raised.blur);
            assert!(overlay_sh.blur > floating.blur);
            assert!(modal_sh.blur > overlay_sh.blur);

            for s in [
                card(dark),
                card_hover(dark),
                control(dark),
                control_hover(dark),
                floating_panel(dark),
                overlay(dark),
                modal(dark),
            ] {
                assert_eq!(s.css_layers[0].spread, SURFACE_RING);
                assert_eq!(s.css_layers[0].blur, 0.0);
                assert!(s.css_layers.len() >= 2);
                assert!(s.drop.blur > 0.0);
            }
        }
    }

    /// A modal sits above an overlay, so it casts further, softer, and darker.
    #[test]
    fn a_modal_casts_further_and_darker_than_an_overlay() {
        for dark in [false, true] {
            let o = Elevation::Overlay.shadow(dark).unwrap();
            let m = Elevation::Modal.shadow(dark).unwrap();
            assert!(m.y > o.y);
            assert!(m.blur > o.blur);
            assert!(m.colour.a > o.colour.a);
        }
    }

    /// The anchor gate: drop shadow paint is the chrome primary ink (light) or
    /// black (dark), and surface rings are primary ink in each mode, never a
    /// restated hex.
    #[test]
    fn shadow_paint_is_an_anchor_not_a_literal() {
        for (name, light, dark) in [
            ("card", card(false), card(true)),
            ("card_hover", card_hover(false), card_hover(true)),
            ("control", control(false), control(true)),
            ("control_hover", control_hover(false), control_hover(true)),
            (
                "floating_panel",
                floating_panel(false),
                floating_panel(true),
            ),
            ("overlay", overlay(false), overlay(true)),
            ("modal", modal(false), modal(true)),
        ] {
            assert!(
                light.ring.same_paint(&INK_LIGHT.ink_primary),
                "{name} light ring drifted off primary ink"
            );
            assert!(
                dark.ring.same_paint(&INK_DARK.ink_primary),
                "{name} dark ring drifted off dark primary ink"
            );
            assert!(
                light.drop.colour.same_paint(&INK_LIGHT.ink_primary),
                "{name} light drop drifted off primary ink"
            );
            assert!(
                dark.drop.colour.same_paint(&BLACK),
                "{name} dark drop must be black"
            );
            assert!(light.ring.a < 1.0 && dark.ring.a < 1.0);
            assert!(light.drop.colour.a < 1.0 && dark.drop.colour.a < 1.0);
            for layer in &light.css_layers[1..] {
                assert!(layer.colour.same_paint(&INK_LIGHT.ink_primary));
            }
            for layer in &dark.css_layers[1..] {
                assert!(layer.colour.same_paint(&BLACK));
            }
        }
    }

    #[test]
    fn only_the_modal_dims_the_app() {
        assert!(!Elevation::Flat.hairline());
        assert!(Elevation::Raised.hairline());
        assert!(Elevation::FloatingPanel.hairline());
        assert!(!Elevation::FloatingPanel.scrim());
        assert!(!Elevation::Overlay.scrim());
        assert!(Elevation::Modal.scrim());
    }
}
