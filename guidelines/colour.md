# Colour

Colour is assigned by the job it does, and the colour part is computable — so it is computed (ADRs 0006/0007). No palette ships on taste.

## The four jobs

- **Categorical (identity)** — the Harbour 8: blue, gold, teal, red, violet, orange, plum, green. **The order is a colourblind-safety mechanism** (derived by exhaustive search over CVD-simulated ΔE) — assign slots in fixed order, never re-sort, never cycle a 9th hue. A 9th series folds into "Other", facets, or gets direct labels.
- **Sequential (magnitude)** — default stays **viridis** (scientific-colormap familiarity; Hugh's call). The Maritime-anchored `meridian` ramp is an opt-in named scheme. One hue, light→dark; never rainbow.
- **Diverging (polarity)** — Maritime blue ↔ brick red with a warm-neutral midpoint, so "nothing" reads as nothing. Equal steps per arm; never a hue at the midpoint.
- **Status (state)** — good/warning/serious/critical, fixed across modes, **reserved**: never reused as series colours, never colour-alone (always icon + label), and exact `viz::STATUS` literals are never reused in `semantic::ColumnShading` or `semantic::StagePalette`. Warning takes dark text (bright-scale rule).

## Hard rules

- **All-pairs cap**: only the first four Harbour slots validate all-pairs (scatter, choropleth, small multiples). Past four: fold, facet, or label.
- **Relief rule**: light-mode gold/teal/orange sit below 3:1 on the surface — legal only with visible direct labels or a table view.
- **`null_ink`** (`#dcdad8` / `#32302f`): NULL renders as a warm grey below the series chroma floor — it can never impersonate data. Any new mark family with NULL semantics must use it.
- **Colour follows the entity, never its rank.** Filtering that changes the series count must not repaint survivors.
- **Text wears ink tokens, never series colour** (with two narrowed exceptions, documented below: data-grid cell values in `semantic::ColumnShading` and stage pill words in `semantic::StagePalette`).
- **Knockout labels follow the mark's state.** A label knocked out of a solid chart mark takes `text.on_solid` (`--m-text-on-solid`). A label knocked out of a deemphasised (ghosted) mark takes `text.on_deemphasised` (`--m-text-on-deemphasised`, warm grey step 11 in each mode), because a mark blended at 20% opacity takes on the chart surface's luminance, making `on_solid` unreadable in light mode and overly loud in dark mode.

## A hue in chrome

A categorical hue may mark a kind of data in chrome: the head of a column, the band a field's name sits in. That is the categorical job spent on chrome, not a fifth job, and it takes one of three forms:

- **a tint under its name**: the hue at `viz::CHROME_TINT_ALPHA_LIGHT` in light and `viz::CHROME_TINT_ALPHA_DARK` in dark (`viz::chrome_tint` applies the one for the mode), with the name in a text ink token on top of it;
- **a bar on its edge**: the hue at full strength on one edge of the thing it marks;
- **a marker beside it**: a dot or a pip next to the name.

Three limits bind it:

- **It is not text ink.** The name, the glyphs and the figures on a tinted header wear `text.*` tokens, as they do on a bare one; `tests/chrome_gate.rs` holds the ink over each of the eight hues, in both modes, to the floors it holds it to over a bare surface.
- **It is not spent on chrome that stands for no data.** A frame, a toolbar, a divider, a menu and a button take no categorical hue. A control's own accent is Maritime (`guidelines/identity.md`), and that job is not this one.
- **The hard rules above still bind general chrome.** Outside data-grid `ColumnShading` and Protocol `StagePalette` tokens (below), slots go in their fixed order, the relief rule holds for a bar or a marker in gold, teal or orange (the name beside it is its direct label), and a status colour is not borrowed to mark a kind of data.

**Outside data-grid `ColumnShading` and Protocol `StagePalette` tokens, which kind of data takes which hue is the consuming app's to name, not the design system's.** The system supplies the palette, the tint's strength and this rule. The app decides which of its kinds of data takes which slot and paints it where its own band is built; changing that assignment is the app's change and touches no token here.

## Column shading in data grids

Data grids carry a dedicated semantic token group, `semantic::ColumnShading` (`--m-column-shading-*`, ADR 0006, 2026-12-16 update), for layered column shading and inline distribution bars:

- **One hue family per storage type:** green (`GREEN_*`) for numeric, blue (`BLUE_*`) for text/categorical, and Harbour slot 5 violet (`CATEGORICAL_*[4]`, used as a single semantic anchor because `scales.rs` carries no violet ramp) for temporal across cell ink, resting column wash, 2px header accent, and inline distribution bars. Preview/sentinel roles use `AMBER_*` and invalid cells use `RED_*`. No `ColumnShading` slot reuses an exact reserved `viz::STATUS` literal, and `tests/chrome_gate.rs` gates both that constraint and OKLCH hue consistency within each family.
- **Type-tinted cell values only:** `numeric_ink`, `text_ink`, `temporal_ink`, and `sentinel_ink` apply to grid cell values (never column headers, chrome labels, or controls, which keep `text.*`). All four inks plus `text.primary` and `text.secondary` clear 4.5:1 across every column wash, `sentinel_fill`, `categorical_bar_fill`, and grid row state in both modes.
- **Quieter full-column washes and bar outlines:** resting column washes flatten at 4% light / 6% dark over `surfaces.raised` (opaque), quieter than `viz::CHROME_TINT_ALPHA_*` so vertical column tints stay calm under dense cell text. Active role washes (`source_wash`, `preview_wash`, `invalid_wash`) override resting washes cleanly. Numeric step-histograms outline with `numeric_bar_stroke`, and temporal mini-histograms render borderless or outline with `temporal_accent` (both cleared to 3:1 on `surfaces.raised`).

## Stage pills

A Protocol step may carry an authored stage, and the stage is drawn as a pill carrying its word. `semantic::StagePalette` (`--m-stage-<stage>-fg`, `-bg`, `-border`, ADR 0006, 2026-12-20 update) gives each pill a word, a fill and a 1px rule:

- **One hue family per canonical stage:** acquire takes Maritime, shape takes Harbour violet (`CATEGORICAL_*[4]`, as temporal columns do), join takes amber, model takes green and publish takes blue. Fills are step 3 and rules step 7; words are step 11, except light join, which takes amber step 12 because step 11 sits at 4.16:1 on its fill.
- **A stage outside the five takes `custom`,** warm grey. `StagePalette::for_stage` matches a stage word without regard to case and returns `custom` for any other name, so an authored stage is never unpainted and never borrows a canonical hue.
- **The word is the identity, the colour is a help.** A pill always carries its stage word, and a stage pill is never a bare coloured dot beside a status mark. Amber and green here mark a stage, not a state; no slot reuses an exact `viz::STATUS` literal.
- **Acquire and publish are close.** Maritime and blue share a hue angle (about 241° in OKLCH), so their pills differ in chroma and lightness only. The word separates them; nothing else should be asked to.

`tests/chrome_gate.rs` holds every stage word to 4.5:1 on its own fill in both modes, keeps every slot opaque and off the status literals, keeps the six fills distinct, and checks that each canonical stage's word, fill and rule stay within one hue family.

## The gate

Every palette change must re-clear `meridian-design/tests/palette_gate.rs` (the Rust port of the method's validator: lightness band, chroma floor, adjacent CVD ΔE ≥ 8, normal-vision floor ≥ 15, first-4 all-pairs, ordinal bounds, contrast). Regenerate values with the `validation/` pipeline; the canonical validator record and the approval gallery live there too.

## Mosaic portability

Meridian palettes are **renderer defaults** (zero spec surface; booked as a DEV entry). A spec that must pin colours portably carries explicit `colorDomain` + `colorRange` literals — never the name `meridian`, which vanilla Mosaic rejects (Observable Plot's scheme registry is closed). Brightfield's export path expands `colorScheme: meridian` into explicit stops automatically.
