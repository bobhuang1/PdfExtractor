//! Reading a shape's own markup into ink: the geometry, the fill, the line, and
//! the theme the colours come from.
//!
//! The two office formats name the same body differently — Word's `wps:spPr`
//! and PowerPoint's `p:spPr`, Word's `wps:txbx/w:txbxContent` and PowerPoint's
//! `p:txBody` — so the reading here works on local names and takes either. A
//! shape is `sp`, `wsp` or `cxnSp`; a group is `wgp`, `wpc` or `grpSp`; the text
//! of a shape is `txbxContent` or `txBody`, and is painted in the shape by `text`.

use std::collections::HashMap;

use pdfextractor_limits::Limits;
use pdfextractor_metafile as metafile;
use pdfextractor_metafile::Color;

use crate::geometry;
use crate::paint::{self, polygon, Frame, Ink, Layer, Line, Node, Op, Space, Turn};
use crate::text;

/// An EMU is 1/12700 of a point; the drawing's lengths are written in it.
const EMU_PER_POINT: f64 = 12700.0;

/// The stroke a shape has when neither it nor its theme style names a width:
/// DrawingML's default hairline.
const DEFAULT_STROKE_PT: f64 = 0.75;

/// The widths a theme's line styles declare, in EMU, indexed by `a:lnRef idx`
/// (index 0 is "no line").
const THEME_LINE_WIDTHS_EMU: [f64; 3] = [6350.0, 12700.0, 19050.0];

/// Shapes drawn into pixels, and the size they were drawn at.
pub struct Picture {
    pub png: Vec<u8>,
    /// The width of the ink, in points: what the drawing occupies, which is the
    /// frame of the shape or of the group that holds them.
    pub width_pt: f64,
    pub height_pt: f64,
}

/// The colours a package's theme declares, by slot (`dk1`, `lt1`, `accent1`, …),
/// and the adjustments each of its line styles applies to the colour a shape's
/// `a:lnRef` names.
///
/// A shape's fill is often `a:fillRef idx="1"` with an `a:schemeClr` child, so
/// the file states a theme slot rather than a colour. An absent or unreadable
/// theme resolves to nothing, and the shape paints only what it states itself.
#[derive(Default, Debug)]
pub struct Theme {
    colors: HashMap<String, Color>,
    /// `a:lnStyleLst` in index order: the adjustments its colour states
    /// (`shade`, `satMod`, …), which every application applies to a line that
    /// takes its colour from `a:lnRef`.
    lines: Vec<Vec<(String, f64)>>,
    /// The families of its headings and of its body text.
    fonts: [Option<String>; 2],
    /// What a Word document's styles set words in where they do not say.
    text: text::Defaults,
}

impl Theme {
    /// The theme of a package's `word/theme/theme1.xml`, or an empty theme.
    pub fn parse(xml: &[u8]) -> Theme {
        let Some(root) = paint::parse(xml) else {
            return Theme::default();
        };
        let Some(scheme) = find(&root, "clrScheme") else {
            return Theme::default();
        };
        let mut colors = HashMap::new();
        for slot in &scheme.children {
            let Some(color) = slot.children.first().and_then(|node| color(node, None)) else {
                continue;
            };
            colors.insert(slot.name.clone(), color);
        }
        let mut lines = Vec::new();
        if let Some(styles) = find(&root, "lnStyleLst") {
            for style in &styles.children {
                let adjustments = style
                    .child("solidFill")
                    .and_then(|fill| fill.children.first())
                    .map(|colour| colour.children.iter().filter_map(adjustment).collect())
                    .unwrap_or_default();
                lines.push(adjustments);
            }
        }
        let font = |name: &str| {
            let latin = find(&root, name)?.child("latin")?.attr("typeface")?;
            (!latin.is_empty()).then(|| latin.to_string())
        };
        Theme {
            colors,
            lines,
            fonts: [font("majorFont"), font("minorFont")],
            text: text::Defaults::default(),
        }
    }

    /// Take what a document's `styles.xml` sets words in by default.
    pub fn read_styles(&mut self, xml: &[u8]) {
        if let Some(styles) = paint::parse(xml) {
            self.text = text::defaults(&styles, &|name| self.font(name));
        }
    }

    /// The family a theme name stands for: `minorHAnsi`, `+mj-lt`.
    fn font(&self, name: &str) -> Option<String> {
        let major = name.starts_with("major") || name.starts_with("+mj");
        self.fonts[usize::from(!major)].clone()
    }

    /// The paragraphs of a `w:txbxContent`; `color` is what words that name none are.
    pub(crate) fn paragraphs(&self, content: &Node, color: Color) -> Vec<text::Paragraph> {
        text::word_paragraphs(content, &self.text, color, &|name| self.font(name))
    }

    /// The colour the theme's line style at `index` makes of `base`.
    ///
    /// The theme's own line styles are where a default shape's outline comes
    /// from: the first shades the accent and lifts its saturation, so a line
    /// of the accent's colour is not the fill's colour — which is what makes a
    /// mark inside a shape visible against the shape itself.
    fn line(&self, index: i32, base: Color) -> Color {
        let Some(adjustments) = usize::try_from(index)
            .ok()
            .and_then(|index| index.checked_sub(1))
            .and_then(|index| self.lines.get(index))
        else {
            return base;
        };
        adjusted(base, adjustments)
    }

    fn scheme(&self, name: &str) -> Option<Color> {
        let name = match name {
            // The aliases a shape uses for text and background: `tx1` is the
            // theme's dark 1, `bg1` its light 1.
            "tx1" => "dk1",
            "bg1" => "lt1",
            "tx2" => "dk2",
            "bg2" => "lt2",
            other => other,
        };
        self.colors.get(name).copied()
    }
}

/// Draw the shapes of the `w:drawing` in `drawing`, or `None` when it holds
/// nothing a picture can be made of: no shape this understands, no size, or no
/// ink.
/// Paint the shapes of a Word `w:drawing` — the markup a `w:p` holds under its
/// shape, whole — or `None` when it holds nothing a picture can be made of: no
/// shape this understands, no size, or no ink.
pub fn render(drawing: &[u8], theme: &Theme) -> Option<Picture> {
    render_with(drawing, theme, &NoMedia)
}

/// Paint the shapes of a `w:drawing` whose fills name media, drawing each fill
/// through the shape's own geometry.
///
/// A shape can be filled with a picture rather than a colour, and a fill is
/// part of the shape: the application draws the picture clipped to the shape's
/// outline, under its line, so a reader that reported the bare picture at the
/// shape's frame was showing what the fill *contains* rather than what the page
/// shows. The caller holds the package, so it resolves each `r:embed` it is
/// asked for and hands the bytes over; the painter decodes them, draws the
/// picture through the shape and keeps the shape's line on top.
pub fn render_with(drawing: &[u8], theme: &Theme, media: &dyn Media) -> Option<Picture> {
    let root = paint::parse(drawing)?;
    // `wp:extent` is the drawing's own box: a shape that states no transform of
    // its own is placed in it, which is how a `wps:wsp` written straight into
    // the drawing is meant.
    let extent = find(&root, "extent").and_then(|extent| {
        let width = extent.attr("cx")?.parse::<f64>().ok()? / EMU_PER_POINT;
        let height = extent.attr("cy")?.parse::<f64>().ok()? / EMU_PER_POINT;
        (width > 0.0 && height > 0.0).then_some(Frame {
            left: 0.0,
            top: 0.0,
            width,
            height,
        })
    });
    let mut renderer = Renderer {
        ops: Vec::new(),
        bounds: None,
        theme,
        extent,
        media,
    };
    renderer.walk(&root, &Space::POINTS, true);
    renderer.finish()
}

/// Paint one shape — or one group, with everything in it — as the slide or the
/// document holds it.
///
/// A slide's shapes are already in the reader's tree, one element each, so a
/// caller that has that tree paints the shape itself rather than searching for
/// it again. There is no drawing extent to fall back on: a PowerPoint shape
/// always states its own transform, and one that does not is not placed at all.
pub fn render_node(node: &Node, theme: &Theme) -> Option<Picture> {
    render_node_with(node, theme, &NoMedia)
}

/// Paint one shape — or one group, with everything in it — resolving the media
/// its fills name. The caller supplies the package's pictures; see
/// [`render_with`].
pub fn render_node_with(node: &Node, theme: &Theme, media: &dyn Media) -> Option<Picture> {
    let mut renderer = Renderer {
        ops: Vec::new(),
        bounds: None,
        theme,
        extent: None,
        media,
    };
    renderer.walk_one(node, &Space::POINTS, true);
    renderer.finish()
}

/// Whether a drawing states a shape filled with a picture.
///
/// A fill is part of the shape that holds it, so a reader that has the package
/// paints such a drawing whole rather than handing over the fill's bare picture.
/// The test is the shape's own body — an `a:blipFill` under a `wps:spPr` or a
/// `p:spPr` — and not any `blipFill`: a picture is written as a `pic:pic` with a
/// `pic:blipFill` of its own, and that is a picture, not a fill.
///
/// `false` when the markup does not parse, so a drawing this reader cannot read
/// is left to the reader that can.
pub fn paints_a_picture_fill(drawing: &[u8]) -> bool {
    fn filled(node: &Node) -> bool {
        if is_shape(&node.name)
            && node
                .child("spPr")
                .is_some_and(|properties| properties.child("blipFill").is_some())
        {
            return true;
        }
        node.children.iter().any(filled)
    }
    paint::parse(drawing).is_some_and(|root| filled(&root))
}

/// The pictures a shape's fills name.
///
/// A fill states its picture the way a picture states itself — a relationship
/// id on its `a:blip`, and the drawing in an `asvg:svgBlip` extension beside it
/// — and only the reader that holds the package can resolve one. The painter
/// asks for the media a shape names and draws whatever comes back.
pub trait Media {
    /// The bytes and media type of the picture a relationship id names.
    fn picture(&self, id: &str) -> Option<(String, Vec<u8>)>;

    /// The image budgets a picture fill is decoded under.
    ///
    /// A reader that was given a policy passes it on, so a lowered ceiling — a
    /// fuzz run's `FUZZ_MAX_IMAGE_PIXELS`, a service's smaller allowance —
    /// reaches a picture painted into a shape, not only one in the flow. A
    /// handle with no policy keeps the production defaults.
    fn limits(&self) -> Limits {
        Limits::default()
    }
}

/// A drawing whose fills name no media: the painter then draws a fill only
/// where the shape states a colour or a gradient.
pub struct NoMedia;

impl Media for NoMedia {
    fn picture(&self, _id: &str) -> Option<(String, Vec<u8>)> {
        None
    }
}

struct Renderer<'a> {
    ops: Vec<Op>,
    bounds: Option<Frame>,
    theme: &'a Theme,
    /// The drawing's own box, for a top-level shape that states no transform.
    extent: Option<Frame>,
    /// The package's pictures, for the fills that name one.
    media: &'a dyn Media,
}

impl Renderer<'_> {
    /// Everything collected so far, as a PNG.
    fn finish(self) -> Option<Picture> {
        let (png, width_pt, height_pt) = paint::rasterize(&self.ops, self.bounds)?;
        Some(Picture {
            png,
            width_pt,
            height_pt,
        })
    }

    fn walk(&mut self, node: &Node, space: &Space, top: bool) {
        for child in &node.children {
            match child.name.as_str() {
                // A shape's text is the document's own text, and a picture
                // inside it is placed by its own drawing.
                name if is_text(name) => {}
                name if is_shape(name) => self.draw_shape(child, space, top),
                name if is_group(name) => self.draw_group(child, space, top),
                // A shape is placed in EMU until a group gives it a space of
                // its own, however deep the wrapper around it is.
                _ => self.walk(child, space, top),
            }
        }
    }

    fn draw_shape(&mut self, node: &Node, space: &Space, top: bool) {
        let Some(sp_pr) = node.child("spPr") else {
            return;
        };
        let Some((frame, turn)) = self.frame(sp_pr, space, top) else {
            return;
        };

        let fill = fill(sp_pr, node, frame, turn.rotation, self.theme, self.media);
        let stroke = stroke(node, sp_pr, self.theme);
        let shadow = shadow(sp_pr, self.theme);
        let mut area = frame;
        let mut layers = match outline(sp_pr, frame) {
            Some(shape) => {
                area = shape.words;
                shape.layers
            }
            // A body that names no geometry at all — a PowerPoint placeholder
            // or text box that only says how it is painted — is the rectangle
            // the format draws by default. Only a shape that states ink is
            // taken that way; one that states none stays no picture.
            None if fill.is_some() || stroke.is_some() => vec![Layer::new(vec![polygon(&[
                (frame.left, frame.top),
                (frame.right(), frame.top),
                (frame.right(), frame.bottom()),
                (frame.left, frame.bottom()),
            ])])],
            None => return,
        };
        turn.layers(&mut layers, frame);
        let drawn = self.ops.len();

        // The shadow goes down first: it is behind everything the shape shows.
        if let Some(shadow) = shadow {
            let layers = paint::silhouette(&layers);
            if !layers.is_empty() {
                self.ops.push(Op::Shadow {
                    layers,
                    offset: shadow.offset,
                    blur: shadow.blur,
                    color: shadow.color,
                    alpha: shadow.alpha,
                });
            }
        }
        // A picture fill is stretched across the shape's box, turned with it.
        let ink = fill.map(|fill| match fill {
            Fill::Solid(color) => Ink::Solid(color),
            Fill::Gradient(gradient) => Ink::Gradient(gradient),
            Fill::Picture(image) => Ink::Picture(image, quad_of(frame, &turn)),
        });
        self.ops
            .extend(paint::draw(&layers, ink.as_ref(), stroke.as_ref()));
        if self.ops.len() > drawn {
            let mut ink = paint::ink_box(&layers, frame, &turn, stroke.as_ref());
            // A shadow reaches past the shape's own box, and the canvas is only as
            // large as the ink it holds.
            if let Some(shadow) = shadow {
                ink = ink.union(shadow.frame(ink));
            }
            self.include(ink);
        }
        if let Some((words, lines)) = self.words(node) {
            let mut ops = text::set_turned(&words, area, lines);
            // Words turn with the shape, and are not mirrored with it.
            let upright = Turn {
                flip_h: false,
                flip_v: false,
                ..turn
            };
            upright.ops(&mut ops, frame);
            self.ops.extend(ops);
        }
    }

    /// The words of a shape, and which way their lines run. A placeholder's are its
    /// layout's to size, and are left to the text they are reported as.
    fn words(&self, node: &Node) -> Option<(text::Words, f64)> {
        let reference = node.child("style").and_then(|style| style.child("fontRef"));
        let referred = reference.and_then(|reference| first_color(reference, self.theme));
        let slide = node.child("txBody");
        let body = match slide {
            Some(body) if find(node, "ph").is_none() => body.child("bodyPr"),
            Some(_) => return None,
            None => node.child("bodyPr"),
        };
        let paragraphs = match slide {
            Some(words) => {
                let dark = || self.theme.scheme("tx1").unwrap_or(Color::BLACK);
                let family = self.theme.font("minor");
                text::slide_paragraphs(
                    words,
                    family.as_deref().unwrap_or("Arial"),
                    referred.unwrap_or_else(dark),
                    &|fill| first_color(fill, self.theme),
                    &|name| self.theme.font(name),
                )
            }
            None => {
                let content = node.child("txbx")?.child("txbxContent")?;
                let color = referred.unwrap_or(Color::BLACK);
                self.theme.paragraphs(content, color)
            }
        };
        let stated = |name: &str| body.and_then(|body| body.attr(name));
        let inset = |name: &str, default: f64| {
            let own = stated(name).and_then(|raw| raw.trim().parse::<f64>().ok());
            own.map_or(default, |emu| emu / EMU_PER_POINT)
        };
        let words = text::Words {
            inset: [
                inset("lIns", 7.2),
                inset("tIns", 3.6),
                inset("rIns", 7.2),
                inset("bIns", 3.6),
            ],
            anchor: match stated("anchor") {
                Some("ctr") => 0.5,
                Some("b") => 1.0,
                _ => 0.0,
            },
            wrap: stated("wrap") != Some("none"),
            clip: slide.is_none(),
            paragraphs,
        };
        let lines = match stated("vert") {
            Some("vert" | "eaVert") => 90.0,
            Some("vert270") => -90.0,
            _ => 0.0,
        };
        Some((words, lines))
    }

    fn draw_group(&mut self, node: &Node, parent: &Space, top: bool) {
        // A canvas keeps its shapes under `whole`; a plain group holds them as
        // its own children, with its transform in `grpSpPr`.
        let (group, children): (&Node, &[Node]) = match node.child("whole") {
            Some(whole) => (whole, whole.children.as_slice()),
            None => (node, node.children.as_slice()),
        };
        let xfrm = group.child("grpSpPr").and_then(|props| props.child("xfrm"));
        let Some(xfrm) = xfrm else {
            for child in children {
                self.walk_one(child, parent, top);
            }
            return;
        };
        let Some((frame, turn)) = self.frame_of_xfrm(xfrm, parent, top) else {
            return;
        };
        // `chOff`/`chExt` are the coordinate space the children are written in;
        // the group's frame is where that space lands.
        let child_off = point_of(xfrm.child("chOff"), false).unwrap_or((0.0, 0.0));
        let child_ext = point_of(xfrm.child("chExt"), false).unwrap_or((frame.width, frame.height));
        if !(child_ext.0 > 0.0 && child_ext.1 > 0.0) {
            return;
        }
        let space = Space {
            sx: frame.width / child_ext.0,
            sy: frame.height / child_ext.1,
            ox: child_off.0,
            oy: child_off.1,
            dx: frame.left,
            dy: frame.top,
        };
        let drawn = self.ops.len();
        let bounds = self.bounds;
        for child in children {
            self.walk_one(child, &space, false);
        }
        // The group's frame is the picture's frame: its children are placed in
        // it, and a child that reaches past it is clipped by the application
        // too.
        if self.ops.len() > drawn {
            turn.ops(&mut self.ops[drawn..], frame);
            if turn.rotation == 0.0 {
                self.include(frame);
            } else {
                self.include(paint::ink_frame(&quad_of(frame, &turn), 0.0));
            }
        } else {
            self.bounds = bounds;
        }
    }

    fn walk_one(&mut self, node: &Node, space: &Space, top: bool) {
        match node.name.as_str() {
            name if is_text(name) => {}
            name if is_shape(name) => self.draw_shape(node, space, top),
            name if is_group(name) => self.draw_group(node, space, top),
            _ => self.walk(node, space, top),
        }
    }

    fn frame(&self, sp_pr: &Node, space: &Space, top: bool) -> Option<(Frame, Turn)> {
        match sp_pr.child("xfrm") {
            Some(xfrm) => self.frame_of_xfrm(xfrm, space, top),
            // A shape with no transform of its own sits in the drawing's box.
            None if top => self.extent.map(|frame| (frame, Turn::default())),
            None => None,
        }
    }

    fn frame_of_xfrm(&self, xfrm: &Node, space: &Space, top: bool) -> Option<(Frame, Turn)> {
        let off = point_of(xfrm.child("off"), top)?;
        let ext = point_of(xfrm.child("ext"), top)?;
        // A straight line states no extent in the direction it does not run:
        // a horizontal connector's `ext` has no height at all. One axis of zero
        // is a shape that still has ink; two are a shape that is not there.
        if ext.0 < 0.0 || ext.1 < 0.0 || (ext.0 == 0.0 && ext.1 == 0.0) {
            return None;
        }
        let origin = space.point(off.0, off.1);
        let frame = Frame {
            left: origin.x,
            top: origin.y,
            width: ext.0 * space.sx,
            height: ext.1 * space.sy,
        };
        let rotation = xfrm
            .attr("rot")
            .and_then(|raw| raw.trim().parse::<f64>().ok())
            .map(|sixteenths| sixteenths / 60000.0)
            .unwrap_or(0.0);
        Some((
            frame,
            Turn {
                flip_h: flag(xfrm, "flipH"),
                flip_v: flag(xfrm, "flipV"),
                rotation,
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

/// An `a:off`/`a:ext`/`a:chOff`/`a:chExt` point, in points at the top level
/// (where the file writes EMU) and in the parent's units inside a group.
fn point_of(node: Option<&Node>, top: bool) -> Option<(f64, f64)> {
    let node = node?;
    // `off`/`ext` spell their pair `x`/`y` and `cx`/`cy`; `chOff`/`chExt` use
    // the same two spellings.
    let x = node
        .attr("x")
        .or_else(|| node.attr("cx"))
        .and_then(|raw| raw.trim().parse::<f64>().ok())?;
    let y = node
        .attr("y")
        .or_else(|| node.attr("cy"))
        .and_then(|raw| raw.trim().parse::<f64>().ok())?;
    let scale = if top { 1.0 / EMU_PER_POINT } else { 1.0 };
    Some((x * scale, y * scale))
}

/// The shape's outline, from its preset geometry or its own path.
fn outline(sp_pr: &Node, frame: Frame) -> Option<geometry::Shape> {
    if let Some(preset) = sp_pr.child("prstGeom") {
        return geometry::preset(preset.attr("prst")?, preset, frame);
    }
    geometry::custom(sp_pr.child("custGeom")?, frame)
}

/// The four corners of a shape's box, mirrored and turned with it: the box a
/// picture fill is stretched across.
fn quad_of(frame: Frame, turn: &Turn) -> [metafile::Point; 4] {
    [
        (frame.left, frame.top),
        (frame.right(), frame.top),
        (frame.right(), frame.bottom()),
        (frame.left, frame.bottom()),
    ]
    .map(|(x, y)| turn.point(metafile::pt(x, y), frame))
}

/// What fills a shape: one colour, the ramp of a gradient, or a picture.
enum Fill {
    Solid(Color),
    Gradient(paint::Gradient),
    Picture(paint::Image),
}

/// A shape's soft shadow, as the file states it.
#[derive(Debug, Clone, Copy)]
struct ShadowInk {
    /// How far the shadow is moved from the shape, in points, x then y.
    offset: (f64, f64),
    /// The blur radius the shadow spreads over.
    blur: f64,
    color: Color,
    /// The shadow's own opacity, 0..=1.
    alpha: f64,
}

impl ShadowInk {
    /// The shadow's box, for the canvas that has to hold it.
    fn frame(&self, shape: Frame) -> Frame {
        let margin = self.blur;
        Frame {
            left: shape.left + self.offset.0 - margin,
            top: shape.top + self.offset.1 - margin,
            width: shape.width + margin * 2.0,
            height: shape.height + margin * 2.0,
        }
    }
}

/// What fills a shape, or `None` when it is not filled.
///
/// A fill the shape states itself wins; otherwise the `a:fillRef` of its
/// `style` says which theme fill it takes (`idx="0"` meaning none), and the
/// colour beside that reference stands for it. Both formats write that style as
/// `wps:style` or `p:style`, with the same `a:` children inside.
///
/// A `a:gradFill` is the ramp it states: its stops with their own opacity, and
/// the line or the path they run along. `frame` is the shape's own box, which
/// is what the ramp is measured across — a gradient is stated relative to the
/// shape it fills, so the same markup on a wider shape fades over a longer
/// distance. `rotation` is the shape's turn, which the ramp takes with it
/// (`rotWithShape`, which is what every writer states for a shape's own fill).
fn fill(
    sp_pr: &Node,
    shape: &Node,
    frame: Frame,
    rotation: f64,
    theme: &Theme,
    media: &dyn Media,
) -> Option<Fill> {
    if let Some(ink) = sp_pr.child_of(&["solidFill", "gradFill", "blipFill", "pattFill", "noFill"])
    {
        return match ink.name.as_str() {
            "noFill" => None,
            "gradFill" => gradient(ink, frame, rotation, theme).map(Fill::Gradient),
            "blipFill" => picture_fill(ink, frame, media).map(Fill::Picture),
            // A pattern's first colour stands in for it, as a gradient's first
            // stop used to.
            _ => first_color(ink, theme).map(Fill::Solid),
        };
    }
    let reference = shape.child("style")?.child("fillRef")?;
    let index = reference
        .attr("idx")
        .and_then(|raw| raw.trim().parse::<i32>().ok())?;
    (index > 0)
        .then(|| first_color(reference, theme).or_else(|| theme.scheme("accent1")))
        .flatten()
        .map(Fill::Solid)
}

/// The picture a shape's `a:blipFill` paints with, decoded into pixels.
///
/// A fill states its picture the way a picture states itself: the raster on the
/// `a:blip`, the drawing in the `asvg:svgBlip` extension beside it when the
/// package carries one. The drawing is the picture the file asks for — the
/// raster beside it is only what an older application shows — so it is taken
/// first, and the raster only when its part is not there. `None` when neither
/// resolves or neither decodes: the shape then keeps its line, and no invented
/// colour stands in for the picture.
fn picture_fill(fill: &Node, frame: Frame, media: &dyn Media) -> Option<paint::Image> {
    let blip = fill.child("blip")?;
    let drawing = find(blip, "svgBlip").and_then(|svg| svg.attr("embed"));
    let (mime, data) = drawing
        .and_then(|id| media.picture(id))
        .or_else(|| blip.attr("embed").and_then(|id| media.picture(id)))?;
    let mut image = decode(&mime, &data, frame, &media.limits())?;
    image.crop = crop(fill);
    Some(image)
}

/// The part of the picture a fill shows: `a:srcRect`'s percentages, as the
/// fraction of the picture taken off each edge, in the order left, top, right,
/// bottom.
fn crop(fill: &Node) -> [f64; 4] {
    let Some(rect) = fill.child("srcRect") else {
        return [0.0; 4];
    };
    let share = |name: &str| {
        rect.attr(name)
            .and_then(|raw| raw.trim().parse::<f64>().ok())
            .map(|thousandths| (thousandths / 100000.0).clamp(0.0, 1.0))
            .unwrap_or(0.0)
    };
    [share("l"), share("t"), share("r"), share("b")]
}

/// The pixels a fill's picture holds.
///
/// A drawing is not an encoding: it is played at the size the fill gives it, at
/// the 144 dpi every other drawing in a package is played at. A raster is
/// decoded, and one the image crate has no decoder for — WebP, JPEG 2000 — is
/// transcoded to PNG first, exactly as a picture in the document's flow is.
/// `None` when the picture cannot be read at all, or when its grid or working
/// set passes the image budgets.
///
/// The budgets are the [`Media`] handle's: a reader that was given a policy
/// passes it on through [`Media::limits`], so `--max-image-pixels` and a fuzz
/// run's `FUZZ_MAX_IMAGE_PIXELS` reach a picture painted into a shape as well as
/// one in the flow. A handle with no policy keeps the production defaults. An
/// SVG fill is the exception, because it is not decoded: it is rasterised at the
/// frame the fill gives it, and `pdfextractor_svg::Options` carries no pixel
/// budget to lower.
fn decode(mime: &str, data: &[u8], frame: Frame, limits: &Limits) -> Option<paint::Image> {
    if mime.starts_with("image/svg") {
        let raster = pdfextractor_svg::rasterize(
            data,
            pdfextractor_svg::Options::default().at_size(frame.width, frame.height),
        )
        .ok()?;
        return Some(paint::Image {
            width: raster.width,
            height: raster.height,
            pixels: raster.pixels,
            crop: [0.0; 4],
        });
    }
    let bitmap = pdfextractor_image_parser::decode_checked(data, limits)
        .or_else(|_| {
            let png = pdfextractor_image_parser::transcode_to_png_checked(data, limits)?;
            pdfextractor_image_parser::decode_checked(&png.data, limits)
        })
        .ok()?
        .to_rgba8();
    Some(paint::Image {
        width: bitmap.width(),
        height: bitmap.height(),
        pixels: bitmap.into_raw(),
        crop: [0.0; 4],
    })
}

/// The ramp a `a:gradFill` states, across `frame` and turned by `rotation`.
///
/// A gradient with no stops is no fill at all: there is nothing to interpolate
/// between, and painting the shape flat would be inventing a colour the file
/// never named.
fn gradient(fill: &Node, frame: Frame, rotation: f64, theme: &Theme) -> Option<paint::Gradient> {
    let mut stops: Vec<paint::GradientStop> = fill
        .child("gsLst")?
        .children
        .iter()
        .filter(|stop| stop.name == "gs")
        .filter_map(|stop| {
            let position = stop
                .attr("pos")
                .and_then(|raw| raw.trim().parse::<f64>().ok())
                .map(|raw| (raw / 100000.0).clamp(0.0, 1.0))
                .unwrap_or(0.0);
            let color = first_color(stop, theme)?;
            Some(paint::GradientStop {
                position,
                color,
                alpha: alpha(stop),
            })
        })
        .collect();
    if stops.len() < 2 {
        // One stop is flat ink, which is a fill; none is nothing to paint.
        return stops.pop().map(|stop| paint::Gradient {
            kind: paint::GradientKind::Linear {
                frame,
                angle: rotation,
                scaled: true,
            },
            stops: vec![stop; 2],
        });
    }
    // Stops are written in ramp order by every writer, but a file is free to
    // state them in any order and the ramp has to read the same either way.
    stops.sort_by(|a, b| a.position.total_cmp(&b.position));

    let kind = match fill.child("lin") {
        Some(lin) => {
            // `ang` is in 60000ths of a degree, clockwise from the x axis, and
            // `scaled` — true when absent — takes that angle in the shape's own
            // proportions. The shape's turn moves the ramp with it.
            let angle = lin
                .attr("ang")
                .and_then(|raw| raw.trim().parse::<f64>().ok())
                .map(|raw| raw / 60000.0)
                .unwrap_or(0.0);
            let scaled = lin
                .attr("scaled")
                .map(|raw| !matches!(raw.trim().to_ascii_lowercase().as_str(), "0" | "false"))
                .unwrap_or(true);
            paint::GradientKind::Linear {
                frame,
                angle: angle + rotation,
                scaled,
            }
        }
        // A path gradient (`circle`, `rect`, `shape`) runs out from the middle
        // of the shape to its edges: the ellipse the shape's own box states.
        None => paint::GradientKind::Radial {
            center: frame.center(),
            radius: (frame.width / 2.0, frame.height / 2.0),
            // DrawingML's path gradients start from a point: the shape's own
            // middle, with no focus region to hold the first stop flat.
            focus: (0.0, 0.0),
        },
    };
    Some(paint::Gradient { stops, kind })
}

/// A colour's own opacity, as an `a:alpha` states it: 100000 is opaque and
/// absent is opaque.
///
/// The transform sits inside the colour element — `a:srgbClr/a:alpha` — but a
/// shadow may write it beside the effect's other attributes, and a file is free
/// to state several transforms under one colour, of which the last is the one
/// applied. So the deepest `a:alpha` under `node` is the one that counts.
fn alpha(node: &Node) -> f64 {
    fn deepest(node: &Node) -> Option<f64> {
        let mut found = None;
        for child in &node.children {
            if child.name == "alpha" {
                if let Some(raw) = child
                    .attr("val")
                    .and_then(|raw| raw.trim().parse::<f64>().ok())
                {
                    found = Some((raw / 100000.0).clamp(0.0, 1.0));
                }
            }
            if let Some(inner) = deepest(child) {
                found = Some(inner);
            }
        }
        found
    }
    deepest(node).unwrap_or(1.0)
}

/// The soft shadow a shape states on its own properties, or `None`.
///
/// Only an `a:outerShdw` directly on the shape is read: that is what an
/// application writes when someone gives this shape a shadow, and it is the one
/// effect whose geometry is a question of where the ink goes rather than of how
/// it is coloured.
fn shadow(sp_pr: &Node, theme: &Theme) -> Option<ShadowInk> {
    let drop = sp_pr.child("effectLst")?.child("outerShdw")?;
    let emu = |name: &str| {
        drop.attr(name)
            .and_then(|raw| raw.trim().parse::<f64>().ok())
            .map(|raw| raw / EMU_PER_POINT)
            .unwrap_or(0.0)
    };
    // The direction is 60000ths of a degree, clockwise from the x axis; the
    // drawing's y grows downward, so the sine is the downward offset.
    let direction = drop
        .attr("dir")
        .and_then(|raw| raw.trim().parse::<f64>().ok())
        .map(|raw| raw / 60000.0)
        .unwrap_or(0.0)
        .to_radians();
    let distance = emu("dist");
    Some(ShadowInk {
        offset: (direction.cos() * distance, direction.sin() * distance),
        blur: emu("blurRad"),
        // A shadow that states no colour is black; its opacity is its own
        // `a:alpha`, and a shadow that states none is opaque — an application
        // writes a soft one by stating the alpha it wants.
        color: first_color(drop, theme).unwrap_or(Color::BLACK),
        alpha: alpha(drop),
    })
}

/// The colour and width of a shape's line, its arrowheads, or `None` when it
/// has no line.
fn stroke(shape: &Node, sp_pr: &Node, theme: &Theme) -> Option<Line> {
    let style = shape.child("style").and_then(|style| style.child("lnRef"));
    let style_width = |index: Option<i32>| {
        let index = index?;
        if index <= 0 {
            return None;
        }
        let emu = THEME_LINE_WIDTHS_EMU[(index as usize - 1).min(THEME_LINE_WIDTHS_EMU.len() - 1)];
        Some(emu / EMU_PER_POINT)
    };

    let line = sp_pr.child("ln");
    if let Some(line) = line {
        if line.child("noFill").is_some() {
            return None;
        }
        // A colour the line states itself is used as written; one taken from
        // the shape's `a:lnRef` is the theme's line style's colour, adjustments
        // and all.
        let color = line
            .child("solidFill")
            .and_then(|fill| first_color(fill, theme));
        let color = color.or_else(|| {
            let reference = style?;
            let base = first_color(reference, theme)?;
            let index = reference
                .attr("idx")
                .and_then(|raw| raw.trim().parse::<i32>().ok())
                .unwrap_or(0);
            Some(theme.line(index, base))
        });
        let width = line
            .attr("w")
            .and_then(|raw| raw.trim().parse::<f64>().ok())
            .map(|emu| emu / EMU_PER_POINT)
            .or_else(|| {
                style_width(
                    style
                        .and_then(|reference| reference.attr("idx"))
                        .and_then(|raw| raw.trim().parse::<i32>().ok()),
                )
            })
            .unwrap_or(DEFAULT_STROKE_PT);
        // A line with no colour of its own takes the theme's text colour, the
        // way the application's default outline does.
        return Some(Line {
            color: color.or_else(|| theme.scheme("dk1"))?,
            width,
            head: arrow_end(line, "headEnd", width),
            tail: arrow_end(line, "tailEnd", width),
        });
    }

    let reference = style?;
    let index = reference
        .attr("idx")
        .and_then(|raw| raw.trim().parse::<i32>().ok())?;
    if index <= 0 {
        return None;
    }
    let base = first_color(reference, theme).or_else(|| theme.scheme("accent1"))?;
    let color = theme.line(index, base);
    let width = style_width(Some(index)).unwrap_or(DEFAULT_STROKE_PT);
    Some(Line {
        color,
        width,
        head: None,
        tail: None,
    })
}

/// One end of a line: the arrowhead `a:headEnd`/`a:tailEnd` states.
///
/// The size is written as `w`/`len` of `sm`, `med` or `lg`, which are multiples
/// of the line's own width — 2×, 3× and 5×, the factors the applications use —
/// so a hairline's arrow is a hairline's arrow and a thick line's is thick.
fn arrow_end(line: &Node, name: &str, width: f64) -> Option<paint::ArrowEnd> {
    let end = line.child(name)?;
    let kind = match end.attr("type")?.trim() {
        "triangle" => paint::ArrowKind::Triangle,
        "stealth" => paint::ArrowKind::Stealth,
        "diamond" => paint::ArrowKind::Diamond,
        "oval" => paint::ArrowKind::Oval,
        "arrow" => paint::ArrowKind::Open,
        // `none` — and any name this does not know, which draws nothing rather
        // than something the file did not ask for.
        _ => return None,
    };
    let factor = |value: Option<&str>| match value.map(str::trim) {
        Some("sm") => 2.0,
        Some("lg") => 5.0,
        // `med`, and the default when the attribute is absent.
        _ => 3.0,
    };
    // A line that states no width is a hairline; an arrowhead on one is still
    // visible, so it is sized from the smallest width the applications use
    // rather than from zero.
    let base = width.max(0.5);
    Some(paint::ArrowEnd {
        kind,
        length: factor(end.attr("len")) * base,
        width: factor(end.attr("w")) * base,
    })
}

/// The first colour element among `node`'s children, or the node itself when it
/// is one.
fn first_color(node: &Node, theme: &Theme) -> Option<Color> {
    if let Some(color) = color(node, Some(theme)) {
        return Some(color);
    }
    node.children
        .iter()
        .find_map(|child| color(child, Some(theme)))
}

/// The RGB a DrawingML colour element states, with its `shade`/`tint` applied.
///
/// `theme` is absent only while the theme itself is being read, where the
/// colours are literal.
fn color(node: &Node, theme: Option<&Theme>) -> Option<Color> {
    let base = match node.name.as_str() {
        "srgbClr" => parse_hex(node.attr("val")?),
        "schemeClr" => theme.and_then(|theme| theme.scheme(node.attr("val")?)),
        "sysClr" => parse_hex(node.attr("lastClr")?),
        "scrgbClr" => {
            let channel = |name: &str| -> Option<u8> {
                let raw = node.attr(name)?.trim().parse::<f64>().ok()?;
                Some((raw / 100000.0 * 255.0).round().clamp(0.0, 255.0) as u8)
            };
            Some(Color {
                r: channel("r")?,
                g: channel("g")?,
                b: channel("b")?,
            })
        }
        "prstClr" => named_color(node.attr("val")?),
        _ => None,
    }?;
    let adjustments: Vec<(String, f64)> = node.children.iter().filter_map(adjustment).collect();
    Some(adjusted(base, &adjustments))
}

/// One adjustment of a colour element, as its name and the value it states
/// (a percentage of 100000).
fn adjustment(node: &Node) -> Option<(String, f64)> {
    let raw = node.attr("val")?;
    Some((node.name.clone(), raw.trim().parse::<f64>().ok()?))
}

/// `color` with a list of DrawingML adjustments applied, in order.
///
/// Only the ones this reader can state exactly are applied: `shade` mixes
/// toward black, `tint` toward white, and `satMod` scales saturation in HSL —
/// a theme's line style is where that last one appears, lifting an outline of
/// the fill's own hue off the fill. An adjustment it does not know leaves the
/// colour as it was rather than guessing.
fn adjusted(color: Color, adjustments: &[(String, f64)]) -> Color {
    adjustments.iter().fold(color, |color, (name, value)| {
        let share = (value / 100000.0).clamp(0.0, 1.0);
        match name.as_str() {
            "shade" => scale(color, share),
            "tint" => blend(Color::WHITE, color, share),
            "satMod" => saturation(color, value / 100000.0),
            _ => color,
        }
    })
}

/// `color` with its HSL saturation multiplied by `factor`, its hue and
/// lightness untouched.
fn saturation(color: Color, factor: f64) -> Color {
    let (r, g, b) = (
        f64::from(color.r) / 255.0,
        f64::from(color.g) / 255.0,
        f64::from(color.b) / 255.0,
    );
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let lightness = (max + min) / 2.0;
    let delta = max - min;
    if delta <= f64::EPSILON {
        return color;
    }
    let saturation = if lightness > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    } * factor;
    let saturation = saturation.clamp(0.0, 1.0);
    let turn = if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    let hue = turn * 60.0;
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let second = chroma * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let (r, g, b) = match hue {
        h if h < 60.0 => (chroma, second, 0.0),
        h if h < 120.0 => (second, chroma, 0.0),
        h if h < 180.0 => (0.0, chroma, second),
        h if h < 240.0 => (0.0, second, chroma),
        h if h < 300.0 => (second, 0.0, chroma),
        _ => (chroma, 0.0, second),
    };
    let offset = lightness - chroma / 2.0;
    let channel = |value: f64| ((value + offset) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color {
        r: channel(r),
        g: channel(g),
        b: channel(b),
    }
}

fn scale(color: Color, factor: f64) -> Color {
    let channel = |value: u8| (f64::from(value) * factor).round().clamp(0.0, 255.0) as u8;
    Color {
        r: channel(color.r),
        g: channel(color.g),
        b: channel(color.b),
    }
}

/// `factor` of the way from `from` to `to`.
fn blend(from: Color, to: Color, factor: f64) -> Color {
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

fn parse_hex(raw: &str) -> Option<Color> {
    let raw = raw.trim().trim_start_matches('#');
    if raw.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(raw, 16).ok()?;
    Some(Color {
        r: (value >> 16) as u8,
        g: (value >> 8) as u8,
        b: value as u8,
    })
}

fn named_color(name: &str) -> Option<Color> {
    let (r, g, b) = match name.trim().to_ascii_lowercase().as_str() {
        "black" => (0, 0, 0),
        "white" => (255, 255, 255),
        "red" => (255, 0, 0),
        "green" => (0, 128, 0),
        "blue" => (0, 0, 255),
        "yellow" => (255, 255, 0),
        "gray" | "grey" => (128, 128, 128),
        "darkblue" => (0, 0, 139),
        "lightblue" => (173, 216, 230),
        "orange" => (255, 165, 0),
        "purple" => (128, 0, 128),
        _ => return None,
    };
    Some(Color { r, g, b })
}

/// Whether a transform's boolean attribute says yes. DrawingML writes `1` or
/// `true`; a VML `t` is accepted too, since a writer may reuse one.
/// The elements a shape is written as: Word's `wps:wsp` and `wps:cxnSp`,
/// PowerPoint's `p:sp` and `p:cxnSp`.
fn is_shape(name: &str) -> bool {
    matches!(name, "sp" | "wsp" | "cxnSp")
}

/// The elements a group of shapes is written as: Word's `wps:wgp` and its
/// `wpc:wpc` canvas, PowerPoint's `p:grpSp`.
fn is_group(name: &str) -> bool {
    matches!(name, "wgp" | "grpSp" | "wpc")
}

/// The elements a shape's text lives in: Word's `w:txbxContent`, PowerPoint's
/// `p:txBody`. A picture inside them is placed by its own drawing, so they are not
/// descended into.
fn is_text(name: &str) -> bool {
    matches!(name, "txbxContent" | "txBody")
}

fn flag(node: &Node, name: &str) -> bool {
    node.attr(name).is_some_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "t"
        )
    })
}

/// The first element named `name`, in document order.
fn find<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    if node.name == name {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal Office theme: dark and light, and one accent.
    const THEME: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
        <a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
          <a:themeElements><a:clrScheme name="Office">
            <a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1>
            <a:lt1><a:sysClr val="window" lastClr="FFFFFF"/></a:lt1>
            <a:accent1><a:srgbClr val="156082"/></a:accent1>
          </a:clrScheme></a:themeElements>
        </a:theme>"#;

    fn drawing(inner: &str) -> Vec<u8> {
        format!(
            r#"<w:drawing xmlns:w="w" xmlns:wp="wp" xmlns:a="a" xmlns:wps="wps">
                 <wp:inline><wp:extent cx="1828800" cy="914400"/><a:graphic><a:graphicData>
                   {inner}
                 </a:graphicData></a:graphic></wp:inline>
               </w:drawing>"#
        )
        .into_bytes()
    }

    fn theme() -> Theme {
        Theme::parse(THEME.as_bytes())
    }

    /// A rect with an explicit fill and no line is a picture of its box in that
    /// colour, at 144 dpi.
    #[test]
    fn an_explicitly_filled_shape_becomes_a_picture() {
        let shape = r##"<wps:wsp><wps:spPr>
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
              <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
              <a:solidFill><a:srgbClr val="ff0000"/></a:solidFill>
              <a:ln><a:noFill/></a:ln>
            </wps:spPr></wps:wsp>"##;
        let picture = render(&drawing(shape), &theme()).expect("a filled shape is a picture");
        assert_eq!((picture.width_pt, picture.height_pt), (72.0, 36.0));
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        assert_eq!(image.dimensions(), (144, 72));
        assert_eq!(image.get_pixel(72, 36).0, [255, 0, 0, 255]);
    }

    /// A shape coloured only by its theme style — `a:fillRef idx="1"` with
    /// `accent1` — takes the theme's accent, and its `lnRef` a dark shade of it.
    /// That is how a real Word file states a shape's colours.
    #[test]
    fn a_theme_styled_shape_takes_the_theme_colours() {
        let shape = r##"<wps:wsp><wps:spPr>
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="914400"/></a:xfrm>
              <a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom>
              <a:ln w="127000"/>
            </wps:spPr>
            <wps:style>
              <a:fillRef idx="1"><a:schemeClr val="accent1"/></a:fillRef>
              <a:lnRef idx="2"><a:schemeClr val="accent1"><a:shade val="15000"/></a:schemeClr></a:lnRef>
            </wps:style></wps:wsp>"##;
        let picture = render(&drawing(shape), &theme()).expect("a theme-styled shape is a picture");
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        // The middle is the accent; the ellipse is smaller than its frame, so
        // the centre is fill and not line whatever the width.
        assert_eq!(image.get_pixel(72, 36).0, [21, 96, 130, 255]);
        // #156082 shaded to 15% is (3, 14, 19) on the rim, which the line's
        // own 10 pt width makes wide enough to sample inside.
        let rim = image.get_pixel(72, 2).0;
        assert!(
            rim[0] < 60 && rim[1] < 80 && rim[2] < 90,
            "the rim is not the shaded accent: {rim:?}"
        );
    }

    /// The picture a fill names, as a PNG: one colour, `size` pixels.
    fn solid_png(size: (u32, u32), color: [u8; 4]) -> Vec<u8> {
        let image = image::RgbaImage::from_pixel(size.0, size.1, image::Rgba(color));
        let mut png = Vec::new();
        image
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .expect("the fill encodes");
        png
    }

    /// A package's pictures, by the id a fill names. A drawing reads one id, so
    /// a test says which picture that is.
    struct Pictures(Vec<(&'static str, &'static str, Vec<u8>)>);

    impl Media for Pictures {
        fn picture(&self, id: &str) -> Option<(String, Vec<u8>)> {
            self.0
                .iter()
                .find(|(named, _, _)| *named == id)
                .map(|(_, mime, data)| ((*mime).to_string(), data.clone()))
        }
    }

    /// A caller's budget reaches a picture painted into a shape: the fill the
    /// defaults draw is refused under a ceiling below its grid, so a lowered
    /// `FUZZ_MAX_IMAGE_PIXELS` is not spent only on the pictures in the flow.
    #[test]
    fn a_picture_fill_is_decoded_under_the_callers_image_budget() {
        struct Budgeted(Pictures, Limits);

        impl Media for Budgeted {
            fn picture(&self, id: &str) -> Option<(String, Vec<u8>)> {
                self.0.picture(id)
            }

            fn limits(&self) -> Limits {
                self.1.clone()
            }
        }

        let shape = r##"<wps:wsp><wps:spPr>
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="1143000" cy="635000"/></a:xfrm>
              <a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom>
              <a:blipFill><a:blip r:embed="rId7"/><a:stretch><a:fillRect/></a:stretch></a:blipFill>
            </wps:spPr></wps:wsp>"##;
        let pictures = Pictures(vec![(
            "rId7",
            "image/png",
            solid_png((60, 36), [224, 140, 40, 255]),
        )]);
        assert!(
            render_with(&drawing(shape), &theme(), &pictures).is_some(),
            "the defaults paint the fill"
        );
        let tight = Limits {
            max_image_pixels: 1,
            ..Limits::default()
        };
        assert!(
            render_with(&drawing(shape), &theme(), &Budgeted(pictures, tight)).is_none(),
            "the fill's grid is past the caller's ceiling"
        );
    }

    /// A shape can be filled with a picture, and the fill belongs to the shape:
    /// the picture is painted through the outline — inside the ellipse, not
    /// across its box — with the shape's own line drawn on top of it. What
    /// leaves the painter is the shape the page shows, not the fill's contents.
    #[test]
    fn a_picture_fill_is_painted_through_the_shape() {
        let shape = r##"<wps:wsp><wps:spPr>
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="1143000" cy="635000"/></a:xfrm>
              <a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom>
              <a:blipFill><a:blip r:embed="rId7"/><a:stretch><a:fillRect/></a:stretch></a:blipFill>
              <a:ln w="63500"><a:solidFill><a:srgbClr val="0000ff"/></a:solidFill></a:ln>
            </wps:spPr></wps:wsp>"##;
        let pictures = Pictures(vec![(
            "rId7",
            "image/png",
            solid_png((60, 36), [224, 140, 40, 255]),
        )]);
        let picture =
            render_with(&drawing(shape), &theme(), &pictures).expect("a picture-filled shape");
        assert_eq!((picture.width_pt, picture.height_pt), (90.0, 50.0));
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        assert_eq!(image.dimensions(), (180, 100));

        // The middle is the picture's own colour, at a size the 60 × 36 source
        // never had: the fill is stretched across the shape.
        assert_eq!(image.get_pixel(90, 50).0, [224, 140, 40, 255]);
        // The frame's corner is outside the ellipse, and no fill reached it.
        assert_eq!(
            image.get_pixel(1, 1).0,
            [255, 255, 255, 255],
            "the fill was laid down as a box instead of through the shape"
        );
        // The line is drawn over the fill on the shape's own rim.
        let rim = image.get_pixel(1, 50).0;
        assert!(
            rim[2] > 150 && rim[0] < 120,
            "the shape's line is not over its fill: {rim:?}"
        );
    }

    /// `a:srcRect` crops the picture a fill shows: the shape is filled with the
    /// part the file states, stretched across it, which is what a cropped fill
    /// looks like on the page.
    #[test]
    fn a_fill_shows_the_part_of_its_picture_the_file_states() {
        // A two-colour picture: red on the left, blue on the right.
        let mut halves = image::RgbaImage::new(40, 20);
        for (x, _, pixel) in halves.enumerate_pixels_mut() {
            *pixel = if x < 20 {
                image::Rgba([200, 0, 0, 255])
            } else {
                image::Rgba([0, 0, 200, 255])
            };
        }
        let mut png = Vec::new();
        halves
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .expect("the fill encodes");

        let shape = r##"<wps:wsp><wps:spPr>
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
              <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
              <a:blipFill><a:blip r:embed="rId7"/><a:srcRect l="50000"/>
                <a:stretch><a:fillRect/></a:stretch></a:blipFill>
              <a:ln><a:noFill/></a:ln>
            </wps:spPr></wps:wsp>"##;
        let pictures = Pictures(vec![("rId7", "image/png", png)]);
        let picture = render_with(&drawing(shape), &theme(), &pictures).expect("a picture");
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        // The left half is cropped away, so the box shows only the blue half.
        assert_eq!(
            image.get_pixel(10, 36).0,
            [0, 0, 200, 255],
            "the crop did not take the picture's left half out"
        );
        assert!(
            image.pixels().all(|pixel| pixel.0 != [200, 0, 0, 255]),
            "the cropped-away half was painted"
        );
    }

    /// A star's outline is its points, not a box: the centre is filled and the
    /// corner of the frame is not.
    #[test]
    fn a_star_is_drawn_as_a_star() {
        let shape = r##"<wps:wsp><wps:spPr>
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="914400"/></a:xfrm>
              <a:prstGeom prst="star5"><a:avLst/></a:prstGeom>
              <a:solidFill><a:srgbClr val="00aa00"/></a:solidFill>
              <a:ln><a:noFill/></a:ln>
            </wps:spPr></wps:wsp>"##;
        let picture = render(&drawing(shape), &theme()).expect("a star is a picture");
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        assert_eq!(image.get_pixel(72, 72).0, [0, 170, 0, 255], "its middle");
        assert_eq!(
            image.get_pixel(4, 4).0,
            [255, 255, 255, 255],
            "between two points"
        );
    }

    /// A flip turns a connector the other way up: the line runs from the
    /// bottom-left to the top-right of its frame.
    #[test]
    fn a_flipped_connector_runs_the_other_way() {
        let shape = r##"<wps:wsp><wps:spPr>
              <a:xfrm flipV="1"><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
              <a:prstGeom prst="straightConnector1"><a:avLst/></a:prstGeom>
              <a:ln w="25400"><a:solidFill><a:srgbClr val="0000ff"/></a:solidFill></a:ln>
            </wps:spPr></wps:wsp>"##;
        let picture = render(&drawing(shape), &theme()).expect("a connector is a picture");
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        assert_eq!(image.get_pixel(3, 69).0[2], 255, "the lower left");
        assert_eq!(image.get_pixel(140, 3).0[2], 255, "the upper right");
        assert_eq!(image.get_pixel(140, 69).0, [255, 255, 255, 255]);
    }

    /// A group places its children in its own coordinate space, and its frame
    /// is the picture's frame.
    #[test]
    fn a_group_places_its_children() {
        let group = r##"<wps:wgp><wpg:grpSpPr xmlns:wpg="wpg">
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/>
                <a:chOff x="0" y="0"/><a:chExt x="1000" y="500"/></a:xfrm>
            </wpg:grpSpPr>
            <wps:wsp><wps:spPr>
              <a:xfrm><a:off x="600" y="0"/><a:ext cx="400" cy="500"/></a:xfrm>
              <a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom>
              <a:solidFill><a:srgbClr val="6da33a"/></a:solidFill>
              <a:ln><a:noFill/></a:ln>
            </wps:spPr></wps:wsp>
          </wps:wgp>"##;
        let picture = render(&drawing(group), &theme()).expect("a group is a picture");
        assert_eq!((picture.width_pt, picture.height_pt), (72.0, 36.0));
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        assert_eq!(image.get_pixel(120, 36).0, [109, 163, 58, 255], "the oval");
        assert_eq!(
            image.get_pixel(20, 36).0,
            [255, 255, 255, 255],
            "left of it"
        );
    }

    /// A shape's text is the document's own text, and a text box with no fill
    /// and no line puts no ink down, so it is no picture.
    #[test]
    fn a_text_box_with_no_ink_is_not_a_picture() {
        let shape = r##"<wps:wsp><wps:spPr>
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
              <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
              <a:noFill/><a:ln><a:noFill/></a:ln>
            </wps:spPr>
            <wps:style>
              <a:fillRef idx="0"><a:schemeClr val="accent1"/></a:fillRef>
              <a:lnRef idx="0"><a:schemeClr val="accent1"/></a:lnRef>
            </wps:style>
            <wps:txbx><w:txbxContent><w:p><w:r><w:t>Words</w:t></w:r></w:p></w:txbxContent></wps:txbx>
          </wps:wsp>"##;
        assert!(render(&drawing(shape), &theme()).is_none());
        // Nor is markup that is not a drawing at all.
        assert!(render(b"not xml", &theme()).is_none());
        assert!(render(&drawing(""), &theme()).is_none());
    }

    /// A theme's slots resolve, and a shade darkens the colour it applies to.
    #[test]
    fn a_theme_resolves_its_slots_and_shades() {
        let theme = theme();
        assert_eq!(
            theme.scheme("accent1"),
            Some(Color {
                r: 0x15,
                g: 0x60,
                b: 0x82
            })
        );
        assert_eq!(theme.scheme("tx1"), Some(Color::BLACK), "tx1 is dark 1");
        assert_eq!(theme.scheme("bg1"), Some(Color::WHITE), "bg1 is light 1");
    }

    /// PowerPoint spells the same shape `p:sp`, with its body in `p:spPr`, its
    /// theme references in `p:style` and its words in `p:txBody` — and the words
    /// are the slide's text, not ink.
    #[test]
    fn a_powerpoint_shape_is_painted_from_its_own_markup() {
        let xml = br#"<p:sp xmlns:p="p" xmlns:a="a">
              <p:spPr>
                <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
                <a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom>
              </p:spPr>
              <p:style>
                <a:fillRef idx="1"><a:schemeClr val="accent1"/></a:fillRef>
                <a:lnRef idx="0"><a:schemeClr val="accent1"/></a:lnRef>
              </p:style>
              <p:txBody><a:bodyPr/><a:p><a:r><a:t>Words</a:t></a:r></a:p></p:txBody>
            </p:sp>"#;
        let tree = paint::parse(xml).expect("xml");
        let picture = render_node(&tree, &theme()).expect("a slide shape with ink is a picture");
        assert_eq!((picture.width_pt, picture.height_pt), (72.0, 36.0));
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        assert_eq!(
            image.get_pixel(72, 66).0,
            [21, 96, 130, 255],
            "the theme's accent below its words"
        );
    }

    /// The words are drawn in the shape, turned with it, and are no picture alone.
    #[test]
    fn a_shape_is_painted_with_its_words() {
        let shape = |paint: &str, words: &str| {
            format!(
                r#"<w:drawing xmlns:w="w" xmlns:a="a" xmlns:wps="wps"><wps:wsp><wps:spPr>
                <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
                <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>{paint}</wps:spPr>
                <wps:txbx><w:txbxContent><w:p><w:pPr><w:jc w:val="right"/></w:pPr><w:r>
                <w:rPr><w:color w:val="FF0000"/><w:sz w:val="40"/></w:rPr>
                <w:t>{words}</w:t></w:r></w:p></w:txbxContent></wps:txbx>
                <wps:bodyPr anchor="b"/></wps:wsp></w:drawing>"#
            )
        };
        let pale = r#"<a:solidFill><a:srgbClr val="F0F0C0"/></a:solidFill>"#;
        let drawn = render(shape(pale, "MM").as_bytes(), &theme()).expect("a picture");
        let image = image::load_from_memory(&drawn.png)
            .expect("a PNG")
            .to_rgba8();
        let red = |left: u32, right: u32| {
            let columns = (left..right).flat_map(|x| (0..72).map(move |y| (x, y)));
            columns
                .filter(|(x, y)| image.get_pixel(*x, *y).0[1] < 128)
                .count()
        };
        assert_eq!(red(0, 40), 0, "nothing on the left");
        assert!(red(72, 144) > 100, "the words on the right");
        assert!(render(shape("", "MM").as_bytes(), &theme()).is_none());
    }

    /// The text a document's styles set words in reaches the words of its shapes.
    #[test]
    fn words_are_set_as_the_document_says() {
        let mut theme = Theme::parse(
            br#"<a:theme xmlns:a="a"><a:clrScheme/><a:fontScheme><a:majorFont>
            <a:latin typeface="Georgia"/></a:majorFont><a:minorFont>
            <a:latin typeface="Verdana"/></a:minorFont></a:fontScheme></a:theme>"#,
        );
        theme.read_styles(
            br#"<w:styles xmlns:w="w"><w:docDefaults><w:rPrDefault><w:rPr>
            <w:rFonts w:asciiTheme="minorHAnsi"/><w:sz w:val="22"/></w:rPr></w:rPrDefault>
            </w:docDefaults><w:style w:type="paragraph" w:default="1"><w:pPr>
            <w:spacing w:after="160" w:line="360"/></w:pPr></w:style></w:styles>"#,
        );
        let content = paint::parse(
            br#"<w:txbxContent xmlns:w="w"><w:p><w:r><w:t>One &amp; two </w:t></w:r><w:r>
            <w:rPr><w:rFonts w:asciiTheme="majorHAnsi"/><w:b/><w:sz w:val="30"/></w:rPr>
            <w:t>three</w:t></w:r></w:p></w:txbxContent>"#,
        )
        .expect("xml");
        let set = &theme.paragraphs(&content, Color::BLACK)[0];
        assert_eq!((set.after, set.line), (8.0, 1.5));
        let runs = set.runs.iter();
        let runs: Vec<_> = runs
            .map(|run| (&*run.text, &*run.family, run.size, run.bold))
            .collect();
        assert_eq!(
            runs,
            [
                ("One & two ", "Verdana", 11.0, false),
                ("three", "Georgia", 15.0, true)
            ]
        );
    }

    /// A horizontal connector states no height at all — PowerPoint writes
    /// `ext cy="0"` for a line that does not rise. The frame is no canvas, so
    /// the box is the stroke: the line is still the ink a reader needs.
    #[test]
    fn a_line_with_no_height_is_still_a_picture() {
        let xml = br#"<p:cxnSp xmlns:p="p" xmlns:a="a"><p:spPr>
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="0"/></a:xfrm>
              <a:prstGeom prst="line"><a:avLst/></a:prstGeom>
              <a:ln w="25400"><a:solidFill><a:srgbClr val="1f4e79"/></a:solidFill></a:ln>
            </p:spPr></p:cxnSp>"#;
        let tree = paint::parse(xml).expect("xml");
        let picture = render_node(&tree, &theme()).expect("a line is a picture");
        // 72 pt long, and the stroke's own 2 pt tall.
        assert_eq!((picture.width_pt, picture.height_pt), (74.0, 2.0));
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        assert_eq!(image.dimensions(), (148, 4));
        assert_eq!(image.get_pixel(74, 2).0, [31, 78, 121, 255], "the line");
    }

    /// One preset painted into a 90 × 50 pt frame, as a slide's shape.
    fn arrow(name: &str) -> image::RgbaImage {
        let xml = format!(
            r##"<p:sp xmlns:p="p" xmlns:a="a"><p:spPr>
                   <a:xfrm><a:off x="0" y="0"/><a:ext cx="1143000" cy="635000"/></a:xfrm>
                   <a:prstGeom prst="{name}"><a:avLst/></a:prstGeom>
                   <a:solidFill><a:srgbClr val="1f4e79"/></a:solidFill>
                   <a:ln><a:noFill/></a:ln>
                 </p:spPr></p:sp>"##
        );
        painted(&xml)
    }

    /// The arrows that bend round: each is the band and the head its outline
    /// states, not a box standing in for it.
    #[test]
    fn the_curved_arrows_draw_their_band_and_their_head() {
        // Every one of them fills its frame at 144 dpi.
        for name in [
            "curvedRightArrow",
            "curvedLeftArrow",
            "curvedUpArrow",
            "curvedDownArrow",
            "uturnArrow",
            "circularArrow",
            "swooshArrow",
        ] {
            let image = arrow(name);
            assert_eq!(image.dimensions(), (180, 100), "{name} is not its frame");
        }

        // The part of the ribbon that turns away is a shade darker than the rest.
        const FOLD: [u8; 4] = [25, 62, 97, 255];

        // A curved right arrow leaves the frame's left edge as a band and puts
        // its head against the right edge, so the left edge has ink and the
        // head's point does too.
        let right = arrow("curvedRightArrow");
        assert_eq!(right.get_pixel(1, 40).0, INK, "the band at the left edge");
        assert!(
            (0..100).any(|y| right.get_pixel(179, y).0 == INK),
            "the head does not reach the right edge"
        );
        // Its left arrow is the same band the other way round.
        let left = arrow("curvedLeftArrow");
        assert_eq!(
            left.get_pixel(178, 40).0,
            FOLD,
            "the band at the right edge"
        );
        assert!(
            (0..100).any(|y| left.get_pixel(0, y).0 == INK),
            "the head does not reach the left edge"
        );

        // The up arrow is a bowl: its arms are inked at the top and the middle
        // between them is empty.
        let up = arrow("curvedUpArrow");
        assert_eq!(up.get_pixel(6, 4).0, FOLD, "the left arm");
        assert_eq!(up.get_pixel(157, 4).0, INK, "the head");
        assert_eq!(up.get_pixel(145, 60).0, INK, "the right arm");
        assert_eq!(up.get_pixel(90, 30).0, WHITE, "the bowl's mouth");
        // And the down arrow is that bowl the other way up.
        let down = arrow("curvedDownArrow");
        assert_eq!(down.get_pixel(6, 95).0, FOLD, "the left arm");
        assert_eq!(down.get_pixel(157, 95).0, INK, "the head");
        assert_eq!(down.get_pixel(145, 40).0, INK, "the right arm");
        assert_eq!(down.get_pixel(90, 70).0, WHITE, "the bowl's mouth");

        // A u-turn is two arms joined at the top, with the head pointing down
        // between them over an empty middle.
        let uturn = arrow("uturnArrow");
        assert_eq!(uturn.get_pixel(10, 50).0, INK, "the left arm");
        assert_eq!(uturn.get_pixel(150, 50).0, INK, "the right arm");
        assert_eq!(uturn.get_pixel(90, 40).0, WHITE, "the middle");

        // A circular arrow is a ring with a gap rather than a disc: the band
        // runs over the top, and the middle of the circle is empty.
        let circular = arrow("circularArrow");
        assert_eq!(circular.get_pixel(90, 6).0, INK, "the band");
        assert_eq!(circular.get_pixel(90, 50).0, WHITE, "the hole");
        assert_eq!(circular.get_pixel(90, 95).0, WHITE, "the gap under it");

        // A swoosh rises from its tail at the bottom left to its head at the
        // top right, so the two corners it names are inked and the middle
        // below the band is not.
        let swoosh = arrow("swooshArrow");
        assert!(
            (0..100).any(|y| swoosh.get_pixel(2, y).0 == INK),
            "the tail"
        );
        assert!(
            (0..100).any(|y| swoosh.get_pixel(176, y).0 == INK),
            "the head"
        );
        assert_eq!(swoosh.get_pixel(140, 95).0, WHITE, "below the band");
    }

    /// A sort's bar is a path of the preset with no fill, so it is a line of
    /// the drawing and takes the shape's line colour. That bar is the only
    /// thing between a sort and a decision, which are otherwise the same
    /// diamond filled the same way.
    #[test]
    fn a_flowchart_sort_draws_its_bar_in_the_line_colour() {
        let flowchart = |name: &str| {
            painted(&format!(
                r##"<p:sp xmlns:p="p" xmlns:a="a"><p:spPr>
                      <a:xfrm><a:off x="0" y="0"/><a:ext cx="1828800" cy="914400"/></a:xfrm>
                      <a:prstGeom prst="{name}"><a:avLst/></a:prstGeom>
                      <a:solidFill><a:srgbClr val="1f4e79"/></a:solidFill>
                      <a:ln><a:solidFill><a:srgbClr val="c00000"/></a:solidFill></a:ln>
                    </p:spPr></p:sp>"##
            ))
        };
        const LINE: [u8; 4] = [192, 0, 0, 255];
        let sort = flowchart("flowChartSort");
        let decision = flowchart("flowChartDecision");
        let (x, y) = (sort.width() / 2, sort.height() / 2);
        assert_eq!(sort.get_pixel(x, y).0, LINE, "the bar across the middle");
        assert_eq!(sort.get_pixel(x, y - 20).0, INK, "the fill above the bar");
        assert_eq!(
            decision.get_pixel(x, y).0,
            INK,
            "a decision has no bar in the middle of its diamond"
        );
    }

    /// A donut is a ring: the inner contour is a hole under the alternate fill
    /// rule, not another disc of fill.
    #[test]
    fn a_ring_leaves_its_hole_empty() {
        let shape = r##"<wps:wsp><wps:spPr>
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="914400"/></a:xfrm>
              <a:prstGeom prst="donut"><a:avLst/></a:prstGeom>
              <a:solidFill><a:srgbClr val="156082"/></a:solidFill>
              <a:ln><a:noFill/></a:ln>
            </wps:spPr></wps:wsp>"##;
        let picture = render(&drawing(shape), &theme()).expect("a donut is a picture");
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        assert_eq!(image.get_pixel(72, 72).0, [255, 255, 255, 255], "the hole");
        assert_eq!(image.get_pixel(72, 8).0, [21, 96, 130, 255], "the ring");
    }

    /// `blockArc`'s angles are guides in 1/60000 of a degree, and the default
    /// is half a ring: the band runs along the top, not a sliver of it.
    #[test]
    fn an_arc_reads_its_angles_as_degrees() {
        let shape = r##"<wps:wsp><wps:spPr>
              <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
              <a:prstGeom prst="blockArc"><a:avLst/></a:prstGeom>
              <a:solidFill><a:srgbClr val="156082"/></a:solidFill>
              <a:ln><a:noFill/></a:ln>
            </wps:spPr></wps:wsp>"##;
        let picture = render(&drawing(shape), &theme()).expect("a block arc is a picture");
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        // The band runs along the top of the frame; a quarter of the way out
        // it is still fill, where a 60° arc would already have ended.
        assert_eq!(image.get_pixel(72, 4).0, [21, 96, 130, 255], "the top");
        assert_eq!(image.get_pixel(41, 9).0, [21, 96, 130, 255], "the band");
        assert_eq!(
            image.get_pixel(72, 60).0,
            [255, 255, 255, 255],
            "the middle"
        );
    }

    /// Units: an `a:off`/`a:ext` is EMU at the top level and path units inside a
    /// group.
    #[test]
    fn a_transform_is_read_in_the_unit_of_its_space() {
        let xfrm = paint::parse(
            br#"<a:xfrm><a:off x="12700" y="25400"/><a:ext cx="914400" cy="457200"/></a:xfrm>"#,
        )
        .expect("xml");
        let top = point_of(xfrm.child("off"), true).expect("an offset");
        assert_eq!(top, (1.0, 2.0));
        let ext = point_of(xfrm.child("ext"), true).expect("an extent");
        assert_eq!(ext, (72.0, 36.0));
    }

    /// The picture a slide's shape paints to.
    fn picture_of(xml: &str) -> Picture {
        let tree = paint::parse(xml.as_bytes()).expect("xml");
        render_node(&tree, &theme()).expect("a picture")
    }

    fn painted(xml: &str) -> image::RgbaImage {
        image::load_from_memory(&picture_of(xml).png)
            .expect("a PNG")
            .to_rgba8()
    }

    const INK: [u8; 4] = [31, 78, 121, 255];
    const WHITE: [u8; 4] = [255, 255, 255, 255];

    /// A horizontal connector, 72 pt long and 2 pt wide, with the arrowheads
    /// the two ends name.
    ///
    /// Its box is its ink: the stroke reaches 1 pt past the line either way and
    /// the widest head reaches 10 pt, so the canvas starts 11 pt left of the
    /// line — 22 px at 144 dpi — and the line runs from x = 22 px to x = 166 px.
    fn connector(head: &str, tail: &str) -> image::RgbaImage {
        let xml = format!(
            r##"<p:cxnSp xmlns:p="p" xmlns:a="a"><p:spPr>
                   <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="0"/></a:xfrm>
                   <a:prstGeom prst="line"><a:avLst/></a:prstGeom>
                   <a:ln w="25400"><a:solidFill><a:srgbClr val="1f4e79"/></a:solidFill>
                     {head}{tail}</a:ln>
                 </p:spPr></p:cxnSp>"##
        );
        painted(&xml)
    }

    /// A `a:gradFill` is the ramp it states, measured across the shape: red at
    /// the left, blue at the right, the mix between them — and the same colour
    /// all the way down each column, because the ramp is linear.
    #[test]
    fn a_gradient_fill_ramps_across_the_shape() {
        let image = painted(
            r##"<p:sp xmlns:p="p" xmlns:a="a"><p:spPr>
                  <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
                  <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
                  <a:gradFill><a:gsLst>
                    <a:gs pos="0"><a:srgbClr val="ff0000"/></a:gs>
                    <a:gs pos="100000"><a:srgbClr val="0000ff"/></a:gs>
                  </a:gsLst><a:lin ang="0" scaled="1"/></a:gradFill>
                  <a:ln><a:noFill/></a:ln>
                </p:spPr></p:sp>"##,
        );
        assert_eq!(image.dimensions(), (144, 72));
        let start = image.get_pixel(2, 36).0;
        let end = image.get_pixel(141, 36).0;
        let middle = image.get_pixel(72, 36).0;
        assert!(
            start[0] > 230 && start[2] < 25,
            "the ramp starts red: {start:?}"
        );
        assert!(end[2] > 230 && end[0] < 25, "the ramp ends blue: {end:?}");
        assert!(
            (i32::from(middle[0]) - 127).abs() < 8 && (i32::from(middle[2]) - 127).abs() < 8,
            "the middle is halfway between the two stops: {middle:?}"
        );
        assert_eq!(
            image.get_pixel(30, 8).0,
            image.get_pixel(30, 64).0,
            "a linear ramp is the same colour down a column"
        );
    }

    /// `a:lin@scaled` takes the angle in the shape's own proportions: 45° runs
    /// corner to corner on a wide box, where the true 45° of `scaled="0"` is a
    /// shallower ramp that reaches the corner only later.
    #[test]
    fn a_scaled_ramp_takes_its_angle_in_the_shapes_proportions() {
        let ramp = |scaled: &str| {
            painted(&format!(
                r##"<p:sp xmlns:p="p" xmlns:a="a"><p:spPr>
                       <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
                       <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
                       <a:gradFill><a:gsLst>
                         <a:gs pos="0"><a:srgbClr val="000000"/></a:gs>
                         <a:gs pos="100000"><a:srgbClr val="ffffff"/></a:gs>
                       </a:gsLst><a:lin ang="2700000" scaled="{scaled}"/></a:gradFill>
                       <a:ln><a:noFill/></a:ln>
                     </p:spPr></p:sp>"##
            ))
        };
        // Half way down the left edge: a quarter of the way along a ramp that
        // runs corner to corner, a sixth of the way along a true 45° one.
        let scaled = ramp("1").get_pixel(1, 36).0[0];
        let true_angle = ramp("0").get_pixel(1, 36).0[0];
        assert!(
            (55..=70).contains(&scaled),
            "the corner-to-corner ramp is a quarter along: {scaled}"
        );
        assert!(
            (35..=48).contains(&true_angle),
            "the true 45° ramp is a sixth along: {true_angle}"
        );
    }

    /// A stop carries its own opacity, so a shape can fade out where the ramp
    /// says: the end stop here is fully transparent and the fill there is the
    /// surface underneath.
    #[test]
    fn a_gradient_stop_fades_the_shape_out() {
        let image = painted(
            r##"<p:sp xmlns:p="p" xmlns:a="a"><p:spPr>
                  <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
                  <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
                  <a:gradFill><a:gsLst>
                    <a:gs pos="0"><a:srgbClr val="ff0000"><a:alpha val="100000"/></a:srgbClr></a:gs>
                    <a:gs pos="100000"><a:srgbClr val="0000ff"><a:alpha val="0"/></a:srgbClr></a:gs>
                  </a:gsLst><a:lin ang="0"/></a:gradFill>
                  <a:ln><a:noFill/></a:ln>
                </p:spPr></p:sp>"##,
        );
        assert!(
            image.get_pixel(2, 36).0[0] > 240,
            "the opaque end is red: {:?}",
            image.get_pixel(2, 36).0
        );
        let faded = image.get_pixel(143, 36).0;
        assert!(
            faded.iter().all(|channel| *channel > 225),
            "the transparent end is the white surface: {faded:?}"
        );
    }

    /// A path gradient (`a:path path="circle"`) runs out from the middle of the
    /// shape to its edges, so on a wide box it is an ellipse that follows the
    /// frame rather than a circle inside it.
    #[test]
    fn a_path_gradient_runs_out_from_the_middle() {
        let image = painted(
            r##"<p:sp xmlns:p="p" xmlns:a="a"><p:spPr>
                  <a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>
                  <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
                  <a:gradFill><a:gsLst>
                    <a:gs pos="0"><a:srgbClr val="ff0000"/></a:gs>
                    <a:gs pos="100000"><a:srgbClr val="0000ff"/></a:gs>
                  </a:gsLst><a:path path="circle"><a:fillToRect l="50000" t="50000" r="50000" b="50000"/></a:path></a:gradFill>
                  <a:ln><a:noFill/></a:ln>
                </p:spPr></p:sp>"##,
        );
        let middle = image.get_pixel(72, 36).0;
        assert!(
            middle[0] > 240 && middle[2] < 15,
            "red at the middle: {middle:?}"
        );
        let side = image.get_pixel(140, 36).0;
        let top = image.get_pixel(72, 3).0;
        assert!(
            side[2] > 200 && side[0] < 45,
            "blue at the right edge: {side:?}"
        );
        assert!(
            top[2] > 200,
            "and blue at the top edge, because the radius is the box's: {top:?}"
        );
    }

    /// A soft shadow is the shape's silhouette, moved by `dist` along `dir` and
    /// laid down under it at the alpha it states.
    #[test]
    fn a_shadow_lands_below_and_beside_the_shape() {
        let picture = picture_of(
            r##"<p:sp xmlns:p="p" xmlns:a="a"><p:spPr>
                  <a:xfrm><a:off x="0" y="0"/><a:ext cx="457200" cy="228600"/></a:xfrm>
                  <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
                  <a:solidFill><a:srgbClr val="ff0000"/></a:solidFill>
                  <a:ln><a:noFill/></a:ln>
                  <a:effectLst><a:outerShdw blurRad="0" dist="254000" dir="2700000" rotWithShape="0">
                    <a:srgbClr val="808080"><a:alpha val="50000"/></a:srgbClr>
                  </a:outerShdw></a:effectLst>
                </p:spPr></p:sp>"##,
        );
        // 36 × 18 pt of shape, and 20 pt of shadow at 45°: the box is the ink,
        // so it is both wider and taller than the shape.
        assert!(
            picture.width_pt > 40.0 && picture.height_pt > 25.0,
            "the canvas is the ink: {} × {}",
            picture.width_pt,
            picture.height_pt
        );
        let image = image::load_from_memory(&picture.png)
            .expect("a PNG")
            .to_rgba8();
        assert_eq!(
            image.get_pixel(36, 18).0,
            [255, 0, 0, 255],
            "the shape is over its own shadow"
        );
        let shade = image.get_pixel(90, 50).0;
        assert!(
            shade[0].abs_diff(shade[1]) < 4 && shade[1].abs_diff(shade[2]) < 4,
            "the shadow is the grey it states, not the fill: {shade:?}"
        );
        assert!(
            (180..=205).contains(&shade[0]),
            "half of #808080 over white is the shadow: {shade:?}"
        );
    }

    /// The bottom-right corner of the red box a shadow test paints.
    fn red_corner(image: &image::RgbaImage) -> (u32, u32) {
        let mut corner = (0, 0);
        for (x, y, pixel) in image.enumerate_pixels() {
            if pixel.0 == [255, 0, 0, 255] {
                corner.0 = corner.0.max(x);
                corner.1 = corner.1.max(y);
            }
        }
        corner
    }

    /// `blurRad` softens the shadow's edge: a blurred one reaches past the
    /// silhouette it is cut from, where a hard one stops at it.
    #[test]
    fn a_blurred_shadow_reaches_past_the_silhouette() {
        let shadow = |blur: &str| {
            painted(&format!(
                r##"<p:sp xmlns:p="p" xmlns:a="a"><p:spPr>
                       <a:xfrm><a:off x="0" y="0"/><a:ext cx="457200" cy="228600"/></a:xfrm>
                       <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
                       <a:solidFill><a:srgbClr val="ff0000"/></a:solidFill>
                       <a:ln><a:noFill/></a:ln>
                       <a:effectLst><a:outerShdw blurRad="{blur}" dist="254000" dir="2700000" rotWithShape="0">
                         <a:srgbClr val="000000"><a:alpha val="50000"/></a:srgbClr>
                       </a:outerShdw></a:effectLst>
                     </p:spPr></p:sp>"##
            ))
        };
        let hard = shadow("0");
        let soft = shadow("254000");
        // The shadow is 20 pt at 45° from the shape, so its far corner is 28 px
        // down and right of the box'. A hard shadow covers that corner exactly;
        // a blurred one only half covers it, so it is lighter there.
        let corner = |image: &image::RgbaImage| {
            let (right, bottom) = red_corner(image);
            image.get_pixel(right + 28, bottom + 28).0
        };
        let hard_corner = corner(&hard)[0];
        assert!(
            hard_corner < 150,
            "a hard shadow is as opaque at its edge as inside: {hard_corner}"
        );
        let soft_corner = corner(&soft)[0];
        assert!(
            soft_corner > hard_corner + 15,
            "a blurred shadow falls off at its edge: {soft_corner} against {hard_corner}"
        );
        assert!(
            soft_corner < 250,
            "and still puts ink past the silhouette: {soft_corner}"
        );
    }

    /// A connector's arrowheads, each cut as its own shape: the triangle filled
    /// to its base, the stealth notched back into it, the diamond reaching
    /// behind the tip, the oval round at both ends, and the open one two
    /// strokes rather than a fill.
    #[test]
    fn an_arrowhead_is_drawn_as_the_kind_it_states() {
        // The tail's tip is at x = 166 px and its base 10 pt — 20 px — back.
        let triangle = connector("", r#"<a:tailEnd type="triangle" w="lg" len="lg"/>"#);
        let cy = triangle.height() / 2;
        assert_eq!(triangle.get_pixel(164, cy).0, INK, "the tip");
        assert_eq!(triangle.get_pixel(150, cy).0, INK, "the body");
        assert_eq!(triangle.get_pixel(150, cy - 14).0, WHITE, "outside it");

        let stealth = connector("", r#"<a:tailEnd type="stealth" w="lg" len="lg"/>"#);
        let cy = stealth.height() / 2;
        assert_eq!(stealth.get_pixel(160, cy).0, INK, "inside the V");
        assert_eq!(
            stealth.get_pixel(151, cy).0,
            WHITE,
            "the notch cut back toward the tip, and the stroke stopped at the base"
        );

        let diamond = connector("", r#"<a:tailEnd type="diamond" w="lg" len="lg"/>"#);
        let cy = diamond.height() / 2;
        assert_eq!(diamond.get_pixel(164, cy).0, INK, "the tip");
        assert_eq!(diamond.get_pixel(150, cy - 1).0, INK, "the waist");
        assert_eq!(
            diamond.get_pixel(150, cy - 6).0,
            WHITE,
            "narrower than the triangle would be there"
        );

        let oval = connector("", r#"<a:tailEnd type="oval" w="lg" len="lg"/>"#);
        let cy = oval.height() / 2;
        assert_eq!(oval.get_pixel(164, cy).0, INK, "the tip");
        assert_eq!(oval.get_pixel(156, cy - 9).0, INK, "its round middle");
        assert_eq!(
            oval.get_pixel(147, cy - 9).0,
            WHITE,
            "and round again at its back, where the triangle is still wide"
        );

        let open = connector("", r#"<a:tailEnd type="arrow" w="lg" len="lg"/>"#);
        let cy = open.height() / 2;
        assert_eq!(
            open.get_pixel(160, cy).0,
            WHITE,
            "the open arrow is two strokes, so the axis behind the tip is empty"
        );
        assert_eq!(open.get_pixel(156, cy - 5).0, INK, "along one stroke");
    }

    /// A head at the start of a line points the other way: out of the line at
    /// its first point, not back along it.
    #[test]
    fn an_arrowhead_on_the_start_of_a_line_points_out_of_it() {
        let image = connector(r#"<a:headEnd type="triangle" w="lg" len="lg"/>"#, "");
        let cy = image.height() / 2;
        // The line starts at x = 22 px: the tip is there and the base 20 px on,
        // inside the line.
        assert_eq!(image.get_pixel(24, cy).0, INK, "the tip at the start");
        assert_eq!(image.get_pixel(36, cy - 5).0, INK, "the body behind it");
        assert_eq!(
            image.get_pixel(36, cy - 14).0,
            WHITE,
            "and beyond its edge there is nothing"
        );
        assert_eq!(
            image.get_pixel(16, cy).0,
            WHITE,
            "nor past the line's own start, where the head would point the wrong way"
        );
    }
}
