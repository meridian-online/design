//! The button: an optional icon, a label, an optional keycap.
//!
//! Three weights — [`Weight::Default`] (the neutral role's fill in its rule),
//! [`Weight::Primary`] (the accent's solid) and [`Weight::Quiet`] (no fill and
//! no rule until the pointer is over it). 24 tall, or 20 with
//! [`Button::dense`]; an icon-only button is square. A button is as wide as its
//! contents, never wider than the space it is given: a label too long for that
//! is cut with an ellipsis and the keycap keeps its place.
//!
//! The text is the caller's: the label, the keystroke (`"⌘↩"`) and the reason
//! an unavailable button gives are strings it passes. Nothing here animates;
//! every state shows on the next frame.
//!
//! An unavailable button ([`Button::unavailable`]) keeps its place, senses the
//! pointer, reports no click and reports its rect when pointed at
//! ([`ButtonResponse::pointed_unavailable`]) so the caller can anchor a popover
//! holding the reason. It takes no keyboard focus, and its accessibility node is
//! disabled with the reason as its description.
//!
//! `paint_button` and `button_size` are the drawing and the measure, kept
//! apart from the interaction so a component that lays buttons out itself (the
//! ribbon row) draws the same button.

use egui::epaint::text::{FontId, LayoutJob, TextFormat};
use egui::{Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Vec2};
use meridian_design::control::{HEIGHT_MD, HEIGHT_SM, ICON_SM};
use meridian_design::typography::UI_SIZE;
use meridian_design::{semantic, Role};

use crate::icons::Icon;
use crate::key_chip::{control_key_rect, key_size, paint_key, KeyInk, KeySize};
use crate::motion::{
    animate_eased, candidate_ctrl_hairline, candidate_ctrl_shadow, lerp_color, motion_settings,
    paint_soft_shadow, scale_rect_centered, CANDIDATE_CONTROL_MD, CANDIDATE_CONTROL_SM,
    CANDIDATE_CTRL_PADDING_X, CANDIDATE_HAIRLINE, CANDIDATE_RADIUS_CONTROL, DURATION_MICRO_S,
    PRESS_SCALE,
};
use crate::theme::to_color32;
use crate::widgets::{cap_centred_galley_top, focus_ring, focus_ring_on_solid};
use crate::MeridianUi;

/// How loud a button is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Weight {
    /// The neutral role's fill, rule and ink.
    #[default]
    Default,
    /// The accent's solid: the next move. At most one on a screen, and none
    /// where no next move is obvious (`guidelines/identity.md`).
    Primary,
    /// No fill and no rule at rest; the neutral hover and pressed fills under
    /// the pointer. For commands in a band or a ribbon.
    Quiet,
}

/// One button's configuration. Built with [`Button::new`] or
/// [`Button::icon_only`] and the `#[must_use]` builders, then drawn by
/// [`button`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Button<'a> {
    icon: Option<&'a Icon>,
    label: &'a str,
    icon_only: bool,
    keystroke: Option<&'a str>,
    reason: Option<&'a str>,
    weight: Weight,
    dense: bool,
    on_frame: bool,
    lead: Option<f32>,
}

impl<'a> Button<'a> {
    /// A button labelled `label`, default weight, 24 tall.
    pub fn new(label: &'a str) -> Self {
        Self {
            icon: None,
            label,
            icon_only: false,
            keystroke: None,
            reason: None,
            weight: Weight::Default,
            dense: false,
            on_frame: false,
            lead: None,
        }
    }

    /// A square button drawing only `icon`. `label` is not drawn: it names the
    /// button to a screen reader.
    pub fn icon_only(icon: &'a Icon, label: &'a str) -> Self {
        Self {
            icon: Some(icon),
            icon_only: true,
            ..Self::new(label)
        }
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: &'a Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The keystroke that does what this button does, as the caller's string
    /// (`"⌘↩"`), drawn as a keycap at the trailing edge. A dense button has no
    /// room for one: passing it is a debug assertion, and in release it is not
    /// drawn.
    pub fn keystroke(mut self, keystroke: &'a str) -> Self {
        self.keystroke = Some(keystroke);
        self
    }

    /// How loud the button is.
    pub fn weight(mut self, weight: Weight) -> Self {
        self.weight = weight;
        self
    }

    /// The dense rung: 20 tall, `SPACE_3` of padding, no keycap.
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    /// The button stands straight on the window's frame, as in the title band. A
    /// quiet button there takes the frame's hover and pressed fills, because the
    /// ones made for a content sheet all but vanish on the frame. The other
    /// weights carry their own fill and look the same on both.
    pub fn on_frame(mut self) -> Self {
        self.on_frame = true;
        self
    }

    /// The button cannot be used now, for `reason` (the caller's sentence).
    pub fn unavailable(mut self, reason: &'a str) -> Self {
        self.reason = Some(reason);
        self
    }

    /// The keycap that will be drawn: none on a dense or icon-only button.
    fn key(&self) -> Option<&'a str> {
        if self.dense || self.icon_only {
            None
        } else {
            self.keystroke
        }
    }

    /// A button whose leading padding is `lead` rather than its rung's, as a
    /// ribbon row sets it.
    pub(crate) fn with_lead(mut self, lead: f32) -> Self {
        self.lead = Some(lead);
        self
    }

    pub(crate) fn has_icon(&self) -> bool {
        self.icon.is_some()
    }

    pub(crate) fn is_icon_only(&self) -> bool {
        self.icon_only
    }

    pub(crate) fn label(&self) -> &'a str {
        self.label
    }

    pub(crate) fn reason(&self) -> Option<&'a str> {
        self.reason
    }

    /// The keycap the button draws on its own, if any.
    pub(crate) fn own_key(&self) -> Option<&'a str> {
        self.key()
    }

    fn height(&self, candidate: bool) -> f32 {
        if candidate {
            if self.dense {
                CANDIDATE_CONTROL_SM
            } else {
                CANDIDATE_CONTROL_MD
            }
        } else if self.dense {
            HEIGHT_SM
        } else {
            HEIGHT_MD
        }
    }
}

/// What [`button`] hands back.
#[derive(Clone, Debug)]
pub struct ButtonResponse {
    /// The button's own response.
    pub response: egui::Response,
    /// The button was clicked. Always false for an unavailable one.
    pub clicked: bool,
    /// The button is unavailable and the pointer is over it: its rect, for the
    /// caller to anchor the reason popover to. `None` otherwise.
    pub pointed_unavailable: Option<Rect>,
}

/// What [`paint_button`] draws the button in. A caller that lays a button out
/// itself sets what it needs: a ribbon row draws a quiet button with its label
/// dropped when it is narrow, and with no key when a key tip replaces it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ButtonPaint {
    /// The pointer is over the button. Ignored when it is unavailable.
    pub hovered: bool,
    /// The primary button is down on it. Ignored when it is unavailable.
    pub pressed: bool,
    /// The button has keyboard focus. Ignored when it is unavailable.
    pub focused: bool,
    /// Draw the label. Off, the button is the size `button_size(.., true)`
    /// reports: the icon and the key only.
    pub label: bool,
    /// Draw the keycap, if the button has one.
    pub key: bool,
    /// Widget id for bounded hover/press transitions in candidate mode.
    pub id: Option<egui::Id>,
}

impl ButtonPaint {
    /// A button at rest with everything drawn.
    pub(crate) const REST: Self = Self {
        hovered: false,
        pressed: false,
        focused: false,
        label: true,
        key: true,
        id: None,
    };
}

/// The label's ink and the icon's, the box's fill and rule, the keycap's ink.
struct Inks {
    fill: Color32,
    rule: Color32,
    label: Color32,
    icon: Color32,
    key: KeyInk,
}

fn inks(ui: &egui::Ui, button: &Button<'_>, p: &ButtonPaint) -> Inks {
    let sem = semantic(ui.visuals().dark_mode);
    let off = button.reason.is_some();
    let neutral = sem.role(Role::Neutral);
    let c = to_color32;
    match (button.weight, off) {
        (Weight::Default, true) => Inks {
            fill: c(neutral.background.disabled),
            rule: c(neutral.border.disabled),
            label: c(sem.text.disabled),
            icon: c(sem.text.disabled),
            key: KeyInk::Dimmed,
        },
        (Weight::Default, false) => {
            let (fill, rule) = if p.pressed {
                (neutral.background.active, neutral.border.active)
            } else if p.hovered {
                (neutral.background.hover, neutral.border.hover)
            } else {
                (neutral.background.base, neutral.border.base)
            };
            Inks {
                fill: c(fill),
                rule: c(rule),
                label: c(neutral.foreground.base),
                icon: c(sem.text.secondary),
                key: KeyInk::Plain,
            }
        }
        (Weight::Primary, true) => {
            let a = sem.role(Role::Accent);
            Inks {
                fill: c(a.background.disabled),
                rule: c(a.border.disabled),
                label: c(a.foreground.disabled),
                // An unavailable button dims its icon with its label, in every
                // weight.
                icon: c(a.foreground.disabled),
                key: KeyInk::Dimmed,
            }
        }
        (Weight::Primary, false) => {
            let a = sem.role(Role::Accent);
            let (fill, rule) = if p.pressed {
                (a.background.active, a.border.active)
            } else if p.hovered {
                (a.background.hover, a.border.hover)
            } else {
                (a.background.base, a.border.base)
            };
            Inks {
                fill: c(fill),
                rule: c(rule),
                label: c(a.foreground.base),
                icon: c(a.foreground.base),
                key: KeyInk::OnSolid,
            }
        }
        (Weight::Quiet, true) => Inks {
            fill: Color32::TRANSPARENT,
            rule: Color32::TRANSPARENT,
            label: c(sem.text.disabled),
            icon: c(sem.text.disabled),
            key: KeyInk::Dimmed,
        },
        (Weight::Quiet, false) => {
            let (hover, active) = if button.on_frame {
                (sem.surfaces.frame_hover, sem.surfaces.frame_active)
            } else {
                (neutral.background.hover, neutral.background.active)
            };
            let fill = if p.pressed {
                c(active)
            } else if p.hovered {
                c(hover)
            } else {
                Color32::TRANSPARENT
            };
            Inks {
                fill,
                rule: Color32::TRANSPARENT,
                label: c(neutral.foreground.base),
                icon: c(sem.text.secondary),
                key: KeyInk::Plain,
            }
        }
    }
}

/// The label on one line, cut with an ellipsis at `max_width` when it does not
/// fit.
pub(crate) fn label_galley(
    ui: &egui::Ui,
    text: &str,
    ink: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat::simple(FontId::proportional(UI_SIZE), ink),
    );
    job.wrap.max_width = max_width;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.painter().layout_job(job)
}

/// The leading padding, and the trailing one when there is no keycap.
fn padding(ui: &egui::Ui, button: &Button<'_>) -> f32 {
    let t = ui.tokens();
    if button.dense {
        t.space[3]
    } else if motion_settings(ui.ctx()).is_candidate() {
        CANDIDATE_CTRL_PADDING_X
    } else {
        t.space[4]
    }
}

/// The leading padding: the rung's unless the caller set one.
fn lead(ui: &egui::Ui, button: &Button<'_>) -> f32 {
    button.lead.unwrap_or_else(|| padding(ui, button))
}

/// Whether the button is only its icon: square, centred.
fn is_square(button: &Button<'_>, drop_label: bool) -> bool {
    button.icon.is_some() && (button.icon_only || (drop_label && button.key().is_none()))
}

/// The size a button takes at its natural width. `drop_label` measures it
/// without its label, as a ribbon row draws it when it is too narrow: the icon
/// and the keycap remain.
pub(crate) fn button_size(ui: &egui::Ui, button: &Button<'_>, drop_label: bool) -> Vec2 {
    let candidate = motion_settings(ui.ctx()).is_candidate();
    let height = button.height(candidate);
    if is_square(button, drop_label) {
        return Vec2::splat(height);
    }
    let gap = ui.tokens().icon_label_gap;
    let pad = padding(ui, button);
    let mut parts: Vec<f32> = Vec::new();
    if button.icon.is_some() {
        parts.push(ICON_SM);
    }
    if !drop_label {
        parts.push(
            label_galley(ui, button.label, Color32::PLACEHOLDER, f32::INFINITY)
                .size()
                .x,
        );
    }
    let key = button.key().map(|k| key_size(ui, k, KeySize::Control).x);
    parts.extend(key);
    let gaps = gap * parts.len().saturating_sub(1) as f32;
    let trailing = if key.is_some() {
        ui.tokens().keycap_inset_in_control
    } else {
        pad
    };
    Vec2::new(
        lead(ui, button) + parts.iter().sum::<f32>() + gaps + trailing,
        height,
    )
}

/// Where [`paint_button`] puts a button's parts in its rect: the keycap and
/// its keystroke, the icon, and the label with its top-left corner, cut to the
/// room the key leaves. A part that is not drawn is `None`.
struct Parts<'a> {
    key: Option<(Rect, &'a str)>,
    icon: Option<Rect>,
    label: Option<(egui::Pos2, std::sync::Arc<egui::Galley>)>,
}

/// Lay `button` out in `rect` as `p` draws it, its label in `label_ink`. The
/// one account of where the parts go: [`paint_button`] paints it and
/// [`content_end`] reads it.
fn parts<'a>(
    ui: &egui::Ui,
    rect: Rect,
    button: &Button<'a>,
    p: &ButtonPaint,
    label_ink: Color32,
) -> Parts<'a> {
    if is_square(button, !p.label) {
        return Parts {
            key: None,
            icon: button
                .icon
                .map(|_| Rect::from_center_size(rect.center(), Vec2::splat(ICON_SM))),
            label: None,
        };
    }
    let gap = ui.tokens().icon_label_gap;
    let mut x = rect.left() + lead(ui, button);
    let mut right = rect.right() - padding(ui, button);
    let key = button.key().filter(|_| p.key).map(|k| {
        let r = control_key_rect(ui, rect, key_size(ui, k, KeySize::Control));
        right = r.left() - gap;
        (r, k)
    });
    let icon = button.icon.map(|_| {
        let r = Rect::from_center_size(
            egui::pos2(x + ICON_SM / 2.0, rect.center().y),
            Vec2::splat(ICON_SM),
        );
        x += ICON_SM + gap;
        r
    });
    let label = (p.label && !button.icon_only).then(|| {
        let galley = label_galley(ui, button.label, label_ink, (right - x).max(0.0));
        let top = cap_centred_galley_top(ui.painter(), &galley, rect.center().y);
        (egui::pos2(x, top), galley)
    });
    Parts { key, icon, label }
}

/// Where the button's content ends, as `p` draws it in `rect`: the label's
/// trailing edge, or the icon's when no label is drawn. The keycap is not
/// content here; a ribbon row anchors a command's key tip to this edge.
pub(crate) fn content_end(ui: &egui::Ui, rect: Rect, button: &Button<'_>, p: ButtonPaint) -> f32 {
    let parts = parts(ui, rect, button, &p, Color32::PLACEHOLDER);
    match (&parts.label, parts.icon) {
        (Some((at, galley)), _) => at.x + galley.size().x,
        (None, Some(icon)) => icon.right(),
        (None, None) => rect.left(),
    }
}

/// Paint `button` in `rect` in the state `p` describes: its box, the focus
/// ring, the icon, the label (cut with an ellipsis to the room the key leaves)
/// and the keycap. `rect` is the button's box; a caller that laid it out
/// itself passes the rect it chose, and the content keeps its insets from the
/// edges.
pub(crate) fn paint_button(ui: &egui::Ui, rect: Rect, button: &Button<'_>, p: ButtonPaint) {
    let off = button.reason.is_some();
    let p = ButtonPaint {
        hovered: p.hovered && !off,
        pressed: p.pressed && !off,
        focused: p.focused && !off,
        ..p
    };
    let settings = motion_settings(ui.ctx());
    let t = ui.tokens();
    let painter = ui.painter();

    if settings.is_candidate() {
        let dark = ui.visuals().dark_mode;
        let hover_target = if p.hovered { 1.0 } else { 0.0 };
        let press_target = if p.pressed { 1.0 } else { 0.0 };
        let (hover_t, press_t) = match p.id {
            Some(id) => (
                animate_eased(
                    ui.ctx(),
                    id.with("btn_hover"),
                    hover_target,
                    DURATION_MICRO_S,
                    settings.reduced_motion,
                )
                .0,
                animate_eased(
                    ui.ctx(),
                    id.with("btn_press"),
                    press_target,
                    DURATION_MICRO_S,
                    settings.reduced_motion,
                )
                .0,
            ),
            None => (hover_target, press_target),
        };

        let rest_ink = inks(
            ui,
            button,
            &ButtonPaint {
                hovered: false,
                pressed: false,
                ..p
            },
        );
        let hover_ink = inks(
            ui,
            button,
            &ButtonPaint {
                hovered: !off,
                pressed: false,
                ..p
            },
        );
        let active_ink = inks(
            ui,
            button,
            &ButtonPaint {
                hovered: !off,
                pressed: !off,
                ..p
            },
        );
        let fill = lerp_color(
            lerp_color(rest_ink.fill, hover_ink.fill, hover_t),
            active_ink.fill,
            press_t,
        );
        let rule = lerp_color(
            lerp_color(rest_ink.rule, hover_ink.rule, hover_t),
            active_ink.rule,
            press_t,
        );
        let scale = if settings.reduced_motion || off {
            1.0
        } else {
            1.0 - (1.0 - PRESS_SCALE) * press_t
        };
        let paint_rect = scale_rect_centered(rect, scale);
        let radius = CANDIDATE_RADIUS_CONTROL;
        let corners = CornerRadius::same(radius.round() as u8);

        if button.weight == Weight::Default && !off {
            paint_soft_shadow(
                painter,
                paint_rect,
                corners,
                candidate_ctrl_shadow(dark, hover_t),
            );
            let hairline = if p.focused {
                Color32::TRANSPARENT
            } else {
                candidate_ctrl_hairline(dark, hover_t)
            };
            painter.rect(
                paint_rect,
                corners,
                fill,
                Stroke::new(CANDIDATE_HAIRLINE, hairline),
                StrokeKind::Inside,
            );
        } else if fill != Color32::TRANSPARENT || rule != Color32::TRANSPARENT {
            painter.rect(
                paint_rect,
                corners,
                fill,
                Stroke::new(1.0, rule),
                StrokeKind::Inside,
            );
        }

        if p.focused {
            if button.weight == Weight::Primary {
                focus_ring_on_solid(ui, paint_rect, radius);
            } else {
                focus_ring(ui, paint_rect, radius);
            }
        }

        // Lay out contents against the unscaled rect so tactile press scale
        // shrinks only the box, shadow and focus ring without truncating labels.
        let parts = parts(ui, rect, button, &p, rest_ink.label);
        if let Some((r, k)) = parts.key {
            paint_key(ui, r, k, KeySize::Control, rest_ink.key);
        }
        if let (Some(icon), Some(r)) = (button.icon, parts.icon) {
            icon.paint(painter, r, rest_ink.icon);
        }
        if let Some((at, galley)) = parts.label {
            painter.galley(at, galley, rest_ink.label);
        }
        return;
    }

    let ink = inks(ui, button, &p);

    if ink.fill != Color32::TRANSPARENT || ink.rule != Color32::TRANSPARENT {
        painter.rect(
            rect,
            CornerRadius::same(t.radius_control.round() as u8),
            ink.fill,
            Stroke::new(1.0, ink.rule),
            StrokeKind::Inside,
        );
    }
    if p.focused {
        if button.weight == Weight::Primary {
            focus_ring_on_solid(ui, rect, t.radius_control);
        } else {
            focus_ring(ui, rect, t.radius_control);
        }
    }

    let parts = parts(ui, rect, button, &p, ink.label);
    if let Some((r, k)) = parts.key {
        paint_key(ui, r, k, KeySize::Control, ink.key);
    }
    if let (Some(icon), Some(r)) = (button.icon, parts.icon) {
        icon.paint(painter, r, ink.icon);
    }
    if let Some((at, galley)) = parts.label {
        painter.galley(at, galley, ink.label);
    }
}

/// Mark the accessibility node `id` unavailable: disabled, with `reason` as its
/// description. The one treatment every unavailable control gives.
pub(crate) fn mark_unavailable(ctx: &egui::Context, id: egui::Id, reason: &str) {
    ctx.accesskit_node_builder(id, |node| {
        node.set_disabled();
        node.set_description(reason);
    });
}

/// Draw a button and report what was done to it.
///
/// The button is as wide as its contents and no wider than the width `ui` has
/// left; `paint_button` cuts a label that does not fit.
pub fn button(ui: &mut egui::Ui, button: Button<'_>) -> ButtonResponse {
    debug_assert!(
        !(button.dense && button.keystroke.is_some()),
        "a dense button has no room for a keycap"
    );
    let candidate = motion_settings(ui.ctx()).is_candidate();
    let mut size = button_size(ui, &button, false);
    size.x = size.x.min(ui.available_width().max(button.height(candidate)));
    let off = button.reason.is_some();
    let sense = if off { Sense::hover() } else { Sense::click() };
    let (rect, response) = ui.allocate_exact_size(size, sense);

    let label = button.label;
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, !off, label));
    if let Some(reason) = button.reason {
        mark_unavailable(ui.ctx(), response.id, reason);
    }

    if ui.is_rect_visible(rect) {
        paint_button(
            ui,
            rect,
            &button,
            ButtonPaint {
                hovered: response.hovered(),
                pressed: response.is_pointer_button_down_on(),
                focused: response.has_focus(),
                id: Some(response.id),
                ..ButtonPaint::REST
            },
        );
    }

    ButtonResponse {
        clicked: !off && response.clicked(),
        pointed_unavailable: (off && response.hovered()).then_some(rect),
        response,
    }
}
