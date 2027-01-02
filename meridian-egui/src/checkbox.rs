//! The checkbox: a `16 x 16 px` selection box supporting unchecked, checked,
//! and indeterminate states.
//!
//! Draws a crisp `16 x 16 px` square rounded at `radius::CHIP` (`5 px`).
//! Checked and indeterminate states fill with the Cobalt accent
//! (`Role::Accent`) and paint their check or horizontal dash in
//! `accent.foreground.base` (`#ffffff` light, `#091426` dark). Hover and state
//! transitions ease over `DURATION_MICRO_S`, snap on frame zero under reduced
//! motion, and stop requesting repaints at `t >= 1.0`.
//!
//! An unavailable checkbox ([`Checkbox::unavailable`]) stays in place, senses
//! the pointer, reports no toggle, reports its rect when pointed at
//! ([`CheckboxResponse::pointed_unavailable`]), takes no keyboard focus, and
//! carries its reason as its accessibility description.

use egui::accesskit::{Role as AccessRole, Toggled};
use egui::{CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use meridian_design::control::{CHROME_SM, HAIRLINE, ICON_MD};
use meridian_design::{radius, semantic, Role};

use crate::button::{label_galley, mark_unavailable};
use crate::icons::Icon;
use crate::motion::{animate_eased, lerp_color, motion_settings, DURATION_MICRO_S};
use crate::theme::to_color32;
use crate::widgets::{cap_centred_galley_top, focus_ring};
use crate::MeridianUi;

const BOX_SIZE: f32 = ICON_MD;

/// Tri-state selection value for [`Checkbox`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CheckState {
    /// Not selected.
    #[default]
    Unchecked,
    /// Selected.
    Checked,
    /// Partially selected (for example a parent group with mixed children).
    Indeterminate,
}

impl CheckState {
    /// `true` when [`CheckState::Checked`].
    #[must_use]
    pub const fn is_checked(self) -> bool {
        matches!(self, Self::Checked)
    }

    /// The state after a user toggle: `Unchecked` and `Indeterminate` become
    /// `Checked`; `Checked` becomes `Unchecked`.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Checked => Self::Unchecked,
            Self::Unchecked | Self::Indeterminate => Self::Checked,
        }
    }
}

impl From<bool> for CheckState {
    fn from(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

/// One checkbox's configuration, drawn by [`checkbox`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Checkbox<'a> {
    state: CheckState,
    label: Option<&'a str>,
    accessible_name: Option<&'a str>,
    reason: Option<&'a str>,
}

impl<'a> Checkbox<'a> {
    /// A checkbox displaying `state` (accepts [`CheckState`] or `bool`).
    pub fn new(state: impl Into<CheckState>) -> Self {
        Self {
            state: state.into(),
            label: None,
            accessible_name: None,
            reason: None,
        }
    }

    /// Visible label drawn beside the checkbox.
    pub const fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// Accessible name announced when no visible label is drawn.
    pub const fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }

    /// The checkbox cannot be changed now, for `reason` (the caller's
    /// sentence).
    pub const fn unavailable(mut self, reason: &'a str) -> Self {
        self.reason = Some(reason);
        self
    }
}

/// What [`checkbox`] hands back.
#[derive(Clone, Debug)]
pub struct CheckboxResponse {
    /// The checkbox's own response.
    pub response: egui::Response,
    /// Whether the user toggled the checkbox this frame.
    pub changed: bool,
    /// The resulting [`CheckState`] after any toggle this frame.
    pub state: CheckState,
    /// The checkbox is unavailable and the pointer is over it: its rect, for
    /// anchoring a reason popover.
    pub pointed_unavailable: Option<Rect>,
}

/// Visual state for [`paint_checkbox_box`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct CheckboxBoxPaint {
    pub state: CheckState,
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
    pub off: bool,
    pub id: Option<egui::Id>,
}

/// Paint a `16 x 16 px` checkbox glyph into `box_rect` without allocating a
/// widget of its own. Shared by [`checkbox`] and checkable filter rows.
pub(crate) fn paint_checkbox_box(ui: &egui::Ui, box_rect: Rect, p: CheckboxBoxPaint) {
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let c = to_color32;
    let settings = motion_settings(ui.ctx());
    let active = !matches!(p.state, CheckState::Unchecked);

    let (hover_t, active_t) = match p.id {
        Some(id) => (
            animate_eased(
                ui.ctx(),
                id.with("cb_hover"),
                if !p.off && p.hovered { 1.0 } else { 0.0 },
                DURATION_MICRO_S,
                settings.reduced_motion,
            )
            .0,
            animate_eased(
                ui.ctx(),
                id.with("cb_active"),
                if active { 1.0 } else { 0.0 },
                DURATION_MICRO_S,
                settings.reduced_motion,
            )
            .0,
        ),
        None => (
            if !p.off && p.hovered { 1.0 } else { 0.0 },
            if active { 1.0 } else { 0.0 },
        ),
    };

    let accent = sem.role(Role::Accent);
    let neutral = sem.role(Role::Neutral);
    let corners = CornerRadius::same(radius::CHIP.round() as u8);

    let (fill, border, mark_ink) = if p.off {
        let fill = if active {
            c(neutral.border.disabled)
        } else {
            c(neutral.background.disabled)
        };
        (fill, c(neutral.border.disabled), c(sem.text.disabled))
    } else {
        let unchecked_bg = if dark {
            c(sem.surfaces.sunken)
        } else {
            c(sem.surfaces.raised)
        };
        let unchecked_border = lerp_color(c(sem.borders.control), c(sem.text.secondary), hover_t);
        let checked_bg = if p.pressed {
            c(accent.background.active)
        } else {
            lerp_color(
                c(accent.background.base),
                c(accent.background.hover),
                hover_t,
            )
        };
        let fill = lerp_color(unchecked_bg, checked_bg, active_t);
        let border = lerp_color(unchecked_border, checked_bg, active_t);
        (fill, border, c(accent.foreground.base))
    };

    let painter = ui.painter();
    painter.rect(
        box_rect,
        corners,
        fill,
        Stroke::new(HAIRLINE, border),
        StrokeKind::Inside,
    );

    if !p.off && p.focused {
        focus_ring(ui, box_rect.expand(2.0), radius::CHIP + 2.0);
    }

    match p.state {
        CheckState::Unchecked => {}
        CheckState::Checked => {
            if let Some(check) = Icon::by_name("check") {
                let icon_rect = Rect::from_center_size(box_rect.center(), Vec2::splat(12.0));
                check.paint(painter, icon_rect, mark_ink);
            }
        }
        CheckState::Indeterminate => {
            let y = box_rect.center().y;
            let half = 4.0;
            painter.line_segment(
                [
                    Pos2::new(box_rect.center().x - half, y),
                    Pos2::new(box_rect.center().x + half, y),
                ],
                Stroke::new(1.75, mark_ink),
            );
        }
    }
}

/// Draw a checkbox and report whether it was toggled.
pub fn checkbox(ui: &mut egui::Ui, config: Checkbox<'_>) -> CheckboxResponse {
    let t = ui.tokens();
    let sem = semantic(ui.visuals().dark_mode);
    let c = to_color32;
    let off = config.reason.is_some();

    let label_ink = if off {
        c(sem.text.disabled)
    } else {
        c(sem.text.primary)
    };
    let label_gap = t.space[3];
    let max_label_w = (ui.available_width() - BOX_SIZE - label_gap).max(0.0);
    let galley = config
        .label
        .map(|text| label_galley(ui, text, label_ink, max_label_w));

    let total_w = BOX_SIZE
        + galley
            .as_ref()
            .map_or(0.0, |g| label_gap + g.size().x.ceil());
    let total_h = CHROME_SM.max(BOX_SIZE);
    let sense = if off { Sense::hover() } else { Sense::click() };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(total_w, total_h), sense);

    let toggled = !off && response.clicked();
    let next_state = if toggled {
        config.state.toggle()
    } else {
        config.state
    };

    let name = config.label.or(config.accessible_name).unwrap_or("");
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Checkbox,
            !off,
            next_state.is_checked(),
            name,
        )
    });
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(AccessRole::CheckBox);
        if !name.is_empty() {
            node.set_label(name);
        }
        node.set_toggled(match next_state {
            CheckState::Unchecked => Toggled::False,
            CheckState::Checked => Toggled::True,
            CheckState::Indeterminate => Toggled::Mixed,
        });
    });
    if let Some(reason) = config.reason {
        mark_unavailable(ui.ctx(), response.id, reason);
    }

    if ui.is_rect_visible(rect) {
        let box_rect = Rect::from_min_size(
            Pos2::new(rect.left(), rect.center().y - BOX_SIZE * 0.5),
            Vec2::splat(BOX_SIZE),
        );
        paint_checkbox_box(
            ui,
            box_rect,
            CheckboxBoxPaint {
                state: next_state,
                hovered: response.hovered(),
                pressed: response.is_pointer_button_down_on(),
                focused: response.has_focus(),
                off,
                id: Some(response.id),
            },
        );
        if let Some(galley) = galley {
            let painter = ui.painter();
            let top = cap_centred_galley_top(painter, &galley, rect.center().y);
            painter.galley(
                Pos2::new(box_rect.right() + label_gap, top),
                galley,
                label_ink,
            );
        }
    }

    let pointed_unavailable = (off && response.hovered()).then_some(rect);
    CheckboxResponse {
        response,
        changed: toggled,
        state: next_state,
        pointed_unavailable,
    }
}
