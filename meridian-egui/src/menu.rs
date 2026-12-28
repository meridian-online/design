//! The menu item and the menu separator.
//!
//! A menu is a [`crate::Popover::show_menu`] whose body is [`menu_item`]s with a
//! [`menu_separator`] between groups; there is no menu component. An item is
//! `28px` (`CHROME_MD`) tall inside a concentric `LIST_INSET` (`4px`) menu card
//! with a gliding `6px`-rounded highlight pill, and still carries the cursor's
//! leading bar: a check column when [`MenuItem::checked`] was called, the label,
//! a right-aligned 21 keycap and, for a submenu, a chevron. It fills the width
//! it is given, and a label too long for it is cut with an ellipsis while the
//! key keeps its place.
//!
//! The caller holds everything: where the cursor is ([`MenuItem::cursor`]),
//! whether a submenu is open. The item reports that it was clicked, and a
//! submenu's item reports its rect (`response.rect`) so the caller can open a
//! second popover beside it.
//!
//! An unavailable item ([`MenuItem::unavailable`]) is greyed with its key
//! dimmed and keeps its place. It still takes the cursor, so its reason can be
//! read from the keys; it senses the pointer, reports no click and reports its
//! rect when pointed at, and its accessibility node is disabled with the reason
//! as its description. It takes no hover or pressed fill and no keyboard focus:
//! a menu is walked with the caller's cursor.

use egui::{Color32, CornerRadius, Rect, Sense, Shape, Vec2};
use meridian_design::control::{CHROME_MD, ICON_SM, ROW_BAR_WIDTH};
use meridian_design::{semantic, Role};

use crate::button::label_galley;
use crate::icons::Icon;
use crate::key_chip::{key_size, paint_key, KeyInk, KeySize};
use crate::list_row::{list_row, ListRow, RowHeight};
use crate::motion::{
    animate_eased, clear_transition, has_active_row_highlight, motion_settings,
    register_row_highlight, scale_alpha, DURATION_MICRO_S,
};
use crate::theme::to_color32;
use crate::widgets::cap_centred_galley_top;
use crate::MeridianUi;

/// One menu item's configuration. Built with [`MenuItem::new`] and the
/// `#[must_use]` builders, then drawn by [`menu_item`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct MenuItem<'a> {
    label: &'a str,
    keystroke: Option<&'a str>,
    reason: Option<&'a str>,
    checked: Option<bool>,
    submenu: bool,
    cursor: bool,
}

impl<'a> MenuItem<'a> {
    /// An item labelled `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            keystroke: None,
            reason: None,
            checked: None,
            submenu: false,
            cursor: false,
        }
    }

    /// The keystroke that does what this item does, as the caller's string,
    /// drawn as a keycap at the trailing edge.
    pub fn keystroke(mut self, keystroke: &'a str) -> Self {
        self.keystroke = Some(keystroke);
        self
    }

    /// The item cannot be used now, for `reason` (the caller's sentence).
    pub fn unavailable(mut self, reason: &'a str) -> Self {
        self.reason = Some(reason);
        self
    }

    /// The item is a choice that is on or off. Any call reserves the 14 check
    /// column, so a menu's labels line up; `on` draws the check.
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = Some(on);
        self
    }

    /// The item opens a submenu: a chevron at the trailing edge. It reports
    /// that it was clicked, and the caller opens a popover beside its rect.
    pub fn submenu(mut self) -> Self {
        self.submenu = true;
        self
    }

    /// The item is under the caller's cursor: where the keys act. It takes the
    /// cursor fill and bar, unavailable or not.
    pub fn cursor(mut self, cursor: bool) -> Self {
        self.cursor = cursor;
        self
    }
}

/// What [`menu_item`] hands back.
#[derive(Clone, Debug)]
pub struct MenuItemResponse {
    /// The item's own response; its `rect` is the whole row.
    pub response: egui::Response,
    /// The item was clicked. Always false for an unavailable one.
    pub clicked: bool,
    /// The item is unavailable and the pointer is over it: its rect, for the
    /// caller to anchor the reason popover to. `None` otherwise.
    pub pointed_unavailable: Option<Rect>,
}

/// Draw a menu item across the width `ui` has left and report what was done to
/// it.
pub fn menu_item(ui: &mut egui::Ui, item: MenuItem<'_>) -> MenuItemResponse {
    let settings = motion_settings(ui.ctx());
    let off = item.reason.is_some();
    let mut row = ListRow::new(RowHeight::Grid)
        .selected(item.cursor)
        .with_height(CHROME_MD)
        .no_background();
    if off {
        row = row.inert();
    }
    let lead = ui.tokens().space[4];
    let bg_idx = ui.painter().add(Shape::Noop);
    let r = list_row(ui, row, |ui, _state| paint_item(ui, &item, lead));

    let label = item.label;
    let response = r.response;
    if ui.is_rect_visible(response.rect) {
        let sem = semantic(ui.visuals().dark_mode);
        let corners = CornerRadius::same(ui.tokens().radius_control.round() as u8);
        let rect = response.rect;
        let pressed = !off && response.is_pointer_button_down_on();
        let pointer_hovered = !off && response.contains_pointer();
        let key_focused = !off && response.has_focus();
        let hovered = pointer_hovered || key_focused;
        let hover_id = response.id.with("menu_item_hover");

        let on_overlay = crate::overlay::on_overlay_ground(ui.ctx());
        let hover_bg = if on_overlay {
            sem.surfaces.overlay_hover
        } else {
            sem.rows.hover_background
        };
        let active_bg = if on_overlay {
            sem.surfaces.overlay_active
        } else {
            sem.role(Role::Neutral).background.active
        };

        if item.cursor {
            clear_transition(ui.ctx(), hover_id);
            ui.painter().set(
                bg_idx,
                Shape::rect_filled(rect, corners, to_color32(sem.rows.cursor_background)),
            );
            // Clip a full-height 3 px leading band to the row's rounded rect
            // so the cursor bar follows the 6 px corners, matching `.mi.is-cursor`.
            let bar_band = Rect::from_min_size(rect.min, Vec2::new(ROW_BAR_WIDTH, rect.height()));
            let bar_clip = ui.clip_rect().intersect(bar_band);
            ui.painter().with_clip_rect(bar_clip).rect_filled(
                rect,
                corners,
                to_color32(sem.rows.cursor_bar),
            );
        } else if pressed {
            clear_transition(ui.ctx(), hover_id);
            ui.painter().set(
                bg_idx,
                Shape::rect_filled(rect, corners, to_color32(active_bg)),
            );
        } else if !off {
            if has_active_row_highlight(ui.ctx()) {
                clear_transition(ui.ctx(), hover_id);
                if pointer_hovered {
                    let _ = register_row_highlight(ui.ctx(), rect, true);
                } else if key_focused {
                    let _ = register_row_highlight(ui.ctx(), rect, false);
                }
            } else {
                let hover_t = animate_eased(
                    ui.ctx(),
                    hover_id,
                    if hovered { 1.0 } else { 0.0 },
                    DURATION_MICRO_S,
                    settings.reduced_motion,
                )
                .0;
                if hover_t > 0.001 {
                    ui.painter().set(
                        bg_idx,
                        Shape::rect_filled(
                            rect,
                            corners,
                            scale_alpha(to_color32(hover_bg), hover_t),
                        ),
                    );
                }
            }
        }
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, !off, label));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(egui::accesskit::Role::MenuItem);
        if let Some(reason) = item.reason {
            node.set_disabled();
            node.set_description(reason);
        }
    });

    MenuItemResponse {
        clicked: !off && response.clicked(),
        pointed_unavailable: (off && response.hovered()).then_some(response.rect),
        response,
    }
}

/// Lay the content out across the row: the check column, then the label, with
/// the key and the chevron claimed from the trailing edge first so the label is
/// cut to the room they leave.
fn paint_item(ui: &mut egui::Ui, item: &MenuItem<'_>, lead: f32) {
    let t = ui.tokens();
    let sem = semantic(ui.visuals().dark_mode);
    let off = item.reason.is_some();
    let c = to_color32;
    let (label_ink, check_ink, chevron_ink, key_ink) = if off {
        let d = c(sem.text.disabled);
        // The chevron keeps its muted ink: the sheet's `.mi > .ic.sub` outranks
        // `.mi.is-off`, which lists only the check and the detail.
        (d, d, c(sem.text.muted), KeyInk::Dimmed)
    } else {
        (
            c(sem.text.primary),
            c(sem.text.primary),
            c(sem.text.muted),
            KeyInk::Plain,
        )
    };

    // The list row's content box is its rect less `lead` each side; the item's
    // trailing padding is `SPACE_2`.
    let content = ui.max_rect();
    let centre_y = content.center().y;
    let gap = t.icon_label_gap;
    let mut left = content.left();
    let mut right = content.right() + lead - t.space[2];
    let painter = ui.painter().clone();
    let icon_rect = |x: f32| {
        Rect::from_center_size(
            egui::pos2(x + ICON_SM / 2.0, centre_y),
            Vec2::splat(ICON_SM),
        )
    };

    if item.submenu {
        if let Some(chevron) = Icon::by_name("chevron-right") {
            chevron.paint(&painter, icon_rect(right - ICON_SM), chevron_ink);
        }
        right -= ICON_SM + gap;
    }
    if let Some(k) = item.keystroke {
        let size = key_size(ui, k, KeySize::Row);
        let rect = Rect::from_center_size(egui::pos2(right - size.x / 2.0, centre_y), size);
        paint_key(ui, rect, k, KeySize::Row, key_ink);
        right -= size.x + gap;
    }
    if let Some(on) = item.checked {
        if on {
            if let Some(check) = Icon::by_name("check") {
                check.paint(&painter, icon_rect(left), check_ink);
            }
        }
        left += ICON_SM + gap;
    }
    let galley = label_galley(ui, item.label, label_ink, (right - left).max(0.0));
    let top = cap_centred_galley_top(ui.painter(), &galley, centre_y);
    painter.galley(egui::pos2(left, top), galley, Color32::PLACEHOLDER);
}

/// The hairline between a menu's groups: a 1px `borders.divider_overlay` rule
/// inset by `SPACE_3` on each side inside a full-width slot with `SPACE_2`
/// above and below (matching `.pop.menu .msep` on the component sheet). The
/// overlay variant because a menu sits on the overlay, where the plain divider
/// vanishes in dark.
pub fn menu_separator(ui: &mut egui::Ui) {
    let t = ui.tokens();
    let sem = semantic(ui.visuals().dark_mode);
    let pad = t.space[2];
    let inset = t.space[3];
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 1.0 + 2.0 * pad),
        Sense::hover(),
    );
    if ui.is_rect_visible(rect) {
        let rule = Rect::from_min_size(
            egui::pos2(rect.left() + inset, rect.top() + pad),
            egui::vec2((rect.width() - 2.0 * inset).max(0.0), 1.0),
        );
        ui.painter().rect_filled(
            rule,
            meridian_design::radius::NONE,
            to_color32(sem.borders.divider_overlay),
        );
    }
}
