# Identity

How Meridian looks when it's being itself: quiet, warm, precise. The data is the brightest thing on the screen, and what surrounds it steps back (ADR 0004).

## Rules

- **The frame is darker than the content.** The window's frame (the title band, the foot, the ground between sheets) is `--m-surface-frame`, and content sits on it as sheets of `--m-surface-raised`. This holds in both modes: in dark, too, the frame is the darker of the two.
- **Tone separates regions, and a line does not.** The step between frame and content is what divides one region from the next, so no rule is drawn there. Rules stay inside a sheet, where they part one row or section from another.
- **One thing leads.** Each screen has one title readable from a step back (`typography.md`). If two things compete to be seen first, one of them is wrong.
- **At most one button is filled, and it is the next move.** The filled button is the accent's solid (`--m-accent-bg`, `Weight::Primary`). Every other button is plain. A screen with no obvious next move fills none.
- **A control is never brighter than the data beside it.** If chrome competes with marks for attention, chrome loses.
- **Chrome is quiet and warm.** Surfaces, panels and bars wear the warm neutrals (OKLCH hue about 60 to 80), never pure grey and never blue-grey. A surface that samples as a cool grey is unthemed, and that is a bug.
- **Maritime is a verb, not a decoration.** `#4b7a9b` (and its scale) appears only on things the user can act on or has selected: focus rings, links, the filled button, active list items, selection washes, drag affordances. It never tints static chrome, and it is never a data series or a column's kind.
- **Colour means a column's kind, a status, or a chart's own marks.** Nothing else in the apps takes a hue (`colour.md`). A healthy number in a summary is neutral ink; only the deviation earns a status colour.
- **Light-first.** The warm-light theme is the flagship — screenshots, marketing, defaults. Dark is derived from the same scales with identical step semantics, never a naive inversion.
- **Anybody is display-only.** The brand display face appears on marketing and web display surfaces (headlines, wordmark lockups, OG images) and never inside the apps.
- **The mark lives here now.** `meridian-design/brand/` is the source — dark-on-transparent for light contexts, white for dark, `whiteob` for high-contrast and favicons, `_pad` variants when you cannot control the surrounding margin. Consumers reference a tracked file; **nobody inlines the path**. A copied path is a copy that drifts, and one already has.
- **The mark is not redrawn.** No recolouring outside the three supplied variants, no re-proportioning, no partial use of the teeth as a decorative motif. It is reserved, not MIT — see `meridian-design/brand/LICENSE-BRAND.md`.
- **The mark may move on brand surfaces only.** Marketing, install, OG images, the desktop front door, the README — capped at three animations, and never in app chrome or on a data surface (ADR 0012, `speed.md`). The honest-work indicator is the one in-app use, and `speed.md` already required it.
- **The animations are tracked files too.** Two of ADR 0012's three: `form`, the mark assembling, which is also the honest-work cue; and `lockup`, the mark and the wordmark forming together, which is a front-door asset and never an in-app one. Each ships as Lottie for the desktop and animated SVG for the web. The rule above applies to both unchanged: **reference the file, do not rebuild the motion from the path** — and do not compose a lockup out of the two component files either, because `brand/meridian_lockup.svg` is the authority on how they sit together.

## Evidence

Decision records: ADR 0004 and its 2026-12-23 update; ADR 0012 for the mark's home and its motion. `components/file-just-opened.html` draws a whole screen in these rules, in both modes. `tests/chrome_gate.rs` holds the frame darker than the content and a visible step from it, and holds everything drawn on the frame to its contrast floor. Shipped proof: web PR #44; Brightfield #62 (chrome) + #63 (canvas) — chrome samples byte-exact against the token scale.
