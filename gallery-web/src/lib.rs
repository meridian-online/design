//! The gallery in a web page: the components a component page shows as
//! Brightfield's are drawn by `meridian-egui` itself, not by a picture of it.
//!
//! The drawing is the gallery example's own (`body::show_part`), so what the page
//! shows, what `cargo run --example gallery` shows and what `tests/gallery.rs`
//! renders are one piece of code. This crate adds the browser's half: a canvas to
//! draw on, the page's theme and motion settings, and the height the drawing came
//! to, which the page gives the canvas.
#![cfg(target_arch = "wasm32")]

#[path = "../../meridian-egui/examples/gallery/body.rs"]
mod body;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use body::GalleryState;
use meridian_egui::{theme, Mode};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

/// The space between the canvas's edge and the drawing, the page's own.
const MARGIN: i8 = 16;

/// The least height a part needs. What floats over the whole window, a modal or a
/// notification, takes no room in the drawing and would be cut off without it.
fn room(part: &str) -> f32 {
    match part {
        "modal" | "notification" => 360.0,
        "select" | "combobox" | "filter-menu" | "context-menu" => 260.0,
        "hover-card" => 220.0,
        "tooltip" => 140.0,
        _ => 0.0,
    }
}

/// What the page decides and the gallery follows.
#[derive(Clone, Copy, PartialEq)]
struct Settings {
    dark: bool,
    reduced_motion: bool,
}

struct Page {
    /// The part to draw, or the whole gallery when it is empty.
    part: String,
    settings: Rc<Cell<Settings>>,
    state: GalleryState,
    canvas: HtmlCanvasElement,
    height: f32,
}

impl eframe::App for Page {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let settings = self.settings.get();
        self.state.mode = if settings.dark {
            Mode::Dark
        } else {
            Mode::Light
        };
        self.state.motion.reduced_motion = settings.reduced_motion;
        theme::apply(ui.ctx(), self.state.mode);
        ui.reset_style();

        let frame = egui::Frame::central_panel(ui.style()).inner_margin(egui::Margin::same(MARGIN));
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            // Measured apart from the panel, which is as tall as the canvas
            // whatever it holds.
            let drawn = ui.scope(|ui| {
                // Only while something inside has the keys, so that going in
                // lands on the first control and not on the edge before it.
                let inside = ui.memory(|memory| memory.focused().is_some());
                if inside {
                    self.edge(ui, "leave-previous");
                }
                if self.part.is_empty() {
                    body::show(ui, &mut self.state);
                } else {
                    body::show_part(ui, &mut self.state, &self.part);
                }
                if inside {
                    self.edge(ui, "leave-next");
                } else if ui.memory(|memory| memory.focused().is_none()) {
                    self.pass(ui);
                }
            });
            let height = drawn.response.rect.height() + 2.0 * f32::from(MARGIN);
            self.fit(height.max(room(&self.part)));
        });
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::meridian_visuals(self.state.mode)
            .panel_fill
            .to_normalized_gamma_f32()
    }
}

impl Page {
    /// An end of the drawing, which Tab reaches past the last control and
    /// Shift+Tab before the first. egui would go round to the other end and the
    /// browser is never told, so the page is: it listens for `event` and moves the
    /// keys on. Under an open modal egui passes over both, so the keys stay with
    /// the modal's own controls.
    fn edge(&self, ui: &mut egui::Ui, event: &str) {
        let at = egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::ZERO);
        let sense = egui::Sense::focusable_noninteractive();
        let edge = ui.interact(at, ui.id().with(event), sense);
        if edge.has_focus() {
            edge.surrender_focus();
            self.tell(event);
        }
    }

    /// Hand Tab straight on when no control in the drawing took it: a status pill
    /// or a keycap is there to be read, and has nothing to stop at.
    fn pass(&self, ui: &egui::Ui) {
        let (tab, back) =
            ui.input(|input| (input.key_pressed(egui::Key::Tab), input.modifiers.shift));
        if tab {
            self.tell(if back { "leave-previous" } else { "leave-next" });
        }
    }

    fn tell(&self, event: &str) {
        if let Ok(event) = web_sys::Event::new(event) {
            let _ = self.canvas.dispatch_event(&event);
        }
    }

    /// Give the canvas the height its drawing came to, so the page scrolls and the
    /// canvas does not.
    fn fit(&mut self, height: f32) {
        let height = height.ceil();
        if (height - self.height).abs() >= 1.0 {
            self.height = height;
            let _ = self
                .canvas
                .style()
                .set_property("height", &format!("{height}px"));
        }
    }
}

/// One canvas drawing one part.
#[wasm_bindgen]
pub struct Live {
    runner: eframe::WebRunner,
    settings: Rc<Cell<Settings>>,
    context: Rc<RefCell<Option<egui::Context>>>,
}

#[wasm_bindgen]
impl Live {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(dark: bool, reduced_motion: bool) -> Self {
        Self {
            runner: eframe::WebRunner::new(),
            settings: Rc::new(Cell::new(Settings {
                dark,
                reduced_motion,
            })),
            context: Rc::default(),
        }
    }

    /// Start drawing `part` on `canvas`. An empty name draws the whole gallery.
    ///
    /// # Errors
    ///
    /// When no part has that name, or the browser gives the canvas no WebGL.
    pub async fn start(&self, canvas: HtmlCanvasElement, part: String) -> Result<(), JsValue> {
        if !part.is_empty() && !body::PARTS.contains(&part.as_str()) {
            return Err(JsValue::from_str(&format!("no part is called {part}")));
        }
        let options = eframe::WebOptions {
            // The page scrolls under the pointer; nothing in a part does.
            should_prevent_default: Box::new(|event| {
                !matches!(
                    event,
                    egui::Event::MouseWheel { .. } | egui::Event::Touch { .. }
                )
            }),
            ..Default::default()
        };
        let settings = Rc::clone(&self.settings);
        let context = Rc::clone(&self.context);
        let target = canvas.clone();
        self.runner
            .start(
                canvas,
                options,
                Box::new(move |cc| {
                    *context.borrow_mut() = Some(cc.egui_ctx.clone());
                    Ok(Box::new(Page {
                        part,
                        settings,
                        state: GalleryState::default(),
                        canvas: target,
                        height: 0.0,
                    }))
                }),
            )
            .await
    }

    /// Follow the page's theme and motion switches.
    pub fn set(&self, dark: bool, reduced_motion: bool) {
        self.settings.set(Settings {
            dark,
            reduced_motion,
        });
        if let Some(context) = self.context.borrow().as_ref() {
            context.request_repaint();
        }
    }
}
