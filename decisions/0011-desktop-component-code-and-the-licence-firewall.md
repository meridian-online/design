---
status: accepted
date-created: 2026-07-20
date-modified: 2026-12-29
---
# 0011. Desktop component code lives here; the licence firewall holds

## Context and Problem Statement

ADR 0002 declined a component layer at two-consumer scale and assigned desktop components to the host library (gpui-component). Brightfield is now migrating off GPUI onto egui + Vello, which voids that premise on the desktop half: egui ships roughly fifteen primitive widgets and no system at all, so there is no host library left to defer to.

An audit of the desktop shell's own chrome code shows what the resulting vacuum produced. In the shell's single largest source file alone, a private shadow palette of **39 hard-coded colour literals across 10 distinct values**, with **zero** occurrences of Maritime; the interaction accent had drifted to a generic azure at ~83% saturation where Maritime sits at 35%. One concept, focus/selection, rendered five different ways. Seven empty states with seven treatments. One modal card copied four times at widths 560/480/520/480. `meridian_design::spacing` imported zero times, with row heights redeclared in four places that agree only by coincidence. Zero Tabler icons against ADR 0009.

Those counts are a dated snapshot, and they are scope-sensitive, so they are stated with their reproduction: they are occurrences of the Rust integer form `0x` followed by six hex digits — not the CSS `#rrggbb` form, which does not appear — in the app shell's main source file as of 2026-07-20. Widening the scope raises the total; sweeping in the generated sequential and diverging ramp tables, which are legitimately literal, raises it much further. The finding is not the total but the shape: a chrome palette maintained by hand, in one file, that had drifted clear of the token crate without anything noticing.

The root cause was upstream of the app. **At the time of that audit** `meridian-design/src/spacing.rs` still carried an unfulfilled "Phase 1" TODO, and the crate held 214 colour values and six dimension values — no radii, no control heights, no focus geometry, no elevation, no durations. A consumer cannot import geometry that was never defined, so it invents it, eleven values at a time. Work to close that gap — the geometry, state and semantic token layer this ADR calls for — is in flight in parallel with this record; the audit numbers above are a dated snapshot of the condition that motivated the decision, not a claim about the crate's present contents.

## Considered Options

- **A second crate here** — `meridian-egui`, adapter + primitives, alongside the token crate
- **Primitives in the application repo** — each app owns its own widget layer
- **Nothing; grow tokens only** — assume better tokens close the gap alone
- **A cross-platform component system** — one abstraction serving web and desktop

## Decision Outcome

Chosen: a new sibling crate **`meridian-egui`** in this repo, depending on `meridian-design` and `egui` and nothing else. ADR 0003 already anticipated the egui adapter as "a third thin emitter", and emitters live here. The token crate's own contract is unchanged; it grows a geometry/state/semantic layer, but stays plain `Copy` structs, MIT, dependency-free.

**Tokens alone were never going to close it.** Eleven invented colour values are a symptom; five focus treatments and four modal widths are not values a token file can supply, because the decision they encode is a *shape*, not a number. Radii and control heights belong in the token crate; the widget that consumes them consistently does not.

**What does not move.** The application's information architecture — its dock model, its pane/panel/toolbar/status contracts, its picker and modal layers — stays in Brightfield and is never exported. A design system that owns an application's IA is the same mistake as a design system that owns nothing: both put the decision in the wrong repo. **Web keeps its own components** (shadcn on Base UI), explicitly and permanently. No npm package, no TypeScript build path in this repo. A cross-platform component abstraction serving both targets is rejected outright — the two hosts share a look, not a widget model.

### The licence firewall

Zed's `ui`, `ui_macros`, `theme`, `workspace`, `component` and
`component_preview` crates are **GPL-3.0-or-later** (verified 2026-07-20: each
of the six crates declares `license = "GPL-3.0-or-later"` in its own
`Cargo.toml`, which is the citable fact — the `LICENSE-GPL` beside `crates/ui/`
is a symlink to the repository-root licence file and carries no separate
weight).
Their API shapes and interaction patterns may be read and reimplemented from
understanding. **No code, no enum bodies, no token values may be copied**, in
any quantity, including "just the variant names". GPUI itself is Apache-2.0;
the firewall is around the component layer built on it, which is where the
temptation lives.

rerun's `re_ui` is harvestable, with one correction to the obvious reading: its declared licence is `(MIT OR Apache-2.0) AND OFL-1.1` (verified 2026-07-20 on crates.io and in the crate's `Cargo.toml`). The **code** is dual MIT/Apache-2.0 and may be adapted **with attribution**; the OFL-1.1 term is there for the font binary the crate vendors (`data/Inter-Medium.otf`, shipped with its own `OFL.txt`), which we have no reason to take — Brightfield already carries its own Inter and JetBrains Mono under those fonts' own OFL terms (ADR 0005). Take patterns and code; leave the vendored font where it is.

### The primitive cap

**Cap: 15 primitives.** A primitive is earned by **three independent call sites**, or by a named product requirement that provably cannot be composed from existing primitives. Those are the only two doors.

A primitive that needs a third variant parameter was the wrong abstraction: inline it back to its call sites and delete it. This is a rule, not a sentiment — write the deletion into the same PR that discovers the third variant.

Without the cap this layer becomes exactly the maintenance burden ADR 0002 correctly rejected, arriving one reasonable-sounding addition at a time. The cap is the mechanism that lets us say yes to components without saying yes to a component gallery.

### The crate-boundary test

Anything that is **pure data**, or that the web `tokens.css` emitter needs, lives in `meridian-design`. Anything that **names an `egui` type** lives in `meridian-egui`. The test is mechanical — a compiler error, not a judgement call — and it is exercised continuously by two live consumers rather than by appeal to a hypothetical future port.

### Consequences

- Good, because the shadow palette has somewhere to go: one accent, one focus treatment, one empty state, one modal width, defined once.
- Good, because the firewall is written down before the first widget is drafted, when honouring it is free.
- Good, because the boundary is enforced by the build rather than by review attention.
- Neutral, because this repo comes to ship two crates rather than one, and the release ritual, CI matrix and README have to account for both.
- Bad, because a component layer is a standing maintenance cost that ADR 0002 was right to fear. The cap is the whole answer to that, and it only works if it is enforced against a proposal someone wants.

### Update (2026-11-22 — the cap becomes an inventory)

The cap counted components and could not say which ones existed or why. A reviewed list can, so the cap is replaced by one.

**Narrows:** "Cap: 15 primitives" is removed. There is no number.

**Still stands:**

- The two doors: three independent call sites, or a named product requirement that provably cannot be composed from existing components.
- A component that needs a third variant parameter was the wrong abstraction: it is inlined back to its call sites and deleted in the same pull request that finds the third.
- The licence firewall and the crate-boundary test, untouched.

**Added:**

- A component admitted by a product requirement is a general shape, named for what it is, not for the one surface that asked for it.
- `meridian-egui/INVENTORY.md` lists every component and every composed piece, one row each, with its door and its call sites or its requirement. A test fails when the crate's public surface and the inventory disagree in either direction, so a public item cannot arrive or leave without its row.

**Defined:** a variant parameter is an argument that selects among looks of one component, such as a weight or a rung. Content (an icon, a keycap, a count) and state (unavailable, selected, open) are not variants. By that reading `button` has two, its weight and its rung, and no component here has three.

**Defined:** for the call-sites door, a shape the consumer builds by hand at three or more independent places counts as three call sites for the component that replaces it. The owner admitted `button` and `text_field` on that reading, earned by Brightfield's 32 hand-built buttons and 14 hand-built text inputs.

The inventory has three kinds of row, so that the test covers the crate's whole public surface:

- **component**: its door, and its call sites or its requirement in plain words. The components that existed before the inventory are entered as admitted under this ADR, each with the Brightfield surfaces that call it.
- **composition**: what it is composed from.
- **helper**: a public function or type that draws no component of its own, such as `focus_ring`, `slider_colours`, `align_scope`, `tooltip_for_action`, `optically_centred_galley_top` and `overlay_frame`.

ADR 0002's update mentions "a capped set of ~15 primitives"; it is left as written, and this update governs.

### Update (2026-12-23 - a loading cue, and a JSON reader with it)

`loading` joins by the requirement door: the consumer waits behind the host's own spinner in three places, and `guidelines/speed.md` says the cue is the Meridian mark forming. It is the first component that reads a file. It evaluates the tracked Lottie at run time, so the animation has one home and a change to it reaches the desktop without an edit here, and that takes `serde_json`. "Depending on `meridian-design` and `egui` and nothing else" narrows accordingly: `meridian-egui` may carry a small, permissively licensed reader where the other choice is a second copy of a tracked asset. The token crate stays dependency-free.

### Update (2026-12-29 - bounded animation state keyed by egui::Id)

`meridian-egui` now carries bounded transition state for interactive motion (ADR 0010's update).

- **Narrows:** components stay free of caller-owned application state (open, selected, cursor, and popover visibility remain in the caller), while storing transient, strictly bounded transition state (`TransitionState`, `animate_eased`, `row_highlight_scope`) keyed by `egui::Id` in egui's temporary context memory, alongside context-scoped `MotionSettings { reduced_motion }`.
- **Stands:** every transition snaps at `t >= 1.0` and stops calling `request_repaint()` so settled surfaces incur zero idle repaints; reduced motion snaps on frame zero with zero repaints; the licence firewall, crate-boundary test, inventory gate (`meridian-egui/INVENTORY.md`), two-door rule, and dependency-free token crate are unchanged.
