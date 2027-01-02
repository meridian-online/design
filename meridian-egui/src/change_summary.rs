//! The change summary: a compact diff strip and Before-vs-Now field diff for
//! post-run feedback and step inspection.
//!
//! Renders numeric deltas (`+142`, `-18`) and field transitions
//! (`Text -> Date`) in monospaced tabular figures with semantic tone inks
//! guaranteed to clear WCAG AA `4.5:1` in both Light and Dark modes.

use egui::{CornerRadius, FontFamily, FontId, Margin, RichText, Stroke};
use meridian_design::control::{HAIRLINE, ICON_SM};
use meridian_design::scales::{
    AMBER_DARK, AMBER_LIGHT, COBALT_DARK, COBALT_LIGHT, GREEN_DARK, GREEN_LIGHT, RED_DARK,
    RED_LIGHT,
};
use meridian_design::typography::{CHART_LABEL_SIZE, UI_SIZE};
use meridian_design::{radius, semantic};

use crate::icons;
use crate::theme::to_color32;
use crate::widgets::medium_family;
use crate::MeridianUi;

/// Semantic tone of one item inside a [`ChangeSummary`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChangeTone {
    /// Neutral count or unchanged fact.
    #[default]
    Neutral,
    /// Added rows, columns, or matches.
    Added,
    /// Removed rows or dropped values.
    Removed,
    /// Refined column type, updated value, or changed setting.
    Modified,
    /// Unmatched join rows or caution worth checking.
    Warning,
}

/// One change entry inside a [`ChangeSummary`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ChangeItem<'a> {
    label: &'a str,
    delta: Option<&'a str>,
    before: Option<&'a str>,
    after: Option<&'a str>,
    tone: ChangeTone,
}

impl<'a> ChangeItem<'a> {
    /// A change entry describing `label`.
    pub const fn new(label: &'a str) -> Self {
        Self {
            label,
            delta: None,
            before: None,
            after: None,
            tone: ChangeTone::Neutral,
        }
    }

    /// Compact signed or counted delta (for example `"+142"` or `"3 rows"`).
    pub const fn delta(mut self, delta: &'a str) -> Self {
        self.delta = Some(delta);
        self
    }

    /// Prior value for a Before-vs-Now diff (paired with [`Self::after`]).
    pub const fn before(mut self, before: &'a str) -> Self {
        self.before = Some(before);
        self
    }

    /// New value for a Before-vs-Now diff (paired with [`Self::before`]).
    pub const fn after(mut self, after: &'a str) -> Self {
        self.after = Some(after);
        self
    }

    /// Set the semantic tone of this change item.
    pub const fn tone(mut self, tone: ChangeTone) -> Self {
        self.tone = tone;
        self
    }
}

/// Configuration for [`change_summary`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ChangeSummary<'a> {
    heading: &'a str,
    items: &'a [ChangeItem<'a>],
    compact: bool,
}

impl<'a> ChangeSummary<'a> {
    /// A change summary headed by `heading` listing `items`.
    pub const fn new(heading: &'a str, items: &'a [ChangeItem<'a>]) -> Self {
        Self {
            heading,
            items,
            compact: false,
        }
    }

    /// Draw items inline as a single wrapped strip instead of stacked rows.
    pub const fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

/// What [`change_summary`] hands back.
#[derive(Clone, Debug)]
pub struct ChangeSummaryResponse {
    /// Outer container response.
    pub response: egui::Response,
}

/// Draw a compact change summary card or strip.
pub fn change_summary(ui: &mut egui::Ui, summary: ChangeSummary<'_>) -> ChangeSummaryResponse {
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let t = ui.tokens();
    let c = to_color32;

    let pad_x = t.space[4];
    let pad_y = t.space[3];
    let width = ui.available_width();

    let frame = egui::Frame::new()
        .fill(c(sem.surfaces.sunken))
        .stroke(Stroke::new(HAIRLINE, c(sem.borders.subtle)))
        .corner_radius(CornerRadius::same(radius::PANEL.round() as u8))
        .shadow(egui::epaint::Shadow::NONE)
        .inner_margin(Margin::symmetric(pad_x as i8, pad_y as i8));

    let shown = frame.show(ui, |ui| {
        ui.set_width((width - 2.0 * pad_x - 2.0 * HAIRLINE).max(0.0));
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(egui::accesskit::Role::Status);
        });

        if summary.compact {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(t.space[3], t.space[2]);
                ui.label(
                    RichText::new(summary.heading)
                        .family(medium_family(ui))
                        .size(CHART_LABEL_SIZE)
                        .color(c(sem.text.secondary)),
                );
                for (i, item) in summary.items.iter().enumerate() {
                    if i > 0 {
                        ui.label(
                            RichText::new("·")
                                .size(CHART_LABEL_SIZE)
                                .color(c(sem.text.muted)),
                        );
                    }
                    paint_item(ui, item, dark, sem);
                }
            });
        } else {
            ui.spacing_mut().item_spacing.y = t.space[2];
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.space[2];
                icons::LIST_DETAILS.show(ui, ICON_SM, c(sem.text.muted));
                ui.label(
                    RichText::new(summary.heading)
                        .family(medium_family(ui))
                        .size(UI_SIZE)
                        .color(c(sem.text.primary)),
                );
            });
            for item in summary.items {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(t.space[2], t.space[1]);
                    paint_item(ui, item, dark, sem);
                });
            }
        }
    });

    ChangeSummaryResponse {
        response: shown.response,
    }
}

fn tone_colours(
    tone: ChangeTone,
    dark: bool,
    sem: &meridian_design::Semantic,
) -> (egui::Color32, egui::Color32) {
    let c = to_color32;
    match tone {
        ChangeTone::Neutral => (c(sem.surfaces.raised), c(sem.text.primary)),
        ChangeTone::Added => (
            c(if dark { GREEN_DARK[1] } else { GREEN_LIGHT[1] }),
            c(if dark {
                GREEN_DARK[10]
            } else {
                GREEN_LIGHT[10]
            }),
        ),
        ChangeTone::Removed => (
            c(if dark { RED_DARK[1] } else { RED_LIGHT[1] }),
            c(if dark { RED_DARK[10] } else { RED_LIGHT[10] }),
        ),
        ChangeTone::Modified => (
            c(if dark {
                COBALT_DARK[1]
            } else {
                COBALT_LIGHT[1]
            }),
            c(if dark {
                COBALT_DARK[10]
            } else {
                COBALT_LIGHT[10]
            }),
        ),
        ChangeTone::Warning => (
            c(if dark { AMBER_DARK[1] } else { AMBER_LIGHT[1] }),
            c(if dark {
                AMBER_DARK[10]
            } else {
                AMBER_LIGHT[11]
            }),
        ),
    }
}

fn paint_item(
    ui: &mut egui::Ui,
    item: &ChangeItem<'_>,
    dark: bool,
    sem: &meridian_design::Semantic,
) {
    let t = ui.tokens();
    let c = to_color32;
    let (chip_bg, chip_ink) = tone_colours(item.tone, dark, sem);

    if let Some(delta) = item.delta {
        egui::Frame::new()
            .fill(chip_bg)
            .stroke(Stroke::new(t.surface_ring, c(sem.borders.subtle)))
            .corner_radius(CornerRadius::same(radius::CHIP.round() as u8))
            .inner_margin(Margin::symmetric(t.space[2] as i8, 1))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(delta)
                        .font(FontId::new(CHART_LABEL_SIZE, FontFamily::Monospace))
                        .color(chip_ink),
                );
            });
        ui.label(
            RichText::new(item.label)
                .size(UI_SIZE)
                .color(c(sem.text.secondary)),
        );
    } else if item.before.is_some() || item.after.is_some() {
        ui.label(
            RichText::new(item.label)
                .size(UI_SIZE)
                .color(c(sem.text.secondary)),
        );
        if let Some(before) = item.before {
            ui.label(
                RichText::new(before)
                    .font(FontId::new(CHART_LABEL_SIZE, FontFamily::Monospace))
                    .color(c(sem.text.muted)),
            );
        }
        if item.before.is_some() && item.after.is_some() {
            ui.label(
                RichText::new("→")
                    .size(CHART_LABEL_SIZE)
                    .color(c(sem.text.muted)),
            );
        }
        if let Some(after) = item.after {
            egui::Frame::new()
                .fill(chip_bg)
                .stroke(Stroke::new(t.surface_ring, c(sem.borders.subtle)))
                .corner_radius(CornerRadius::same(radius::CHIP.round() as u8))
                .inner_margin(Margin::symmetric(t.space[2] as i8, 1))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(after)
                            .font(FontId::new(CHART_LABEL_SIZE, FontFamily::Monospace))
                            .color(chip_ink),
                    );
                });
        }
    } else {
        ui.label(
            RichText::new(item.label)
                .size(UI_SIZE)
                .color(c(sem.text.secondary)),
        );
    }
}
