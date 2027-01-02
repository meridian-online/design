---
status: accepted
date-created: 2026-09-29
date-modified: 2027-01-02
---
# 0013. Square chrome: a rule and a bar do what a corner and a wash did

## Context and Problem Statement

The chrome drew corners of 3, 6 and 8 px on a chip, a control and a panel. Its focus ring sat 1px outside the control, rounded to stay concentric with it. A card that floats cast a soft shadow, 2 down with 8 of blur, and a modal's was 8 down with 24. A row under the cursor was an accent wash with a 1px accent border, and tabs were a segmented capsule or words over a thin rule.

A prototype of the desktop app was built in that look and in a square one and driven in both, and the website was captured page by page in both. The square look was chosen. The system carried nothing that could draw it: every radius was above zero, the ring's geometry assumed it sat outside the control, the shadows were blurred, and there was no token for a row's bar, a tab's bar or a keycap's foot. A consumer that wanted the square look would have had to invent those values, which is the drift ADR 0011 exists to stop.

## Considered Options

- **Keep the rounded look** — corners, an outset ring, soft shadows, an accent wash under the cursor.
- **Square chrome** — no corners; a rule, a bar and a hard shadow carry what the corners and the washes carried.

## Decision Outcome

Chosen: square chrome. ADR 0004 stands — chrome stays quiet, and the accent stays on what the user can act on or has selected. The elevation rule stands too: the working plane casts nothing, and only an overlay and a modal cast a shadow, a modal's more than an overlay's.

| Thing | The square look | Token |
|---|---|---|
| A corner | 0 on a chip, a control and a panel | `radius::{CHIP, CONTROL, PANEL}`, `--m-radius-*` |
| What stays round | A mark that holds no icon and no word: a dot, a ring, a spinner, a slider's thumb | `radius::FULL` |
| The focus ring | 2px in the focus ink, inside the control's edge, square. Nothing is reserved outside the box | `focus::RING_WIDTH`, `RING_OFFSET` and `RING_BLEED` at 0 |
| The ring on a solid fill | 1px in the on-solid ink, 1px in from the edge | `focus::RING_WIDTH_ON_SOLID`, `focus::RING_INSET` |
| A key hint | A keycap: the sunken fill, a hairline on its top and sides, a 2px foot a step darker | `control::KEYCAP_FOOT_WIDTH`; `borders.subtle`, `borders.default_` |
| A row at rest | No fill | — |
| A row under the pointer | The hover fill | `rows.hover_background` |
| A row under the cursor | Grey step 4, and a 3px bar on its leading edge in the focus ink | `rows.cursor_background`, `rows.cursor_bar`, `control::ROW_BAR_WIDTH` |
| Tabs | Words in a row over one rule, a 2px bar under the open one | `tabs.active_bar`, `control::TAB_BAR_WIDTH` |
| A field | The sunken fill over a 1px rule; 2px in the focus ink while it has the keys | `surfaces.sunken`, `borders.focus` |
| A card on the plane | A hairline, no shadow | `Elevation::Raised` |
| A card that floats | A 1px rule and a shadow with no blur, offset 3 by 3; a modal's 6 by 6 and darker | `Elevation::{Overlay, Modal}`, `--m-shadow-*` |

The radius rungs keep their names and read 0. A consumer that reads a rung in its own painter goes square with no edit, and the rung is the slot a later look would fill. The ring is drawn inside the edge, so it lands on the control's own fill rather than on the plane, and `tests/chrome_gate.rs` measures the focus ink against every fill a ring or a bar lands on. On the accent's solid fill the focus ink measures under 3:1, which is why the ring there changes ink, and the gate holds both halves of that. The bars take the focus ink where a caller passes none; a caller may pass its own.

The selection wash (`rows.selected_background`) stays, square, for a toggle that is on and a range that is brushed. It is no longer how the cursor is drawn.

### Consequences

- Good, because a consumer that reads the rungs, the ring and the elevations goes square by taking the new revision, with no edit of its own.
- Good, because a ring drawn inside the edge cannot be clipped by a parent or overlap a neighbour, so a layout reserves nothing for it and there is one ring rather than an outset one and an inset exception.
- Good, because the square look is stated here once, and a consumer draws it from tokens rather than from a copy of a prototype's values.
- Bad, because the website's token block is compared byte for byte with this repository's `main`, so its check fails from the moment this lands until the block is spliced again.
- Bad, because a pill and a tag read alike once both are square; they differ by size and by the pointer.
- Bad, because the keycap's foot is faint: `borders.default_` on the sunken fill measures 1.53:1 in light and 1.92:1 in dark. A key hint takes no input, so the 3:1 floor for a control's boundary does not bind it.
- Bad, because `borders.control` on the fill under the cursor measures 2.86:1 in light, under the 3:1 floor. No control with a drawn boundary sits in a row under the cursor today, so the gate holds text and the focus ink on that fill and not the control boundary; a control placed there reopens this.
- Neutral, because the website's own corners come from its own `--radius`, not from these tokens, and follow in the website's own change.

### Update (2026-11-22 — a small corner returns)

Square at every right angle was ruled for a look that was drawn and driven as a prototype. Seen against the product it now has to sit beside, the ruling was relaxed. The amount was chosen from a corner switch on the component sheet, against measurements of a comparable app, whose small controls round by 2px and whose everything else rounds by 3px.

| Token | Was | Is | Rounds |
|---|---|---|---|
| `radius::CHIP` | 0 | 2 | keycap, status pill, timeline bar, a tab's close control |
| `radius::CONTROL` | 0 | 3 | button, text field, segmented control, focus ring |
| `radius::PANEL` | 0 | 3 | popover, menu, modal card, banner, toast, an inspector or step list as a card |
| `radius::FULL` | 9999 | 9999 | a dot, a ring, a spinner, a slider's thumb |

- **Narrows:** "no corners". Chips, controls and cards take the radii above. These are smaller than the 3, 6 and 8 the decision retired.
- **Stands:** everything else decided above. The focus ring is a 2px rule inside the control's edge and follows the control's corner. Overlays cast a hard shadow with no blur. A cursor is a fill and a bar. Tabs are line tabs.
- **Stays square:** rows and their hover, cursor and selection fills; every bar (a line tab's, a cursor's, a progress bar along a foot); every hairline; data marks, including the distribution bar's bins; bands that run edge to edge. A shape that stays square reads `radius::NONE`, never a rounding rung, so it does not round the next time a rung moves.
- **Joined cells round only their outer corners:** the ribbon's open tab at the top, a vertical tab's current place on the side away from the canvas. A text field rounds its top corners and keeps its rule straight.

The keycap is now one rounded box with its hairline on three sides and a 2px foot that follows the box's bottom corners.

Consumers read the radius tokens in their own painters, some of them for row fills and selection washes that were square only because the rungs were 0. Each consumer therefore moves its row fills, bars and edge-to-edge bands to `radius::NONE` (`--m-radius-none` on the web) in the same change as its bump.

A second path reads no token, so a search for the rungs will not find it. `theme::apply` gives egui's own widgets the control corner, and egui's `selectable_label`, `selectable_value` and stock menu buttons draw their fills with it. A row built from those widgets would round its hover and selection fills by 3 after the bump. The consumer redraws such a row with `list_row` or `menu_item`, or sets `corner_radius(radius::NONE)` on it; at the bump, a selectable row's selected fill should paint with a zero corner.

### Update (2026-12-04 — dark's sunken fill moves one step down)

Dark's sunken fill was grey step 2, which sits a shade *above* dark's raised plane (1.03:1). A text field on a card barely showed its fill; the website had to drop a panel wash to keep its fields visible. Dark's sunken fill is now grey step 1 (`#0d0c0c`), 1.06:1 under the raised plane, near light's 1.08:1. `tests/chrome_gate.rs` holds both modes to sit below the raised plane by at least 1.05:1.

- **Narrows:** the measure in the consequences above. The keycap's foot on the sunken fill now measures 2.12:1 in dark (1.53:1 in light is unchanged). Every ink on the sunken fill gains contrast.
- **Stands:** everything else. A field is still a sunken fill over a 1px rule, and a keycap still sits on the sunken fill.
- **Costs:** dark's sidebar is also grey step 1, and dark's app plane measures 1.00:1 against it, so a field placed straight on either in dark shows its rule and not its fill. The rule clears 3:1 there, so the field is still found. Light keeps its fill on both.

### Update (2026-12-29 - softened corners, warm surface rings, diffused elevation, and concentric list insets)

Live interactive evaluation across the desktop shell and web surfaces settled on softer corners, whisper-thin warm surface rings paired with diffused shadows, concentric list insets, and rounded graph fork bends while keeping data surfaces square.

| Token | Was | Is | Rounds / draws |
|---|---|---|---|
| `radius::CHIP` | 2 | 5 | keycap, status pill, timeline bar, tab close control, compact `24px` spine step-row (`2x1px` inset) state fills, and `24x24` thin step-mark (`1px` inset) focused pill |
| `radius::CONTROL` | 3 | 6 | button, text field, segmented control track (with concentric `4px` inset pill), focus ring, inset menu/vertical-tab row highlight |
| `radius::PANEL` | 3 | 10 | popover, menu, modal card, banner, toast, card, floating sheet |
| `radius::NONE` | 0 | 0 | data-grid rows, table cells, full-width bands, line-tab and cursor bars, hairlines, data marks, viewport-docked sheets |
| `radius::FULL` | 9999 | 9999 | dot, ring, spinner, slider thumb |
| `elevation::SURFACE_RING` | 1 (hairline) | 0.5 | warm surface ring around cards, sheets, controls, overlays, and modals |
| `control::HAIRLINE` | 1 | 1 | grid rules, dividers, field underlines, and distribution bars (unchanged) |
| `spacing::LIST_INSET` | 0 | 4 | concentric inset padding on menus (`Popover::show_menu`) and vertical lists (`10 - 4 = 6` inner radius) |

- **Narrows:** corners move from `2 / 3 / 3` to `5 / 6 / 10` (`radius::{CHIP, CONTROL, PANEL}`); hard zero-blur shadows are replaced by a `0.5px` warm surface ring (`elevation::SURFACE_RING`, `--m-surface-ring`) plus diffused multi-layer shadows across cards, controls, overlays, and modals (`--m-shadow-card`, `--m-shadow-card-hover`, `--m-shadow-control`, `--m-shadow-control-hover`, `--m-shadow-overlay`, `--m-shadow-modal`). Light shadows use warm primary ink at low alpha; dark shadows pair a subtle warm ring (`0.11` to `0.18` alpha) with a deeper black diffused drop. A progress bar along the foot of a rounded control (`run_status`) clips to the control's `radius::CONTROL` corners (`.rs.a { overflow: hidden }`) instead of overhanging square ends.
- **Added:** `control::HAIRLINE` (`--m-hairline`, `1px`) stays separate from `elevation::SURFACE_RING` (`--m-surface-ring`, `0.5px`) so grid rules, dividers, field underlines, and distribution bars stay crisp at one pixel while surfaces wear the half-pixel ring. Menus (`Popover::show_menu`) and vertical lists use `4px` concentric inset padding (`spacing::LIST_INSET`, `--m-list-inset`) with a `6px` (`radius::CONTROL`) gliding row highlight pill so highlights and focus rings never clip against `10px` panel corners; general popovers (`Popover::show`) sit flush around their body and reason popovers carry `SPACE_5` / `SPACE_4` padding. Protocol graph fork bends use rounded `6px` orthogonal bends (dashed for dormant paths, solid for taken paths).
- **Stands:** `radius::NONE` (`0px`) on data-grid rows, table cells, full-width bands, line-tab and cursor bars, hairlines, data marks, and viewport-docked sheets (all of which cast no shadow via `Elevation::Flat`); `radius::FULL` on round marks; the 2px inset focus ring inside the edge (1px inset in on-solid ink on solid fills); keycaps with a 2px foot (now `16px` tall, `6px` inset in a `28px` `CHROME_MD` control); three row states and line tabs; warm neutral chrome hue and Maritime accent.

### Update (2027-01-02 - floating chrome rails over a flush workspace)

Alongside Crisp Studio (ADR 0004, 2027-01-02 update), window chrome adopts a **Floating Rails + Flush White Workspace** spatial grammar.

| Token | Value | Use |
|---|---|---|
| `radius::FLOATING_PANEL` (`--m-radius-floating-panel`) | `14px` | Lifted floating chrome rails (Welcome sidebar, Protocol spine, Inspector rail) |
| `spacing::FLOATING_INSET` (`--m-floating-inset`) | `12px` | Outer window margin around lifted floating chrome rails |
| `Elevation::FloatingPanel` (`--m-shadow-floating-panel`) | `0.5px` ring + `0 4px 16px` light / `0 6px 24px` dark drop | Soft diffused separation of `#f8f9fb` / `#16181e` floating rails over `#ffffff` / `#111317` workspace |

- **Added:** `radius::FLOATING_PANEL` (`14px`), `spacing::FLOATING_INSET` (`12px`), and `Elevation::FloatingPanel` give sidebars, Protocol spines, and Inspector rails distinct lifted card geometry while docked multi-pane working canvases (grid, chart, graph splits) sit flush on `surfaces.app` separated by `1px` hairlines and splitters.
- **Narrows:** the 2026-12-29 warm-neutral hue and Maritime accent notes now follow ADR 0004's Crisp Studio cool-neutral slate and Cobalt accent (with `#091426` on-solid focus ring and keycap ink on dark Cobalt solids).
- **Stands:** `5 / 6 / 10 px` control/chip/panel corners, `4px` concentric menu/list insets, `0.5px` surface rings vs `1px` hairlines, `24 / 28 / 32 px` chrome control rungs, square data-grid rows and docked sheets (`radius::NONE`, `Elevation::Flat`), rounded `6px` graph fork bends, `2px` inset focus rings, keycap geometry, three row states, and line tabs.
