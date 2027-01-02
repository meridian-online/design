//! The live step card: a fixed-header-height Protocol execution step card across
//! all five states (`Idle`, `Running`, `Done`, `Failed`, `Skipped`).
//!
//! Honours `guidelines/attention.md`:
//! - **0 px header jump:** the header band is locked to `BAND_HEIGHT` (`36 px`)
//!   in every state so entering or leaving `Running` never shifts surrounding
//!   layout.
//! - **In-place settlement:** transitioning `Running -> Done` eases cleanly
//!   over `DURATION_MORPH_S` (`200 ms`) to a status-green check and rolled-up
//!   duration (`184 ms`, `1.42s`, `2m 05s`, `1h 02m`), then stops requesting
//!   repaints at `t >= 1.0`.
//! - **Reduced-motion parity:** under `MotionSettings { reduced_motion: true }`,
//!   even `Running` draws a steady Cobalt ring and static phrase with zero
//!   repaint requests.
//! - **Skipped readability:** `Skipped` dims the title to `text.muted`
//!   (`>= 4.5:1` on `surfaces.raised`), paints a clean strikethrough hairline,
//!   and shows an explicit `"Skipped"` label.

use std::hash::Hash;

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Color32, CornerRadius, FontFamily, FontId, Margin, Pos2, Rect, Sense, Shape, Stroke, Vec2,
};
use meridian_design::control::{HAIRLINE, ICON_MD, ICON_SM};
use meridian_design::scales::{RED_DARK, RED_LIGHT};
use meridian_design::spacing::BAND_HEIGHT;
use meridian_design::typography::{CHART_LABEL_SIZE, UI_SIZE};
use meridian_design::{elevation, radius, semantic, Role};

use crate::button::{button, button_size, Button};
use crate::icons;
use crate::motion::{
    animate_eased, motion_settings, paint_rotating_chevron, scale_alpha, DURATION_MICRO_S,
    DURATION_MORPH_S,
};
use crate::theme::{shadow_from_design, to_color32};
use crate::widgets::{cap_centred_galley_top, focus_ring, medium_family};
use crate::MeridianUi;

/// Format an elapsed duration in milliseconds following `guidelines/attention.md`:
/// `184 ms`, `1.42s`, `2m 05s`, `1h 02m`.
#[must_use]
pub fn format_duration_ms(ms: u64) -> String {
    if ms < 1_000 {
        format!("{ms} ms")
    } else if ms < 60_000 {
        let secs = ms / 1_000;
        let centis = (ms % 1_000) / 10;
        format!("{secs}.{centis:02}s")
    } else if ms < 3_600_000 {
        let mins = ms / 60_000;
        let secs = (ms % 60_000) / 1_000;
        format!("{mins}m {secs:02}s")
    } else {
        let hrs = ms / 3_600_000;
        let mins = (ms % 3_600_000) / 60_000;
        format!("{hrs}h {mins:02}m")
    }
}

/// Execution state of a [`LiveStepCard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepCardState {
    /// Ready to run; no run active or completed yet.
    #[default]
    Idle,
    /// Currently executing; shows one calm motion cue and rolling phrase.
    Running,
    /// Completed cleanly; shows check mark and rolled-up duration.
    Done,
    /// Failed; shows inline explanation and optional retry control.
    Failed,
    /// Skipped; stepped back with readable muted ink, strike, and explicit label.
    Skipped,
}

impl StepCardState {
    /// Plain state word announced to assistive technology.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            StepCardState::Idle => "idle",
            StepCardState::Running => "running",
            StepCardState::Done => "done",
            StepCardState::Failed => "failed",
            StepCardState::Skipped => "skipped",
        }
    }
}

/// Configuration for [`live_step_card`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct LiveStepCard<'a> {
    title: &'a str,
    state: StepCardState,
    phrase: Option<&'a str>,
    duration_ms: Option<u64>,
    summary: Option<&'a str>,
    error: Option<&'a str>,
    retry_label: &'a str,
    can_retry: bool,
    open: bool,
    collapsible: bool,
    selected: bool,
}

impl<'a> LiveStepCard<'a> {
    /// A step card titled `title` in `state`.
    pub const fn new(title: &'a str, state: StepCardState) -> Self {
        Self {
            title,
            state,
            phrase: None,
            duration_ms: None,
            summary: None,
            error: None,
            retry_label: "Retry",
            can_retry: true,
            open: false,
            collapsible: false,
            selected: false,
        }
    }

    /// Rolling activity phrase shown while [`StepCardState::Running`].
    pub const fn phrase(mut self, phrase: &'a str) -> Self {
        self.phrase = Some(phrase);
        self
    }

    /// Elapsed or rolled-up step duration in milliseconds.
    pub const fn duration_ms(mut self, ms: u64) -> Self {
        self.duration_ms = Some(ms);
        self
    }

    /// Compact output summary shown beside the duration when settled or idle
    /// (for example `"19,028 rows"`).
    pub const fn summary(mut self, summary: &'a str) -> Self {
        self.summary = Some(summary);
        self
    }

    /// Inline failure message shown below the header while [`StepCardState::Failed`].
    pub const fn error(mut self, error: &'a str) -> Self {
        self.error = Some(error);
        self
    }

    /// Override the inline retry button label (`"Retry"` by default).
    pub const fn retry_label(mut self, label: &'a str) -> Self {
        self.retry_label = label;
        self
    }

    /// Control whether the inline retry button appears in [`StepCardState::Failed`]
    /// (`true` by default).
    pub const fn can_retry(mut self, can_retry: bool) -> Self {
        self.can_retry = can_retry;
        self
    }

    /// Whether the collapsible detail body is currently open.
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Allow the header to fold open and closed to show details (`false` by default).
    pub const fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Highlight the card as the currently selected step.
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// What [`live_step_card`] hands back.
pub struct LiveStepCardResponse<R> {
    /// The header row's response.
    pub response: egui::Response,
    /// The exact header rect (locked to `BAND_HEIGHT` across all five states).
    pub header_rect: Rect,
    /// Open state after this frame (toggled when clicked or activated).
    pub open: bool,
    /// `true` when the header fold state changed this frame.
    pub toggled: bool,
    /// `true` when the inline Retry button was clicked in [`StepCardState::Failed`].
    pub retried: bool,
    /// Output of the detail body closure, `Some` while open.
    pub inner: Option<R>,
}

/// Draw a living Protocol execution step card with fixed header height across
/// all five states.
pub fn live_step_card<R>(
    ui: &mut egui::Ui,
    id_salt: impl Hash + std::fmt::Debug,
    card: LiveStepCard<'_>,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> LiveStepCardResponse<R> {
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let t = ui.tokens();
    let elev = elevation::card(dark);
    let settings = motion_settings(ui.ctx());
    let base_id = ui.id().with(("meridian_live_step_card", id_salt));
    let now = ui.ctx().input(|i| i.time);

    // Bounded settlement morph: 0.0 while not Done, animates to 1.0 over
    // DURATION_MORPH_S on Running -> Done, settles to zero idle repaints at t >= 1.0.
    let (settle_t, _) = animate_eased(
        ui.ctx(),
        base_id.with("settle"),
        if card.state == StepCardState::Done {
            1.0
        } else {
            0.0
        },
        DURATION_MORPH_S,
        settings.reduced_motion,
    );

    let (fold_t, _) = animate_eased(
        ui.ctx(),
        base_id.with("fold"),
        if card.open { 1.0 } else { 0.0 },
        DURATION_MORPH_S,
        settings.reduced_motion,
    );

    if card.state == StepCardState::Running && !settings.reduced_motion {
        ui.ctx().request_repaint();
    }

    let border_stroke = match card.state {
        StepCardState::Running => Stroke::new(HAIRLINE, to_color32(sem.borders.focus)),
        _ if card.selected => Stroke::new(HAIRLINE, to_color32(sem.borders.focus)),
        _ => Stroke::new(elevation::SURFACE_RING, to_color32(elev.ring)),
    };

    // Keep Frame::stroke constant (Stroke::NONE) across all states and paint
    // the ring inside the outer rect so toggling Running or selected never
    // changes the card's outer height or header top edge (0 px jump).
    let corners = CornerRadius::same(radius::PANEL.round() as u8);
    let frame = egui::Frame::new()
        .fill(to_color32(sem.surfaces.raised))
        .stroke(Stroke::NONE)
        .corner_radius(corners)
        .shadow(shadow_from_design(elev.drop))
        .inner_margin(Margin::ZERO);

    let mut header_rect = Rect::NOTHING;
    let mut header_response = None;
    let mut toggled = false;
    let mut retried = false;
    let mut inner = None;

    let card_width = ui.available_width();
    let frame_resp = frame.show(ui, |ui| {
        ui.set_width(card_width.max(0.0));
        ui.spacing_mut().item_spacing.y = 0.0;

        let sense = if card.collapsible {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), BAND_HEIGHT), sense);
        header_rect = rect;

        let meta_text = header_meta_text(&card);
        let a11y_label = format!("{}, {}", card.title, card.state.word());
        let widget_type = if card.collapsible {
            egui::WidgetType::Button
        } else {
            egui::WidgetType::Label
        };
        resp.widget_info(|| egui::WidgetInfo::labeled(widget_type, ui.is_enabled(), &a11y_label));
        ui.ctx().accesskit_node_builder(resp.id, |node| {
            if card.collapsible {
                node.set_expanded(card.open);
            }
            if let Some(desc) = &meta_text {
                node.set_description(desc.clone());
            }
        });
        if card.collapsible && resp.clicked() {
            toggled = true;
        }

        if ui.is_rect_visible(rect) {
            let elided = paint_header(
                ui,
                rect,
                &resp,
                base_id,
                &card,
                meta_text.as_deref(),
                dark,
                settle_t,
                fold_t,
                now,
                settings.reduced_motion,
            );
            if elided {
                let tip = match &meta_text {
                    Some(meta) => format!("{} · {meta}", card.title),
                    None => card.title.to_owned(),
                };
                resp = resp.on_hover_text(tip);
            }
        }

        if card.state == StepCardState::Failed && (card.error.is_some() || card.can_retry) {
            paint_divider(ui, sem);
            let danger_ink = to_color32(if dark { RED_DARK[10] } else { RED_LIGHT[10] });
            egui::Frame::new()
                .inner_margin(Margin::symmetric(t.space[4] as i8, t.space[3] as i8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let avail = ui.available_width();
                        let retry_btn = Button::new(card.retry_label).icon(&icons::REFRESH).dense();
                        let btn_reserve = if card.can_retry {
                            (button_size(ui, &retry_btn, false).x + t.control_gap)
                                .min((avail * 0.55).max(40.0))
                        } else {
                            0.0
                        };
                        let text_w = (avail - btn_reserve).max(40.0);
                        ui.vertical(|ui| {
                            ui.set_max_width(text_w);
                            if let Some(err) = card.error {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(err).size(UI_SIZE).color(danger_ink),
                                    )
                                    .wrap(),
                                );
                            }
                        });
                        if card.can_retry {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let b = button(ui, retry_btn);
                                    if b.clicked {
                                        retried = true;
                                    }
                                },
                            );
                        }
                    });
                });
        }

        if card.open {
            paint_divider(ui, sem);
            let shown = egui::Frame::new()
                .inner_margin(Margin::symmetric(t.space[4] as i8, t.space[3] as i8))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = t.space[2];
                    body(ui)
                });
            inner = Some(shown.inner);
        }

        header_response = Some(resp);
    });
    ui.painter().rect_stroke(
        frame_resp.response.rect,
        corners,
        border_stroke,
        egui::StrokeKind::Inside,
    );

    let open = if toggled { !card.open } else { card.open };
    LiveStepCardResponse {
        response: header_response.expect("header always allocated"),
        header_rect,
        open,
        toggled,
        retried,
        inner,
    }
}

fn paint_divider(ui: &mut egui::Ui, sem: &meridian_design::Semantic) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), HAIRLINE), Sense::hover());
    if ui.is_rect_visible(r) {
        ui.painter()
            .rect_filled(r, 0.0, to_color32(sem.borders.divider));
    }
}

fn header_meta_text(card: &LiveStepCard<'_>) -> Option<String> {
    match card.state {
        StepCardState::Running => Some(card.phrase.unwrap_or("Running…").to_owned()),
        StepCardState::Done => Some(match (card.summary, card.duration_ms) {
            (Some(s), Some(ms)) => format!("{s}  ·  {}", format_duration_ms(ms)),
            (Some(s), None) => s.to_owned(),
            (None, Some(ms)) => format_duration_ms(ms),
            (None, None) => "Done".to_owned(),
        }),
        StepCardState::Failed => Some(match card.duration_ms {
            Some(ms) => format!("Failed  ·  {}", format_duration_ms(ms)),
            None => "Failed".to_owned(),
        }),
        StepCardState::Skipped => Some("Skipped".to_owned()),
        StepCardState::Idle => Some(card.summary.unwrap_or("Not run").to_owned()),
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_header(
    ui: &egui::Ui,
    rect: Rect,
    resp: &egui::Response,
    base_id: egui::Id,
    card: &LiveStepCard<'_>,
    meta_text: Option<&str>,
    dark: bool,
    settle_t: f32,
    fold_t: f32,
    now: f64,
    reduced_motion: bool,
) -> bool {
    let t = ui.tokens();
    let sem = semantic(dark);
    let c = to_color32;
    let painter = ui.painter_at(rect);

    if card.collapsible {
        let hover_t = animate_eased(
            ui.ctx(),
            base_id.with("hover"),
            if resp.hovered() { 1.0 } else { 0.0 },
            DURATION_MICRO_S,
            reduced_motion,
        )
        .0;
        if hover_t > 0.001 {
            let corners = if card.open || card.state == StepCardState::Failed {
                CornerRadius {
                    nw: radius::PANEL.round() as u8,
                    ne: radius::PANEL.round() as u8,
                    sw: 0,
                    se: 0,
                }
            } else {
                CornerRadius::same(radius::PANEL.round() as u8)
            };
            painter.rect_filled(
                rect,
                corners,
                scale_alpha(c(sem.rows.hover_background), hover_t),
            );
        }
    }

    let cy = rect.center().y;
    let mut left = rect.left() + t.space[4];
    let mut right = rect.right() - t.space[4];

    // 1. State indicator in a fixed 16 px slot (single animated cue while Running).
    let mark_rect =
        Rect::from_center_size(Pos2::new(left + ICON_MD * 0.5, cy), Vec2::splat(ICON_MD));
    paint_state_mark(
        &painter,
        mark_rect,
        card.state,
        sem,
        settle_t,
        now,
        reduced_motion,
    );
    left = mark_rect.right() + t.space[3];

    // 2. Trailing chevron when collapsible.
    if card.collapsible {
        let chev_center = Pos2::new(right - ICON_SM * 0.5, cy);
        paint_rotating_chevron(&painter, chev_center, ICON_SM, fold_t, c(sem.text.muted));
        right -= ICON_SM + t.space[2];
    }

    // 3. Trailing metadata (steady full-contrast ink so Running has only one motion cue).
    let mut any_elided = false;
    if let Some(text) = meta_text {
        let (ink, family) = match card.state {
            StepCardState::Running => (c(sem.text.secondary), FontFamily::Proportional),
            StepCardState::Done => (c(sem.text.muted), FontFamily::Monospace),
            StepCardState::Failed => (
                c(if dark { RED_DARK[10] } else { RED_LIGHT[10] }),
                FontFamily::Monospace,
            ),
            StepCardState::Skipped | StepCardState::Idle => {
                (c(sem.text.muted), FontFamily::Proportional)
            }
        };
        let max_meta_w = ((right - left) * 0.55).max(0.0);
        let mut job = LayoutJob::single_section(
            text.to_owned(),
            TextFormat::simple(FontId::new(CHART_LABEL_SIZE, family), ink),
        );
        job.wrap.max_width = max_meta_w;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let galley = painter.layout_job(job);
        any_elided |= galley.elided;
        let gx = (right - galley.size().x).max(left);
        let gy = cap_centred_galley_top(&painter, &galley, cy);
        painter.galley(Pos2::new(gx, gy), galley, Color32::PLACEHOLDER);
        right = (gx - t.space[3]).max(left);
    }

    // 4. Step title.
    let title_ink = if card.state == StepCardState::Skipped {
        c(sem.text.muted)
    } else {
        c(sem.text.primary)
    };
    let title_room = (right - left).max(0.0);
    let mut title_job = LayoutJob::single_section(
        card.title.to_owned(),
        TextFormat::simple(FontId::new(UI_SIZE, medium_family(ui)), title_ink),
    );
    title_job.wrap.max_width = title_room;
    title_job.wrap.max_rows = 1;
    title_job.wrap.break_anywhere = true;
    let title_galley = painter.layout_job(title_job);
    any_elided |= title_galley.elided;
    let ty = cap_centred_galley_top(&painter, &title_galley, cy);
    let title_w = title_galley.size().x.min(title_room);
    painter.galley(Pos2::new(left, ty), title_galley, Color32::PLACEHOLDER);

    if card.state == StepCardState::Skipped && title_w > 0.0 {
        painter.hline(
            left..=(left + title_w),
            cy,
            Stroke::new(HAIRLINE, title_ink),
        );
    }

    if resp.has_focus() {
        focus_ring(ui, rect, radius::PANEL);
    }

    any_elided
}

fn paint_state_mark(
    painter: &egui::Painter,
    rect: Rect,
    state: StepCardState,
    sem: &meridian_design::Semantic,
    settle_t: f32,
    now: f64,
    reduced_motion: bool,
) {
    let c = to_color32;
    let center = rect.center();
    let r = 6.0_f32;
    match state {
        StepCardState::Idle => {
            painter.circle_stroke(center, r, Stroke::new(1.5, c(sem.marks.not_run)));
        }
        StepCardState::Running => {
            let accent = c(sem.role(Role::Accent).background.base);
            painter.circle_stroke(center, r, Stroke::new(1.5, scale_alpha(accent, 0.28)));
            let start = if reduced_motion {
                -std::f32::consts::FRAC_PI_2
            } else {
                ((now * 4.5) % std::f64::consts::TAU) as f32
            };
            let sweep = if reduced_motion {
                std::f32::consts::PI
            } else {
                std::f32::consts::FRAC_PI_2 * 1.4
            };
            let steps = 12;
            let pts: Vec<Pos2> = (0..=steps)
                .map(|i| {
                    let a = start + sweep * (i as f32 / steps as f32);
                    Pos2::new(center.x + r * a.cos(), center.y + r * a.sin())
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(1.75, accent)));
        }
        StepCardState::Done => {
            let ok_bg = c(sem.marks.ok);
            let check_ink = c(sem.text.on_solid);
            let scale = 0.88 + 0.12 * settle_t.clamp(0.0, 1.0);
            painter.circle_filled(center, (r + 0.5) * scale, ok_bg);
            let p1 = Pos2::new(center.x - 2.6 * scale, center.y + 0.2 * scale);
            let p2 = Pos2::new(center.x - 0.6 * scale, center.y + 2.2 * scale);
            let p3 = Pos2::new(center.x + 3.0 * scale, center.y - 2.0 * scale);
            painter.add(Shape::line(vec![p1, p2, p3], Stroke::new(1.5, check_ink)));
        }
        StepCardState::Failed => {
            let icon_rect = Rect::from_center_size(center, Vec2::splat(ICON_SM));
            icons::CIRCLE_X.paint(painter, icon_rect, c(sem.marks.failed));
        }
        StepCardState::Skipped => {
            painter.circle_stroke(center, r, Stroke::new(1.5, c(sem.marks.not_run)));
        }
    }
}
