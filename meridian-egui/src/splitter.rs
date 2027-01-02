//! The splitter: an interactive resize handle between panels or rails.
//!
//! Draws a quiet `1px` hairline at rest that reveals a centred rounded grip
//! pill on hover, drag, or keyboard focus (`DURATION_MICRO_S`, snapping under
//! reduced motion and settling to zero idle repaints). Dragging adjusts the
//! caller's `size`, keyboard arrows resize while focused (with `Shift` for fine
//! `4px` steps, `Home`/`End` for bounds), and double-clicking (or pressing
//! `Enter`/`Space` while focused) resets `size` back to its default.

use egui::accesskit::Role as AccessRole;
use egui::{CornerRadius, CursorIcon, Key, Modifiers, Rect, Sense, Vec2};
use meridian_design::control::{CHROME_MD, HAIRLINE};
use meridian_design::{radius, semantic};

use crate::motion::{animate_eased, lerp_color, motion_settings, scale_alpha, DURATION_MICRO_S};
use crate::theme::to_color32;
use crate::widgets::focus_ring;
use crate::MeridianUi;

/// Which axis a [`Splitter`] divides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SplitterAxis {
    /// A vertical handle dividing left and right panels (resizes width).
    #[default]
    Vertical,
    /// A horizontal handle dividing top and bottom panels (resizes height).
    Horizontal,
}

/// Configuration for [`splitter`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Splitter<'a> {
    axis: SplitterAxis,
    default_size: f32,
    min_size: f32,
    max_size: f32,
    inverted: bool,
    accessible_name: &'a str,
}

impl<'a> Splitter<'a> {
    /// A vertical splitter that resets to `default_size` on double-click.
    pub const fn new(default_size: f32) -> Self {
        Self {
            axis: SplitterAxis::Vertical,
            default_size,
            min_size: 160.0,
            max_size: 560.0,
            inverted: false,
            accessible_name: "Resize panel",
        }
    }

    /// Switch to a horizontal handle dividing top and bottom panels.
    pub const fn horizontal(mut self) -> Self {
        self.axis = SplitterAxis::Horizontal;
        self
    }

    /// Set the explicit [`SplitterAxis`].
    pub const fn axis(mut self, axis: SplitterAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Clamp the resized panel between `min` and `max` logical pixels.
    pub const fn bounds(mut self, min: f32, max: f32) -> Self {
        self.min_size = min;
        self.max_size = max;
        self
    }

    /// Invert drag and arrow direction for a handle sitting on the leading edge
    /// of a trailing rail (such as a right-hand inspector where dragging left
    /// widens the rail).
    pub const fn inverted(mut self, inverted: bool) -> Self {
        self.inverted = inverted;
        self
    }

    /// Name announced to assistive technology for this resize handle.
    pub const fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = name;
        self
    }
}

/// What [`splitter`] hands back.
#[derive(Clone, Debug)]
pub struct SplitterResponse {
    /// The handle's interactive response.
    pub response: egui::Response,
    /// `true` when `size` changed this frame (via drag, keyboard, or reset).
    pub changed: bool,
    /// `true` when `size` was reset to `default_size` this frame.
    pub reset: bool,
}

/// Draw a resizable handle that mutates `size` within `config`'s bounds.
pub fn splitter(ui: &mut egui::Ui, config: Splitter<'_>, size: &mut f32) -> SplitterResponse {
    let t = ui.tokens();
    let hit_thickness = t.space[4];
    let alloc = match config.axis {
        SplitterAxis::Vertical => Vec2::new(hit_thickness, ui.available_height().max(CHROME_MD)),
        SplitterAxis::Horizontal => Vec2::new(ui.available_width().max(CHROME_MD), hit_thickness),
    };
    let (rect, response) = ui.allocate_exact_size(alloc, Sense::click_and_drag());

    let (min_bound, max_bound) = if config.min_size <= config.max_size {
        (config.min_size, config.max_size)
    } else {
        (config.max_size, config.min_size)
    };
    let default_clamped = config.default_size.clamp(min_bound, max_bound);
    let sign = if config.inverted { -1.0 } else { 1.0 };

    let mut changed = false;
    let mut reset = false;

    #[derive(Clone, Copy, Debug, Default)]
    struct DragAnchor {
        active: bool,
        start_size: f32,
        accum_delta: f32,
    }
    let drag_key = response.id.with("splitter_drag_anchor");

    if response.double_clicked() {
        ui.ctx().data_mut(|d| d.remove_temp::<DragAnchor>(drag_key));
        if (*size - default_clamped).abs() > 1e-3 {
            *size = default_clamped;
            changed = true;
        }
        reset = true;
    } else if response.dragged() {
        let delta = match config.axis {
            SplitterAxis::Vertical => response.drag_delta().x,
            SplitterAxis::Horizontal => response.drag_delta().y,
        };
        let mut drag = ui
            .ctx()
            .data(|d| d.get_temp::<DragAnchor>(drag_key))
            .unwrap_or_default();
        if response.drag_started() || !drag.active {
            drag = DragAnchor {
                active: true,
                start_size: *size,
                accum_delta: 0.0,
            };
        }
        drag.accum_delta += delta;
        ui.ctx().data_mut(|d| d.insert_temp(drag_key, drag));
        let next = (drag.start_size + sign * drag.accum_delta).clamp(min_bound, max_bound);
        if (next - *size).abs() > 1e-3 {
            *size = next;
            changed = true;
        }
    } else {
        ui.ctx().data_mut(|d| d.remove_temp::<DragAnchor>(drag_key));
    }

    if response.has_focus() {
        // Lock arrow keys along the splitter's resize axis so egui's
        // directional focus navigation does not jump off the splitter onto an
        // adjacent pane's control; leave `tab: false` so Tab / Shift+Tab still
        // traverse cleanly.
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    horizontal_arrows: config.axis == SplitterAxis::Vertical,
                    vertical_arrows: config.axis == SplitterAxis::Horizontal,
                    ..Default::default()
                },
            );
        });
        let step = if ui.input(|i| i.modifiers.shift) {
            t.space[2]
        } else {
            t.space[6]
        };
        let (dec_key, inc_key) = match config.axis {
            SplitterAxis::Vertical => (Key::ArrowLeft, Key::ArrowRight),
            SplitterAxis::Horizontal => (Key::ArrowUp, Key::ArrowDown),
        };
        let mut kb_delta = 0.0_f32;
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, inc_key))
            || ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, inc_key))
        {
            kb_delta += sign * step;
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, dec_key))
            || ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, dec_key))
        {
            kb_delta -= sign * step;
        }
        if kb_delta.abs() > 0.0 {
            let next = (*size + kb_delta).clamp(min_bound, max_bound);
            if (next - *size).abs() > 1e-3 {
                *size = next;
                changed = true;
            }
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Home)) {
            if (*size - min_bound).abs() > 1e-3 {
                *size = min_bound;
                changed = true;
            }
        } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::End)) {
            if (*size - max_bound).abs() > 1e-3 {
                *size = max_bound;
                changed = true;
            }
        } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
            || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space))
        {
            if (*size - default_clamped).abs() > 1e-3 {
                *size = default_clamped;
                changed = true;
            }
            reset = true;
        }
    }

    if response.hovered() || response.dragged() {
        let cursor = match config.axis {
            SplitterAxis::Vertical => CursorIcon::ResizeHorizontal,
            SplitterAxis::Horizontal => CursorIcon::ResizeVertical,
        };
        ui.ctx().set_cursor_icon(cursor);
    }

    let label = config.accessible_name.to_owned();
    let current_val = f64::from(*size);
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(AccessRole::Splitter);
        node.set_label(label);
        node.set_numeric_value(current_val);
        node.set_min_numeric_value(f64::from(min_bound));
        node.set_max_numeric_value(f64::from(max_bound));
    });

    if ui.is_rect_visible(rect) {
        let sem = semantic(ui.visuals().dark_mode);
        let settings = motion_settings(ui.ctx());
        let active = response.dragged() || response.has_focus();
        let engaged = active || response.hovered();

        let (hover_t, _) = animate_eased(
            ui.ctx(),
            response.id.with("splitter_hover"),
            if engaged { 1.0 } else { 0.0 },
            DURATION_MICRO_S,
            settings.reduced_motion,
        );
        let (active_t, _) = animate_eased(
            ui.ctx(),
            response.id.with("splitter_active"),
            if active { 1.0 } else { 0.0 },
            DURATION_MICRO_S,
            settings.reduced_motion,
        );

        let painter = ui.painter();
        let line_color = lerp_color(
            to_color32(sem.borders.subtle),
            to_color32(sem.borders.focus),
            active_t,
        );
        let line_rect = match config.axis {
            SplitterAxis::Vertical => {
                Rect::from_center_size(rect.center(), Vec2::new(HAIRLINE, rect.height()))
            }
            SplitterAxis::Horizontal => {
                Rect::from_center_size(rect.center(), Vec2::new(rect.width(), HAIRLINE))
            }
        };
        painter.rect_filled(line_rect, radius::NONE, line_color);

        if hover_t > 0.001 {
            let grip_len = match config.axis {
                SplitterAxis::Vertical => (rect.height() - t.space[3] * 2.0).clamp(8.0, CHROME_MD),
                SplitterAxis::Horizontal => (rect.width() - t.space[3] * 2.0).clamp(8.0, CHROME_MD),
            };
            let grip_thickness = 3.0;
            let grip_size = match config.axis {
                SplitterAxis::Vertical => Vec2::new(grip_thickness, grip_len),
                SplitterAxis::Horizontal => Vec2::new(grip_len, grip_thickness),
            };
            let grip_color = scale_alpha(
                lerp_color(
                    to_color32(sem.borders.strong),
                    to_color32(sem.borders.focus),
                    active_t,
                ),
                hover_t,
            );
            painter.rect_filled(
                Rect::from_center_size(rect.center(), grip_size),
                CornerRadius::same(2),
                grip_color,
            );
        }

        if response.has_focus() {
            focus_ring(ui, rect, radius::CHIP);
        }
    }

    SplitterResponse {
        response,
        changed,
        reset,
    }
}
