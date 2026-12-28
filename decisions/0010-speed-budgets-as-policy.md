---
status: accepted
date-created: 2026-07-16
date-modified: 2026-12-29
---
# 0010. Speed and motion budgets are first-class policy

## Context and Problem Statement

"A good experience is always fast and intuitive" is a Meridian value. Values that live only in culture erode; values written as budgets can be cited in reviews like any other token.

## Considered Options

- **Budgets as a first-class guidelines page** — citable, testable where possible
- **Informal principle** — stated in an intro, enforced by nobody

## Decision Outcome

Chosen: budgets as policy (`guidelines/speed.md`, Phase 5). Starting stance, to be refined there: interaction feedback lands next frame; no decorative animation; motion exists only for spatial continuity (a panel opening, a brush moving) and never exceeds the duration the eye needs; anything slower than a budget must show its progress honestly. The Rill-style "instant" feel is the benchmark; GPU rendering is the enabler, not the excuse.

### Consequences

- Good, because PRs and design reviews get a concrete reference — "this violates the speed policy" beats "this feels slow".
- Good, because it differentiates: most design systems specify how things look, few specify how fast they must feel.
- Neutral, because some budgets are only eyeball-testable today; instrumenting them is future work.

### Update (2026-12-29 - bounded UI motion grammar)

The blanket ban on eased chrome transitions narrows to a single bounded motion grammar shared across web and desktop, replacing ad-hoc durations with explicit tokens.

- **Narrows:** interactive chrome surfaces pair fast-out deceleration curves across web and desktop: `--m-ease-out: cubic-bezier(0.22, 1, 0.36, 1)` on CSS (a brisk quint-like deceleration) and `ease_out_cubic` (`1 - (1 - t)^3`, a gentler fast-out deceleration suited to immediate-mode desktop rendering) in Rust (`meridian_design::motion::ease_out_cubic`). Six timing tiers replace the single 150 ms ceiling: `120 ms` tactile hover and colour micro-feedback (`0.975` press scale), `160 ms` leading and `215 ms` trailing (`180 ms` standard) active-indicator glide, `180 ms` popover reveal, `200 ms` width and fold morph, `320 ms` rolling tabular count updates, and a calm shimmer cue once work crosses the `100 ms` honesty line (`--m-motion-shimmer-delay`). Strictly one item animates per visual area.
- **Stands:** next-frame input acknowledgement, the `100 ms` honesty line, no decorative or staggered data entrances, instant snap with full legibility under `prefers-reduced-motion: reduce` and desktop reduced-motion mode, zero idle desktop animation repaints once settled (`t >= 1.0`), and desktop frame budgets inside an `8.3 ms` p95 target, `16.7 ms` ceiling, and `50 ms` single-frame stall cap.
