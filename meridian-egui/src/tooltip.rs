//! Anchored [`tooltip`] and [`hover_card`] overlays.
//!
//! Both share Crisp Studio's overlay surface (`surfaces.overlay`, `0.5px`
//! surface ring, `radius::PANEL`, diffused overlay shadow), flip onto the
//! opposite side when near a screen edge, snap instantly on frame zero under
//! reduced motion, settle to zero idle repaints once `t >= 1.0`, and dismiss on
//! `Escape` while keeping keyboard focus on the trigger.
//!
//! - [`tooltip`] is non-interactive and pointer-transparent (painted directly
//!   on an overlay layer painter rather than an `egui::Area`, so clicks pass
//!   straight through to controls beneath it): a concise label plus an optional
//!   single keycap, shown after a brief hover dwell or immediately on keyboard
//!   focus.
//! - [`hover_card`] is a richer anchored preview (truncated name, column
//!   summary, or metadata snippet) that stays open while the pointer rests on
//!   the card and returns keyboard focus to its trigger when dismissed with
//!   `Escape`.

use std::time::Duration;

use egui::accesskit::Role as AccessRole;
use egui::{Id, Key, LayerId, Margin, Modifiers, Order, Pos2, Rect, RichText, Vec2};
use meridian_design::control::HAIRLINE;
use meridian_design::typography::{CHART_LABEL_SIZE, UI_SIZE};
use meridian_design::{radius, semantic};

use crate::key_chip::{key_size, paint_key_on, KeyInk, KeySize};
use crate::motion::{
    animate_eased_from, clear_transition, motion_settings, scale_alpha, DURATION_MICRO_S,
    DURATION_SPATIAL_S,
};
use crate::overlay::{overlay_surface, with_overlay_ground};
use crate::popover::Anchor;
use crate::theme::to_color32;
use crate::widgets::{cap_centred_galley_top, medium_family};
use crate::MeridianUi;

/// Default hover dwell before a tooltip appears (milliseconds).
const DEFAULT_TOOLTIP_DELAY_MS: u32 = 300;
/// Default hover dwell before a hover card appears (milliseconds).
const DEFAULT_HOVER_CARD_DELAY_MS: u32 = 250;

/// Place a floating overlay beside `anchor`, flipping when it would leave
/// `screen`, then clamping wholly inside `screen`.
fn place_anchored(anchor: Rect, size: Vec2, side: Anchor, screen: Rect, gap: f32) -> Pos2 {
    let mut pos = match side {
        Anchor::Below => {
            let mut y = anchor.max.y + gap;
            if y + size.y > screen.max.y {
                y = anchor.min.y - gap - size.y;
            }
            Pos2::new(anchor.min.x, y)
        }
        Anchor::Beside => {
            let mut x = anchor.max.x + gap;
            if x + size.x > screen.max.x {
                x = anchor.min.x - gap - size.x;
            }
            Pos2::new(x, anchor.min.y)
        }
    };
    pos.x = pos.x.min(screen.max.x - size.x).max(screen.min.x);
    pos.y = pos.y.min(screen.max.y - size.y).max(screen.min.y);
    pos
}

#[derive(Clone, Copy, Debug, Default)]
struct DwellState {
    hover_since: Option<f64>,
    dismissed: bool,
    was_open: bool,
    had_focus: bool,
    last_pass: u64,
}

/// Load dwell state, discarding stale entries if the widget was unmounted for
/// at least one pass (so reopening a modal or panel starts fresh).
fn load_dwell(ctx: &egui::Context, key: Id, pass: u64) -> (DwellState, bool) {
    match ctx.data(|d| d.get_temp::<DwellState>(key)) {
        Some(st) if pass <= st.last_pass.saturating_add(1) => (st, false),
        _ => (DwellState::default(), true),
    }
}

fn store_dwell(ctx: &egui::Context, key: Id, mut state: DwellState, pass: u64) {
    state.last_pass = pass;
    ctx.data_mut(|d| d.insert_temp(key, state));
}

// ─── tooltip ────────────────────────────────────────────────────────────────

/// Configuration for [`tooltip`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Tooltip<'a> {
    label: &'a str,
    keystroke: Option<&'a str>,
    anchor: Anchor,
    delay_ms: u32,
}

impl<'a> Tooltip<'a> {
    /// A tooltip showing plain words `label`.
    pub const fn new(label: &'a str) -> Self {
        Self {
            label,
            keystroke: None,
            anchor: Anchor::Below,
            delay_ms: DEFAULT_TOOLTIP_DELAY_MS,
        }
    }

    /// Pair the label with a single keycap shortcut (for example `"⌘↩"`).
    pub const fn keystroke(mut self, keystroke: &'a str) -> Self {
        self.keystroke = Some(keystroke);
        self
    }

    /// Choose which side of the anchor the tooltip prefers.
    pub const fn anchor(mut self, side: Anchor) -> Self {
        self.anchor = side;
        self
    }

    /// Override the hover dwell in milliseconds (`0` opens immediately).
    pub const fn delay_ms(mut self, ms: u32) -> Self {
        self.delay_ms = ms;
        self
    }
}

/// Attach a hover/focus tooltip to `anchor`. Returns `true` when the tooltip is
/// visible this frame. Pressing `Escape` while visible dismisses it without
/// moving focus off the trigger, and pointer clicks pass through the tooltip to
/// any control beneath it.
pub fn tooltip(ui: &egui::Ui, anchor: &egui::Response, config: Tooltip<'_>) -> bool {
    let ctx = ui.ctx();
    let pass = ctx.cumulative_pass_nr();
    let state_key = anchor.id.with("meridian_tooltip_state");
    let layer_id = anchor.id.with("meridian_tooltip_area");
    let reveal_id = layer_id.with("reveal");
    let (mut state, reset) = load_dwell(ctx, state_key, pass);
    if reset {
        clear_transition(ctx, reveal_id);
    }

    // `Focus::begin_pass` clears `focused_widget` on unmodified `Escape` before
    // widgets run. Check `Escape` against `state.was_open` BEFORE the `!active`
    // early return so focus-opened tooltips consume `Escape`, dismiss cleanly,
    // and keep keyboard focus on `anchor`.
    if state.was_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        let restore = state.had_focus;
        state.dismissed = true;
        state.was_open = false;
        state.had_focus = restore;
        store_dwell(ctx, state_key, state, pass);
        clear_transition(ctx, reveal_id);
        if restore {
            ctx.memory_mut(|m| m.request_focus(anchor.id));
        }
        return false;
    }

    let focused = anchor.has_focus();
    let active = anchor.hovered() || focused;
    if !active {
        state = DwellState::default();
        store_dwell(ctx, state_key, state, pass);
        clear_transition(ctx, reveal_id);
        return false;
    }

    if state.dismissed {
        state.had_focus = focused;
        store_dwell(ctx, state_key, state, pass);
        return false;
    }

    let now = ctx.input(|i| i.time);
    let ready = if focused || config.delay_ms == 0 {
        true
    } else {
        let since = *state.hover_since.get_or_insert(now);
        let delay_s = f64::from(config.delay_ms) / 1000.0;
        let elapsed = (now - since).max(0.0);
        if elapsed >= delay_s {
            true
        } else {
            ctx.request_repaint_after(Duration::from_secs_f64((delay_s - elapsed).max(0.001)));
            false
        }
    };

    if !ready {
        state.was_open = false;
        state.had_focus = focused;
        store_dwell(ctx, state_key, state, pass);
        return false;
    }

    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        state.dismissed = true;
        state.was_open = false;
        state.had_focus = focused;
        store_dwell(ctx, state_key, state, pass);
        clear_transition(ctx, reveal_id);
        if focused {
            ctx.memory_mut(|m| m.request_focus(anchor.id));
        }
        return false;
    }

    if !state.was_open {
        clear_transition(ctx, reveal_id);
        state.was_open = true;
    }
    state.had_focus = focused;
    store_dwell(ctx, state_key, state, pass);

    // Paint directly on a `LayerId` painter rather than an `egui::Area` so the
    // tooltip never registers a blocking widget rect and pointer clicks pass
    // straight through to controls underneath.
    let t = ctx.tokens();
    let style = ctx.style_of(ctx.theme());
    let settings = motion_settings(ctx);
    let sem = semantic(style.visuals.dark_mode);
    let (reveal_t, _) = animate_eased_from(
        ctx,
        reveal_id,
        0.0,
        1.0,
        DURATION_MICRO_S,
        settings.reduced_motion,
    );

    let layer = LayerId::new(Order::Tooltip, layer_id);
    let mut painter = ctx.layer_painter(layer);
    if reveal_t < 1.0 {
        painter.multiply_opacity(reveal_t);
    }

    let ink = to_color32(sem.text.primary);
    let font = egui::TextStyle::Body.resolve(&style);
    let label_galley = painter.layout_no_wrap(config.label.to_owned(), font, ink);
    let key_dim = config.keystroke.map(|k| key_size(ui, k, KeySize::Row));
    let content_w = label_galley.size().x + key_dim.map_or(0.0, |k| t.space[3] + k.x);
    let content_h = label_galley.size().y.max(key_dim.map_or(0.0, |k| k.y));

    let frame = overlay_surface(&style, t)
        .inner_margin(Margin::symmetric(t.space[3] as i8, t.space[2] as i8))
        .shadow(style.visuals.popup_shadow);
    let margin = frame.total_margin();
    let outer_size = Vec2::new(content_w + margin.sum().x, content_h + margin.sum().y);

    let mut pos = place_anchored(
        anchor.rect,
        outer_size,
        config.anchor,
        ctx.content_rect(),
        t.space[2],
    );
    if !settings.reduced_motion {
        let shift = 2.0 * (1.0 - reveal_t);
        match config.anchor {
            Anchor::Below => {
                if pos.y >= anchor.rect.center().y {
                    pos.y -= shift;
                } else {
                    pos.y += shift;
                }
            }
            Anchor::Beside => {
                if pos.x >= anchor.rect.center().x {
                    pos.x -= shift;
                } else {
                    pos.x += shift;
                }
            }
        }
    }

    let outer_rect = Rect::from_min_size(pos, outer_size);
    let content_rect = Rect::from_min_size(
        Pos2::new(pos.x + margin.left, pos.y + margin.top),
        Vec2::new(content_w, content_h),
    );
    painter.add(frame.paint(content_rect));

    let label_top = cap_centred_galley_top(&painter, &label_galley, content_rect.center().y);
    let label_w = label_galley.size().x;
    painter.galley(Pos2::new(content_rect.left(), label_top), label_galley, ink);

    if let (Some(key), Some(kdim)) = (config.keystroke, key_dim) {
        let key_rect = Rect::from_min_size(
            Pos2::new(
                content_rect.left() + label_w + t.space[3],
                content_rect.center().y - kdim.y / 2.0,
            ),
            kdim,
        );
        paint_key_on(&painter, ui, key_rect, key, KeySize::Row, KeyInk::Plain);
        let key_str = key.to_owned();
        ctx.accesskit_node_builder(layer_id.with("key"), |node| {
            node.set_role(AccessRole::Label);
            node.set_value(key_str);
            node.set_bounds(egui::accesskit::Rect {
                x0: key_rect.left().into(),
                y0: key_rect.top().into(),
                x1: key_rect.right().into(),
                y1: key_rect.bottom().into(),
            });
        });
    }

    let label = config.label.to_owned();
    ctx.accesskit_node_builder(layer_id, |node| {
        node.set_role(AccessRole::Tooltip);
        node.set_label(label);
        node.set_bounds(egui::accesskit::Rect {
            x0: outer_rect.left().into(),
            y0: outer_rect.top().into(),
            x1: outer_rect.right().into(),
            y1: outer_rect.bottom().into(),
        });
    });
    true
}

// ─── hover_card ─────────────────────────────────────────────────────────────

/// Configuration for [`hover_card`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct HoverCard<'a> {
    title: &'a str,
    subtitle: Option<&'a str>,
    anchor: Anchor,
    delay_ms: u32,
    forced_open: Option<bool>,
}

impl<'a> HoverCard<'a> {
    /// A hover card headed by `title`.
    pub const fn new(title: &'a str) -> Self {
        Self {
            title,
            subtitle: None,
            anchor: Anchor::Below,
            delay_ms: DEFAULT_HOVER_CARD_DELAY_MS,
            forced_open: None,
        }
    }

    /// Optional muted subtitle under the card's title.
    pub const fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    /// Choose which side of the anchor the card prefers.
    pub const fn anchor(mut self, side: Anchor) -> Self {
        self.anchor = side;
        self
    }

    /// Override the hover dwell in milliseconds (`0` opens immediately).
    pub const fn delay_ms(mut self, ms: u32) -> Self {
        self.delay_ms = ms;
        self
    }

    /// Control open state explicitly (for interactive previews or caller-owned
    /// toggles). Pressing `Escape` still dismisses the card and reports
    /// `dismissed = true`.
    pub const fn open(mut self, open: bool) -> Self {
        self.forced_open = Some(open);
        self
    }
}

/// What [`hover_card`] hands back.
pub struct HoverCardResponse<R> {
    /// Whether the card was drawn this frame.
    pub open: bool,
    /// `true` when `Escape` dismissed the card this frame (with focus restored
    /// to the anchor trigger).
    pub dismissed: bool,
    /// What the body closure returned while open (`None` while closed).
    pub inner: Option<R>,
}

/// Draw an anchored hover card beside `anchor`. Stays open while the pointer
/// moves from `anchor` onto the card, snaps cleanly under reduced motion, and
/// dismisses on `Escape` while restoring keyboard focus to `anchor`.
pub fn hover_card<R>(
    ui: &egui::Ui,
    anchor: &egui::Response,
    card: HoverCard<'_>,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> HoverCardResponse<R> {
    let ctx = ui.ctx();
    let pass = ctx.cumulative_pass_nr();
    let state_key = anchor.id.with("meridian_hover_card_state");
    let area_id = anchor.id.with("meridian_hover_card_area");
    let reveal_id = area_id.with("reveal");
    let rect_key = area_id.with("last_rect");
    let (mut state, reset) = load_dwell(ctx, state_key, pass);
    if reset {
        clear_transition(ctx, reveal_id);
        ctx.data_mut(|d| d.remove_temp::<Option<Rect>>(rect_key));
    }

    let focused = anchor.has_focus();

    // Handle `Escape` before checking `!active`, because egui's `Focus::begin_pass`
    // clears `focused_widget` on unmodified `Escape` before widget code runs.
    if (state.was_open || card.forced_open == Some(true))
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
    {
        state.dismissed = true;
        state.was_open = false;
        state.had_focus = true;
        store_dwell(ctx, state_key, state, pass);
        clear_transition(ctx, reveal_id);
        ctx.data_mut(|d| d.remove_temp::<Option<Rect>>(rect_key));
        ctx.memory_mut(|m| m.request_focus(anchor.id));
        return HoverCardResponse {
            open: false,
            dismissed: true,
            inner: None,
        };
    }

    let last_card_rect = ctx.data(|d| d.get_temp::<Option<Rect>>(rect_key)).flatten();
    let pointer_on_card = last_card_rect.is_some_and(|r| {
        ctx.input(|i| {
            i.pointer
                .hover_pos()
                .is_some_and(|p| r.expand(4.0).contains(p))
        })
    });

    let should_open = match card.forced_open {
        Some(false) => {
            state = DwellState::default();
            store_dwell(ctx, state_key, state, pass);
            clear_transition(ctx, reveal_id);
            ctx.data_mut(|d| d.remove_temp::<Option<Rect>>(rect_key));
            return HoverCardResponse {
                open: false,
                dismissed: false,
                inner: None,
            };
        }
        Some(true) => true,
        None => {
            let active = anchor.hovered() || focused || (state.was_open && pointer_on_card);
            if !active {
                state = DwellState::default();
                store_dwell(ctx, state_key, state, pass);
                clear_transition(ctx, reveal_id);
                ctx.data_mut(|d| d.remove_temp::<Option<Rect>>(rect_key));
                return HoverCardResponse {
                    open: false,
                    dismissed: false,
                    inner: None,
                };
            }
            if state.dismissed {
                state.had_focus = focused;
                store_dwell(ctx, state_key, state, pass);
                return HoverCardResponse {
                    open: false,
                    dismissed: false,
                    inner: None,
                };
            }
            if state.was_open || focused || card.delay_ms == 0 {
                true
            } else {
                let now = ctx.input(|i| i.time);
                let since = *state.hover_since.get_or_insert(now);
                let delay_s = f64::from(card.delay_ms) / 1000.0;
                let elapsed = (now - since).max(0.0);
                if elapsed >= delay_s {
                    true
                } else {
                    ctx.request_repaint_after(Duration::from_secs_f64(
                        (delay_s - elapsed).max(0.001),
                    ));
                    state.had_focus = focused;
                    store_dwell(ctx, state_key, state, pass);
                    false
                }
            }
        }
    };

    if !should_open {
        return HoverCardResponse {
            open: false,
            dismissed: false,
            inner: None,
        };
    }

    if !state.was_open {
        clear_transition(ctx, reveal_id);
        state.was_open = true;
    }
    state.had_focus = focused;
    store_dwell(ctx, state_key, state, pass);

    let t = ctx.tokens();
    let style = ctx.style_of(ctx.theme());
    let settings = motion_settings(ctx);
    let sem = semantic(style.visuals.dark_mode);
    let (reveal_t, _) = animate_eased_from(
        ctx,
        reveal_id,
        0.0,
        1.0,
        DURATION_SPATIAL_S,
        settings.reduced_motion,
    );

    let size = egui::AreaState::load(ctx, area_id)
        .and_then(|s| s.size)
        .unwrap_or(Vec2::ZERO);
    let mut pos = place_anchored(
        anchor.rect,
        size,
        card.anchor,
        ctx.content_rect(),
        t.space[2],
    );
    if !settings.reduced_motion {
        let shift = 4.0 * (1.0 - reveal_t);
        match card.anchor {
            Anchor::Below => {
                if pos.y >= anchor.rect.center().y {
                    pos.y -= shift;
                } else {
                    pos.y += shift;
                }
            }
            Anchor::Beside => {
                if pos.x >= anchor.rect.center().x {
                    pos.x -= shift;
                } else {
                    pos.x += shift;
                }
            }
        }
    }

    let mut shadow = style.visuals.popup_shadow;
    shadow.color = scale_alpha(shadow.color, reveal_t);
    let mut frame = overlay_surface(&style, t)
        .inner_margin(Margin::same(t.panel_padding as i8))
        .shadow(shadow);
    frame.fill = scale_alpha(frame.fill, reveal_t);
    frame.stroke.color = scale_alpha(frame.stroke.color, reveal_t);

    let content_width = t.popover_width - 2.0 * t.surface_ring - 2.0 * t.panel_padding;
    let area = egui::Area::new(area_id)
        .order(Order::Foreground)
        .fixed_pos(pos)
        .constrain(false)
        .fade_in(false)
        .show(ctx, |ui| {
            frame
                .show(ui, |ui| {
                    if reveal_t < 1.0 {
                        ui.multiply_opacity(reveal_t);
                    }
                    ui.set_width(content_width);
                    let family = medium_family(ui);
                    ui.label(
                        RichText::new(card.title)
                            .family(family)
                            .size(UI_SIZE)
                            .color(to_color32(sem.text.primary)),
                    );
                    if let Some(sub) = card.subtitle {
                        ui.label(
                            RichText::new(sub)
                                .size(CHART_LABEL_SIZE)
                                .color(to_color32(sem.text.muted)),
                        );
                    }
                    ui.add_space(t.space[2]);
                    let (rule_rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), HAIRLINE),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(
                        rule_rect,
                        radius::NONE,
                        to_color32(sem.borders.divider_overlay),
                    );
                    ui.add_space(t.space[2]);
                    let ctx_clone = ui.ctx().clone();
                    with_overlay_ground(&ctx_clone, || body(ui))
                })
                .inner
        });

    ctx.data_mut(|d| d.insert_temp(rect_key, Some(area.response.rect)));

    HoverCardResponse {
        open: true,
        dismissed: false,
        inner: Some(area.inner),
    }
}
