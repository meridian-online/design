# Density

Dense by default, no density modes (ADR 0005). Meridian is built for analysts who want more on screen; density is a value, not a setting.

## Rules

- **12px UI base.** Workspace chrome text (sidebars, tabs, panels, logs) sits at 12px; the desktop theme takes its body, button and monospace sizes from `typography::UI_SIZE`, which is 12. Chart axis/tick labels sit one step below at 11px.
- **No compact/comfortable toggle.** A mode multiplies every component spec by two and the default still has to be chosen. Choose once, dense.
- **The row-height ladder** — pick a rung, never invent a height:
  | rung | px | use |
  |---|---|---|
  | dense | 20 | hot dense lists (leaderboard-class); the unified data table (virtualised grids) |
  | grid | 24 | rows carrying their own inline pointer controls (menu option rows, pickers) |
  | preview | 36 | preview tables |
  | comfortable | 46 | settings, navigation lists |
- **Chrome controls sit on their own ladder, keeping data rows dense.** Chrome buttons, text fields, segmented controls, section headers, and vertical tabs use dedicated chrome rungs (`CHROME_SM` 24px, `CHROME_MD` 28px, `CHROME_LG` 32px, with `CHROME_PAD_X` 10px horizontal padding on standard buttons and segmented options), and title, ribbon, and status bands sit at `BAND_HEIGHT` (36px). Data rows stay on the dense row-height ladder above (`20 / 24 / 36 / 46`) and keep their in-row control bindings (`HEIGHT_XS` 18, `HEIGHT_SM` 20, `HEIGHT_MD` 24, `HEIGHT_LG` 30).
- **Tabular figures at table scope, never globally.** Wherever digits align vertically — tables, tick labels, stat columns — apply tabular numerals + slashed zero (`ui-numeric` utility on web; `TNUM` + `ZERO` features in the crate). Prose keeps proportional figures.
- **Density comes from the face, alignment from the feature.** The lesson Rill learned in production: a monospace UI font is not the way to align numbers — the characters are too wide and read as "technical". A narrow proportional sans plus `tnum` gives density *and* alignment.
- **Right-align numeric columns.** Tabular figures align digits; right alignment aligns magnitudes.

## Evidence

ADR 0005 + its Phase 2 resolution. Values shipped in `meridian-design` (`typography.rs`, `spacing.rs`); the 12px base confirmed in-app (Brightfield #62 eyeball).
