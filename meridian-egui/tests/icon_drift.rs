//! The icon regeneration-drift gate — the discipline the generated token
//! scales already use, applied to the generated icon constants: the committed
//! `src/icons/data.rs` must equal, byte for byte, what the committed generator
//! derives from the committed `src/icons/tabler.manifest`. A hand edit to
//! either file (or a kurbo upgrade that changes arc→cubic emission) turns this
//! red, and the fix is always the same: regenerate, never hand-edit.

use meridian_egui::icons;

const MANIFEST: &str = include_str!("../src/icons/tabler.manifest");
const DATA: &str = include_str!("../src/icons/data.rs");

#[test]
fn generated_constants_match_the_manifest_byte_for_byte() {
    let derived = icons::gen::derive(MANIFEST).expect("the committed manifest derives");
    if derived != DATA {
        // Surface the first divergent line: a bare "something differs" is
        // undiagnosable from a CI log.
        let divergence = derived
            .lines()
            .zip(DATA.lines())
            .enumerate()
            .find(|(_, (d, c))| d != c)
            .map(|(i, (d, c))| {
                format!(
                    "first divergent line {}:\n  derived:   {d}\n  committed: {c}",
                    i + 1
                )
            })
            .unwrap_or_else(|| {
                format!(
                    "one file is a prefix of the other (derived {} lines, committed {})",
                    derived.lines().count(),
                    DATA.lines().count()
                )
            });
        panic!(
            "src/icons/data.rs has drifted from src/icons/tabler.manifest — \
             regenerate with: cargo run -p meridian-egui --bin gen-tabler-icons\n{divergence}"
        );
    }
}

#[test]
fn the_set_is_sorted_unique_and_at_the_agreed_size() {
    assert!(
        icons::ALL.len() >= 40,
        "the curated set carries at least 40 glyphs; found {}",
        icons::ALL.len()
    );
    for pair in icons::ALL.windows(2) {
        assert!(
            pair[0].name < pair[1].name,
            "ALL must be sorted by unique name ({:?} then {:?}) — by_name binary-searches it",
            pair[0].name,
            pair[1].name
        );
    }
}

#[test]
fn every_glyph_stays_on_the_native_grid() {
    use kurbo::Shape as _;

    for icon in icons::ALL {
        assert!(!icon.els.is_empty(), "{}: empty glyph", icon.name);
        let bounds = icon.bez_path().bounding_box();
        for (axis, lo, hi) in [("x", bounds.x0, bounds.x1), ("y", bounds.y0, bounds.y1)] {
            assert!(
                lo >= -0.5 && hi <= f64::from(icons::GRID) + 0.5,
                "{}: {axis} bounds [{lo}, {hi}] leave the 24×24 grid",
                icon.name
            );
        }
    }
}

#[test]
fn the_chrome_s_icons_are_in_the_manifest() {
    for name in [
        "adjustments",
        "axis-x",
        "axis-y",
        "palette",
        "zoom-in",
        "zoom-out",
        "arrow-back-up",
        "list",
        "schema",
        "hierarchy",
        "link",
        "unlink",
        "key",
        "fold",
        "trash",
        "layout-columns",
        "eye-off",
        "cursor-text",
        "math-function",
        "transform",
        "bucket-droplet",
        "copy-off",
        "list-numbers",
        "sum",
        "arrows-join",
        "row-insert-bottom",
        "file-import",
    ] {
        assert!(
            icons::Icon::by_name(name).is_some(),
            "{name} is not in the icon manifest"
        );
    }
}

/// A column's type glyph comes from FineType. Its taxonomy names a Tabler icon
/// for most types, and a consumer falls back to one icon per type family, then
/// per storage type, where it names none. Every name in those three lists must
/// resolve, or a column would draw the last resort instead of its type.
#[test]
fn the_finetype_type_icons_are_in_the_manifest() {
    // The icon names FineType's taxonomy gives its types.
    let taxonomy = [
        "abc",
        "bookmark",
        "building-bank",
        "building-community",
        "building-factory",
        "calendar",
        "calendar-event",
        "cash",
        "chart-bar",
        "chart-line",
        "checkbox",
        "clock",
        "cloud",
        "code",
        "coin",
        "credit-card",
        "current-location",
        "dna",
        "file",
        "flask",
        "folder",
        "home",
        "hourglass",
        "id",
        "key",
        "link",
        "list",
        "lock",
        "mail",
        "mailbox",
        "map",
        "map-pin",
        "medical-cross",
        "numbers",
        "package",
        "palette",
        "percentage",
        "phone",
        "ruler",
        "school",
        "shield-lock",
        "ship",
        "tag",
        "user",
        "world",
    ];
    // One icon per type family, for a type the taxonomy gives no icon.
    let families = [
        // datetime
        "calendar",
        "clock",
        "clock-hour-4",
        "calendar-event",
        "world-longitude",
        "hash",
        "calendar-stats",
        "hourglass",
        // geography
        "current-location",
        "map-pin",
        "mailbox",
        "plane",
        "grid-dots",
        "map",
        "phone",
        // finance
        "coin",
        "chart-candle",
        "building-bank",
        "percentage",
        "currency-bitcoin",
        "credit-card",
        // identity
        "user",
        "stethoscope",
        "id",
        "barcode",
        "building-factory",
        "school",
        // representation
        "flask",
        "letter-case",
        "key",
        "file",
        "code-dots",
        "toggle-left",
        "list-numbers",
        // technology
        "world-www",
        "code",
        "fingerprint",
        "git-branch",
        "lock",
        "folder",
        "cloud",
        // container
        "braces",
        "brackets",
        "list-details",
    ];
    // One icon per storage type, for a column FineType did not label.
    let storage = [
        "hash",
        "clock",
        "letter-case",
        "toggle-left",
        "question-mark",
    ];
    for name in taxonomy.iter().chain(&families).chain(&storage) {
        assert!(
            icons::Icon::by_name(name).is_some(),
            "{name} is not in the icon manifest"
        );
    }
}
