//! The context menu: a pointer-anchored menu built on concentric `4 px` inset
//! [`crate::menu_item`] rows with roving arrow navigation and strict `Escape`
//! focus return.
//!
//! Right-clicking `anchor` (or pressing `Shift+F10` while `anchor` holds
//! keyboard focus) opens the menu at the pointer or anchor corner, clamped
//! wholly inside the viewport. Callers may also pass an explicit
//! [`ContextMenu::open_at`] position to drive the menu programmatically.
//!
//! **Keyboard contract:** While open, `ArrowDown` / `ArrowUp` / `Home` / `End`
//! walk every item row (skipping separators, visiting unavailable items so
//! their reason stays discoverable), `Enter` or `Space` activates the cursor
//! item if available, and `Escape` consumes the key, closes the menu, and
//! restores keyboard focus directly to `anchor`.

use std::hash::Hash;

use egui::{Key, Margin, Modifiers, Order, PointerButton, Pos2, Rect, Sense, Vec2};

use crate::menu::{menu_item, menu_separator, MenuItem};
use crate::motion::{
    animate_eased_from, clear_transition, motion_settings, reset_row_highlight,
    row_highlight_scope_id, scale_alpha, DURATION_SPATIAL_S,
};
use crate::overlay::{overlay_surface, with_overlay_ground};
use crate::MeridianUi;

/// One row of a [`ContextMenu`]: either a [`MenuItem`] or a hairline
/// separator.
#[derive(Clone, Copy, Debug)]
pub enum ContextMenuEntry<'a> {
    /// A menu command or checkable item.
    Item(MenuItem<'a>),
    /// A `1 px` overlay divider between groups.
    Separator,
}

impl<'a> ContextMenuEntry<'a> {
    /// Wrap a [`MenuItem`] as a context menu entry.
    pub const fn item(item: MenuItem<'a>) -> Self {
        Self::Item(item)
    }

    /// A hairline separator between menu groups.
    pub const fn separator() -> Self {
        Self::Separator
    }

    const fn is_item(&self) -> bool {
        matches!(self, Self::Item(_))
    }
}

/// Configuration for [`context_menu`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ContextMenu<'a, S: Hash> {
    id_salt: S,
    entries: &'a [ContextMenuEntry<'a>],
    open_at: Option<Pos2>,
}

impl<'a, S: Hash> ContextMenu<'a, S> {
    /// A context menu keyed by `id_salt` displaying `entries`.
    pub const fn new(id_salt: S, entries: &'a [ContextMenuEntry<'a>]) -> Self {
        Self {
            id_salt,
            entries,
            open_at: None,
        }
    }

    /// Caller-owned open position (`Some(pos)` when open, `None` when closed).
    pub const fn open_at(mut self, pos: Option<Pos2>) -> Self {
        self.open_at = pos;
        self
    }
}

/// What [`context_menu`] hands back.
#[derive(Clone, Debug)]
pub struct ContextMenuResponse {
    /// Updated open position for the caller to store (`Some(pos)` while open,
    /// `None` once closed or dismissed).
    pub open_at: Option<Pos2>,
    /// Index into `entries` of the item activated via click or keyboard this
    /// frame.
    pub clicked: Option<usize>,
    /// The menu was dismissed via `Escape` or an outside click this frame.
    pub dismissed: bool,
    /// Rect of an unavailable item currently under the pointer, for anchoring
    /// a reason popover.
    pub pointed_unavailable: Option<Rect>,
}

fn item_indices(entries: &[ContextMenuEntry<'_>]) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| e.is_item().then_some(i))
        .collect()
}

fn clamp_pos(pos: Pos2, size: Vec2, screen: Rect) -> Pos2 {
    let x = pos.x.min(screen.max.x - size.x).max(screen.min.x);
    let y = pos.y.min(screen.max.y - size.y).max(screen.min.y);
    Pos2::new(x, y)
}

/// Attach a pointer-anchored context menu to `anchor`.
pub fn context_menu<S: Hash + std::fmt::Debug>(
    ui: &egui::Ui,
    anchor: &egui::Response,
    menu: ContextMenu<'_, S>,
) -> ContextMenuResponse {
    let ctx = ui.ctx().clone();
    let t = ctx.tokens();
    let menu_id = anchor.id.with(("meridian_context_menu", &menu.id_salt));
    let area_id = menu_id.with("area");
    let focus_id = menu_id.with("focus");
    let cursor_key = menu_id.with("cursor");
    let reveal_id = area_id.with("reveal");
    let glow_id = area_id.with("glow");
    let was_open_key = menu_id.with("was_open");

    let mut open_at = menu.open_at;
    let mut clicked = None;
    let mut dismissed = false;
    let mut pointed_unavailable = None;
    let mut opened_this_frame = false;

    // Strict Escape unwind before anything else: close menu and restore focus
    // directly to `anchor`.
    if open_at.is_some() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        open_at = None;
        dismissed = true;
        ctx.memory_mut(|m| m.request_focus(anchor.id));
    }

    // Open on secondary click or keyboard Shift+F10 when focused.
    if !dismissed {
        if anchor.secondary_clicked() {
            let pos = ctx
                .input(|i| i.pointer.interact_pos())
                .unwrap_or_else(|| anchor.rect.center());
            open_at = Some(pos);
            opened_this_frame = true;
        } else if open_at.is_none()
            && anchor.has_focus()
            && ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10))
        {
            open_at = Some(anchor.rect.left_bottom());
            opened_this_frame = true;
        }
    }

    let items = item_indices(menu.entries);
    let was_open = ctx
        .data(|d| d.get_temp::<bool>(was_open_key))
        .unwrap_or(false);
    if open_at.is_some() && !was_open {
        opened_this_frame = true;
        clear_transition(&ctx, reveal_id);
        reset_row_highlight(&ctx, glow_id);
        ctx.data_mut(|d| d.insert_temp(cursor_key, 0usize));
        // Move focus off `anchor` onto the open menu's internal focus handle so
        // subsequent Enter/Space keys never fire `anchor.clicked()` and arrow
        // keys stay locked inside the menu.
        ctx.memory_mut(|m| {
            m.request_focus(focus_id);
            m.set_focus_lock_filter(
                focus_id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            );
        });
    }

    if open_at.is_some() && !items.is_empty() {
        let len = items.len();
        let mut cursor = ctx
            .data(|d| d.get_temp::<usize>(cursor_key))
            .filter(|&i| i < len)
            .unwrap_or(0);

        if !opened_this_frame {
            let mut activate = false;
            ctx.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                    cursor = (cursor + 1) % len;
                } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                    cursor = (cursor + len - 1) % len;
                } else if i.consume_key(Modifiers::NONE, Key::Home) {
                    cursor = 0;
                } else if i.consume_key(Modifiers::NONE, Key::End) {
                    cursor = len - 1;
                } else if i.consume_key(Modifiers::NONE, Key::Enter)
                    || i.consume_key(Modifiers::NONE, Key::Space)
                {
                    activate = true;
                }
            });
            if activate {
                let entry_idx = items[cursor];
                if let ContextMenuEntry::Item(item) = menu.entries[entry_idx] {
                    if !item.is_unavailable() {
                        clicked = Some(entry_idx);
                        open_at = None;
                        ctx.memory_mut(|m| m.request_focus(anchor.id));
                    }
                }
            }
        }
        ctx.data_mut(|d| d.insert_temp(cursor_key, cursor));
    }

    if let Some(raw_pos) = open_at {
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

        let size = egui::AreaState::load(&ctx, area_id)
            .and_then(|s| s.size)
            .unwrap_or(Vec2::new(t.popover_width, 0.0));
        let mut pos = clamp_pos(raw_pos, size, ctx.content_rect());
        if !settings.reduced_motion {
            pos.y -= 4.0 * (1.0 - reveal_t);
        }

        let mut shadow = style.visuals.popup_shadow;
        shadow.color = scale_alpha(shadow.color, reveal_t);
        let mut frame = overlay_surface(&style, t)
            .inner_margin(Margin::same(t.list_inset as i8))
            .shadow(shadow);
        frame.fill = scale_alpha(frame.fill, reveal_t);
        frame.stroke.color = scale_alpha(frame.stroke.color, reveal_t);

        let inner_w = t.popover_width - 2.0 * t.surface_ring - 2.0 * t.list_inset;
        let cursor = ctx.data(|d| d.get_temp::<usize>(cursor_key)).unwrap_or(0);
        let cursor_entry = items.get(cursor).copied();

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
                    // Register the non-pointer focus handle so egui preserves
                    // focus and arrow-key locking on `focus_id` across frames.
                    let _ = ui.interact(Rect::NOTHING, focus_id, Sense::focusable_noninteractive());
                    if opened_this_frame {
                        ui.ctx().memory_mut(|m| m.request_focus(focus_id));
                    }
                    ui.ctx().memory_mut(|m| {
                        if m.has_focus(focus_id) || opened_this_frame {
                            m.set_focus_lock_filter(
                                focus_id,
                                egui::EventFilter {
                                    horizontal_arrows: true,
                                    vertical_arrows: true,
                                    ..Default::default()
                                },
                            );
                        }
                    });
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let c_ctx = ui.ctx().clone();
                    with_overlay_ground(&c_ctx, || {
                        row_highlight_scope_id(ui, glow_id, t.radius_control, |ui| {
                            for (idx, entry) in menu.entries.iter().enumerate() {
                                match *entry {
                                    ContextMenuEntry::Item(item) => {
                                        let r =
                                            menu_item(ui, item.cursor(cursor_entry == Some(idx)));
                                        if r.clicked {
                                            clicked = Some(idx);
                                        }
                                        if let Some(u) = r.pointed_unavailable {
                                            pointed_unavailable = Some(u);
                                        }
                                    }
                                    ContextMenuEntry::Separator => menu_separator(ui),
                                }
                            }
                        });
                    });
                });
            });

        if clicked.is_some() {
            open_at = None;
            ctx.memory_mut(|m| m.request_focus(anchor.id));
        } else {
            let outside = ctx.input(|i| {
                (i.pointer.button_pressed(PointerButton::Primary)
                    || (i.pointer.button_pressed(PointerButton::Secondary) && !opened_this_frame))
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !area.response.rect.contains(p))
            });
            if outside {
                open_at = None;
                dismissed = true;
            }
        }
    }

    ctx.data_mut(|d| d.insert_temp(was_open_key, open_at.is_some()));

    ContextMenuResponse {
        open_at,
        clicked,
        dismissed,
        pointed_unavailable,
    }
}
