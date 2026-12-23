//! The loading cue: the tracked brand animation, drawn beside its words.
//!
//! What the animation is, and that both tracked files are readable, is tested
//! beside the reader in `src/loading.rs`. Here is what a host sees: the size of
//! each rung, that the cue moves and asks for its next frame, that a still one
//! does neither, and what a screen reader is told.

mod common;

use std::time::Duration;

use common::{near, text_baselines};
use egui::accesskit::Role as AccessRole;
use egui::{Rect, Shape};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use meridian_design::control::{ICON_MD, ICON_XL};
use meridian_design::semantic::semantic;
use meridian_egui::{loading, theme, Loading, Mode};

const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];
const LABEL: &str = "Downloading the map";

fn cue(mode: Mode, cue: Loading<'static>) -> Harness<'static, Rect> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 120.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(1)
        .build_ui_state(
            move |ui, out: &mut Rect| {
                theme::apply(ui.ctx(), mode);
                *out = loading(ui, cue).rect;
            },
            Rect::NOTHING,
        );
    // Half a second in, where the first stroke is well under way.
    for _ in 0..30 {
        harness.step();
    }
    harness
}

/// Every shape that is not a rect or text: the mark, as it was drawn.
fn mark(h: &Harness<'_, Rect>) -> Vec<Shape> {
    fn walk(shape: &Shape, out: &mut Vec<Shape>) {
        match shape {
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            Shape::Mesh(_) | Shape::Path(_) | Shape::Circle(_) => out.push(shape.clone()),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for s in &h.output().shapes {
        walk(&s.shape, &mut out);
    }
    out
}

fn next_frame(h: &Harness<'_, Rect>) -> Duration {
    h.output()
        .viewport_output
        .values()
        .map(|v| v.repaint_delay)
        .min()
        .expect("a viewport")
}

#[test]
fn each_rung_is_its_size_and_the_words_are_drawn_unless_left_out() {
    for mode in MODES {
        let small = cue(mode, Loading::new(LABEL).mark_only());
        assert!(near(small.state().width(), ICON_MD));
        assert!(text_baselines(&small).is_empty());

        let large = cue(mode, Loading::new(LABEL).mark_only().large());
        assert!(near(large.state().height(), 2.0 * ICON_XL));

        let words = cue(mode, Loading::new(LABEL));
        assert!(words.state().width() > ICON_MD + 60.0);
        assert_eq!(text_baselines(&words)[0].0, LABEL);
    }
}

#[test]
fn it_moves_and_asks_for_its_next_frame_no_faster_than_the_animation() {
    for mode in MODES {
        let mut h = cue(mode, Loading::new(LABEL));
        let before = mark(&h);
        // egui takes its own frame time off the 40 ms the cue asks for.
        let next = next_frame(&h);
        assert!(
            next > Duration::from_millis(15) && next <= Duration::from_millis(40),
            "{mode:?}: the next frame is asked for in {next:?}"
        );
        h.step();
        h.step();
        assert_ne!(before, mark(&h), "{mode:?}: the mark did not move");
    }
}

#[test]
fn a_still_cue_is_the_assembled_mark_and_asks_for_nothing() {
    for mode in MODES {
        let mut h = cue(mode, Loading::new(LABEL).still(true));
        let ink = common::ink(semantic(mode.is_dark()).text.primary);
        let before = mark(&h);
        assert!(
            before.iter().any(|s| matches!(
                s,
                Shape::Mesh(m) if m.vertices.iter().any(|v| v.color == ink)
            )),
            "{mode:?}: no mark in the text ink"
        );
        h.step();
        assert_eq!(before, mark(&h));
        assert!(next_frame(&h) > Duration::from_secs(1));
    }
}

#[test]
fn a_screen_reader_hears_the_words_even_when_they_are_not_drawn() {
    let h = cue(Mode::Light, Loading::new(LABEL).mark_only());
    let node = h.get_by_label(LABEL);
    assert_eq!(node.accesskit_node().role(), AccessRole::ProgressIndicator);
}

#[test]
#[ignore = "renders through wgpu and writes PNGs to LOADING_PNG_DIR; run by hand"]
fn render_the_cue_to_png() {
    let dir = std::env::var_os("LOADING_PNG_DIR")
        .map(std::path::PathBuf::from)
        .expect("set LOADING_PNG_DIR to the directory the PNGs go in");
    std::fs::create_dir_all(&dir).expect("create LOADING_PNG_DIR");
    for mode in MODES {
        // A tenth of the loop to a step, to lay beside `brand/motion/form.svg`
        // paused at the same moments.
        let mut h = Harness::builder()
            .with_size(egui::vec2(240.0, 100.0))
            .with_pixels_per_point(4.0)
            .with_step_dt(0.72)
            .with_max_steps(1)
            .wgpu()
            .build_ui_state(
                move |ui, now: &mut f64| {
                    theme::apply(ui.ctx(), mode);
                    *now = ui.input(|i| i.time);
                    loading(ui, Loading::new(LABEL).large());
                    loading(ui, Loading::new(LABEL));
                },
                0.0,
            );
        for _ in 0..10 {
            h.step();
            let image = h.render().expect("render the cue through wgpu");
            let at = h.state() % 7.2;
            let path = dir.join(format!("loading-{mode:?}-{at:.2}.png"));
            image.save(&path).expect("write the PNG");
        }
    }
}
