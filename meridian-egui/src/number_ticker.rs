//! The number ticker: a bounded `320ms` eased numeric counter.
//!
//! Smoothly rolls row totals, metrics, and summary counts toward a new target
//! over `DURATION_COUNT_S` (`320ms`, `ease_out_cubic`), formatting thousands
//! separators and optional prefix/suffix strings. Holds one constant width
//! across the entire roll (the wider of the starting and target formatted
//! strings plus a widest-digit envelope) so rolling digits never cause
//! frame-by-frame horizontal jitter, then settles cleanly onto the target's own
//! width at `t >= 1.0`. Under reduced motion it snaps immediately on frame zero
//! and requests zero repaints.

use std::hash::Hash;

use egui::{FontFamily, FontId, Sense, Vec2};
use meridian_design::semantic;
use meridian_design::typography::UI_SIZE;

use crate::motion::{ease_out_cubic, motion_settings, DURATION_COUNT_S};
use crate::theme::to_color32;
use crate::widgets::{cap_centred_galley_top, medium_family};

const VALUE_EPS: f64 = 1e-6;
const PROGRESS_SETTLE_EPS: f64 = 1e-5;

/// Configuration for [`number_ticker`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct NumberTicker<'a> {
    value: f64,
    decimals: u8,
    prefix: Option<&'a str>,
    suffix: Option<&'a str>,
    thousands_sep: bool,
    strong: bool,
    muted: bool,
    monospace: bool,
    animate_from: Option<f64>,
}

impl<'a> NumberTicker<'a> {
    /// A counter displaying `value` (rounded to whole numbers with thousands
    /// separators by default).
    pub const fn new(value: f64) -> Self {
        Self {
            value,
            decimals: 0,
            prefix: None,
            suffix: None,
            thousands_sep: true,
            strong: false,
            muted: false,
            monospace: false,
            animate_from: None,
        }
    }

    /// Number of decimal places to display (`0` by default).
    pub const fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = decimals;
        self
    }

    /// Leading text before the formatted number (for example `"+"` or `"$"`).
    pub const fn prefix(mut self, prefix: &'a str) -> Self {
        self.prefix = Some(prefix);
        self
    }

    /// Trailing text after the formatted number (for example `" rows"` or `"%"`).
    pub const fn suffix(mut self, suffix: &'a str) -> Self {
        self.suffix = Some(suffix);
        self
    }

    /// Toggle comma thousands grouping (`true` by default).
    pub const fn thousands_sep(mut self, enabled: bool) -> Self {
        self.thousands_sep = enabled;
        self
    }

    /// Render in medium weight for summary metrics.
    pub const fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    /// Render in secondary/muted ink instead of primary text ink.
    pub const fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// Render in the monospaced face (`JetBrains Mono`) for fixed-width
    /// column alignment during rolling updates.
    pub const fn monospace(mut self, monospace: bool) -> Self {
        self.monospace = monospace;
        self
    }

    /// Roll from `initial` on the first frame the ticker mounts instead of
    /// mounting already settled at `value`.
    pub const fn animate_from(mut self, initial: f64) -> Self {
        self.animate_from = Some(initial);
        self
    }
}

/// What [`number_ticker`] hands back.
#[derive(Clone, Debug)]
pub struct NumberTickerResponse {
    /// The allocated label's response.
    pub response: egui::Response,
    /// The numeric value rendered this frame.
    pub displayed: f64,
    /// The formatted text rendered this frame.
    pub text: String,
    /// `true` while rolling toward the target (`false` once settled or under
    /// reduced motion).
    pub animating: bool,
}

#[derive(Clone, Copy, Debug)]
struct TickerState {
    from: f64,
    to: f64,
    started_at: f64,
    settled: bool,
    last_pass: u64,
}

impl TickerState {
    fn evaluate(&self, now: f64) -> (f64, bool) {
        if self.settled {
            return (self.to, false);
        }
        let elapsed = (now - self.started_at).max(0.0);
        let progress = elapsed / f64::from(DURATION_COUNT_S);
        if progress >= 1.0 - PROGRESS_SETTLE_EPS {
            return (self.to, false);
        }
        let eased = f64::from(ease_out_cubic(progress as f32));
        (self.from + (self.to - self.from) * eased, true)
    }
}

fn format_number(
    value: f64,
    decimals: u8,
    thousands_sep: bool,
    prefix: Option<&str>,
    suffix: Option<&str>,
) -> String {
    let clean = if value.is_finite() { value } else { 0.0 };
    let prec = usize::from(decimals);
    let raw = format!("{:.prec$}", clean.abs());
    let neg = clean < 0.0 && raw.bytes().any(|b| matches!(b, b'1'..=b'9'));
    let (int_part, frac_part) = match raw.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (raw.as_str(), None),
    };

    let grouped = if thousands_sep && int_part.len() > 3 {
        let mut out = String::with_capacity(int_part.len() + int_part.len() / 3);
        for (idx, ch) in int_part.chars().enumerate() {
            let rem = int_part.len() - idx;
            if idx > 0 && rem % 3 == 0 {
                out.push(',');
            }
            out.push(ch);
        }
        out
    } else {
        int_part.to_owned()
    };

    let mut result = String::new();
    if let Some(p) = prefix {
        result.push_str(p);
    }
    if neg {
        result.push('-');
    }
    result.push_str(&grouped);
    if let Some(f) = frac_part {
        result.push('.');
        result.push_str(f);
    }
    if let Some(s) = suffix {
        result.push_str(s);
    }
    result
}

/// Draw an eased numeric counter keyed by `id_salt`. Snaps on frame zero when
/// reduced motion is enabled and stops requesting repaints once settled.
pub fn number_ticker(
    ui: &mut egui::Ui,
    id_salt: impl Hash + std::fmt::Debug,
    ticker: NumberTicker<'_>,
) -> NumberTickerResponse {
    let ctx = ui.ctx();
    let id = ui.id().with(("meridian_number_ticker", id_salt));
    let target = if ticker.value.is_finite() {
        ticker.value
    } else {
        0.0
    };
    let now = ctx.input(|i| i.time);
    let pass = ctx.cumulative_pass_nr();
    let reduced = motion_settings(ctx).reduced_motion;

    let (displayed, animating, roll_from) = if reduced {
        ctx.data_mut(|d| {
            d.insert_temp(
                id,
                TickerState {
                    from: target,
                    to: target,
                    started_at: now,
                    settled: true,
                    last_pass: pass,
                },
            );
        });
        (target, false, target)
    } else {
        let (val, anim, from_val) = ctx.data_mut(|d| {
            let fresh = match d.get_temp::<TickerState>(id) {
                Some(st) if pass <= st.last_pass.saturating_add(1) => Some(st),
                _ => None,
            };
            let mut state = match fresh {
                Some(mut st) => {
                    if (st.to - target).abs() > VALUE_EPS {
                        let (cur, _) = st.evaluate(now);
                        if (cur - target).abs() <= VALUE_EPS {
                            st = TickerState {
                                from: target,
                                to: target,
                                started_at: now,
                                settled: true,
                                last_pass: pass,
                            };
                        } else {
                            st = TickerState {
                                from: cur,
                                to: target,
                                started_at: now,
                                settled: false,
                                last_pass: pass,
                            };
                        }
                    }
                    st
                }
                None => match ticker.animate_from {
                    Some(start) if start.is_finite() && (start - target).abs() > VALUE_EPS => {
                        TickerState {
                            from: start,
                            to: target,
                            started_at: now,
                            settled: false,
                            last_pass: pass,
                        }
                    }
                    _ => TickerState {
                        from: target,
                        to: target,
                        started_at: now,
                        settled: true,
                        last_pass: pass,
                    },
                },
            };

            let (val, anim) = state.evaluate(now);
            let from_val = state.from;
            state.settled = !anim;
            state.last_pass = pass;
            if !anim {
                state.from = state.to;
            }
            d.insert_temp(id, state);
            (val, anim, from_val)
        });
        if anim {
            ctx.request_repaint();
        }
        (val, anim, from_val)
    };

    let text = format_number(
        displayed,
        ticker.decimals,
        ticker.thousands_sep,
        ticker.prefix,
        ticker.suffix,
    );
    let target_text = format_number(
        target,
        ticker.decimals,
        ticker.thousands_sep,
        ticker.prefix,
        ticker.suffix,
    );

    let sem = semantic(ui.visuals().dark_mode);
    let color = to_color32(if ticker.muted {
        sem.text.secondary
    } else {
        sem.text.primary
    });
    let family = if ticker.monospace {
        FontFamily::Monospace
    } else if ticker.strong {
        medium_family(ui)
    } else {
        FontFamily::Proportional
    };
    let font = FontId::new(UI_SIZE, family);

    let galley = ui
        .painter()
        .layout_no_wrap(text.clone(), font.clone(), color);
    let target_galley = ui
        .painter()
        .layout_no_wrap(target_text.clone(), font.clone(), color);
    let (reserved_w, reserved_h) = if animating {
        let from_text = format_number(
            roll_from,
            ticker.decimals,
            ticker.thousands_sep,
            ticker.prefix,
            ticker.suffix,
        );
        let wide_from: String = from_text
            .chars()
            .map(|ch| if ch.is_ascii_digit() { '8' } else { ch })
            .collect();
        let wide_to: String = target_text
            .chars()
            .map(|ch| if ch.is_ascii_digit() { '8' } else { ch })
            .collect();
        let from_g = ui.painter().layout_no_wrap(wide_from, font.clone(), color);
        let to_g = ui.painter().layout_no_wrap(wide_to, font, color);
        (
            from_g
                .size()
                .x
                .max(to_g.size().x)
                .max(target_galley.size().x),
            from_g
                .size()
                .y
                .max(to_g.size().y)
                .max(target_galley.size().y),
        )
    } else {
        (target_galley.size().x, target_galley.size().y)
    };
    let size = Vec2::new(reserved_w, reserved_h);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());

    // Announce the settled target string so assistive technology never receives
    // per-frame animation chatter.
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Label, ui.is_enabled(), &target_text)
    });

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let top = cap_centred_galley_top(painter, &galley, rect.center().y);
        let x = rect.right() - galley.size().x;
        painter.galley(egui::pos2(x, top), galley, color);
    }

    NumberTickerResponse {
        response,
        displayed,
        text,
        animating,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_integers_decimals_and_affixes() {
        assert_eq!(format_number(0.0, 0, true, None, None), "0");
        assert_eq!(
            format_number(19_028.0, 0, true, None, Some(" rows")),
            "19,028 rows"
        );
        assert_eq!(format_number(-1_234.56, 2, true, None, None), "-1,234.56");
        assert_eq!(format_number(142.0, 0, true, Some("+"), None), "+142");
        assert_eq!(format_number(-0.5, 0, true, None, None), "0");
        assert_eq!(format_number(-0.0001, 2, true, None, None), "0.00");
        assert_eq!(format_number(2027.0, 0, false, None, None), "2027");
    }
}
