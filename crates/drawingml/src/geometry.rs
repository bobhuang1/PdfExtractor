//! A DrawingML shape's outline, worked out from its definition.
//!
//! ECMA-376 defines every preset as guides — formulas over the shape's size and
//! its adjustment handles — and paths whose coordinates name them. A shape with a
//! geometry of its own (`a:custGeom`) is written the same way, so one reading
//! serves both. The presets' definitions are in `presets.txt`, a line each:
//! `name|handles|guides|paths|text area`, written by `scripts/make_shape_presets.py`.

use std::collections::HashMap;

use pdfextractor_metafile as metafile;

use crate::paint::{cubic, quadratic, Contour, Frame, Layer, Node};

const PRESETS: &str = include_str!("presets.txt");

/// Most points one shape's outline may be flattened to.
pub(crate) const MAX_POINTS: usize = 100_000;

/// Guides are stated against a size in EMU.
const EMU_PER_POINT: f64 = 12_700.0;
/// An angle is stated in 60,000ths of a degree.
const PER_DEGREE: f64 = 60_000.0;

/// A shape's outline, and the box its words are set in.
pub(crate) struct Shape {
    pub(crate) layers: Vec<Layer>,
    pub(crate) words: Frame,
}

/// The outline of the preset `name`, its handles moved as `geometry`'s `a:avLst`
/// says. A preset that is not one answers `None`: a box drawn for a star would be
/// a picture of something the file did not draw.
pub(crate) fn preset(name: &str, geometry: &Node, frame: Frame) -> Option<Shape> {
    // Names some writers use for a preset that has another.
    let name = match name {
        "textBox" => "rect",
        "straightConnector2" | "straightConnector3" => "straightConnector1",
        "flowChartDatabase" => "can",
        name => name,
    };
    let definition = PRESETS
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix('|'))?;
    let mut fields = definition.split('|');
    let mut guides = Guides::new(frame);
    for handle in fields.next()?.split(';') {
        if let Some((name, value)) = handle.split_once(' ') {
            guides.define(name, value);
        }
    }
    guides.define_all(geometry.child("avLst"));
    for guide in fields.next()?.split(';') {
        if let Some((name, formula)) = guide.split_once(' ') {
            guides.define(name, formula);
        }
    }
    let mut outline = Outline::new(frame, guides);
    for path in fields.next()?.split('!') {
        let (head, steps) = path.split_once(':')?;
        let mut head = head.split(' ');
        outline.begin(
            head.next(),
            head.next(),
            head.next(),
            head.next() != Some("0"),
        );
        for step in steps.split(',') {
            let mut words = step.split(' ');
            let command = words.next()?;
            outline.step(command, &words.collect::<Vec<_>>());
        }
    }
    let sides: Vec<&str> = fields.next()?.split(' ').collect();
    outline.finish(&sides)
}

/// The outline an `a:custGeom` states.
pub(crate) fn custom(geometry: &Node, frame: Frame) -> Option<Shape> {
    let mut guides = Guides::new(frame);
    guides.define_all(geometry.child("avLst"));
    guides.define_all(geometry.child("gdLst"));
    let mut outline = Outline::new(frame, guides);
    let paths = geometry.child("pathLst")?;
    for path in paths.children.iter().filter(|child| child.name == "path") {
        outline.begin(
            path.attr("w"),
            path.attr("h"),
            path.attr("fill"),
            !matches!(path.attr("stroke"), Some("0" | "false")),
        );
        for step in &path.children {
            let points = || {
                step.children
                    .iter()
                    .filter(|child| child.name == "pt")
                    .flat_map(|pt| ["x", "y"].map(|axis| pt.attr(axis).unwrap_or_default()))
                    .collect::<Vec<_>>()
            };
            match step.name.as_str() {
                "moveTo" => outline.step("M", &points()),
                "lnTo" => outline.step("L", &points()),
                "cubicBezTo" => outline.step("C", &points()),
                "quadBezTo" => outline.step("Q", &points()),
                "arcTo" => outline.step(
                    "A",
                    &["wR", "hR", "stAng", "swAng"].map(|name| step.attr(name).unwrap_or_default()),
                ),
                "close" => outline.step("Z", &[]),
                _ => {}
            }
        }
    }
    let area = geometry.child("rect");
    let sides =
        ["l", "t", "r", "b"].map(|side| area.and_then(|area| area.attr(side)).unwrap_or(side));
    outline.finish(&sides)
}

/// The values a shape's formulas name.
struct Guides {
    width: f64,
    height: f64,
    values: HashMap<String, f64>,
}

impl Guides {
    fn new(frame: Frame) -> Guides {
        Guides {
            width: frame.width * EMU_PER_POINT,
            height: frame.height * EMU_PER_POINT,
            values: HashMap::new(),
        }
    }

    fn define_all(&mut self, list: Option<&Node>) {
        let guides = list.map_or(&[][..], |list| &list.children);
        for guide in guides.iter().filter(|child| child.name == "gd") {
            if let (Some(name), Some(formula)) = (guide.attr("name"), guide.attr("fmla")) {
                self.define(name, formula);
            }
        }
    }

    fn define(&mut self, name: &str, formula: &str) {
        let value = self.evaluate(formula);
        self.values.insert(name.to_string(), value);
    }

    /// A number, a guide defined so far, or one of the format's own.
    fn value(&self, word: &str) -> f64 {
        if let Some(value) = self.values.get(word) {
            return *value;
        }
        let (w, h) = (self.width, self.height);
        let share = |of: f64, name: &str| {
            let rest = word.strip_prefix(name)?;
            rest.parse::<u32>().ok().map(|part| of / f64::from(part))
        };
        match word {
            "w" | "r" => w,
            "h" | "b" => h,
            "l" | "t" => 0.0,
            "hc" => w / 2.0,
            "vc" => h / 2.0,
            "ss" => w.min(h),
            "ls" => w.max(h),
            "cd2" => 180.0 * PER_DEGREE,
            "cd4" => 90.0 * PER_DEGREE,
            "cd8" => 45.0 * PER_DEGREE,
            "3cd4" => 270.0 * PER_DEGREE,
            "3cd8" => 135.0 * PER_DEGREE,
            "5cd8" => 225.0 * PER_DEGREE,
            "7cd8" => 315.0 * PER_DEGREE,
            _ => share(w.min(h), "ssd")
                .or_else(|| share(w, "wd"))
                .or_else(|| share(h, "hd"))
                .or_else(|| word.parse().ok())
                .filter(|value: &f64| value.is_finite())
                .unwrap_or(0.0),
        }
    }

    fn evaluate(&self, formula: &str) -> f64 {
        let mut words = formula.split_whitespace();
        let operation = words.next().unwrap_or_default();
        let mut next = || words.next().map_or(0.0, |word| self.value(word));
        let (x, y, z) = (next(), next(), next());
        let radians = |angle: f64| (angle / PER_DEGREE).to_radians();
        let value = match operation {
            "val" => x,
            "*/" => x * y / z,
            "+-" => x + y - z,
            "+/" => (x + y) / z,
            "?:" if x > 0.0 => y,
            "?:" => z,
            "abs" => x.abs(),
            "at2" => y.atan2(x).to_degrees() * PER_DEGREE,
            "cat2" => x * z.atan2(y).cos(),
            "sat2" => x * z.atan2(y).sin(),
            "cos" => x * radians(y).cos(),
            "sin" => x * radians(y).sin(),
            "tan" => x * radians(y).tan(),
            "max" => x.max(y),
            "min" => x.min(y),
            "mod" => (x * x + y * y + z * z).sqrt(),
            "pin" if y < x => x,
            "pin" if y > z => z,
            "pin" => y,
            "sqrt" => x.max(0.0).sqrt(),
            // A handle in the table is its value alone.
            word => self.value(word),
        };
        // A shape with no height divides by it.
        if value.is_finite() {
            value
        } else {
            0.0
        }
    }
}

/// The outline being walked.
struct Outline {
    frame: Frame,
    guides: Guides,
    layers: Vec<Layer>,
    points: usize,
    /// How a coordinate of the current path becomes a point.
    scale: (f64, f64),
}

impl Outline {
    fn new(frame: Frame, guides: Guides) -> Outline {
        Outline {
            frame,
            guides,
            layers: Vec::new(),
            points: 0,
            scale: (1.0, 1.0),
        }
    }

    /// Start a path. Its `w` and `h` are a coordinate space of its own, stretched
    /// over the shape; without them it is written in the shape's.
    fn begin(&mut self, w: Option<&str>, h: Option<&str>, fill: Option<&str>, stroke: bool) {
        let space = |raw: Option<&str>, side: f64| {
            let own = raw.and_then(|raw| raw.trim().parse::<f64>().ok());
            match own.filter(|value| value.is_finite() && *value > 0.0) {
                Some(own) => side / own,
                None => 1.0 / EMU_PER_POINT,
            }
        };
        self.scale = (space(w, self.frame.width), space(h, self.frame.height));
        self.layers.push(Layer {
            contours: Vec::new(),
            fill: match fill {
                Some("none") => None,
                Some("darken") => Some(-0.4),
                Some("darkenLess") => Some(-0.2),
                Some("lighten") => Some(0.4),
                Some("lightenLess") => Some(0.2),
                _ => Some(0.0),
            },
            stroke,
        });
    }

    fn step(&mut self, command: &str, words: &[&str]) {
        let values: Vec<f64> = words.iter().map(|word| self.guides.value(word)).collect();
        let (frame, scale) = (self.frame, self.scale);
        let place = |x: f64, y: f64| (frame.left + x * scale.0, frame.top + y * scale.1);
        let Some(layer) = self.layers.last_mut() else {
            return;
        };
        if let ("M", &[x, y]) = (command, &values[..]) {
            let (x, y) = place(x, y);
            layer.contours.push(Contour {
                points: vec![metafile::pt(x, y)],
                closed: false,
            });
            self.points += 1;
            return;
        }
        let Some(contour) = layer.contours.last_mut() else {
            return;
        };
        let Some(from) = contour.points.last().map(|point| (point.x, point.y)) else {
            return;
        };
        if self.points > MAX_POINTS {
            return;
        }
        let before = contour.points.len();
        let mut add = |(x, y): (f64, f64)| contour.points.push(metafile::pt(x, y));
        match (command, &values[..]) {
            ("Z", _) => contour.closed = true,
            ("L", &[x, y]) => add(place(x, y)),
            ("C", &[x1, y1, x2, y2, x, y]) => {
                for step in 1..=16 {
                    let t = f64::from(step) / 16.0;
                    add(cubic(from, place(x1, y1), place(x2, y2), place(x, y), t));
                }
            }
            ("Q", &[x1, y1, x, y]) => {
                for step in 1..=12 {
                    let t = f64::from(step) / 12.0;
                    add(quadratic(from, place(x1, y1), place(x, y), t));
                }
            }
            ("A", &[rx, ry, start, sweep]) => {
                // The angles are directions of a ray from the ellipse's middle, not
                // its parameter: on a wide ellipse the ray meets the curve further
                // round. The ellipse is placed to pass through the current point.
                let on = |angle: f64| {
                    let (sin, cos) = (angle / PER_DEGREE).to_radians().sin_cos();
                    let turn = (rx * sin).atan2(ry * cos);
                    (rx * scale.0 * turn.cos(), ry * scale.1 * turn.sin())
                };
                let full = 360.0 * PER_DEGREE;
                let sweep = sweep.clamp(-full, full);
                let (dx, dy) = on(start);
                let steps = (sweep.abs() / PER_DEGREE / 4.0).ceil().max(1.0) as u32;
                for step in 1..=steps {
                    let (x, y) = on(start + sweep * f64::from(step) / f64::from(steps));
                    add((from.0 - dx + x, from.1 - dy + y));
                }
            }
            _ => {}
        }
        self.points += contour.points.len() - before;
    }

    /// `sides` are the guides of the text area's left, top, right and bottom.
    fn finish(mut self, sides: &[&str]) -> Option<Shape> {
        for layer in &mut self.layers {
            layer.contours.retain(|contour| contour.points.len() >= 2);
        }
        self.layers.retain(|layer| !layer.contours.is_empty());
        if self.layers.is_empty() {
            return None;
        }
        let side = |at: usize| sides.get(at).map_or(0.0, |side| self.guides.value(side));
        let [left, top, right, bottom] = [0, 1, 2, 3].map(|at| side(at) / EMU_PER_POINT);
        Some(Shape {
            layers: self.layers,
            words: Frame {
                left: self.frame.left + left,
                top: self.frame.top + top,
                width: (right - left).max(0.0),
                height: (bottom - top).max(0.0),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint;

    const FRAME: Frame = Frame {
        left: 10.0,
        top: 20.0,
        width: 90.0,
        height: 50.0,
    };

    fn geometry(inner: &str) -> Node {
        paint::parse(format!("<g>{inner}</g>").as_bytes()).expect("markup")
    }

    fn corners(layer: &Layer) -> Vec<(i32, i32)> {
        layer.contours[0]
            .points
            .iter()
            .map(|point| (point.x.round() as i32, point.y.round() as i32))
            .collect()
    }

    /// Every preset the format defines has an outline, at any proportion a file can
    /// state, a line's flat frame included, and with its handles pulled anywhere.
    #[test]
    fn every_preset_has_a_finite_outline() {
        let names: Vec<&str> = PRESETS
            .lines()
            .skip(1)
            .filter_map(|line| line.split('|').next())
            .collect();
        assert_eq!(names.len(), 187);
        let handles = |value: i64| {
            let guides: String = (1..=8)
                .map(|n| format!("<gd name=\"adj{n}\" fmla=\"val {value}\"/>"))
                .collect();
            geometry(&format!(
                "<avLst><gd name=\"adj\" fmla=\"val {value}\"/>{guides}</avLst>"
            ))
        };
        for name in names {
            for (width, height) in [(90.0, 50.0), (3.0, 700.0), (90.0, 0.0)] {
                let frame = Frame {
                    width,
                    height,
                    ..FRAME
                };
                for geometry in [
                    geometry(""),
                    handles(0),
                    handles(-9_000_000_000),
                    handles(i64::MAX),
                ] {
                    let shape = preset(name, &geometry, frame)
                        .unwrap_or_else(|| panic!("{name} has no outline"));
                    let finite = shape
                        .layers
                        .iter()
                        .flat_map(|layer| &layer.contours)
                        .flat_map(|contour| &contour.points)
                        .all(|point| point.x.is_finite() && point.y.is_finite());
                    assert!(finite, "{name} at {width} by {height}");
                }
            }
        }
        assert!(preset("notAPreset", &geometry(""), FRAME).is_none());
    }

    #[test]
    fn a_handle_moves_the_outline_it_belongs_to() {
        let plain = preset("homePlate", &geometry(""), FRAME)
            .expect("an outline")
            .layers;
        assert_eq!(
            corners(&plain[0]),
            [(10, 20), (75, 20), (100, 45), (75, 70), (10, 70)]
        );
        let moved = geometry("<avLst><gd name=\"adj\" fmla=\"val 20000\"/></avLst>");
        let moved = preset("homePlate", &moved, FRAME)
            .expect("an outline")
            .layers;
        assert_eq!(corners(&moved[0])[1], (90, 20));
    }

    /// A cube's faces are painted lighter and darker than its front, under one
    /// outline that is only a line.
    #[test]
    fn a_shape_states_how_each_of_its_paths_is_painted() {
        let cube = preset("cube", &geometry(""), FRAME)
            .expect("an outline")
            .layers;
        let painted: Vec<_> = cube
            .iter()
            .map(|layer| (layer.fill, layer.stroke))
            .collect();
        assert_eq!(
            painted,
            [
                (Some(0.0), false),
                (Some(-0.2), false),
                (Some(0.2), false),
                (None, true)
            ]
        );
    }

    /// A geometry of the file's own may name guides and turn arcs, in a space of its
    /// own size.
    #[test]
    fn a_custom_geometry_reads_its_guides_and_arcs() {
        let shape = geometry(
            r#"<gdLst><gd name="half" fmla="*/ 200 1 2"/></gdLst>
            <pathLst><path w="200" h="100" stroke="0">
            <moveTo><pt x="0" y="0"/></moveTo><lnTo><pt x="half" y="0"/></lnTo>
            <arcTo wR="100" hR="100" stAng="16200000" swAng="5400000"/><close/></path></pathLst>"#,
        );
        let layers = custom(&shape, FRAME).expect("an outline").layers;
        let points = corners(&layers[0]);
        assert_eq!(points[1], (55, 20));
        assert_eq!(points.last(), Some(&(100, 70)));
        assert!(layers[0].contours[0].closed && !layers[0].stroke);
    }

    /// A path of arcs grows into many points for few bytes, so it is cut short.
    #[test]
    fn an_endless_path_is_bounded() {
        let arc = r#"<arcTo wR="1" hR="1" stAng="0" swAng="99999999999"/>"#;
        let shape = geometry(&format!(
            "<pathLst><path><moveTo><pt x=\"0\" y=\"0\"/></moveTo>{}</path></pathLst>",
            arc.repeat(5_000)
        ));
        let layers = custom(&shape, FRAME).expect("an outline").layers;
        assert!(layers[0].contours[0].points.len() < MAX_POINTS + 100);
    }
}
