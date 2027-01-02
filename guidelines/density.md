# Density

Meridian is dense by default, with no density modes ([ADR 0005](../decisions/0005-typography-geist-dense-gated.md)). Cite this page in review when a surface adds a compact or comfortable toggle, invents a row height off the ladder, or misaligns numeric columns.

## Rules

- **12px UI base.** Workspace chrome text (sidebars, tabs, panels, logs) sits at 12px; the desktop theme takes its body, button, and monospace sizes from `typography::UI_SIZE` (12). Chart axis and tick labels sit one step below at 11px.
- **No compact/comfortable toggle.** Density modes double every component specification while still forcing a default choice. Choose dense once.
- **Chrome controls sit on their own ladder, keeping data rows dense.** Chrome buttons, text fields, segmented controls, section headers, and vertical tabs use dedicated chrome rungs (`CHROME_SM` 24px, `CHROME_MD` 28px, `CHROME_LG` 32px, with `CHROME_PAD_X` 10px horizontal padding on standard buttons and segmented options). Title, ribbon, and status bands sit at `BAND_HEIGHT` (36px). Data rows stay on the dense row-height ladder below (`20 / 24 / 36 / 46`) and keep their in-row control bindings (`HEIGHT_XS` 18, `HEIGHT_SM` 20, `HEIGHT_MD` 24, `HEIGHT_LG` 30).
- **Tabular figures at table scope, never globally.** Apply tabular numerals and slashed zero wherever digits align vertically, such as tables, tick labels, and stat columns (`ui-numeric` on the web; `TNUM` + `ZERO` features in `meridian-design`). Prose keeps proportional figures.
- **Density comes from the face, alignment from the feature.** Do not switch to a monospace UI font to align numbers: monospace glyphs are too wide and read as technical. A narrow proportional sans paired with `tnum` delivers both density and column alignment.
- **Right-align numeric columns.** Tabular figures align digits; right alignment aligns magnitudes.

## Row-height ladder

Pick a rung from the ladder rather than inventing a custom row height:

| Rung | Height (px) | Use |
|---|---|---|
| `dense` | 20 | Hot dense lists and the unified data table (virtualised grids) |
| `grid` | 24 | Rows carrying inline pointer controls (menu option rows, pickers) |
| `preview` | 36 | Preview tables |
| `comfortable` | 46 | Settings and navigation lists |

## Evidence

[ADR 0005](../decisions/0005-typography-geist-dense-gated.md) and its Phase 2 resolution. Token values ship in `meridian-design` (`typography.rs`, `spacing.rs`), with the 12px base verified in Brightfield.
