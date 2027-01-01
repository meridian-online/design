---
status: accepted
date-created: 2026-07-16
date-modified: 2027-01-01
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
- **Still stands:** everything else. Placeholder ink stays on step 9 at 3:1, for hints inside empty controls; disabled ink, the control border and the not-run mark stay on step 10 where they were.
- **Costs:** in light, muted sits close to secondary (5.80:1 against 6.45:1 on a sheet), so size and place carry more of the difference. Light's hovered frame is out of muted's reach, since secondary itself measures 4.75:1 there, so the run status's quiet words take secondary under the pointer.
