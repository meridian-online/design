//! The numeric input: a monospaced tabular-figure field with optional unit
//! suffix, inline stepper buttons, keyboard arrow stepping, and validation
//! messaging.
//!
//! Shares the sunken-field geometry and error-ring rules of
//! [`crate::text_field()`] (`28 px` `CHROME_MD`, or `24 px` `CHROME_SM` with
//! [`NumberInput::dense`]), rendering digits in the monospaced face so
//! stepped numbers stay aligned without horizontal jitter. While focused,
//! `ArrowUp` and `ArrowDown` step by `step` (`Shift` multiplies by `10`), and
//! `Enter` commits. Stepper clicks and keyboard steps clamp cleanly to
//! optional [`NumberInput::min`] and [`NumberInput::max`] bounds.

use std::hash::Hash;

use egui::epaint::text::{FontId, LayoutJob, TextFormat};
use egui::{
    Align, Color32, CornerRadius, FontFamily, Id, Key, Layout, Margin, Modifiers, Pos2, Rect,
    Sense, Shape, Stroke, TextEdit, UiBuilder, Vec2,
};
use meridian_design::control::{CHROME_MD, CHROME_SM, HAIRLINE};
use meridian_design::scales::{RED_DARK, RED_LIGHT};
use meridian_design::semantic::{semantic, Role};
use meridian_design::typography::UI_SIZE;

use crate::icons::Icon;
use crate::motion::{
    animate_eased, clear_transition, lerp_color, motion_settings, DURATION_MICRO_S,
};
use crate::theme::to_color32;
use crate::widgets::ring_corners_in;
use crate::MeridianUi;

const STEPPER_W: f32 = 22.0;

/// Configuration for [`number_input`].
#[must_use]
pub struct NumberInput<'a, S: Hash> {
    id_salt: S,
    value: &'a mut f64,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    decimals: Option<u8>,
    unit: Option<&'a str>,
    help: Option<&'a str>,
    error: Option<&'a str>,
    dense: bool,
    unavailable: bool,
    accessible_name: Option<&'a str>,
}

impl<'a, S: Hash> NumberInput<'a, S> {
    /// A numeric input editing `value`, keyed by `id_salt`.
    pub fn new(id_salt: S, value: &'a mut f64) -> Self {
        Self {
            id_salt,
            value,
            min: None,
            max: None,
            step: 1.0,
            decimals: None,
            unit: None,
            help: None,
            error: None,
            dense: false,
            unavailable: false,
            accessible_name: None,
        }
    }

    /// Inclusive lower bound applied when stepping or committing.
    pub const fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// Inclusive upper bound applied when stepping or committing.
    pub const fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    /// Step increment for stepper buttons and arrow keys (`1.0` by default).
    pub const fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Fixed decimal precision for formatting (auto-trimmed when omitted).
    pub const fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = Some(decimals);
        self
    }

    /// Unit suffix drawn before the stepper buttons (`"bins"`, `"ms"`, `"px"`).
    pub const fn unit(mut self, unit: &'a str) -> Self {
        self.unit = Some(unit);
        self
    }

    /// Help line beneath the field.
    pub const fn help(mut self, text: &'a str) -> Self {
        self.help = Some(text);
        self
    }

    /// Caller-supplied validation error beneath the field.
    pub const fn error(mut self, text: &'a str) -> Self {
        self.error = Some(text);
        self
    }

    /// The dense rung: `24 px` (`CHROME_SM`) tall.
    pub const fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    /// The field cannot be edited now.
    pub const fn unavailable(mut self) -> Self {
        self.unavailable = true;
        self
    }

    /// Accessible name read by assistive technology.
    pub const fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }
}

/// What [`number_input`] hands back.
#[derive(Clone, Debug)]
pub struct NumberInputResponse {
    /// The input box's response, carrying the text edit's focus id.
    pub response: egui::Response,
    /// The numeric value changed this frame (via typing, arrow key, or
    /// stepper).
    pub changed: bool,
    /// Enter was pressed while the input had keyboard focus.
    pub submitted: bool,
    /// The current draft text could not be parsed as a finite number.
    pub invalid: bool,
}

#[derive(Clone, Debug)]
struct EditState {
    draft: String,
    last_value: f64,
    invalid: bool,
}

fn format_value(value: f64, decimals: Option<u8>) -> String {
    let v = if value.is_finite() { value } else { 0.0 };
    if let Some(d) = decimals {
        format!("{v:.prec$}", prec = usize::from(d))
    } else if (v - v.round()).abs() < 1e-9 {
        format!("{:.0}", v.round())
    } else {
        let s = format!("{v:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

fn clamp_value(v: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let v = if let Some(lo) = min { v.max(lo) } else { v };
    if let Some(hi) = max {
        v.min(hi)
    } else {
        v
    }
}

fn layout_line(
    ui: &egui::Ui,
    text: &str,
    size: f32,
    ink: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat::simple(FontId::proportional(size), ink),
    );
    job.wrap.max_width = width;
    ui.painter().layout_job(job)
}

/// Draw a numeric input with tabular figures, unit suffix, steppers, and
/// validation message.
pub fn number_input<S: Hash + std::fmt::Debug>(
    ui: &mut egui::Ui,
    input: NumberInput<'_, S>,
) -> NumberInputResponse {
    let t = ui.tokens();
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let c = to_color32;
    let settings = motion_settings(ui.ctx());
    let off = input.unavailable;
    let height = if input.dense { CHROME_SM } else { CHROME_MD };
    let width = ui.available_width();
    let pad = t.space[3];
    let gap = t.space[2];
    let radius = t.radius_control.round() as u8;

    let edit_id = ui.id().with(("meridian_number_input", &input.id_salt));
    let state_key = edit_id.with("state");

    let mut state = ui
        .ctx()
        .data(|d| d.get_temp::<EditState>(state_key))
        .unwrap_or_else(|| EditState {
            draft: format_value(*input.value, input.decimals),
            last_value: *input.value,
            invalid: false,
        });

    let was_focused = ui.ctx().memory(|m| m.has_focus(edit_id));
    if !was_focused && (*input.value - state.last_value).abs() > 1e-9 {
        state.draft = format_value(*input.value, input.decimals);
        state.last_value = *input.value;
        state.invalid = false;
    }

    let mut changed = false;
    let step_amt = if input.step.is_finite() && input.step > 0.0 {
        input.step
    } else {
        1.0
    };

    // Handle keyboard stepping while focused before TextEdit consumes keys.
    if !off && was_focused {
        let mut delta = 0.0;
        ui.ctx().input_mut(|i| {
            let mult = if i.modifiers.shift { 10.0 } else { 1.0 };
            if i.consume_key(Modifiers::NONE, Key::ArrowUp)
                || i.consume_key(Modifiers::SHIFT, Key::ArrowUp)
            {
                delta = step_amt * mult;
            } else if i.consume_key(Modifiers::NONE, Key::ArrowDown)
                || i.consume_key(Modifiers::SHIFT, Key::ArrowDown)
            {
                delta = -step_amt * mult;
            }
        });
        if delta != 0.0 {
            let next = clamp_value(*input.value + delta, input.min, input.max);
            if (next - *input.value).abs() > 1e-12 {
                *input.value = next;
                changed = true;
            }
            state.draft = format_value(*input.value, input.decimals);
            state.last_value = *input.value;
            state.invalid = false;
        }
    }

    let (field_rect, box_response, response, changed, submitted, invalid) = ui
        .scope(|ui| {
            ui.spacing_mut().item_spacing.y = t.space[1];
            let sense = if off { Sense::hover() } else { Sense::CLICK };
            let (field_rect, box_response) =
                ui.allocate_exact_size(Vec2::new(width, height), sense);

            let bg_slot = ui.painter().add(Shape::Noop);
            let hovered = !off && ui.rect_contains_pointer(field_rect);

            // Stepper rects sit along the trailing edge; clicks do not add extra Tab stops.
            let stepper_rect = Rect::from_min_max(
                Pos2::new(
                    (field_rect.right() - STEPPER_W).max(field_rect.left()),
                    field_rect.top(),
                ),
                field_rect.max,
            );
            let mid_y = field_rect.center().y;
            let inc_rect =
                Rect::from_min_max(stepper_rect.min, Pos2::new(stepper_rect.right(), mid_y));
            let dec_rect =
                Rect::from_min_max(Pos2::new(stepper_rect.left(), mid_y), stepper_rect.max);

            let step_sense = if off { Sense::hover() } else { Sense::CLICK };
            let inc_r = ui.interact(inc_rect, edit_id.with("inc"), step_sense);
            let dec_r = ui.interact(dec_rect, edit_id.with("dec"), step_sense);
            inc_r.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, !off, "Increase")
            });
            dec_r.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, !off, "Decrease")
            });

            let mut stepped_by = 0.0;
            if !off && inc_r.clicked() {
                stepped_by = step_amt;
            } else if !off && dec_r.clicked() {
                stepped_by = -step_amt;
            }
            if stepped_by != 0.0 {
                let next = clamp_value(*input.value + stepped_by, input.min, input.max);
                if (next - *input.value).abs() > 1e-12 {
                    *input.value = next;
                    changed = true;
                }
                state.draft = format_value(*input.value, input.decimals);
                state.last_value = *input.value;
                state.invalid = false;
            }

            let mono_font = FontId::new(UI_SIZE, FontFamily::Monospace);
            let row_h = ui.fonts_mut(|f| f.row_height(&mono_font));
            let row_top = field_rect.center().y - row_h * 0.5;

            let unit_galley = input
                .unit
                .map(|u| layout_line(ui, u, UI_SIZE, c(sem.text.muted), f32::INFINITY));

            let left = field_rect.left() + pad;
            let mut right = (stepper_rect.left() - gap).max(left);
            if let Some(g) = &unit_galley {
                let x = (right - g.size().x).max(left);
                ui.painter()
                    .galley(Pos2::new(x, row_top), g.clone(), c(sem.text.muted));
                right = (x - gap).max(left);
            }

            let edit_rect = Rect::from_min_max(
                Pos2::new(left, row_top),
                Pos2::new(right, field_rect.center().y + row_h * 0.5),
            );
            let text_ink = if off {
                c(sem.text.disabled)
            } else {
                c(sem.text.primary)
            };
            let edit = TextEdit::singleline(&mut state.draft)
                .id(edit_id)
                .font(mono_font)
                .frame(egui::Frame::NONE)
                .margin(Margin::ZERO)
                .text_color(text_ink)
                .interactive(!off)
                .desired_width(edit_rect.width());

            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(edit_rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            {
                let v = child.visuals_mut();
                v.text_cursor.stroke.color = c(sem.editor.caret);
                v.selection.bg_fill = c(sem.editor.selection);
            }
            let mut response = child.add_sized(edit_rect.size(), edit);
            response.rect = field_rect;

            if !off && box_response.clicked() && !inc_r.clicked() && !dec_r.clicked() {
                response.request_focus();
            }

            if response.changed() {
                let trimmed = state.draft.trim().replace(',', "");
                if let Ok(parsed) = trimmed.parse::<f64>() {
                    if parsed.is_finite() {
                        let clamped = clamp_value(parsed, input.min, input.max);
                        if (clamped - *input.value).abs() > 1e-12 {
                            *input.value = clamped;
                            changed = true;
                        }
                        state.last_value = *input.value;
                        state.invalid = false;
                    } else {
                        state.invalid = true;
                    }
                } else {
                    state.invalid = true;
                }
            }

            let focused = !off && response.has_focus();
            if focused {
                ui.ctx().memory_mut(|m| {
                    m.set_focus_lock_filter(
                        response.id,
                        egui::EventFilter {
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            ..Default::default()
                        },
                    );
                });
            }
            let submitted = !off
                && (response.lost_focus() || focused)
                && ui.input(|i| i.key_pressed(Key::Enter));
            if (submitted || response.lost_focus()) && !state.invalid {
                state.draft = format_value(*input.value, input.decimals);
                state.last_value = *input.value;
            }

            let has_error = input.error.is_some() || state.invalid;
            let final_error = input
                .error
                .or(state.invalid.then_some("Enter a valid number."));

            ui.ctx().accesskit_node_builder(response.id, |node| {
                if let Some(name) = input.accessible_name {
                    node.set_label(name);
                }
                if off {
                    node.set_disabled();
                }
                if let Some(err) = final_error {
                    node.set_description(err);
                }
            });

            // Paint sunken box, bottom rule / focus / error ring, and stepper buttons.
            if ui.is_rect_visible(field_rect) {
                let corners = CornerRadius {
                    nw: radius,
                    ne: radius,
                    sw: 0,
                    se: 0,
                };
                let fill = c(sem.surfaces.sunken);
                ui.painter()
                    .set(bg_slot, Shape::rect_filled(field_rect, corners, fill));

                let hover_id = Id::new(("num_field_hover", response.id));
                let hover_t = if !off && !focused && !has_error {
                    animate_eased(
                        ui.ctx(),
                        hover_id,
                        if hovered { 1.0 } else { 0.0 },
                        DURATION_MICRO_S,
                        settings.reduced_motion,
                    )
                    .0
                } else {
                    clear_transition(ui.ctx(), hover_id);
                    0.0
                };

                let danger = c(sem.role(Role::Danger).border.base);
                let painter = ui.painter();

                // Stepper divider and chevron buttons.
                painter.vline(
                    stepper_rect.left(),
                    field_rect.y_range().shrink(2.0),
                    Stroke::new(HAIRLINE, c(sem.borders.subtle)),
                );
                painter.hline(
                    stepper_rect.x_range().shrink(2.0),
                    mid_y,
                    Stroke::new(HAIRLINE, c(sem.borders.subtle)),
                );

                for (btn_rect, btn_r, icon_name) in [
                    (inc_rect, &inc_r, "chevron-up"),
                    (dec_rect, &dec_r, "chevron-down"),
                ] {
                    if !off && btn_r.hovered() {
                        painter.rect_filled(
                            btn_rect.shrink(1.0),
                            CornerRadius::same(2),
                            c(sem.role(Role::Neutral).background.hover),
                        );
                    }
                    let icon_ink = if off {
                        c(sem.text.disabled)
                    } else if btn_r.hovered() {
                        c(sem.text.primary)
                    } else {
                        c(sem.text.muted)
                    };
                    if let Some(icon) = Icon::by_name(icon_name) {
                        let r = Rect::from_center_size(btn_rect.center(), Vec2::splat(10.0));
                        icon.paint(painter, r, icon_ink);
                    }
                }

                if has_error && focused {
                    ring_corners_in(ui, field_rect, corners, danger);
                } else {
                    let (rule_h, rule_ink) = if off {
                        (HAIRLINE, c(sem.role(Role::Neutral).border.disabled))
                    } else if has_error {
                        (meridian_design::focus::RING_WIDTH, danger)
                    } else if focused {
                        (meridian_design::focus::RING_WIDTH, c(sem.borders.focus))
                    } else {
                        (
                            HAIRLINE,
                            lerp_color(c(sem.borders.control), c(sem.text.primary), hover_t),
                        )
                    };
                    let foot = Rect::from_min_max(
                        Pos2::new(field_rect.left(), field_rect.bottom() - rule_h),
                        field_rect.max,
                    );
                    painter.rect_filled(foot, meridian_design::radius::NONE, rule_ink);
                }
            }

            // Lay out and paint the message AFTER steppers and TextEdit update
            // `state.invalid` so error appearance and recovery stay coherent on
            // the same frame.
            if let Some(m) = final_error.or(input.help) {
                let ink = if final_error.is_some() {
                    let red = if dark { RED_DARK } else { RED_LIGHT };
                    c(red[10])
                } else {
                    c(sem.text.muted)
                };
                let galley = layout_line(ui, m, t.label_size, ink, width);
                let (r, _) = ui
                    .allocate_exact_size(galley.size().max(Vec2::new(width, 0.0)), Sense::hover());
                if ui.is_rect_visible(r) {
                    ui.painter().galley(r.min, galley, Color32::PLACEHOLDER);
                }
            }

            let invalid = state.invalid;
            (
                field_rect,
                box_response,
                response,
                changed,
                submitted,
                invalid,
            )
        })
        .inner;
    let _ = (field_rect, box_response);

    ui.ctx().data_mut(|d| d.insert_temp(state_key, state));

    NumberInputResponse {
        response,
        changed,
        submitted,
        invalid,
    }
}
