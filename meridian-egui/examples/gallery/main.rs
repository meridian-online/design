//! An eframe window showing every component and composition this crate draws,
//! in the order and under the section numbers of `components/sheet.html`, so the
//! adapter can be looked at beside the sheet rather than only asserted.
//! `eframe` is a dev-dependency, so this example — and the windowing and render
//! stack it pulls — never reaches a consumer that links `meridian-egui`.
//!
//! Run with `cargo run --example gallery -p meridian-egui` (needs a display), and
//! add `-- button`, or another name from `body::PARTS`, to draw one component.
//! Under CI it is *compiled* by `clippy --all-targets`, which keeps it from
//! rotting. The drawing itself is `body::show`, which `tests/gallery.rs` also
//! renders headlessly in both modes.

mod body;

use body::GalleryState;
use meridian_egui::theme;

#[derive(Default)]
struct Gallery {
    state: GalleryState,
    /// The one part to draw, or the whole gallery.
    part: Option<String>,
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::apply(ui.ctx(), self.state.mode);
        ui.reset_style();
        let panel = egui::Frame::central_panel(ui.style()).inner_margin(egui::Margin::same(16));
        egui::CentralPanel::default().frame(panel).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| match &self.part {
                    Some(part) => {
                        body::show_part(ui, &mut self.state, part);
                    }
                    None => body::show(ui, &mut self.state),
                });
        });
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::meridian_visuals(self.state.mode)
            .panel_fill
            .to_normalized_gamma_f32()
    }
}

fn main() -> eframe::Result<()> {
    let part = std::env::args().nth(1);
    if let Some(part) = part.as_deref().filter(|p| !body::PARTS.contains(p)) {
        eprintln!(
            "no part is called {part}; the parts are {}",
            body::PARTS.join(", ")
        );
        std::process::exit(2);
    }
    eframe::run_native(
        "meridian-egui gallery",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            let gallery = Gallery {
                part,
                ..Gallery::default()
            };
            theme::apply(&cc.egui_ctx, gallery.state.mode);
            Ok(Box::new(gallery))
        }),
    )
}
