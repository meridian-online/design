//! Anchored [`select`] and searchable [`combobox`] dropdown controls.
//!
//! Both share Crisp Studio's control trigger (`28 px` `CHROME_MD`, or `24 px`
//! `CHROME_SM` with `.dense()`, `0.5 px` surface ring, diffused control shadow,
//! trailing chevron) and concentric `LIST_INSET` (`4 px`) menu popover with a
//! gliding `6 px` row highlight pill (`row_highlight_scope`).
//!
//! **Keyboard contract:** When closed, the control is a single Tab stop.
//! Pressing `Enter`, `Space`, `ArrowDown`, or `ArrowUp` opens the list. While
//! open, `ArrowDown` / `ArrowUp` / `Home` / `End` rove across options, `Enter`
//! confirms (closing single-select and restoring focus to the trigger; toggling
//! in multi-select combobox), and `Escape` consumes the key, closes the popup
//! without committing, and restores keyboard focus directly to the trigger.
//!
//! Reveal and hover transitions snap on frame zero under reduced motion and
//! stop requesting repaints once settled (`t >= 1.0`).

use std::hash::Hash;

use egui::accesskit::{Role as AccessRole, Toggled};
use egui::epaint::text::{FontId, LayoutJob, TextFormat};
use egui::{
    Align, Color32, CornerRadius, Id, Key, Layout, Margin, Modifiers, Order, PointerButton, Pos2,
    Rect, Sense, Stroke, StrokeKind, TextEdit, UiBuilder, Vec2,
};
use meridian_design::control::{CHROME_MD, CHROME_SM, HAIRLINE, ICON_SM, ROW_BAR_WIDTH};
use meridian_design::typography::CHART_LABEL_SIZE;
use meridian_design::{radius, semantic, Role};

use crate::button::{label_galley, mark_unavailable};
use crate::checkbox::{paint_checkbox_box, CheckState, CheckboxBoxPaint};
use crate::icons::Icon;
use crate::motion::{
    animate_eased, animate_eased_from, clear_transition, control_ring, control_shadow, lerp_color,
    motion_settings, paint_soft_shadow, register_row_highlight, reset_row_highlight,
    row_highlight_scope_id, scale_alpha, DURATION_MICRO_S, DURATION_SPATIAL_S,
};
use crate::overlay::{overlay_surface, with_overlay_ground};
use crate::theme::to_color32;
use crate::widgets::{cap_centred_galley_top, focus_ring};
use crate::MeridianUi;

/// One selectable option shared by [`Select`] and [`Combobox`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct SelectOption<'a> {
    label: &'a str,
    detail: Option<&'a str>,
    reason: Option<&'a str>,
}

impl<'a> SelectOption<'a> {
    /// An option labelled `label`.
    pub const fn new(label: &'a str) -> Self {
        Self {
            label,
            detail: None,
            reason: None,
        }
    }

    /// Optional secondary detail text shown in muted ink on the row.
    pub const fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    /// The option cannot be chosen now, for `reason` (the caller's sentence).
    pub const fn unavailable(mut self, reason: &'a str) -> Self {
        self.reason = Some(reason);
        self
    }
}

/// Configuration for [`select`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Select<'a, S: Hash> {
    id_salt: S,
    options: &'a [SelectOption<'a>],
    selected: Option<usize>,
    open: bool,
    placeholder: &'a str,
    dense: bool,
    reason: Option<&'a str>,
    accessible_name: Option<&'a str>,
}

impl<'a, S: Hash> Select<'a, S> {
    /// A single-select dropdown keyed by `id_salt` over `options` with
    /// `selected` chosen.
    pub const fn new(id_salt: S, options: &'a [SelectOption<'a>], selected: Option<usize>) -> Self {
        Self {
            id_salt,
            options,
            selected,
            open: false,
            placeholder: "Choose…",
            dense: false,
            reason: None,
            accessible_name: None,
        }
    }

    /// Whether the dropdown list is currently open (caller-owned state).
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Placeholder shown when `selected` is `None`.
    pub const fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }

    /// The dense rung: `24 px` (`CHROME_SM`) tall.
    pub const fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    /// The select cannot be opened now, for `reason` (the caller's sentence).
    pub const fn unavailable(mut self, reason: &'a str) -> Self {
        self.reason = Some(reason);
        self
    }

    /// Accessible name read by assistive technology.
    pub const fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }
}

/// What [`select`] hands back.
#[derive(Clone, Debug)]
pub struct SelectResponse {
    /// The trigger button's response.
    pub response: egui::Response,
    /// Updated open state for the caller to store.
    pub open: bool,
    /// Newly picked option index when the user chose one this frame.
    pub changed: Option<usize>,
    /// The popup was dismissed via `Escape` or an outside click this frame.
    pub dismissed: bool,
    /// Trigger rect when unavailable and hovered, for anchoring a reason
    /// popover.
    pub pointed_unavailable: Option<Rect>,
}

/// Configuration for [`combobox`].
#[must_use]
pub struct Combobox<'a, S: Hash> {
    id_salt: S,
    options: &'a [SelectOption<'a>],
    query: &'a mut String,
    selected: Option<usize>,
    selected_many: Option<&'a [usize]>,
    open: bool,
    placeholder: &'a str,
    search_placeholder: &'a str,
    dense: bool,
    reason: Option<&'a str>,
    accessible_name: Option<&'a str>,
}

impl<'a, S: Hash> Combobox<'a, S> {
    /// A searchable combobox keyed by `id_salt` over `options`, editing
    /// `query`. Defaults to single-select; call [`Combobox::selected`] or
    /// [`Combobox::selected_many`] to pass the current selection.
    pub fn new(id_salt: S, options: &'a [SelectOption<'a>], query: &'a mut String) -> Self {
        Self {
            id_salt,
            options,
            query,
            selected: None,
            selected_many: None,
            open: false,
            placeholder: "Choose…",
            search_placeholder: "Search…",
            dense: false,
            reason: None,
            accessible_name: None,
        }
    }

    /// Current selection for single-select mode.
    pub const fn selected(mut self, index: Option<usize>) -> Self {
        self.selected = index;
        self.selected_many = None;
        self
    }

    /// Current selected indices for multi-select mode. Choosing an item keeps
    /// the popover open and reports the toggled index in
    /// [`ComboboxResponse::changed`].
    pub const fn selected_many(mut self, indices: &'a [usize]) -> Self {
        self.selected_many = Some(indices);
        self.selected = None;
        self
    }

    /// Whether the combobox popover is currently open (caller-owned state).
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Trigger placeholder shown when nothing is selected.
    pub const fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }

    /// Placeholder shown inside the popover's search input.
    pub const fn search_placeholder(mut self, text: &'a str) -> Self {
        self.search_placeholder = text;
        self
    }

    /// The dense rung: `24 px` (`CHROME_SM`) tall.
    pub const fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    /// The combobox cannot be opened now, for `reason`.
    pub const fn unavailable(mut self, reason: &'a str) -> Self {
        self.reason = Some(reason);
        self
    }

    /// Accessible name read by assistive technology.
    pub const fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }
}

/// What [`combobox`] hands back.
#[derive(Clone, Debug)]
pub struct ComboboxResponse {
    /// The trigger button's response.
    pub response: egui::Response,
    /// Updated open state for the caller to store.
    pub open: bool,
    /// Index of the option chosen (single-select) or toggled (multi-select)
    /// this frame.
    pub changed: Option<usize>,
    /// The popover was dismissed via `Escape` or an outside click this frame.
    pub dismissed: bool,
    /// Trigger rect when unavailable and hovered, for anchoring a reason
    /// popover.
    pub pointed_unavailable: Option<Rect>,
}

/// Place a dropdown popup below `anchor`, flipping above when there is no
/// room, then clamping wholly onto `screen`.
pub(crate) fn place_below(anchor: Rect, size: Vec2, screen: Rect, gap: f32) -> Pos2 {
    let mut y = anchor.max.y + gap;
    if y + size.y > screen.max.y && anchor.min.y - gap - size.y >= screen.min.y {
        y = anchor.min.y - gap - size.y;
    }
    let x = anchor.min.x.min(screen.max.x - size.x).max(screen.min.x);
    let y = y.min(screen.max.y - size.y).max(screen.min.y);
    Pos2::new(x, y)
}

/// Configuration for [`paint_dropdown_trigger`].
pub(crate) struct DropdownTriggerSpec<'a> {
    pub id: Id,
    pub width: f32,
    pub height: f32,
    pub label: &'a str,
    pub is_placeholder: bool,
    pub open: bool,
    pub off: bool,
    pub leading_icon: Option<&'a Icon>,
    pub badge: Option<&'a str>,
    pub accessible_name: Option<&'a str>,
    pub reason: Option<&'a str>,
}

/// Paint a standard Crisp Studio dropdown trigger button (shared by `select`,
/// `combobox`, and `filter_menu`).
pub(crate) fn paint_dropdown_trigger(
    ui: &mut egui::Ui,
    spec: DropdownTriggerSpec<'_>,
) -> egui::Response {
    let DropdownTriggerSpec {
        id,
        width,
        height,
        label,
        is_placeholder,
        open,
        off,
        leading_icon,
        badge,
        accessible_name,
        reason,
    } = spec;
    let t = ui.tokens();
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let c = to_color32;
    let settings = motion_settings(ui.ctx());

    let sense = if off { Sense::hover() } else { Sense::click() };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let response = ui.interact(rect, id, sense);

    let a11y_label = accessible_name.unwrap_or(label);
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, !off, a11y_label));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(AccessRole::ComboBox);
        if !a11y_label.is_empty() {
            node.set_label(a11y_label);
        }
        node.set_expanded(open);
    });
    if let Some(r) = reason {
        mark_unavailable(ui.ctx(), response.id, r);
    }

    // Lock vertical arrows against egui's built-in directional focus movement
    // so ArrowDown / ArrowUp open the dropdown instead of moving focus to an
    // adjacent control. Leave `tab: false` so Tab / Shift+Tab still exit cleanly.
    if !off && response.has_focus() {
        ui.ctx().memory_mut(|m| {
            m.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    vertical_arrows: true,
                    ..Default::default()
                },
            );
        });
    }

    if ui.is_rect_visible(rect) {
        let hovered = !off && response.hovered();
        let pressed = !off && response.is_pointer_button_down_on();
        let focused = !off && response.has_focus();
        let (hover_t, _) = animate_eased(
            ui.ctx(),
            id.with("dd_hover"),
            if hovered || open { 1.0 } else { 0.0 },
            DURATION_MICRO_S,
            settings.reduced_motion,
        );

        let neutral = sem.role(Role::Neutral);
        let fill = if off {
            c(neutral.background.disabled)
        } else if pressed {
            c(neutral.background.active)
        } else {
            lerp_color(
                c(neutral.background.base),
                c(neutral.background.hover),
                hover_t,
            )
        };
        let corners = CornerRadius::same(t.radius_control.round() as u8);
        let painter = ui.painter();

        if !off {
            paint_soft_shadow(painter, rect, corners, control_shadow(dark, hover_t));
        }
        let ring = if focused {
            Color32::TRANSPARENT
        } else if off {
            c(neutral.border.disabled)
        } else {
            control_ring(dark, hover_t)
        };
        painter.rect(
            rect,
            corners,
            fill,
            Stroke::new(t.surface_ring, ring),
            StrokeKind::Inside,
        );
        if focused {
            focus_ring(ui, rect, t.radius_control);
        }

        let mut left = rect.left() + t.chrome_pad_x;
        let mut right = rect.right() - t.space[3];
        let centre_y = rect.center().y;

        // Trailing chevron.
        let chevron_ink = if off {
            c(sem.text.disabled)
        } else {
            c(sem.text.muted)
        };
        let chevron_name = if open { "chevron-up" } else { "chevron-down" };
        if let Some(chev) = Icon::by_name(chevron_name) {
            let r = Rect::from_center_size(
                Pos2::new(right - ICON_SM * 0.5, centre_y),
                Vec2::splat(ICON_SM),
            );
            chev.paint(painter, r, chevron_ink);
        }
        right -= ICON_SM + t.space[2];

        // Optional count badge (for filter_menu or multi-select).
        if let Some(b) = badge {
            let badge_galley = label_galley(
                ui,
                b,
                if off {
                    c(sem.text.disabled)
                } else {
                    c(sem.text.link)
                },
                f32::INFINITY,
            );
            let bw = badge_galley.size().x.ceil() + 2.0 * t.space[2];
            let bh = 18.0;
            let badge_rect = Rect::from_min_size(
                Pos2::new(right - bw, centre_y - bh * 0.5),
                Vec2::new(bw, bh),
            );
            painter.rect_filled(
                badge_rect,
                CornerRadius::same(radius::CHIP.round() as u8),
                if off {
                    c(neutral.background.disabled)
                } else {
                    c(sem.rows.selected_background)
                },
            );
            let top = cap_centred_galley_top(painter, &badge_galley, centre_y);
            painter.galley(
                Pos2::new(badge_rect.left() + t.space[2], top),
                badge_galley,
                Color32::PLACEHOLDER,
            );
            right = badge_rect.left() - t.space[2];
        }

        // Optional leading icon.
        if let Some(icon) = leading_icon {
            let ink = if off {
                c(sem.text.disabled)
            } else {
                c(sem.text.secondary)
            };
            let r = Rect::from_center_size(
                Pos2::new(left + ICON_SM * 0.5, centre_y),
                Vec2::splat(ICON_SM),
            );
            icon.paint(painter, r, ink);
            left += ICON_SM + t.icon_label_gap;
        }

        let text_ink = if off {
            c(sem.text.disabled)
        } else if is_placeholder {
            c(sem.text.placeholder)
        } else {
            c(sem.text.primary)
        };
        let galley = label_galley(ui, label, text_ink, (right - left).max(0.0));
        let top = cap_centred_galley_top(painter, &galley, centre_y);
        painter.galley(Pos2::new(left, top), galley, text_ink);
    }

    response
}

fn step_filtered(
    filtered: &[usize],
    options: &[SelectOption<'_>],
    cur: usize,
    delta: isize,
) -> Option<usize> {
    let len = filtered.len();
    if len == 0 {
        return None;
    }
    for step in 1..=len {
        let pos = ((cur as isize + delta * step as isize).rem_euclid(len as isize)) as usize;
        if options[filtered[pos]].reason.is_none() {
            return Some(pos);
        }
    }
    None
}

fn first_available(filtered: &[usize], options: &[SelectOption<'_>]) -> Option<usize> {
    filtered
        .iter()
        .position(|&orig| options[orig].reason.is_none())
}

fn last_available(filtered: &[usize], options: &[SelectOption<'_>]) -> Option<usize> {
    filtered
        .iter()
        .rposition(|&orig| options[orig].reason.is_none())
}

fn detail_galley(ui: &egui::Ui, text: &str, ink: Color32) -> std::sync::Arc<egui::Galley> {
    let job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat::simple(FontId::proportional(CHART_LABEL_SIZE), ink),
    );
    ui.painter().layout_job(job)
}

/// Paint one option row inside `select` or `combobox` popovers: concentric
/// rounded cursor highlight with clipped leading bar, check mark (single) or
/// `16 x 16 px` checkbox (multi), truncated label, optional right-aligned muted
/// detail text, and complete AccessKit role/checked/unavailable semantics.
fn paint_option_row(
    ui: &mut egui::Ui,
    inner_w: f32,
    opt: SelectOption<'_>,
    selected: bool,
    is_cursor: bool,
    multi: bool,
) -> bool {
    let t = ui.tokens();
    let sem = semantic(ui.visuals().dark_mode);
    let c = to_color32;
    let off = opt.reason.is_some();

    let (row_rect, row_r) = ui.allocate_exact_size(
        Vec2::new(inner_w, CHROME_MD),
        if off { Sense::hover() } else { Sense::CLICK },
    );

    row_r.widget_info(|| {
        egui::WidgetInfo::selected(
            if multi {
                egui::WidgetType::Checkbox
            } else {
                egui::WidgetType::Button
            },
            !off,
            selected,
            opt.label,
        )
    });
    ui.ctx().accesskit_node_builder(row_r.id, |node| {
        node.set_role(if multi {
            AccessRole::CheckBox
        } else {
            AccessRole::MenuItem
        });
        node.set_label(opt.label);
        if multi {
            node.set_toggled(Toggled::from(selected));
        }
    });
    if let Some(reason) = opt.reason {
        mark_unavailable(ui.ctx(), row_r.id, reason);
    }

    let corners = CornerRadius::same(t.radius_control.round() as u8);
    if is_cursor {
        ui.painter()
            .rect_filled(row_rect, corners, c(sem.rows.cursor_background));
        let bar_band =
            Rect::from_min_size(row_rect.min, Vec2::new(ROW_BAR_WIDTH, row_rect.height()));
        let bar_clip = ui.clip_rect().intersect(bar_band);
        ui.painter().with_clip_rect(bar_clip).rect_filled(
            row_rect,
            corners,
            c(sem.rows.cursor_bar),
        );
    } else if !off && row_r.hovered() {
        let _ = register_row_highlight(ui.ctx(), row_rect, true);
    }

    let centre_y = row_rect.center().y;
    let mut left = row_rect.left() + t.space[3];
    if multi {
        let box_rect = Rect::from_min_size(Pos2::new(left, centre_y - 8.0), Vec2::splat(16.0));
        paint_checkbox_box(
            ui,
            box_rect,
            CheckboxBoxPaint {
                state: CheckState::from(selected),
                hovered: row_r.hovered(),
                pressed: row_r.is_pointer_button_down_on(),
                focused: false,
                off,
                id: None,
            },
        );
        left = box_rect.right() + t.space[3];
    } else {
        if selected {
            if let Some(check) = Icon::by_name("check") {
                let icon_rect = Rect::from_center_size(
                    Pos2::new(left + ICON_SM * 0.5, centre_y),
                    Vec2::splat(ICON_SM),
                );
                let check_ink = if off {
                    c(sem.text.disabled)
                } else {
                    c(sem.text.primary)
                };
                check.paint(ui.painter(), icon_rect, check_ink);
            }
        }
        left += ICON_SM + t.icon_label_gap;
    }

    let mut right = row_rect.right() - t.space[3];
    if let Some(detail) = opt.detail {
        let detail_ink = if off {
            c(sem.text.disabled)
        } else {
            c(sem.text.muted)
        };
        let dg = detail_galley(ui, detail, detail_ink);
        let dx = (right - dg.size().x).max(left);
        let dy = cap_centred_galley_top(ui.painter(), &dg, centre_y);
        ui.painter().galley(Pos2::new(dx, dy), dg, detail_ink);
        right = (dx - t.space[3]).max(left);
    }

    let label_ink = if off {
        c(sem.text.disabled)
    } else {
        c(sem.text.primary)
    };
    let g = label_galley(ui, opt.label, label_ink, (right - left).max(0.0));
    let top = cap_centred_galley_top(ui.painter(), &g, centre_y);
    ui.painter().galley(Pos2::new(left, top), g, label_ink);

    !off && row_r.clicked()
}

/// Draw an anchored single-select dropdown.
pub fn select<S: Hash + std::fmt::Debug>(
    ui: &mut egui::Ui,
    config: Select<'_, S>,
) -> SelectResponse {
    let t = ui.tokens();
    let ctx = ui.ctx().clone();
    let off = config.reason.is_some();
    let height = if config.dense { CHROME_SM } else { CHROME_MD };
    let width = ui.available_width().min(t.popover_width).max(120.0);

    let trigger_id = ui.id().with(("meridian_select", &config.id_salt));
    let area_id = trigger_id.with("popup");
    let cursor_key = trigger_id.with("cursor");
    let reveal_id = area_id.with("reveal");
    let glow_id = area_id.with("glow");
    let was_open_key = trigger_id.with("was_open");

    let (display_label, is_placeholder) = match config.selected.and_then(|i| config.options.get(i))
    {
        Some(opt) => (opt.label, false),
        None => (config.placeholder, true),
    };

    let filtered: Vec<usize> = (0..config.options.len()).collect();
    let was_open = ctx
        .data(|d| d.get_temp::<bool>(was_open_key))
        .unwrap_or(false);

    let mut open = !off && config.open;
    let mut changed = None;
    let mut dismissed = false;
    let mut opened_this_frame = false;

    // Strict Escape unwind and open-popup keyboard navigation/commit run BEFORE
    // `paint_dropdown_trigger`, so consuming Enter/Space commits the highlighted
    // option instead of firing the focused trigger's `Sense::click()`.
    if open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        open = false;
        dismissed = true;
        ctx.memory_mut(|m| m.request_focus(trigger_id));
    } else if open && was_open {
        let mut cursor = ctx
            .data(|d| d.get_temp::<usize>(cursor_key))
            .filter(|&i| i < filtered.len())
            .unwrap_or(0);
        let mut commit = false;
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                if let Some(n) = step_filtered(&filtered, config.options, cursor, 1) {
                    cursor = n;
                }
            } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                if let Some(n) = step_filtered(&filtered, config.options, cursor, -1) {
                    cursor = n;
                }
            } else if i.consume_key(Modifiers::NONE, Key::Home) {
                if let Some(n) = first_available(&filtered, config.options) {
                    cursor = n;
                }
            } else if i.consume_key(Modifiers::NONE, Key::End) {
                if let Some(n) = last_available(&filtered, config.options) {
                    cursor = n;
                }
            } else if i.consume_key(Modifiers::NONE, Key::Enter)
                || i.consume_key(Modifiers::NONE, Key::Space)
            {
                commit = true;
            }
        });
        ctx.data_mut(|d| d.insert_temp(cursor_key, cursor));
        if commit {
            if let Some(&orig) = filtered.get(cursor) {
                if config.options[orig].reason.is_none() {
                    changed = Some(orig);
                    open = false;
                    ctx.memory_mut(|m| m.request_focus(trigger_id));
                }
            }
        }
    }

    let response = paint_dropdown_trigger(
        ui,
        DropdownTriggerSpec {
            id: trigger_id,
            width,
            height,
            label: display_label,
            is_placeholder,
            open,
            off,
            leading_icon: None,
            badge: None,
            accessible_name: config.accessible_name,
            reason: config.reason,
        },
    );

    // Opening / toggling from the trigger (pointer click, or keyboard when closed).
    if !off && !dismissed && changed.is_none() {
        if response.clicked() {
            open = !open;
            if open {
                opened_this_frame = true;
            }
        } else if !open && response.has_focus() {
            let trigger_open = ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::ArrowDown)
                    || i.consume_key(Modifiers::NONE, Key::ArrowUp)
            });
            if trigger_open {
                open = true;
                opened_this_frame = true;
            }
        }
    }

    if open && (!was_open || opened_this_frame) {
        clear_transition(&ctx, reveal_id);
        reset_row_highlight(&ctx, glow_id);
        let initial = config
            .selected
            .filter(|&i| i < config.options.len() && config.options[i].reason.is_none())
            .or_else(|| first_available(&filtered, config.options))
            .unwrap_or(0);
        ctx.data_mut(|d| d.insert_temp(cursor_key, initial));
    }

    if open {
        let style = ctx.style_of(ctx.theme());
        let settings = motion_settings(&ctx);
        let (reveal_t, _) = animate_eased_from(
            &ctx,
            reveal_id,
            0.0,
            1.0,
            DURATION_SPATIAL_S,
            settings.reduced_motion,
        );
        let popup_w = width.max(t.popover_width.min(220.0));
        let size = egui::AreaState::load(&ctx, area_id)
            .and_then(|s| s.size)
            .unwrap_or(Vec2::new(popup_w, 0.0));
        let mut pos = place_below(response.rect, size, ctx.content_rect(), t.space[2]);
        if !settings.reduced_motion {
            let offset = 4.0 * (1.0 - reveal_t);
            if pos.y >= response.rect.center().y {
                pos.y -= offset;
            } else {
                pos.y += offset;
            }
        }

        let mut shadow = style.visuals.popup_shadow;
        shadow.color = scale_alpha(shadow.color, reveal_t);
        let mut frame = overlay_surface(&style, t)
            .inner_margin(Margin::same(t.list_inset as i8))
            .shadow(shadow);
        frame.fill = scale_alpha(frame.fill, reveal_t);
        frame.stroke.color = scale_alpha(frame.stroke.color, reveal_t);

        let inner_w = (popup_w - 2.0 * t.surface_ring - 2.0 * t.list_inset).max(80.0);
        let cursor = ctx.data(|d| d.get_temp::<usize>(cursor_key)).unwrap_or(0);
        let mut clicked_opt = None;

        let area = egui::Area::new(area_id)
            .order(Order::Foreground)
            .fixed_pos(pos)
            .constrain(false)
            .fade_in(false)
            .show(&ctx, |ui| {
                frame.show(ui, |ui| {
                    if reveal_t < 1.0 {
                        ui.multiply_opacity(reveal_t);
                    }
                    ui.set_width(inner_w);
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let c_ctx = ui.ctx().clone();
                    with_overlay_ground(&c_ctx, || {
                        row_highlight_scope_id(ui, glow_id, t.radius_control, |ui| {
                            for (pos_idx, &orig_idx) in filtered.iter().enumerate() {
                                let opt = config.options[orig_idx];
                                if paint_option_row(
                                    ui,
                                    inner_w,
                                    opt,
                                    config.selected == Some(orig_idx),
                                    pos_idx == cursor,
                                    false,
                                ) {
                                    clicked_opt = Some(orig_idx);
                                }
                            }
                        });
                    });
                });
            });

        if let Some(pick) = clicked_opt {
            changed = Some(pick);
            open = false;
            ctx.memory_mut(|m| m.request_focus(trigger_id));
        } else {
            let outside = ctx.input(|i| {
                i.pointer.button_pressed(PointerButton::Primary)
                    && i.pointer.interact_pos().is_some_and(|p| {
                        !area.response.rect.contains(p) && !response.rect.contains(p)
                    })
            });
            if outside {
                open = false;
                dismissed = true;
            }
        }
    }

    ctx.data_mut(|d| d.insert_temp(was_open_key, open));

    SelectResponse {
        pointed_unavailable: (off && response.hovered()).then_some(response.rect),
        response,
        open,
        changed,
        dismissed,
    }
}

/// Draw an anchored searchable single- or multi-select combobox.
pub fn combobox<S: Hash + std::fmt::Debug>(
    ui: &mut egui::Ui,
    config: Combobox<'_, S>,
) -> ComboboxResponse {
    let t = ui.tokens();
    let ctx = ui.ctx().clone();
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let c = to_color32;
    let off = config.reason.is_some();
    let height = if config.dense { CHROME_SM } else { CHROME_MD };
    let width = ui.available_width().min(t.popover_width).max(140.0);
    let is_multi = config.selected_many.is_some();

    let trigger_id = ui.id().with(("meridian_combobox", &config.id_salt));
    let area_id = trigger_id.with("popup");
    let search_id = trigger_id.with("search");
    let cursor_key = trigger_id.with("cursor");
    let reveal_id = area_id.with("reveal");
    let glow_id = area_id.with("glow");
    let was_open_key = trigger_id.with("was_open");

    let owned_label;
    let badge_text;
    let (display_label, is_placeholder, badge) = if let Some(many) = config.selected_many {
        if many.is_empty() {
            (config.placeholder, true, None)
        } else if many.len() == 1 {
            let lbl = config
                .options
                .get(many[0])
                .map_or(config.placeholder, |o| o.label);
            (lbl, false, None)
        } else {
            owned_label = format!("{} selected", many.len());
            badge_text = many.len().to_string();
            (owned_label.as_str(), false, Some(badge_text.as_str()))
        }
    } else {
        match config.selected.and_then(|i| config.options.get(i)) {
            Some(opt) => (opt.label, false, None),
            None => (config.placeholder, true, None),
        }
    };

    let mut filtered: Vec<usize> = {
        let q_lower = config.query.trim().to_lowercase();
        config
            .options
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                q_lower.is_empty()
                    || o.label.to_lowercase().contains(&q_lower)
                    || o.detail
                        .is_some_and(|d| d.to_lowercase().contains(&q_lower))
            })
            .map(|(i, _)| i)
            .collect()
    };

    let was_open = ctx
        .data(|d| d.get_temp::<bool>(was_open_key))
        .unwrap_or(false);

    let mut open = !off && config.open;
    let mut changed = None;
    let mut dismissed = false;
    let mut opened_this_frame = false;

    // Strict Escape unwind and open-popup keyboard navigation/commit run BEFORE
    // `paint_dropdown_trigger` and `search_id` so Enter commits/toggles cleanly
    // instead of toggling the trigger closed.
    if open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        open = false;
        dismissed = true;
        ctx.memory_mut(|m| m.request_focus(trigger_id));
    } else if open && was_open {
        let mut cursor = ctx
            .data(|d| d.get_temp::<usize>(cursor_key))
            .filter(|&i| i < filtered.len())
            .or_else(|| first_available(&filtered, config.options))
            .unwrap_or(0);
        let mut commit = false;
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                if let Some(n) = step_filtered(&filtered, config.options, cursor, 1) {
                    cursor = n;
                }
            } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                if let Some(n) = step_filtered(&filtered, config.options, cursor, -1) {
                    cursor = n;
                }
            } else if i.consume_key(Modifiers::NONE, Key::Home) {
                if let Some(n) = first_available(&filtered, config.options) {
                    cursor = n;
                }
            } else if i.consume_key(Modifiers::NONE, Key::End) {
                if let Some(n) = last_available(&filtered, config.options) {
                    cursor = n;
                }
            } else if i.consume_key(Modifiers::NONE, Key::Enter) {
                commit = true;
            }
        });
        ctx.data_mut(|d| d.insert_temp(cursor_key, cursor));
        if commit {
            if let Some(&orig) = filtered.get(cursor) {
                if config.options[orig].reason.is_none() {
                    changed = Some(orig);
                    if !is_multi {
                        open = false;
                        ctx.memory_mut(|m| m.request_focus(trigger_id));
                    }
                }
            }
        }
    }

    let response = paint_dropdown_trigger(
        ui,
        DropdownTriggerSpec {
            id: trigger_id,
            width,
            height,
            label: display_label,
            is_placeholder,
            open,
            off,
            leading_icon: None,
            badge,
            accessible_name: config.accessible_name,
            reason: config.reason,
        },
    );

    if !off && !dismissed && changed.is_none() {
        if response.clicked() {
            open = !open;
            if open {
                opened_this_frame = true;
                // Strip the trigger's opening Enter/Space before focusing the
                // search TextEdit so Enter does not blur it and Space does not
                // insert a leading space into `query`.
                ctx.input_mut(|i| {
                    let _ = i.consume_key(Modifiers::NONE, Key::Enter);
                    let _ = i.consume_key(Modifiers::NONE, Key::Space);
                    i.events
                        .retain(|e| !matches!(e, egui::Event::Text(s) if s == " "));
                });
            }
        } else if !open && response.has_focus() {
            let trigger_open = ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::ArrowDown)
                    || i.consume_key(Modifiers::NONE, Key::ArrowUp)
            });
            if trigger_open {
                open = true;
                opened_this_frame = true;
            }
        }
    }

    let take_search_focus = open && (!was_open || opened_this_frame);
    if take_search_focus {
        clear_transition(&ctx, reveal_id);
        reset_row_highlight(&ctx, glow_id);
        let initial = config
            .selected
            .and_then(|sel| filtered.iter().position(|&orig| orig == sel))
            .or_else(|| first_available(&filtered, config.options))
            .unwrap_or(0);
        ctx.data_mut(|d| d.insert_temp(cursor_key, initial));
        ctx.memory_mut(|m| m.request_focus(search_id));
    }

    if open {
        let style = ctx.style_of(ctx.theme());
        let settings = motion_settings(&ctx);
        let (reveal_t, _) = animate_eased_from(
            &ctx,
            reveal_id,
            0.0,
            1.0,
            DURATION_SPATIAL_S,
            settings.reduced_motion,
        );
        let popup_w = width.max(t.popover_width);
        let size = egui::AreaState::load(&ctx, area_id)
            .and_then(|s| s.size)
            .unwrap_or(Vec2::new(popup_w, 0.0));
        let mut pos = place_below(response.rect, size, ctx.content_rect(), t.space[2]);
        if !settings.reduced_motion {
            let offset = 4.0 * (1.0 - reveal_t);
            if pos.y >= response.rect.center().y {
                pos.y -= offset;
            } else {
                pos.y += offset;
            }
        }

        let mut shadow = style.visuals.popup_shadow;
        shadow.color = scale_alpha(shadow.color, reveal_t);
        let mut frame = overlay_surface(&style, t)
            .inner_margin(Margin::same(t.list_inset as i8))
            .shadow(shadow);
        frame.fill = scale_alpha(frame.fill, reveal_t);
        frame.stroke.color = scale_alpha(frame.stroke.color, reveal_t);

        let inner_w = (popup_w - 2.0 * t.surface_ring - 2.0 * t.list_inset).max(120.0);
        let mut cursor = ctx.data(|d| d.get_temp::<usize>(cursor_key)).unwrap_or(0);
        let mut clicked_opt = None;

        let area = egui::Area::new(area_id)
            .order(Order::Foreground)
            .fixed_pos(pos)
            .constrain(false)
            .fade_in(false)
            .show(&ctx, |ui| {
                frame.show(ui, |ui| {
                    if reveal_t < 1.0 {
                        ui.multiply_opacity(reveal_t);
                    }
                    ui.set_width(inner_w);

                    // Top search input row.
                    let (search_rect, _) =
                        ui.allocate_exact_size(Vec2::new(inner_w, CHROME_MD), Sense::hover());
                    if let Some(search_icon) = Icon::by_name("search") {
                        let ir = Rect::from_center_size(
                            Pos2::new(
                                search_rect.left() + t.space[3] + ICON_SM * 0.5,
                                search_rect.center().y,
                            ),
                            Vec2::splat(ICON_SM),
                        );
                        search_icon.paint(ui.painter(), ir, c(sem.text.muted));
                    }
                    let edit_left = search_rect.left() + t.space[3] + ICON_SM + t.icon_label_gap;
                    let edit_rect = Rect::from_min_max(
                        Pos2::new(edit_left, search_rect.top()),
                        Pos2::new(search_rect.right() - t.space[2], search_rect.bottom()),
                    );
                    let mut edit_ui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(edit_rect)
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    let search_r = edit_ui.add_sized(
                        edit_rect.size(),
                        TextEdit::singleline(&mut *config.query)
                            .id(search_id)
                            .frame(egui::Frame::NONE)
                            .margin(Margin::ZERO)
                            .hint_text(config.search_placeholder)
                            .text_color(c(sem.text.primary)),
                    );
                    if take_search_focus {
                        // Re-request after drawing `TextEdit`: on a new Area's
                        // first sizing pass egui disables widgets and drops an
                        // earlier focus request (see `query_line_taking_focus`).
                        edit_ui.ctx().memory_mut(|m| m.request_focus(search_id));
                    }
                    if search_r.has_focus() || take_search_focus {
                        edit_ui.ctx().memory_mut(|m| {
                            m.set_focus_lock_filter(
                                search_id,
                                egui::EventFilter {
                                    horizontal_arrows: true,
                                    vertical_arrows: true,
                                    ..Default::default()
                                },
                            );
                        });
                    }
                    // Re-filter on the same frame the user types so the row
                    // list immediately matches the updated query.
                    if search_r.changed() {
                        let q_now = config.query.trim().to_lowercase();
                        filtered = config
                            .options
                            .iter()
                            .enumerate()
                            .filter(|(_, o)| {
                                q_now.is_empty()
                                    || o.label.to_lowercase().contains(&q_now)
                                    || o.detail.is_some_and(|d| d.to_lowercase().contains(&q_now))
                            })
                            .map(|(i, _)| i)
                            .collect();
                        cursor = first_available(&filtered, config.options).unwrap_or(0);
                        ui.ctx().data_mut(|d| d.insert_temp(cursor_key, cursor));
                    }

                    // Hairline separator beneath search.
                    let (rule_rect, _) = ui.allocate_exact_size(
                        Vec2::new(inner_w, HAIRLINE + t.space[1]),
                        Sense::hover(),
                    );
                    ui.painter().hline(
                        rule_rect.x_range(),
                        rule_rect.center().y,
                        Stroke::new(HAIRLINE, c(sem.borders.divider_overlay)),
                    );

                    ui.spacing_mut().item_spacing.y = 1.0;
                    let c_ctx = ui.ctx().clone();
                    with_overlay_ground(&c_ctx, || {
                        if filtered.is_empty() {
                            let (empty_rect, _) = ui
                                .allocate_exact_size(Vec2::new(inner_w, CHROME_MD), Sense::hover());
                            let g = label_galley(
                                ui,
                                "No matches",
                                c(sem.text.muted),
                                inner_w - 2.0 * t.space[3],
                            );
                            let top =
                                cap_centred_galley_top(ui.painter(), &g, empty_rect.center().y);
                            ui.painter().galley(
                                Pos2::new(empty_rect.left() + t.space[3], top),
                                g,
                                c(sem.text.muted),
                            );
                        } else {
                            row_highlight_scope_id(ui, glow_id, t.radius_control, |ui| {
                                for (pos_idx, &orig_idx) in filtered.iter().enumerate() {
                                    let opt = config.options[orig_idx];
                                    let selected = match config.selected_many {
                                        Some(many) => many.contains(&orig_idx),
                                        None => config.selected == Some(orig_idx),
                                    };
                                    if paint_option_row(
                                        ui,
                                        inner_w,
                                        opt,
                                        selected,
                                        pos_idx == cursor,
                                        is_multi,
                                    ) {
                                        clicked_opt = Some(orig_idx);
                                    }
                                }
                            });
                        }
                    });
                });
            });

        if let Some(pick) = clicked_opt {
            changed = Some(pick);
            if !is_multi {
                open = false;
                ctx.memory_mut(|m| m.request_focus(trigger_id));
            }
        } else {
            let outside = ctx.input(|i| {
                i.pointer.button_pressed(PointerButton::Primary)
                    && i.pointer.interact_pos().is_some_and(|p| {
                        !area.response.rect.contains(p) && !response.rect.contains(p)
                    })
            });
            if outside {
                open = false;
                dismissed = true;
            }
        }
    }

    ctx.data_mut(|d| d.insert_temp(was_open_key, open));

    ComboboxResponse {
        pointed_unavailable: (off && response.hovered()).then_some(response.rect),
        response,
        open,
        changed,
        dismissed,
    }
}
