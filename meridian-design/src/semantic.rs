//! The semantic layer: what a colour is *for*, in framework-neutral form.
//!
//! Until now this vocabulary existed in exactly one place — the desktop theme
//! emitter, expressed in one framework's key names ("popover.background",
//! "tab_bar.segmented.background", …). That emitter's consumer is going away.
//! The vocabulary is the valuable part and it is not framework-specific, so it
//! lives here as plain `Copy` data (ADR 0003) and the emitters become what
//! they always should have been: renamings.
//!
//! Structure:
//!
//! - [`Surfaces`] — the planes a thing can sit on.
//! - [`Borders`] — the rules between them, including the one that is gated for
//!   contrast because it identifies a control.
//! - [`Text`] — ink slots, from primary down to disabled, plus on-solid and
//!   link.
//! - [`Role`] + [`RoleColours`] — the interaction roles, each carrying three
//!   instantiated [`StateSet`]s (background, foreground, border) across
//!   base/hover/active/selected/focus/disabled.
//! - Component families ([`Rows`], [`Tabs`], [`Scrollbar`], [`Editor`],
//!   [`DragDrop`], [`Feedback`], [`MarkInks`], [`KeycapInks`],
//!   [`ColumnShading`], [`StagePalette`], [`Containers`]) — the rest of the emitter's
//!   vocabulary, grouped by what it describes rather than by framework key.
//!
//! Step semantics follow ADR 0007 (Radix anatomy on Meridian scales): 1–2 app
//! backgrounds, 3–5 component states, 6–8 borders, 9–10 solids, 11–12 text.
//! Where this module deliberately departs from that grammar it says so at the
//! field.
//!
//! Contrast is gated in `tests/chrome_gate.rs` using the crate's own WCAG
//! helper (`validate::contrast`) — no second contrast model (that would
//! contradict ADR 0006/0007).

use crate::chrome::{INK_DARK, INK_LIGHT};
use crate::colour::{Rgba, StateSet};
use crate::scales::*;
use crate::viz::{CATEGORICAL_DARK, CATEGORICAL_LIGHT, KIND_DARK, KIND_LIGHT, STATUS};

/// True black. Not a token and not on any scale — the one paint that dims a
/// dark plane (every Meridian grey is warm, and a warm grey over a dark plane
/// lightens it). Named here so the dark scrim can say what it is instead of
/// spelling `0x00, 0x00, 0x00` inline.
const BLACK: Rgba = Rgba::from_u8(0x00, 0x00, 0x00, 0xff);

/// The place kind's cell inks (warm terracotta). The other three kinds take
/// their inks from a scale step or a flattened hue; no scale carries warm
/// terracotta. Light's ink sits near the uniform ~0.44 OKL lightness of the
/// other three light inks, and dark's ink sits at the lightness of the dark
/// scales' step 11 (~0.79 OKL). Both washes flatten the bar hue over
/// [`Surfaces::raised`] (4% in light, 6% in dark), matching the other kinds.
const PLACE_INK_LIGHT: Rgba = Rgba::from_u8(0x80, 0x39, 0x22, 0xff);
const PLACE_INK_DARK: Rgba = Rgba::from_u8(0xfd, 0x9e, 0x84, 0xff);

/// Crisp Studio recessed, floating-rail, overlay, Cobalt hover, dark Cobalt
/// foreground, and map backdrop anchors (ADR 0004 / ADR 0007 2027-01-02
/// update). Stated once here so the semantic layer and its emitters never
/// scatter literals.
const SUNKEN_LIGHT: Rgba = Rgba::from_u8(0xf1, 0xf3, 0xf7, 0xff); // #f1f3f7
const SUNKEN_DARK: Rgba = Rgba::from_u8(0x0d, 0x0f, 0x13, 0xff); // #0d0f13
const SIDEBAR_DARK: Rgba = Rgba::from_u8(0x16, 0x18, 0x1e, 0xff); // #16181e
const OVERLAY_DARK: Rgba = Rgba::from_u8(0x1b, 0x1f, 0x27, 0xff); // #1b1f27
const COBALT_HOVER_LIGHT: Rgba = Rgba::from_u8(0x1d, 0x4e, 0xd8, 0xff); // #1d4ed8
const COBALT_HOVER_DARK: Rgba = Rgba::from_u8(0x7b, 0xb4, 0xfc, 0xff); // #7bb4fc
const ON_COBALT_DARK: Rgba = Rgba::from_u8(0x09, 0x14, 0x26, 0xff); // #091426

/// Achromatic neutral at the luminance of dark `surfaces.raised` (`#171a21`),
/// used when blending the 6% resting green and warm terracotta column washes so
/// dark's cool blue-charcoal tint does not shift them off their hue families.
const NEUTRAL_RAISED_DARK: Rgba = Rgba::from_u8(0x17, 0x17, 0x17, 0xff); // #171717

const MAP_OCEAN_LIGHT: Rgba = Rgba::from_u8(0xf8, 0xfa, 0xfd, 0xff); // #f8fafd
const MAP_LAND_LIGHT: Rgba = Rgba::from_u8(0xe6, 0xeb, 0xf2, 0xff); // #e6ebf2
const MAP_STROKE_LIGHT: Rgba = Rgba::from_u8(0xff, 0xff, 0xff, 0xff); // #ffffff
const MAP_OCEAN_DARK: Rgba = Rgba::from_u8(0x12, 0x15, 0x1c, 0xff); // #12151c
const MAP_LAND_DARK: Rgba = Rgba::from_u8(0x24, 0x29, 0x34, 0xff); // #242934
const MAP_STROKE_DARK: Rgba = Rgba::from_u8(0x12, 0x15, 0x1c, 0xff); // #12151c

/// How much Harbour violet the shape stage's fill and rule carry over the
/// raised plane, chosen so they sit at the lightness the scales' step 3 and
/// step 7 sit at in each mode (`scales.rs` has no violet ramp to take them
/// from).
const SHAPE_FILL_LIGHT: f32 = 0.12;
const SHAPE_RULE_LIGHT: f32 = 0.45;
const SHAPE_FILL_DARK: f32 = 0.16;
const SHAPE_RULE_DARK: f32 = 0.75;

/// The planes. "Raised" here is [`crate::elevation::Elevation::Raised`]: a
/// distinct card or sheet on the working plane, wearing the `0.5 px` warm
/// surface ring ([`crate::elevation::SURFACE_RING`]) and a subtle diffused
/// shadow; only [`crate::elevation::Elevation::Flat`] casts nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surfaces {
    /// The window's frame: the title band, the foot, and the ground showing
    /// between sheets. Content sits on it as sheets of [`Self::raised`].
    ///
    /// **Darker than the content in both modes,** so the data is brighter than
    /// what surrounds it, and far enough from it that the step between the two
    /// separates regions and no rule is drawn there. `tests/chrome_gate.rs`
    /// holds that distance.
    pub frame: Rgba,
    /// The fill under the pointer for a control drawn straight on
    /// [`Self::frame`]. [`Rows::hover_background`] is chosen against a sheet
    /// and all but vanishes on the frame (1.06:1 in light).
    pub frame_hover: Rgba,
    /// The pressed fill on [`Self::frame`]. Carries primary ink only.
    pub frame_active: Rgba,
    /// The app plane behind everything (step 1–2 territory).
    pub app: Rgba,
    /// Panels, cards, tables, editors — the reading surface, and the content
    /// sheets that sit on [`Self::frame`].
    pub raised: Rgba,
    /// Recessed regions: inputs on a panel, wells, code blocks.
    ///
    /// **Below the raised plane in both modes.** Light takes step 2; dark
    /// takes step 1, one step under its panel, because dark's step 2 sits a
    /// shade *above* the panel (1.03:1) and a field on a card barely showed
    /// its fill. Step 1 holds 1.06:1 under the panel, near light's 1.08:1,
    /// and is the darkest step dark has. Its cost: dark's sidebar is step 1
    /// too, and dark's app plane measures 1.00:1 against it, so a field
    /// straight on either shows its rule and not its fill. Asserted in
    /// `tests/chrome_gate.rs`.
    pub sunken: Rgba,
    /// Menus, popovers, tooltips, dialogs — the floating plane.
    ///
    /// **Asymmetric by mode, deliberately.** In light this equals
    /// [`Self::raised`]: a popover over a panel has *zero* surface contrast
    /// and is separated by its `0.5 px` warm surface ring and diffused shadow
    /// alone. In dark it takes its own lighter step. That is not an oversight
    /// and not a missing light-mode step - it is the quiet-chrome rule
    /// (`guidelines/identity.md`) applied per mode. Light chrome separates by
    /// edge: the light scale's steps 1 to 3 span a few percent of luminance,
    /// so a distinct overlay tint reads as a dirty panel rather than as depth,
    /// while the diffused shadow ([`crate::elevation::Elevation::Overlay`])
    /// already carries "floating". Dark chrome cannot separate by shadow alone,
    /// so lightening the surface is the primary signal, and dark's steps climb
    /// fast enough for one step to read.
    ///
    /// Consequence for consumers: in light mode an overlay **must** paint
    /// its warm surface ring and diffused shadow. It is the only thing
    /// distinguishing it. Asserted in `tests/chrome_gate.rs`.
    pub overlay: Rgba,
    /// The hover fill for rows and quiet controls drawn directly on
    /// [`Self::overlay`] (menu items inside a popover, dropped ribbon commands).
    /// Equals [`Rows::hover_background`] in light, and steps one rung above
    /// [`Self::overlay`] in dark (`GRAY_DARK[3]`) where `rows.hover_background`
    /// (`GRAY_DARK[2]`) equals the overlay ground (1.00:1).
    pub overlay_hover: Rgba,
    /// The pressed/active fill for rows and quiet controls drawn directly on
    /// [`Self::overlay`]. Equals `neutral.background.active` in light, and
    /// steps one rung above [`Self::overlay_hover`] in dark (`GRAY_DARK[4]`).
    pub overlay_active: Rgba,
    /// Navigation rail / sidebar plane — floating lifted rails (`#f8f9fb`
    /// light, `#16181e` dark) paired with [`crate::elevation::Elevation::FloatingPanel`].
    pub sidebar: Rgba,
    /// Title bar, tab bar, status bar — the chrome bands.
    pub header: Rgba,
    /// Map ocean backdrop (`#f8fafd` light, `#12151c` dark).
    pub map_ocean: Rgba,
    /// Map landmass fill (`#e6ebf2` light, `#242934` dark).
    pub map_land: Rgba,
    /// Map border/coastline stroke (`#ffffff` light, `#12151c` dark).
    pub map_stroke: Rgba,
    /// The dim behind a modal. Alpha by definition.
    pub scrim: Rgba,
}

/// Rules between planes.
///
/// **Border steps, canonised.** ADR 0007 and `scales.rs` both document steps
/// 6–8 as the border band, and the two emitters had drifted off it in opposite
/// directions (one used step 4 for its main border and step 5 for input
/// borders; the CSS side emitted no chrome border at all and used step 3 for
/// gridlines). The band is the ground truth, so: [`Self::subtle`] = step 6,
/// [`Self::default_`] = step 7, [`Self::strong`] = step 8, asserted in
/// `tests/chrome_gate.rs`.
///
/// Two slots sit outside the band on purpose, both documented at the field:
/// [`Self::divider`] (below it) and [`Self::control`] (above it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Borders {
    /// Step 6 — panel edges, header rules, window border. The default
    /// hairline.
    pub subtle: Rgba,
    /// Step 7 — the visible edge: input outlines, resting control borders,
    /// anywhere the rule must be found rather than felt. `default_` because
    /// `default` is a keyword-adjacent trap in most consumers.
    pub default_: Rgba,
    /// Step 8 — emphasis: hovered control edges, a drag target's outline.
    pub strong: Rgba,
    /// **Above the border band, deliberately** — step 9 in light, step 10 in
    /// dark. WCAG 1.4.11 asks 3:1 of any boundary that identifies a control,
    /// and the whole 6–8 band tops out near 2:1 against the surfaces. The dark
    /// scale needs the extra step because it climbs more slowly and this
    /// boundary must also survive the selection wash. Use this for the
    /// boundary a user must find to know a control exists (an empty input, a
    /// segmented group). Gated at 3:1 in `tests/chrome_gate.rs`.
    pub control: Rgba,
    /// The focus ring colour — Maritime, because focus is the purest case of
    /// "Maritime is a verb" (`guidelines/identity.md`). Gated at 3:1 against
    /// every surface. Geometry lives in [`crate::focus`].
    pub focus: Rgba,
    /// Step 3 — **below the border band, deliberately.** A rule that repeats
    /// at every row (table row rules, chart gridlines) reads as a lattice if
    /// drawn at step 6.
    ///
    /// This *is* the value the chart layer calls a gridline: it is assigned
    /// from [`crate::chrome`]'s `gridline` rather than restated, so a UI
    /// divider and a chart gridline are one definition and cannot drift.
    /// `tests/chrome_gate.rs` also pins that definition to step 3, so a
    /// chrome edit that moved the gridline off the band would redden rather
    /// than silently drag every table rule with it.
    pub divider: Rgba,
    /// The divider drawn **on an overlay** — a menu's group separator, a rule
    /// inside a popover. It exists because the dark overlay is gray step 3,
    /// the divider's own step, so [`Self::divider`] drawn there paints nothing.
    ///
    /// The divider sits two steps above its ground (step 3 over the step-1
    /// app plane), so this one takes the same two-step lift over the overlay:
    /// step 5 in dark. In light the overlay is the near-white surface and the
    /// divider already reads on it, so the two are one value. Gated in
    /// `tests/chrome_gate.rs`: on the overlay it must hold at least the
    /// contrast the divider holds on the raised plane, the chart surface the
    /// gridline was approved on.
    pub divider_overlay: Rgba,
}

/// Ink slots.
///
/// [`Self::primary`], [`Self::secondary`], [`Self::muted`], the link inks and
/// the on-solid pair are gated at 4.5:1, the floor WCAG AA sets for body text.
/// [`Self::placeholder`] is gated at 3:1 only. Rule of use: **text a reader
/// needs wears `primary`, `secondary` or `muted`, in that order of weight.**
/// `muted` is the quietest of them, for captions, counts, ages and details;
/// `placeholder` is for hint text inside an empty control and nothing else, so
/// a row count never wears it; `disabled` is ungated (WCAG exempts inactive
/// controls) and must never be the only signal that something is unavailable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Text {
    /// Step 12 — titles, values, anything load-bearing. Assigned from
    /// [`crate::chrome`]'s `ink_primary`: chrome is the anchor for every ink
    /// slot that also exists inside a chart.
    pub primary: Rgba,
    /// Step 11 — labels, column headers, secondary values. Assigned from
    /// chrome's `ink_secondary`.
    pub secondary: Rgba,
    /// Supporting annotation: the quietest ink a reader relies on, held to
    /// 4.5:1 on every ground a row, an overlay or a hue's tint gives it.
    ///
    /// **The one ink slot with no chrome counterpart, deliberately.** Chrome
    /// has three inks (primary, secondary, muted) because a chart needs
    /// three; the UI needs four, because it has both quiet annotation and
    /// placeholder text and they cannot be the same value. So the two layers
    /// line up like this, and it is checked in `tests/chrome_gate.rs`:
    ///
    /// | slot | step | chrome |
    /// |---|---|---|
    /// | [`Self::primary`] | 12 | `ink_primary` |
    /// | [`Self::secondary`] | 11 | `ink_secondary` |
    /// | `muted` (this) | between 10 and 11 | *none* |
    /// | [`Self::placeholder`] | 9 | `ink_muted` |
    ///
    /// It is not a scale step because no step fits: on Radix anatomy only
    /// steps 11 and 12 are text steps, step 10 measures about 4.1:1 on a light
    /// sheet, and step 11 is `secondary`. The value is the quietest mix of the
    /// two that clears the floor on the hardest ground, a hovered row under a
    /// hue's tint in light and a selected one in dark.
    ///
    /// One ground is out of its reach: light's `surfaces.frame_hover`, where
    /// `secondary` itself measures 4.75:1. Quiet text drawn there takes
    /// `secondary` under the pointer, as `run_status` does.
    pub muted: Rgba,
    /// Step 9 — placeholder/hint inside an empty control. Assigned from
    /// chrome's `ink_muted`, which is the same step: see [`Self::muted`] for
    /// why this layer has four ink slots where chrome has three.
    pub placeholder: Rgba,
    /// Step 8 — disabled ink.
    pub disabled: Rgba,
    /// Ink on a dark solid (the accent, danger, success, info roles). The
    /// warm near-white surface colour, not pure white — pure white on warm
    /// chrome reads blue.
    pub on_solid: Rgba,
    /// Ink on a *bright* solid — the warning role. ADR 0007 carries the Radix
    /// caveat: bright scales design their solid for black foreground text.
    pub on_solid_bright: Rgba,
    /// Ink for a knockout label inside a deemphasised (ghosted) chart mark,
    /// such as an unselected bar under a cross-filter highlight.
    ///
    /// Mode-dependent, unlike [`Self::on_solid`]: a mark blended at
    /// [`crate::viz::DEEMPHASIS_ALPHA`] (20%) over the chart surface takes on
    /// 80% of the surface's luminance, so in light mode `on_solid` collapses to
    /// 1.17 to 1.34:1 (unreadable) while in dark mode it sits at 13.29 to
    /// 14.71:1 (louder than primary text).
    ///
    /// Assigned from [`crate::chrome`]'s `ink_secondary` (warm grey step 11) in
    /// both modes rather than `ink_muted` (step 9, below 3:1 in both modes) or
    /// `text.muted` (4.33:1 on a light categorical mark, under the floor this
    /// ink is held to there). Gated in `tests/chrome_gate.rs`
    /// at 4.5:1 across all eight Harbour categorical slots and at 3:1 across
    /// the sequential, diverging, and null inks in both modes.
    pub on_deemphasised: Rgba,
    /// Link at rest.
    pub link: Rgba,
    /// Link hovered.
    pub link_hover: Rgba,
    /// Link pressed. This equals [`Self::link_hover`] in **both** modes, and
    /// that is a measured limit rather than an oversight: a link must clear
    /// 4.5:1 over the selection wash as well as over every plane, and only two
    /// steps of the accent scale do. The pressed state is therefore carried by
    /// the focus ring and the pointer, not by a third ink.
    pub link_active: Rgba,
}

/// The interaction roles. Small on purpose — a role is a *meaning*, and the
/// list of meanings a data tool needs is short.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Default controls: secondary buttons, list rows, toolbar items. Wears
    /// chrome, not colour.
    Neutral,
    /// The primary action, selection, links-as-buttons. Maritime.
    Accent,
    /// Destructive and error.
    Danger,
    /// Confirmation and healthy state.
    Success,
    /// Caution. Takes bright-solid ink ([`Text::on_solid_bright`]).
    Warning,
    /// Neutral information — never used for "good".
    Info,
}

impl Role {
    /// Every role, in the order [`Semantic::roles`] stores them.
    pub const ALL: [Role; 6] = [
        Role::Neutral,
        Role::Accent,
        Role::Danger,
        Role::Success,
        Role::Warning,
        Role::Info,
    ];

    /// Index into [`Semantic::roles`].
    pub const fn index(self) -> usize {
        match self {
            Role::Neutral => 0,
            Role::Accent => 1,
            Role::Danger => 2,
            Role::Success => 3,
            Role::Warning => 4,
            Role::Info => 5,
        }
    }

    /// Whether this role paints a filled solid (and therefore needs on-solid
    /// ink) or wears chrome.
    pub const fn is_solid(self) -> bool {
        !matches!(self, Role::Neutral)
    }

    /// Stable machine name, used by the CSS emitter and by any adapter that
    /// needs a key.
    pub const fn name(self) -> &'static str {
        match self {
            Role::Neutral => "neutral",
            Role::Accent => "accent",
            Role::Danger => "danger",
            Role::Success => "success",
            Role::Warning => "warning",
            Role::Info => "info",
        }
    }
}

/// One role's three instantiated [`StateSet`]s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoleColours {
    /// Fill.
    pub background: StateSet,
    /// Ink on that fill.
    pub foreground: StateSet,
    /// Edge. For solid roles this tracks the fill so a consumer that always
    /// strokes gets no seam; `border.focus` is always the ring colour.
    pub border: StateSet,
}

/// List and table surfaces — one vocabulary, because a table is a list with
/// columns and giving them separate tokens is how they drift apart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rows {
    pub background: Rgba,
    pub header_background: Rgba,
    pub header_foreground: Rgba,
    pub footer_background: Rgba,
    pub footer_foreground: Rgba,
    /// Zebra striping (the even row).
    pub stripe_background: Rgba,
    /// Under the pointer. No bar: the pointer is a passing glance, the
    /// cursor is where the keys act.
    pub hover_background: Rgba,
    /// A selection wash — a toggle that is on, a brushed range. Not the
    /// cursor: a row under the cursor takes [`Self::cursor_background`] and
    /// [`Self::cursor_bar`].
    pub selected_background: Rgba,
    pub selected_border: Rgba,
    pub cursor_background: Rgba,
    /// The bar on the leading edge of the row under the cursor,
    /// [`crate::control::ROW_BAR_WIDTH`] wide. [`Borders::focus`]: the
    /// cursor is where the keys act, which is focus. A caller that marks a
    /// kind of data may pass its own ink.
    pub cursor_bar: Rgba,
    /// The repeated rule between rows — [`Borders::divider`].
    pub row_border: Rgba,
}

/// Tab strips and segmented controls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tabs {
    pub bar_background: Rgba,
    pub segmented_background: Rgba,
    pub background: Rgba,
    pub foreground: Rgba,
    pub active_background: Rgba,
    pub active_foreground: Rgba,
    /// The bar under the open tab of a line-tab strip,
    /// [`crate::control::TAB_BAR_WIDTH`] tall, over the strip's one rule.
    /// [`Borders::focus`]; a caller that marks a kind of data may pass its
    /// own ink.
    pub active_bar: Rgba,
}

/// Scrollbars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scrollbar {
    pub track: Rgba,
    pub thumb: Rgba,
    pub thumb_hover: Rgba,
}

/// Text editing surfaces (the spec editor, inline cell edit).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Editor {
    pub caret: Rgba,
    /// Text selection wash.
    pub selection: Rgba,
}

/// Drag and drop affordances.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragDrop {
    /// Wash over a valid drop area. Alpha by definition.
    pub drop_target: Rgba,
    /// Outline of the thing being dragged / its insertion point.
    pub drag_border: Rgba,
}

/// Progress, loading and slider chrome.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feedback {
    /// Loading placeholder block.
    pub skeleton: Rgba,
    pub progress_track: Rgba,
    pub progress_bar: Rgba,
    pub slider_track: Rgba,
    pub slider_thumb: Rgba,
}

/// The ink of each step mark ([`crate::marks`]), as drawn on chrome.
///
/// Every ink clears the 3:1 non-text floor on the sidebar and on the cursor
/// and selected rows, in both modes (`tests/chrome_gate.rs`). Where a state's
/// usual ink does not, the mark takes the next step along that ink's own
/// scale rather than a new hue: not run in light (step 10 of the gray scale,
/// not [`Borders::control`]'s step 9), stale in light (amber step 11, not
/// [`crate::viz::STATUS`]'s warning) and failed in dark (red step 11, not its
/// critical). [`Borders::control`] and [`crate::viz::STATUS`] themselves are
/// unchanged; other things read them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkInks {
    pub not_run: Rgba,
    /// [`Borders::focus`].
    pub running: Rgba,
    pub ok: Rgba,
    pub failed: Rgba,
    pub stale: Rgba,
}

/// The inks of a keycap drawn on a solid accent fill, which has no face of its
/// own: a rule on three sides and a heavier foot, both the on-solid text ink
/// ([`Text::on_solid`]) at 70% and 100% laid over the accent's rest fill
/// ([`Role::Accent`]'s `background.base`) and stored flattened, so a consumer
/// draws an opaque ink and does no blending. Both clear the 3:1 non-text floor
/// on the accent in each state it is shown in (`tests/chrome_gate.rs`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeycapInks {
    /// The hairline on the key's top and sides.
    pub on_solid_rule: Rgba,
    /// The foot under the key. At 100% this is [`Text::on_solid`] itself; it is
    /// its own slot so the look is stated where a later change would look for
    /// it. The owner chose it so that a visible step remains between rule and foot.
    pub on_solid_foot: Rgba,
}

/// Grid column shading and inline distribution bar tokens.
///
/// Four kinds of column, one hue each: number (green), words (blue), date and
/// time (violet) and place (warm terracotta). [`Self::kind`] hands back one kind's three
/// colours. The field names `numeric`, `text` and `temporal` predate the kinds
/// and mean number, words, and date and time.
///
/// Combines cell foreground inks and faint resting vertical column
/// washes with stronger active role washes (source/filtered, preview/derived,
/// invalid) and matching inline column-distribution bar fills. Each kind keeps
/// one hue family across its ink, wash, header accent, and distribution bars
/// (ADR 0006, 2026-12-16 and 2026-12-23 updates).
///
/// Every token is stored flattened (`a == 1.0`) so consumers paint opaque fills
/// directly and `validate::contrast` measures the exact colour drawn on screen.
/// All type inks clear 4.5:1 AA contrast across every resting wash, active role
/// wash, and row ground in both modes (`tests/chrome_gate.rs`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColumnShading {
    /// Foreground ink for numeric cells (`INT*`, `DOUBLE`, `DECIMAL`).
    pub numeric_ink: Rgba,
    /// Foreground ink for text and categorical cells (`VARCHAR`).
    pub text_ink: Rgba,
    /// Foreground ink for temporal cells (`DATE`, `TIME`, `TIMESTAMP`).
    pub temporal_ink: Rgba,
    /// Foreground ink for cells in a place column.
    pub place_ink: Rgba,
    /// Foreground ink for known literal sentinel tokens (`\N`, `NA`, `N/A`,
    /// `NULL`, `NaN`).
    pub sentinel_ink: Rgba,
    /// Subtle amber pill fill behind known literal sentinel tokens.
    pub sentinel_fill: Rgba,
    /// Resting vertical column background wash for numeric columns (4% light,
    /// 6% dark over [`Surfaces::raised`]).
    pub numeric_wash: Rgba,
    /// Resting vertical column background wash for text/categorical columns.
    pub text_wash: Rgba,
    /// Resting vertical column background wash for temporal columns.
    pub temporal_wash: Rgba,
    /// Resting vertical column background wash for place columns.
    pub place_wash: Rgba,
    /// Resting 3px header top accent rule for numeric columns.
    pub numeric_accent: Rgba,
    /// Resting 3px header top accent rule for text/categorical columns.
    pub text_accent: Rgba,
    /// Resting 3px header top accent rule for temporal columns.
    pub temporal_accent: Rgba,
    /// Resting 3px header top accent rule for place columns.
    pub place_accent: Rgba,
    /// Active vertical column wash for a targeted source or filtered column,
    /// overriding the resting type wash.
    pub source_wash: Rgba,
    /// Active top header bar identifying a source or filtered column.
    pub source_bar: Rgba,
    /// Active vertical column wash for a previewed or derived column,
    /// overriding the resting type wash.
    pub preview_wash: Rgba,
    /// Active top header bar identifying a previewed or derived column.
    pub preview_bar: Rgba,
    /// Cell background wash for values failing their semantic type constraint.
    pub invalid_wash: Rgba,
    /// Fill for numeric mini-histogram and step-histogram bars: the same
    /// colour as [`Self::numeric_accent`], as each kind's bars are.
    pub numeric_bar_fill: Rgba,
    /// Stroke for numeric step-histogram outlines.
    pub numeric_bar_stroke: Rgba,
    /// Fill for bars in a words column that carry no text.
    pub text_bar_fill: Rgba,
    /// Fill for categorical frequency bars **with the value's own label drawn
    /// over them**: paler than [`Self::text_bar_fill`], which keeps primary and
    /// secondary text above 4.5:1. A bar with no text over it takes that one.
    pub categorical_bar_fill: Rgba,
    /// Fill for temporal mini-histogram bars.
    pub temporal_bar_fill: Rgba,
    /// Fill for place mini-histogram bars.
    pub place_bar_fill: Rgba,
    /// Diagonal hatch ink for the folded "Other" remainder bar in categorical
    /// distribution cards.
    pub other_hatch: Rgba,
}

/// What a column holds, as far as colour is concerned. The host decides which
/// kind a column is; this fixes what each kind looks like. A nested or binary
/// column has no kind and stays neutral.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColumnKind {
    Number,
    Words,
    DateTime,
    Place,
}

impl ColumnKind {
    /// Every kind, in the order the guideline lists them.
    pub const ALL: [ColumnKind; 4] = [
        ColumnKind::Number,
        ColumnKind::Words,
        ColumnKind::DateTime,
        ColumnKind::Place,
    ];
}

/// One kind's three colours. Colour is never the only sign: a glyph always sits
/// beside the column's name (`guidelines/colour.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KindInks {
    /// The column's name and cell values.
    pub text: Rgba,
    /// Its glyph, its distribution bars and the rule over its header.
    pub bar: Rgba,
    /// The wash down the column.
    pub wash: Rgba,
}

impl ColumnShading {
    /// The three colours of one kind, so a consumer maps its columns to a
    /// [`ColumnKind`] once and never picks fields by hand.
    pub const fn kind(&self, kind: ColumnKind) -> KindInks {
        let (text, bar, wash) = match kind {
            ColumnKind::Number => (self.numeric_ink, self.numeric_accent, self.numeric_wash),
            ColumnKind::Words => (self.text_ink, self.text_accent, self.text_wash),
            ColumnKind::DateTime => (self.temporal_ink, self.temporal_accent, self.temporal_wash),
            ColumnKind::Place => (self.place_ink, self.place_accent, self.place_wash),
        };
        KindInks { text, bar, wash }
    }
}

/// The ink of one Protocol stage pill: its word, its fill and its rule.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StageInk {
    /// The stage word drawn on [`Self::background`].
    pub foreground: Rgba,
    /// The pill fill.
    pub background: Rgba,
    /// The pill's 1px rule.
    pub border: Rgba,
}

/// Stage pill tokens for the five canonical Protocol stages, plus a neutral
/// ink for a stage an author names outside them.
///
/// A Protocol step may carry an authored stage. Five stages are canonical, in
/// pipeline order: acquire, shape, join, model and publish. An author may name
/// another; that stage takes [`Self::custom`], so a stage word never goes
/// unpainted and never borrows a canonical stage's hue. The pill always carries
/// its stage word: colour helps a reader find a stage again, never identifies
/// it alone (`guidelines/colour.md`).
///
/// Each canonical stage keeps one hue family across its word, fill and rule:
/// Maritime for acquire, Harbour violet for shape (`CATEGORICAL_*[4]`, the
/// anchor [`ColumnShading`] uses for temporal, since `scales.rs` carries no
/// violet ramp), amber for join, green for model and blue for publish. Custom
/// is warm grey. Fills are step 3 and rules step 7 of each scale (component
/// background and subtle border in ADR 0007's anatomy); words are step 11, the
/// coloured-text step, except where the gate needs otherwise and the field
/// says so.
///
/// Every token is stored opaque, no slot reuses a reserved `viz::STATUS`
/// literal, and every word clears 4.5:1 on its own fill in both modes
/// (`tests/chrome_gate.rs`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StagePalette {
    pub acquire: StageInk,
    pub shape: StageInk,
    pub join: StageInk,
    pub model: StageInk,
    pub publish: StageInk,
    /// Any stage an author names outside the canonical five.
    pub custom: StageInk,
}

impl StagePalette {
    /// The canonical stage names, lowercase, in pipeline order.
    pub const CANONICAL: [&'static str; 5] = ["acquire", "shape", "join", "model", "publish"];

    /// Every slot with its name, the canonical five in pipeline order and
    /// `custom` last — what the gate and the emitters iterate.
    pub const fn all(&self) -> [(&'static str, StageInk); 6] {
        [
            ("acquire", self.acquire),
            ("shape", self.shape),
            ("join", self.join),
            ("model", self.model),
            ("publish", self.publish),
            ("custom", self.custom),
        ]
    }

    /// The ink for a stage as an author wrote it. Matching ignores ASCII case
    /// and surrounding whitespace; any other name takes [`Self::custom`].
    pub fn for_stage(&self, stage: &str) -> StageInk {
        let stage = stage.trim();
        Self::CANONICAL
            .iter()
            .position(|c| stage.eq_ignore_ascii_case(c))
            .map_or(self.custom, |i| self.all()[i].1)
    }
}

/// Named containers that are not roles and not rows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Containers {
    pub sidebar_background: Rgba,
    pub sidebar_border: Rgba,
    /// [`Surfaces::frame`], as the next two are.
    pub title_bar_background: Rgba,
    pub status_bar_background: Rgba,
    /// The tiling/dock background behind panels.
    pub tiles_background: Rgba,
    pub group_box_background: Rgba,
    pub group_box_title_foreground: Rgba,
    pub description_label_background: Rgba,
    pub description_label_foreground: Rgba,
    pub accordion_background: Rgba,
    pub accordion_hover_background: Rgba,
    pub popover_background: Rgba,
    pub window_border: Rgba,
}

/// One mode's complete semantic layer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Semantic {
    pub surfaces: Surfaces,
    pub borders: Borders,
    pub text: Text,
    /// Indexed by [`Role::index`]; use [`Semantic::role`].
    pub roles: [RoleColours; 6],
    pub rows: Rows,
    pub tabs: Tabs,
    pub scrollbar: Scrollbar,
    pub editor: Editor,
    pub drag_drop: DragDrop,
    pub feedback: Feedback,
    pub marks: MarkInks,
    pub keycap: KeycapInks,
    pub column_shading: ColumnShading,
    pub stages: StagePalette,
    pub containers: Containers,
}

impl Semantic {
    pub const fn role(&self, role: Role) -> &RoleColours {
        &self.roles[role.index()]
    }

    /// Every surface a control or text can sit on — what the contrast gate
    /// iterates.
    pub const fn planes(&self) -> [Rgba; 5] {
        [
            self.surfaces.app,
            self.surfaces.raised,
            self.surfaces.sunken,
            self.surfaces.overlay,
            self.surfaces.sidebar,
        ]
    }
}

/// The mode's layer. `dark` mirrors light with identical slot meaning — never
/// a naive inversion (`guidelines/identity.md`).
pub const fn semantic(dark: bool) -> &'static Semantic {
    if dark {
        &DARK
    } else {
        &LIGHT
    }
}

/// [`Text::muted`] in light: between grey step 10 (`#7e848b`) and step 11
/// (`#60656b`), clearing 4.5:1 on pure white, the `#f8f9fb` floating rail, and
/// every row state and hue tint.
const MUTED_LIGHT: Rgba = Rgba::from_u8(0x61, 0x66, 0x6d, 0xff); // #61666d

/// [`Text::muted`] in dark: between grey step 10 (`#777c82`) and step 11
/// (`#b0b4b9`), clearing 4.5:1 on `#111317`, `#16181e`, `#171a21`, `#1b1f27`,
/// and every row state and hue tint.
const MUTED_DARK: Rgba = Rgba::from_u8(0x95, 0x9b, 0xa8, 0xff); // #959ba8

// ---------------------------------------------------------------------------
// Light
// ---------------------------------------------------------------------------

pub const LIGHT: Semantic = {
    let g = GRAY_LIGHT;
    let m = COBALT_LIGHT;
    let r = RED_LIGHT;
    let n = GREEN_LIGHT;
    let a = AMBER_LIGHT;
    let b = BLUE_LIGHT;

    // Ink on a dark solid is pure white (`INK_LIGHT.surface`) in BOTH modes.
    // Dark Cobalt `#60a5fa` takes `on_solid_bright` (`#091426`) instead,
    // decoupled from light `Text::on_solid` so dark danger/success/info solids
    // keep light ink.
    let on_solid = INK_LIGHT.surface;
    let on_bright = INK_LIGHT.ink_primary;
    let disabled_fill = g[4];
    let disabled_ink = g[9];

    let surfaces = Surfaces {
        frame: INK_LIGHT.page,
        frame_hover: g[2],
        frame_active: g[3],
        app: INK_LIGHT.page,
        raised: INK_LIGHT.surface,
        sunken: SUNKEN_LIGHT,
        overlay: INK_LIGHT.surface,
        overlay_hover: g[2],
        overlay_active: g[3],
        sidebar: g[1],
        header: g[1],
        map_ocean: MAP_OCEAN_LIGHT,
        map_land: MAP_LAND_LIGHT,
        map_stroke: MAP_STROKE_LIGHT,
        // The primary ink at 20% — a scrim is the page's own ink dimming the
        // page, not a fourth grey. Read from chrome, never restated.
        scrim: INK_LIGHT.ink_primary.with_alpha_u8(0x33),
    };

    let borders = Borders {
        subtle: g[5],
        default_: g[6],
        strong: g[7],
        control: g[9],
        focus: m[8],
        // One definition with the chart layer's gridline — see the field doc.
        divider: INK_LIGHT.gridline,
        // The light overlay is the surface, which the divider already reads
        // on — see the field doc.
        divider_overlay: INK_LIGHT.gridline,
    };

    let text = Text {
        primary: INK_LIGHT.ink_primary,
        secondary: INK_LIGHT.ink_secondary,
        // The only ink slot chrome has no counterpart for, and the reason is at
        // `Text::muted`.
        muted: MUTED_LIGHT,
        placeholder: INK_LIGHT.ink_muted,
        disabled: g[7],
        on_solid,
        on_solid_bright: on_bright,
        on_deemphasised: INK_LIGHT.ink_secondary,
        link: m[10],
        link_hover: m[11],
        link_active: m[11],
    };

    // Solid roles: base/hover/active pick the Cobalt and status fills that keep
    // their foreground ink at or above 4.5:1 (see `tests/chrome_gate.rs`).
    let neutral = RoleColours {
        background: StateSet {
            base: g[1],
            hover: g[2],
            active: g[3],
            selected: m[2],
            focus: g[1],
            disabled: g[1],
        },
        foreground: StateSet {
            base: text.primary,
            hover: text.primary,
            active: text.primary,
            selected: text.primary,
            focus: text.primary,
            disabled: disabled_ink,
        },
        border: StateSet {
            base: borders.default_,
            hover: borders.strong,
            active: borders.control,
            selected: m[5],
            focus: borders.focus,
            disabled: g[4],
        },
    };

    // On the accent solid itself, the focus ring takes the accent's own
    // foreground ink (`on_solid` in light) because `borders.focus` equals the
    // solid fill (1.00:1).
    let accent = solid_role(
        m[8],
        COBALT_HOVER_LIGHT,
        m[11],
        m[5],
        on_solid,
        disabled_fill,
        disabled_ink,
        on_solid,
    );
    let danger = solid_role(
        r[8],
        r[9],
        r[11],
        r[5],
        on_solid,
        disabled_fill,
        disabled_ink,
        borders.focus,
    );
    let success = solid_role(
        n[9],
        n[10],
        n[11],
        n[5],
        on_solid,
        disabled_fill,
        disabled_ink,
        borders.focus,
    );
    // Warning lifts on hover and sinks on press: the bright scale's darker
    // steps cannot carry the dark ink (step 11 falls to 3.3:1), so the usual
    // darken-on-hover progression is unavailable. ADR 0007's bright-scale
    // caveat, made concrete.
    let warning = solid_role(
        a[8],
        a[7],
        a[9],
        a[5],
        on_bright,
        disabled_fill,
        disabled_ink,
        borders.focus,
    );
    let info = solid_role(
        b[8],
        b[9],
        b[11],
        b[5],
        on_solid,
        disabled_fill,
        disabled_ink,
        borders.focus,
    );

    Semantic {
        surfaces,
        borders,
        text,
        roles: [neutral, accent, danger, success, warning, info],
        rows: Rows {
            background: surfaces.raised,
            header_background: g[1],
            header_foreground: text.secondary,
            footer_background: g[1],
            footer_foreground: text.secondary,
            stripe_background: g[0],
            hover_background: g[2],
            selected_background: m[2],
            selected_border: m[5],
            cursor_background: g[3],
            cursor_bar: borders.focus,
            row_border: borders.divider,
        },
        tabs: Tabs {
            bar_background: g[1],
            segmented_background: g[2],
            background: g[1],
            foreground: text.secondary,
            active_background: surfaces.raised,
            active_foreground: text.primary,
            active_bar: borders.focus,
        },
        scrollbar: Scrollbar {
            track: g[1],
            thumb: g[5],
            thumb_hover: g[6],
        },
        editor: Editor {
            caret: text.primary,
            selection: m[3],
        },
        drag_drop: DragDrop {
            // The Cobalt anchor at 15% — the accent as a verb, washed.
            // Read from the anchor so it cannot drift off the brand colour.
            drop_target: crate::COBALT.with_alpha_u8(0x26),
            drag_border: m[7],
        },
        feedback: Feedback {
            skeleton: g[2],
            // Seen on the frame, where the run status sits, and on its hover fill.
            progress_track: g[6],
            progress_bar: m[8],
            slider_track: g[4],
            slider_thumb: m[8],
        },
        marks: MarkInks {
            not_run: g[9],
            running: borders.focus,
            ok: STATUS.good,
            failed: STATUS.critical,
            stale: AMBER_LIGHT[10],
        },
        keycap: KeycapInks {
            on_solid_rule: accent
                .foreground
                .base
                .flattened_over(0.70, accent.background.base),
            on_solid_foot: accent
                .foreground
                .base
                .flattened_over(1.0, accent.background.base),
        },
        column_shading: ColumnShading {
            // One hue family per kind across ink, wash, accent, and
            // distribution bars: green (number), blue (words), violet (date
            // and time), warm terracotta (place). Type and sentinel inks sit at uniform
            // lightness (~0.44 OKL) by flattening step 11 (and Harbour violet)
            // at 72% over primary ink, clearing 4.5:1 on every column wash and
            // row state including the cursor row.
            numeric_ink: n[10].flattened_over(0.72, text.primary),
            text_ink: b[10].flattened_over(0.72, text.primary),
            temporal_ink: CATEGORICAL_LIGHT[4].flattened_over(0.72, text.primary),
            place_ink: PLACE_INK_LIGHT,
            sentinel_ink: a[10].flattened_over(0.72, text.primary),
            // Step 5 in light so the pill clears the 3.5 OKLab distance floor
            // from `preview_wash` (`a[2]`) over pure white.
            sentinel_fill: a[4],
            numeric_wash: n[8].flattened_over(0.04, surfaces.raised),
            text_wash: b[8].flattened_over(0.04, surfaces.raised),
            temporal_wash: CATEGORICAL_LIGHT[4].flattened_over(0.04, surfaces.raised),
            place_wash: KIND_LIGHT.place.flattened_over(0.04, surfaces.raised),
            numeric_accent: KIND_LIGHT.number,
            text_accent: KIND_LIGHT.words,
            temporal_accent: KIND_LIGHT.datetime,
            place_accent: KIND_LIGHT.place,
            // Step 4 in light so the filtered wash clears the 3.5 / 2.5 CVD
            // distance floor against all four 4% resting washes over pure white.
            source_wash: b[3],
            source_bar: b[8],
            // Step 3, and invalid step 4: a step lower, each sat too close to
            // the four resting washes to be told from them.
            preview_wash: a[2],
            // Step 11 (same non-text floor choice as `marks.stale`): step 9
            // amber drops below 3:1 against light's header ground.
            preview_bar: a[10],
            invalid_wash: r[3],
            numeric_bar_fill: KIND_LIGHT.number,
            // Step 10, a notch under the bars' own step 9.
            numeric_bar_stroke: n[9],
            text_bar_fill: KIND_LIGHT.words,
            categorical_bar_fill: b[3],
            temporal_bar_fill: KIND_LIGHT.datetime,
            place_bar_fill: KIND_LIGHT.place,
            other_hatch: g[4],
        },
        stages: StagePalette {
            // Fill step 3, rule step 7, word step 11 (ADR 0007's anatomy).
            acquire: StageInk {
                foreground: m[10],
                background: m[2],
                border: m[6],
            },
            // Harbour violet, flattened to sit where the scales' step 3 and
            // step 7 sit; the word is `ColumnShading::temporal_ink`'s mix.
            shape: StageInk {
                foreground: CATEGORICAL_LIGHT[4].flattened_over(0.72, text.primary),
                background: CATEGORICAL_LIGHT[4].flattened_over(SHAPE_FILL_LIGHT, surfaces.raised),
                border: CATEGORICAL_LIGHT[4].flattened_over(SHAPE_RULE_LIGHT, surfaces.raised),
            },
            // Step 12, not 11: light amber step 11 on step 3 is under the text
            // floor. The smallest step along its own scale, as the marks take.
            join: StageInk {
                foreground: a[11],
                background: a[2],
                border: a[6],
            },
            model: StageInk {
                foreground: n[10],
                background: n[2],
                border: n[6],
            },
            publish: StageInk {
                foreground: b[10],
                background: b[2],
                border: b[6],
            },
            custom: StageInk {
                foreground: g[10],
                background: g[2],
                border: g[6],
            },
        },
        containers: Containers {
            sidebar_background: surfaces.sidebar,
            sidebar_border: borders.subtle,
            title_bar_background: surfaces.frame,
            status_bar_background: surfaces.frame,
            tiles_background: surfaces.frame,
            group_box_background: g[1],
            group_box_title_foreground: text.secondary,
            description_label_background: g[1],
            description_label_foreground: text.secondary,
            accordion_background: surfaces.raised,
            accordion_hover_background: g[2],
            popover_background: surfaces.overlay,
            window_border: borders.subtle,
        },
    }
};

// ---------------------------------------------------------------------------
// Dark
// ---------------------------------------------------------------------------

pub const DARK: Semantic = {
    let g = GRAY_DARK;
    let m = COBALT_DARK;
    let r = RED_DARK;
    let n = GREEN_DARK;
    let a = AMBER_DARK;
    let b = BLUE_DARK;

    // Light ink for dark danger/success/info solids; dark navy `#091426` for
    // bright solids (Dark Cobalt `#60a5fa` and warning amber), decoupled so
    // accent foreground never forces dark status pills onto dark ink.
    let on_solid = INK_LIGHT.surface;
    let on_bright = ON_COBALT_DARK;
    let disabled_fill = g[4];
    let disabled_ink = g[9];

    let surfaces = Surfaces {
        frame: INK_DARK.page,
        frame_hover: g[1],
        frame_active: g[2],
        app: INK_DARK.page,
        raised: INK_DARK.surface,
        sunken: SUNKEN_DARK,
        overlay: OVERLAY_DARK,
        overlay_hover: g[3],
        overlay_active: g[4],
        sidebar: SIDEBAR_DARK,
        header: SIDEBAR_DARK,
        map_ocean: MAP_OCEAN_DARK,
        map_land: MAP_LAND_DARK,
        map_stroke: MAP_STROKE_DARK,
        // True black at 40%: dimming a dark plane with its own near-white ink
        // lightens it, so black is the only paint that dims here.
        scrim: BLACK.with_alpha_u8(0x66),
    };

    let borders = Borders {
        subtle: g[5],
        default_: g[6],
        strong: g[7],
        control: g[9],
        focus: m[8],
        // One definition with the chart layer's gridline — see the field doc.
        divider: INK_DARK.gridline,
        // Step 5: the overlay sits close to the divider's step — see the field doc.
        divider_overlay: g[4],
    };

    let text = Text {
        primary: INK_DARK.ink_primary,
        secondary: INK_DARK.ink_secondary,
        // The only ink slot chrome has no counterpart for, and the reason is at
        // `Text::muted`.
        muted: MUTED_DARK,
        placeholder: INK_DARK.ink_muted,
        disabled: g[7],
        on_solid,
        on_solid_bright: on_bright,
        on_deemphasised: INK_DARK.ink_secondary,
        link: m[10],
        link_hover: m[11],
        link_active: m[11],
    };

    let neutral = RoleColours {
        background: StateSet {
            base: g[1],
            hover: g[2],
            active: g[3],
            selected: m[2],
            focus: g[1],
            disabled: g[1],
        },
        foreground: StateSet {
            base: text.primary,
            hover: text.primary,
            active: text.primary,
            selected: text.primary,
            focus: text.primary,
            disabled: disabled_ink,
        },
        border: StateSet {
            base: borders.default_,
            hover: borders.strong,
            active: borders.control,
            selected: m[5],
            focus: borders.focus,
            disabled: g[4],
        },
    };

    // Dark Cobalt lifts to `#7bb4fc` on hover and sinks to `#5599ed` on press,
    // carrying `#091426` foreground ink (`on_bright`) for both its label and
    // its inset focus ring. Dark danger, success, and info stay deep enough to
    // carry light `on_solid` ink.
    let accent = solid_role(
        m[8],
        COBALT_HOVER_DARK,
        m[9],
        m[5],
        on_bright,
        disabled_fill,
        disabled_ink,
        on_bright,
    );
    let danger = solid_role(
        r[8],
        r[9],
        r[6],
        r[5],
        on_solid,
        disabled_fill,
        disabled_ink,
        borders.focus,
    );
    let success = solid_role(
        n[9],
        n[7],
        n[6],
        n[5],
        on_solid,
        disabled_fill,
        disabled_ink,
        borders.focus,
    );
    let warning = solid_role(
        a[8],
        a[10],
        a[9],
        a[5],
        on_bright,
        disabled_fill,
        disabled_ink,
        borders.focus,
    );
    let info = solid_role(
        b[8],
        b[9],
        b[6],
        b[5],
        on_solid,
        disabled_fill,
        disabled_ink,
        borders.focus,
    );

    Semantic {
        surfaces,
        borders,
        text,
        roles: [neutral, accent, danger, success, warning, info],
        rows: Rows {
            background: surfaces.raised,
            header_background: g[1],
            header_foreground: text.secondary,
            footer_background: g[1],
            footer_foreground: text.secondary,
            stripe_background: g[0],
            hover_background: g[2],
            selected_background: m[2],
            selected_border: m[5],
            cursor_background: g[3],
            cursor_bar: borders.focus,
            row_border: borders.divider,
        },
        tabs: Tabs {
            bar_background: g[1],
            segmented_background: g[2],
            background: g[1],
            foreground: text.secondary,
            active_background: surfaces.raised,
            active_foreground: text.primary,
            active_bar: borders.focus,
        },
        scrollbar: Scrollbar {
            track: g[1],
            thumb: g[5],
            thumb_hover: g[6],
        },
        editor: Editor {
            caret: text.primary,
            // Accent step 3, one step below the light mode's wash: the dark
            // accent scale climbs faster, and step 4 pushes muted ink just
            // under the 4.5:1 floor for selected text.
            selection: m[2],
        },
        drag_drop: DragDrop {
            // The Cobalt anchor at 15% — the accent as a verb, washed.
            // Read from the anchor so it cannot drift off the brand colour.
            drop_target: crate::COBALT.with_alpha_u8(0x26),
            drag_border: m[7],
        },
        feedback: Feedback {
            skeleton: g[2],
            progress_track: g[5],
            progress_bar: m[8],
            slider_track: g[4],
            slider_thumb: m[8],
        },
        marks: MarkInks {
            not_run: borders.control,
            running: borders.focus,
            ok: STATUS.good,
            failed: r[10],
            stale: STATUS.warning,
        },
        keycap: KeycapInks {
            on_solid_rule: accent
                .foreground
                .base
                .flattened_over(0.70, accent.background.base),
            on_solid_foot: accent
                .foreground
                .base
                .flattened_over(1.0, accent.background.base),
        },
        column_shading: ColumnShading {
            // One hue family per kind, mirroring light. Step-11 inks
            // sit at ~0.79 OKL across scales; Harbour violet is lifted 50%
            // toward primary ink to match that lightness as soft lavender.
            numeric_ink: n[10],
            text_ink: b[10],
            temporal_ink: CATEGORICAL_DARK[4].flattened_over(0.50, text.primary),
            place_ink: PLACE_INK_DARK,
            sentinel_ink: a[10],
            sentinel_fill: a[3],
            numeric_wash: n[8].flattened_over(0.06, NEUTRAL_RAISED_DARK),
            text_wash: b[8].flattened_over(0.06, surfaces.raised),
            temporal_wash: CATEGORICAL_DARK[4].flattened_over(0.06, surfaces.raised),
            place_wash: KIND_DARK.place.flattened_over(0.06, NEUTRAL_RAISED_DARK),
            numeric_accent: KIND_DARK.number,
            text_accent: KIND_DARK.words,
            temporal_accent: KIND_DARK.datetime,
            place_accent: KIND_DARK.place,
            source_wash: b[2],
            source_bar: b[10],
            preview_wash: a[2],
            // Step 11 rather than step 9 (`STATUS.warning`), mirroring
            // `source_bar` and avoiding reuse of the reserved status literal.
            preview_bar: a[10],
            // Step 4: step 3 is all but the resting wash to a red-green
            // colour-blind reader.
            invalid_wash: r[3],
            numeric_bar_fill: KIND_DARK.number,
            numeric_bar_stroke: n[10],
            text_bar_fill: KIND_DARK.words,
            categorical_bar_fill: b[3],
            temporal_bar_fill: KIND_DARK.datetime,
            place_bar_fill: KIND_DARK.place,
            other_hatch: g[4],
        },
        stages: StagePalette {
            // Fill step 3, rule step 7, word step 11 (ADR 0007's anatomy).
            acquire: StageInk {
                foreground: m[10],
                background: m[2],
                border: m[6],
            },
            // Harbour violet, flattened to sit where the scales' step 3 and
            // step 7 sit; the word is `ColumnShading::temporal_ink`'s mix.
            shape: StageInk {
                foreground: CATEGORICAL_DARK[4].flattened_over(0.50, text.primary),
                background: CATEGORICAL_DARK[4].flattened_over(SHAPE_FILL_DARK, surfaces.raised),
                border: CATEGORICAL_DARK[4].flattened_over(SHAPE_RULE_DARK, surfaces.raised),
            },
            join: StageInk {
                foreground: a[10],
                background: a[2],
                border: a[6],
            },
            model: StageInk {
                foreground: n[10],
                background: n[2],
                border: n[6],
            },
            publish: StageInk {
                foreground: b[10],
                background: b[2],
                border: b[6],
            },
            custom: StageInk {
                foreground: g[10],
                background: g[2],
                border: g[6],
            },
        },
        containers: Containers {
            sidebar_background: surfaces.sidebar,
            sidebar_border: borders.subtle,
            title_bar_background: surfaces.frame,
            status_bar_background: surfaces.frame,
            tiles_background: surfaces.frame,
            group_box_background: g[1],
            group_box_title_foreground: text.secondary,
            description_label_background: g[1],
            description_label_foreground: text.secondary,
            accordion_background: surfaces.raised,
            accordion_hover_background: g[2],
            popover_background: surfaces.overlay,
            window_border: borders.subtle,
        },
    }
};

/// Build a solid role from four fills plus the shared disabled/ink/ring
/// values. Solid roles are all shaped identically; writing them out six times
/// twice is how they drift.
#[allow(clippy::too_many_arguments)]
const fn solid_role(
    base: Rgba,
    hover: Rgba,
    active: Rgba,
    selected_border: Rgba,
    ink: Rgba,
    disabled_fill: Rgba,
    disabled_ink: Rgba,
    ring: Rgba,
) -> RoleColours {
    RoleColours {
        background: StateSet {
            base,
            hover,
            active,
            // A selected solid reads as held down.
            selected: active,
            // The ring carries focus; the fill does not move.
            focus: base,
            disabled: disabled_fill,
        },
        foreground: StateSet {
            base: ink,
            hover: ink,
            active: ink,
            selected: ink,
            focus: ink,
            disabled: disabled_ink,
        },
        border: StateSet {
            base,
            hover,
            active,
            selected: selected_border,
            focus: ring,
            disabled: disabled_fill,
        },
    }
}

/// The status colours, restated here so a consumer reading the semantic layer
/// does not have to know they live with the chart palettes. Identical values —
/// `viz::STATUS` remains the definition (`guidelines/colour.md`: status is
/// reserved and fixed across modes).
pub const STATUS_GOOD: Rgba = STATUS.good;
pub const STATUS_WARNING: Rgba = STATUS.warning;
pub const STATUS_SERIOUS: Rgba = STATUS.serious;
pub const STATUS_CRITICAL: Rgba = STATUS.critical;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_indices_round_trip() {
        for (i, r) in Role::ALL.iter().enumerate() {
            assert_eq!(r.index(), i);
            assert_eq!(LIGHT.role(*r), &LIGHT.roles[i]);
            assert_eq!(DARK.role(*r), &DARK.roles[i]);
        }
    }

    #[test]
    fn only_the_neutral_role_wears_chrome() {
        assert!(!Role::Neutral.is_solid());
        for r in Role::ALL {
            if !matches!(r, Role::Neutral) {
                assert!(r.is_solid(), "{} should be solid", r.name());
            }
        }
    }

    #[test]
    fn every_state_slot_is_instantiated_and_states_differ() {
        for s in [&LIGHT, &DARK] {
            for r in Role::ALL {
                let rc = s.role(r);
                // A StateSet whose states are all one colour is a StateSet
                // that was never filled in.
                let bg = rc.background.all();
                assert!(
                    bg.iter().any(|c| *c != bg[0]),
                    "{} background never changes state",
                    r.name()
                );
                assert_ne!(rc.background.base, rc.background.hover);
                assert_ne!(rc.background.hover, rc.background.active);
                assert_ne!(rc.border.focus, rc.border.base);
            }
        }
    }

    #[test]
    fn dark_mirrors_light_slot_for_slot() {
        // Same vocabulary in both modes: no slot exists in one and not the
        // other (the type system guarantees the shape; this guards values
        // being left equal across modes, which means one was forgotten).
        assert_ne!(LIGHT.surfaces.app, DARK.surfaces.app);
        assert_ne!(LIGHT.text.primary, DARK.text.primary);
        assert_ne!(LIGHT.text.on_deemphasised, DARK.text.on_deemphasised);
        assert_ne!(LIGHT.borders.subtle, DARK.borders.subtle);
        assert_ne!(LIGHT.rows.hover_background, DARK.rows.hover_background);
        assert_ne!(
            LIGHT.column_shading.numeric_ink,
            DARK.column_shading.numeric_ink
        );
        assert_ne!(
            LIGHT.column_shading.numeric_wash,
            DARK.column_shading.numeric_wash
        );
        assert_ne!(
            LIGHT.column_shading.source_wash,
            DARK.column_shading.source_wash
        );
        for ((name, l), (_, d)) in LIGHT.stages.all().into_iter().zip(DARK.stages.all()) {
            assert_ne!(l.foreground, d.foreground, "stages.{name}.foreground");
            assert_ne!(l.background, d.background, "stages.{name}.background");
            assert_ne!(l.border, d.border, "stages.{name}.border");
        }
    }

    #[test]
    fn a_stage_is_found_by_its_word_and_anything_else_is_custom() {
        let p = &LIGHT.stages;
        assert_eq!(p.for_stage("acquire"), p.acquire);
        assert_eq!(p.for_stage("Shape"), p.shape);
        assert_eq!(p.for_stage(" JOIN "), p.join);
        assert_eq!(p.for_stage("model"), p.model);
        assert_eq!(p.for_stage("Publish"), p.publish);
        assert_eq!(p.for_stage("validate"), p.custom);
        assert_eq!(p.for_stage(""), p.custom);
        for (i, name) in StagePalette::CANONICAL.iter().enumerate() {
            assert_eq!(p.all()[i].0, *name);
        }
        assert_eq!(p.all()[5].0, "custom");
    }

    #[test]
    fn light_is_lighter_than_dark_on_every_plane() {
        for (l, d) in LIGHT.planes().iter().zip(DARK.planes().iter()) {
            assert!(crate::validate::okl(*l) > crate::validate::okl(*d));
        }
    }
}
