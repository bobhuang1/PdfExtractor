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

use crate::paint::{ink_frame, Frame, Node, Op, Turn};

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

/// `text` as WordArt draws it: one line, stretched to fill `frame` where `stretch`
/// says so and otherwise `size` points high in the middle of it.
pub(crate) fn wordart(
    text: &str,
    family: &str,
    (bold, italic): (bool, bool),
    frame: Frame,
    stretch: bool,
    size: f64,
    color: Color,
) -> Op {
    let text: String = text.chars().take(MAX_LETTERS).collect();
    let (letters, ascent, descent) = letters(&text, family, bold, italic);
    let width: f64 = letters.iter().map(|letter| letter.advance).sum();
    let height = ascent + descent;
    let mut pen = frame.left + (frame.width - width * size) / 2.0;
    let base = frame.top + (frame.height - height * size) / 2.0 + ascent * size;
    let mut contours = Vec::new();
    for letter in letters {
        place(&letter, (pen, base), (size, size), &mut contours);
        pen += letter.advance * size;
    }
    if stretch {
        // Word fits the ink of the letters to the shape, not the line they stand in.
        let points: Vec<metafile::Point> = contours.iter().flatten().copied().collect();
        if !points.is_empty() {
            let ink = ink_frame(&points, 0.0);
            let sx = frame.width / ink.width.max(1e-6);
            let sy = frame.height / ink.height.max(1e-6);
            for point in contours.iter_mut().flatten() {
                point.x = frame.left + (point.x - ink.left) * sx;
                point.y = frame.top + (point.y - ink.top) * sy;
            }
        }
    }
    Op::Letters {
        contours,
        color,
        words: false,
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
        let wrap = if words.wrap { area.width } else { f64::MAX };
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
        let mut pen = area.left + (area.width - line.width) * paragraph.align;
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
    let shrink = number(fit.and_then(|fit| fit.attr("fontScale"))).map_or(1.0, |v| v / 100_000.0);
    // What the body's own list style says of its first level.
    let style = body
        .child("lstStyle")
        .and_then(|style| style.child("lvl1pPr"));
    let style_run = style.and_then(|style| style.child("defRPr"));
    let paragraphs = body.children.iter().filter(|child| child.name == "p");
    paragraphs
        .map(|node| {
            let properties = node.child("pPr");
            let stated = |name: &str| {
                let own = properties.and_then(|properties| properties.attr(name));
                own.or_else(|| style.and_then(|style| style.attr(name)))
            };
            let spacing = |name: &str| {
                let of = |node: Option<&Node>| {
                    let spacing = node?.child(name)?;
                    let percent = spacing.child("spcPct").and_then(|pct| pct.attr("val"));
                    number(percent).map(|percent| percent / 100_000.0)
                };
                of(properties).or_else(|| of(style))
            };
            let mut paragraph = Paragraph {
                align: match stated("algn") {
                    Some("ctr") => 0.5,
                    Some("r") => 1.0,
                    _ => 0.0,
                },
                line: spacing("lnSpc").unwrap_or(1.0),
                size: 18.0 * shrink,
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
            paragraph
        })
        .collect()
}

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
        let op = wordart("HH", "Arial", fonts, AREA, true, 12.0, Color::BLACK);
        let Op::Letters { contours, .. } = op else {
            panic!("letters");
        };
        let xs = || contours.iter().flatten().map(|point| point.x);
        assert!(xs().fold(f64::MAX, f64::min) < 108.0);
        assert!(xs().fold(f64::MIN, f64::max) > 172.0);
    }
}
