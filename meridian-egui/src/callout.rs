//! The callout: a boxed message with an icon, a title and an optional body.
//!
//! Drawn inline across the full width its [`egui::Ui`] offers, with no shadow:
//! a step-2 tone wash inside a 1px rule in the tone's border ink at the panel
//! corner (`radius::PANEL`), a 14px Tabler icon (`info-circle` or
//! `alert-triangle`) in step-11 ink so it clears 4.5:1 on every ground in both
//! modes, a medium-weight title in primary ink and an optional wrapped body in
//! secondary ink.
//!
//! Ruled on section 13 of `components/sheet.html` (Candidate A: step-2 tone
//! wash inside the 1px tone rule).

use egui::RichText;
use meridian_design::control::{HAIRLINE, ICON_SM};
use meridian_design::scales::{AMBER_DARK, AMBER_LIGHT, BLUE_DARK, BLUE_LIGHT};
use meridian_design::semantic::{semantic, Role};
use meridian_design::typography::UI_SIZE;

use crate::icons::{self, Icon};
use crate::theme::to_color32;
use crate::widgets::medium_family;
use crate::MeridianUi;

/// Which meaning a [`Callout`] carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalloutTone {
    /// Neutral notice or explanation.
    Info,
    /// Caution or refusal that needs attention.
    Warning,
}

/// One callout's configuration. Built with [`Callout::new`] and optionally
/// [`Callout::body`], then drawn by [`Callout::show`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Callout<'a> {
    tone: CalloutTone,
    title: &'a str,
    body: Option<&'a str>,
}

impl<'a> Callout<'a> {
    /// A callout in `tone` headed by `title`.
    pub fn new(tone: CalloutTone, title: &'a str) -> Self {
        Self {
            tone,
            title,
            body: None,
        }
    }

    /// Supporting text wrapped beneath the title.
    pub fn body(mut self, text: &'a str) -> Self {
        self.body = Some(text);
        self
    }

    /// Draw the callout across the full width `ui` has available.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let dark = ui.visuals().dark_mode;
        let sem = semantic(dark);
        let t = ui.tokens();
        let width = ui.available_width();
        let pad_x = t.space[5];
        let pad_y = t.space[4];
        let inner_width = (width - 2.0 * pad_x - 2.0 * HAIRLINE).max(0.0);
        let text_width = (inner_width - ICON_SM - t.control_gap).max(0.0);

        let (fill, border, icon, icon_ink): (_, _, &Icon, _) = match self.tone {
            CalloutTone::Info => (
                if dark { BLUE_DARK[1] } else { BLUE_LIGHT[1] },
                sem.role(Role::Info).border.base,
                &icons::INFO_CIRCLE,
                if dark { BLUE_DARK[10] } else { BLUE_LIGHT[10] },
            ),
            CalloutTone::Warning => (
                if dark { AMBER_DARK[1] } else { AMBER_LIGHT[1] },
                sem.role(Role::Warning).border.base,
                &icons::ALERT_TRIANGLE,
                if dark {
                    AMBER_DARK[10]
                } else {
                    AMBER_LIGHT[10]
                },
            ),
        };

        let frame = egui::Frame::new()
            .fill(to_color32(fill))
            .stroke(egui::Stroke::new(HAIRLINE, to_color32(border)))
            .corner_radius(t.radius_panel)
            .shadow(egui::epaint::Shadow::NONE)
            .inner_margin(egui::Margin::symmetric(
                pad_x.round() as i8,
                pad_y.round() as i8,
            ));

        let title_family = medium_family(ui);
        let line_h = ui.text_style_height(&egui::TextStyle::Body);
        let icon_top = ((line_h - ICON_SM) / 2.0).max(0.0);

        frame
            .show(ui, |ui| {
                ui.set_width(inner_width);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.add_space(icon_top);
                        icon.show(ui, ICON_SM, to_color32(icon_ink));
                    });
                    ui.add_space(t.control_gap);
                    ui.vertical(|ui| {
                        ui.set_width(text_width);
                        ui.spacing_mut().item_spacing.y = t.space[1];
                        ui.add(
                            egui::Label::new(
                                RichText::new(self.title)
                                    .family(title_family)
                                    .size(UI_SIZE)
                                    .color(to_color32(sem.text.primary)),
                            )
                            .wrap(),
                        );
                        if let Some(body) = self.body {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(body)
                                        .size(UI_SIZE)
                                        .color(to_color32(sem.text.secondary)),
                                )
                                .wrap(),
                            );
                        }
                    });
                });
            })
            .response
    }
}

#[cfg(test)]
mod tests {
    use egui::Rect;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    use super::{Callout, CalloutTone};
    use crate::{theme, Mode};

    #[test]
    fn a_callout_is_as_wide_as_its_ui_and_holds_its_title_and_body() {
        let title = "ledger.parquet can't travel";
        let body = "This file is 42 MB and only lives on this Mac.";
        let mut harness = Harness::builder()
            .with_size(egui::vec2(360.0, 200.0))
            .build_ui_state(
                move |ui, rect: &mut Rect| {
                    theme::apply(ui.ctx(), Mode::Light);
                    ui.allocate_ui(egui::vec2(320.0, 160.0), |ui| {
                        *rect = Callout::new(CalloutTone::Warning, title)
                            .body(body)
                            .show(ui)
                            .rect;
                    });
                },
                Rect::NOTHING,
            );
        harness.run();
        assert!(
            (harness.state().width() - 320.0).abs() < 0.01,
            "expected width 320, got {}",
            harness.state().width()
        );
        harness.get_by_label(title);
        harness.get_by_label(body);
    }
}
