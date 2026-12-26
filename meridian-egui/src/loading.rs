//! The loading cue: the Meridian mark forming, with the words that say what is
//! being waited for.
//!
//! It takes the place of egui's spinner wherever work can pass 100 ms
//! (`guidelines/speed.md`). The motion is the tracked brand animation and
//! nothing here redraws it: the geometry, the timing and the inks are read from
//! [`meridian_design::brand::MOTION_FORM_LOTTIE`] and its dark twin, so a change
//! to the animation reaches this component without an edit.
//!
//! Two rungs: [`ICON_MD`] beside a line of text, and [`Loading::large`], twice
//! [`ICON_XL`], for a pane with nothing else in it yet. The label sits after the
//! mark in secondary ink. Words are required, because a still mark says the
//! brand and not that anything is happening; [`Loading::mark_only`] leaves them
//! undrawn where they already stand beside it, and a screen reader still gets
//! them.
//!
//! [`Loading::still`] draws the assembled mark and asks for no further frame,
//! for a person who has asked for less motion. egui does not report that
//! preference, so the host passes it.
//!
//! The component holds nothing between frames. Its place in the 7.2 s loop comes
//! from egui's clock, so every cue on screen moves together, and it asks for the
//! next frame at the animation's own rate and not faster.

use std::sync::OnceLock;
use std::time::Duration;

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::text::LayoutJob;
use egui::{Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, TextFormat, Vec2};
use meridian_design::brand::{MOTION_FORM_LOTTIE, MOTION_FORM_LOTTIE_DARK};
use meridian_design::control::{ICON_MD, ICON_XL};
use meridian_design::semantic;
use meridian_design::spacing::ROW_GRID;
use meridian_design::typography::UI_SIZE;
use serde_json::Value;

use crate::motion::{lerp_color, motion_settings};
use crate::theme::to_color32;
use crate::widgets::{cap_centred_galley_top, mode_of};
use crate::MeridianUi;

/// One loading cue's configuration, drawn by [`loading`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Loading<'a> {
    label: &'a str,
    large: bool,
    mark_only: bool,
    still: bool,
}

impl<'a> Loading<'a> {
    /// The cue with `label` beside it: the caller's words for what is being
    /// waited for ("Downloading the map").
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            large: false,
            mark_only: false,
            still: false,
        }
    }

    /// The large rung, for a pane that holds nothing else yet.
    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }

    /// Draw the mark without its words, where they already stand beside it. The
    /// label still names the cue to a screen reader.
    pub fn mark_only(mut self) -> Self {
        self.mark_only = true;
        self
    }

    /// The assembled mark, not moving, when `still` is true.
    pub fn still(mut self, still: bool) -> Self {
        self.still = still;
        self
    }

    fn side(&self) -> f32 {
        if self.large {
            2.0 * ICON_XL
        } else {
            ICON_MD
        }
    }
}

/// Draw the loading cue. Its accessibility node is a `ProgressIndicator` with no
/// value, named by the label.
pub fn loading(ui: &mut egui::Ui, cue: Loading<'_>) -> egui::Response {
    let t = ui.tokens();
    let dark = mode_of(ui).is_dark();
    let settings = motion_settings(ui.ctx());
    let effective_still = cue.still || settings.reduced_motion;
    let side = cue.side();
    let sem = semantic(dark);
    let secondary = to_color32(sem.text.secondary);
    let primary = to_color32(sem.text.primary);
    let now = ui.input(|i| i.time);
    let galley = (!cue.mark_only).then(|| {
        let mut job = if settings.is_candidate() && !effective_still && !cue.label.is_empty() {
            // Calm shimmer sweep over the waiting label on a 1.6 s cycle, tied
            // to the cue's single animation clock so only one element moves.
            let phase = ((now / 1.6) % 1.0) as f32;
            let count = cue.label.chars().count().max(1) as f32;
            let mut shimmer = LayoutJob::default();
            for (idx, ch) in cue.label.chars().enumerate() {
                let u = idx as f32 / count;
                // Highlight wave sweeps smoothly across the label width.
                let dist = (u - (phase * 1.6 - 0.3)).abs();
                let glow = (1.0 - (dist / 0.28).min(1.0)).powi(2);
                let colour = lerp_color(secondary, primary, glow);
                let mut buf = [0u8; 4];
                shimmer.append(
                    ch.encode_utf8(&mut buf),
                    0.0,
                    TextFormat::simple(FontId::proportional(UI_SIZE), colour),
                );
            }
            shimmer
        } else {
            LayoutJob::single_section(
                cue.label.to_owned(),
                TextFormat::simple(FontId::proportional(UI_SIZE), secondary),
            )
        };
        job.wrap.max_rows = 1;
        job.wrap.max_width = f32::INFINITY;
        ui.painter().layout_job(job)
    });
    let size = match &galley {
        Some(g) => Vec2::new(side + t.icon_label_gap + g.size().x, side.max(ROW_GRID)),
        None => Vec2::splat(side),
    };
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let enabled = ui.is_enabled();
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::ProgressIndicator, enabled, cue.label)
    });
    if ui.is_rect_visible(rect) {
        let form = form(dark);
        let frame = if effective_still {
            form.rest
        } else {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(1.0 / form.rate));
            (now * form.rate) % form.length
        };
        let mark = Rect::from_min_size(
            Pos2::new(rect.left(), rect.center().y - side / 2.0),
            Vec2::splat(side),
        );
        let shapes = form.shapes(mark, frame, ui.ctx().pixels_per_point());
        ui.painter().extend(shapes);
        if let Some(galley) = galley {
            let top = cap_centred_galley_top(ui.painter(), &galley, rect.center().y);
            let left = mark.right() + t.icon_label_gap;
            ui.painter()
                .galley(Pos2::new(left, top), galley, Color32::PLACEHOLDER);
        }
    }
    response
}

// ─── the animation ──────────────────────────────────────────────────────────
//
// The tracked file uses a small part of Lottie, and this reads that part:
// stroked paths drawn by a trim pair, filled paths uncovered by a rectangle
// that slides across them, and a disc that clips the strokes (the filled paths
// are the mark's own, and lie inside it). Anything else in the file is an error,
// a property this ignores included when it is not at rest, and the test below
// raises it before it can reach a screen.

/// A property over time, as `(frame, value, ease out, ease in)`.
type Key = (f64, f64, [f64; 2], [f64; 2]);

#[derive(Debug)]
struct Ramp(Vec<Key>);

impl Ramp {
    fn at(&self, frame: f64) -> f64 {
        let keys = &self.0;
        let next = keys.partition_point(|k| k.0 <= frame);
        if next == 0 {
            return keys[0].1;
        }
        if next == keys.len() {
            return keys[next - 1].1;
        }
        let (from, to) = (&keys[next - 1], &keys[next]);
        let u = (frame - from.0) / (to.0 - from.0);
        from.1 + (to.1 - from.1) * ease(u, from.2, from.3)
    }
}

/// `cubic-bezier(o, i)` at `x`, by bisection: the curve is monotone in `x`.
fn ease(x: f64, o: [f64; 2], i: [f64; 2]) -> f64 {
    let bezier = |a: f64, b: f64, s: f64| {
        let r = 1.0 - s;
        3.0 * r * r * s * a + 3.0 * r * s * s * b + s * s * s
    };
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if bezier(o[0], i[0], mid) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    bezier(o[1], i[1], (lo + hi) / 2.0)
}

#[derive(Debug)]
enum Paint {
    /// A path drawn between two fractions of its length.
    Stroke {
        path: Vec<[f64; 2]>,
        /// Distance along `path` at each point.
        run: Vec<f64>,
        start: Ramp,
        end: Ramp,
        width: f64,
        /// Clipped to the disc.
        clipped: bool,
    },
    /// Closed paths, visible between a sliding rectangle's two sides.
    Fill {
        paths: Vec<Vec<[f64; 2]>>,
        /// The rectangle's centre.
        wipe: Ramp,
        half: f64,
    },
}

#[derive(Debug)]
struct Layer {
    from: f64,
    to: f64,
    ink: Color32,
    paint: Paint,
}

#[derive(Debug)]
struct Form {
    /// The canvas's side, in the file's units.
    canvas: f64,
    rate: f64,
    length: f64,
    /// A frame on which the mark is whole.
    rest: f64,
    /// Back to front.
    layers: Vec<Layer>,
}

fn form(dark: bool) -> &'static Form {
    static LIGHT: OnceLock<Form> = OnceLock::new();
    static DARK: OnceLock<Form> = OnceLock::new();
    let (cell, source) = if dark {
        (&DARK, MOTION_FORM_LOTTIE_DARK)
    } else {
        (&LIGHT, MOTION_FORM_LOTTIE)
    };
    cell.get_or_init(|| Form::read(source).expect("the tracked animation is readable"))
}

type Read<T> = Result<T, String>;

fn num(v: &Value) -> Read<f64> {
    v.as_f64().ok_or_else(|| format!("not a number: {v}"))
}

fn list(v: &Value) -> Read<&Vec<Value>> {
    v.as_array().ok_or_else(|| format!("not a list: {v}"))
}

fn point(v: &Value) -> Read<[f64; 2]> {
    Ok([num(&v[0])?, num(&v[1])?])
}

/// The first component of an animated or fixed property.
fn ramp(v: &Value) -> Read<Ramp> {
    if v["a"] != 1 {
        let k = &v["k"];
        let value = num(if k.is_array() { &k[0] } else { k })?;
        return Ok(Ramp(vec![(0.0, value, [0.0; 2], [1.0; 2])]));
    }
    let handle = |h: &Value, rest: f64| -> Read<[f64; 2]> {
        if h.is_null() {
            Ok([rest; 2])
        } else {
            Ok([num(&h["x"][0])?, num(&h["y"][0])?])
        }
    };
    list(&v["k"])?
        .iter()
        .map(|k| {
            Ok((
                num(&k["t"])?,
                num(&k["s"][0])?,
                handle(&k["o"], 0.0)?,
                handle(&k["i"], 1.0)?,
            ))
        })
        .collect::<Read<Vec<Key>>>()
        .map(Ramp)
}

/// Refuse a property this does not draw, unless it is fixed at `rest`.
fn at_rest(name: &str, v: &Value, rest: &[f64]) -> Read<()> {
    let k = &v["k"];
    let is = |v: &Value, r: f64| v.as_f64() == Some(r);
    let still = v["a"] != 1
        && match k.as_array() {
            Some(k) => rest.iter().zip(k).all(|(r, v)| is(v, *r)) && k.len() >= rest.len(),
            None => rest.len() == 1 && is(k, rest[0]),
        };
    if v.is_null() || still {
        Ok(())
    } else {
        Err(format!("{name} is {v}, which this does not draw"))
    }
}

/// Refuse a transform that moves, turns, scales or fades what it holds. One that
/// `slides` may move: its position is read where it is used.
fn transform_at_rest(t: &Value, slides: bool) -> Read<()> {
    at_rest("opacity", &t["o"], &[100.0])?;
    at_rest("rotation", &t["r"], &[0.0])?;
    at_rest("scale", &t["s"], &[100.0, 100.0])?;
    at_rest("skew", &t["sk"], &[0.0])?;
    if slides || t["p"] == t["a"] {
        return Ok(());
    }
    at_rest("position", &t["p"], &[0.0, 0.0])?;
    at_rest("anchor", &t["a"], &[0.0, 0.0])
}

/// The items of a layer's one shape group.
fn only_group(layer: &Value) -> Read<&Vec<Value>> {
    match list(&layer["shapes"])?.as_slice() {
        [group] => list(&group["it"]),
        groups => Err(format!("a layer of {} groups, not one", groups.len())),
    }
}

/// Refuse a layer whose clock is not the file's.
fn starts_with_the_file(layer: &Value) -> Read<()> {
    if num(&layer["st"])? == 0.0 {
        Ok(())
    } else {
        Err("a layer that starts at another time".into())
    }
}

/// The one shape of a matte, solid and at rest in its group, checked to be of
/// `kind`.
fn matte_shape<'v>(matte: &'v Value, kind: &str) -> Read<&'v Value> {
    starts_with_the_file(matte)?;
    let [shape, fill, place] = only_group(matte)?.as_slice() else {
        return Err("a matte that is not one filled shape".into());
    };
    if shape["ty"] != kind || fill["ty"] != "fl" || place["ty"] != "tr" {
        return Err(format!("a matte that is not a filled {kind}"));
    }
    at_rest("matte opacity", &fill["o"], &[100.0])?;
    transform_at_rest(place, false)?;
    Ok(shape)
}

/// A cubic path, flattened finely enough for the large rung on a dense screen.
fn flatten(shape: &Value) -> Read<Vec<[f64; 2]>> {
    const STEPS: usize = 24;
    let k = &shape["ks"]["k"];
    let (v, i, o) = (list(&k["v"])?, list(&k["i"])?, list(&k["o"])?);
    let closed = k["c"] == true;
    let mut out = vec![point(&v[0])?];
    for a in 0..if closed { v.len() } else { v.len() - 1 } {
        let b = (a + 1) % v.len();
        let (p, q, leave, arrive) = (point(&v[a])?, point(&v[b])?, point(&o[a])?, point(&i[b])?);
        let straight = leave == [0.0; 2] && arrive == [0.0; 2];
        let steps = if straight { 1 } else { STEPS };
        for n in 1..=steps {
            let s = n as f64 / steps as f64;
            let r = 1.0 - s;
            out.push([0, 1].map(|d| {
                r * r * r * p[d]
                    + 3.0 * r * r * s * (p[d] + leave[d])
                    + 3.0 * r * s * s * (q[d] + arrive[d])
                    + s * s * s * q[d]
            }));
        }
    }
    Ok(out)
}

fn ink(shape: &Value) -> Read<Color32> {
    let c = &shape["c"]["k"];
    let q = |n: usize| num(&c[n]).map(|v| (v * 255.0).round() as u8);
    Ok(Color32::from_rgb(q(0)?, q(1)?, q(2)?))
}

impl Form {
    fn read(source: &str) -> Read<Self> {
        let doc: Value = serde_json::from_str(source).map_err(|e| e.to_string())?;
        let mut form = Self {
            canvas: num(&doc["w"])?,
            rate: num(&doc["fr"])?,
            length: num(&doc["op"])?,
            rest: 0.0,
            layers: Vec::new(),
        };
        form.comp(&doc, &doc["layers"], false)?;
        // The file lists layers front to back.
        form.layers.reverse();
        form.rest = form.whole().ok_or("the mark is never whole")?;
        Ok(form)
    }

    fn comp(&mut self, doc: &Value, layers: &Value, clipped: bool) -> Read<()> {
        let layers = list(layers)?;
        for (n, layer) in layers.iter().enumerate() {
            if layer["td"] == 1 {
                continue; // a matte, read with the layer it cuts
            }
            let matte = (layer["tt"] == 1).then(|| &layers[n - 1]);
            transform_at_rest(&layer["ks"], false)?;
            starts_with_the_file(layer)?;
            if layer["ty"] == 0 {
                let id = &layer["refId"];
                let asset = list(&doc["assets"])?
                    .iter()
                    .find(|a| a["id"] == *id)
                    .ok_or_else(|| format!("no asset {id}"))?;
                // The only matte on a composition is the disc: as wide as the
                // canvas, centred on it, and there throughout.
                if let Some(disc) = matte {
                    transform_at_rest(&disc["ks"], false)?;
                    let shape = matte_shape(disc, "el")?;
                    let c = self.canvas;
                    at_rest("the disc's centre", &shape["p"], &[c / 2.0, c / 2.0])?;
                    at_rest("the disc's size", &shape["s"], &[c, c])?;
                    if num(&disc["ip"])? > 0.0 || num(&disc["op"])? < self.length {
                        return Err("a disc that is not there throughout".into());
                    }
                }
                self.comp(doc, &asset["layers"], clipped || matte.is_some())?;
                continue;
            }
            self.layers.push(Layer {
                from: num(&layer["ip"])?,
                to: num(&layer["op"])?,
                ..Self::layer(layer, matte, clipped, self.canvas)?
            });
        }
        Ok(())
    }

    fn layer(layer: &Value, matte: Option<&Value>, clipped: bool, canvas: f64) -> Read<Layer> {
        let mut paths = Vec::new();
        let mut trim = None;
        let mut painted = None;
        for item in only_group(layer)? {
            match item["ty"].as_str().unwrap_or_default() {
                "sh" => paths.push(flatten(item)?),
                "tm" => {
                    at_rest("trim offset", &item["o"], &[0.0])?;
                    trim = Some((ramp(&item["s"])?, ramp(&item["e"])?));
                }
                "st" => {
                    at_rest("stroke opacity", &item["o"], &[100.0])?;
                    painted = Some((ink(item)?, Some(num(&item["w"]["k"])?)));
                }
                "fl" => {
                    at_rest("fill opacity", &item["o"], &[100.0])?;
                    if item["r"] != 1 {
                        return Err("a fill that is not by the non-zero rule".into());
                    }
                    painted = Some((ink(item)?, None));
                }
                "tr" => transform_at_rest(item, false)?,
                other => return Err(format!("a shape this does not draw: {other}")),
            }
        }
        let (ink, width) = painted.ok_or("a layer with no paint")?;
        let paint = match (width, trim, matte) {
            (Some(width), Some((start, end)), None) => {
                let path = paths.pop().ok_or("a stroke with no path")?;
                let mut run = vec![0.0];
                for w in path.windows(2) {
                    let step = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
                    run.push(run[run.len() - 1] + step);
                }
                Paint::Stroke {
                    path,
                    run,
                    start,
                    end,
                    width,
                    clipped,
                }
            }
            (None, None, Some(matte)) => {
                transform_at_rest(&matte["ks"], true)?;
                let rect = matte_shape(matte, "rc")?;
                if matte["ip"] != layer["ip"] || matte["op"] != layer["op"] {
                    return Err("a wipe that is not there as long as its fill".into());
                }
                // It slides across and not down, and is as tall as the canvas.
                let across = |p: &Value| num(&p[1]).map(|y| y == canvas / 2.0);
                let position = &matte["ks"]["p"];
                let mut level = true;
                for key in list(&position["k"])? {
                    level &= across(if position["a"] == 1 {
                        &key["s"]
                    } else {
                        &position["k"]
                    })?;
                }
                at_rest("the wipe's anchor", &matte["ks"]["a"], &[0.0, 0.0])?;
                at_rest("the wipe's centre", &rect["p"], &[0.0, 0.0])?;
                if !level || num(&rect["s"]["k"][1])? < canvas {
                    return Err("a wipe that does not cover the canvas top to foot".into());
                }
                let wipe = ramp(position)?;
                Paint::Fill {
                    paths,
                    wipe,
                    half: num(&rect["s"]["k"][0])? / 2.0,
                }
            }
            _ => return Err("a layer that is neither a drawn stroke nor a wiped fill".into()),
        };
        Ok(Layer {
            from: 0.0,
            to: 0.0,
            ink,
            paint,
        })
    }

    /// The middle of the time every filled layer is fully uncovered.
    fn whole(&self) -> Option<f64> {
        let whole: Vec<f64> = (0..self.length as usize)
            .map(|f| f as f64)
            .filter(|&f| {
                self.layers.iter().all(|l| match &l.paint {
                    Paint::Stroke { .. } => true,
                    Paint::Fill { wipe, half, .. } => {
                        let x = wipe.at(f);
                        l.from <= f && f < l.to && x - half <= 0.0 && x + half >= self.canvas
                    }
                })
            })
            .collect();
        whole.get(whole.len() / 2).copied()
    }

    /// Everything on `frame`, drawn into `rect`, back to front.
    fn shapes(&self, rect: Rect, frame: f64, ppp: f32) -> Vec<Shape> {
        let scale = f64::from(rect.width()) / self.canvas;
        let place =
            |p: [f64; 2]| rect.min + Vec2::new((p[0] * scale) as f32, (p[1] * scale) as f32);
        let mut out = Vec::new();
        for layer in &self.layers {
            if frame < layer.from || frame >= layer.to {
                continue;
            }
            match &layer.paint {
                Paint::Stroke {
                    path,
                    run,
                    start,
                    end,
                    width,
                    clipped,
                } => {
                    let total = run[run.len() - 1];
                    let (a, b) = (
                        start.at(frame) / 100.0 * total,
                        end.at(frame) / 100.0 * total,
                    );
                    // The pen is a fiftieth of the mark, which on the small rung
                    // is a third of a pixel. It never goes under a point.
                    let pen = ((width * scale) as f32).max(1.0);
                    for line in cut(path, run, a, b, clipped.then_some(self.canvas / 2.0)) {
                        let points: Vec<Pos2> = line.iter().map(|p| place(*p)).collect();
                        for tip in [points[0], points[points.len() - 1]] {
                            out.push(Shape::circle_filled(tip, pen / 2.0, layer.ink));
                        }
                        out.push(Shape::line(points, Stroke::new(pen, layer.ink)));
                    }
                }
                Paint::Fill { paths, wipe, half } => {
                    let x = wipe.at(frame);
                    let mesh = fill(paths, [x - half, x + half], layer.ink, rect, scale, ppp);
                    if !mesh.is_empty() {
                        out.push(Shape::mesh(mesh));
                    }
                }
            }
        }
        out
    }
}

/// The stretch of `path` between two distances along it, split where it leaves a
/// disc of radius `disc` centred on the canvas.
fn cut(path: &[[f64; 2]], run: &[f64], a: f64, b: f64, disc: Option<f64>) -> Vec<Vec<[f64; 2]>> {
    if b - a < 1e-6 {
        return Vec::new();
    }
    let at = |d: f64| {
        let n = run.partition_point(|r| *r <= d).clamp(1, run.len() - 1);
        let u = ((d - run[n - 1]) / (run[n] - run[n - 1])).clamp(0.0, 1.0);
        [0, 1].map(|c| path[n - 1][c] + (path[n][c] - path[n - 1][c]) * u)
    };
    // Even steps, so a long straight run is sampled where it crosses the disc.
    let steps = (((b - a) / 6.0).ceil() as usize).max(1);
    let mut lines = vec![Vec::new()];
    for n in 0..=steps {
        let p = at(a + (b - a) * n as f64 / steps as f64);
        let inside = disc.is_none_or(|r| (p[0] - r).hypot(p[1] - r) <= r);
        match lines.last_mut() {
            Some(line) if inside => line.push(p),
            Some(line) if !line.is_empty() => lines.push(Vec::new()),
            _ => {}
        }
    }
    lines.retain(|l| l.len() > 1);
    lines
}

/// Closed paths filled by the non-zero rule between two vertical edges, as one
/// quad per run of equally covered pixels.
///
/// egui's own fill takes convex shapes only, and the mark's teeth are not
/// convex. The runs lie on the screen's pixel grid, so nothing is blurred twice.
fn fill(
    paths: &[Vec<[f64; 2]>],
    visible: [f64; 2],
    ink: Color32,
    rect: Rect,
    scale: f64,
    ppp: f32,
) -> Mesh {
    const LINES: usize = 5;
    let mut mesh = Mesh::default();
    let ppp64 = f64::from(ppp);
    let origin = [
        f64::from(rect.left()) * ppp64,
        f64::from(rect.top()) * ppp64,
    ];
    let unit = scale * ppp64;
    let first = [origin[0].floor(), origin[1].floor()];
    let count = |far: f32, near: f64| (f64::from(far) * ppp64 - near).ceil().max(0.0) as usize;
    let (columns, rows) = (
        count(rect.right(), first[0]),
        count(rect.bottom(), first[1]),
    );
    let mut cover = vec![0.0_f64; columns];
    let mut crossings: Vec<(f64, i32)> = Vec::new();
    for row in 0..rows {
        cover.fill(0.0);
        for line in 0..LINES {
            let screen = first[1] + row as f64 + (line as f64 + 0.5) / LINES as f64;
            let y = (screen - origin[1]) / unit;
            crossings.clear();
            for path in paths {
                for w in path.windows(2) {
                    let (p, q) = (w[0], w[1]);
                    if (p[1] <= y) != (q[1] <= y) {
                        let x = p[0] + (q[0] - p[0]) * (y - p[1]) / (q[1] - p[1]);
                        crossings.push((x, if q[1] > p[1] { 1 } else { -1 }));
                    }
                }
            }
            crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut winding = 0;
            for pair in crossings.windows(2) {
                winding += pair[0].1;
                if winding == 0 {
                    continue;
                }
                let (from, to) = (pair[0].0.max(visible[0]), pair[1].0.min(visible[1]));
                if to <= from {
                    continue;
                }
                let column = |x: f64| (x * unit + origin[0] - first[0]).clamp(0.0, columns as f64);
                let (from, to) = (column(from), column(to));
                for (n, c) in cover
                    .iter_mut()
                    .enumerate()
                    .take(to.ceil() as usize)
                    .skip(from as usize)
                {
                    let n = n as f64;
                    *c += (to.min(n + 1.0) - from.max(n)).max(0.0) / LINES as f64;
                }
            }
        }
        let level = |c: f64| (c.min(1.0) * 255.0).round() as u8;
        let mut n = 0;
        while n < columns {
            let alpha = level(cover[n]);
            let start = n;
            while n < columns && level(cover[n]) == alpha {
                n += 1;
            }
            if alpha > 0 {
                let at = |x: usize, y: usize| {
                    Pos2::new(
                        ((first[0] + x as f64) / ppp64) as f32,
                        ((first[1] + y as f64) / ppp64) as f32,
                    )
                };
                quad(
                    &mut mesh,
                    Rect::from_min_max(at(start, row), at(n, row + 1)),
                    ink.gamma_multiply_u8(alpha),
                );
            }
        }
    }
    mesh
}

fn quad(mesh: &mut Mesh, rect: Rect, color: Color32) {
    let n = mesh.vertices.len() as u32;
    for pos in [
        rect.left_top(),
        rect.right_top(),
        rect.left_bottom(),
        rect.right_bottom(),
    ] {
        mesh.vertices.push(Vertex {
            pos,
            uv: WHITE_UV,
            color,
        });
    }
    mesh.add_triangle(n, n + 1, n + 2);
    mesh.add_triangle(n + 2, n + 1, n + 3);
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECT: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(48.0, 48.0));

    #[test]
    fn both_tracked_files_are_read_whole() {
        for source in [MOTION_FORM_LOTTIE, MOTION_FORM_LOTTIE_DARK] {
            let form = Form::read(source).expect("readable");
            assert_eq!((form.rate, form.length), (25.0, 180.0));
            let strokes = form
                .layers
                .iter()
                .filter(|l| matches!(l.paint, Paint::Stroke { .. }))
                .count();
            // An arc and three strokes, then three rows of the mark; each with
            // the wake of two behind it.
            assert_eq!((strokes, form.layers.len() - strokes), (12, 9));
        }
    }

    #[test]
    fn a_file_using_something_this_does_not_draw_is_refused() {
        let doc: Value = serde_json::from_str(MOTION_FORM_LOTTIE).unwrap();
        // The first stroke drawn: its layer, and the items of its one group.
        let orbit = doc["layers"]
            .as_array()
            .unwrap()
            .iter()
            .position(|l| l["shapes"][0]["it"][1]["ty"] == "tm")
            .expect("a trimmed stroke at the top of the file");
        let refused = |what: &str, change: &dyn Fn(&mut Value)| {
            let mut odd = doc.clone();
            change(&mut odd["layers"][orbit]);
            assert_ne!(odd, doc, "{what}: nothing changed");
            assert!(Form::read(&odd.to_string()).is_err(), "{what} was let by");
        };
        assert!(Form::read(&doc.to_string()).is_ok());
        refused("an unknown shape", &|l| {
            l["shapes"][0]["it"][1]["ty"] = "rp".into();
        });
        refused("a faded layer", &|l| l["ks"]["o"]["k"] = 50.into());
        refused("a turned layer", &|l| l["ks"]["r"]["k"] = 10.into());
        refused("a moved layer", &|l| l["ks"]["p"]["k"][0] = 5.into());
        refused("a layer that starts late", &|l| l["st"] = 5.into());
        refused("a trim offset", &|l| {
            l["shapes"][0]["it"][1]["o"]["k"] = 90.into();
        });
        refused("a faded stroke", &|l| {
            l["shapes"][0]["it"][2]["o"]["k"] = 50.into();
        });
        refused("a second group", &|l| {
            let group = l["shapes"][0].clone();
            l["shapes"].as_array_mut().unwrap().push(group);
        });

        // The mattes: the disc over the mark, and the first row's wipe.
        let refused = |what: &str, change: &dyn Fn(&mut Value)| {
            let mut odd = doc.clone();
            change(&mut odd);
            assert_ne!(odd, doc, "{what}: nothing changed");
            assert!(Form::read(&odd.to_string()).is_err(), "{what} was let by");
        };
        assert_eq!(doc["layers"][0]["td"], 1);
        refused("a scaled disc", &|d| {
            d["layers"][0]["ks"]["s"]["k"][0] = 50.into();
        });
        refused("a smaller disc", &|d| {
            d["layers"][0]["shapes"][0]["it"][0]["s"]["k"][0] = 300.into();
        });
        let wipe = "/assets/0/layers/0";
        assert_eq!(doc.pointer(wipe).unwrap()["td"], 1);
        refused("a late wipe", &|d| {
            d.pointer_mut(wipe).unwrap()["st"] = 5.into();
        });
        refused("a moved wipe group", &|d| {
            d.pointer_mut(wipe).unwrap()["shapes"][0]["it"][2]["p"]["k"][0] = 50.into();
        });
        refused("a wipe that drops", &|d| {
            d.pointer_mut(wipe).unwrap()["ks"]["p"]["k"][0]["s"][1] = 900.into();
        });
        refused("a faded wipe", &|d| {
            d.pointer_mut(wipe).unwrap()["shapes"][0]["it"][1]["o"]["k"] = 50.into();
        });
    }

    /// The area of `ink` in a frame's meshes, in square points.
    fn area(shapes: &[Shape], ink: Color32) -> f32 {
        let mut sum = 0.0;
        for shape in shapes {
            if let Shape::Mesh(mesh) = shape {
                for q in mesh.vertices.chunks(4) {
                    let size = q[3].pos - q[0].pos;
                    if q[0].color == ink {
                        sum += size.x * size.y;
                    }
                }
            }
        }
        sum
    }

    #[test]
    fn at_rest_the_mark_is_whole_and_in_the_text_ink() {
        for dark in [false, true] {
            let form = form(dark);
            let ink = to_color32(semantic(dark).text.primary);
            let shapes = form.shapes(RECT, form.rest, 2.0);
            assert!(
                shapes.iter().all(|s| matches!(s, Shape::Mesh(_))),
                "a stroke is still moving at rest"
            );
            let whole = area(&shapes, ink);
            let disc = std::f32::consts::PI * 24.0 * 24.0;
            assert!(
                (0.4..0.95).contains(&(whole / disc)),
                "dark={dark}: {whole} of {disc}"
            );
            for shape in &shapes {
                assert!(RECT.expand(0.5).contains_rect(shape.visual_bounding_rect()));
            }
        }
    }

    #[test]
    fn the_mark_uncovers_as_it_forms() {
        let form = form(false);
        let ink = to_color32(semantic(false).text.primary);
        let seen: Vec<f32> = [80.0, 95.0, 105.0, form.rest]
            .iter()
            .map(|f| area(&form.shapes(RECT, *f, 2.0), ink))
            .collect();
        assert!(seen.windows(2).all(|w| w[0] < w[1]), "{seen:?}");
    }

    #[test]
    fn strokes_stay_inside_the_disc() {
        let form = form(false);
        for frame in 0..180 {
            for shape in form.shapes(RECT, f64::from(frame), 2.0) {
                if let Shape::Path(path) = shape {
                    for p in path.points {
                        assert!((p - RECT.center()).length() <= 24.1, "frame {frame}: {p:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_ease_is_the_curve_it_names() {
        let (o, i) = ([0.6, 0.0], [0.4, 1.0]);
        for (x, y) in [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)] {
            assert!((ease(x, o, i) - y).abs() < 1e-4);
        }
        assert!(ease(0.25, o, i) < 0.15);
        assert!((ease(0.3, [0.0; 2], [1.0; 2]) - 0.3).abs() < 1e-4);
    }
}
