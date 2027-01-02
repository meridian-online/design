//! The overlay/picker primitives drawn for real, headlessly.
//!
//! The unit tests beside each module assert the pure logic (selection
//! wrapping, banner dedup, token resolution); these run a live
//! `egui::Context` through `egui_kittest` and drive the primitives the way a
//! user would — typing, arrows, enter, escape, hover, clicks — on the CPU
//! tessellation path only, so they are green on a headless CI runner with no
//! GPU and carry no pixel baselines.

mod common;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use meridian_egui::{
    card_frame, key_chip, list_row, theme, ListRow, MeridianUi, ModalChrome, ModalLayer,
    ModalWidth, Mode, Notification, NotificationAction, NotificationActionClick, NotificationId,
    NotificationLayer, NotificationLayerResponse, Picker, PickerDelegate, PickerEvent, PickerHint,
    PickerOutcome, PickerRow, RowHeight, Severity, Toast, ToastLayer, Weight,
};

/// A flat list delegate with case-insensitive substring filtering — the
/// jump-list shape, and enough of the palette shape to drive the chrome.
struct JumpList {
    items: Vec<&'static str>,
    matches: Vec<usize>,
    confirmed: Option<(Option<usize>, String)>,
    dismissed: bool,
}

impl JumpList {
    fn new(items: Vec<&'static str>) -> Self {
        Self {
            matches: (0..items.len()).collect(),
            items,
            confirmed: None,
            dismissed: false,
        }
    }
}

impl PickerDelegate for JumpList {
    fn update_query(&mut self, query: &str) {
        let needle = query.to_lowercase();
        self.matches = (0..self.items.len())
            .filter(|&i| self.items[i].to_lowercase().contains(&needle))
            .collect();
    }
    fn match_count(&self) -> usize {
        self.matches.len()
    }
    fn row(&self, index: usize) -> PickerRow {
        PickerRow::new(self.items[self.matches[index]])
    }
    fn confirm(&mut self, index: Option<usize>, query: &str) -> PickerOutcome {
        self.confirmed = Some((index, query.to_owned()));
        PickerOutcome::Close
    }
    fn dismiss(&mut self) {
        self.dismissed = true;
    }
}

struct PickerFixture {
    picker: Picker<JumpList>,
    last_event: Option<PickerEvent>,
}

fn picker_harness() -> Harness<'static, PickerFixture> {
    Harness::new_ui_state(
        |ui, s: &mut PickerFixture| {
            theme::apply(ui.ctx(), Mode::Light);
            let r = s.picker.show(ui);
            if r.event.is_some() {
                s.last_event = r.event;
            }
        },
        PickerFixture {
            picker: Picker::new(JumpList::new(vec!["alpha", "beta", "gamma"])),
            last_event: None,
        },
    )
}

#[test]
fn picker_lists_every_match_before_any_query() {
    let mut harness = picker_harness();
    harness.run();
    harness.get_by_label("alpha");
    harness.get_by_label("beta");
    harness.get_by_label("gamma");
}

#[test]
fn typing_filters_the_list_through_the_delegate() {
    let mut harness = picker_harness();
    harness.run();
    // The picker focuses its own query line on first show; typed text lands
    // there without any clicking.
    harness.event(egui::Event::Text("ga".to_owned()));
    harness.run();
    harness.get_by_label("gamma");
    assert!(harness.query_by_label("alpha").is_none());
    assert!(harness.query_by_label("beta").is_none());
    assert_eq!(harness.state().picker.query(), "ga");
}

/// Draws nothing until `picker` is filled, so a test chooses the frame of the
/// first show: the harness draws a frame of its own before a test can send it
/// an event.
struct FirstShow {
    picker: Option<Picker<JumpList>>,
    in_modal: bool,
    focused_after_first: Option<bool>,
}

fn first_show_harness(in_modal: bool) -> Harness<'static, FirstShow> {
    let mut harness = Harness::new_ui_state(
        |ui, s: &mut FirstShow| {
            theme::apply(ui.ctx(), Mode::Light);
            let Some(picker) = s.picker.as_mut() else {
                return;
            };
            if s.in_modal {
                ModalLayer::show(ui.ctx(), "first-show", &ModalChrome::new(), |ui| {
                    picker.show(ui)
                });
            } else {
                picker.show(ui);
            }
            s.focused_after_first
                .get_or_insert(ui.memory(|m| m.focused().is_some()));
        },
        FirstShow {
            picker: None,
            in_modal,
            focused_after_first: None,
        },
    );
    harness.run();
    harness.state_mut().picker = Some(Picker::new(JumpList::new(vec!["alpha", "beta", "gamma"])));
    harness
}

#[test]
fn text_in_the_frame_of_the_first_show_lands_in_the_query() {
    // In a modal too: a modal's first pass only measures it, with its contents
    // disabled, and that is the pass the frame's events arrive in.
    for in_modal in [false, true] {
        let mut harness = first_show_harness(in_modal);
        harness.event(egui::Event::Text("g".to_owned()));
        harness.step();
        let query = |h: &Harness<'_, FirstShow>| {
            let picker = h.state().picker.as_ref().expect("shown");
            (picker.query().to_owned(), picker.delegate.matches.clone())
        };
        assert_eq!(
            query(&harness),
            ("g".to_owned(), vec![2]),
            "in_modal: {in_modal}"
        );
        assert_eq!(harness.state().focused_after_first, Some(true));

        // The line keeps the keys, and the next character goes after the first.
        harness.event(egui::Event::Text("a".to_owned()));
        harness.run();
        assert_eq!(
            query(&harness),
            ("ga".to_owned(), vec![2]),
            "in_modal: {in_modal}"
        );
    }
}

#[test]
fn a_press_elsewhere_in_the_frame_of_the_first_show_leaves_the_query_focused() {
    // A picker opened by a click is first drawn with that click still in the
    // frame's input, and egui takes focus from a field the click is outside.
    let mut harness = first_show_harness(false);
    let pos = egui::pos2(5.0, 500.0);
    // Straight into the input: `Harness::event` gives each event its own frame.
    let events = &mut harness.input_mut().events;
    events.push(egui::Event::PointerMoved(pos));
    events.extend([true, false].map(|pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }));
    harness.step();
    assert_eq!(harness.state().focused_after_first, Some(true));
    harness.run();
    harness.event(egui::Event::Text("ga".to_owned()));
    harness.run();
    let picker = harness.state().picker.as_ref().expect("shown");
    assert_eq!(picker.query(), "ga");
}

#[test]
fn arrows_move_the_selection_and_enter_confirms_it() {
    let mut harness = picker_harness();
    harness.run();
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    assert_eq!(harness.state().picker.selected(), 1);
    harness.key_press(egui::Key::Enter);
    harness.run();
    let state = harness.state();
    assert_eq!(state.last_event, Some(PickerEvent::Confirmed));
    assert_eq!(
        state.picker.delegate.confirmed,
        Some((Some(1), String::new()))
    );
}

#[test]
fn escape_dismisses_and_tells_the_delegate() {
    let mut harness = picker_harness();
    harness.run();
    harness.key_press(egui::Key::Escape);
    harness.run();
    let state = harness.state();
    assert_eq!(state.last_event, Some(PickerEvent::Dismissed));
    assert!(state.picker.delegate.dismissed);
    assert!(state.picker.delegate.confirmed.is_none());
}

#[test]
fn clicking_a_row_confirms_that_row() {
    let mut harness = picker_harness();
    harness.run();
    harness.get_by_label("beta").click();
    harness.run();
    let state = harness.state();
    assert_eq!(state.last_event, Some(PickerEvent::Confirmed));
    assert_eq!(
        state.picker.delegate.confirmed,
        Some((Some(1), String::new()))
    );
}

/// The grouped read-only-sheet shape: sections with headers, filtering keeps
/// each surviving section's header on its first surviving row.
struct GroupedSheet {
    /// `(section, label)` pairs, in section order.
    items: Vec<(&'static str, &'static str)>,
    matches: Vec<usize>,
}

impl GroupedSheet {
    fn new(items: Vec<(&'static str, &'static str)>) -> Self {
        Self {
            matches: (0..items.len()).collect(),
            items,
        }
    }
}

impl PickerDelegate for GroupedSheet {
    fn update_query(&mut self, query: &str) {
        let needle = query.to_lowercase();
        self.matches = (0..self.items.len())
            .filter(|&i| self.items[i].1.to_lowercase().contains(&needle))
            .collect();
    }
    fn match_count(&self) -> usize {
        self.matches.len()
    }
    fn row(&self, index: usize) -> PickerRow {
        PickerRow::new(self.items[self.matches[index]].1)
    }
    fn confirm(&mut self, _index: Option<usize>, _query: &str) -> PickerOutcome {
        PickerOutcome::Close
    }
    fn header_before(&self, index: usize) -> Option<String> {
        let section = self.items[self.matches[index]].0;
        let first_of_section = index == 0 || self.items[self.matches[index - 1]].0 != section;
        first_of_section.then(|| section.to_owned())
    }
}

#[test]
fn grouped_headers_render_once_per_section_and_follow_the_filter() {
    let mut harness = Harness::new_ui_state(
        |ui, picker: &mut Picker<GroupedSheet>| {
            theme::apply(ui.ctx(), Mode::Light);
            picker.show(ui);
        },
        Picker::new(GroupedSheet::new(vec![
            ("Recent", "alpha.csv"),
            ("Recent", "beta.csv"),
            ("Pinned", "gamma.csv"),
        ])),
    );
    harness.run();
    // `get_by_label` panics on duplicates, so each hit also asserts the
    // header rendered exactly once — before its section, not per row.
    harness.get_by_label("Recent");
    harness.get_by_label("Pinned");
    harness.get_by_label("alpha.csv");
    harness.get_by_label("beta.csv");
    harness.get_by_label("gamma.csv");

    // Filtering to the second section re-derives the headers: "Pinned" now
    // heads the first visible row and "Recent" is gone with its rows.
    harness.event(egui::Event::Text("gamma".to_owned()));
    harness.run();
    harness.get_by_label("Pinned");
    harness.get_by_label("gamma.csv");
    assert!(harness.query_by_label("Recent").is_none());
    assert!(harness.query_by_label("alpha.csv").is_none());
}

/// The typed-value-prompt shape: zero matches by design, the query is the
/// value, validation narrates through `hint`.
struct DurationPrompt {
    hint: Option<PickerHint>,
    value: Option<String>,
}

impl DurationPrompt {
    fn new() -> Self {
        let mut prompt = Self {
            hint: None,
            value: None,
        };
        prompt.update_query("");
        prompt
    }

    fn valid(query: &str) -> bool {
        query
            .strip_suffix("ms")
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    }
}

impl PickerDelegate for DurationPrompt {
    fn update_query(&mut self, query: &str) {
        self.hint = if query.is_empty() {
            Some(PickerHint::Info("for example 250ms".to_owned()))
        } else if Self::valid(query) {
            None
        } else {
            Some(PickerHint::Error("enter a duration in ms".to_owned()))
        };
    }
    fn match_count(&self) -> usize {
        0
    }
    fn row(&self, _index: usize) -> PickerRow {
        unreachable!("a typed-value prompt never has matches")
    }
    fn confirm(&mut self, _index: Option<usize>, query: &str) -> PickerOutcome {
        if Self::valid(query) {
            self.value = Some(query.to_owned());
            PickerOutcome::Close
        } else {
            PickerOutcome::KeepOpen
        }
    }
    fn empty_text(&self) -> Option<String> {
        None
    }
    fn hint(&self) -> Option<PickerHint> {
        self.hint.clone()
    }
}

#[test]
fn a_typed_value_prompt_narrates_through_the_hint_line() {
    let mut harness = Harness::new_ui_state(
        |ui, s: &mut PromptFixture| {
            theme::apply(ui.ctx(), Mode::Light);
            let r = s.picker.show(ui);
            if r.event.is_some() {
                s.last_event = r.event;
            }
        },
        PromptFixture {
            picker: Picker::new(DurationPrompt::new()),
            last_event: None,
        },
    );
    harness.run();
    // The info hint renders under the query line; the empty state is
    // suppressed (`empty_text` = None), not narrated as "no matches".
    harness.get_by_label("for example 250ms");
    assert!(harness.query_by_label("No matches").is_none());

    // An invalid value swaps the hint to the error line, and enter keeps the
    // prompt open instead of confirming.
    harness.event(egui::Event::Text("42".to_owned()));
    harness.run();
    harness.get_by_label("enter a duration in ms");
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(harness.state().last_event, None, "invalid value keeps open");

    // Completing the value clears the hint; enter now confirms the raw query.
    harness.event(egui::Event::Text("ms".to_owned()));
    harness.run();
    assert!(harness.query_by_label("enter a duration in ms").is_none());
    assert!(harness.query_by_label("for example 250ms").is_none());
    harness.key_press(egui::Key::Enter);
    harness.run();
    let state = harness.state();
    assert_eq!(state.last_event, Some(PickerEvent::Confirmed));
    assert_eq!(state.picker.delegate.value, Some("42ms".to_owned()));
}

struct PromptFixture {
    picker: Picker<DurationPrompt>,
    last_event: Option<PickerEvent>,
}

struct BoxedFixture {
    picker: Picker<Box<dyn PickerDelegate>>,
    last_event: Option<PickerEvent>,
}

#[test]
fn one_boxed_slot_drives_the_full_chrome() {
    // The one-modal-slot pattern the docs advertise, drawn for real: the
    // delegate lives behind `Box<dyn PickerDelegate>` and the picker still
    // lists, filters, and confirms through it.
    let mut harness = Harness::new_ui_state(
        |ui, s: &mut BoxedFixture| {
            theme::apply(ui.ctx(), Mode::Light);
            let r = s.picker.show(ui);
            if r.event.is_some() {
                s.last_event = r.event;
            }
        },
        BoxedFixture {
            picker: Picker::new(Box::new(JumpList::new(vec!["alpha", "beta"]))),
            last_event: None,
        },
    );
    harness.run();
    harness.get_by_label("alpha");
    harness.event(egui::Event::Text("be".to_owned()));
    harness.run();
    harness.get_by_label("beta");
    assert!(harness.query_by_label("alpha").is_none());
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(harness.state().last_event, Some(PickerEvent::Confirmed));
}

#[test]
fn modal_layer_draws_the_chrome_and_escape_dismisses() {
    struct S {
        open: bool,
    }
    let mut harness = Harness::new_ui_state(
        |ui, s: &mut S| {
            theme::apply(ui.ctx(), Mode::Light);
            if s.open {
                let r = ModalLayer::show(
                    ui.ctx(),
                    "test_modal",
                    &ModalChrome::new()
                        .title("Rename dataset")
                        .enter_hint("apply"),
                    |ui| ui.label("Body content"),
                );
                if r.dismissed {
                    s.open = false;
                }
            }
        },
        S { open: true },
    );
    harness.run();
    harness.get_by_label("Rename dataset");
    harness.get_by_label("Body content");
    // The one escape-affordance treatment: keycap chip plus verb.
    harness.get_by_label("Esc");
    harness.get_by_label("close");
    harness.get_by_label("Enter");
    harness.get_by_label("apply");

    harness.key_press(egui::Key::Escape);
    harness.run();
    assert!(!harness.state().open, "escape closes via `dismissed`");
    assert!(harness.query_by_label("Rename dataset").is_none());
}

#[test]
fn a_picker_inside_the_modal_layer_reports_the_escape_itself() {
    struct S {
        picker: Picker<JumpList>,
        open: bool,
    }
    let mut harness = Harness::new_ui_state(
        |ui, s: &mut S| {
            theme::apply(ui.ctx(), Mode::Light);
            if s.open {
                let r = ModalLayer::show(ui.ctx(), "palette", &ModalChrome::new(), |ui| {
                    s.picker.show(ui)
                });
                if r.dismissed || r.inner.event.is_some() {
                    s.open = false;
                }
            }
        },
        S {
            picker: Picker::new(JumpList::new(vec!["alpha", "beta"])),
            open: true,
        },
    );
    harness.run();
    harness.get_by_label("alpha");
    harness.key_press(egui::Key::Escape);
    harness.run();
    assert!(!harness.state().open);
    assert!(harness.state().picker.delegate.dismissed);
}

#[test]
fn list_row_reveals_affordances_by_visibility_on_hover() {
    let mut harness = Harness::new_ui(|ui| {
        theme::apply(ui.ctx(), Mode::Light);
        list_row(ui, ListRow::new(RowHeight::Comfortable), |ui, state| {
            ui.label("Row A");
            // Visibility-based reveal: the widget exists only while the row
            // is hovered. There is no zero-opacity phantom keeping a hover
            // target alive — the row itself is the sensor.
            if state.hovered {
                let _ = ui.small_button("Remove");
            }
        });
    });
    harness.run();
    assert!(
        harness.query_by_label("Remove").is_none(),
        "affordance absent until hover"
    );
    harness.get_by_label("Row A").hover();
    harness.run();
    harness.get_by_label("Remove");
}

#[test]
fn notification_layer_renders_the_replacing_banner_only() {
    let mut layer = NotificationLayer::new();
    let id = NotificationId::composite("publish", "upload");
    layer.raise(Notification::new(id, Severity::Error, "upload failed"));
    layer.raise(Notification::new(
        id,
        Severity::Error,
        "upload failed: retry 2",
    ));

    let mut harness = Harness::new_ui_state(
        |ui, layer: &mut NotificationLayer| {
            theme::apply(ui.ctx(), Mode::Light);
            layer.show(ui.ctx());
        },
        layer,
    );
    harness.run();
    harness.get_by_label("upload failed: retry 2");
    assert!(harness.query_by_label("upload failed").is_none());
    assert_eq!(harness.state().len(), 1);
}

#[test]
fn notification_banner_dismiss_button_removes_it() {
    let mut layer = NotificationLayer::new();
    layer.raise(Notification::new(
        NotificationId::new("solo"),
        Severity::Info,
        "one banner",
    ));
    let mut harness = Harness::new_ui_state(
        |ui, layer: &mut NotificationLayer| {
            theme::apply(ui.ctx(), Mode::Light);
            layer.show(ui.ctx());
        },
        layer,
    );
    harness.run();
    harness.get_by_label("Dismiss").click();
    harness.run();
    assert!(harness.state().is_empty());
    assert!(harness.query_by_label("one banner").is_none());
}

#[test]
fn toast_layer_renders_queued_toasts() {
    let mut layer = ToastLayer::new();
    layer.push(Toast::new(Severity::Success, "dataset saved"));
    let mut harness = Harness::new_ui_state(
        |ui, layer: &mut ToastLayer| {
            theme::apply(ui.ctx(), Mode::Light);
            layer.show(ui.ctx());
        },
        layer,
    );
    harness.run();
    harness.get_by_label("dataset saved");
}

/// A button filling the window's bottom-right corner, under the toasts: the
/// toast layer, and how many clicks the button took.
fn button_under_toasts(texts: &[&str]) -> Harness<'static, (ToastLayer, usize)> {
    let mut layer = ToastLayer::with_duration(600.0);
    for text in texts {
        layer.push(Toast::new(Severity::Success, *text));
    }
    let mut harness = Harness::builder()
        .with_size(egui::vec2(900.0, 700.0))
        .build_ui_state(
            |ui, (layer, clicks): &mut (ToastLayer, usize)| {
                theme::apply(ui.ctx(), Mode::Light);
                let corner = egui::Rect::from_min_max(egui::pos2(300.0, 400.0), WINDOW.max);
                if ui.put(corner, egui::Button::new("beneath")).clicked() {
                    *clicks += 1;
                }
                layer.show(ui.ctx());
            },
            (layer, 0),
        );
    harness.run();
    harness
}

const WINDOW: egui::Rect = egui::Rect {
    min: egui::Pos2::ZERO,
    max: egui::pos2(900.0, 700.0),
};

/// The toast cards a light frame painted, top to bottom.
fn toast_cards<S>(harness: &Harness<'_, S>) -> Vec<egui::Rect> {
    let sem = meridian_design::semantic(false);
    boxes_of(
        harness,
        theme::to_color32(sem.surfaces.overlay),
        meridian_design::radius::PANEL,
    )
}

#[test]
fn a_click_on_a_toast_lands_on_the_control_beneath_it() {
    let mut harness = button_under_toasts(&["dataset saved"]);
    let card = toast_cards(&harness)[0];
    // The words, the severity dot and the bare card: each is a place egui could
    // have put a widget of its own.
    let label = harness.get_by_label("dataset saved").rect();
    let dot = egui::pos2(card.left() + 14.0, card.center().y);
    let bare = card.min + egui::vec2(3.0, 3.0);
    for (n, at) in [label.center(), dot, bare].into_iter().enumerate() {
        harness.hover_at(at);
        harness.run();
        harness.drag_at(at);
        harness.run();
        harness.drop_at(at);
        harness.run();
        assert_eq!(harness.state().1, n + 1, "the click at {at:?} was lost");
        assert_eq!(harness.state().0.len(), 1, "the toast is still up");
    }
}

#[test]
fn a_modal_opened_after_a_toast_is_drawn_over_it() {
    let mut layer = ToastLayer::with_duration(600.0);
    layer.push(Toast::new(Severity::Success, "dataset saved"));
    let mut harness = Harness::new_ui_state(
        |ui, (layer, open): &mut (ToastLayer, bool)| {
            theme::apply(ui.ctx(), Mode::Light);
            layer.show(ui.ctx());
            if *open {
                ModalLayer::show(ui.ctx(), "after", &ModalChrome::new(), |ui| {
                    ui.label("modal body")
                });
            }
        },
        (layer, false),
    );
    harness.run();
    harness.state_mut().1 = true;
    harness.run();
    let texts: Vec<String> = common::text_baselines(&harness)
        .into_iter()
        .map(|(text, _)| text)
        .collect();
    let at = |want: &str| texts.iter().position(|t| t == want).expect(want);
    assert!(at("dataset saved") < at("modal body"), "{texts:?}");
}

#[test]
fn a_long_toast_wraps_inside_the_banner_width() {
    let path = format!("Moved to /{}", "a-long-folder-name/".repeat(12));
    let unbroken = "x".repeat(300);
    let harness = button_under_toasts(&[&path, &unbroken, "saved"]);
    let cards = toast_cards(&harness);
    assert_eq!(cards.len(), 3);
    let t = meridian_egui::TOKENS;
    for (card, text) in cards
        .iter()
        .zip([path.as_str(), unbroken.as_str(), "saved"])
    {
        assert!(
            card.width() <= t.modal_width_narrow + 0.01,
            "a toast is at most as wide as a banner: {card:?}"
        );
        assert!(WINDOW.contains_rect(*card), "off the window: {card:?}");
        assert!(
            card.contains_rect(harness.get_by_label(text).rect()),
            "the text leaves its card: {card:?}"
        );
    }
    // Wrapped, not cut: the long ones are taller than the one-line toast.
    assert!(cards[0].height() > cards[2].height());
    assert!(cards[1].height() > cards[2].height());
    assert!(cards[2].width() < 200.0, "a short toast hugs its text");
}

#[test]
fn a_toast_keeps_inside_a_window_narrower_than_a_banner() {
    let mut layer = ToastLayer::new();
    layer.push(Toast::new(Severity::Error, "a long message ".repeat(12)));
    let mut harness = Harness::builder()
        .with_size(egui::vec2(300.0, 400.0))
        .build_ui_state(
            |ui, layer: &mut ToastLayer| {
                theme::apply(ui.ctx(), Mode::Light);
                layer.show(ui.ctx());
            },
            layer,
        );
    harness.run();
    let card = toast_cards(&harness)[0];
    let gap = meridian_egui::TOKENS.pane_gap;
    assert!(
        card.left() >= gap - 0.01 && card.right() <= 300.0 - gap + 0.01,
        "{card:?}"
    );
}

// ─── the keycap chips in a modal footer ──────────────────────────────────────
//
// These read the *paint list*, not the accesskit tree, and that is the point.
// A chip is an `egui::Frame` around a galley: the galley is what the tree
// carries a size for, and the galley never stretched. What stretched was the
// chip's own box, which exists only as a painted shape. `surfaces.sunken` is
// the keycap's fill and the query line's too, so a chip box is the sunken rect
// that stands on a keycap foot — see `keycap_boxes` — and fill alone does not tell
// them apart.

/// The hairline every box in this crate is stroked with. Named here so the
/// content-derived chip height below is spelled out term by term rather than
/// borrowed from the code under test.
const HAIRLINE: f32 = 1.0;

/// Every rounded rect a frame painted, flattened out of the shape tree — an
/// `egui::Frame` nests its background under a `Shape::Vec` when it also draws
/// a shadow, which the modal card does.
fn painted_rects<S>(
    harness: &Harness<'_, S>,
) -> Vec<(egui::Rect, egui::Color32, egui::CornerRadius)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(egui::Rect, egui::Color32, egui::CornerRadius)>) {
        match shape {
            egui::Shape::Rect(r) => out.push((r.rect, r.fill, r.corner_radius)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// The rects painted with `fill` at `radius`.
fn boxes_of<S>(harness: &Harness<'_, S>, fill: egui::Color32, radius: f32) -> Vec<egui::Rect> {
    let radius = egui::CornerRadius::from(radius);
    painted_rects(harness)
        .into_iter()
        .filter(|(_, f, r)| *f == fill && *r == radius)
        .map(|(rect, _, _)| rect)
        .collect()
}

/// The keycap boxes a frame painted: the rects filled with the sunken surface
/// that stand on a foot — a rect in the default border ink with the box's own rect,
/// painted under a clip that leaves only its bottom [`meridian_design::control::KEYCAP_FOOT_WIDTH`] showing.
fn keycap_boxes<S>(harness: &Harness<'_, S>, dark: bool) -> Vec<egui::Rect> {
    let sem = meridian_design::semantic(dark);
    let sunken = theme::to_color32(sem.surfaces.sunken);
    let foot_ink = theme::to_color32(sem.borders.default_);
    let rects = painted_rects(harness);
    rects
        .iter()
        .filter(|(rect, fill, _)| {
            *fill == sunken
                && rects.iter().any(|(foot, ink, _)| {
                    *ink == foot_ink
                        && (foot.left() - rect.left()).abs() < 0.01
                        && (foot.right() - rect.right()).abs() < 0.01
                        && (foot.top() - rect.top()).abs() < 0.01
                        && (foot.bottom() - rect.bottom()).abs() < 0.01
                })
        })
        .map(|(rect, _, _)| *rect)
        .collect()
}

/// The height a keycap chip's *content* implies: the keystroke's galley in the
/// chip's monospace ink, plus the two spacing-ladder padding steps and the
/// hairline, top and bottom. Laid out here from the tokens rather than asked
/// of the code under test.
fn content_chip_height(ui: &egui::Ui, keystroke: &str) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        keystroke.to_owned(),
        egui::FontId::new(
            meridian_design::typography::CHART_LABEL_SIZE,
            egui::FontFamily::Monospace,
        ),
        egui::Color32::PLACEHOLDER,
    );
    galley.size().y + 2.0 * ui.tokens().space[1] + 2.0 * HAIRLINE
}

/// What one drawn modal measured.
#[derive(Default)]
struct Drawn {
    /// The chip boxes the footer painted, tallest first.
    chips: Vec<egui::Rect>,
    /// The card box itself.
    card: Option<egui::Rect>,
    /// The chip height this modal's content implies.
    content_height: f32,
}

/// Draw `chrome` around `body` on a window of `size` and measure what was
/// painted.
fn draw_modal(
    size: (f32, f32),
    mode: Mode,
    chrome: ModalChrome,
    body: impl Fn(&mut egui::Ui) + Copy,
) -> Drawn {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(size.0, size.1))
        .build_ui_state(
            |ui, m: &mut Drawn| {
                theme::apply(ui.ctx(), mode);
                m.content_height = content_chip_height(ui, "Esc");
                ModalLayer::show(ui.ctx(), "measured", &chrome, |ui| body(ui));
            },
            Drawn::default(),
        );
    harness.run();

    let sem = meridian_design::semantic(mode.is_dark());
    let mut chips = keycap_boxes(&harness, mode.is_dark());
    chips.sort_by(|a, b| b.height().total_cmp(&a.height()));
    let card = boxes_of(
        &harness,
        theme::to_color32(sem.surfaces.overlay),
        meridian_egui::TOKENS.radius_panel,
    )
    .into_iter()
    .max_by(|a, b| a.height().total_cmp(&b.height()));

    let content_height = harness.state().content_height;
    Drawn {
        chips,
        card,
        content_height,
    }
}

/// A body of two plain lines — content-sized, so the card's own measurement is
/// what is under test rather than the body's.
fn plain_body(ui: &mut egui::Ui) {
    ui.label("Body line one");
    ui.label("Body line two");
}

#[test]
fn a_footer_keycap_is_keycap_sized_however_much_height_the_card_has_left() {
    let chrome = || ModalChrome::new().title("Commands").enter_hint("run");
    let tall = draw_modal((1400.0, 900.0), Mode::Light, chrome(), plain_body);
    let short = draw_modal((900.0, 260.0), Mode::Light, chrome(), plain_body);

    for (window, drawn) in [("tall", &tall), ("short", &short)] {
        assert_eq!(
            drawn.chips.len(),
            2,
            "{window} window: the footer paints an Esc box and an Enter box"
        );
        for chip in &drawn.chips {
            assert!(
                (chip.height() - drawn.content_height).abs() < 0.5,
                "{window} window: a keycap chip drew {:.1}pt tall; its content \
                 is {:.1}pt. A chip is its galley plus its padding and \
                 hairline, not the height the card had spare.",
                chip.height(),
                drawn.content_height,
            );
        }
    }

    // The observable failure the fix is for: the same chip on a taller window.
    assert!(
        (tall.chips[0].height() - short.chips[0].height()).abs() < 0.5,
        "the tallest chip drew {:.1}pt on a 900pt-high window and {:.1}pt on a \
         260pt-high one — a keycap cannot depend on the window",
        tall.chips[0].height(),
        short.chips[0].height(),
    );
}

#[test]
fn every_chrome_shape_keeps_its_keycaps_keycap_sized() {
    // Every distinct `ModalChrome` shape a consumer builds. The chips live in
    // the shared chrome, so one modal cannot be right while another stretches
    // — but the footer's height is derived from the hints it draws, so each
    // combination of them is drawn and measured.
    let shapes: [(&str, ModalChrome, usize); 6] = [
        (
            "title, escape and enter",
            ModalChrome::new().title("Commands").enter_hint("run"),
            2,
        ),
        (
            "title and escape only",
            ModalChrome::new().title("Keyboard help"),
            1,
        ),
        (
            "narrow, title and escape",
            ModalChrome::new().title("Specimen").narrow(),
            1,
        ),
        ("no title", ModalChrome::new(), 1),
        (
            "renamed escape verb",
            ModalChrome::new().esc_hint("cancel"),
            1,
        ),
        (
            "enter only, escape removed",
            ModalChrome::new().without_esc_hint().enter_hint("jump"),
            1,
        ),
    ];

    for (name, chrome, expected_chips) in shapes {
        for mode in [Mode::Light, Mode::Dark] {
            let drawn = draw_modal((1400.0, 900.0), mode, chrome.clone(), plain_body);
            assert_eq!(
                drawn.chips.len(),
                expected_chips,
                "{name} ({mode:?}): chip boxes painted"
            );
            for chip in &drawn.chips {
                assert!(
                    (chip.height() - drawn.content_height).abs() < 0.5,
                    "{name} ({mode:?}): a keycap chip drew {:.1}pt tall against \
                     a content height of {:.1}pt",
                    chip.height(),
                    drawn.content_height,
                );
            }
        }
    }
}

#[test]
fn the_card_stops_at_its_content_rather_than_at_its_height_cap() {
    let chrome = || ModalChrome::new().title("Commands").enter_hint("run");
    let tall = draw_modal((1400.0, 900.0), Mode::Light, chrome(), plain_body);
    let short = draw_modal((900.0, 260.0), Mode::Light, chrome(), plain_body);

    let tall_card = tall.card.expect("the card box is painted");
    let short_card = short.card.expect("the card box is painted");

    // Content-driven height, stated as the property: the same content draws
    // the same card, whatever room the window had.
    assert!(
        (tall_card.height() - short_card.height()).abs() < 0.5,
        "the same modal drew {:.1}pt tall on a 900pt-high window and {:.1}pt on \
         a 260pt-high one — the module's height claim is content-driven",
        tall_card.height(),
        short_card.height(),
    );

    // And the cap the same claim promises: the largest ladder gap of breathing
    // room, top and bottom.
    let gap = meridian_egui::TOKENS.space[9];
    assert!(
        900.0 - tall_card.height() >= 2.0 * gap,
        "a {:.1}pt card on a 900pt window leaves {:.1}pt, under the {:.1}pt the \
         cap promises",
        tall_card.height(),
        900.0 - tall_card.height(),
        2.0 * gap,
    );
}

/// How one of the cases below puts a chip on a `Ui`.
type ChipPlacement = fn(&mut egui::Ui);

/// Draw one chip through `place` and report the height of the box it painted,
/// beside the height its content implies.
fn drawn_chip_box(place: ChipPlacement) -> (f32, f32) {
    #[derive(Default)]
    struct Content(f32);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(600.0, 400.0))
        .build_ui_state(
            move |ui, c: &mut Content| {
                theme::apply(ui.ctx(), Mode::Light);
                c.0 = content_chip_height(ui, "Esc");
                place(ui);
            },
            Content::default(),
        );
    harness.run();
    let content = harness.state().0;
    let boxes = keycap_boxes(&harness, false);
    assert_eq!(boxes.len(), 1, "one chip box painted");
    (boxes[0].height(), content)
}

#[test]
fn a_chip_is_keycap_sized_in_a_layout_that_offers_it_a_column() {
    // The chip's own invariant, and it needs its own test: the modal footer no
    // longer hands a chip a column, so the footer tests above cannot tell a
    // self-measuring chip from one that fits the row it is given. These
    // layouts still hand it one — `Ui::horizontal` is what
    // `tooltip_for_action` and a host's own chip row use, and its rows are a
    // control rung tall, which is not the chip's size either.
    let cases: [(&str, ChipPlacement); 3] = [
        ("a cross-centred column", |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                key_chip(ui, "Esc");
            });
        }),
        ("a control-rung row", |ui| {
            ui.horizontal(|ui| {
                key_chip(ui, "Esc");
            });
        }),
        ("a plain stack", |ui| {
            ui.vertical(|ui| {
                key_chip(ui, "Esc");
            });
        }),
    ];

    for (layout, place) in cases {
        let (drawn, content) = drawn_chip_box(place);
        assert!(
            (drawn - content).abs() < 0.5,
            "in {layout} a chip drew {drawn:.1}pt tall against a content height \
             of {content:.1}pt",
        );
    }
}

// ─── the picker row's unavailable state ─────────────────────────────────────

const OFF_LABEL: &str = "Run this step";
const OFF_REASON: &str = "Nothing is focused.";
const OFF_KEY: &str = "\u{2318}\u{21a9}";

/// Three rows; the middle one is unavailable, with a key.
struct WithUnavailable {
    confirmed: Vec<Option<usize>>,
}

impl PickerDelegate for WithUnavailable {
    fn update_query(&mut self, _query: &str) {}
    fn match_count(&self) -> usize {
        3
    }
    fn row(&self, index: usize) -> PickerRow {
        match index {
            0 => PickerRow::new("Open a Protocol")
                .detail("from a folder")
                .keystroke("\u{2318}O"),
            1 => PickerRow::new(OFF_LABEL)
                .keystroke(OFF_KEY)
                .unavailable(OFF_REASON),
            _ => PickerRow::new("Close"),
        }
    }
    fn confirm(&mut self, index: Option<usize>, _query: &str) -> PickerOutcome {
        self.confirmed.push(index);
        PickerOutcome::Close
    }
}

fn unavailable_harness() -> Harness<'static, (Picker<WithUnavailable>, Option<PickerEvent>)> {
    let mut h = Harness::new_ui_state(
        |ui, s: &mut (Picker<WithUnavailable>, Option<PickerEvent>)| {
            theme::apply(ui.ctx(), Mode::Light);
            let r = s.0.show(ui);
            if r.event.is_some() {
                s.1 = r.event;
            }
        },
        (Picker::new(WithUnavailable { confirmed: vec![] }), None),
    );
    h.run();
    h
}

fn drawn_ink<S>(harness: &Harness<'_, S>, text: &str) -> egui::Color32 {
    for c in &harness.output().shapes {
        let mut found = None;
        fn walk(shape: &egui::Shape, text: &str, found: &mut Option<egui::Color32>) {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == text => {
                    *found = Some(t.galley.job.sections[0].format.color);
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, text, found)),
                _ => {}
            }
        }
        walk(&c.shape, text, &mut found);
        if let Some(f) = found {
            return f;
        }
    }
    panic!("{text:?} was not drawn");
}

#[test]
fn an_unavailable_row_draws_its_reason_as_its_detail_in_the_disabled_ink_and_keeps_its_key() {
    let sem = meridian_design::semantic::semantic(false);
    let off = theme::to_color32(sem.text.disabled);
    let harness = unavailable_harness();
    assert_eq!(drawn_ink(&harness, OFF_REASON), off, "the reason");
    assert_eq!(drawn_ink(&harness, OFF_LABEL), off, "the label");
    assert_eq!(drawn_ink(&harness, OFF_KEY), off, "the key is dimmed");
    harness.get_by_label(OFF_REASON);

    // Controls: an available row's detail, label and key are not that ink.
    assert_ne!(drawn_ink(&harness, "from a folder"), off);
    assert_ne!(drawn_ink(&harness, "Open a Protocol"), off);
    assert_ne!(drawn_ink(&harness, "\u{2318}O"), off);
}

#[test]
fn it_still_takes_the_cursor() {
    let sem = meridian_design::semantic::semantic(false);
    let mut harness = unavailable_harness();
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    assert_eq!(harness.state().0.selected(), 1);
    let cursor = theme::to_color32(sem.rows.cursor_background);
    let n = boxes_of(&harness, cursor, 0.0).len();
    assert_eq!(n, 1, "the cursor fill is drawn on the unavailable row");
    // It is the unavailable row's box: the second of the three.
    let rect = boxes_of(&harness, cursor, 0.0)[0];
    let first = harness.get_by_label("Open a Protocol").rect();
    assert!(
        rect.top() > first.top(),
        "{rect:?} is not below the first row {first:?}"
    );
    assert_eq!(
        drawn_ink(&harness, OFF_LABEL),
        theme::to_color32(sem.text.disabled)
    );
}

#[test]
fn choosing_an_unavailable_row_does_not_pick_it() {
    // Enter on it.
    let mut harness = unavailable_harness();
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(
        harness.state().1,
        None,
        "Enter confirmed an unavailable row"
    );
    assert!(harness.state().0.delegate.confirmed.is_empty());

    // A click on it moves the cursor and picks nothing.
    let mut harness = unavailable_harness();
    harness.get_by_label(OFF_LABEL).click();
    harness.run();
    assert_eq!(
        harness.state().1,
        None,
        "a click confirmed an unavailable row"
    );
    assert!(harness.state().0.delegate.confirmed.is_empty());
    assert_eq!(harness.state().0.selected(), 1);

    // Controls: the rows either side do confirm.
    let mut harness = unavailable_harness();
    harness.get_by_label("Close").click();
    harness.run();
    assert_eq!(harness.state().1, Some(PickerEvent::Confirmed));
    assert_eq!(harness.state().0.delegate.confirmed, vec![Some(2)]);
}

#[test]
fn the_pointer_draws_no_fill_on_an_unavailable_row_and_does_on_an_available_one() {
    let sem = meridian_design::semantic::semantic(false);
    let hover = theme::to_color32(sem.rows.hover_background);
    let pressed = theme::to_color32(sem.role(meridian_design::Role::Neutral).background.active);
    // Only the row asked about: the cursor sits on the first row, and its fill
    // can share the pressed ink.
    let fills = |h: &Harness<'_, _>, label: &str| {
        let y = h.get_by_label(label).rect().center().y;
        [hover, pressed]
            .into_iter()
            .flat_map(|f| boxes_of(h, f, 0.0))
            .filter(|r| r.width() > 100.0 && r.y_range().contains(y))
            .count()
    };

    for (label, want) in [(OFF_LABEL, 0), ("Close", 1)] {
        let mut harness = unavailable_harness();
        harness.get_by_label(label).hover();
        harness.run();
        assert_eq!(fills(&harness, label), want, "{label}: hovered");
        let pos = harness.get_by_label(label).rect().center();
        harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run();
        assert_eq!(fills(&harness, label), want, "{label}: pressed");
    }
}

#[test]
fn dark_modal_picker_rows_and_quiet_buttons_paint_distinct_overlay_hover_and_active() {
    use meridian_egui::{button, Button, Weight};
    let sem = meridian_design::semantic::semantic(true);
    let overlay = theme::to_color32(sem.surfaces.overlay);
    let overlay_hover = theme::to_color32(sem.surfaces.overlay_hover);
    let overlay_active = theme::to_color32(sem.surfaces.overlay_active);
    assert_ne!(overlay_hover, overlay);
    assert_ne!(overlay_active, overlay_hover);

    // 1. Non-cursor Picker row inside a dark ModalLayer paints overlay_hover on hover
    //    and overlay_active on press.
    let mut harness = Harness::builder()
        .with_size(egui::vec2(640.0, 480.0))
        .build_ui_state(
            |ui, picker: &mut Picker<WithUnavailable>| {
                theme::apply(ui.ctx(), Mode::Dark);
                ModalLayer::show(
                    ui.ctx(),
                    "dark-picker",
                    &ModalChrome::new().title("Commands"),
                    |ui| {
                        let _ = picker.show(ui);
                    },
                );
            },
            Picker::new(WithUnavailable { confirmed: vec![] }),
        );
    harness.run();
    let close_rect = harness.get_by_label("Close").rect();
    harness.event(egui::Event::PointerMoved(close_rect.center()));
    harness.run();
    assert!(
        boxes_of(&harness, overlay_hover, 0.0)
            .iter()
            .any(|r| r.width() > 100.0 && r.y_range().contains(close_rect.center().y)),
        "hovered picker row on dark modal must paint overlay_hover ({overlay_hover:?})"
    );
    harness.event(egui::Event::PointerButton {
        pos: close_rect.center(),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run();
    assert!(
        boxes_of(&harness, overlay_active, 0.0)
            .iter()
            .any(|r| r.width() > 100.0 && r.y_range().contains(close_rect.center().y)),
        "pressed picker row on dark modal must paint overlay_active ({overlay_active:?})"
    );

    // 2. Quiet button inside a dark ModalLayer paints overlay_hover on hover
    //    and overlay_active on press.
    let mut btn_harness = Harness::builder()
        .with_size(egui::vec2(640.0, 480.0))
        .build_ui_state(
            |ui, out: &mut egui::Rect| {
                theme::apply(ui.ctx(), Mode::Dark);
                ModalLayer::show(
                    ui.ctx(),
                    "dark-modal-btn",
                    &ModalChrome::new().title("Action"),
                    |ui| {
                        *out = button(ui, Button::new("Cancel").weight(Weight::Quiet))
                            .response
                            .rect;
                    },
                );
            },
            egui::Rect::NOTHING,
        );
    btn_harness.run();
    let btn_rect = *btn_harness.state();
    btn_harness.event(egui::Event::PointerMoved(btn_rect.center()));
    btn_harness.run();
    assert!(
        boxes_of(&btn_harness, overlay_hover, meridian_design::radius::CONTROL)
            .iter()
            .any(|r| (r.left() - btn_rect.left()).abs() < 0.5
                && (r.top() - btn_rect.top()).abs() < 0.5),
        "hovered quiet button on dark modal must paint overlay_hover ({overlay_hover:?})"
    );
    btn_harness.event(egui::Event::PointerButton {
        pos: btn_rect.center(),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    btn_harness.run();
    assert!(
        boxes_of(
            &btn_harness,
            overlay_active,
            meridian_design::radius::CONTROL
        )
        .iter()
        .any(|r| r.contains(btn_rect.center()) && r.width() <= btn_rect.width() + 0.5),
        "pressed quiet button on dark modal must paint overlay_active ({overlay_active:?})"
    );

    // 3. Quiet NotificationAction inside a dark NotificationLayer paints
    //    overlay_hover on hover and overlay_active on press.
    let mut layer = NotificationLayer::new();
    layer.raise(
        Notification::new(NotificationId::new("saved"), Severity::Info, "Saved")
            .action(NotificationAction::new("undo", "Undo").weight(Weight::Quiet)),
    );
    let mut notify_harness = Harness::builder()
        .with_size(egui::vec2(640.0, 240.0))
        .build_ui_state(
            |ui, layer: &mut NotificationLayer| {
                theme::apply(ui.ctx(), Mode::Dark);
                let _ = layer.show(ui.ctx());
            },
            layer,
        );
    notify_harness.run();
    let undo_rect = notify_harness.get_by_label("Undo").rect();
    notify_harness.event(egui::Event::PointerMoved(undo_rect.center()));
    notify_harness.run();
    assert!(
        boxes_of(
            &notify_harness,
            overlay_hover,
            meridian_design::radius::CONTROL
        )
        .iter()
        .any(|r| r.contains(undo_rect.center())),
        "hovered quiet banner action on dark overlay must paint overlay_hover ({overlay_hover:?})"
    );
    notify_harness.event(egui::Event::PointerButton {
        pos: undo_rect.center(),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    notify_harness.run();
    assert!(
        boxes_of(
            &notify_harness,
            overlay_active,
            meridian_design::radius::CONTROL
        )
        .iter()
        .any(|r| r.contains(undo_rect.center())),
        "pressed quiet banner action on dark overlay must paint overlay_active ({overlay_active:?})"
    );

    // 4. Section header inside a dark ModalLayer paints overlay_hover on hover.
    use meridian_egui::{section, Section};
    let mut sec_harness = Harness::builder()
        .with_size(egui::vec2(640.0, 320.0))
        .build_ui_state(
            |ui, out: &mut egui::Rect| {
                theme::apply(ui.ctx(), Mode::Dark);
                ModalLayer::show(
                    ui.ctx(),
                    "dark-modal-sec",
                    &ModalChrome::new().title("Details"),
                    |ui| {
                        *out = section(ui, Section::new("Columns", false), |_| {})
                            .response
                            .rect;
                    },
                );
            },
            egui::Rect::NOTHING,
        );
    sec_harness.run();
    let sec_rect = *sec_harness.state();
    sec_harness.event(egui::Event::PointerMoved(sec_rect.center()));
    sec_harness.run();
    assert!(
        boxes_of(&sec_harness, overlay_hover, 0.0)
            .iter()
            .any(|r| r.contains(sec_rect.center())),
        "hovered section header on dark modal must paint overlay_hover ({overlay_hover:?})"
    );
}

// ─── sheet modal rung & card_frame ───────────────────────────────────────────

#[test]
fn sheet_modal_tracks_viewport_and_clamps_to_sheet_bounds() {
    let margins = 2.0 * meridian_egui::TOKENS.space[9];
    let cases = [
        (
            "mid-range",
            (1000.0, 700.0),
            (1000.0 - margins, 700.0 - margins),
        ),
        (
            "wide and tall (capped)",
            (1600.0, 1000.0),
            (
                meridian_egui::TOKENS.modal_width_sheet_max,
                meridian_egui::TOKENS.modal_height_sheet_max,
            ),
        ),
        (
            "tight (floored)",
            (600.0, 400.0),
            (
                meridian_egui::TOKENS.modal_width_default,
                meridian_egui::TOKENS.modal_height_sheet_min,
            ),
        ),
    ];

    for (name, viewport, (want_w, want_h)) in cases {
        for mode in [Mode::Light, Mode::Dark] {
            let drawn = draw_modal(
                viewport,
                mode,
                ModalChrome::new().sheet().without_esc_hint(),
                plain_body,
            );
            let card = drawn.card.expect("sheet card is painted");
            assert!(
                (card.width() - want_w).abs() < 1.5,
                "{name} ({mode:?}): sheet width {:.1} != expected {:.1}",
                card.width(),
                want_w
            );
            assert!(
                (card.height() - want_h).abs() < 1.5,
                "{name} ({mode:?}): sheet height {:.1} != expected {:.1}",
                card.height(),
                want_h
            );
        }
    }
}

#[test]
fn sheet_modal_reserves_footer_room_and_keeps_keycaps_sized_when_body_fills_available_height() {
    for mode in [Mode::Light, Mode::Dark] {
        let viewport = (1200.0, 800.0);
        let want_h = ModalWidth::sheet_height_for(&meridian_egui::TOKENS, viewport.1);
        let drawn = draw_modal(
            viewport,
            mode,
            ModalChrome::new()
                .title("Add sources")
                .sheet()
                .enter_hint("add"),
            |ui| {
                // Simulate a three-column body that claims all available space.
                let avail = ui.available_size();
                ui.allocate_exact_size(avail, egui::Sense::hover());
            },
        );
        let card = drawn.card.expect("sheet card is painted");
        assert!(
            (card.height() - want_h).abs() < 2.0,
            "{mode:?}: sheet height {:.1} drifted past {:.1} when body filled available_size",
            card.height(),
            want_h
        );
        assert_eq!(drawn.chips.len(), 2, "{mode:?}: both footer chips painted");
        for chip in &drawn.chips {
            assert!(
                (chip.height() - drawn.content_height).abs() < 0.5,
                "{mode:?}: chip height {:.1} != content height {:.1}",
                chip.height(),
                drawn.content_height
            );
            assert!(
                chip.bottom() <= card.bottom(),
                "{mode:?}: chip {:?} spilled outside card {:?}",
                chip,
                card
            );
        }
    }
}

#[test]
fn card_frame_matches_modal_layer_surface_border_radius_and_padding() {
    for mode in [Mode::Light, Mode::Dark] {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(700.0, 500.0))
            .build_ui(move |ui| {
                theme::apply(ui.ctx(), mode);
                card_frame(ui.style(), ui.tokens()).show(ui, |ui| {
                    ui.set_width(200.0);
                    ui.label("Standalone sheet");
                });
            });
        harness.run();
        let sem = meridian_design::semantic(mode.is_dark());
        let cards = boxes_of(
            &harness,
            theme::to_color32(sem.surfaces.overlay),
            meridian_egui::TOKENS.radius_panel,
        );
        assert_eq!(
            cards.len(),
            1,
            "{mode:?}: card_frame paints one overlay card at panel radius"
        );
        let expected_w = 200.0
            + 2.0 * (meridian_egui::TOKENS.modal_padding + meridian_egui::TOKENS.surface_ring);
        assert!(
            (cards[0].width() - expected_w).abs() < 1.0,
            "{mode:?}: card_frame width {:.1} != {:.1}",
            cards[0].width(),
            expected_w
        );
    }
}

// ─── notification banners with actions ───────────────────────────────────────

#[test]
fn notification_action_click_reports_id_and_rect_without_auto_dismissing() {
    let banner_id = NotificationId::new("restricted");
    let mut layer = NotificationLayer::new();
    layer.raise(
        Notification::new(banner_id, Severity::Warning, "Restricted Protocol")
            .body("This Protocol was downloaded from the internet.")
            .action(
                NotificationAction::primary("trust-protocol", "Trust this Protocol")
                    .hover_text("Let its steps run"),
            )
            .action(NotificationAction::new(
                "trust-folder",
                "Trust a folder above it",
            )),
    );

    struct State {
        layer: NotificationLayer,
        last: NotificationLayerResponse,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(
            |ui, s: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                let resp = s.layer.show(ui.ctx());
                if resp.activated.is_some() || !resp.dismissed.is_empty() {
                    s.last = resp;
                }
            },
            State {
                layer,
                last: NotificationLayerResponse::default(),
            },
        );
    harness.run();

    let trust_rect = harness.get_by_label("Trust this Protocol").rect();
    let folder_rect = harness.get_by_label("Trust a folder above it").rect();
    // Both actions sit on the same row side-by-side inside the card.
    assert!(
        (trust_rect.top() - folder_rect.top()).abs() < 1.0,
        "actions should sit on one row: {trust_rect:?} vs {folder_rect:?}"
    );
    assert!(
        folder_rect.left() > trust_rect.right(),
        "second action sits to the right of the first"
    );

    harness.get_by_label("Trust a folder above it").click();
    harness.run();

    let click: &NotificationActionClick = harness
        .state()
        .last
        .activated
        .as_ref()
        .expect("action click reported");
    assert_eq!(click.notification, banner_id);
    assert_eq!(click.action, "trust-folder");
    assert!(
        (click.rect.center() - folder_rect.center()).length() < 2.0,
        "reported button rect {:?} matches drawn button {:?}",
        click.rect,
        folder_rect
    );
    // Banner stays open until the caller dismisses it.
    assert_eq!(harness.state().layer.len(), 1);
    harness.get_by_label("Restricted Protocol");
}

#[test]
fn non_dismissible_banner_omits_close_button_and_keeps_actions_live() {
    let banner_id = NotificationId::new("persistent-trust");
    let mut layer = NotificationLayer::new();
    layer.raise(
        Notification::new(banner_id, Severity::Warning, "Restricted Protocol")
            .dismissible(false)
            .action(NotificationAction::primary("trust", "Trust")),
    );

    struct State {
        layer: NotificationLayer,
        clicked: Option<String>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(
            |ui, s: &mut State| {
                theme::apply(ui.ctx(), Mode::Dark);
                let resp = s.layer.show(ui.ctx());
                if let Some(click) = resp.activated {
                    s.clicked = Some(click.action);
                    s.layer.dismiss(click.notification);
                }
            },
            State {
                layer,
                clicked: None,
            },
        );
    harness.run();

    assert!(
        harness.query_by_label("Dismiss").is_none(),
        "non-dismissible banner omits the close button"
    );
    harness.get_by_label("Trust").click();
    harness.run();

    assert_eq!(harness.state().clicked.as_deref(), Some("trust"));
    assert!(harness.state().layer.is_empty());
}

#[test]
fn notification_dismiss_is_reported_in_response_and_two_banners_keep_distinct_action_ids() {
    let first = NotificationId::new("first");
    let second = NotificationId::new("second");
    let mut layer = NotificationLayer::new();
    layer.raise(
        Notification::new(first, Severity::Error, "First failure")
            .action(NotificationAction::new("retry", "Retry")),
    );
    layer.raise(
        Notification::new(second, Severity::Warning, "Second failure")
            .action(NotificationAction::new("retry", "Retry")),
    );

    struct State {
        layer: NotificationLayer,
        last_click: Option<NotificationActionClick>,
        last_dismissed: Vec<NotificationId>,
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(
            |ui, s: &mut State| {
                theme::apply(ui.ctx(), Mode::Light);
                let resp = s.layer.show(ui.ctx());
                if resp.activated.is_some() {
                    s.last_click = resp.activated;
                }
                if !resp.dismissed.is_empty() {
                    s.last_dismissed = resp.dismissed;
                }
            },
            State {
                layer,
                last_click: None,
                last_dismissed: Vec::new(),
            },
        );
    harness.run();

    // Click the second banner's Retry button (lower on screen).
    let mut retries: Vec<_> = harness.query_all_by_label("Retry").collect();
    assert_eq!(retries.len(), 2);
    retries.sort_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    retries[1].click();
    harness.run();
    assert_eq!(
        harness
            .state()
            .last_click
            .as_ref()
            .map(|c| (c.notification, c.action.as_str())),
        Some((second, "retry"))
    );

    // Dismiss the first banner via its close button (upper on screen).
    let mut closes: Vec<_> = harness.query_all_by_label("Dismiss").collect();
    assert_eq!(closes.len(), 2);
    closes.sort_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    closes[0].click();
    harness.run();
    assert_eq!(harness.state().last_dismissed, vec![first]);
    assert_eq!(harness.state().layer.len(), 1);
    harness.get_by_label("Second failure");
}

#[test]
fn notification_actions_wrap_and_long_body_clears_close_button() {
    let mut layer = NotificationLayer::new();
    layer.raise(
        Notification::new(
            NotificationId::new("wrap"),
            Severity::Info,
            "Long notification headline that stays clear of the close control",
        )
        .body(
            "A supporting sentence long enough to wrap across multiple lines inside the \
             narrow banner card without pushing the close control out of bounds.",
        )
        .actions([
            NotificationAction::new("a1", "Trust this Protocol").weight(Weight::Primary),
            NotificationAction::new("a2", "Trust a folder above it"),
            NotificationAction::new("a3", "Inspect sources before running"),
        ]),
    );

    let mut harness = Harness::builder()
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(
            |ui, layer: &mut NotificationLayer| {
                theme::apply(ui.ctx(), Mode::Light);
                layer.show(ui.ctx());
            },
            layer,
        );
    harness.run();

    let sem = meridian_design::semantic(false);
    let card = boxes_of(
        &harness,
        theme::to_color32(sem.surfaces.overlay),
        meridian_egui::TOKENS.radius_panel,
    )
    .into_iter()
    .max_by(|a, b| a.height().total_cmp(&b.height()))
    .expect("banner card is painted");

    let close = harness.get_by_label("Dismiss").rect();
    assert!(
        close.right() <= card.right() + 0.5,
        "close button {close:?} spilled past card right {:.1}",
        card.right()
    );
    let third = harness
        .get_by_label("Inspect sources before running")
        .rect();
    let first = harness.get_by_label("Trust this Protocol").rect();
    assert!(
        third.top() > first.bottom(),
        "third action {third:?} should wrap onto a second line below {first:?}"
    );
    assert!(
        third.right() <= card.right() + 0.5 && third.bottom() <= card.bottom() + 0.5,
        "wrapped action {third:?} stayed inside card {card:?}"
    );
}
