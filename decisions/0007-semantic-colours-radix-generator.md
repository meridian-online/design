---
status: accepted
date-created: 2026-07-16
date-modified: 2027-01-02
---
# 0007. Semantic colours: Radix-shaped scales generated from Meridian seeds

## Context and Problem Statement

The system needs semantic colours (success/warning/error/info) and full neutral/accent scales with well-defined usage steps, coherent with warm neutrals (OKLCH hue ~60–80) and Maritime — in light and dark.

## Considered Options

- **Radix Colors scales adopted as-is** — proven 12-step anatomy, but its warm gray ("sand") measures OKLCH hue ~85–107: slightly yellow-green of the Meridian cream
- **Radix-shaped scales generated from our own seeds** — vendor the MIT `generateRadixColors` function (radix-ui/website repo; pure function, computes internally in OKLCH; takes accent + gray + background seeds)
- **Fully bespoke ramps** — maximum coherence, most work, no proven anatomy

## Decision Outcome

Chosen: generate Radix-shaped scales from Meridian seeds — Maritime as accent, a true hue-70 warm cream as the gray seed, plus red/amber/green/blue role seeds. We inherit Radix's proven 12-step semantics (1–2 app backgrounds, 3–5 component states, 6–8 borders, 9–10 solids, 11–12 text) and identical light/dark step meaning, while every scale is actually Meridian's. The generator is vendored into `validation/` and run offline; outputs are committed, not computed at build time. Caveat carried from Radix: bright scales (yellow/amber/sky/mint) design step 9 for black foreground text — warning badges must respect this.

### Consequences

- Good, because step semantics give the token layer its usage grammar for free, and theme switching is a scale swap with stable step meaning.
- Good, because the generator is a single MIT file with two small deps — scriptable, no service dependency.
- Neutral, because `@radix-ui/colors` itself is in stable/maintenance mode (3.0.0 since Oct 2023) — acceptable since we vendor the generator, not the palette.

### Update (2027-01-01 - muted text leaves the scale)

Muted text was grey step 10, held to 3:1 as ink for text that repeats something shown elsewhere. In use it carries captions, counts and ages that a reader relies on, and it measured 4.14:1 on a light sheet and 4.31:1 on a dark one, under the 4.5:1 WCAG AA sets for body text.

No step serves. Step 10 is a solid step and step 11 is already secondary text. `semantic::Text::muted` is now a mix of the two, the quietest that clears 4.5:1 on every sheet, overlay, row state and hue tint: `#67635f` in light (5.80:1 on a sheet) and `#9d9894` in dark (6.43:1). `tests/chrome_gate.rs` holds both the floor and the place between the steps.

- **Narrows:** the semantic layer may name an ink between two steps where a measured floor needs one. The scales themselves stay generated and are never hand-edited.
- **Still stands:** everything else. Placeholder ink stays on step 9 at 3:1, for hints inside empty controls. Disabled ink, the control border and the not-run mark do not move.
- **Costs:** in light, muted sits close to secondary (5.80:1 against 6.45:1 on a sheet), so size and place carry more of the difference. Light's hovered frame is out of muted's reach, since secondary itself measures 4.75:1 there, so the run status's quiet words take secondary under the pointer.

### Update (2027-01-02 - cool-neutral slate and Cobalt scales, dark Cobalt ink decoupling)

To support Crisp Studio (ADR 0004, 2027-01-02 update), `validation/scales.mts` regenerates all twelve-step scales over `#ffffff` (light) and `#111317` (dark) from a cool-neutral slate gray seed (`oklch(50% 0.012 255)`, `#5f646a`) and mode-tuned Cobalt accent seeds (`#2563eb` light, `#60a5fa` dark), keeping the validated red, amber, green, and blue role seeds unchanged.

- **Cobalt vs Harbour series 1 separation:** Primary Cobalt (`#2563eb` light, `#60a5fa` dark) stays perceptually distinct from Harbour series 1 (`#0083c4` light, `#0b89c8` dark) under both normal vision (`dE >= 10.0`) and red-green CVD (`>= 8.0`), gated in `tests/chrome_gate.rs` (`accent_cobalt_separates_from_harbour_series_one`).
- **Dark Cobalt foreground ink decoupling:** Dark Cobalt `#60a5fa` is bright enough that light text falls below 4.5:1 while dark `#091426` clears 7.25:1 (and 6.29:1 on press, 8.58:1 on hover). `DARK.text.on_solid_bright` and `DARK.role(Role::Accent).foreground` carry `#091426` (along with the on-solid focus ring and keycap inks), while `text.on_solid` stays `#ffffff` for dark `danger`, `success`, and `info` solids.
- **Control boundaries, placeholders, and muted text:** Both modes take `gray` step 10 for `borders.control` (and light takes step 10 for `text.placeholder` / `INK_LIGHT.ink_muted`) so every control boundary and empty-field placeholder clears 3:1 across `#ffffff`, `#f8f9fb`, `#f1f3f7`, and hovered/selected rows. `text.muted` sits between steps 10 and 11 at `#61666d` (light) and `#959ba8` (dark), clearing 4.5:1 on every surface, floating rail, row state, and chrome hue tint.
- **Harbour orange clears 3:1 on pure white:** Against `#ffffff`, Harbour slot 6 (`#dd7b2b`) rises to 3.02:1, leaving only gold (slot 2) and teal (slot 3) in the light-mode relief band.
- **Temporary compatibility aliases:** `scales::{MARITIME_LIGHT, MARITIME_DARK}`, `MARITIME`, `--meridian-maritime`, and `#hex` `--m-maritime-*` aliases mirror Cobalt until downstream consumers finish migrating to Cobalt and semantic accent tokens.
- **Still stands:** vendored offline Radix generation (never hand-edited scales), 12-step anatomy, WCAG 2.x relative-luminance gating, and unchanged Harbour, Viridis, `null_ink`, status, and column-kind hues.
