# Typography

Three faces, each with one job (ADR 0005 + Phase 2 resolution).

## The stack

- **Inter** — the sans. All UI chrome, web body, chart labels/titles. Chosen over Geist by the Phase 2 font gate: a real in-app 11px `tnum` table, side by side, eyeballed — Inter read better (evidence: `validation/font-gate-2026-07-16.png`).
- **JetBrains Mono** — the mono. YAML/SQL editors, code, anywhere the grid matters. **`calt` must be off** (`CALT_OFF`): it ships coding ligatures on by default and `=>` must read as two glyphs on data surfaces.
- **Anybody (600)** — brand display only, marketing/web surfaces, never in-app.

## Rules

- **Bundle upstream builds only.** The marketing site self-hosts the upstream variable WOFF2s; desktop embeds the static TTFs from `meridian_design::fonts`, and lossless static WOFF2 copies (`meridian_design::fonts::woff2`, emitted from those TTFs by `scripts/build-fonts-woff2.py`) ship beside them for web pages that serve the bundled faces (OFL licences ship alongside). Webfont-service builds strip OpenType features and are banned: a missing `tnum` fails silently.
- **Features by scope**: `tnum` + `zero` wherever digits align (table scope, tick labels — see `density.md`); `calt 0` on all mono data surfaces.
- **Sizes**: 12px UI base, 12px mono, 11px chart labels (dense-by-default).
- **Titles**, all SemiBold (`--m-title-weight`). A screen has one title at 18px (`--m-font-size-title`), readable from a step back. Where the title is a claim, a sentence that is the point of the screen such as a dashboard's, it is 24px instead (`--m-font-size-claim`). The sheets beside it take 13px (`--m-font-size-card-title`): weight marks them as titles and size keeps them from competing.
- **Weights**: Regular for running text; Medium for small-size emphasis and dense table text (small sizes want the slightly heavier cut); SemiBold+ for headings. Don't synthesise weights.
- **One face per job.** No per-surface font choices; if a surface seems to need a different face, the surface is misclassified — reread the list above.

## Evidence

ADR 0005 (decision + gate resolution). Shipped: web #44 (self-hosted Inter, Geist dropped), Brightfield #62 (UI/editor faces via theme) + #63 (Inter chart text).
