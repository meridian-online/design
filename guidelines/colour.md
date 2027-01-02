# Colour

Colour is assigned by the job it does and computed rather than picked by taste ([ADR 0006](../decisions/0006-viz-palette-native-mosaic-portable.md), [ADR 0007](../decisions/0007-semantic-colours-radix-generator.md)). In the apps, colour means one of three things: **a column's kind, a status, or a chart's own marks.** Interactive Cobalt is the one other hue, reserved for controls you can act on or select ([identity.md](identity.md)).

## The four jobs of a chart palette

- **Categorical (identity):** the Harbour 8 (blue, gold, teal, red, violet, orange, plum, green). **The order is a colour-blind safety mechanism**, derived by exhaustive search over CVD-simulated ΔE: assign slots in fixed order, never re-sort, and never cycle a 9th hue. Fold a 9th series into "Other", facet the chart, or use direct labels.
- **Sequential (magnitude):** the default stays **viridis** (chosen for scientific colour-map familiarity; ADR 0006). The Maritime-anchored `meridian` ramp is an opt-in named scheme. Use one hue from light to dark; never use rainbow scales.
- **Diverging (polarity):** Maritime blue to brick red with a warm-neutral midpoint so zero reads as neutral. Keep equal steps per arm and never place a hue at the midpoint.
- **Status (state):** good, warning, serious, and critical, fixed across modes and **reserved**. Never reuse status colours as series colours, and never communicate status by colour alone (always pair an icon and label). Exact `viz::STATUS` literals are never reused in `semantic::StagePalette`, nor in `semantic::ColumnShading`, with one approved exception: light mode's number bar shares the good status green (see [Colour names a column's kind](#colour-names-a-columns-kind)). Warning fills take dark text under the bright-scale rule.

## Hard rules

- **All-pairs cap:** only the first four Harbour slots validate all-pairs (scatter plots, choropleths, small multiples). Past four series, fold, facet, or label directly.
- **Relief rule:** light-mode gold and teal sit below 3:1 on pure white (`#ffffff`) and are permitted only with visible direct labels or a table view; orange (`#dd7b2b`) clears 3:1 (`3.02:1`) on pure white.
- **Cobalt vs Harbour series 1 separation:** interactive Cobalt (`#2563eb` light, `#60a5fa` dark) stays perceptually distinct from Harbour series 1 (`#0083c4` / `#0b89c8`) under normal vision (`dE >= 10.0`) and red-green CVD (`>= 8.0`). Dark Cobalt solids pair with `#091426` (`--m-accent-fg`), decoupled from light `--m-text-on-solid` used by dark danger, success, and info solids.
- **Map backdrops:** cartographic surfaces read `--m-map-ocean` (`#f8fafd` / `#12151c`), `--m-map-land` (`#e6ebf2` / `#242934`), and `--m-map-stroke` (`#ffffff` / `#12151c`) rather than neutral UI greys.
- **`null_ink` (`#dcdad8` / `#32302f`):** NULL renders as a warm grey below the series chroma floor so it can never impersonate data. Any new mark family with NULL semantics must use it.
- **Colour follows the entity, never its rank.** Filtering that changes the series count must not repaint surviving series.
- **Text wears ink tokens, never series colour**, with two exceptions below: a column's name and cell values in its kind's text colour, and stage pill words in `semantic::StagePalette`.
- **Text a reader needs clears 4.5:1, and muted is the quietest that does.** Primary, secondary, and muted (`--m-text-muted`) are all held to 4.5:1 on every working surface, floating rail, overlay, row state, and hue tint. Captions, counts, ages, and details take muted.
- **Placeholder ink is for hints inside empty controls only.** `--m-text-placeholder` is held to 3:1 only, so a row count or any other required text never wears it.
- **Knockout labels follow the mark's state.** A label knocked out of a solid chart mark takes `text.on_solid` (`--m-text-on-solid`). A label knocked out of a deemphasised (ghosted) mark takes `text.on_deemphasised` (`--m-text-on-deemphasised`, chrome's secondary ink in each mode), because a mark blended at 20% opacity takes on the chart surface's luminance, making `on_solid` unreadable in light mode and overly loud in dark mode.

## Colour names a column's kind

Four kinds cover typed columns, and a column wears its kind's colours wherever it appears: the grid, a column list, a chart shelf, a query, a filter, or a type reference page.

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

- **Words covers** booleans, UUIDs, and enums. Nested and binary columns have no kind and stay neutral.
- **The host decides a column's kind;** this system decides what that kind looks like.
- **Colour is never the only sign.** A glyph always sits beside the name. Colour shows the kind and the glyph shows the specific type, so two columns of one kind may carry different glyphs. Text colours cannot stand alone: in light mode, words sits 2.5 ΔE from date and time for a red-green colour-blind reader, below the 8 ΔE floor required of a palette.
- **The four bars validate over every pair** in both modes to the categorical palette floors, because all four stand side by side in one grid (`tests/palette_gate.rs`).
- **Nothing else borrows a kind's colour.** A shelf's channel names and a Protocol's stages are words and glyphs with no hue. Light mode's number bar shares the good status green by explicit exception: a bar sits under its column's glyph and name, while a status always carries its own icon and word.

### The grid's own states

Grid states report what is happening to a column or value, so they count as status and replace or sit over the kind's wash:

| State | Drawn as | Token |
|---|---|---|
| Filtered, or used by an open form | A wash down the column and a bar over it | `source-wash`, `source-bar` |
| Previewed | A wash down the column and a bar over it | `preview-wash`, `preview-bar` |
| Missing value, such as `NA` | A pill around the token | `sentinel-fill`, `sentinel-ink` |
| Fails its type check | A fill in the single cell | `invalid-wash` |

`tests/chrome_gate.rs` holds each state at least 3.5 OKLab distance from all four kind washes and from a bare sheet, 2.5 for a red-green colour-blind reader, and 3.5 from each other. A filtered column uses blue step 4 in light mode (step 3 in dark), a previewed column uses amber step 3, the missing-value pill uses amber step 5 in light mode (step 4 in dark), and a failing cell uses red step 4, because one step lower sits too close to a wash or an adjacent grid state.

### The tokens behind it

`semantic::ColumnShading` (`--m-column-shading-*`, [ADR 0006](../decisions/0006-viz-palette-native-mosaic-portable.md)) holds both kind colours and grid states. `ColumnShading::kind` returns one kind's text, bar, and wash. The token names `numeric`, `text`, and `temporal` predate the kind names and map to number, words, and date and time.

- **One colour for glyph, bars, and header rule.** The header rule is 3px (`*-accent`, and `*-bar-fill`, which reads it). Each clears 3:1 on both a bare sheet and the kind's wash.
- **Labelled bars use the pale fill.** A bar with a label drawn over it takes `--m-column-shading-categorical-bar-fill` so primary and secondary text stay above 4.5:1. Unlabelled bars take their kind's bar colour.
- **Washes are opaque and quiet:** about 4% of the hue in light mode and 6% in dark mode over the sheet. A wash marks where a column runs; the glyph, name, and header rule identify its kind.

## A hue in chrome

Typed columns in the apps take their kind's colours above. For anything else that stands for data, such as a domain band on a web page, a categorical hue may mark it in chrome. That spends the categorical job in chrome rather than adding a fifth job, and takes one of three forms:

- **A tint under its name:** the hue at `viz::CHROME_TINT_ALPHA_LIGHT` in light mode and `viz::CHROME_TINT_ALPHA_DARK` in dark mode (`viz::chrome_tint` selects for the mode), with the name in a text ink token on top.
- **A bar on its edge:** the hue at full strength along one edge of the element.
- **A marker beside it:** a dot or pip next to the name.

Three limits bind chrome hues:

- **Never use a chrome hue as text ink.** Names, glyphs, and figures on a tinted header wear `text.*` tokens, just as on a bare surface. `tests/chrome_gate.rs` holds text ink over each of the eight hues in both modes to the same floors as bare surfaces.
- **Never spend a categorical hue on non-data chrome.** Frames, toolbars, dividers, menus, and buttons take no categorical hue. Interactive controls use Cobalt ([identity.md](identity.md)).
- **The hard rules above still bind general chrome.** Outside `ColumnShading` and `StagePalette` tokens, slots follow their fixed order, the relief rule applies to bars and markers in gold, teal, or orange (the adjacent name acts as the direct label), and status colours are never borrowed to mark a data category.

**Outside `ColumnShading` and `StagePalette` tokens, the consuming app owns the mapping from data category to hue slot.** The design system supplies the palette, the tint strength, and these limits; the app decides which data category takes which slot and changes that assignment without touching tokens here.

## Stage pills

**Deprecated for new work.** In the apps, stages are now shown by word and glyph with no hue, so new surfaces must not adopt these tokens. `semantic::StagePalette` stays while existing consumers still read it.

A Protocol step may carry an authored stage drawn as a pill with its word. `semantic::StagePalette` (`--m-stage-<stage>-fg`, `-bg`, `-border`, ADR 0006, 2026-12-20 update) provides a word, fill, and 1px rule per pill:

- **One hue family per canonical stage:** acquire takes Cobalt, shape takes Harbour violet (`CATEGORICAL_*[4]`, matching temporal columns), join takes amber, model takes green, and publish takes blue. Fills use step 3 and rules step 7; words use step 11, except light join at amber step 12 because step 11 falls below 4.5:1 on its fill.
- **Any other stage name takes `custom`**, cool-neutral slate grey. `StagePalette::for_stage` matches case-insensitively and returns `custom` for unrecognised names so authored stages never go unpainted or borrow a canonical hue.
- **The word carries identity; colour assists.** Every stage pill displays its word and never reduces to a bare coloured dot beside a status mark. Amber and green mark stages here rather than status, and no slot reuses an exact `viz::STATUS` literal.
- **Acquire and publish are both blue.** Cobalt (`#2563eb` / `#60a5fa`) and blue (`#1479b0` / `#78c3f7`) sit in the same hue neighbourhood, so the stage word separates them.

`tests/chrome_gate.rs` holds every stage word to 4.5:1 on its fill in both modes, keeps every slot opaque and off status literals, keeps the six fills distinct, and verifies that each canonical stage's word, fill, and rule stay within one hue family.

## The gate

Every palette change must pass `meridian-design/tests/palette_gate.rs` (the Rust port of the colour validator: lightness band, chroma floor, adjacent CVD ΔE >= 8, normal-vision floor >= 15, first-four all-pairs, ordinal bounds, and contrast). Regenerate values with the [validation/](../validation/) pipeline, which also holds the canonical validator record and approval gallery.

## Mosaic portability

Meridian palettes are **renderer defaults** with zero spec surface. Any spec that must pin colours portably carries explicit `colorDomain` and `colorRange` literals, never the name `meridian`, which vanilla Mosaic rejects because Observable Plot's scheme registry is closed. Brightfield's export path expands `colorScheme: meridian` into explicit stops automatically.
