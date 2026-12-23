---
status: accepted
date-created: 2026-07-16
date-modified: 2026-12-23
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
