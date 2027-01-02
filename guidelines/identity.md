# Identity

How Meridian looks when it's being itself: crisp, quiet, open, and precise. The data is the brightest thing on the screen, and the chrome steps back (ADR 0004).

## Rules

- **Floating rails frame a flush working canvas.** The window ground, top/bottom chrome, and docked multi-pane working canvases share `--m-surface-app` (`--m-surface-frame` equals `--m-surface-app`: `#ffffff` light, `#111317` dark), separated inside the workspace by `1px` hairlines and splitters. Chrome rails (Welcome sidebar, Protocol spine, Inspector) float on `--m-surface-sidebar` (`#f8f9fb` light, `#16181e` dark) with `14px` corners (`--m-radius-floating-panel`), `12px` outer inset (`--m-floating-inset`), and `Elevation::FloatingPanel` (`--m-shadow-floating-panel`).
- **One thing leads.** Each screen has one title readable from a step back (`typography.md`). If two things compete to be seen first, one of them is wrong.
- **At most one button is filled, and it is the next move.** The filled button is the accent's solid (`--m-accent-bg`, `Weight::Primary`). Every other button is plain or lifted secondary. A screen with no obvious next move fills none.
- **A control is never brighter than the data beside it.** If chrome competes with marks for attention, chrome loses.
- **Chrome is crisp cool-neutral slate.** Surfaces, panels, and bars wear pure white / `#f8f9fb` cool-neutral slate in light and `#111317` / `#16181e` / `#171a21` blue-charcoal in dark, never muddy putty grey and never unthemed toolkit defaults.
- **Cobalt is a verb, not a decoration.** `#2563eb` in light and `#60a5fa` in dark (paired with `#091426` foreground ink on dark solids) appear only on things the user can act on or has selected: focus rings, links, the filled button, active list items, selection washes, and drag affordances. It never tints static chrome, stays perceptually distinct from Harbour series 1 (`#0083c4` / `#0b89c8`), and is never a data series or a column's kind.
- **Colour means a column's kind, a status, or a chart's own marks.** Nothing else in the apps takes a hue (`colour.md`). A healthy number in a summary is neutral ink; only the deviation earns a status colour.
- **Light-first.** The Crisp Studio light theme is the flagship (screenshots, marketing, defaults). Dark is derived from the same scales with identical step semantics, never a naive inversion.
- **Anybody is display-only.** The brand display face appears on marketing and web display surfaces (headlines, wordmark lockups, OG images) and never inside the apps.
- **The mark lives here now.** `meridian-design/brand/` is the source (dark-on-transparent for light contexts, white for dark, `whiteob` for high-contrast and favicons, `_pad` variants when you cannot control the surrounding margin). Consumers reference a tracked file; **nobody inlines the path**. A copied path is a copy that drifts, and one already has.
- **The mark is not redrawn.** No recolouring outside the three supplied variants, no re-proportioning, no partial use of the teeth as a decorative motif. It is reserved, not MIT (see `meridian-design/brand/LICENSE-BRAND.md`).
- **The mark may move on brand surfaces only.** Marketing, install, OG images, the desktop front door, and the README are capped at three animations, and never in app chrome or on a data surface (ADR 0012, `speed.md`). The honest-work indicator is the one in-app use, and `speed.md` already required it.
- **The animations are tracked files too.** Two of ADR 0012's three: `form`, the mark assembling, which is also the honest-work cue; and `lockup`, the mark and the wordmark forming together, which is a front-door asset and never an in-app one. Each ships as Lottie for the desktop and animated SVG for the web. The rule above applies to both unchanged: **reference the file, do not rebuild the motion from the path**, and do not compose a lockup out of the two component files either, because `brand/meridian_lockup.svg` is the authority on how they sit together.

## Evidence

Decision records: ADR 0004 and its 2027-01-02 update; ADR 0012 for the mark's home and its motion. `components/file-just-opened.html` draws a whole screen in these rules, in both modes. `tests/chrome_gate.rs` verifies floating-rail separation, map backdrop separation, Cobalt vs Harbour series 1 separation, decoupled dark Cobalt foreground ink, and WCAG AA contrast across every surface.
