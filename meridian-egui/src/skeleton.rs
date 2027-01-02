//! The skeleton: a calm layout-matched loading placeholder.
//!
//! Honours `guidelines/attention.md`:
//! - **100 ms shimmer delay (`SHIMMER_DELAY_MS`):** reserves layout geometry
//!   immediately (0 px shift) while holding shimmer motion off for the first
//!   `100 ms` so fast local operations never flash, scheduling one delayed
//!   wake-up rather than spinning frames early.
//! - **Reduced-motion parity:** under `MotionSettings { reduced_motion: true }`,
//!   renders a calm static tint with `shimmer_active == false` and requests
//!   zero repaints.

use std::hash::Hash;
use std::time::Duration;

use egui::{CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use meridian_design::motion::SHIMMER_DELAY_MS;
use meridian_design::scales::{GRAY_DARK, GRAY_LIGHT};
use meridian_design::spacing::ROW_GRID;
use meridian_design::{elevation, radius, semantic};

use crate::motion::{lerp_color, motion_settings};
use crate::theme::to_color32;
use crate::MeridianUi;

const LINE_HEIGHT: f32 = 12.0;
const CARD_HEIGHT: f32 = 76.0;
const CHART_HEIGHT: f32 = 112.0;
const AVATAR_SIDE: f32 = 28.0;
const SHIMMER_CYCLE_S: f64 = 1.4;

/// Layout-matched shape of a [`Skeleton`] placeholder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkeletonShape {
    /// One text line across the offered width.
    Line,
    /// Stacked text lines, with the trailing line shortened for natural prose
    /// rhythm.
    Lines(usize),
    /// One table or list row (`ROW_GRID` height).
    Row,
    /// Stacked table or list rows.
    Rows(usize),
    /// A raised card block with title and body bars inside.
    Card,
    /// A chart block with vertical bar placeholders.
    Chart,
    /// A circular avatar or mark placeholder.
    Avatar,
}

/// Configuration for [`skeleton`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Skeleton<'a> {
    shape: SkeletonShape,
    elapsed_ms: Option<u32>,
    accessible_name: &'a str,
}

impl<'a> Skeleton<'a> {
    /// A layout-matched skeleton of `shape`.
    pub const fn new(shape: SkeletonShape) -> Self {
        Self {
            shape,
            elapsed_ms: None,
            accessible_name: "Loading",
        }
    }

    /// Provide an explicit elapsed duration in milliseconds instead of
    /// tracking mount time automatically.
    pub const fn elapsed_ms(mut self, ms: u32) -> Self {
        self.elapsed_ms = Some(ms);
        self
    }

    /// Accessible label announced as a progress indicator (`"Loading"` by default).
    pub const fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = name;
        self
    }
}

/// What [`skeleton`] hands back.
#[derive(Clone, Debug)]
pub struct SkeletonResponse {
    /// Allocated placeholder response.
    pub response: egui::Response,
    /// `true` while calm shimmer motion is actively sweeping (`false` during
    /// the first `100 ms` or whenever reduced motion is enabled).
    pub shimmer_active: bool,
    /// Elapsed milliseconds observed on this frame.
    pub elapsed_ms: u32,
}

#[derive(Clone, Copy, Debug)]
struct SkeletonMount {
    mounted_at: f64,
    last_pass: u64,
}

/// Draw a calm layout-matched loading skeleton keyed by `id_salt`.
pub fn skeleton(
    ui: &mut egui::Ui,
    id_salt: impl Hash + std::fmt::Debug,
    config: Skeleton<'_>,
) -> SkeletonResponse {
    let ctx = ui.ctx();
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let t = ui.tokens();
    let reduced = motion_settings(ctx).reduced_motion;
    let now = ctx.input(|i| i.time);
    let pass = ctx.cumulative_pass_nr();
    let id = ui.id().with(("meridian_skeleton", id_salt));

    let elapsed_s = match config.elapsed_ms {
        Some(ms) => f64::from(ms) / 1000.0,
        None => {
            let mounted_at = ctx.data_mut(|d| {
                let fresh = match d.get_temp::<SkeletonMount>(id) {
                    Some(m) if pass <= m.last_pass.saturating_add(1) => m.mounted_at,
                    _ => now,
                };
                d.insert_temp(
                    id,
                    SkeletonMount {
                        mounted_at: fresh,
                        last_pass: pass,
                    },
                );
                fresh
            });
            (now - mounted_at).max(0.0)
        }
    };
    let elapsed_ms = (elapsed_s * 1000.0).round() as u32;

    let shimmer_active = !reduced && elapsed_ms >= SHIMMER_DELAY_MS;
    if !reduced {
        if shimmer_active {
            ctx.request_repaint();
        } else {
            let remaining = u64::from(SHIMMER_DELAY_MS.saturating_sub(elapsed_ms)).max(1);
            ctx.request_repaint_after(Duration::from_millis(remaining));
        }
    }

    let width = ui.available_width().max(48.0);
    let total_size = match config.shape {
        SkeletonShape::Line => Vec2::new(width, LINE_HEIGHT),
        SkeletonShape::Lines(n) => {
            let count = n.max(1) as f32;
            Vec2::new(width, count * LINE_HEIGHT + (count - 1.0) * t.space[2])
        }
        SkeletonShape::Row => Vec2::new(width, ROW_GRID),
        SkeletonShape::Rows(n) => {
            let count = n.max(1) as f32;
            Vec2::new(width, count * ROW_GRID + (count - 1.0) * t.space[1])
        }
        SkeletonShape::Card => Vec2::new(width, CARD_HEIGHT),
        SkeletonShape::Chart => Vec2::new(width, CHART_HEIGHT),
        SkeletonShape::Avatar => Vec2::splat(AVATAR_SIDE),
    };

    let (rect, response) = ui.allocate_exact_size(total_size, Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::ProgressIndicator,
            ui.is_enabled(),
            config.accessible_name,
        )
    });

    if ui.is_rect_visible(rect) {
        let base_tint = to_color32(sem.surfaces.sunken);
        let lift_tint = to_color32(if dark { GRAY_DARK[3] } else { GRAY_LIGHT[3] });
        let fill = if shimmer_active {
            // Start shimmer phase at 0.0 when the 100 ms delay elapses so the
            // first animated frame equals the resting tint and eases smoothly
            // upward with no snap.
            let shimmer_s = (elapsed_s - f64::from(SHIMMER_DELAY_MS) / 1000.0).max(0.0);
            let phase = ((shimmer_s / SHIMMER_CYCLE_S) % 1.0) as f32;
            let wave = 0.5 - 0.5 * (phase * std::f32::consts::TAU).cos();
            lerp_color(base_tint, lift_tint, wave)
        } else {
            base_tint
        };
        let painter = ui.painter();
        let chip_r = CornerRadius::same(radius::CHIP.round() as u8);
        let panel_r = CornerRadius::same(radius::PANEL.round() as u8);

        match config.shape {
            SkeletonShape::Line => {
                painter.rect_filled(rect, chip_r, fill);
            }
            SkeletonShape::Lines(n) => {
                let count = n.max(1);
                for i in 0..count {
                    let frac = if count > 1 && i + 1 == count {
                        0.68
                    } else {
                        1.0
                    };
                    let y = rect.top() + i as f32 * (LINE_HEIGHT + t.space[2]);
                    let bar = Rect::from_min_size(
                        Pos2::new(rect.left(), y),
                        Vec2::new(rect.width() * frac, LINE_HEIGHT),
                    );
                    painter.rect_filled(bar, chip_r, fill);
                }
            }
            SkeletonShape::Row => {
                painter.rect_filled(rect, chip_r, fill);
            }
            SkeletonShape::Rows(n) => {
                let count = n.max(1);
                for i in 0..count {
                    let y = rect.top() + i as f32 * (ROW_GRID + t.space[1]);
                    let row_rect = Rect::from_min_size(
                        Pos2::new(rect.left(), y),
                        Vec2::new(rect.width(), ROW_GRID),
                    );
                    painter.rect_filled(row_rect, chip_r, fill);
                }
            }
            SkeletonShape::Card => {
                let elev = elevation::card(dark);
                painter.rect(
                    rect,
                    panel_r,
                    to_color32(sem.surfaces.raised),
                    Stroke::new(elevation::SURFACE_RING, to_color32(elev.ring)),
                    StrokeKind::Inside,
                );
                let inner = rect.shrink2(Vec2::new(t.space[4], t.space[4]));
                let title_bar = Rect::from_min_size(
                    inner.left_top(),
                    Vec2::new(inner.width() * 0.45, LINE_HEIGHT),
                );
                let body_1 = Rect::from_min_size(
                    Pos2::new(inner.left(), title_bar.bottom() + t.space[3]),
                    Vec2::new(inner.width(), LINE_HEIGHT),
                );
                let body_2 = Rect::from_min_size(
                    Pos2::new(inner.left(), body_1.bottom() + t.space[2]),
                    Vec2::new(inner.width() * 0.72, LINE_HEIGHT),
                );
                painter.rect_filled(title_bar, chip_r, fill);
                painter.rect_filled(body_1, chip_r, fill);
                painter.rect_filled(body_2, chip_r, fill);
            }
            SkeletonShape::Chart => {
                let elev = elevation::card(dark);
                painter.rect(
                    rect,
                    panel_r,
                    to_color32(sem.surfaces.raised),
                    Stroke::new(elevation::SURFACE_RING, to_color32(elev.ring)),
                    StrokeKind::Inside,
                );
                let inner = rect.shrink2(Vec2::new(t.space[4], t.space[4]));
                let heights = [0.35_f32, 0.72, 0.56, 0.88, 0.64, 0.42, 0.78];
                let gap = t.space[2];
                let bar_w = ((inner.width() - gap * (heights.len() as f32 - 1.0))
                    / heights.len() as f32)
                    .max(4.0);
                for (i, h) in heights.iter().enumerate() {
                    let bh = inner.height() * *h;
                    let x = inner.left() + i as f32 * (bar_w + gap);
                    let bar = Rect::from_min_size(
                        Pos2::new(x, inner.bottom() - bh),
                        Vec2::new(bar_w, bh),
                    );
                    painter.rect_filled(bar, chip_r, fill);
                }
            }
            SkeletonShape::Avatar => {
                painter.circle_filled(rect.center(), AVATAR_SIDE * 0.5, fill);
            }
        }
    }

    SkeletonResponse {
        response,
        shimmer_active,
        elapsed_ms,
    }
}
