---
status: accepted
date-created: 2026-07-16
date-modified: 2027-01-02
---
# 0006. Meridian-native viz palette; Mosaic portability via renderer default + explicit ranges

## Context and Problem Statement

Brightfield ships d3/Mosaic parity colours (Tableau10 categorical, viridis sequential); the web's chart tokens are unthemed shadcn defaults. A Meridian-native palette is the system's most visible win — but a Brightfield-authored spec must render identically in vanilla Mosaic, and research settled the mechanism: Observable Plot's scheme registry is **closed** (no registration API; unknown scheme names throw at render time; Mosaic's JSON schema enumerates the legal names). `colorScheme: meridian` can never be a portable spec value.

## Considered Options

- **Native full set** — categorical + sequential + diverging + status, OKLCH
- **Hybrid** — native categorical, keep viridis/turbo sequential
- **Keep d3/Mosaic defaults** — zero identity
- Portability: register a custom scheme in Plot (impossible — closed registry) vs renderer default + explicit ranges

## Decision Outcome

Chosen: native full set, carried in two layers.

1. **Renderer default, zero spec surface**: a spec that says nothing about colour renders Meridian in Brightfield and Plot defaults in vanilla Mosaic — the already-accepted deviation pattern (Brightfield's viridis-vs-turbo DEV-0003). Booked as a DEV entry.
2. **Portable pinning via explicit literals**: `colorDomain` + `colorRange` arrays, which vanilla Mosaic accepts today. `colorScheme: meridian` is permitted as Brightfield-local sugar, but the spec export path expands it to explicit ranges.

Palette design follows the computed method (Phase 1): 8 ordered categorical slots tuned to the warm surfaces — the ordering derived by enumerating for maximum adjacent CVD ΔE — validated by script in both modes against our own surfaces, with the validation output checked in as a CI gate. A dedicated `null_ink` token gives NULL values a light neutral that cannot impersonate a scheme value.

### Resolution (2026-07-16, Phase 1 complete)

The "Harbour" categorical set is approved: blue → gold → teal → red → violet → orange → plum → green, Maritime-hue blue pinned to slot 1; all validator gates pass in both modes, first four validate all-pairs at CVD ΔE 9.9. Two open calls were decided the other way from the initial lean:

- **Sequential default stays viridis.** The Maritime-anchored blue-240 ramp ships as an *opt-in* named scheme (`meridian`), not the default — a bare spec's continuous fills keep their scientific-colormap read.
- **Diverging pair is blue ↔ brick red** (not burnt orange) — the stronger conventional negative/positive signal, accepting that red does double duty with status/critical.

Values live in `meridian-design/src/{viz,scales,chrome}.rs`, gated by `tests/palette_gate.rs` (the Rust port of the validator); the canonical validator record and the reproducible generation pipeline are in `validation/`. The categorical default and mark default (slot-1 blue, replacing Tableau10 steel blue) remain renderer-default deviations to book as a DEV entry in Brightfield at Phase 4.

### Consequences

- Good, because the canvas carries the identity while portable specs stay byte-honest in vanilla Mosaic.
- Good, because `null_ink` closes the known NULL-renders-as-steel-blue bug as a side effect.
- Bad, because Brightfield must first implement `colorRange`/`colorDomain` consumption (currently parsed but ignored) — a prerequisite chore in Phase 4.

### Update (2026-09-29 — a categorical hue may mark a kind of data in chrome)

The Harbour set was decided for charts, and nothing said whether a hue may mark a kind of data outside a plot. The desktop's column header already tints a column's head with a categorical hue at an alpha of its own, and the website colours a domain by a rule of its own, so the two can spend the palette differently until one rule says when a hue may mark chrome.

`guidelines/colour.md` now states that rule ("A hue in chrome"): a hue marks a kind of data in chrome as a tint under its name, a bar on its edge or a marker beside it; it is not text ink; it is not spent on chrome that stands for no data. Which kind of data takes which hue is the consuming app's to name, and the design system names none.

The tint's strength is a token of `meridian-design`: `viz::CHROME_TINT_ALPHA_LIGHT` (`0x12`) and `viz::CHROME_TINT_ALPHA_DARK` (`0x1a`), with `viz::chrome_tint` applying the one for the mode. They are the values the desktop drew before the system named them, so its header repaints no differently. They are Rust constants beside the palette and are not emitted to `tokens.css`, because emitting them would change a stylesheet the web pins byte-for-byte.

The palette itself is unchanged: same slots, same order, same gate. `tests/palette_gate.rs` pins the alpha pair and the mode-to-alpha choice; `tests/chrome_gate.rs` holds text ink over each tint, for the eight hues in both modes, to the floors it holds it to over a bare surface.

### Update (2026-12-06 - ink for a knockout label on a deemphasised mark)

A bar chart with a selection held draws unselected bars deemphasised at Mosaic's default 0.2 opacity (`viz::DEEMPHASIS_ALPHA`). Drawing an in-bar label on a ghosted bar in `text.on_solid` (`#fcfcfb`) leaves it unreadable in light mode (1.17 to 1.34:1 across the Harbour set; 1.29:1 on slot-1 blue `#cae4f0`) and brighter than primary text in dark mode (13.29 to 14.71:1).

`semantic::Text::on_deemphasised` (`--m-text-on-deemphasised`) names the ink for a knockout label inside a deemphasised mark. Unlike `on_solid`, it is mode-dependent and anchored to `chrome::INK_*.ink_secondary` (warm grey step 11: `#605c58` in light, `#b7b2ae` in dark). Chart muted ink (`ink_muted`, step 9) falls under 3:1 in both modes (2.68:1 light, 2.63:1 dark); UI muted ink (`text.muted`, step 10) sits outside the Radix 11 to 12 text band and drops under 3:1 on sequential and diverging stops (2.85:1 light, 2.55:1 dark). Step 11 clears 4.5:1 across all eight Harbour categorical slots in both modes (4.82 to 5.51:1 light, 6.48 to 7.20:1 dark) and clears 3:1 across the sequential, diverging, and null inks, while staying quieter than `ink_primary` and dark `on_solid`.

`tests/chrome_gate.rs` gates `text.on_deemphasised` against both floors and asserts that `on_solid` (light) and `ink_muted` (both modes) fail the 3:1 floor; `emit::tokens_md` publishes the measured ratios beside the categorical table, and `tests/conformance.rs` pins `tokens.css` and `reference/tokens.md`.

### Update (2026-12-16 - semantic column shading for data grids)

The 2026-09-29 update left type-to-hue assignment to consuming apps, restricted chrome hues to non-text roles, and fixed one tint strength (`viz::CHROME_TINT_ALPHA_*`, ~7% light and ~10% dark) for column headers. Layered data-grid column shading needs coordinated cell inks, quieter full-column resting washes, active role overrides (source/filtered, preview/derived, invalid, sentinel), and inline distribution bar fills that clear AA contrast together in both modes without consumers hard-coding RGB values.

`semantic::ColumnShading` (`--m-column-shading-*`) now defines that vocabulary in `meridian-design`:

- **Storage-type hue assignment in data grids:** Numeric columns wear the `GREEN` scale, text and categorical columns wear the `BLUE` scale, and temporal columns wear Harbour violet (`CATEGORICAL_*[4]`), with each type keeping one consistent OKLCH hue family across its ink, resting wash, 2px header accent, and inline distribution bars. This narrows two limits from the 2026-09-29 update specifically for data-grid column shading: (1) `GREEN_*` steps distinguish numeric columns alongside `AMBER_*` (preview/sentinel) and `RED_*` (invalid) column roles rather than minting a seventh scale, while every `ColumnShading` token stays distinct from the exact reserved `viz::STATUS` literals (`STATUS.good`, `STATUS.warning`, `STATUS.serious`, `STATUS.critical`), and grid column context plus shape separate numeric columns from run-status marks; (2) Harbour slot 5 (violet) serves as the single semantic anchor for temporal columns without slots 1 to 4 because `scales.rs` carries no standalone violet ramp. Both 2026-09-29 limits still hold in full for multi-series charts and non-grid chrome.
- **Type-tinted cell ink:** `numeric_ink`, `text_ink`, `temporal_ink`, and `sentinel_ink` are a narrowed exception to "text wears neutral ink tokens", confined to data-grid cell values (including literal sentinel pills) so numeric values stored as text stand out beside numeric columns. Chrome labels, column names, headers, and controls still wear `text.*` neutral inks.
- **Full-column resting washes:** Full-column resting washes flatten at 4% in light mode and 6% in dark mode over `surfaces.raised` (stored opaque so `validate::contrast` measures the exact painted colour), quieter than `viz::CHROME_TINT_ALPHA_*` so tinting an entire vertical column of cells does not overpower the reading plane. `viz::chrome_tint` remains the tint strength for compact header bands.

`tests/chrome_gate.rs` holds every cell ink (`numeric_ink`, `text_ink`, `temporal_ink`, `sentinel_ink`), `text.primary`, and `text.secondary` to 4.5:1 across all column washes, `sentinel_fill`, `categorical_bar_fill`, and grid row states, holds active header bars and histogram outlines (`source_bar`, `preview_bar`, `numeric_bar_stroke`, `temporal_accent`) to 3:1, asserts that no slot reuses a reserved `viz::STATUS` literal, and checks OKLCH hue consistency within each type family. `emit::tokens_css` and `emit::tokens_md` publish the tokens and measured contrast ratios, pinned by `tests/conformance.rs`.

### Update (2026-12-20 - stage pills for Protocol steps)

A Protocol step may now carry an authored stage, from five canonical stages (acquire, shape, join, model, publish) or a name the author chooses, and Brightfield draws it as a pill carrying the stage word on its step list and graph. Every pill colour had to clear AA text contrast in both modes and come from this crate rather than be spelled in the consumer.

`semantic::StagePalette` (`--m-stage-<stage>-fg`, `-bg`, `-border`) now names one `StageInk` (word, fill, rule) per canonical stage plus `custom` for any other name:

- **Stage-to-hue assignment:** acquire on `MARITIME`, shape on Harbour violet (`CATEGORICAL_*[4]`, the anchor column shading already uses, since `scales.rs` has no violet ramp; a neutral grey would have collided with `custom`), join on `AMBER`, model on `GREEN`, publish on `BLUE`, custom on warm `GRAY`. Fill is step 3 and rule step 7 of each scale; the word is step 11, except light join at amber step 12 (step 11 is 4.16:1 on its fill). Violet's fill and rule are flattened over the raised plane at the strength that puts them at the lightness of the scales' step 3 and step 7.
- **This narrows the 2026-09-29 limits for stage pills only,** as the 2026-12-16 update did for grid columns: the design system, not the app, names which stage takes which hue, and amber and green mark a stage rather than a state. The pill always carries its word, so colour never identifies a stage alone, and no slot reuses an exact `viz::STATUS` literal.
- **Known weakness:** `MARITIME` and `BLUE` share a hue angle (about 241°), so acquire and publish pills differ in chroma and lightness only (word ΔE 4.5 light, 3.3 dark, against 6.6 or more for every other pair). The assignment is kept as specified; moving publish to another hue is a value change in `semantic.rs` that no consumer would need to follow.

`tests/chrome_gate.rs` holds every stage word to 4.5:1 on its own fill in both modes, keeps every slot opaque, distinct from the status literals and with six distinct fills, and checks hue consistency within each canonical stage. `emit::tokens_css` and `emit::tokens_md` publish the tokens and the measured ratios, pinned by `tests/conformance.rs`.

### Update (2026-12-23 - colour names a column's kind)

The 2026-12-16 update gave each storage type a hue inside the data grid. The owner has since approved a wider rule for the apps: colour names a column's kind wherever the column appears, and there are four kinds, number, words, date and time, and place.

- **The light values are approved as given;** `guidelines/colour.md` lists them. Words' bar darkens from `#5da9dc`, which had too little contrast on the sheet, to `#3f93cb`. Place is new.
- **The dark values are chosen here.** Text keeps the dark scales' step 11 and place joins them at the same lightness. Bars keep light's hue angles inside the dark lightness band, with number and date lower than words and place so that red-green colour-blind readers separate them by lightness as well as hue.
- **The bars are a palette of their own** (`viz::KIND_LIGHT`, `viz::KIND_DARK`), held over every pair to the categorical floors: worst pair 16.3 in light and 15.3 in dark for full colour vision, 11.6 and 10.7 under simulated colour blindness. Harbour's order means series, and its first four are not these four.
- **Each kind's glyph, bars and header rule are now one colour at full strength,** and the rule is 3px, in place of the 2px the 2026-12-16 update gave it. The pale fills stay only as `categorical_bar_fill`, for a bar with a label drawn over it.
- **Light's number bar is `STATUS.good`'s green.** The 2026-12-16 rule that no column slot reuses a status literal narrows by that one value, named in the gate.
- **The kind's text colour reaches the column's name** as well as its cells. The 2026-12-16 limit to cell values no longer holds.
- **The grid's states moved a step where they sat too close to a wash:** previewed to amber step 3, the missing-value pill to amber step 4 and a failing cell to red step 4. The gate measures each state against all four washes and against each other.
- **Stage pills are on their way out.** Stages are to be shown by word and glyph with no hue. `StagePalette` stays until its consumer stops reading it.

Which kind a column is remains the host's to decide. The chart palettes, their order and their gate are unchanged.

### Update (2027-01-01 - muted text left step 10)

UI muted ink (`text.muted`) is no longer grey step 10; it is a mix of steps 10 and 11 (ADR 0007's update of the same date). The 2.85:1 and 2.55:1 given above for it on a deemphasised mark describe the old ink.

- **Narrows:** the reason `text.on_deemphasised` does not take muted. The new muted ink clears 3:1 on every deemphasised mark (lowest 3.98:1 in light and 3.79:1 in dark, both on a sequential stop), but falls to 4.33:1 on a categorical slot in light, under the 4.5:1 that ink is held to there.
- **Still stands:** `text.on_deemphasised` stays on step 11, and chart muted ink (`ink_muted`) still falls under 3:1. No value here changes.

### Update (2027-01-02 - place column moves from rose to warm terracotta)

Side-by-side place columns in real datasets made the rose hue dominate the data grid. Place moves to warm terracotta in both modes (`guidelines/colour.md`): light `#803922` ink, `#923719` bar and header rule, `#f8f4f2` wash (4% of the bar over `surfaces.raised`); dark `#fd9e84` ink, `#e04e24` bar and header rule, `#221714` wash (6% of the bar over `surfaces.raised`).

- **Narrows:** the 2026-12-23 place values and worst-pair colour-blind distances (`viz::KIND_LIGHT` and `viz::KIND_DARK` now sit at 16.3 and 15.3 for full colour vision, and 9.3 and 8.3 under simulated colour blindness, still above the 15.0 and 8.0 floors). Light's place wash now derives from `KIND_LIGHT.place.flattened_over(0.04, surfaces.raised)`, matching the other three kinds.
- **Still stands:** the four-kind model, the other three kinds' tokens, all contrast and separation gates (`tests/palette_gate.rs` and `tests/chrome_gate.rs`), and the chart palettes.
