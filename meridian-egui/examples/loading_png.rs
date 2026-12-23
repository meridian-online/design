//! Writes the loading cue to PNG at ten moments of its loop, in both themes, to
//! lay beside `meridian-design/brand/motion/form.svg` paused at the same ones.
//!
//! `cargo run --example loading_png -p meridian-egui -- <directory>`

use egui_kittest::Harness;
use meridian_egui::{loading, theme, Loading, Mode};

fn main() {
    let dir = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .expect("name the directory the PNGs go in");
    std::fs::create_dir_all(&dir).expect("create the directory");
    for mode in [Mode::Light, Mode::Dark] {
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
                    loading(ui, Loading::new("Downloading the map").large());
                    loading(ui, Loading::new("Downloading the map"));
                },
                0.0,
            );
        for _ in 0..10 {
            h.step();
            let image = h.render().expect("render the cue through wgpu");
            let at = h.state() % 7.2;
            image
                .save(dir.join(format!("loading-{mode:?}-{at:.2}.png")))
                .expect("write the PNG");
        }
    }
}
