//! Verification of the candidate Softened B surface and Meridian Motion
//! transitions across `button`, `segmented`, `line_tabs`, `step_row`,
//! `Popover`, and `loading`, including reduced-motion snapping and zero idle
//! repaints once settled.

mod common;

use std::time::Duration;

use common::{ink, near, painted};
use egui::{pos2, vec2, CornerRadius, PointerButton, Rect, Shape};
use egui_kittest::Harness;
use meridian_design::marks::StepMark;
use meridian_design::semantic::{semantic, Role};
use meridian_design::spacing::ROW_GRID;
use meridian_egui::motion::{
    CANDIDATE_CONTROL_MD, CANDIDATE_CONTROL_SM, CANDIDATE_RADIUS_CONTROL, CANDIDATE_RADIUS_PANEL,
};
use meridian_egui::{
    button, line_tabs, loading, segmented, set_motion_settings, step_row, theme, Anchor, Button,
    Fold, Gutter, LineTabs, Loading, Mode, MotionSettings, Popover, PreviewPreset, Segmented,
    SegmentedOption, StepEntry, StepRow,
};

const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];

fn candidate_settings(reduced_motion: bool) -> MotionSettings {
    MotionSettings {
        preset: PreviewPreset::Candidate,
        reduced_motion,
    }
}

fn next_frame(h: &Harness<'_, impl Sized>) -> Duration {
    h.output()
        .viewport_output
        .values()
        .map(|v| v.repaint_delay)
        .min()
        .expect("a viewport")
}

#[test]
fn candidate_button_uses_softened_b_heights_and_corners() {
    for mode in MODES {
        let mut h = Harness::builder()
            .with_size(vec2(240.0, 120.0))
            .build_ui_state(
                move |ui, out: &mut (Rect, Rect)| {
                    theme::apply(ui.ctx(), mode);
                    set_motion_settings(ui.ctx(), candidate_settings(false));
                    out.0 = button(ui, Button::new("Apply")).response.rect;
                    out.1 = button(ui, Button::new("Rename").dense()).response.rect;
                },
                (Rect::NOTHING, Rect::NOTHING),
            );
        h.run();
        assert!(
            near(h.state().0.height(), CANDIDATE_CONTROL_MD),
            "{mode:?}: standard button height should be {CANDIDATE_CONTROL_MD}, got {}",
            h.state().0.height()
        );
        assert!(
            near(h.state().1.height(), CANDIDATE_CONTROL_SM),
            "{mode:?}: dense button height should be {CANDIDATE_CONTROL_SM}, got {}",
            h.state().1.height()
        );
        let rects = painted(&h, mode);
        let want_corner = CornerRadius::same(CANDIDATE_RADIUS_CONTROL as u8);
        assert!(
            rects.iter().any(|r| r.radius == want_corner),
            "{mode:?}: candidate button should paint {CANDIDATE_RADIUS_CONTROL}px corners"
        );
        // Diffused shadow painted with non-zero blur.
        assert!(
            rects.iter().any(|r| r.blur > 0.0),
            "{mode:?}: candidate default button should paint a diffused shadow"
        );
    }
}

#[test]
fn candidate_segmented_glides_then_stops_repainting_and_snaps_under_reduced_motion() {
    let opts = [
        SegmentedOption::new("Grid").keystroke("G"),
        SegmentedOption::new("Chart").keystroke("C"),
        SegmentedOption::new("Model").keystroke("M"),
    ];
    for reduced in [false, true] {
        let mut h = Harness::builder()
            .with_size(vec2(320.0, 80.0))
            .with_step_dt(0.05)
            .with_max_steps(1)
            .build_ui_state(
                move |ui, sel: &mut usize| {
                    theme::apply(ui.ctx(), Mode::Light);
                    set_motion_settings(ui.ctx(), candidate_settings(reduced));
                    segmented(ui, Segmented::new(&opts, *sel).accessible_name("View"));
                },
                0usize,
            );
        for _ in 0..4 {
            h.step();
        }
        assert!(next_frame(&h) > Duration::from_secs(1), "idle before switch");

        // Switch selection from 0 to 2.
        *h.state_mut() = 2;
        h.step();
        if reduced {
            assert!(
                next_frame(&h) > Duration::from_secs(1),
                "reduced motion must snap segmented indicator without repainting"
            );
        } else {
            assert_eq!(
                next_frame(&h),
                Duration::ZERO,
                "candidate segmented glide should request repaints mid-transition"
            );
            // Advance past the 215 ms trailing-edge duration + settle tail.
            for _ in 0..8 {
                h.step();
            }
            assert!(
                next_frame(&h) > Duration::from_secs(1),
                "candidate segmented glide must stop repainting once settled"
            );
        }
    }
}

#[test]
fn candidate_line_tabs_glide_and_settle_to_zero_idle_repaints() {
    let names = ["Run log", "Problems", "Editor"];
    for reduced in [false, true] {
        let mut h = Harness::builder()
            .with_size(vec2(320.0, 80.0))
            .with_step_dt(0.05)
            .with_max_steps(1)
            .build_ui_state(
                move |ui, open: &mut usize| {
                    theme::apply(ui.ctx(), Mode::Dark);
                    set_motion_settings(ui.ctx(), candidate_settings(reduced));
                    line_tabs(ui, LineTabs::new(&names, *open));
                },
                0usize,
            );
        for _ in 0..4 {
            h.step();
        }
        assert!(next_frame(&h) > Duration::from_secs(1));

        *h.state_mut() = 2;
        h.step();
        if reduced {
            assert!(next_frame(&h) > Duration::from_secs(1));
        } else {
            assert_eq!(next_frame(&h), Duration::ZERO);
            for _ in 0..8 {
                h.step();
            }
            assert!(
                next_frame(&h) > Duration::from_secs(1),
                "candidate line_tabs bar must settle to zero idle repaints"
            );
        }
    }
}

#[test]
fn candidate_step_row_stays_dense_and_fold_transition_settles() {
    let gutter = Gutter {
        lanes: 1,
        node: Some(0),
        through: &[],
        from_above: &[],
        to_below: &[],
    };
    let mut h = Harness::builder()
        .with_size(vec2(360.0, 80.0))
        .with_step_dt(0.05)
        .with_max_steps(1)
        .build_ui_state(
            move |ui, state: &mut (bool, f32)| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(ui.ctx(), candidate_settings(false));
                let fold = if state.0 {
                    Fold::Unfolded
                } else {
                    Fold::Folded { members: 3 }
                };
                let r = step_row(
                    ui,
                    StepRow::new(StepEntry::Step, gutter, StepMark::Ok, "clean_rows").fold(fold),
                );
                state.1 = r.response.rect.height();
            },
            (false, 0.0_f32),
        );
    for _ in 0..4 {
        h.step();
    }
    assert!(
        near(h.state().1, ROW_GRID),
        "grid row must stay dense ({ROW_GRID}px) in Softened B; got {}",
        h.state().1
    );

    h.state_mut().0 = true;
    h.step();
    assert_eq!(next_frame(&h), Duration::ZERO);
    for _ in 0..8 {
        h.step();
    }
    assert!(
        next_frame(&h) > Duration::from_secs(1),
        "step_row fold chevron transition must settle to zero idle repaints"
    );
}

#[test]
fn candidate_popover_uses_panel_radius_diffused_shadow_and_bounded_reveal() {
    let anchor = Rect::from_min_size(pos2(40.0, 20.0), vec2(80.0, 28.0));
    let mut h = Harness::builder()
        .with_size(vec2(360.0, 240.0))
        .with_step_dt(0.05)
        .with_max_steps(1)
        .build_ui_state(
            move |ui, open: &mut bool| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(ui.ctx(), candidate_settings(false));
                if *open {
                    Popover::show(ui.ctx(), "cand-pop", anchor, Anchor::Below, |ui| {
                        ui.label("Preview");
                    });
                }
            },
            false,
        );
    for _ in 0..4 {
        h.step();
    }
    assert!(next_frame(&h) > Duration::from_secs(1));

    *h.state_mut() = true;
    h.step();
    assert_eq!(next_frame(&h), Duration::ZERO);

    for _ in 0..8 {
        h.step();
    }
    assert!(
        next_frame(&h) > Duration::from_secs(1),
        "popover reveal must settle to zero idle repaints"
    );
    let rects = painted(&h, Mode::Light);
    let want_corner = CornerRadius::same(CANDIDATE_RADIUS_PANEL as u8);
    assert!(
        rects.iter().any(|r| r.radius == want_corner),
        "candidate popover should paint {CANDIDATE_RADIUS_PANEL}px panel corners"
    );
    assert!(
        rects.iter().any(|r| r.blur >= 20.0),
        "candidate popover should paint a wide soft diffused shadow"
    );
}

#[test]
fn loading_honours_context_reduced_motion_and_stops_repainting() {
    for mode in MODES {
        let mut h = Harness::builder()
            .with_size(vec2(300.0, 80.0))
            .with_step_dt(1.0 / 60.0)
            .with_max_steps(1)
            .build_ui_state(
                move |ui, reduced: &mut bool| {
                    theme::apply(ui.ctx(), mode);
                    set_motion_settings(ui.ctx(), candidate_settings(*reduced));
                    // No explicit `.still(true)`: context reduced_motion governs it.
                    loading(ui, Loading::new("Running checks"));
                },
                true,
            );
        for _ in 0..4 {
            h.step();
        }
        assert!(
            next_frame(&h) > Duration::from_secs(1),
            "{mode:?}: loading must stop repainting when context reduced_motion is true"
        );
    }
}

#[test]
fn pressed_candidate_button_does_not_truncate_its_label() {
    let mut h = Harness::builder()
        .with_size(vec2(240.0, 80.0))
        .with_step_dt(0.05)
        .with_max_steps(1)
        .build_ui_state(
            |ui, rect: &mut Rect| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(ui.ctx(), candidate_settings(false));
                *rect = button(ui, Button::new("Apply filter")).response.rect;
            },
            Rect::NOTHING,
        );
    h.run_steps(4);
    let center = h.state().center();
    h.input_mut().events.push(egui::Event::PointerMoved(center));
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: center,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    // Step past the 120 ms press-scale transition so paint_rect is at full 0.975 scale.
    for _ in 0..5 {
        h.step();
    }
    fn laid_out_texts(shape: &Shape, out: &mut Vec<(String, bool)>) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|s| laid_out_texts(s, out)),
            Shape::Text(t) => {
                let rendered: String = t.galley.rows.iter().map(|r| r.text()).collect();
                out.push((rendered, t.galley.elided));
            }
            _ => {}
        }
    }
    let mut rendered = Vec::new();
    for clipped in &h.output().shapes {
        laid_out_texts(&clipped.shape, &mut rendered);
    }
    assert!(
        rendered
            .iter()
            .any(|(text, elided)| text == "Apply filter" && !*elided),
        "pressed candidate button must render full non-elided glyphs; got {rendered:?}"
    );
}

#[test]
fn candidate_segmented_outer_shadow_is_not_vertically_clipped() {
    let opts = [
        SegmentedOption::new("Grid").keystroke("G"),
        SegmentedOption::new("Chart").keystroke("C"),
    ];
    let mut h = Harness::builder()
        .with_size(vec2(320.0, 100.0))
        .build_ui_state(
            move |ui, rect: &mut Rect| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(ui.ctx(), candidate_settings(false));
                *rect = segmented(ui, Segmented::new(&opts, 0).accessible_name("View"))
                    .response
                    .rect;
            },
            Rect::NOTHING,
        );
    h.run();
    let box_rect = *h.state();
    let rects = painted(&h, Mode::Light);
    let shadow = rects
        .iter()
        .find(|r| r.blur > 0.0)
        .expect("candidate segmented control paints a diffused outer shadow");
    assert!(
        shadow.clip.bottom() >= box_rect.bottom() + 3.0,
        "outer shadow clip {:?} must extend vertically below control {:?}",
        shadow.clip,
        box_rect
    );
}

#[test]
fn candidate_step_row_draws_cursor_bar_over_focused_wash_and_keeps_pressed_fill() {
    let gutter = Gutter {
        lanes: 1,
        node: Some(0),
        through: &[],
        from_above: &[],
        to_below: &[],
    };
    let sem = semantic(false);

    // Focused + cursor: cursor bar is painted after (on top of) the focused wash.
    let mut h = Harness::builder()
        .with_size(vec2(320.0, 60.0))
        .build_ui(move |ui| {
            theme::apply(ui.ctx(), Mode::Light);
            set_motion_settings(ui.ctx(), candidate_settings(false));
            step_row(
                ui,
                StepRow::new(StepEntry::Step, gutter, StepMark::Ok, "clean_rows")
                    .focused(true)
                    .cursor(true),
            );
        });
    h.run();
    let rects = painted(&h, Mode::Light);
    let wash_idx = rects
        .iter()
        .position(|r| r.fill == ink(sem.rows.selected_background))
        .expect("focused wash painted");
    let bar_idx = rects
        .iter()
        .position(|r| r.fill == ink(sem.rows.cursor_bar))
        .expect("cursor bar painted");
    assert!(
        bar_idx > wash_idx,
        "cursor bar (index {bar_idx}) must paint on top of focused wash (index {wash_idx})"
    );

    // Pressed on an unfocused, non-cursor row paints neutral active fill.
    let mut h_press = Harness::builder()
        .with_size(vec2(320.0, 60.0))
        .with_step_dt(0.05)
        .with_max_steps(1)
        .build_ui_state(
            move |ui, rect: &mut Rect| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(ui.ctx(), candidate_settings(false));
                *rect = step_row(
                    ui,
                    StepRow::new(StepEntry::Step, gutter, StepMark::Ok, "clean_rows"),
                )
                .response
                .rect;
            },
            Rect::NOTHING,
        );
    h_press.run_steps(4);
    let center = h_press.state().center();
    h_press
        .input_mut()
        .events
        .push(egui::Event::PointerMoved(center));
    h_press
        .input_mut()
        .events
        .push(egui::Event::PointerButton {
            pos: center,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
    h_press.step();
    let press_rects = painted(&h_press, Mode::Light);
    let active_fill = ink(sem.role(Role::Neutral).background.active);
    assert!(
        press_rects.iter().any(|r| r.fill == active_fill),
        "pressed candidate step_row must paint neutral active fill"
    );
}
