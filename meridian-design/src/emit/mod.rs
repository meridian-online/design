//! Emitters — every downstream artefact is generated from this crate and
//! pinned by a conformance test (ADR 0008): `tokens.css` for the web, and
//! `reference/tokens.md`, the browsable sheet. The desktop app consumes the
//! tokens through the `meridian-egui` adapter (ADR 0011), so this module
//! carries no desktop emitter of its own.
//!
//! The two are not siblings. `tokens_css` is the source: it reads the token
//! modules and is the artefact a consumer takes. `tokens_md` reads *it*, so
//! the sheet restates no token name and no value, and the pair cannot drift.

mod markdown;
mod swatches;
pub use markdown::tokens_md;
pub use swatches::palette_svg;

use crate::chrome::{InkTokens, INK_DARK, INK_LIGHT};
use crate::colour::Rgba;
use crate::scales::*;
use crate::viz::*;

/// The interaction states, as the suffix each one takes in an emitted name.
/// Order matches [`crate::colour::StateSet::all`], and the reference sheet
/// derives its own column labels from these rather than keeping a second list.
pub(super) const STATES: [&str; 6] = ["", "-hover", "-active", "-selected", "-focus", "-disabled"];

fn scale(css: &mut String, name: &str, s: &[Rgba; 12]) {
    for (i, c) in s.iter().enumerate() {
        css.push_str(&format!("  --m-{}-{}: {};\n", name, i + 1, c.hex()));
    }
}

fn ink(css: &mut String, t: &InkTokens) {
    css.push_str(&format!("  --m-surface: {};\n", t.surface.hex()));
    css.push_str(&format!("  --m-page: {};\n", t.page.hex()));
    css.push_str(&format!("  --m-ink: {};\n", t.ink_primary.hex()));
    css.push_str(&format!(
        "  --m-ink-secondary: {};\n",
        t.ink_secondary.hex()
    ));
    css.push_str(&format!("  --m-ink-muted: {};\n", t.ink_muted.hex()));
    css.push_str(&format!("  --m-gridline: {};\n", t.gridline.hex()));
    css.push_str(&format!("  --m-baseline: {};\n", t.baseline.hex()));
    css.push_str(&format!("  --m-focus: {};\n", t.focus.hex()));
}

/// The six ramps in emission order, each with the name every artefact gives
/// it. Stated once: three emitters need this pairing and a seventh hue should
/// be added in one place, not found by grepping for the other five.
pub(super) fn ramps(dark: bool) -> [(&'static str, &'static [Rgba; 12]); 6] {
    if dark {
        [
            ("gray", &GRAY_DARK),
            ("cobalt", &COBALT_DARK),
            ("red", &RED_DARK),
            ("amber", &AMBER_DARK),
            ("green", &GREEN_DARK),
            ("blue", &BLUE_DARK),
        ]
    } else {
        [
            ("gray", &GRAY_LIGHT),
            ("cobalt", &COBALT_LIGHT),
            ("red", &RED_LIGHT),
            ("amber", &AMBER_LIGHT),
            ("green", &GREEN_LIGHT),
            ("blue", &BLUE_LIGHT),
        ]
    }
}

fn mode_block(css: &mut String, dark: bool) {
    for (name, ramp) in ramps(dark) {
        scale(css, name, ramp);
    }
    // Temporary #hex compatibility aliases for downstream consumers still
    // reading `--m-maritime-*` (kept as raw hex literals so `motion/tokens.py`
    // and swatch parsers read them directly without `var()` indirection).
    scale(
        css,
        "maritime",
        if dark { &COBALT_DARK } else { &COBALT_LIGHT },
    );
    let cat = if dark {
        &CATEGORICAL_DARK
    } else {
        &CATEGORICAL_LIGHT
    };
    for (i, c) in cat.iter().enumerate() {
        css.push_str(&format!("  --m-cat-{}: {};\n", i + 1, c.hex()));
    }
    css.push_str(&format!(
        "  --m-null-ink: {};\n",
        if dark { NULL_INK_DARK } else { NULL_INK_LIGHT }.hex()
    ));
    css.push_str(&format!(
        "  --m-div-mid: {};\n",
        if dark {
            DIVERGING_MID_DARK
        } else {
            DIVERGING_MID_LIGHT
        }
        .hex()
    ));
    ink(css, if dark { &INK_DARK } else { &INK_LIGHT });
    semantic_block(css, dark);
}

/// Format a logical-pixel dimension: integral values lose their `.0`, so the
/// artefact reads like hand-written CSS and diffs stay legible.
fn px(v: f32) -> String {
    if v.fract() == 0.0 {
        format!("{}px", v as i64)
    } else {
        format!("{v}px")
    }
}

fn decl(css: &mut String, name: &str, value: &str) {
    css.push_str(&format!("  --m-{name}: {value};\n"));
}

/// Mode-invariant, non-colour tokens: the box model, the type sizes, the
/// motion grammar. Emitted once in `:root` - none of them changes with theme.
fn geometry(css: &mut String) {
    use crate::control::*;
    use crate::elevation;
    use crate::focus;
    use crate::motion;
    use crate::radius;
    use crate::spacing::*;
    use crate::typography::{
        CARD_TITLE_SIZE, CHART_LABEL_SIZE, CLAIM_SIZE, LABEL_SIZE, LABEL_TRACKING_EM,
        LABEL_UPPERCASE, MONO_FAMILY, SANS_FAMILY, TITLE_SIZE, TITLE_WEIGHT, UI_SIZE,
    };

    decl(css, "font-sans", &format!("\"{SANS_FAMILY}\""));
    decl(css, "font-mono", &format!("\"{MONO_FAMILY}\""));
    decl(css, "font-size-ui", &px(UI_SIZE));
    decl(css, "font-size-chart", &px(CHART_LABEL_SIZE));
    decl(css, "font-size-claim", &px(CLAIM_SIZE));
    decl(css, "font-size-title", &px(TITLE_SIZE));
    decl(css, "font-size-card-title", &px(CARD_TITLE_SIZE));
    decl(css, "title-weight", &TITLE_WEIGHT.to_string());
    decl(css, "label-size", &px(LABEL_SIZE));
    decl(css, "label-tracking", &format!("{LABEL_TRACKING_EM}em"));
    decl(
        css,
        "label-transform",
        if LABEL_UPPERCASE { "uppercase" } else { "none" },
    );

    decl(css, "radius-none", &px(radius::NONE));
    decl(css, "radius-chip", &px(radius::CHIP));
    decl(css, "radius-control", &px(radius::CONTROL));
    decl(css, "radius-panel", &px(radius::PANEL));
    decl(css, "radius-floating-panel", &px(radius::FLOATING_PANEL));
    decl(css, "radius-full", &px(radius::FULL));

    for (i, s) in SPACE.iter().enumerate() {
        decl(css, &format!("space-{i}"), &px(*s));
    }
    decl(css, "panel-padding", &px(PANEL_PADDING));
    decl(css, "section-gap", &px(SECTION_GAP));
    decl(css, "pane-gap", &px(PANE_GAP));
    decl(css, "icon-label-gap", &px(ICON_LABEL_GAP));
    decl(css, "control-gap", &px(CONTROL_GAP));
    decl(css, "modal-padding", &px(MODAL_PADDING));
    decl(css, "modal-width-narrow", &px(MODAL_WIDTH_NARROW));
    decl(css, "modal-width-default", &px(MODAL_WIDTH_DEFAULT));
    decl(css, "modal-width-sheet-max", &px(MODAL_WIDTH_SHEET_MAX));
    decl(css, "modal-height-sheet-min", &px(MODAL_HEIGHT_SHEET_MIN));
    decl(css, "modal-height-sheet-max", &px(MODAL_HEIGHT_SHEET_MAX));
    decl(css, "popover-width", &px(POPOVER_WIDTH));
    decl(css, "band-height", &px(BAND_HEIGHT));
    decl(css, "list-inset", &px(LIST_INSET));
    decl(css, "floating-inset", &px(FLOATING_INSET));

    decl(css, "row-dense", &px(ROW_DENSE));
    decl(css, "row-grid", &px(ROW_GRID));
    decl(css, "row-preview", &px(ROW_PREVIEW));
    decl(css, "row-comfortable", &px(ROW_COMFORTABLE));

    decl(css, "control-xs", &px(HEIGHT_XS));
    decl(css, "control-sm", &px(CHROME_SM));
    decl(css, "control-md", &px(CHROME_MD));
    decl(css, "control-lg", &px(CHROME_LG));
    decl(css, "chrome-pad-x", &px(CHROME_PAD_X));

    decl(css, "icon-xs", &px(ICON_XS));
    decl(css, "icon-sm", &px(ICON_SM));
    decl(css, "icon-md", &px(ICON_MD));
    decl(css, "icon-lg", &px(ICON_LG));
    decl(css, "icon-xl", &px(ICON_XL));

    decl(css, "focus-ring-width", &px(focus::RING_WIDTH));
    decl(css, "focus-ring-offset", &px(focus::RING_OFFSET));
    decl(css, "focus-ring-inset", &px(focus::RING_INSET));
    decl(css, "focus-ring-bleed", &px(focus::RING_BLEED));
    decl(
        css,
        "focus-ring-width-on-solid",
        &px(focus::RING_WIDTH_ON_SOLID),
    );

    decl(css, "hairline", &px(HAIRLINE));
    decl(css, "surface-ring", &px(elevation::SURFACE_RING));
    decl(css, "row-bar-width", &px(ROW_BAR_WIDTH));
    decl(css, "tab-bar-width", &px(TAB_BAR_WIDTH));
    decl(css, "keycap-foot-width", &px(KEYCAP_FOOT_WIDTH));
    decl(css, "keycap-height", &px(KEYCAP_HEIGHT));
    decl(
        css,
        "keycap-height-in-control",
        &px(KEYCAP_HEIGHT_IN_CONTROL),
    );
    decl(css, "keycap-inset-in-control", &px(KEYCAP_INSET_IN_CONTROL));
    decl(css, "gutter-lane", &px(GUTTER_LANE));
    decl(css, "gutter-pad", &px(GUTTER_PAD));
    decl(css, "gutter-edge-stroke", &px(GUTTER_EDGE_STROKE));
    decl(css, "step-mark-cell", &px(STEP_MARK_CELL));
    decl(css, "step-mark", &px(STEP_MARK));
    decl(css, "step-mark-stroke", &px(STEP_MARK_STROKE));
    decl(css, "step-mark-disc-radius", &px(STEP_MARK_DISC_RADIUS));
    decl(css, "step-mark-diamond-reach", &px(STEP_MARK_DIAMOND_REACH));
    decl(css, "step-mark-dot-radius", &px(STEP_MARK_DOT_RADIUS));
    decl(css, "timeline-width", &px(TIMELINE_WIDTH));
    decl(css, "timeline-bar-height", &px(TIMELINE_BAR_HEIGHT));
    decl(css, "duration-width", &px(DURATION_WIDTH));
    decl(css, "dot", &px(DOT));

    decl(css, "ease-out", motion::EASE_OUT_CSS);
    decl(css, "motion-micro", &format!("{}ms", motion::MICRO_MS));
    decl(css, "motion-lead", &format!("{}ms", motion::LEAD_MS));
    decl(css, "motion-spatial", &format!("{}ms", motion::SPATIAL_MS));
    decl(css, "motion-morph", &format!("{}ms", motion::MORPH_MS));
    decl(css, "motion-trail", &format!("{}ms", motion::TRAIL_MS));
    decl(css, "motion-count", &format!("{}ms", motion::COUNT_MS));
    decl(
        css,
        "motion-shimmer-delay",
        &format!("{}ms", motion::SHIMMER_DELAY_MS),
    );
    decl(
        css,
        "motion-press-scale",
        &format!("{}", motion::PRESS_SCALE),
    );
    decl(
        css,
        "motion-animation-time",
        &format!("{}s", motion::ANIMATION_TIME),
    );
}

fn format_shadow_layers(layers: &[crate::elevation::Shadow]) -> String {
    layers
        .iter()
        .map(|sh| {
            format!(
                "{} {} {} {} {}",
                px(sh.x),
                px(sh.y),
                px(sh.blur),
                px(sh.spread),
                sh.colour.hex()
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The semantic layer, per mode. Names mirror the Rust field paths so a
/// reviewer can move between the two without a lookup table.
fn semantic_block(css: &mut String, dark: bool) {
    use crate::elevation::{self, Elevation};
    use crate::semantic::{semantic, Role};

    let s = semantic(dark);

    decl(css, "surface-frame", &s.surfaces.frame.hex());
    decl(css, "surface-frame-hover", &s.surfaces.frame_hover.hex());
    decl(css, "surface-frame-active", &s.surfaces.frame_active.hex());
    decl(css, "surface-app", &s.surfaces.app.hex());
    decl(css, "surface-raised", &s.surfaces.raised.hex());
    decl(css, "surface-sunken", &s.surfaces.sunken.hex());
    decl(css, "surface-overlay", &s.surfaces.overlay.hex());
    decl(
        css,
        "surface-overlay-hover",
        &s.surfaces.overlay_hover.hex(),
    );
    decl(
        css,
        "surface-overlay-active",
        &s.surfaces.overlay_active.hex(),
    );
    decl(css, "surface-sidebar", &s.surfaces.sidebar.hex());
    decl(css, "surface-header", &s.surfaces.header.hex());
    decl(css, "map-ocean", &s.surfaces.map_ocean.hex());
    decl(css, "map-land", &s.surfaces.map_land.hex());
    decl(css, "map-stroke", &s.surfaces.map_stroke.hex());
    decl(css, "surface-scrim", &s.surfaces.scrim.hex());

    decl(css, "border-subtle", &s.borders.subtle.hex());
    decl(css, "border-default", &s.borders.default_.hex());
    decl(css, "border-strong", &s.borders.strong.hex());
    decl(css, "border-control", &s.borders.control.hex());
    decl(css, "border-focus", &s.borders.focus.hex());
    decl(css, "border-divider", &s.borders.divider.hex());
    decl(
        css,
        "border-divider-overlay",
        &s.borders.divider_overlay.hex(),
    );

    decl(css, "text-primary", &s.text.primary.hex());
    decl(css, "text-secondary", &s.text.secondary.hex());
    decl(css, "text-muted", &s.text.muted.hex());
    decl(css, "text-placeholder", &s.text.placeholder.hex());
    decl(css, "text-disabled", &s.text.disabled.hex());
    decl(css, "text-on-solid", &s.text.on_solid.hex());
    decl(css, "text-on-solid-bright", &s.text.on_solid_bright.hex());
    decl(css, "text-on-deemphasised", &s.text.on_deemphasised.hex());
    decl(css, "text-link", &s.text.link.hex());
    decl(css, "text-link-hover", &s.text.link_hover.hex());
    decl(css, "text-link-active", &s.text.link_active.hex());

    for role in Role::ALL {
        let rc = s.role(role);
        for (channel, set) in [
            ("bg", rc.background),
            ("fg", rc.foreground),
            ("border", rc.border),
        ] {
            for (state, colour) in STATES.iter().zip(set.all()) {
                decl(
                    css,
                    &format!("{}-{channel}{state}", role.name()),
                    &colour.hex(),
                );
            }
        }
    }

    decl(css, "rows-bg", &s.rows.background.hex());
    decl(css, "rows-head-bg", &s.rows.header_background.hex());
    decl(css, "rows-head-fg", &s.rows.header_foreground.hex());
    decl(css, "rows-foot-bg", &s.rows.footer_background.hex());
    decl(css, "rows-foot-fg", &s.rows.footer_foreground.hex());
    decl(css, "rows-stripe-bg", &s.rows.stripe_background.hex());
    decl(css, "rows-hover-bg", &s.rows.hover_background.hex());
    decl(css, "rows-selected-bg", &s.rows.selected_background.hex());
    decl(css, "rows-selected-border", &s.rows.selected_border.hex());
    decl(css, "rows-cursor-bg", &s.rows.cursor_background.hex());
    decl(css, "rows-cursor-bar", &s.rows.cursor_bar.hex());
    decl(css, "rows-border", &s.rows.row_border.hex());

    decl(css, "tabs-bar-bg", &s.tabs.bar_background.hex());
    decl(css, "tabs-segmented-bg", &s.tabs.segmented_background.hex());
    decl(css, "tabs-bg", &s.tabs.background.hex());
    decl(css, "tabs-fg", &s.tabs.foreground.hex());
    decl(css, "tabs-active-bg", &s.tabs.active_background.hex());
    decl(css, "tabs-active-fg", &s.tabs.active_foreground.hex());
    decl(css, "tabs-active-bar", &s.tabs.active_bar.hex());

    decl(css, "scrollbar-track", &s.scrollbar.track.hex());
    decl(css, "scrollbar-thumb", &s.scrollbar.thumb.hex());
    decl(css, "scrollbar-thumb-hover", &s.scrollbar.thumb_hover.hex());

    decl(css, "editor-caret", &s.editor.caret.hex());
    decl(css, "editor-selection", &s.editor.selection.hex());

    decl(css, "drop-target", &s.drag_drop.drop_target.hex());
    decl(css, "drag-border", &s.drag_drop.drag_border.hex());

    decl(css, "skeleton", &s.feedback.skeleton.hex());
    decl(css, "progress-track", &s.feedback.progress_track.hex());
    decl(css, "progress-bar", &s.feedback.progress_bar.hex());
    decl(css, "slider-track", &s.feedback.slider_track.hex());
    decl(css, "slider-thumb", &s.feedback.slider_thumb.hex());

    decl(css, "mark-not-run", &s.marks.not_run.hex());
    decl(css, "mark-running", &s.marks.running.hex());
    decl(css, "mark-ok", &s.marks.ok.hex());
    decl(css, "mark-failed", &s.marks.failed.hex());
    decl(css, "mark-stale", &s.marks.stale.hex());

    decl(css, "keycap-on-solid-rule", &s.keycap.on_solid_rule.hex());
    decl(css, "keycap-on-solid-foot", &s.keycap.on_solid_foot.hex());

    let cs = &s.column_shading;
    decl(css, "column-shading-numeric-ink", &cs.numeric_ink.hex());
    decl(css, "column-shading-text-ink", &cs.text_ink.hex());
    decl(css, "column-shading-temporal-ink", &cs.temporal_ink.hex());
    decl(css, "column-shading-place-ink", &cs.place_ink.hex());
    decl(css, "column-shading-sentinel-ink", &cs.sentinel_ink.hex());
    decl(css, "column-shading-sentinel-fill", &cs.sentinel_fill.hex());
    decl(css, "column-shading-numeric-wash", &cs.numeric_wash.hex());
    decl(css, "column-shading-text-wash", &cs.text_wash.hex());
    decl(css, "column-shading-temporal-wash", &cs.temporal_wash.hex());
    decl(
        css,
        "column-shading-numeric-accent",
        &cs.numeric_accent.hex(),
    );
    decl(css, "column-shading-text-accent", &cs.text_accent.hex());
    decl(
        css,
        "column-shading-temporal-accent",
        &cs.temporal_accent.hex(),
    );
    decl(css, "column-shading-place-wash", &cs.place_wash.hex());
    decl(css, "column-shading-place-accent", &cs.place_accent.hex());
    decl(css, "column-shading-source-wash", &cs.source_wash.hex());
    decl(css, "column-shading-source-bar", &cs.source_bar.hex());
    decl(css, "column-shading-preview-wash", &cs.preview_wash.hex());
    decl(css, "column-shading-preview-bar", &cs.preview_bar.hex());
    decl(css, "column-shading-invalid-wash", &cs.invalid_wash.hex());
    decl(
        css,
        "column-shading-numeric-bar-fill",
        &cs.numeric_bar_fill.hex(),
    );
    decl(
        css,
        "column-shading-numeric-bar-stroke",
        &cs.numeric_bar_stroke.hex(),
    );
    decl(
        css,
        "column-shading-categorical-bar-fill",
        &cs.categorical_bar_fill.hex(),
    );
    decl(
        css,
        "column-shading-temporal-bar-fill",
        &cs.temporal_bar_fill.hex(),
    );
    decl(css, "column-shading-text-bar-fill", &cs.text_bar_fill.hex());
    decl(
        css,
        "column-shading-place-bar-fill",
        &cs.place_bar_fill.hex(),
    );
    decl(css, "column-shading-other-hatch", &cs.other_hatch.hex());

    for (name, ink) in s.stages.all() {
        decl(css, &format!("stage-{name}-fg"), &ink.foreground.hex());
        decl(css, &format!("stage-{name}-bg"), &ink.background.hex());
        decl(css, &format!("stage-{name}-border"), &ink.border.hex());
    }

    let c = &s.containers;
    decl(css, "sidebar-bg", &c.sidebar_background.hex());
    decl(css, "sidebar-border", &c.sidebar_border.hex());
    decl(css, "title-bar-bg", &c.title_bar_background.hex());
    decl(css, "status-bar-bg", &c.status_bar_background.hex());
    decl(css, "tiles-bg", &c.tiles_background.hex());
    decl(css, "group-box-bg", &c.group_box_background.hex());
    decl(
        css,
        "group-box-title-fg",
        &c.group_box_title_foreground.hex(),
    );
    decl(
        css,
        "description-label-bg",
        &c.description_label_background.hex(),
    );
    decl(
        css,
        "description-label-fg",
        &c.description_label_foreground.hex(),
    );
    decl(css, "accordion-bg", &c.accordion_background.hex());
    decl(
        css,
        "accordion-hover-bg",
        &c.accordion_hover_background.hex(),
    );
    decl(css, "popover-bg", &c.popover_background.hex());
    decl(css, "window-border", &c.window_border.hex());

    // Elevation: cards, controls, overlays, and modals each emit a 0.5 px warm
    // surface ring paired with diffused shadows; flat rows, cells, bands, and
    // docked sheets (`Elevation::Flat`) cast nothing and emit no shadow token.
    for (name, layers) in [
        ("shadow-card", Elevation::Raised.css_layers(dark)),
        ("shadow-card-hover", elevation::card_hover(dark).css_layers),
        ("shadow-control", elevation::control(dark).css_layers),
        (
            "shadow-control-hover",
            elevation::control_hover(dark).css_layers,
        ),
        (
            "shadow-floating-panel",
            Elevation::FloatingPanel.css_layers(dark),
        ),
        ("shadow-overlay", Elevation::Overlay.css_layers(dark)),
        ("shadow-modal", Elevation::Modal.css_layers(dark)),
    ] {
        decl(css, name, &format_shadow_layers(layers));
    }
}

/// Emit the CSS custom-properties artefact (light `:root`, dark under
/// `.dark`, matching the web repo's theme class). Deterministic by
/// construction; `tests/conformance.rs` pins the exact output.
pub fn tokens_css() -> String {
    let mut css = String::new();
    css.push_str("/* Generated by meridian-design — do not edit by hand. */\n");
    css.push_str(":root {\n");
    css.push_str(&format!("  --meridian-cobalt: {};\n", crate::COBALT.hex()));
    css.push_str(&format!(
        "  --meridian-maritime: {};\n",
        crate::MARITIME.hex()
    ));
    mode_block(&mut css, false);
    // Mode-invariant values.
    for (i, c) in SEQUENTIAL_MERIDIAN.iter().enumerate() {
        css.push_str(&format!("  --m-seq-{}: {};\n", 100 + i * 50, c.hex()));
    }
    for (i, c) in DIVERGING_BLUE_ARM.iter().enumerate() {
        css.push_str(&format!("  --m-div-blue-{}: {};\n", i + 1, c.hex()));
    }
    for (i, c) in DIVERGING_RED_ARM.iter().enumerate() {
        css.push_str(&format!("  --m-div-red-{}: {};\n", i + 1, c.hex()));
    }
    css.push_str(&format!("  --m-status-good: {};\n", STATUS.good.hex()));
    css.push_str(&format!(
        "  --m-status-warning: {};\n",
        STATUS.warning.hex()
    ));
    css.push_str(&format!(
        "  --m-status-serious: {};\n",
        STATUS.serious.hex()
    ));
    css.push_str(&format!(
        "  --m-status-critical: {};\n",
        STATUS.critical.hex()
    ));
    geometry(&mut css);
    css.push_str("}\n.dark {\n");
    mode_block(&mut css, true);
    css.push_str("}\n");
    css
}
