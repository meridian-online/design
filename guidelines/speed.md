# Speed

This page turns "fast" into review-citable budgets for input latency, bounded motion, and desktop frame times ([ADR 0010](../decisions/0010-speed-budgets-as-policy.md), [ADR 0012](../decisions/0012-brand-motion-on-brand-surfaces.md)). Cite it in review to block post-input latency, decorative motion, or silent work exceeding 100 ms.

## Input and honesty budgets

- **Feedback lands next frame.** Any acknowledgement of input (cursor change, hover emphasis, focus ring, keypress echo, brush handle tracking) renders on the next paint. Never debounce input acknowledgement.
- **100 ms is the honesty line.** Work that can exceed 100 ms (a re-query, a reload, a profile scan) must display an honest indicator: a progress cue, a log entry, or an explicit deferred contract. Never show a frozen frame or a stale view pretending to be current.
- **Gestures may defer expensive work visibly.** The committed pattern tracks the affordance live at frame rate and dispatches the query on release (as in the cross-filter brush). Continuous-drag live re-query requires throttling and cancellation discipline first, never uncancelled query pile-up.
- **GPU headroom serves data, not ornament.** Spend rendering headroom on more data on screen rather than decorative effects.

## Bounded motion and frame budgets

- **Bounded UI motion grammar.** Motion earns its place through spatial continuity and responsive feel, never decorative flourishes or staggered data entrances. Interactive transitions pair fast-out deceleration curves: `--m-ease-out: cubic-bezier(0.22, 1, 0.36, 1)` on CSS (brisk quint-like deceleration) and `ease_out_cubic` (`1 - (1 - t)^3`, a gentler fast-out deceleration for immediate-mode rendering) in Rust (`meridian_design::motion`). Transition timing follows six tiers, plus a `100 ms` shimmer delay (`--m-motion-shimmer-delay`) once work crosses the honesty line:
  - `120 ms`: tactile hover and colour micro-feedback (`0.975` press scale)
  - `160 ms`: active-indicator leading glide
  - `180 ms`: standard active-indicator glide and popover reveal
  - `200 ms`: width and fold morph
  - `215 ms`: active-indicator trailing glide
  - `320 ms`: rolling tabular count updates
- **One animated item per visual area.** Animate strictly one item per visual area; data appears at once, never staggered.
- **Zero idle repaints and strict desktop frame budgets.** Every desktop transition is bounded and stops calling `request_repaint()` at `t >= 1.0`, leaving zero idle animation repaints at rest. Desktop interaction frames stay inside an `8.3 ms` p95 target, a `16.7 ms` ceiling, and a `50 ms` single-frame stall cap.

## Data surfaces, brand motion, and reduced motion

- **On a data surface, motion must depict a property of the data.** For example, a dot travelling along a graph edge encodes flow direction, the same fact an arrowhead encodes; that is data ink and is admitted. Motion tied to no state is rejected: an ambient background field depicts nothing about the data, so if it ships at all it stays behind an opt-in preference. The UI timing tiers above bound interactive transitions rather than continuous data cues. "This is decorative" remains a complete review comment; when objecting to motion on a data surface, state what it depicts or that it depicts nothing.
- **Brand surfaces are governed separately.** Marketing pages, install flows, OG images, the desktop front door, and the repository README may carry brand motion, capped at three assets under [ADR 0012](../decisions/0012-brand-motion-on-brand-surfaces.md). The mark does not animate in application chrome or on a data surface, except as the honest-work cue below.
- **The honest-work cue may wear the mark.** The >100 ms indicator required above is functional rather than decorative, and rendering it as the Meridian mark changes its appearance rather than its permission. The tracked asset is `meridian-design/brand/motion/form.*` (Lottie for desktop, animated SVG for web); in egui, use `meridian_egui::loading`, which reads that file and requires a label. Use the tracked asset rather than drawing a custom spinner. Under reduced motion it settles to the assembled mark, which shows the brand rather than ongoing work, so any surface using it as a work cue must pair it with text.
- **Honour reduced motion everywhere, desktop included.** On the web, read `prefers-reduced-motion`. On desktop, read the platform signal where the host exposes it and an app preference (`MotionSettings { reduced_motion: true }`) where it does not. Whichever surface introduces motion owns the still fallback, and the still frame must carry the same information (for flow direction, an arrowhead rather than a bare edge).

## Citing this page

Block any pull request that introduces post-input latency, decorative motion, or silent >100 ms work with a link here. Budgets are verified visually until automated telemetry is instrumented; treat any measured regression as a regression rather than a debate.

## Evidence

[ADR 0010](../decisions/0010-speed-budgets-as-policy.md) and [ADR 0012](../decisions/0012-brand-motion-on-brand-surfaces.md) (brand-surface carve-out and the data-surface depiction amendment). Shipped practice in Brightfield includes brush re-dispatch on release, reload and save outcomes surfaced in the Log dock, and continuous-drag gated on throttling and cancellation.
