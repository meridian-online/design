//! The toggle group: a compact single- or multi-option strip of icon and label
//! toggle buttons inside one sunken track.
//!
//! Shares the sunken `0.5 px`-ringed track grammar of [`crate::segmented()`],
//! supporting independent per-item pressed states (for chart mark options,
//! alignment controls, or view filters) as well as mutually exclusive groups
//! controlled by the caller.
//!
//! **Single Tab stop with roving arrow focus:** Only the group's active roving
//! item participates in the Tab order; while focused, `ArrowLeft` / `ArrowRight`
//! (and `Home` / `End`) move focus across available items, and `Space` or
//! `Enter` toggles the focused item.

use egui::accesskit::{Role as AccessRole, Toggled};
use egui::{
    Color32, CornerRadius, Key, Modifiers, Pos2, Rect, Sense, Stroke, StrokeKind, UiBuilder, Vec2,
};
use meridian_design::control::{CHROME_MD, CHROME_SM, ICON_SM};
use meridian_design::{semantic, Role};

use crate::button::{label_galley, mark_unavailable};
use crate::icons::Icon;
use crate::motion::{
    animate_eased, control_ring, control_shadow, lerp_color, motion_settings, paint_soft_shadow,
    scale_rect_centered, DURATION_MICRO_S, PRESS_SCALE,
};
use crate::theme::to_color32;
use crate::widgets::{cap_centred_galley_top, focus_ring_corners};
use crate::MeridianUi;

/// One item in a [`ToggleGroup`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ToggleItem<'a> {
    label: &'a str,
    icon: Option<&'a Icon>,
    icon_only: bool,
    pressed: bool,
    reason: Option<&'a str>,
}

impl<'a> ToggleItem<'a> {
    /// A toggle item labelled `label` with pressed state `pressed`.
    pub const fn new(label: &'a str, pressed: bool) -> Self {
        Self {
            label,
            icon: None,
            icon_only: false,
            pressed,
            reason: None,
        }
    }

    /// An icon-only toggle item whose `label` names it for assistive
    /// technology.
    pub const fn icon_only(icon: &'a Icon, label: &'a str, pressed: bool) -> Self {
        Self {
            label,
            icon: Some(icon),
            icon_only: true,
            pressed,
            reason: None,
        }
    }

    /// A leading icon beside the label.
    pub const fn icon(mut self, icon: &'a Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The item cannot be toggled now, for `reason` (the caller's sentence).
    pub const fn unavailable(mut self, reason: &'a str) -> Self {
        self.reason = Some(reason);
        self
    }
}

/// Configuration for [`toggle_group`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ToggleGroup<'a> {
    items: &'a [ToggleItem<'a>],
    dense: bool,
    accessible_name: Option<&'a str>,
}

impl<'a> ToggleGroup<'a> {
    /// A toggle group over `items`, `28 px` (`CHROME_MD`) tall.
    pub const fn new(items: &'a [ToggleItem<'a>]) -> Self {
        Self {
            items,
            dense: false,
            accessible_name: None,
        }
    }

    /// The dense rung: `24 px` (`CHROME_SM`) tall.
    pub const fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    /// Accessible name for the group (`"Chart marks"`), read by assistive
    /// technology and not drawn.
    pub const fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }

    const fn height(&self) -> f32 {
        if self.dense {
            CHROME_SM
        } else {
            CHROME_MD
        }
    }
}

/// What [`toggle_group`] hands back.
#[derive(Clone, Debug)]
pub struct ToggleGroupResponse {
    /// The whole group's response.
    pub response: egui::Response,
    /// The index of the item clicked or toggled via keyboard this frame.
    pub toggled: Option<usize>,
    /// An unavailable item has the pointer over it: its index and rect, for
    /// anchoring a reason popover.
    pub pointed_unavailable: Option<(usize, Rect)>,
}

fn item_width(ui: &egui::Ui, item: &ToggleItem<'_>, height: f32) -> f32 {
    let t = ui.tokens();
    let inset = t.space[1];
    if item.icon_only {
        return height - 2.0 * inset;
    }
    let pad = t.space[3];
    let icon_w = item.icon.map_or(0.0, |_| ICON_SM + t.icon_label_gap);
    let label_w = label_galley(ui, item.label, Color32::PLACEHOLDER, f32::INFINITY)
        .size()
        .x
        .ceil();
    pad + icon_w + label_w + pad
}

fn step_available(items: &[ToggleItem<'_>], from: usize, delta: isize) -> Option<usize> {
    let len = items.len();
    if len == 0 {
        return None;
    }
    for step in 1..=len {
        let idx = ((from as isize + delta * step as isize).rem_euclid(len as isize)) as usize;
        if items[idx].reason.is_none() {
            return Some(idx);
        }
    }
    None
}

/// Draw a toggle group and report any item toggled this frame.
pub fn toggle_group(ui: &mut egui::Ui, group: ToggleGroup<'_>) -> ToggleGroupResponse {
    let count = group.items.len();
    if count == 0 {
        let (_, response) = ui.allocate_exact_size(Vec2::ZERO, Sense::hover());
        return ToggleGroupResponse {
            response,
            toggled: None,
            pointed_unavailable: None,
        };
    }

    let t = ui.tokens();
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let settings = motion_settings(ui.ctx());
    let height = group.height();
    let inset = t.space[1];
    let item_gap = t.space[1];
    let widths: Vec<f32> = group
        .items
        .iter()
        .map(|item| item_width(ui, item, height))
        .collect();
    let total_w =
        2.0 * inset + widths.iter().sum::<f32>() + item_gap * (count.saturating_sub(1) as f32);

    let (rect, response) = ui.allocate_exact_size(Vec2::new(total_w, height), Sense::hover());
    let roving_key = response.id.with("toggle_group_roving");
    let first_avail = group
        .items
        .iter()
        .position(|i| i.reason.is_none() && i.pressed)
        .or_else(|| group.items.iter().position(|i| i.reason.is_none()));

    let mut roving_idx = ui
        .ctx()
        .data(|d| d.get_temp::<usize>(roving_key))
        .filter(|&i| i < count && group.items[i].reason.is_none())
        .or(first_avail)
        .unwrap_or(0);

    // Paint the outer sunken track first so item pills and focus rings sit on top.
    let track_corners = CornerRadius::same(t.radius_control.round() as u8);
    if ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            track_corners,
            to_color32(sem.surfaces.sunken),
            Stroke::new(t.surface_ring, control_ring(dark, 0.0)),
            StrokeKind::Inside,
        );
    }

    let child = ui.new_child(UiBuilder::new().max_rect(rect).id_salt(response.id));
    child
        .ctx()
        .accesskit_node_builder(child.unique_id(), |node| {
            node.set_role(AccessRole::Group);
            if let Some(name) = group.accessible_name {
                node.set_label(name);
            }
        });

    let mut item_rects = Vec::with_capacity(count);
    let mut x = rect.left() + inset;
    let pill_h = (height - 2.0 * inset).max(1.0);
    for &w in &widths {
        item_rects.push(Rect::from_min_size(
            Pos2::new(x, rect.top() + inset),
            Vec2::new(w, pill_h),
        ));
        x += w + item_gap;
    }

    let item_ids: Vec<egui::Id> = (0..count)
        .map(|i| response.id.with(("toggle_item", i)))
        .collect();

    // Sense each item: only the active roving index takes Tab focus, while all
    // available items remain clickable by pointer.
    let mut toggled = None;
    let mut pointed_unavailable = None;
    let mut focused_idx = None;
    let mut responses = Vec::with_capacity(count);

    for (i, item) in group.items.iter().enumerate() {
        let off = item.reason.is_some();
        let sense = if off {
            Sense::hover()
        } else if i == roving_idx {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let r = child.interact(item_rects[i], item_ids[i], sense);
        r.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Button, !off, item.pressed, item.label)
        });
        child.ctx().accesskit_node_builder(r.id, |node| {
            node.set_toggled(Toggled::from(item.pressed));
        });
        if let Some(reason) = item.reason {
            mark_unavailable(child.ctx(), r.id, reason);
            if r.hovered() {
                pointed_unavailable = Some((i, item_rects[i]));
            }
        } else {
            if r.has_focus() {
                focused_idx = Some(i);
            }
            if r.clicked() {
                roving_idx = i;
                toggled = Some(i);
            }
        }
        responses.push(r);
    }

    // Lock arrow keys against egui's built-in directional focus navigation so
    // ArrowLeft/ArrowRight/ArrowUp/ArrowDown rove inside the group even when
    // another focusable widget sits adjacent to it. Leave `tab: false` so Tab
    // and Shift+Tab still exit the single Tab stop cleanly.
    if let Some(cur) = focused_idx {
        let mut next_focus = None;
        child.ctx().input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowRight)
                || i.consume_key(Modifiers::NONE, Key::ArrowDown)
            {
                next_focus = step_available(group.items, cur, 1);
            } else if i.consume_key(Modifiers::NONE, Key::ArrowLeft)
                || i.consume_key(Modifiers::NONE, Key::ArrowUp)
            {
                next_focus = step_available(group.items, cur, -1);
            } else if i.consume_key(Modifiers::NONE, Key::Home) {
                next_focus = group.items.iter().position(|it| it.reason.is_none());
            } else if i.consume_key(Modifiers::NONE, Key::End) {
                next_focus = group.items.iter().rposition(|it| it.reason.is_none());
            }
        });
        let active_id = if let Some(next) = next_focus {
            roving_idx = next;
            child.ctx().memory_mut(|m| m.request_focus(item_ids[next]));
            item_ids[next]
        } else {
            item_ids[cur]
        };
        child.ctx().memory_mut(|m| {
            m.set_focus_lock_filter(
                active_id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            );
        });
    }

    child
        .ctx()
        .data_mut(|d| d.insert_temp(roving_key, roving_idx));

    // Paint each item pill, icon, label, and keyboard focus ring.
    if child.is_rect_visible(rect) {
        let pill_radius = (t.radius_control - inset).max(0.0);
        let pill_corners = CornerRadius::same(pill_radius.round() as u8);
        let c = to_color32;
        let neutral = sem.role(Role::Neutral);
        let painter = child.painter();

        for (i, item) in group.items.iter().enumerate() {
            let r = &responses[i];
            let off = item.reason.is_some();
            let hovered = !off && r.hovered();
            let down = !off && r.is_pointer_button_down_on();
            let focused = !off && r.has_focus();

            let (hover_t, _) = animate_eased(
                child.ctx(),
                r.id.with("tg_hover"),
                if hovered { 1.0 } else { 0.0 },
                DURATION_MICRO_S,
                settings.reduced_motion,
            );
            let (press_t, _) = animate_eased(
                child.ctx(),
                r.id.with("tg_press"),
                if down { 1.0 } else { 0.0 },
                DURATION_MICRO_S,
                settings.reduced_motion,
            );
            let scale = if settings.reduced_motion || off {
                1.0
            } else {
                1.0 - (1.0 - PRESS_SCALE) * press_t
            };
            let paint_rect = scale_rect_centered(item_rects[i], scale);

            if item.pressed {
                let fill = if off {
                    c(neutral.background.disabled)
                } else {
                    lerp_color(
                        c(sem.surfaces.raised),
                        c(sem.rows.selected_background),
                        0.35 + 0.15 * hover_t,
                    )
                };
                if !off {
                    paint_soft_shadow(
                        painter,
                        paint_rect,
                        pill_corners,
                        control_shadow(dark, hover_t),
                    );
                }
                let ring = if focused {
                    Color32::TRANSPARENT
                } else if off {
                    c(neutral.border.disabled)
                } else {
                    control_ring(dark, hover_t)
                };
                painter.rect(
                    paint_rect,
                    pill_corners,
                    fill,
                    Stroke::new(t.surface_ring, ring),
                    StrokeKind::Inside,
                );
            } else if !off && hover_t > 0.001 {
                let fill = lerp_color(Color32::TRANSPARENT, c(neutral.background.hover), hover_t);
                painter.rect_filled(paint_rect, pill_corners, fill);
            }

            if focused {
                focus_ring_corners(&child, paint_rect, pill_corners);
            }

            let ink = if off {
                c(sem.text.disabled)
            } else if item.pressed {
                c(sem.text.link)
            } else {
                lerp_color(c(sem.text.secondary), c(sem.text.primary), hover_t)
            };

            let ir = item_rects[i];
            if item.icon_only {
                if let Some(icon) = item.icon {
                    let icon_rect = Rect::from_center_size(ir.center(), Vec2::splat(ICON_SM));
                    icon.paint(painter, icon_rect, ink);
                }
            } else {
                let mut left = ir.left() + t.space[3];
                if let Some(icon) = item.icon {
                    let icon_rect = Rect::from_center_size(
                        Pos2::new(left + ICON_SM * 0.5, ir.center().y),
                        Vec2::splat(ICON_SM),
                    );
                    icon.paint(painter, icon_rect, ink);
                    left += ICON_SM + t.icon_label_gap;
                }
                let room = (ir.right() - t.space[3] - left).max(0.0);
                let galley = label_galley(&child, item.label, ink, room);
                let top = cap_centred_galley_top(painter, &galley, ir.center().y);
                painter.galley(Pos2::new(left, top), galley, ink);
            }
        }
    }

    ToggleGroupResponse {
        response,
        toggled,
        pointed_unavailable,
    }
}
