<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="meridian-design/brand/motion/lockup_dark.svg">
    <img src="meridian-design/brand/motion/lockup.svg" alt="Meridian" width="420" height="105">
  </picture>
</p>

# Meridian Design System

The single source of truth for Meridian's visual system: design tokens, chart palettes, typography, guidelines, and desktop UI components shared by [meridian.online](https://meridian.online) and the [Brightfield](https://github.com/meridian-online/brightfield) desktop app.

Browse the live component comparisons at <https://meridian-online.github.io/design/> or inspect every token value in [`reference/tokens.md`](reference/tokens.md). Code in this repository is MIT-licensed; brand marks and bundled fonts carry separate terms under [Licence](#licence).

## Quick start

Prerequisites: Rust via [rustup](https://rustup.rs) (pinned by `rust-toolchain.toml`) and Python 3 (standard library only).

Run the full token, contrast, palette, and brand-motion verification suite from the repository root:

```sh
cargo test --workspace
./scripts/check-motion.sh
```

Emit the web CSS tokens (`tokens.css`) or open the interactive desktop component gallery:

```sh
cargo run -p meridian-design --example dump_css
cargo run -p meridian-egui --example gallery
```

## How products consume it

- **Web ([meridian.online](https://meridian.online)):** Consumes the emitted `tokens.css` (light and dark CSS custom properties). Both repositories pin the exact bytes: `tests/conformance.rs` (`tokens_css_matches_snapshot`) guards the snapshot here, and a conformance check in the website repository verifies what ships.
- **Brightfield ([meridian-online/brightfield](https://github.com/meridian-online/brightfield)):** Takes `meridian-design` as a Cargo dependency so the chart renderer reads token values directly, and themes its egui shell through `meridian-egui` (ADR 0011).
- **Thin adapters beside the tokens:** Token values are plain `Copy` structs with sRGB colours and logical-pixel dimensions. Framework adapters live here so a host UI change re-translates the adapter while leaving the token definitions untouched (ADR 0003).

## Repository layout

| Path | Contents |
|---|---|
| `meridian-design/` | The token crate: MIT, dependency-free, framework-neutral Rust defining colours, type ramp, spacing, chart palettes, and emitters. |
| `meridian-design/brand/` | The Meridian mark, wordmark, Affinity sources, and generated brand motion. Reserved under separate terms; see [Licence](#licence). |
| `meridian-egui/` | The egui adapter and inventoried desktop components (ADR 0011; [`meridian-egui/INVENTORY.md`](meridian-egui/INVENTORY.md)). |
| `decisions/` | Architecture decision records, ADRs 0001 to 0013, including dated amendments. |
| `guidelines/` | Eight citable design rules: identity, density, speed budgets, colour method, typography, icons, chrome, and attention. |
| `components/` | Interactive HTML component sheet (`sheet.html`) drawing the chrome components across their states and both themes, page metadata (`pages.toml`), and `file-just-opened.html`. |
| `gallery-web/` | Browser build of the `meridian-egui` gallery for the published component pages. Unpublished crate. |
| `reference/` | Generated [`tokens.md`](reference/tokens.md) and light/dark palette SVGs. Regenerated from the crate; never edited by hand. |
| `validation/` | Offline, reproducible OKLCH colour pipeline, approved palette record, and review gallery; CI enforces the palette gates on the committed values through `meridian-design/tests/palette_gate.rs`. |
| `motion/` | Dependency-free Python generator for brand motion, emitting into `meridian-design/brand/motion/` in Lottie and SVG formats. |
| `scripts/` | Non-Rust gates and site builders: `check-motion.sh`, `build-fonts-woff2.py`, `build-pages.py`, `component_pages.py`, `build-live.sh`, `capture-website.mjs`, and `check-live.mjs`. |

The dependency-free, framework-neutral contract binds `meridian-design` alone (ADR 0003). Sibling crates such as `meridian-egui` live in the same workspace and carry their own dependencies.

## Palette and token reference

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="reference/palette_dark.svg">
  <img src="reference/palette.svg" alt="The Meridian palette: six twelve-step ramps, the categorical chart set, the sequential and diverging ramps, and the status colours">
</picture>

Both light and dark palette SVGs are generated directly from `tokens.css`. Every chip fill is an emitted web token, and `tests/conformance.rs` pins both files byte for byte and fails if any colour falls outside `tokens.css`.

[`reference/tokens.md`](reference/tokens.md) lists every defined value across light and dark modes: six 12-step colour ramps, chart palettes, semantic surfaces, six interaction roles across six states, the box model, density bindings, and keyboard and screen-reader contracts. It is generated from `tokens.css` so the reference and web output stay identical. Its measured WCAG 2.x contrast tables report only pairs enforced by `tests/chrome_gate.rs` and `tests/palette_gate.rs`, using the same floor constants (4.5:1 for text that carries meaning and on-solid ink; 3:1 for non-text boundaries and placeholders).

For design rules and rationale, read the eight pages in [`guidelines/`](guidelines/) and the records in [`decisions/`](decisions/).

## Published component pages and evidence

- **Component pages (<https://meridian-online.github.io/design/>):** Each component page places up to three views side by side: the design reference from `components/sheet.html`, the live `meridian-egui` widget compiled to WebAssembly via `gallery-web`, and the matching component captured from [meridian.online](https://meridian.online), noting where a sheet drawing or website counterpart is absent. Below the previews, each page lists usage guidance, keyboard and screen-reader contracts, and public properties. These pages keep Meridian's products aligned and are published in the open; the website still implements its own components over `tokens.css`.
- **Evidence pages (<https://meridian-online.github.io/design/evidence.html>):** Publishes the palette review gallery behind ADR 0006 and the six brand-motion measurement harnesses so anyone can inspect them in a browser without cloning the repository.

### Build the published site locally

Building the full local site requires `wasm-bindgen` matching the exact version pinned in `Cargo.lock` (printed by `scripts/build-live.sh` on mismatch) for Brightfield's WebAssembly preview, plus Node.js 22 and Chrome or Chromium (or the `CHROME` environment variable) for website captures:

```sh
rustup target add wasm32-unknown-unknown
scripts/build-live.sh
mkdir -p target
python3 scripts/component_pages.py > target/website.json
node scripts/capture-website.mjs target/website.json target/pages/website
(cd motion && python3 build_form.py --explore)
python3 scripts/build-pages.py _site
python3 -m http.server -d _site
```

You can skip the WebAssembly build and website capture; each generated page notes any omitted preview. The final three commands are required to generate the exploration scratch, assemble `_site`, and serve it. GitHub Actions rebuilds the site on every push to `main` and re-captures [meridian.online](https://meridian.online) weekly.

## Architecture and status

- **Shipped baseline ([ROADMAP.md](ROADMAP.md)):** Phases 0 to 10 are complete in this repository. That covers the OKLCH-derived colour ramps and Harbour categorical chart set, Inter and JetBrains Mono typography (adopted after Geist failed the font gate), Tabler icons, eight guideline pages, the desktop component crate, brand assets and motion, and the published component pages. The design tokens are live on [meridian.online](https://meridian.online) and in Brightfield, the brand assets are adopted on [meridian.online](https://meridian.online), the component pages are published on GitHub Pages, and Brightfield adopts the newer chrome components, work cue, and window values at its next version bump.
- **Desktop component layer (`meridian-egui`):** When Brightfield moved from GPUI to egui, the earlier GPUI theme emitter was retired and `meridian-egui` took over desktop theming alongside an inventoried set of chrome components (ADR 0011). Every public item has a row in [`meridian-egui/INVENTORY.md`](meridian-egui/INVENTORY.md), verified by `tests/inventory.rs`. New chrome components are settled on [`components/sheet.html`](components/sheet.html) before implementation (five earlier component pages - query line, pane header and field row, status pill, notification and toast, and modal - are not drawn on the sheet yet): 5/6/10/14 px chrome corners (with square data rows and docked sheets), 0.5 px Crisp Studio surface rings with diffused elevation, dedicated 24/28/32 px chrome control rungs alongside dense data rows, and bounded eased transitions that snap under reduced motion and stop repainting once settled.
- **Brand assets and motion (`meridian-design/brand/`):** Consumers reference the tracked files by path so inline SVG copies never drift from the source (ADR 0012). Brand motion is capped at three animations and confined to brand surfaces, keeping application chrome free of decorative motion. Two assets are built today, emitted from one Python generator into Lottie (desktop) and animated SVG (web), byte-pinned by `scripts/check-motion.sh` and structurally verified by `tests/motion.rs`:
  - `meridian-design/brand/motion/form.*`: the mark assembling, also used as the in-app work cue once a wait passes 100 ms.
  - `meridian-design/brand/motion/lockup.*`: the mark and wordmark animation at the top of this README. Its dark variant switches through `prefers-color-scheme`, stops on the finished lockup under `prefers-reduced-motion`, and is checked by `tests/motion.rs` so the README hero path cannot silently break.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) for what you can send directly, what needs an issue first, and the checks required before opening a pull request.

## Licence

Code in this repository is licensed under the [MIT licence](LICENSE), with two explicit carve-outs stated in [LICENSE](LICENSE):

| Path | Terms |
|---|---|
| `meridian-design/brand/` | **All rights reserved.** Meridian trademarks and brand artefacts, including generated animations in `meridian-design/brand/motion/` that embed the mark. Excluded from the MIT grant; see [LICENSE-BRAND.md](meridian-design/brand/LICENSE-BRAND.md). |
| `meridian-design/fonts/` | **SIL Open Font License 1.1.** Bundled Inter and JetBrains Mono typefaces. Excluded from the MIT grant. |
| Everything else | **MIT**, including both crates (`meridian-design` and `meridian-egui`) and the motion generator in `motion/`. |
