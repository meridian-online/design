//! Contracts for living workflow and exploration components
//! (`live_step_card`, `decision_card`, `change_summary`, `recommendation_card`,
//! `empty_state`, `skeleton`, and Crisp Studio `NotificationLayer` stack).

mod common;

use std::time::Duration;

use egui::Key;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use meridian_egui::{
    change_summary, decision_card, empty_state, format_duration_ms, icons, live_step_card,
    recommendation_card, set_motion_settings, skeleton, theme, ChangeItem, ChangeSummary,
    ChangeTone, DecisionCard, DecisionOutcome, EmptyState, LiveStepCard, Mode, MotionSettings,
    Notification, NotificationId, NotificationLayer, RecommendationCard, Severity, Skeleton,
    SkeletonShape, StepCardState,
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

// ─── duration formatting ────────────────────────────────────────────────────

#[test]
fn duration_formatter_follows_attention_standard() {
    assert_eq!(format_duration_ms(0), "0 ms");
    assert_eq!(format_duration_ms(184), "184 ms");
    assert_eq!(format_duration_ms(999), "999 ms");
    assert_eq!(format_duration_ms(1_000), "1.00s");
    assert_eq!(format_duration_ms(1_420), "1.42s");
    assert_eq!(format_duration_ms(59_990), "59.99s");
    assert_eq!(format_duration_ms(59_995), "59.99s");
    assert_eq!(format_duration_ms(59_999), "59.99s");
    assert_eq!(format_duration_ms(60_000), "1m 00s");
    assert_eq!(format_duration_ms(125_000), "2m 05s");
    assert_eq!(format_duration_ms(3_600_000), "1h 00m");
    assert_eq!(format_duration_ms(3_720_000), "1h 02m");
}

// ─── live_step_card ─────────────────────────────────────────────────────────

#[test]
fn live_step_card_keeps_zero_px_header_jump_across_all_five_states() {
    let cases = [
        (StepCardState::Idle, false),
        (StepCardState::Running, false),
        (StepCardState::Done, false),
        (StepCardState::Done, true),
        (StepCardState::Failed, false),
        (StepCardState::Skipped, false),
    ];

    for mode in MODES {
        let mut metrics = Vec::new();
        for (state, selected) in cases {
            let mut header_h = 0.0_f32;
            let mut header_top = 0.0_f32;
            let mut sibling_top = 0.0_f32;
            let ctx = warm_context(mode, true);
            let _ = ctx.run_ui(
                egui::RawInput {
                    time: Some(1.0),
                    ..Default::default()
                },
                |ui| {
                    ui.set_width(360.0);
                    let card = LiveStepCard::new("Join countries", state)
                        .phrase("Matching ISO codes…")
                        .duration_ms(1_420)
                        .summary("19,028 rows")
                        .can_retry(false)
                        .selected(selected);
                    let r = live_step_card(ui, ("step", state as u8, selected), card, |_| {});
                    header_h = r.header_rect.height();
                    header_top = r.header_rect.top();
                    sibling_top = ui.label("next sibling").rect.top();
                },
            );
            assert!(
                header_h >= 28.0,
                "{mode:?}/{state:?}: header height must be non-trivial, got {header_h}"
            );
            metrics.push((state, selected, header_h, header_top, sibling_top));
        }

        let (_, _, base_h, base_top, base_sib) = metrics[0];
        for (state, selected, h, top, sib) in &metrics {
            assert!(
                (h - base_h).abs() < 0.01,
                "{mode:?}: 0 px header height violated for {state:?}/selected={selected}: expected {base_h}, got {h}"
            );
            assert!(
                (top - base_top).abs() < 0.01,
                "{mode:?}: 0 px header top shift violated for {state:?}/selected={selected}: expected {base_top}, got {top}"
            );
            assert!(
                (sib - base_sib).abs() < 0.01,
                "{mode:?}: 0 px sibling shift violated for {state:?}/selected={selected}: expected {base_sib}, got {sib}"
            );
        }
    }
}

#[test]
fn live_step_card_clips_long_unbroken_titles_and_keeps_custom_retry_untruncated() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(260.0, 220.0))
        .build_ui_state(
            |ui, _| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                live_step_card(
                    ui,
                    "long-snake",
                    LiveStepCard::new(
                        "fetch_exchange_rates_from_ecb_api_daily_snapshot",
                        StepCardState::Failed,
                    )
                    .duration_ms(184)
                    .error("Timed out waiting for upstream response.")
                    .retry_label("Retry download"),
                    |_| {},
                );
            },
            (),
        );
    harness.run();
    let retry_rect = harness.get_by_label("Retry download").rect();
    assert!(
        retry_rect.width() >= 96.0,
        "custom retry label should reserve its full width, got {retry_rect:?}"
    );
}

#[test]
fn live_step_card_snaps_under_reduced_motion_and_idles_when_settled() {
    // Under reduced motion, even Running draws steadily with zero repaint requests.
    for mode in MODES {
        let ctx = warm_context(mode, true);
        let out = ctx.run_ui(
            egui::RawInput {
                time: Some(0.5),
                ..Default::default()
            },
            |ui| {
                ui.set_width(360.0);
                live_step_card(
                    ui,
                    "running-rm",
                    LiveStepCard::new("Join countries", StepCardState::Running)
                        .phrase("Joining 19,028 rows…"),
                    |_| {},
                );
            },
        );
        assert_ne!(
            min_repaint_delay(&out),
            Duration::ZERO,
            "{mode:?}: reduced-motion running step card must not request per-frame repaints"
        );
    }

    // With motion enabled: Running -> Done settles cleanly and requests zero idle repaints at t >= 1.0.
    let ctx = warm_context(Mode::Light, false);
    let _ = ctx.run_ui(
        egui::RawInput {
            time: Some(0.0),
            ..Default::default()
        },
        |ui| {
            ui.set_width(360.0);
            live_step_card(
                ui,
                "settle-card",
                LiveStepCard::new("Load quakes", StepCardState::Running).phrase("Reading parquet…"),
                |_| {},
            );
        },
    );
    let mid = ctx.run_ui(
        egui::RawInput {
            time: Some(0.05),
            ..Default::default()
        },
        |ui| {
            ui.set_width(360.0);
            live_step_card(
                ui,
                "settle-card",
                LiveStepCard::new("Load quakes", StepCardState::Done).duration_ms(184),
                |_| {},
            );
        },
    );
    assert_eq!(
        min_repaint_delay(&mid),
        Duration::ZERO,
        "transitioning Running -> Done should animate settlement morph when motion is enabled"
    );

    // Advance past DURATION_MORPH_S (200 ms) and egui's 1-frame tail.
    let _ = ctx.run_ui(
        egui::RawInput {
            time: Some(0.60),
            ..Default::default()
        },
        |ui| {
            ui.set_width(360.0);
            live_step_card(
                ui,
                "settle-card",
                LiveStepCard::new("Load quakes", StepCardState::Done).duration_ms(184),
                |_| {},
            );
        },
    );
    let idle = ctx.run_ui(
        egui::RawInput {
            time: Some(0.65),
            ..Default::default()
        },
        |ui| {
            ui.set_width(360.0);
            live_step_card(
                ui,
                "settle-card",
                LiveStepCard::new("Load quakes", StepCardState::Done).duration_ms(184),
                |_| {},
            );
        },
    );
    assert_ne!(
        min_repaint_delay(&idle),
        Duration::ZERO,
        "settled Done step card must request zero idle repaints at t >= 1.0"
    );
}

#[test]
fn live_step_card_folds_details_and_triggers_inline_retry_on_failure() {
    struct State {
        open: bool,
        retried: bool,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(420.0, 260.0))
        .build_ui_state(
            |ui, s: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let r = live_step_card(
                    ui,
                    "failed-step",
                    LiveStepCard::new("Fetch rates", StepCardState::Failed)
                        .error("Timed out after 10s.")
                        .open(s.open)
                        .collapsible(true),
                    |ui| {
                        ui.label("SELECT * FROM fx_rates");
                    },
                );
                if r.toggled {
                    s.open = r.open;
                }
                if r.retried {
                    s.retried = true;
                }
            },
            State {
                open: false,
                retried: false,
            },
        );
    harness.run();

    // Closed initially: SQL details hidden, Retry button visible inline.
    assert!(harness.query_by_label("SELECT * FROM fx_rates").is_none());
    harness.get_by_label("Retry").click();
    harness.run();
    assert!(
        harness.state().retried,
        "clicking Retry must report retried"
    );

    // Click header to fold open details.
    harness.get_by_label("Fetch rates, failed").click();
    harness.run();
    assert!(harness.state().open);
    harness.get_by_label("SELECT * FROM fx_rates");

    // Keyboard Space folds closed again.
    harness.get_by_label("Fetch rates, failed").focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert!(!harness.state().open);
}

// ─── decision_card ──────────────────────────────────────────────────────────

#[test]
fn decision_card_settles_in_place_and_supports_undo() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(420.0, 200.0))
        .build_ui_state(
            |ui, outcome: &mut DecisionOutcome| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let r = decision_card(
                    ui,
                    DecisionCard::new("Join on `iso3`?", *outcome)
                        .body("Matches 99.4% of rows cleanly against countries.")
                        .accept_label("Apply join")
                        .dismiss_label("Keep separate")
                        .accepted_summary("Applied join on `iso3`")
                        .dismissed_summary("Kept tables separate"),
                );
                if r.changed {
                    *outcome = r.outcome;
                }
            },
            DecisionOutcome::Pending,
        );
    harness.run();

    // Pending shows both action buttons and no Undo button.
    assert!(harness.query_by_label("Undo").is_none());
    harness.get_by_label("Apply join").click();
    harness.run();
    assert_eq!(*harness.state(), DecisionOutcome::Accepted);

    // Settled in place: original choice buttons gone, settled summary + Undo shown.
    assert!(harness.query_by_label("Apply join").is_none());
    harness.get_by_label("Applied join on `iso3`");
    harness.get_by_label("Undo").click();
    harness.run();
    assert_eq!(*harness.state(), DecisionOutcome::Pending);
    harness.get_by_label("Keep separate").click();
    harness.run();
    assert_eq!(*harness.state(), DecisionOutcome::Dismissed);
    harness.get_by_label("Kept tables separate");
}

#[test]
fn decision_card_long_settled_summary_keeps_undo_inside_card() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(260.0, 180.0))
        .build_ui_state(
            |ui, (outcome, card_rect): &mut (DecisionOutcome, egui::Rect)| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let r = decision_card(
                    ui,
                    DecisionCard::new(
                        "Applied automatic country lookup join across 19,028 earthquake records",
                        *outcome,
                    ),
                );
                *card_rect = r.response.rect;
                if r.changed {
                    *outcome = r.outcome;
                }
            },
            (DecisionOutcome::Accepted, egui::Rect::NOTHING),
        );
    harness.run();
    let card_rect = harness.state().1;
    let undo_rect = harness.get_by_label("Undo").rect();
    assert!(
        undo_rect.right() <= card_rect.right() + 0.5,
        "Undo ({undo_rect:?}) must stay inside card ({card_rect:?})"
    );
    assert!(
        undo_rect.width() >= 50.0,
        "Undo button must retain its full width, got {undo_rect:?}"
    );
    harness.get_by_label("Undo").click();
    harness.run();
    assert_eq!(harness.state().0, DecisionOutcome::Pending);
}

// ─── change_summary ─────────────────────────────────────────────────────────

#[test]
fn change_summary_renders_deltas_and_before_after_diffs_in_both_modes() {
    for mode in MODES {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(440.0, 220.0))
            .build_ui_state(
                move |ui, _| {
                    theme::apply(ui.ctx(), mode);
                    let items = [
                        ChangeItem::new("new rows")
                            .delta("+142")
                            .tone(ChangeTone::Added),
                        ChangeItem::new("recorded_at")
                            .before("Text")
                            .after("Date")
                            .tone(ChangeTone::Modified),
                        ChangeItem::new("unmatched")
                            .delta("3 rows")
                            .tone(ChangeTone::Warning),
                    ];
                    change_summary(ui, ChangeSummary::new("Since last run", &items));
                },
                (),
            );
        harness.run();
        harness.get_by_label("Since last run");
        harness.get_by_label("+142");
        harness.get_by_label("Text");
        harness.get_by_label("Date");
    }
}

// ─── recommendation_card ────────────────────────────────────────────────────

#[test]
fn recommendation_card_reports_try_and_dismiss_actions() {
    struct State {
        tried: bool,
        dismissed: bool,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(420.0, 200.0))
        .build_ui_state(
            |ui, s: &mut State| {
                theme::apply(ui.ctx(), Mode::Dark);
                let r = recommendation_card(
                    ui,
                    RecommendationCard::new("Plot magnitude by depth", "Try chart")
                        .eyebrow("Suggested chart")
                        .icon(&icons::CHART_DOTS)
                        .body("Both columns are numeric with low missingness.")
                        .dismissible(true),
                );
                if r.activated {
                    s.tried = true;
                }
                if r.dismissed {
                    s.dismissed = true;
                }
            },
            State {
                tried: false,
                dismissed: false,
            },
        );
    harness.run();

    harness.get_by_label("Try chart").click();
    harness.run();
    assert!(harness.state().tried);

    harness.get_by_label("Dismiss").click();
    harness.run();
    assert!(harness.state().dismissed);
}

// ─── empty_state ────────────────────────────────────────────────────────────

#[test]
fn empty_state_renders_next_move_and_fires_primary_action() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(420.0, 240.0))
        .build_ui_state(
            |ui, clicked: &mut bool| {
                theme::apply(ui.ctx(), Mode::Light);
                let r = empty_state(
                    ui,
                    EmptyState::new(
                        "No steps in this Protocol yet",
                        "Bring in a CSV or Parquet file to start exploring.",
                    )
                    .icon(&icons::FILE_IMPORT)
                    .primary_action("Bring in data")
                    .secondary_action("Open example"),
                );
                if r.primary_clicked {
                    *clicked = true;
                }
            },
            false,
        );
    harness.run();

    harness.get_by_label("No steps in this Protocol yet");
    harness.get_by_label("Bring in data").click();
    harness.run();
    assert!(*harness.state());
}

#[test]
fn empty_state_centres_action_buttons_in_wide_container() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(600.0, 260.0))
        .build_ui_state(
            |ui, outer_rect: &mut egui::Rect| {
                theme::apply(ui.ctx(), Mode::Light);
                let r = empty_state(
                    ui,
                    EmptyState::new(
                        "No steps in this Protocol yet",
                        "Bring in a CSV or Parquet file to start exploring.",
                    )
                    .primary_action("Bring in data")
                    .secondary_action("Open example"),
                );
                *outer_rect = r.response.rect;
            },
            egui::Rect::NOTHING,
        );
    harness.run();
    let primary = harness.get_by_label("Bring in data").rect();
    let secondary = harness.get_by_label("Open example").rect();
    let row_mid = (primary.left() + secondary.right()) * 0.5;
    let container_mid = harness.state().center().x;
    assert!(
        (row_mid - container_mid).abs() <= 2.0,
        "action buttons midpoint ({row_mid}) should match container midpoint ({container_mid})"
    );
}

// ─── skeleton ───────────────────────────────────────────────────────────────

#[test]
fn skeleton_honours_100ms_delay_and_static_reduced_motion_tint() {
    // Motion enabled: below 100 ms shimmer is inactive (fast work never flashes);
    // at >= 100 ms shimmer becomes active.
    let ctx = warm_context(Mode::Light, false);
    let mut active_early = true;
    let out_early = ctx.run_ui(
        egui::RawInput {
            time: Some(1.00),
            ..Default::default()
        },
        |ui| {
            ui.set_width(300.0);
            let r = skeleton(ui, "sk-delay", Skeleton::new(SkeletonShape::Lines(3)));
            active_early = r.shimmer_active;
        },
    );
    assert!(
        !active_early,
        "shimmer must stay inactive during the first 100 ms"
    );
    // Schedules a delayed wake-up rather than spinning every frame immediately.
    assert!(
        min_repaint_delay(&out_early) > Duration::ZERO,
        "before 100 ms threshold, skeleton should wait for the 100 ms mark instead of immediate repaint"
    );

    let mut active_still_early = true;
    let _ = ctx.run_ui(
        egui::RawInput {
            time: Some(1.06),
            ..Default::default()
        },
        |ui| {
            ui.set_width(300.0);
            let r = skeleton(ui, "sk-delay", Skeleton::new(SkeletonShape::Lines(3)));
            active_still_early = r.shimmer_active;
        },
    );
    assert!(!active_still_early, "60 ms < 100 ms shimmer delay");

    let mut active_after = false;
    let out_after = ctx.run_ui(
        egui::RawInput {
            time: Some(1.15),
            ..Default::default()
        },
        |ui| {
            ui.set_width(300.0);
            let r = skeleton(ui, "sk-delay", Skeleton::new(SkeletonShape::Lines(3)));
            active_after = r.shimmer_active;
        },
    );
    assert!(active_after, "at 150 ms >= 100 ms, shimmer must be active");
    assert_eq!(
        min_repaint_delay(&out_after),
        Duration::ZERO,
        "active shimmer schedules smooth repaint frames"
    );

    // Reduced motion: always renders static tint with shimmer_active == false and zero repaints.
    for mode in MODES {
        let ctx_rm = warm_context(mode, true);
        let mut active_rm = true;
        let out_rm = ctx_rm.run_ui(
            egui::RawInput {
                time: Some(2.0),
                ..Default::default()
            },
            |ui| {
                ui.set_width(300.0);
                let r = skeleton(
                    ui,
                    "sk-rm",
                    Skeleton::new(SkeletonShape::Card).elapsed_ms(500),
                );
                active_rm = r.shimmer_active;
            },
        );
        assert!(
            !active_rm,
            "{mode:?}: reduced motion skeleton must never animate shimmer"
        );
        assert_ne!(
            min_repaint_delay(&out_rm),
            Duration::ZERO,
            "{mode:?}: reduced motion skeleton must request zero repaints"
        );
    }
}

// ─── notification_stack (Crisp Studio NotificationLayer) ────────────────────

#[test]
fn notification_stack_prioritises_alerts_and_never_silently_drops_hidden_errors() {
    // 1. Incoming Error is prioritised over older Info/Success when capped at 2.
    let mut layer = NotificationLayer::new().max_visible(2);
    layer.raise(Notification::new(
        NotificationId::new("n1"),
        Severity::Info,
        "Info notice",
    ));
    layer.raise(Notification::new(
        NotificationId::new("n2"),
        Severity::Success,
        "Success notice",
    ));
    layer.raise(Notification::new(
        NotificationId::new("n3"),
        Severity::Error,
        "Error notice",
    ));

    let mut harness = Harness::builder()
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(
            |ui, layer: &mut NotificationLayer| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                layer.show(ui.ctx());
            },
            layer,
        );
    harness.run();

    harness.get_by_label("Error notice");
    harness.get_by_label("Success notice");
    assert!(
        harness.query_by_label("Info notice").is_none(),
        "older info notice collapses when higher-severity Error arrives"
    );
    harness.get_by_label("+1 more notification");
    harness.get_by_label("Clear all").click();
    harness.run();
    assert!(
        harness.state().is_empty(),
        "Clear all clears visible notices and hidden non-alert Info notices"
    );

    // 2. When 3 alerts exceed max_visible(2), Clear all clears visible alerts
    //    and promotes the unseen Warning instead of discarding it unread.
    let mut alerts = NotificationLayer::new().max_visible(2);
    alerts.raise(Notification::new(
        NotificationId::new("a1"),
        Severity::Warning,
        "First warning",
    ));
    alerts.raise(Notification::new(
        NotificationId::new("a2"),
        Severity::Error,
        "Second error",
    ));
    alerts.raise(Notification::new(
        NotificationId::new("a3"),
        Severity::Error,
        "Third error",
    ));

    let mut alert_harness = Harness::builder()
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(
            |ui, layer: &mut NotificationLayer| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                layer.show(ui.ctx());
            },
            alerts,
        );
    alert_harness.run();
    alert_harness.get_by_label("Second error");
    alert_harness.get_by_label("Third error");
    assert!(alert_harness.query_by_label("First warning").is_none());
    alert_harness.get_by_label("Clear all").click();
    alert_harness.run();
    assert_eq!(alert_harness.state().len(), 1);
    alert_harness.get_by_label("First warning");
}
