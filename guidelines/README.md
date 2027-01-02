# Guidelines

Normative design rules that tokens cannot carry. Each page is short, imperative, and citable in review: "this violates `speed.md`" is a complete review comment.

| Page | Governs |
|---|---|
| [identity.md](identity.md) | Crisp Studio visual base: floating rails over a flush working canvas, one title and at most one filled button per screen, Cobalt only on interaction, data owns colour, light-first theme, Anybody display-only, and tracked brand mark and motion. |
| [density.md](density.md) | Dense by default with no modes: 12px UI base, 11px chart labels, the dense row-height ladder, airier chrome control rungs, and `tnum` at table scope. |
| [speed.md](speed.md) | Performance and motion budgets: next-frame feedback, the 100 ms honesty line, bounded UI motion tiers, reduced-motion snap parity, and zero idle repaints. |
| [colour.md](colour.md) | Colour by job: column kinds, status, and chart marks; Harbour order as a colour-blind safety mechanism; Cobalt vs Harbour separation; map backdrops; the validator gate; and Mosaic portability. |
| [typography.md](typography.md) | Three typefaces (Inter, JetBrains Mono with `CALT_OFF`, and Anybody), upstream builds only, and OpenType features by scope. |
| [icons.md](icons.md) | Tabler icons across surfaces, framework internals exempt, and one binding module per surface. |
| [chrome.md](chrome.md) | Softened 5/6/10/14 px corners, square data rows and docked sheets, concentric 4 px list insets, 12 px floating rail insets, inset focus rings, keycaps, three row states, line tabs, and 0.5 px rings with diffused elevation. |
| [attention.md](attention.md) | Five complete component states, zero layout jump, roving single-Tab-stop keyboard navigation, strict `Escape` unwind stack, keyboard-only focus rings, micro-formatting, and reduced-motion and zero-idle-repaint invariants. |

## Related records

- Decision records: [decisions/](../decisions/) (ADRs 0001 to 0013)
- Generated token reference and measured contrast tables: [reference/tokens.md](../reference/tokens.md)
- Palette validation pipeline and evidence: [validation/](../validation/)
- Tracked brand mark and motion files: [meridian-design/brand/](../meridian-design/brand/)
