//! Verification of softened chrome surfaces and bounded UI motion across
//! `button`, `segmented`, `line_tabs`, `step_row`, `Popover`, `section`,
//! `run_status`, `text_field`, `vertical_tab`, `ToastLayer`, and `loading`,
//! including reduced-motion snapping and zero idle repaints once settled.

mod common;

use std::time::Duration;

use common::{ink, near, painted};
use egui::{pos2, vec2, CornerRadius, PointerButton, Rect, Shape};
use egui_kittest::Harness;
use meridian_design::control::{CHROME_MD, CHROME_SM};
use meridian_design::marks::StepMark;
use meridian_design::radius::{CHIP, CONTROL, PANEL};
use meridian_design::semantic::{semantic, Role};
use meridian_design::spacing::{BAND_HEIGHT, ROW_GRID};
use meridian_egui::{
    button, icons, key_chip, key_tip, line_tabs, loading, menu_item, overlay_frame, ribbon_row,
    ribbon_tabs, row_highlight_scope, run_status, section, segmented, set_motion_settings,
    step_mark, step_row, text_field, theme, vertical_tab, widgets, Anchor, Button, Callout,
    CalloutTone, Fold, Gutter, LineTabs, Loading, MenuItem, ModalChrome, ModalLayer, ModalWidth,
    Mode, MotionSettings, Notification, NotificationId, NotificationLayer, Popover, RibbonRow,
    RibbonTab, RibbonTabs, RunStatus, Section, Segmented, SegmentedOption, Severity, StepEntry,
    StepRow, TabPick, TextField, Toast, ToastLayer, VerticalTab, TOKENS,
};

const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];

fn settings(reduced_motion: bool) -> MotionSettings {
    MotionSettings { reduced_motion }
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
fn button_uses_chrome_heights_softened_corners_and_diffused_shadow() {
    for mode in MODES {
        let mut h = Harness::builder()
            .with_size(vec2(240.0, 120.0))
            .build_ui_state(
                move |ui, out: &mut (Rect, Rect)| {
                    theme::apply(ui.ctx(), mode);
                    out.0 = button(ui, Button::new("Apply")).response.rect;
                    out.1 = button(ui, Button::new("Rename").dense()).response.rect;
                },
                (Rect::NOTHING, Rect::NOTHING),
            );
        h.run();
        assert!(
            near(h.state().0.height(), CHROME_MD),
            "{mode:?}: standard button height should be {CHROME_MD}, got {}",
            h.state().0.height()
        );
        assert!(
            near(h.state().1.height(), CHROME_SM),
            "{mode:?}: dense button height should be {CHROME_SM}, got {}",
            h.state().1.height()
        );
        let rects = painted(&h, mode);
        let want_corner = CornerRadius::same(CONTROL as u8);
        assert!(
            rects.iter().any(|r| r.radius == want_corner),
            "{mode:?}: button should paint {CONTROL}px corners"
        );
        assert!(
            rects.iter().any(|r| r.blur > 0.0),
            "{mode:?}: default button should paint a diffused shadow"
        );
    }
}

#[test]
fn segmented_glides_then_stops_repainting_and_snaps_under_reduced_motion() {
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
                    set_motion_settings(ui.ctx(), settings(reduced));
                    segmented(ui, Segmented::new(&opts, *sel).accessible_name("View"));
                },
                0usize,
            );
        for _ in 0..4 {
            h.step();
        }
        assert!(
            next_frame(&h) > Duration::from_secs(1),
            "idle before switch"
        );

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
                "segmented glide should request repaints mid-transition"
            );
            // Advance past the 215 ms trailing-edge duration + settle tail.
            for _ in 0..8 {
                h.step();
            }
            assert!(
                next_frame(&h) > Duration::from_secs(1),
                "segmented glide must stop repainting once settled"
            );
        }
    }
}

#[test]
fn line_tabs_glide_and_settle_to_zero_idle_repaints() {
    let names = ["Run log", "Problems", "Editor"];
    for reduced in [false, true] {
        let mut h = Harness::builder()
            .with_size(vec2(320.0, 80.0))
            .with_step_dt(0.05)
            .with_max_steps(1)
            .build_ui_state(
                move |ui, open: &mut usize| {
                    theme::apply(ui.ctx(), Mode::Dark);
                    set_motion_settings(ui.ctx(), settings(reduced));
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
                "line_tabs bar must settle to zero idle repaints"
            );
        }
    }
}

#[test]
fn step_row_stays_dense_and_fold_transition_settles() {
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
        "grid row must stay dense ({ROW_GRID}px); got {}",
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
fn popover_uses_panel_radius_diffused_shadow_and_bounded_reveal() {
    let anchor = Rect::from_min_size(pos2(40.0, 20.0), vec2(80.0, 28.0));
    let mut h = Harness::builder()
        .with_size(vec2(360.0, 240.0))
        .with_step_dt(0.05)
        .with_max_steps(1)
        .build_ui_state(
            move |ui, open: &mut bool| {
                theme::apply(ui.ctx(), Mode::Light);
                if *open {
                    Popover::show(ui.ctx(), "pop-reveal-test", anchor, Anchor::Below, |ui| {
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
    let want_corner = CornerRadius::same(PANEL as u8);
    assert!(
        rects.iter().any(|r| r.radius == want_corner),
        "popover should paint {PANEL}px panel corners"
    );
    assert!(
        rects.iter().any(|r| r.blur >= 20.0),
        "popover should paint a wide soft diffused shadow"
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
                    set_motion_settings(ui.ctx(), settings(*reduced));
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
fn pressed_button_does_not_truncate_its_label() {
    let mut h = Harness::builder()
        .with_size(vec2(240.0, 80.0))
        .with_step_dt(0.05)
        .with_max_steps(1)
        .build_ui_state(
            |ui, rect: &mut Rect| {
                theme::apply(ui.ctx(), Mode::Light);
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
        "pressed button must render full non-elided glyphs; got {rendered:?}"
    );
}

#[test]
fn segmented_outer_shadow_is_not_vertically_clipped() {
    let opts = [
        SegmentedOption::new("Grid").keystroke("G"),
        SegmentedOption::new("Chart").keystroke("C"),
    ];
    let mut h = Harness::builder()
        .with_size(vec2(320.0, 100.0))
        .build_ui_state(
            move |ui, rect: &mut Rect| {
                theme::apply(ui.ctx(), Mode::Light);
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
        .expect("segmented control paints a diffused outer shadow");
    assert!(
        shadow.clip.bottom() >= box_rect.bottom() + 3.0,
        "outer shadow clip {:?} must extend vertically below control {:?}",
        shadow.clip,
        box_rect
    );
}

#[test]
fn step_row_draws_cursor_bar_over_focused_wash_and_keeps_pressed_fill() {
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
    h_press.input_mut().events.push(egui::Event::PointerButton {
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
        "pressed step_row must paint neutral active fill"
    );
}

#[test]
fn popover_menu_glides_row_highlight_snaps_on_first_entry_and_resets_on_reopen() {
    let anchor = Rect::from_min_size(pos2(20.0, 12.0), vec2(100.0, 28.0));
    let want_corner = CornerRadius::same(CONTROL as u8);

    struct State {
        open: bool,
        rects: [Rect; 3],
    }

    for mode in [Mode::Light, Mode::Dark] {
        let sem = semantic(mode.is_dark());
        let overlay_rgb = ink(sem.surfaces.overlay);
        let hover_rgb = ink(sem.surfaces.overlay_hover);
        assert_ne!(
            hover_rgb, overlay_rgb,
            "{mode:?}: overlay hover must differ from overlay surface"
        );

        let mut h = Harness::builder()
            .with_size(vec2(360.0, 260.0))
            .with_step_dt(0.05)
            .with_max_steps(1)
            .build_ui_state(
                move |ui, s: &mut State| {
                    theme::apply(ui.ctx(), mode);
                    if s.open {
                        Popover::show_menu(
                            ui.ctx(),
                            "menu-glow-test",
                            anchor,
                            Anchor::Below,
                            |ui| {
                                s.rects[0] =
                                    menu_item(ui, MenuItem::new("Filter rows")).response.rect;
                                s.rects[1] =
                                    menu_item(ui, MenuItem::new("Sort ascending")).response.rect;
                                s.rects[2] =
                                    menu_item(ui, MenuItem::new("Hide column")).response.rect;
                            },
                        );
                    }
                },
                State {
                    open: true,
                    rects: [Rect::NOTHING; 3],
                },
            );
        // Let popover reveal settle.
        for _ in 0..8 {
            h.step();
        }
        let row0 = h.state().rects[0];
        let row2 = h.state().rects[2];
        assert!(
            near(row0.height(), CHROME_MD),
            "{mode:?}: menu_item height should be {CHROME_MD}, got {}",
            row0.height()
        );

        let find_glow = |h: &Harness<'_, State>| {
            painted(h, mode).into_iter().find(|r| {
                r.radius == want_corner
                    && r.fill.a() > 0
                    && !r.is_stroked()
                    && near(r.rect.height(), CHROME_MD)
            })
        };
        assert!(
            find_glow(&h).is_none(),
            "{mode:?}: no menu row highlight should paint before pointer enters"
        );

        // First entry on row 0: snaps immediately to row0.top() and fades in.
        h.input_mut()
            .events
            .push(egui::Event::PointerMoved(row0.center()));
        h.step();
        h.step();
        let glow0 = find_glow(&h).expect("glow visible over row 0");
        assert!(
            near(glow0.rect.top(), row0.top()),
            "{mode:?}: first entry should snap to row 0 top {}, got {}",
            row0.top(),
            glow0.rect.top()
        );
        for _ in 0..5 {
            h.step();
        }
        assert_eq!(
            find_glow(&h).expect("settled glow").fill,
            hover_rgb,
            "{mode:?}: settled glow reaches overlay_hover colour"
        );

        // Move directly to row 2: glides smoothly (intermediate top between row0 and row2) and settles.
        h.input_mut()
            .events
            .push(egui::Event::PointerMoved(row2.center()));
        h.step();
        h.step();
        let mid = find_glow(&h).expect("glow gliding toward row 2");
        assert!(
            mid.rect.top() > row0.top() && mid.rect.top() < row2.top(),
            "{mode:?}: moving between rows should glide smoothly; got top {} (row0={}, row2={})",
            mid.rect.top(),
            row0.top(),
            row2.top()
        );
        for _ in 0..8 {
            h.step();
        }
        let settled = find_glow(&h).expect("glow settled on row 2");
        assert!(near(settled.rect.top(), row2.top()));
        assert!(
            next_frame(&h) > Duration::from_secs(1),
            "{mode:?}: settled menu glow must stop requesting repaints"
        );

        // Close popover, move pointer outside, reopen: zero stale highlight on every
        // single frame during reopen.
        h.state_mut().open = false;
        h.input_mut()
            .events
            .push(egui::Event::PointerMoved(pos2(340.0, 240.0)));
        h.step();
        h.step();
        h.state_mut().open = true;
        for step in 0..8 {
            h.step();
            assert!(
                find_glow(&h).is_none(),
                "{mode:?}: reopened popover must reset row highlight with no stale hover on step {step}"
            );
        }

        // Re-enter directly on row 0: snaps cleanly to row0.top() (not gliding up from row 2).
        h.input_mut()
            .events
            .push(egui::Event::PointerMoved(row0.center()));
        h.step();
        h.step();
        let reentered = find_glow(&h).expect("glow visible after re-entry");
        assert!(
            near(reentered.rect.top(), row0.top()),
            "{mode:?}: first entry after reopen must snap directly to row 0 top {}, got {}",
            row0.top(),
            reentered.rect.top()
        );
    }
}

#[test]
fn vertical_tab_list_uses_28px_rows_6px_concentric_highlight_and_snaps_on_first_entry() {
    let want_corner = CornerRadius::same(CONTROL as u8);
    let mut h = Harness::builder()
        .with_size(vec2(260.0, 160.0))
        .with_step_dt(0.05)
        .with_max_steps(1)
        .build_ui_state(
            |ui, rects: &mut [Rect; 3]| {
                theme::apply(ui.ctx(), Mode::Light);
                ui.spacing_mut().item_spacing.y = 1.0;
                row_highlight_scope(ui, "vtab-test", CONTROL, |ui| {
                    rects[0] = vertical_tab(ui, VerticalTab::new("ranking", "Grid").current(true))
                        .response
                        .rect;
                    rects[1] = vertical_tab(ui, VerticalTab::new("rising", "Chart"))
                        .response
                        .rect;
                    rects[2] = vertical_tab(ui, VerticalTab::new("installs", "Model"))
                        .response
                        .rect;
                });
            },
            [Rect::NOTHING; 3],
        );
    for _ in 0..4 {
        h.step();
    }
    let rects = *h.state();
    for (idx, r) in rects.iter().enumerate() {
        assert!(
            near(r.height(), CHROME_MD),
            "vertical_tab {idx} height should be {CHROME_MD}, got {}",
            r.height()
        );
    }

    let find_glow = |h: &Harness<'_, [Rect; 3]>| {
        painted(h, Mode::Light).into_iter().find(|r| {
            r.radius == want_corner
                && r.fill.a() > 0
                && !r.is_stroked()
                && near(r.rect.height(), CHROME_MD)
        })
    };

    // Hover tab 1, then glide to tab 2.
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(rects[1].center()));
    for _ in 0..6 {
        h.step();
    }
    let glow1 = find_glow(&h).expect("glow on tab 1");
    assert!(near(glow1.rect.top(), rects[1].top()));

    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(rects[2].center()));
    h.step();
    h.step();
    let gliding = find_glow(&h).expect("glow gliding to tab 2");
    assert!(
        gliding.rect.top() > rects[1].top() && gliding.rect.top() < rects[2].top(),
        "vertical tab highlight should glide from tab 1 ({}) to tab 2 ({}), got {}",
        rects[1].top(),
        rects[2].top(),
        gliding.rect.top()
    );
    for _ in 0..8 {
        h.step();
    }
    assert!(near(
        find_glow(&h).expect("settled on tab 2").rect.top(),
        rects[2].top()
    ));
    assert!(
        next_frame(&h) > Duration::from_secs(1),
        "settled vertical tab highlight must stop repainting"
    );

    // Leave the list, wait for fade-out, then re-enter directly on tab 1: must snap, not glide.
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(pos2(250.0, 150.0)));
    for _ in 0..6 {
        h.step();
    }
    assert!(find_glow(&h).is_none());
    assert!(next_frame(&h) > Duration::from_secs(1));

    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(rects[1].center()));
    h.step();
    h.step();
    let snapped = find_glow(&h).expect("glow snapped on tab 1");
    assert!(
        near(snapped.rect.top(), rects[1].top()),
        "first entry after leave must snap to tab 1 ({}), got {}",
        rects[1].top(),
        snapped.rect.top()
    );
}

#[test]
fn row_highlight_glides_across_inter_row_gap_and_prefers_pointer_over_focus() {
    let want_corner = CornerRadius::same(CONTROL as u8);
    struct State {
        rects: [Rect; 3],
        ids: [egui::Id; 3],
    }

    let mut h = Harness::builder()
        .with_size(vec2(260.0, 160.0))
        .with_step_dt(0.05)
        .with_max_steps(1)
        .build_ui_state(
            |ui, s: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                ui.spacing_mut().item_spacing.y = 1.0;
                row_highlight_scope(ui, "gap-focus-test", CONTROL, |ui| {
                    for (idx, (node, act)) in [
                        ("ranking", "Grid"),
                        ("rising", "Chart"),
                        ("installs", "Model"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let r = vertical_tab(ui, VerticalTab::new(node, act)).response;
                        s.rects[idx] = r.rect;
                        s.ids[idx] = r.id;
                    }
                });
            },
            State {
                rects: [Rect::NOTHING; 3],
                ids: [egui::Id::NULL; 3],
            },
        );
    for _ in 0..4 {
        h.step();
    }
    let rects = h.state().rects;
    let focus_id = h.state().ids[2];

    let find_glow = |h: &Harness<'_, State>| {
        painted(h, Mode::Light).into_iter().find(|r| {
            r.radius == want_corner
                && r.fill.a() > 0
                && !r.is_stroked()
                && near(r.rect.height(), CHROME_MD)
        })
    };

    // Hover row 0 until settled, step into the 1 px gap between row 0 and row 1
    // for one frame, then enter row 2: highlight must glide, not teleport.
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(rects[0].center()));
    for _ in 0..6 {
        h.step();
    }
    let gap_y = (rects[0].bottom() + rects[1].top()) / 2.0;
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(pos2(rects[0].center().x, gap_y)));
    h.step();
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(rects[2].center()));
    h.step();
    h.step();
    let mid = find_glow(&h).expect("glow gliding across gap toward row 2");
    assert!(
        mid.rect.top() > rects[0].top() && mid.rect.top() < rects[2].top(),
        "crossing 1 px gap must glide smoothly instead of snapping; got {} (row0={}, row2={})",
        mid.rect.top(),
        rects[0].top(),
        rects[2].top()
    );
    for _ in 0..8 {
        h.step();
    }

    // Give keyboard focus to row 2 (drawn last), then hover row 0 (drawn first):
    // pointer hover must win over keyboard focus regardless of draw order.
    h.ctx.memory_mut(|m| m.request_focus(focus_id));
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(rects[0].center()));
    for _ in 0..8 {
        h.step();
    }
    let over_row0 = find_glow(&h).expect("glow follows pointer hover onto row 0");
    assert!(
        near(over_row0.rect.top(), rects[0].top()),
        "pointer hover on row 0 ({}) must beat keyboard focus on row 2 ({}); got {}",
        rects[0].top(),
        rects[2].top(),
        over_row0.rect.top()
    );
}

#[test]
fn section_run_status_and_text_field_transitions_settle_and_clear_on_blur() {
    // 1. Section: 28 px header, fold chevron + hover settle to zero idle repaints,
    //    and reduced motion snaps on frame 0.
    for reduced in [false, true] {
        let mut h = Harness::builder()
            .with_size(vec2(300.0, 140.0))
            .with_step_dt(0.05)
            .with_max_steps(1)
            .build_ui_state(
                move |ui, s: &mut (bool, Rect)| {
                    theme::apply(ui.ctx(), Mode::Light);
                    set_motion_settings(ui.ctx(), settings(reduced));
                    let r = section(ui, Section::new("Column", s.0).count(4), |ui| {
                        ui.label("body");
                    });
                    s.1 = r.response.rect;
                },
                (false, Rect::NOTHING),
            );
        for _ in 0..4 {
            h.step();
        }
        assert!(near(h.state().1.height(), CHROME_MD));
        assert!(next_frame(&h) > Duration::from_secs(1));

        h.state_mut().0 = true;
        h.step();
        if reduced {
            assert!(next_frame(&h) > Duration::from_secs(1));
        } else {
            assert_eq!(next_frame(&h), Duration::ZERO);
            for _ in 0..8 {
                h.step();
            }
            assert!(next_frame(&h) > Duration::from_secs(1));
        }
    }

    // 2. RunStatus: 28 px height, 6 px hover corners, settles to zero idle repaints.
    for reduced in [false, true] {
        let mut h = Harness::builder()
            .with_size(vec2(320.0, 80.0))
            .with_step_dt(0.05)
            .with_max_steps(1)
            .build_ui_state(
                move |ui, rect: &mut Rect| {
                    theme::apply(ui.ctx(), Mode::Light);
                    set_motion_settings(ui.ctx(), settings(reduced));
                    *rect = run_status(
                        ui,
                        RunStatus::Ran {
                            when: "Ran 22 Nov",
                            age: "3 hours ago",
                            mark: StepMark::Ok,
                        },
                    )
                    .rect;
                },
                Rect::NOTHING,
            );
        for _ in 0..4 {
            h.step();
        }
        let rect = *h.state();
        assert!(near(rect.height(), CHROME_MD));
        h.input_mut()
            .events
            .push(egui::Event::PointerMoved(rect.center()));
        h.step();
        let hover_fill = ink(semantic(false).surfaces.frame_hover);
        if reduced {
            assert!(
                painted(&h, Mode::Light)
                    .iter()
                    .any(|r| r.fill == hover_fill),
                "reduced-motion run_status must snap to full hover fill on frame 0"
            );
            h.step();
            h.step();
            assert!(next_frame(&h) > Duration::from_secs(1));
        } else {
            assert_eq!(next_frame(&h), Duration::ZERO);
            for _ in 0..6 {
                h.step();
            }
            assert!(
                painted(&h, Mode::Light)
                    .iter()
                    .any(|r| r.fill == hover_fill),
                "animated run_status must settle to full hover fill"
            );
            assert!(next_frame(&h) > Duration::from_secs(1));
        }
    }

    // 3. TextField: 28 / 24 px heights, 6 px top corners, hover settles, and
    //    blurring after hover starts cleanly at rest border with zero repaint.
    let sem = semantic(false);
    struct TfState {
        a: String,
        b: String,
        rect_md: Rect,
        rect_sm: Rect,
        id_md: egui::Id,
    }
    let mut h = Harness::builder()
        .with_size(vec2(260.0, 120.0))
        .with_step_dt(0.05)
        .with_max_steps(1)
        .build_ui_state(
            |ui, s: &mut TfState| {
                theme::apply(ui.ctx(), Mode::Light);
                let r1 = text_field(ui, TextField::new(&mut s.a).placeholder("Name"));
                let r2 = text_field(ui, TextField::new(&mut s.b).dense());
                s.rect_md = r1.response.rect;
                s.rect_sm = r2.response.rect;
                s.id_md = r1.response.id;
            },
            TfState {
                a: String::new(),
                b: String::new(),
                rect_md: Rect::NOTHING,
                rect_sm: Rect::NOTHING,
                id_md: egui::Id::NULL,
            },
        );
    for _ in 0..4 {
        h.step();
    }
    assert!(near(h.state().rect_md.height(), CHROME_MD));
    assert!(near(h.state().rect_sm.height(), CHROME_SM));

    let tf_rect = h.state().rect_md;
    let tf_id = h.state().id_md;
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(tf_rect.center()));
    for _ in 0..6 {
        h.step();
    }
    h.ctx.memory_mut(|m| m.request_focus(tf_id));
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(pos2(250.0, 110.0)));
    h.step();
    h.step();
    h.ctx.memory_mut(|m| m.surrender_focus(tf_id));
    h.step();
    h.step();
    assert!(
        next_frame(&h) > Duration::from_secs(1),
        "blurring a previously hovered text field must not animate stale hover state"
    );
    let rest_rule = ink(sem.borders.control);
    let rects = painted(&h, Mode::Light);
    assert!(
        rects
            .iter()
            .any(|r| r.fill == rest_rule && near(r.rect.bottom(), tf_rect.bottom())),
        "blurred text field should immediately show rest control border colour"
    );
}

#[test]
fn toast_skips_fade_repaints_under_reduced_motion() {
    for reduced in [false, true] {
        let mut h = Harness::builder()
            .with_size(vec2(640.0, 200.0))
            .with_step_dt(0.05)
            .with_max_steps(1)
            .build_ui_state(
                move |ui, layer: &mut ToastLayer| {
                    theme::apply(ui.ctx(), Mode::Light);
                    set_motion_settings(ui.ctx(), settings(reduced));
                    layer.tick(ui.input(|i| i.time));
                    layer.show(ui.ctx());
                },
                ToastLayer::new(),
            );
        for _ in 0..4 {
            h.step();
        }
        assert!(next_frame(&h) > Duration::from_secs(1));

        // Push a toast and inspect its very first visible frame (elapsed = 0.0 s < 0.12 s).
        h.state_mut().push(Toast::new(Severity::Info, "Saved"));
        h.step();
        if reduced {
            assert!(
                next_frame(&h) > Duration::from_millis(500),
                "reduced-motion toast must skip fade-in immediate repaints on frame 0; got {:?}",
                next_frame(&h)
            );
        } else {
            assert_eq!(
                next_frame(&h),
                Duration::ZERO,
                "normal-motion toast should request fade-in repaints on frame 0"
            );
            for _ in 0..5 {
                h.step();
            }
            assert!(
                next_frame(&h) > Duration::from_millis(500),
                "normal-motion toast must stop fade-in repaints once settled; got {:?}",
                next_frame(&h)
            );
        }
    }
}

#[test]
fn surfaces_align_with_softened_geometry_and_elevation() {
    let viewport = vec2(900.0, 620.0);

    // 1. Callout fills available_width exactly with 10 px panel corners.
    let mut h_callout = Harness::builder()
        .with_size(vec2(400.0, 140.0))
        .build_ui_state(
            |ui, out: &mut (f32, f32)| {
                theme::apply(ui.ctx(), Mode::Light);
                ui.allocate_ui(vec2(320.0, 120.0), |ui| {
                    out.0 = ui.available_width();
                    out.1 = Callout::new(CalloutTone::Info, "Heads up")
                        .body("Details")
                        .show(ui)
                        .rect
                        .width();
                });
            },
            (0.0, 0.0),
        );
    h_callout.run();
    assert!(
        near(h_callout.state().1, h_callout.state().0),
        "Callout width {} must match available_width {}",
        h_callout.state().1,
        h_callout.state().0
    );
    let callout_rects = painted(&h_callout, Mode::Light);
    assert!(callout_rects
        .iter()
        .any(|r| r.radius == CornerRadius::same(PANEL as u8)));

    // 2. ModalWidth::Sheet matches exact width_for x sheet_height_for with
    //    10 px corners and diffused shadow.
    let want_sheet_w = ModalWidth::Sheet.width_for(&TOKENS, viewport.x);
    let want_sheet_h = ModalWidth::sheet_height_for(&TOKENS, viewport.y);
    let mut h_modal = Harness::builder().with_size(viewport).build_ui(|ui| {
        theme::apply(ui.ctx(), Mode::Dark);
        ModalLayer::show(ui.ctx(), "sheet-soft", &ModalChrome::new().sheet(), |ui| {
            ui.label("Sheet body");
        });
    });
    h_modal.run();
    let modal_rects = painted(&h_modal, Mode::Dark);
    let panel_corner = CornerRadius::same(PANEL as u8);
    assert!(
        modal_rects.iter().any(|r| {
            r.radius == panel_corner
                && r.is_stroked()
                && near(r.outer().width(), want_sheet_w)
                && near(r.outer().height(), want_sheet_h)
        }),
        "sheet modal must match {want_sheet_w}x{want_sheet_h} with 10 px corners"
    );
    assert!(
        modal_rects.iter().any(|r| r.blur >= 30.0),
        "modal must paint a wide diffused shadow"
    );

    // 3. overlay_frame, NotificationLayer, pane_header_with, status_pill, key_chip,
    //    key_tip, ribbon_tabs (open contextual), ribbon_row, and step_mark.
    let mut notifications = NotificationLayer::new();
    notifications.raise(Notification::new(
        NotificationId::new("sync"),
        Severity::Info,
        "Ready",
    ));
    let mut h_all = Harness::builder()
        .with_size(vec2(720.0, 360.0))
        .build_ui_state(
            |ui, s: &mut (NotificationLayer, f32, f32, f32)| {
                theme::apply(ui.ctx(), Mode::Light);
                s.1 = widgets::pane_header_with(ui, Some(&icons::TABLE), "ranking", |_| {})
                    .rect
                    .height();
                widgets::status_pill(ui, &icons::CHECK, "ok", Role::Success);
                let kc = key_chip(ui, "⌘K");
                key_tip(ui, kc.rect, "K");
                let stages = [RibbonTab::new("Shape"), RibbonTab::new("Model")];
                let rt = ribbon_tabs(
                    ui,
                    RibbonTabs::new(&stages, Some(TabPick::Contextual))
                        .contextual(RibbonTab::new("Grid")),
                );
                s.2 = rt.response.rect.height();
                let cmds = [Button::new("Filter").icon(&icons::FILTER)];
                let rr = ribbon_row(ui, RibbonRow::new(&[cmds.as_slice()]));
                s.3 = rr.response.rect.height();
                step_mark(ui, StepMark::Ok, true);
                overlay_frame(ui, &ModalChrome::new().narrow().title("Card"), |ui| {
                    ui.label("Body");
                });
                s.0.show(ui.ctx());
            },
            (notifications, 0.0, 0.0, 0.0),
        );
    h_all.run();
    assert!(near(h_all.state().1, BAND_HEIGHT));
    assert!(near(h_all.state().2, CHROME_MD));
    assert!(near(h_all.state().3, BAND_HEIGHT));

    let all_rects = painted(&h_all, Mode::Light);
    let chip_corner = CornerRadius::same(CHIP as u8);
    let ctrl_corner = CornerRadius::same(CONTROL as u8);
    assert!(
        all_rects
            .iter()
            .any(|r| r.radius == chip_corner && r.blur > 0.0),
        "key_tip must cast a diffused shadow at 5 px chip radius"
    );
    assert!(
        all_rects.iter().any(|r| {
            r.radius
                == CornerRadius {
                    nw: CONTROL as u8 - 1,
                    ne: CONTROL as u8 - 1,
                    sw: 0,
                    se: 0,
                }
        }),
        "open contextual ribbon tab Maritime accent bar must follow rounded inner top corners"
    );
    assert!(all_rects.iter().any(|r| r.radius == panel_corner));
    assert!(all_rects.iter().any(|r| {
        r.radius == ctrl_corner
            || r.radius
                == CornerRadius {
                    nw: CONTROL as u8,
                    ne: CONTROL as u8,
                    sw: 0,
                    se: 0,
                }
    }));
}

#[test]
fn popover_modal_and_banner_skip_fade_in_under_reduced_motion() {
    let expected_overlay_fill = ink(semantic(false).surfaces.overlay);

    // 1. Popover: after egui's sizing pass, full opacity immediately and zero fade repaints.
    let mut h_pop = Harness::builder()
        .with_size(vec2(360.0, 260.0))
        .with_step_dt(0.01)
        .with_max_steps(1)
        .build_ui_state(
            |ui, open: &mut bool| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(ui.ctx(), settings(true));
                let anchor = Rect::from_min_size(pos2(20.0, 20.0), vec2(100.0, 28.0));
                if *open {
                    let _ = Popover::show(ui.ctx(), "rm_pop", anchor, Anchor::Below, |ui| {
                        ui.label("Instant popover");
                    });
                }
            },
            false,
        );
    for _ in 0..4 {
        h_pop.step();
    }
    *h_pop.state_mut() = true;
    // Frame 0 sizes the Area; frame 1 (dt = 10 ms << 120 ms animation_time) is
    // the first visible frame and must already be at full opacity; frame 2
    // (still 20 ms << 120 ms) must be completely idle with zero fade repaints.
    h_pop.step();
    h_pop.step();
    assert!(
        painted(&h_pop, Mode::Light)
            .iter()
            .any(|r| r.fill == expected_overlay_fill),
        "reduced-motion popover must paint at full overlay opacity immediately after sizing"
    );
    h_pop.step();
    assert!(
        next_frame(&h_pop) > Duration::from_secs(1),
        "reduced-motion popover must not request fade-in repaints; got {:?}",
        next_frame(&h_pop)
    );

    // 2. ModalLayer: full card opacity immediately after sizing, zero fade repaints.
    let mut h_modal = Harness::builder()
        .with_size(vec2(640.0, 420.0))
        .with_step_dt(0.01)
        .with_max_steps(1)
        .build_ui_state(
            |ui, open: &mut bool| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(ui.ctx(), settings(true));
                if *open {
                    let _ = meridian_egui::ModalLayer::show(
                        ui.ctx(),
                        "rm_modal",
                        &ModalChrome::new().narrow().title("Confirm"),
                        |ui| {
                            ui.label("Instant modal");
                        },
                    );
                }
            },
            false,
        );
    for _ in 0..4 {
        h_modal.step();
    }
    *h_modal.state_mut() = true;
    h_modal.step();
    h_modal.step();
    assert!(
        painted(&h_modal, Mode::Light)
            .iter()
            .any(|r| r.fill == expected_overlay_fill),
        "reduced-motion modal must paint at full overlay opacity immediately after sizing"
    );
    h_modal.step();
    assert!(
        next_frame(&h_modal) > Duration::from_secs(1),
        "reduced-motion modal must not request fade-in repaints; got {:?}",
        next_frame(&h_modal)
    );

    // 3. NotificationLayer banner: full card opacity immediately after sizing, zero fade repaints.
    let mut h_banner = Harness::builder()
        .with_size(vec2(640.0, 320.0))
        .with_step_dt(0.01)
        .with_max_steps(1)
        .build_ui_state(
            |ui, layer: &mut NotificationLayer| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(ui.ctx(), settings(true));
                layer.show(ui.ctx());
            },
            NotificationLayer::new(),
        );
    for _ in 0..4 {
        h_banner.step();
    }
    h_banner.state_mut().raise(Notification::new(
        NotificationId::new("rm_banner"),
        Severity::Info,
        "Instant banner",
    ));
    h_banner.step();
    h_banner.step();
    assert!(
        painted(&h_banner, Mode::Light)
            .iter()
            .any(|r| r.fill == expected_overlay_fill),
        "reduced-motion banner must paint at full overlay opacity immediately after sizing"
    );
    h_banner.step();
    assert!(
        next_frame(&h_banner) > Duration::from_secs(1),
        "reduced-motion banner must not request fade-in repaints; got {:?}",
        next_frame(&h_banner)
    );
}

#[test]
fn row_highlight_glides_across_separator_instead_of_teleporting() {
    let mut h = Harness::builder()
        .with_size(vec2(260.0, 160.0))
        .with_step_dt(0.03)
        .with_max_steps(1)
        .build_ui_state(
            |ui, state: &mut (Vec<Rect>, Rect)| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(ui.ctx(), settings(false));
                state.0.clear();
                row_highlight_scope(ui, "sep_glide", CONTROL, |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    state
                        .0
                        .push(menu_item(ui, MenuItem::new("Filter")).response.rect);
                    let sep_top = ui.cursor().top();
                    meridian_egui::menu_separator(ui);
                    let sep_bottom = ui.cursor().top();
                    state.1 = Rect::from_x_y_ranges(state.0[0].x_range(), sep_top..=sep_bottom);
                    state
                        .0
                        .push(menu_item(ui, MenuItem::new("Sort")).response.rect);
                });
            },
            (Vec::new(), Rect::NOTHING),
        );
    for _ in 0..4 {
        h.step();
    }
    let row0 = h.state().0[0];
    let sep = h.state().1;
    let row1 = h.state().0[1];
    assert!(
        sep.height() >= 8.0,
        "separator must be tall enough to enter None branch"
    );

    let glow_rect = |h: &Harness<'_, (Vec<Rect>, Rect)>| {
        let hover_rgb = ink(semantic(false).rows.hover_background);
        painted(h, Mode::Light)
            .into_iter()
            .find(|r| {
                r.radius == CornerRadius::same(CONTROL as u8)
                    && r.fill.a() > 0
                    && r.fill.r() <= hover_rgb.r()
                    && near(r.rect.height(), CHROME_MD)
            })
            .map(|r| r.rect)
    };

    // Hover row 0 until settled.
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(row0.center()));
    for _ in 0..8 {
        h.step();
    }
    assert!(near(
        glow_rect(&h).expect("settled glow on row 0").top(),
        row0.top()
    ));

    // Move onto the 9 px menu separator for 2 passes (None branch, alpha still > 0.001).
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(sep.center()));
    h.step();
    h.step();

    // Enter row 1 before the 120 ms fade finishes: must glide through an
    // intermediate y rather than snapping directly to row1.top().
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(row1.center()));
    h.step();
    h.step();
    let mid = glow_rect(&h).expect("gliding glow after crossing separator");
    assert!(
        mid.top() > row0.top() && mid.top() < row1.top(),
        "highlight must glide across separator instead of teleporting; got {} (row0={}, row1={})",
        mid.top(),
        row0.top(),
        row1.top()
    );
}

#[test]
fn segmented_pill_snaps_on_resize_when_selection_is_unchanged() {
    let mut h = Harness::builder()
        .with_size(vec2(360.0, 90.0))
        .with_step_dt(0.03)
        .with_max_steps(1)
        .build_ui_state(
            |ui, state: &mut (f32, Rect)| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(ui.ctx(), settings(false));
                let width = state.0;
                ui.allocate_ui(vec2(width, 60.0), |ui| {
                    let options = [
                        SegmentedOption::new("Summary").keystroke("S"),
                        SegmentedOption::new("Distribution").keystroke("D"),
                    ];
                    let r = segmented(ui, Segmented::new(&options, 1).accessible_name("View"));
                    state.1 = r.response.rect;
                });
            },
            (320.0, Rect::NOTHING),
        );
    for _ in 0..4 {
        h.step();
    }
    let wide_group = h.state().1;

    // Narrow the container while keeping option 1 selected: the pill must snap
    // immediately inside the shrunken track rather than lagging outside it.
    h.state_mut().0 = 150.0;
    h.step();
    let narrow_group = h.state().1;
    assert!(narrow_group.width() < wide_group.width());

    let pill_fill = ink(semantic(false).role(Role::Neutral).background.selected);
    let pill = painted(&h, Mode::Light)
        .into_iter()
        .find(|r| r.fill == pill_fill)
        .expect("selected pill");
    assert!(
        near(pill.rect.right(), narrow_group.right() - 2.0),
        "resized segmented pill must snap to narrow_group.right() - 2 ({}), got {}",
        narrow_group.right() - 2.0,
        pill.rect.right()
    );
    assert!(
        next_frame(&h) > Duration::from_secs(1),
        "resizing with fixed selection must not request glide repaints; got {:?}",
        next_frame(&h)
    );
}
