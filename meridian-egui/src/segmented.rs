//! The segmented control: mutually exclusive options inside a sunken track.
//!
//! Each option is a label and, optionally, a keycap. The track wears a `0.5px`
//! warm surface ring (`elevation::SURFACE_RING`) at `radius::CONTROL` (`6px`),
//! and the selected option draws as a concentric `2px`-inset pill at
//! `radius::CONTROL - SPACE_1` (`4px`) that glides smoothly across options
//! using bounded transitions (`DURATION_LEAD_S` / `DURATION_TRAIL_S`, snapping
//! immediately under reduced motion). `28px` (`CHROME_MD`) tall when any option
//! has a keystroke (the keycap needs the room), otherwise `24px` (`CHROME_SM`).
//!
//! The caller holds which option is selected. [`Segmented::new`] takes its
//! index; one past the end selects nothing, and no options at all draws
//! nothing. A click on an available option, the selected one included, is
//! reported in [`SegmentedResponse::clicked`].
//!
//! An unavailable option ([`SegmentedOption::unavailable`]) keeps its place,
//! senses the pointer, reports no click and reports its rect when pointed at
//! ([`SegmentedResponse::pointed_unavailable`]) so the caller can anchor a
//! popover holding the reason. It takes no keyboard focus, and its
//! accessibility node is disabled with the reason as its description. An
//! available option takes focus: it is a radio button in a radio group.
//!
//! The text is the caller's: labels, keystrokes (`"G"`), reasons and the
//! group's accessible name ([`Segmented::accessible_name`], read out and not
//! drawn) are strings it passes. Indicator glide and hover/press transitions
//! honour [`crate::MotionSettings`] and stop requesting repaints at `t >= 1.0`.
//!
//! Too narrow for its options, a control gives up label width first: each
//! option keeps its padding and keycap and only the labels shrink, the longest
//! first (a short label stays whole), cut with an ellipsis. Narrower than the padding and keycaps alone, it keeps those widths
//! and is clipped at the edges of the room it was given, taking no pointer past them; no option
//! overlaps another.

use egui::{Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, UiBuilder, Vec2};
use meridian_design::control::{CHROME_MD, CHROME_SM, HAIRLINE};
use meridian_design::focus;
use meridian_design::{semantic, Role};

use crate::button::label_galley;
use crate::key_chip::{control_key_rect, key_size, paint_key, KeyInk, KeySize};
use crate::motion::{
    animate_eased, control_ring, control_shadow, lerp_color, motion_settings, paint_soft_shadow,
    scale_alpha, scale_rect_centered, snap_transition, DURATION_LEAD_S, DURATION_MICRO_S,
    DURATION_SPATIAL_S, DURATION_TRAIL_S, PRESS_SCALE,
};
use crate::theme::to_color32;
use crate::widgets::{cap_centred_galley_top, focus_ring_corners};
use crate::MeridianUi;

/// One option: a label, an optional keystroke, an optional reason it is
/// unavailable.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct SegmentedOption<'a> {
    label: &'a str,
    keystroke: Option<&'a str>,
    reason: Option<&'a str>,
}

impl<'a> SegmentedOption<'a> {
    /// An option labelled `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            keystroke: None,
            reason: None,
        }
    }

    /// The keystroke that selects this option, as the caller's string, drawn as
    /// a keycap at its trailing edge.
    pub fn keystroke(mut self, keystroke: &'a str) -> Self {
        self.keystroke = Some(keystroke);
        self
    }

    /// The option cannot be chosen now, for `reason` (the caller's sentence).
    pub fn unavailable(mut self, reason: &'a str) -> Self {
        self.reason = Some(reason);
        self
    }
}

/// A segmented control's configuration, drawn by [`segmented`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Segmented<'a> {
    options: &'a [SegmentedOption<'a>],
    selected: usize,
    accessible_name: Option<&'a str>,
}

impl<'a> Segmented<'a> {
    /// `options`, with the one at index `selected` selected. An index past the
    /// end selects nothing.
    pub fn new(options: &'a [SegmentedOption<'a>], selected: usize) -> Self {
        Self {
            options,
            selected,
            accessible_name: None,
        }
    }

    /// What the options choose between (`"View"`), the caller's string, given
    /// to the radio group's accessibility node and not drawn. A screen reader
    /// reads it when the keys enter the group; without it the group is
    /// announced by its role alone.
    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }

    /// `CHROME_MD` (`28 px`) when any option has a keystroke, else `CHROME_SM` (`24 px`).
    fn height(&self) -> f32 {
        if self.options.iter().any(|o| o.keystroke.is_some()) {
            CHROME_MD
        } else {
            CHROME_SM
        }
    }
}

/// What [`segmented`] hands back.
#[derive(Clone, Debug)]
pub struct SegmentedResponse {
    /// The whole box's response.
    pub response: egui::Response,
    /// The index of the option clicked, the selected one included. Never an
    /// unavailable one.
    pub clicked: Option<usize>,
    /// An unavailable option has the pointer over it: its index and its rect,
    /// for the caller to anchor the reason popover to.
    pub pointed_unavailable: Option<(usize, Rect)>,
}

/// An option's fixed width (its `CHROME_PAD_X` lead, trailing inset, and
/// optional keycap) and its label's natural width. A keycap takes
/// `KEYCAP_INSET_IN_CONTROL` from the option's trailing edge, and a keyless
/// option pads its trailing edge symmetrically with `CHROME_PAD_X`.
fn parts(ui: &egui::Ui, o: &SegmentedOption<'_>) -> (f32, f32) {
    let t = ui.tokens();
    let key = o.keystroke.map(|k| key_size(ui, k, KeySize::Control).x);
    let (trailing, key_part) = match key {
        Some(k) => (t.keycap_inset_in_control, t.icon_label_gap + k),
        None => (lead(ui), 0.0),
    };
    let label = label_galley(ui, o.label, Color32::PLACEHOLDER, f32::INFINITY)
        .size()
        .x
        .ceil();
    (lead(ui) + key_part + trailing, label)
}

/// Where an option's label starts, from its edge: `CHROME_PAD_X` (`10 px`).
fn lead(ui: &egui::Ui) -> f32 {
    ui.tokens().chrome_pad_x
}

/// The widest a label may be so that the options fit in `room`: infinite when
/// they already do, whole pixels otherwise, zero when the fixed parts alone do
/// not fit.
fn label_cap(sizes: &[(f32, f32)], room: f32) -> f32 {
    let fixed: f32 = sizes.iter().map(|s| s.0).sum();
    let labels: f32 = sizes.iter().map(|s| s.1).sum();
    if fixed + labels <= room {
        return f32::INFINITY;
    }
    let left = (room - fixed).max(0.0);
    let mut ls: Vec<f32> = sizes.iter().map(|s| s.1).collect();
    ls.sort_by(f32::total_cmp);
    // Walk up the labels shortest first: those below the cap keep their width,
    // and the rest share what remains.
    let mut spent = 0.0;
    for (k, l) in ls.iter().enumerate() {
        let share = (left - spent) / (ls.len() - k) as f32;
        if *l > share {
            return share.floor();
        }
        spent += l;
    }
    f32::INFINITY
}

/// Draw a segmented control and report what was done to it.
///
/// It is as wide as its options and no wider than the width `ui` has left; a
/// label too long for that is cut with an ellipsis and its keycap keeps its
/// place.
pub fn segmented(ui: &mut egui::Ui, control: Segmented<'_>) -> SegmentedResponse {
    let count = control.options.len();
    if count == 0 {
        let (_, response) = ui.allocate_exact_size(Vec2::ZERO, Sense::hover());
        return SegmentedResponse {
            response,
            clicked: None,
            pointed_unavailable: None,
        };
    }
    let height = control.height();
    let sizes: Vec<(f32, f32)> = control.options.iter().map(|o| parts(ui, o)).collect();
    let room = ui.available_width().max(0.0);
    // Read before allocating: a box wider than the room stretches `max_rect`.
    let room_x = ui.max_rect().x_range();
    // Only the labels give way, the longest first: the room the fixed parts
    // leave is shared out by a cap on label width, so a short label stays whole.
    // Below the fixed parts the box keeps them and is clipped at both edges of
    // its room, taking no pointer past them.
    let cap = label_cap(&sizes, room);
    let widths: Vec<f32> = sizes.iter().map(|(f, l)| f + l.min(cap)).collect();

    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(widths.iter().sum::<f32>(), height),
        Sense::hover(),
    );
    let mut x = rect.left();
    let rects: Vec<Rect> = widths
        .iter()
        .map(|w| {
            let r = Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(*w, height));
            x += w;
            r
        })
        .collect();

    // The options sit in a child `Ui`, whose own accessibility node is the
    // radio group: the options are its children, with no container between.
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).id_salt(response.id));
    // A box wider than the room it was given is cut at the room's edges, and
    // what is cut takes no pointer: the clip goes on before the options sense.
    let clip = Rect::from_x_y_ranges(room_x, rect.y_range());
    child.set_clip_rect(child.clip_rect().intersect(clip));
    child
        .ctx()
        .accesskit_node_builder(child.unique_id(), |node| {
            node.set_role(egui::accesskit::Role::RadioGroup);
            if let Some(name) = control.accessible_name {
                node.set_label(name);
            }
        });
    let mut clicked = None;
    let mut pointed = None;
    let mut options: Vec<egui::Response> = Vec::with_capacity(count);
    for (i, o) in control.options.iter().enumerate() {
        let off = o.reason.is_some();
        let sense = if off { Sense::hover() } else { Sense::click() };
        let r = child.interact(rects[i], response.id.with(("segmented", i)), sense);
        r.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                !off,
                i == control.selected,
                o.label,
            )
        });
        if let Some(reason) = o.reason {
            crate::button::mark_unavailable(child.ctx(), r.id, reason);
            if r.hovered() {
                pointed = Some((i, rects[i].intersect(child.clip_rect())));
            }
        } else if r.clicked() {
            clicked = Some(i);
        }
        options.push(r);
    }

    if ui.is_rect_visible(rect) {
        // Paint the outer diffused shadow on the parent painter clipped only
        // horizontally to `room_x`, so the vertical drop below `rect` is not
        // clipped away by `child`'s `rect.y_range()` clip.
        let shadow_clip = ui
            .clip_rect()
            .intersect(Rect::from_x_y_ranges(room_x, ui.clip_rect().y_range()));
        let shadow_painter = ui.painter().with_clip_rect(shadow_clip);
        let outer_radius = ui.tokens().radius_control.round() as u8;
        paint_soft_shadow(
            &shadow_painter,
            rect,
            CornerRadius::same(outer_radius),
            control_shadow(ui.visuals().dark_mode, 0.0),
        );
        paint(&child, response.id, rect, &rects, &options, &control);
    }

    SegmentedResponse {
        response,
        clicked,
        pointed_unavailable: pointed,
    }
}

fn paint(
    ui: &egui::Ui,
    id: egui::Id,
    rect: Rect,
    rects: &[Rect],
    options: &[egui::Response],
    control: &Segmented<'_>,
) {
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let n = sem.role(Role::Neutral);
    let c = to_color32;
    let t = ui.tokens();
    let painter = ui.painter();
    let count = rects.len();
    let settings = motion_settings(ui.ctx());

    let outer_radius = t.radius_control.round() as u8;
    let pill_radius = (t.radius_control - t.space[1]).max(0.0).round() as u8;
    let outer_corners = CornerRadius::same(outer_radius);
    let pill_corners = CornerRadius::same(pill_radius);

    painter.rect(
        rect,
        outer_corners,
        c(sem.surfaces.sunken),
        Stroke::new(t.surface_ring, control_ring(dark, 0.0)),
        StrokeKind::Inside,
    );

    // Hover micro-feedback on unselected options (reused for label ink below
    // so selected/unavailable options always settle cleanly to 0.0).
    let mut hover_ts = Vec::with_capacity(count);
    for (i, o) in control.options.iter().enumerate() {
        let off = o.reason.is_some();
        let hovered = !off && i != control.selected && options[i].hovered();
        let hover_t = animate_eased(
            ui.ctx(),
            id.with(("seg_hover", i)),
            if hovered { 1.0 } else { 0.0 },
            DURATION_MICRO_S,
            settings.reduced_motion,
        )
        .0;
        hover_ts.push(hover_t);
        if !off && hover_t > 0.001 {
            let inset = rects[i].shrink(2.0);
            painter.rect_filled(
                inset,
                pill_corners,
                scale_alpha(c(n.background.hover), hover_t),
            );
        }
    }

    // Gliding indicator pill with leading-edge (160 ms) / trailing-edge (215 ms)
    // physics on selection changes; layout/resize changes with a fixed selection
    // snap immediately so the pill never trails behind a shrinking track.
    #[derive(Clone, Copy, Debug)]
    struct SegMem {
        selected: usize,
        prev_left: f32,
        gliding: bool,
        dir: i8,
    }

    if let Some(sel) = rects.get(control.selected) {
        let target_left = (sel.left() - rect.left()) + 2.0;
        let target_right = (sel.right() - rect.left()) - 2.0;
        let mem_key = id.with("seg_pill_mem");
        let left_id = id.with("seg_pill_left");
        let right_id = id.with("seg_pill_right");
        let prev = ui.ctx().data(|d| d.get_temp::<SegMem>(mem_key));
        let selection_changed = prev.is_some_and(|m| m.selected != control.selected);
        let should_glide = selection_changed || prev.is_some_and(|m| m.gliding);

        let (cur_left, cur_right, still_gliding, dir) = if !should_glide || settings.reduced_motion
        {
            snap_transition(ui.ctx(), left_id, target_left);
            snap_transition(ui.ctx(), right_id, target_right);
            (target_left, target_right, false, 0)
        } else {
            let dir = if selection_changed {
                let prev_left = prev.map_or(target_left, |m| m.prev_left);
                if target_left > prev_left + 0.5 {
                    1
                } else if target_left < prev_left - 0.5 {
                    -1
                } else {
                    0
                }
            } else {
                prev.map_or(0, |m| m.dir)
            };
            let (left_dur, right_dur) = match dir {
                1 => (DURATION_TRAIL_S, DURATION_LEAD_S),
                -1 => (DURATION_LEAD_S, DURATION_TRAIL_S),
                _ => (DURATION_SPATIAL_S, DURATION_SPATIAL_S),
            };
            let (l, anim_l) = animate_eased(
                ui.ctx(),
                left_id,
                target_left,
                left_dur,
                settings.reduced_motion,
            );
            let (r, anim_r) = animate_eased(
                ui.ctx(),
                right_id,
                target_right,
                right_dur,
                settings.reduced_motion,
            );
            (l, r, anim_l || anim_r, dir)
        };
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                mem_key,
                SegMem {
                    selected: control.selected,
                    prev_left: target_left,
                    gliding: still_gliding,
                    dir,
                },
            )
        });
        let any_pressed = options
            .iter()
            .zip(control.options)
            .any(|(r, o)| o.reason.is_none() && r.is_pointer_button_down_on());
        let (press_t, _) = animate_eased(
            ui.ctx(),
            id.with("seg_pill_press"),
            if any_pressed { 1.0 } else { 0.0 },
            DURATION_MICRO_S,
            settings.reduced_motion,
        );
        let pill_rect = Rect::from_min_max(
            egui::pos2(rect.left() + cur_left, rect.top() + 2.0),
            egui::pos2(
                rect.left() + cur_right.max(cur_left + 4.0),
                rect.bottom() - 2.0,
            ),
        );
        let pill_rect = if settings.reduced_motion {
            pill_rect
        } else {
            scale_rect_centered(pill_rect, 1.0 - (1.0 - PRESS_SCALE) * press_t)
        };
        painter.rect(
            pill_rect,
            pill_corners,
            c(n.background.selected),
            Stroke::new(HAIRLINE, c(n.border.selected)),
            StrokeKind::Inside,
        );
    }

    for (i, o) in control.options.iter().enumerate() {
        let r = rects[i];
        let off = o.reason.is_some();
        if options[i].has_focus() && !off {
            let ring = focus::ring_radius((t.radius_control - t.space[1]).max(0.0)).round() as u8;
            focus_ring_corners(ui, r.shrink(2.0), CornerRadius::same(ring));
        }
        let hover_t = hover_ts[i];
        let label_ink = if i == control.selected {
            c(n.foreground.selected)
        } else if off {
            c(sem.text.disabled)
        } else {
            lerp_color(c(sem.tabs.foreground), c(sem.text.primary), hover_t)
        };
        let mut right = r.right() - lead(ui);
        if let Some(k) = o.keystroke {
            let size = key_size(ui, k, KeySize::Control);
            let key_rect = control_key_rect(ui, r, size);
            let key_ink = if off { KeyInk::Dimmed } else { KeyInk::Plain };
            paint_key(ui, key_rect, k, KeySize::Control, key_ink);
            right = key_rect.left() - t.icon_label_gap;
        }
        let x = r.left() + lead(ui);
        let galley = label_galley(ui, o.label, label_ink, (right - x).max(0.0));
        let top = cap_centred_galley_top(ui.painter(), &galley, r.center().y);
        painter.galley(egui::pos2(x, top), galley, label_ink);
    }
}
