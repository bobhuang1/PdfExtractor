//! The parts of a shape drawing that both shape languages share.
//!
//! A Word file states a drawing in one of two languages — VML (`v:shape`,
//! `w:pict`) or DrawingML (`wps:wsp`, `w:drawing`) — but both are painted the
//! same way: a small XML tree is read, the shapes are reduced to filled polygons,
//! strokes and strings in points, and those are drawn onto a canvas at 144 dpi.
//! `vml` and `drawingml` differ in how they
//! read their markup, not in how the ink reaches a PNG, so the frame arithmetic,
//! the op list, the shape outline helpers and the rasteriser live here.
//!
//! What is drawn is the *drawing*, never the words in it: a shape's text is the
//! document's own text, reported where it stands, and painting it again would
//! put the same words in the document twice. The one exception is a VML
//! WordArt, whose string lives in an attribute no text item ever sees.
//!
//! The canvas is the union of the drawn frames at 144 dpi, which is two device
//! pixels per point — the resolution the metafiles are played at. A drawing that
//! puts no ink down is no picture rather than a blank one.

use pdfextractor_metafile as metafile;
use pdfextractor_metafile::Color;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use quick_xml::XmlVersion;

/// The resolution a drawing is rasterised at: the metafiles' 144 dpi, which is
/// two device pixels per point.
pub const DPI: f64 = metafile::DEFAULT_DPI;

/// The largest canvas we will allocate, in pixels on either side and in all.
const MAX_SIDE: u32 = 8192;
const MAX_AREA: u64 = 16 * 1024 * 1024;

/// An element, reduced to what a drawing needs: its name, its attributes
/// (prefixes stripped) and its children.
#[derive(Debug, Clone, Default)]
pub struct Node {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
    /// The words of a `w:t` or an `a:t`; what else holds text is not read.
    pub text: String,
}

impl Node {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Whether a boolean attribute says yes. VML writes `t` for true and `f`
    /// for false; an attribute that is absent is not an answer.
    pub fn is(&self, name: &str) -> Option<bool> {
        self.attr(name)
            .map(|value| value.trim().eq_ignore_ascii_case("t"))
    }

    pub fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|child| child.name == name)
    }

    /// The first child with one of `names`, in document order.
    pub fn child_of(&self, names: &[&str]) -> Option<&Node> {
        self.children
            .iter()
            .find(|child| names.contains(&child.name.as_str()))
    }
}

/// Read one XML part into a tree, or `None` when it does not parse.
pub fn parse(xml: &[u8]) -> Option<Node> {
    let mut reader = Reader::from_reader(std::io::Cursor::new(xml));
    let mut root: Option<Node> = None;
    let mut stack: Vec<Node> = Vec::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => stack.push(element(&e)),
            Ok(Event::Empty(e)) => {
                let node = element(&e);
                match stack.last_mut() {
                    Some(parent) => parent.children.push(node),
                    None => root = Some(node),
                }
            }
            Ok(Event::End(_)) => {
                let node = stack.pop()?;
                match stack.last_mut() {
                    Some(parent) => parent.children.push(node),
                    None => root = Some(node),
                }
            }
            Ok(Event::Text(words)) => {
                if let Some(node) = stack.last_mut().filter(|node| node.name == "t") {
                    node.text
                        .push_str(&words.xml_content(XmlVersion::Implicit1_0));
                }
            }
            Ok(Event::GeneralRef(reference)) => {
                if let Some(node) = stack.last_mut().filter(|node| node.name == "t") {
                    pdfextractor_limits::push_reference(&mut node.text, &reference);
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => {
                tracing::debug!(
                    "stopping a shape parse at byte {}: {err}",
                    reader.buffer_position()
                );
                return None;
            }
            _ => {}
        }
        buf.clear();
    }
    root
}

fn element(e: &BytesStart) -> Node {
    let mut node = Node {
        name: local_name(e.name().as_ref().as_bytes()).to_string(),
        ..Default::default()
    };
    for attribute in e.attributes().flatten() {
        let Ok(value) = attribute.normalized_value(XmlVersion::Implicit1_0) else {
            continue;
        };
        node.attrs.push((
            local_name(attribute.key.as_ref().as_bytes()).to_string(),
            value.into_owned(),
        ));
    }
    node
}

/// Strip a namespace prefix: `v:imagedata` -> `imagedata`.
pub fn local_name(name: &[u8]) -> &str {
    let name = match name.iter().rposition(|b| *b == b':') {
        Some(i) => &name[i + 1..],
        None => name,
    };
    std::str::from_utf8(name).unwrap_or_default()
}

/// A rectangle in the drawing's own space: points, top-left origin.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Frame {
    pub fn right(&self) -> f64 {
        self.left + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.top + self.height
    }

    /// This frame grown to hold `other`.
    pub fn union(self, other: Frame) -> Frame {
        let left = self.left.min(other.left);
        let top = self.top.min(other.top);
        Frame {
            left,
            top,
            width: self.right().max(other.right()) - left,
            height: self.bottom().max(other.bottom()) - top,
        }
    }

    pub fn center(&self) -> (f64, f64) {
        (self.left + self.width / 2.0, self.top + self.height / 2.0)
    }
}

/// How a group's coordinate space maps onto the drawing: `point = origin +
/// (p - coordorigin) * scale`.
#[derive(Debug, Clone, Copy)]
pub struct Space {
    pub sx: f64,
    pub sy: f64,
    pub ox: f64,
    pub oy: f64,
    pub dx: f64,
    pub dy: f64,
}

impl Space {
    /// The space a drawing's top level is in: its own points.
    pub const POINTS: Space = Space {
        sx: 1.0,
        sy: 1.0,
        ox: 0.0,
        oy: 0.0,
        dx: 0.0,
        dy: 0.0,
    };

    pub fn point(&self, x: f64, y: f64) -> metafile::Point {
        metafile::pt(
            self.dx + (x - self.ox) * self.sx,
            self.dy + (y - self.oy) * self.sy,
        )
    }
}

/// A picture a shape's fill paints with: its pixels, and the part of them the
/// fill shows.
///
/// The painter draws geometry, so a fill's media arrives already decoded — the
/// reader that holds the package resolves the relationship and hands the pixels
/// over, and what is done with them here is drawing, not decoding.
#[derive(Debug, Clone)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// RGBA8, straight (not premultiplied) alpha, row-major from the top left.
    pub pixels: Vec<u8>,
    /// The crop `a:srcRect` takes off the picture, as a fraction of it: left,
    /// top, right, bottom. A fill with no `a:srcRect` shows all of it.
    pub crop: [f64; 4],
}

impl Image {
    /// The pixel at `u`, `v` in the part of the picture the fill shows: 0 at the
    /// picture's start, 1 at its end.
    fn at(&self, u: f64, v: f64) -> Option<[u8; 4]> {
        if self.width == 0 || self.height == 0 {
            return None;
        }
        let [left, top, right, bottom] = self.crop;
        let span_u = (1.0 - left - right).max(0.0);
        let span_v = (1.0 - top - bottom).max(0.0);
        if span_u <= 0.0 || span_v <= 0.0 {
            return None;
        }
        let u = (left + u.clamp(0.0, 1.0) * span_u).clamp(0.0, 1.0);
        let v = (top + v.clamp(0.0, 1.0) * span_v).clamp(0.0, 1.0);
        let x = ((u * f64::from(self.width)) as usize).min(self.width as usize - 1);
        let y = ((v * f64::from(self.height)) as usize).min(self.height as usize - 1);
        let at = (y * self.width as usize + x) * 4;
        Some([
            *self.pixels.get(at)?,
            *self.pixels.get(at + 1)?,
            *self.pixels.get(at + 2)?,
            *self.pixels.get(at + 3)?,
        ])
    }
}

/// One thing to paint, in the drawing's points.
#[derive(Debug)]
pub enum Op {
    Fill {
        contours: Vec<Vec<metafile::Point>>,
        color: Color,
    },
    /// A fill whose colour depends on where it lands: the ramp a `gradFill`
    /// states, painted across the shape it fills.
    GradientFill {
        contours: Vec<Vec<metafile::Point>>,
        gradient: Gradient,
    },
    /// A soft shadow under a shape: its silhouette, moved by `offset`, blurred
    /// by `blur` and laid down at `alpha` before the shape itself is painted.
    Shadow {
        /// The silhouette, a path at a time: what one covers another does not clear.
        layers: Vec<Vec<Vec<metafile::Point>>>,
        offset: (f64, f64),
        blur: f64,
        color: Color,
        alpha: f64,
    },
    /// A picture painted through a shape's geometry: `contours` is the clip —
    /// the shape's own outline — and `quad` is the box the picture is stretched
    /// across, its four corners in the drawing's points (top-left, top-right,
    /// bottom-right, bottom-left) after the shape's mirror and turn.
    Picture {
        contours: Vec<Vec<metafile::Point>>,
        image: Image,
        quad: [metafile::Point; 4],
    },
    Stroke {
        points: Vec<metafile::Point>,
        closed: bool,
        width: f64,
        color: Color,
    },
    /// Letters: WordArt, or the words set in a shape.
    Letters {
        contours: Vec<Vec<metafile::Point>>,
        color: Color,
        /// Whether they are a shape's words, which no picture is made for alone.
        words: bool,
    },
}

/// Where a gradient runs, in the drawing's points.
#[derive(Debug, Clone, Copy)]
pub enum GradientKind {
    /// A ramp along `angle` degrees, clockwise from the x axis and measured
    /// across `frame`: the frame's middle is the middle of the ramp, and the
    /// two ends of it are the ramp's ends however the shape is drawn inside it.
    ///
    /// `scaled` is DrawingML's `a:lin@scaled`, which is what an application
    /// writes for a shape's own fill: with it the angle is taken in the shape's
    /// own proportions, so 45° on a wide box runs corner to corner and looks
    /// shallow; without it the ramp runs at the true angle and the geometry
    /// inside the box merely clips it.
    Linear {
        frame: Frame,
        angle: f64,
        scaled: bool,
    },
    /// A ramp out from an inner ellipse at `center`, reaching the last stop at
    /// `radius` — counted from the centre, so a wide shape fades wider than it
    /// does tall. DrawingML's `a:path` (`circle`, `rect`, `shape`) is this, from
    /// the middle of the shape.
    ///
    /// `focus` is the radii of the ellipse the first stop fills, in the same
    /// points as `radius`: a radial ramp can start from a region rather than
    /// from a point, which is what VML's `focussize` states and what makes its
    /// inner colour flat instead of a pinprick. Zero radii — the default and
    /// DrawingML's — put the whole ramp between the centre and `radius`.
    Radial {
        center: (f64, f64),
        radius: (f64, f64),
        focus: (f64, f64),
    },
}

/// One stop of a gradient: where along the ramp it sits, the colour there, and
/// how opaque it is.
#[derive(Debug, Clone, Copy)]
pub struct GradientStop {
    /// 0 at the ramp's start, 1 at its end.
    pub position: f64,
    pub color: Color,
    /// The stop's own opacity; a gradient can fade a shape out.
    pub alpha: f64,
}

/// A gradient fill: its stops in ramp order, and the geometry they run across.
#[derive(Debug, Clone)]
pub struct Gradient {
    pub stops: Vec<GradientStop>,
    pub kind: GradientKind,
}

impl Gradient {
    /// The colour at a point of the drawing, and its opacity.
    ///
    /// The ramp position is interpolated between the two stops it falls
    /// between, and the ends are the end stops — a point past the last stop is
    /// the last stop's colour, not the canvas'.
    pub fn at(&self, point: metafile::Point) -> (Color, f64) {
        let t = self.position(point);
        let first = match self.stops.first() {
            Some(first) => first,
            None => return (Color::WHITE, 0.0),
        };
        if t <= first.position {
            return (first.color, first.alpha);
        }
        let mut previous = first;
        for stop in &self.stops[1..] {
            if t <= stop.position {
                let span = stop.position - previous.position;
                let share = if span > 0.0 {
                    ((t - previous.position) / span).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                return (
                    mix(previous.color, stop.color, share),
                    previous.alpha + (stop.alpha - previous.alpha) * share,
                );
            }
            previous = stop;
        }
        (previous.color, previous.alpha)
    }

    /// How far along the ramp a point sits, before the stops are consulted.
    fn position(&self, point: metafile::Point) -> f64 {
        match self.kind {
            GradientKind::Linear {
                frame,
                angle,
                scaled,
            } => {
                let (cx, cy) = frame.center();
                let (dx, dy) = (angle.to_radians().cos(), angle.to_radians().sin());
                let (half_x, half_y) = (frame.width / 2.0, frame.height / 2.0);
                // How far the point is along the ramp, and how far the box
                // reaches that way. Both are measured in the same space, so the
                // ramp starts and ends on the box's edges: the box's own
                // proportions for a scaled ramp, the drawing's points for one
                // that states its true angle.
                let (along, reach) = if scaled {
                    let (half_x, half_y) = (half_x.max(1e-6), half_y.max(1e-6));
                    (
                        (point.x - cx) / half_x * dx + (point.y - cy) / half_y * dy,
                        dx.abs() + dy.abs(),
                    )
                } else {
                    (
                        (point.x - cx) * dx + (point.y - cy) * dy,
                        half_x * dx.abs() + half_y * dy.abs(),
                    )
                };
                if reach <= 0.0 {
                    return 0.0;
                }
                (along / (2.0 * reach) + 0.5).clamp(0.0, 1.0)
            }
            GradientKind::Radial {
                center,
                radius,
                focus,
            } => {
                let (rx, ry) = (radius.0.max(1e-6), radius.1.max(1e-6));
                let (dx, dy) = ((point.x - center.0) / rx, (point.y - center.1) / ry);
                let outer = (dx * dx + dy * dy).sqrt();
                let (fx, fy) = (focus.0.max(0.0), focus.1.max(0.0));
                if fx <= 0.0 || fy <= 0.0 {
                    return outer.clamp(0.0, 1.0);
                }
                // How far the point is in the inner ellipse's own frame, where
                // 1 is its edge. Both counts scale with the distance along the
                // ray, so the point's place between the two ellipse edges is
                // where its inner count sits between their boundary counts.
                let (ix, iy) = (point.x - center.0, point.y - center.1);
                let inner = ((ix / fx) * (ix / fx) + (iy / fy) * (iy / fy)).sqrt();
                let span = inner - outer;
                if span.abs() <= 1e-9 {
                    // The two ellipses are the same one: every point past it is
                    // the last stop.
                    return outer.clamp(0.0, 1.0);
                }
                (((inner - 1.0) * outer) / span).clamp(0.0, 1.0)
            }
        }
    }
}

/// `factor` of the way from one colour to another.
fn mix(from: Color, to: Color, factor: f64) -> Color {
    let channel = |a: u8, b: u8| {
        (f64::from(a) + (f64::from(b) - f64::from(a)) * factor)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color {
        r: channel(from.r, to.r),
        g: channel(from.g, to.g),
        b: channel(from.b, to.b),
    }
}

/// A subpath of a shape's outline, in the drawing's points.
#[derive(Debug, Clone)]
pub struct Contour {
    pub points: Vec<metafile::Point>,
    pub closed: bool,
}

/// One path of a shape's outline: subpaths that are filled together, so one inside
/// another is a hole. A shape is several of them when its parts are painted apart —
/// a cube's faces, or the crease of a folded corner that is only a line.
#[derive(Debug, Clone)]
pub struct Layer {
    pub contours: Vec<Contour>,
    /// Whether the path is filled, and how much lighter (above zero) or darker than
    /// the shape's own fill it is.
    pub fill: Option<f64>,
    pub stroke: bool,
}

impl Layer {
    /// A path that is filled and stroked as the shape says.
    pub fn new(contours: Vec<Contour>) -> Layer {
        Layer {
            contours,
            fill: Some(0.0),
            stroke: true,
        }
    }

    fn polygons(&self) -> Vec<Vec<metafile::Point>> {
        self.contours
            .iter()
            .map(|contour| contour.points.clone())
            .collect()
    }
}

/// How a shape is mirrored and turned about its own middle: mirrored first, then
/// turned clockwise by `rotation` degrees.
#[derive(Debug, Clone, Copy, Default)]
pub struct Turn {
    pub flip_h: bool,
    pub flip_v: bool,
    pub rotation: f64,
}

impl Turn {
    pub fn point(&self, point: metafile::Point, frame: Frame) -> metafile::Point {
        let (cx, cy) = frame.center();
        let dx = (point.x - cx) * if self.flip_h { -1.0 } else { 1.0 };
        let dy = (point.y - cy) * if self.flip_v { -1.0 } else { 1.0 };
        let (sin, cos) = self.rotation.to_radians().sin_cos();
        metafile::pt(cx + dx * cos - dy * sin, cy + dx * sin + dy * cos)
    }

    pub fn is_none(&self) -> bool {
        !self.flip_h && !self.flip_v && self.rotation == 0.0
    }

    /// Mirror and turn a shape's outline.
    pub fn layers(&self, layers: &mut [Layer], frame: Frame) {
        if self.is_none() {
            return;
        }
        for contour in layers.iter_mut().flat_map(|layer| &mut layer.contours) {
            for point in &mut contour.points {
                *point = self.point(*point, frame);
            }
        }
    }

    /// Mirror and turn what a group has drawn.
    pub fn ops(&self, ops: &mut [Op], frame: Frame) {
        if self.is_none() {
            return;
        }
        let turn = |points: &mut Vec<metafile::Point>| {
            for point in points {
                *point = self.point(*point, frame);
            }
        };
        for op in ops {
            match op {
                Op::Fill { contours, .. } | Op::GradientFill { contours, .. } => {
                    contours.iter_mut().for_each(turn)
                }
                Op::Shadow { layers, .. } => layers.iter_mut().flatten().for_each(turn),
                Op::Picture { contours, quad, .. } => {
                    contours.iter_mut().for_each(turn);
                    *quad = quad.map(|point| self.point(point, frame));
                }
                Op::Stroke { points, .. } => turn(points),
                Op::Letters { contours, .. } => {
                    // Words turn with the group and are not mirrored by it.
                    let points = contours.iter().flatten();
                    let points: Vec<metafile::Point> = points.copied().collect();
                    let (x, y) = ink_frame(&points, 0.0).center();
                    let to = self.point(metafile::pt(x, y), frame);
                    let (sin, cos) = self.rotation.to_radians().sin_cos();
                    for point in contours.iter_mut().flatten() {
                        let (dx, dy) = (point.x - x, point.y - y);
                        *point =
                            metafile::pt(to.x + dx * cos - dy * sin, to.y + dx * sin + dy * cos);
                    }
                }
            }
        }
    }
}

/// What a shape is filled with.
pub enum Ink {
    Solid(Color),
    Gradient(Gradient),
    /// A picture, and the box it is stretched across.
    Picture(Image, [metafile::Point; 4]),
}

/// The line a shape is drawn with, and the heads on its ends.
#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub width: f64,
    pub color: Color,
    pub head: Option<ArrowEnd>,
    pub tail: Option<ArrowEnd>,
}

/// `color`, lighter by the share `shade` or darker by it when it is below zero.
fn shaded(color: Color, shade: f64) -> Color {
    let end = if shade > 0.0 {
        Color::WHITE
    } else {
        Color::BLACK
    };
    mix(color, end, shade.abs())
}

/// The silhouette of a shape, a path at a time.
pub fn silhouette(layers: &[Layer]) -> Vec<Vec<Vec<metafile::Point>>> {
    layers
        .iter()
        .filter(|layer| layer.fill.is_some())
        .map(Layer::polygons)
        .collect()
}

/// Paint a shape's outline: each path's fill, then its line.
pub fn draw(layers: &[Layer], ink: Option<&Ink>, line: Option<&Line>) -> Vec<Op> {
    let mut ops = Vec::new();
    for layer in layers {
        if let (Some(shade), Some(ink)) = (layer.fill, ink) {
            let contours = layer.polygons();
            ops.push(match ink {
                Ink::Solid(color) => Op::Fill {
                    contours,
                    color: shaded(*color, shade),
                },
                Ink::Gradient(gradient) => {
                    let mut gradient = gradient.clone();
                    for stop in &mut gradient.stops {
                        stop.color = shaded(stop.color, shade);
                    }
                    Op::GradientFill { contours, gradient }
                }
                Ink::Picture(image, quad) => Op::Picture {
                    contours,
                    image: image.clone(),
                    quad: *quad,
                },
            });
        }
        let Some(line) = line.filter(|_| layer.stroke) else {
            continue;
        };
        for contour in &layer.contours {
            // An arrowhead sits at the end of an open line, tip on the line's own
            // last point, and the stroke stops at its base: run to the tip, it
            // would show through a concave head.
            ops.push(Op::Stroke {
                points: if contour.closed {
                    contour.points.clone()
                } else {
                    shortened(&contour.points, line.head, line.tail)
                },
                closed: contour.closed,
                width: line.width,
                color: line.color,
            });
            let points = &contour.points;
            if contour.closed || points.len() < 2 {
                continue;
            }
            let ends = [
                (line.head, points[1], points[0]),
                (
                    line.tail,
                    points[points.len() - 2],
                    points[points.len() - 1],
                ),
            ];
            for (end, before, tip) in ends {
                if let (Some(end), Some(direction)) = (end, unit(before, tip)) {
                    ops.extend(arrowhead(tip, direction, end, line.color));
                }
            }
        }
    }
    ops
}

/// The box a shape's ink occupies: its frame, and whatever reaches past it — a
/// callout's tail, a turned corner. Less than a pixel past it is the rounding of the
/// outline (a cloud's puffs), which the frame cuts as it cuts half the line. A turned shape's frame is not where it is, and
/// a straight line's has no area, so there it is the ink alone.
pub fn ink_box(layers: &[Layer], frame: Frame, turn: &Turn, line: Option<&Line>) -> Frame {
    let points: Vec<metafile::Point> = layers
        .iter()
        .flat_map(|layer| &layer.contours)
        .flat_map(|contour| contour.points.iter().copied())
        .collect();
    if points.is_empty() {
        return frame;
    }
    let width = line.map_or(0.0, |line| line.width.max(0.0));
    let flat = frame.width <= 0.0 || frame.height <= 0.0;
    let mut ink = if flat || turn.rotation != 0.0 {
        ink_frame(&points, width)
    } else {
        let reach = ink_frame(&points, 0.0);
        let pixel = 72.0 / DPI;
        let inside = reach.left >= frame.left - pixel
            && reach.top >= frame.top - pixel
            && reach.right() <= frame.right() + pixel
            && reach.bottom() <= frame.bottom() + pixel;
        if inside {
            frame
        } else {
            frame.union(ink_frame(&points, width))
        }
    };
    // An arrowhead reaches past the line it is on.
    let head = line
        .into_iter()
        .flat_map(|line| [line.head, line.tail])
        .flatten()
        .map(|end| end.width)
        .fold(0.0f64, f64::max);
    if head > 0.0 {
        ink = Frame {
            left: ink.left - head,
            top: ink.top - head,
            width: ink.width + head * 2.0,
            height: ink.height + head * 2.0,
        };
    }
    ink
}

/// The point `t` of the way along a cubic curve.
pub fn cubic(
    from: (f64, f64),
    c1: (f64, f64),
    c2: (f64, f64),
    to: (f64, f64),
    t: f64,
) -> (f64, f64) {
    let u = 1.0 - t;
    let on = |a: f64, b: f64, c: f64, d: f64| {
        u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
    };
    (on(from.0, c1.0, c2.0, to.0), on(from.1, c1.1, c2.1, to.1))
}

/// The point `t` of the way along a quadratic curve.
pub fn quadratic(from: (f64, f64), control: (f64, f64), to: (f64, f64), t: f64) -> (f64, f64) {
    let u = 1.0 - t;
    let on = |a: f64, b: f64, c: f64| u * u * a + 2.0 * u * t * b + t * t * c;
    (on(from.0, control.0, to.0), on(from.1, control.1, to.1))
}

pub fn polygon(points: &[(f64, f64)]) -> Contour {
    Contour {
        points: points.iter().map(|(x, y)| metafile::pt(*x, *y)).collect(),
        closed: true,
    }
}

/// A rounded box, its corners quarter-circles.
pub fn rounded(frame: Frame, radius: f64) -> Contour {
    let radius = radius.min(frame.width.min(frame.height) / 2.0);
    let mut points = Vec::new();
    // Each corner turns inside a square of `radius`, eight segments to the
    // quarter, starting at the top-left's top edge.
    let corners = [
        (frame.left + radius, frame.top + radius, 180.0f64),
        (frame.right() - radius, frame.top + radius, 270.0),
        (frame.right() - radius, frame.bottom() - radius, 0.0),
        (frame.left + radius, frame.bottom() - radius, 90.0),
    ];
    for (cx, cy, start) in corners {
        for step in 0..=8 {
            let angle = (start + step as f64 * 90.0 / 8.0).to_radians();
            points.push(metafile::pt(
                cx + radius * angle.cos(),
                cy + radius * angle.sin(),
            ));
        }
    }
    Contour {
        points,
        closed: true,
    }
}

pub fn ellipse(frame: Frame) -> Contour {
    let cx = frame.left + frame.width / 2.0;
    let cy = frame.top + frame.height / 2.0;
    let points = (0..64)
        .map(|step| {
            let angle = step as f64 * std::f64::consts::TAU / 64.0;
            metafile::pt(
                cx + frame.width / 2.0 * angle.cos(),
                cy + frame.height / 2.0 * angle.sin(),
            )
        })
        .collect();
    Contour {
        points,
        closed: true,
    }
}

/// The frame that just holds `points`, with `stroke` of room for the stroke.
pub fn ink_frame(points: &[metafile::Point], stroke: f64) -> Frame {
    let margin = stroke / 2.0;
    let mut frame: Option<Frame> = None;
    for point in points {
        let single = Frame {
            left: point.x,
            top: point.y,
            width: 0.0,
            height: 0.0,
        };
        frame = Some(match frame {
            Some(frame) => frame.union(single),
            None => single,
        });
    }
    let frame = frame.expect("a shape's outline has a point");
    Frame {
        left: frame.left - margin,
        top: frame.top - margin,
        width: frame.width + stroke,
        height: frame.height + stroke,
    }
}

/// An arrowhead: the shape it is cut as, and how big it is in points.
///
/// DrawingML states one as an `a:headEnd`/`a:tailEnd` and VML as a
/// `v:stroke`'s `startarrow`/`endarrow`; the two vocularies differ, the ink
/// does not, so the head is cut here and both painters put it on the line.
#[derive(Debug, Clone, Copy)]
pub struct ArrowEnd {
    pub kind: ArrowKind,
    /// How far the head reaches back along the line.
    pub length: f64,
    /// How wide the head is across the line.
    pub width: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowKind {
    Triangle,
    Stealth,
    Diamond,
    Oval,
    Open,
}

/// The ink of an arrowhead whose tip is `tip` and which points along
/// `direction`, which is the unit vector outward from the line's end.
///
/// A head is filled or stroked depending on its shape: the open head is two
/// lines meeting at the tip, and the rest are regions with the tip on the
/// line's own end point and their base a length back inside it.
///
/// The stroke under a head is shortened by [`shortened`] so it does not run
/// through a concave one; this is the head alone.
pub fn arrowhead(
    tip: metafile::Point,
    direction: (f64, f64),
    end: ArrowEnd,
    color: Color,
) -> Vec<Op> {
    let (dx, dy) = direction;
    let length = end.length.max(0.1);
    let half = (end.width / 2.0).max(0.1);
    // Outward is `direction`; the head runs back along it.
    let back = metafile::pt(tip.x - dx * length, tip.y - dy * length);
    let side = metafile::pt(-dy * half, dx * half);
    let wing = |sign: f64| metafile::pt(back.x + side.x * sign, back.y + side.y * sign);

    match end.kind {
        ArrowKind::Triangle => vec![Op::Fill {
            contours: vec![vec![tip, wing(1.0), wing(-1.0)]],
            color,
        }],
        ArrowKind::Stealth => {
            // The barbs at the base and a notch cut back toward the tip:
            // the concave head a slide's default arrow is.
            let notch = metafile::pt(tip.x - dx * length * 0.6, tip.y - dy * length * 0.6);
            vec![Op::Fill {
                contours: vec![vec![tip, wing(1.0), notch, wing(-1.0)]],
                color,
            }]
        }
        ArrowKind::Diamond => {
            let middle = metafile::pt(tip.x - dx * length / 2.0, tip.y - dy * length / 2.0);
            let flank =
                |sign: f64| metafile::pt(middle.x + side.x * sign, middle.y + side.y * sign);
            vec![Op::Fill {
                contours: vec![vec![tip, flank(1.0), back, flank(-1.0)]],
                color,
            }]
        }
        ArrowKind::Oval => {
            let centre = metafile::pt(tip.x - dx * length / 2.0, tip.y - dy * length / 2.0);
            let points = (0..32)
                .map(|step| {
                    let angle = step as f64 * std::f64::consts::TAU / 32.0;
                    let along = length / 2.0 * angle.cos();
                    let across = half * angle.sin();
                    metafile::pt(
                        centre.x + dx * along - dy * across,
                        centre.y + dy * along + dx * across,
                    )
                })
                .collect();
            vec![Op::Fill {
                contours: vec![points],
                color,
            }]
        }
        ArrowKind::Open => {
            // Two strokes meeting at the tip: the open arrow, which is
            // drawn rather than filled.
            vec![
                Op::Stroke {
                    points: vec![wing(1.0), tip],
                    closed: false,
                    width: end.width.max(0.5) * 0.15,
                    color,
                },
                Op::Stroke {
                    points: vec![tip, wing(-1.0)],
                    closed: false,
                    width: end.width.max(0.5) * 0.15,
                    color,
                },
            ]
        }
    }
}

/// A line's points with the stroke pulled back off the arrowheads it ends in:
/// the head is drawn from the end point, and a stroke run under it would show
/// through the concave ones.
pub fn shortened(
    points: &[metafile::Point],
    head: Option<ArrowEnd>,
    tail: Option<ArrowEnd>,
) -> Vec<metafile::Point> {
    let mut points = points.to_vec();
    if let Some(head) = head {
        if points.len() >= 2 {
            if let Some(direction) = unit(points[0], points[1]) {
                points[0] = metafile::pt(
                    points[0].x + direction.0 * head.length,
                    points[0].y + direction.1 * head.length,
                );
            }
        }
    }
    if let Some(tail) = tail {
        let last = points.len() - 1;
        if last >= 1 {
            if let Some(direction) = unit(points[last], points[last - 1]) {
                points[last] = metafile::pt(
                    points[last].x + direction.0 * tail.length,
                    points[last].y + direction.1 * tail.length,
                );
            }
        }
    }
    points
}

/// The unit vector from `from` to `to`, or `None` for a zero-length segment.
pub fn unit(from: metafile::Point, to: metafile::Point) -> Option<(f64, f64)> {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let length = (dx * dx + dy * dy).sqrt();
    (length > 1e-9).then(|| (dx / length, dy / length))
}

/// Blur an alpha mask by a box of `radius` pixels, separably: a row pass and
/// then a column pass, each a sliding sum, so the cost is the mask's size rather
/// than the radius'.
fn blur_mask(mask: &mut [f32], width: usize, height: usize, radius: usize) {
    if radius == 0 || width == 0 || height == 0 {
        return;
    }
    let window = (radius * 2 + 1) as f32;
    let mut line = vec![0.0f32; width.max(height)];

    // Rows: a copy of the row slides under the window while the sum is carried
    // from pixel to pixel.
    for y in 0..height {
        let row = &mut mask[y * width..(y + 1) * width];
        line[..width].copy_from_slice(row);
        let mut sum: f32 = line[..=radius.min(width - 1)].iter().sum();
        for x in 0..width {
            row[x] = sum / window;
            if x >= radius {
                sum -= line[x - radius];
            }
            if let Some(entering) = line.get(x + radius + 1) {
                sum += entering;
            }
        }
    }

    // Columns, the same way, over the rows the first pass rewrote.
    for x in 0..width {
        for y in 0..height {
            line[y] = mask[y * width + x];
        }
        let mut sum: f32 = line[..=radius.min(height - 1)].iter().sum();
        for y in 0..height {
            mask[y * width + x] = sum / window;
            if y >= radius {
                sum -= line[y - radius];
            }
            if let Some(entering) = line.get(y + radius + 1) {
                sum += entering;
            }
        }
    }
}

/// Paint a picture through a shape's geometry.
///
/// The shape is the clip: the picture is laid down only where the shape's own
/// outline covers it, which is what an application does with a picture fill —
/// the reason a reader that reported the bare picture was showing the fill's
/// contents rather than the shape on the page. `quad` is the box the picture is
/// stretched across, so a shape that is mirrored or turned carries its fill with
/// it, and `a:srcRect` crops what of the picture is shown.
fn paint_picture(
    canvas: &mut metafile::Canvas,
    size: (u32, u32),
    bounds: Frame,
    scale: f64,
    contours: &[Vec<metafile::Point>],
    image: &Image,
    quad: &[metafile::Point; 4],
) {
    let (width, height) = size;
    if image.width == 0 || image.height == 0 || contours.iter().all(|contour| contour.len() < 3) {
        return;
    }
    let to_canvas = |point: metafile::Point| {
        metafile::pt(
            (point.x - bounds.left) * scale,
            (point.y - bounds.top) * scale,
        )
    };

    // The clip: the shape's silhouette as a mask, black where the shape is and
    // white where it is not, so the picture only lands inside it.
    let polygons: Vec<Vec<metafile::Point>> = contours
        .iter()
        .map(|contour| contour.iter().copied().map(to_canvas).collect())
        .collect();
    let mut silhouette = metafile::Canvas::new(width, height);
    silhouette.fill_polygons(
        &polygons,
        metafile::FillRule::Alternate,
        metafile::Color::BLACK,
    );
    let mask = silhouette.into_pixels();

    // The box the picture is stretched across, as a parallelogram: a point
    // inside it is `origin + u * edge_u + v * edge_v`, with `u` and `v` the
    // picture's own coordinates within its shown part.
    let corners: Vec<metafile::Point> = quad.iter().copied().map(to_canvas).collect();
    let origin = corners[0];
    let edge_u = metafile::pt(corners[1].x - origin.x, corners[1].y - origin.y);
    let edge_v = metafile::pt(corners[3].x - origin.x, corners[3].y - origin.y);
    let determinant = edge_u.x * edge_v.y - edge_u.y * edge_v.x;
    if determinant.abs() < 1e-9 {
        return;
    }

    let (mut least_x, mut most_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut least_y, mut most_y) = (f64::INFINITY, f64::NEG_INFINITY);
    for corner in &corners {
        least_x = least_x.min(corner.x);
        most_x = most_x.max(corner.x);
        least_y = least_y.min(corner.y);
        most_y = most_y.max(corner.y);
    }
    let widest = i64::from(width.saturating_sub(1));
    let tallest = i64::from(height.saturating_sub(1));
    let left = (least_x.floor().max(0.0) as i64).min(widest);
    let right = (most_x.ceil().max(0.0) as i64).min(widest);
    let top = (least_y.floor().max(0.0) as i64).min(tallest);
    let bottom = (most_y.ceil().max(0.0) as i64).min(tallest);

    for y in top..=bottom {
        for x in left..=right {
            let at = ((y as usize) * width as usize + x as usize) * 4;
            // The mask is the shape's coverage: black inside, and antialiased
            // along the edge.
            let coverage = 1.0 - f64::from(mask[at]) / 255.0;
            if coverage <= 0.0 {
                continue;
            }
            let dx = x as f64 + 0.5 - origin.x;
            let dy = y as f64 + 0.5 - origin.y;
            let u = (dx * edge_v.y - dy * edge_v.x) / determinant;
            let v = (edge_u.x * dy - edge_u.y * dx) / determinant;
            if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
                continue;
            }
            let Some([r, g, b, a]) = image.at(u, v) else {
                continue;
            };
            if a == 0 {
                continue;
            }
            let alpha = coverage * f64::from(a) / 255.0;
            if alpha > 0.0 {
                canvas.blend_pixel(x as i32, y as i32, Color { r, g, b }, alpha);
            }
        }
    }
}

/// Paint everything collected into a PNG, or `None` when there is nothing
/// to see.
///
/// The PNG's size is the bounds at [`DPI`], and the frame it covers in the
/// drawing's points is returned with it, so a caller can report the picture at
/// the size it was drawn.
pub fn rasterize(ops: &[Op], bounds: Option<Frame>) -> Option<(Vec<u8>, f64, f64)> {
    let bounds = bounds?;
    // A box whose words are all that shows is text, and is no picture.
    let words = ops
        .iter()
        .any(|op| matches!(op, Op::Letters { words: true, .. }));
    let mut raster = paint(ops, bounds, false)?;
    if words {
        raster = paint(ops, bounds, true)?;
    }
    let png = raster.to_png().ok()?;
    Some((png, bounds.width, bounds.height))
}

/// Rows a pixel is cut into where a letter's edge crosses it.
const ROWS: usize = 4;

/// Fill letters, each pixel by how much of it they cover. A stroke of small print is
/// thinner than a pixel, and filling whole pixels would lose it.
fn fill_letters(
    canvas: &mut metafile::Canvas,
    polygons: &[Vec<metafile::Point>],
    (width, height): (usize, usize),
    color: Color,
) {
    // The part of the canvas the letters are in.
    let (mut left, mut top) = (width as f64, height as f64);
    let (mut right, mut bottom) = (0.0f64, 0.0f64);
    for point in polygons.iter().flatten() {
        if !(point.x.is_finite() && point.y.is_finite()) {
            return;
        }
        (left, top) = (left.min(point.x), top.min(point.y));
        (right, bottom) = (right.max(point.x), bottom.max(point.y));
    }
    let (left, top) = (left.max(0.0).floor(), top.max(0.0).floor());
    let columns = (right.min(width as f64).ceil() - left).max(0.0) as usize;
    let lines = (bottom.min(height as f64).ceil() - top).max(0.0) as usize;
    if columns == 0 || lines == 0 {
        return;
    }

    // Where the edges cross each row, and which way they go.
    let mut rows: Vec<Vec<(f64, i32)>> = vec![Vec::new(); lines * ROWS];
    let row_of = |y: f64| (y - top) * ROWS as f64 - 0.5;
    for polygon in polygons {
        for (index, from) in polygon.iter().enumerate() {
            let to = polygon[(index + 1) % polygon.len()];
            let (first, last) = (row_of(from.y.min(to.y)), row_of(from.y.max(to.y)));
            let first = first.ceil().max(0.0) as usize;
            let last = last.ceil().clamp(0.0, rows.len() as f64) as usize;
            let slope = (to.x - from.x) / (to.y - from.y);
            let way = if to.y > from.y { 1 } else { -1 };
            for (row, crossings) in rows.iter_mut().enumerate().take(last).skip(first) {
                let y = top + (row as f64 + 0.5) / ROWS as f64;
                crossings.push((from.x + (y - from.y) * slope - left, way));
            }
        }
    }
    let mut cover = vec![0.0f32; columns * lines];
    for (row, crossings) in rows.iter_mut().enumerate() {
        crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
        let line = &mut cover[row / ROWS * columns..][..columns];
        let (mut winding, mut start) = (0, 0.0);
        for (x, way) in crossings.iter() {
            if winding == 0 {
                start = *x;
            }
            winding += way;
            if winding != 0 {
                continue;
            }
            let (from, to) = (start.max(0.0), x.min(columns as f64));
            let mut column = from as usize;
            while (column as f64) < to {
                let part = to.min(column as f64 + 1.0) - from.max(column as f64);
                line[column] += part as f32 / ROWS as f32;
                column += 1;
            }
        }
    }
    let (right, bottom) = (left + columns as f64, top + lines as f64);
    let area = vec![
        metafile::pt(left, top),
        metafile::pt(right, top),
        metafile::pt(right, bottom),
        metafile::pt(left, bottom),
    ];
    canvas.fill_polygons_shaded(&[area], metafile::FillRule::Winding, &mut |x, y| {
        let column = ((x - left) as usize).min(columns - 1);
        let line = ((y - top) as usize).min(lines - 1);
        (color, f64::from(cover[line * columns + column].min(1.0)))
    });
}

/// Paint `ops` onto a canvas the size of `bounds`, or `None` when no ink shows.
fn paint(ops: &[Op], bounds: Frame, with_words: bool) -> Option<metafile::Raster> {
    if !(bounds.width > 0.0 && bounds.height > 0.0) {
        return None;
    }
    let scale = DPI / 72.0;
    let width = (bounds.width * scale).round().max(1.0);
    let height = (bounds.height * scale).round().max(1.0);
    if width > MAX_SIDE as f64 || height > MAX_SIDE as f64 || width * height > MAX_AREA as f64 {
        tracing::debug!("a shape drawing is too large to rasterise ({width}x{height})");
        return None;
    }
    let mut canvas = metafile::Canvas::new(width as u32, height as u32);
    let map = |point: metafile::Point| {
        metafile::pt(
            (point.x - bounds.left) * scale,
            (point.y - bounds.top) * scale,
        )
    };

    for op in ops {
        match op {
            Op::Fill { contours, color } => {
                let polygons: Vec<Vec<metafile::Point>> = contours
                    .iter()
                    .map(|contour| contour.iter().copied().map(map).collect())
                    .collect();
                canvas.fill_polygons(&polygons, metafile::FillRule::Alternate, *color);
            }
            Op::GradientFill { contours, gradient } => {
                let polygons: Vec<Vec<metafile::Point>> = contours
                    .iter()
                    .map(|contour| contour.iter().copied().map(map).collect())
                    .collect();
                // The gradient is stated in the drawing's points; the fill is
                // asked for in canvas pixels, so each pixel's centre is taken
                // back to the point it covers before the ramp is read.
                let to_points =
                    |x: f64, y: f64| metafile::pt(bounds.left + x / scale, bounds.top + y / scale);
                canvas.fill_polygons_shaded(
                    &polygons,
                    metafile::FillRule::Alternate,
                    &mut |x, y| gradient.at(to_points(x, y)),
                );
            }
            Op::Shadow {
                layers,
                offset,
                blur,
                color,
                alpha,
            } => {
                if *alpha <= 0.0 {
                    continue;
                }
                let moved = |point: &metafile::Point| {
                    map(metafile::pt(point.x + offset.0, point.y + offset.1))
                };
                // The silhouette is cut into an alpha mask on a canvas of the
                // same size — black where the shape will be, white elsewhere —
                // then blurred and laid down under the ink. A shadow is the
                // shape's own outline seen through a soft edge, which is what a
                // mask is.
                let mut silhouette = metafile::Canvas::new(width as u32, height as u32);
                for contours in layers {
                    let contours: Vec<Vec<metafile::Point>> = contours
                        .iter()
                        .map(|contour| contour.iter().map(moved).collect())
                        .collect();
                    silhouette.fill_polygons(
                        &contours,
                        metafile::FillRule::Alternate,
                        metafile::Color::BLACK,
                    );
                }
                let pixels = silhouette.into_pixels();
                let mut mask: Vec<f32> = pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|pixel| 1.0 - f32::from(pixel[0]) / 255.0)
                    .collect();
                let radius = (blur * scale / 2.0).round() as usize;
                if radius > 0 {
                    // Two boxes make a soft edge that falls off like a shadow's
                    // rather than one hard step; the radius is half the stated
                    // blur because the file's number is the whole spread.
                    blur_mask(&mut mask, width as usize, height as usize, radius);
                    blur_mask(&mut mask, width as usize, height as usize, radius);
                }
                for y in 0..height as usize {
                    for x in 0..width as usize {
                        let coverage = mask[y * width as usize + x];
                        if coverage > 0.0 {
                            canvas.blend_pixel(
                                x as i32,
                                y as i32,
                                *color,
                                f64::from(coverage) * alpha,
                            );
                        }
                    }
                }
            }
            Op::Picture {
                contours,
                image,
                quad,
            } => paint_picture(
                &mut canvas,
                (width as u32, height as u32),
                bounds,
                scale,
                contours,
                image,
                quad,
            ),
            Op::Stroke {
                points,
                closed,
                width,
                color,
            } => {
                let points: Vec<metafile::Point> = points.iter().copied().map(map).collect();
                canvas.stroke(&points, *closed, width * scale, *color);
            }
            Op::Letters {
                contours,
                color,
                words,
            } => {
                if *words && !with_words {
                    continue;
                }
                let polygons: Vec<Vec<metafile::Point>> = contours
                    .iter()
                    .map(|contour| contour.iter().copied().map(map).collect())
                    .collect();
                fill_letters(
                    &mut canvas,
                    &polygons,
                    (width as usize, height as usize),
                    *color,
                );
            }
        }
    }

    let pixels = canvas.into_pixels();
    let inked = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[0] != 255 || pixel[1] != 255 || pixel[2] != 255);
    if !inked {
        tracing::debug!("a shape drawing rasterised to an empty picture");
        return None;
    }
    Some(metafile::Raster {
        width: width as u32,
        height: height as u32,
        pixels,
        unsupported: Vec::new(),
    })
}
