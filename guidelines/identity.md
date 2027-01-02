# Identity

Meridian's visual identity is crisp, quiet, open, and precise: data is the brightest thing on the screen, and chrome steps back ([ADR 0004](../decisions/0004-identity-quiet-chrome-warm-light.md)). Cite this page in review when chrome competes with data, accent colour leaks onto static UI, or brand assets are redrawn or inlined.

## Surfaces and hierarchy

- **Floating rails frame a flush working canvas.** The window ground, top and bottom chrome, and docked multi-pane working canvases share `--m-surface-app` (`--m-surface-frame` equals `--m-surface-app`: `#ffffff` light, `#111317` dark), separated inside the workspace by `1px` hairlines and splitters. Chrome rails (Welcome sidebar, Protocol spine, Inspector) float on `--m-surface-sidebar` (`#f8f9fb` light, `#16181e` dark) with `14px` corners (`--m-radius-floating-panel`), `12px` outer inset (`--m-floating-inset`), and `Elevation::FloatingPanel` (`--m-shadow-floating-panel`).
- **One thing leads.** Each screen has one title readable from a step back ([typography.md](typography.md)). If two elements compete to be seen first, one of them is wrong.
- **At most one button is filled, and it marks the next move.** The filled button uses the accent solid (`--m-accent-bg`, `Weight::Primary`). Every other button stays plain or lifted secondary. A screen with no obvious next move fills none.
- **A control is never brighter than the data beside it.** When chrome competes with marks for attention, chrome loses.
- **Chrome stays crisp cool-neutral slate.** Surfaces, panels, and bars wear pure white and `#f8f9fb` cool-neutral slate in light mode, and `#111317`, `#16181e`, and `#171a21` blue-charcoal in dark mode. Never use muddy putty grey or unthemed toolkit defaults.
- **Light-first.** The Crisp Studio light theme is the flagship for defaults, documentation, and screenshots. Dark mode derives from the same scales with identical step semantics, never a naive inversion.

## Accent, colour, and display type

- **Cobalt is a verb, reserved for interaction.** `#2563eb` in light mode and `#60a5fa` in dark mode (paired with `#091426` foreground ink on dark solids) appear only on interactive or selected targets: focus rings, links, the filled button, active list items, selection washes, and drag affordances. Cobalt never tints static chrome, stays perceptually distinct from Harbour series 1 (`#0083c4` / `#0b89c8`), and never serves as a data series or a column's kind.
- **Colour means a column's kind, a status, or a chart's own marks.** Nothing else in the apps takes a hue ([colour.md](colour.md)). A healthy number in a summary wears neutral ink; only a deviation earns a status colour.
- **Anybody is display-only.** The brand display face appears on marketing and web display surfaces (headlines, wordmark lockups, OG images) and never inside the apps.

## Brand mark and motion

- **Reference the tracked mark; never inline the path.** `meridian-design/brand/` is the single source (dark-on-transparent for light contexts, white for dark, `whiteob` for high contrast and favicons, and `_pad` variants where the host cannot control surrounding margins). Consumers reference a tracked file directly because copied SVG paths drift.
- **Never redraw or modify the mark.** Do not recolour outside the three supplied variants, re-proportion the geometry, or extract the teeth as a decorative motif. The mark is reserved under [meridian-design/brand/LICENSE-BRAND.md](../meridian-design/brand/LICENSE-BRAND.md), outside the MIT licence.
- **Brand motion belongs on brand surfaces only.** Marketing pages, install flows, OG images, the desktop front door, and the repository README are capped at three animations ([ADR 0012](../decisions/0012-brand-motion-on-brand-surfaces.md), [speed.md](speed.md)). Brand motion never appears in application chrome or on a data surface, except for the honest-work indicator required by [speed.md](speed.md).
- **Reference the tracked motion files directly.** Two of ADR 0012's three slots are built today: `form` (the mark assembling, also used as the honest-work cue) and `lockup` (the mark and wordmark forming together, used only on front-door surfaces and never in-app). Each ships as Lottie for desktop and animated SVG for web. Reference the tracked file directly rather than rebuilding motion from paths, and never compose a lockup from separate mark and wordmark files because `brand/meridian_lockup.svg` defines their spacing.

## Evidence

[ADR 0004](../decisions/0004-identity-quiet-chrome-warm-light.md) (including the 2027-01-02 update) and [ADR 0012](../decisions/0012-brand-motion-on-brand-surfaces.md). `components/file-just-opened.html` renders a complete screen under these rules in both modes. `meridian-design/tests/chrome_gate.rs` verifies floating-rail separation, map backdrop separation, Cobalt vs Harbour series 1 separation, decoupled dark Cobalt foreground ink, and WCAG AA contrast across every surface.
