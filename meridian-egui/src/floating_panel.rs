//! The floating panel: a lifted chrome rail over the flush working canvas.
//!
//! Under Crisp Studio, sidebars, Protocol spines, and inspector rails float
//! above the working plane on `surfaces.sidebar` with the `14px`
//! (`radius::FLOATING_PANEL`) corner, `0.5px` surface ring, diffused
//! `Elevation::FloatingPanel` shadow, and `12px` (`spacing::FLOATING_INSET`)
//! outer breathing room. Docked centre panes stay flush on `surfaces.app`;
//! this container is strictly for lifted chrome rails.

use egui::{CornerRadius, Frame, Margin, Stroke};
use meridian_design::{elevation, semantic};

use crate::theme::{shadow_from_design, to_color32};
use crate::MeridianUi;

/// Configuration for a [`floating_panel`] container.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct FloatingPanel {
    outer_inset: bool,
    inner_padding: bool,
}

impl Default for FloatingPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl FloatingPanel {
    /// A lifted sidebar panel with `FLOATING_INSET` outer breathing room and
    /// `PANEL_PADDING` inside the card.
    pub const fn new() -> Self {
        Self {
            outer_inset: true,
            inner_padding: true,
        }
    }

    /// Control whether `FLOATING_INSET` (`12px`) outer margin is applied around
    /// the panel. Pass `false` when the host layout already positioned the
    /// floating panel rect.
    pub const fn outer_inset(mut self, inset: bool) -> Self {
        self.outer_inset = inset;
        self
    }

    /// Remove inner panel padding so edge-to-edge rails (such as a list of
    /// vertical tabs or step rows) run flush to the rounded frame.
    pub const fn flush(mut self) -> Self {
        self.inner_padding = false;
        self
    }
}

/// What [`floating_panel`] hands back.
pub struct FloatingPanelResponse<R> {
    /// The panel card's response, carrying its painted rect.
    pub response: egui::Response,
    /// What the body closure returned.
    pub inner: R,
}

/// Draw a lifted floating chrome rail around `body` using `surfaces.sidebar`,
/// `radius::FLOATING_PANEL` (`14px`), the `0.5px` surface ring, and
/// `Elevation::FloatingPanel`'s diffused shadow.
pub fn floating_panel<R>(
    ui: &mut egui::Ui,
    panel: FloatingPanel,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> FloatingPanelResponse<R> {
    let t = ui.tokens();
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let elev = elevation::floating_panel(dark);

    let outer = if panel.outer_inset {
        Margin::same(t.floating_inset.round() as i8)
    } else {
        Margin::ZERO
    };
    let inner = if panel.inner_padding {
        Margin::same(t.panel_padding.round() as i8)
    } else {
        Margin::ZERO
    };

    let frame = Frame::new()
        .fill(to_color32(sem.surfaces.sidebar))
        .stroke(Stroke::new(elevation::SURFACE_RING, to_color32(elev.ring)))
        .corner_radius(CornerRadius::same(t.radius_floating_panel.round() as u8))
        .shadow(shadow_from_design(elev.drop))
        .outer_margin(outer)
        .inner_margin(inner);

    let shown = frame.show(ui, body);
    FloatingPanelResponse {
        response: shown.response,
        inner: shown.inner,
    }
}
