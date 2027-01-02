//! The egui emitter of the Meridian Design System.
//!
//! `meridian-design` is framework-neutral by contract (ADR 0003): its tokens are
//! plain sRGB `Copy` data with an empty `[dependencies]`, so every consumer
//! converts them onto its own framework's types at its own boundary. This crate
//! is that boundary for egui — a thin emitter alongside the web's
//! `tokens.css` (ADR 0003; ADR 0011 places the egui
//! adapter here, beside the tokens, rather than in the consuming shell).
//!
//! Three things cross the boundary and nothing else:
//!
//! - [`theme`] — the token → `egui::Style`/`Visuals`/`FontDefinitions` bridge.
//!   Colour and type from the Meridian scales and ramp; the box model (spacing,
//!   corner radii, elevation shadows) and the animation budget from the geometry
//!   and motion tokens. [`theme::apply`] installs all of it on a context.
//! - [`Mode`] — light or dark chrome, the one argument every token accessor
//!   takes (`semantic(dark)`, `Elevation::shadow(dark)`). It lives with the
//!   adapter because it is a theme selector, not application state.
//! - [`Tokens`] + [`MeridianUi`] — the geometry a surface reaches for, behind
//!   `ui.tokens()`, so a call site spells `SPACE_4` by name instead of threading
//!   a token bundle through every signature (the rerun `UiExt` idiom).
//!
//! What does **not** live here is the shell contract — `Item`, `Panel`, the dock
//! model, the `Subject` push contract. Information architecture is
//! application-shaped and stays in its host repo; only the token adapter and the
//! reusable primitives it grows are portable enough to belong to the system
//! (decision recorded in the design ADR set).

pub mod ext;
pub mod mode;
pub mod motion;
pub mod theme;
pub mod tokens;

pub use ext::MeridianUi;
pub use mode::Mode;
pub use motion::{
    animate_eased, ease_out_cubic, motion_settings, row_highlight_scope, set_motion_settings,
    MotionSettings, TransitionState,
};
pub use tokens::{Tokens, TOKENS};

pub mod align;
pub mod icons;
pub mod widgets;

pub use icons::Icon;

// The reusable overlay/picker chrome primitives (ADR 0011): one modal chrome,
// one query line, one list-row treatment, one keystroke chip, one picker over
// N delegates, one line-tab strip, and the notification/toast layers. Each is a
// shape the tokens alone cannot supply; all of them draw exclusively through
// the token system.
pub mod button;
pub mod callout;
pub mod change_summary;
pub mod checkbox;
pub mod context_menu;
pub mod decision_card;
pub mod distribution;
pub mod empty_state;
pub mod filter_menu;
pub mod floating_panel;
pub mod key_chip;
pub mod list_row;
pub mod live_step_card;
pub mod loading;
pub mod menu;
pub mod notify;
pub mod number_input;
pub mod number_ticker;
pub mod overlay;
pub mod picker;
pub mod popover;
pub mod query;
pub mod recommendation_card;
pub mod ribbon;
pub mod run_status;
pub mod scroll_area;
pub mod section;
pub mod segmented;
pub mod select;
pub mod skeleton;
pub mod splitter;
pub mod step_row;
pub mod switch;
pub mod tabs;
pub mod tag_input;
pub mod text_field;
pub mod toggle_group;
pub mod tooltip;
pub mod vertical_tab;

pub use button::{button, Button, ButtonResponse, Weight};
pub use callout::{Callout, CalloutTone};
pub use change_summary::{
    change_summary, ChangeItem, ChangeSummary, ChangeSummaryResponse, ChangeTone,
};
pub use checkbox::{checkbox, CheckState, Checkbox, CheckboxResponse};
pub use context_menu::{context_menu, ContextMenu, ContextMenuEntry, ContextMenuResponse};
pub use decision_card::{decision_card, DecisionCard, DecisionCardResponse, DecisionOutcome};
pub use distribution::{distribution_bar, Bars, DistributionBar, DistributionResponse};
pub use empty_state::{empty_state, EmptyState, EmptyStateResponse};
pub use filter_menu::{filter_menu, FilterMenu, FilterMenuResponse, FilterOption};
pub use floating_panel::{floating_panel, FloatingPanel, FloatingPanelResponse};
pub use key_chip::{key_chip, key_chip_with, tooltip_for_action, KeyInk, KeySize};
pub use list_row::{list_row, ListRow, ListRowResponse, RowHeight, RowState};
pub use live_step_card::{
    format_duration_ms, live_step_card, LiveStepCard, LiveStepCardResponse, StepCardState,
};
pub use loading::{loading, Loading};
pub use menu::{menu_item, menu_separator, MenuItem, MenuItemResponse};
pub use notify::{
    Notification, NotificationAction, NotificationActionClick, NotificationId, NotificationLayer,
    NotificationLayerResponse, Severity, Toast, ToastLayer,
};
pub use number_input::{number_input, NumberInput, NumberInputResponse};
pub use number_ticker::{number_ticker, NumberTicker, NumberTickerResponse};
pub use overlay::{
    card_frame, overlay_frame, ModalChrome, ModalLayer, ModalLayerResponse, ModalWidth,
};
pub use picker::{
    Picker, PickerDelegate, PickerEvent, PickerHint, PickerOutcome, PickerResponse, PickerRow,
};
pub use popover::{Anchor, Popover, PopoverResponse};
pub use query::{query_line, QueryLineResponse, PROMPT_GLYPH};
pub use recommendation_card::{
    recommendation_card, RecommendationCard, RecommendationCardResponse,
};
pub use ribbon::{
    key_tip, ribbon_row, ribbon_tabs, CommandAt, RibbonRow, RibbonRowResponse, RibbonTab,
    RibbonTabs, RibbonTabsResponse, TabPick,
};
pub use run_status::{run_status, teaching_message, RunStatus};
pub use scroll_area::{scroll_area, ScrollArea, ScrollAreaResponse, ScrollAxis};
pub use section::{section, Section, SectionResponse};
pub use segmented::{segmented, Segmented, SegmentedOption, SegmentedResponse};
pub use select::{
    combobox, select, Combobox, ComboboxResponse, Select, SelectOption, SelectResponse,
};
pub use skeleton::{skeleton, Skeleton, SkeletonResponse, SkeletonShape};
pub use splitter::{splitter, Splitter, SplitterAxis, SplitterResponse};
pub use step_row::{
    step_mark, step_row, Fold, Gutter, StepEntry, StepMark, StepRow, StepRowResponse, ThinMark,
    Timeline,
};
pub use switch::{switch, Switch, SwitchResponse};
pub use tabs::{line_tabs, LineTabs, LineTabsResponse};
pub use tag_input::{tag_input, TagInput, TagInputResponse, TagItem};
pub use text_field::{text_field, TextField, TextFieldResponse};
pub use toggle_group::{toggle_group, ToggleGroup, ToggleGroupResponse, ToggleItem};
pub use tooltip::{hover_card, tooltip, HoverCard, HoverCardResponse, Tooltip};
pub use vertical_tab::{vertical_tab, VerticalTab, VerticalTabResponse};
