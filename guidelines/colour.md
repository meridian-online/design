# Colour

Colour is assigned by the job it does, and the colour part is computable, so it is computed (ADRs 0006/0007). No palette ships on taste.

In the apps a colour means one of three things: **a column's kind, a status, or a chart's own marks.** The blue of selection and the filled button is the one other hue, and it means "you can act on this" (`identity.md`).

## The four jobs of a chart palette

- **Categorical (identity)** — the Harbour 8: blue, gold, teal, red, violet, orange, plum, green. **The order is a colourblind-safety mechanism** (derived by exhaustive search over CVD-simulated ΔE) — assign slots in fixed order, never re-sort, never cycle a 9th hue. A 9th series folds into "Other", facets, or gets direct labels.
- **Sequential (magnitude)** — default stays **viridis** (scientific-colormap familiarity; Hugh's call). The Maritime-anchored `meridian` ramp is an opt-in named scheme. One hue, light→dark; never rainbow.
- **Diverging (polarity)** — Maritime blue ↔ brick red with a warm-neutral midpoint, so "nothing" reads as nothing. Equal steps per arm; never a hue at the midpoint.
- **Status (state)** — good/warning/serious/critical, fixed across modes, **reserved**: never reused as series colours, never colour-alone (always icon + label), and exact `viz::STATUS` literals are never reused in `semantic::StagePalette`, nor in `semantic::ColumnShading` with one approved exception: light's number bar is the good status's green (see "Colour names a column's kind"). Warning takes dark text (bright-scale rule).

## Hard rules

- **All-pairs cap**: only the first four Harbour slots validate all-pairs (scatter, choropleth, small multiples). Past four: fold, facet, or label.
- **Relief rule**: light-mode gold and teal sit below 3:1 on pure white (`#ffffff`) and are legal only with visible direct labels or a table view; orange (`#dd7b2b`) clears 3:1 (`3.02:1`) on pure white.
- **Cobalt vs Harbour series 1 separation**: interactive Cobalt (`#2563eb` light, `#60a5fa` dark) stays perceptually distinct from Harbour series 1 (`#0083c4` / `#0b89c8`) under normal vision (`dE >= 10.0`) and red-green CVD (`>= 8.0`). Dark Cobalt solids pair with `#091426` (`--m-accent-fg`), decoupled from light `--m-text-on-solid` used by dark danger, success, and info solids.
- **Map backdrops**: cartographic surfaces read `--m-map-ocean` (`#f8fafd` / `#12151c`), `--m-map-land` (`#e6ebf2` / `#242934`), and `--m-map-stroke` (`#ffffff` / `#12151c`) rather than neutral UI greys.
- **`null_ink`** (`#dcdad8` / `#32302f`): NULL renders as a warm grey below the series chroma floor — it can never impersonate data. Any new mark family with NULL semantics must use it.
- **Colour follows the entity, never its rank.** Filtering that changes the series count must not repaint survivors.
- **Text wears ink tokens, never series colour** (with two exceptions, both below: a column's name and cell values in its kind's text colour, and stage pill words in `semantic::StagePalette`).
- **Text a reader needs clears 4.5:1, and muted is the quietest that does.** Primary, secondary and muted (`--m-text-muted`) are all held to 4.5:1 on every working surface, floating rail, overlay, row state and hue tint. Captions, counts, ages and details take muted.
- **The placeholder ink is for hints inside empty controls, and nothing else.** `--m-text-placeholder` is held to 3:1 only, so a row count or any other text a reader needs never wears it.
- **Knockout labels follow the mark's state.** A label knocked out of a solid chart mark takes `text.on_solid` (`--m-text-on-solid`). A label knocked out of a deemphasised (ghosted) mark takes `text.on_deemphasised` (`--m-text-on-deemphasised`, chrome's secondary ink in each mode), because a mark blended at 20% opacity takes on the chart surface's luminance, making `on_solid` unreadable in light mode and overly loud in dark mode.

## Colour names a column's kind

There are four kinds, and a column wears its kind's colours wherever it appears: the grid, a column list, a chart's shelf, a query, a filter, a website page about its type.

| Kind | Mode | Name and values | Glyph, bars and header rule | Wash |
|---|---|---|---|---|
| Number | light | `#106337` | `#218a45` | `#f6faf8` |
| | dark | `#6fd087` | `#219047` | `#181e1a` |
| Words | light | `#075985` | `#3f93cb` | `#f6fafc` |
| | dark | `#78c3f7` | `#4a9cd4` | `#17202a` |
| Date and time | light | `#514490` | `#6a55b8` | `#f9f8fc` |
| | dark | `#b7afde` | `#7c63d6` | `#1d1f2b` |
| Place | light | `#803922` | `#923719` | `#fbf7f6` |
| | dark | `#fd9e84` | `#e04e24` | `#231a18` |

- **Words covers** true or false, UUIDs and enums. A nested or binary column has no kind and stays neutral.
- **The host decides a column's kind;** this system decides what the kind looks like.
- **Colour is never the only sign.** A glyph always sits beside the name. The colour is the kind and the glyph is the type, so two columns of one kind may carry different glyphs. The text colours cannot stand alone: words sits 2.5 from date in light for a red-green colour-blind reader, under the 8 a palette needs.
- **The four bars validate over every pair,** in both modes, to the floors the categorical set is held to, because all four stand side by side in one grid (`tests/palette_gate.rs`).
- **Nothing else borrows a kind's colour.** A shelf's channel names and a Protocol's stages are words and glyphs with no hue. Light's number bar is the same green as the good status, approved as such: a bar stands under its column's glyph and name, and a status always carries its own icon and word.

### The grid's own states

These say what is happening to a column or a value, so they count as status and replace or sit on the kind's wash:

| State | Drawn as | Token |
|---|---|---|
| Filtered, or used by an open form | a wash down the column and a bar over it | `source-wash`, `source-bar` |
| Previewed | a wash down the column and a bar over it | `preview-wash`, `preview-bar` |
| Missing value, such as `NA` | a pill round the token | `sentinel-fill`, `sentinel-ink` |
| Fails its type's check | a fill in the one cell | `invalid-wash` |

`tests/chrome_gate.rs` holds each at least 3.5 (OKLab distance) from all four washes and from a bare sheet, 2.5 for a red-green colour-blind reader, and 3.5 from each other. A filtered column is blue step 4 in light (step 3 in dark), a previewed column is amber step 3, the missing-value pill is amber step 5 in light (step 4 in dark), and a failing cell is red step 4, because one step lower each sat too close to a wash or to an adjacent grid state.

### The tokens behind it

`semantic::ColumnShading` (`--m-column-shading-*`, ADR 0006) holds the kinds' colours and the grid's states. `ColumnShading::kind` hands back one kind's text, bar and wash. The token names `numeric`, `text` and `temporal` are older than the kinds and mean number, words, and date and time.

- **A kind's glyph, bars and header rule are one colour**, and the rule is 3px (`*-accent`, and `*-bar-fill` which reads it). They clear 3:1 on a sheet and on the kind's wash.
- **A bar with a label drawn over it takes `--m-column-shading-categorical-bar-fill`,** which is paler, so primary and secondary text stay above 4.5:1. A bar with no text over it takes the kind's own.
- **Washes are opaque and very quiet:** about 4% of the hue in light and 6% in dark, over the sheet. A wash tells a reader where a column runs. It is not enough to tell its kind, and the glyph, the name and the header rule do that.

## A hue in chrome

A column in the apps takes its kind's colours, above. This section is for anything else that stands for data: a categorical hue may mark it in chrome, such as the band a website page gives a domain. That is the categorical job spent on chrome, not a fifth job, and it takes one of three forms:

- **a tint under its name**: the hue at `viz::CHROME_TINT_ALPHA_LIGHT` in light and `viz::CHROME_TINT_ALPHA_DARK` in dark (`viz::chrome_tint` applies the one for the mode), with the name in a text ink token on top of it;
- **a bar on its edge**: the hue at full strength on one edge of the thing it marks;
- **a marker beside it**: a dot or a pip next to the name.

Three limits bind it:

- **It is not text ink.** The name, the glyphs and the figures on a tinted header wear `text.*` tokens, as they do on a bare one; `tests/chrome_gate.rs` holds the ink over each of the eight hues, in both modes, to the floors it holds it to over a bare surface.
- **It is not spent on chrome that stands for no data.** A frame, a toolbar, a divider, a menu and a button take no categorical hue. A control's own accent is Cobalt (`guidelines/identity.md`), and that job is not this one.
- **The hard rules above still bind general chrome.** Outside `ColumnShading` and `StagePalette` tokens, slots go in their fixed order, the relief rule holds for a bar or a marker in gold, teal or orange (the name beside it is its direct label), and a status colour is not borrowed to mark a kind of data.

**Outside `ColumnShading` and `StagePalette` tokens, which kind of data takes which hue is the consuming app's to name, not the design system's.** The system supplies the palette, the tint's strength and this rule. The app decides which of its kinds of data takes which slot and paints it where its own band is built; changing that assignment is the app's change and touches no token here.

## Stage pills

**On their way out.** In the apps a stage is shown by its word and glyph with no hue, so new work does not take these tokens. They stay while a consumer still reads them.

A Protocol step may carry an authored stage, and the stage is drawn as a pill carrying its word. `semantic::StagePalette` (`--m-stage-<stage>-fg`, `-bg`, `-border`, ADR 0006, 2026-12-20 update) gives each pill a word, a fill and a 1px rule:

- **One hue family per canonical stage:** acquire takes Cobalt, shape takes Harbour violet (`CATEGORICAL_*[4]`, as temporal columns do), join takes amber, model takes green and publish takes blue. Fills are step 3 and rules step 7; words are step 11, except light join, which takes amber step 12 because step 11 sits below the text floor on its fill.
- **A stage outside the five takes `custom`,** cool-neutral slate grey. `StagePalette::for_stage` matches a stage word without regard to case and returns `custom` for any other name, so an authored stage is never unpainted and never borrows a canonical hue.
- **The word is the identity, the colour is a help.** A pill always carries its stage word, and a stage pill is never a bare coloured dot beside a status mark. Amber and green here mark a stage, not a state; no slot reuses an exact `viz::STATUS` literal.
- **Acquire and publish are both blue.** Cobalt (`#2563eb` / `#60a5fa`) and blue (`#1479b0` / `#78c3f7`) sit in the same hue neighbourhood, so the word separates them; nothing else should be asked to.

`tests/chrome_gate.rs` holds every stage word to 4.5:1 on its own fill in both modes, keeps every slot opaque and off the status literals, keeps the six fills distinct, and checks that each canonical stage's word, fill and rule stay within one hue family.

## The gate

Every palette change must re-clear `meridian-design/tests/palette_gate.rs` (the Rust port of the method's validator: lightness band, chroma floor, adjacent CVD ΔE ≥ 8, normal-vision floor ≥ 15, first-4 all-pairs, ordinal bounds, contrast). Regenerate values with the `validation/` pipeline; the canonical validator record and the approval gallery live there too.

## Mosaic portability

Meridian palettes are **renderer defaults** (zero spec surface; booked as a DEV entry). A spec that must pin colours portably carries explicit `colorDomain` + `colorRange` literals — never the name `meridian`, which vanilla Mosaic rejects (Observable Plot's scheme registry is closed). Brightfield's export path expands `colorScheme: meridian` into explicit stops automatically.
