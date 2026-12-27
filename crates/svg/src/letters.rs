//! The outlines of the host's fonts, for a drawing that is not an SVG.
//!
//! An office shape names a font family for its words, and carries no glyphs, exactly
//! as an SVG does; the families are looked up in the same database. A host with no
//! font at all gives `None`, and the caller draws its own letters.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, GlyphId, MetadataProvider};
use usvg::fontdb::{Database, Family, Query, Stretch, Style, Weight, ID};

use resvg::usvg;

/// A point, in ems: x to the right of the pen, y below the baseline.
pub type Point = (f64, f64);

/// A letter: how far it moves the pen, and its outline.
#[derive(Debug, Clone, Default)]
pub struct Letter {
    pub advance: f64,
    pub contours: Vec<Vec<Point>>,
}

/// A family's face, and how far it reaches from the baseline, in ems.
#[derive(Debug, Clone, Copy)]
pub struct Face {
    id: ID,
    pub ascent: f64,
    pub descent: f64,
    pub leading: f64,
}

/// The families that stand in for one the host lacks: those cut to the same widths
/// first, then whatever has letters.
const STAND_INS: [(&str, &[&str]); 6] = [
    ("calibri", &["Carlito"]),
    ("cambria", &["Caladea"]),
    ("arial", &["Liberation Sans", "Arimo"]),
    ("helvetica", &["Arial", "Liberation Sans"]),
    ("times new roman", &["Liberation Serif", "Tinos"]),
    ("courier new", &["Liberation Mono", "Cousine"]),
];
const LAST: [&str; 5] = [
    "Arial",
    "Liberation Sans",
    "DejaVu Sans",
    "Noto Sans",
    "Helvetica",
];

/// Families with the letters a Latin font lacks.
const WIDE: [&str; 9] = [
    "Segoe UI",
    "Segoe UI Symbol",
    "Microsoft YaHei",
    "MS Gothic",
    "Malgun Gothic",
    "Noto Sans CJK SC",
    "Arial Unicode MS",
    "Droid Sans Fallback",
    "DejaVu Sans",
];

fn query(fonts: &Database, family: &str, bold: bool, italic: bool) -> Option<ID> {
    // A document can write a family's name in its own case; the database cannot.
    static NAMES: OnceLock<HashMap<String, String>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let names = fonts.faces().flat_map(|face| face.families.iter());
        names
            .map(|(name, _)| (name.to_lowercase(), name.clone()))
            .collect()
    });
    // A heavy or a narrow cut is a family to a document, and to the database a
    // weight or a width of one.
    const CUTS: [(&str, Weight, Stretch); 7] = [
        ("black", Weight::BLACK, Stretch::Normal),
        ("light", Weight::LIGHT, Stretch::Normal),
        ("semilight", Weight(350), Stretch::Normal),
        ("medium", Weight::MEDIUM, Stretch::Normal),
        ("semibold", Weight::SEMIBOLD, Stretch::Normal),
        ("demi", Weight::SEMIBOLD, Stretch::Normal),
        ("narrow", Weight::NORMAL, Stretch::Condensed),
    ];
    let family = family.to_lowercase();
    let (family, weight, stretch) = match names.get(&family) {
        Some(family) => (family, Weight::NORMAL, Stretch::Normal),
        None => {
            let (family, cut) = family.rsplit_once(' ')?;
            let (_, weight, stretch) = CUTS.iter().find(|(name, ..)| *name == cut)?;
            (names.get(family)?, *weight, *stretch)
        }
    };
    fonts.query(&Query {
        families: &[Family::Name(family)],
        weight: if bold {
            weight.max(Weight::BOLD)
        } else {
            weight
        },
        stretch,
        style: if italic { Style::Italic } else { Style::Normal },
    })
}

impl Face {
    /// The face `family` names, or the nearest the host has.
    pub fn find(family: &str, bold: bool, italic: bool) -> Option<Face> {
        type Found = Mutex<HashMap<(String, bool, bool), Option<Face>>>;
        static FOUND: OnceLock<Found> = OnceLock::new();
        let key = (family.trim().to_lowercase(), bold, italic);
        let found = FOUND.get_or_init(Mutex::default);
        if let Some(face) = found.lock().ok()?.get(&key) {
            return *face;
        }
        let face = Face::look_up(&key.0, bold, italic);
        let mut held = found.lock().ok()?;
        // A document can name families without end.
        if held.len() < 1_024 {
            held.insert(key, face);
        }
        face
    }

    fn look_up(family: &str, bold: bool, italic: bool) -> Option<Face> {
        let fonts = super::fonts();
        let stand_ins = STAND_INS
            .iter()
            .find(|(name, _)| *name == family)
            .map_or(&[][..], |(_, others)| others);
        let id = std::iter::once(&family)
            .chain(stand_ins)
            .chain(&LAST)
            .find_map(|name| query(&fonts, name, bold, italic))
            .or_else(|| fonts.faces().next().map(|face| face.id))?;
        fonts.with_face_data(id, |data, index| {
            let font = FontRef::from_index(data, index).ok()?;
            let metrics = font.metrics(Size::new(1.0), LocationRef::default());
            Some(Face {
                id,
                ascent: f64::from(metrics.ascent),
                descent: f64::from(-metrics.descent),
                leading: f64::from(metrics.leading.max(0.0)),
            })
        })?
    }

    /// The letters of `text`, one for each character. One this face lacks is another
    /// family's, or a blank where no family has it.
    pub fn letters(&self, text: &str) -> Vec<Letter> {
        let mut letters: Vec<Option<Letter>> = self
            .read(text.chars())
            .unwrap_or_else(|| vec![None; text.chars().count()]);
        if letters.iter().any(Option::is_none) {
            for family in WIDE {
                let missing: Vec<usize> = (0..letters.len())
                    .filter(|at| letters[*at].is_none())
                    .collect();
                if missing.is_empty() {
                    break;
                }
                let Some(id) = query(&super::fonts(), family, false, false) else {
                    continue;
                };
                let characters: Vec<char> = text.chars().collect();
                let other = Face { id, ..*self };
                let Some(found) = other.read(missing.iter().map(|at| characters[*at])) else {
                    continue;
                };
                for (at, letter) in missing.into_iter().zip(found) {
                    letters[at] = letter;
                }
            }
        }
        letters
            .into_iter()
            .map(|letter| {
                letter.unwrap_or(Letter {
                    advance: 0.5,
                    contours: Vec::new(),
                })
            })
            .collect()
    }

    fn read(&self, characters: impl Iterator<Item = char>) -> Option<Vec<Option<Letter>>> {
        super::fonts().with_face_data(self.id, |data, index| {
            let font = FontRef::from_index(data, index).ok()?;
            let charmap = font.charmap();
            let widths = font.glyph_metrics(Size::new(1.0), LocationRef::default());
            let outlines = font.outline_glyphs();
            let mut known: HashMap<char, Option<Letter>> = HashMap::new();
            let read = |character: char| {
                let glyph = charmap
                    .map(character)
                    .filter(|glyph| *glyph != GlyphId::NOTDEF)?;
                let mut pen = Pen::default();
                if let Some(outline) = outlines.get(glyph) {
                    let settings = DrawSettings::unhinted(Size::new(1.0), LocationRef::default());
                    outline.draw(settings, &mut pen).ok()?;
                }
                Some(Letter {
                    advance: f64::from(widths.advance_width(glyph)?),
                    contours: pen.contours,
                })
            };
            Some(
                characters
                    .map(|c| known.entry(c).or_insert_with(|| read(c)).clone())
                    .collect(),
            )
        })?
    }
}

/// Collects an outline as polygons, its curves cut into short lines.
#[derive(Default)]
struct Pen {
    contours: Vec<Vec<Point>>,
}

const STEPS: u32 = 6;

impl Pen {
    fn push(&mut self, x: f64, y: f64) {
        if let Some(contour) = self.contours.last_mut() {
            contour.push((x, -y));
        }
    }

    fn at(&self) -> Point {
        let last = self.contours.last().and_then(|contour| contour.last());
        last.map_or((0.0, 0.0), |(x, y)| (*x, -*y))
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.contours.push(Vec::new());
        self.push(x.into(), y.into());
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.push(x.into(), y.into());
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let from = self.at();
        let (cx, cy, x, y) = (f64::from(cx), f64::from(cy), f64::from(x), f64::from(y));
        for step in 1..=STEPS {
            let t = f64::from(step) / f64::from(STEPS);
            let u = 1.0 - t;
            let mix = |a: f64, b: f64, c: f64| u * u * a + 2.0 * u * t * b + t * t * c;
            self.push(mix(from.0, cx, x), mix(from.1, cy, y));
        }
    }

    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        let from = self.at();
        let [ax, ay, bx, by, x, y] = [ax, ay, bx, by, x, y].map(f64::from);
        for step in 1..=STEPS {
            let t = f64::from(step) / f64::from(STEPS);
            let u = 1.0 - t;
            let mix = |a: f64, b: f64, c: f64, d: f64| {
                u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
            };
            self.push(mix(from.0, ax, bx, x), mix(from.1, ay, by, y));
        }
    }

    fn close(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a host's fonts look like is its own; what holds everywhere is checked,
    /// and a host with none answers `None`.
    #[test]
    fn a_letter_stands_on_the_baseline() {
        let Some(face) = Face::find("Arial", false, false) else {
            return;
        };
        assert!(face.ascent > 0.5 && face.descent > 0.0);
        let letters = face.letters("H i");
        assert_eq!(letters.len(), 3);
        assert!(letters[0].advance > letters[2].advance, "H is wider than i");
        assert!(letters[1].contours.is_empty(), "a space has no outline");
        let heights = letters[0].contours.iter().flatten().map(|point| point.1);
        let (top, foot) = heights.fold((0.0f64, -9.0f64), |(top, foot), y| {
            (top.min(y), foot.max(y))
        });
        assert!((-0.9..-0.5).contains(&top), "{top}");
        assert!(foot.abs() < 0.02, "{foot}");
    }

    #[test]
    fn an_unknown_family_and_letter_still_answer() {
        let Some(face) = Face::find("No Such Family", true, true) else {
            return;
        };
        assert_eq!(face.letters("\u{10FFFE}").len(), 1);
    }
}
