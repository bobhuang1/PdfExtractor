//! Drawing a VML `w:pict` into a picture.
//!
//! A Word file can carry a drawing in two languages. DrawingML (`w:drawing`) is
//! the modern one; VML (`w:pict`) is what Word 97-2003 wrote, what a `.doc` keeps
//! when LibreOffice rewrites it as DOCX, and what a compatibility-mode DOCX still
//! holds beside its DrawingML copy. Some of it the reader already knows: a
//! `v:imagedata` names an image part, which travels as a picture like any other.
//! The rest of it — an autoshape, a group of them, a WordArt — has no bytes at
//! all: Word paints it from the markup. Unread, such a drawing is nothing at
//! all in the document model, so a page that shows a shape shows no picture.
//!
//! So the shapes are painted here, the way `pdfextractor-metafile` paints the
//! records of an EMF or a WMF: boxes, ovals, rounded boxes, lines, polylines and
//! a shape's own `path` (with its preset's `@` formulas resolved) become
//! polygons and strokes on a canvas at 144 dpi, then a PNG. A group's
//! `coordsize`/`coordorigin` places its children, which is the only reason a
//! group needs to be read as a group at all.
//!
//! A shape is shaded as its markup states it: a `v:fill type="gradient"` (or
//! `"gradientRadial"`) is a two-colour ramp across the shape rather than its
//! first colour painted flat, a `v:shadow on="t"` is the shape's silhouette
//! moved and laid down under the ink, and a `v:stroke` `startarrow`/`endarrow`
//! is a head at that end of an open line, cut in the shared painter's five
//! shapes.
//!
//! The words in a shape's `v:textbox` are the document's own text, reported where
//! they stand, and painted in the shape as the page shows them (`text`); a box with
//! nothing else to show stays text. A WordArt's string lives only in `v:textpath`,
//! in an attribute no text item ever sees, and is drawn stretched to the shape and bent
//! as its type says. Both are set in the family the file names, or the nearest the host
//! has.
//!
//! Not drawn: patterns, 3-D, the shadow types other than a single offset copy, and
//! anything whose markup this does not understand. A shape with `o:hr` is a horizontal
//! rule — a paragraph's line, which Word draws as a border — and is left out on
//! purpose. A drawing that puts no ink on the canvas is no picture, rather than
//! a blank one.

use std::collections::HashMap;

use pdfextractor_metafile as metafile;
use pdfextractor_metafile::Color;

use crate::paint::{
    self, ellipse, ink_frame, polygon, rounded, ArrowEnd, Contour, Frame, Ink, Layer, Line, Node,
    Op, Space, Turn,
};
use crate::shape::Theme;
use crate::text;
use crate::vml_path::{self, ShapeType, Values};

/// The stroke a shape has when it names no width: VML's hairline.
const DEFAULT_STROKE_PT: f64 = 0.75;

/// A bare stroke weight is read in EMU, the unit LibreOffice writes one in
/// (`weight="9360"` is its hairline). Word states points (`strokeweight="1.5pt"`),
/// which takes the other branch.
const EMU_PER_POINT: f64 = 12700.0;

/// A shape's shadow, as its `v:shadow` states it.
struct VmlShadow {
    /// How far the silhouette is moved, in points, x then y.
    offset: (f64, f64),
    color: Color,
    /// The shadow's own opacity, 0..=1.
    alpha: f64,
}

impl VmlShadow {
    /// The silhouette's box: the shape's frame, moved by the offset.
    fn frame(&self, shape: Frame) -> Frame {
        Frame {
            left: shape.left + self.offset.0,
            top: shape.top + self.offset.1,
            width: shape.width,
            height: shape.height,
        }
    }
}

/// A `w:pict` drawn into pixels, and the size it was drawn at.
pub struct VmlPicture {
    pub png: Vec<u8>,
    pub width_pt: f64,
    pub height_pt: f64,
}

/// Draw the `w:pict` in `pict`, or `None` when it is nothing a picture can be
/// made of: no shape this understands, no size, or no ink.
pub fn render(pict: &[u8]) -> Option<VmlPicture> {
    render_with(pict, &Theme::default())
}

/// [`render`], its words set in what the document's `theme` and styles say.
pub fn render_with(pict: &[u8], theme: &Theme) -> Option<VmlPicture> {
    let root = paint::parse(pict)?;
    let mut renderer = Renderer {
        ops: Vec::new(),
        bounds: None,
        theme,
    };
    renderer.draw_pict(&root);
    let (png, width_pt, height_pt) = paint::rasterize(&renderer.ops, renderer.bounds)?;
    Some(VmlPicture {
        png,
        width_pt,
        height_pt,
    })
}

struct Renderer<'a> {
    ops: Vec<Op>,
    bounds: Option<Frame>,
    theme: &'a Theme,
}

impl Renderer<'_> {
    fn draw_pict(&mut self, root: &Node) {
        let types = shape_types(root);
        for child in &root.children {
            self.draw_node(child, &types, &Space::POINTS);
        }
    }

    fn draw_node(&mut self, node: &Node, types: &HashMap<String, &Node>, space: &Space) {
        match node.name.as_str() {
            // A definition, not a drawing: it is looked up by the shapes that
            // name it in `type`.
            "shapetype" => {}
            "group" => self.draw_group(node, types, space),
            "rect" | "roundrect" | "oval" | "line" | "polyline" | "curve" | "shape" => {
                self.draw_shape(node, types, space)
            }
            _ => {
                for child in &node.children {
                    self.draw_node(child, types, space);
                }
            }
        }
    }

    fn draw_group(&mut self, node: &Node, types: &HashMap<String, &Node>, parent: &Space) {
        let Some(group) = frame_of(node, parent) else {
            return;
        };
        let (width, height) = coordsize(node).unwrap_or((group.width, group.height));
        if !(width > 0.0 && height > 0.0) {
            return;
        }
        let (ox, oy) = coordorigin(node);
        let space = Space {
            sx: group.width / width,
            sy: group.height / height,
            ox,
            oy,
            dx: group.left,
            dy: group.top,
        };
        let drawn = self.ops.len();
        let bounds = self.bounds;
        for child in &node.children {
            self.draw_node(child, types, &space);
        }
        // The group's frame is the picture's frame: its children are placed in
        // it, and a child that reaches past the frame is clipped by Word too, so
        // their own frames are not what the group as a whole is measured by.
        self.bounds = bounds;
        if self.ops.len() > drawn {
            let turn = turn_of(node);
            turn.ops(&mut self.ops[drawn..], group);
            let mut frame = vec![Layer::new(vec![rectangle(group)])];
            turn.layers(&mut frame, group);
            self.include(paint::ink_box(&frame, group, &turn, None));
        }
    }

    fn draw_shape(&mut self, node: &Node, types: &HashMap<String, &Node>, space: &Space) {
        // A horizontal rule is a paragraph's line, not a picture.
        if node.is("hr") == Some(true) {
            return;
        }
        let frame = frame_of(node, space);
        let name = node
            .attr("type")
            .unwrap_or_default()
            .trim_start_matches('#');
        let preset = types.get(name).copied();
        // A type the document does not define is known by the number in its name.
        let kind = match preset {
            Some(preset) => ShapeType::of(preset),
            None => name
                .rsplit_once("_t")
                .and_then(|(_, number)| ShapeType::numbered(number))
                .unwrap_or_default(),
        };

        if let Some(textpath) = text_node(node, preset) {
            if let Some(text) = textpath.attr("string").or_else(|| node.attr("string")) {
                let text = text.trim();
                if !text.is_empty() {
                    // A WordArt is drawn in its shape's frame, so one with no
                    // frame has nowhere to be.
                    let Some(frame) = frame else {
                        return;
                    };
                    let style = textpath.attr("style").unwrap_or_default();
                    let family = style_value(style, "font-family").unwrap_or("Arial Black");
                    let is = |key: &str, value: &str| {
                        style_value(style, key).is_some_and(|v| v.eq_ignore_ascii_case(value))
                    };
                    let guides = Some(&kind)
                        .filter(|kind| kind.guides)
                        .and_then(|kind| geometry(node, preset, kind, space, Some(frame)))
                        .and_then(|(layers, ..)| layers.into_iter().next())
                        .map(|layer| layer.contours)
                        .unwrap_or_default();
                    let turn = turn_of(node);
                    let mut art = [text::wordart(
                        text,
                        family.trim_matches(['"', '\'']),
                        (is("font-weight", "bold"), is("font-style", "italic")),
                        frame,
                        &guides,
                        !guides.is_empty()
                            || textpath.is("fitshape") == Some(true)
                            || textpath.is("xscale") == Some(true),
                        style_value(style, "font-size")
                            .and_then(parse_length)
                            .map(length_in_points)
                            .filter(|size| (0.5..=1_638.0).contains(size))
                            .unwrap_or(36.0),
                        fill_color(node).unwrap_or(Color::BLACK),
                    )];
                    turn.ops(&mut art, frame);
                    let mut edge = vec![Layer::new(vec![rectangle(frame)])];
                    turn.layers(&mut edge, frame);
                    self.include(paint::ink_box(&edge, frame, &turn, None));
                    // Letters that stand on a line reach out of the frame.
                    if let [Op::Letters { contours, .. }] = &art {
                        let points: Vec<_> = contours.iter().flatten().copied().collect();
                        if guides.len() % 2 == 1 && !points.is_empty() {
                            self.include(ink_frame(&points, 0.0));
                        }
                    }
                    self.ops.extend(art);
                }
                return;
            }
        }

        // The lines of a WordArt without words, which are not drawn.
        if kind.guides && preset.is_none() {
            return;
        }
        let Some((mut layers, frame, area)) = geometry(node, preset, &kind, space, frame) else {
            return;
        };
        let turn = turn_of(node);
        turn.layers(&mut layers, frame);
        let ink = (node.is("filled").or(kind.filled) != Some(false))
            .then(|| shape_fill(node, frame))
            .flatten();
        let line = (node.is("stroked").or(kind.stroked) != Some(false))
            .then(|| stroke_color(node))
            .flatten()
            .map(|color| {
                let width = stroke_width(node);
                let (head, tail) = arrow_ends(node, width);
                Line {
                    width,
                    color,
                    head,
                    tail,
                }
            });
        let drawn = self.ops.len();

        // The shadow goes down first: it is behind everything the shape shows.
        let shadow = shadow(node);
        if let Some(shadow) = &shadow {
            let layers = paint::silhouette(&layers);
            if !layers.is_empty() {
                self.ops.push(Op::Shadow {
                    layers,
                    offset: shadow.offset,
                    // A VML shadow states no blur: its edge is as hard as the
                    // silhouette it was cut from.
                    blur: 0.0,
                    color: shadow.color,
                    alpha: shadow.alpha,
                });
            }
        }
        self.ops
            .extend(paint::draw(&layers, ink.as_ref(), line.as_ref()));
        if self.ops.len() > drawn {
            let mut ink = paint::ink_box(&layers, frame, &turn, line.as_ref());
            // A shadow reaches past the shape's own box, and the canvas is only as
            // large as the ink it holds.
            if let Some(shadow) = shadow {
                ink = ink.union(shadow.frame(ink));
            }
            self.include(ink);
        }
        // Word turns the shape and leaves its words level.
        if let Some((words, turn)) = self.words(node) {
            self.ops.extend(text::set_turned(&words, area, turn));
        }
    }

    /// The words of a shape's `v:textbox`, and which way their lines run.
    fn words(&self, node: &Node) -> Option<(text::Words, f64)> {
        let textbox = node.child("textbox")?;
        let content = textbox.child("txbxContent")?;
        let style = node.attr("style").unwrap_or_default();
        let own = textbox.attr("style").unwrap_or_default();
        let mut inset = [7.2, 3.6, 7.2, 3.6];
        let stated = textbox.attr("inset").unwrap_or_default().split(',');
        for (side, raw) in inset.iter_mut().zip(stated) {
            *side = parse_length(raw).map_or(*side, length_in_points);
        }
        let anchor = style_value(style, "v-text-anchor").unwrap_or_default();
        let vertical = style_value(own, "layout-flow").is_some_and(|flow| flow != "horizontal");
        let upward = style_value(own, "mso-layout-flow-alt") == Some("bottom-to-top");
        let words = text::Words {
            inset,
            anchor: match anchor.split('-').next() {
                Some("middle") => 0.5,
                Some("bottom") => 1.0,
                _ => 0.0,
            },
            wrap: style_value(style, "mso-wrap-style") != Some("none"),
            clip: true,
            paragraphs: self.theme.paragraphs(content, Color::BLACK),
        };
        Some((
            words,
            match (vertical, upward) {
                (false, _) => 0.0,
                (true, true) => -90.0,
                (true, false) => 90.0,
            },
        ))
    }

    fn include(&mut self, frame: Frame) {
        self.bounds = Some(match self.bounds {
            Some(bounds) => bounds.union(frame),
            None => frame,
        });
    }
}

/// The preset definitions a `w:pict` carries, keyed by the `id` a shape names in
/// `type`. A definition can sit in any group, so the whole drawing is searched.
fn shape_types(root: &Node) -> HashMap<String, &Node> {
    let mut found = HashMap::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if node.name == "shapetype" {
            if let Some(id) = node.attr("id") {
                found.insert(id.to_string(), node);
            }
        }
        stack.extend(node.children.iter());
    }
    found
}

fn text_node<'a>(node: &'a Node, preset: Option<&'a Node>) -> Option<&'a Node> {
    node.child("textpath")
        .or_else(|| preset.and_then(|preset| preset.child("textpath")))
        .filter(|textpath| textpath.is("on") != Some(false))
}

/// The shape's box, from its `style` attribute.
///
/// `width` and `height` are required — a shape without a box is nothing this can
/// place. `left`/`top` fall back to the margins Word writes for a floating
/// shape, and to zero.
fn frame_of(node: &Node, space: &Space) -> Option<Frame> {
    let style = node.attr("style").unwrap_or_default();
    let width = style_value(style, "width").and_then(parse_length)?;
    let height = style_value(style, "height").and_then(parse_length)?;
    let left = style_value(style, "left")
        .or_else(|| style_value(style, "margin-left"))
        .and_then(parse_length);
    let top = style_value(style, "top")
        .or_else(|| style_value(style, "margin-top"))
        .and_then(parse_length);
    let frame = Frame {
        left: place(space, left, true),
        top: place(space, top, false),
        width: span(space, width, true),
        height: span(space, height, false),
    };
    (frame.width > 0.0 && frame.height > 0.0).then_some(frame)
}

/// Where a length puts a shape: a point in the drawing when the file states
/// points, and a coordinate in the parent's space when it does not.
fn place(space: &Space, length: Option<Length>, x_axis: bool) -> f64 {
    match length {
        Some(Length::Points(value)) => {
            if x_axis {
                space.dx + value
            } else {
                space.dy + value
            }
        }
        Some(Length::Local(value)) => {
            let point = space.point(
                if x_axis { value } else { 0.0 },
                if x_axis { 0.0 } else { value },
            );
            if x_axis {
                point.x
            } else {
                point.y
            }
        }
        None => {
            if x_axis {
                space.dx
            } else {
                space.dy
            }
        }
    }
}

/// How long a length is, in the drawing's points.
fn span(space: &Space, length: Length, x_axis: bool) -> f64 {
    match length {
        Length::Points(value) => value,
        Length::Local(value) => {
            if x_axis {
                value * space.sx
            } else {
                value * space.sy
            }
        }
    }
}

fn length_in_points(length: Length) -> f64 {
    match length {
        Length::Points(value) => value,
        Length::Local(value) => value,
    }
}

/// A length in a `style` or attribute.
#[derive(Debug, Clone, Copy)]
enum Length {
    /// Already in points.
    Points(f64),
    /// A number in the space it sits in.
    Local(f64),
}

fn parse_length(raw: &str) -> Option<Length> {
    let raw = raw.trim();
    let split = raw
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(raw.len());
    let (number, unit) = raw.split_at(split);
    let value: f64 = number.trim().parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    match unit.trim().to_ascii_lowercase().as_str() {
        "" => Some(Length::Local(value)),
        "pt" => Some(Length::Points(value)),
        "in" => Some(Length::Points(value * 72.0)),
        "cm" => Some(Length::Points(value * 72.0 / 2.54)),
        "mm" => Some(Length::Points(value * 7.2 / 2.54)),
        "px" => Some(Length::Points(value * 0.75)),
        "pc" => Some(Length::Points(value * 12.0)),
        "emu" => Some(Length::Points(value / EMU_PER_POINT)),
        _ => None,
    }
}

/// One declaration of a `style` attribute: `width:12pt;height:4pt`.
fn style_value<'a>(style: &'a str, key: &str) -> Option<&'a str> {
    style.split(';').find_map(|declaration| {
        let (name, value) = declaration.split_once(':')?;
        name.trim().eq_ignore_ascii_case(key).then(|| value.trim())
    })
}

/// The shape's own coordinate space, from `coordsize`/`coordorigin`.
fn coordsize(node: &Node) -> Option<(f64, f64)> {
    let raw = node.attr("coordsize")?;
    let mut parts = raw.split(',').map(|part| part.trim().parse::<f64>().ok());
    let width = parts.next()??;
    let height = parts.next()??;
    (width > 0.0 && height > 0.0).then_some((width, height))
}

fn coordorigin(node: &Node) -> (f64, f64) {
    let Some(raw) = node.attr("coordorigin") else {
        return (0.0, 0.0);
    };
    let mut parts = raw.split(',');
    let x = parts
        .next()
        .and_then(|part| part.trim().parse::<f64>().ok())
        .unwrap_or(0.0);
    let y = parts
        .next()
        .and_then(|part| part.trim().parse::<f64>().ok())
        .unwrap_or(0.0);
    (x, y)
}

/// How a shape's `style` mirrors and turns it.
fn turn_of(node: &Node) -> Turn {
    let style = node.attr("style").unwrap_or_default();
    let flip = style_value(style, "flip").unwrap_or_default();
    let rotation = style_value(style, "rotation").unwrap_or_default();
    // Degrees, or 65,536ths of one with `fd` after it.
    let (number, unit) = match rotation.strip_suffix("fd") {
        Some(number) => (number, 65_536.0),
        None => (rotation, 1.0),
    };
    let rotation = number.trim().parse::<f64>().unwrap_or(0.0) / unit;
    let rotation = if rotation.is_finite() { rotation } else { 0.0 };
    let (flip_h, flip_v) = (flip.contains('x'), flip.contains('y'));
    Turn {
        flip_h,
        flip_v,
        // The mirror is over the turned shape, so one of them turns it the other way.
        rotation: if flip_h != flip_v {
            -rotation
        } else {
            rotation
        },
    }
}

fn inset(frame: Frame, x: f64, y: f64) -> Frame {
    Frame {
        left: frame.left + x,
        top: frame.top + y,
        width: frame.width - 2.0 * x,
        height: frame.height - 2.0 * y,
    }
}

fn rectangle(frame: Frame) -> Contour {
    polygon(&[
        (frame.left, frame.top),
        (frame.right(), frame.top),
        (frame.right(), frame.bottom()),
        (frame.left, frame.bottom()),
    ])
}

/// A shape's outline, the frame it is drawn in, and the box its words are set in.
fn geometry(
    node: &Node,
    preset: Option<&Node>,
    kind: &ShapeType,
    space: &Space,
    frame: Option<Frame>,
) -> Option<(Vec<Layer>, Frame, Frame)> {
    let whole = |contour| vec![Layer::new(vec![contour])];
    match node.name.as_str() {
        "rect" => {
            let frame = frame?;
            Some((whole(rectangle(frame)), frame, frame))
        }
        "roundrect" => {
            let frame = frame?;
            let radius = roundness(node) * frame.width.min(frame.height);
            // The square the corner's arc bulges out of.
            let area = inset(frame, radius * 0.292_89, radius * 0.292_89);
            Some((whole(rounded(frame, radius)), frame, area))
        }
        "oval" => {
            let frame = frame?;
            let area = inset(frame, frame.width * 0.146_45, frame.height * 0.146_45);
            Some((whole(ellipse(frame)), frame, area))
        }
        "line" | "polyline" => {
            let space = shape_space(node, preset, frame).unwrap_or(*space);
            let points: Vec<metafile::Point> = if node.name == "line" {
                vec![
                    point_attr(node.attr("from")?, &space)?,
                    point_attr(node.attr("to")?, &space)?,
                ]
            } else {
                node.attr("points")?
                    .split_whitespace()
                    .filter_map(|pair| point_attr(pair, &space))
                    .collect()
            };
            if points.len() < 2 {
                return None;
            }
            // A line Word gives no frame — the group-space lines of a picture
            // placeholder are written that way — is as big as the ink it draws.
            let frame = frame.unwrap_or_else(|| ink_frame(&points, stroke_width(node)));
            let contour = Contour {
                points,
                closed: false,
            };
            Some((whole(contour), frame, frame))
        }
        _ => {
            let frame = frame?;
            // The shape's own path, or its type's.
            let path = node.attr("path").or(kind.path)?;
            let (size, origin) = coordsize(node)
                .map(|size| (size, coordorigin(node)))
                .or_else(|| {
                    let preset = preset?;
                    Some((coordsize(preset)?, coordorigin(preset)))
                })
                .unwrap_or_else(|| {
                    // The format's own default, and the space its types are in.
                    let side = if node.attr("path").is_some() {
                        1_000.0
                    } else {
                        21_600.0
                    };
                    ((side, side), (0.0, 0.0))
                });
            // A type with a `limo` keeps its unit square: the longer side is longer.
            let shorter = frame.width.min(frame.height);
            let pulled = node.attr("path").is_none() && !kind.limo.is_empty() && shorter > 0.0;
            let side = size;
            let size = if pulled {
                (
                    size.0 * frame.width / shorter,
                    size.1 * frame.height / shorter,
                )
            } else {
                size
            };
            let path_space = Space {
                sx: frame.width / size.0,
                sy: frame.height / size.1,
                ox: origin.0,
                oy: origin.1,
                dx: frame.left,
                dy: frame.top,
            };
            let adj = node.attr("adj");
            let values = if pulled {
                Values::pulled(kind, adj, side, size)
            } else {
                Values::new(kind, adj, size)
            };
            let mut layers = vml_path::outline(path, &values, &path_space);
            if node.attr("path").is_none() {
                vml_path::shade(&mut layers, kind.shades);
            }
            let area = vml_path::words(kind, &values, &path_space).unwrap_or(frame);
            (!layers.is_empty()).then_some((layers, frame, area))
        }
    }
}

/// The space a `v:line`/`v:polyline`'s coordinates are written in: its own
/// `coordsize` when it states one, the parent's space otherwise.
fn shape_space(node: &Node, preset: Option<&Node>, frame: Option<Frame>) -> Option<Space> {
    let size = coordsize(node).or_else(|| preset.and_then(coordsize))?;
    let frame = frame?;
    let (ox, oy) = coordorigin(node);
    Some(Space {
        sx: frame.width / size.0,
        sy: frame.height / size.1,
        ox,
        oy,
        dx: frame.left,
        dy: frame.top,
    })
}

fn point_attr(raw: &str, space: &Space) -> Option<metafile::Point> {
    let mut parts = raw.split(',').map(parse_length);
    let (x, y) = (parts.next()??, parts.next()??);
    Some(metafile::pt(
        place(space, Some(x), true),
        place(space, Some(y), false),
    ))
}

/// The corner radius a `v:roundrect` asks for, as a fraction of its shorter side.
fn roundness(node: &Node) -> f64 {
    let Some(raw) = node.attr("arcsize") else {
        return 1.0 / 6.0;
    };
    let raw = raw.trim();
    let (number, fraction) = match raw.strip_suffix('f') {
        Some(number) => (number, true),
        None => (raw, false),
    };
    let Ok(value) = number.parse::<f64>() else {
        return 1.0 / 6.0;
    };
    // `10923f` is 10923/21600 of the shorter side; a bare number is a fraction
    // of the whole, as VML writes `arcsize="0.2"`.
    let fraction = if fraction { value / 21600.0 } else { value };
    fraction.clamp(0.0, 0.5)
}

/// The fill a shape states: one colour, or the ramp its `v:fill` describes.
///
/// VML's gradient is two colours — `color` and `color2` — running across the
/// shape's frame: along `angle` for `type="gradient"`, with `focus` moving the
/// middle of the blend, and out from `focusposition` for
/// `type="gradientRadial"`, with `focussize` sizing the region its first stop
/// fills. A fill that names no type is a solid colour, as it always was.
fn shape_fill(node: &Node, frame: Frame) -> Option<Ink> {
    if node.is("filled") == Some(false) {
        return None;
    }
    if let Some(fill) = node.child("fill") {
        if fill.is("on") == Some(false) {
            return None;
        }
        let kind = fill
            .attr("type")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if matches!(kind.as_str(), "gradient" | "gradientradial") {
            if let Some(gradient) = gradient(fill, node, frame, kind == "gradientradial") {
                return Some(Ink::Gradient(gradient));
            }
        }
        if let Some(color) = fill.attr("color").and_then(parse_color) {
            return Some(Ink::Solid(color));
        }
    }
    Some(Ink::Solid(
        node.attr("fillcolor")
            .and_then(parse_color)
            .unwrap_or(Color::WHITE),
    ))
}

/// The two-colour ramp a `v:fill` states, across `frame`.
///
/// A gradient that names neither colour has nothing to interpolate, so it is no
/// gradient at all; one that names only `color2` runs from white, which is the
/// second colour's default.
///
/// A linear ramp's `focus` moves the middle of the blend: `color2` sits at the
/// end for the default 0, at the middle for 50%, and at the start — the ramp
/// reversed — for 100%, with `color` filling out either side. VML states it as a
/// band of one colour between two of the other, so the ramp gains a stop in the
/// middle rather than only sliding its two ends. A radial ramp's `focussize`
/// instead sizes the inner region the first stop fills, which is how Word makes
/// the start of a radial fade a disc rather than a point. The split is VML's own:
/// `focus` speaks for the linear type, while a radial fill's centre is
/// `focusposition` and its start region `focussize`.
fn gradient(fill: &Node, node: &Node, frame: Frame, radial: bool) -> Option<paint::Gradient> {
    let first = fill
        .attr("color")
        .and_then(parse_color)
        .or_else(|| node.attr("fillcolor").and_then(parse_color));
    let second = fill.attr("color2").and_then(parse_color);
    if first.is_none() && second.is_none() {
        return None;
    }
    let first = paint::GradientStop {
        position: 0.0,
        color: first.unwrap_or(Color::WHITE),
        alpha: fill.attr("opacity").map(opacity).unwrap_or(1.0),
    };
    let second = paint::GradientStop {
        position: 1.0,
        color: second.unwrap_or(Color::WHITE),
        alpha: fill.attr("opacity2").map(opacity).unwrap_or(1.0),
    };
    let kind = if radial {
        let center = focus_position(fill, frame).unwrap_or_else(|| frame.center());
        // The ramp reaches the frame's farthest edge on each axis, so a focus
        // moved off-centre is still the shape the file fills.
        let radius = (
            (frame.right() - center.0)
                .max(center.0 - frame.left)
                .max(1e-6),
            (frame.bottom() - center.1)
                .max(center.1 - frame.top)
                .max(1e-6),
        );
        let focus = focus_size(fill, frame);
        paint::GradientKind::Radial {
            center,
            radius,
            // An inner region wider than the ramp can reach would have no edge
            // to run out from, so it stops at the frame's farthest one.
            focus: (focus.0.min(radius.0), focus.1.min(radius.1)),
        }
    } else {
        // VML's angle is degrees clockwise from the horizontal, taken in the
        // shape's own proportions, exactly as DrawingML's scaled `a:lin` angle.
        paint::GradientKind::Linear {
            frame,
            angle: fill.attr("angle").and_then(degrees).unwrap_or(0.0),
            scaled: true,
        }
    };
    let stops = if radial {
        vec![first, second]
    } else {
        let focus = fill
            .attr("focus")
            .and_then(share)
            .map(|focus| focus.clamp(-1.0, 1.0))
            .unwrap_or(0.0);
        axial(&first, &second, focus)
    };
    Some(paint::Gradient { stops, kind })
}

/// The stops a linear ramp with a `focus` runs through.
///
/// The blend's middle sits at `1 - focus` for a positive focus, where the second
/// colour is, and at `-focus` for a negative one, where the first colour is — the
/// two readings VML's own examples give: 50% puts the second colour in the middle
/// with the first at both ends, -50% the other way round, and ±100% reverses the
/// whole ramp. A middle that lands on an end collapses to the two-stop ramp, so
/// the default focus of 0 writes exactly what it always did.
fn axial(
    first: &paint::GradientStop,
    second: &paint::GradientStop,
    focus: f64,
) -> Vec<paint::GradientStop> {
    let (outer, inner, middle) = if focus < 0.0 {
        (second, first, -focus)
    } else {
        (first, second, 1.0 - focus)
    };
    let mut stops = Vec::with_capacity(3);
    if middle > 0.0 {
        stops.push(paint::GradientStop {
            position: 0.0,
            ..*outer
        });
    }
    stops.push(paint::GradientStop {
        position: middle.clamp(0.0, 1.0),
        ..*inner
    });
    if middle < 1.0 {
        stops.push(paint::GradientStop {
            position: 1.0,
            ..*outer
        });
    }
    stops
}

/// The inner region a radial gradient starts from, as radii: `focussize` is the
/// region's width and height as percentages of the shape's, so a 50% region on
/// a 40 pt box is 20 pt across and reaches 10 pt from the centre. The default
/// 0,0 is no region at all — the ramp begins at the focus point.
fn focus_size(fill: &Node, frame: Frame) -> (f64, f64) {
    let Some(raw) = fill.attr("focussize") else {
        return (0.0, 0.0);
    };
    let mut parts = raw.split([',', ' ']).filter(|part| !part.trim().is_empty());
    let width = parts.next().and_then(share).unwrap_or(0.0);
    // One number states a square region, the way a single length does.
    let height = parts.next().and_then(share).unwrap_or(width);
    (
        width.max(0.0) * frame.width / 2.0,
        height.max(0.0) * frame.height / 2.0,
    )
}

/// The centre a radial gradient runs out from: `focusposition` is a pair of
/// percentages of the shape's width and height.
fn focus_position(fill: &Node, frame: Frame) -> Option<(f64, f64)> {
    let raw = fill.attr("focusposition")?;
    let mut parts = raw.split([',', ' ']).filter(|part| !part.trim().is_empty());
    let x = share(parts.next()?)?;
    let y = parts.next().and_then(share).unwrap_or(0.5);
    Some((frame.left + x * frame.width, frame.top + y * frame.height))
}

/// A percentage attribute as the fraction of the frame it names.
fn share(raw: &str) -> Option<f64> {
    let raw = raw.trim();
    match raw.strip_suffix('%') {
        Some(number) => number.trim().parse::<f64>().ok().map(|value| value / 100.0),
        None => raw.parse::<f64>().ok(),
    }
}

/// A VML opacity, as a fraction: `0.5`, `50%` and a number are all read, and
/// anything outside 0..=1 is clamped to it.
fn opacity(raw: &str) -> f64 {
    let raw = raw.trim();
    let value = match raw.strip_suffix('%') {
        Some(number) => number.trim().parse::<f64>().ok().map(|value| value / 100.0),
        None => raw.parse::<f64>().ok(),
    };
    value.unwrap_or(1.0).clamp(0.0, 1.0)
}

fn degrees(raw: &str) -> Option<f64> {
    raw.trim()
        .trim_end_matches("deg")
        .trim()
        .parse::<f64>()
        .ok()
}

/// The shadow a shape casts, or `None` when it casts none.
///
/// `v:shadow` states a single offset copy of the silhouette: `on="t"`, an
/// `offset` in points, a `color`, and an `opacity`. Word's default is a grey
/// copy two points down and right; a shadow that states no opacity is solid.
fn shadow(node: &Node) -> Option<VmlShadow> {
    let shadow = node.child("shadow")?;
    if !truthy(shadow.attr("on")) {
        return None;
    }
    Some(VmlShadow {
        offset: shadow
            .attr("offset")
            .map(shadow_offset)
            .unwrap_or((2.0, 2.0)),
        color: shadow.attr("color").and_then(parse_color).unwrap_or(Color {
            r: 128,
            g: 128,
            b: 128,
        }),
        alpha: shadow.attr("opacity").map(opacity).unwrap_or(1.0),
    })
}

/// VML's boolean spelling: `t`, `true` and `1` say yes.
fn truthy(raw: Option<&str>) -> bool {
    raw.map(|raw| matches!(raw.trim().to_ascii_lowercase().as_str(), "t" | "true" | "1"))
        .unwrap_or(false)
}

/// A shadow's `offset` — a pair of lengths, in points when unitless.
fn shadow_offset(raw: &str) -> (f64, f64) {
    let mut parts = raw.split([',', ' ']).filter(|part| !part.trim().is_empty());
    let x = parts
        .next()
        .and_then(parse_length)
        .map(length_in_points)
        .unwrap_or(0.0);
    let y = parts
        .next()
        .and_then(parse_length)
        .map(length_in_points)
        .unwrap_or(x);
    (x, y)
}

/// The arrowheads a shape's `v:stroke` puts on the ends of its open lines.
///
/// VML names the head's shape (`block`, `classic`, `oval`, `diamond`, `open`)
/// and sizes it with `startarrowwidth`/`endarrowwidth` (`narrow`, `medium`,
/// `wide`) and `startarrowlength`/`endarrowlength` (`short`, `medium`, `long`),
/// in multiples of the line's own width.
fn arrow_ends(node: &Node, width: f64) -> (Option<ArrowEnd>, Option<ArrowEnd>) {
    let Some(stroke) = node.child("stroke") else {
        return (None, None);
    };
    (
        arrow_end(
            stroke.attr("startarrow"),
            stroke.attr("startarrowwidth"),
            stroke.attr("startarrowlength"),
            width,
        ),
        arrow_end(
            stroke.attr("endarrow"),
            stroke.attr("endarrowwidth"),
            stroke.attr("endarrowlength"),
            width,
        ),
    )
}

fn arrow_end(
    kind: Option<&str>,
    width_name: Option<&str>,
    length_name: Option<&str>,
    line_width: f64,
) -> Option<ArrowEnd> {
    let kind = match kind?.trim().to_ascii_lowercase().as_str() {
        "block" => paint::ArrowKind::Triangle,
        // Word's classic head is the concave one DrawingML calls stealth.
        "classic" => paint::ArrowKind::Stealth,
        "diamond" => paint::ArrowKind::Diamond,
        "oval" => paint::ArrowKind::Oval,
        "open" | "arrow" => paint::ArrowKind::Open,
        // `none`, and any name this does not know, draws nothing rather than a
        // head the file did not ask for.
        _ => return None,
    };
    let factor = |name: Option<&str>, small: &str, large: &str| match name.map(str::trim) {
        Some(value) if value.eq_ignore_ascii_case(small) => 2.0,
        Some(value) if value.eq_ignore_ascii_case(large) => 5.0,
        // `medium`, and the default when the attribute is absent.
        _ => 3.0,
    };
    // A hairline still has a visible head, so it is sized from the smallest
    // width the applications use rather than from zero.
    let base = line_width.max(0.5);
    Some(ArrowEnd {
        kind,
        width: factor(width_name, "narrow", "wide") * base,
        length: factor(length_name, "short", "long") * base,
    })
}

/// The colour a shape is filled with, or `None` when it is not filled.
///
/// Word writes a themed colour with its theme index after it
/// (`fillcolor="#156082 [3204]"`); the index is a rendering hint, so only the
/// colour is read. This is the first colour of a gradient too, which is what a
/// WordArt's letters are painted in.
fn fill_color(node: &Node) -> Option<Color> {
    if node.is("filled") == Some(false) {
        return None;
    }
    if let Some(fill) = node.child("fill") {
        if fill.is("on") == Some(false) {
            return None;
        }
        if let Some(color) = fill.attr("color").and_then(parse_color) {
            return Some(color);
        }
    }
    node.attr("fillcolor")
        .and_then(parse_color)
        .or(Some(Color::WHITE))
}

fn stroke_color(node: &Node) -> Option<Color> {
    if node.is("stroked") == Some(false) {
        return None;
    }
    if let Some(stroke) = node.child("stroke") {
        if let Some(color) = stroke.attr("color").and_then(parse_color) {
            return Some(color);
        }
    }
    node.attr("strokecolor")
        .and_then(parse_color)
        .or(Some(Color::BLACK))
}

fn stroke_width(node: &Node) -> f64 {
    let raw = node.attr("strokeweight").or_else(|| {
        node.child("stroke")
            .and_then(|stroke| stroke.attr("weight"))
    });
    match raw.and_then(parse_length) {
        Some(Length::Points(value)) => value,
        Some(Length::Local(value)) => value / EMU_PER_POINT,
        None => DEFAULT_STROKE_PT,
    }
}

fn parse_color(raw: &str) -> Option<Color> {
    let token = raw.split_whitespace().next()?.trim();
    if token.eq_ignore_ascii_case("none") {
        return None;
    }
    if let Some(hex) = token.strip_prefix('#') {
        if hex.len() != 6 {
            return None;
        }
        let value = u32::from_str_radix(hex, 16).ok()?;
        return Some(Color {
            r: (value >> 16) as u8,
            g: (value >> 8) as u8,
            b: value as u8,
        });
    }
    match token.to_ascii_lowercase().as_str() {
        "white" => Some(Color::WHITE),
        "black" => Some(Color::BLACK),
        "red" => Some(Color { r: 255, g: 0, b: 0 }),
        "green" => Some(Color { r: 0, g: 128, b: 0 }),
        "blue" => Some(Color { r: 0, g: 0, b: 255 }),
        "yellow" => Some(Color {
            r: 255,
            g: 255,
            b: 0,
        }),
        "gray" | "grey" => Some(Color {
            r: 128,
            g: 128,
            b: 128,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VML: &str = r#"xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:w10="urn:schemas-microsoft-com:office:word""#;

    fn pict(inner: &str) -> Vec<u8> {
        format!("<w:pict {VML}>{inner}</w:pict>").into_bytes()
    }

    fn pixels(picture: &VmlPicture) -> image::RgbaImage {
        image::load_from_memory(&picture.png)
            .expect("the drawing encodes as a PNG")
            .to_rgba8()
    }

    fn at(picture: &VmlPicture, x: u32, y: u32) -> [u8; 4] {
        pixels(picture).get_pixel(x, y).0
    }

    /// A filled box is a picture the size of its frame, its fill the colour the
    /// file names — at 144 dpi, two device pixels per point.
    #[test]
    fn a_filled_box_becomes_a_picture_of_its_frame() {
        let picture = render(&pict(
            r##"<v:rect style="width:40pt;height:20pt" fillcolor="#ff0000" stroked="f"/>"##,
        ))
        .expect("a box with a fill is a picture");
        assert_eq!((picture.width_pt, picture.height_pt), (40.0, 20.0));
        let image = pixels(&picture);
        assert_eq!(image.dimensions(), (80, 40));
        assert_eq!(at(&picture, 40, 20), [255, 0, 0, 255]);
    }

    /// A VML gradient is two colours ramped across the shape rather than its
    /// first colour painted flat: red at one edge, blue at the other, the mix
    /// between — the same box a `v:fill type="gradient"` describes with an
    /// angle. `gradientRadial` runs out from its focus instead.
    #[test]
    fn a_gradient_fills_the_shape_across_it() {
        let picture = render(&pict(
            r##"<v:rect style="width:40pt;height:20pt" stroked="f">
                  <v:fill type="gradient" color="#ff0000" color2="#0000ff" angle="0"/>
                </v:rect>"##,
        ))
        .expect("a gradient is ink");
        assert_eq!((picture.width_pt, picture.height_pt), (40.0, 20.0));
        let left = at(&picture, 2, 20);
        let right = at(&picture, 77, 20);
        let middle = at(&picture, 40, 20);
        assert!(
            left[0] > 230 && left[2] < 25,
            "the ramp starts red: {left:?}"
        );
        assert!(right[2] > 230 && right[0] < 25, "it ends blue: {right:?}");
        assert!(
            (i32::from(middle[0]) - 127).abs() < 12 && (i32::from(middle[2]) - 127).abs() < 12,
            "and is halfway between them in the middle: {middle:?}"
        );

        let radial = render(&pict(
            r##"<v:rect style="width:40pt;height:20pt" stroked="f">
                  <v:fill type="gradientRadial" color="#ff0000" color2="#0000ff"/>
                </v:rect>"##,
        ))
        .expect("a radial gradient is ink");
        let centre = at(&radial, 40, 20);
        let edge = at(&radial, 2, 20);
        assert!(
            centre[0] > 230 && centre[2] < 25,
            "the radial ramp starts at its focus: {centre:?}"
        );
        assert!(
            edge[2] > 200 && edge[0] < 55,
            "and has run out to blue by the edge: {edge:?}"
        );
    }

    /// `focus` slides the blend's middle along a linear ramp rather than leaving
    /// it at the far end: 50% puts the second colour in the middle of the shape
    /// and the first at both ends, -50% the other way round, and 100% reverses
    /// the ramp — the band VML states with one colour inside another.
    #[test]
    fn a_linear_focus_moves_the_middle_of_the_ramp() {
        let banded = |focus: &str| {
            render(&pict(&format!(
                r##"<v:rect style="width:40pt;height:20pt" stroked="f">
                      <v:fill type="gradient" color="#ff0000" color2="#0000ff"
                              angle="0" focus="{focus}"/>
                    </v:rect>"##
            )))
            .expect("a focused gradient is ink")
        };
        let red = |pixel: [u8; 4]| pixel[0] > 230 && pixel[2] < 25;
        let blue = |pixel: [u8; 4]| pixel[2] > 230 && pixel[0] < 25;

        let middle = banded("50%");
        assert!(red(at(&middle, 2, 20)), "red at the start");
        assert!(
            blue(at(&middle, 40, 20)),
            "blue in the middle: {:?}",
            at(&middle, 40, 20)
        );
        assert!(red(at(&middle, 77, 20)), "and red again at the end");

        let inner = banded("-50%");
        assert!(blue(at(&inner, 2, 20)), "the other way round, blue leads");
        assert!(red(at(&inner, 40, 20)), "red in the middle");
        assert!(blue(at(&inner, 77, 20)), "and blue at the far end");

        let reversed = banded("100%");
        assert!(blue(at(&reversed, 2, 20)), "100% reverses the ramp");
        assert!(red(at(&reversed, 77, 20)), "so it runs blue to red");
    }

    /// `focussize` makes the ramp start from a region rather than a point: a
    /// 50% focus on a 40 × 20 pt box is a 20 × 10 pt ellipse, so a point inside
    /// it is still the start colour where the same box without one has already
    /// begun to mix.
    #[test]
    fn a_radial_focus_size_holds_the_start_colour_flat() {
        let picture = |focus: &str| {
            render(&pict(&format!(
                r##"<v:rect style="width:40pt;height:20pt" stroked="f">
                      <v:fill type="gradientRadial" color="#ff0000" color2="#0000ff"
                              focusposition="50%,50%" {focus}/>
                    </v:rect>"##
            )))
            .expect("a radial gradient is ink")
        };
        let sized = picture("focussize=\"50%,50%\"");
        assert_eq!(
            at(&sized, 40, 20),
            [255, 0, 0, 255],
            "the middle is the start colour"
        );
        assert_eq!(
            at(&sized, 55, 20),
            [255, 0, 0, 255],
            "and stays that colour 15 px out, inside the 20 px focus"
        );
        let edge = at(&sized, 78, 20);
        assert!(
            edge[2] > 200 && edge[0] < 55,
            "while the edge has still run out to the second colour: {edge:?}"
        );

        let pointed = picture("");
        let mixed = at(&pointed, 55, 20);
        assert!(
            mixed[0] < 200 && mixed[2] > 50,
            "without a focus region the ramp has started by then: {mixed:?}"
        );
    }

    /// A `v:shadow` is the shape's silhouette moved by its offset and laid down
    /// under the ink, so the picture has to hold the shadow as well as the box:
    /// grey past the box's edge, nothing above or left of it.
    #[test]
    fn a_shadow_is_painted_under_the_shape() {
        let picture = render(&pict(
            r##"<v:rect style="width:30pt;height:20pt" fillcolor="#00aa00" stroked="f">
                  <v:shadow on="t" color="#000000" opacity="0.5" offset="5pt,5pt"/>
                </v:rect>"##,
        ))
        .expect("a shadow is ink");
        assert_eq!(
            (picture.width_pt, picture.height_pt),
            (35.0, 25.0),
            "the canvas holds the shadow past the box"
        );
        assert_eq!(at(&picture, 30, 20), [0, 170, 0, 255], "the box's fill");
        assert_eq!(
            at(&picture, 68, 6),
            [255, 255, 255, 255],
            "right of the box and above the shadow, where neither is"
        );
        let cast = at(&picture, 65, 45);
        assert!(
            cast[0].abs_diff(cast[1]) < 4 && cast[1].abs_diff(cast[2]) < 4,
            "the shadow is grey, not the box's colour: {cast:?}"
        );
        assert!(
            (110..=145).contains(&cast[0]),
            "and it is black at half opacity over white: {cast:?}"
        );
    }

    /// A `v:stroke` arrowhead is the ink at the end of an open line: a filled
    /// head at the line's own end point, wider than the line, with the stroke
    /// stopped at its base and the canvas large enough to hold it.
    #[test]
    fn a_line_ends_in_the_arrowhead_it_names() {
        let picture = render(&pict(
            r##"<v:line from="0,0" to="100,0" strokecolor="#1f4e79" strokeweight="2pt">
                  <v:stroke endarrow="block" endarrowwidth="medium" endarrowlength="medium"/>
                </v:line>"##,
        ))
        .expect("an arrowed line is a picture");
        assert_eq!((picture.width_pt, picture.height_pt), (114.0, 14.0));
        let image = pixels(&picture);
        assert_eq!(image.dimensions(), (228, 28));
        assert_eq!(at(&picture, 100, 14), [31, 78, 121, 255], "the line");
        assert_eq!(
            at(&picture, 210, 14),
            [31, 78, 121, 255],
            "the head's filled middle"
        );
        assert_eq!(
            at(&picture, 206, 11),
            [31, 78, 121, 255],
            "inside the head, past the line's edge"
        );
        assert_eq!(at(&picture, 220, 14), [255, 255, 255, 255], "past the tip");
    }

    /// A group's coordinates are its own: `coordsize` spans the frame, so a line
    /// from the space's corner to its opposite corner is the frame's diagonal.
    #[test]
    fn a_group_places_its_children() {
        let picture = render(&pict(
            r##"<v:group style="width:100pt;height:50pt" coordsize="1000,500" coordorigin="0,0">
                  <v:line from="0,0" to="1000,500" strokecolor="#0000ff" strokeweight="2pt"/>
                </v:group>"##,
        ))
        .expect("a group of shapes is a picture");
        assert_eq!((picture.width_pt, picture.height_pt), (100.0, 50.0));
        assert_eq!(at(&picture, 2, 1), [0, 0, 255, 255], "the line's start");
        assert_eq!(at(&picture, 197, 98), [0, 0, 255, 255], "the line's end");
        assert_eq!(at(&picture, 150, 20), [255, 255, 255, 255], "off the line");
    }

    /// WordArt's string exists only in `v:textpath`, so it is drawn — stretched
    /// across the shape, in the fill the file gives the letters.
    #[test]
    fn wordart_text_is_drawn() {
        let picture = render(&pict(
            r##"<v:shape style="width:120pt;height:30pt" fillcolor="#c00000" stroked="f">
                  <v:textpath string="Hi" style="font-size:12pt"/>
                </v:shape>"##,
        ))
        .expect("WordArt is a picture");
        let image = pixels(&picture);
        assert_eq!(image.dimensions(), (240, 60));
        let red = image
            .pixels()
            .filter(|pixel| pixel.0 == [192, 0, 0, 255])
            .count();
        assert!(red > 20, "the letters drew {red} pixel(s)");
    }

    /// A preset shape's outline is its `path`, with the preset's formulas
    /// resolved: the triangle's apex is top centre, its base the bottom edge.
    #[test]
    fn a_preset_path_is_drawn() {
        let picture = render(&pict(
            r##"<v:shapetype id="_x0000_t5" coordsize="21600,21600" adj="10800"
                              path="m@0,l,21600r21600,xe">
                  <v:formulas><v:f eqn="val #0"/></v:formulas>
                </v:shapetype>
                <v:shape type="#_x0000_t5" style="width:60pt;height:50pt"
                         fillcolor="#00aa00" stroked="f"/>"##,
        ))
        .expect("a preset shape is a picture");
        assert_eq!((picture.width_pt, picture.height_pt), (60.0, 50.0));
        assert_eq!(
            at(&picture, 60, 80),
            [0, 170, 0, 255],
            "inside the triangle"
        );
        assert_eq!(at(&picture, 4, 4), [255, 255, 255, 255], "above its slope");
    }

    /// Word's horizontal rule is a paragraph's line, drawn from VML that is not
    /// a picture: it is left out rather than turned into one.
    #[test]
    fn a_horizontal_rule_is_not_a_picture() {
        assert!(render(&pict(
            r##"<v:rect style="width:300pt;height:1.5pt" o:hr="t" fillcolor="#aca899" stroked="f"/>"##,
        ))
        .is_none());
    }

    /// A shape with nothing to draw — no path, no fill, no stroke — is no
    /// picture, rather than a white rectangle named as one.
    #[test]
    fn a_shape_with_no_ink_is_not_a_picture() {
        assert!(render(&pict(
            r#"<v:shape style="width:10pt;height:10pt" filled="f" stroked="f"/>"#
        ))
        .is_none());
        // Nor is markup that is not a drawing at all.
        assert!(render(b"not xml").is_none());
        assert!(render(&pict("")).is_none());
    }

    /// A length in a `style` attribute is read in its unit; one without a unit
    /// is in the space it sits in.
    #[test]
    fn lengths_are_read_in_their_units() {
        let points = |raw: &str| match parse_length(raw) {
            Some(Length::Points(value)) => Some(value),
            _ => None,
        };
        assert_eq!(points("12pt"), Some(12.0));
        assert_eq!(points("1in"), Some(72.0));
        assert_eq!(points("2.54cm"), Some(72.0));
        assert_eq!(points("25.4mm"), Some(72.0));
        assert_eq!(points("12pc"), Some(144.0));
        assert_eq!(points("12700emu"), Some(1.0));
        assert!(matches!(parse_length("40"), Some(Length::Local(40.0))));
        // A percentage is no length this can place.
        assert!(parse_length("50%").is_none());
        assert!(parse_length("wide").is_none());
    }

    /// A shape names its type by number, and the handles it moves by their place.
    #[test]
    fn a_type_the_document_does_not_define_is_known_by_its_number() {
        let arrow = render(&pict(
            r##"<v:shape type="#_x0000_t13" adj="10800" style="width:40pt;height:20pt" fillcolor="#ff0000" stroked="f"/>"##,
        ))
        .expect("an arrow");
        // Its head starts half way along, and its shaft is half as thick as it.
        assert_eq!(at(&arrow, 20, 20), [255, 0, 0, 255]);
        assert_eq!(at(&arrow, 20, 4), [255; 4]);
        assert_eq!(at(&arrow, 44, 6), [255, 0, 0, 255]);
        let bracket =
            pict(r##"<v:shape type="#_x0000_t85" style="width:9pt;height:40pt" stroked="f"/>"##);
        assert!(render(&bracket).is_none(), "a bracket is not filled");
    }

    /// `flip` and `rotation` turn a shape about its middle, and a line with it.
    #[test]
    fn a_shape_is_mirrored_and_turned() {
        let triangle = |style: &str| {
            render(&pict(&format!(
                r##"<v:shape type="#_x0000_t6" style="width:40pt;height:40pt;{style}" fillcolor="#ff0000" stroked="f"/>"##
            )))
            .expect("a triangle")
        };
        const RED: [u8; 4] = [255, 0, 0, 255];
        for (style, inked) in [
            ("", (10, 70)),
            ("flip:x", (70, 70)),
            ("flip:y", (10, 10)),
            ("rotation:90", (10, 10)),
            ("rotation:5898240fd", (10, 10)),
            ("rotation:90;flip:x", (70, 10)),
        ] {
            let picture = triangle(style);
            assert_eq!(at(&picture, inked.0, inked.1), RED, "{style}");
            assert_eq!(
                at(&picture, 79 - inked.0, 79 - inked.1),
                [255; 4],
                "{style}"
            );
        }
        // Word states a line's ends from its top left, in points, and mirrors it.
        let line = render(&pict(
            r#"<v:line style="flip:y" from="50pt,50pt" to="90pt,90pt" strokeweight="4pt"/>"#,
        ))
        .expect("a line");
        assert_eq!(at(&line, 70, 18), [0, 0, 0, 255]);
        assert_eq!(at(&line, 18, 18), [255; 4]);
    }
}
