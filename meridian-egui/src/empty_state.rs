//! The empty state: a centred next move for an empty canvas or pane.
//!
//! Ensures no surface ever renders a bare blank rectangle
//! (`guidelines/attention.md`): pairs a quiet framed icon, a plain title, a
//! one-sentence next step, and an optional primary (and secondary) action
//! button.

use egui::{Align, CornerRadius, Layout, Margin, RichText, Sense, Stroke, Vec2};
use meridian_design::control::ICON_XL;
use meridian_design::typography::UI_SIZE;
use meridian_design::{radius, semantic};

use crate::button::{button, button_size, Button, Weight};
use crate::icons::Icon;
use crate::theme::to_color32;
use crate::widgets::medium_family;
use crate::MeridianUi;

/// Readable maximum width for centred empty-state copy so a sentence never
/// stretches edge-to-edge on a wide canvas.
const PROSE_MAX_WIDTH: f32 = 320.0;
const ICON_BADGE_SIDE: f32 = 40.0;

/// Configuration for [`empty_state`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct EmptyState<'a> {
    title: &'a str,
    description: &'a str,
    icon: Option<&'a Icon>,
    primary_action: Option<&'a str>,
    primary_icon: Option<&'a Icon>,
    primary_keystroke: Option<&'a str>,
    secondary_action: Option<&'a str>,
}

impl<'a> EmptyState<'a> {
    /// An empty state with a plain `title` and a one-sentence `description`
    /// naming the next move.
    pub const fn new(title: &'a str, description: &'a str) -> Self {
        Self {
            title,
            description,
            icon: None,
            primary_action: None,
            primary_icon: None,
            primary_keystroke: None,
            secondary_action: None,
        }
    }

    /// Quiet icon drawn inside a recessed badge above the title.
    pub const fn icon(mut self, icon: &'a Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Primary next-move button label.
    pub const fn primary_action(mut self, label: &'a str) -> Self {
        self.primary_action = Some(label);
        self
    }

    /// Optional leading icon for the primary action button.
    pub const fn primary_icon(mut self, icon: &'a Icon) -> Self {
        self.primary_icon = Some(icon);
        self
    }

    /// Optional keycap hint for the primary action button.
    pub const fn primary_keystroke(mut self, key: &'a str) -> Self {
        self.primary_keystroke = Some(key);
        self
    }

    /// Optional secondary button label drawn beside the primary action.
    pub const fn secondary_action(mut self, label: &'a str) -> Self {
        self.secondary_action = Some(label);
        self
    }
}

/// What [`empty_state`] hands back.
#[derive(Clone, Debug)]
pub struct EmptyStateResponse {
    /// Outer container response.
    pub response: egui::Response,
    /// `true` when the primary action button was clicked this frame.
    pub primary_clicked: bool,
    /// `true` when the secondary action button was clicked this frame.
    pub secondary_clicked: bool,
}

/// Draw a centred empty-state next move across the offered width.
pub fn empty_state(ui: &mut egui::Ui, state: EmptyState<'_>) -> EmptyStateResponse {
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let t = ui.tokens();
    let c = to_color32;

    let mut primary_clicked = false;
    let mut secondary_clicked = false;

    let width = ui.available_width();
    let shown = egui::Frame::new()
        .inner_margin(Margin::symmetric(t.space[5] as i8, t.space[7] as i8))
        .show(ui, |ui| {
            ui.set_width((width - 2.0 * t.space[5]).max(0.0));
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.y = t.space[2];

                if let Some(icon) = state.icon {
                    let (badge, _) =
                        ui.allocate_exact_size(Vec2::splat(ICON_BADGE_SIDE), Sense::hover());
                    if ui.is_rect_visible(badge) {
                        ui.painter().rect(
                            badge,
                            CornerRadius::same(radius::PANEL.round() as u8),
                            c(sem.surfaces.sunken),
                            Stroke::new(t.surface_ring, c(sem.borders.subtle)),
                            egui::StrokeKind::Inside,
                        );
                        let icon_rect =
                            egui::Rect::from_center_size(badge.center(), Vec2::splat(ICON_XL));
                        icon.paint(ui.painter(), icon_rect, c(sem.text.muted));
                    }
                    ui.add_space(t.space[2]);
                }

                let prose_w = ui.available_width().min(PROSE_MAX_WIDTH);
                ui.allocate_ui_with_layout(
                    Vec2::new(prose_w, 0.0),
                    Layout::top_down(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = t.space[1];
                        ui.add(
                            egui::Label::new(
                                RichText::new(state.title)
                                    .family(medium_family(ui))
                                    .size(UI_SIZE)
                                    .color(c(sem.text.primary)),
                            )
                            .wrap(),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(state.description)
                                    .size(UI_SIZE)
                                    .color(c(sem.text.secondary)),
                            )
                            .wrap(),
                        );
                    },
                );

                if state.primary_action.is_some() || state.secondary_action.is_some() {
                    ui.add_space(t.space[3]);
                    let primary_btn = state.primary_action.map(|label| {
                        let mut btn = Button::new(label).weight(Weight::Primary);
                        if let Some(ic) = state.primary_icon {
                            btn = btn.icon(ic);
                        }
                        if let Some(key) = state.primary_keystroke {
                            btn = btn.keystroke(key);
                        }
                        btn
                    });
                    let secondary_btn = state.secondary_action.map(Button::new);
                    let primary_sz = primary_btn
                        .as_ref()
                        .map(|b| button_size(ui, b, false))
                        .unwrap_or(Vec2::ZERO);
                    let secondary_sz = secondary_btn
                        .as_ref()
                        .map(|b| button_size(ui, b, false))
                        .unwrap_or(Vec2::ZERO);
                    let gap = if primary_btn.is_some() && secondary_btn.is_some() {
                        t.control_gap
                    } else {
                        0.0
                    };
                    let row_w = (primary_sz.x + gap + secondary_sz.x).min(ui.available_width());
                    let row_h = primary_sz.y.max(secondary_sz.y);
                    ui.allocate_ui_with_layout(
                        Vec2::new(row_w, row_h),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = t.control_gap;
                            if let Some(btn) = primary_btn {
                                if button(ui, btn).clicked {
                                    primary_clicked = true;
                                }
                            }
                            if let Some(btn) = secondary_btn {
                                if button(ui, btn).clicked {
                                    secondary_clicked = true;
                                }
                            }
                        },
                    );
                }
            });
        });

    EmptyStateResponse {
        response: shown.response,
        primary_clicked,
        secondary_clicked,
    }
}
