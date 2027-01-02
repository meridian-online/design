//! The tag input: removable active filter chips with Backspace removal and an
//! inline text trigger to add new tags.
//!
//! Renders each [`TagItem`] as a `radius::CHIP` (`5 px`) pill inside a sunken
//! control field (`surfaces.sunken`, `radius::CONTROL`, `1 px` control border
//! upgrading to a `2 px` Cobalt focus ring while the inline input holds
//! keyboard focus).
//!
//! **Keyboard contract:** The inline input is the single Tab stop. Pressing
//! `Enter` submits the trimmed non-empty draft via [`TagInputResponse::added`];
//! pressing `Backspace` while the draft is empty removes the last removable
//! chip via [`TagInputResponse::removed`]. Clicking a chip's trailing `×`
//! removes that chip immediately.

use std::hash::Hash;

use egui::accesskit::Role as AccessRole;
use egui::{
    Align, Color32, CornerRadius, Key, Layout, Margin, Modifiers, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, TextEdit, UiBuilder, Vec2,
};
use meridian_design::control::{CHROME_MD, HAIRLINE};
use meridian_design::{radius, semantic, Role};

use crate::button::label_galley;
use crate::icons::Icon;
use crate::motion::{animate_eased, lerp_color, motion_settings, DURATION_MICRO_S};
use crate::theme::to_color32;
use crate::widgets::{cap_centred_galley_top, focus_ring};
use crate::MeridianUi;

const CHIP_H: f32 = 20.0;
const REMOVE_BTN: f32 = 14.0;

/// One active tag chip inside a [`TagInput`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct TagItem<'a> {
    label: &'a str,
    removable: bool,
    accent: bool,
}

impl<'a> TagItem<'a> {
    /// A removable tag chip styled with the soft Cobalt wash.
    pub const fn new(label: &'a str) -> Self {
        Self {
            label,
            removable: true,
            accent: true,
        }
    }

    /// Control whether this chip shows a remove `×` button and responds to
    /// Backspace removal (`true` by default).
    pub const fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Style the chip in quiet neutral surface tint instead of soft Cobalt.
    pub const fn neutral(mut self) -> Self {
        self.accent = false;
        self
    }
}

/// Configuration for [`tag_input`].
#[must_use]
pub struct TagInput<'a, S: Hash> {
    id_salt: S,
    tags: &'a [TagItem<'a>],
    draft: &'a mut String,
    placeholder: &'a str,
    unavailable: bool,
    accessible_name: Option<&'a str>,
}

impl<'a, S: Hash> TagInput<'a, S> {
    /// A tag input displaying `tags` and editing `draft`.
    pub fn new(id_salt: S, tags: &'a [TagItem<'a>], draft: &'a mut String) -> Self {
        Self {
            id_salt,
            tags,
            draft,
            placeholder: "+ Add…",
            unavailable: false,
            accessible_name: None,
        }
    }

    /// Placeholder shown in the inline input while `draft` is empty.
    pub const fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }

    /// Prevent adding or removing chips.
    pub const fn unavailable(mut self) -> Self {
        self.unavailable = true;
        self
    }

    /// Accessible name read by assistive technology.
    pub const fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }
}

/// What [`tag_input`] hands back.
#[derive(Clone, Debug)]
pub struct TagInputResponse {
    /// The outer container's response (carries the inline text edit's focus
    /// id).
    pub response: egui::Response,
    /// Index of the tag removed via its `×` button or `Backspace` this frame.
    pub removed: Option<usize>,
    /// Newly submitted tag text when `Enter` was pressed with a non-empty
    /// draft.
    pub added: Option<String>,
}

/// Draw a tag input with removable chips and inline text entry.
pub fn tag_input<S: Hash + std::fmt::Debug>(
    ui: &mut egui::Ui,
    config: TagInput<'_, S>,
) -> TagInputResponse {
    let t = ui.tokens();
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let c = to_color32;
    let settings = motion_settings(ui.ctx());
    let off = config.unavailable;

    let edit_id = ui.id().with(("meridian_tag_input", &config.id_salt));
    let was_focused = ui.ctx().memory(|m| m.has_focus(edit_id));

    let mut removed = None;
    let mut added = None;

    // Handle Backspace on empty draft and Enter submission BEFORE TextEdit
    // processes the key event, so Backspace on a non-empty draft only deletes
    // a character while Backspace on an empty draft removes the last chip.
    if !off && was_focused {
        if config.draft.is_empty()
            && ui
                .ctx()
                .input_mut(|i| i.consume_key(Modifiers::NONE, Key::Backspace))
        {
            removed = config.tags.iter().rposition(|tag| tag.removable);
        } else if ui
            .ctx()
            .input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
        {
            let trimmed = config.draft.trim();
            if !trimmed.is_empty() {
                added = Some(trimmed.to_owned());
            }
        }
    }

    let bg_slot = ui.painter().add(Shape::Noop);
    let width = ui.available_width().max(120.0);
    let pad_x = t.space[2];
    let pad_y = t.space[2];
    let chip_gap = t.space[2];
    let inner_w = (width - 2.0 * pad_x).max(60.0);

    let accent = sem.role(Role::Accent);
    let neutral = sem.role(Role::Neutral);

    let layout = Layout::left_to_right(Align::Center).with_main_wrap(true);
    let inner = ui.allocate_ui_with_layout(Vec2::new(width, CHROME_MD), layout, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(chip_gap, pad_y);
        let frame_margin = Margin::symmetric(pad_x as i8, pad_y as i8);
        egui::Frame::NONE
            .inner_margin(frame_margin)
            .show(ui, |ui| {
                ui.set_min_width(inner_w);
                ui.set_min_height(CHIP_H);

                let mut any_remove_clicked = false;
                // Render each active chip.
                for (idx, tag) in config.tags.iter().enumerate() {
                    let chip_ink = if off {
                        c(sem.text.disabled)
                    } else if tag.accent {
                        c(sem.text.link)
                    } else {
                        c(sem.text.primary)
                    };
                    let chip_bg = if off {
                        c(neutral.background.disabled)
                    } else if tag.accent {
                        c(sem.rows.selected_background)
                    } else {
                        c(sem.surfaces.raised)
                    };
                    let chip_border = if off {
                        c(neutral.border.disabled)
                    } else if tag.accent {
                        c(accent.border.base)
                    } else {
                        c(sem.borders.control)
                    };

                    let max_text_w = (inner_w - 36.0).max(24.0);
                    let galley = label_galley(ui, tag.label, chip_ink, max_text_w);
                    let pad_lead = t.space[2] + 2.0;
                    let pad_trail = if tag.removable && !off {
                        t.space[1]
                    } else {
                        pad_lead
                    };
                    let btn_part = if tag.removable && !off {
                        t.space[1] + REMOVE_BTN
                    } else {
                        0.0
                    };
                    let chip_w = pad_lead + galley.size().x.ceil() + btn_part + pad_trail;

                    let (chip_rect, _) =
                        ui.allocate_exact_size(Vec2::new(chip_w, CHIP_H), Sense::hover());

                    let painter = ui.painter();
                    painter.rect(
                        chip_rect,
                        CornerRadius::same(radius::CHIP.round() as u8),
                        chip_bg,
                        Stroke::new(t.surface_ring, chip_border),
                        StrokeKind::Inside,
                    );
                    let top = cap_centred_galley_top(painter, &galley, chip_rect.center().y);
                    painter.galley(
                        Pos2::new(chip_rect.left() + pad_lead, top),
                        galley,
                        chip_ink,
                    );

                    if tag.removable && !off {
                        let btn_rect = Rect::from_center_size(
                            Pos2::new(
                                chip_rect.right() - pad_trail - REMOVE_BTN * 0.5,
                                chip_rect.center().y,
                            ),
                            Vec2::splat(REMOVE_BTN),
                        );
                        let btn_r =
                            ui.interact(btn_rect, edit_id.with(("remove", idx)), Sense::CLICK);
                        let remove_label = format!("Remove {}", tag.label);
                        btn_r.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                true,
                                remove_label.as_str(),
                            )
                        });
                        if btn_r.hovered() {
                            ui.painter().rect_filled(
                                btn_rect,
                                CornerRadius::same(3),
                                c(neutral.background.hover),
                            );
                        }
                        if let Some(x_icon) = Icon::by_name("x") {
                            let xr = Rect::from_center_size(btn_rect.center(), Vec2::splat(10.0));
                            x_icon.paint(ui.painter(), xr, chip_ink);
                        }
                        if btn_r.clicked() {
                            removed = Some(idx);
                            any_remove_clicked = true;
                        }
                    }
                }

                // Trailing inline TextEdit.
                let edit_w = ui.available_width().max(84.0).min(inner_w);
                let (edit_rect, _) =
                    ui.allocate_exact_size(Vec2::new(edit_w, CHIP_H), Sense::hover());
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .max_rect(edit_rect)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                {
                    let v = child.visuals_mut();
                    v.text_cursor.stroke.color = c(sem.editor.caret);
                    v.selection.bg_fill = c(sem.editor.selection);
                }
                let edit_r = child.add_sized(
                    edit_rect.size(),
                    TextEdit::singleline(&mut *config.draft)
                        .id(edit_id)
                        .frame(egui::Frame::NONE)
                        .margin(Margin::ZERO)
                        .hint_text(config.placeholder)
                        .text_color(if off {
                            c(sem.text.disabled)
                        } else {
                            c(sem.text.primary)
                        })
                        .interactive(!off),
                );
                (edit_r, any_remove_clicked)
            })
            .inner
    });

    let container_rect = inner.response.rect;
    let (mut response, any_remove_clicked) = inner.inner;
    response.rect = container_rect;

    // Clicking empty space directly on the visible tag_input layer focuses the
    // inline input without registering a covering interactive rect (which would
    // shadow chip remove buttons) and without stealing focus from overlapping
    // foreground overlays (filter_menu, combobox, modals).
    if !off && !any_remove_clicked && !response.clicked() {
        let visible_box = ui.clip_rect().intersect(container_rect);
        let layer = ui.layer_id();
        let click_pos = ui.ctx().input(|i| {
            i.pointer
                .button_clicked(egui::PointerButton::Primary)
                .then(|| i.pointer.interact_pos())
                .flatten()
        });
        if click_pos
            .is_some_and(|p| visible_box.contains(p) && ui.ctx().layer_id_at(p) == Some(layer))
        {
            response.request_focus();
        }
    }

    let focused = !off && response.has_focus();
    let hovered = !off && ui.rect_contains_pointer(container_rect);
    let (hover_t, _) = animate_eased(
        ui.ctx(),
        edit_id.with("tag_hover"),
        if hovered { 1.0 } else { 0.0 },
        DURATION_MICRO_S,
        settings.reduced_motion,
    );

    if ui.is_rect_visible(container_rect) {
        let corners = CornerRadius::same(t.radius_control.round() as u8);
        let border = if off {
            c(neutral.border.disabled)
        } else if focused {
            Color32::TRANSPARENT
        } else {
            lerp_color(c(sem.borders.control), c(sem.text.secondary), hover_t)
        };
        ui.painter().set(
            bg_slot,
            Shape::Rect(egui::epaint::RectShape::new(
                container_rect,
                corners,
                c(sem.surfaces.sunken),
                Stroke::new(HAIRLINE, border),
                StrokeKind::Inside,
            )),
        );
        if focused {
            focus_ring(ui, container_rect, t.radius_control);
        }
    }

    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(AccessRole::TextInput);
        if let Some(name) = config.accessible_name {
            node.set_label(name);
        }
        if off {
            node.set_disabled();
        }
    });

    TagInputResponse {
        response,
        removed,
        added,
    }
}
