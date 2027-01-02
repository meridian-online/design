//! The filter menu: a composed column and table filter popover with live
//! search, checkable values, tabular count badges, and a clear-all action.
//!
//! Opens from a Crisp Studio filter trigger showing a leading filter icon,
//! field label, active-count badge when any value is checked, and a chevron.
//! Inside the popover, rows live inside a concentric `LIST_INSET` (`4 px`)
//! frame with a gliding `6 px` highlight pill (`row_highlight_scope`).
//!
//! **Keyboard contract:** `ArrowDown` / `ArrowUp` / `Home` / `End` rove across
//! filtered values, `Enter` toggles the highlighted value without closing the
//! menu, and `Escape` consumes the key, closes the popover, and restores
//! keyboard focus directly to the trigger.

use std::hash::Hash;

use egui::accesskit::{Role as AccessRole, Toggled};
use egui::epaint::text::{FontId, LayoutJob, TextFormat};
use egui::{
    Align, Color32, CornerRadius, FontFamily, Key, Layout, Margin, Modifiers, Order, PointerButton,
    Pos2, Rect, Sense, Stroke, TextEdit, UiBuilder, Vec2,
};
use meridian_design::control::{CHROME_MD, CHROME_SM, HAIRLINE, ICON_SM, ROW_BAR_WIDTH};
use meridian_design::typography::CHART_LABEL_SIZE;
use meridian_design::{radius, semantic};

use crate::button::{button, label_galley, Button, Weight};
use crate::checkbox::{paint_checkbox_box, CheckState, CheckboxBoxPaint};
use crate::icons::Icon;
use crate::motion::{
    animate_eased_from, clear_transition, motion_settings, register_row_highlight,
    reset_row_highlight, row_highlight_scope_id, scale_alpha, DURATION_SPATIAL_S,
};
use crate::overlay::{overlay_surface, with_overlay_ground};
use crate::select::{paint_dropdown_trigger, place_below, DropdownTriggerSpec};
use crate::theme::to_color32;
use crate::widgets::cap_centred_galley_top;
use crate::MeridianUi;

/// One checkable value row in a [`FilterMenu`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct FilterOption<'a> {
    label: &'a str,
    checked: bool,
    count: Option<usize>,
}

impl<'a> FilterOption<'a> {
    /// A filterable value `label` with current `checked` state.
    pub const fn new(label: &'a str, checked: bool) -> Self {
        Self {
            label,
            checked,
            count: None,
        }
    }

    /// Optional row count badge displayed right-aligned in tabular figures.
    pub const fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }
}

/// Configuration for [`filter_menu`].
#[must_use]
pub struct FilterMenu<'a, S: Hash> {
    id_salt: S,
    label: &'a str,
    options: &'a [FilterOption<'a>],
    query: &'a mut String,
    open: bool,
    dense: bool,
    search_placeholder: &'a str,
}

impl<'a, S: Hash> FilterMenu<'a, S> {
    /// A filter menu labelled `label` over `options`, editing `query`.
    pub fn new(
        id_salt: S,
        label: &'a str,
        options: &'a [FilterOption<'a>],
        query: &'a mut String,
    ) -> Self {
        Self {
            id_salt,
            label,
            options,
            query,
            open: false,
            dense: false,
            search_placeholder: "Filter values…",
        }
    }

    /// Whether the filter popover is currently open (caller-owned state).
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The dense trigger rung: `24 px` (`CHROME_SM`) tall.
    pub const fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    /// Placeholder shown in the popover's search box.
    pub const fn search_placeholder(mut self, text: &'a str) -> Self {
        self.search_placeholder = text;
        self
    }
}

/// What [`filter_menu`] hands back.
#[derive(Clone, Debug)]
pub struct FilterMenuResponse {
    /// The trigger button's response.
    pub response: egui::Response,
    /// Updated open state for the caller to store.
    pub open: bool,
    /// Index into `options` of a value toggled this frame.
    pub toggled: Option<usize>,
    /// The user clicked "Clear all" this frame.
    pub cleared: bool,
    /// The popover was dismissed via `Escape` or an outside click this frame.
    pub dismissed: bool,
}

fn format_count(n: usize) -> String {
    let raw = n.to_string();
    if raw.len() <= 3 {
        return raw;
    }
    let mut out = String::with_capacity(raw.len() + raw.len() / 3);
    for (idx, ch) in raw.chars().enumerate() {
        let rem = raw.len() - idx;
        if idx > 0 && rem.is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn count_galley(ui: &egui::Ui, text: String, ink: Color32) -> std::sync::Arc<egui::Galley> {
    let job = LayoutJob::single_section(
        text,
        TextFormat::simple(FontId::new(CHART_LABEL_SIZE, FontFamily::Monospace), ink),
    );
    ui.painter().layout_job(job)
}

/// Draw a composed column/table filter menu and report toggles or clear-all.
pub fn filter_menu<S: Hash + std::fmt::Debug>(
    ui: &mut egui::Ui,
    config: FilterMenu<'_, S>,
) -> FilterMenuResponse {
    let t = ui.tokens();
    let ctx = ui.ctx().clone();
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let c = to_color32;

    let trigger_id = ui.id().with(("meridian_filter_menu", &config.id_salt));
    let area_id = trigger_id.with("popup");
    let search_id = trigger_id.with("search");
    let cursor_key = trigger_id.with("cursor");
    let reveal_id = area_id.with("reveal");
    let glow_id = area_id.with("glow");
    let was_open_key = trigger_id.with("was_open");

    let active_count = config.options.iter().filter(|o| o.checked).count();
    let badge_owned = active_count.to_string();
    let badge = (active_count > 0).then_some(badge_owned.as_str());

    let height = if config.dense { CHROME_SM } else { CHROME_MD };
    let trigger_w = ui.available_width().clamp(110.0, 180.0);

    let mut filtered: Vec<usize> = {
        let q_lower = config.query.trim().to_lowercase();
        config
            .options
            .iter()
            .enumerate()
            .filter(|(_, o)| q_lower.is_empty() || o.label.to_lowercase().contains(&q_lower))
            .map(|(i, _)| i)
            .collect()
    };

    let was_open = ctx
        .data(|d| d.get_temp::<bool>(was_open_key))
        .unwrap_or(false);

    let mut open = config.open;
    let mut toggled = None;
    let mut cleared = false;
    let mut dismissed = false;
    let mut opened_this_frame = false;

    // Strict Escape unwind and open-popup roving navigation/toggle run BEFORE
    // `paint_dropdown_trigger` and `search_id` so Enter toggles cleanly rather
    // than toggling the trigger closed.
    if open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        open = false;
        dismissed = true;
        ctx.memory_mut(|m| m.request_focus(trigger_id));
    } else if open && was_open {
        let len = filtered.len();
        let mut cursor = ctx
            .data(|d| d.get_temp::<usize>(cursor_key))
            .filter(|&i| i < len)
            .unwrap_or(0);
        let mut commit = false;
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                if len > 0 {
                    cursor = (cursor + 1) % len;
                }
            } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                if len > 0 {
                    cursor = (cursor + len - 1) % len;
                }
            } else if i.consume_key(Modifiers::NONE, Key::Home) {
                cursor = 0;
            } else if i.consume_key(Modifiers::NONE, Key::End) {
                if len > 0 {
                    cursor = len - 1;
                }
            } else if i.consume_key(Modifiers::NONE, Key::Enter) {
                commit = true;
            }
        });
        if commit && len > 0 {
            toggled = Some(filtered[cursor]);
        }
        ctx.data_mut(|d| d.insert_temp(cursor_key, cursor));
    }

    let filter_icon = Icon::by_name("filter");
    let response = paint_dropdown_trigger(
        ui,
        DropdownTriggerSpec {
            id: trigger_id,
            width: trigger_w,
            height,
            label: config.label,
            is_placeholder: false,
            open,
            off: false,
            leading_icon: filter_icon.as_ref(),
            badge,
            accessible_name: Some(config.label),
            reason: None,
        },
    );

    if !dismissed && toggled.is_none() {
        if response.clicked() {
            open = !open;
            if open {
                opened_this_frame = true;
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
        ctx.data_mut(|d| d.insert_temp(cursor_key, 0usize));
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

        let popup_w = t.popover_width.max(240.0);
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

        let inner_w = (popup_w - 2.0 * t.surface_ring - 2.0 * t.list_inset).max(160.0);
        let mut cursor = ctx.data(|d| d.get_temp::<usize>(cursor_key)).unwrap_or(0);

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

                    // Search row.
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
                    // Re-filter on the same frame the user types so rows update
                    // immediately without waiting for another pass.
                    if search_r.changed() {
                        let q_now = config.query.trim().to_lowercase();
                        filtered = config
                            .options
                            .iter()
                            .enumerate()
                            .filter(|(_, o)| {
                                q_now.is_empty() || o.label.to_lowercase().contains(&q_now)
                            })
                            .map(|(i, _)| i)
                            .collect();
                        cursor = 0;
                        ui.ctx().data_mut(|d| d.insert_temp(cursor_key, cursor));
                    }

                    // Top hairline.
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
                                "No matching values",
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
                                    let (row_rect, row_r) = ui.allocate_exact_size(
                                        Vec2::new(inner_w, CHROME_MD),
                                        Sense::CLICK,
                                    );
                                    row_r.widget_info(|| {
                                        egui::WidgetInfo::selected(
                                            egui::WidgetType::Checkbox,
                                            true,
                                            opt.checked,
                                            opt.label,
                                        )
                                    });
                                    ui.ctx().accesskit_node_builder(row_r.id, |node| {
                                        node.set_role(AccessRole::CheckBox);
                                        node.set_label(opt.label);
                                        node.set_toggled(Toggled::from(opt.checked));
                                    });
                                    let is_cursor = pos_idx == cursor;
                                    if is_cursor {
                                        let corners =
                                            CornerRadius::same(t.radius_control.round() as u8);
                                        ui.painter().rect_filled(
                                            row_rect,
                                            corners,
                                            c(sem.rows.cursor_background),
                                        );
                                        let bar_band = Rect::from_min_size(
                                            row_rect.min,
                                            Vec2::new(ROW_BAR_WIDTH, row_rect.height()),
                                        );
                                        let bar_clip = ui.clip_rect().intersect(bar_band);
                                        ui.painter().with_clip_rect(bar_clip).rect_filled(
                                            row_rect,
                                            corners,
                                            c(sem.rows.cursor_bar),
                                        );
                                    } else if row_r.hovered() {
                                        let _ = register_row_highlight(ui.ctx(), row_rect, true);
                                    }

                                    let box_rect = Rect::from_min_size(
                                        Pos2::new(
                                            row_rect.left() + t.space[3],
                                            row_rect.center().y - 8.0,
                                        ),
                                        Vec2::splat(16.0),
                                    );
                                    paint_checkbox_box(
                                        ui,
                                        box_rect,
                                        CheckboxBoxPaint {
                                            state: CheckState::from(opt.checked),
                                            hovered: row_r.hovered(),
                                            pressed: row_r.is_pointer_button_down_on(),
                                            focused: false,
                                            off: false,
                                            id: None,
                                        },
                                    );

                                    let mut right = row_rect.right() - t.space[3];
                                    if let Some(cnt) = opt.count {
                                        let cg =
                                            count_galley(ui, format_count(cnt), c(sem.text.muted));
                                        let cx = right - cg.size().x;
                                        let cy = cap_centred_galley_top(
                                            ui.painter(),
                                            &cg,
                                            row_rect.center().y,
                                        );
                                        ui.painter().galley(
                                            Pos2::new(cx, cy),
                                            cg,
                                            c(sem.text.muted),
                                        );
                                        right = cx - t.space[3];
                                    }

                                    let text_left = box_rect.right() + t.space[3];
                                    let g = label_galley(
                                        ui,
                                        opt.label,
                                        c(sem.text.primary),
                                        (right - text_left).max(0.0),
                                    );
                                    let top = cap_centred_galley_top(
                                        ui.painter(),
                                        &g,
                                        row_rect.center().y,
                                    );
                                    ui.painter().galley(
                                        Pos2::new(text_left, top),
                                        g,
                                        c(sem.text.primary),
                                    );

                                    if row_r.clicked() {
                                        toggled = Some(orig_idx);
                                    }
                                }
                            });
                        }

                        // Footer hairline + Clear all + active count summary.
                        let (foot_rule, _) = ui.allocate_exact_size(
                            Vec2::new(inner_w, HAIRLINE + t.space[1]),
                            Sense::hover(),
                        );
                        ui.painter().hline(
                            foot_rule.x_range(),
                            foot_rule.center().y,
                            Stroke::new(HAIRLINE, c(sem.borders.divider_overlay)),
                        );

                        let (foot_rect, _) =
                            ui.allocate_exact_size(Vec2::new(inner_w, CHROME_SM), Sense::hover());
                        let mut foot_left = ui.new_child(
                            UiBuilder::new()
                                .max_rect(foot_rect)
                                .layout(Layout::left_to_right(Align::Center)),
                        );
                        let mut clear_btn = Button::new("Clear all").weight(Weight::Quiet).dense();
                        if active_count == 0 {
                            clear_btn = clear_btn.unavailable("Nothing is selected.");
                        }
                        if button(&mut foot_left, clear_btn).clicked {
                            cleared = true;
                        }

                        let summary = format!("{active_count} selected");
                        let sg =
                            label_galley(ui, &summary, c(sem.text.muted), (inner_w * 0.5).max(0.0));
                        let sx = foot_rect.right() - t.space[3] - sg.size().x;
                        let sy = cap_centred_galley_top(ui.painter(), &sg, foot_rect.center().y);
                        ui.painter()
                            .galley(Pos2::new(sx, sy), sg, c(sem.text.muted));
                    });
                });
            });

        let outside = ctx.input(|i| {
            i.pointer.button_pressed(PointerButton::Primary)
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !area.response.rect.contains(p) && !response.rect.contains(p))
        });
        if outside {
            open = false;
            dismissed = true;
        }
    }

    let _ = radius::NONE;
    ctx.data_mut(|d| d.insert_temp(was_open_key, open));

    FilterMenuResponse {
        response,
        open,
        toggled,
        cleared,
        dismissed,
    }
}
