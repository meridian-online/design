# Icons

Meridian uses Tabler icons across every surface, with framework-internal plumbing exempt ([ADR 0009](../decisions/0009-icons-tabler-everywhere.md)). Cite this page in review when a call site binds icons ad hoc or mixes a second icon set into product chrome.

## Rules

- **Tabler is the icon language:** outline style primary, filled variants for selected and toggle states, on a 24px grid with a 2px stroke and `currentColor`.
- **Framework internals keep their bundled icons.** Fumadocs UI imports `lucide-react` internally for chevrons, checks, and close marks that are visually identical to Tabler. Keep `lucide-react` as a dependency rather than trying to remove it: it is component plumbing rather than a second icon set.
- **One binding module per surface.** Resolve icon names to components in one place only, never ad hoc at call sites. On the web, `lib/icon-map.tsx` binds the FineType type-icon vocabulary (kebab names to Tabler components, `null` to the domain-coloured dot). On desktop, `meridian_egui::icons::Icon::by_name` holds the binding, and the manifest carries every icon name in the FineType taxonomy plus one icon per type family for types with no icon in the taxonomy and one per storage type for unlabelled columns; `meridian-egui/tests/icon_drift.rs` fails if any icon goes missing. Each surface decides what to draw for a type with no icon (a dot on the web, a family icon on desktop).
- **Rust ingest:** strip Tabler's invisible bounding-rect path and flatten glyphs to `kurbo` paths while keeping `stroke-width` as a live attribute.
- **Web build:** `@tabler/icons-react` is a 6k-module package whose imports Next.js optimises by default, so web configures no `optimizePackageImports` entry for it.
- **Reuse settled Lucide-to-Tabler name mappings:** follow existing non-1:1 choices (such as `BarChart3` to `IconChartBar`, `Sigma` to `IconSum`, `Info` to `IconInfoCircle`, `BookOpen` to `IconBook`, and `FileJson2` to `IconJson`) rather than re-deriving them; check `lib/icon-map.tsx` and [ADR 0009](../decisions/0009-icons-tabler-everywhere.md) before mapping another icon.
- **Missing a glyph?** Check Tabler first (5,000+ icons). If a glyph is genuinely absent, use Carbon's icon taxonomy as the naming and coverage checklist for drawing a new glyph in Tabler style; never mix rendered Carbon icons into the set.

## Evidence

[ADR 0009](../decisions/0009-icons-tabler-everywhere.md) (with 2026-07-17 and 2026-12-25 updates), including the measured icon-set comparison in its research trail, and `meridian-egui/tests/icon_drift.rs`.
