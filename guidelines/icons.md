# Icons

**Tabler everywhere; framework internals exempt** (ADR 0009 + update).

## Rules

- **Tabler is the icon language** — outline style primary, filled variants for selected/toggle states. 24px grid, 2px stroke, `currentColor`.
- **Framework internals keep their bundled icons.** fumadocs UI imports `lucide-react` internally (chevrons, checks, ✕ — visually identical to Tabler). `lucide-react` therefore stays a dependency and must never be "cleaned up"; it is not a second icon set, it is component plumbing.
- **One binding module per surface.** Icon names resolve to components in exactly one place — on the web, `lib/icon-map.tsx` binds the finetype type-icon vocabulary (kebab names → Tabler components, null → the domain-coloured dot). Never bind names ad hoc at call sites. On the desktop the binding is `meridian_egui::icons::Icon::by_name`, and the manifest carries every icon name the finetype taxonomy gives a type, plus one icon per type family and per storage type for the types it names none for; `tests/icon_drift.rs` fails if any of them goes missing. What a surface draws for a type with no icon (the web's dot, the desktop's family icon) stays that surface's call.
- **Rust ingest**: strip Tabler's invisible bounding-rect path, flatten to kurbo paths; stroke-width stays a live attribute.
- **Web build**: `@tabler/icons-react` is a 6k-module package, and Next.js optimises its imports by default, so web sets no `optimizePackageImports` entry for it.
- **Reuse the name precedents.** Non-1:1 Lucide→Tabler choices were settled in web PR #42 (BarChart3→IconChartBar, Sigma→IconSum, Info→IconInfoCircle, BookOpen→IconBook, FileJson2→IconJson, …) — follow them, don't re-derive.
- **Missing a glyph?** Check Tabler first (5,000+); if genuinely absent, Carbon's icon taxonomy is the *naming and coverage checklist* for drawing a new glyph in Tabler style — never mix Carbon's rendered icons in.

## Evidence

ADR 0009 (+ 2026-07-17 and 2026-12-25 updates). Shipped: web PR #42 (full migration, measured set comparison in the ADR's research trail).
