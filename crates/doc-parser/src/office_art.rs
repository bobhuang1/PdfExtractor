//! The drawings Word keeps as OfficeArt shape records.
//!
//! An autoshape, a group of lines or a WordArt has no picture behind it: Word
//! paints it from its shape's properties. They are the properties VML writes as
//! attributes, so a drawing is written as VML here and painted by the renderer
//! that draws a DOCX's own ([`pdfextractor_drawingml::vml`]).
//!
//! A drawing that floats is not beside its text at all. Its character is found in
//! `PlcfSpaMom`, which gives the shape's id and its box, and the shape is in the
//! table stream's drawing records; a floating picture there names its bytes by an
//! index into the document's blip store.
//!
//! A shape names its outline by the number VML knows it by too, or states one of its
//! own as points and the segments between them. A drawing with nothing in it that is
//! understood stays a picture without an image.

use std::collections::HashMap;
use std::fmt::Write;

use pdfextractor_drawingml::vml;

use crate::text_boxes::TextBoxes;
use crate::word::{le16, le32};

/// Most shapes one drawing may hold, and how deep its groups may nest. Every
/// shape can cover the whole canvas, so the count bounds the work of painting.
const MAX_SHAPES: usize = 500;
const MAX_DEPTH: usize = 16;
/// Longest WordArt that is drawn, in characters.
const MAX_WORDART: usize = 500;
/// Word's largest page side, in points: a wider drawing is a false size.
const MAX_SIDE_PT: f64 = 1584.0;

const EMU_PER_POINT: f64 = 12_700.0;

const DGG_CONTAINER: u16 = 0xF000;
const BSTORE_CONTAINER: u16 = 0xF001;
const DG_CONTAINER: u16 = 0xF002;
const SPGR_CONTAINER: u16 = 0xF003;
const SP_CONTAINER: u16 = 0xF004;
const BSE: u16 = 0xF007;
const FSPGR: u16 = 0xF009;
const FSP: u16 = 0xF00A;
const FOPT: u16 = 0xF00B;
const CHILD_ANCHOR: u16 = 0xF00F;
const TERTIARY_FOPT: u16 = 0xF122;

/// The arrays of a shape's own outline: its points, and how they are joined.
const VERTICES: u16 = 0x0145;
const SEGMENTS: u16 = 0x0146;
/// Every property that is an array.
const ARRAYS: [u16; 11] = [
    VERTICES, SEGMENTS, 0x0151, 0x0152, 0x0155, 0x0156, 0x0157, 0x0197, 0x01CF, 0x0383, 0x03A0,
];
/// Most points an outline of the shape's own may have.
const MAX_VERTICES: usize = 20_000;

/// `msosptTextBox`.
const TEXT_BOX: u16 = 202;

/// One record: its header's fields and its body.
struct Record<'a> {
    instance: u16,
    kind: u16,
    body: &'a [u8],
}

/// The records laid end to end in `data`, stopping at the first that is not one.
fn records(data: &[u8]) -> impl Iterator<Item = Record<'_>> {
    let mut at = 0usize;
    std::iter::from_fn(move || {
        let head = le16(data, at)?;
        let kind = le16(data, at + 2)?;
        let length = le32(data, at + 4)? as usize;
        if !(0xF000..=0xF200).contains(&kind) {
            return None;
        }
        let start = at + 8;
        let body = data.get(start..start.checked_add(length)?)?;
        at = start + length;
        Some(Record {
            instance: head >> 4,
            kind,
            body,
        })
    })
}

/// A left, top, right, bottom box.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Edges([i32; 4]);

impl Edges {
    fn read(body: &[u8]) -> Option<Edges> {
        let at = |index: usize| le32(body, index * 4).map(|value| value as i32);
        Some(Edges([at(0)?, at(1)?, at(2)?, at(3)?]))
    }

    fn width(self) -> i64 {
        i64::from(self.0[2]) - i64::from(self.0[0])
    }

    fn height(self) -> i64 {
        i64::from(self.0[3]) - i64::from(self.0[1])
    }
}

/// One shape, or a group of them.
#[derive(Debug, Clone, Default)]
struct Shape {
    id: u32,
    kind: u16,
    flip_h: bool,
    flip_v: bool,
    /// The simple properties by their number, and the WordArt string.
    properties: HashMap<u16, u32>,
    wordart: Option<String>,
    /// The family a WordArt's letters are.
    font: Option<String>,
    /// The arrays an outline of the shape's own is stated in.
    arrays: HashMap<u16, Vec<u8>>,
    /// Where a child sits, in its group's coordinates.
    anchor: Option<Edges>,
    /// A group's own coordinates.
    space: Option<Edges>,
    children: Vec<Shape>,
}

impl Shape {
    /// The shape an `OfficeArtSpContainer` holds.
    fn read(container: &[u8]) -> Shape {
        let mut shape = Shape::default();
        for record in records(container) {
            match record.kind {
                FSPGR => shape.space = Edges::read(record.body),
                FSP => {
                    shape.kind = record.instance;
                    shape.id = le32(record.body, 0).unwrap_or(0);
                    let flags = le32(record.body, 4).unwrap_or(0);
                    shape.flip_h = flags & 0x40 != 0;
                    shape.flip_v = flags & 0x80 != 0;
                }
                FOPT | TERTIARY_FOPT => {
                    shape.read_properties(record.body, record.instance as usize)
                }
                CHILD_ANCHOR => shape.anchor = Edges::read(record.body),
                _ => {}
            }
        }
        shape
    }

    /// A property table: `count` six-byte entries, then the complex values in the
    /// order their entries stand.
    fn read_properties(&mut self, body: &[u8], count: usize) {
        let mut complex = count * 6;
        for index in 0..count {
            let (Some(head), Some(value)) = (le16(body, index * 6), le32(body, index * 6 + 2))
            else {
                return;
            };
            let id = head & 0x3FFF;
            if head & 0x8000 == 0 {
                self.properties.insert(id, value);
                continue;
            }
            let mut length = value as usize;
            // Some writers leave an array's six-byte header out of its length.
            if ARRAYS.contains(&id) && length > 0 {
                let size = array(body.get(complex..).unwrap_or_default());
                if size.is_some_and(|(count, size, _)| count * size == length) {
                    length += 6;
                }
            }
            let end = complex.saturating_add(length);
            if [VERTICES, SEGMENTS].contains(&id) {
                let value = body.get(complex..end).unwrap_or_default();
                self.arrays.insert(id, value.to_vec());
            }
            // `gtextUNICODE` and `gtextFont`: a WordArt's words, and their family.
            if matches!(id, 0x00C0 | 0x00C5) {
                let units: Vec<u16> = body
                    .get(complex..end)
                    .unwrap_or_default()
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|pair| u16::from_le_bytes(*pair))
                    .take_while(|unit| *unit != 0)
                    .take(MAX_WORDART)
                    .collect();
                let value = Some(String::from_utf16_lossy(&units));
                match id {
                    0x00C0 => self.wordart = value,
                    _ => self.font = value,
                }
            }
            complex = end;
        }
    }

    /// One bit of a boolean property: its value sits in the low half, and the same
    /// bit of the high half says whether the shape states it.
    fn stated(&self, group: u16, bit: u32) -> Option<bool> {
        let value = self.properties.get(&group)?;
        (value >> (16 + bit) & 1 == 1).then_some(value >> bit & 1 == 1)
    }

    fn flag(&self, group: u16, bit: u32, default: bool) -> bool {
        self.stated(group, bit).unwrap_or(default)
    }

    /// An `OfficeArtCOLORREF` as `#rrggbb`. One that names a scheme or a system
    /// colour is not a colour the file states.
    fn color(&self, id: u16) -> Option<[u8; 3]> {
        let [r, g, b, scheme] = self.properties.get(&id)?.to_le_bytes();
        (scheme == 0).then_some([r, g, b])
    }

    /// How many shapes the drawing holds.
    fn count(&self) -> usize {
        1 + self.children.iter().map(Shape::count).sum::<usize>()
    }

    /// The blip store entry the shape's picture is, counted from one.
    fn blip(&self) -> Option<u32> {
        self.properties
            .get(&0x0104)
            .copied()
            .filter(|index| *index > 0)
            .or_else(|| self.children.iter().find_map(Shape::blip))
    }

    /// The shape's own number, and those of the shapes in it.
    fn ids(&self) -> Vec<u32> {
        let inner = self.children.iter().flat_map(Shape::ids);
        std::iter::once(self.id).chain(inner).collect()
    }

    /// The shape as VML, in `edges` of the unit `unit`, with its words in it.
    fn write(&self, edges: [f64; 4], unit: &str, words: &TextBoxes, out: &mut String) {
        // `fHidden`.
        if self.flag(0x03BF, 1, false) {
            return;
        }
        let [mut left, mut top, mut right, mut bottom] = edges;
        // `rotation`, in 65,536ths of a degree.
        let angle = self.properties.get(&0x0004).copied().unwrap_or(0) as i32;
        let rotation = f64::from(angle) / 65_536.0;
        // The box of a shape nearer to its side than to its foot is the one it fills
        // turned; VML states the one it fills upright.
        if matches!(rotation.rem_euclid(180.0), 45.0..135.0) {
            let (x, y) = ((left + right) / 2.0, (top + bottom) / 2.0);
            let (half_width, half_height) = ((bottom - top) / 2.0, (right - left) / 2.0);
            (left, right) = (x - half_width, x + half_width);
            (top, bottom) = (y - half_height, y + half_height);
        }
        let flip = match (self.flip_h, self.flip_v) {
            (false, false) => "",
            (true, false) => ";flip:x",
            (false, true) => ";flip:y",
            (true, true) => ";flip:xy",
        };
        let anchor = match self.properties.get(&0x0087) {
            Some(1 | 4) => "middle",
            Some(2 | 5) => "bottom",
            _ => "top",
        };
        let wrap = match self.properties.get(&0x0085) {
            Some(2) => "none",
            _ => "square",
        };
        let style = format!(
            "left:{left}{unit};top:{top}{unit};width:{}{unit};height:{}{unit};\
             rotation:{rotation}{flip};v-text-anchor:{anchor};mso-wrap-style:{wrap}",
            right - left,
            bottom - top
        );
        if let Some(space) = self.space {
            if space.width() <= 0 || space.height() <= 0 {
                return;
            }
            let _ = write!(
                out,
                "<v:group style=\"{style}\" coordorigin=\"{},{}\" coordsize=\"{},{}\">",
                space.0[0],
                space.0[1],
                space.width(),
                space.height()
            );
            for child in &self.children {
                if let Some(Edges(edges)) = child.anchor {
                    child.write(edges.map(f64::from), "", words, out);
                }
            }
            out.push_str("</v:group>");
            return;
        }
        let (name, outline) = match self.kind {
            // Its type says how it is bent.
            136..=175 if self.wordart.is_some() => ("shape", self.numbered()),
            _ if self.wordart.is_some() => ("shape", String::new()),
            TEXT_BOX => ("rect", String::new()),
            2 => {
                // The corner is stated in 21,600ths of the shorter side.
                let corner = self.properties.get(&0x0147).copied().unwrap_or(3_600);
                let share = f64::from(corner.min(10_800)) / 21_600.0;
                ("roundrect", format!(" arcsize=\"{share}\""))
            }
            // A straight line is a type VML has an element for, not a path.
            20 | 32 => (
                "shape",
                " coordsize=\"21600,21600\" path=\"m,l21600,21600e\"".into(),
            ),
            _ if self.arrays.contains_key(&VERTICES) => match self.outline() {
                Some(outline) => ("shape", outline),
                None => return,
            },
            _ => ("shape", self.numbered()),
        };
        let _ = write!(out, "<v:{name} style=\"{style}\"{outline}{}>", self.paint());
        if let Some(words) = &self.wordart {
            let _ = write!(
                out,
                "<v:textpath on=\"t\" fitshape=\"t\" string=\"{}\" \
                 style=\"font-family:{};font-weight:{};font-style:{}\"/>",
                escape(words),
                escape(self.font.as_deref().unwrap_or("Arial Black")).replace(';', " "),
                if self.flag(0x00FF, 5, false) {
                    "bold"
                } else {
                    "normal"
                },
                if self.flag(0x00FF, 4, false) {
                    "italic"
                } else {
                    "normal"
                },
            );
        }
        if let Some(text) = words.get(&self.id) {
            let side = |id: u16, default: u32| {
                let stated = self.properties.get(&id).copied().unwrap_or(default);
                f64::from(stated as i32) / EMU_PER_POINT
            };
            let flow = match self.properties.get(&0x0088) {
                Some(1 | 3 | 5) => "layout-flow:vertical",
                Some(2) => "layout-flow:vertical;mso-layout-flow-alt:bottom-to-top",
                _ => "",
            };
            let _ = write!(
                out,
                "<v:textbox style=\"{flow}\" inset=\"{}pt,{}pt,{}pt,{}pt\">{}</v:textbox>",
                side(0x0081, 91_440),
                side(0x0082, 45_720),
                side(0x0083, 91_440),
                side(0x0084, 45_720),
                text.markup
            );
        }
        let head = |id| match self.properties.get(&id) {
            Some(1) => "block",
            Some(2) => "classic",
            Some(3) => "diamond",
            Some(4) => "oval",
            Some(5) => "open",
            _ => "none",
        };
        let _ = write!(
            out,
            "<v:stroke startarrow=\"{}\" endarrow=\"{}\"/></v:{name}>",
            head(0x01D0),
            head(0x01D1)
        );
    }

    /// The shape's type and where its handles are.
    fn numbered(&self) -> String {
        let handles: Vec<String> = (0x0147..=0x014E)
            .map(|id| match self.properties.get(&id) {
                Some(value) => (*value as i32).to_string(),
                None => String::new(),
            })
            .collect();
        format!(
            " type=\"#_x0000_t{}\" adj=\"{}\"",
            self.kind,
            handles.join(",")
        )
    }

    /// The outline a shape states itself, as VML's `path` and the space and formulas
    /// it is written in.
    fn outline(&self) -> Option<String> {
        let geo = |id: u16, default: i32| {
            let value = self.properties.get(&id);
            value.map_or(default, |value| *value as i32)
        };
        let (left, top) = (geo(0x0140, 0), geo(0x0141, 0));
        let width = i64::from(geo(0x0142, 21_600)) - i64::from(left);
        let height = i64::from(geo(0x0143, 21_600)) - i64::from(top);
        if width <= 0 || height <= 0 {
            return None;
        }

        let (count, size, data) = array(self.arrays.get(&VERTICES)?)?;
        if count > MAX_VERTICES {
            return None;
        }
        // Four bytes a point, or eight.
        let coordinate = |raw: &[u8]| match raw.len() {
            2 => le16(raw, 0).map(|value| i32::from(value as i16)),
            _ => le32(raw, 0).map(|value| value as i32),
        };
        let mut placed: Vec<String> = Vec::with_capacity(count);
        for point in data.chunks_exact(size.max(1)).take(count) {
            let (x, y) = point.split_at_checked(size / 2)?;
            let (x, y) = (coordinate(x)?, coordinate(y)?);
            // A point Word could not work out is written as the least number there is.
            // It stays, as the point before it, so the segments still count right.
            placed.push(match placed.last() {
                Some(before) if x.min(y) < i32::MIN + 0x10000 => before.clone(),
                _ => format!("{x},{y}"),
            });
        }
        let mut points = placed.into_iter();
        let mut path = String::new();
        let mut run = |command: &str, points: Vec<String>| {
            path.push_str(command);
            path.push_str(&points.join(","));
        };
        match self.arrays.get(&SEGMENTS).and_then(|raw| array(raw)) {
            // Points with nothing said of them are a polygon.
            None => {
                run("m", points.collect());
                run("xe", Vec::new());
            }
            Some((count, _, segments)) => {
                for index in 0..count.min(MAX_VERTICES) {
                    let Some(segment) = le16(segments, index * 2) else {
                        break;
                    };
                    let many = usize::from(segment & 0x1FFF);
                    // The low byte of an escape counts its points.
                    let escaped = usize::from(segment & 0xFF);
                    let (command, taken) = match segment >> 13 {
                        0 => ("l", many.max(1)),
                        1 => ("c", many.max(1) * 3),
                        2 => ("m", 1),
                        3 => ("x", 0),
                        4 => ("e", 0),
                        5 => match segment >> 8 & 0x1F {
                            1 => ("ae", escaped),
                            2 => ("al", escaped),
                            3 => ("at", escaped),
                            4 => ("ar", escaped),
                            5 => ("wa", escaped),
                            6 => ("wr", escaped),
                            7 => ("qx", escaped),
                            8 => ("qy", escaped),
                            9 => ("qb", escaped),
                            10 => ("nf", 0),
                            11 => ("ns", 0),
                            _ => continue,
                        },
                        _ => continue,
                    };
                    run(command, points.by_ref().take(taken).collect());
                }
            }
        }

        // An outline that never closes is a line, unless the shape says it is filled.
        let open = !path.contains('x') && self.stated(0x01BF, 4).is_none();
        let filled = if open { " filled=\"f\"" } else { "" };
        Some(format!(
            "{filled} coordorigin=\"{left},{top}\" coordsize=\"{width},{height}\" \
             path=\"{path}\""
        ))
    }

    /// The fill and line attributes. What the shape does not state is its type's to
    /// say; the format's defaults are a white fill and a black line three quarters of
    /// a point wide.
    fn paint(&self) -> String {
        let hex = |[r, g, b]: [u8; 3]| format!("#{r:02x}{g:02x}{b:02x}");
        let mut out = String::new();
        for (name, group, bit) in [("filled", 0x01BF, 4), ("stroked", 0x01FF, 3)] {
            if let Some(value) = self.stated(group, bit) {
                let _ = write!(out, " {name}=\"{}\"", if value { "t" } else { "f" });
            }
        }
        let line = self.color(0x01C0).unwrap_or([0; 3]);
        let mut fill = self.color(0x0181).unwrap_or([255; 3]);
        if self.wordart.is_some() {
            // Letters are drawn in one colour: a shaded fill is its two colours'
            // mean, and white letters are the line that outlines them.
            let shaded = matches!(self.properties.get(&0x0180), Some(4..=8));
            if shaded {
                let back = self.color(0x0183).unwrap_or([255; 3]);
                for (channel, other) in fill.iter_mut().zip(back) {
                    *channel = ((u16::from(*channel) + u16::from(other)) / 2) as u8;
                }
            }
            if self.flag(0x01FF, 3, true) && fill == [255; 3] {
                fill = line;
            }
        }
        let width = self.properties.get(&0x01CB).copied().unwrap_or(9_525);
        let _ = write!(
            out,
            " fillcolor=\"{}\" strokecolor=\"{}\" strokeweight=\"{}pt\"",
            hex(fill),
            hex(line),
            f64::from(width) / EMU_PER_POINT
        );
        out
    }

    /// The drawing painted into a PNG, `width` by `height` points.
    fn paint_png(&self, (width, height): (f64, f64), words: &TextBoxes) -> Option<Vec<u8>> {
        // A text box whose words were not found would be an empty frame. A horizontal rule (`fHorizRule`) is a paragraph's line.
        if self.kind == TEXT_BOX && !words.contains_key(&self.id) || self.flag(0x03BF, 11, false) {
            return None;
        }
        if !(width > 0.0 && height > 0.0 && width <= MAX_SIDE_PT && height <= MAX_SIDE_PT) {
            return None;
        }
        if self.count() > MAX_SHAPES {
            return None;
        }
        let mut markup = String::from("<w:pict xmlns:w=\"w\" xmlns:v=\"v\">");
        self.write([0.0, 0.0, width, height], "pt", words, &mut markup);
        markup.push_str("</w:pict>");
        vml::render(markup.as_bytes()).map(|picture| picture.png)
    }
}

/// An array: how many elements it has, the bytes of each, and the elements.
fn array(raw: &[u8]) -> Option<(usize, usize, &[u8])> {
    // A point of two short numbers is written as this size.
    let size = match le16(raw, 4)? {
        0xFFF0 => 4,
        size => usize::from(size),
    };
    Some((usize::from(le16(raw, 0)?), size, raw.get(6..)?))
}

/// `words` as an attribute's value. A control character is not XML at all.
pub(crate) fn escape(words: &str) -> String {
    let mut out = String::with_capacity(words.len());
    for c in words.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '"' => out.push_str("&quot;"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// The shapes in `data`, the groups with their children in them.
fn shapes(data: &[u8], depth: usize) -> Vec<Shape> {
    let mut found = Vec::new();
    for record in records(data) {
        match record.kind {
            SP_CONTAINER => found.push(Shape::read(record.body)),
            SPGR_CONTAINER if depth < MAX_DEPTH => {
                // A group's first shape is the group itself.
                let mut members = shapes(record.body, depth + 1).into_iter();
                if let Some(mut group) = members.next() {
                    group.children = members.collect();
                    found.push(group);
                }
            }
            _ => {}
        }
    }
    found
}

/// What the inline shape at a `PICF` is, when it holds no picture.
#[derive(Debug, PartialEq)]
pub(crate) enum Inline {
    /// The place Word keeps in the line for a drawing that floats beside it.
    Placeholder,
    /// A drawing, painted into a PNG.
    Drawn(Vec<u8>),
    /// Nothing this can draw.
    Unknown,
}

/// The inline shape whose `PICF`, with the records after it, is `picf`.
pub(crate) fn inline(picf: &[u8]) -> Inline {
    let start = le16(picf, 4).unwrap_or(0) as usize;
    let Some(shape) = picf
        .get(start..)
        .and_then(|data| shapes(data, 0).into_iter().next())
    else {
        return Inline::Unknown;
    };
    // `fPseudoInline`.
    if shape.flag(0x053F, 0, false) {
        return Inline::Placeholder;
    }
    // The goal size in twips, scaled in thousandths.
    let side = |goal, scale| {
        let goal = f64::from(le16(picf, goal).unwrap_or(0) as i16);
        goal / 20.0 * f64::from(le16(picf, scale).unwrap_or(0)) / 1000.0
    };
    match shape.paint_png((side(28, 32), side(30, 34)), &TextBoxes::new()) {
        Some(png) => Inline::Drawn(png),
        None => Inline::Unknown,
    }
}

/// What a floating drawing is.
#[derive(Debug, PartialEq)]
pub(crate) enum Floating {
    Drawn(Vec<u8>),
    /// A picture: where its blip starts in the `WordDocument` stream.
    Blip(u32),
}

/// The floating drawings of the body, or of the headers and footers.
#[derive(Debug, Default)]
pub(crate) struct Drawings {
    /// The shape each character position shows, and its size in points.
    anchors: HashMap<u32, (u32, (f64, f64))>,
    shapes: HashMap<u32, Shape>,
    /// Where each picture of the blip store starts, when it is stored outside it.
    blips: Vec<Option<u32>>,
    /// The words each shape shows.
    pub(crate) words: TextBoxes,
}

impl Drawings {
    /// Read `PlcfSpaMom` or `PlcfSpaHdr`, and its drawing in the records of both
    /// (`OfficeArtContent`).
    pub(crate) fn read(anchors: &[u8], content: &[u8], header: bool) -> Drawings {
        let mut drawings = Drawings::default();
        // Character positions, one more than there are 26-byte `Spa` records.
        let count = anchors.len().saturating_sub(4) / 30;
        for index in 0..count {
            let spa = (count + 1) * 4 + index * 26;
            let (Some(cp), Some(id), Some(edges)) = (
                le32(anchors, index * 4),
                le32(anchors, spa),
                anchors.get(spa + 4..).and_then(Edges::read),
            ) else {
                break;
            };
            let size = (edges.width() as f64 / 20.0, edges.height() as f64 / 20.0);
            drawings.anchors.insert(cp, (id, size));
        }
        if drawings.anchors.is_empty() {
            return drawings;
        }

        let Some(group) = records(content).next() else {
            return drawings;
        };
        if group.kind != DGG_CONTAINER {
            return drawings;
        }
        for store in records(group.body).filter(|record| record.kind == BSTORE_CONTAINER) {
            drawings.blips = records(store.body)
                .map(|entry| {
                    let at = le32(entry.body, 28)?;
                    (entry.kind == BSE && at != u32::MAX).then_some(at)
                })
                .collect();
        }
        // The drawings follow, each after a byte that says whose it is.
        let mut at = 8 + group.body.len();
        let drawing = loop {
            let Some(owner) = content.get(at) else {
                return drawings;
            };
            let Some(drawing) = records(&content[at + 1..]).next() else {
                return drawings;
            };
            if drawing.kind != DG_CONTAINER {
                return drawings;
            }
            if *owner == u8::from(header) {
                break drawing;
            }
            at += 9 + drawing.body.len();
        };
        // The patriarch: a group of every shape on the page, each a drawing.
        for patriarch in records(drawing.body).filter(|record| record.kind == SPGR_CONTAINER) {
            for shape in shapes(patriarch.body, 0).into_iter().skip(1) {
                drawings.shapes.insert(shape.id, shape);
            }
        }
        drawings
    }

    /// The shape anchored at character position `cp`.
    pub(crate) fn shape_at(&self, cp: u32) -> Option<u32> {
        self.anchors.get(&cp).map(|(id, _)| *id)
    }

    /// Whether the shape anchored at `cp` is one that is not shown (`fHidden`).
    pub(crate) fn hides(&self, cp: u32) -> bool {
        let shape = self.shape_at(cp).and_then(|id| self.shapes.get(&id));
        shape.is_some_and(|shape| shape.flag(0x03BF, 1, false))
    }

    /// The shape anchored at character position `cp`, and those in it.
    pub(crate) fn shapes_at(&self, cp: u32) -> Vec<u32> {
        let shape = self.shape_at(cp).and_then(|id| self.shapes.get(&id));
        shape.map(Shape::ids).unwrap_or_default()
    }

    /// What is drawn at character position `cp`.
    pub(crate) fn at(&self, cp: u32) -> Option<Floating> {
        let (id, size) = self.anchors.get(&cp)?;
        let shape = self.shapes.get(id)?;
        if let Some(png) = shape.paint_png(*size, &self.words) {
            return Some(Floating::Drawn(png));
        }
        let index = shape.blip()? as usize - 1;
        self.blips.get(index).copied().flatten().map(Floating::Blip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(version: u16, instance: u16, kind: u16, body: &[u8]) -> Vec<u8> {
        let mut out = (instance << 4 | version).to_le_bytes().to_vec();
        out.extend(kind.to_le_bytes());
        out.extend((body.len() as u32).to_le_bytes());
        out.extend_from_slice(body);
        out
    }

    fn words(values: &[i32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    /// A shape of `kind` with simple properties, and more records after them.
    fn shape(kind: u16, id: i32, flags: i32, properties: &[(u16, u32)], more: &[u8]) -> Vec<u8> {
        let mut table = Vec::new();
        for (id, value) in properties {
            table.extend(id.to_le_bytes());
            table.extend(value.to_le_bytes());
        }
        let mut body = record(2, kind, FSP, &words(&[id, flags]));
        body.extend(record(3, properties.len() as u16, FOPT, &table));
        body.extend_from_slice(more);
        record(15, 0, SP_CONTAINER, &body)
    }

    /// A `PICF` 72 points square with `shape` after it.
    fn picf(shape: &[u8]) -> Vec<u8> {
        let mut out = vec![0u8; 68];
        out[4..6].copy_from_slice(&68u16.to_le_bytes());
        for (at, value) in [(28, 1_440u16), (30, 1_440), (32, 1_000), (34, 1_000)] {
            out[at..at + 2].copy_from_slice(&value.to_le_bytes());
        }
        out.extend_from_slice(shape);
        out
    }

    fn pixels(png: &[u8]) -> image::RgbaImage {
        image::load_from_memory(png).expect("a PNG").to_rgba8()
    }

    #[test]
    fn a_filled_rectangle_is_painted_in_its_colour() {
        // Red is the low byte of a colour here.
        let red = shape(1, 1, 0, &[(0x0181, 0x0000FF), (0x01FF, 0x80000)], &[]);
        let Inline::Drawn(png) = inline(&picf(&red)) else {
            panic!("a rectangle is a drawing");
        };
        let image = pixels(&png);
        assert_eq!(image.dimensions(), (144, 144));
        assert_eq!(image.get_pixel(72, 72).0, [255, 0, 0, 255]);
    }

    /// A line in a group runs corner to corner of its anchor, turned by its flips.
    #[test]
    fn a_grouped_line_follows_its_flips() {
        for (flip, on, off) in [(0, (36, 36), (108, 36)), (0x40, (108, 36), (36, 36))] {
            let space = record(1, 0, FSPGR, &words(&[1_000, 1_000, 2_000, 2_000]));
            let anchor = record(0, 0, CHILD_ANCHOR, &words(&[1_000, 1_000, 2_000, 2_000]));
            let mut body = shape(0, 7, 1, &[], &space);
            body.extend(shape(20, 8, flip, &[(0x01CB, 25_400)], &anchor));
            let group = record(15, 0, SPGR_CONTAINER, &body);
            let Inline::Drawn(png) = inline(&picf(&group)) else {
                panic!("a line is a drawing");
            };
            let image = pixels(&png);
            assert_eq!(image.get_pixel(on.0, on.1).0, [0, 0, 0, 255], "flip {flip}");
            assert_eq!(image.get_pixel(off.0, off.1).0, [255; 4], "flip {flip}");
        }
    }

    #[test]
    fn a_placeholder_and_an_unknown_type_are_not_drawn() {
        let pseudo = shape(75, 1, 0, &[(0x053F, 0x0001_0001)], &[]);
        assert_eq!(inline(&picf(&pseudo)), Inline::Placeholder);
        let none = shape(1_000, 1, 0, &[], &[]);
        assert_eq!(inline(&picf(&none)), Inline::Unknown);
        assert_eq!(inline(&[]), Inline::Unknown);
    }

    /// The words of a WordArt go into markup, so they cannot write any.
    #[test]
    fn wordart_words_are_escaped() {
        assert_eq!(escape("a<b & \"c\"\u{1}"), "a&lt;b &amp; &quot;c&quot; ");
    }

    /// Groups inside groups, a crowd of shapes and a page miles wide are refused
    /// rather than followed.
    #[test]
    fn a_false_drawing_is_bounded() {
        let mut nested = shape(1, 1, 0, &[], &[]);
        for _ in 0..200 {
            nested = record(15, 0, SPGR_CONTAINER, &nested);
        }
        assert_eq!(inline(&picf(&nested)), Inline::Unknown);

        let mut crowd = shape(0, 1, 1, &[], &record(1, 0, FSPGR, &words(&[0, 0, 9, 9])));
        let anchor = record(0, 0, CHILD_ANCHOR, &words(&[0, 0, 9, 9]));
        for _ in 0..=MAX_SHAPES {
            crowd.extend(shape(1, 2, 0, &[], &anchor));
        }
        let crowd = record(15, 0, SPGR_CONTAINER, &crowd);
        assert_eq!(inline(&picf(&crowd)), Inline::Unknown);

        let mut wide = picf(&shape(1, 1, 0, &[], &[]));
        wide[28..30].copy_from_slice(&32_000u16.to_le_bytes());
        wide[32..34].copy_from_slice(&60_000u16.to_le_bytes());
        assert_eq!(inline(&wide), Inline::Unknown);
    }

    /// Anchors and drawings that end anywhere are read as far as they go.
    #[test]
    fn cut_records_do_not_panic() {
        let mut anchors = words(&[5, 6, 9, 0, 0, 1_440, 1_440]);
        anchors.resize(4 * 2 + 26, 0);
        let drawing = shape(1, 9, 0, &[], &[]);
        let page = [shape(0, 1, 5, &[], &[]), drawing].concat();
        let mut content = record(15, 0, DGG_CONTAINER, &[]);
        content.push(0);
        let page = record(15, 0, SPGR_CONTAINER, &page);
        content.extend(record(15, 0, DG_CONTAINER, &page));
        assert!(matches!(
            Drawings::read(&anchors, &content, false).at(5),
            Some(Floating::Drawn(_))
        ));
        for cut in 0..content.len() {
            assert_eq!(Drawings::read(&anchors, &content[..cut], false).at(5), None);
        }
        for cut in 0..anchors.len() {
            assert_eq!(Drawings::read(&anchors[..cut], &content, false).at(5), None);
        }
    }
}
