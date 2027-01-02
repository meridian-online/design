//! Layout, overlay, and motion contracts for the layout, overlay, and counter
//! primitives (`floating_panel`, `splitter`, `scroll_area`, `tooltip`,
//! `hover_card`, and `number_ticker`), plus sentence-case `field_row` labels.

mod common;

use std::time::Duration;

use common::{filled, ink, near, painted};
use egui::accesskit::Role as AccessRole;
use egui::{Key, Rect, Vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use meridian_design::elevation::Elevation;
use meridian_design::radius;
use meridian_design::semantic::semantic;
use meridian_design::spacing::{FLOATING_INSET, PANEL_PADDING};
use meridian_egui::{
    button, floating_panel, hover_card, number_ticker, scroll_area, set_motion_settings, splitter,
    theme, tooltip, widgets, Anchor, Button, FloatingPanel, HoverCard, Mode, MotionSettings,
    NumberTicker, ScrollArea, Splitter, Tooltip,
};

const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];

/// Warm up a fresh `egui::Context` past its initial startup passes so any
/// subsequent `repaint_delay == Duration::ZERO` comes strictly from the widget
/// under test.
fn warm_context(mode: Mode, reduced_motion: bool) -> egui::Context {
    let ctx = egui::Context::default();
    theme::apply(&ctx, mode);
    set_motion_settings(&ctx, MotionSettings { reduced_motion });
    for i in 0..3 {
        let _ = ctx.run_ui(
            egui::RawInput {
                time: Some(-0.1 + f64::from(i) * 0.016),
                ..Default::default()
            },
            |_| {},
        );
    }
    ctx
}

fn min_repaint_delay(full: &egui::FullOutput) -> Duration {
    full.viewport_output
        .values()
        .map(|v| v.repaint_delay)
        .min()
        .unwrap_or(Duration::MAX)
}

// ─── floating_panel ─────────────────────────────────────────────────────────

#[test]
fn floating_panel_uses_sidebar_surface_floating_radius_and_inset_in_both_modes() {
    for mode in MODES {
        let sem = semantic(mode.is_dark());
        let ring = Elevation::FloatingPanel.ring(mode.is_dark()).unwrap();
        let mut harness = Harness::builder()
            .with_size(egui::vec2(320.0, 220.0))
            .build_ui(move |ui| {
                theme::apply(ui.ctx(), mode);
                floating_panel(ui, FloatingPanel::new(), |ui| {
                    ui.label("Recent Protocols");
                });
            });
        harness.run();

        let rects = painted(&harness, mode);
        let panels = filled(&rects, ink(sem.surfaces.sidebar));
        assert!(
            !panels.is_empty(),
            "{mode:?}: floating_panel did not paint sidebar surface"
        );
        let panel = panels[0];
        assert_eq!(
            panel.radius,
            egui::CornerRadius::same(radius::FLOATING_PANEL.round() as u8),
            "{mode:?}: expected FLOATING_PANEL (14px) corner radius"
        );
        assert_eq!(panel.stroke.color, ink(ring), "{mode:?}: surface ring ink");
        assert!(
            near(panel.stroke.width, meridian_design::elevation::SURFACE_RING),
            "{mode:?}: expected 0.5px surface ring"
        );
        let label_rect = harness.get_by_label("Recent Protocols").rect();
        assert!(
            label_rect.left() >= panel.rect.left() + PANEL_PADDING - 1.0,
            "{mode:?}: inner padding missing"
        );
        assert!(
            panel.rect.left() >= FLOATING_INSET - 1.0,
            "{mode:?}: outer floating inset missing"
        );
    }
}

// ─── splitter ───────────────────────────────────────────────────────────────

#[test]
fn splitter_resets_to_default_width_on_double_click_and_resizes_via_keyboard() {
    struct State {
        width: f32,
        reset: bool,
        changed: bool,
    }
    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 160.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(24)
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                ui.horizontal(|ui| {
                    ui.allocate_exact_size(egui::vec2(40.0, 120.0), egui::Sense::hover());
                    let r = splitter(
                        ui,
                        Splitter::new(240.0)
                            .bounds(160.0, 420.0)
                            .accessible_name("Resize sidebar"),
                        &mut state.width,
                    );
                    state.changed |= r.changed;
                    state.reset |= r.reset;
                });
            },
            State {
                width: 320.0,
                reset: false,
                changed: false,
            },
        );
    harness.run();

    // Keyboard right arrow widens the panel while focused.
    harness
        .get_by_role_and_label(AccessRole::Splitter, "Resize sidebar")
        .focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness.state().width > 320.0,
        "ArrowRight should widen focused splitter; got {}",
        harness.state().width
    );
    assert!(harness.state().changed);

    // Double-click resets cleanly back to default_width (240.0).
    {
        let node = harness.get_by_role_and_label(AccessRole::Splitter, "Resize sidebar");
        node.click();
        node.click();
    }
    harness.run();
    assert!(
        near(harness.state().width, 240.0),
        "double-click should reset width to 240.0; got {}",
        harness.state().width
    );
    assert!(harness.state().reset);
}

#[test]
fn splitter_keeps_focus_across_repeated_arrow_presses_between_focusable_panes() {
    struct State {
        width: f32,
        splitter_focused: bool,
    }
    let mut harness = Harness::builder()
        .with_size(egui::vec2(420.0, 160.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                ui.horizontal(|ui| {
                    button(ui, Button::new("Left action"));
                    let r = splitter(
                        ui,
                        Splitter::new(240.0)
                            .bounds(160.0, 420.0)
                            .accessible_name("Resize sidebar"),
                        &mut state.width,
                    );
                    state.splitter_focused = r.response.has_focus();
                    button(ui, Button::new("Right action"));
                });
            },
            State {
                width: 240.0,
                splitter_focused: false,
            },
        );
    harness.run();

    harness
        .get_by_role_and_label(AccessRole::Splitter, "Resize sidebar")
        .focus();
    harness.run();
    assert!(harness.state().splitter_focused);

    // Two consecutive right-arrow presses must keep focus on the splitter
    // (not jump to "Right action") and apply both 16px steps.
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness.state().splitter_focused,
        "first ArrowRight must not move focus off the splitter onto adjacent pane buttons"
    );
    assert!(near(harness.state().width, 256.0));

    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness.state().splitter_focused,
        "second ArrowRight must keep focus on the splitter"
    );
    assert!(near(harness.state().width, 272.0));
}

// ─── scroll_area ────────────────────────────────────────────────────────────

#[test]
fn scroll_area_suppresses_entrance_fade_and_idle_repaints_under_reduced_motion() {
    let ctx = warm_context(Mode::Light, true);

    let run_scroll = |time: f64, hover_pos: Option<egui::Pos2>| {
        let mut events = Vec::new();
        if let Some(p) = hover_pos {
            events.push(egui::Event::PointerMoved(p));
        }
        let mut inner_anim = f32::NAN;
        let mut applied = false;
        let full = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let r = scroll_area(
                        ui,
                        ScrollArea::vertical().id_salt("rm_scroll").max_height(80.0),
                        |ui| {
                            inner_anim = ui.style().animation_time;
                            for i in 0..20 {
                                ui.label(format!("Row {i}"));
                            }
                        },
                    );
                    applied = r.reduced_motion_applied;
                });
            },
        );
        (inner_anim, applied, min_repaint_delay(&full))
    };

    // Mount frame.
    let (observed_anim_time, reduced_applied, _) = run_scroll(0.0, None);
    assert_eq!(
        observed_anim_time, 0.0,
        "scroll_area must zero animation_time under reduced motion so scrollbars never fade over frames"
    );
    assert!(reduced_applied);

    // Hover the scroll area at t = 0.05 (egui settles pointer input over one
    // frame via `context.rs`), then verify 20 ms later — well inside the 120 ms
    // fade window — that no `scroll_area` fade animation is running and no
    // immediate repaints are requested.
    let _ = run_scroll(0.05, Some(egui::pos2(40.0, 40.0)));
    let _ = run_scroll(0.06, None);
    let (_, _, delay_mid) = run_scroll(0.07, None);
    let causes: Vec<String> = ctx
        .repaint_causes()
        .into_iter()
        .map(|c| format!("{c}"))
        .collect();
    assert!(
        !causes.iter().any(|c| c.contains("scroll_area")),
        "reduced-motion scroll_area must not request fade repaints; causes: {causes:?}"
    );
    assert_ne!(
        delay_mid,
        Duration::ZERO,
        "reduced-motion scroll_area must not schedule 0ns entrance-fade frames; causes: {causes:?}"
    );
    let (_, _, delay_idle) = run_scroll(1.0, None);
    assert!(
        ctx.repaint_causes().is_empty(),
        "reduced-motion scroll_area must stay idle; got {:?}",
        ctx.repaint_causes()
    );
    assert!(
        delay_idle > Duration::from_secs(1),
        "reduced-motion scroll_area must stay completely idle; got {delay_idle:?}"
    );
}

// ─── number_ticker ──────────────────────────────────────────────────────────

#[test]
fn number_ticker_snaps_on_reduced_motion_and_stops_repainting_at_settle() {
    // 1) Reduced motion snaps immediately on frame zero with zero repaints.
    let rm_ctx = warm_context(Mode::Light, true);
    let step_ticker = |ctx: &egui::Context, time: f64, value: f64| {
        let mut out_text = String::new();
        let mut out_anim = false;
        let full = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let r = number_ticker(ui, "rows_count", NumberTicker::new(value));
                    out_text = r.text;
                    out_anim = r.animating;
                });
            },
        );
        (out_text, out_anim, min_repaint_delay(&full))
    };

    let (t0, a0, _) = step_ticker(&rm_ctx, 0.0, 1_000.0);
    assert_eq!(t0, "1,000");
    assert!(!a0);

    let (t1, a1, d1) = step_ticker(&rm_ctx, 0.05, 19_028.0);
    assert_eq!(
        t1, "19,028",
        "reduced motion must snap immediately to target"
    );
    assert!(!a1);
    assert!(
        d1 > Duration::from_secs(1),
        "reduced-motion ticker must not request repaints; got {d1:?}"
    );

    // 2) Motion on rolls smoothly over 320 ms and stops requesting repaints at t >= 1.0.
    let ctx = warm_context(Mode::Dark, false);
    let (m0, ma0, _) = step_ticker(&ctx, 0.0, 1_000.0);
    assert_eq!(m0, "1,000");
    assert!(!ma0);

    // Retarget to 19,028 at t = 0.0 -> animating and requesting repaint.
    let (_, ma1, md1) = step_ticker(&ctx, 0.0, 19_028.0);
    assert!(ma1, "ticker should animate on target change");
    assert_eq!(md1, Duration::ZERO);

    // Mid-flight at t = 0.16 (half of 320 ms) -> eased past midpoint, still animating.
    let (m_mid, ma_mid, md_mid) = step_ticker(&ctx, 0.16, 19_028.0);
    assert!(ma_mid);
    assert_eq!(md_mid, Duration::ZERO);
    assert_ne!(m_mid, "1,000");
    assert_ne!(m_mid, "19,028");

    // At t = 0.32 (t >= 1.0) -> settled at target.
    let (m_end, ma_end, _) = step_ticker(&ctx, 0.32, 19_028.0);
    assert_eq!(m_end, "19,028");
    assert!(!ma_end);

    // Subsequent idle frame -> zero repaint causes and idle delay.
    let (m_idle, ma_idle, md_idle) = step_ticker(&ctx, 0.40, 19_028.0);
    assert_eq!(m_idle, "19,028");
    assert!(!ma_idle);
    assert!(
        ctx.repaint_causes().is_empty(),
        "settled ticker must not request repaints"
    );
    assert!(
        md_idle > Duration::from_secs(1),
        "idle ticker must not repaint; got {md_idle:?}"
    );
}

// ─── tooltip and hover_card ─────────────────────────────────────────────────

#[test]
fn hover_card_opens_and_dismisses_on_escape_returning_focus_to_trigger() {
    struct State {
        open: bool,
        dismissed: bool,
        trigger_focused: bool,
    }
    let mut harness = Harness::builder()
        .with_size(egui::vec2(480.0, 260.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                let trigger = button(ui, Button::new("install_count")).response;
                state.trigger_focused = trigger.has_focus();
                let r = hover_card(
                    ui,
                    &trigger,
                    HoverCard::new("install_count")
                        .subtitle("whole number · 19,028 rows")
                        .anchor(Anchor::Below)
                        .delay_ms(0)
                        .open(state.open),
                    |ui| {
                        ui.label("412 missing values (2.2%)");
                    },
                );
                if r.dismissed {
                    state.open = false;
                    state.dismissed = true;
                }
            },
            State {
                open: true,
                dismissed: false,
                trigger_focused: false,
            },
        );
    harness.run();

    // Card content is visible while open.
    harness.get_by_label("412 missing values (2.2%)");

    // Pressing Escape dismisses the hover card and returns focus to the trigger.
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().dismissed, "Escape must dismiss hover_card");
    assert!(!harness.state().open);
    assert!(
        harness
            .query_by_label("412 missing values (2.2%)")
            .is_none(),
        "hover_card content must disappear after Escape"
    );
    assert!(
        harness.state().trigger_focused,
        "Escape must restore focus to the hover_card trigger"
    );
}

#[test]
fn tooltip_shows_on_focus_with_keycap_and_dismisses_on_escape() {
    struct State {
        shown: bool,
        trigger_focused: bool,
        escape_leaked: bool,
    }
    let mut harness = Harness::builder()
        .with_size(egui::vec2(400.0, 200.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let trigger = button(ui, Button::new("Run")).response;
                state.trigger_focused = trigger.has_focus();
                state.shown = tooltip(
                    ui,
                    &trigger,
                    Tooltip::new("Run the Protocol").keystroke("⌘↩").delay_ms(0),
                );
                // Any surrounding layer evaluated after the tooltip must not
                // see an Escape that the tooltip consumed.
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    state.escape_leaked = true;
                }
            },
            State {
                shown: false,
                trigger_focused: false,
                escape_leaked: false,
            },
        );
    harness.run();
    assert!(!harness.state().shown);

    harness
        .get_by_role_and_label(AccessRole::Button, "Run")
        .focus();
    harness.run();
    assert!(
        harness.state().shown,
        "tooltip should show when trigger has focus"
    );
    assert!(harness.state().trigger_focused);
    harness.get_by_role_and_label(AccessRole::Tooltip, "Run the Protocol");
    harness.get_by_label("⌘↩");

    harness.key_press(Key::Escape);
    harness.run();
    assert!(
        !harness.state().shown,
        "Escape must dismiss an open tooltip"
    );
    assert!(
        harness.state().trigger_focused,
        "Escape on a focus-opened tooltip must keep focus on the trigger"
    );
    assert!(
        !harness.state().escape_leaked,
        "Escape dismissed the tooltip and must be consumed so surrounding layers do not close"
    );
}

#[test]
fn tooltip_lets_pointer_clicks_pass_through_to_covered_controls() {
    struct State {
        below_clicked: bool,
        shown: bool,
    }
    let mut harness = Harness::builder()
        .with_size(egui::vec2(400.0, 200.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let trigger = button(ui, Button::new("Run")).response;
                // Place a second button right where the tooltip below "Run" lands.
                let below = button(ui, Button::new("Export"));
                state.below_clicked |= below.clicked;
                state.shown = tooltip(
                    ui,
                    &trigger,
                    Tooltip::new("Run the Protocol").keystroke("⌘↩").delay_ms(0),
                );
            },
            State {
                below_clicked: false,
                shown: false,
            },
        );
    harness.run();

    harness
        .get_by_role_and_label(AccessRole::Button, "Run")
        .focus();
    harness.run();
    assert!(harness.state().shown, "tooltip should be open over Export");

    harness
        .get_by_role_and_label(AccessRole::Button, "Export")
        .click();
    harness.run();
    assert!(
        harness.state().below_clicked,
        "pointer clicks must pass through a tooltip to controls underneath it"
    );
}

#[test]
fn hover_card_uncontrolled_focus_open_dismisses_on_escape_and_restores_focus() {
    struct State {
        open: bool,
        dismissed: bool,
        trigger_focused: bool,
        escape_leaked: bool,
    }
    let mut harness = Harness::builder()
        .with_size(egui::vec2(480.0, 260.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let trigger = button(ui, Button::new("install_count")).response;
                state.trigger_focused = trigger.has_focus();
                let r = hover_card(
                    ui,
                    &trigger,
                    HoverCard::new("install_count").subtitle("whole number"),
                    |ui| {
                        ui.label("Uncontrolled card body");
                    },
                );
                state.open = r.open;
                state.dismissed |= r.dismissed;
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    state.escape_leaked = true;
                }
            },
            State {
                open: false,
                dismissed: false,
                trigger_focused: false,
                escape_leaked: false,
            },
        );
    harness.run();
    assert!(!harness.state().open);

    harness
        .get_by_role_and_label(AccessRole::Button, "install_count")
        .focus();
    harness.run();
    assert!(harness.state().open);
    harness.get_by_label("Uncontrolled card body");

    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().dismissed);
    assert!(!harness.state().open);
    assert!(
        harness.state().trigger_focused,
        "Escape on focus-opened hover_card must restore focus to its trigger"
    );
    assert!(
        !harness.state().escape_leaked,
        "Escape must be consumed by hover_card"
    );
}

#[test]
fn number_ticker_keeps_constant_width_during_upward_and_downward_rolls() {
    let ctx = warm_context(Mode::Light, false);
    let sample = |time: f64, value: f64| -> (f32, bool) {
        let mut width = 0.0;
        let mut anim = false;
        let _ = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let r =
                        number_ticker(ui, "width_roll", NumberTicker::new(value).suffix(" rows"));
                    width = r.response.rect.width();
                    anim = r.animating;
                });
            },
        );
        (width, anim)
    };

    // Start settled at 19,028, then roll downward to 1,204.
    let _ = sample(0.0, 19_028.0);
    let (w_down_0, a0) = sample(0.0, 1_204.0);
    let (w_down_1, a1) = sample(0.08, 1_204.0);
    let (w_down_2, a2) = sample(0.16, 1_204.0);
    let (w_down_3, a3) = sample(0.24, 1_204.0);
    assert!(a0 && a1 && a2 && a3);
    assert!(
        near(w_down_0, w_down_1) && near(w_down_1, w_down_2) && near(w_down_2, w_down_3),
        "width must stay constant during downward roll: {w_down_0}, {w_down_1}, {w_down_2}, {w_down_3}"
    );
    let (_, a_end) = sample(0.35, 1_204.0);
    assert!(!a_end);

    // Now roll upward from 1,204 back to 19,028.
    let (w_up_0, u0) = sample(0.40, 19_028.0);
    let (w_up_1, u1) = sample(0.48, 19_028.0);
    let (w_up_2, u2) = sample(0.56, 19_028.0);
    assert!(u0 && u1 && u2);
    assert!(
        near(w_up_0, w_up_1) && near(w_up_1, w_up_2),
        "width must stay constant during upward roll: {w_up_0}, {w_up_1}, {w_up_2}"
    );
}

#[test]
fn scroll_area_paints_visible_resting_thumb_in_both_modes() {
    for mode in MODES {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(260.0, 140.0))
            .build_ui(move |ui| {
                theme::apply(ui.ctx(), mode);
                scroll_area(
                    ui,
                    ScrollArea::vertical()
                        .id_salt(("resting_thumb", mode))
                        .max_height(80.0),
                    |ui| {
                        for i in 0..25 {
                            ui.label(format!("Row {i}"));
                        }
                    },
                );
            });
        harness.run();
        let rects = painted(&harness, mode);
        // Overflowing scroll area at rest must paint a visible non-transparent thumb.
        let thumb_painted = rects
            .iter()
            .any(|r| r.fill.a() > 0 && r.rect.width() <= 8.0 && r.rect.height() >= 20.0);
        assert!(
            thumb_painted,
            "{mode:?}: overflowing scroll_area must paint a visible quiet thumb at rest"
        );
    }
}

// ─── field_row sentence case ────────────────────────────────────────────────

#[test]
fn field_row_preserves_sentence_case_matching_the_component_sheet() {
    let mut harness = Harness::builder()
        .with_size(Vec2::new(280.0, 120.0))
        .build_ui(|ui| {
            theme::apply(ui.ctx(), Mode::Light);
            widgets::field_row(ui, "Name", "install_count", None, false);
            widgets::field_row(ui, "Missing", "412 of 19,028", None, false);
        });
    harness.run();

    harness.get_by_label("Name");
    harness.get_by_label("Missing");
    assert!(
        harness.query_by_label("NAME").is_none(),
        "field_row must preserve sentence case rather than uppercasing labels"
    );
    let _ = Rect::NOTHING;
}
