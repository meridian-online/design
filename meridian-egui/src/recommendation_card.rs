//! The recommendation card: a calm Cobalt-soft suggestion card for auto-joins,
//! auto-charts, and data-cleaning next moves with a one-click action.
//!
//! Styled with a step-2 Cobalt wash (`COBALT_LIGHT[1]` / `COBALT_DARK[1]`)
//! inside a `1 px` soft Cobalt border (`COBALT_LIGHT[5]` / `COBALT_DARK[5]`) at
//! `radius::PANEL` (`10 px`) with no heavy shadow so suggestions invite action
//! without competing against the data canvas.

use egui::{CornerRadius, Margin, RichText, Stroke};
use meridian_design::control::{HAIRLINE, ICON_SM};
use meridian_design::scales::{COBALT_DARK, COBALT_LIGHT};
use meridian_design::typography::{CHART_LABEL_SIZE, UI_SIZE};
use meridian_design::{radius, semantic};

use crate::button::{button, Button, Weight};
use crate::icons::{self, Icon};
use crate::theme::to_color32;
use crate::widgets::medium_family;
use crate::MeridianUi;

/// Configuration for [`recommendation_card`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct RecommendationCard<'a> {
    title: &'a str,
    action_label: &'a str,
    eyebrow: Option<&'a str>,
    body: Option<&'a str>,
    icon: Option<&'a Icon>,
    dismiss_label: &'a str,
    dismissible: bool,
    primary_action: bool,
}

impl<'a> RecommendationCard<'a> {
    /// A suggestion card headed by `title` with a one-click `action_label`
    /// button (for example `"Try"` or `"Preview"`).
    pub const fn new(title: &'a str, action_label: &'a str) -> Self {
        Self {
            title,
            action_label,
            eyebrow: None,
            body: None,
            icon: None,
            dismiss_label: "Dismiss",
            dismissible: false,
            primary_action: false,
        }
    }

    /// Optional short eyebrow label above the title (for example `"Suggested join"`).
    pub const fn eyebrow(mut self, eyebrow: &'a str) -> Self {
        self.eyebrow = Some(eyebrow);
        self
    }

    /// Optional supporting explanation sentence.
    pub const fn body(mut self, body: &'a str) -> Self {
        self.body = Some(body);
        self
    }

    /// Optional leading icon (defaults to `schema`).
    pub const fn icon(mut self, icon: &'a Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Show a quiet dismiss control beside the action button.
    pub const fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Override the dismiss button label (`"Dismiss"` by default).
    pub const fn dismiss_label(mut self, label: &'a str) -> Self {
        self.dismiss_label = label;
        self
    }

    /// Promote the action button to [`Weight::Primary`] (`Weight::Default` by default).
    pub const fn primary_action(mut self, primary: bool) -> Self {
        self.primary_action = primary;
        self
    }
}

/// What [`recommendation_card`] hands back.
#[derive(Clone, Debug)]
pub struct RecommendationCardResponse {
    /// Outer card response.
    pub response: egui::Response,
    /// `true` when the primary suggestion action was clicked this frame.
    pub activated: bool,
    /// `true` when the optional dismiss button was clicked this frame.
    pub dismissed: bool,
}

/// Draw a calm Cobalt-soft suggestion card with an inline action button.
pub fn recommendation_card(
    ui: &mut egui::Ui,
    card: RecommendationCard<'_>,
) -> RecommendationCardResponse {
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let t = ui.tokens();
    let c = to_color32;

    let fill = c(if dark {
        COBALT_DARK[1]
    } else {
        COBALT_LIGHT[1]
    });
    let border = c(if dark {
        COBALT_DARK[5]
    } else {
        COBALT_LIGHT[5]
    });
    let accent_ink = c(if dark {
        COBALT_DARK[10]
    } else {
        COBALT_LIGHT[10]
    });

    let pad_x = t.space[4];
    let pad_y = t.space[4];
    let width = ui.available_width();

    let mut activated = false;
    let mut dismissed = false;

    let frame = egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(HAIRLINE, border))
        .corner_radius(CornerRadius::same(radius::PANEL.round() as u8))
        .shadow(egui::epaint::Shadow::NONE)
        .inner_margin(Margin::symmetric(pad_x as i8, pad_y as i8));

    let shown = frame.show(ui, |ui| {
        ui.set_width((width - 2.0 * pad_x - 2.0 * HAIRLINE).max(0.0));
        ui.spacing_mut().item_spacing.y = t.space[2];

        if let Some(eyebrow) = card.eyebrow {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.space[2];
                let icon = card.icon.unwrap_or(&icons::SCHEMA);
                icon.show(ui, ICON_SM, accent_ink);
                ui.label(
                    RichText::new(eyebrow)
                        .family(medium_family(ui))
                        .size(CHART_LABEL_SIZE)
                        .color(accent_ink),
                );
            });
            ui.add(
                egui::Label::new(
                    RichText::new(card.title)
                        .family(medium_family(ui))
                        .size(UI_SIZE)
                        .color(c(sem.text.primary)),
                )
                .wrap(),
            );
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.space[2];
                let icon = card.icon.unwrap_or(&icons::SCHEMA);
                icon.show(ui, ICON_SM, accent_ink);
                ui.add(
                    egui::Label::new(
                        RichText::new(card.title)
                            .family(medium_family(ui))
                            .size(UI_SIZE)
                            .color(c(sem.text.primary)),
                    )
                    .wrap(),
                );
            });
        }

        if let Some(body) = card.body {
            ui.add(
                egui::Label::new(
                    RichText::new(body)
                        .size(UI_SIZE)
                        .color(c(sem.text.secondary)),
                )
                .wrap(),
            );
        }

        ui.add_space(t.space[1]);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = t.control_gap;
            let weight = if card.primary_action {
                Weight::Primary
            } else {
                Weight::Default
            };
            if button(ui, Button::new(card.action_label).weight(weight).dense()).clicked {
                activated = true;
            }
            if card.dismissible
                && button(
                    ui,
                    Button::new(card.dismiss_label)
                        .weight(Weight::Quiet)
                        .dense(),
                )
                .clicked
            {
                dismissed = true;
            }
        });
    });

    RecommendationCardResponse {
        response: shown.response,
        activated,
        dismissed,
    }
}
