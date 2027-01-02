# Guidelines

The rules tokens can't carry. Each page is short, imperative, and citable in a review — "this violates `speed.md`" is a complete comment.

| Page | One line |
|---|---|
| [identity.md](identity.md) | Crisp Studio visual base: floating rails over a flush working canvas; one title and at most one filled button to a screen; Cobalt only on interaction; data owns colour; light-first; Anybody display-only; the mark and its motion. |
| [density.md](density.md) | Dense by default, no modes: 12px UI / 11px chart labels, the dense row ladder, airier chrome control rungs, `tnum` at table scope. |
| [speed.md](speed.md) | The budgets: next-frame feedback, the 100 ms honesty line, bounded UI motion tiers, reduced-motion snap, zero idle repaints. |
| [colour.md](colour.md) | A column's kind, a status or a chart's marks, and nothing else; colour by job; the Harbour order is a safety mechanism; Cobalt vs Harbour separation; map backdrops; the validator gate; Mosaic portability. |
| [typography.md](typography.md) | Inter + JetBrains Mono (+`CALT_OFF`) + Anybody; upstream builds only; features by scope. |
| [icons.md](icons.md) | Tabler everywhere; framework internals exempt; one binding module per surface. |
| [chrome.md](chrome.md) | Softened 5/6/10/14 px corners, square rows and docked sheets, concentric 4 px list insets, 12 px floating rail insets, the ring inside the edge, the keycap, three row states, line tabs, 0.5 px rings and diffused elevation. |
| [attention.md](attention.md) | Five complete states, zero layout jump, roving single-Tab-stop keyboard nav, strict `Escape` unwind stack, `:focus-visible` rings, micro-formatting, and reduced-motion / zero-idle-repaint invariants. |

Decisions behind these pages live in `../decisions/` (ADRs 0001–0013); palette evidence in `../validation/`; the mark itself in `../meridian-design/brand/`.
