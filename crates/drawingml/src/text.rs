//! The words in a shape, set in its text area.
//!
//! A shape's words are the document's own text and are reported where they stand; a
//! picture of the shape shows them too, as the page does. They are never what makes a
//! shape a picture: a box with nothing but words in it stays text.
//!
//! The markup names families, and the letters are the host's (see
//! [`pdfextractor_svg::letters`]). A host with no font has the built-in one drawn.
//! Lines break at spaces; there is no hyphenation, kerning or joining of letters.

use pdfextractor_metafile as metafile;
use pdfextractor_metafile::Color;
use pdfextractor_svg::letters::{Face, Letter};

use crate::paint::{ink_frame, Contour, Frame, Node, Op, Turn};

/// Most letters one shape's words are drawn with.
const MAX_LETTERS: usize = 20_000;

/// Where the built-in font's letters stand, as shares of their height.
const BUILT_IN: (f64, f64) = (0.8, 0.2);

/// What words are set in where they do not say.
#[derive(Debug, Clone)]
pub(crate) struct Defaults {
    pub(crate) family: String,
    pub(crate) size: f64,
    /// Points before and after a paragraph, and how many lines high a line is.
    pub(crate) before: f64,
    pub(crate) after: f64,
    pub(crate) line: f64,
}

impl Default for Defaults {
    fn default() -> Defaults {
        Defaults {
            family: "Times New Roman".to_string(),
            size: 10.0,
            before: 0.0,
            after: 0.0,
            line: 1.0,
        }
    }
}

/// A stretch of words set one way.
#[derive(Debug, Clone)]
pub(crate) struct Run {
    pub(crate) text: String,
    pub(crate) family: String,
    pub(crate) size: f64,
    pub(crate) bold: bool,
    pub(crate) italic: bool,
    pub(crate) color: Color,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Paragraph {
    /// Where its lines stand: 0 at the left, 1 at the right.
    pub(crate) align: f64,
    pub(crate) before: f64,
    pub(crate) after: f64,
    pub(crate) line: f64,
    /// How high an empty paragraph is, in points.
    pub(crate) size: f64,
    /// How far in its lines start, in points, and how much further its first does.
    pub(crate) left: f64,
    pub(crate) first: f64,
    /// The bullet, which stands where the first line starts; the words after it start
    /// with the rest.
    pub(crate) marker: Option<Run>,
    pub(crate) runs: Vec<Run>,
}

/// A shape's words and how they sit in its text area.
#[derive(Debug, Clone)]
pub(crate) struct Words {
    /// Left, top, right and bottom, in points.
    pub(crate) inset: [f64; 4],
    /// Where the lines stand: 0 at the top, 1 at the bottom.
    pub(crate) anchor: f64,
    pub(crate) wrap: bool,
    /// Whether a line below the area is left out, as Word does.
    pub(crate) clip: bool,
    pub(crate) paragraphs: Vec<Paragraph>,
}

/// The letters of `text`, how high they reach and how low, all in ems.
fn letters(text: &str, family: &str, bold: bool, italic: bool) -> (Vec<Letter>, f64, f64) {
    match Face::find(family, bold, italic) {
        Some(face) => (face.letters(text), face.ascent + face.leading, face.descent),
        None => (text.chars().map(built_in).collect(), BUILT_IN.0, BUILT_IN.1),
    }
}

fn built_in(character: char) -> Letter {
    // Seven rows of dots, five of them above the foot of a capital.
    let em = 0.7;
    let contours = metafile::letter(character).into_iter().map(|quad| {
        let place = |p: metafile::Point| (p.x * em, (p.y - 1.0) * em);
        quad.into_iter().map(place).collect()
    });
    Letter {
        advance: metafile::text_width("x", em),
        contours: contours.collect(),
    }
}

/// `text` as WordArt draws it: stretched to fill `frame` where `stretch` says so and
/// otherwise `size` points high in the middle of it.
///
/// `guides` are the lines a bent WordArt states. In twos, they are the top and the foot
/// of a line of words, whose letters are bent to reach from one to the other; one alone
/// is a line the letters stand on. Words of more lines than that share the last.
#[allow(clippy::too_many_arguments)]
pub(crate) fn wordart(
    text: &str,
    family: &str,
    (bold, italic): (bool, bool),
    frame: Frame,
    guides: &[Contour],
    stretch: bool,
    size: f64,
    color: Color,
) -> Op {
    let text: String = text.chars().take(MAX_LETTERS).collect();
    let mut lines: Vec<(Vec<Letter>, f64)> = Vec::new();
    let mut high = (0.0, 0.0);
    for line in text.lines() {
        let (letters, ascent, descent) = letters(line, family, bold, italic);
        let width = letters.iter().map(|letter| letter.advance).sum();
        lines.push((letters, width));
        high = (ascent, descent);
    }
    let (ascent, descent) = high;
    let mut contours = Vec::new();
    if guides.len() % 2 == 1 {
        // Word stands the middle of the letters' em on the line, and lines that share a
        // guide on both sides of it.
        let last = guides.len() - 1;
        let shared = lines.len().saturating_sub(last).max(1) as f64;
        for (index, (letters, width)) in lines.iter().enumerate() {
            let row = if index < last {
                0.0
            } else {
                (index - last) as f64 - (shared - 1.0) / 2.0
            };
            let below = 0.5 - descent + row * (ascent + descent);
            let line = Course::of(&guides[index.min(last)]);
            stand(letters, *width, &line, below, &mut contours);
        }
    } else {
        // The lines that have guides of their own; the rest are one block.
        let alone = (guides.len() / 2).saturating_sub(1).min(lines.len());
        let mut blocks: Vec<&[(Vec<Letter>, f64)]> = lines[..alone].chunks(1).collect();
        blocks.push(&lines[alone..]);
        for (index, block) in blocks.into_iter().enumerate() {
            let widest = block.iter().map(|line| line.1).fold(0.0, f64::max);
            let height = (ascent + descent) * block.len() as f64;
            let mut set = Vec::new();
            for (row, (letters, width)) in block.iter().enumerate() {
                let mut pen = (widest - width) / 2.0;
                let base = (ascent + descent) * row as f64 + ascent;
                for letter in letters {
                    place(letter, (pen, base), (1.0, 1.0), &mut set);
                    pen += letter.advance;
                }
            }
            // Word fits the ink of the letters to the shape, not the line they stand in.
            let points: Vec<metafile::Point> = set.iter().flatten().copied().collect();
            if points.is_empty() {
                continue;
            }
            let ink = ink_frame(&points, 0.0);
            let (wide, tall) = (ink.width.max(1e-6), ink.height.max(1e-6));
            if let Some([top, foot]) = guides.chunks(2).nth(index) {
                bend(&mut set, ink, &Course::of(top), &Course::of(foot));
            } else {
                for point in set.iter_mut().flatten() {
                    *point = if stretch {
                        metafile::pt(
                            frame.left + (point.x - ink.left) / wide * frame.width,
                            frame.top + (point.y - ink.top) / tall * frame.height,
                        )
                    } else {
                        metafile::pt(
                            frame.left + frame.width / 2.0 + (point.x - widest / 2.0) * size,
                            frame.top + frame.height / 2.0 + (point.y - height / 2.0) * size,
                        )
                    };
                }
            }
            contours.append(&mut set);
        }
    }
    Op::Letters {
        contours,
        color,
        words: false,
    }
}

/// A line of points, by how far along it each stands.
struct Course<'a> {
    points: &'a [metafile::Point],
    reached: Vec<f64>,
}

impl Course<'_> {
    fn of(line: &Contour) -> Course<'_> {
        let mut far = 0.0;
        let mut reached = vec![0.0];
        for pair in line.points.windows(2) {
            far += (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
            reached.push(far);
        }
        Course {
            points: &line.points,
            reached,
        }
    }

    fn length(&self) -> f64 {
        self.reached.last().copied().unwrap_or(0.0)
    }

    /// The point `share` of the way along, and which way the line runs there.
    fn at(&self, share: f64) -> (metafile::Point, (f64, f64)) {
        let far = share * self.length();
        let after = self.reached.partition_point(|reached| *reached < far);
        let after = after.clamp(1, self.points.len().max(2) - 1);
        let (Some(a), Some(b)) = (self.points.get(after - 1), self.points.get(after)) else {
            return (metafile::pt(0.0, 0.0), (1.0, 0.0));
        };
        let piece = self.reached[after] - self.reached[after - 1];
        if piece <= 0.0 {
            return (*a, (1.0, 0.0));
        }
        let way = ((b.x - a.x) / piece, (b.y - a.y) / piece);
        let past = far - self.reached[after - 1];
        (metafile::pt(a.x + way.0 * past, a.y + way.1 * past), way)
    }
}

/// Set letters along a line, each upright on it and as large as fills its length.
fn stand(
    letters: &[Letter],
    width: f64,
    line: &Course,
    below: f64,
    out: &mut Vec<Vec<metafile::Point>>,
) {
    if width <= 0.0 {
        return;
    }
    let size = line.length() / width;
    let mut pen = 0.0;
    for letter in letters {
        let middle = pen + letter.advance / 2.0;
        let (foot, (x, y)) = line.at(middle / width);
        let first = out.len();
        place(letter, (-letter.advance / 2.0, below), (1.0, 1.0), out);
        for point in out[first..].iter_mut().flatten() {
            let (along, down) = (point.x * size, point.y * size);
            *point = metafile::pt(foot.x + along * x - down * y, foot.y + along * y + down * x);
        }
        pen += letter.advance;
    }
}

/// Bend the letters in `ink` so that they reach from `top` to `foot`.
fn bend(set: &mut [Vec<metafile::Point>], ink: Frame, top: &Course, foot: &Course) {
    // How much of the width an edge crosses before it is parted, so as to bend.
    const PIECE: f64 = 1.0 / 128.0;
    for contour in set {
        let mut bent = Vec::with_capacity(contour.len());
        let mut last = contour.last().copied();
        for &to in contour.iter() {
            let from = last.replace(to).unwrap_or(to);
            let steps = ((to.x - from.x).abs() / ink.width.max(1e-6) / PIECE).ceil();
            let steps = steps.clamp(1.0, 256.0) as u32;
            for step in 1..=steps {
                let part = f64::from(step) / f64::from(steps);
                let x = from.x + (to.x - from.x) * part;
                let y = from.y + (to.y - from.y) * part;
                let share = (x - ink.left) / ink.width.max(1e-6);
                let down = (y - ink.top) / ink.height.max(1e-6);
                let ((a, _), (b, _)) = (top.at(share), foot.at(share));
                bent.push(metafile::pt(
                    a.x + (b.x - a.x) * down,
                    a.y + (b.y - a.y) * down,
                ));
            }
        }
        *contour = bent;
    }
}

fn place(
    letter: &Letter,
    (x, y): (f64, f64),
    (sx, sy): (f64, f64),
    out: &mut Vec<Vec<metafile::Point>>,
) {
    out.extend(letter.contours.iter().map(|contour| {
        let points = contour.iter();
        points
            .map(|point| metafile::pt(x + point.0 * sx, y + point.1 * sy))
            .collect()
    }));
}

/// A piece of a line: a word, or the space between two.
struct Piece {
    run: usize,
    letters: Vec<Letter>,
    width: f64,
    space: bool,
}

#[derive(Default)]
struct SetLine {
    pieces: Vec<Piece>,
    width: f64,
    ascent: f64,
    descent: f64,
}

/// Set `words` in `area`, their lines running `turn` degrees clockwise of level.
pub(crate) fn set_turned(words: &Words, area: Frame, turn: f64) -> Vec<Op> {
    if turn == 0.0 {
        return set(words, area);
    }
    // The area lies down, the words are set in it, and it is stood up again.
    let (x, y) = area.center();
    let lying = Frame {
        left: x - area.height / 2.0,
        top: y - area.width / 2.0,
        width: area.height,
        height: area.width,
    };
    let [left, top, right, bottom] = words.inset;
    let inset = if turn > 0.0 {
        [top, right, bottom, left]
    } else {
        [bottom, left, top, right]
    };
    let words = Words {
        inset,
        ..words.clone()
    };
    let mut ops = set(&words, lying);
    let turn = Turn {
        rotation: turn,
        ..Turn::default()
    };
    turn.ops(&mut ops, lying);
    ops
}

/// Set `words` in `area`.
pub(crate) fn set(words: &Words, area: Frame) -> Vec<Op> {
    let [left, top, right, bottom] = words.inset;
    let area = Frame {
        left: area.left + left,
        top: area.top + top,
        width: (area.width - left - right).max(0.0),
        height: (area.height - top - bottom).max(0.0),
    };
    let mut left_over = MAX_LETTERS;
    let mut set: Vec<(usize, SetLine)> = Vec::new();
    for (index, paragraph) in words.paragraphs.iter().enumerate() {
        let wrap = if words.wrap {
            (area.width - paragraph.left).max(0.0)
        } else {
            f64::MAX
        };
        for line in break_lines(paragraph, wrap, &mut left_over) {
            set.push((index, line));
        }
    }
    let height_of = |(index, line): &(usize, SetLine)| {
        (line.ascent + line.descent) * words.paragraphs[*index].line.max(0.1)
    };
    // The space around a paragraph, where one meets another.
    let gap = |at: usize| {
        if at == 0 || set[at].0 == set[at - 1].0 {
            return 0.0;
        }
        let (above, below) = (
            &words.paragraphs[set[at - 1].0],
            &words.paragraphs[set[at].0],
        );
        above.after.max(below.before)
    };
    let height: f64 = (0..set.len()).map(|at| gap(at) + height_of(&set[at])).sum();
    let mut y = area.top + ((area.height - height) * words.anchor).max(0.0);
    if !words.clip {
        y = area.top + (area.height - height) * words.anchor;
    }
    let mut ops = Vec::new();
    for (at, placed) in set.iter().enumerate() {
        y += gap(at);
        let (index, line) = placed;
        let paragraph = &words.paragraphs[*index];
        let high = height_of(placed);
        if words.clip && y + line.ascent > area.bottom() + 0.5 {
            break;
        }
        let base = y + high - line.descent;
        let room = area.width - paragraph.left - line.width;
        let mut pen = area.left + paragraph.left + room * paragraph.align;
        if at == 0 || set[at - 1].0 != *index {
            match &paragraph.marker {
                Some(run) if !line.pieces.is_empty() => {
                    let (letters, ..) = letters(&run.text, &run.family, run.bold, run.italic);
                    let mut contours = Vec::new();
                    // One with no room before the words is not put over them.
                    let mut at = pen + paragraph.first.min(-run.size * 0.5);
                    for letter in &letters {
                        place(letter, (at, base), (run.size, run.size), &mut contours);
                        at += letter.advance * run.size;
                    }
                    ops.push(Op::Letters {
                        contours,
                        color: run.color,
                        words: true,
                    });
                }
                _ => pen += paragraph.first * (1.0 - paragraph.align),
            }
        }
        for piece in &line.pieces {
            let run = &paragraph.runs[piece.run];
            let mut contours = Vec::new();
            for letter in &piece.letters {
                place(letter, (pen, base), (run.size, run.size), &mut contours);
                pen += letter.advance * run.size;
            }
            if !contours.is_empty() {
                ops.push(Op::Letters {
                    contours,
                    color: run.color,
                    words: true,
                });
            }
        }
        y += high;
    }
    ops
}

/// The lines a paragraph is being broken into.
struct Lines {
    lines: Vec<SetLine>,
    width: f64,
}

impl Lines {
    fn last(&mut self) -> &mut SetLine {
        if self.lines.is_empty() {
            self.lines.push(SetLine::default());
        }
        self.lines.last_mut().expect("one was just made")
    }

    /// Make the line at least as high as letters that reach this far.
    fn reach(&mut self, (ascent, descent): (f64, f64)) {
        let line = self.last();
        line.ascent = line.ascent.max(ascent);
        line.descent = line.descent.max(descent);
    }

    fn take(&mut self, piece: Piece, reach: (f64, f64)) {
        if piece.letters.is_empty() {
            return;
        }
        let width = self.width;
        let line = self.last();
        let full = line.width + piece.width > width + 0.01;
        // Letters of one word can be in two runs: only a space parts lines.
        let breaks = line.pieces.last().is_some_and(|last| last.space);
        if full && !piece.space && breaks {
            self.lines.push(SetLine::default());
        }
        self.reach(reach);
        let line = self.last();
        line.width += piece.width;
        line.pieces.push(piece);
    }
}

fn break_lines(paragraph: &Paragraph, width: f64, left_over: &mut usize) -> Vec<SetLine> {
    let mut set = Lines {
        lines: vec![SetLine::default()],
        width,
    };
    for (index, run) in paragraph.runs.iter().enumerate() {
        let text: String = run.text.chars().take(*left_over).collect();
        *left_over -= text.chars().count();
        let (letters, ascent, descent) = letters(&text, &run.family, run.bold, run.italic);
        let reach = (ascent * run.size, descent * run.size);
        let blank = |space| Piece {
            run: index,
            letters: Vec::new(),
            width: 0.0,
            space,
        };
        let mut piece = blank(false);
        for (character, letter) in text.chars().zip(letters) {
            if character == '\n' {
                set.take(std::mem::replace(&mut piece, blank(false)), reach);
                set.reach(reach);
                set.lines.push(SetLine::default());
                continue;
            }
            let space = character == ' ';
            if space != piece.space {
                set.take(std::mem::replace(&mut piece, blank(space)), reach);
            }
            piece.width += letter.advance * run.size;
            piece.letters.push(letter);
        }
        set.take(piece, reach);
    }
    let mut lines = set.lines;
    for line in &mut lines {
        // A space a line ends in does not move the words off centre.
        while line.pieces.last().is_some_and(|last| last.space) {
            line.width -= line.pieces.pop().map_or(0.0, |last| last.width);
        }
        if line.ascent + line.descent <= 0.0 {
            (line.ascent, line.descent) = (paragraph.size * 0.9, paragraph.size * 0.25);
        }
    }
    lines
}

/// A property that is on where it stands, unless it says it is off.
fn on(node: Option<&Node>, name: &str) -> bool {
    node.and_then(|node| node.child(name))
        .is_some_and(|flag| !matches!(flag.attr("val"), Some("0" | "false" | "off" | "none")))
}

fn number(raw: Option<&str>) -> Option<f64> {
    raw?.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

/// The largest letters that are read as a size at all, in points.
fn size(raw: Option<&str>, per_point: f64) -> Option<f64> {
    number(raw)
        .map(|size| size / per_point)
        .filter(|size| (0.5..=1_638.0).contains(size))
}

/// The paragraphs of a `w:txbxContent`. `color` is what words that name none are.
pub(crate) fn word_paragraphs(
    content: &Node,
    defaults: &Defaults,
    color: Color,
    theme_font: &dyn Fn(&str) -> Option<String>,
) -> Vec<Paragraph> {
    fn collect<'a>(node: &'a Node, out: &mut Vec<&'a Node>) {
        for child in &node.children {
            match child.name.as_str() {
                "p" => out.push(child),
                "Fallback" | "drawing" | "pict" => {}
                _ => collect(child, out),
            }
        }
    }
    fn runs<'a>(node: &'a Node, out: &mut Vec<&'a Node>) {
        for child in &node.children {
            match child.name.as_str() {
                "r" => out.push(child),
                "Fallback" | "del" | "pPr" => {}
                _ => runs(child, out),
            }
        }
    }
    let mut paragraphs = Vec::new();
    collect(content, &mut paragraphs);
    paragraphs
        .into_iter()
        .map(|node| {
            let properties = node.child("pPr");
            let value = |name: &str| properties?.child(name)?.attr("val");
            let spacing = |name: &str| properties?.child("spacing")?.attr(name);
            let mut paragraph = Paragraph {
                align: match value("jc") {
                    Some("center") => 0.5,
                    Some("right" | "end") => 1.0,
                    _ => 0.0,
                },
                before: number(spacing("before")).map_or(defaults.before, |v| v / 20.0),
                after: number(spacing("after")).map_or(defaults.after, |v| v / 20.0),
                line: match (number(spacing("line")), spacing("lineRule")) {
                    (Some(line), None | Some("auto")) => line / 240.0,
                    (Some(_), _) => 1.0,
                    (None, _) => defaults.line,
                },
                size: defaults.size,
                runs: Vec::new(),
                ..Paragraph::default()
            };
            let mut found = Vec::new();
            runs(node, &mut found);
            for run in found {
                let properties = run.child("rPr");
                if on(properties, "vanish") {
                    continue;
                }
                let value = |name: &str| properties?.child(name)?.attr("val");
                let mut text = String::new();
                for piece in &run.children {
                    match piece.name.as_str() {
                        "t" => text.push_str(&piece.text),
                        "tab" => text.push_str("    "),
                        "br" | "cr" => text.push('\n'),
                        "noBreakHyphen" => text.push('\u{2011}'),
                        _ => {}
                    }
                }
                let fonts = properties.and_then(|properties| properties.child("rFonts"));
                let family = fonts.and_then(|fonts| {
                    let theme = fonts.attr("asciiTheme").and_then(theme_font);
                    theme.or_else(|| fonts.attr("ascii").map(str::to_string))
                });
                paragraph.runs.push(Run {
                    text,
                    family: family.unwrap_or_else(|| defaults.family.clone()),
                    size: size(value("sz"), 2.0).unwrap_or(defaults.size),
                    bold: on(properties, "b"),
                    italic: on(properties, "i"),
                    color: value("color").and_then(hex).unwrap_or(color),
                });
            }
            paragraph
        })
        .collect()
}

/// What a document's `styles.xml` sets words in: its defaults, then its default
/// paragraph style.
pub(crate) fn defaults(styles: &Node, theme_font: &dyn Fn(&str) -> Option<String>) -> Defaults {
    let mut found = Defaults::default();
    let mut read = |run: Option<&Node>, paragraph: Option<&Node>| {
        if let Some(run) = run {
            if let Some(fonts) = run.child("rFonts") {
                let theme = fonts.attr("asciiTheme").and_then(theme_font);
                if let Some(family) = theme.or_else(|| fonts.attr("ascii").map(str::to_string)) {
                    found.family = family;
                }
            }
            let stated = run.child("sz").and_then(|size| size.attr("val"));
            found.size = size(stated, 2.0).unwrap_or(found.size);
        }
        let Some(spacing) = paragraph.and_then(|paragraph| paragraph.child("spacing")) else {
            return;
        };
        let twips = |name: &str| number(spacing.attr(name)).map(|value| value / 20.0);
        found.before = twips("before").unwrap_or(found.before);
        found.after = twips("after").unwrap_or(found.after);
        if matches!(spacing.attr("lineRule"), None | Some("auto")) {
            found.line = number(spacing.attr("line")).map_or(found.line, |line| line / 240.0);
        }
    };
    if let Some(own) = styles.child("docDefaults") {
        let inner = |outer: &str, name: &str| own.child(outer)?.child(name);
        read(inner("rPrDefault", "rPr"), inner("pPrDefault", "pPr"));
    }
    let normal = styles.children.iter().find(|style| {
        style.name == "style"
            && style.attr("type") == Some("paragraph")
            && matches!(style.attr("default"), Some("1" | "true"))
    });
    if let Some(style) = normal {
        read(style.child("rPr"), style.child("pPr"));
    }
    found
}

/// `RRGGBB`.
pub(crate) fn hex(raw: &str) -> Option<Color> {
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

/// The paragraphs of a slide's `p:txBody`.
pub(crate) fn slide_paragraphs(
    body: &Node,
    family: &str,
    color: Color,
    color_of: &dyn Fn(&Node) -> Option<Color>,
    theme_font: &dyn Fn(&str) -> Option<String>,
) -> Vec<Paragraph> {
    let properties = body.child("bodyPr");
    let fit = properties.and_then(|properties| properties.child("normAutofit"));
    let share = |name: &str| number(fit.and_then(|fit| fit.attr(name))).map(|v| v / 100_000.0);
    let shrink = share("fontScale").unwrap_or(1.0);
    let closer = share("lnSpcReduction").unwrap_or(0.0);
    let paragraphs = body.children.iter().filter(|child| child.name == "p");
    paragraphs
        .map(|node| {
            let properties = node.child("pPr");
            // What the body's list style says of the paragraph's level.
            let level = number(properties.and_then(|properties| properties.attr("lvl")));
            let level = format!("lvl{}pPr", level.unwrap_or(0.0).clamp(0.0, 8.0) + 1.0);
            let style = body.child("lstStyle").and_then(|style| style.child(&level));
            let style_run = style.and_then(|style| style.child("defRPr"));
            let stated = |name: &str| {
                let own = properties.and_then(|properties| properties.attr(name));
                own.or_else(|| style.and_then(|style| style.attr(name)))
            };
            let points = |name: &str| number(stated(name)).map_or(0.0, |emu| emu / 12_700.0);
            let high = size(style_run.and_then(|run| run.attr("sz")), 100.0).unwrap_or(18.0);
            let spacing = |name: &str, whole: f64| {
                let of = |node: Option<&Node>| {
                    let spacing = node?.child(name)?;
                    let value = |kind| number(spacing.child(kind)?.attr("val"));
                    let share = value("spcPct").map(|share| share / 100_000.0 * whole);
                    share.or_else(|| value("spcPts").map(|points| points / 100.0 * shrink))
                };
                of(properties).or_else(|| of(style))
            };
            // A space between lines that is stated in points is not a share of one.
            let line = spacing("lnSpc", 1.0).filter(|line| *line < 5.0);
            let mut paragraph = Paragraph {
                align: match stated("algn") {
                    Some("ctr") => 0.5,
                    Some("r") => 1.0,
                    _ => 0.0,
                },
                before: spacing("spcBef", high * shrink).unwrap_or(0.0),
                after: spacing("spcAft", high * shrink).unwrap_or(0.0),
                line: line.unwrap_or(1.0) - closer,
                size: high * shrink,
                left: points("marL"),
                first: points("indent"),
                ..Paragraph::default()
            };
            for run in &node.children {
                let text = match run.name.as_str() {
                    "r" | "fld" => run.child("t").map(|t| t.text.clone()).unwrap_or_default(),
                    "br" => "\n".to_string(),
                    _ => continue,
                };
                let properties = run.child("rPr");
                let stated = |name: &str| {
                    let own = properties.and_then(|properties| properties.attr(name));
                    own.or_else(|| style_run.and_then(|style| style.attr(name)))
                };
                let inner = |name: &str| {
                    let own = properties.and_then(|properties| properties.child(name));
                    own.or_else(|| style_run.and_then(|style| style.child(name)))
                };
                let yes = |name: &str| matches!(stated(name), Some("1" | "true"));
                let named = inner("latin").and_then(|latin| latin.attr("typeface"));
                paragraph.runs.push(Run {
                    text,
                    family: match named {
                        Some(name) if name.starts_with('+') => theme_font(name),
                        Some(name) => Some(name.to_string()),
                        None => None,
                    }
                    .unwrap_or_else(|| family.to_string()),
                    size: size(stated("sz"), 100.0).unwrap_or(18.0) * shrink,
                    bold: yes("b"),
                    italic: yes("i"),
                    color: inner("solidFill").and_then(color_of).unwrap_or(color),
                });
            }
            let marked = properties.is_some_and(|own| own.child_of(&BULLETS).is_some());
            let bullet = if marked { properties } else { style };
            let bullet = bullet
                .and_then(|properties| properties.child("buChar"))
                .and_then(|bullet| bullet.attr("char"));
            if let (Some(bullet), Some(run)) = (bullet, paragraph.runs.first()) {
                // A symbol font's letters are not the marks they show.
                let plain = bullet.chars().all(|c| "•–—-*◦○▪■►→".contains(c));
                let font = [properties, style]
                    .iter()
                    .find_map(|node| node.as_ref()?.child("buFont")?.attr("typeface"));
                paragraph.marker = Some(Run {
                    text: if plain { bullet } else { "•" }.to_string(),
                    family: match font {
                        Some(name) if plain && !name.starts_with('+') => name.to_string(),
                        _ => run.family.clone(),
                    },
                    ..run.clone()
                });
            }
            paragraph
        })
        .collect()
}

/// What says how a slide's paragraph is marked, one at a time.
const BULLETS: [&str; 4] = ["buNone", "buChar", "buAutoNum", "buBlip"];

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str, align: f64, anchor: f64) -> Words {
        Words {
            inset: [2.0; 4],
            anchor,
            wrap: true,
            clip: true,
            paragraphs: vec![Paragraph {
                align,
                line: 1.0,
                size: 10.0,
                runs: vec![Run {
                    text: text.to_string(),
                    family: "Arial".to_string(),
                    size: 10.0,
                    bold: false,
                    italic: false,
                    color: Color::BLACK,
                }],
                ..Paragraph::default()
            }],
        }
    }

    const AREA: Frame = Frame {
        left: 100.0,
        top: 50.0,
        width: 80.0,
        height: 60.0,
    };

    /// The box the letters cover: left, top, right, bottom.
    fn ink(words: &Words) -> [f64; 4] {
        let mut ink = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for op in set(words, AREA) {
            let Op::Letters { contours, .. } = op else {
                panic!("only letters are set");
            };
            for point in contours.iter().flatten() {
                ink[0] = ink[0].min(point.x);
                ink[1] = ink[1].min(point.y);
                ink[2] = ink[2].max(point.x);
                ink[3] = ink[3].max(point.y);
            }
        }
        ink
    }

    #[test]
    fn words_stand_where_they_are_aligned() {
        let left = ink(&words("Hi", 0.0, 0.0));
        assert!(left[0] < 105.0 && left[1] < 60.0, "{left:?}");
        let right = ink(&words("Hi", 1.0, 1.0));
        assert!(right[2] > 175.0 && right[3] > 100.0, "{right:?}");
        let middle = ink(&words("Hi", 0.5, 0.5));
        assert!(((middle[0] + middle[2]) / 2.0 - 140.0).abs() < 2.0);
        assert!(((middle[1] + middle[3]) / 2.0 - 80.0).abs() < 4.0);
    }

    #[test]
    fn a_long_line_breaks_at_a_space() {
        let one = ink(&words("Several words", 0.0, 0.0));
        let more = ink(&words("Several words that do not fit", 0.0, 0.0));
        assert!(more[2] <= 178.5, "{more:?}");
        assert!(more[3] > one[3] + 8.0, "a second line");
    }

    #[test]
    fn a_line_below_the_area_is_left_out() {
        let tall = ink(&words(&"word ".repeat(200), 0.0, 0.0));
        assert!(tall[3] <= AREA.bottom() + 3.0, "{tall:?}");
        assert!(set(&words(&"x".repeat(50_000), 0.0, 0.0), AREA).len() < 10);
    }

    #[test]
    fn wordart_fills_its_frame() {
        let fonts = (false, false);
        let op = wordart("HH", "Arial", fonts, AREA, &[], true, 12.0, Color::BLACK);
        let Op::Letters { contours, .. } = op else {
            panic!("letters");
        };
        let xs = || contours.iter().flatten().map(|point| point.x);
        assert!(xs().fold(f64::MAX, f64::min) < 108.0);
        assert!(xs().fold(f64::MIN, f64::max) > 172.0);
    }

    fn art(text: &str, guides: &[Contour]) -> [f64; 4] {
        let fonts = (false, false);
        let op = wordart(text, "Arial", fonts, AREA, guides, true, 12.0, Color::BLACK);
        let Op::Letters { contours, .. } = op else {
            panic!("letters");
        };
        let points: Vec<metafile::Point> = contours.into_iter().flatten().collect();
        let ink = ink_frame(&points, 0.0);
        [ink.left, ink.top, ink.right(), ink.bottom()]
    }

    fn line(points: &[(f64, f64)]) -> Contour {
        Contour {
            points: points.iter().map(|p| metafile::pt(p.0, p.1)).collect(),
            closed: false,
        }
    }

    /// A slide's paragraph takes what it does not say from its level of the list style.
    #[test]
    fn a_slides_paragraph_is_set_by_its_level() {
        let body = crate::paint::parse(
            br#"<p:txBody xmlns:p="p" xmlns:a="a"><a:bodyPr><a:normAutofit fontScale="50000"
              lnSpcReduction="20000"/></a:bodyPr><a:lstStyle>
              <a:lvl1pPr algn="ctr"><a:defRPr sz="4000" b="1"/></a:lvl1pPr>
              <a:lvl2pPr marL="254000" indent="-127000"><a:spcBef><a:spcPts val="600"/></a:spcBef>
              <a:buFont typeface="Wingdings"/><a:buChar char="&#167;"/><a:defRPr sz="2000"/>
              </a:lvl2pPr></a:lstStyle>
              <a:p><a:r><a:t>One</a:t></a:r></a:p>
              <a:p><a:pPr lvl="1"/><a:r><a:rPr sz="3000"/><a:t>Two</a:t></a:r></a:p>
              <a:p><a:pPr lvl="1"><a:buNone/></a:pPr><a:r><a:t>Three</a:t></a:r></a:p>
              </p:txBody>"#
                .as_slice(),
        )
        .expect("xml");
        let set = slide_paragraphs(&body, "Arial", Color::BLACK, &|_| None, &|_| None);
        let first = &set[0].runs[0];
        assert_eq!((first.size, first.bold, set[0].align), (20.0, true, 0.5));
        assert_eq!((set[0].line, set[0].marker.is_none()), (0.8, true));
        assert_eq!(
            (set[1].left, set[1].first, set[1].before),
            (20.0, -10.0, 3.0)
        );
        assert_eq!(set[1].runs[0].size, 15.0);
        let marker = set[1].marker.as_ref().expect("a bullet");
        assert_eq!((&*marker.text, &*marker.family), ("•", "Arial"));
        assert!(set[2].marker.is_none() && set[2].runs[0].size == 10.0);
    }

    /// A bullet stands before the words, which start where the paragraph does.
    #[test]
    fn a_bullet_hangs_before_its_words() {
        let mut hung = words("Hi", 0.0, 0.0);
        let plain = ink(&hung);
        hung.paragraphs[0].left = 30.0;
        assert!((ink(&hung)[0] - plain[0] - 30.0).abs() < 0.01);
        hung.paragraphs[0].first = -20.0;
        let mut dash = hung.paragraphs[0].runs[0].clone();
        dash.text = "-".to_string();
        hung.paragraphs[0].marker = Some(dash);
        let marked = ink(&hung);
        assert!((marked[0] - plain[0] - 10.0).abs() < 2.0, "{marked:?}");
        assert!((marked[2] - plain[2] - 30.0).abs() < 0.01, "{marked:?}");
    }

    /// Letters reach from the one line to the other, and a second line of words goes
    /// between the next two.
    #[test]
    fn wordart_is_bent_between_two_lines() {
        let top = line(&[(0.0, 50.0), (50.0, 0.0), (100.0, 50.0)]);
        let foot = line(&[(0.0, 60.0), (100.0, 60.0)]);
        let bent = art("HHHHH", &[top, foot]);
        for (found, expected) in bent.iter().zip([0.0, 3.0, 100.0, 60.0]) {
            assert!((found - expected).abs() < 6.0, "{bent:?}");
        }
        // The first letter is as short as the guides are close there.
        let slope = line(&[(0.0, 50.0), (100.0, 0.0)]);
        let foot = line(&[(0.0, 60.0), (100.0, 60.0)]);
        let first = art("H                    .", &[slope, foot]);
        assert!(first[1] > 30.0, "{first:?}");
        let pair = |y: f64| line(&[(0.0, y), (100.0, y)]);
        let guides = [pair(0.0), pair(10.0), pair(50.0), pair(60.0)];
        assert!(art("HHH", &guides)[3] < 10.5);
        assert!(art("HHH\nHHH", &guides)[3] > 59.5);
    }

    /// Letters on one line are as large as fills it, and stand across it.
    #[test]
    fn wordart_stands_on_a_line() {
        let down = line(&[(50.0, 0.0), (50.0, 100.0)]);
        let one = art("HHHH", std::slice::from_ref(&down));
        assert!(one[1] > -1.0 && one[3] < 101.0, "{one:?}");
        assert!(one[0] < 48.0 && one[2] > 55.0, "both sides of it: {one:?}");
        let two = art("HHHH\nHHHH", std::slice::from_ref(&down));
        assert!(two[0] < one[0] - 5.0 && two[2] > one[2] + 5.0, "{two:?}");
        let nothing = line(&[(50.0, 50.0), (50.0, 50.0)]);
        assert!(art("H", &[nothing]).iter().all(|side| side.is_finite()));
    }
}
