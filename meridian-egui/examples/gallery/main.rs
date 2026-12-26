//! An eframe window showing every component and composition this crate draws,
//! in the order and under the section numbers of `components/sheet.html`, so the
//! adapter can be looked at beside the sheet rather than only asserted.
//! `eframe` is a dev-dependency, so this example — and the windowing and render
//! stack it pulls — never reaches a consumer that links `meridian-egui`.
//!
//! Run with `cargo run --example gallery -p meridian-egui` (needs a display).
//! Under CI it is *compiled* by `clippy --all-targets`, which keeps it from
//! rotting. The drawing itself is `body::show`, which `tests/gallery.rs` also
//! renders headlessly in both modes.

mod body;

use body::GalleryState;
use meridian_egui::{theme, MotionSettings, PreviewPreset};

struct Gallery {
    state: GalleryState,
}

impl Default for Gallery {
    fn default() -> Self {
        let mut state = GalleryState::default();
        // Open the native preview in the candidate preset so the live feel is
        // immediately visible; the header toggle switches back to Current at
        // any time.
        state.motion = MotionSettings {
            preset: PreviewPreset::Candidate,
            reduced_motion: false,
        };
        Self { state }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::apply(ui.ctx(), self.state.mode);
        let style = theme::meridian_style(self.state.mode);
        let panel = egui::Frame::central_panel(&style).inner_margin(egui::Margin::same(16));
        egui::CentralPanel::default()
            .frame(panel)
            .show(ui, |ui| {
                ui.set_style(style);
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| body::show(ui, &mut self.state));
            });
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::meridian_visuals(self.state.mode)
            .panel_fill
            .to_normalized_gamma_f32()
    }
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "meridian-egui gallery",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            let gallery = Gallery::default();
            theme::apply(&cc.egui_ctx, gallery.state.mode);
            Ok(Box::new(gallery))
        }),
    )
}
