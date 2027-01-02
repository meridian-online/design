# Roadmap

## Phase 0 — Scaffold ✅ (2026-07-16)

Repo skeleton, the first ten ADRs (0001–0010), `meridian-design` crate skeleton (type shapes, brand constant, emitter stubs), CI. Later phases filled the skeleton in; ADR 0011 followed on 2026-07-20.

## Phase 1 — Palette design ✅ (2026-07-16)

Shipped: 12-step neutral/accent/semantic scales generated from Meridian seeds (Maritime + true hue-70 warm cream); the approved "Harbour" 8-slot categorical set (ordering by exhaustive joint-mode CVD search; first four validate all-pairs); the Meridian blue-240 sequential ramp as an **opt-in** named scheme (default stays viridis — Hugh's call); diverging blue ↔ brick red; status palette; `null_ink`; the chart ink table. All values in `meridian-design`, gated by `tests/palette_gate.rs`; canonical validator record + reproducible pipeline + review gallery in `validation/`.

## Phase 2 — Font gate ✅ (2026-07-16 — FAILED for Geist, fallback adopted)

The 11px `tnum` side-by-side ran in a real Brightfield window (branch `design/0002-font-gate`); Hugh's eyeball: Inter reads better. **Inter + JetBrains Mono adopted** (ADR 0005 resolution; evidence in `validation/`). JetBrains Mono requires `CALT_OFF` (ligatures off) on data surfaces.

## Phase 3 — Web adoption ✅ (2026-07-17, web PR #44 → prod)

Shipped: the generated tokens block lives marker-delimited in web `app/global.css`, byte-pinned to this repo's snapshot by web `scripts/check-tokens.mjs`; `--chart-1..5` reference the Harbour slots (dormant until the site's first chart — zero consumers today, by check); Inter self-hosted from upstream rsms 4.1 builds, Geist dropped, Anybody display-only; `@utility ui-numeric` (tabular figures + slashed zero, table scope). Icons had already shipped independently (web #42 — see ADR 0009 update). Web follow-ups noted on the PR: apply `ui-numeric` to the dataset explorer; map shadcn semantic tokens onto `--m-*`.

## Phase 4 — Brightfield adoption ✅ (2026-07-17, brightfield #62 + #63)

- **PR A — overlay** (PNGs byte-identical): apply the emitted `ThemeConfig` pair; UI/editor fonts via config; tokenise GPUI-only overlay colours (brush, focus ring, slider); collapse duplicated `rgba` helpers.
- **PR B — ink** (one sanctioned re-baseline behind a before/after gallery): chart background/axis/grid/legend/label ink, categorical palette, Meridian sequential default (booked as a DEV entry), `null_ink`, Geist chart-font bytes.
- Folded chore: implement `colorRange`/`colorDomain` consumption; teach `serialise_spec` to expand `colorScheme: meridian` to explicit ranges on export.

## Phase 5 — Guidelines ✅ (2026-07-17)

Six citable pages shipped in `guidelines/`: identity, density, speed budgets, colour, typography, icons — each distilled from the ADRs and the shipped phases, with evidence links. The roadmap is complete; the system is live on web and desktop.

## Standing

The Masonry/Xilem watch is **retired** (ADR 0003 update, 2026-07-20): Brightfield committed to egui and paid the migration cost, so reopening Linebender is a new decision rather than a standing assumption. The framework-neutral crate shape is kept on its own merits.

## Phase 6 — Desktop components ✅

Brightfield's move off GPUI left no host widget library to defer to, so an inventoried set of egui components (`meridian-egui/INVENTORY.md`) and the egui adapter landed here as a second crate, `meridian-egui`, alongside the geometry/state token layer they consume (ADR 0011). The token crate's contract is unchanged.

With the desktop app on egui, the gpui-component `ThemeConfig` emitter that Phase 4 introduced has been **retired** — it had no remaining consumer once the shell cut over. `tokens.css` for the web is the crate's only *consumer* artefact (pinned by `tests/conformance.rs`); the desktop is themed through `meridian-egui`. A second emitter has since joined it with no consumer at all: `reference/tokens.md`, the browsable sheet, generated from `tokens.css` rather than from the token modules so the two cannot disagree.

## Phase 7 — Brand assets and motion ✅ (2026-07-27 → 2026-08-16)

The mark and wordmark come under version control as `meridian-design/brand/`, reserved rather than MIT, with the carve-out stated in the root `LICENSE`, the root `README` and `brand/LICENSE-BRAND.md`. They had been reaching production by hand-copy from a local folder, and web had already stopped copying the file and started copying the *path* — an inline mark that has diverged from the tracked SVG by a byte.

ADR 0012 settles the motion question the assets raised: brand motion is allowed on brand surfaces (marketing, install, OG, the desktop front door, the README), never in app chrome or on a data surface, capped at three assets. Desktop takes Lottie through velato — which targets the Vello version the app already pins; web takes animated SVG rather than a 75 KB JS runtime or a CDN WASM fetch. Both are emitted from one generator and pinned, on the `tokens.css` model.

All three of that phase's outstanding items closed on 2026-08-16.

**`form` is the first capped asset** — an arc laps the disc, three strokes flow through, and the mark assembles row by row; 7.2 s at 25 fps, looping. It emits from one dependency-free Python generator into `brand/motion/` in both formats, byte-pinned by `scripts/check-motion.sh` with `tests/motion.rs` carrying what a byte comparison cannot say. Both renderers were then checked rather than assumed: velato 0.11 imports both Lottie files and draws every beat with the track mattes arriving as `Compose::SrcIn`, measured through a recording `RenderSink` with no GPU; the SVG agrees to seven significant figures across Chromium 149, Firefox 153 and Safari 26.1.

**The wordmark has a vector source.** `meridian_wordmark.svg` and `meridian_lockup.svg` are outlined curves, registered vertex-by-vertex against the tracked mark, with the setting recorded in `brand/README.md` because outlining destroys it. That unblocks the second capped asset, the wordmark forming — and the third was never a third: ADR 0012 reads the work indicator as a cut of `form`, not a new animation.

**Web took the asset** (`meridian-online/web#79`): the hand-rolled loading glyph that inlined the mark's path and spun it is gone, replaced by the tracked file behind a byte-for-byte pin against `design@main`, on the same clone and in the same CI step group as the token pin. That closes the inline-mark drift this phase opened on.

Standing after the phase: Brightfield still pins an older rev and has not taken the work cue, and the wordmark-forming animation is authored but unbuilt. Both are new work rather than unfinished work.

## Phase 8 — Components for Brightfield's chrome ✅ (2026-11-22 → 2026-11-24)

Brightfield's chrome (a ribbon, a step list, an inspector, open places, a title band) is assembled from components drawn here rather than in the shell. Twelve landed in `meridian-egui`: `button`, `text_field`, `Popover`, `menu_item`, `segmented`, `section`, `distribution_bar`, `ribbon_tabs`, `ribbon_row`, `step_row`, `vertical_tab` and `run_status`, with `key_tip`, `step_mark`, `teaching_message`, `menu_separator` and `PickerRow::unavailable` composed from them. Each look was ruled on `components/sheet.html` first, which now reads `tokens.css` alone. The corners relaxed to 2, 3 and 3 (ADR 0013's update), the keycap gained a 16 size for use inside a control, the state marks became data in `meridian_design::marks` with every mark held to 3:1 on every row ground, labels in a row now share one baseline, and 27 Tabler icons joined the manifest. ADR 0011's cap of 15 became `meridian-egui/INVENTORY.md`, which a test holds against the crate's public surface. Adoption in Brightfield is Brightfield's work, at its next bump.

## Phase 9 — The values for Brightfield's new window ✅ (2026-12-23)

The window's frame and its content became two tones (ADR 0004's update), colour came to name a column's kind in four hues with a palette gate of their own (ADR 0006's update), titles gained three sizes, and `loading` joined `meridian-egui`, playing the tracked work cue. `components/file-just-opened.html` draws them together on one screen. Drawing the window with them is Brightfield's work, at its next bump.

## Phase 10 — A page for each component ✅ (2027-01-02)

The published site's front became the components. Each has a page that sets the design beside the component Brightfield draws, running in the page, and the one on meridian.online, pictured each week, so that a difference between the three can be seen. The evidence pages keep their addresses behind an index of their own. Five components were not yet drawn on the sheet (the query line, the pane header, the status pill, the notification and the modal), and a page says so where that is still true.
