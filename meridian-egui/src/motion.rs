//! Bounded eased transitions, reduced-motion settings, and shared row highlight scopes.
//!
//! Every transition in this module is strictly bounded: once elapsed time
//! reaches or passes `duration_s` (`t >= 1.0`), the state snaps to `target`,
//! returns `(target, false)`, and stops calling [`egui::Context::request_repaint`],
//! guaranteeing zero idle repaints at rest.
//!
//! When reduced motion is enabled, every transition snaps to `target` on frame
//! zero and requests no repaint.

use std::hash::Hash;

use egui::epaint::Shadow;
use egui::{Color32, CornerRadius, Id, Painter, Pos2, Rangef, Rect, Shape, Stroke};
use meridian_design::{elevation, motion as design_motion, semantic};

use crate::theme::{shadow_from_design, to_color32};

/// Tactile hover and colour micro-feedback duration (`120 ms`).
pub const DURATION_MICRO_S: f32 = design_motion::MICRO_MS as f32 / 1000.0;
/// Spatial indicator leading-edge glide duration (`160 ms`).
pub const DURATION_LEAD_S: f32 = design_motion::LEAD_MS as f32 / 1000.0;
/// Standard spatial transition and popover reveal duration (`180 ms`).
pub const DURATION_SPATIAL_S: f32 = design_motion::SPATIAL_MS as f32 / 1000.0;
/// Width and fold morph duration (`200 ms`).
pub const DURATION_MORPH_S: f32 = design_motion::MORPH_MS as f32 / 1000.0;
/// Spatial indicator trailing-edge glide duration (`215 ms`).
pub const DURATION_TRAIL_S: f32 = design_motion::TRAIL_MS as f32 / 1000.0;
/// Rolling tabular count update duration (`320 ms`).
pub const DURATION_COUNT_S: f32 = design_motion::COUNT_MS as f32 / 1000.0;
/// Tactile press scale factor for interactive controls (`0.975`).
pub const PRESS_SCALE: f32 = design_motion::PRESS_SCALE;

/// Tolerance for float comparisons when deciding whether a target changed or
/// a transition has reached completion.
const TARGET_EPS: f32 = 1e-4;
const PROGRESS_SETTLE_EPS: f64 = 1e-5;

/// Motion preferences stored on an [`egui::Context`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MotionSettings {
    /// Whether reduced motion is active across components, toasts, and loading cues.
    pub reduced_motion: bool,
}

/// Stored state for a single bounded scalar transition keyed by [`egui::Id`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransitionState {
    pub from: f32,
    pub to: f32,
    pub started_at: f64,
    pub duration_s: f32,
    pub settled: bool,
}

impl TransitionState {
    /// A settled state already resting at `value`.
    #[must_use]
    pub const fn settled_at(value: f32, now: f64) -> Self {
        Self {
            from: value,
            to: value,
            started_at: now,
            duration_s: 0.0,
            settled: true,
        }
    }

    /// Evaluate the state at `now` seconds, returning `(value, is_animating)`.
    #[must_use]
    pub fn evaluate(&self, now: f64) -> (f32, bool) {
        if self.settled || !self.duration_s.is_finite() || self.duration_s <= 0.0 {
            return (self.to, false);
        }
        let elapsed = (now - self.started_at).max(0.0);
        let progress = elapsed / f64::from(self.duration_s);
        if progress >= 1.0 - PROGRESS_SETTLE_EPS {
            return (self.to, false);
        }
        let eased = ease_out_cubic(progress as f32);
        let value = self.from + (self.to - self.from) * eased;
        (value, true)
    }
}

/// Store motion preferences on `ctx`.
pub fn set_motion_settings(ctx: &egui::Context, settings: MotionSettings) {
    let key = Id::new("meridian_motion_settings");
    ctx.data_mut(|d| d.insert_temp(key, settings));
}

/// Read motion preferences from `ctx` (defaults to reduced motion off).
#[must_use]
pub fn motion_settings(ctx: &egui::Context) -> MotionSettings {
    let key = Id::new("meridian_motion_settings");
    ctx.data(|d| d.get_temp::<MotionSettings>(key))
        .unwrap_or_default()
}

/// Fast-out cubic deceleration curve (`1 - (1 - t)^3`, clamped to `0.0..=1.0`),
/// delegated to [`meridian_design::motion::ease_out_cubic`], the gentler
/// desktop counterpart to CSS's `cubic-bezier(0.22, 1, 0.36, 1)`.
#[must_use]
pub fn ease_out_cubic(t: f32) -> f32 {
    design_motion::ease_out_cubic(t)
}

/// Animate a scalar value keyed by `id` toward `target` over `duration_s`
/// seconds using [`ease_out_cubic`].
///
/// Returns `(value, is_animating)`. Calls `ctx.request_repaint()` only while
/// `is_animating` is `true`, and stops requesting repaints as soon as
/// `t >= 1.0`. When `reduced_motion` is `true` (or `duration_s <= 0.0`),
/// snaps immediately to `(target, false)` with no repaint requested.
pub fn animate_eased(
    ctx: &egui::Context,
    id: Id,
    target: f32,
    duration_s: f32,
    reduced_motion: bool,
) -> (f32, bool) {
    animate_eased_internal(ctx, id, None, target, duration_s, reduced_motion)
}

/// Like [`animate_eased`], but starts from `initial` on the first frame if no
/// state exists yet (for entry animations such as popover reveals).
pub(crate) fn animate_eased_from(
    ctx: &egui::Context,
    id: Id,
    initial: f32,
    target: f32,
    duration_s: f32,
    reduced_motion: bool,
) -> (f32, bool) {
    animate_eased_internal(ctx, id, Some(initial), target, duration_s, reduced_motion)
}

/// Stored state paired with the last egui pass that evaluated it, so an
/// unmounted widget (such as a button inside a closed modal) never replays its
/// stale hover state when reopened later.
#[derive(Clone, Copy, Debug, Default)]
struct StoredTransition {
    state: TransitionState,
    last_pass: u64,
}

/// Clear stored transition state for `id` so the next call starts fresh.
pub(crate) fn clear_transition(ctx: &egui::Context, id: Id) {
    let key = Id::new(("meridian_motion_state", id));
    ctx.data_mut(|d| d.remove_temp::<StoredTransition>(key));
}

/// Snap stored transition state for `id` immediately to `value` (settled,
/// zero repaints). Used for first-entry positioning before subsequent glides.
pub(crate) fn snap_transition(ctx: &egui::Context, id: Id, value: f32) {
    let now = ctx.input(|i| i.time);
    let pass = ctx.cumulative_pass_nr();
    let key = Id::new(("meridian_motion_state", id));
    ctx.data_mut(|d| {
        d.insert_temp(
            key,
            StoredTransition {
                state: TransitionState::settled_at(value, now),
                last_pass: pass,
            },
        )
    });
}

#[derive(Clone, Copy, Debug)]
struct ActiveHighlightScope {
    origin_y: f32,
    hover_target: Option<(f32, f32, Rangef)>,
    focus_target: Option<(f32, f32, Rangef)>,
}

#[derive(Clone, Copy, Debug, Default)]
struct ActiveHighlightSlot(Option<ActiveHighlightScope>);

#[derive(Clone, Copy, Debug, Default)]
struct RowHighlightMem {
    visible: bool,
    last_y: f32,
    last_h: f32,
    last_x_min: f32,
    last_x_max: f32,
    last_pass: u64,
}

const ACTIVE_HIGHLIGHT_KEY: &str = "meridian_row_highlight_active";

/// Register a hovered (`from_pointer = true`) or keyboard-focused
/// (`from_pointer = false`) row rect with the enclosing [`row_highlight_scope`],
/// if any. Pointer hover takes precedence over keyboard focus regardless of
/// widget draw order. Returns `true` when an enclosing scope claimed the
/// highlight so the row should skip painting its own hover fill.
pub(crate) fn register_row_highlight(ctx: &egui::Context, rect: Rect, from_pointer: bool) -> bool {
    let key = Id::new(ACTIVE_HIGHLIGHT_KEY);
    ctx.data_mut(|d| {
        if let Some(ActiveHighlightSlot(Some(mut active))) = d.get_temp::<ActiveHighlightSlot>(key)
        {
            let target = Some((rect.top() - active.origin_y, rect.height(), rect.x_range()));
            if from_pointer {
                active.hover_target = target;
            } else {
                active.focus_target = target;
            }
            d.insert_temp(key, ActiveHighlightSlot(Some(active)));
            true
        } else {
            false
        }
    })
}

/// Whether a [`row_highlight_scope`] is currently active on `ctx`.
pub(crate) fn has_active_row_highlight(ctx: &egui::Context) -> bool {
    let key = Id::new(ACTIVE_HIGHLIGHT_KEY);
    ctx.data(|d| {
        d.get_temp::<ActiveHighlightSlot>(key)
            .is_some_and(|slot| slot.0.is_some())
    })
}

/// Reset stored gliding highlight state for `id` (for example, when a popover
/// closes and reopens so no stale hover position flashes).
pub(crate) fn reset_row_highlight(ctx: &egui::Context, id: Id) {
    ctx.data_mut(|d| d.remove_temp::<RowHighlightMem>(id.with("row_hl_mem")));
    clear_transition(ctx, id.with("row_hl_y"));
    clear_transition(ctx, id.with("row_hl_h"));
    clear_transition(ctx, id.with("row_hl_alpha"));
}

/// Provide a shared concentric gliding row highlight behind rows drawn inside
/// `body`.
///
/// On first entry (when no row was highlighted on the previous frame), the
/// highlight snaps directly to the entered row without gliding from a stale
/// position, then glides smoothly (`180 ms` ease-out cubic) between sibling
/// rows and fades cleanly (`120 ms`) on pointer leave, settling to zero idle
/// repaints once complete. Under reduced motion, position and opacity snap on
/// frame zero with zero repaints.
pub fn row_highlight_scope<R>(
    ui: &mut egui::Ui,
    id_salt: impl Hash + std::fmt::Debug,
    radius: f32,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let id = ui.id().with(("meridian_row_highlight", id_salt));
    row_highlight_scope_id(ui, id, radius, body)
}

/// Internal variant taking an explicit `Id` so callers like [`crate::Popover`]
/// can reset the exact highlight state on close/reopen.
pub(crate) fn row_highlight_scope_id<R>(
    ui: &mut egui::Ui,
    id: Id,
    radius: f32,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let settings = motion_settings(ui.ctx());

    let origin_y = ui.max_rect().top();
    let bg_idx = ui.painter().add(Shape::Noop);

    let key = Id::new(ACTIVE_HIGHLIGHT_KEY);
    let prev_slot = ui.ctx().data_mut(|d| {
        let prev = d.get_temp::<ActiveHighlightSlot>(key).unwrap_or_default();
        d.insert_temp(
            key,
            ActiveHighlightSlot(Some(ActiveHighlightScope {
                origin_y,
                hover_target: None,
                focus_target: None,
            })),
        );
        prev
    });

    let inner = body(ui);

    let target = ui.ctx().data_mut(|d| {
        let cur = d
            .get_temp::<ActiveHighlightSlot>(key)
            .and_then(|slot| slot.0)
            .and_then(|s| s.hover_target.or(s.focus_target));
        d.insert_temp(key, prev_slot);
        cur
    });

    let mem_key = id.with("row_hl_mem");
    let y_id = id.with("row_hl_y");
    let h_id = id.with("row_hl_h");
    let alpha_id = id.with("row_hl_alpha");
    let pass = ui.ctx().cumulative_pass_nr();
    let mut mem = ui
        .ctx()
        .data(|d| d.get_temp::<RowHighlightMem>(mem_key))
        .unwrap_or_default();
    if mem.visible && pass > mem.last_pass.saturating_add(1) {
        // Scope was unmounted for at least one pass: drop stale geometry so
        // remounting snaps cleanly to the first hovered/focused row.
        mem.visible = false;
    }

    let sem = semantic(ui.visuals().dark_mode);
    let hover_fill = to_color32(if crate::overlay::on_overlay_ground(ui.ctx()) {
        sem.surfaces.overlay_hover
    } else {
        sem.rows.hover_background
    });
    let corners = CornerRadius::same(radius.round() as u8);

    match target {
        Some((rel_y, h, x_range)) => {
            let (cur_y, cur_h) = if !mem.visible {
                // First entry from hidden: snap geometry immediately so the
                // highlight never glides across from a stale prior row.
                snap_transition(ui.ctx(), y_id, rel_y);
                snap_transition(ui.ctx(), h_id, h);
                (rel_y, h)
            } else {
                (
                    animate_eased(
                        ui.ctx(),
                        y_id,
                        rel_y,
                        DURATION_SPATIAL_S,
                        settings.reduced_motion,
                    )
                    .0,
                    animate_eased(
                        ui.ctx(),
                        h_id,
                        h,
                        DURATION_SPATIAL_S,
                        settings.reduced_motion,
                    )
                    .0,
                )
            };
            let (alpha, _) = animate_eased_from(
                ui.ctx(),
                alpha_id,
                0.0,
                1.0,
                DURATION_MICRO_S,
                settings.reduced_motion,
            );
            mem = RowHighlightMem {
                visible: true,
                last_y: cur_y,
                last_h: cur_h,
                last_x_min: x_range.min,
                last_x_max: x_range.max,
                last_pass: pass,
            };
            ui.ctx().data_mut(|d| d.insert_temp(mem_key, mem));
            if alpha > 0.001 && cur_h > 0.0 {
                let rect =
                    Rect::from_x_y_ranges(x_range, (origin_y + cur_y)..=(origin_y + cur_y + cur_h));
                ui.painter().set(
                    bg_idx,
                    Shape::rect_filled(rect, corners, scale_alpha(hover_fill, alpha)),
                );
            }
        }
        None => {
            let (alpha, _) = animate_eased(
                ui.ctx(),
                alpha_id,
                0.0,
                DURATION_MICRO_S,
                settings.reduced_motion,
            );
            if alpha > 0.001 && mem.last_h > 0.0 {
                // Keep `mem.visible` and the y/h transitions fresh while visibly
                // fading out (zero extra repaints) so crossing a `menu_separator`,
                // unavailable row, or current vertical tab glides smoothly instead
                // of snapping; only mark hidden once the fade completes.
                snap_transition(ui.ctx(), y_id, mem.last_y);
                snap_transition(ui.ctx(), h_id, mem.last_h);
                mem.last_pass = pass;
                ui.ctx().data_mut(|d| d.insert_temp(mem_key, mem));
                let rect = Rect::from_x_y_ranges(
                    mem.last_x_min..=mem.last_x_max,
                    (origin_y + mem.last_y)..=(origin_y + mem.last_y + mem.last_h),
                );
                ui.painter().set(
                    bg_idx,
                    Shape::rect_filled(rect, corners, scale_alpha(hover_fill, alpha)),
                );
            } else if mem.visible {
                mem.visible = false;
                mem.last_pass = pass;
                ui.ctx().data_mut(|d| d.insert_temp(mem_key, mem));
            }
        }
    }

    inner
}

fn animate_eased_internal(
    ctx: &egui::Context,
    id: Id,
    initial: Option<f32>,
    target: f32,
    duration_s: f32,
    reduced_motion: bool,
) -> (f32, bool) {
    if !target.is_finite() {
        return (0.0, false);
    }
    let now = ctx.input(|i| i.time);
    let pass = ctx.cumulative_pass_nr();
    let key = Id::new(("meridian_motion_state", id));

    if reduced_motion || !duration_s.is_finite() || duration_s <= 0.0 {
        ctx.data_mut(|d| {
            d.insert_temp(
                key,
                StoredTransition {
                    state: TransitionState::settled_at(target, now),
                    last_pass: pass,
                },
            )
        });
        return (target, false);
    }

    let (value, is_animating) = ctx.data_mut(|d| {
        let fresh = match d.get_temp::<StoredTransition>(key) {
            Some(stored) if pass <= stored.last_pass.saturating_add(1) => Some(stored.state),
            _ => None,
        };
        let state = match fresh {
            Some(mut state) => {
                if (state.to - target).abs() > TARGET_EPS {
                    let (current, _) = state.evaluate(now);
                    if (current - target).abs() <= TARGET_EPS {
                        state = TransitionState::settled_at(target, now);
                    } else {
                        state = TransitionState {
                            from: current,
                            to: target,
                            started_at: now,
                            duration_s,
                            settled: false,
                        };
                    }
                }
                state
            }
            None => match initial {
                Some(start) if start.is_finite() && (start - target).abs() > TARGET_EPS => {
                    TransitionState {
                        from: start,
                        to: target,
                        started_at: now,
                        duration_s,
                        settled: false,
                    }
                }
                _ => TransitionState::settled_at(target, now),
            },
        };

        let (value, animating) = state.evaluate(now);
        let stored = if animating {
            state
        } else {
            TransitionState::settled_at(target, now)
        };
        d.insert_temp(
            key,
            StoredTransition {
                state: stored,
                last_pass: pass,
            },
        );
        (value, animating)
    });

    if is_animating {
        ctx.request_repaint();
    }
    (value, is_animating)
}

/// Linearly interpolate two premultiplied [`Color32`] colours directly in
/// premultiplied space so opaque-to-opaque, translucent, and transparent fades
/// never double-premultiply RGB channels.
#[must_use]
pub(crate) fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix =
        |x: u8, y: u8| -> u8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8 };
    Color32::from_rgba_premultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// Scale a premultiplied colour's opacity by `factor` (clamped to `0.0..=1.0`)
/// without double-premultiplying already-translucent colours.
#[must_use]
pub(crate) fn scale_alpha(c: Color32, factor: f32) -> Color32 {
    let factor = factor.clamp(0.0, 1.0);
    if factor >= 1.0 {
        c
    } else if factor <= 0.0 {
        Color32::TRANSPARENT
    } else {
        c.gamma_multiply(factor)
    }
}

/// Linearly interpolate two [`Shadow`] values for hover elevation transitions.
#[must_use]
pub(crate) fn lerp_shadow(a: Shadow, b: Shadow, t: f32) -> Shadow {
    let t = t.clamp(0.0, 1.0);
    let mix_i8 =
        |x: i8, y: i8| -> i8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as i8 };
    let mix_u8 =
        |x: u8, y: u8| -> u8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8 };
    Shadow {
        offset: [
            mix_i8(a.offset[0], b.offset[0]),
            mix_i8(a.offset[1], b.offset[1]),
        ],
        blur: mix_u8(a.blur, b.blur),
        spread: mix_u8(a.spread, b.spread),
        color: lerp_color(a.color, b.color, t),
    }
}

/// Warm surface ring colour for interactive controls, interpolated between
/// [`elevation::control`] and [`elevation::control_hover`].
#[must_use]
pub(crate) fn control_ring(dark: bool, hover_t: f32) -> Color32 {
    let rest = to_color32(elevation::control(dark).ring);
    let hover = to_color32(elevation::control_hover(dark).ring);
    lerp_color(rest, hover, hover_t)
}

/// Diffused drop shadow for interactive controls, interpolated between
/// [`elevation::control`] and [`elevation::control_hover`].
#[must_use]
pub(crate) fn control_shadow(dark: bool, hover_t: f32) -> Shadow {
    let rest = shadow_from_design(elevation::control(dark).drop);
    let hover = shadow_from_design(elevation::control_hover(dark).drop);
    lerp_shadow(rest, hover, hover_t)
}

/// Paint a fold or section chevron rotated smoothly from right (`t = 0.0`) to
/// down (`t = 1.0`).
pub(crate) fn paint_rotating_chevron(
    painter: &Painter,
    centre: Pos2,
    size: f32,
    t: f32,
    ink: Color32,
) {
    let angle = t.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
    let (sin, cos) = angle.sin_cos();
    let rot = |dx: f32, dy: f32| -> Pos2 {
        Pos2::new(
            centre.x + dx * cos - dy * sin,
            centre.y + dx * sin + dy * cos,
        )
    };
    let arm = size * 0.24;
    let points = vec![
        rot(-arm * 0.5, -arm),
        rot(arm * 0.6, 0.0),
        rot(-arm * 0.5, arm),
    ];
    painter.add(Shape::line(points, Stroke::new(1.35, ink)));
}

/// Paint a diffused shadow behind `rect`.
pub(crate) fn paint_soft_shadow(
    painter: &Painter,
    rect: Rect,
    corner_radius: CornerRadius,
    shadow: Shadow,
) {
    if shadow != Shadow::NONE {
        painter.add(Shape::from(shadow.as_shape(rect, corner_radius)));
    }
}

/// Scale `rect` uniformly around its centre by `scale`.
#[must_use]
pub(crate) fn scale_rect_centered(rect: Rect, scale: f32) -> Rect {
    if (scale - 1.0).abs() <= 1e-4 {
        return rect;
    }
    Rect::from_center_size(rect.center(), rect.size() * scale)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// Warm up a fresh `egui::Context` past its initial startup passes so any
    /// subsequent `repaint_delay == Duration::ZERO` comes strictly from our
    /// transition helper.
    fn warm_context() -> egui::Context {
        let ctx = egui::Context::default();
        for i in 0..3 {
            let _ = ctx.run_ui(
                egui::RawInput {
                    time: Some(-0.1 + f64::from(i) * 0.016),
                    ..Default::default()
                },
                |_| {},
            );
        }
        ctx
    }

    fn step_frame(
        ctx: &egui::Context,
        time: f64,
        id: Id,
        target: f32,
        duration_s: f32,
        reduced_motion: bool,
    ) -> ((f32, bool), Duration) {
        let mut out = (0.0, false);
        let input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        let full = ctx.run_ui(input, |ctx| {
            out = animate_eased(ctx, id, target, duration_s, reduced_motion);
        });
        let repaint_delay = full
            .viewport_output
            .values()
            .map(|v| v.repaint_delay)
            .min()
            .unwrap_or(Duration::MAX);
        (out, repaint_delay)
    }

    #[test]
    fn ease_out_cubic_bounds_and_deceleration() {
        assert_eq!(ease_out_cubic(-0.5), 0.0);
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert!((ease_out_cubic(0.5) - 0.875).abs() < 1e-6);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert_eq!(ease_out_cubic(1.5), 1.0);
        assert_eq!(ease_out_cubic(f32::NAN), 0.0);
    }

    #[test]
    fn transition_stops_requesting_repaint_once_settled() {
        let ctx = warm_context();
        let id = Id::new("bounded_glide");
        let duration = 0.18_f32;

        // Initial mount settles at 0.0 without requesting idle repaints.
        let ((v0, anim0), delay0) = step_frame(&ctx, 0.0, id, 0.0, duration, false);
        assert_eq!(v0, 0.0);
        assert!(!anim0);
        assert!(
            delay0 > Duration::from_secs(1),
            "initial settled mount should not request repaint; got {delay0:?}"
        );

        // Retarget to 100.0 at t = 0.0 starts animating and requests a repaint.
        let ((v1, anim1), delay1) = step_frame(&ctx, 0.0, id, 100.0, duration, false);
        assert_eq!(v1, 0.0);
        assert!(anim1);
        assert_eq!(delay1, Duration::ZERO);

        // Halfway at t = 0.09 (progress 0.5 -> ease_out_cubic = 0.875 -> 87.5).
        let ((v2, anim2), delay2) = step_frame(&ctx, 0.09, id, 100.0, duration, false);
        assert!((v2 - 87.5).abs() < 1e-3, "expected ~87.5, got {v2}");
        assert!(anim2);
        assert_eq!(delay2, Duration::ZERO);

        // At t = 0.18 (progress >= 1.0), transition settles and stops requesting repaints.
        let ((v3, anim3), _) = step_frame(&ctx, 0.18, id, 100.0, duration, false);
        assert_eq!(v3, 100.0);
        assert!(!anim3);

        // On the very next frame, egui records zero repaint causes from the settled frame
        // and drops to idle (Duration::MAX) with no further repaints requested.
        let ((v4, anim4), delay4) = step_frame(&ctx, 0.20, id, 100.0, duration, false);
        assert_eq!(v4, 100.0);
        assert!(!anim4);
        assert!(
            ctx.repaint_causes().is_empty(),
            "settled frame at t >= 1.0 must not call request_repaint()"
        );
        assert!(
            delay4 > Duration::from_secs(1),
            "idle frame after settle must not request repaint; got {delay4:?}"
        );

        // Continued idle frames stay silent forever.
        let ((v5, anim5), delay5) = step_frame(&ctx, 0.50, id, 100.0, duration, false);
        assert_eq!(v5, 100.0);
        assert!(!anim5);
        assert!(delay5 > Duration::from_secs(1));
    }

    #[test]
    fn reduced_motion_snaps_to_target_on_first_frame() {
        let ctx = warm_context();
        let id = Id::new("reduced_snap");

        // Frame 0 starts at 0.0.
        let ((v0, anim0), delay0) = step_frame(&ctx, 0.0, id, 0.0, 0.18, true);
        assert_eq!(v0, 0.0);
        assert!(!anim0);
        assert!(delay0 > Duration::from_secs(1));

        // Changing target to 100.0 with reduced_motion = true snaps immediately on frame 0.
        let ((v1, anim1), delay1) = step_frame(&ctx, 0.0, id, 100.0, 0.18, true);
        assert_eq!(v1, 100.0);
        assert!(!anim1);
        assert!(
            delay1 > Duration::from_secs(1),
            "reduced motion must never request a repaint; got {delay1:?}"
        );
    }

    #[test]
    fn mid_flight_retarget_starts_from_current_value_and_settles() {
        let ctx = warm_context();
        let id = Id::new("retarget");

        let _ = step_frame(&ctx, 0.0, id, 0.0, 0.20, false);
        let _ = step_frame(&ctx, 0.0, id, 100.0, 0.20, false);
        // At t = 0.10 (halfway -> 87.5), retarget back to 0.0.
        let ((mid, anim_mid), delay_mid) = step_frame(&ctx, 0.10, id, 0.0, 0.20, false);
        assert!(
            (mid - 87.5).abs() < 1e-3,
            "expected retarget from ~87.5, got {mid}"
        );
        assert!(anim_mid);
        assert_eq!(delay_mid, Duration::ZERO);

        // At t = 0.30 (elapsed 0.20), settles cleanly to 0.0; next frame is completely idle.
        let ((end, anim_end), _) = step_frame(&ctx, 0.30, id, 0.0, 0.20, false);
        assert_eq!(end, 0.0);
        assert!(!anim_end);
        let ((idle, anim_idle), delay_idle) = step_frame(&ctx, 0.32, id, 0.0, 0.20, false);
        assert_eq!(idle, 0.0);
        assert!(!anim_idle);
        assert!(ctx.repaint_causes().is_empty());
        assert!(delay_idle > Duration::from_secs(1));
    }

    #[test]
    fn entry_animation_from_initial_settles_and_honours_reduced_motion() {
        let ctx = warm_context();
        let id = Id::new("reveal");

        let run = |time: f64, reduced: bool| {
            let mut out = (0.0, false);
            let full = ctx.run_ui(
                egui::RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    out = animate_eased_from(ctx, id, 0.0, 1.0, 0.18, reduced);
                },
            );
            let delay = full
                .viewport_output
                .values()
                .map(|v| v.repaint_delay)
                .min()
                .unwrap_or(Duration::MAX);
            (out, delay)
        };

        let ((v0, a0), d0) = run(1.0, false);
        assert_eq!(v0, 0.0);
        assert!(a0);
        assert_eq!(d0, Duration::ZERO);

        let ((v1, a1), _) = run(1.18, false);
        assert_eq!(v1, 1.0);
        assert!(!a1);
        let ((v2, a2), d2) = run(1.20, false);
        assert_eq!(v2, 1.0);
        assert!(!a2);
        assert!(ctx.repaint_causes().is_empty());
        assert!(d2 > Duration::from_secs(1));

        clear_transition(&ctx, id);
        let ((vr, ar), dr) = run(2.0, true);
        assert_eq!(vr, 1.0);
        assert!(!ar);
        assert!(dr > Duration::from_secs(1));
    }

    #[test]
    fn premultiplied_colour_helpers_do_not_double_premultiply() {
        let ring = to_color32(elevation::overlay(true).ring);
        assert_eq!(scale_alpha(ring, 1.0), ring);
        assert_eq!(scale_alpha(ring, 0.0), Color32::TRANSPARENT);

        let mid = lerp_color(Color32::TRANSPARENT, Color32::WHITE, 0.5);
        assert_eq!(mid, Color32::from_rgba_unmultiplied(255, 255, 255, 128));
    }

    #[test]
    fn control_elevation_endpoints_match_design_tokens() {
        for dark in [false, true] {
            let rest = elevation::control(dark);
            let hover = elevation::control_hover(dark);
            assert_eq!(control_ring(dark, 0.0), to_color32(rest.ring));
            assert_eq!(control_ring(dark, 1.0), to_color32(hover.ring));
            assert_eq!(control_shadow(dark, 0.0), shadow_from_design(rest.drop));
            assert_eq!(control_shadow(dark, 1.0), shadow_from_design(hover.drop));
        }
    }

    #[test]
    fn unmounted_widget_does_not_replay_stale_hover_when_reopened() {
        let ctx = warm_context();
        let id = Id::new("modal_btn_hover");

        // Button settles hovered (1.0) while modal is open.
        let _ = step_frame(&ctx, 1.0, id, 1.0, 0.12, false);
        let ((hovered, anim), _) = step_frame(&ctx, 1.12, id, 1.0, 0.12, false);
        assert_eq!(hovered, 1.0);
        assert!(!anim);

        // Modal closes: two passes run without evaluating the button.
        for t in [1.20, 1.30] {
            let _ = ctx.run_ui(
                egui::RawInput {
                    time: Some(t),
                    ..Default::default()
                },
                |_ctx| {},
            );
        }

        // Modal reopens with the pointer elsewhere (target = 0.0): must start
        // cleanly at resting 0.0 with zero repaint requested.
        let ((rest, anim_after), delay) = step_frame(&ctx, 1.40, id, 0.0, 0.12, false);
        assert_eq!(rest, 0.0);
        assert!(!anim_after);
        assert!(
            delay > Duration::from_secs(1),
            "reopened unhovered widget must not request a fade-out repaint; got {delay:?}"
        );
    }
}
