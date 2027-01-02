//! Conformance: emitted artefacts are pinned exactly. If an intentional token
//! change lands, regenerate the snapshot in the same commit — a diff here in
//! CI means a consumer would have drifted.

/// The CSS artefact carries the non-colour layer too, so the web can stop
/// re-declaring its own radius and spacing scales.
#[test]
fn tokens_css_carries_the_geometry_layer() {
    use meridian_design::{control, elevation, focus, motion, radius, spacing, typography};

    let css = meridian_design::emit::tokens_css();
    for (name, value) in [
        ("--m-radius-chip", format!("{}px", radius::CHIP as u32)),
        (
            "--m-radius-control",
            format!("{}px", radius::CONTROL as u32),
        ),
        ("--m-radius-panel", format!("{}px", radius::PANEL as u32)),
        (
            "--m-radius-floating-panel",
            format!("{}px", radius::FLOATING_PANEL as u32),
        ),
        ("--m-space-4", format!("{}px", spacing::SPACE_4 as u32)),
        ("--m-row-dense", format!("{}px", spacing::ROW_DENSE as u32)),
        ("--m-row-grid", format!("{}px", spacing::ROW_GRID as u32)),
        (
            "--m-row-preview",
            format!("{}px", spacing::ROW_PREVIEW as u32),
        ),
        (
            "--m-row-comfortable",
            format!("{}px", spacing::ROW_COMFORTABLE as u32),
        ),
        ("--m-control-xs", format!("{}px", control::HEIGHT_XS as u32)),
        ("--m-control-sm", format!("{}px", control::CHROME_SM as u32)),
        ("--m-control-md", format!("{}px", control::CHROME_MD as u32)),
        ("--m-control-lg", format!("{}px", control::CHROME_LG as u32)),
        (
            "--m-chrome-pad-x",
            format!("{}px", control::CHROME_PAD_X as u32),
        ),
        ("--m-icon-sm", format!("{}px", control::ICON_SM as u32)),
        (
            "--m-focus-ring-width",
            format!("{}px", focus::RING_WIDTH as u32),
        ),
        ("--m-hairline", format!("{}px", control::HAIRLINE as u32)),
        ("--m-surface-ring", format!("{}px", elevation::SURFACE_RING)),
        ("--m-ease-out", motion::EASE_OUT_CSS.to_string()),
        ("--m-motion-micro", format!("{}ms", motion::MICRO_MS)),
        ("--m-motion-lead", format!("{}ms", motion::LEAD_MS)),
        ("--m-motion-spatial", format!("{}ms", motion::SPATIAL_MS)),
        ("--m-motion-morph", format!("{}ms", motion::MORPH_MS)),
        ("--m-motion-trail", format!("{}ms", motion::TRAIL_MS)),
        ("--m-motion-count", format!("{}ms", motion::COUNT_MS)),
        (
            "--m-motion-shimmer-delay",
            format!("{}ms", motion::SHIMMER_DELAY_MS),
        ),
        ("--m-motion-press-scale", format!("{}", motion::PRESS_SCALE)),
        (
            "--m-motion-animation-time",
            format!("{}s", motion::ANIMATION_TIME),
        ),
        (
            "--m-font-size-ui",
            format!("{}px", typography::UI_SIZE as u32),
        ),
        ("--m-keycap-height", "21px".to_string()),
        ("--m-keycap-height-in-control", "16px".to_string()),
        ("--m-keycap-inset-in-control", "6px".to_string()),
        ("--m-gutter-lane", "12px".to_string()),
        ("--m-gutter-pad", "5px".to_string()),
        ("--m-gutter-edge-stroke", "1.25px".to_string()),
        ("--m-step-mark-cell", "24px".to_string()),
        ("--m-step-mark", "7px".to_string()),
        ("--m-step-mark-stroke", "1.5px".to_string()),
        ("--m-step-mark-disc-radius", "4px".to_string()),
        ("--m-step-mark-diamond-reach", "4.8px".to_string()),
        ("--m-step-mark-dot-radius", "1.4px".to_string()),
        ("--m-timeline-width", "72px".to_string()),
        ("--m-timeline-bar-height", "12px".to_string()),
        ("--m-duration-width", "40px".to_string()),
        ("--m-dot", "6px".to_string()),
        ("--m-band-height", "36px".to_string()),
        ("--m-list-inset", "4px".to_string()),
        ("--m-floating-inset", "12px".to_string()),
        ("--m-popover-width", "240px".to_string()),
        ("--m-modal-width-sheet-max", "1280px".to_string()),
        ("--m-modal-height-sheet-min", "360px".to_string()),
        ("--m-modal-height-sheet-max", "820px".to_string()),
        ("--m-font-size-claim", "24px".to_string()),
        ("--m-font-size-title", "18px".to_string()),
        ("--m-font-size-card-title", "13px".to_string()),
        ("--m-title-weight", "600".to_string()),
        ("--m-label-size", "11px".to_string()),
        ("--m-label-tracking", "0.06em".to_string()),
        ("--m-label-transform", "uppercase".to_string()),
    ] {
        assert!(
            css.contains(&format!("{name}: {value};")),
            "{name} missing or wrong in tokens.css"
        );
    }
    // Diffused shadows cover cards, controls, overlays, and modals; flat rows
    // and full-width bands cast nothing.
    for shadow in [
        "--m-shadow-card:",
        "--m-shadow-card-hover:",
        "--m-shadow-control:",
        "--m-shadow-control-hover:",
        "--m-shadow-floating-panel:",
        "--m-shadow-overlay:",
        "--m-shadow-modal:",
    ] {
        assert!(css.contains(shadow), "{shadow} missing from tokens.css");
    }
    assert!(!css.contains("--m-shadow-flat"));
}

/// A keycap inside a control sits at an even inset, and that inset leaves the
/// focus ring cleanly clear.
#[test]
fn the_keycap_in_a_control_clears_the_focus_ring_evenly() {
    use meridian_design::control::{CHROME_MD, KEYCAP_HEIGHT_IN_CONTROL, KEYCAP_INSET_IN_CONTROL};
    use meridian_design::focus;

    assert_eq!(
        (CHROME_MD - KEYCAP_HEIGHT_IN_CONTROL) / 2.0,
        KEYCAP_INSET_IN_CONTROL
    );
    const { assert!(KEYCAP_INSET_IN_CONTROL - focus::RING_WIDTH >= 2.0) };
}

/// The chrome look, as the web receives it. The values are the ruling's,
/// written out rather than read back from the Rust constants: a test that
/// formats `radius::CONTROL` passes whatever `CONTROL` holds, and what has to
/// hold here is the look.
#[test]
fn tokens_css_draws_the_chrome_look() {
    let css = meridian_design::emit::tokens_css();
    let (light, dark) = css.split_once("\n.dark {").expect("two mode blocks");
    let value = |block: &str, name: &str| -> String {
        let at = format!("  --m-{name}: ");
        let line = block
            .lines()
            .find(|l| l.starts_with(&at))
            .unwrap_or_else(|| panic!("--m-{name} is not emitted"));
        line[at.len()..].trim_end_matches(';').to_string()
    };

    for (name, want) in [
        ("radius-chip", "5px"),
        ("radius-control", "6px"),
        ("radius-panel", "10px"),
        ("radius-floating-panel", "14px"),
        ("radius-full", "9999px"),
        ("control-xs", "18px"),
        ("control-sm", "24px"),
        ("control-md", "28px"),
        ("control-lg", "32px"),
        ("chrome-pad-x", "10px"),
        ("band-height", "36px"),
        ("list-inset", "4px"),
        ("floating-inset", "12px"),
        ("focus-ring-width", "2px"),
        ("focus-ring-offset", "0px"),
        ("focus-ring-bleed", "0px"),
        ("focus-ring-width-on-solid", "1px"),
        ("hairline", "1px"),
        ("surface-ring", "0.5px"),
        ("row-bar-width", "3px"),
        ("tab-bar-width", "2px"),
        ("keycap-foot-width", "2px"),
        ("keycap-inset-in-control", "6px"),
        ("ease-out", "cubic-bezier(0.22, 1, 0.36, 1)"),
        ("motion-micro", "120ms"),
        ("motion-lead", "160ms"),
        ("motion-spatial", "180ms"),
        ("motion-morph", "200ms"),
        ("motion-trail", "215ms"),
        ("motion-count", "320ms"),
        ("motion-shimmer-delay", "100ms"),
        ("motion-press-scale", "0.975"),
    ] {
        assert_eq!(value(light, name), want, "--m-{name}");
    }

    for (mode, block, dark) in [("light", light, false), ("dark", dark, true)] {
        // Each shadow stack begins with the 0.5 px warm surface ring followed
        // by one or more diffused drop layers (`x y blur spread colour`).
        let parse_layers = |name: &str| -> Vec<(String, u8)> {
            let v = value(block, name);
            v.split(", ")
                .map(|layer| {
                    let (geometry, colour) =
                        layer.rsplit_once(' ').expect("x y blur spread colour");
                    let alpha = u8::from_str_radix(&colour[colour.len() - 2..], 16).unwrap();
                    (geometry.to_string(), alpha)
                })
                .collect()
        };

        for name in [
            "shadow-card",
            "shadow-card-hover",
            "shadow-control",
            "shadow-control-hover",
            "shadow-floating-panel",
            "shadow-overlay",
            "shadow-modal",
        ] {
            let layers = parse_layers(name);
            assert!(layers.len() >= 2, "{mode}: --m-{name} needs ring + drop");
            assert_eq!(
                layers[0].0, "0px 0px 0px 0.5px",
                "{mode}: --m-{name} must open with the 0.5px surface ring"
            );
        }

        let overlay = parse_layers("shadow-overlay");
        let modal = parse_layers("shadow-modal");
        assert_eq!(overlay[1].0, "0px 12px 32px -8px", "{mode}: overlay drop");
        assert_eq!(
            modal[1].0,
            if dark {
                "0px 24px 56px -12px"
            } else {
                "0px 24px 52px -12px"
            },
            "{mode}: modal drop"
        );
        assert!(
            modal[1].1 > overlay[1].1,
            "{mode}: the modal's shadow is not darker than the overlay's"
        );

        // The semantic colour tokens reach the web, and they are the values a
        // Rust consumer reads.
        let s = meridian_design::semantic::semantic(dark);
        for (name, rust) in [
            ("rows-cursor-bg", s.rows.cursor_background),
            ("rows-cursor-bar", s.rows.cursor_bar),
            ("tabs-active-bar", s.tabs.active_bar),
        ] {
            assert_eq!(value(block, name), rust.hex(), "{mode}: --m-{name}");
        }
    }
    // Flat surfaces cast nothing, so no flat shadow token exists.
    assert!(!css.contains("--m-shadow-flat"));
}

/// Every semantic slot reaches the web artefact, in both modes.
#[test]
fn tokens_css_carries_the_semantic_layer_in_both_modes() {
    let css = meridian_design::emit::tokens_css();
    let (light, dark) = css.split_once("\n.dark {").expect("two mode blocks");
    for block in [light, dark] {
        for name in [
            "--m-surface-app",
            "--m-surface-raised",
            "--m-surface-overlay",
            "--m-map-ocean",
            "--m-map-land",
            "--m-map-stroke",
            "--m-cobalt-9",
            "--m-maritime-9",
            "--m-border-subtle",
            "--m-border-control",
            "--m-border-focus",
            "--m-border-divider",
            "--m-border-divider-overlay",
            "--m-text-primary",
            "--m-text-on-solid",
            "--m-text-on-deemphasised",
            "--m-accent-bg",
            "--m-accent-bg-hover",
            "--m-accent-fg-disabled",
            "--m-danger-border-focus",
            "--m-rows-selected-bg",
            "--m-column-shading-numeric-ink",
            "--m-column-shading-numeric-wash",
            "--m-column-shading-place-ink",
            "--m-column-shading-place-bar-fill",
            "--m-column-shading-source-wash",
            "--m-surface-frame",
            "--m-surface-frame-hover",
            "--m-surface-overlay-hover",
            "--m-surface-overlay-active",
            "--m-column-shading-sentinel-fill",
            "--m-stage-acquire-fg",
            "--m-stage-shape-bg",
            "--m-stage-publish-border",
            "--m-stage-custom-fg",
            "--m-scrollbar-thumb",
            "--m-popover-bg",
        ] {
            assert!(
                block.contains(&format!("{name}:")),
                "{name} missing from a mode block"
            );
        }
    }
}

#[test]
fn bundled_fonts_are_present_and_nonempty() {
    for bytes in meridian_design::fonts::ALL {
        assert!(bytes.len() > 100_000, "a bundled font file looks truncated");
        assert_eq!(
            &bytes[..4],
            &[0x00, 0x01, 0x00, 0x00],
            "a bundled TTF does not carry the TrueType sfnt signature"
        );
    }
}

/// Read `(major, minor)` from the `head` table's `fontRevision` field in an
/// uncompressed sfnt (TTF) binary, using only `std` so the crate stays
/// dependency-free.
fn ttf_head_revision(ttf: &[u8]) -> (u16, u16) {
    assert!(ttf.len() >= 12, "TTF shorter than offset table");
    let num_tables = u16::from_be_bytes([ttf[4], ttf[5]]) as usize;
    for i in 0..num_tables {
        let rec = 12 + i * 16;
        assert!(rec + 16 <= ttf.len(), "TTF table record out of bounds");
        if &ttf[rec..rec + 4] == b"head" {
            let offset =
                u32::from_be_bytes([ttf[rec + 8], ttf[rec + 9], ttf[rec + 10], ttf[rec + 11]])
                    as usize;
            let length =
                u32::from_be_bytes([ttf[rec + 12], ttf[rec + 13], ttf[rec + 14], ttf[rec + 15]])
                    as usize;
            assert!(
                length >= 8 && offset + 8 <= ttf.len(),
                "TTF head table out of bounds"
            );
            let major = u16::from_be_bytes([ttf[offset + 4], ttf[offset + 5]]);
            let minor = u16::from_be_bytes([ttf[offset + 6], ttf[offset + 7]]);
            return (major, minor);
        }
    }
    panic!("TTF has no `head` table");
}

#[test]
fn bundled_woff2_fonts_match_their_ttfs() {
    let ttfs = meridian_design::fonts::ALL;
    let woff2s = meridian_design::fonts::woff2::ALL;
    assert_eq!(ttfs.len(), woff2s.len());

    for (idx, (ttf, woff2)) in ttfs.iter().zip(woff2s.iter()).enumerate() {
        assert!(
            woff2.len() >= 48,
            "bundled WOFF2[{idx}] shorter than the 48-byte WOFF2 header"
        );
        assert_eq!(&woff2[0..4], b"wOF2", "WOFF2[{idx}] missing wOF2 signature");
        assert_eq!(
            &woff2[4..8],
            &ttf[0..4],
            "WOFF2[{idx}] flavor does not match its TTF sfnt version"
        );

        let length = u32::from_be_bytes([woff2[8], woff2[9], woff2[10], woff2[11]]) as usize;
        assert_eq!(
            length,
            woff2.len(),
            "WOFF2[{idx}] header length disagrees with byte length"
        );

        let ttf_num_tables = u16::from_be_bytes([ttf[4], ttf[5]]);
        let woff2_num_tables = u16::from_be_bytes([woff2[12], woff2[13]]);
        assert_eq!(
            woff2_num_tables, ttf_num_tables,
            "WOFF2[{idx}] table count disagrees with its TTF"
        );

        let reserved = u16::from_be_bytes([woff2[14], woff2[15]]);
        assert_eq!(reserved, 0, "WOFF2[{idx}] reserved field must be zero");

        let total_sfnt_size =
            u32::from_be_bytes([woff2[16], woff2[17], woff2[18], woff2[19]]) as usize;
        assert_eq!(
            total_sfnt_size,
            ttf.len(),
            "WOFF2[{idx}] totalSfntSize disagrees with its TTF byte length"
        );

        let total_compressed =
            u32::from_be_bytes([woff2[20], woff2[21], woff2[22], woff2[23]]) as usize;
        assert!(
            total_compressed > 0 && total_compressed < woff2.len(),
            "WOFF2[{idx}] totalCompressedSize ({total_compressed}) out of bounds"
        );

        let woff2_ver = (
            u16::from_be_bytes([woff2[24], woff2[25]]),
            u16::from_be_bytes([woff2[26], woff2[27]]),
        );
        assert_eq!(
            woff2_ver,
            ttf_head_revision(ttf),
            "WOFF2[{idx}] font version disagrees with its TTF head.fontRevision"
        );

        assert!(
            woff2.len() * 2 < ttf.len(),
            "WOFF2[{idx}] ({} bytes) is not substantially smaller than its TTF ({} bytes)",
            woff2.len(),
            ttf.len()
        );
    }
}

#[test]
fn fonts_directory_pairs_every_ttf_with_woff2_and_exports_all() {
    let fonts_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fonts");
    let mut ttf_stems: Vec<String> = Vec::new();
    let mut woff2_stems: Vec<String> = Vec::new();
    let mut other_files: Vec<String> = Vec::new();

    for entry in std::fs::read_dir(&fonts_dir).expect("meridian-design/fonts/ must be readable") {
        let path = entry.expect("dir entry").path();
        assert!(
            path.is_file(),
            "unexpected non-file entry in fonts/: {path:?}"
        );
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("utf-8 font filename")
            .to_owned();
        if let Some(stem) = name.strip_suffix(".ttf") {
            ttf_stems.push(stem.to_owned());
        } else if let Some(stem) = name.strip_suffix(".woff2") {
            woff2_stems.push(stem.to_owned());
        } else {
            other_files.push(name);
        }
    }

    ttf_stems.sort();
    woff2_stems.sort();
    other_files.sort();

    assert_eq!(
        ttf_stems, woff2_stems,
        "every .ttf in meridian-design/fonts/ must have a matching .woff2 beside it (and vice versa)"
    );
    assert_eq!(
        other_files,
        vec!["LICENSE-Inter.txt", "LICENSE-JetBrainsMono.txt"],
        "unexpected non-font files in meridian-design/fonts/"
    );
    assert_eq!(
        ttf_stems.len(),
        meridian_design::fonts::ALL.len(),
        "fonts::ALL must export every .ttf in meridian-design/fonts/"
    );
    assert_eq!(
        woff2_stems.len(),
        meridian_design::fonts::woff2::ALL.len(),
        "fonts::woff2::ALL must export every .woff2 in meridian-design/fonts/"
    );

    for stem in &ttf_stems {
        let ttf_bytes = std::fs::read(fonts_dir.join(format!("{stem}.ttf"))).expect("read ttf");
        let woff2_bytes =
            std::fs::read(fonts_dir.join(format!("{stem}.woff2"))).expect("read woff2");
        let ttf_pos = meridian_design::fonts::ALL
            .iter()
            .position(|b| *b == ttf_bytes.as_slice())
            .unwrap_or_else(|| panic!("{stem}.ttf is not exported in fonts::ALL"));
        assert_eq!(
            meridian_design::fonts::woff2::ALL[ttf_pos],
            woff2_bytes.as_slice(),
            "fonts::woff2::ALL[{ttf_pos}] must match {stem}.woff2 to stay aligned with fonts::ALL"
        );
    }
}

#[test]
fn tokens_css_matches_snapshot() {
    let expected = include_str!("snapshots/tokens.css");
    assert_eq!(
        meridian_design::emit::tokens_css(),
        expected,
        "emit::tokens_css() no longer matches tests/snapshots/tokens.css — \
         regenerate the snapshot if the change is intentional"
    );
}

// ---------------------------------------------------------------------------
// The reference sheet — `reference/tokens.md`.
//
// Unlike `tokens.css`, the published file *is* the pin: there is no second
// copy under `tests/snapshots/`, because the sheet's reader is a person and a
// snapshot nobody reads would be the only version anyone checked.
// ---------------------------------------------------------------------------

/// Every `--*` declaration in one mode block, as the sheet's own reader sees
/// them. Deliberately a second, independent parse: if this and the emitter's
/// reader disagreed about what a declaration is, the tests below would be
/// checking the emitter against itself.
fn declarations(block: &str) -> Vec<(String, String)> {
    block
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("--"))
        .filter_map(|l| l.split_once(": "))
        .map(|(n, v)| (n.to_string(), v.trim_end_matches(';').to_string()))
        .collect()
}

#[test]
fn tokens_md_matches_the_published_sheet() {
    let expected = include_str!("../../reference/tokens.md");
    assert_eq!(
        meridian_design::emit::tokens_md(),
        expected,
        "emit::tokens_md() no longer matches reference/tokens.md — regenerate \
         in the same commit if the change is intentional: \
         cargo run --example dump_md > ../reference/tokens.md"
    );
}

/// Every token the web is given is a token the sheet shows.
///
/// This is the claim a snapshot cannot make. The pin above compares the sheet
/// against its own past output, so a token that stopped being rendered would
/// simply produce a new snapshot and pass forever after — and a reference that
/// silently omits a token is worse than no reference, because the omission
/// reads as "this token does not exist".
///
/// Two shapes of evidence, because the sheet renders two shapes of table. Flat
/// tables print the name, so the name is the claim. The scale and role
/// matrices print a step or a state down the side and values in the cells —
/// which is what makes 252 declarations readable — so there the value inside
/// that section is the claim. The section boundaries come from the document
/// itself rather than from a list restated here.
#[test]
fn the_sheet_carries_every_token_the_css_emits() {
    let css = meridian_design::emit::tokens_css();
    let md = meridian_design::emit::tokens_md();
    let (light, dark) = css.split_once("\n.dark {").expect("two mode blocks");

    let region = |from: &str, to: &str| -> String {
        let start = md
            .find(from)
            .unwrap_or_else(|| panic!("the sheet has a {from} section"));
        let end = md[start..]
            .find(to)
            .expect("a section is followed by another")
            + start;
        md[start..end].to_string()
    };
    let matrices = format!(
        "{}{}",
        region("## Colour scales", "## Chart palettes"),
        region("## Interaction roles", "## Component surfaces")
    );

    let mut checked = 0;
    for block in [light, dark] {
        for (name, value) in declarations(block) {
            let named = md.contains(&format!("`{name}`"));
            let in_matrix = matrices.contains(&format!("`{value}`"));
            assert!(
                named || in_matrix,
                "{name} reaches tokens.css and never reaches the sheet — it is \
                 neither named in a table nor drawn in the scale or role matrices"
            );
            checked += 1;
        }
    }
    assert!(
        checked > 500,
        "only {checked} declarations parsed — parse error?"
    );
}

/// Nothing lands in the catch-all.
///
/// The emitter files declarations by name prefix, and anything no section
/// claims is printed under `## Unclassified` rather than dropped. A new family
/// of tokens therefore fails here until somebody decides which heading it
/// belongs under and what the sentence above it should say — which is the
/// judgement the generator cannot make and the one most worth forcing.
#[test]
fn the_sheet_files_every_token_under_a_heading() {
    assert!(
        !meridian_design::emit::tokens_md().contains("## Unclassified"),
        "the sheet has tokens no section claims — see the Unclassified table \
         for which, and give them a home in emit/markdown.rs"
    );
}

/// The floors the sheet publishes are the floors CI enforces.
///
/// The sheet's whole argument for printing contrast numbers is that each one
/// is already gated. That argument fails the moment the published floor and
/// the asserted floor are two different literals, so both now read
/// `validate::TEXT_MIN` and `validate::NON_TEXT_MIN` and this derives its
/// expectation from the same constants rather than from the document.
#[test]
fn the_sheet_publishes_the_gated_floors() {
    use meridian_design::validate::{NON_TEXT_MIN, TEXT_MIN};

    let md = meridian_design::emit::tokens_md();
    for floor in [TEXT_MIN, NON_TEXT_MIN] {
        assert!(
            md.contains(&format!("`{floor}`")),
            "the sheet does not publish the {floor} floor it measures against"
        );
    }
    assert!(
        md.contains(&format!("| primary | {TEXT_MIN} |")),
        "load-bearing text no longer carries the gate's own floor in the sheet"
    );
}

/// The ratios are measured, not typed.
///
/// The failure this guards against is the one that produced every structural
/// test in this file: a value restated as a literal, correct on the day it was
/// written and quietly wrong afterwards. Contrast is the most tempting place
/// for it, because the numbers look stable and recomputing them is work.
///
/// So the expectation is recomputed here from `semantic.rs` through the same
/// `validate::contrast` the chrome gate uses, and searched for in the sheet.
/// Change an ink token and this fails until the sheet's number moves with it.
#[test]
fn the_sheet_measures_contrast_rather_than_restating_it() {
    use meridian_design::semantic::semantic;
    use meridian_design::validate::contrast;

    let md = meridian_design::emit::tokens_md();
    let mut rows = 0;
    for dark in [false, true] {
        let s = semantic(dark);
        for (slot, ink) in [
            ("primary", s.text.primary),
            ("secondary", s.text.secondary),
            ("muted", s.text.muted),
        ] {
            // The row as the sheet must render it: the slot, its floor, then a
            // ratio per plane in the gate's own order.
            let cells: Vec<String> = [
                s.surfaces.app,
                s.surfaces.raised,
                s.surfaces.sunken,
                s.surfaces.overlay,
                s.surfaces.sidebar,
                s.surfaces.header,
            ]
            .iter()
            .map(|bg| format!("{:.2}", contrast(ink, *bg)))
            .collect();
            let row = format!("| {} |", cells.join(" | "));
            assert!(
                md.contains(&row),
                "the {} row for text.{slot} is not what contrast() computes today \
                 ({row}) — a published ratio has stopped tracking its token",
                if dark { "dark" } else { "light" }
            );
            rows += 1;
        }
    }
    assert_eq!(rows, 6, "both modes and three slots each");
}

/// The deemphasised-mark contrast table is recomputed from `semantic.rs`,
/// `viz.rs`, and `chrome.rs`, not typed as literals.
#[test]
fn the_sheet_measures_deemphasised_mark_contrast_rather_than_restating_it() {
    use meridian_design::chrome::{INK_DARK, INK_LIGHT};
    use meridian_design::semantic::semantic;
    use meridian_design::validate::contrast;
    use meridian_design::viz::{CATEGORICAL_DARK, CATEGORICAL_LIGHT, DEEMPHASIS_ALPHA};

    let md = meridian_design::emit::tokens_md();
    let after_heading = md
        .split_once("### Ink on a deemphasised mark")
        .expect("the sheet has a deemphasised-mark contrast section")
        .1;
    let section = after_heading
        .split_once("\n## ")
        .map_or(after_heading, |(s, _)| s);

    for slot in 1..=CATEGORICAL_LIGHT.len() {
        let light_ghost =
            CATEGORICAL_LIGHT[slot - 1].flattened_over(DEEMPHASIS_ALPHA, INK_LIGHT.surface);
        let dark_ghost =
            CATEGORICAL_DARK[slot - 1].flattened_over(DEEMPHASIS_ALPHA, INK_DARK.surface);
        let light_ratio = contrast(semantic(false).text.on_deemphasised, light_ghost);
        let dark_ratio = contrast(semantic(true).text.on_deemphasised, dark_ghost);
        let row = format!("| `--m-cat-{slot}` | {light_ratio:.2} | {dark_ratio:.2} |");
        assert!(
            section.contains(&row),
            "deemphasised-mark contrast row for slot {slot} is not what contrast() \
             computes today ({row})"
        );
    }
}

/// The column-shading contrast table is recomputed from `semantic.rs`, not
/// typed as literals.
#[test]
fn the_sheet_measures_column_shading_contrast_rather_than_restating_it() {
    use meridian_design::semantic::semantic;
    use meridian_design::validate::contrast;

    let md = meridian_design::emit::tokens_md();
    let after_heading = md
        .split_once("### Column shading")
        .expect("the sheet has a column shading contrast section")
        .1;
    let section = after_heading
        .split_once("\n## ")
        .map_or(after_heading, |(s, _)| s);

    let l = &semantic(false).column_shading;
    let d = &semantic(true).column_shading;
    for (label, (l_fg, l_bg), (d_fg, d_bg)) in [
        (
            "numeric ink on numeric wash",
            (l.numeric_ink, l.numeric_wash),
            (d.numeric_ink, d.numeric_wash),
        ),
        (
            "text ink on text wash",
            (l.text_ink, l.text_wash),
            (d.text_ink, d.text_wash),
        ),
        (
            "temporal ink on temporal wash",
            (l.temporal_ink, l.temporal_wash),
            (d.temporal_ink, d.temporal_wash),
        ),
        (
            "place ink on place wash",
            (l.place_ink, l.place_wash),
            (d.place_ink, d.place_wash),
        ),
        (
            "text ink on source wash",
            (l.text_ink, l.source_wash),
            (d.text_ink, d.source_wash),
        ),
        (
            "text ink on preview wash",
            (l.text_ink, l.preview_wash),
            (d.text_ink, d.preview_wash),
        ),
        (
            "text ink on invalid wash",
            (l.text_ink, l.invalid_wash),
            (d.text_ink, d.invalid_wash),
        ),
        (
            "sentinel ink on sentinel fill",
            (l.sentinel_ink, l.sentinel_fill),
            (d.sentinel_ink, d.sentinel_fill),
        ),
    ] {
        let row = format!(
            "| {label} | {:.2} | {:.2} |",
            contrast(l_fg, l_bg),
            contrast(d_fg, d_bg)
        );
        assert!(
            section.contains(&row),
            "column-shading contrast row for {label} is not what contrast() computes today ({row})"
        );
    }
}

/// The stage pill contrast table is recomputed from `semantic.rs`, not typed
/// as literals.
#[test]
fn the_sheet_measures_stage_pill_contrast_rather_than_restating_it() {
    use meridian_design::semantic::semantic;
    use meridian_design::validate::contrast;

    let md = meridian_design::emit::tokens_md();
    let after_heading = md
        .split_once("### Stage pills")
        .expect("the sheet has a stage pill contrast section")
        .1;
    let section = after_heading
        .split_once("\n## ")
        .map_or(after_heading, |(s, _)| s);

    for ((name, l), (_, d)) in semantic(false)
        .stages
        .all()
        .into_iter()
        .zip(semantic(true).stages.all())
    {
        let row = format!(
            "| `--m-stage-{name}-fg` on `--m-stage-{name}-bg` | {:.2} | {:.2} |",
            contrast(l.foreground, l.background),
            contrast(d.foreground, d.background)
        );
        assert!(
            section.contains(&row),
            "stage pill contrast row for {name} is not what contrast() computes today ({row})"
        );
    }
}

/// Every stage slot reaches `tokens.css` as the value `semantic.rs` holds, in
/// both modes, so editing a stage token cannot be a silent no-op.
#[test]
fn tokens_css_reads_the_stage_palette() {
    use meridian_design::semantic::semantic;

    let css = meridian_design::emit::tokens_css();
    let (light, dark_block) = css.split_once("\n.dark {").expect("two mode blocks");
    for (dark, block) in [(false, light), (true, dark_block)] {
        for (name, ink) in semantic(dark).stages.all() {
            for (slot, colour) in [
                ("fg", ink.foreground),
                ("bg", ink.background),
                ("border", ink.border),
            ] {
                let decl = format!("--m-stage-{name}-{slot}: {};", colour.hex());
                assert!(
                    block.contains(&decl),
                    "tokens.css ({}) lacks {decl}",
                    if dark { "dark" } else { "light" }
                );
            }
        }
    }
}

/// Every colour the sheet prints is a token value.
///
/// The sheet reads `tokens_css()`, so this should hold by construction — which
/// is exactly why it is worth asserting. Prose is written by hand, and an
/// example hex typed into a sentence is how a reference starts documenting a
/// colour the system does not have.
#[test]
fn every_colour_in_the_sheet_is_a_token_value() {
    // Every `#rrggbb` or `#rrggbbaa` in a document. Six or eight digits and
    // nothing else, which is what separates a colour from a markdown heading —
    // and from the hex *inside* a shadow, whose declaration value is a
    // compound `0px 4px 12px #231f1c1f` rather than a bare colour.
    fn hexes(text: &str) -> std::collections::HashSet<String> {
        text.match_indices('#')
            .map(|(at, _)| {
                text[at..]
                    .chars()
                    .take_while(|c| *c == '#' || c.is_ascii_hexdigit())
                    .collect::<String>()
            })
            .filter(|h| h.len() == 7 || h.len() == 9)
            .collect()
    }

    let allowed = hexes(&meridian_design::emit::tokens_css());
    let used = hexes(&meridian_design::emit::tokens_md());
    assert!(allowed.len() > 100, "parse error — the CSS has colours");

    let mut invented: Vec<&String> = used.difference(&allowed).collect();
    let mut missing: Vec<&String> = allowed.difference(&used).collect();
    invented.sort();
    missing.sort();
    assert!(
        invented.is_empty(),
        "the sheet prints {invented:?}, which tokens.css does not emit — a \
         reference has started inventing colours"
    );
    assert!(
        missing.is_empty(),
        "the system defines {missing:?} and the sheet shows them nowhere — a \
         reference that omits a colour reads as a colour that does not exist"
    );
}

/// Both palette sheets are pinned, and both are still the tokens' own colours.
///
/// The sheet exists because a hex code renders as text on GitHub and a design
/// system's palette should be visible. That only holds while every fill is a
/// token value: an SVG is the easiest artefact in the repo to nudge toward
/// "looking right", because a chip whose colour was tweaked by hand looks
/// exactly like a chip whose colour is correct.
#[test]
fn the_palette_sheets_are_pinned_and_drawn_in_tokens() {
    let sheets = [
        (
            "palette.svg",
            include_str!("../../reference/palette.svg"),
            false,
        ),
        (
            "palette_dark.svg",
            include_str!("../../reference/palette_dark.svg"),
            true,
        ),
    ];

    // Every colour the CSS emits, in the mode's own resolution: the dark block
    // redefines a subset and the rest cascades, so a dark sheet may legitimately
    // draw a light-block value that dark never overrides.
    let css = meridian_design::emit::tokens_css();
    let (light, dark_block) = css.split_once("\n.dark {").expect("two mode blocks");

    for (name, pinned, dark) in sheets {
        assert_eq!(
            meridian_design::emit::palette_svg(dark),
            pinned,
            "emit::palette_svg({dark}) no longer matches reference/{name} — \
             regenerate in the same commit if the change is intentional: \
             cargo run --example dump_palette {} > ../reference/{name}",
            if dark { "dark" } else { "light" }
        );

        let mut allowed: Vec<String> = declarations(light).into_iter().map(|(_, v)| v).collect();
        if dark {
            allowed.extend(declarations(dark_block).into_iter().map(|(_, v)| v));
        }
        let mut drawn = 0;
        for (at, _) in pinned.match_indices('#') {
            let hex: String = pinned[at..]
                .chars()
                .take_while(|c| *c == '#' || c.is_ascii_hexdigit())
                .collect();
            if hex.len() != 7 && hex.len() != 9 {
                continue;
            }
            assert!(
                allowed.contains(&hex),
                "{name} draws {hex}, which is not a colour tokens.css emits in that \
                 mode — a swatch has been picked rather than read"
            );
            drawn += 1;
        }
        assert!(
            drawn > 90,
            "{name}: only {drawn} colours drawn — parse error?"
        );
    }
}

/// The palette sheets fetch nothing and script nothing.
///
/// Same claim `tests/motion.rs` makes of the brand artefacts, for the same
/// reason: the site ships no runtime, GitHub serves these under a policy that
/// forbids every outbound request, and a sheet that reached for a font file or
/// a script would simply fail to draw where it matters most.
///
/// Asserted against the emitter's output rather than the committed file, so it
/// fires on the change that introduces the problem instead of waiting for
/// somebody to regenerate. The pin above already watches the file.
#[test]
fn the_palette_sheets_are_self_contained() {
    for (name, svg) in [
        ("palette.svg", meridian_design::emit::palette_svg(false)),
        ("palette_dark.svg", meridian_design::emit::palette_svg(true)),
    ] {
        for reach in ["<script", "href=", "src=", "url(", "@import", "<image"] {
            assert!(
                !svg.contains(reach),
                "{name} contains {reach:?} — it is served under a policy that blocks \
                 every outbound request, so this would draw as nothing"
            );
        }
        // No `<style>` and no `id`: an inlined SVG's styles apply to the whole
        // host document, and its identifiers join the host's namespace.
        assert!(
            !svg.contains("<style") && !svg.contains(" id="),
            "{name} carries a style block or an id, so inlining it would reach \
             outside itself"
        );
    }
}

/// The sheet shows the picture, and the picture has a dark twin.
#[test]
fn the_reference_sheet_embeds_the_palette() {
    let md = meridian_design::emit::tokens_md();
    for src in ["palette.svg", "palette_dark.svg"] {
        assert!(
            md.contains(src),
            "the reference sheet no longer shows {src} — the numbers are back to \
             being the only representation of the palette"
        );
    }
}
