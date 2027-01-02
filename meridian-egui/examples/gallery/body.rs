//! The gallery's drawing: every component and composition of the crate, in the
//! order of `components/sheet.html` and under its section numbers and titles.
//!
//! A state the component lets its caller pass (selected, open, cursor, focused,
//! unavailable, checked, collapsed, key tips) is drawn fixed, as the sheet draws
//! it. Hover, pressed and keyboard focus are the pointer's and the keys', so they
//! are live: point at a thing or tab to it to see them.
//!
//! Shared by `examples/gallery/main.rs`, which puts it in a window, and by
//! `tests/gallery.rs`, which renders it headlessly in both modes.

use egui::{Color32, Rect, RichText, Sense, Stroke, StrokeKind};
use meridian_design::control::CHROME_MD;
use meridian_design::elevation;
use meridian_design::marks::{word, STEP_MARKS};
use meridian_design::semantic::semantic;
use meridian_design::spacing::{BAND_HEIGHT, ROW_GRID};
use meridian_design::Role;
use meridian_egui::{
    align, button, change_summary, checkbox, combobox, context_menu, decision_card,
    distribution_bar, empty_state, filter_menu, floating_panel, hover_card, icons, key_chip,
    key_tip, line_tabs, list_row, live_step_card, loading, menu_item, menu_separator, number_input,
    number_ticker, overlay_frame, query_line, recommendation_card, ribbon_row, ribbon_tabs,
    row_highlight_scope, run_status, scroll_area, section, segmented, select, set_motion_settings,
    skeleton, splitter, step_mark, step_row, switch, tag_input, teaching_message, text_field,
    theme, toggle_group, tooltip, tooltip_for_action, vertical_tab, widgets, Anchor, Bars, Button,
    Callout, CalloutTone, ChangeItem, ChangeSummary, ChangeTone, CheckState, Checkbox, Combobox,
    ContextMenu, ContextMenuEntry, DecisionCard, DecisionOutcome, DistributionBar, EmptyState,
    FilterMenu, FilterOption, FloatingPanel, Fold, Gutter, HoverCard, LineTabs, ListRow,
    LiveStepCard, Loading, MenuItem, MeridianUi, ModalChrome, ModalLayer, Mode, MotionSettings,
    Notification, NotificationAction, NotificationId, NotificationLayer, NumberInput, NumberTicker,
    Picker, PickerDelegate, PickerOutcome, PickerRow, Popover, RecommendationCard, RibbonRow,
    RibbonTab, RibbonTabs, RowHeight, RunStatus, ScrollArea, Section, Segmented, SegmentedOption,
    Select, SelectOption, Severity, Skeleton, SkeletonShape, Splitter, StepCardState, StepEntry,
    StepMark, StepRow, Switch, TabPick, TagInput, TagItem, TextField, ThinMark, Timeline, Toast,
    ToastLayer, ToggleGroup, ToggleItem, Tooltip, VerticalTab, Weight,
};

/// Everything the gallery's live parts hold between frames. The components
/// hold nothing; this is the caller's half.
pub struct GalleryState {
    pub mode: Mode,
    pub motion: MotionSettings,
    live_popover: bool,
    name: String,
    filled: String,
    find: String,
    days: String,
    locked: String,
    dense: String,
    window: String,
    window_bad: String,
    query: String,
    line_tab: usize,
    ribbon: Option<TabPick>,
    ribbon_collapsed: bool,
    activity: usize,
    sections: [bool; 4],
    hovered_bin: Option<usize>,
    show_missing: bool,
    wrap_text: bool,
    step_focus: usize,
    step_cursor: usize,
    loads_folded: bool,
    place: usize,
    picker: Picker<Commands>,
    notifications: NotificationLayer,
    toasts: ToastLayer,
    modal: bool,
    sheet_modal: bool,
    split_width: f32,
    hover_card_open: bool,
    ticker_rows: f64,
    switch_on: bool,
    check_state: CheckState,
    select_open: bool,
    select_choice: Option<usize>,
    combo_open: bool,
    combo_query: String,
    combo_picks: Vec<usize>,
    filter_open: bool,
    filter_query: String,
    filter_checked: [bool; 3],
    tags: Vec<String>,
    tag_draft: String,
    toggle_marks: [bool; 3],
    bins_value: f64,
    ctx_open_at: Option<egui::Pos2>,
    step_card_open: bool,
    step_card_state: StepCardState,
    decision_outcome: DecisionOutcome,
    rec_dismissed: bool,
}

impl Default for GalleryState {
    fn default() -> Self {
        let mut picker = Picker::new(Commands::default());
        // The sheet draws the cursor on the unavailable row.
        picker.move_selection(1);
        Self {
            mode: Mode::Light,
            motion: MotionSettings::default(),
            live_popover: false,
            name: String::new(),
            filled: "ranking".to_owned(),
            find: String::new(),
            days: "30".to_owned(),
            locked: "analytics_30d".to_owned(),
            dense: "ranking".to_owned(),
            window: "30".to_owned(),
            window_bad: "thirty".to_owned(),
            query: String::new(),
            line_tab: 0,
            ribbon: Some(TabPick::Stage(1)),
            ribbon_collapsed: false,
            activity: 0,
            sections: [true, true, false, false],
            hovered_bin: None,
            show_missing: true,
            wrap_text: false,
            step_focus: 3,
            step_cursor: 4,
            loads_folded: true,
            place: 1,
            picker,
            notifications: NotificationLayer::new().max_visible(2),
            toasts: ToastLayer::new(),
            modal: false,
            sheet_modal: false,
            split_width: 140.0,
            hover_card_open: false,
            ticker_rows: 19_028.0,
            switch_on: true,
            check_state: CheckState::Indeterminate,
            select_open: false,
            select_choice: Some(1),
            combo_open: false,
            combo_query: String::new(),
            combo_picks: vec![0, 1],
            filter_open: false,
            filter_query: String::new(),
            filter_checked: [true, true, false],
            tags: vec!["mag >= 4.5".to_owned(), "depth < 70".to_owned()],
            tag_draft: String::new(),
            toggle_marks: [true, false, false],
            bins_value: 20.0,
            ctx_open_at: None,
            step_card_open: true,
            step_card_state: StepCardState::Done,
            decision_outcome: DecisionOutcome::Pending,
            rec_dismissed: false,
        }
    }
}

/// The picker's rows: one available command and one unavailable, as the sheet
/// draws them under section 9.
#[derive(Default)]
struct Commands {
    matches: Vec<usize>,
}

const COMMANDS: [(&str, &str, &str, Option<&str>); 2] = [
    ("Open a Protocol", "from a folder", "⌘O", None),
    ("Run this step", "", "⌘↩", Some("Nothing is focused.")),
];

impl PickerDelegate for Commands {
    fn update_query(&mut self, query: &str) {
        let q = query.to_lowercase();
        self.matches = (0..COMMANDS.len())
            .filter(|&i| COMMANDS[i].0.to_lowercase().contains(&q))
            .collect();
    }

    fn match_count(&self) -> usize {
        self.matches.len()
    }

    fn row(&self, index: usize) -> PickerRow {
        let (label, detail, key, reason) = COMMANDS[self.matches[index]];
        let row = PickerRow::new(label).keystroke(key);
        match reason {
            Some(reason) => row.unavailable(reason),
            None => row.detail(detail),
        }
    }

    fn confirm(&mut self, _index: Option<usize>, _query: &str) -> PickerOutcome {
        PickerOutcome::KeepOpen
    }

    fn placeholder(&self) -> String {
        "Find a command".to_owned()
    }
}

// ─── layout helpers ─────────────────────────────────────────────────────────

fn muted(ui: &egui::Ui) -> Color32 {
    theme::to_color32(semantic(ui.visuals().dark_mode).text.muted)
}

/// A section's heading: the sheet's number and title, then its note.
fn heading(ui: &mut egui::Ui, title: &str, note: &str) {
    let t = ui.tokens();
    ui.add_space(t.space[8]);
    ui.separator();
    ui.add_space(t.space[4]);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong());
        if !note.is_empty() {
            ui.label(RichText::new(note).small().color(muted(ui)));
        }
    });
    ui.add_space(t.space[4]);
}

/// A sub-heading inside a section, as the sheet's bold run-in labels.
fn subheading(ui: &mut egui::Ui, title: &str) {
    let t = ui.tokens();
    ui.add_space(t.space[4]);
    ui.label(RichText::new(title).strong().small());
    ui.add_space(t.space[2]);
}

/// One figure: `width` wide, its drawing over its caption. It starts a new row
/// when the one it is in has no room left for it, and is no wider than a row.
fn figure<R>(
    ui: &mut egui::Ui,
    width: f32,
    caption: &str,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let t = ui.tokens();
    let width = width.min(ui.max_rect().width());
    let started = ui.cursor().left() > ui.max_rect().left();
    if started && ui.available_size_before_wrap().x < width {
        ui.end_row();
    }
    ui.vertical(|ui| {
        ui.set_width(width);
        // The gap between figures is the row's; inside a figure the theme's
        // own spacing holds.
        ui.spacing_mut().item_spacing = ui.ctx().global_style().spacing.item_spacing;
        let inner = body(ui);
        ui.add_space(t.space[2]);
        ui.label(RichText::new(caption).small().color(muted(ui)));
        ui.add_space(t.space[4]);
        inner
    })
    .inner
}

/// A row of figures, tops aligned, wrapping where the page is narrow.
fn figures(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui)) {
    let t = ui.tokens();
    let size = egui::vec2(ui.available_width(), 0.0);
    let layout = egui::Layout::left_to_right(egui::Align::TOP).with_main_wrap(true);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.spacing_mut().item_spacing.x = t.space[8];
        body(ui);
    });
}

/// A band of the title bar's height and fill with its divider along the foot,
/// with `body` centred in it, as the sheet draws the run status and the
/// teaching message.
fn band(ui: &mut egui::Ui, width: f32, body: impl FnOnce(&mut egui::Ui)) {
    let sem = semantic(ui.visuals().dark_mode);
    let width = width.min(ui.max_rect().width());
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, BAND_HEIGHT), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        0.0,
        theme::to_color32(sem.containers.title_bar_background),
    );
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, theme::to_color32(sem.borders.divider)),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    body(&mut child);
}

/// A status band, as the sheet draws the teaching message's: the row's height,
/// the status bar's fill and a subtle rule along its top.
fn status_band(ui: &mut egui::Ui, width: f32, body: impl FnOnce(&mut egui::Ui)) {
    let sem = semantic(ui.visuals().dark_mode);
    let width = width.min(ui.max_rect().width());
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, ROW_GRID), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        0.0,
        theme::to_color32(sem.containers.status_bar_background),
    );
    painter.hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0, theme::to_color32(sem.borders.subtle)),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    body(&mut child);
}

// ─── the gallery ────────────────────────────────────────────────────────────

/// The names [`show_part`] takes, one for each component page of the published
/// site (`components/pages.toml`).
pub const PARTS: [&str; 43] = [
    "button",
    "segmented",
    "menu-item",
    "ribbon",
    "text-field",
    "query-line",
    "picker",
    "line-tabs",
    "vertical-tab",
    "list-row",
    "step-row",
    "section",
    "distribution-bar",
    "pane-header",
    "status-pill",
    "keycap",
    "callout",
    "loading",
    "run-status",
    "notification",
    "popover",
    "modal",
    "floating-panel",
    "splitter",
    "scroll-area",
    "tooltip",
    "hover-card",
    "number-ticker",
    "switch",
    "checkbox",
    "select",
    "combobox",
    "filter-menu",
    "tag-input",
    "toggle-group",
    "number-input",
    "context-menu",
    "live-step-card",
    "decision-card",
    "change-summary",
    "recommendation-card",
    "empty-state",
    "skeleton",
];

/// Draw one component's part of the gallery, without the gallery's own heading.
/// Returns false, having drawn nothing, when no part has that name.
pub fn show_part(ui: &mut egui::Ui, state: &mut GalleryState, part: &str) -> bool {
    theme::apply(ui.ctx(), state.mode);
    set_motion_settings(ui.ctx(), state.motion);
    let t = ui.tokens();
    ui.spacing_mut().item_spacing.y = t.space[2];
    match part {
        "button" => {
            buttons(ui);
            subheading(ui, "On the frame");
            on_frame(ui);
        }
        "segmented" => segmented_controls(ui, state),
        "menu-item" => menus(ui, state),
        "ribbon" => ribbon(ui, state),
        "text-field" => text_fields(ui, state),
        "query-line" => query_lines(ui, state),
        "picker" => pickers(ui, state),
        "line-tabs" => line_tab_strip(ui, state),
        "vertical-tab" => vertical_tabs(ui, state),
        "list-row" => list_rows(ui),
        "step-row" => steps(ui, state),
        "section" => sections(ui, state),
        "distribution-bar" => distribution_bars(ui, state),
        "pane-header" => pane_headers(ui),
        "status-pill" => status_pills(ui),
        "keycap" => keycaps(ui),
        "callout" => callouts(ui),
        "loading" => loadings(ui),
        "run-status" => run_statuses(ui),
        "notification" => notices(ui, state),
        "popover" => popovers(ui, state),
        "modal" => modals(ui, state),
        "floating-panel" => floating_panels(ui),
        "splitter" => splitters(ui, state),
        "scroll-area" => scroll_areas(ui),
        "tooltip" => tooltips(ui),
        "hover-card" => hover_cards(ui, state),
        "number-ticker" => number_tickers(ui, state),
        "switch" => switches(ui, state),
        "checkbox" => checkboxes(ui, state),
        "select" => selects(ui, state),
        "combobox" => comboboxes(ui, state),
        "filter-menu" => filter_menus(ui, state),
        "tag-input" => tag_inputs(ui, state),
        "toggle-group" => toggle_groups(ui, state),
        "number-input" => number_inputs(ui, state),
        "context-menu" => context_menus(ui, state),
        "live-step-card" => live_step_cards(ui, state),
        "decision-card" => decision_cards(ui, state),
        "change-summary" => change_summaries(ui),
        "recommendation-card" => recommendation_cards(ui, state),
        "empty-state" => empty_states(ui, state),
        "skeleton" => skeletons(ui),
        _ => return false,
    }
    raised(ui, state);
    true
}

/// Draw the whole gallery into `ui`, applying the theme in `state.mode` first.
pub fn show(ui: &mut egui::Ui, state: &mut GalleryState) {
    theme::apply(ui.ctx(), state.mode);
    set_motion_settings(ui.ctx(), state.motion);
    let t = ui.tokens();
    ui.spacing_mut().item_spacing.y = t.space[2];

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Meridian components").strong());
        ui.add_space(t.section_gap);
        let other = match state.mode {
            Mode::Light => "Dark",
            Mode::Dark => "Light",
        };
        if button(ui, Button::new(other)).clicked {
            state.mode = state.mode.toggled();
            theme::apply(ui.ctx(), state.mode);
            ui.ctx().request_repaint();
        }
        ui.add_space(t.control_gap);
        let motion_opts = [
            SegmentedOption::new("Motion on"),
            SegmentedOption::new("Reduced motion"),
        ];
        let rm_idx = usize::from(state.motion.reduced_motion);
        if let Some(i) = segmented(
            ui,
            Segmented::new(&motion_opts, rm_idx).accessible_name("Motion preference"),
        )
        .clicked
        {
            state.motion.reduced_motion = i == 1;
        }
        ui.add_space(t.control_gap);
        let note = if state.motion.reduced_motion {
            "Reduced motion on (instant snap, still loading marks, zero idle repaints)"
        } else {
            "Selected, open, cursor, focused and unavailable are drawn fixed; \
             hover, pressed, keyboard focus and bounded transitions are live."
        };
        ui.label(RichText::new(note).small().color(muted(ui)));
    });

    heading(
        ui,
        "0 · What is already settled",
        "drawn for comparison, not reopened",
    );
    keycaps(ui);
    list_rows(ui);
    line_tab_strip(ui, state);
    subheading(ui, "Also in the crate");
    pane_headers(ui);
    status_pills(ui);
    query_lines(ui, state);
    notices(ui, state);
    modals(ui, state);
    heading(
        ui,
        "1 · Button",
        "the ribbon command is this, laid out in a row",
    );
    buttons(ui);
    heading(
        ui,
        "2 · Text field",
        "wraps egui's own text editing; has the keys and selection are live",
    );
    text_fields(ui, state);
    heading(ui, "3 · Ribbon tabs  and  4 · Ribbon row", "");
    ribbon(ui, state);
    heading(
        ui,
        "5 · Popover",
        "the reason popover and the anchored layer as one component",
    );
    popovers(ui, state);
    heading(ui, "6 · Segmented control", "the activity switcher");
    segmented_controls(ui, state);
    heading(
        ui,
        "7 · Section with a count  and  8 · Distribution bar",
        "",
    );
    sections(ui, state);
    subheading(ui, "Distribution bar");
    distribution_bars(ui, state);
    heading(ui, "9 · Menu item", "");
    menus(ui, state);
    pickers(ui, state);
    heading(
        ui,
        "10 · Step row",
        "the spine row, with its state mark and its thin form",
    );
    steps(ui, state);
    heading(ui, "11 · Vertical tab", "an open place");
    vertical_tabs(ui, state);
    heading(
        ui,
        "12 · Run status",
        "the activity area in the title band's centre; hover and focus are live",
    );
    run_statuses(ui);
    heading(
        ui,
        "13 · Callout",
        "a boxed message with an icon, a title and a sentence",
    );
    callouts(ui);
    heading(
        ui,
        "14 · Loading",
        "the Meridian mark forming, in place of a spinner",
    );
    loadings(ui);
    heading(
        ui,
        "15 · Floating panels, splitters, overlays, and counters",
        "lifted rails, resize handles, reduced-motion scrollbars, tooltips, hover cards and tickers",
    );
    floating_panels(ui);
    splitters(ui, state);
    scroll_areas(ui);
    tooltips(ui);
    hover_cards(ui, state);
    number_tickers(ui, state);
    heading(
        ui,
        "16 · Everyday controls",
        "switches, checkboxes, selects, comboboxes, filter menus, tag inputs, toggle groups, numeric inputs and context menus",
    );
    switches(ui, state);
    checkboxes(ui, state);
    selects(ui, state);
    comboboxes(ui, state);
    filter_menus(ui, state);
    tag_inputs(ui, state);
    toggle_groups(ui, state);
    number_inputs(ui, state);
    context_menus(ui, state);
    heading(
        ui,
        "17 · Living workflow and exploration",
        "live step cards, decision cards, change summaries, recommendation cards, empty states and calm skeletons",
    );
    live_step_cards(ui, state);
    decision_cards(ui, state);
    change_summaries(ui);
    recommendation_cards(ui, state);
    empty_states(ui, state);
    skeletons(ui);
    heading(ui, "On the frame", "hover and press the quiet buttons");
    on_frame(ui);
    heading(
        ui,
        "The three treatments together",
        "with the line tabs that exist today",
    );
    together(ui, state);

    raised(ui, state);
}

/// What floats over the gallery: the notifications, the toasts and the modals its
/// buttons raise.
fn raised(ui: &mut egui::Ui, state: &mut GalleryState) {
    let notified = state.notifications.show(ui.ctx());
    if let Some(click) = notified.activated {
        state.notifications.dismiss(click.notification);
        state.toasts.push(Toast::new(
            Severity::Info,
            format!("Action: {}", click.action),
        ));
    }
    state.toasts.tick(ui.input(|i| i.time));
    state.toasts.show(ui.ctx());
    if state.modal {
        let chrome = ModalChrome::new().title("A modal").enter_hint("run");
        let r = ModalLayer::show(ui.ctx(), "gallery-modal", &chrome, |ui| {
            ui.label("The one modal frame every overlay shares.");
        });
        if r.dismissed {
            state.modal = false;
        }
    }
    if state.sheet_modal {
        let chrome = ModalChrome::new().title("A sheet modal").sheet();
        let r = ModalLayer::show(ui.ctx(), "gallery-sheet-modal", &chrome, |ui| {
            ui.label("Viewport-sized sheet rung for multi-column browsers.");
        });
        if r.dismissed {
            state.sheet_modal = false;
        }
    }
}

/// The keycap, at the size a row gives it.
fn keycaps(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        figure(ui, 40.0, "keycap", |ui| key_chip(ui, "⌘↩"));
        figure(ui, 40.0, "keycap", |ui| key_chip(ui, "Esc"));
    });
}

/// The list row, at rest and with the cursor.
fn list_rows(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        for (caption, cursor) in [("list row, rest; hover is live", false), ("cursor", true)] {
            figure(ui, 240.0, caption, |ui| {
                list_row(
                    ui,
                    ListRow::new(RowHeight::Grid).selected(cursor),
                    |ui, _| {
                        ui.label("Open a Protocol");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            key_chip(ui, "⌘O");
                        });
                    },
                );
            });
        }
    });
}

/// The line tabs.
fn line_tab_strip(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(ui, 360.0, "line tabs", |ui| {
            let names = ["Run log", "Problems", "Editor", "Versions"];
            if let Some(i) = line_tabs(ui, LineTabs::new(&names, state.line_tab)).clicked {
                state.line_tab = i;
            }
        });
    });
}

/// A pane's header band, over field rows that share one pair of columns.
fn pane_headers(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        figure(ui, 280.0, "pane header, field rows in one scope", |ui| {
            widgets::pane_header(ui, Some(&icons::TABLE), "ranking");
            align::align_scope(ui, "gallery-pane-fields", |ui| {
                widgets::field_row(
                    ui,
                    "Address",
                    "example/things",
                    Some("where it lives"),
                    true,
                );
                widgets::field_row(ui, "Rows", "19,028", None, false);
            });
        });
    });
}

/// The status pill, in three of its roles.
fn status_pills(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        figure(ui, 180.0, "status pills", |ui| {
            widgets::status_pill(ui, &icons::CIRCLE_CHECK, "ok", Role::Success);
            widgets::status_pill(ui, &icons::CLOCK, "waiting", Role::Neutral);
            widgets::status_pill(ui, &icons::ALERT_TRIANGLE, "stale", Role::Warning);
        });
    });
}

/// The query line.
fn query_lines(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(ui, 280.0, "query line", |ui| {
            query_line(ui, &mut state.query, "Search…");
        });
    });
}

/// The notification and the toast, raised by a click.
fn notices(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(ui, 260.0, "live: notification, toast", |ui| {
            if button(ui, Button::new("Raise a notification")).clicked {
                state.notifications.raise(
                    Notification::new(
                        NotificationId::new("gallery"),
                        Severity::Warning,
                        "A source has changed",
                    )
                    .body("Run the Protocol again to bring its tables up to date.")
                    .action(NotificationAction::primary("run", "Run now"))
                    .action(NotificationAction::new("details", "View diff")),
                );
            }
            if button(ui, Button::new("Raise a stack (3)")).clicked {
                state.notifications.raise(
                    Notification::new(
                        NotificationId::new("stack-1"),
                        Severity::Warning,
                        "A source has changed",
                    )
                    .body("Run the Protocol again to bring its tables up to date.")
                    .action(NotificationAction::primary("run", "Run now")),
                );
                state.notifications.raise(
                    Notification::new(
                        NotificationId::new("stack-2"),
                        Severity::Success,
                        "Published snapshot",
                    )
                    .body("19,028 rows written in 1.42s."),
                );
                state.notifications.raise(Notification::new(
                    NotificationId::new("stack-3"),
                    Severity::Info,
                    "Column types refreshed",
                ));
            }
            if button(ui, Button::new("Show a toast")).clicked {
                state
                    .toasts
                    .push(Toast::new(Severity::Info, "Copied the address"));
            }
        });
    });
}

/// The modal at two of its rungs, the card it draws on, and the tooltip that
/// carries an action's key.
fn modals(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(ui, 260.0, "live: modal, tooltip", |ui| {
            if button(ui, Button::new("Open a modal")).clicked {
                state.modal = true;
            }
            if button(ui, Button::new("Open a sheet")).clicked {
                state.sheet_modal = true;
            }
            let r = button(ui, Button::new("Point at me")).response;
            tooltip_for_action(r, "Run the Protocol", Some("⌘↩"));
        });
        figure(
            ui,
            480.0,
            "overlay frame: a modal's card, drawn in place",
            |ui| {
                overlay_frame(ui, &ModalChrome::new().title("Jump to asset"), |ui| {
                    ui.label("The card every modal and overlay draws inside.");
                });
            },
        );
    });
}

/// 1 · Button.
fn buttons(ui: &mut egui::Ui) {
    let export = Button::new("Export").icon(&icons::DOWNLOAD).keystroke("⌘E");
    let run = Button::new("Run")
        .icon(&icons::PLAYER_PLAY)
        .keystroke("⌘↩")
        .weight(Weight::Primary);
    let filter = Button::new("Filter")
        .icon(&icons::FILTER)
        .keystroke("F")
        .weight(Weight::Quiet);
    let join = Button::new("Join")
        .icon(&icons::ARROWS_JOIN)
        .keystroke("J")
        .weight(Weight::Quiet);

    subheading(ui, "Default");
    figures(ui, |ui| {
        figure(ui, 110.0, "rest; hover, pressed, focus live", |ui| {
            button(ui, export);
        });
        figure(ui, 110.0, "label only", |ui| {
            button(ui, Button::new("Choose…"));
        });
        figure(ui, 80.0, "icon only", |ui| {
            button(ui, Button::icon_only(&icons::REFRESH, "Refresh"));
        });
        figure(ui, 110.0, "24 rung, no keycap", |ui| {
            button(ui, Button::new("Rename").dense());
        });
    });
    subheading(ui, "Primary");
    figures(ui, |ui| {
        figure(ui, 110.0, "rest", |ui| {
            button(ui, run);
        });
    });
    subheading(ui, "Quiet  the toolbar and ribbon weight");
    figures(ui, |ui| {
        figure(ui, 110.0, "rest", |ui| {
            button(ui, filter);
        });
        figure(ui, 110.0, "icon only", |ui| {
            button(
                ui,
                Button::icon_only(&icons::FILTER, "Filter").weight(Weight::Quiet),
            );
        });
    });
    subheading(ui, "Unavailable");
    let reason = "Join needs a second table.";
    figures(ui, |ui| {
        figure(ui, 110.0, "default", |ui| {
            button(ui, export.unavailable(reason));
        });
        figure(ui, 110.0, "quiet", |ui| {
            button(ui, join.unavailable(reason));
        });
        figure(ui, 110.0, "primary", |ui| {
            button(ui, run.unavailable("Nothing is focused."));
        });
    });
}

/// 2 · Text field.
fn text_fields(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(ui, 200.0, "empty, with placeholder", |ui| {
            text_field(ui, TextField::new(&mut state.name).placeholder("Name"));
        });
        figure(ui, 200.0, "filled", |ui| {
            text_field(ui, TextField::new(&mut state.filled));
        });
        figure(ui, 200.0, "leading icon", |ui| {
            text_field(
                ui,
                TextField::new(&mut state.find)
                    .icon(&icons::SEARCH)
                    .placeholder("Find a column"),
            );
        });
        figure(ui, 200.0, "unit", |ui| {
            text_field(ui, TextField::new(&mut state.days).unit("days"));
        });
    });
    figures(ui, |ui| {
        figure(ui, 200.0, "unavailable", |ui| {
            text_field(ui, TextField::new(&mut state.locked).unavailable());
        });
        figure(ui, 200.0, "24 rung", |ui| {
            text_field(ui, TextField::new(&mut state.dense).dense());
        });
    });
    figures(ui, |ui| {
        let window = |ui: &mut egui::Ui, field: TextField<'_>| {
            ui.horizontal_top(|ui| {
                ui.set_width(300.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(96.0, ROW_GRID),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_size(egui::vec2(96.0, ROW_GRID));
                        ui.label("Window");
                    },
                );
                ui.vertical(|ui| {
                    text_field(ui, field);
                });
            });
        };
        figure(ui, 300.0, "in a field row, with help", |ui| {
            window(
                ui,
                TextField::new(&mut state.window)
                    .unit("days")
                    .help("How far back installs are counted."),
            );
        });
        figure(ui, 300.0, "error", |ui| {
            window(
                ui,
                TextField::new(&mut state.window_bad)
                    .unit("days")
                    .error("Enter a whole number of days."),
            );
        });
    });
}

const STAGES: [&str; 4] = ["Bring in", "Shape", "Model", "Publish"];
const STAGE_KEYS: [&str; 4] = ["B", "S", "M", "P"];

fn stages() -> [RibbonTab<'static>; 4] {
    std::array::from_fn(|i| RibbonTab::new(STAGES[i]).keystroke(STAGE_KEYS[i]))
}

fn contextual() -> RibbonTab<'static> {
    RibbonTab::new("Grid · ranking").keystroke("G")
}

/// The Shape stage's commands, in three groups; Join is unavailable.
fn shape_commands() -> [Vec<Button<'static>>; 3] {
    [
        vec![
            Button::new("Filter").icon(&icons::FILTER).keystroke("F"),
            Button::new("Sort").icon(&icons::ARROWS_SORT).keystroke("S"),
            Button::new("Hide").icon(&icons::EYE_OFF).keystroke("H"),
        ],
        vec![
            Button::new("Derive")
                .icon(&icons::MATH_FUNCTION)
                .keystroke("D"),
            Button::new("Join")
                .icon(&icons::ARROWS_JOIN)
                .keystroke("J")
                .unavailable("Join needs a second table."),
            Button::new("Group").icon(&icons::SUM).keystroke("G"),
        ],
        vec![Button::new("Remove").icon(&icons::TRASH).keystroke("⌫")],
    ]
}

/// The contextual tab's commands.
fn grid_commands() -> [Vec<Button<'static>>; 2] {
    [
        vec![
            Button::new("Columns")
                .icon(&icons::LAYOUT_COLUMNS)
                .keystroke("C"),
            Button::new("Rename")
                .icon(&icons::CURSOR_TEXT)
                .keystroke("F2"),
        ],
        vec![
            Button::new("Zoom in").icon(&icons::ZOOM_IN).keystroke("+"),
            Button::new("Zoom out")
                .icon(&icons::ZOOM_OUT)
                .keystroke("-"),
        ],
    ]
}

fn row_of<'a>(groups: &'a [Vec<Button<'static>>]) -> Vec<&'a [Button<'static>]> {
    groups.iter().map(Vec::as_slice).collect()
}

/// 3 · Ribbon tabs and 4 · Ribbon row.
fn ribbon(ui: &mut egui::Ui, state: &mut GalleryState) {
    let stages = stages();
    let shape = shape_commands();
    let grid = grid_commands();
    let width = 640.0;

    figures(ui, |ui| {
        figure(
            ui,
            width,
            "live: click a tab to open it, double-click to collapse; Join unavailable",
            |ui| {
                let r = ribbon_tabs(
                    ui,
                    RibbonTabs::new(&stages, state.ribbon)
                        .contextual(contextual())
                        .collapsed(state.ribbon_collapsed),
                );
                if let Some(pick) = r.clicked {
                    state.ribbon = Some(pick);
                }
                if r.double_clicked.is_some() {
                    state.ribbon_collapsed = !state.ribbon_collapsed;
                }
                if !state.ribbon_collapsed {
                    match state.ribbon {
                        Some(TabPick::Contextual) => {
                            ribbon_row(ui, RibbonRow::new(&row_of(&grid)));
                        }
                        _ => {
                            ribbon_row(ui, RibbonRow::new(&row_of(&shape)));
                        }
                    }
                }
            },
        );
    });
    figures(ui, |ui| {
        figure(ui, width, "open on Shape", |ui| {
            ribbon_tabs(
                ui,
                RibbonTabs::new(&stages, Some(TabPick::Stage(1))).contextual(contextual()),
            );
            ribbon_row(ui, RibbonRow::new(&row_of(&shape)));
        });
    });
    figures(ui, |ui| {
        figure(ui, width, "open on the contextual tab", |ui| {
            ribbon_tabs(
                ui,
                RibbonTabs::new(&stages, Some(TabPick::Contextual)).contextual(contextual()),
            );
            ribbon_row(ui, RibbonRow::new(&row_of(&grid)));
        });
    });
    figures(ui, |ui| {
        figure(
            ui,
            width,
            "collapsed: Shape is selected and not open",
            |ui| {
                ribbon_tabs(
                    ui,
                    RibbonTabs::new(&stages, Some(TabPick::Stage(1)))
                        .contextual(contextual())
                        .collapsed(true),
                );
            },
        );
    });

    subheading(ui, "The row as it narrows");
    for (w, caption) in [
        (520.0, "narrower: labels dropped from the trailing end"),
        (400.0, "narrowest: every label dropped"),
        (240.0, "narrower than its icons and keys: clipped"),
    ] {
        figures(ui, |ui| {
            figure(ui, w, caption, |ui| {
                ribbon_row(ui, RibbonRow::new(&row_of(&shape)));
            });
        });
    }

    subheading(ui, "Key tips on");
    figures(ui, |ui| {
        figure(ui, width, "a tip on each tab", |ui| {
            ribbon_tabs(
                ui,
                RibbonTabs::new(&stages, Some(TabPick::Stage(1)))
                    .contextual(contextual())
                    .key_tips(true),
            );
            ribbon_row(ui, RibbonRow::new(&row_of(&shape)));
        });
    });
    ui.add_space(ui.tokens().space[4]);
    figures(ui, |ui| {
        figure(
            ui,
            width,
            "a tab chosen: a tip at the end of each command's label; nothing moves",
            |ui| {
                ribbon_tabs(
                    ui,
                    RibbonTabs::new(&stages, Some(TabPick::Stage(1))).contextual(contextual()),
                );
                ribbon_row(ui, RibbonRow::new(&row_of(&shape)).key_tips(true));
            },
        );
        figure(ui, 120.0, "key_tip over any target", |ui| {
            let r = button(ui, Button::new("Choose…"));
            key_tip(ui, r.response.rect, "O");
        });
    });
    ui.add_space(ui.tokens().space[4]);
}

/// Whether a popover's anchor is on screen, so a scrolled-away anchor does not
/// leave its card floating over the rest of the gallery.
fn on_screen(ui: &egui::Ui, anchor: Rect) -> bool {
    ui.clip_rect().intersects(anchor)
}

/// 5 · Popover. Every popover here steps aside while the modal is open, so
/// the modal is the topmost layer and gets its Esc.
fn popovers(ui: &mut egui::Ui, state: &mut GalleryState) {
    let modal = state.modal;
    let space = ui.tokens().space[9];
    figures(ui, |ui| {
        figure(
            ui,
            240.0,
            "live: click to test popover reveal and dismissal",
            |ui| {
                let r = button(
                    ui,
                    Button::new(if state.live_popover {
                        "Close popover"
                    } else {
                        "Open popover"
                    })
                    .icon(&icons::FILTER),
                );
                if r.clicked {
                    state.live_popover = !state.live_popover;
                }
                if state.live_popover && on_screen(ui, r.response.rect) && !modal {
                    let pop = Popover::show_menu(
                        ui.ctx(),
                        "gallery-live-popover",
                        r.response.rect,
                        Anchor::Below,
                        |ui| {
                            if menu_item(ui, MenuItem::new("Filter rows").keystroke("F")).clicked {
                                state.live_popover = false;
                            }
                            if menu_item(ui, MenuItem::new("Sort ascending").keystroke("S")).clicked
                            {
                                state.live_popover = false;
                            }
                            menu_separator(ui);
                            menu_item(
                                ui,
                                MenuItem::new("Join table").unavailable("Needs a second table."),
                            );
                        },
                    );
                    if pop.dismissed {
                        state.live_popover = false;
                    }
                }
                ui.add_space(space * 2.0);
            },
        );
        figure(ui, 280.0, "reason, 240, below its anchor", |ui| {
            let r = button(
                ui,
                Button::new("Join")
                    .icon(&icons::ARROWS_JOIN)
                    .keystroke("J")
                    .weight(Weight::Quiet)
                    .unavailable("Join needs a second table."),
            );
            if on_screen(ui, r.response.rect) && !modal {
                Popover::show_reason(
                    ui.ctx(),
                    "gallery-reason-key",
                    r.response.rect,
                    "Join needs a second table. Bring one in first.",
                    Some("J"),
                );
            }
            ui.add_space(space * 2.0);
        });
        figure(ui, 280.0, "reason, no keycap", |ui| {
            let r = button(
                ui,
                Button::new("Publish")
                    .icon(&icons::UPLOAD)
                    .keystroke("⌘P")
                    .weight(Weight::Quiet)
                    .unavailable("Nothing has run yet."),
            );
            if on_screen(ui, r.response.rect) && !modal {
                Popover::show_reason(
                    ui.ctx(),
                    "gallery-reason-plain",
                    r.response.rect,
                    "Nothing has run yet, so there is nothing to publish.",
                    None,
                );
            }
            ui.add_space(space * 2.0);
        });
        figure(
            ui,
            360.0,
            "any body: the collapsed ribbon's row, dropped from its tab",
            |ui| {
                let r = button(ui, Button::new("Shape").weight(Weight::Quiet));
                if on_screen(ui, r.response.rect) && !modal {
                    Popover::show(
                        ui.ctx(),
                        "gallery-general",
                        r.response.rect,
                        Anchor::Below,
                        |ui| {
                            let groups = [
                                vec![
                                    Button::new("Filter").icon(&icons::FILTER).keystroke("F"),
                                    Button::new("Sort").icon(&icons::ARROWS_SORT).keystroke("S"),
                                ],
                                vec![Button::new("Derive")
                                    .icon(&icons::MATH_FUNCTION)
                                    .keystroke("D")],
                            ];
                            ui.set_width(280.0);
                            ribbon_row(ui, RibbonRow::new(&row_of(&groups)));
                        },
                    );
                }
                ui.add_space(space * 2.0);
            },
        );
    });
}

/// 6 · Segmented control.
fn segmented_controls(ui: &mut egui::Ui, state: &mut GalleryState) {
    let keyed = [
        SegmentedOption::new("Grid").keystroke("G"),
        SegmentedOption::new("Chart").keystroke("C"),
        SegmentedOption::new("Model").keystroke("M"),
    ];
    let with_unavailable = [
        SegmentedOption::new("Grid").keystroke("G"),
        SegmentedOption::new("Chart").keystroke("C"),
        SegmentedOption::new("Model")
            .keystroke("M")
            .unavailable("Model needs a Protocol that has run."),
    ];
    let plain = [SegmentedOption::new("Grid"), SegmentedOption::new("Chart")];
    let pair = [
        SegmentedOption::new("Grid").keystroke("G"),
        SegmentedOption::new("Chart").keystroke("C"),
    ];

    figures(ui, |ui| {
        figure(ui, 220.0, "live: click to select", |ui| {
            if let Some(i) = segmented(
                ui,
                Segmented::new(&keyed, state.activity).accessible_name("View"),
            )
            .clicked
            {
                state.activity = i;
            }
        });
        figure(ui, 220.0, "Grid selected", |ui| {
            segmented(ui, Segmented::new(&keyed, 0).accessible_name("View"));
        });
        figure(ui, 220.0, "Model unavailable", |ui| {
            segmented(
                ui,
                Segmented::new(&with_unavailable, 0).accessible_name("View"),
            );
        });
        figure(ui, 160.0, "24 rung, no keycaps", |ui| {
            segmented(ui, Segmented::new(&plain, 0).accessible_name("View"));
        });
    });
    figures(ui, |ui| {
        figure(ui, 520.0, "in a pane header", |ui| {
            widgets::pane_header_with(ui, Some(&icons::TABLE), "ranking", |right| {
                segmented(right, Segmented::new(&pair, 0).accessible_name("View"));
                right.label(RichText::new("19,028 rows").color(muted(right)));
            });
        });
    });
}

const BINS: [u64; 12] = [1204, 880, 610, 402, 330, 214, 160, 120, 90, 70, 52, 40];
const TOP: [(&str, u64); 5] = [
    ("cask", 1800),
    ("formula", 1500),
    ("tap", 820),
    ("bottle", 460),
    ("service", 260),
];

/// 7 · Section and 8 · Distribution bar.
fn sections(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            280.0,
            "live: click a header to open or close it",
            |ui| {
                let fields = |ui: &mut egui::Ui, id: &str, rows: &[(&str, &str)]| {
                    align::align_scope(ui, id, |ui| {
                        for (k, v) in rows {
                            widgets::field_row(ui, k, v, None, false);
                        }
                    });
                };
                let r = section(ui, Section::new("Column", state.sections[0]), |ui| {
                    fields(
                        ui,
                        "gallery-column",
                        &[
                            ("Name", "install_count"),
                            ("Type", "whole number"),
                            ("Missing", "412 of 19,028"),
                        ],
                    );
                    let d =
                        distribution_bar(ui, DistributionBar::new(Bars::Bins(&BINS), 412, 19_028));
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("3,000 to 4,000").small());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new("1,204 rows").small().color(muted(ui)));
                        });
                    });
                    d.hovered
                });
                state.hovered_bin = r.inner.flatten();
                state.sections[0] ^= r.toggled;
                let r = section(
                    ui,
                    Section::new("Fields", state.sections[1]).count(7),
                    |ui| {
                        fields(
                            ui,
                            "gallery-fields",
                            &[("x", "install_count"), ("y", "growth_30d")],
                        )
                    },
                );
                state.sections[1] ^= r.toggled;
                let r = section(
                    ui,
                    Section::new("Parameters", state.sections[2]).count(2),
                    |ui| fields(ui, "gallery-parameters", &[("Bins", "12")]),
                );
                state.sections[2] ^= r.toggled;
                let r = section(ui, Section::new("Step", state.sections[3]), |ui| {
                    fields(ui, "gallery-step", &[("Name", "ranking")])
                });
                state.sections[3] ^= r.toggled;
            },
        );
        figure(ui, 280.0, "closed, with a count", |ui| {
            section(ui, Section::new("Fields", false).count(7), |_| {});
        });
    });
}

/// 8 · Distribution bar.
fn distribution_bars(ui: &mut egui::Ui, state: &mut GalleryState) {
    let hovered = match state.hovered_bin {
        Some(i) => format!("the column's bar under the pointer: {i}"),
        None => "point at the column's bars: the one under the pointer is reported".to_owned(),
    };
    ui.label(RichText::new(hovered).small().color(muted(ui)));
    figures(ui, |ui| {
        figure(ui, 240.0, "a number: twelve bins, then the missing", |ui| {
            distribution_bar(ui, DistributionBar::new(Bars::Bins(&BINS), 412, 19_028));
        });
        figure(
            ui,
            240.0,
            "a category: top five, the others, the missing (none)",
            |ui| {
                distribution_bar(
                    ui,
                    DistributionBar::new(
                        Bars::Top {
                            values: &TOP,
                            rest: 570,
                        },
                        0,
                        5_410,
                    ),
                );
            },
        );
        figure(ui, 240.0, "at the 20 rung, for a column header", |ui| {
            distribution_bar(
                ui,
                DistributionBar::new(Bars::Bins(&BINS), 412, 19_028).dense(),
            );
        });
    });
}

/// 9 · Menu item.
fn menus(ui: &mut egui::Ui, state: &mut GalleryState) {
    let t = ui.tokens();
    figures(ui, |ui| {
        figure(
            ui,
            520.0,
            "rest; hover is live; cursor; checked; submenu; unavailable; unavailable with the cursor",
            |ui| {
                let anchor = button(
                    ui,
                    Button::new("Column")
                        .icon(&icons::CHEVRON_DOWN)
                        .weight(Weight::Quiet),
                )
                .response
                .rect;
                // While the modal is up its Esc is the modal's, so the fixed
                // menus, which would take Esc as the topmost popover, step aside.
                if on_screen(ui, anchor) && !state.modal {
                    let encode = Popover::show_menu(
                        ui.ctx(),
                        "gallery-menu",
                        anchor,
                        Anchor::Below,
                        |ui| {
                            menu_item(ui, MenuItem::new("Sort ascending").checked(false).keystroke("S"));
                            menu_item(ui, MenuItem::new("Sort descending").checked(false).keystroke("⇧S"));
                            menu_item(
                                ui,
                                MenuItem::new("Filter to this value").checked(false)
                                    .keystroke("F")
                                    .cursor(true),
                            );
                            menu_separator(ui);
                            if menu_item(
                                ui,
                                MenuItem::new("Show missing").checked(state.show_missing),
                            )
                            .clicked
                            {
                                state.show_missing = !state.show_missing;
                            }
                            if menu_item(ui, MenuItem::new("Wrap text").checked(state.wrap_text))
                                .clicked
                            {
                                state.wrap_text = !state.wrap_text;
                            }
                            menu_separator(ui);
                            let encode =
                                menu_item(ui, MenuItem::new("Encode as").checked(false).submenu()).response.rect;
                            menu_item(
                                ui,
                                MenuItem::new("Join on this column").checked(false)
                                    .keystroke("J")
                                    .unavailable("Join needs a second table."),
                            );
                            menu_item(
                                ui,
                                MenuItem::new("Split by delimiter").checked(false)
                                    .keystroke("⌥S")
                                    .unavailable("Only a text column splits.")
                                    .cursor(true),
                            );
                            encode
                        },
                    );
                    Popover::show_menu(
                        ui.ctx(),
                        "gallery-submenu",
                        encode.inner,
                        Anchor::Beside,
                        |ui| {
                            menu_item(ui, MenuItem::new("Bars").checked(true));
                            menu_item(ui, MenuItem::new("Points").checked(false));
                            menu_item(ui, MenuItem::new("Lines").checked(false));
                        },
                    );
                }
                ui.add_space(10.0 * ROW_GRID + 2.0 * (1.0 + 2.0 * t.space[2]) + 2.0 * t.space[2]);
            },
        );
    });
}

/// The picker: one query line over one list, its last row unavailable.
fn pickers(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            360.0,
            "the picker row's unavailable state: the reason is its detail (live; like any picker it takes the arrows, Enter and Esc for the window)",
            |ui| {
                // Hidden while the modal is up, so the modal gets its Esc and Enter.
                if !state.modal {
                    state.picker.show(ui);
                }
            },
        );
    });
}

/// One row of the sheet's spine: its entry, label, mark and gutter.
#[derive(Clone, Copy)]
struct Spine {
    entry: StepEntry,
    label: &'static str,
    mark: StepMark,
    output: &'static str,
    timeline: Option<(f32, f32, &'static str)>,
    fold: Option<Fold>,
    node: u8,
    through: &'static [u8],
    from_above: &'static [u8],
    to_below: &'static [u8],
}

/// The sheet's list, row for row: the loads group folded, then the steps and
/// tables of one Protocol, with `rising` on a second lane.
const SPINE: [Spine; 8] = [
    Spine {
        entry: StepEntry::Step,
        label: "loads",
        mark: StepMark::Ok,
        output: "3 tables",
        timeline: Some((0.0, 0.28, "1.9 s")),
        fold: Some(Fold::Folded { members: 3 }),
        node: 0,
        through: &[],
        from_above: &[],
        to_below: &[0, 1],
    },
    Spine {
        entry: StepEntry::Step,
        label: "join_installs",
        mark: StepMark::Ok,
        output: "19,028 rows",
        timeline: Some((0.28, 0.52, "1.6 s")),
        fold: None,
        node: 0,
        through: &[1],
        from_above: &[0],
        to_below: &[0],
    },
    Spine {
        entry: StepEntry::Table,
        label: "installs",
        mark: StepMark::Ok,
        output: "19,028 rows",
        timeline: None,
        fold: None,
        node: 0,
        through: &[1],
        from_above: &[0],
        to_below: &[0],
    },
    Spine {
        entry: StepEntry::Step,
        label: "ranking",
        mark: StepMark::Ok,
        output: "19,028 rows",
        timeline: Some((0.52, 0.71, "1.3 s")),
        fold: None,
        node: 0,
        through: &[1],
        from_above: &[0],
        to_below: &[0],
    },
    Spine {
        entry: StepEntry::Step,
        label: "rising",
        mark: StepMark::Failed,
        output: "no rows",
        timeline: Some((0.52, 0.6, "0.5 s")),
        fold: None,
        node: 1,
        through: &[0],
        from_above: &[1],
        to_below: &[],
    },
    Spine {
        entry: StepEntry::Step,
        label: "publish",
        mark: StepMark::Stale,
        output: "2 tables",
        timeline: Some((0.71, 0.95, "1.6 s")),
        fold: Some(Fold::Unfolded),
        node: 0,
        through: &[],
        from_above: &[0],
        to_below: &[0],
    },
    Spine {
        entry: StepEntry::Step,
        label: "top_100",
        mark: StepMark::Running,
        output: "",
        timeline: Some((0.71, 0.86, "")),
        fold: None,
        node: 0,
        through: &[],
        from_above: &[0],
        to_below: &[0],
    },
    Spine {
        entry: StepEntry::Table,
        label: "export_csv",
        mark: StepMark::NotRun,
        output: "",
        timeline: None,
        fold: None,
        node: 0,
        through: &[],
        from_above: &[0],
        to_below: &[],
    },
];

fn spine_row(s: &Spine, folded: bool) -> StepRow<'static> {
    let gutter = Gutter {
        lanes: 2,
        node: Some(s.node),
        through: s.through,
        from_above: s.from_above,
        to_below: s.to_below,
    };
    let mut row = StepRow::new(s.entry, gutter, s.mark, s.label);
    if !s.output.is_empty() {
        row = row.output(s.output);
    }
    if let Some((start, end, duration)) = s.timeline {
        row = row.timeline(Timeline { start, end }, duration);
    }
    match s.fold {
        Some(Fold::Folded { .. }) if !folded => row = row.fold(Fold::Unfolded),
        Some(fold) => row = row.fold(fold),
        None => {}
    }
    row
}

/// 10 · Step row, its state marks and its thin form.
fn steps(ui: &mut egui::Ui, state: &mut GalleryState) {
    subheading(ui, "State marks");
    figures(ui, |ui| {
        for mark in STEP_MARKS {
            figure(ui, 56.0, word(mark), |ui| {
                step_mark(ui, mark, false);
            });
        }
    });

    figures(ui, |ui| {
        figure(
            ui,
            520.0,
            "live: click a row to focus it, the chevron folds; ranking focused, rising has the cursor",
            |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, s) in SPINE.iter().enumerate() {
                    let r = step_row(
                        ui,
                        spine_row(s, state.loads_folded)
                            .focused(i == state.step_focus)
                            .cursor(i == state.step_cursor),
                    );
                    if r.clicked {
                        state.step_focus = i;
                        state.step_cursor = i;
                    }
                    if r.fold_clicked && i == 0 {
                        state.loads_folded = !state.loads_folded;
                    }
                }
            },
        );
    });
    figures(ui, |ui| {
        figure(
            ui,
            520.0,
            "rest · focused · cursor · focused with the cursor (hover and pressed are live)",
            |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let s = &SPINE[3];
                for (focused, cursor) in
                    [(false, false), (true, false), (false, true), (true, true)]
                {
                    step_row(ui, spine_row(s, true).focused(focused).cursor(cursor));
                }
            },
        );
    });
    figures(ui, |ui| {
        figure(
            ui,
            520.0,
            "readouts: inert (no hover, no click) · struck · the loads' count without a control",
            |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                step_row(ui, spine_row(&SPINE[3], true).inert(true));
                step_row(ui, spine_row(&SPINE[1], true).struck(true));
                step_row(ui, spine_row(&SPINE[0], true).members(3).inert(true));
            },
        );
    });
    figures(ui, |ui| {
        figure(
            ui,
            240.0,
            "before a run: no row has a timeline, so the list draws no timeline column",
            |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for s in &SPINE[1..3] {
                    let unrun = Spine {
                        mark: StepMark::NotRun,
                        output: "",
                        timeline: None,
                        ..*s
                    };
                    step_row(ui, spine_row(&unrun, true).timeline_column(false));
                }
            },
        );
    });
    figures(ui, |ui| {
        figure(ui, 120.0, "the thin form; ranking focused", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, s) in SPINE.iter().enumerate() {
                step_mark(ui, s.mark, i == 3);
            }
        });
    });
}

/// A concentric 4 px inset open-place rail (10 px panel corners, 28 px rows,
/// 6 px gliding hover highlight) beside a raised canvas card.
fn rail(ui: &mut egui::Ui, width: f32, tabs: &[(&str, &str, bool, bool)]) -> Option<(usize, bool)> {
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);
    let t = ui.tokens();
    let c = theme::to_color32;
    let card = elevation::card(dark);

    let rail_w = 200.0_f32.min((width - 80.0).max(120.0));
    let gap = 1.0;
    let pad = t.list_inset;
    let rows_h = tabs.len() as f32 * CHROME_MD + tabs.len().saturating_sub(1) as f32 * gap;
    let h = rows_h + 2.0 * pad;
    let (outer, slot) = ui.allocate_exact_size(egui::vec2(width, h), Sense::hover());
    let rail = Rect::from_min_size(outer.min, egui::vec2(rail_w, h));
    let canvas = Rect::from_min_max(
        egui::pos2(rail.right() + t.space[2], outer.top()),
        outer.max,
    );
    let painter = ui.painter();
    let panel_corners = egui::CornerRadius::same(t.radius_panel.round() as u8);
    let ring = c(card.ring);
    let shadow = egui::epaint::Shadow {
        offset: [card.drop.x.round() as i8, card.drop.y.round() as i8],
        blur: card.drop.blur.round() as u8,
        spread: 0,
        color: c(card.drop.colour),
    };
    painter.add(egui::Shape::from(shadow.as_shape(rail, panel_corners)));
    painter.rect(
        rail,
        panel_corners,
        c(sem.surfaces.raised),
        Stroke::new(t.surface_ring, ring),
        StrokeKind::Inside,
    );
    painter.rect(
        canvas,
        panel_corners,
        c(sem.surfaces.raised),
        Stroke::new(t.surface_ring, ring),
        StrokeKind::Inside,
    );
    painter.text(
        canvas.center(),
        egui::Align2::CENTER_CENTER,
        "canvas",
        egui::TextStyle::Body.resolve(ui.style()),
        c(sem.text.muted),
    );

    let inner = rail.shrink(pad);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt(slot.id));
    child.spacing_mut().item_spacing.y = gap;
    row_highlight_scope(&mut child, "rail", t.radius_control, |ui| {
        let mut out = None;
        for (i, (node, activity, current, dirty)) in tabs.iter().enumerate() {
            let r = vertical_tab(
                ui,
                VerticalTab::new(node, activity)
                    .current(*current)
                    .dirty(*dirty)
                    .closable(tabs.len() > 1),
            );
            if r.close_clicked {
                out = Some((i, true));
            } else if r.clicked {
                out = Some((i, false));
            }
        }
        out
    })
}

/// 11 · Vertical tab.
fn vertical_tabs(ui: &mut egui::Ui, state: &mut GalleryState) {
    let places = [
        ("ranking", "Grid", false),
        ("ranking", "Chart", true),
        ("rising", "Grid", false),
        ("join_installs", "Model", true),
        ("analytics_30d", "Grid", false),
    ];
    figures(ui, |ui| {
        figure(
            ui,
            360.0,
            "live: click to make a place current; the close control shows under the pointer, \
             on the current place and with the keys",
            |ui| {
                let tabs: Vec<_> = places
                    .iter()
                    .enumerate()
                    .map(|(i, (n, a, d))| (*n, *a, i == state.place, *d))
                    .collect();
                if let Some((i, close)) = rail(ui, 360.0, &tabs) {
                    if !close {
                        state.place = i;
                    }
                }
            },
        );
        figure(
            ui,
            360.0,
            "rest · current, unsaved · rest · unsaved · rest",
            |ui| {
                let tabs: Vec<_> = places
                    .iter()
                    .enumerate()
                    .map(|(i, (n, a, d))| (*n, *a, i == 1, *d))
                    .collect();
                rail(ui, 360.0, &tabs);
            },
        );
        figure(
            ui,
            360.0,
            "the only place open: current and unsaved, with no close control",
            |ui| {
                rail(ui, 360.0, &[("ranking", "Chart", true, true)]);
            },
        );
    });
}

/// 12 · Run status, and the teaching message.
fn run_statuses(ui: &mut egui::Ui) {
    let width = 640.0;
    let cases = [
        (
            "running",
            RunStatus::Running {
                step: Some("join_installs"),
                done: 3,
                total: 7,
            },
        ),
        (
            "ran, fresh",
            RunStatus::Ran {
                when: "Ran 22 Nov, 14:02",
                age: "3 hours ago",
                mark: StepMark::Ok,
            },
        ),
        (
            "ran, stale",
            RunStatus::Ran {
                when: "Ran 19 Nov, 09:40",
                age: "3 days ago · a source has changed",
                mark: StepMark::Stale,
            },
        ),
        (
            "failed",
            RunStatus::Ran {
                when: "Failed 22 Nov, 14:02",
                age: "at join_installs",
                mark: StepMark::Failed,
            },
        ),
        (
            "not run",
            RunStatus::NotRun {
                label: "Not run yet",
            },
        ),
    ];
    for (caption, status) in cases {
        figures(ui, |ui| {
            figure(ui, width, caption, |ui| {
                band(ui, width, |ui| {
                    // Centred along the band: measured on a pass that is not
                    // painted, then drawn at the middle.
                    let mut measured = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(ui.max_rect())
                            .layout(egui::Layout::left_to_right(egui::Align::Center))
                            .invisible()
                            .sense(Sense::hover()),
                    );
                    let w = run_status(&mut measured, status).rect.width();
                    ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                    run_status(ui, status);
                });
            });
        });
    }

    subheading(ui, "The teaching message");
    figures(ui, |ui| {
        figure(ui, width, "in a status band at the 24 rung", |ui| {
            status_band(ui, width, |ui| {
                ui.add_space(ui.tokens().space[4]);
                teaching_message(ui, "Fold group", "⌥F");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(ui.tokens().space[4]);
                    let secondary = semantic(ui.visuals().dark_mode).text.secondary;
                    ui.label(RichText::new("19,028 rows").color(theme::to_color32(secondary)));
                });
            });
        });
    });
}

/// 14 · Loading: the mark forming, at both rungs, and the still it settles to.
fn loadings(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        figure(ui, 200.0, "beside its words", |ui| {
            loading(ui, Loading::new("Downloading the map"));
        });
        figure(ui, 260.0, "large", |ui| {
            loading(ui, Loading::new("Reading earthquakes_2024.csv").large());
        });
        figure(ui, 260.0, "large, with less motion asked for", |ui| {
            loading(ui, Loading::new("Reading the file").large().still(true));
        });
    });
}

/// 15 · Floating panel.
fn floating_panels(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        figure(
            ui,
            280.0,
            "floating sidebar rail (14px radius, 12px inset)",
            |ui| {
                floating_panel(ui, FloatingPanel::new(), |ui| {
                    ui.label(RichText::new("Recent Protocols").strong());
                    ui.label(
                        RichText::new("earthquakes_2024 · 3 tables")
                            .small()
                            .color(muted(ui)),
                    );
                    ui.label(
                        RichText::new("census_naics · 19,028 rows")
                            .small()
                            .color(muted(ui)),
                    );
                });
            },
        );
    });
}

/// 15 · Splitter.
fn splitters(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            320.0,
            "drag, press arrows when focused, or double-click to reset",
            |ui| {
                ui.allocate_ui(egui::vec2(320.0, 96.0), |ui| {
                    ui.horizontal(|ui| {
                        ui.allocate_ui(egui::vec2(state.split_width, 96.0), |ui| {
                            floating_panel(ui, FloatingPanel::new().outer_inset(false), |ui| {
                                ui.label(format!("Sidebar ({:.0} px)", state.split_width));
                            });
                        });
                        splitter(
                            ui,
                            Splitter::new(140.0)
                                .bounds(96.0, 220.0)
                                .accessible_name("Resize sidebar"),
                            &mut state.split_width,
                        );
                        ui.label(RichText::new("Canvas").small().color(muted(ui)));
                    });
                });
            },
        );
    });
}

/// 15 · Scroll area.
fn scroll_areas(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        figure(
            ui,
            260.0,
            "quiet floating scrollbar; honours reduced motion",
            |ui| {
                floating_panel(ui, FloatingPanel::new().outer_inset(false), |ui| {
                    scroll_area(
                        ui,
                        ScrollArea::vertical()
                            .id_salt("gallery-scroll-area")
                            .max_height(110.0),
                        |ui| {
                            for (name, kind) in [
                                ("install_count", "whole number"),
                                ("growth_30d", "decimal"),
                                ("package_name", "words"),
                                ("updated_at", "date"),
                                ("category", "words"),
                                ("region", "place"),
                                ("score", "decimal"),
                                ("active", "yes / no"),
                            ] {
                                widgets::field_row(ui, name, kind, None, false);
                            }
                        },
                    );
                });
            },
        );
    });
}

/// 15 · Tooltip.
fn tooltips(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        figure(ui, 260.0, "hover or focus to show; Esc dismisses", |ui| {
            ui.horizontal(|ui| {
                let run = button(
                    ui,
                    Button::new("Run")
                        .icon(&icons::PLAYER_PLAY)
                        .weight(Weight::Primary),
                )
                .response;
                tooltip(ui, &run, Tooltip::new("Run the Protocol").keystroke("⌘↩"));

                let refresh = button(
                    ui,
                    Button::icon_only(&icons::REFRESH, "Refresh").weight(Weight::Quiet),
                )
                .response;
                tooltip(ui, &refresh, Tooltip::new("Refresh sources"));
            });
        });
    });
}

/// 15 · Hover card.
fn hover_cards(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            280.0,
            "hover, focus, or click to toggle; Esc dismisses",
            |ui| {
                let trigger = button(ui, Button::new("install_count").weight(Weight::Quiet));
                if trigger.clicked {
                    state.hover_card_open = !state.hover_card_open;
                }
                let card = if state.hover_card_open {
                    HoverCard::new("install_count")
                        .subtitle("whole number · 19,028 rows")
                        .open(true)
                } else {
                    HoverCard::new("install_count").subtitle("whole number · 19,028 rows")
                };
                let r = hover_card(ui, &trigger.response, card, |ui| {
                    ui.label("412 missing values (2.2%). Range 0 to 12,000.");
                });
                if r.dismissed {
                    state.hover_card_open = false;
                }
            },
        );
    });
}

/// 15 · Number ticker.
fn number_tickers(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            320.0,
            "320 ms ease-out counter; snaps on reduced motion",
            |ui| {
                ui.horizontal(|ui| {
                    number_ticker(
                        ui,
                        "gallery-rows",
                        NumberTicker::new(state.ticker_rows)
                            .suffix(" rows")
                            .strong(true),
                    );
                    ui.add_space(ui.tokens().space[4]);
                    number_ticker(
                        ui,
                        "gallery-pct",
                        NumberTicker::new(98.4)
                            .decimals(1)
                            .suffix("%")
                            .monospace(true),
                    );
                    ui.add_space(ui.tokens().space[4]);
                    if button(ui, Button::new("Filter").dense()).clicked {
                        state.ticker_rows = if (state.ticker_rows - 19_028.0).abs() < 1.0 {
                            1_204.0
                        } else {
                            19_028.0
                        };
                    }
                });
            },
        );
    });
}

/// 16 · Switch.
fn switches(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            260.0,
            "live toggle, eases smoothly or snaps on reduced motion",
            |ui| {
                let r = switch(ui, Switch::new(state.switch_on).label("Auto-run on save"));
                if r.changed {
                    state.switch_on = r.checked;
                }
                switch(
                    ui,
                    Switch::new(false)
                        .label("Read-only Protocol")
                        .unavailable("This Protocol is read-only."),
                );
            },
        );
    });
}

/// 16 · Checkbox.
fn checkboxes(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            260.0,
            "unchecked, checked, and indeterminate states",
            |ui| {
                let r = checkbox(
                    ui,
                    Checkbox::new(state.check_state).label("Include missing rows"),
                );
                if r.changed {
                    state.check_state = r.state;
                }
                checkbox(
                    ui,
                    Checkbox::new(CheckState::Checked)
                        .label("Locked column")
                        .unavailable("Primary key columns cannot be hidden."),
                );
            },
        );
    });
}

/// 16 · Select.
fn selects(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            240.0,
            "click or press arrows to open; Esc returns focus to trigger",
            |ui| {
                let opts = [
                    SelectOption::new("Count"),
                    SelectOption::new("Sum"),
                    SelectOption::new("Median"),
                    SelectOption::new("Standard deviation"),
                ];
                let r = select(
                    ui,
                    Select::new("gallery-select", &opts, state.select_choice)
                        .open(state.select_open)
                        .accessible_name("Aggregate"),
                );
                state.select_open = r.open;
                if let Some(pick) = r.changed {
                    state.select_choice = Some(pick);
                }
            },
        );
    });
}

/// 16 · Combobox.
fn comboboxes(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            260.0,
            "searchable multi-select; type to filter, Enter toggles, Esc closes",
            |ui| {
                let opts = [
                    SelectOption::new("magnitude"),
                    SelectOption::new("depth_km"),
                    SelectOption::new("region_name"),
                    SelectOption::new("recorded_at"),
                ];
                let r = combobox(
                    ui,
                    Combobox::new("gallery-combo", &opts, &mut state.combo_query)
                        .selected_many(&state.combo_picks)
                        .open(state.combo_open)
                        .accessible_name("Columns"),
                );
                state.combo_open = r.open;
                if let Some(idx) = r.changed {
                    if let Some(pos) = state.combo_picks.iter().position(|&v| v == idx) {
                        state.combo_picks.remove(pos);
                    } else {
                        state.combo_picks.push(idx);
                    }
                }
            },
        );
    });
}

/// 16 · Filter menu.
fn filter_menus(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            260.0,
            "search, checkable values with tabular counts, and Clear all",
            |ui| {
                let opts = [
                    FilterOption::new("Pacific", state.filter_checked[0]).count(1_204),
                    FilterOption::new("Atlantic", state.filter_checked[1]).count(384),
                    FilterOption::new("Indian", state.filter_checked[2]).count(192),
                ];
                let r = filter_menu(
                    ui,
                    FilterMenu::new("gallery-filter", "Region", &opts, &mut state.filter_query)
                        .open(state.filter_open),
                );
                state.filter_open = r.open;
                if let Some(i) = r.toggled {
                    state.filter_checked[i] = !state.filter_checked[i];
                }
                if r.cleared {
                    state.filter_checked = [false; 3];
                }
            },
        );
    });
}

/// 16 · Tag input.
fn tag_inputs(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            340.0,
            "type and press Enter to add, Backspace on empty removes last chip",
            |ui| {
                let items: Vec<TagItem<'_>> = state
                    .tags
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let item = TagItem::new(s.as_str());
                        if i % 2 == 1 {
                            item.neutral()
                        } else {
                            item
                        }
                    })
                    .collect();
                let r = tag_input(
                    ui,
                    TagInput::new("gallery-tags", &items, &mut state.tag_draft)
                        .placeholder("+ Add filter…")
                        .accessible_name("Active filters"),
                );
                if let Some(idx) = r.removed {
                    state.tags.remove(idx);
                }
                if let Some(added) = r.added {
                    state.tags.push(added);
                    state.tag_draft.clear();
                }
            },
        );
    });
}

/// 16 · Toggle group.
fn toggle_groups(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            280.0,
            "single Tab stop; arrows rove across items, Space toggles",
            |ui| {
                let items = [
                    ToggleItem::new("Bar", state.toggle_marks[0]).icon(&icons::CHART_BAR),
                    ToggleItem::new("Line", state.toggle_marks[1]).icon(&icons::CHART_LINE),
                    ToggleItem::new("Dots", state.toggle_marks[2]).icon(&icons::CHART_DOTS),
                ];
                let r = toggle_group(ui, ToggleGroup::new(&items).accessible_name("Chart marks"));
                if let Some(idx) = r.toggled {
                    state.toggle_marks[idx] = !state.toggle_marks[idx];
                }
            },
        );
    });
}

/// 16 · Number input.
fn number_inputs(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            220.0,
            "tabular monospaced digits, unit suffix, steppers, and ArrowUp/Down",
            |ui| {
                number_input(
                    ui,
                    NumberInput::new("gallery-bins", &mut state.bins_value)
                        .min(5.0)
                        .max(100.0)
                        .step(5.0)
                        .unit("bins")
                        .help("Between 5 and 100 bins.")
                        .accessible_name("Histogram bins"),
                );
            },
        );
    });
}

/// 16 · Context menu.
fn context_menus(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            280.0,
            "right-click or press Shift+F10 on the trigger; Esc returns focus",
            |ui| {
                let trigger = button(ui, Button::new("magnitude · right-click or click"));
                if trigger.clicked {
                    state.ctx_open_at = if state.ctx_open_at.is_some() {
                        None
                    } else {
                        Some(trigger.response.rect.left_bottom())
                    };
                }
                let entries = [
                    ContextMenuEntry::item(MenuItem::new("Sort ascending").keystroke("↑")),
                    ContextMenuEntry::item(MenuItem::new("Filter values…")),
                    ContextMenuEntry::separator(),
                    ContextMenuEntry::item(MenuItem::new("Hide column")),
                ];
                let r = context_menu(
                    ui,
                    &trigger.response,
                    ContextMenu::new("gallery-ctx", &entries).open_at(state.ctx_open_at),
                );
                state.ctx_open_at = r.open_at;
            },
        );
    });
}

/// 17 · Live step card.
fn live_step_cards(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            340.0,
            "live state toggle; 0 px header jump across all five states",
            |ui| {
                let state_opts = [
                    SegmentedOption::new("Idle"),
                    SegmentedOption::new("Running"),
                    SegmentedOption::new("Done"),
                    SegmentedOption::new("Failed"),
                    SegmentedOption::new("Skipped"),
                ];
                let idx = match state.step_card_state {
                    StepCardState::Idle => 0,
                    StepCardState::Running => 1,
                    StepCardState::Done => 2,
                    StepCardState::Failed => 3,
                    StepCardState::Skipped => 4,
                };
                if let Some(pick) = segmented(
                    ui,
                    Segmented::new(&state_opts, idx).accessible_name("Step card state"),
                )
                .clicked
                {
                    state.step_card_state = match pick {
                        0 => StepCardState::Idle,
                        1 => StepCardState::Running,
                        2 => StepCardState::Done,
                        3 => StepCardState::Failed,
                        _ => StepCardState::Skipped,
                    };
                }
                ui.add_space(ui.tokens().space[2]);
                let r = live_step_card(
                    ui,
                    "gallery-live-step",
                    LiveStepCard::new("Aggregate regions", state.step_card_state)
                        .phrase("Matching ISO codes…")
                        .duration_ms(1_420)
                        .summary("19,028 rows")
                        .error("Timed out after 10s.")
                        .open(state.step_card_open)
                        .collapsible(true),
                    |ui| {
                        ui.label(
                            RichText::new("SELECT region, count(*) FROM joined GROUP BY 1")
                                .monospace()
                                .small(),
                        );
                    },
                );
                if r.toggled {
                    state.step_card_open = r.open;
                }
                if r.retried {
                    state.step_card_state = StepCardState::Running;
                }
            },
        );
        figure(ui, 340.0, "skipped step with readable muted ink", |ui| {
            live_step_card(
                ui,
                "gallery-skipped-step",
                LiveStepCard::new("Export weekly CSV", StepCardState::Skipped),
                |_| {},
            );
        });
    });
}

/// 17 · Decision card.
fn decision_cards(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            340.0,
            "inline choice settles in place with Undo",
            |ui| {
                let r = decision_card(
                    ui,
                    DecisionCard::new("Join on iso3?", state.decision_outcome)
                        .body("Matches 99.4% of rows cleanly against countries.")
                        .accept_label("Apply join")
                        .dismiss_label("Keep separate")
                        .accepted_summary("Applied join on iso3")
                        .dismissed_summary("Kept tables separate"),
                );
                if r.changed {
                    state.decision_outcome = r.outcome;
                }
            },
        );
    });
}

/// 17 · Change summary.
fn change_summaries(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        figure(
            ui,
            360.0,
            "post-run deltas and Before-vs-Now field diffs",
            |ui| {
                let items = [
                    ChangeItem::new("new rows")
                        .delta("+142")
                        .tone(ChangeTone::Added),
                    ChangeItem::new("recorded_at")
                        .before("Text")
                        .after("Date")
                        .tone(ChangeTone::Modified),
                    ChangeItem::new("unmatched on iso3")
                        .delta("3 rows")
                        .tone(ChangeTone::Warning),
                ];
                change_summary(ui, ChangeSummary::new("Since last run", &items));
            },
        );
    });
}

/// 17 · Recommendation card.
fn recommendation_cards(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            340.0,
            "calm Cobalt-soft suggestion with Try and Dismiss",
            |ui| {
                if state.rec_dismissed {
                    if button(ui, Button::new("Restore suggestion").dense()).clicked {
                        state.rec_dismissed = false;
                    }
                } else {
                    let r = recommendation_card(
                        ui,
                        RecommendationCard::new("Plot magnitude by depth", "Try chart")
                            .eyebrow("Suggested chart")
                            .icon(&icons::CHART_DOTS)
                            .body("Both columns are numeric with low missingness.")
                            .dismissible(true),
                    );
                    if r.activated {
                        state
                            .toasts
                            .push(Toast::new(Severity::Info, "Previewing magnitude by depth"));
                    }
                    if r.dismissed {
                        state.rec_dismissed = true;
                    }
                }
            },
        );
    });
}

/// 17 · Empty state.
fn empty_states(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(
            ui,
            340.0,
            "centred next move with primary and secondary actions",
            |ui| {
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
                    state
                        .toasts
                        .push(Toast::new(Severity::Info, "Opening file picker"));
                }
                if r.secondary_clicked {
                    state
                        .toasts
                        .push(Toast::new(Severity::Info, "Opening example Protocol"));
                }
            },
        );
    });
}

/// 17 · Skeleton.
fn skeletons(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        figure(
            ui,
            260.0,
            "text lines; calm shimmer starts after 100 ms, snaps under reduced motion",
            |ui| {
                skeleton(
                    ui,
                    "gallery-sk-lines",
                    Skeleton::new(SkeletonShape::Lines(3)),
                );
            },
        );
        figure(ui, 260.0, "card placeholder", |ui| {
            skeleton(ui, "gallery-sk-card", Skeleton::new(SkeletonShape::Card));
        });
        figure(ui, 260.0, "chart placeholder", |ui| {
            skeleton(ui, "gallery-sk-chart", Skeleton::new(SkeletonShape::Chart));
        });
    });
}

/// What stands straight on the window's frame.
fn on_frame(ui: &mut egui::Ui) {
    band(ui, 640.0, |ui| {
        button(ui, Button::new("Share").weight(Weight::Quiet).on_frame());
        button(
            ui,
            Button::new("Run").weight(Weight::Primary).keystroke("⌘↩"),
        );
        step_mark(ui, ThinMark::new(StepMark::Ok).on_frame(), false);
    });
}

/// 13 · Callout.
fn callouts(ui: &mut egui::Ui) {
    figures(ui, |ui| {
        figure(ui, 360.0, "warning, title and wrapped body", |ui| {
            Callout::new(CalloutTone::Warning, "ledger.parquet can't travel")
                .body(
                    "This file is 42 MB, over the 10 MB limit, and only lives on this Mac. \
                     A copy the receiver points at would make a different Protocol.",
                )
                .show(ui);
        });
        figure(ui, 360.0, "info, title and wrapped body", |ui| {
            Callout::new(CalloutTone::Info, "Original files stay where they are")
                .body(
                    "Bringing files in copies them into the Protocol folder. Later edits to \
                     the originals won't reach this Protocol.",
                )
                .show(ui);
        });
    });
    figures(ui, |ui| {
        figure(ui, 360.0, "info, title only", |ui| {
            Callout::new(
                CalloutTone::Info,
                "Results travel so charts draw before Trust.",
            )
            .show(ui);
        });
    });
}

/// The three treatments together, with the line tabs; then one row of labels
/// with and without descenders, to show they share one baseline.
fn together(ui: &mut egui::Ui, state: &mut GalleryState) {
    figures(ui, |ui| {
        figure(ui, 240.0, "line tabs: a bar under the word", |ui| {
            line_tabs(ui, LineTabs::new(&["Run log", "Problems", "Editor"], 0));
        });
        figure(ui, 240.0, "ribbon tabs: a cell joined to its row", |ui| {
            let stages = [
                RibbonTab::new("Bring in"),
                RibbonTab::new("Shape"),
                RibbonTab::new("Model"),
            ];
            ribbon_tabs(ui, RibbonTabs::new(&stages, Some(TabPick::Stage(1))));
        });
    });
    figures(ui, |ui| {
        figure(
            ui,
            240.0,
            "segmented control: gliding inset pill on a sunken track",
            |ui| {
                let options = [
                    SegmentedOption::new("Grid").keystroke("G"),
                    SegmentedOption::new("Chart").keystroke("C"),
                ];
                segmented(ui, Segmented::new(&options, 0).accessible_name("View"));
            },
        );
        figure(
            ui,
            260.0,
            "vertical tabs: concentric selected pill in an inset rail",
            |ui| {
                rail(
                    ui,
                    260.0,
                    &[
                        ("ranking", "Grid", false, false),
                        ("ranking", "Chart", true, false),
                        ("rising", "Grid", false, false),
                    ],
                );
            },
        );
    });

    subheading(ui, "One baseline");
    figures(ui, |ui| {
        figure(
            ui,
            900.0,
            "labels with and without descenders share one baseline, cap height centred",
            |ui| {
                ui.horizontal(|ui| {
                    ui.allocate_ui(egui::vec2(380.0, ROW_GRID), |ui| {
                        let names = ["Log", "Quality", "Rows", "Editor", "Versions"];
                        if let Some(i) =
                            line_tabs(ui, LineTabs::new(&names, state.line_tab.min(4))).clicked
                        {
                            state.line_tab = i;
                        }
                    });
                    button(ui, Button::new("Log"));
                    button(ui, Button::new("Rows"));
                    button(ui, Button::new("Log").weight(Weight::Quiet));
                    button(ui, Button::new("Rows").weight(Weight::Primary));
                });
            },
        );
    });
}
