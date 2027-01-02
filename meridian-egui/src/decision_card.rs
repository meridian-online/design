//! The decision card: an inline human-in-the-loop choice card that settles in
//! place into a compact status pill with `Undo` instead of opening a blocking
//! modal.
//!
//! Used for non-destructive exploration choices such as suggested join rules or
//! column-type overrides. Destructive, security, trust, and write-step
//! approvals remain on [`crate::ModalLayer`].

use egui::{CornerRadius, Margin, Rect, RichText, Stroke, Vec2};
use meridian_design::control::{HAIRLINE, ICON_SM};
use meridian_design::scales::{GREEN_DARK, GREEN_LIGHT};
use meridian_design::typography::UI_SIZE;
use meridian_design::{elevation, radius, semantic, Role};

use crate::button::{button, button_size, Button, Weight};
use crate::icons::{self, Icon};
use crate::theme::{shadow_from_design, to_color32};
use crate::widgets::medium_family;
use crate::MeridianUi;

/// Current settlement state of a [`DecisionCard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DecisionOutcome {
    /// Awaiting the user's choice between accept and dismiss.
    #[default]
    Pending,
    /// Accepted; shown as a settled status strip with optional Undo.
    Accepted,
    /// Dismissed; shown as a quiet settled strip with optional Undo.
    Dismissed,
}

/// Configuration for [`decision_card`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct DecisionCard<'a> {
    title: &'a str,
    outcome: DecisionOutcome,
    body: Option<&'a str>,
    icon: Option<&'a Icon>,
    accept_label: &'a str,
    dismiss_label: &'a str,
    accepted_summary: Option<&'a str>,
    dismissed_summary: Option<&'a str>,
    undo_label: &'a str,
    allow_undo: bool,
}

impl<'a> DecisionCard<'a> {
    /// A decision card asking `title` in `outcome`.
    pub const fn new(title: &'a str, outcome: DecisionOutcome) -> Self {
        Self {
            title,
            outcome,
            body: None,
            icon: None,
            accept_label: "Apply",
            dismiss_label: "Keep as is",
            accepted_summary: None,
            dismissed_summary: None,
            undo_label: "Undo",
            allow_undo: true,
        }
    }

    /// Supporting explanation shown below the title while pending.
    pub const fn body(mut self, body: &'a str) -> Self {
        self.body = Some(body);
        self
    }

    /// Optional leading icon shown while pending (defaults to `git-branch`).
    pub const fn icon(mut self, icon: &'a Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Label for the primary accept button (`"Apply"` by default).
    pub const fn accept_label(mut self, label: &'a str) -> Self {
        self.accept_label = label;
        self
    }

    /// Label for the secondary dismiss button (`"Keep as is"` by default).
    pub const fn dismiss_label(mut self, label: &'a str) -> Self {
        self.dismiss_label = label;
        self
    }

    /// Summary text shown once settled in [`DecisionOutcome::Accepted`].
    pub const fn accepted_summary(mut self, summary: &'a str) -> Self {
        self.accepted_summary = Some(summary);
        self
    }

    /// Summary text shown once settled in [`DecisionOutcome::Dismissed`].
    pub const fn dismissed_summary(mut self, summary: &'a str) -> Self {
        self.dismissed_summary = Some(summary);
        self
    }

    /// Label for the inline undo control (`"Undo"` by default).
    pub const fn undo_label(mut self, label: &'a str) -> Self {
        self.undo_label = label;
        self
    }

    /// Control whether settled cards offer an inline Undo button (`true` by default).
    pub const fn allow_undo(mut self, allow: bool) -> Self {
        self.allow_undo = allow;
        self
    }
}

/// What [`decision_card`] hands back.
#[derive(Clone, Debug)]
pub struct DecisionCardResponse {
    /// Outer card response.
    pub response: egui::Response,
    /// Resulting outcome after any button click this frame.
    pub outcome: DecisionOutcome,
    /// `true` when `outcome` changed this frame.
    pub changed: bool,
    /// `true` when the primary accept button was clicked this frame.
    pub accepted: bool,
    /// `true` when the secondary dismiss button was clicked this frame.
    pub dismissed: bool,
    /// `true` when Undo returned a settled card to [`DecisionOutcome::Pending`].
    pub undone: bool,
}

/// Draw an inline human-in-the-loop choice card that settles in place.
pub fn decision_card(ui: &mut egui::Ui, card: DecisionCard<'_>) -> DecisionCardResponse {
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let t = ui.tokens();
    let elev = elevation::card(dark);
    let c = to_color32;

    let mut outcome = card.outcome;
    let mut accepted = false;
    let mut dismissed = false;
    let mut undone = false;

    let width = ui.available_width();
    let shown = match card.outcome {
        DecisionOutcome::Pending => {
            let pad_x = t.space[4];
            let pad_y = t.space[4];
            let frame = egui::Frame::new()
                .fill(c(sem.surfaces.raised))
                .stroke(Stroke::new(elevation::SURFACE_RING, c(elev.ring)))
                .corner_radius(CornerRadius::same(radius::PANEL.round() as u8))
                .shadow(shadow_from_design(elev.drop))
                .inner_margin(Margin::symmetric(pad_x as i8, pad_y as i8));
            let resp = frame.show(ui, |ui| {
                ui.set_width((width - 2.0 * pad_x - 2.0 * elevation::SURFACE_RING).max(0.0));
                ui.spacing_mut().item_spacing.y = t.space[2];

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = t.space[2];
                    let icon = card.icon.unwrap_or(&icons::GIT_BRANCH);
                    icon.show(ui, ICON_SM, c(sem.role(Role::Accent).background.base));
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
                    if button(
                        ui,
                        Button::new(card.accept_label)
                            .weight(Weight::Primary)
                            .dense(),
                    )
                    .clicked
                    {
                        accepted = true;
                        outcome = DecisionOutcome::Accepted;
                    }
                    if button(ui, Button::new(card.dismiss_label).dense()).clicked {
                        dismissed = true;
                        outcome = DecisionOutcome::Dismissed;
                    }
                });
            });
            // Subtle leading accent stripe inside the card edge.
            let r = resp.response.rect;
            let bar = Rect::from_min_size(
                egui::pos2(r.left() + 1.0, r.top() + 8.0),
                Vec2::new(2.5, (r.height() - 16.0).max(8.0)),
            );
            ui.painter()
                .rect_filled(bar, 1.25, c(sem.role(Role::Accent).background.base));
            resp.response
        }
        DecisionOutcome::Accepted | DecisionOutcome::Dismissed => {
            let pad_x = t.space[4];
            let pad_y = t.space[2];
            let frame = egui::Frame::new()
                .fill(c(sem.surfaces.sunken))
                .stroke(Stroke::new(HAIRLINE, c(sem.borders.subtle)))
                .corner_radius(CornerRadius::same(radius::PANEL.round() as u8))
                .shadow(egui::epaint::Shadow::NONE)
                .inner_margin(Margin::symmetric(pad_x as i8, pad_y as i8));
            let resp = frame.show(ui, |ui| {
                let inner_w = (width - 2.0 * pad_x - 2.0 * HAIRLINE).max(0.0);
                ui.set_width(inner_w);
                ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                    node.set_role(egui::accesskit::Role::Status);
                });
                let undo_btn = Button::new(card.undo_label)
                    .icon(&icons::ARROW_BACK_UP)
                    .weight(Weight::Quiet)
                    .dense();
                let undo_reserve = if card.allow_undo {
                    button_size(ui, &undo_btn, false).x + t.space[2]
                } else {
                    0.0
                };
                let text_w = (inner_w - ICON_SM - t.space[2] - undo_reserve).max(40.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = t.space[2];
                    let (icon, ink, summary_text) = match card.outcome {
                        DecisionOutcome::Accepted => (
                            &icons::CIRCLE_CHECK,
                            c(if dark {
                                GREEN_DARK[10]
                            } else {
                                GREEN_LIGHT[10]
                            }),
                            card.accepted_summary.unwrap_or(card.title),
                        ),
                        DecisionOutcome::Dismissed | DecisionOutcome::Pending => (
                            &icons::INFO_CIRCLE,
                            c(sem.text.muted),
                            card.dismissed_summary.unwrap_or(card.title),
                        ),
                    };
                    icon.show(ui, ICON_SM, ink);
                    let text_color = if card.outcome == DecisionOutcome::Accepted {
                        c(sem.text.primary)
                    } else {
                        c(sem.text.secondary)
                    };
                    ui.vertical(|ui| {
                        ui.set_max_width(text_w);
                        ui.add(
                            egui::Label::new(
                                RichText::new(summary_text)
                                    .family(medium_family(ui))
                                    .size(UI_SIZE)
                                    .color(text_color),
                            )
                            .wrap(),
                        );
                    });
                    if card.allow_undo {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if button(ui, undo_btn).clicked {
                                undone = true;
                                outcome = DecisionOutcome::Pending;
                            }
                        });
                    }
                });
            });
            resp.response
        }
    };

    DecisionCardResponse {
        response: shown,
        outcome,
        changed: outcome != card.outcome,
        accepted,
        dismissed,
        undone,
    }
}
