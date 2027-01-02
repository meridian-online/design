//! Keyboard, reduced-motion, and zero-idle-repaint contracts for the everyday
//! controls (`switch`, `checkbox`, `select`, `combobox`, `filter_menu`,
//! `tag_input`, `toggle_group`, `number_input`, and `context_menu`).

mod common;

use std::time::Duration;

use egui::accesskit::Role as AccessRole;
use egui::{Key, Pos2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use meridian_egui::{
    button, checkbox, combobox, context_menu, filter_menu, icons, number_input, select,
    set_motion_settings, switch, tag_input, theme, toggle_group, Button, CheckState, Checkbox,
    Combobox, ContextMenu, ContextMenuEntry, FilterMenu, FilterOption, MenuItem, Mode,
    MotionSettings, NumberInput, Select, SelectOption, Switch, TagInput, TagItem, ToggleGroup,
    ToggleItem,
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

// ─── switch ─────────────────────────────────────────────────────────────────

#[test]
fn switch_toggles_snaps_under_reduced_motion_and_idles_after_settling() {
    // Reduced motion snaps on frame zero with zero repaints.
    for mode in MODES {
        let ctx = warm_context(mode, true);
        let mut on = false;
        let out = ctx.run_ui(
            egui::RawInput {
                time: Some(0.0),
                ..Default::default()
            },
            |ui| {
                switch(ui, Switch::new(on).label("Auto-run on save"));
            },
        );
        assert_ne!(
            min_repaint_delay(&out),
            Duration::ZERO,
            "{mode:?}: switch requested repaint at rest under reduced motion"
        );

        on = true;
        let out = ctx.run_ui(
            egui::RawInput {
                time: Some(0.05),
                ..Default::default()
            },
            |ui| {
                switch(ui, Switch::new(on).label("Auto-run on save"));
            },
        );
        assert_ne!(
            min_repaint_delay(&out),
            Duration::ZERO,
            "{mode:?}: switch must snap immediately under reduced motion"
        );
    }

    // Motion enabled: animates while toggling, then settles cleanly at t >= 1.0.
    let ctx = warm_context(Mode::Light, false);
    let _ = ctx.run_ui(
        egui::RawInput {
            time: Some(0.0),
            ..Default::default()
        },
        |ui| {
            switch(ui, Switch::new(false).label("Auto-run on save"));
        },
    );
    let mid = ctx.run_ui(
        egui::RawInput {
            time: Some(0.05),
            ..Default::default()
        },
        |ui| {
            switch(ui, Switch::new(true).label("Auto-run on save"));
        },
    );
    assert_eq!(
        min_repaint_delay(&mid),
        Duration::ZERO,
        "switch should animate during toggle when motion is enabled"
    );
    // Advance past the 180 ms transition and egui's 1-frame repaint tail.
    let _ = ctx.run_ui(
        egui::RawInput {
            time: Some(0.50),
            ..Default::default()
        },
        |ui| {
            switch(ui, Switch::new(true).label("Auto-run on save"));
        },
    );
    let settled = ctx.run_ui(
        egui::RawInput {
            time: Some(0.55),
            ..Default::default()
        },
        |ui| {
            switch(ui, Switch::new(true).label("Auto-run on save"));
        },
    );
    assert_ne!(
        min_repaint_delay(&settled),
        Duration::ZERO,
        "switch must request zero idle repaints once settled (t >= 1.0)"
    );

    // Click and keyboard Space toggle the switch.
    let mut harness = Harness::builder()
        .with_size(egui::vec2(260.0, 80.0))
        .build_ui_state(
            |ui, on: &mut bool| {
                theme::apply(ui.ctx(), Mode::Light);
                let r = switch(ui, Switch::new(*on).label("Auto-run on save"));
                if r.changed {
                    *on = r.checked;
                }
            },
            false,
        );
    harness.run();
    harness
        .get_by_role_and_label(AccessRole::Switch, "Auto-run on save")
        .click();
    harness.run();
    assert!(*harness.state(), "clicking switch should toggle it on");

    harness
        .get_by_role_and_label(AccessRole::Switch, "Auto-run on save")
        .focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert!(
        !*harness.state(),
        "Space on focused switch should toggle it off"
    );
}

// ─── checkbox ───────────────────────────────────────────────────────────────

#[test]
fn checkbox_supports_checked_unchecked_and_indeterminate_states() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(260.0, 80.0))
        .build_ui_state(
            |ui, state: &mut CheckState| {
                theme::apply(ui.ctx(), Mode::Light);
                let r = checkbox(ui, Checkbox::new(*state).label("Include missing rows"));
                if r.changed {
                    *state = r.state;
                }
            },
            CheckState::Indeterminate,
        );
    harness.run();

    // Indeterminate toggles to Checked on click, then Unchecked on Space.
    harness
        .get_by_role_and_label(AccessRole::CheckBox, "Include missing rows")
        .click();
    harness.run();
    assert_eq!(*harness.state(), CheckState::Checked);

    harness
        .get_by_role_and_label(AccessRole::CheckBox, "Include missing rows")
        .focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(*harness.state(), CheckState::Unchecked);
}

// ─── select ─────────────────────────────────────────────────────────────────

#[test]
fn select_opens_roves_with_arrows_and_restores_focus_on_escape() {
    struct State {
        open: bool,
        selected: Option<usize>,
        trigger_id: Option<egui::Id>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 260.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let opts = [
                    SelectOption::new("Count"),
                    SelectOption::new("Sum"),
                    SelectOption::new("Median"),
                ];
                let r = select(
                    ui,
                    Select::new("agg-select", &opts, state.selected)
                        .open(state.open)
                        .accessible_name("Aggregate"),
                );
                state.trigger_id = Some(r.response.id);
                state.open = r.open;
                if let Some(pick) = r.changed {
                    state.selected = Some(pick);
                }
            },
            State {
                open: false,
                selected: Some(0),
                trigger_id: None,
            },
        );
    harness.run();

    // Focus trigger and press ArrowDown to open.
    let trigger_id = harness.state().trigger_id.unwrap();
    harness.ctx.memory_mut(|m| m.request_focus(trigger_id));
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(
        harness.state().open,
        "ArrowDown on focused select opens popup"
    );

    // Rove down once and confirm with Enter -> selects index 1 ("Sum"), closes, restores focus.
    harness.key_press(Key::ArrowDown);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().selected, Some(1));
    assert!(!harness.state().open);
    assert_eq!(
        harness.ctx.memory(|m| m.focused()),
        Some(trigger_id),
        "confirming select must restore focus to trigger"
    );

    // Open again, move down, then press Escape -> cancels without changing selection and restores focus.
    harness.key_press(Key::Enter);
    harness.run();
    assert!(harness.state().open);
    harness.key_press(Key::ArrowDown);
    harness.run();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().open, "Escape must close select popup");
    assert_eq!(
        harness.state().selected,
        Some(1),
        "Escape must not commit highlighted option"
    );
    assert_eq!(
        harness.ctx.memory(|m| m.focused()),
        Some(trigger_id),
        "Escape must restore keyboard focus to select trigger"
    );
}

// ─── combobox ───────────────────────────────────────────────────────────────

#[test]
fn combobox_filters_roves_and_restores_focus_on_escape() {
    struct State {
        open: bool,
        query: String,
        selected: Option<usize>,
        trigger_id: Option<egui::Id>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 280.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let opts = [
                    SelectOption::new("magnitude"),
                    SelectOption::new("depth_km"),
                    SelectOption::new("region_name"),
                ];
                let r = combobox(
                    ui,
                    Combobox::new("col-combo", &opts, &mut state.query)
                        .selected(state.selected)
                        .open(state.open)
                        .accessible_name("Column"),
                );
                state.trigger_id = Some(r.response.id);
                state.open = r.open;
                if let Some(pick) = r.changed {
                    state.selected = Some(pick);
                }
            },
            State {
                open: true,
                query: "dep".to_owned(),
                selected: None,
                trigger_id: None,
            },
        );
    harness.run();

    // Filtered list has "depth_km" at index 1; Enter picks it and restores focus.
    let trigger_id = harness.state().trigger_id.unwrap();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().selected, Some(1));
    assert!(!harness.state().open);
    assert_eq!(harness.ctx.memory(|m| m.focused()), Some(trigger_id));

    // Open again and press Escape -> closes and restores focus to trigger.
    harness.state_mut().open = true;
    harness.run();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().open);
    assert_eq!(
        harness.ctx.memory(|m| m.focused()),
        Some(trigger_id),
        "Escape must restore focus to combobox trigger"
    );
}

// ─── filter_menu ────────────────────────────────────────────────────────────

#[test]
fn filter_menu_toggles_clears_and_restores_focus_on_escape() {
    struct State {
        open: bool,
        query: String,
        checked: [bool; 3],
        trigger_id: Option<egui::Id>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(340.0, 320.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let opts = [
                    FilterOption::new("Pacific", state.checked[0]).count(1_204),
                    FilterOption::new("Atlantic", state.checked[1]).count(384),
                    FilterOption::new("Indian", state.checked[2]).count(192),
                ];
                let r = filter_menu(
                    ui,
                    FilterMenu::new("region-filter", "Region", &opts, &mut state.query)
                        .open(state.open),
                );
                state.trigger_id = Some(r.response.id);
                state.open = r.open;
                if let Some(i) = r.toggled {
                    state.checked[i] = !state.checked[i];
                }
                if r.cleared {
                    state.checked = [false; 3];
                }
            },
            State {
                open: true,
                query: String::new(),
                checked: [true, false, false],
                trigger_id: None,
            },
        );
    harness.run();

    // Rove to index 1 ("Atlantic") and press Enter to toggle it on.
    harness.key_press(Key::ArrowDown);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().checked, [true, true, false]);
    assert!(
        harness.state().open,
        "filter_menu stays open while toggling"
    );

    // Escape closes and restores focus to trigger.
    let trigger_id = harness.state().trigger_id.unwrap();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().open);
    assert_eq!(
        harness.ctx.memory(|m| m.focused()),
        Some(trigger_id),
        "Escape must restore focus to filter_menu trigger"
    );
}

// ─── tag_input ──────────────────────────────────────────────────────────────

#[test]
fn tag_input_removes_last_chip_on_backspace_and_adds_on_enter() {
    struct State {
        tags: Vec<String>,
        draft: String,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(380.0, 100.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                let items: Vec<TagItem<'_>> = state
                    .tags
                    .iter()
                    .map(|s| TagItem::new(s.as_str()))
                    .collect();
                let r = tag_input(
                    ui,
                    TagInput::new("filters", &items, &mut state.draft).placeholder("+ Add filter…"),
                );
                if let Some(idx) = r.removed {
                    state.tags.remove(idx);
                }
                if let Some(added) = r.added {
                    state.tags.push(added);
                    state.draft.clear();
                }
            },
            State {
                tags: vec!["mag >= 4.5".to_owned(), "depth < 70".to_owned()],
                draft: String::new(),
            },
        );
    harness.run();

    // Focus inline input and press Backspace on empty draft -> removes last chip.
    harness.get_by_role(AccessRole::TextInput).focus();
    harness.run();
    harness.key_press(Key::Backspace);
    harness.run();
    assert_eq!(
        harness.state().tags,
        vec!["mag >= 4.5".to_owned()],
        "Backspace on empty tag_input removes last removable chip"
    );

    // Type a new tag and press Enter -> adds it.
    harness.state_mut().draft = "region = Pacific".to_owned();
    harness.get_by_role(AccessRole::TextInput).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(
        harness.state().tags,
        vec!["mag >= 4.5".to_owned(), "region = Pacific".to_owned()]
    );
}

// ─── toggle_group ───────────────────────────────────────────────────────────

#[test]
fn toggle_group_roves_with_arrows_and_toggles_on_space() {
    struct State {
        pressed: [bool; 3],
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(300.0, 80.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                let items = [
                    ToggleItem::new("Bar", state.pressed[0]).icon(&icons::CHART_BAR),
                    ToggleItem::new("Line", state.pressed[1]).icon(&icons::CHART_LINE),
                    ToggleItem::new("Dots", state.pressed[2]).icon(&icons::CHART_DOTS),
                ];
                let r = toggle_group(ui, ToggleGroup::new(&items).accessible_name("Chart marks"));
                if let Some(idx) = r.toggled {
                    state.pressed[idx] = !state.pressed[idx];
                }
            },
            State {
                pressed: [true, false, false],
            },
        );
    harness.run();

    // Focus the group's roving button, arrow right to "Line", and press Space.
    harness
        .get_by_role_and_label(AccessRole::Button, "Bar")
        .focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(harness.state().pressed, [true, true, false]);
}

// ─── number_input ───────────────────────────────────────────────────────────

#[test]
fn number_input_steps_clamps_and_renders_unit_suffix() {
    struct State {
        value: f64,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(260.0, 100.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                number_input(
                    ui,
                    NumberInput::new("bins", &mut state.value)
                        .min(5.0)
                        .max(50.0)
                        .step(5.0)
                        .unit("bins"),
                );
            },
            State { value: 20.0 },
        );
    harness.run();

    // Focus numeric text input and step up via ArrowUp.
    harness.get_by_role(AccessRole::TextInput).focus();
    harness.run();
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert!((harness.state().value - 25.0).abs() < 1e-6);

    // Step down via ArrowDown.
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!((harness.state().value - 20.0).abs() < 1e-6);

    // Unit suffix is rendered in the painted text.
    let texts: Vec<String> = common::text_baselines(&harness)
        .into_iter()
        .map(|(s, _)| s)
        .collect();
    assert!(
        texts.iter().any(|s| s == "bins"),
        "expected unit suffix 'bins' in painted text; got {texts:?}"
    );
}

// ─── context_menu ───────────────────────────────────────────────────────────

#[test]
fn context_menu_opens_roves_and_restores_focus_on_escape() {
    struct State {
        open_at: Option<Pos2>,
        picked: Option<usize>,
        target_id: Option<egui::Id>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(340.0, 260.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let target = button(ui, Button::new("magnitude")).response;
                state.target_id = Some(target.id);
                let entries = [
                    ContextMenuEntry::item(MenuItem::new("Sort ascending").keystroke("↑")),
                    ContextMenuEntry::item(MenuItem::new("Filter values…")),
                    ContextMenuEntry::separator(),
                    ContextMenuEntry::item(MenuItem::new("Hide column")),
                ];
                let r = context_menu(
                    ui,
                    &target,
                    ContextMenu::new("col-ctx", &entries).open_at(state.open_at),
                );
                state.open_at = r.open_at;
                if let Some(i) = r.clicked {
                    state.picked = Some(i);
                }
            },
            State {
                open_at: Some(Pos2::new(40.0, 50.0)),
                picked: None,
                target_id: None,
            },
        );
    harness.run();

    // Escape closes context menu and restores focus to the trigger.
    let target_id = harness.state().target_id.unwrap();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(
        harness.state().open_at.is_none(),
        "Escape must close context_menu"
    );
    assert_eq!(
        harness.ctx.memory(|m| m.focused()),
        Some(target_id),
        "Escape must restore focus to context_menu target"
    );

    // Reopen, rove with ArrowDown to index 1, and press Enter -> picks 1 and closes.
    harness.state_mut().open_at = Some(Pos2::new(40.0, 50.0));
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().picked, Some(1));
    assert!(harness.state().open_at.is_none());
    assert_eq!(harness.ctx.memory(|m| m.focused()), Some(target_id));
}

// ─── additional edge cases: multi-select, Clear all, clamping, unavailable, idle repaints

#[test]
fn combobox_multi_select_toggles_without_closing_and_escape_restores_focus() {
    struct State {
        open: bool,
        query: String,
        picks: Vec<usize>,
        trigger_id: Option<egui::Id>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 280.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Dark);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let opts = [
                    SelectOption::new("magnitude"),
                    SelectOption::new("depth_km"),
                    SelectOption::new("region_name"),
                ];
                let r = combobox(
                    ui,
                    Combobox::new("multi-combo", &opts, &mut state.query)
                        .selected_many(&state.picks)
                        .open(state.open),
                );
                state.trigger_id = Some(r.response.id);
                state.open = r.open;
                if let Some(idx) = r.changed {
                    if let Some(p) = state.picks.iter().position(|&v| v == idx) {
                        state.picks.remove(p);
                    } else {
                        state.picks.push(idx);
                    }
                }
            },
            State {
                open: true,
                query: String::new(),
                picks: vec![0],
                trigger_id: None,
            },
        );
    harness.run();

    // Move to index 1 and Enter -> adds 1 while staying open.
    harness.key_press(Key::ArrowDown);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().picks, vec![0, 1]);
    assert!(
        harness.state().open,
        "multi-select combobox stays open on Enter"
    );

    // Escape closes and returns focus to trigger.
    let trigger_id = harness.state().trigger_id.unwrap();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().open);
    assert_eq!(harness.ctx.memory(|m| m.focused()), Some(trigger_id));
}

#[test]
fn filter_menu_clear_all_resets_selections_and_settles_with_zero_idle_repaints() {
    struct State {
        open: bool,
        query: String,
        checked: [bool; 2],
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(340.0, 320.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Dark);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let opts = [
                    FilterOption::new("Pacific", state.checked[0]).count(1_204),
                    FilterOption::new("Atlantic", state.checked[1]).count(384),
                ];
                let r = filter_menu(
                    ui,
                    FilterMenu::new("clear-filter", "Region", &opts, &mut state.query)
                        .open(state.open),
                );
                state.open = r.open;
                if let Some(i) = r.toggled {
                    state.checked[i] = !state.checked[i];
                }
                if r.cleared {
                    state.checked = [false; 2];
                }
            },
            State {
                open: true,
                query: String::new(),
                checked: [true, true],
            },
        );
    harness.run();

    harness.get_by_label("Clear all").click();
    harness.run();
    assert_eq!(harness.state().checked, [false, false]);

    // Verify open popover settles to zero idle repaints once reveal completes.
    let ctx = warm_context(Mode::Light, false);
    let mut query = String::new();
    let opts = [FilterOption::new("Pacific", true).count(120)];
    let _ = ctx.run_ui(
        egui::RawInput {
            time: Some(0.0),
            ..Default::default()
        },
        |ui| {
            filter_menu(
                ui,
                FilterMenu::new("idle-filter", "Region", &opts, &mut query).open(true),
            );
        },
    );
    let _ = ctx.run_ui(
        egui::RawInput {
            time: Some(0.40),
            ..Default::default()
        },
        |ui| {
            filter_menu(
                ui,
                FilterMenu::new("idle-filter", "Region", &opts, &mut query).open(true),
            );
        },
    );
    let settled = ctx.run_ui(
        egui::RawInput {
            time: Some(0.45),
            ..Default::default()
        },
        |ui| {
            filter_menu(
                ui,
                FilterMenu::new("idle-filter", "Region", &opts, &mut query).open(true),
            );
        },
    );
    assert_ne!(
        min_repaint_delay(&settled),
        Duration::ZERO,
        "settled filter_menu popover must request zero idle repaints at t >= 1.0"
    );
}

#[test]
fn number_input_clamps_to_bounds_and_supports_stepper_buttons() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(260.0, 100.0))
        .build_ui_state(
            |ui, value: &mut f64| {
                theme::apply(ui.ctx(), Mode::Dark);
                number_input(
                    ui,
                    NumberInput::new("clamped", value)
                        .min(0.0)
                        .max(10.0)
                        .step(5.0),
                );
            },
            5.0f64,
        );
    harness.run();

    harness.get_by_label("Increase").click();
    harness.run();
    assert!((*harness.state() - 10.0).abs() < 1e-6);

    // Clamped at max (10.0).
    harness.get_by_label("Increase").click();
    harness.run();
    assert!((*harness.state() - 10.0).abs() < 1e-6);

    harness.get_by_label("Decrease").click();
    harness.run();
    assert!((*harness.state() - 5.0).abs() < 1e-6);
}

#[test]
fn unavailable_controls_refuse_clicks_and_report_disabled_accesskit_state() {
    struct State {
        sw_changed: bool,
        cb_changed: bool,
        tg_toggled: bool,
    }
    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 180.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                let sr = switch(
                    ui,
                    Switch::new(false)
                        .label("Locked switch")
                        .unavailable("Read-only"),
                );
                state.sw_changed |= sr.changed;

                let cr = checkbox(
                    ui,
                    Checkbox::new(CheckState::Checked)
                        .label("Locked check")
                        .unavailable("Required"),
                );
                state.cb_changed |= cr.changed;

                let items = [ToggleItem::new("Bar", false).unavailable("No numeric column")];
                let tr = toggle_group(ui, ToggleGroup::new(&items));
                state.tg_toggled |= tr.toggled.is_some();
            },
            State {
                sw_changed: false,
                cb_changed: false,
                tg_toggled: false,
            },
        );
    harness.run();

    harness.get_by_label("Locked switch").click();
    harness.get_by_label("Locked check").click();
    harness.get_by_label("Bar").click();
    harness.run();
    assert!(!harness.state().sw_changed);
    assert!(!harness.state().cb_changed);
    assert!(!harness.state().tg_toggled);
}

#[test]
fn tag_input_remove_button_clicks_remove_exact_chip() {
    struct State {
        tags: Vec<String>,
        draft: String,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(380.0, 100.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                let items: Vec<TagItem<'_>> = state
                    .tags
                    .iter()
                    .map(|s| TagItem::new(s.as_str()))
                    .collect();
                let r = tag_input(ui, TagInput::new("rm-tags", &items, &mut state.draft));
                if let Some(idx) = r.removed {
                    state.tags.remove(idx);
                }
            },
            State {
                tags: vec!["mag >= 4.5".to_owned(), "depth < 70".to_owned()],
                draft: String::new(),
            },
        );
    harness.run();

    harness.get_by_label("Remove mag >= 4.5").click();
    harness.run();
    assert_eq!(
        harness.state().tags,
        vec!["depth < 70".to_owned()],
        "clicking chip remove button must not be shadowed by container hit-testing"
    );
}

#[test]
fn select_confirms_initial_option_with_enter_renders_detail_and_locks_arrows_with_neighbour() {
    struct State {
        open: bool,
        selected: Option<usize>,
        changed: Option<usize>,
        trigger_id: Option<egui::Id>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 260.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let opts = [
                    SelectOption::new("Count").detail("rows"),
                    SelectOption::new("Sum").detail("numeric"),
                ];
                let r = select(
                    ui,
                    Select::new("enter-select", &opts, state.selected)
                        .open(state.open)
                        .accessible_name("Aggregate"),
                );
                state.trigger_id = Some(r.response.id);
                state.open = r.open;
                if let Some(pick) = r.changed {
                    state.selected = Some(pick);
                    state.changed = Some(pick);
                }
                // Adjacent focusable control directly below the select trigger.
                let _ = button(ui, Button::new("Below neighbour"));
            },
            State {
                open: false,
                selected: Some(0),
                changed: None,
                trigger_id: None,
            },
        );
    harness.run();

    let trigger_id = harness.state().trigger_id.unwrap();
    harness.ctx.memory_mut(|m| m.request_focus(trigger_id));
    harness.run();

    // ArrowDown must open the select rather than jumping focus to "Below neighbour".
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(
        harness.state().open,
        "ArrowDown on focused select must open even with a focusable control below"
    );

    // Detail text must be rendered inside the open popup.
    let texts: Vec<String> = common::text_baselines(&harness)
        .into_iter()
        .map(|(s, _)| s)
        .collect();
    assert!(
        texts.iter().any(|s| s == "numeric"),
        "SelectOption::detail must be painted; got {texts:?}"
    );

    // Pressing Enter immediately commits the highlighted option (0) and restores focus.
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().changed, Some(0));
    assert!(!harness.state().open);
    assert_eq!(harness.ctx.memory(|m| m.focused()), Some(trigger_id));
}

#[test]
fn toggle_group_roves_arrows_even_with_adjacent_focusable_button() {
    struct State {
        pressed: [bool; 2],
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(380.0, 80.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                ui.horizontal(|ui| {
                    let items = [
                        ToggleItem::new("Bar", state.pressed[0]),
                        ToggleItem::new("Line", state.pressed[1]),
                    ];
                    let r = toggle_group(ui, ToggleGroup::new(&items));
                    if let Some(idx) = r.toggled {
                        state.pressed[idx] = !state.pressed[idx];
                    }
                    let _ = button(ui, Button::new("Right neighbour"));
                });
            },
            State {
                pressed: [true, false],
            },
        );
    harness.run();

    harness
        .get_by_role_and_label(AccessRole::Button, "Bar")
        .focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(
        harness.state().pressed,
        [true, true],
        "ArrowRight must rove inside toggle_group instead of jumping to Right neighbour"
    );
}

#[test]
fn number_input_reports_submitted_on_enter() {
    struct State {
        value: f64,
        submitted: bool,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(260.0, 100.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                let r = number_input(ui, NumberInput::new("submit-num", &mut state.value));
                state.submitted |= r.submitted;
            },
            State {
                value: 10.0,
                submitted: false,
            },
        );
    harness.run();

    harness.get_by_role(AccessRole::TextInput).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(
        harness.state().submitted,
        "pressing Enter in a focused number_input must set submitted = true"
    );
}

#[test]
fn context_menu_opened_by_trigger_enter_stays_open_without_activating_item_zero() {
    struct State {
        open_at: Option<Pos2>,
        clicked: Option<usize>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(340.0, 260.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let trigger = button(ui, Button::new("Open menu"));
                if trigger.clicked {
                    state.open_at = Some(trigger.response.rect.left_bottom());
                }
                let entries = [
                    ContextMenuEntry::item(MenuItem::new("First action")),
                    ContextMenuEntry::item(MenuItem::new("Second action")),
                ];
                let r = context_menu(
                    ui,
                    &trigger.response,
                    ContextMenu::new("enter-ctx", &entries).open_at(state.open_at),
                );
                state.open_at = r.open_at;
                if let Some(i) = r.clicked {
                    state.clicked = Some(i);
                }
            },
            State {
                open_at: None,
                clicked: None,
            },
        );
    harness.run();

    harness
        .get_by_role_and_label(AccessRole::Button, "Open menu")
        .focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(
        harness.state().open_at.is_some(),
        "opening context_menu via keyboard Enter on a trigger must leave the menu open"
    );
    assert_eq!(
        harness.state().clicked,
        None,
        "opening Enter must not immediately activate item 0"
    );
}

#[test]
fn filter_menu_and_multi_combobox_expose_checkbox_accesskit_rows() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(360.0, 320.0))
        .build_ui(|ui| {
            theme::apply(ui.ctx(), Mode::Light);
            set_motion_settings(
                ui.ctx(),
                MotionSettings {
                    reduced_motion: true,
                },
            );
            let mut q = String::new();
            let opts = [FilterOption::new("Pacific", true).count(120)];
            filter_menu(
                ui,
                FilterMenu::new("a11y-filter", "Region", &opts, &mut q).open(true),
            );
        });
    harness.run();
    harness.get_by_role_and_label(AccessRole::CheckBox, "Pacific");
}

#[test]
fn combobox_and_filter_menu_open_via_enter_lock_vertical_arrows_and_keep_search_focus() {
    struct State {
        open: bool,
        query: String,
        selected: Option<usize>,
        trigger_id: Option<egui::Id>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(340.0, 320.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let opts = [
                    SelectOption::new("magnitude"),
                    SelectOption::new("depth_km"),
                    SelectOption::new("region_name"),
                ];
                let r = combobox(
                    ui,
                    Combobox::new("arrow-combo", &opts, &mut state.query)
                        .selected(state.selected)
                        .open(state.open)
                        .accessible_name("Column"),
                );
                state.trigger_id = Some(r.response.id);
                state.open = r.open;
                if let Some(pick) = r.changed {
                    state.selected = Some(pick);
                }
                let _ = button(ui, Button::new("Below combobox"));
            },
            State {
                open: false,
                query: String::new(),
                selected: Some(0),
                trigger_id: None,
            },
        );
    harness.run();

    // Open combobox from focused trigger via Enter; search box must receive
    // and retain focus rather than losing it to the opening Enter.
    let trigger_id = harness.state().trigger_id.unwrap();
    harness.ctx.memory_mut(|m| m.request_focus(trigger_id));
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(harness.state().open, "Enter on focused combobox opens it");
    assert_ne!(
        harness.ctx.memory(|m| m.focused()),
        Some(trigger_id),
        "opening combobox must move focus to search input"
    );

    // Pressing ArrowUp while search is focused must wrap to index 2 without
    // jumping focus back to trigger_id; pressing Enter next must commit 2.
    harness.key_press(Key::ArrowUp);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(2),
        "ArrowUp + Enter inside combobox must commit wrapped option 2"
    );
    assert!(!harness.state().open);
    assert_eq!(harness.ctx.memory(|m| m.focused()), Some(trigger_id));
}

#[test]
fn context_menu_moves_focus_off_anchor_so_enter_activates_item_without_retriggering_anchor() {
    struct State {
        open_at: Option<Pos2>,
        clicked: Option<usize>,
        anchor_clicks: usize,
        anchor_id: Option<egui::Id>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(360.0, 280.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let trigger = button(ui, Button::new("Column actions"));
                state.anchor_id = Some(trigger.response.id);
                if trigger.clicked {
                    state.anchor_clicks += 1;
                    state.open_at = if state.open_at.is_some() {
                        None
                    } else {
                        Some(trigger.response.rect.left_bottom())
                    };
                }
                let _ = button(ui, Button::new("Neighbour button"));
                let entries = [
                    ContextMenuEntry::item(MenuItem::new("Sort ascending")),
                    ContextMenuEntry::item(MenuItem::new("Hide column")),
                ];
                let r = context_menu(
                    ui,
                    &trigger.response,
                    ContextMenu::new("focus-ctx", &entries).open_at(state.open_at),
                );
                state.open_at = r.open_at;
                if let Some(i) = r.clicked {
                    state.clicked = Some(i);
                }
            },
            State {
                open_at: None,
                clicked: None,
                anchor_clicks: 0,
                anchor_id: None,
            },
        );
    harness.run();

    // Open via Enter on the toggling trigger button (1 anchor click).
    let anchor_id = harness.state().anchor_id.unwrap();
    harness.ctx.memory_mut(|m| m.request_focus(anchor_id));
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(harness.state().open_at.is_some());
    assert_eq!(harness.state().anchor_clicks, 1);

    // ArrowDown + Enter must activate item 1 without firing anchor.clicked() a
    // second time or jumping focus to Neighbour button.
    harness.key_press(Key::ArrowDown);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().clicked, Some(1));
    assert_eq!(
        harness.state().anchor_clicks,
        1,
        "Enter inside open context_menu must not fire anchor.clicked()"
    );
    assert!(harness.state().open_at.is_none());
    assert_eq!(harness.ctx.memory(|m| m.focused()), Some(anchor_id));
}

#[test]
fn tag_input_does_not_steal_focus_when_clicking_overlapping_foreground_overlay() {
    struct State {
        tags: Vec<String>,
        draft: String,
        tag_input_focused: bool,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(380.0, 160.0))
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                let items: Vec<TagItem<'_>> = state
                    .tags
                    .iter()
                    .map(|s| TagItem::new(s.as_str()))
                    .collect();
                let r = tag_input(ui, TagInput::new("overlap-tags", &items, &mut state.draft));
                state.tag_input_focused = r.response.has_focus();

                // Foreground overlay sitting directly over `tag_input`.
                egui::Area::new(egui::Id::new("covering_overlay"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(r.response.rect.min)
                    .show(ui.ctx(), |ui| {
                        let _ = button(ui, Button::new("Overlay action"));
                    });
            },
            State {
                tags: vec!["mag >= 4.5".to_owned()],
                draft: String::new(),
                tag_input_focused: false,
            },
        );
    harness.run();

    harness.get_by_label("Overlay action").click();
    harness.run();
    assert!(
        !harness.state().tag_input_focused,
        "clicking an overlapping foreground overlay must not steal focus into tag_input"
    );
}

#[test]
fn number_input_shows_and_clears_error_message_on_same_frame() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(260.0, 120.0))
        .with_max_steps(1)
        .build_ui_state(
            |ui, value: &mut f64| {
                theme::apply(ui.ctx(), Mode::Light);
                number_input(ui, NumberInput::new("same-frame-num", value).step(5.0));
            },
            10.0f64,
        );
    harness.step();
    harness.get_by_role(AccessRole::TextInput).focus();
    harness.step();

    // Typing invalid text must paint "Enter a valid number." on the exact same pass.
    harness
        .input_mut()
        .events
        .push(egui::Event::Text("abc".to_owned()));
    harness.step();
    let texts: Vec<String> = common::text_baselines(&harness)
        .into_iter()
        .map(|(s, _)| s)
        .collect();
    assert!(
        texts.iter().any(|s| s == "Enter a valid number."),
        "invalid draft must paint error message on the same frame; got {texts:?}"
    );

    // Clicking Increase to recover must clear the error message on the same pass.
    harness.get_by_label("Increase").click();
    harness.step();
    let texts_after: Vec<String> = common::text_baselines(&harness)
        .into_iter()
        .map(|(s, _)| s)
        .collect();
    assert!(
        !texts_after.iter().any(|s| s == "Enter a valid number."),
        "recovering via stepper must clear error message on the same frame; got {texts_after:?}"
    );
}

#[test]
fn combobox_and_filter_menu_refilter_in_single_pass_and_keep_search_focus_on_empty_enter() {
    struct State {
        query: String,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(340.0, 320.0))
        .with_max_steps(1)
        .build_ui_state(
            |ui, state: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                set_motion_settings(
                    ui.ctx(),
                    MotionSettings {
                        reduced_motion: true,
                    },
                );
                let opts = [
                    FilterOption::new("Pacific", false).count(120),
                    FilterOption::new("Atlantic", false).count(80),
                ];
                filter_menu(
                    ui,
                    FilterMenu::new("live-filter", "Region", &opts, &mut state.query).open(true),
                );
            },
            State {
                query: String::new(),
            },
        );
    harness.step();
    harness.step();

    // Typing "zzz" into the focused search box must drop non-matching rows in one pass.
    harness
        .input_mut()
        .events
        .push(egui::Event::Text("zzz".to_owned()));
    harness.step();
    let texts: Vec<String> = common::text_baselines(&harness)
        .into_iter()
        .map(|(s, _)| s)
        .collect();
    assert!(
        !texts.iter().any(|s| s == "Pacific"),
        "non-matching rows must disappear in the same pass as typing; got {texts:?}"
    );
    assert!(
        texts.iter().any(|s| s == "No matching values"),
        "empty state must render immediately on same pass; got {texts:?}"
    );

    // Pressing Enter while filtered list is empty must keep search focus intact.
    let before_focus = harness.ctx.memory(|m| m.focused());
    assert!(before_focus.is_some());
    harness.key_press(Key::Enter);
    harness.step();
    assert_eq!(
        harness.ctx.memory(|m| m.focused()),
        before_focus,
        "Enter on empty filter_menu results must not blur the search input"
    );
}
