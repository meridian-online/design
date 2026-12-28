//! The one modal chrome.
//!
//! The audit behind ADR 0011 found one conceptual modal card re-declared with
//! widths, max-heights, paddings and escape hints that agreed with nothing.
//! This module is the single copy: [`overlay_frame`] draws the card chrome
//! (surface, rule, panel radius, modal shadow, title row, keystroke hint
//! footer) around any body, and [`ModalLayer`] floats that card over a
//! token-scrim backdrop with escape / click-outside dismissal.
//!
//! Width is a rung of the modal-width scale ([`ModalWidth`]) resolved through
//! `ui.tokens()` — there is no pixel parameter, so an arbitrary width cannot
//! be introduced from a call site. Narrow and default modals are
//! content-driven in height, capped so the card always keeps the largest
//! ladder gap of breathing room against the screen edge: the title row, the
//! body and the hint footer each measure themselves, and the footer is
//! allocated as a row of its chips' own height rather than taking the column
//! left below the body. A [`ModalWidth::Sheet`] modal is sized to the viewport
//! within the sheet bounds (`modal_width_default`..`modal_width_sheet_max` by
//! `modal_height_sheet_min`..`modal_height_sheet_max`), reserving room for any
//! hint footer so a body filling `available_height()` stays inside the card.
//!
//! **That claim reaches exactly as far as the body's own measurement.** The
//! body is drawn before the footer, so a body that takes the height it is
//! offered rather than the height it needs — an `egui::ScrollArea` with
//! `auto_shrink[1] == false`, say — fills the card to the cap and leaves the
//! hint row nothing. The chrome cannot correct that from here; a body inside
//! this card asks for what it needs.
//!
//! The escape/enter affordances are part of the chrome, not the body: every
//! modal states them the same way (keycap chip + muted verb, right-aligned in
//! the footer), so "how do I leave this?" never varies by surface again.

use std::hash::Hash;

use egui::{Align, Layout, RichText};
use meridian_design::{elevation, semantic};

use crate::key_chip::{chip_height, key_chip};
use crate::motion::motion_settings;
use crate::theme::to_color32;
use crate::tokens::Tokens;
use crate::MeridianUi;

/// A rung of the modal-width scale: narrow, default, or a viewport-sized sheet
/// (see the token crate's spacing module).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalWidth {
    /// Confirmations, single-field prompts.
    Narrow,
    /// Forms, pickers, detail cards.
    #[default]
    Default,
    /// Viewport-sized sheet for multi-column browsers and wide workspaces.
    Sheet,
}

impl ModalWidth {
    /// The rung's card width in logical pixels, resolved from the shared
    /// tokens. For [`ModalWidth::Sheet`], returns its maximum width
    /// (`tokens.modal_width_sheet_max`); use [`ModalWidth::width_for`] to
    /// resolve a sheet against a specific viewport width.
    #[must_use]
    pub fn px(self, tokens: &Tokens) -> f32 {
        match self {
            ModalWidth::Narrow => tokens.modal_width_narrow,
            ModalWidth::Default => tokens.modal_width_default,
            ModalWidth::Sheet => tokens.modal_width_sheet_max,
        }
    }

    /// The rung's outer card width in logical pixels for a viewport of width
    /// `viewport_width`. Narrow and default are fixed; a sheet fills the
    /// viewport minus `2 * space[9]` breathing room, clamped between
    /// `modal_width_default` and `modal_width_sheet_max`.
    #[must_use]
    pub fn width_for(self, tokens: &Tokens, viewport_width: f32) -> f32 {
        match self {
            ModalWidth::Narrow => tokens.modal_width_narrow,
            ModalWidth::Default => tokens.modal_width_default,
            ModalWidth::Sheet => {
                let room = viewport_width - 2.0 * tokens.space[9];
                room.clamp(tokens.modal_width_default, tokens.modal_width_sheet_max)
            }
        }
    }

    /// The outer card height in logical pixels for a [`ModalWidth::Sheet`]
    /// modal on a viewport of height `viewport_height`: the viewport minus
    /// `2 * space[9]` breathing room, clamped between
    /// `modal_height_sheet_min` and `modal_height_sheet_max`.
    #[must_use]
    pub fn sheet_height_for(tokens: &Tokens, viewport_height: f32) -> f32 {
        let room = viewport_height - 2.0 * tokens.space[9];
        room.clamp(tokens.modal_height_sheet_min, tokens.modal_height_sheet_max)
    }
}

/// What a modal card says about itself: title, width rung, and the
/// keystroke affordance hints in the footer.
///
/// The escape hint defaults to "close" — present unless a caller explicitly
/// removes it, so the inconsistency this chrome retires (three different
/// escape hints, including none) cannot quietly return.
#[derive(Clone, Debug)]
pub struct ModalChrome {
    title: Option<String>,
    width: ModalWidth,
    esc_hint: Option<String>,
    enter_hint: Option<String>,
}

impl Default for ModalChrome {
    fn default() -> Self {
        Self::new()
    }
}

impl ModalChrome {
    /// Default chrome: no title, default width, an "Esc close" hint, no
    /// enter hint.
    #[must_use]
    pub fn new() -> Self {
        Self {
            title: None,
            width: ModalWidth::Default,
            esc_hint: Some("close".to_owned()),
            enter_hint: None,
        }
    }

    /// Set the title row.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Pick a width rung.
    #[must_use]
    pub fn width(mut self, width: ModalWidth) -> Self {
        self.width = width;
        self
    }

    /// Shorthand for the narrow rung.
    #[must_use]
    pub fn narrow(mut self) -> Self {
        self.width = ModalWidth::Narrow;
        self
    }

    /// Shorthand for the viewport-sized sheet rung.
    #[must_use]
    pub fn sheet(mut self) -> Self {
        self.width = ModalWidth::Sheet;
        self
    }

    /// Replace the escape hint's verb ("close", "cancel", …).
    #[must_use]
    pub fn esc_hint(mut self, verb: impl Into<String>) -> Self {
        self.esc_hint = Some(verb.into());
        self
    }

    /// Remove the escape hint (for chrome whose body already narrates its
    /// exits — use sparingly).
    #[must_use]
    pub fn without_esc_hint(mut self) -> Self {
        self.esc_hint = None;
        self
    }

    /// Add an enter hint with its verb ("run", "apply", "jump", …).
    #[must_use]
    pub fn enter_hint(mut self, verb: impl Into<String>) -> Self {
        self.enter_hint = Some(verb.into());
        self
    }
}

/// The card frame itself: overlay surface, a `0.5 px` warm modal surface ring,
/// panel radius (`10 px`), modal padding, and the diffused modal elevation
/// shadow the theme derived from the tokens. In light mode the ring and shadow
/// are the *only* separation an overlay has from the plane below (the surfaces
/// are deliberately equal), so both are always painted.
///
/// Exposed so callers drawing a modal card outside [`ModalLayer`] (such as an
/// inline or standalone sheet view) share the exact frame rather than
/// re-spelling it.
pub fn card_frame(style: &egui::Style, tokens: &Tokens) -> egui::Frame {
    let dark = style.visuals.dark_mode;
    let sem = semantic(dark);
    egui::Frame::new()
        .fill(to_color32(sem.surfaces.overlay))
        .stroke(egui::Stroke::new(
            elevation::SURFACE_RING,
            to_color32(elevation::modal(dark).ring),
        ))
        .corner_radius(tokens.radius_panel)
        .inner_margin(egui::Margin::same(tokens.modal_padding as i8))
        .shadow(style.visuals.window_shadow)
}

/// The overlay card's surface, warm surface ring, and panel corner with no
/// padding and no shadow: what a popover, banner, and toast share so they
/// cannot drift.
pub(crate) fn overlay_surface(style: &egui::Style, tokens: &Tokens) -> egui::Frame {
    let dark = style.visuals.dark_mode;
    let sem = semantic(dark);
    egui::Frame::new()
        .fill(to_color32(sem.surfaces.overlay))
        .stroke(egui::Stroke::new(
            elevation::SURFACE_RING,
            to_color32(elevation::overlay(dark).ring),
        ))
        .corner_radius(tokens.radius_panel)
}

/// One keystroke affordance: keycap chip, then its verb in muted small ink.
/// Laid out right-to-left (the footer's direction), so the verb is added
/// first to land to the chip's right when read left-to-right.
fn hint_pair(ui: &mut egui::Ui, key: &str, verb: &str) {
    let t = ui.tokens();
    let dark = ui.visuals().dark_mode;
    let muted = to_color32(semantic(dark).text.muted);
    ui.label(RichText::new(verb).small().color(muted));
    ui.add_space(t.space[1]);
    key_chip(ui, key);
}

/// The chrome around a body: width, height cap, title row, body, hint
/// footer. Shared by [`overlay_frame`] and [`ModalLayer`] so the two can
/// never drift.
fn chrome_contents<R>(
    ui: &mut egui::Ui,
    chrome: &ModalChrome,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let t = ui.tokens();
    let viewport = ui.ctx().content_rect().size();
    let outer_w = chrome.width.width_for(t, viewport.x);

    let is_sheet = chrome.width == ModalWidth::Sheet;
    if is_sheet {
        // Account for both the modal padding and the surface ring stroke on
        // each edge so the painted sheet card matches `outer_w` × `outer_h`.
        let frame_inset = 2.0 * (t.modal_padding + elevation::SURFACE_RING);
        let outer_h = ModalWidth::sheet_height_for(t, viewport.y);
        ui.set_width((outer_w - frame_inset).max(0.0));
        ui.set_height((outer_h - frame_inset).max(0.0));
    } else {
        ui.set_width((outer_w - 2.0 * t.modal_padding).max(0.0));
        let max_h = viewport.y - 2.0 * t.space[9] - 2.0 * t.modal_padding;
        ui.set_max_height(max_h.max(0.0));
    }

    if let Some(title) = &chrome.title {
        ui.label(RichText::new(title).strong());
        ui.add_space(t.section_gap);
    }

    // In the order the right-to-left row adds them: escape first, so it lands
    // rightmost.
    let hints = [
        chrome.esc_hint.as_deref().map(|verb| ("Esc", verb)),
        chrome.enter_hint.as_deref().map(|verb| ("Enter", verb)),
    ];
    let has_hints = hints.iter().any(Option::is_some);
    let row_height = if has_hints {
        hints
            .iter()
            .flatten()
            .map(|(key, _)| chip_height(ui, key))
            .fold(0.0_f32, f32::max)
    } else {
        0.0
    };

    let ctx = ui.ctx().clone();
    let inner = with_overlay_ground(&ctx, || {
        if is_sheet && has_hints {
            // Reserve the footer's room before handing the sheet's height to the
            // body so a body filling `available_height()` cannot push the hint row
            // off the bottom of the card.
            let body_h =
                (ui.available_height() - t.section_gap - row_height - ui.spacing().item_spacing.y)
                    .max(0.0);
            let size = egui::vec2(ui.available_size_before_wrap().x, body_h);
            ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), body)
                .inner
        } else {
            body(ui)
        }
    });

    if has_hints {
        ui.add_space(t.section_gap);
        // A row of its chips' height, allocated before it is filled. Opening
        // the footer with `with_layout` instead hands the child ui the card's
        // whole remaining column, and a cross-centred horizontal layout claims
        // what it is handed: egui grows each child's frame to
        // `available_rect.height()` (`Layout::next_frame_ignore_wrap`) and
        // folds that frame into the ui's `min_rect`
        // (`Placer::advance_after_rects`). The hint row then reports the
        // leftover height as its own, which takes the card to its cap.
        let row = egui::vec2(ui.available_size_before_wrap().x, row_height);
        ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), |ui| {
            for (i, (key, verb)) in hints.iter().flatten().enumerate() {
                if i > 0 {
                    ui.add_space(t.control_gap);
                }
                hint_pair(ui, key, verb);
            }
        });
    }

    inner
}

/// True while executing inside an overlay-filled card (`ModalLayer::show`,
/// `overlay_frame`, `Popover::show`, `Popover::show_menu`,
/// `NotificationLayer::show`), so rows and quiet controls painted directly on
/// `surfaces.overlay` use `surfaces.overlay_hover` and `surfaces.overlay_active`
/// instead of fills that match dark mode's overlay ground.
pub(crate) fn on_overlay_ground(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(egui::Id::new("meridian_on_overlay_ground"))
            .unwrap_or(false)
    })
}

/// Hover and active/pressed fills for rows and quiet controls on the current
/// ground: `surfaces.overlay_hover` / `surfaces.overlay_active` inside an
/// overlay card, and `rows.hover_background` / `neutral.background.active` on
/// sheets.
pub(crate) fn row_hover_active(
    ctx: &egui::Context,
    dark: bool,
) -> (meridian_design::colour::Rgba, meridian_design::colour::Rgba) {
    let sem = semantic(dark);
    if on_overlay_ground(ctx) {
        (sem.surfaces.overlay_hover, sem.surfaces.overlay_active)
    } else {
        (
            sem.rows.hover_background,
            sem.role(meridian_design::Role::Neutral).background.active,
        )
    }
}

/// Run `f` with [`on_overlay_ground`] set to `true`, restoring the previous
/// value on return.
pub(crate) fn with_overlay_ground<R>(ctx: &egui::Context, f: impl FnOnce() -> R) -> R {
    let key = egui::Id::new("meridian_on_overlay_ground");
    let prev = ctx.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    ctx.data_mut(|d| d.insert_temp(key, true));
    let out = f();
    ctx.data_mut(|d| d.insert_temp(key, prev));
    out
}

/// Draw the modal card chrome inline, wherever the caller already is — no
/// backdrop, no centring. This is the card [`ModalLayer`] floats; it is also
/// usable on its own for docked overlay surfaces that want the same chrome.
pub fn overlay_frame<R>(
    ui: &mut egui::Ui,
    chrome: &ModalChrome,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let frame = card_frame(ui.style(), ui.tokens());
    frame.show(ui, |ui| chrome_contents(ui, chrome, body)).inner
}

/// What [`ModalLayer::show`] hands back.
pub struct ModalLayerResponse<R> {
    /// The body closure's return value.
    pub inner: R,
    /// The user asked to leave: escape was pressed (and not already consumed
    /// by the body — a [`crate::Picker`] inside the modal consumes it first
    /// and reports its own dismissal), or the backdrop was clicked. The
    /// caller stops showing the modal in response; the layer holds no
    /// open/closed state of its own.
    pub dismissed: bool,
}

/// The floating modal plane: token-scrim backdrop, centred [`overlay_frame`]
/// card, escape / click-outside dismissal.
///
/// Stateless by design — in immediate mode "a modal is open" is the caller's
/// state (it either calls [`ModalLayer::show`] this frame or it does not),
/// and *which* modals exist is application information architecture that
/// stays host-side (ADR 0011). This layer owns only the chrome.
pub struct ModalLayer;

impl ModalLayer {
    /// Show a modal this frame: scrim, centred card with `chrome`, `body`
    /// inside it. `id_salt` distinguishes concurrent modals (egui stacks
    /// them; escape dismisses the topmost first).
    pub fn show<R>(
        ctx: &egui::Context,
        id_salt: impl Hash + std::fmt::Debug,
        chrome: &ModalChrome,
        body: impl FnOnce(&mut egui::Ui) -> R,
    ) -> ModalLayerResponse<R> {
        let t = ctx.tokens();
        let style = ctx.style_of(ctx.theme());
        let scrim = to_color32(semantic(style.visuals.dark_mode).surfaces.scrim);

        let id = egui::Id::new(id_salt);
        let fade_in = !motion_settings(ctx).reduced_motion;
        let response = egui::Modal::new(id)
            .area(egui::Modal::default_area(id).fade_in(fade_in))
            .backdrop_color(scrim)
            .frame(card_frame(&style, t))
            .show(ctx, |ui| chrome_contents(ui, chrome, body));

        ModalLayerResponse {
            dismissed: response.should_close(),
            inner: response.inner,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::TOKENS;

    #[test]
    fn width_rungs_resolve_to_the_token_scale() {
        assert_eq!(ModalWidth::Narrow.px(&TOKENS), TOKENS.modal_width_narrow);
        assert_eq!(ModalWidth::Default.px(&TOKENS), TOKENS.modal_width_default);
        assert_eq!(ModalWidth::Sheet.px(&TOKENS), TOKENS.modal_width_sheet_max);
        assert_eq!(ModalWidth::default(), ModalWidth::Default);
    }

    #[test]
    fn sheet_dimensions_clamp_to_viewport_with_breathing_room() {
        let margins = 2.0 * TOKENS.space[9];
        // Mid-range viewport: fills room minus breathing margins.
        assert_eq!(
            ModalWidth::Sheet.width_for(&TOKENS, 1000.0),
            1000.0 - margins
        );
        assert_eq!(
            ModalWidth::sheet_height_for(&TOKENS, 700.0),
            700.0 - margins
        );
        // Wide/tall viewport: capped at the sheet ceilings.
        assert_eq!(
            ModalWidth::Sheet.width_for(&TOKENS, 2000.0),
            TOKENS.modal_width_sheet_max
        );
        assert_eq!(
            ModalWidth::sheet_height_for(&TOKENS, 1200.0),
            TOKENS.modal_height_sheet_max
        );
        // Tight viewport: floored at default modal width and min sheet height.
        assert_eq!(
            ModalWidth::Sheet.width_for(&TOKENS, 500.0),
            TOKENS.modal_width_default
        );
        assert_eq!(
            ModalWidth::sheet_height_for(&TOKENS, 300.0),
            TOKENS.modal_height_sheet_min
        );
        // Narrow and default ignore the viewport width.
        assert_eq!(
            ModalWidth::Narrow.width_for(&TOKENS, 2000.0),
            TOKENS.modal_width_narrow
        );
        assert_eq!(
            ModalWidth::Default.width_for(&TOKENS, 2000.0),
            TOKENS.modal_width_default
        );
    }

    #[test]
    fn default_chrome_always_carries_an_escape_hint() {
        let chrome = ModalChrome::new();
        assert_eq!(chrome.esc_hint.as_deref(), Some("close"));
        assert!(chrome.enter_hint.is_none());
        let renamed = ModalChrome::new().esc_hint("cancel").enter_hint("run");
        assert_eq!(renamed.esc_hint.as_deref(), Some("cancel"));
        assert_eq!(renamed.enter_hint.as_deref(), Some("run"));
        assert!(ModalChrome::new().without_esc_hint().esc_hint.is_none());
    }
}
