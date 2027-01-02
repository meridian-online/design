//! Notifications: persistent, id-deduplicated banners and transient toasts.
//!
//! Two layers, one rule each:
//!
//! - [`NotificationLayer`] holds **persistent banners keyed by
//!   [`NotificationId`]**. Raising an id that is already present *replaces*
//!   that banner in place — it never stacks. The id is composite
//!   ([`NotificationId::composite`]) so a recurring source names itself per
//!   step: a pipeline that fails the same step five times shows one current
//!   banner, not five stale ones. Banners live until dismissed (by the user
//!   or programmatically).
//! - [`ToastLayer`] holds **transient, self-expiring toasts**. No identity,
//!   no dedup — a toast is a moment, and stacking moments is correct.
//!
//! Both draw from the semantic tokens only: overlay surface, a 0.5px warm
//! surface ring (`elevation::SURFACE_RING`), panel radius, a diffused overlay
//! shadow, and a severity dot from the matching interaction role. Severity maps
//! to a token [`Role`] ([`Severity::role`]) rather than to any colour named here.

use egui::{Align, Align2, Layout, Margin, RichText};
use meridian_design::control::ICON_SM;
use meridian_design::scales::{
    AMBER_DARK, AMBER_LIGHT, BLUE_DARK, BLUE_LIGHT, GREEN_DARK, GREEN_LIGHT, RED_DARK, RED_LIGHT,
};
use meridian_design::typography::{CHART_LABEL_SIZE, UI_SIZE};
use meridian_design::{semantic, Role};

use crate::button::{button, Button, Weight};
use crate::icons::{self, Icon};
use crate::motion::motion_settings;
use crate::overlay::overlay_surface;
use crate::theme::to_color32;
use crate::widgets::medium_family;
use crate::MeridianUi;

/// Identity for a persistent banner. Equality is what drives replacement,
/// so two banners about the same condition must construct the same id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NotificationId(egui::Id);

impl NotificationId {
    /// An id from one source value.
    pub fn new(source: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self(egui::Id::new(source))
    }

    /// A composite id: source plus step. A pipeline raising per-step banners
    /// uses one source with a step key per stage, so a re-failing stage
    /// replaces its own banner and never touches its siblings'.
    pub fn composite(
        source: impl std::hash::Hash + std::fmt::Debug,
        step: impl std::hash::Hash + std::fmt::Debug,
    ) -> Self {
        Self(egui::Id::new(source).with(step))
    }
}

/// How loudly a notification speaks. Maps onto the semantic interaction
/// roles — no colour is named in this module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// Neutral information — never used for "good".
    Info,
    /// Confirmation and healthy state.
    Success,
    /// Caution.
    Warning,
    /// Failure.
    Error,
}

impl Severity {
    /// The interaction role whose tokens this severity draws with.
    #[must_use]
    pub fn role(self) -> Role {
        match self {
            Severity::Info => Role::Info,
            Severity::Success => Role::Success,
            Severity::Warning => Role::Warning,
            Severity::Error => Role::Danger,
        }
    }

    /// Relative urgency when a visible-stack cap must choose which banners stay
    /// visible first: errors and warnings take priority over info and success.
    fn priority(self) -> u8 {
        match self {
            Severity::Error => 3,
            Severity::Warning => 2,
            Severity::Info | Severity::Success => 1,
        }
    }

    fn is_alert(self) -> bool {
        matches!(self, Severity::Warning | Severity::Error)
    }
}

/// An action button shown below a persistent banner's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationAction {
    /// Caller-defined key returned when this action is clicked.
    pub id: String,
    /// Button label.
    pub label: String,
    /// Visual weight (`Weight::Default` by default).
    pub weight: Weight,
    /// Optional hover text shown as a tooltip.
    pub hover_text: Option<String>,
}

impl NotificationAction {
    /// A default-weight action button with caller key `id` and text `label`.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            weight: Weight::Default,
            hover_text: None,
        }
    }

    /// A primary-weight action button with caller key `id` and text `label`.
    #[must_use]
    pub fn primary(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(id, label).weight(Weight::Primary)
    }

    /// Set the button's visual weight.
    #[must_use]
    pub fn weight(mut self, weight: Weight) -> Self {
        self.weight = weight;
        self
    }

    /// Set hover text shown when the pointer rests on the button.
    #[must_use]
    pub fn hover_text(mut self, text: impl Into<String>) -> Self {
        self.hover_text = Some(text.into());
        self
    }
}

/// An action button click reported by [`NotificationLayer::show`].
#[derive(Clone, Debug, PartialEq)]
pub struct NotificationActionClick {
    /// The banner whose button was clicked.
    pub notification: NotificationId,
    /// The clicked [`NotificationAction::id`].
    pub action: String,
    /// Where the clicked button drew on screen, so a caller can anchor a
    /// [`crate::Popover`] menu or card to it.
    pub rect: egui::Rect,
}

/// What [`NotificationLayer::show`] hands back for the frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NotificationLayerResponse {
    /// The banner action button clicked this frame, if any. Clicking an action
    /// does not dismiss the banner automatically; the caller calls
    /// [`NotificationLayer::dismiss`] when the action resolves it.
    pub activated: Option<NotificationActionClick>,
    /// Banners dismissed via their close (`×`) control this frame.
    pub dismissed: Vec<NotificationId>,
}

/// One persistent banner.
#[derive(Clone, Debug)]
pub struct Notification {
    /// Identity — what replacement keys on.
    pub id: NotificationId,
    /// Severity, mapped to a token role for the accent.
    pub severity: Severity,
    /// Headline.
    pub title: String,
    /// Optional supporting line, muted.
    pub body: Option<String>,
    /// Optional action buttons drawn below the text.
    pub actions: Vec<NotificationAction>,
    /// Whether the banner shows a close (`×`) button. Defaults to `true`.
    pub dismissible: bool,
}

impl Notification {
    /// A banner with a headline and no body or actions.
    pub fn new(id: NotificationId, severity: Severity, title: impl Into<String>) -> Self {
        Self {
            id,
            severity,
            title: title.into(),
            body: None,
            actions: Vec::new(),
            dismissible: true,
        }
    }

    /// Add the supporting line.
    #[must_use]
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Append one action button to the banner.
    #[must_use]
    pub fn action(mut self, action: NotificationAction) -> Self {
        self.actions.push(action);
        self
    }

    /// Append action buttons to the banner.
    #[must_use]
    pub fn actions(mut self, actions: impl IntoIterator<Item = NotificationAction>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// Control whether the banner carries a close (`×`) button. Defaults to
    /// `true`; set to `false` for a persistent condition banner resolved only
    /// by its actions or programmatically.
    #[must_use]
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }
}

/// Persistent, id-deduplicated banners, drawn anchored to the top-right of
/// the viewport in a Crisp Studio stack. The host owns the instance and calls
/// [`NotificationLayer::show`] every frame.
#[derive(Default)]
pub struct NotificationLayer {
    items: Vec<Notification>,
    max_visible: Option<usize>,
}

impl NotificationLayer {
    /// An empty layer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Cap how many banners draw visibly at once; additional banners collapse
    /// into a compact overflow summary with a quiet `Clear all` control.
    #[must_use]
    pub fn max_visible(mut self, max: usize) -> Self {
        self.max_visible = Some(max.max(1));
        self
    }

    /// Update or remove the visible banner cap at runtime.
    pub fn set_max_visible(&mut self, max: Option<usize>) {
        self.max_visible = max.map(|m| m.max(1));
    }

    /// Raise a banner. If a banner with the same id is already showing, it
    /// is **replaced in place** — same position in the stack, new content —
    /// rather than added again.
    pub fn raise(&mut self, notification: Notification) {
        match self.items.iter_mut().find(|n| n.id == notification.id) {
            Some(existing) => *existing = notification,
            None => self.items.push(notification),
        }
    }

    /// Remove the banner with `id`. Returns whether one was showing.
    pub fn dismiss(&mut self, id: NotificationId) -> bool {
        let before = self.items.len();
        self.items.retain(|n| n.id != id);
        self.items.len() != before
    }

    /// Remove every banner.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// How many banners are showing.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether no banners are showing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The banners, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &Notification> {
        self.items.iter()
    }

    /// Draw the banners. Each dismissible banner carries its own close
    /// control; dismissals are applied before returning, and any action click
    /// or dismissal is reported in [`NotificationLayerResponse`].
    pub fn show(&mut self, ctx: &egui::Context) -> NotificationLayerResponse {
        if self.items.is_empty() {
            return NotificationLayerResponse::default();
        }
        let t = ctx.tokens();
        let style = ctx.style_of(ctx.theme());
        let dark = style.visuals.dark_mode;
        let sem = semantic(dark);
        let mut dismissed: Vec<NotificationId> = Vec::new();
        let mut activated: Option<NotificationActionClick> = None;
        let mut clear_all_clicked = false;
        let (visible_indices, hidden_indices): (Vec<usize>, Vec<usize>) = match self.max_visible {
            Some(max) if self.items.len() > max => {
                // Keep highest-severity and newest banners visible when capped so
                // an incoming Error or Warning is never buried under older Info/Success.
                let mut ranked: Vec<usize> = (0..self.items.len()).collect();
                ranked.sort_by(|&a, &b| {
                    self.items[b]
                        .severity
                        .priority()
                        .cmp(&self.items[a].severity.priority())
                        .then_with(|| b.cmp(&a))
                });
                let mut vis = ranked[..max].to_vec();
                vis.sort_unstable();
                let mut hid = ranked[max..].to_vec();
                hid.sort_unstable();
                (vis, hid)
            }
            _ => ((0..self.items.len()).collect(), Vec::new()),
        };
        let overflow = hidden_indices.len();

        egui::Area::new(egui::Id::new("meridian_notification_layer"))
            .anchor(Align2::RIGHT_TOP, egui::vec2(-t.pane_gap, t.pane_gap))
            .order(egui::Order::Foreground)
            .fade_in(!motion_settings(ctx).reduced_motion)
            .show(ctx, |ui| {
                for &idx in &visible_indices {
                    let n = &self.items[idx];
                    ui.push_id(n.id, |ui| {
                        card_frame(&style, t).show(ui, |ui| {
                            crate::overlay::with_overlay_ground(ctx, || {
                                let role = if n.severity.is_alert() {
                                    egui::accesskit::Role::Alert
                                } else {
                                    egui::accesskit::Role::Status
                                };
                                ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                                    node.set_role(role);
                                });
                                let inner_w = t.modal_width_narrow - 2.0 * t.panel_padding;
                                ui.set_width(inner_w);
                                let card_left = ui.cursor().left();
                                let card_right = card_left + inner_w;
                                let mut text_left = card_left;
                                ui.horizontal_top(|ui| {
                                    severity_mark(ui, dark, n.severity);
                                    ui.add_space(t.icon_label_gap);
                                    text_left = ui.cursor().left();
                                    let dismiss_reserve = if n.dismissible {
                                        t.control_heights[1] + t.control_gap
                                    } else {
                                        0.0
                                    };
                                    let text_w =
                                        (card_right - text_left - dismiss_reserve).max(0.0);
                                    ui.vertical(|ui| {
                                        ui.set_max_width(text_w);
                                        ui.spacing_mut().item_spacing.y = t.space[1];
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&n.title)
                                                    .family(medium_family(ui))
                                                    .size(UI_SIZE)
                                                    .color(to_color32(sem.text.primary)),
                                            )
                                            .wrap(),
                                        );
                                        if let Some(body) = &n.body {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(body)
                                                        .size(UI_SIZE)
                                                        .color(to_color32(sem.text.secondary)),
                                                )
                                                .wrap(),
                                            );
                                        }
                                    });
                                    if n.dismissible {
                                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                                            if button(
                                                ui,
                                                Button::icon_only(&icons::X, "Dismiss")
                                                    .weight(Weight::Quiet)
                                                    .dense(),
                                            )
                                            .clicked
                                            {
                                                dismissed.push(n.id);
                                            }
                                        });
                                    }
                                });
                                if !n.actions.is_empty() {
                                    ui.add_space(t.control_gap);
                                    let lead = (text_left - card_left).max(0.0);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 0.0;
                                        ui.add_space(lead);
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing =
                                                egui::vec2(t.control_gap, t.space[2]);
                                            for action in &n.actions {
                                                let btn = button(
                                                    ui,
                                                    Button::new(&action.label)
                                                        .weight(action.weight),
                                                );
                                                let rect = btn.response.rect;
                                                let clicked = btn.clicked;
                                                if let Some(tip) = &action.hover_text {
                                                    btn.response.on_hover_text(tip);
                                                }
                                                if clicked {
                                                    activated = Some(NotificationActionClick {
                                                        notification: n.id,
                                                        action: action.id.clone(),
                                                        rect,
                                                    });
                                                }
                                            }
                                        });
                                    });
                                }
                            });
                        });
                    });
                    ui.add_space(t.space[3]);
                }

                if overflow > 0 {
                    let overflow_label = if overflow == 1 {
                        "+1 more notification".to_owned()
                    } else {
                        format!("+{overflow} more notifications")
                    };
                    let top_hidden_severity = hidden_indices
                        .iter()
                        .map(|&i| self.items[i].severity)
                        .max_by_key(|s| s.priority())
                        .unwrap_or(Severity::Info);
                    let any_clearable = visible_indices.iter().any(|&i| self.items[i].dismissible)
                        || hidden_indices.iter().any(|&i| {
                            self.items[i].dismissible && !self.items[i].severity.is_alert()
                        });
                    card_frame(&style, t)
                        .inner_margin(Margin::symmetric(t.panel_padding as i8, t.space[2] as i8))
                        .show(ui, |ui| {
                            crate::overlay::with_overlay_ground(ctx, || {
                                let role = if top_hidden_severity.is_alert() {
                                    egui::accesskit::Role::Alert
                                } else {
                                    egui::accesskit::Role::Status
                                };
                                ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                                    node.set_role(role);
                                });
                                let inner_w = t.modal_width_narrow - 2.0 * t.panel_padding;
                                ui.set_width(inner_w);
                                ui.horizontal(|ui| {
                                    severity_mark(ui, dark, top_hidden_severity);
                                    ui.add_space(t.space[2]);
                                    ui.label(
                                        RichText::new(overflow_label)
                                            .size(CHART_LABEL_SIZE)
                                            .color(to_color32(sem.text.secondary)),
                                    );
                                    if any_clearable {
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if button(
                                                    ui,
                                                    Button::new("Clear all")
                                                        .weight(Weight::Quiet)
                                                        .dense(),
                                                )
                                                .clicked
                                                {
                                                    clear_all_clicked = true;
                                                }
                                            },
                                        );
                                    }
                                });
                            });
                        });
                }
            });

        if clear_all_clicked {
            // Dismiss visible dismissible banners and hidden Info/Success banners,
            // never silently discarding unseen Warning/Error banners (which promote
            // into the freed visible slots on the next frame).
            for &idx in &visible_indices {
                let n = &self.items[idx];
                if n.dismissible && !dismissed.contains(&n.id) {
                    dismissed.push(n.id);
                }
            }
            for &idx in &hidden_indices {
                let n = &self.items[idx];
                if n.dismissible && !n.severity.is_alert() && !dismissed.contains(&n.id) {
                    dismissed.push(n.id);
                }
            }
        }

        for id in &dismissed {
            self.dismiss(*id);
        }

        NotificationLayerResponse {
            activated,
            dismissed,
        }
    }
}

/// One transient toast.
#[derive(Clone, Debug)]
pub struct Toast {
    /// Severity, mapped to a token role for the accent.
    pub severity: Severity,
    /// The line to show.
    pub text: String,
}

impl Toast {
    /// A toast.
    pub fn new(severity: Severity, text: impl Into<String>) -> Self {
        Self {
            severity,
            text: text.into(),
        }
    }
}

struct ToastEntry {
    toast: Toast,
    /// Wall-clock second (the host clock handed to [`ToastLayer::tick`])
    /// past which this toast is gone. `None` until first shown — the
    /// lifetime starts when the toast becomes visible, not when it was
    /// pushed.
    expires_at: Option<f64>,
}

/// How long a toast lives once visible, in seconds, unless the layer is
/// configured otherwise.
pub const DEFAULT_TOAST_SECONDS: f64 = 4.0;

/// Transient toasts, drawn anchored to the bottom-right of the viewport,
/// self-expiring. The host owns the instance and calls [`ToastLayer::show`]
/// every frame.
///
/// A toast has nothing to press, so the pointer goes through it to whatever is
/// beneath. It is at most as wide as a banner, and longer text wraps.
pub struct ToastLayer {
    items: Vec<ToastEntry>,
    duration: f64,
    /// When the stack now showing first appeared; `None` while none is.
    shown_since: Option<f64>,
}

impl Default for ToastLayer {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastLayer {
    /// An empty layer with the default lifetime.
    #[must_use]
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            duration: DEFAULT_TOAST_SECONDS,
            shown_since: None,
        }
    }

    /// An empty layer whose toasts live `seconds` once visible.
    #[must_use]
    pub fn with_duration(seconds: f64) -> Self {
        Self {
            items: Vec::new(),
            duration: seconds,
            shown_since: None,
        }
    }

    /// Queue a toast. Toasts have no identity and stack in arrival order.
    pub fn push(&mut self, toast: Toast) {
        self.items.push(ToastEntry {
            toast,
            expires_at: None,
        });
    }

    /// How many toasts are queued or visible.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether nothing is queued or visible.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Advance the clock: start the lifetime of anything newly visible and
    /// drop what has expired. [`ToastLayer::show`] calls this with egui's
    /// clock; it is public so a host (or a test) can drive expiry with its
    /// own.
    pub fn tick(&mut self, now: f64) {
        for entry in &mut self.items {
            entry.expires_at.get_or_insert(now + self.duration);
        }
        self.items
            .retain(|e| e.expires_at.is_some_and(|at| at > now));
    }

    /// Draw the toasts, expiring as it goes, and ask for a repaint at the
    /// next expiry so toasts leave on time even with no input.
    pub fn show(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        self.tick(now);
        if self.items.is_empty() {
            self.shown_since = None;
            return;
        }

        self.paint(ctx, now);

        if let Some(next) = self
            .items
            .iter()
            .filter_map(|e| e.expires_at)
            .min_by(f64::total_cmp)
        {
            let wait = (next - now).max(0.0);
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        }
    }

    /// Paint the cards, the stack's foot in the bottom-right corner.
    ///
    /// Painted rather than built from an `egui::Area` and labels, because a
    /// toast must not take the pointer from what is under it and egui has no
    /// widget that lets go of it: hit testing drops a control wholly covered by
    /// a widget on a higher layer whatever that widget senses, so an area with
    /// `interactable(false)` still swallows the click.
    fn paint(&mut self, ctx: &egui::Context, now: f64) {
        let t = ctx.tokens();
        let style = ctx.style_of(ctx.theme());
        let sem = semantic(style.visuals.dark_mode);
        let id = egui::Id::new("meridian_toast_layer");
        let layer = egui::LayerId::new(egui::Order::Foreground, id);

        // A stack arriving comes to the front and fades in, as an area does; a
        // popover or a modal opened after it is drawn over it.
        let since = *self.shown_since.get_or_insert_with(|| {
            ctx.memory_mut(|m| m.areas_mut().move_to_top(layer));
            now
        });
        let settings = motion_settings(ctx);
        let fade = if settings.reduced_motion {
            1.0
        } else {
            let age = (now - since) as f32 + ctx.input(|i| i.predicted_dt) / 2.0;
            egui::remap_clamp(age, 0.0..=style.animation_time, 0.0..=1.0)
        };
        let mut painter = ctx.layer_painter(layer);
        painter.multiply_opacity(egui::emath::easing::quadratic_out(fade));
        if fade < 1.0 {
            ctx.request_repaint();
        }

        let window = ctx.content_rect();
        let frame = card_frame(&style, t)
            .inner_margin(Margin::symmetric(t.space[4] as i8, t.space[2] as i8));
        let dot = t.space[4];
        let lead = dot + style.spacing.item_spacing.x + t.icon_label_gap;
        // No wider than a banner, nor than the window leaves.
        // `Frame::total_margin()` already includes `frame.stroke.width`.
        let margin = frame.total_margin();
        let card_width = t.modal_width_narrow.min(window.width() - 2.0 * t.pane_gap);
        let text_width = (card_width - margin.sum().x - lead).max(0.0);
        let font = egui::TextStyle::Body.resolve(&style);
        let ink = style.visuals.text_color();
        let galleys: Vec<_> = self
            .items
            .iter()
            .map(|e| painter.layout(e.toast.text.clone(), font.clone(), ink, text_width))
            .collect();

        // The stack shares one left edge, its widest card's, and is drawn from the
        // top so assistive technology reads it in arrival order.
        let gap = style.spacing.item_spacing.y + t.control_gap;
        let row_height = |g: &egui::Galley| g.size().y.max(style.spacing.interact_size.y);
        let widest = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max);
        let stack: f32 = galleys
            .iter()
            .map(|g| row_height(g) + margin.sum().y + gap)
            .sum();
        // On a whole pixel, rounded away from the corner so the gap is never
        // cut, while clamping the leading edge inside `pane_gap` on narrow windows.
        let ppp = ctx.pixels_per_point();
        let snap = |v: f32| (v * ppp).floor() / ppp;
        let min_left = window.left() + t.pane_gap + margin.left;
        let left = snap(window.right() - t.pane_gap - margin.right - widest - lead).max(min_left);
        let mut top = snap(window.bottom() - t.pane_gap - stack);
        for (i, (entry, galley)) in self.items.iter().zip(galleys).enumerate() {
            let content = egui::Rect::from_min_size(
                egui::pos2(left, top + margin.top),
                egui::vec2(lead + galley.size().x, row_height(&galley)),
            );
            top += content.height() + margin.sum().y + gap;
            let text = egui::Rect::from_min_size(
                egui::pos2(left + lead, content.center().y - galley.size().y / 2.0),
                galley.size(),
            );
            // The dot is centred on the first line, whatever the text wraps to.
            let first_line = galley.rows.first().map_or(text.height(), |r| r.height());
            painter.add(frame.paint(content));
            painter.circle_filled(
                egui::pos2(left + dot / 2.0, text.top() + first_line / 2.0),
                dot / 2.0,
                to_color32(sem.role(entry.toast.severity.role()).background.base),
            );
            painter.galley(text.min, galley, ink);
            // What a label would publish: a painted string has no node of its own.
            ctx.accesskit_node_builder(id.with(i), |node| {
                node.set_role(egui::accesskit::Role::Label);
                node.set_value(entry.toast.text.clone());
                node.set_bounds(egui::accesskit::Rect {
                    x0: text.left().into(),
                    y0: text.top().into(),
                    x1: text.right().into(),
                    y1: text.bottom().into(),
                });
            });
        }
    }
}

/// The banner/toast card: overlay surface, a `0.5 px` warm surface ring,
/// panel radius (`10 px`), and diffused overlay shadow. The toast keeps this
/// card and takes its own margin.
fn card_frame(style: &egui::Style, t: &crate::tokens::Tokens) -> egui::Frame {
    overlay_surface(style, t)
        .inner_margin(Margin::same(t.panel_padding as i8))
        .shadow(style.visuals.popup_shadow)
}

/// The severity mark: a crisp Tabler glyph in the severity role's AA-safe ink,
/// aligned to the headline's first line so severity is told by shape as well
/// as colour.
fn severity_mark(ui: &mut egui::Ui, dark: bool, severity: Severity) {
    let (icon, ink): (&Icon, _) = match severity {
        Severity::Info => (
            &icons::INFO_CIRCLE,
            if dark { BLUE_DARK[10] } else { BLUE_LIGHT[10] },
        ),
        Severity::Success => (
            &icons::CIRCLE_CHECK,
            if dark {
                GREEN_DARK[10]
            } else {
                GREEN_LIGHT[10]
            },
        ),
        Severity::Warning => (
            &icons::ALERT_TRIANGLE,
            if dark {
                AMBER_DARK[10]
            } else {
                AMBER_LIGHT[11]
            },
        ),
        Severity::Error => (
            &icons::CIRCLE_X,
            if dark { RED_DARK[10] } else { RED_LIGHT[10] },
        ),
    };
    let line_h = ui.text_style_height(&egui::TextStyle::Body);
    let top_pad = ((line_h - ICON_SM) / 2.0).max(0.0);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(top_pad);
        icon.show(ui, ICON_SM, to_color32(ink));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn banner(source: &str, step: &str, title: &str) -> Notification {
        Notification::new(
            NotificationId::composite(source, step),
            Severity::Error,
            title,
        )
    }

    #[test]
    fn raising_the_same_id_replaces_instead_of_stacking() {
        let mut layer = NotificationLayer::new();
        layer.raise(banner("pipeline", "fetch", "fetch failed"));
        layer.raise(banner("pipeline", "fetch", "fetch failed again"));
        assert_eq!(layer.len(), 1, "one id, one banner");
        assert_eq!(
            layer.iter().next().map(|n| n.title.as_str()),
            Some("fetch failed again"),
            "the newest content wins"
        );
    }

    #[test]
    fn replacement_keeps_the_banner_position() {
        let mut layer = NotificationLayer::new();
        layer.raise(banner("pipeline", "fetch", "fetch failed"));
        layer.raise(banner("pipeline", "parse", "parse failed"));
        layer.raise(banner("pipeline", "fetch", "fetch failed again"));
        let titles: Vec<&str> = layer.iter().map(|n| n.title.as_str()).collect();
        assert_eq!(titles, ["fetch failed again", "parse failed"]);
    }

    #[test]
    fn different_steps_of_one_source_are_different_banners() {
        let mut layer = NotificationLayer::new();
        layer.raise(banner("pipeline", "fetch", "fetch failed"));
        layer.raise(banner("pipeline", "parse", "parse failed"));
        assert_eq!(layer.len(), 2);
        assert_ne!(
            NotificationId::composite("pipeline", "fetch"),
            NotificationId::composite("pipeline", "parse")
        );
        assert_eq!(
            NotificationId::composite("pipeline", "fetch"),
            NotificationId::composite("pipeline", "fetch")
        );
    }

    #[test]
    fn dismiss_removes_exactly_its_banner() {
        let mut layer = NotificationLayer::new();
        layer.raise(banner("pipeline", "fetch", "fetch failed"));
        layer.raise(banner("pipeline", "parse", "parse failed"));
        assert!(layer.dismiss(NotificationId::composite("pipeline", "fetch")));
        assert_eq!(layer.len(), 1);
        assert!(
            !layer.dismiss(NotificationId::composite("pipeline", "fetch")),
            "dismissing an absent id reports false"
        );
    }

    #[test]
    fn severity_maps_onto_token_roles() {
        assert_eq!(Severity::Info.role(), Role::Info);
        assert_eq!(Severity::Success.role(), Role::Success);
        assert_eq!(Severity::Warning.role(), Role::Warning);
        assert_eq!(Severity::Error.role(), Role::Danger);
    }

    #[test]
    fn toasts_expire_after_their_duration_once_visible() {
        let mut layer = ToastLayer::with_duration(2.0);
        layer.push(Toast::new(Severity::Info, "saved"));
        layer.push(Toast::new(Severity::Info, "exported"));
        assert_eq!(layer.len(), 2);

        layer.tick(10.0); // both become visible at t=10
        assert_eq!(layer.len(), 2);
        layer.tick(11.9);
        assert_eq!(layer.len(), 2, "still inside the lifetime");
        layer.tick(12.1);
        assert_eq!(layer.len(), 0, "both expired together");
    }

    #[test]
    fn a_toast_lifetime_starts_when_first_visible_not_when_pushed() {
        let mut layer = ToastLayer::with_duration(2.0);
        layer.push(Toast::new(Severity::Info, "first"));
        layer.tick(10.0);
        layer.push(Toast::new(Severity::Info, "second")); // visible from the next tick
        layer.tick(11.0);
        layer.tick(12.5); // first (10+2) is gone; second (11+2) survives
        assert_eq!(layer.len(), 1);
        layer.tick(13.5);
        assert_eq!(layer.len(), 0);
    }

    #[test]
    fn toasts_stack_without_dedup() {
        let mut layer = ToastLayer::new();
        layer.push(Toast::new(Severity::Info, "saved"));
        layer.push(Toast::new(Severity::Info, "saved"));
        assert_eq!(layer.len(), 2, "a toast is a moment; moments stack");
    }
}
