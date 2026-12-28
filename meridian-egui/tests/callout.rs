//! The callout: a boxed message with an icon, a title and an optional body.
//!
//! Verified from the paint list and the accessibility tree in both themes and
//! both tones, against section 13 of `components/sheet.html` (Candidate A:
//! step-2 tone wash, 1px tone border, panel corner, step-11 icon, no shadow).

mod common;

use common::{assert_corner, ink, near, painted};
use egui::accesskit::Role as AccessRole;
use egui::{Color32, Rect};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use meridian_design::elevation::SURFACE_RING;
use meridian_design::radius;
use meridian_design::scales::{AMBER_DARK, AMBER_LIGHT, BLUE_DARK, BLUE_LIGHT};
use meridian_design::semantic::{semantic, Role};
use meridian_egui::{theme, Callout, CalloutTone, Mode};

const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];
const TONES: [CalloutTone; 2] = [CalloutTone::Warning, CalloutTone::Info];

fn drawn(
    mode: Mode,
    tone: CalloutTone,
    width: f32,
    title: &'static str,
    body: Option<&'static str>,
) -> Harness<'static, Rect> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(width + 40.0, 240.0))
        .build_ui_state(
            move |ui, out: &mut Rect| {
                theme::apply(ui.ctx(), mode);
                ui.allocate_ui(egui::vec2(width, 200.0), |ui| {
                    let mut c = Callout::new(tone, title);
                    if let Some(text) = body {
                        c = c.body(text);
                    }
                    *out = c.show(ui).rect;
                });
            },
            Rect::NOTHING,
        );
    harness.run();
    harness
}

fn expected_fill(tone: CalloutTone, dark: bool) -> Color32 {
    let rgba = match (tone, dark) {
        (CalloutTone::Warning, false) => AMBER_LIGHT[1],
        (CalloutTone::Warning, true) => AMBER_DARK[1],
        (CalloutTone::Info, false) => BLUE_LIGHT[1],
        (CalloutTone::Info, true) => BLUE_DARK[1],
    };
    ink(rgba)
}

fn expected_border(tone: CalloutTone, dark: bool) -> Color32 {
    let sem = semantic(dark);
    let role = match tone {
        CalloutTone::Warning => Role::Warning,
        CalloutTone::Info => Role::Info,
    };
    ink(sem.role(role).border.base)
}

fn expected_icon_ink(tone: CalloutTone, dark: bool) -> Color32 {
    let rgba = match (tone, dark) {
        (CalloutTone::Warning, false) => AMBER_LIGHT[10],
        (CalloutTone::Warning, true) => AMBER_DARK[10],
        (CalloutTone::Info, false) => BLUE_LIGHT[10],
        (CalloutTone::Info, true) => BLUE_DARK[10],
    };
    ink(rgba)
}

#[test]
fn a_callout_is_as_wide_as_its_ui_and_holds_its_title_and_body() {
    let title = "ledger.parquet can't travel";
    let body = "This file is 42 MB and only lives on this Mac.";
    for mode in MODES {
        for tone in TONES {
            let harness = drawn(mode, tone, 320.0, title, Some(body));
            let rect = *harness.state();
            assert!(
                near(rect.width(), 320.0),
                "{mode:?} {tone:?}: expected width 320, got {}",
                rect.width()
            );
            harness.get_by_label(title);
            harness.get_by_label(body);
        }
    }
}

#[test]
fn a_title_only_callout_still_fills_its_width() {
    let title = "Results travel so charts draw before Trust.";
    for mode in MODES {
        for tone in TONES {
            let harness = drawn(mode, tone, 320.0, title, None);
            let rect = *harness.state();
            assert!(
                near(rect.width(), 320.0),
                "{mode:?} {tone:?}: expected width 320, got {}",
                rect.width()
            );
            harness.get_by_label(title);
        }
    }
}

#[test]
fn the_callout_box_wears_its_step_2_wash_tone_rule_panel_corner_and_no_shadow() {
    for mode in MODES {
        let dark = mode.is_dark();
        for tone in TONES {
            let harness = drawn(
                mode,
                tone,
                320.0,
                "ledger.parquet can't travel",
                Some("A copy the receiver points at would make a different Protocol."),
            );
            let rects = painted(&harness, mode);
            let fill = expected_fill(tone, dark);
            let border = expected_border(tone, dark);
            let boxes: Vec<_> = rects.iter().copied().filter(|r| r.fill == fill).collect();
            assert_eq!(
                boxes.len(),
                1,
                "{mode:?} {tone:?}: expected one callout box filled with {fill:?}, got {rects:?}"
            );
            let b = boxes[0];
            assert!(
                near(b.outer().width(), 320.0),
                "{mode:?} {tone:?}: painted outer box width {}, expected 320 (rect={}, kind={:?})",
                b.outer().width(),
                b.rect.width(),
                b.kind
            );
            assert_eq!(
                b.stroke.color, border,
                "{mode:?} {tone:?}: border ink mismatch"
            );
            assert!(
                near(b.stroke.width, SURFACE_RING),
                "{mode:?} {tone:?}: border width {}, expected {SURFACE_RING}",
                b.stroke.width
            );
            assert_corner(&boxes, radius::PANEL, "callout box");
            // Casts no shadow: no blurred or offset shadow rect behind the box.
            assert_eq!(
                rects.len(),
                1,
                "{mode:?} {tone:?}: expected only the callout box (no shadow rect), got {rects:?}"
            );
        }
    }
}

#[test]
fn the_callout_icon_wears_step_11_ink_in_both_modes() {
    fn has_stroke_color(shape: &egui::Shape, color: Color32) -> bool {
        match shape {
            egui::Shape::Path(p) => p.stroke.color == egui::epaint::ColorMode::Solid(color),
            egui::Shape::LineSegment { stroke, .. } => stroke.color == color,
            egui::Shape::Circle(c) => c.stroke.color == color || c.fill == color,
            egui::Shape::Vec(shapes) => shapes.iter().any(|s| has_stroke_color(s, color)),
            _ => false,
        }
    }

    for mode in MODES {
        let dark = mode.is_dark();
        for tone in TONES {
            let harness = drawn(mode, tone, 320.0, "Notice", Some("One sentence."));
            let icon_ink = expected_icon_ink(tone, dark);
            let found = harness
                .output()
                .shapes
                .iter()
                .any(|cs| has_stroke_color(&cs.shape, icon_ink));
            assert!(
                found,
                "{mode:?} {tone:?}: expected icon strokes in step-11 ink {icon_ink:?}"
            );
        }
    }
}

#[test]
fn a_long_body_wraps_inside_the_given_width_and_grows_tall() {
    let title = "ledger.parquet can't travel";
    let body = "This file is 42 MB, over the 10 MB limit, and only lives on this Mac. \
                A copy the receiver points at would make a different Protocol.";
    let short = drawn(Mode::Light, CalloutTone::Warning, 260.0, title, None);
    let tall = drawn(Mode::Light, CalloutTone::Warning, 260.0, title, Some(body));
    assert!(
        near(tall.state().width(), 260.0),
        "wrapped callout widened past 260: {}",
        tall.state().width()
    );
    assert!(
        tall.state().height() > short.state().height() + 20.0,
        "expected wrapped body to add multiple lines: tall={}, short={}",
        tall.state().height(),
        short.state().height()
    );
}

#[test]
fn callout_icon_and_text_clear_the_text_contrast_floor_on_the_wash() {
    use meridian_design::validate::contrast;
    for mode in MODES {
        let dark = mode.is_dark();
        let sem = semantic(dark);
        for (tone, fill, icon) in [
            (
                CalloutTone::Warning,
                if dark { AMBER_DARK[1] } else { AMBER_LIGHT[1] },
                if dark {
                    AMBER_DARK[10]
                } else {
                    AMBER_LIGHT[10]
                },
            ),
            (
                CalloutTone::Info,
                if dark { BLUE_DARK[1] } else { BLUE_LIGHT[1] },
                if dark { BLUE_DARK[10] } else { BLUE_LIGHT[10] },
            ),
        ] {
            for (name, ink) in [
                ("icon", icon),
                ("title", sem.text.primary),
                ("body", sem.text.secondary),
            ] {
                let c = contrast(ink, fill);
                assert!(
                    c >= 4.5,
                    "{mode:?} {tone:?} {name} contrast is {c:.2}:1, below 4.5:1"
                );
            }
        }
    }
}

#[test]
fn the_callout_publishes_alert_for_warning_and_status_for_info() {
    let title = "ledger.parquet can't travel";
    let body = "This file is 42 MB and only lives on this Mac.";
    for mode in MODES {
        let warn = drawn(mode, CalloutTone::Warning, 320.0, title, Some(body));
        let alert = warn.get_by_role(AccessRole::Alert);
        alert.get_by_label(title);
        alert.get_by_label(body);

        let info = drawn(mode, CalloutTone::Info, 320.0, title, Some(body));
        let status = info.get_by_role(AccessRole::Status);
        status.get_by_label(title);
        status.get_by_label(body);
    }
}
