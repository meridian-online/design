---
status: accepted
date-created: 2026-07-16
date-modified: 2027-01-02
---
# 0004. Identity: quiet chrome, Maritime as interaction accent, light-first, warm neutrals everywhere

## Context and Problem Statement

Meridian has a brand palette (Maritime, `hsl(205, 35%, 45%)` — web decision
0010) and warm-tinted OKLCH neutrals (hue ~60–80) on the web. How loudly does
the brand appear inside the tools, which theme leads, and do the warm neutrals extend to the desktop?

## Considered Options

- **Quiet chrome / branded chrome / near-monochrome**
- **Light-first / dark-first / strict parity**
- **Warm neutrals everywhere / warm web + grey desktop / grey everywhere**

## Decision Outcome

Chosen: quiet chrome — warm-neutral surfaces with Maritime reserved for interactive, focus, and selection states; **colour on the canvas belongs to data** (the Zed/Rill posture, and where web decision 0010's "subtlety in application matters" caveat points). Light-first with dark derived from the same scales and shipping close behind. Warm neutrals extend to desktop chrome and chart surfaces — the same move the admired Claude-artifact palettes make, and distinctive against every blue-grey dev tool.

### Consequences

- Good, because chrome never competes with data ink in a viz tool.
- Good, because one neutral temperature reads as one product across surfaces.
- Bad, because warm chart surfaces re-baseline Brightfield's example PNGs (sanctioned, once — Phase 4 PR B).
- Neutral, because dark mode is derived, not co-designed — parity effort is deferred until the light theme settles.

### Update (2026-12-23 - the frame and the content are two tones)

The desktop window had panels of equal weight on one near-white ground, separated by hairlines, and read as a workbench: nothing on it was seen first. The owner approved a new look for the whole window, and this repository supplies its values.

- **Frame and content part ways.** `semantic::Surfaces::frame` (`--m-surface-frame`) is the title band, the foot and the ground between sheets; content sits on it as sheets of `surfaces.raised`. Light is `#e6e4e1`, as approved. Dark is `#080706`, chosen here.
- **Tone replaces the line between regions.** This narrows "separated by a hairline": rules stay inside a sheet and are not drawn between the frame and a sheet.
- **Why dark's frame goes down rather than its content up.** Dark's content is `#161413`, the surface every chart palette was validated on and every rendered chart is drawn on. Raising it would have reopened those approvals and moved the website's dark cards with it. Step 1 of the grey scale is 3.7 from that surface (OKLab distance), too little to divide regions without a line; `#080706` is 6.4, near light's 7.1. `tests/chrome_gate.rs` holds both at 6 or more.
- **The frame has its own hover and pressed fills,** `surfaces.frame_hover` and `surfaces.frame_active`, because a sheet's hover measures 1.06:1 on the light frame.
- **Light's progress track darkens** to grey step 7, because a run's progress bar sits on the frame and the old track nearly matched it.
- **`containers.title_bar_background`, `status_bar_background` and `tiles_background` now read the frame.** They read the app plane before.
- **One thing leads and at most one button is filled.** `guidelines/identity.md` states both, and `typography` carries the title sizes.

Quiet chrome, warm neutrals, Maritime as a verb and light-first all stand.

### Update (2027-01-02 - Crisp Studio visual base and floating chrome rails)

Reviewing the full design catalogue and desktop front door showed that stacking the `#e6e4e1` stone-grey frame over more than a third of the window, muted warm-grey chrome, and dusty slate Maritime (`#4b7a9b`) left the workspace feeling recessed rather than open and ready to explore. The owner reopened the warm-grey surface balance and locked the **Crisp Studio** visual base with **Floating Rails + Flush White Workspace**.

- **Working canvas and top/bottom chrome move to pure white / blue-charcoal.** `surfaces.frame` and `surfaces.app` share one working ground: `#ffffff` in light and `#111317` in dark. Docked centre panes (grid, chart, graph, inspector splits) sit flush on `surfaces.app`, separated by `1px` hairlines and splitters so dense data gets maximum room with zero box-in-box nesting.
- **Chrome rails float on a whisper-light cool-neutral tint.** `surfaces.sidebar` moves to `#f8f9fb` in light and `#16181e` in dark, lifted over the canvas with `radius::FLOATING_PANEL` (`14px`), `spacing::FLOATING_INSET` (`12px`), and `Elevation::FloatingPanel` (`0.5px` ring + diffused lift).
- **Standalone cards and chart surfaces align with Crisp Studio.** `surfaces.raised` and `chrome::INK_*.surface` move to `#ffffff` in light and `#171a21` in dark; `surfaces.sunken` moves to `#f1f3f7` / `#0d0f13`; `surfaces.overlay` stays `#ffffff` in light and lifts to `#1b1f27` in dark. Primary and secondary inks move to `#0f172a` / `#475569` in light and `#f3f4f6` / `#a1a7b3` in dark.
- **Map backdrops move off muddy grey.** New semantic tokens `surfaces.map_ocean` (`#f8fafd` / `#12151c`), `surfaces.map_land` (`#e6ebf2` / `#242934`), and `surfaces.map_stroke` (`#ffffff` / `#12151c`) supply clean cartographic grounds.
- **Cobalt replaces Maritime as the interactive accent.** `#2563eb` (hover `#1d4ed8`) in light and `#60a5fa` (hover `#7bb4fc`) in dark with decoupled dark `#091426` foreground ink (`Role::Accent`'s `foreground.base`, `--m-accent-fg`), keeping `Text::on_solid` light for dark danger, success, and info solids. Temporary `MARITIME*` and `--m-maritime-*` aliases stay only while downstream consumers migrate.
- **Narrows:** warm-grey OKLCH 60 to 80 chrome, the darker `#e6e4e1` / `#080706` frame slab, and `#4b7a9b` Maritime as the interactive accent.
- **Still stands:** quiet chrome (data remains the brightest colour on screen), Cobalt strictly as a verb on interactive controls, links, focus, and active states (never static chrome), light-first, Harbour/Viridis/`null_ink`/status/column-kind data palettes, Anybody display-only, and tracked brand mark and motion rules.
