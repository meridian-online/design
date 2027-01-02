//! The scroll area: a quiet scrollbar that honours reduced motion.
//!
//! Stock `egui::ScrollArea` fades and expands its floating scrollbar across
//! frames using `style.animation_time`. Under `MotionSettings { reduced_motion:
//! true }`, this wrapper zeroes the scoped animation time and fixes the
//! scrollbar width so the thumb appears immediately with no entrance fade and
//! requests zero ongoing animation repaints.

use std::hash::{Hash, Hasher};

use egui::{Rect, Vec2};

use crate::motion::{motion_settings, DURATION_MICRO_S};

/// Which directions a [`ScrollArea`] scrolls along.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAxis {
    /// Scroll vertically only.
    #[default]
    Vertical,
    /// Scroll horizontally only.
    Horizontal,
    /// Scroll both vertically and horizontally.
    Both,
}

/// Configuration for [`scroll_area`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ScrollArea {
    axis: ScrollAxis,
    id_salt: Option<u64>,
    max_height: Option<f32>,
    max_width: Option<f32>,
    auto_shrink: [bool; 2],
}

impl Default for ScrollArea {
    fn default() -> Self {
        Self::vertical()
    }
}

impl ScrollArea {
    /// A vertical scroll area that expands to fill available space along both
    /// axes by default. Call [`ScrollArea::auto_shrink`] to shrink either axis
    /// to its content.
    pub const fn vertical() -> Self {
        Self {
            axis: ScrollAxis::Vertical,
            id_salt: None,
            max_height: None,
            max_width: None,
            auto_shrink: [false, false],
        }
    }

    /// A horizontal scroll area.
    pub const fn horizontal() -> Self {
        Self {
            axis: ScrollAxis::Horizontal,
            id_salt: None,
            max_height: None,
            max_width: None,
            auto_shrink: [false, false],
        }
    }

    /// A scroll area that scrolls along both axes.
    pub const fn both() -> Self {
        Self {
            axis: ScrollAxis::Both,
            id_salt: None,
            max_height: None,
            max_width: None,
            auto_shrink: [false, false],
        }
    }

    /// Disambiguate scroll offset memory when sibling scroll areas appear in
    /// the same parent `Ui`.
    pub fn id_salt(mut self, salt: impl Hash) -> Self {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        salt.hash(&mut hasher);
        self.id_salt = Some(hasher.finish());
        self
    }

    /// Cap the scroll viewport height in logical pixels.
    pub const fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }

    /// Cap the scroll viewport width in logical pixels.
    pub const fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Control whether the viewport shrinks to its content along `[x, y]`.
    pub const fn auto_shrink(mut self, auto_shrink: [bool; 2]) -> Self {
        self.auto_shrink = auto_shrink;
        self
    }
}

/// What [`scroll_area`] hands back.
pub struct ScrollAreaResponse<R> {
    /// What the body closure returned.
    pub inner: R,
    /// Viewport rectangle occupied by the scrollable content.
    pub inner_rect: Rect,
    /// Total measured size of the inner content.
    pub content_size: Vec2,
    /// Whether reduced-motion scrollbar suppression was active this frame.
    pub reduced_motion_applied: bool,
}

/// Draw a scrollable region styled with quiet Meridian scrollbars that
/// suppress entrance fade animations when reduced motion is enabled.
pub fn scroll_area<R>(
    ui: &mut egui::Ui,
    area: ScrollArea,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> ScrollAreaResponse<R> {
    let reduced = motion_settings(ui.ctx()).reduced_motion;
    // `egui::ScrollArea` calls `ctx.animate_bool`, which reads the context's
    // theme `animation_time` rather than the child `Ui`'s scoped style. Zero
    // it for the duration of the scroll area when reduced motion is active so
    // scrollbars never schedule multi-frame fade/growth repaints.
    let active_theme = ui.ctx().theme();
    let prev_ctx_anim = if reduced {
        let prev = ui.ctx().style_of(active_theme).animation_time;
        ui.ctx()
            .style_mut_of(active_theme, |s| s.animation_time = 0.0);
        Some(prev)
    } else {
        None
    };

    let output = ui.scope(|ui| {
        let style = ui.style_mut();
        let scroll = &mut style.spacing.scroll;
        scroll.floating = true;
        scroll.bar_width = 6.0;
        scroll.bar_inner_margin = 2.0;
        scroll.bar_outer_margin = 2.0;
        scroll.handle_min_length = 24.0;
        scroll.foreground_color = false;
        scroll.dormant_background_opacity = 0.0;
        scroll.active_background_opacity = 0.0;
        scroll.interact_background_opacity = 0.0;

        if reduced {
            // Suppress multi-frame fade and width-growth animations completely,
            // holding the steady full-width thumb opacity shown on the sheet.
            style.animation_time = 0.0;
            scroll.floating_width = scroll.bar_width;
            scroll.dormant_handle_opacity = 0.65;
            scroll.active_handle_opacity = 0.65;
            scroll.interact_handle_opacity = 0.85;
        } else {
            style.animation_time = DURATION_MICRO_S;
            scroll.floating_width = 2.0;
            scroll.dormant_handle_opacity = 0.45;
            scroll.active_handle_opacity = 0.65;
            scroll.interact_handle_opacity = 0.85;
        }

        let directions = match area.axis {
            ScrollAxis::Vertical => [false, true],
            ScrollAxis::Horizontal => [true, false],
            ScrollAxis::Both => [true, true],
        };
        let mut inner_area = egui::ScrollArea::new(directions).auto_shrink(area.auto_shrink);
        if let Some(salt) = area.id_salt {
            inner_area = inner_area.id_salt(salt);
        }
        if let Some(h) = area.max_height {
            inner_area = inner_area.max_height(h);
        }
        if let Some(w) = area.max_width {
            inner_area = inner_area.max_width(w);
        }
        inner_area.show(ui, body)
    });

    if let Some(prev) = prev_ctx_anim {
        ui.ctx()
            .style_mut_of(active_theme, |s| s.animation_time = prev);
    }

    ScrollAreaResponse {
        inner: output.inner.inner,
        inner_rect: output.inner.inner_rect,
        content_size: output.inner.content_size,
        reduced_motion_applied: reduced,
    }
}
