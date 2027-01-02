# Typography

Meridian uses three typefaces, each bound to one job ([ADR 0005](../decisions/0005-typography-geist-dense-gated.md)). Cite this page in review when a surface adds a fourth typeface, loads fonts from an external webfont service, or leaves coding ligatures active on data.

## The stack

- **Inter (sans):** all UI chrome, web body text, and chart labels and titles. Chosen over Geist in the Phase 2 font gate after side-by-side comparison of an 11px `tnum` table ([validation/font-gate-2026-07-16.png](../validation/font-gate-2026-07-16.png)).
- **JetBrains Mono (mono):** YAML and SQL editors, code, and anywhere fixed-width alignment matters. **`calt` must be off** (`CALT_OFF`): JetBrains Mono ships coding ligatures enabled by default, and `=>` must read as two glyphs on data surfaces.
- **Anybody 600 (display):** brand display surfaces only (marketing headlines, wordmark lockups, OG images), never inside the apps.

## Rules

- **Bundle upstream builds only.** The marketing site self-hosts upstream variable WOFF2 files. Desktop embeds the static TTFs from `meridian_design::fonts`, and lossless static WOFF2 copies (`meridian_design::fonts::woff2`, emitted from those TTFs by `scripts/build-fonts-woff2.py`) ship beside them for web pages serving the bundled faces, with OFL licences alongside. Hosted webfont-service builds strip OpenType features and are banned because a missing `tnum` fails silently.
- **Apply OpenType features by scope:** enable `tnum` and `zero` wherever digits align vertically (tables and tick labels; see [density.md](density.md)), and enforce `calt 0` on all monospace data surfaces.
- **Sizes:** 12px UI base, 12px mono, and 11px chart labels (dense by default).
- **Titles use SemiBold (`--m-title-weight`):** each screen has one title at 18px (`--m-font-size-title`), readable from a step back. Where the title is a claim (a sentence stating the point of the screen, such as on a dashboard), use 24px (`--m-font-size-claim`). Companion sheets take 13px (`--m-font-size-card-title`) so weight marks them as titles while size keeps them subordinate.
- **Weights:** use Regular for running text, Medium for small-size emphasis and dense table text, and SemiBold or heavier for headings. Never synthesise weights.
- **One face per job.** Never introduce per-surface font choices. If a surface appears to need a different face, reclassify the surface against the stack above.

## Evidence

[ADR 0005](../decisions/0005-typography-geist-dense-gated.md) (decision and Phase 2 font-gate resolution). Shipped on [meridian.online](https://meridian.online) (self-hosted Inter; Geist dropped) and in Brightfield (UI, editor, and chart faces via theme).
