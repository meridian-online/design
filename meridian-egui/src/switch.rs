//! The toggle switch: a tactile `36 x 20 px` binary switch with Cobalt active
//! fill and bounded eased thumb motion.
//!
//! At rest off, the switch sits in a sunken pill track (`surfaces.sunken`,
//! `borders.control` hairline) with a crisp circular thumb; turned on, the
//! track takes the Cobalt accent fill (`Role::Accent`) and the thumb takes
//! `accent.foreground.base` (`#ffffff` light, `#091426` dark) so contrast
//! stays above `4.5:1` in both themes.
//!
//! Thumb travel and track colour ease over `DURATION_SPATIAL_S` (`180 ms`,
//! `ease_out_cubic`), snap on frame zero under [`crate::MotionSettings`]
//! reduced motion, and stop requesting repaints once settled (`t >= 1.0`).
//!
//! An unavailable switch ([`Switch::unavailable`]) keeps its place, senses the
//! pointer, reports no toggle, reports its rect when pointed at
//! ([`SwitchResponse::pointed_unavailable`]), takes no keyboard focus, and
//! publishes its reason as its accessibility description.

use egui::accesskit::{Role as AccessRole, Toggled};
use egui::{Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use meridian_design::control::{CHROME_SM, HAIRLINE};
use meridian_design::{semantic, Role};

use crate::button::{label_galley, mark_unavailable};
use crate::motion::{
    animate_eased, control_ring, control_shadow, lerp_color, motion_settings, paint_soft_shadow,
    DURATION_MICRO_S, DURATION_SPATIAL_S,
};
use crate::theme::to_color32;
use crate::widgets::{cap_centred_galley_top, focus_ring};
use crate::MeridianUi;

const TRACK_W: f32 = 36.0;
const TRACK_H: f32 = 20.0;
const THUMB_INSET: f32 = 2.0;
const THUMB_DIAMETER: f32 = TRACK_H - 2.0 * THUMB_INSET;

/// One switch's configuration, drawn by [`switch`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Switch<'a> {
    checked: bool,
    label: Option<&'a str>,
    accessible_name: Option<&'a str>,
    reason: Option<&'a str>,
}

impl<'a> Switch<'a> {
    /// A switch reflecting `checked`.
    pub const fn new(checked: bool) -> Self {
        Self {
            checked,
            label: None,
            accessible_name: None,
            reason: None,
        }
    }

    /// Visible label drawn beside the switch track.
    pub const fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// Accessible name announced when no visible label is drawn.
    pub const fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }

    /// The switch cannot be changed now, for `reason` (the caller's sentence).
    pub const fn unavailable(mut self, reason: &'a str) -> Self {
        self.reason = Some(reason);
        self
    }
}

/// What [`switch`] hands back.
#[derive(Clone, Debug)]
pub struct SwitchResponse {
    /// The switch's own response.
    pub response: egui::Response,
    /// Whether the switch was toggled this frame.
    pub changed: bool,
    /// The new checked value (`!input` when `changed`, else `input`).
    pub checked: bool,
    /// The switch is unavailable and the pointer is over it: its rect, for
    /// anchoring a reason popover.
    pub pointed_unavailable: Option<Rect>,
}

/// Draw a toggle switch and report whether it was toggled.
pub fn switch(ui: &mut egui::Ui, config: Switch<'_>) -> SwitchResponse {
    let t = ui.tokens();
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let c = to_color32;
    let settings = motion_settings(ui.ctx());
    let off = config.reason.is_some();

    let label_ink = if off {
        c(sem.text.disabled)
    } else {
        c(sem.text.primary)
    };
    let label_gap = t.space[3];
    let max_label_w = (ui.available_width() - TRACK_W - label_gap).max(0.0);
    let galley = config
        .label
        .map(|text| label_galley(ui, text, label_ink, max_label_w));

    let total_w = TRACK_W
        + galley
            .as_ref()
            .map_or(0.0, |g| label_gap + g.size().x.ceil());
    let total_h = CHROME_SM.max(TRACK_H);
    let sense = if off { Sense::hover() } else { Sense::click() };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(total_w, total_h), sense);

    let toggled = !off && response.clicked();
    let next_checked = if toggled {
        !config.checked
    } else {
        config.checked
    };

    let name = config.label.or(config.accessible_name).unwrap_or("");
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, !off, next_checked, name)
    });
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(AccessRole::Switch);
        if !name.is_empty() {
            node.set_label(name);
        }
        node.set_toggled(Toggled::from(next_checked));
    });
    if let Some(reason) = config.reason {
        mark_unavailable(ui.ctx(), response.id, reason);
    }

    let thumb_target = if next_checked { 1.0 } else { 0.0 };
    let (thumb_t, _) = animate_eased(
        ui.ctx(),
        response.id.with("switch_thumb"),
        thumb_target,
        DURATION_SPATIAL_S,
        settings.reduced_motion,
    );
    let hover_target = if !off && response.hovered() { 1.0 } else { 0.0 };
    let (hover_t, _) = animate_eased(
        ui.ctx(),
        response.id.with("switch_hover"),
        hover_target,
        DURATION_MICRO_S,
        settings.reduced_motion,
    );

    if ui.is_rect_visible(rect) {
        let track_rect = Rect::from_min_size(
            Pos2::new(rect.left(), rect.center().y - TRACK_H * 0.5),
            Vec2::new(TRACK_W, TRACK_H),
        );
        let track_radius = TRACK_H * 0.5;
        let track_corners = CornerRadius::same(track_radius.round() as u8);

        let accent = sem.role(Role::Accent);
        let neutral = sem.role(Role::Neutral);
        let pressed = !off && response.is_pointer_button_down_on();

        let (track_fill, track_stroke, thumb_fill) = if off {
            let fill = if next_checked {
                c(neutral.border.disabled)
            } else {
                c(neutral.background.disabled)
            };
            let thumb = if dark {
                c(sem.text.disabled)
            } else {
                c(sem.surfaces.raised)
            };
            (
                fill,
                Stroke::new(HAIRLINE, c(neutral.border.disabled)),
                thumb,
            )
        } else {
            let off_bg = lerp_color(c(sem.surfaces.sunken), c(neutral.background.hover), hover_t);
            let on_bg = if pressed {
                c(accent.background.active)
            } else {
                lerp_color(
                    c(accent.background.base),
                    c(accent.background.hover),
                    hover_t,
                )
            };
            let fill = lerp_color(off_bg, on_bg, thumb_t);
            let off_border = lerp_color(c(sem.borders.control), c(neutral.border.hover), hover_t);
            let border = lerp_color(off_border, Color32::TRANSPARENT, thumb_t);
            let off_thumb = if dark {
                c(sem.text.primary)
            } else {
                c(sem.surfaces.raised)
            };
            let on_thumb = c(accent.foreground.base);
            let thumb = lerp_color(off_thumb, on_thumb, thumb_t);
            (fill, Stroke::new(HAIRLINE, border), thumb)
        };

        let painter = ui.painter();
        painter.rect(
            track_rect,
            track_corners,
            track_fill,
            track_stroke,
            StrokeKind::Inside,
        );

        if !off && response.has_focus() {
            focus_ring(ui, track_rect.expand(2.0), track_radius + 2.0);
        }

        let min_cx = track_rect.left() + THUMB_INSET + THUMB_DIAMETER * 0.5;
        let max_cx = track_rect.right() - THUMB_INSET - THUMB_DIAMETER * 0.5;
        let cx = min_cx + (max_cx - min_cx) * thumb_t;
        let thumb_rect = Rect::from_center_size(
            Pos2::new(cx, track_rect.center().y),
            Vec2::splat(THUMB_DIAMETER),
        );
        let thumb_corners = CornerRadius::same((THUMB_DIAMETER * 0.5).round() as u8);
        if !off {
            paint_soft_shadow(
                painter,
                thumb_rect,
                thumb_corners,
                control_shadow(dark, hover_t),
            );
        }
        let thumb_ring = if off {
            Color32::TRANSPARENT
        } else {
            lerp_color(control_ring(dark, hover_t), Color32::TRANSPARENT, thumb_t)
        };
        painter.rect(
            thumb_rect,
            thumb_corners,
            thumb_fill,
            Stroke::new(t.surface_ring, thumb_ring),
            StrokeKind::Inside,
        );

        if let Some(galley) = galley {
            let top = cap_centred_galley_top(painter, &galley, rect.center().y);
            painter.galley(
                Pos2::new(track_rect.right() + label_gap, top),
                galley,
                label_ink,
            );
        }
    }

    let pointed_unavailable = (off && response.hovered()).then_some(rect);
    SwitchResponse {
        response,
        changed: toggled,
        checked: next_checked,
        pointed_unavailable,
    }
}
