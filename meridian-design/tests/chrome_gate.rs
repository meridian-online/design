//! The chrome gate — the semantic layer's equivalent of the palette gate.
//!
//! `tests/palette_gate.rs` proves the *data* colours are legible. This proves
//! the *chrome* colours are: text on every surface, ink on every solid, the
//! boundary that identifies a control, and the focus ring against everything
//! it can ever be drawn over.
//!
//! Method: WCAG relative-luminance contrast, from the crate's own
//! `validate::contrast`. No second contrast model — ADRs 0006/0007 settle the
//! method for this system, and mixing a second one would mean two answers to
//! the same question.

use meridian_design::chrome::{INK_DARK, INK_LIGHT};
use meridian_design::scales::{COBALT_DARK, COBALT_LIGHT, GRAY_DARK, GRAY_LIGHT};
use meridian_design::semantic::{semantic, Role, Semantic};
use meridian_design::validate::contrast;
use meridian_design::Rgba;

/// The two floors now live in `validate.rs`, because the reference sheet
/// publishes them beside the ratios it measures and a threshold stated twice
/// is a threshold that can disagree with itself.
use meridian_design::validate::{NON_TEXT_MIN as NON_TEXT, TEXT_MIN as TEXT};

fn modes() -> [(&'static str, &'static Semantic); 2] {
    [("light", semantic(false)), ("dark", semantic(true))]
}

/// Every background chrome can sit on: the planes plus the row states,
/// because a hovered or selected row is where contrast quietly dies.
fn planes(s: &Semantic) -> Vec<(&'static str, Rgba)> {
    vec![
        ("app", s.surfaces.app),
        ("raised", s.surfaces.raised),
        ("sunken", s.surfaces.sunken),
        ("overlay", s.surfaces.overlay),
        ("sidebar", s.surfaces.sidebar),
        ("header", s.surfaces.header),
    ]
}

/// Every background chrome can sit on: the planes plus the row states,
/// because a hovered or selected row is where contrast quietly dies.
fn chrome_backgrounds(s: &Semantic) -> Vec<(&'static str, Rgba)> {
    let mut v = planes(s);
    v.extend([
        ("row-hover", s.rows.hover_background),
        ("row-selected", s.rows.selected_background),
        ("row-stripe", s.rows.stripe_background),
    ]);
    v
}

/// Every fill the focus ink is drawn over as a ring or a bar. The ring is a
/// rule inside the control's edge (`focus::RING_OFFSET` is 0), so it lands on
/// the control's own fill — a field's sunken fill, a row under the pointer or
/// the cursor, a default control in each of its states — and the bars land on
/// the row under the cursor and on the tab strip. A solid fill is not here: the
/// ring there takes the on-solid ink, which the test after this one measures.
fn ring_fills(s: &Semantic) -> Vec<(&'static str, Rgba)> {
    let neutral = s.role(Role::Neutral).background;
    let mut v = chrome_backgrounds(s);
    v.extend([
        ("row-cursor", s.rows.cursor_background),
        ("neutral", neutral.base),
        ("neutral-hover", neutral.hover),
        ("neutral-active", neutral.active),
        ("tabs-bar", s.tabs.bar_background),
        ("tabs", s.tabs.background),
        ("tabs-active", s.tabs.active_background),
    ]);
    v
}

/// The chrome backgrounds plus the text-selection wash and the row under the
/// cursor. Real text can be selected; a control border or a placeholder
/// cannot, which is why the two lists differ.
///
/// The row under the cursor carries text and the focus ink's bar, and both are
/// gated on it (here and in [`ring_fills`]). It is not in
/// [`chrome_backgrounds`], so `borders.control` is not held to 3:1 on it: on
/// the light cursor fill that border measures under the floor, and no control
/// with a drawn boundary sits in a row under the cursor today.
fn text_backgrounds(s: &Semantic) -> Vec<(&'static str, Rgba)> {
    let mut v = chrome_backgrounds(s);
    v.push(("editor-selection", s.editor.selection));
    v.push(("row-cursor", s.rows.cursor_background));
    v
}

/// The frame is the ground of the title band and the foot, so what is drawn
/// there is held to the floors it is held to on a sheet: text, the focus ink,
/// every step mark, and the filled button's own edge. `borders.control` is not
/// here: it measures 2.91:1 on the light frame, and the frame holds buttons and
/// words, not fields. A field in the title band brings its own sunken fill.
/// `text.muted` is held at rest only: on light's hovered frame nothing quieter
/// than `secondary` clears the text floor by a margin a reader could see, so
/// what is drawn there (`run_status`) takes `secondary` under the pointer.
#[test]
fn what_is_drawn_on_the_frame_is_legible_there() {
    for (mode, s) in modes() {
        let frame = s.surfaces.frame;
        let hover = s.surfaces.frame_hover;
        for (name, ink, ground, floor) in [
            ("text.primary", s.text.primary, frame, TEXT),
            ("text.secondary", s.text.secondary, frame, TEXT),
            ("text.link", s.text.link, frame, TEXT),
            ("text.muted", s.text.muted, frame, TEXT),
            ("borders.focus", s.borders.focus, frame, NON_TEXT),
            (
                "the filled button",
                s.role(Role::Accent).background.base,
                frame,
                NON_TEXT,
            ),
            ("text.primary, hovered", s.text.primary, hover, TEXT),
            ("text.secondary, hovered", s.text.secondary, hover, TEXT),
            ("borders.focus, hovered", s.borders.focus, hover, NON_TEXT),
            (
                "text.primary, pressed",
                s.text.primary,
                s.surfaces.frame_active,
                TEXT,
            ),
            ("marks.not_run", s.marks.not_run, frame, NON_TEXT),
            ("marks.running", s.marks.running, frame, NON_TEXT),
            ("marks.ok", s.marks.ok, frame, NON_TEXT),
            ("marks.failed", s.marks.failed, frame, NON_TEXT),
            ("marks.stale", s.marks.stale, frame, NON_TEXT),
            ("marks.not_run, hovered", s.marks.not_run, hover, NON_TEXT),
            ("marks.running, hovered", s.marks.running, hover, NON_TEXT),
            ("marks.ok, hovered", s.marks.ok, hover, NON_TEXT),
            ("marks.failed, hovered", s.marks.failed, hover, NON_TEXT),
            ("marks.stale, hovered", s.marks.stale, hover, NON_TEXT),
        ] {
            let c = contrast(ink, ground);
            assert!(
                c >= floor,
                "{mode}: {name} on the frame is {c:.2}:1, below {floor}"
            );
        }
    }
}

/// The run's progress bar sits on the frame, so what is still to do has to be
/// seen there, under the pointer too, and the done part told from it.
#[test]
fn the_progress_track_is_seen_on_the_frame_and_the_bar_on_the_track() {
    use meridian_design::validate::delta_e;
    for (mode, s) in modes() {
        let (track, bar) = (s.feedback.progress_track, s.feedback.progress_bar);
        for (name, ground) in [
            ("frame", s.surfaces.frame),
            ("hovered frame", s.surfaces.frame_hover),
        ] {
            let d = delta_e(track, ground);
            assert!(
                d >= FRAME_SEPARATION,
                "{mode}: the track is {d:.1} from the {name}"
            );
        }
        let d = delta_e(bar, track);
        assert!(d >= 15.0, "{mode}: the bar is {d:.1} from its track");
    }
}

/// Floating rails (`surfaces.sidebar`) separate cleanly from the working
/// canvas (`surfaces.frame` == `surfaces.app`), map land separates from map
/// ocean, and every ink and control boundary clears WCAG AA across `app`,
/// `sidebar`, `raised`, and `overlay`.
const FRAME_SEPARATION: f64 = 6.0;

#[test]
fn floating_panels_separate_cleanly_from_canvas() {
    use meridian_design::validate::delta_e;
    for (mode, s) in modes() {
        let frame = s.surfaces.frame;
        assert_eq!(
            frame, s.surfaces.app,
            "{mode}: working canvas and frame must share one surface"
        );
        assert_ne!(
            s.surfaces.sidebar, s.surfaces.app,
            "{mode}: floating rail surface must differ from working canvas"
        );
        assert!(
            delta_e(s.surfaces.sidebar, s.surfaces.app) >= 1.5,
            "{mode}: floating rail is too close to working canvas ({:.2})",
            delta_e(s.surfaces.sidebar, s.surfaces.app)
        );
        assert_ne!(
            s.surfaces.map_land, s.surfaces.map_ocean,
            "{mode}: map land and ocean must differ"
        );
        assert!(
            delta_e(s.surfaces.map_land, s.surfaces.map_ocean) >= 4.0,
            "{mode}: map land and ocean are too close ({:.2})",
            delta_e(s.surfaces.map_land, s.surfaces.map_ocean)
        );
        // The fills on the frame are findable, and in order.
        let (hover, active) = (s.surfaces.frame_hover, s.surfaces.frame_active);
        assert!(delta_e(hover, frame) > 2.5, "{mode}: hover is lost");
        assert!(
            delta_e(active, frame) > delta_e(hover, frame),
            "{mode}: pressed must read further from the frame than hover"
        );
        for band in [
            s.containers.title_bar_background,
            s.containers.status_bar_background,
            s.containers.tiles_background,
        ] {
            assert_eq!(band, frame, "{mode}: a band of the frame left its tone");
        }
        // Every readable text ink and non-text boundary clears WCAG AA
        // across app, sidebar, raised, and overlay.
        for (surface_name, ground) in [
            ("app", s.surfaces.app),
            ("sidebar", s.surfaces.sidebar),
            ("raised", s.surfaces.raised),
            ("overlay", s.surfaces.overlay),
        ] {
            for (ink_name, ink, floor) in [
                ("text.primary", s.text.primary, TEXT),
                ("text.secondary", s.text.secondary, TEXT),
                ("text.muted", s.text.muted, TEXT),
                ("text.placeholder", s.text.placeholder, NON_TEXT),
                ("borders.control", s.borders.control, NON_TEXT),
                ("borders.focus", s.borders.focus, NON_TEXT),
            ] {
                let c = contrast(ink, ground);
                assert!(
                    c >= floor,
                    "{mode}: {ink_name} on {surface_name} is {c:.2}:1, below {floor}"
                );
            }
        }
    }
}

/// Primary Cobalt controls placed beside a single-series Harbour chart must
/// remain perceptually distinct under both normal vision and red-green CVD.
#[test]
fn accent_cobalt_separates_from_harbour_series_one() {
    use meridian_design::validate::{delta_e, delta_e_cvd, CVD_TARGET};
    use meridian_design::viz::{CATEGORICAL_DARK, CATEGORICAL_LIGHT};

    for (mode, s, series_one) in [
        ("light", semantic(false), CATEGORICAL_LIGHT[0]),
        ("dark", semantic(true), CATEGORICAL_DARK[0]),
    ] {
        let accent = s.role(Role::Accent).background.base;
        let normal = delta_e(accent, series_one);
        let cvd = delta_e_cvd(accent, series_one);
        assert!(
            normal >= 10.0,
            "{mode}: accent ({}) is only {normal:.2} OKLab from Harbour series 1 ({})",
            accent.hex(),
            series_one.hex()
        );
        assert!(
            cvd >= CVD_TARGET,
            "{mode}: accent ({}) is only {cvd:.2} CVD from Harbour series 1 ({}), below {CVD_TARGET}",
            accent.hex(),
            series_one.hex()
        );
    }
}

/// Hover and active fills on an overlay card must separate from the overlay
/// ground in both modes (in dark mode `rows.hover_background` equals
/// `surfaces.overlay` at 1.00:1) and keep overlay text and focus legible.
#[test]
fn overlay_hover_and_active_separate_from_overlay_and_keep_text_legible() {
    use meridian_design::validate::delta_e;
    for (mode, s) in modes() {
        let overlay = s.surfaces.overlay;
        let hover = s.surfaces.overlay_hover;
        let active = s.surfaces.overlay_active;
        assert_ne!(hover, overlay, "{mode}: overlay hover matches overlay");
        assert!(
            delta_e(hover, overlay) > 2.5,
            "{mode}: overlay hover is too close to overlay ({:.2})",
            delta_e(hover, overlay)
        );
        assert!(
            delta_e(active, overlay) > delta_e(hover, overlay),
            "{mode}: overlay active must read further from overlay than hover"
        );
        for (name, ink, ground, floor) in [
            ("text.primary on overlay_hover", s.text.primary, hover, TEXT),
            (
                "text.secondary on overlay_hover",
                s.text.secondary,
                hover,
                TEXT,
            ),
            ("text.muted on overlay_hover", s.text.muted, hover, TEXT),
            (
                "borders.focus on overlay_hover",
                s.borders.focus,
                hover,
                NON_TEXT,
            ),
            (
                "text.primary on overlay_active",
                s.text.primary,
                active,
                TEXT,
            ),
            (
                "text.secondary on overlay_active",
                s.text.secondary,
                active,
                TEXT,
            ),
            ("text.muted on overlay_active", s.text.muted, active, TEXT),
            (
                "borders.focus on overlay_active",
                s.borders.focus,
                active,
                NON_TEXT,
            ),
        ] {
            let c = contrast(ink, ground);
            assert!(c >= floor, "{mode}: {name} is {c:.2}:1, below {floor}");
        }
    }
}

#[test]
fn load_bearing_text_clears_aa_on_every_surface() {
    for (mode, s) in modes() {
        for (slot, ink) in [
            ("primary", s.text.primary),
            ("secondary", s.text.secondary),
            ("muted", s.text.muted),
            ("link", s.text.link),
            ("link-hover", s.text.link_hover),
            ("link-active", s.text.link_active),
        ] {
            for (name, bg) in text_backgrounds(s) {
                let c = contrast(ink, bg);
                assert!(
                    c >= TEXT,
                    "{mode}: text.{slot} on {name} is {c:.2}:1, below {TEXT}"
                );
            }
        }
    }
}

/// The placeholder is a hint inside an empty control, so it keeps the non-text
/// floor and is measured on that control's plane: never a row wash and never
/// the selection wash, because a placeholder cannot be selected. Every slot a
/// reader relies on is held to the text floor in the test above. All of them
/// stay in rank order, so "quieter" always means quieter.
#[test]
fn the_placeholder_clears_the_non_text_floor_and_ink_slots_keep_their_rank() {
    for (mode, s) in modes() {
        for (name, bg) in planes(s) {
            let c = contrast(s.text.placeholder, bg);
            assert!(
                c >= NON_TEXT,
                "{mode}: text.placeholder on {name} is {c:.2}:1, below {NON_TEXT}"
            );
        }
        let plane = s.surfaces.raised;
        let rank = [
            contrast(s.text.primary, plane),
            contrast(s.text.secondary, plane),
            contrast(s.text.muted, plane),
            contrast(s.text.placeholder, plane),
            contrast(s.text.disabled, plane),
        ];
        for w in rank.windows(2) {
            assert!(w[0] > w[1], "{mode}: ink slots are out of rank order");
        }
    }
}

#[test]
fn ink_on_every_solid_clears_aa_in_every_visible_state() {
    for (mode, s) in modes() {
        for role in Role::ALL {
            let rc = s.role(role);
            // `disabled` is exempt (WCAG exempts inactive controls) and
            // `focus` repeats `base` by construction; the rest must hold.
            for (state, bg, fg) in [
                ("base", rc.background.base, rc.foreground.base),
                ("hover", rc.background.hover, rc.foreground.hover),
                ("active", rc.background.active, rc.foreground.active),
                ("selected", rc.background.selected, rc.foreground.selected),
            ] {
                let c = contrast(fg, bg);
                assert!(
                    c >= TEXT,
                    "{mode}: {}.{state} ink is {c:.2}:1, below {TEXT}",
                    role.name()
                );
            }
        }
    }
}

#[test]
fn the_control_boundary_is_findable_everywhere() {
    // WCAG 1.4.11: a boundary that identifies a control needs 3:1. This is
    // exactly why `borders.control` sits above the 6–8 band.
    for (mode, s) in modes() {
        for (name, bg) in chrome_backgrounds(s) {
            let c = contrast(s.borders.control, bg);
            assert!(
                c >= NON_TEXT,
                "{mode}: borders.control on {name} is {c:.2}:1, below {NON_TEXT}"
            );
        }
    }
}

#[test]
fn the_focus_ring_is_visible_against_everything_it_can_land_on() {
    for (mode, s) in modes() {
        // The ring and the two bars share one ink, and the measurements below
        // are taken on that ink, so a bar token that left it would go
        // unmeasured. Hold the bars to it first.
        let ring = s.borders.focus;
        assert_eq!(
            s.rows.cursor_bar, ring,
            "{mode}: the row's bar left the focus ink"
        );
        assert_eq!(
            s.tabs.active_bar, ring,
            "{mode}: the tab's bar left the focus ink"
        );

        for (name, bg) in ring_fills(s) {
            let c = contrast(ring, bg);
            assert!(
                c >= NON_TEXT,
                "{mode}: the focus ink on {name} is {c:.2}:1, below {NON_TEXT}"
            );
        }
    }
}

/// On the accent's solid fill the ring takes the accent's own foreground ink,
/// one pixel in from the edge (`focus::RING_WIDTH_ON_SOLID`, `focus::RING_INSET`).
/// In Light that is light `text.on_solid`; in Dark Cobalt `#60a5fa` takes dark
/// `#091426` (`accent.foreground.base` / `text.on_solid_bright`), decoupled
/// from light `text.on_solid` which dark `danger`, `success`, and `info` solids
/// continue to read.
#[test]
fn the_ring_on_the_accent_takes_the_on_solid_ink_and_is_seen() {
    for (mode, s) in modes() {
        let accent = s.role(Role::Accent);
        let ring_ink = accent.foreground.base;
        for (state, fill) in [
            ("base", accent.background.base),
            ("hover", accent.background.hover),
            ("active", accent.background.active),
            ("focus", accent.background.focus),
        ] {
            let c = contrast(ring_ink, fill);
            assert!(
                c >= NON_TEXT,
                "{mode}: the on-solid ring on accent.{state} is {c:.2}:1, below {NON_TEXT}"
            );
        }
        let lost = contrast(s.borders.focus, accent.background.base);
        assert!(
            lost < NON_TEXT,
            "{mode}: the focus ink on the accent is {lost:.2}:1 — a ring in the \
             focus ink would now be seen there, and the on-solid ring's reason is gone"
        );
    }

    // Dark Cobalt foreground is decoupled from light `text.on_solid` so dark
    // `#60a5fa` carries `#091426` while dark danger/success/info stay light.
    let dark = semantic(true);
    assert_eq!(
        dark.role(Role::Accent).foreground.base,
        Rgba::from_u8(0x09, 0x14, 0x26, 0xff),
        "dark accent foreground must be #091426"
    );
    assert_ne!(
        dark.role(Role::Accent).foreground.base,
        dark.text.on_solid,
        "dark accent foreground must be decoupled from light text.on_solid"
    );
    for role in [Role::Danger, Role::Success, Role::Info] {
        let rc = dark.role(role);
        assert_eq!(
            rc.foreground.base,
            dark.text.on_solid,
            "dark {} must keep light text.on_solid",
            role.name()
        );
        let c = contrast(dark.text.on_solid, rc.background.base);
        assert!(
            c >= TEXT,
            "dark {} text.on_solid contrast is {c:.2}:1, below {TEXT}",
            role.name()
        );
    }
}

/// A keycap on the accent's solid fill is drawn in two inks: the rule on its
/// top and sides, and the heavier foot. Both are findable against the fill in
/// every state the fill is shown in, at the non-text floor.
#[test]
fn the_key_on_a_solid_fill_is_findable() {
    for (mode, s) in modes() {
        let accent = s.role(Role::Accent).background;
        for (state, fill) in [
            ("base", accent.base),
            ("hover", accent.hover),
            ("active", accent.active),
            ("selected", accent.selected),
            ("focus", accent.focus),
        ] {
            for (ink_name, ink) in [
                ("rule", s.keycap.on_solid_rule),
                ("foot", s.keycap.on_solid_foot),
            ] {
                assert_eq!(ink.a, 1.0, "{mode}: the {ink_name} ink is stored flattened");
                let c = contrast(ink, fill);
                assert!(
                    c >= NON_TEXT,
                    "{mode}: the key's {ink_name} on accent.{state} is {c:.2}:1, below {NON_TEXT}"
                );
            }
        }
    }
}

#[test]
fn border_steps_are_the_documented_band() {
    // Ground truth: ADR 0007 and `scales.rs` both document steps 6–8 as the
    // border band. Canonised here as subtle=6, default=7, strong=8, with two
    // documented departures: divider below (step 3) and control above (9).
    for (mode, s, g) in [
        ("light", semantic(false), GRAY_LIGHT),
        ("dark", semantic(true), GRAY_DARK),
    ] {
        assert_eq!(s.borders.subtle, g[5], "{mode}: subtle must be step 6");
        assert_eq!(s.borders.default_, g[6], "{mode}: default must be step 7");
        assert_eq!(s.borders.strong, g[7], "{mode}: strong must be step 8");
        // Step 10 in both modes so control boundaries clear 3:1 across every
        // surface, sunken well, hovered row, and selection wash.
        assert_eq!(s.borders.control, g[9], "{mode}: control step moved");
        assert_eq!(s.borders.divider, g[2], "{mode}: divider must be step 3");

        // …and the band must actually read as a progression on the surface.
        let plane = s.surfaces.raised;
        let ladder = [
            contrast(s.borders.divider, plane),
            contrast(s.borders.subtle, plane),
            contrast(s.borders.default_, plane),
            contrast(s.borders.strong, plane),
            contrast(s.borders.control, plane),
        ];
        for w in ladder.windows(2) {
            assert!(w[1] > w[0], "{mode}: border steps are not a progression");
        }
    }
}

/// A divider drawn on an overlay — a menu's separator — must read there at
/// least as well as the plain divider reads on the raised plane. The floor is
/// that measured ratio rather than `NON_TEXT`: a divider sits deliberately
/// below the border band (see `Borders::divider`), so holding this one to 3:1
/// would make it louder than every other rule. The raised plane is the chart
/// surface the gridline (the divider's one definition) was approved on in
/// `chrome.rs`, so its ratio there is the quietness this system has already
/// accepted for a divider. It is not the app plane: the dark scale climbs
/// unevenly, and the same two-step lift measures 1.23:1 over step 1 but 1.21:1
/// over step 3, so an app-plane floor would demand a third step the field doc
/// does not promise. In dark the overlay is the divider's own step, so the
/// plain divider there measures 1:1 and fails this.
#[test]
fn a_divider_on_an_overlay_reads_as_well_as_one_on_the_raised_plane() {
    for (mode, s, g) in [
        ("light", semantic(false), GRAY_LIGHT),
        ("dark", semantic(true), GRAY_DARK),
    ] {
        let floor = divider_on_overlay_floor(s);
        let c = contrast(s.borders.divider_overlay, s.surfaces.overlay);
        assert!(
            c >= floor,
            "{mode}: the overlay divider is {c:.3}:1 on the overlay, under the \
             {floor:.3}:1 the divider holds on the raised plane"
        );
        // The two values the field doc promises, read from the scale.
        let step = if mode == "light" { g[2] } else { g[4] };
        assert_eq!(
            s.borders.divider_overlay, step,
            "{mode}: overlay divider step moved"
        );
    }
}

/// The floor above, factored out so the next test can prove it bites.
fn divider_on_overlay_floor(s: &Semantic) -> f64 {
    contrast(s.borders.divider, s.surfaces.raised)
}

/// The gate above is only worth having if the value it replaced fails it: the
/// plain divider on the dark overlay.
#[test]
fn the_plain_divider_fails_the_overlay_divider_gate_in_dark() {
    let s = semantic(true);
    let old = contrast(s.borders.divider, s.surfaces.overlay);
    assert!(
        old < divider_on_overlay_floor(s),
        "dark: the plain divider on the overlay measures {old:.3}:1 and would pass"
    );
}

#[test]
fn the_focus_ring_is_cobalt_and_nothing_else_is() {
    use meridian_design::validate::okc;
    // `guidelines/identity.md`: Cobalt is reserved for interaction. The ring
    // is the purest case, so it must come from the accent scale; static chrome
    // surfaces and borders stay neutral (low chroma) and borders come from gray.
    for (s, accent, gray) in [
        (semantic(false), COBALT_LIGHT, GRAY_LIGHT),
        (semantic(true), COBALT_DARK, GRAY_DARK),
    ] {
        assert!(
            accent.contains(&s.borders.focus),
            "the focus ring must be an accent-scale step"
        );
        for surface in [
            s.surfaces.frame,
            s.surfaces.app,
            s.surfaces.raised,
            s.surfaces.sunken,
            s.surfaces.overlay,
            s.surfaces.sidebar,
            s.surfaces.header,
        ] {
            assert!(
                okc(surface) < 0.03,
                "static chrome surface {} carries too much chroma ({:.3})",
                surface.hex(),
                okc(surface)
            );
            assert!(
                !accent.contains(&surface),
                "static chrome surface must not borrow an accent step"
            );
        }
        for border in [
            s.borders.subtle,
            s.borders.default_,
            s.borders.strong,
            s.borders.control,
            s.borders.divider,
            s.borders.divider_overlay,
        ] {
            assert!(
                gray.contains(&border),
                "static chrome borders must come from the neutral scale"
            );
        }
    }
}

/// The anchor gate. `chrome.rs` holds the values approved for the rendered
/// chart; this layer must *read* them, never restate them. Every equality
/// below is a claim made in a doc comment somewhere in `semantic.rs`, made
/// checkable here — a doc comment that promises "named once" and is not
/// gated is worth less than no comment at all.
#[test]
fn the_semantic_layer_reads_the_chrome_anchors_rather_than_restating_them() {
    for (mode, s, ink) in [
        ("light", semantic(false), &INK_LIGHT),
        ("dark", semantic(true), &INK_DARK),
    ] {
        // A UI divider and a chart gridline are one value, not two that
        // happen to agree. (The step-3 half of the claim is asserted in
        // `border_steps_are_the_documented_band`.)
        assert_eq!(
            s.borders.divider, ink.gridline,
            "{mode}: divider and gridline have drifted apart"
        );
        // Planes.
        assert_eq!(s.surfaces.app, ink.page, "{mode}: app plane");
        assert_eq!(s.surfaces.raised, ink.surface, "{mode}: raised plane");
        // Ink slots that exist in both layers.
        assert_eq!(s.text.primary, ink.ink_primary, "{mode}: primary ink");
        assert_eq!(s.text.secondary, ink.ink_secondary, "{mode}: secondary ink");
        assert_eq!(
            s.text.on_deemphasised, ink.ink_secondary,
            "{mode}: deemphasised-mark ink must read chrome's secondary ink"
        );
        assert_eq!(
            s.text.placeholder, ink.ink_muted,
            "{mode}: chrome's quietest ink and the placeholder slot are the \
             same step and must be the same value"
        );
    }
}

/// The one ink slot with no chrome counterpart, gated as a *relationship*
/// rather than left to look like an accident. `semantic.text.muted` is not a
/// scale step: step 10 is under the text floor and step 11 is `secondary`, so
/// it sits between the two, channel by channel, in both modes.
#[test]
fn semantic_muted_ink_sits_between_the_solid_and_the_text_steps() {
    for (mode, s, ink, g) in [
        ("light", semantic(false), &INK_LIGHT, GRAY_LIGHT),
        ("dark", semantic(true), &INK_DARK, GRAY_DARK),
    ] {
        // Light takes step 10 so placeholder clears 3:1 on sunken `#f1f3f7`;
        // dark keeps step 9 where it clears 3.25:1+ across all dark planes.
        let expected_muted = if mode == "light" { g[9] } else { g[8] };
        assert_eq!(
            ink.ink_muted, expected_muted,
            "{mode}: chrome muted step moved"
        );
        let (lo, hi, muted) = (g[9], g[10], s.text.muted);
        for (channel, a, b, m) in [
            ("red", lo.r, hi.r, muted.r),
            ("green", lo.g, hi.g, muted.g),
            ("blue", lo.b, hi.b, muted.b),
        ] {
            assert!(
                a.min(b) < m && m < a.max(b),
                "{mode}: muted's {channel} has left the run from step 10 to step 11"
            );
        }
    }
}

/// Washes are anchors at low alpha, not new colours. This is the gate for
/// the raw-hex class of drift: every translucent value in the system must
/// still be recognisably one of the anchors.
#[test]
fn every_wash_is_an_anchor_at_low_alpha() {
    use meridian_design::elevation::{self, Elevation};

    let light = semantic(false);
    assert!(
        light.surfaces.scrim.same_paint(&INK_LIGHT.ink_primary),
        "the light scrim must be the page's own ink"
    );
    // Dark is the documented exception: warm grey over a dark plane lightens
    // it, so black is the only paint that dims.
    let dark = semantic(true);
    let black = Rgba::from_u8(0x00, 0x00, 0x00, 0xff);
    assert!(
        dark.surfaces.scrim.same_paint(&black),
        "the dark scrim must be true black"
    );
    for s in [&light, &dark] {
        assert!(
            s.drag_drop.drop_target.same_paint(&meridian_design::COBALT),
            "the drop wash must be the Cobalt anchor"
        );
    }
    for e in [
        Elevation::Raised,
        Elevation::FloatingPanel,
        Elevation::Overlay,
        Elevation::Modal,
    ] {
        assert!(e
            .shadow(false)
            .unwrap()
            .colour
            .same_paint(&INK_LIGHT.ink_primary));
        assert!(e.shadow(true).unwrap().colour.same_paint(&black));
        assert!(e.ring(false).unwrap().same_paint(&INK_LIGHT.ink_primary));
        assert!(e.ring(true).unwrap().same_paint(&INK_DARK.ink_primary));
    }
    for (light_el, dark_el) in [
        (elevation::card_hover(false), elevation::card_hover(true)),
        (elevation::control(false), elevation::control(true)),
        (
            elevation::control_hover(false),
            elevation::control_hover(true),
        ),
    ] {
        assert!(light_el.ring.same_paint(&INK_LIGHT.ink_primary));
        assert!(dark_el.ring.same_paint(&INK_DARK.ink_primary));
        assert!(light_el.drop.colour.same_paint(&INK_LIGHT.ink_primary));
        assert!(dark_el.drop.colour.same_paint(&black));
    }
}

/// The light-mode overlay asymmetry, asserted so it reads as a decision.
/// See `Surfaces::overlay`.
#[test]
fn the_light_overlay_is_separated_by_edge_and_the_dark_one_by_surface() {
    let light = semantic(false);
    assert_eq!(
        light.surfaces.overlay, light.surfaces.raised,
        "light overlay is deliberately flush with the panel plane — if this \
         changes, the doc at `Surfaces::overlay` must change with it"
    );
    // …which is only safe because the overlay carries a shadow and a
    // hairline, and both must exist.
    assert!(meridian_design::elevation::Elevation::Overlay
        .shadow(false)
        .is_some());
    assert!(meridian_design::elevation::Elevation::Overlay.hairline());

    let dark = semantic(true);
    assert_ne!(
        dark.surfaces.overlay, dark.surfaces.raised,
        "dark overlay must take its own step — a dark shadow on a dark plane \
         is invisible, so surface is the only signal left"
    );
    assert!(
        contrast(dark.surfaces.overlay, dark.surfaces.raised) > 1.0,
        "the dark overlay step must actually be lighter than the panel"
    );
}

/// A field on a card must show its well: the sunken plane sits below the
/// raised one in both modes, by at least `SUNKEN_SEPARATION`. Dark's step 2
/// sat a shade *above* its panel at 1.03:1, so a field on a card barely
/// showed its fill; dark's step 1 holds 1.06:1 and light's step 2 1.08:1.
/// The floor sits between the old value and the darkest step dark has, since
/// there is no step under 1 to reach light's figure. See `Surfaces::sunken`.
const SUNKEN_SEPARATION: f64 = 1.05;

#[test]
fn the_sunken_plane_recedes_from_the_raised_one_in_both_modes() {
    for (mode, s) in modes() {
        let (sunken, raised) = (s.surfaces.sunken, s.surfaces.raised);
        assert!(
            sunken.r + sunken.g + sunken.b < raised.r + raised.g + raised.b,
            "{mode}: the sunken plane must sit below the raised one"
        );
        let separation = contrast(raised, sunken);
        assert!(
            separation >= SUNKEN_SEPARATION,
            "{mode}: sunken separates from raised at {separation:.3}:1, \
             under {SUNKEN_SEPARATION}:1"
        );
    }
}

#[test]
fn the_scrim_is_translucent_and_the_planes_are_not() {
    for (mode, s) in modes() {
        assert!(
            s.surfaces.scrim.a < 1.0,
            "{mode}: a scrim must be see-through"
        );
        assert!(
            s.drag_drop.drop_target.a < 1.0,
            "{mode}: a drop wash must be see-through"
        );
        for p in s.planes() {
            assert_eq!(p.a, 1.0, "{mode}: a plane must be opaque");
        }
    }
}

/// A categorical hue over a surface, in the gamma space the painter blends in
/// (straight alpha, as `Rgba` carries it).
fn over(top: Rgba, under: Rgba) -> Rgba {
    let mix = |t: f32, u: f32| t.mul_add(top.a, u * (1.0 - top.a));
    Rgba::new(
        mix(top.r, under.r),
        mix(top.g, under.g),
        mix(top.b, under.b),
        1.0,
    )
}

/// A categorical hue marks a kind of data in chrome as a tint under its name
/// (`guidelines/colour.md`, "A hue in chrome"), so the ink that names it sits
/// on the tint and not on the bare surface. The tint is gated as what it does
/// to that ink: primary, secondary and muted keep the text floor they are held
/// to on a bare surface, for all eight hues in both modes over every background
/// chrome can sit on.
#[test]
fn a_chrome_tint_leaves_the_ink_over_it_legible() {
    use meridian_design::viz::{chrome_tint, CATEGORICAL_DARK, CATEGORICAL_LIGHT};
    for (dark, mode, s) in [
        (false, "light", semantic(false)),
        (true, "dark", semantic(true)),
    ] {
        let palette = if dark {
            CATEGORICAL_DARK
        } else {
            CATEGORICAL_LIGHT
        };
        for (name, bg) in chrome_backgrounds(s) {
            for (slot, hue) in palette.iter().enumerate() {
                let tinted = over(chrome_tint(*hue, dark), bg);
                for (ink_name, ink) in [
                    ("primary", s.text.primary),
                    ("secondary", s.text.secondary),
                    ("muted", s.text.muted),
                ] {
                    let c = contrast(ink, tinted);
                    assert!(
                        c >= TEXT,
                        "{mode}: text.{ink_name} on {name} under hue slot {slot} is \
                         {c:.2}:1, below {TEXT}"
                    );
                }
            }
        }
    }
}

/// A knockout label inside a deemphasised (ghosted) chart mark must stay
/// legible against the blended fill in both modes.
///
/// Every Harbour categorical slot blended at `viz::DEEMPHASIS_ALPHA` (0.2)
/// over the chart surface must hold `TEXT` (4.5:1) under `text.on_deemphasised`,
/// checked on both the straight-alpha float blend and the 8-bit flattened
/// grid. Every sequential, diverging, and null mark under the same blend must
/// hold at least `NON_TEXT` (3.0:1).
#[test]
fn ink_on_a_deemphasised_mark_clears_contrast_in_both_modes() {
    use meridian_design::viz::{
        CATEGORICAL_DARK, CATEGORICAL_LIGHT, DEEMPHASIS_ALPHA, DIVERGING_BLUE_ARM,
        DIVERGING_MID_DARK, DIVERGING_MID_LIGHT, DIVERGING_RED_ARM, NULL_INK_DARK, NULL_INK_LIGHT,
        SEQUENTIAL_MERIDIAN,
    };

    for (dark, mode, s, ink_tokens) in [
        (false, "light", semantic(false), &INK_LIGHT),
        (true, "dark", semantic(true), &INK_DARK),
    ] {
        let surface = ink_tokens.surface;
        let palette = if dark {
            CATEGORICAL_DARK
        } else {
            CATEGORICAL_LIGHT
        };
        for (slot, hue) in palette.iter().enumerate() {
            let float_blend = over(Rgba::new(hue.r, hue.g, hue.b, DEEMPHASIS_ALPHA), surface);
            let grid_blend = hue.flattened_over(DEEMPHASIS_ALPHA, surface);
            for (kind, ghost) in [("float", float_blend), ("grid", grid_blend)] {
                let c = contrast(s.text.on_deemphasised, ghost);
                assert!(
                    c >= TEXT,
                    "{mode}: text.on_deemphasised on deemphasised cat slot {slot} ({kind}) \
                     is {c:.2}:1, below {TEXT}"
                );
            }
        }

        let diverging_mid = if dark {
            DIVERGING_MID_DARK
        } else {
            DIVERGING_MID_LIGHT
        };
        let null_ink = if dark { NULL_INK_DARK } else { NULL_INK_LIGHT };
        for (family, marks) in [
            ("sequential", SEQUENTIAL_MERIDIAN.as_slice()),
            ("diverging-blue", DIVERGING_BLUE_ARM.as_slice()),
            ("diverging-mid", &[diverging_mid][..]),
            ("diverging-red", DIVERGING_RED_ARM.as_slice()),
            ("null", &[null_ink][..]),
        ] {
            for (i, mark) in marks.iter().enumerate() {
                let ghost = mark.flattened_over(DEEMPHASIS_ALPHA, surface);
                let c = contrast(s.text.on_deemphasised, ghost);
                assert!(
                    c >= NON_TEXT,
                    "{mode}: text.on_deemphasised on deemphasised {family}[{i}] \
                     is {c:.2}:1, below {NON_TEXT}"
                );
            }
        }
    }
}

/// The gate above earns its keep because the inks it replaces fail it:
/// - in light mode, `text.on_solid` falls under 3:1 on every deemphasised
///   categorical mark (the bug `text.on_deemphasised` exists to fix);
/// - in dark mode, `text.on_solid` sits louder than `text.on_deemphasised`
///   on every deemphasised categorical mark, inverting selection hierarchy;
/// - in both modes, `chrome::INK_*.ink_muted` (step 9) falls under 3:1 on
///   deemphasised categorical marks, proving chart muted ink cannot be reused.
#[test]
fn on_solid_and_chrome_muted_cannot_stand_in_for_deemphasised_mark_ink() {
    use meridian_design::viz::{CATEGORICAL_DARK, CATEGORICAL_LIGHT, DEEMPHASIS_ALPHA};

    let light = semantic(false);
    for (slot, hue) in CATEGORICAL_LIGHT.iter().enumerate() {
        let ghost = hue.flattened_over(DEEMPHASIS_ALPHA, INK_LIGHT.surface);
        let on_solid = contrast(light.text.on_solid, ghost);
        assert!(
            on_solid < NON_TEXT,
            "light: text.on_solid on deemphasised slot {slot} is {on_solid:.2}:1 \
             and would now pass {NON_TEXT}"
        );
    }

    let dark = semantic(true);
    for (slot, hue) in CATEGORICAL_DARK.iter().enumerate() {
        let ghost = hue.flattened_over(DEEMPHASIS_ALPHA, INK_DARK.surface);
        let on_solid = contrast(dark.text.on_solid, ghost);
        let on_deemph = contrast(dark.text.on_deemphasised, ghost);
        assert!(
            on_deemph < on_solid,
            "dark: text.on_deemphasised ({on_deemph:.2}:1) should be quieter than \
             text.on_solid ({on_solid:.2}:1) on deemphasised slot {slot}"
        );
    }

    for (mode, palette, ink_tokens) in [
        ("light", CATEGORICAL_LIGHT, &INK_LIGHT),
        ("dark", CATEGORICAL_DARK, &INK_DARK),
    ] {
        let worst_muted = palette
            .iter()
            .map(|hue| {
                let ghost = hue.flattened_over(DEEMPHASIS_ALPHA, ink_tokens.surface);
                contrast(ink_tokens.ink_muted, ghost)
            })
            .fold(f64::INFINITY, f64::min);
        assert!(
            worst_muted < NON_TEXT,
            "{mode}: chrome ink_muted worst deemphasised contrast is {worst_muted:.2}:1 \
             and would now clear {NON_TEXT}"
        );
    }
}

/// The step marks are drawn on the sidebar and on the cursor and selected
/// rows of the step list, so each ink must clear the non-text floor there in
/// both modes.
#[test]
fn step_mark_inks_clear_the_non_text_floor_on_chrome() {
    use meridian_design::marks::{glyph, STEP_MARKS};
    for (dark, name) in [(false, "light"), (true, "dark")] {
        let s = semantic(dark);
        let grounds = [
            ("sidebar", s.surfaces.sidebar),
            ("row-cursor", s.rows.cursor_background),
            ("row-selected", s.rows.selected_background),
        ];
        for m in STEP_MARKS {
            let ink = glyph(m, dark).ink;
            for (gname, g) in grounds {
                let c = contrast(ink, g);
                assert!(
                    c >= NON_TEXT,
                    "{name} {m:?} ink on {gname}: {c:.2}:1 is under {NON_TEXT}:1"
                );
            }
        }
    }
}

/// Grid column shading inks (storage types, sentinel, primary, and secondary)
/// must clear AA text contrast across every column wash, sentinel pill,
/// categorical frequency bar, and grid row state; active header bars and
/// histogram outlines must clear the non-text floor; no slot may reuse a
/// reserved `viz::STATUS` literal; and every shading token is stored flattened
/// (opaque) so contrast measures the exact painted colour.
#[test]
fn column_shading_clears_contrast_gates_in_both_modes() {
    use meridian_design::viz::STATUS;

    for (mode, s) in modes() {
        let cs = &s.column_shading;

        let all_slots = [
            ("numeric_ink", cs.numeric_ink),
            ("text_ink", cs.text_ink),
            ("temporal_ink", cs.temporal_ink),
            ("place_ink", cs.place_ink),
            ("sentinel_ink", cs.sentinel_ink),
            ("sentinel_fill", cs.sentinel_fill),
            ("numeric_wash", cs.numeric_wash),
            ("text_wash", cs.text_wash),
            ("temporal_wash", cs.temporal_wash),
            ("place_wash", cs.place_wash),
            ("numeric_accent", cs.numeric_accent),
            ("text_accent", cs.text_accent),
            ("temporal_accent", cs.temporal_accent),
            ("place_accent", cs.place_accent),
            ("source_wash", cs.source_wash),
            ("source_bar", cs.source_bar),
            ("preview_wash", cs.preview_wash),
            ("preview_bar", cs.preview_bar),
            ("invalid_wash", cs.invalid_wash),
            ("numeric_bar_fill", cs.numeric_bar_fill),
            ("numeric_bar_stroke", cs.numeric_bar_stroke),
            ("categorical_bar_fill", cs.categorical_bar_fill),
            ("temporal_bar_fill", cs.temporal_bar_fill),
            ("text_bar_fill", cs.text_bar_fill),
            ("place_bar_fill", cs.place_bar_fill),
            ("other_hatch", cs.other_hatch),
        ];
        let reserved_status = [
            ("STATUS.good", STATUS.good),
            ("STATUS.warning", STATUS.warning),
            ("STATUS.serious", STATUS.serious),
            ("STATUS.critical", STATUS.critical),
        ];
        for (slot, colour) in all_slots {
            assert_eq!(
                colour.a, 1.0,
                "{mode}: column_shading.{slot} must be stored flattened (opaque)"
            );
            // The one approved exception: light's number bar is the same green as
            // the good status. A bar in a grid stands under its column's glyph
            // and name, and a status always carries its own icon and word.
            if mode == "light" && matches!(slot, "numeric_accent" | "numeric_bar_fill") {
                assert_eq!(colour, STATUS.good, "{slot}: drop this exception");
                continue;
            }
            for (status_name, status_colour) in reserved_status {
                assert_ne!(
                    colour, status_colour,
                    "{mode}: column_shading.{slot} must not reuse reserved {status_name}"
                );
            }
        }

        let grounds = [
            ("numeric_wash", cs.numeric_wash),
            ("text_wash", cs.text_wash),
            ("temporal_wash", cs.temporal_wash),
            ("place_wash", cs.place_wash),
            ("source_wash", cs.source_wash),
            ("preview_wash", cs.preview_wash),
            ("invalid_wash", cs.invalid_wash),
            ("sentinel_fill", cs.sentinel_fill),
            ("categorical_bar_fill", cs.categorical_bar_fill),
            ("raised", s.surfaces.raised),
            ("row-stripe", s.rows.stripe_background),
            ("row-hover", s.rows.hover_background),
            ("row-selected", s.rows.selected_background),
            ("row-cursor", s.rows.cursor_background),
        ];
        let inks = [
            ("numeric_ink", cs.numeric_ink),
            ("text_ink", cs.text_ink),
            ("temporal_ink", cs.temporal_ink),
            ("place_ink", cs.place_ink),
            ("sentinel_ink", cs.sentinel_ink),
            ("text.primary", s.text.primary),
            ("text.secondary", s.text.secondary),
        ];
        for (ink_name, ink) in inks {
            for (bg_name, bg) in grounds {
                let c = contrast(ink, bg);
                assert!(
                    c >= TEXT,
                    "{mode}: {ink_name} on {bg_name} is {c:.2}:1, below {TEXT}"
                );
            }
        }

        // Active header role bars and histogram outlines must clear the
        // non-text floor on their grounds.
        for (bar_name, bar, ground_name, ground) in [
            (
                "source_bar",
                cs.source_bar,
                "rows.header_background",
                s.rows.header_background,
            ),
            (
                "preview_bar",
                cs.preview_bar,
                "rows.header_background",
                s.rows.header_background,
            ),
            (
                "numeric_bar_stroke",
                cs.numeric_bar_stroke,
                "surfaces.raised",
                s.surfaces.raised,
            ),
            (
                "temporal_accent",
                cs.temporal_accent,
                "surfaces.raised",
                s.surfaces.raised,
            ),
        ] {
            let c = contrast(bar, ground);
            assert!(
                c >= NON_TEXT,
                "{mode}: column_shading.{bar_name} on {ground_name} is {c:.2}:1, below {NON_TEXT}"
            );
        }

        // Resting type washes are distinct from each other and from the bare
        // raised plane, and active role washes differ from the resting washes.
        assert_ne!(cs.numeric_wash, cs.text_wash);
        assert_ne!(cs.text_wash, cs.temporal_wash);
        assert_ne!(cs.numeric_wash, cs.temporal_wash);
        assert_ne!(cs.numeric_wash, s.surfaces.raised);
        assert_ne!(cs.text_wash, s.surfaces.raised);
        assert_ne!(cs.temporal_wash, s.surfaces.raised);
        assert_ne!(cs.place_wash, s.surfaces.raised);
        for w in [cs.numeric_wash, cs.text_wash, cs.temporal_wash] {
            assert_ne!(cs.place_wash, w);
        }
    }
}

/// The grid's own states say what is happening to a column or a value, so each
/// must be told from the four resting washes it replaces or sits on, and from a
/// bare sheet, by a red-green colour-blind reader too. Around 2 is the least
/// difference an eye finds between two flat fills side by side.
const STATE_DISTANCE: f64 = 3.5;
const STATE_DISTANCE_CVD: f64 = 2.5;

#[test]
fn every_grid_state_is_told_apart_from_the_four_washes() {
    use meridian_design::semantic::ColumnKind;
    use meridian_design::validate::{delta_e, delta_e_cvd};
    for (mode, s) in modes() {
        let cs = &s.column_shading;
        let states = [
            ("filtered", cs.source_wash),
            ("previewed", cs.preview_wash),
            ("missing value", cs.sentinel_fill),
            ("failing cell", cs.invalid_wash),
        ];
        for (state, fill) in states {
            let mut grounds = vec![("bare sheet".to_string(), s.surfaces.raised)];
            for kind in ColumnKind::ALL {
                grounds.push((format!("{kind:?} wash"), cs.kind(kind).wash));
            }
            for (ground, wash) in grounds {
                let (d, cvd) = (delta_e(fill, wash), delta_e_cvd(fill, wash));
                assert!(
                    d >= STATE_DISTANCE && cvd >= STATE_DISTANCE_CVD,
                    "{mode}: {state} is {d:.1} ({cvd:.1} colour-blind) from the {ground}"
                );
            }
        }
        // And from each other, for full colour vision. Two of them also differ
        // in shape: a missing value is a pill round its token and a failing cell
        // fills its cell.
        for (i, (a_name, a)) in states.iter().enumerate() {
            for (b_name, b) in &states[i + 1..] {
                let d = delta_e(*a, *b);
                assert!(
                    d >= STATE_DISTANCE,
                    "{mode}: {a_name} is {d:.1} from {b_name}"
                );
            }
        }
    }
}

/// A kind's bars and the rule over its header are one colour, found at 3:1 on a
/// bare sheet and on the kind's own wash; and `kind` hands back the fields it
/// says it does.
#[test]
fn a_kinds_bars_are_one_colour_and_are_seen() {
    use meridian_design::semantic::ColumnKind;
    for (mode, s) in modes() {
        let cs = &s.column_shading;
        for (kind, ink, fill, rule, wash) in [
            (
                ColumnKind::Number,
                cs.numeric_ink,
                cs.numeric_bar_fill,
                cs.numeric_accent,
                cs.numeric_wash,
            ),
            (
                ColumnKind::Words,
                cs.text_ink,
                cs.text_bar_fill,
                cs.text_accent,
                cs.text_wash,
            ),
            (
                ColumnKind::DateTime,
                cs.temporal_ink,
                cs.temporal_bar_fill,
                cs.temporal_accent,
                cs.temporal_wash,
            ),
            (
                ColumnKind::Place,
                cs.place_ink,
                cs.place_bar_fill,
                cs.place_accent,
                cs.place_wash,
            ),
        ] {
            let k = cs.kind(kind);
            assert_eq!((k.text, k.bar, k.wash), (ink, rule, wash), "{kind:?}");
            assert_eq!(fill, rule, "{mode}: {kind:?} bars left the header's rule");
            for (name, ground) in [("sheet", s.surfaces.raised), ("wash", wash)] {
                let c = contrast(fill, ground);
                assert!(
                    c >= NON_TEXT,
                    "{mode}: {kind:?} bars on its {name} are {c:.2}:1, below {NON_TEXT}"
                );
            }
        }
    }
}

/// Each storage type in `ColumnShading` must keep one consistent OKLCH hue
/// family across its cell ink, resting wash, header accent, and distribution
/// bar tokens, and the four type families must remain clearly separated from
/// each other so an accidental hue swap fails CI.
#[test]
fn column_shading_type_families_keep_consistent_hues() {
    use meridian_design::validate::okh;

    fn hue_diff(a: f64, b: f64) -> f64 {
        let d = (a - b).abs() % 360.0;
        d.min(360.0 - d)
    }

    const SAME_FAMILY_MAX_DEG: f64 = 30.0;
    const DISTINCT_FAMILY_MIN_DEG: f64 = 45.0;

    type Slot<'a> = (&'a str, Rgba);

    for (mode, s) in modes() {
        let cs = &s.column_shading;
        let families: [(&str, Rgba, &[Slot<'_>]); 4] = [
            (
                "numeric",
                cs.numeric_ink,
                &[
                    ("numeric_wash", cs.numeric_wash),
                    ("numeric_accent", cs.numeric_accent),
                    ("numeric_bar_fill", cs.numeric_bar_fill),
                    ("numeric_bar_stroke", cs.numeric_bar_stroke),
                ],
            ),
            (
                "text",
                cs.text_ink,
                &[
                    ("text_wash", cs.text_wash),
                    ("text_accent", cs.text_accent),
                    ("text_bar_fill", cs.text_bar_fill),
                    ("categorical_bar_fill", cs.categorical_bar_fill),
                ],
            ),
            (
                "temporal",
                cs.temporal_ink,
                &[
                    ("temporal_wash", cs.temporal_wash),
                    ("temporal_accent", cs.temporal_accent),
                    ("temporal_bar_fill", cs.temporal_bar_fill),
                ],
            ),
            (
                "place",
                cs.place_ink,
                &[
                    ("place_wash", cs.place_wash),
                    ("place_accent", cs.place_accent),
                    ("place_bar_fill", cs.place_bar_fill),
                ],
            ),
        ];

        for (family, ink, members) in families {
            let ink_h = okh(ink);
            for &(slot, colour) in members {
                let d = hue_diff(ink_h, okh(colour));
                assert!(
                    d <= SAME_FAMILY_MAX_DEG,
                    "{mode}: {family} {slot} hue ({:.1}°) drifts {d:.1}° from {family}_ink ({ink_h:.1}°), \
                     exceeding {SAME_FAMILY_MAX_DEG}°",
                    okh(colour)
                );
            }
        }

        for (a_name, a_ink, b_name, b_ink) in [
            ("numeric", cs.numeric_ink, "text", cs.text_ink),
            ("text", cs.text_ink, "temporal", cs.temporal_ink),
            ("numeric", cs.numeric_ink, "temporal", cs.temporal_ink),
            ("numeric", cs.numeric_ink, "place", cs.place_ink),
            ("text", cs.text_ink, "place", cs.place_ink),
            ("temporal", cs.temporal_ink, "place", cs.place_ink),
        ] {
            let d = hue_diff(okh(a_ink), okh(b_ink));
            assert!(
                d >= DISTINCT_FAMILY_MIN_DEG,
                "{mode}: {a_name}_ink ({:.1}°) and {b_name}_ink ({:.1}°) are only {d:.1}° apart, \
                 below {DISTINCT_FAMILY_MIN_DEG}°",
                okh(a_ink),
                okh(b_ink)
            );
        }
    }
}

/// Every stage pill's word clears AA text contrast on its own fill in both
/// modes, which is the promise `semantic::StagePalette` makes to the Protocol
/// spine and graph; every slot is stored opaque and reuses no reserved
/// `viz::STATUS` literal; no two stages store the same fill. That last check
/// is identity, not perceptual distance: acquire and publish share a hue and
/// their fills sit close (ADR 0006, 2026-12-20 update), which is why a stage is
/// identified by its word.
#[test]
fn every_stage_word_clears_aa_on_its_own_pill() {
    use meridian_design::viz::STATUS;

    let reserved_status = [
        ("STATUS.good", STATUS.good),
        ("STATUS.warning", STATUS.warning),
        ("STATUS.serious", STATUS.serious),
        ("STATUS.critical", STATUS.critical),
    ];
    for (mode, s) in modes() {
        let stages = s.stages.all();
        for (name, ink) in stages {
            let c = contrast(ink.foreground, ink.background);
            assert!(
                c >= TEXT,
                "{mode}: stages.{name} word on its fill is {c:.2}:1, below {TEXT}"
            );
            for (slot, colour) in [
                ("foreground", ink.foreground),
                ("background", ink.background),
                ("border", ink.border),
            ] {
                assert_eq!(
                    colour.a, 1.0,
                    "{mode}: stages.{name}.{slot} must be stored opaque"
                );
                for (status_name, status_colour) in reserved_status {
                    assert_ne!(
                        colour, status_colour,
                        "{mode}: stages.{name}.{slot} must not reuse reserved {status_name}"
                    );
                }
            }
        }
        for (i, (a_name, a)) in stages.iter().enumerate() {
            for (b_name, b) in &stages[i + 1..] {
                assert_ne!(
                    a.background, b.background,
                    "{mode}: stages.{a_name} and stages.{b_name} share a fill"
                );
            }
        }
    }
}

/// Each canonical stage keeps one OKLCH hue family across its word, fill and
/// rule, so a slot taken from the wrong scale fails here rather than on
/// screen. `custom` is warm grey, whose hue angle is not meaningful at its
/// chroma, so it is left out.
#[test]
fn each_canonical_stage_keeps_one_hue_family() {
    use meridian_design::validate::okh;

    fn hue_diff(a: f64, b: f64) -> f64 {
        let d = (a - b).abs() % 360.0;
        d.min(360.0 - d)
    }
    const SAME_FAMILY_MAX_DEG: f64 = 30.0;

    for (mode, s) in modes() {
        for (name, ink) in s.stages.all().into_iter().take(5) {
            let word = okh(ink.foreground);
            for (slot, colour) in [("background", ink.background), ("border", ink.border)] {
                let d = hue_diff(word, okh(colour));
                assert!(
                    d <= SAME_FAMILY_MAX_DEG,
                    "{mode}: stages.{name}.{slot} hue drifts {d:.1}° from its word, \
                     exceeding {SAME_FAMILY_MAX_DEG}°"
                );
            }
        }
    }
}
