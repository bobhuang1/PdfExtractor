//! A VML shape type: its handles, its formulas, and the path that names them.
//!
//! A shape states its type's path itself or names a type by number, and Word leaves
//! the type's definition out where another shape in the document carried it. The
//! types are in `vml_presets.txt`, a line each: `number|filled,stroked|handles|
//! formulas|path`, written by `scripts/make_shape_presets.py`. A legacy `.doc` names
//! the same types by the same numbers.
//!
//! Word paints some types a part at a time — a cube's top is lighter than its front —
//! and VML does not say so. The path of such a type states its parts apart, and a
//! sixth field says how much lighter or darker each of them is. The seventh is the box
//! the shape's words are set in, and the last its `limo` or `textpath` (see
//! [`ShapeType`]).

use crate::geometry::MAX_POINTS;
use crate::paint::{cubic, quadratic, Contour, Frame, Layer, Node, Space};

const PRESETS: &str = include_str!("vml_presets.txt");

/// An angle in a formula is in 65,536ths of a degree.
const PER_DEGREE: f64 = 65_536.0;

/// What a `v:shapetype` says of the shapes that name it.
#[derive(Default)]
pub(crate) struct ShapeType<'a> {
    pub(crate) filled: Option<bool>,
    pub(crate) stroked: Option<bool>,
    pub(crate) path: Option<&'a str>,
    /// How much lighter (above zero) or darker than the shape each path is.
    pub(crate) shades: &'a str,
    /// The box the shape's words are set in, in the path's own space.
    pub(crate) words: &'a str,
    /// Whether the paths are the lines a WordArt's letters stand between or on.
    pub(crate) guides: bool,
    /// `limo`: the point a shape that is not square is pulled out at, so that its
    /// corners and its icon keep their proportions.
    pub(crate) limo: &'a str,
    handles: &'a str,
    formulas: Vec<&'a str>,
}

impl<'a> ShapeType<'a> {
    /// The type a document defines.
    pub(crate) fn of(node: &'a Node) -> ShapeType<'a> {
        // Word goes by the type's number, and paints the parts of one that has them.
        if let Some(known) = node.attr("spt").and_then(ShapeType::numbered) {
            if !known.shades.is_empty() {
                return ShapeType {
                    filled: node.is("filled"),
                    stroked: node.is("stroked"),
                    handles: node.attr("adj").unwrap_or(known.handles),
                    ..known
                };
            }
        }
        let formulas = node
            .child("formulas")
            .map_or(&[][..], |list| &list.children);
        let path = node.child("path");
        ShapeType {
            filled: node.is("filled"),
            stroked: node.is("stroked"),
            path: node.attr("path"),
            shades: "",
            guides: path.and_then(|path| path.is("textpathok")) == Some(true),
            limo: path.and_then(|path| path.attr("limo")).unwrap_or_default(),
            words: path
                .and_then(|path| path.attr("textboxrect"))
                .and_then(|boxes| boxes.split(';').next())
                .unwrap_or_default(),
            handles: node.attr("adj").unwrap_or_default(),
            formulas: formulas.iter().filter_map(|f| f.attr("eqn")).collect(),
        }
    }

    /// The type the format numbers `kind`.
    pub(crate) fn numbered(kind: &str) -> Option<ShapeType<'static>> {
        let definition = PRESETS
            .lines()
            .find_map(|line| line.strip_prefix(kind)?.strip_prefix('|'))?;
        let mut fields = definition.split('|');
        let (filled, stroked) = fields.next()?.split_once(',')?;
        let flag = |raw: &str| (raw == "f").then_some(false);
        let last = definition.split('|').nth(6).unwrap_or_default();
        Some(ShapeType {
            guides: last == "textpath",
            limo: if last == "textpath" { "" } else { last },
            filled: flag(filled),
            stroked: flag(stroked),
            handles: fields.next()?,
            formulas: fields.next()?.split(';').collect(),
            path: fields.next(),
            shades: fields.next().unwrap_or_default(),
            words: fields.next().unwrap_or_default(),
        })
    }
}

/// The values a path's `#` (a handle) and `@` (a formula) stand for.
pub(crate) struct Values {
    handles: Vec<f64>,
    formulas: Vec<f64>,
    size: (f64, f64),
    /// Past which number of a path, across and down, what is written moves, and how far.
    pull: [(f64, f64); 2],
}

impl Values {
    /// The shape's handles are `adj`, and one it leaves empty is its type's.
    pub(crate) fn new(kind: &ShapeType, adj: Option<&str>, size: (f64, f64)) -> Values {
        let number = |raw: &str| raw.trim().parse::<f64>().ok().filter(|v| v.is_finite());
        let mut handles: Vec<f64> = kind
            .handles
            .split(',')
            .map(|raw| number(raw).unwrap_or(0.0))
            .collect();
        for (index, raw) in adj.unwrap_or_default().split(',').enumerate() {
            if index >= handles.len() {
                handles.push(0.0);
            }
            if let Some(value) = number(raw) {
                handles[index] = value;
            }
        }
        let mut values = Values {
            handles,
            formulas: Vec::new(),
            size,
            pull: [(0.0, 0.0); 2],
        };
        for formula in &kind.formulas {
            let value = values.evaluate(formula);
            values.formulas.push(value);
        }
        values
    }

    /// The values of a type with a `limo`, which is written in a square of `side` and
    /// drawn in the longer space `size`. Its formulas ask how long that is; a number
    /// the path itself states past the limit is measured from the far side.
    pub(crate) fn pulled(
        kind: &ShapeType,
        adj: Option<&str>,
        side: (f64, f64),
        size: (f64, f64),
    ) -> Values {
        let mut values = Values::new(kind, adj, size);
        let limits = numbers(kind.limo, &values);
        if let &[x, y] = limits.as_slice() {
            values.pull = [(x, size.0 - side.0), (y, size.1 - side.1)];
        }
        values
    }

    /// The number a path states, across when `index` is even and down when it is odd.
    fn stated(&self, word: &str, index: usize) -> f64 {
        let value = self.value(word);
        let (limit, more) = self.pull[index % 2];
        if more > 0.0 && !word.starts_with(['@', '#']) && value.abs() > limit {
            value + more.copysign(value)
        } else {
            value
        }
    }

    fn evaluate(&self, formula: &str) -> f64 {
        let mut words = formula.split_whitespace();
        let operation = words.next().unwrap_or_default();
        let mut next = || words.next().map(|word| self.value(word));
        let (v, p1, p2) = (next().unwrap_or(0.0), next(), next());
        let divisor = p2.unwrap_or(1.0);
        let (p1, p2) = (p1.unwrap_or(0.0), p2.unwrap_or(0.0));
        let radians = |angle: f64| (angle / PER_DEGREE).to_radians();
        let value = match operation {
            "val" => v,
            "sum" => v + p1 - p2,
            "prod" => v * p1 / divisor,
            "mid" => (v + p1) / 2.0,
            "abs" => v.abs(),
            "min" => v.min(p1),
            "max" => v.max(p1),
            "if" if v > 0.0 => p1,
            "if" => p2,
            // The length of a vector, not a remainder.
            "mod" => (v * v + p1 * p1 + p2 * p2).sqrt(),
            "atan2" => p1.atan2(v).to_degrees() * PER_DEGREE,
            "sin" => v * radians(p1).sin(),
            "cos" => v * radians(p1).cos(),
            "tan" => v * radians(p1).tan(),
            "cosatan2" => v * p2.atan2(p1).cos(),
            "sinatan2" => v * p2.atan2(p1).sin(),
            "sqrt" => v.max(0.0).sqrt(),
            "sumangle" => v + (p1 - p2) * PER_DEGREE,
            "ellipse" => p2 * (1.0 - (v / p1).powi(2)).max(0.0).sqrt(),
            _ => 0.0,
        };
        if value.is_finite() {
            value
        } else {
            0.0
        }
    }

    fn value(&self, word: &str) -> f64 {
        let named = |list: &[f64], index: &str| {
            let index = index.parse::<usize>().ok()?;
            list.get(index).copied()
        };
        match word.as_bytes().first() {
            Some(b'#') => named(&self.handles, &word[1..]),
            Some(b'@') => named(&self.formulas, &word[1..]),
            _ => match word {
                "width" => Some(self.size.0),
                "height" => Some(self.size.1),
                "xcenter" => Some(self.size.0 / 2.0),
                "ycenter" => Some(self.size.1 / 2.0),
                "hasfill" | "hasstroke" => Some(1.0),
                _ => word.parse().ok().filter(|value: &f64| value.is_finite()),
            },
        }
        .unwrap_or(0.0)
    }
}

/// Where a type's words are set, in the frame `space` maps its paths to.
pub(crate) fn words(kind: &ShapeType, values: &Values, space: &Space) -> Option<Frame> {
    let sides = numbers(kind.words, values);
    let &[left, top, right, bottom] = sides.as_slice() else {
        return None;
    };
    let (from, to) = (space.point(left, top), space.point(right, bottom));
    (to.x > from.x && to.y > from.y).then_some(Frame {
        left: from.x,
        top: from.y,
        width: to.x - from.x,
        height: to.y - from.y,
    })
}

/// Shade the paths of a type as Word does.
pub(crate) fn shade(layers: &mut [Layer], shades: &str) {
    for (layer, shade) in layers.iter_mut().zip(shades.split(',')) {
        if let (Some(fill), Ok(shade)) = (&mut layer.fill, shade.parse()) {
            *fill = shade;
        }
    }
}

/// Read a VML `path` into the paths it paints, placed in the drawing.
///
/// A command is a letter or two and the numbers it takes, as often as they are
/// given. `e` ends a path, which is painted apart from the next: `nf` leaves it
/// unfilled and `ns` without a line.
pub(crate) fn outline(path: &str, values: &Values, space: &Space) -> Vec<Layer> {
    let mut walk = Walk {
        layers: Vec::new(),
        layer: Layer::new(Vec::new()),
        at: (0.0, 0.0),
        points: 0,
        space,
    };
    for (command, raw) in commands(path) {
        let numbers = numbers(raw, values);
        walk.command(command, &numbers);
        if walk.points > MAX_POINTS {
            break;
        }
    }
    walk.end();
    walk.layers
}

struct Walk<'a> {
    layers: Vec<Layer>,
    layer: Layer,
    at: (f64, f64),
    points: usize,
    space: &'a Space,
}

impl Walk<'_> {
    fn move_to(&mut self, x: f64, y: f64) {
        self.layer.contours.push(Contour {
            points: vec![self.space.point(x, y)],
            closed: false,
        });
        self.points += 1;
        self.at = (x, y);
    }

    fn line_to(&mut self, x: f64, y: f64) {
        // What follows a closed subpath starts where that one did.
        if self.layer.contours.last().is_none_or(|last| last.closed) {
            self.move_to(self.at.0, self.at.1);
        }
        if let Some(contour) = self.layer.contours.last_mut() {
            contour.points.push(self.space.point(x, y));
            self.points += 1;
        }
        self.at = (x, y);
    }

    fn end(&mut self) {
        let mut layer = std::mem::replace(&mut self.layer, Layer::new(Vec::new()));
        layer.contours.retain(|contour| contour.points.len() >= 2);
        if !layer.contours.is_empty() {
            self.layers.push(layer);
        }
    }

    fn command(&mut self, command: &str, numbers: &[f64]) {
        let from = |(x, y): (f64, f64), relative: bool, point: &[f64]| {
            if relative {
                (x + point[0], y + point[1])
            } else {
                (point[0], point[1])
            }
        };
        match command {
            "e" => self.end(),
            "x" => {
                let first = self.layer.contours.last_mut().map(|contour| {
                    contour.closed = true;
                    contour.points[0]
                });
                if let Some(first) = first {
                    let space = self.space;
                    let back = |at: f64, moved: f64, scale: f64, origin: f64| {
                        if scale == 0.0 {
                            origin
                        } else {
                            (at - moved) / scale + origin
                        }
                    };
                    self.at = (
                        back(first.x, space.dx, space.sx, space.ox),
                        back(first.y, space.dy, space.sy, space.oy),
                    );
                }
            }
            "nf" => self.layer.fill = None,
            "ns" => self.layer.stroke = false,
            "m" | "t" => {
                for (index, point) in numbers.as_chunks::<2>().0.iter().enumerate() {
                    let (x, y) = from(self.at, command == "t", point);
                    if index == 0 {
                        self.move_to(x, y);
                    } else {
                        self.line_to(x, y);
                    }
                }
            }
            "l" | "r" => {
                for point in numbers.as_chunks::<2>().0 {
                    let (x, y) = from(self.at, command == "r", point);
                    self.line_to(x, y);
                }
            }
            "c" | "v" => {
                for curve in numbers.as_chunks::<6>().0 {
                    let start = self.at;
                    let [c1, c2, to] =
                        [0, 2, 4].map(|at| from(start, command == "v", &curve[at..at + 2]));
                    for step in 1..=16 {
                        let (x, y) = cubic(start, c1, c2, to, f64::from(step) / 16.0);
                        self.line_to(x, y);
                    }
                    self.at = to;
                }
            }
            "q" | "qb" => {
                for curve in numbers.as_chunks::<4>().0 {
                    let start = self.at;
                    let [control, to] = [0, 2].map(|at| (curve[at], curve[at + 1]));
                    for step in 1..=12 {
                        let (x, y) = quadratic(start, control, to, f64::from(step) / 12.0);
                        self.line_to(x, y);
                    }
                }
            }
            // A quarter of an ellipse to each point, leaving along one axis and then
            // along the other.
            "qx" | "qy" => {
                let mut across = command == "qx";
                for point in numbers.as_chunks::<2>().0 {
                    let (x0, y0) = self.at;
                    let (dx, dy) = (point[0] - x0, point[1] - y0);
                    for step in 1..=12 {
                        let (sin, cos) = (f64::from(step) * 7.5).to_radians().sin_cos();
                        let (along, over) = if across {
                            (sin, 1.0 - cos)
                        } else {
                            (1.0 - cos, sin)
                        };
                        self.line_to(x0 + dx * along, y0 + dy * over);
                    }
                    self.at = (point[0], point[1]);
                    across = !across;
                }
            }
            // An arc of the ellipse in a box, between the rays through two points;
            // `a` runs against the clock and `w` with it.
            "at" | "ar" | "wa" | "wr" => {
                for (index, arc) in numbers.as_chunks::<8>().0.iter().enumerate() {
                    let [left, top, right, bottom, x1, y1, x2, y2] = *arc;
                    let center = ((left + right) / 2.0, (top + bottom) / 2.0);
                    let radii = ((right - left).abs() / 2.0, (bottom - top).abs() / 2.0);
                    if radii.0 <= 0.0 || radii.1 <= 0.0 {
                        continue;
                    }
                    let angle =
                        |x: f64, y: f64| ((y - center.1) / radii.1).atan2((x - center.0) / radii.0);
                    let (start, end) = (angle(x1, y1), angle(x2, y2));
                    let full = std::f64::consts::TAU;
                    let mut sweep = (end - start).rem_euclid(full);
                    if sweep < 1e-9 {
                        sweep = full;
                    }
                    if command.starts_with('a') && sweep < full {
                        sweep -= full;
                    }
                    // Arcs after the first carry on from it.
                    let starts = command.ends_with('r') && index == 0;
                    self.arc(center, radii, start, sweep, starts);
                }
            }
            // An arc stated by its middle, its radii and its angles.
            "ae" | "al" => {
                for arc in numbers.as_chunks::<6>().0 {
                    let [x, y, rx, ry, start, sweep] = *arc;
                    let radians = |angle: f64| -(angle / PER_DEGREE).to_radians();
                    let full = std::f64::consts::TAU;
                    let sweep = radians(sweep).clamp(-full, full);
                    self.arc((x, y), (rx, ry), radians(start), sweep, command == "al");
                }
            }
            // `ha` to `hi` say how a node is edited.
            _ => {}
        }
    }

    fn arc(&mut self, center: (f64, f64), radii: (f64, f64), start: f64, sweep: f64, starts: bool) {
        let steps = (sweep.abs().to_degrees() / 5.0).ceil().max(1.0) as u32;
        for step in 0..=steps {
            let (sin, cos) = (start + sweep * f64::from(step) / f64::from(steps)).sin_cos();
            let (x, y) = (center.0 + radii.0 * cos, center.1 + radii.1 * sin);
            if step == 0 && starts {
                self.move_to(x, y);
            } else {
                self.line_to(x, y);
            }
        }
    }
}

/// Split a path into its commands and the text after each. They are written with
/// nothing between them: `xem` closes, ends, and moves.
fn commands(path: &str) -> impl Iterator<Item = (&str, &str)> {
    const PAIRS: [&str; 20] = [
        "nf", "ns", "ae", "al", "at", "ar", "wa", "wr", "qx", "qy", "qb", "ha", "hb", "hc", "hd",
        "he", "hf", "hg", "hh", "hi",
    ];
    let mut rest = path.trim_start_matches(|c: char| !c.is_ascii_alphabetic());
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let pair = rest.get(..2).filter(|pair| PAIRS.contains(pair));
        let (command, after) = rest.split_at(if pair.is_some() { 2 } else { 1 });
        let end = after
            .find(|c: char| c.is_ascii_alphabetic())
            .unwrap_or(after.len());
        rest = &after[end..];
        Some((command, &after[..end]))
    })
}

/// The numbers after a command. Commas part them, one left out is zero, and a
/// handle, a formula or a minus sign starts another without one.
pub(crate) fn numbers(raw: &str, values: &Values) -> Vec<f64> {
    let raw = raw.trim();
    let mut out = Vec::new();
    if raw.is_empty() {
        return out;
    }
    for part in raw.split(',') {
        let part = part.trim();
        if part.is_empty() {
            out.push(0.0);
        }
        let mut start = 0;
        for (at, c) in part.char_indices() {
            if at > start && matches!(c, '@' | '#' | '-' | ' ') {
                out.push(values.stated(part[start..at].trim(), out.len()));
                start = at + usize::from(c == ' ');
            }
        }
        if start < part.len() {
            out.push(values.stated(part[start..].trim(), out.len()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNIT: Space = Space {
        sx: 1.0,
        sy: 1.0,
        ox: 0.0,
        oy: 0.0,
        dx: 0.0,
        dy: 0.0,
    };

    fn values(kind: &ShapeType, adj: &str) -> Values {
        Values::new(kind, Some(adj), (21_600.0, 21_600.0))
    }

    fn points(contour: &Contour) -> Vec<(i32, i32)> {
        contour
            .points
            .iter()
            .map(|point| (point.x.round() as i32, point.y.round() as i32))
            .collect()
    }

    #[test]
    fn numbers_are_parted_by_what_starts_them() {
        let kind = ShapeType {
            handles: "7,8",
            formulas: vec!["sum #0 10 3", "prod #1 3 4"],
            ..ShapeType::default()
        };
        let values = values(&kind, "");
        assert_eq!(numbers(",5,,-6-1", &values), [0.0, 5.0, 0.0, -6.0, -1.0]);
        assert_eq!(
            numbers("0@1,2#0@0,", &values),
            [0.0, 6.0, 2.0, 7.0, 14.0, 0.0]
        );
        assert_eq!(numbers("", &values), [] as [f64; 0]);
    }

    #[test]
    fn a_handle_left_empty_is_the_types() {
        let kind = ShapeType {
            handles: "7,8,9",
            ..ShapeType::default()
        };
        assert_eq!(values(&kind, ",3").handles, [7.0, 3.0, 9.0]);
    }

    /// A bevel twice as wide as it is high keeps its rim as wide as it is deep.
    #[test]
    fn a_type_is_pulled_out_at_its_limo() {
        let kind = ShapeType::numbered("189").expect("a blank action button");
        assert_eq!(kind.limo, "10800,10800");
        let side = (21_600.0, 21_600.0);
        let values = Values::pulled(&kind, Some("1000"), side, (43_200.0, 21_600.0));
        assert_eq!(
            numbers("21600,21600,-21600", &values),
            [43_200.0, 21_600.0, -43_200.0]
        );
        assert_eq!(
            numbers("10800@1@2", &values),
            [10_800.0, 42_200.0, 20_600.0]
        );
    }

    #[test]
    fn a_path_reads_omitted_coordinates_as_zero() {
        let none = values(&ShapeType::default(), "");
        let layers = outline("m,l,21600r21600,l21600,xe", &none, &UNIT);
        let contour = &layers[0].contours[0];
        assert_eq!(
            points(contour),
            [(0, 0), (0, 21_600), (21_600, 21_600), (21_600, 0)]
        );
        assert!(contour.closed);
    }

    #[test]
    fn a_path_ends_and_is_painted_apart() {
        let layers = outline(
            "m,l10,,10,10xem2,2l4,4nfem1,1r1,1nsxe",
            &values(&ShapeType::default(), ""),
            &UNIT,
        );
        let painted: Vec<_> = layers
            .iter()
            .map(|layer| (layer.fill, layer.stroke))
            .collect();
        assert_eq!(
            painted,
            [(Some(0.0), true), (None, true), (Some(0.0), false)]
        );
        assert_eq!(points(&layers[0].contours[0]), [(0, 0), (10, 0), (10, 10)]);
        assert_eq!(points(&layers[2].contours[0]), [(1, 1), (2, 2)]);
    }

    /// Quarters alternate, and an arc runs the way its command says.
    #[test]
    fn curves_turn_the_way_their_command_says() {
        let none = values(&ShapeType::default(), "");
        let round = outline("m10,qx,10,10,20e", &none, &UNIT);
        let round = points(&round[0].contours[0]);
        assert_eq!((round[12], round[24]), ((0, 10), (10, 20)));
        assert!(round[6].0 < 5 && round[6].1 < 5, "{round:?}");
        let two = outline("wr,,20,20,10,,20,10,20,,40,20,20,10,30,e", &none, &UNIT);
        assert_eq!(two[0].contours.len(), 1, "arcs of one command are joined");
        for (command, middle) in [("wr", (17, 3)), ("ar", (3, 17))] {
            let arc = outline(&format!("{command},,20,20,10,,20,10e"), &none, &UNIT);
            let arc = points(&arc[0].contours[0]);
            assert_eq!((arc[0], arc[arc.len() - 1]), ((10, 0), (20, 10)));
            assert!(arc.contains(&middle), "{command} {arc:?}");
        }
    }

    /// Every type the format numbers has an outline, its handles anywhere.
    #[test]
    fn every_numbered_type_has_a_finite_outline() {
        let kinds: Vec<&str> = PRESETS
            .lines()
            .skip(1)
            .filter_map(|line| line.split('|').next())
            .collect();
        assert!(kinds.len() > 140);
        for kind in kinds {
            let definition = ShapeType::numbered(kind).expect("a definition");
            let far = "-2147483648,2147483647,-1,0,2147483647,1,0,0";
            for adj in ["", "0,0,0,0,0,0,0,0", far] {
                let values = values(&definition, adj);
                let layers = outline(definition.path.expect("a path"), &values, &UNIT);
                assert!(!layers.is_empty(), "{kind} {adj}");
                let finite = layers
                    .iter()
                    .flat_map(|layer| &layer.contours)
                    .flat_map(|contour| &contour.points)
                    .all(|point| point.x.is_finite() && point.y.is_finite());
                assert!(finite, "{kind} {adj}");
            }
        }
        assert!(ShapeType::numbered("9999").is_none());
    }

    #[test]
    fn a_long_path_is_bounded() {
        let path = format!("m,{}", "wa,,9,9,1,1,1,1".repeat(20_000));
        let layers = outline(&path, &values(&ShapeType::default(), ""), &UNIT);
        let count: usize = layers[0].contours.iter().map(|c| c.points.len()).sum();
        assert!(count < MAX_POINTS + 100, "{count}");
    }
}
