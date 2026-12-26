//! The one list-row treatment.
//!
//! Every "row of things you can hover, select, and click" — picker matches,
//! navigation lists, palette results — draws through [`list_row`], which
//! paints hover/selected/pressed state **from the semantic row tokens only**.
//! The function takes no fill colour and no height in pixels: the height is a
//! rung of the row ladder ([`RowHeight`]) and the state fills come from
//! [`meridian_design::semantic()`], so a hand-rolled row background cannot be
//! expressed through this API at all. That is deliberate — the audit behind
//! ADR 0011 found rows re-inventing their own accent at the call site, and the
//! durable fix is an API with no fill parameter to misuse. The one ink a caller
//! may pass is the cursor bar's ([`ListRow::bar_ink`]): a surface that marks a
//! kind of data by hue puts it there and nowhere else on the row.
//!
//! Hover-revealed affordances are **visibility-based**: the content closure
//! receives the row's [`RowState`] and simply does not add the affordance
//! widgets when the row is not hovered. Nothing is drawn at zero opacity —
//! a transparent widget still sits in the hit-test order and steals hover from
//! the row underneath it, which is the failure mode this closure shape exists
//! to rule out. The *row* is the hover sensor (its full rect is interacted
//! before content is laid out), so affordances appearing on hover cannot
//! flicker: the pointer is over the row whether or not the affordance exists
//! yet.

use egui::{Color32, Rect, Sense, UiBuilder};
use meridian_design::control::ROW_BAR_WIDTH;
use meridian_design::{radius, semantic, Role};

use crate::theme::to_color32;
use crate::tokens::Tokens;
use crate::MeridianUi;

/// A rung of the row-height ladder. There is no pixel parameter — a surface
/// picks a rung, never invents a height (the density stance in the token
/// crate's spacing module).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowHeight {
    /// Hot dense lists (leaderboard-class rows).
    Dense,
    /// Virtualised data grids — the default for picker matches.
    Grid,
    /// Preview tables.
    Preview,
    /// Comfortable lists (settings, navigation).
    Comfortable,
}

impl RowHeight {
    /// The rung's height in logical pixels, resolved from the shared tokens.
    #[must_use]
    pub fn px(self, tokens: &Tokens) -> f32 {
        tokens.rows[match self {
            RowHeight::Dense => 0,
            RowHeight::Grid => 1,
            RowHeight::Preview => 2,
            RowHeight::Comfortable => 3,
        }]
    }
}

/// Configuration for one [`list_row`]: which rung, whether the row is the one
/// under the cursor, and — for a caller that marks a kind of data with its bar —
/// the bar's ink. Nothing else is configurable — treatment is the tokens' job.
#[derive(Clone, Copy, Debug)]
pub struct ListRow {
    height: RowHeight,
    custom_height: Option<f32>,
    selected: bool,
    bar_ink: Option<Color32>,
    inert: bool,
    no_pointer_fill: bool,
    no_background: bool,
    wash: bool,
}

impl ListRow {
    /// A row at `height`, unselected.
    #[must_use]
    pub fn new(height: RowHeight) -> Self {
        Self {
            height,
            custom_height: None,
            selected: false,
            bar_ink: None,
            inert: false,
            no_pointer_fill: false,
            no_background: false,
            wash: false,
        }
    }

    /// Override row height in logical pixels (used by candidate-mode menu rows).
    #[must_use]
    pub(crate) fn with_height(mut self, height: f32) -> Self {
        self.custom_height = Some(height);
        self
    }

    /// Suppress `list_row`'s own background fills and cursor bar so a caller
    /// painting candidate inset surfaces owns the entire background pass.
    #[must_use]
    pub(crate) fn no_background(mut self) -> Self {
        self.no_background = true;
        self
    }

    /// The pointer draws no fill on the row (hover or pressed) but the row still
    /// takes its click. For an unavailable row whose click moves the cursor.
    #[must_use]
    pub(crate) fn no_pointer_fill(mut self) -> Self {
        self.no_pointer_fill = true;
        self
    }

    /// The row takes the cursor but not the pointer: no click, no hover fill, no
    /// pressed fill, and no keyboard focus of its own. For a row that is
    /// unavailable and still walked with the keys.
    #[must_use]
    pub(crate) fn inert(mut self) -> Self {
        self.no_pointer_fill = true;
        self.inert = true;
        self
    }

    /// The row is the selected thing — the node a canvas shows — rather than
    /// where the keys act: the selection wash (`rows.selected_background`) with
    /// a 1px inside rule in `rows.selected_border`, over any pointer fill. The
    /// cursor's bar, when the row also has the cursor, is drawn over the rule.
    #[must_use]
    pub(crate) fn wash(mut self, on: bool) -> Self {
        self.wash = on;
        self
    }

    /// Mark the row as the one under the cursor — where the keys act. It takes
    /// the cursor fill and a bar on its leading edge.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// The ink of the bar on the leading edge of the row under the cursor, for
    /// a caller that marks a kind of data with it. Left unset, the bar is in
    /// the token's ink (`semantic::Rows::cursor_bar`, the focus ink). It has no
    /// effect on a row that is not under the cursor: only the cursor has a bar.
    #[must_use]
    pub fn bar_ink(mut self, ink: Color32) -> Self {
        self.bar_ink = Some(ink);
        self
    }
}

/// The interaction state a row's content closure sees while laying itself
/// out — the basis for visibility-based hover affordances.
#[derive(Clone, Copy, Debug)]
pub struct RowState {
    /// The pointer is over the row (anywhere in its rect, including over
    /// child widgets).
    pub hovered: bool,
    /// The row is the one under the cursor.
    pub selected: bool,
    /// The primary button is down on the row.
    pub pressed: bool,
}

/// What [`list_row`] hands back: the row's own response (the click target),
/// the state it drew in, and the content closure's return value.
pub struct ListRowResponse<R> {
    /// The full-row interaction response. A click on a child widget inside
    /// the row is *not* reported here — egui resolves the hit to the child —
    /// so "row activated" and "row's button pressed" stay distinct.
    pub response: egui::Response,
    /// The state the row drew in this frame.
    pub state: RowState,
    /// Whatever the content closure returned.
    pub inner: R,
}

impl<R> ListRowResponse<R> {
    /// The row itself was clicked (not a child widget inside it).
    #[must_use]
    pub fn clicked(&self) -> bool {
        self.response.clicked()
    }
}

/// Draw one row: allocate the full available width at the rung's height,
/// paint its state from the semantic row tokens, then lay out `content`
/// vertically centred inside it with ladder padding.
///
/// A row has three looks and no corner. At rest it draws nothing. Under the
/// pointer it takes the hover fill. Under the cursor it takes the cursor fill
/// and a [`ROW_BAR_WIDTH`] bar on its leading edge: the pointer is a passing
/// glance and the cursor is where the keys act, so only the cursor has a bar.
/// The bar is in the token's ink unless the caller passes one with
/// [`ListRow::bar_ink`].
///
/// State precedence: the selection wash (a crate-internal option for a row
/// that is the selected thing) > under the cursor > pressed > hovered >
/// nothing, so the cursor survives losing the pointer. The cursor's bar is drawn
/// over the wash.
pub fn list_row<R>(
    ui: &mut egui::Ui,
    row: ListRow,
    content: impl FnOnce(&mut egui::Ui, RowState) -> R,
) -> ListRowResponse<R> {
    let t = ui.tokens();
    let dark = ui.visuals().dark_mode;
    let sem = semantic(dark);

    let height = row.custom_height.unwrap_or_else(|| row.height.px(t));
    let desired = egui::vec2(ui.available_width(), height);
    let sense = if row.inert {
        Sense::hover()
    } else {
        Sense::click()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);

    let state = RowState {
        hovered: !row.no_pointer_fill && response.contains_pointer(),
        selected: row.selected,
        pressed: !row.no_pointer_fill && response.is_pointer_button_down_on(),
    };

    if !row.no_background && ui.is_rect_visible(rect) {
        let rows = &sem.rows;
        let fill = if row.wash {
            None
        } else if state.selected {
            Some(rows.cursor_background)
        } else if state.pressed {
            // The rows vocabulary has no pressed slot; the neutral role's
            // active state is the token for "a chrome-wearing control, held".
            Some(sem.role(Role::Neutral).background.active)
        } else if state.hovered {
            Some(rows.hover_background)
        } else {
            None
        };
        if row.wash {
            paint_wash(ui.painter(), rect, dark);
        } else if let Some(fill) = fill {
            ui.painter()
                .rect_filled(rect, radius::NONE, to_color32(fill));
        }
        if state.selected {
            let bar = Rect::from_min_size(rect.min, egui::vec2(ROW_BAR_WIDTH, rect.height()));
            let ink = row.bar_ink.unwrap_or_else(|| to_color32(rows.cursor_bar));
            ui.painter().rect_filled(bar, radius::NONE, ink);
        }
    }

    let content_rect = rect.shrink2(egui::vec2(t.space[4], 0.0));
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(content_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let inner = content(&mut child, state);

    ListRowResponse {
        response,
        state,
        inner,
    }
}

/// The selection wash on `rect`: `rows.selected_background` with a 1px inside
/// rule in `rows.selected_border`, as one square shape. The thing that is
/// selected — a focused step row, a focused thin step mark — wears it.
pub(crate) fn paint_wash(painter: &egui::Painter, rect: Rect, dark: bool) {
    let rows = &semantic(dark).rows;
    painter.rect(
        rect,
        radius::NONE,
        to_color32(rows.selected_background),
        egui::Stroke::new(1.0, to_color32(rows.selected_border)),
        egui::StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::TOKENS;

    #[test]
    fn every_rung_resolves_to_its_ladder_value() {
        assert_eq!(RowHeight::Dense.px(&TOKENS), TOKENS.rows[0]);
        assert_eq!(RowHeight::Grid.px(&TOKENS), TOKENS.rows[1]);
        assert_eq!(RowHeight::Preview.px(&TOKENS), TOKENS.rows[2]);
        assert_eq!(RowHeight::Comfortable.px(&TOKENS), TOKENS.rows[3]);
    }

    #[test]
    fn a_row_lays_out_and_reports_state() {
        let mut saw_state: Option<RowState> = None;
        egui::__run_test_ui(|ui| {
            let r = list_row(ui, ListRow::new(RowHeight::Grid).selected(true), |ui, s| {
                ui.label("row");
                s
            });
            saw_state = Some(r.inner);
            assert!(r.state.selected);
        });
        assert!(saw_state.expect("content closure must run").selected);
    }
}
