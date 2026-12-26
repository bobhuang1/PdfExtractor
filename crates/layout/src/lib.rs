//! Layout analysis: lines, blocks, columns, reading order, labels, tables.
//!
//! Input is the flat span list a content stream produces — one span per text
//! run, in drawing order. Output is the ordered list of elements a reader would
//! perceive, which is what the Docling JSON should contain.
//!
//! The pipeline is:
//!
//! 1. **Rows** — spans that share a baseline band are merged. A bold word inside
//!    a sentence, and the cells of a table row, each become one row.
//! 2. **Runs** — a row is cut wherever adjacent spans are more than a space
//!    apart. This is what keeps two columns apart: their lines share a baseline,
//!    so a column gutter has to be recognised inside the row, not between rows.
//! 3. **Tables** — a run of consecutive rows with the same number of aligned
//!    runs is a table, found *before* the cut so that no vertical whitespace
//!    band can tear its columns apart. The page's own **rules** are part of the
//!    question, because the two things they are read for look alike: a note block
//!    at the foot of a page is a marker column and a text column, two rows of it,
//!    and a number in the first — which is exactly a two-column table. The rule
//!    the page drew above its notes is not part of any table it appears to
//!    introduce, so a candidate standing in the page's foot *under a rule* is
//!    left as the rows it is and reaches the footnote pass (step 8).
//! 4. **Recursive XY-cut** — the page is split on whitespace bands that no run
//!    crosses; a vertical band between two groups of runs is a column gutter.
//!    Leaves are visited in reading order (a split along x gives left column
//!    then right).
//! 5. **Paragraphs** — within a leaf, a line that stops short of the right edge
//!    *while the next starts full* ends a paragraph, which is how justified and
//!    ragged text both signal it. A first-line indent starts one too.
//! 6. **Labels** — font size relative to the body size separates headings, and
//!    literal prefixes separate captions and list items. A sideways stamp in the
//!    page's margin is furniture, not a heading.
//!
//! Pictures are interleaved into the reading order rather than appended, so a
//! figure lands where it appears on the page.
//!
//! 7. **Furniture** — a second pass over the whole document ([`mark_furniture`])
//!    labels the running heads, footers and page numbers, which no single page
//!    can be asked about: a page number is one only because the next page has
//!    one too.
//!
//! 8. **Footnotes** — a third pass over the whole document ([`mark_footnotes`])
//!    labels the notes a page sets at its foot, by the two marks that make one:
//!    the **rule** the page drew above them and the **marker** a note opens
//!    with, which the body of the page also uses. It runs *after* the furniture,
//!    and cannot take a page number from it: a note is the document's text (it
//!    is the label `footnote`, not a furniture label) and a page number is the
//!    page's.

use std::collections::HashMap;
use std::ops::Range;

mod furniture;

pub use furniture::{
    is_furniture_label, mark_footnotes, mark_furniture, PageElements, FOOTNOTE_BAND, FURNITURE_BAND,
};

/// A text run as extracted from a content stream, in points, top-left origin.
#[derive(Debug, Clone)]
pub struct Span {
    pub text: String,
    pub bbox: [f64; 4],
    pub font_size: f64,
    /// The run is rotated or sheared. It then shares no baseline with the
    /// horizontal text around it, however much their boxes overlap.
    pub rotated: bool,
    /// Every glyph in the run is bold: the font is a bold face, or its text is
    /// stroked as well as filled.
    pub bold: bool,
    /// The run's text was read by OCR from the page's pixels, not taken from its
    /// own glyphs. A recogniser measures a line's size from the box it drew, and
    /// that box moves with the page, so its estimate is not the page's type.
    pub ocr: bool,
}

/// A heading the document's own outline names, for one page.
///
/// The outline is the author's table of contents: it says a line is a heading
/// and how deep it sits, which is structure the page's font sizes do not have
/// to agree with. Matching is on the words, not the box, so a heading that the
/// content stream merged into its following paragraph is still found.
#[derive(Debug, Clone, PartialEq)]
pub struct HeadingHint {
    pub title: String,
    /// 1 for a top-level bookmark, 2 for its children, and so on.
    pub level: i32,
}

/// One cell of a table the page's own vertical rules place on a grid.
#[derive(Debug, Clone, PartialEq)]
pub struct TableCell {
    pub text: String,
    /// Grid row the cell starts in, counted from the top.
    pub start_row: usize,
    /// Grid column the cell starts in, counted from the left.
    pub start_col: usize,
    /// Columns the cell covers: more than one is a cell merged across them.
    pub col_span: usize,
    /// Whether the table's own heavier rule marks this cell's row a header.
    pub column_header: bool,
}

/// A ruled table's cells on the grid its vertical rules draw.
///
/// Rows of text alone cannot say where their cells sit: a merged cell is one
/// text box covering two columns, and the columns it covers are the boundaries
/// the page did *not* draw between them. The grid is that geometry, resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct TableGrid {
    pub num_rows: usize,
    pub num_cols: usize,
    /// Every cell that is the table's own: a slot a spanning cell covers is not
    /// a cell, exactly as in a `GridTable` built from markup.
    pub cells: Vec<TableCell>,
}

/// One element in reading order.
#[derive(Debug, Clone, PartialEq)]
pub enum Element {
    Text {
        text: String,
        label: String,
        /// Heading depth, when a numbered heading made it discoverable.
        level: Option<i32>,
        /// List bullet or numbering, removed from `text`.
        marker: Option<String>,
        bbox: [f64; 4],
    },
    Table {
        rows: Vec<Vec<String>>,
        /// The grid the page's vertical rules place the cells on, when every row
        /// of the table fits a slot of it. `None` for a table the page did not
        /// draw boundaries for: its rows are all it has.
        grid: Option<TableGrid>,
        bbox: [f64; 4],
    },
    /// `index` refers to the caller's own picture list.
    Picture { index: usize, bbox: [f64; 4] },
}

/// How far apart two spans may sit and still be one run.
///
/// Below a column gutter and well above a word space, so a table cell or a
/// neighbouring column becomes its own run. Prose never approaches it.
const RUN_GAP_EM: f64 = 1.5;

/// Two short OCR lines at one edge with this much leading between them are two
/// items, not one paragraph.
///
/// A recogniser measures a line's size from the box it drew, and a deskew moves
/// that box by a fraction of a point; the paragraph rule then keeps the pair
/// together on a half-point size change, which is the box's noise rather than the
/// page's type (C249). The leading is the page's own and does not move with the
/// turn. Only OCR lines take this rule: a form's caption rows are lines on the
/// same leading, and C252 measured the rule splitting `irs_f1040`'s form when it
/// read every page instead of the ones OCR read.
///
/// A label's box is trimmed to the words it holds, so the page's ordinary leading
/// reads wide against it: the corpus's one-line pages measure 0.44 em (`20_small_print`)
/// and its `Date:`/`Pages:` pair 0.52 em, while a paragraph on a 1.2 leading
/// measures 0.30. The 1.3-leading paragraph page sits at 0.40, which is why a line
/// that fills its column takes [`OCR_WRAPPED_GAP`] instead: its box covers an
/// ascender and a descender, and the same leading reads narrower against it.
const OCR_LABEL_GAP: f64 = 0.4;

/// The same leading rule for two OCR lines where either one fills its column.
///
/// A line of many words draws the tallest box its type can draw, so the page's own
/// leading reads lower against it than against a short label; the 1.3-leading
/// paragraph page measures 0.40 em against these boxes and `14_title`'s three
/// separate sentences 0.50, so the cut sits between them (C311).
const OCR_WRAPPED_GAP: f64 = 0.45;

/// How much of the page's width a line has to run across to be a line of a column.
///
/// A wrapped line of a paragraph reaches the column's edge; a label or a form's
/// caption stops where its words do. The corpus's labels are all under 0.38 of the
/// page's width and its wrapped lines all over 0.46, so the two kinds are told
/// apart by shape and not by the reading (C311).
const COLUMN_LINE_SHARE: f64 = 0.45;

/// A longer cell than this makes a row prose: tables hold short entries, prose
/// columns hold sentences, and the two are otherwise geometrically identical.
const MAX_CELL_CHARS: usize = 25;

/// How far a column's left edge may wander and still count as one column.
const COLUMN_TOLERANCE: f64 = 6.0;

/// How closely a hanging indent's continuation lines have to repeat one left edge
/// to be that entry's continuations rather than a ragged block.
const HANGING_INDENT_TOLERANCE: f64 = 1.0;

/// How far in from a leaf's own left edge an entry's first line may stand and
/// still begin that entry.
///
/// Six tenths of an em: an entry numbered `[10]` stands a hair left of one
/// numbered `[1]`, and a paragraph's first line is indented a full em or more.
const HANGING_INDENT_BASE: f64 = 0.6;

/// How much of the page's width a line has to run across to be a line that wrapped.
///
/// A continuation line exists because the line above it ran out of room at its
/// column's edge, and that line is a line of prose: even the narrow column of a
/// two-column page is more than a quarter of the page. A short label standing in a
/// column stopped where its words ended, so nothing wrapped off it.
const WRAPPED_LINE_SHARE: f64 = 0.25;

/// How thick a rule has to be to mark a table's header row.
///
/// A grid's hairlines are half a point to a point; the rule a table sets under
/// its header is drawn heavier than them, and that weight is the only mark on
/// the page that says the row above it is a header rather than a record.
const HEADER_RULE_THICKNESS: f64 = 1.2;

/// How far below a row's own box a header rule may stand and still be that
/// row's separator: a rule sits in the space between two rows, not inside one.
const HEADER_RULE_GAP_EM: f64 = 0.8;

/// How much of the group's height each side of a suspected gutter has to cover
/// before the split is read as two columns.
///
/// Below this, the "gutter" is only the left margin: a page-footer stamp in the
/// margin would then be read *before* the heading at the top of the page, which
/// is exactly backwards.
const COLUMN_COVERAGE: f64 = 0.25;

/// How far into a page's left or right edge a sideways block may stand and still
/// count as its margin.
///
/// A rotated block *inside* the text is a table's cells or a sideways heading and
/// is read as the document; one standing in the outer edge is a stamp, which is
/// the page's own — `arxiv_attention.pdf`'s `arXiv:1706.03762v7` begins 3% in from
/// the left of a 612 pt page. Docling files those as `page_header`, and so do we.
const MARGIN_STAMP: f64 = 0.1;

/// One span inside a row, with the geometry a table needs.
#[derive(Debug, Clone)]
struct Cell {
    left: f64,
    right: f64,
    text: String,
    /// The size this cell's own span is set in. A row's size is the largest of its
    /// cells', which is the wrong answer for the one question the size is asked across
    /// a gutter: which of the two columns is the heading.
    size: f64,
    /// Every glyph of this cell is bold. A row is not bold or not as a whole: a
    /// heading set beside another column's body text shares its baseline with
    /// non-bold cells, and the run it forms is still bold.
    bold: bool,
}

/// A baseline band: every span that shares a line on the page.
#[derive(Debug, Clone)]
struct Row {
    bbox: [f64; 4],
    font_size: f64,
    /// Every span in the row was drawn rotated or sheared. Such a row is
    /// furniture — a margin stamp, a watermark — and never the document title.
    rotated: bool,
    /// Every span in the row was read by OCR.
    ocr: bool,
    /// The row's spans, left to right, so cell x positions are real geometry
    /// rather than a guess from character counts.
    cells: Vec<Cell>,
}

impl Row {
    fn top(&self) -> f64 {
        self.bbox[1]
    }
    fn bottom(&self) -> f64 {
        self.bbox[3]
    }
}

/// One horizontally contiguous part of a row: the unit reading order works on.
#[derive(Debug, Clone)]
struct Run {
    bbox: [f64; 4],
    font_size: f64,
    text: String,
    /// The run is rotated or sheared, inherited from its row.
    rotated: bool,
    /// Every glyph in the run is bold, inherited from its row.
    bold: bool,
    /// The run's text came from OCR, inherited from its row.
    ocr: bool,
    /// Index of the row this run came from, so runs can be grouped into lines.
    row: usize,
    /// This run came from a row [`runs_of`] cut at the page's gutter, so it is one
    /// column's line rather than half of a visual line. Only a cut row is read that way:
    /// an ordinary gap between a line's words is not a column, and treating it as one
    /// fragments every paragraph on the page.
    cut: bool,
}

impl Run {
    fn left(&self) -> f64 {
        self.bbox[0]
    }
    fn top(&self) -> f64 {
        self.bbox[1]
    }
}

/// A unit of reading order: either a whole table or a single run.
#[derive(Debug, Clone)]
struct Block {
    bbox: [f64; 4],
    kind: BlockKind,
}

#[derive(Debug, Clone)]
enum BlockKind {
    Table {
        rows: Vec<Vec<String>>,
        /// The grid the page's vertical rules place the cells on, when they do.
        grid: Option<TableGrid>,
    },
    Run(Run),
    /// The rows of a note block the page's rule marks out: one vector per *row*, so that
    /// each note reaches the paragraphing on its own. They stay one block because they
    /// are one thing on the page (the rule says so, and the XY-cut must not separate
    /// them), and one paragraph per note is what keeps the second note's marker at the
    /// front of the second note.
    Notes(Vec<Vec<Run>>),
}

fn union_bbox(items: impl Iterator<Item = [f64; 4]>) -> [f64; 4] {
    let mut bbox = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for item in items {
        bbox[0] = bbox[0].min(item[0]);
        bbox[1] = bbox[1].min(item[1]);
        bbox[2] = bbox[2].max(item[2]);
        bbox[3] = bbox[3].max(item[3]);
    }
    bbox
}

/// Join a row of adjacent spans, restoring the spaces a producer expressed by
/// repositioning text rather than by writing a space character.
fn join_cells(cells: &[&Cell], font_size: f64) -> String {
    let mut text = String::new();
    let mut previous_right: Option<f64> = None;
    for cell in cells {
        if let Some(right) = previous_right {
            // A cell break after a compound's own hyphen is the word's break, not two
            // words: `Batch-` + `Normalized` is `Batch-Normalized`, and the gap the page
            // leaves there is wide enough that joining with a space read `Batch- Normalized`
            // (`math_batchnorm`'s section heading).
            let compound = text.ends_with('-')
                && cell
                    .text
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_uppercase() || c.is_ascii_digit());
            if cell.left - right > 0.2 * font_size && !text.ends_with(' ') && !compound {
                text.push(' ');
            }
        }
        text.push_str(&cell.text);
        previous_right = Some(cell.right);
    }
    text.trim_end().to_string()
}

/// Merge spans that share a baseline into rows.
fn to_rows(spans: &[Span]) -> Vec<Row> {
    let mut ordered: Vec<&Span> = spans.iter().filter(|s| !s.text.trim().is_empty()).collect();
    ordered.sort_by(|a, b| {
        a.bbox[1]
            .partial_cmp(&b.bbox[1])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(
                a.bbox[0]
                    .partial_cmp(&b.bbox[0])
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
    });

    // Each row with the band it covers so far, so a long row is not measured again
    // for every span that joins it. A row's spans all share one direction.
    let mut rows: Vec<(Vec<&Span>, f64, f64)> = Vec::new();
    for span in ordered {
        if let Some((row, top, bottom)) = rows.last_mut() {
            // Two spans share a row when they overlap vertically by more than half of
            // the smaller one, and read the same way.
            let overlap = bottom.min(span.bbox[3]) - top.max(span.bbox[1]);
            let smallest = (*bottom - *top).min(span.bbox[3] - span.bbox[1]);
            if overlap > 0.5 * smallest && overlap > 0.0 && row[0].rotated == span.rotated {
                *top = top.min(span.bbox[1]);
                *bottom = bottom.max(span.bbox[3]);
                row.push(span);
                continue;
            }
        }
        rows.push((vec![span], span.bbox[1], span.bbox[3]));
    }

    rows.into_iter()
        .map(|(mut row, _, _)| {
            row.sort_by(|a, b| {
                a.bbox[0]
                    .partial_cmp(&b.bbox[0])
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let bbox = union_bbox(row.iter().map(|s| s.bbox));
            let font_size = row
                .iter()
                .map(|s| s.font_size)
                .fold(0.0_f64, f64::max)
                .max(1.0);
            let cells: Vec<Cell> = row
                .iter()
                .map(|s| Cell {
                    left: s.bbox[0],
                    right: s.bbox[2],
                    text: s.text.trim().to_string(),
                    size: s.font_size,
                    bold: s.bold,
                })
                .collect();
            let rotated = row.iter().all(|s| s.rotated);
            let ocr = row.iter().all(|s| s.ocr);
            Row {
                bbox,
                font_size,
                rotated,
                ocr,
                cells,
            }
        })
        .collect()
}

/// The narrowest band the page's two columns may share: anything narrower is the space
/// between two words of one line.
const GUTTER_MIN_WIDTH: f64 = 5.0;

/// How far a box may stand from the band and still be on its side.
const GUTTER_TOLERANCE: f64 = 0.5;

/// The blank band a page's columns share: everything left of `left` is the left column,
/// everything right of `right` the right one.
#[derive(Debug, Clone, Copy)]
struct Gutter {
    left: f64,
    right: f64,
}

impl Gutter {
    /// Which column a box belongs to: `Some(true)` on the left, `Some(false)` on the
    /// right, `None` for one that reaches across the band — a title, an abstract, an
    /// algorithm box. Such a box is not cut: it is one thing, placed by its own y.
    fn side(&self, bbox: [f64; 4]) -> Option<bool> {
        if bbox[2] <= self.right + GUTTER_TOLERANCE {
            Some(true)
        } else if bbox[0] >= self.left - GUTTER_TOLERANCE {
            Some(false)
        } else {
            None
        }
    }
}

/// The page's column gutter, if it has one.
///
/// A band in the middle of the page, at least [`GUTTER_MIN_WIDTH`] wide, with the page's
/// own prose running down both sides of it for a quarter of its height and at most half its
/// rows reaching across. The rows that do reach across — a title, an abstract, an algorithm
/// box — are why this is not a place to cut the page: they are one thing each. It is a
/// place to cut a *row*, which is what [`runs_of`] does with it.
fn page_gutter(
    rows: &[Row],
    groupings: &[(Range<usize>, Rows)],
    page_size: [f64; 2],
) -> Option<Gutter> {
    if rows.len() < 8 {
        return None;
    }
    let top = rows.iter().map(|r| r.bbox[1]).fold(f64::INFINITY, f64::min);
    let bottom = rows
        .iter()
        .map(|r| r.bbox[3])
        .fold(f64::NEG_INFINITY, f64::max);
    let height = bottom - top;
    if height <= 0.0 {
        return None;
    }
    // A table's own columns are boundaries in the page's middle too; the gutter is a
    // boundary the page's *prose* shares, so the table's rows are left out of the
    // question.
    let in_a_table = |index: usize| {
        groupings
            .iter()
            .any(|(range, kind)| *kind == Rows::Table && range.contains(&index))
    };
    let prose: Vec<&Row> = rows
        .iter()
        .enumerate()
        .filter(|(index, _)| !in_a_table(*index))
        .map(|(_, row)| row)
        .collect();
    if prose.len() < 8 {
        return None;
    }
    let extent = |side: &[&Row]| {
        let top = side.iter().map(|r| r.bbox[1]).fold(f64::INFINITY, f64::min);
        let bottom = side
            .iter()
            .map(|r| r.bbox[3])
            .fold(f64::NEG_INFINITY, f64::max);
        (bottom - top).max(0.0)
    };
    // The gutter is the middle of the page's widest blank band: the x whose nearest piece of
    // text on either side is furthest away. A cell that reaches across the candidate x is a
    // full-width span, counted rather than allowed to win the search, since its box overlaps
    // the band by construction.
    let mut best: Option<(f64, usize, Gutter)> = None;
    let mut at = page_size[0] * 0.25;
    let end = page_size[0] * 0.75;
    while at <= end {
        let mut nearest = f64::INFINITY;
        let mut crossings = 0usize;
        let mut left: Vec<&Row> = Vec::new();
        let mut right: Vec<&Row> = Vec::new();
        for row in &prose {
            let mut crossing = false;
            let mut on_the_left = false;
            let mut on_the_right = false;
            for cell in &row.cells {
                if cell.left < at - 0.5 && cell.right > at + 0.5 {
                    crossing = true;
                } else if cell.right <= at {
                    nearest = nearest.min(at - cell.right);
                    on_the_left = true;
                } else {
                    nearest = nearest.min(cell.left - at);
                    on_the_right = true;
                }
            }
            if crossing {
                crossings += 1;
            }
            if !crossing && on_the_left {
                left.push(row);
            }
            if !crossing && on_the_right {
                right.push(row);
            }
        }
        // A gutter is a band the page's *rows* share: the left column's line and the right
        // column's line stand on the same baselines down the page. A ragged right edge that
        // leaves a blank corridor at one x has text on its left in every row, so nothing is
        // flushed against both of its sides, and `paired` is what tells the two apart.
        let paired = left
            .iter()
            .filter(|row| right.iter().any(|other| other.top() == row.top()))
            .count();
        if nearest.is_finite()
            && nearest * 2.0 >= GUTTER_MIN_WIDTH
            && crossings * 2 <= prose.len()
            && paired * 4 >= prose.len()
            && extent(&left) >= COLUMN_COVERAGE * height
            && extent(&right) >= COLUMN_COVERAGE * height
        {
            let better = match best {
                None => true,
                Some((widest, fewest, _)) => {
                    nearest > widest + 0.05 || (nearest > widest - 0.05 && crossings < fewest)
                }
            };
            if better {
                best = Some((
                    nearest,
                    crossings,
                    Gutter {
                        left: at - nearest,
                        right: at + nearest,
                    },
                ));
            }
        }
        at += 0.5;
    }
    best.map(|(_, _, band)| band)
}

/// Is this row set unevenly across the gutter, with a heading on one side of it?
///
/// A heading beside the other column's line is bold and set at the body's size or larger,
/// and the two sides of the row are set at different sizes. The space between the heading's
/// own words can be wider than the gutter (`math_batchnorm` sets them 1.5 em apart across a
/// 1.0 em gutter), so nothing about the gap can decide this: the bold cell and the size
/// are what say the two sides are two things.
fn heading_across(row: &Row, band: Gutter, body_size: f64) -> bool {
    // A side is "all bold" or it is not: a bold word inside a sentence is not a heading,
    // and a heading set beside the other column's line is bold end to end.
    let mut left: Option<(f64, bool)> = None;
    let mut right: Option<(f64, bool)> = None;
    for cell in &row.cells {
        // The side is where the cell *starts*: a box that reaches past the band is a cell
        // of the column it began in, not a box that spans the page.
        let side = if cell.left < band.left - GUTTER_TOLERANCE {
            &mut left
        } else {
            &mut right
        };
        *side = Some(match *side {
            None => (cell.size, cell.bold),
            Some((size, bold)) => (size.max(cell.size), bold && cell.bold),
        });
    }
    let (Some(left), Some(right)) = (left, right) else {
        return false;
    };
    let left_is_a_heading = left.1 && left.0 >= body_size - 0.5;
    let right_is_a_heading = right.1 && right.0 >= body_size - 0.5;
    // The heading's side is set larger than the other column's line, and the other
    // column's line is not bold at all: that is the two sides being two things.
    (left_is_a_heading && left.0 > right.0 + 0.5 && !right.1)
        || (right_is_a_heading && right.0 > left.0 + 0.5 && !left.1)
}

/// Cut a row into runs wherever a gap that only a layout boundary produces
/// appears. A column gutter lives here: the neighbouring column's line shares
/// this baseline, so nothing between rows can detect it.
///
/// The gutter is also cut for on its own account: on a row a heading is set across
/// ([`heading_across`]), and on every row of a grid the page's own gutter says is its two
/// columns ([`reads_as_columns`], passed as `two_columns`). The first makes the heading one
/// run on its side of the band, and [`join_wrapped_headings`] joins its second line to it;
/// the second reads the two columns' lines apart, which is what a "table" of them is not.
fn runs_of(
    row: &Row,
    row_index: usize,
    gutter: Option<Gutter>,
    body_size: f64,
    two_columns: bool,
) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    let mut current: Vec<&Cell> = Vec::new();
    let break_at = RUN_GAP_EM * row.font_size;
    let cut_at_gutter = gutter.filter(|band| two_columns || heading_across(row, *band, body_size));
    for cell in &row.cells {
        let far_enough = current
            .last()
            .is_some_and(|previous| cell.left - previous.right >= break_at);
        // The cut is placed by where the cells *start*, not by where the last one ends: the
        // fonts these pages are set in declare no widths, so a box can reach past the gutter
        // into the other column (C38's finding) and a gap test would never fire.
        let at_the_gutter = cut_at_gutter.is_some_and(|band| {
            current.last().is_some_and(|previous| {
                cell.left >= band.left - GUTTER_TOLERANCE
                    && previous.left < band.left - GUTTER_TOLERANCE
            })
        });
        if far_enough || at_the_gutter {
            runs.push(finish_run(&current, row, row_index, false));
            current.clear();
        }
        current.push(cell);
    }
    if !current.is_empty() {
        runs.push(finish_run(&current, row, row_index, false));
    }
    if cut_at_gutter.is_some() {
        for run in &mut runs {
            run.cut = true;
        }
    }
    runs
}

/// The length past which a cell is a line of prose rather than an entry of a table: a
/// table's columns hold numbers, labels and short phrases, and a page's columns hold lines.
const PROSE_CELL_CHARS: usize = 30;

/// Is this run of rows a table, or the page's two columns read across?
///
/// A table sets its cells inside one column of the page, or spans the page with cells that
/// reach across the gutter between the columns. A page set in two columns puts a cell on
/// each side of its own gutter on *every* row of a band and nothing crossing it, and that is
/// what the grid was found from: the page's columns are the table's columns.
///
/// The band alone is not enough — a table's own column boundary can stand at the page's
/// gutter (`math_batchnorm`'s network table does, on a page whose prose is two columns) —
/// so the cells have to be *lines* as well: at least half of them longer than
/// [`PROSE_CELL_CHARS`]. A real table's cells are entries, and its grid is kept.
/// `tracemonkey` builds seven such grids over its prose — its abstract's two columns and
/// four sections whose heading stands beside the neighbouring column's line.
fn reads_as_columns(rows: &[Row], band: Gutter) -> bool {
    let mut cells = 0usize;
    let mut long = 0usize;
    for row in rows {
        let mut left = false;
        let mut right = false;
        for cell in &row.cells {
            match band.side([cell.left, row.bbox[1], cell.right, row.bbox[3]]) {
                Some(true) => left = true,
                Some(false) => right = true,
                // A cell that reaches across the band is the table's own — a header, a
                // merged row — and a table with one is a table.
                None => return false,
            }
            if !cell.text.trim().is_empty() {
                cells += 1;
                long += usize::from(cell.text.chars().count() > PROSE_CELL_CHARS);
            }
        }
        if !(left && right) {
            return false;
        }
    }
    2 * long >= cells
}

/// Join a heading's second line to its first across the other column's line.
///
/// A heading that wraps has its two lines in one column, with the neighbouring column's
/// lines on the same baselines, so the second line reaches the paragraphing as a run of its
/// own with a run of the other column standing between the two. Walking past those is what
/// makes the heading one item: the words are the same either way, and one `section_header`
/// is what the page means.
fn join_wrapped_headings(blocks: &mut Vec<Block>, gutter: Gutter, body_size: f64) {
    let run = |block: &Block| match &block.kind {
        BlockKind::Run(run) => Some(run.clone()),
        _ => None,
    };
    let mut index = 0;
    while index < blocks.len() {
        let Some(head) = run(&blocks[index]) else {
            index += 1;
            continue;
        };
        if !head.bold || head.font_size < body_size - 0.5 {
            index += 1;
            continue;
        }
        let Some(on_left) = gutter.side(head.bbox) else {
            index += 1;
            continue;
        };
        // The heading wrapped: the other column's line stands between its two halves, and
        // that is the only thing that makes this a join and not two headings one above the
        // other. A heading that did not wrap has no far-side line between it and the line
        // under it, so nothing here touches it.
        let mut at = index + 1;
        while at < blocks.len() {
            match run(&blocks[at]) {
                Some(other) if gutter.side(other.bbox) == Some(!on_left) => at += 1,
                _ => break,
            }
        }
        // The second line is usually indented a little, and a marker on it would make it
        // a heading of its own, so the words and the side are what decide, not the edge.
        let joined = at > index + 1
            && blocks.get(at).and_then(run).is_some_and(|next| {
                next.bold
                    && (next.font_size - head.font_size).abs() <= 0.5
                    && next.left() - head.left() >= 0.6 * body_size
                    && gutter.side(next.bbox) == Some(on_left)
                    && !next.text.trim_end().ends_with('.')
            });
        if !joined {
            index += 1;
            continue;
        }
        let next = run(&blocks[at]).expect("checked");
        let bbox = union_bbox([head.bbox, next.bbox].into_iter());
        let mut merged = head.clone();
        merged.text = String::new();
        continue_text(&mut merged.text, head.text.trim_end());
        continue_text(&mut merged.text, next.text.trim_start());
        merged.bbox = bbox;
        blocks[index] = Block {
            bbox: merged.bbox,
            kind: BlockKind::Run(merged),
        };
        blocks.remove(at);
        index += 1;
    }
}

fn finish_run(cells: &[&Cell], row: &Row, row_index: usize, cut: bool) -> Run {
    Run {
        bbox: union_bbox(
            cells
                .iter()
                .map(|c| [c.left, row.bbox[1], c.right, row.bbox[3]]),
        ),
        // The run's own size, not the row's: a row cut at the gutter holds a heading and
        // the other column's body line, and the row's size is the largest of the two. A
        // run that carried the row's size would read the body line as a heading.
        font_size: cells
            .iter()
            .map(|c| c.size)
            .fold(0.0_f64, f64::max)
            .max(1.0),
        text: join_cells(cells, row.font_size),
        rotated: row.rotated,
        bold: cells.iter().all(|cell| cell.bold),
        ocr: row.ocr,
        row: row_index,
        cut,
    }
}

/// Could this row be a table row? Short entries, at least two of them.
fn is_table_row(row: &Row) -> bool {
    row.cells.len() >= 2
        && row.cells.iter().all(|c| !c.text.is_empty())
        && row
            .cells
            .iter()
            .any(|c| c.text.chars().count() <= MAX_CELL_CHARS)
}

/// Does `row` continue the table that `first` started?
fn continues_table(first: &Row, previous: &Row, row: &Row) -> bool {
    if row.cells.len() != first.cells.len() || row.cells.iter().any(|c| c.text.is_empty()) {
        return false;
    }
    // A table is contiguous: the next row cannot be half a page away.
    if row.top() - previous.bottom() > 3.0 * first.font_size {
        return false;
    }
    first
        .cells
        .iter()
        .zip(&row.cells)
        .all(|(a, b)| (a.left - b.left).abs() <= COLUMN_TOLERANCE)
}

/// Does a cell begin with a number? A column of those is what makes a grid a
/// table rather than a paragraph with a hanging indent.
fn is_numeric_cell(text: &str) -> bool {
    text.split_whitespace()
        .next()
        .unwrap_or_default()
        .trim_start_matches(|c: char| !c.is_ascii_alphanumeric())
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_digit())
}

/// Whether a run of rows is a **note block** rather than the grid it looks like: a
/// marker column — every row opening with a cell of one or two characters, the
/// superscript a note is referred to by (`3`, `∗`, `†`) — and text beside it.
///
/// Which is what a note block *is*: the marker is not a column of data, it is the mark
/// that ties the note to the text it is a note to, and the rows after it are lines of the
/// page's text rather than records. A grid whose first column is a description and whose
/// second is an amount (`irs_f1040.pdf`'s field lines, `8 Additional income from Schedule
/// 1, line 10 . . . | 8`) is not a note block however much the page's rules make it look
/// like one, and keeps its grid.
fn is_note_block(rows: &[Row]) -> bool {
    rows.iter()
        .all(|row| row.cells.len() >= 2 && is_marker_cell(&row.cells[0].text))
        && rows.iter().any(|row| {
            row.cells[1..]
                .iter()
                .map(|cell| cell.text.chars().count())
                .sum::<usize>()
                >= 16
        })
}

/// Whether a cell holds the marker a note opens with rather than a word.
///
/// One or two characters: a superscript number up to `99`, or the symbol a document uses
/// for its notes — including one our reading got wrong (`†` that came out as `y`, which
/// is the marker column all the same).
/// Whether a text is a bibliography entry's: an author list's comma and a four-digit year.
fn looks_like_an_entry(text: &str) -> bool {
    // The comma of the first author's initials stands within the first 20 characters of every
    // entry (`Axelrod, A.`, `Bengio, Y., Simard, P.`); the year can be anywhere, because the
    // styles in the corpus put it in brackets after the authors or at the end of the entry.
    // Measured over the corpus, a comma anywhere in the paragraph is 45% precise and this
    // 70%: a body paragraph that mentions a year usually reaches its first comma later.
    text.chars().take(20).any(|c| c == ',')
        && text
            .split(|c: char| !c.is_ascii_digit())
            .any(|run| run.len() == 4 && (run.starts_with("19") || run.starts_with("20")))
}

/// The run of consecutive paragraphs that is a page's reference list, if it has one.
///
/// A bibliography's entries are each a block of their own, so no paragraph rule sees them as a
/// list — they reach the reading pages apart, one leaf each. C137 measured where the corpus's
/// `list_item` gap is and it is here: `math_seq2seq` 29 entries, `math_layernorm` 32,
/// `arxiv_attention` 20, and we read every one as a paragraph. Three in a row at one left edge,
/// each with an author list's comma and a year, is what a reference list is and what a paragraph
/// is not.
fn reference_list(elements: &[Element]) -> Vec<usize> {
    let mut list = Vec::new();
    let mut run: Vec<usize> = Vec::new();
    for (index, element) in elements.iter().enumerate() {
        let Element::Text {
            text, label, bbox, ..
        } = element
        else {
            run.clear();
            continue;
        };
        let entry = label == "paragraph" && looks_like_an_entry(text);
        let same_edge = run.last().is_some_and(|last| {
            let Element::Text { bbox: last, .. } = &elements[*last] else {
                return false;
            };
            (last[0] - bbox[0]).abs() <= COLUMN_TOLERANCE
        });
        if entry && (run.is_empty() || same_edge) {
            run.push(index);
        } else {
            if run.len() >= 3 {
                list.extend(run.iter().copied());
            }
            run.clear();
            if entry {
                run.push(index);
            }
        }
    }
    if run.len() >= 3 {
        list.extend(run.iter().copied());
    }
    list
}

fn is_marker_cell(text: &str) -> bool {
    let marker = text.trim();
    !marker.is_empty() && marker.chars().count() <= 2 && !marker.contains(char::is_whitespace)
}

/// The longest line a display equation may be.
///
/// Longer than any display equation the corpus holds and shorter than a line of
/// prose: a paragraph that happens to contain an equals sign is not a formula.
const FORMULA_MAX_CHARS: usize = 90;

/// The words an equation may contain whole — function names and the parts of a
/// model they are applied to.
///
/// A word outside this list makes the line prose: `softmax` is what an equation
/// calls a function, `because` is what a sentence is made of.
const FORMULA_WORDS: [&str; 16] = [
    "softmax",
    "sigmoid",
    "tanh",
    "log",
    "exp",
    "max",
    "min",
    "concat",
    "attention",
    "where",
    "head",
    "heads",
    "model",
    "input",
    "output",
    "layer",
];

/// Words that make a line prose whatever else it holds.
///
/// A display equation has no sentence around it; a line that says `for` or
/// `the` is a sentence (or an algorithm's step), even when it carries an `=`.
const PROSE_WORDS: [&str; 31] = [
    "the", "and", "for", "with", "from", "this", "that", "are", "was", "were", "its", "not", "do",
    "end", "if", "then", "else", "while", "return", "each", "to", "of", "in", "on", "at", "by",
    "or", "is", "be", "we", "it",
];

/// The shape every display equation has, whatever its operations.
///
/// Short, ending no sentence, made of symbols, numbers and short names rather
/// than words, and free of the marks a producer's mis-decoded font leaves (`<`,
/// `>`, `?`, `#`, `$`, `%`, `&`, brackets, backslashes) — an arrow written `<-`
/// or `->` is the one place those are allowed.
fn formula_shaped(line: &str) -> bool {
    if line.is_empty() || line.chars().count() > FORMULA_MAX_CHARS {
        return false;
    }
    if line.ends_with(['.', ':', ';', ',', '!', '?']) {
        return false;
    }
    if !line.contains("<-")
        && !line.contains("->")
        && line.chars().any(|c| "<>?$%&{}[]\\".contains(c))
    {
        return false;
    }
    for word in line.split(|c: char| !c.is_alphabetic()) {
        if word.is_empty() {
            continue;
        }
        let lower = word.to_ascii_lowercase();
        if PROSE_WORDS.contains(&lower.as_str()) {
            return false;
        }
        if word.chars().count() >= 4 && !FORMULA_WORDS.contains(&lower.as_str()) {
            return false;
        }
    }
    true
}

/// The shape of an equation that is set apart from the prose, rather than of one that
/// reads as an equation on its own.
///
/// [`formula_shaped`] is deliberately strict, and C140 measured the three things that
/// keep a real display out of it: a bracket (a flattened subscript leaves one), the
/// 90-character cap (a GAN objective is longer than a line of prose and still an
/// equation) and one deep model name (`pdata`). This is that test with those three
/// relaxed and nothing else: a bracket is a mark here, not a mis-decoding, one unknown
/// word is a name rather than a sentence, and length is no evidence at all — the
/// position is what says the line is a display (see [`paragraphs_in`]). The marks a
/// font that has lost its mapping leaves stay disqualifying: `math_seq2seq`'s and
/// `tracemonkey`'s code pages write `4:<8+=7/,<6:F+?564#0D1(23#` where the page has
/// bytes, and that line is indented and short exactly as a display is.
fn set_apart_equation_shaped(line: &str) -> bool {
    let line = line.trim();
    if line.is_empty() || line.ends_with(['.', ':', ';', ',', '!', '?']) {
        return false;
    }
    if line.chars().any(|c| "<>?$%&{}\\".contains(c)) {
        return false;
    }
    let mut unknown = 0;
    for word in line.split(|c: char| !c.is_alphabetic()) {
        if word.is_empty() {
            continue;
        }
        let lower = word.to_ascii_lowercase();
        if PROSE_WORDS.contains(&lower.as_str()) {
            return false;
        }
        if word.chars().count() >= 4 && !FORMULA_WORDS.contains(&lower.as_str()) {
            unknown += 1;
            if unknown > 1 {
                return false;
            }
        }
    }
    true
}

/// Whether a line carries an equation rather than a piece of one.
///
/// A display equation says something about something: it has a relation with an
/// operand on each side (`=`, `≤`, `→`, `<-`) or it names a function call. The
/// pieces a page sets on lines of their own beside an equation — a radical
/// (`√`), an index under a sum (`i=1`), a lone arrow (`−→`) or a continuation
/// that opens with its operator (`= 0`) — carry none of that, and labelling them
/// as formulas turns one equation into several empty ones.
fn carries_equation(text: &str) -> bool {
    let line = text.trim();
    let Some(first) = line.chars().next() else {
        return false;
    };
    // A line that opens with an operator has no left-hand side: it is the rest
    // of the equation above it, not an equation.
    if "=+−-×÷*/),]}".contains(first) {
        return false;
    }
    // An index under a sum or a product is a piece: `i=1`, `j =1`, `t=1`.
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if !tokens.is_empty() && tokens.iter().all(|token| is_index_piece(token)) {
        return false;
    }
    // A single symbol, or a mark with one letter under it, is a piece too.
    if line.chars().filter(|c| c.is_alphanumeric()).count() < 3 {
        return false;
    }
    if names_a_call(line) {
        return true;
    }
    line.contains('=')
        || line.chars().any(|c| NOTATION_MARKS.contains(c))
        || line.contains("<-")
        || line.contains("->")
}

/// Whether a token is an index assignment — one letter naming a running
/// position (`i=1`) — rather than an equation's operand assignment.
fn is_index_piece(token: &str) -> bool {
    let token = token.trim_matches(|c: char| !c.is_alphanumeric() && c != '=');
    let Some((name, value)) = token.split_once('=') else {
        return false;
    };
    name.chars().count() == 1
        && name.chars().all(|c| c.is_alphabetic())
        && !value.is_empty()
        && value.chars().all(|c| c.is_ascii_digit())
}

/// Whether a line is a display equation: the text a formula item should hold.
///
/// A display equation is [`formula_shaped`] and [`carries_equation`] —
/// `L(w) = (y - wx)^2` and `w <- w - a * dL/dw` are, `The loss is x = y.` and
/// `2: for k = 1 : : : K do` are not, and neither is a lone `√` or `i=1`.
fn is_formula_line(text: &str) -> bool {
    let line = text.trim();
    formula_shaped(line) && carries_equation(line)
}

/// Whether a line is a displayed expression that only names a function call.
///
/// `ℓ / F2(F1(u; Θ1); Θ2)` has no `=` and no operator of its own: the call of a
/// named function is what says it is notation. That is a weaker signal than
/// [`is_formula_line`], so it is accepted only where the prose before it has
/// already stopped (see [`split_display_equation`]) and never for a whole line
/// of body text.
fn is_expression_line(text: &str) -> bool {
    let line = text.trim();
    formula_shaped(line) && carries_equation(line) && names_a_call(line)
}

/// Words a line of prose ends with before an equation set on the same baseline.
///
/// A sentence that reaches its equation through `is` or `of` is still a sentence;
/// the split is for the case where the prose has already stopped — a heading that
/// names the equation it introduces (`1 Introduction ℓ / F2(…)`) — not for a clause
/// with a formula on the end.
const PROSE_ENDINGS: [&str; 40] = [
    "the", "a", "an", "of", "to", "in", "on", "at", "for", "with", "by", "as", "is", "are", "was",
    "were", "be", "been", "being", "and", "or", "but", "from", "than", "that", "this", "these",
    "those", "its", "their", "we", "it", "not", "which", "where", "when", "if", "then", "so",
    "such",
];

/// The TeX operators and arrows that make a suffix notation rather than words.
const NOTATION_MARKS: &str = "∑∫√∂∇≤≥→∏±×÷";

/// Split a line that carries a display equation after its prose.
///
/// A heading can name its equation on the same baseline (`1 Introduction ℓ /
/// F2(F1(u; Θ1); Θ2)`), and a paragraph's equation can be set beside it in a
/// second column; in both the equation is a display of its own, not the tail of
/// a sentence. The split is the **first** point where the rest of the line is a
/// display equation ([`is_formula_line`]) and the part before it has stopped
/// being a sentence: it ends in a word a sentence does not end with before a
/// formula, and the rest does not begin with a word a sentence begins with.
/// A suffix must also carry notation a sentence would not — a digit, a TeX
/// operator, a function call or an arrow — so `x = y` at the end of prose is
/// not enough to make one.
fn split_display_equation(text: &str) -> Option<(String, String)> {
    for (at, _) in text.char_indices().filter(|(_, c)| c.is_whitespace()) {
        let prefix = text[..at].trim_end();
        let suffix = text[at..].trim_start();
        if prefix.is_empty() || suffix.is_empty() {
            continue;
        }
        if !(is_formula_line(suffix) || is_expression_line(suffix))
            || !prose_stops_before_equation(prefix)
            || !heading_prefix(prefix)
        {
            continue;
        }
        if !notation_starts(suffix) {
            continue;
        }
        return Some((prefix.to_string(), suffix.to_string()));
    }
    None
}

/// Whether the prose before a display is a heading rather than a sentence.
///
/// The split is narrow on purpose: only a section heading introducing its
/// equation — a number and a few words (`1 Introduction`, `3 Normalization via
/// Mini-Batch`) — is cut from the display. A paragraph that ends in notation
/// stays whole: measured over the corpus, cutting those apart moved rows from
/// the reference's side to ours without reading more text.
fn heading_prefix(prefix: &str) -> bool {
    let words: Vec<&str> = prefix.split_whitespace().collect();
    let Some(first) = words.first() else {
        return false;
    };
    let number = first.trim_end_matches('.');
    let numbered = !number.is_empty()
        && number.chars().next().is_some_and(|c| c.is_ascii_digit())
        && number.chars().all(|c| c.is_ascii_digit() || c == '.');
    numbered && words.len() <= 8 && prefix.chars().filter(|c| c.is_alphabetic()).count() >= 2
}

/// Whether a line names a function call — an identifier immediately followed by
/// `(` — which is how a displayed expression with no equals sign is written.
fn names_a_call(line: &str) -> bool {
    line.char_indices().any(|(at, c)| {
        c == '('
            && line[..at]
                .chars()
                .next_back()
                .is_some_and(|before| before.is_alphanumeric())
    })
}

/// Whether the prose before an equation has stopped: it has words at all, and
/// its last one is not the connector a sentence uses to lead into a formula.
fn prose_stops_before_equation(prefix: &str) -> bool {
    let Some(last) = prefix.split_whitespace().last() else {
        return false;
    };
    let last = last
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_ascii_lowercase();
    if PROSE_ENDINGS.contains(&last.as_str()) {
        return false;
    }
    // The prose has to end in a word, not a statement's semicolon or an
    // operator, and hold nothing only code writes: `for (int i = 0; i < 100;`
    // is a loop, not a heading with an equation after it.
    if !prefix
        .chars()
        .next_back()
        .is_some_and(|c| c.is_alphabetic())
    {
        return false;
    }
    if prefix.chars().any(|c| "<>{}[]\\$%&;".contains(c)) {
        return false;
    }
    prefix.chars().filter(|c| c.is_alphabetic()).count() >= 2
}

/// Whether an equation's first tokens are notation rather than the start of a
/// sentence: a lowercase word with no function call and no digit after it is
/// prose, not an equation.
fn notation_starts(suffix: &str) -> bool {
    let first = suffix.split_whitespace().next().unwrap_or_default();
    let lower = first.chars().next().is_some_and(|c| c.is_ascii_lowercase());
    if lower && !first.contains('(') && !first.chars().any(|c| c.is_ascii_digit()) {
        return false;
    }
    suffix
        .chars()
        .any(|c| c.is_ascii_digit() || NOTATION_MARKS.contains(c))
        || suffix.contains('(')
        || suffix.contains("<-")
        || suffix.contains("->")
}

/// What a run of rows turned out to be, once the page's own marks had their say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rows {
    /// A table: a grid whose columns the XY-cut must not tear apart.
    Table,
    /// The notes a page set at its foot: rows that look like a grid and are not one, and
    /// that the paragraphing must not merge into each other.
    Notes,
}

/// The runs of rows layout has to handle as a unit, in top-down order: tables, and the
/// note blocks that look exactly like them.
///
/// `rules` and `page_size` are the page's own marks, and they are what keeps a page's
/// **notes** out of the table list. A note block is a marker column and a text column, two
/// rows of it, with a number in the first — which is a two-column table by every test
/// below, and is why the numbers alone cannot decide it (`math_seq2seq.pdf` page 4's
/// `3 | http://www.statmt.org/…` and `4 | Implementations are available…`). What separates
/// the two readings is the rule the page drew above its notes: it stands where a table's
/// top border would, and a page does not draw one above a table. A candidate standing in
/// the page's foot *under a rule* is therefore the page's notes — handed on as rows, to be
/// cut into runs and reach the footnote pass, which reads that same rule.
///
/// The page's **vertical** rules are read the other way round: they are a ruled
/// table's column boundaries, asked about one row's own band, because that is
/// where a merge shows — the boundary between two merged cells is not drawn
/// through the band of the row that merges them, and the row it is missing from
/// draws one cell there instead of two.
fn groupings_in(
    rows: &[Row],
    rules: &[[f64; 4]],
    vertical_rules: &[[f64; 4]],
    page_size: [f64; 2],
) -> Vec<(Range<usize>, Rows)> {
    let mut found = Vec::new();
    let mut i = 0;
    while i < rows.len() {
        let mut end = i;
        if is_table_row(&rows[i]) {
            end = i + 1;
            // When the page's vertical rules cross the first row, they say where
            // the table's columns are. A later row then continues it by its cells
            // landing in those columns, however many boundaries it draws itself:
            // a merged row draws fewer, and is still a row of the same table.
            let columns = ruled_columns(&rows[i], vertical_rules)
                .filter(|columns| cells_fit(&rows[i], columns));
            while end < rows.len() {
                let previous = &rows[end - 1];
                let next = &rows[end];
                let near = next.top() - previous.bottom() <= 3.0 * rows[i].font_size;
                let continues = match &columns {
                    Some(columns) => near && continues_ruled(columns, next, vertical_rules),
                    None => continues_table(&rows[i], previous, next),
                };
                if !continues {
                    break;
                }
                end += 1;
            }
        }
        // Two aligned rows are also what a footnote marker and its text look
        // like (`†  Work performed...`). A real two-row table carries at least
        // one number; missing a small table costs its grid, inventing one
        // corrupts prose.
        let enough = end - i >= 3
            || (end - i == 2
                && rows[i..end]
                    .iter()
                    .any(|r| r.cells.iter().any(|c| is_numeric_cell(&c.text))));
        let ruled_note = enough && is_note_block(&rows[i..end]) && {
            let bbox = union_bbox(rows[i..end].iter().map(|r| r.bbox));
            furniture::in_the_foot(bbox, page_size[1])
                && furniture::rule_above(bbox, rules, page_size[1])
        };
        match (enough, ruled_note) {
            (false, _) => i += 1,
            (true, false) => {
                found.push((i..end, Rows::Table));
                i = end;
            }
            // The rows are consumed either way: nothing inside a note block is the start
            // of a table.
            (true, true) => {
                found.push((i..end, Rows::Notes));
                i = end;
            }
        }
    }
    found
}

/// An uncovered band on one axis that splits blocks into two non-empty groups.
/// The x positions of the vertical rules the page draws across this row's band,
/// left to right: the cell boundaries of a ruled table row.
///
/// `None` unless the band has at least two of them: one rule is a margin mark,
/// not a column boundary.
fn ruled_columns(row: &Row, vertical_rules: &[[f64; 4]]) -> Option<Vec<f64>> {
    let mut xs: Vec<f64> = vertical_rules
        .iter()
        .filter(|rule| rule[3] > row.top() + 0.5 && rule[1] < row.bottom() - 0.5)
        .map(|rule| rule[0])
        .collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    // Two rules a hair apart are one boundary, drawn twice.
    xs.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    (xs.len() >= 2).then_some(xs)
}

/// Whether every cell of the row sits in its own slot between `boundaries`,
/// with one cell per slot.
///
/// The tolerance is under a point: a cell's text is set inside its cell with a
/// few points of padding, so text that begins left of the boundary it was
/// assigned is not in that slot at all.
fn cells_fit(row: &Row, boundaries: &[f64]) -> bool {
    row.cells.len() + 1 == boundaries.len()
        && row.cells.iter().enumerate().all(|(i, cell)| {
            cell.left >= boundaries[i] - 0.5
                && cell.left < boundaries[i + 1]
                && cell.right <= boundaries[i + 1] + 0.5
        })
}

/// Could `row` continue a table whose columns are `ruled`? Its own boundaries
/// have to be a subset of them: a merged row draws fewer, never different, ones.
fn continues_ruled(ruled: &[f64], row: &Row, vertical_rules: &[[f64; 4]]) -> bool {
    ruled_columns(row, vertical_rules).is_some_and(|own| {
        cells_fit(row, &own)
            && own
                .iter()
                .all(|x| ruled.iter().any(|c| (c - x).abs() < 1.0))
    })
}

/// The row a table's own heavier rule marks as its header: the number of the row
/// whose box stands just above such a rule. `0` when the page draws no rule
/// heavier than a hairline — the reading a table with no header line has always
/// had.
fn header_row(rows: &[Row], rules: &[[f64; 4]]) -> usize {
    let table = union_bbox(rows.iter().map(|row| row.bbox));
    let width = table[2] - table[0];
    for (index, row) in rows.iter().enumerate() {
        let marked = rules.iter().any(|rule| {
            let thickness = (rule[3] - rule[1]).abs();
            if thickness < HEADER_RULE_THICKNESS {
                return false;
            }
            // The rule has to run under the table, not across another part of
            // the page that happens to share its height.
            let overlap = rule[2].min(table[2]) - rule[0].max(table[0]);
            if overlap <= 0.5 * width {
                return false;
            }
            (0.0..=HEADER_RULE_GAP_EM * row.font_size).contains(&(rule[1] - row.bottom()))
        });
        if marked {
            return index;
        }
    }
    0
}

/// Place a run of ruled rows on the grid their vertical rules draw, when every
/// row's cells fit a slot of it.
///
/// `None` when the drawing does not place the table: an unruled table keeps its
/// flat rows, and so does one whose vertical rules disagree with its text. That
/// is the whole fallback — a failed grid costs nothing, because the rows are
/// read exactly as they were before there was a grid to put them on.
fn ruled_table_grid(
    rows: &[Row],
    vertical_rules: &[[f64; 4]],
    rules: &[[f64; 4]],
) -> Option<TableGrid> {
    let mut columns: Vec<f64> = Vec::new();
    let mut per_row: Vec<Vec<f64>> = Vec::new();
    for row in rows {
        let own =
            ruled_columns(row, vertical_rules).filter(|boundaries| cells_fit(row, boundaries))?;
        for x in &own {
            if !columns.iter().any(|c| (c - x).abs() < 1.0) {
                columns.push(*x);
            }
        }
        per_row.push(own);
    }
    columns.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let num_cols = columns.len().checked_sub(1)?;
    // One slot between two rules is a box, not a grid: a table needs a column
    // boundary between its left and right edges.
    if num_cols < 2 {
        return None;
    }
    let header = header_row(rows, rules);
    let mut cells = Vec::new();
    for (start_row, own) in per_row.iter().enumerate() {
        for (i, cell) in rows[start_row].cells.iter().enumerate() {
            let start_col = columns.iter().position(|c| (c - own[i]).abs() < 1.0)?;
            let end = columns.iter().position(|c| (c - own[i + 1]).abs() < 1.0)?;
            if end <= start_col {
                return None;
            }
            cells.push(TableCell {
                text: cell.text.clone(),
                start_row,
                start_col,
                col_span: end - start_col,
                column_header: start_row == header,
            });
        }
    }
    Some(TableGrid {
        num_rows: rows.len(),
        num_cols,
        cells,
    })
}

fn find_split(blocks: &[&Block], axis: Axis, min_gap: f64) -> Option<(Vec<usize>, Vec<usize>)> {
    let (start, end) = match axis {
        Axis::X => (0, 2),
        Axis::Y => (1, 3),
    };
    // A clear band runs from the furthest end so far to the next start, so one walk
    // over the blocks in order of their starts finds every one of them.
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by(|a, b| blocks[*a].bbox[start].total_cmp(&blocks[*b].bbox[start]));
    let mut widest: Option<(f64, usize, f64)> = None;
    // The furthest end, and the first block in the page's own order that has it.
    let mut far = (f64::NEG_INFINITY, usize::MAX);
    for index in order {
        let near = blocks[index].bbox[start];
        let gap = near - far.0;
        if far.1 != usize::MAX && far.0 < near && gap >= min_gap {
            // Of two bands as wide as each other, the one after the earlier block.
            let better = widest
                .is_none_or(|(width, first, _)| gap > width || (gap == width && far.1 < first));
            if better {
                widest = Some((gap, far.1, (far.0 + near) / 2.0));
            }
        }
        let last = blocks[index].bbox[end];
        if last > far.0 {
            far = (last, index);
        } else if last == far.0 {
            far.1 = far.1.min(index);
        }
    }
    let (_, _, mid) = widest?;
    let (before, after): (Vec<usize>, Vec<usize>) =
        (0..blocks.len()).partition(|index| blocks[*index].bbox[end] <= mid);
    (!before.is_empty() && !after.is_empty()).then_some((before, after))
}

#[derive(Clone, Copy)]
enum Axis {
    X,
    Y,
}

/// Do both sides of a vertical split span enough of the group's height to be
/// columns rather than a margin stamp beside the body text?
fn both_cover_the_height(before: &[usize], after: &[usize], refs: &[&Block]) -> bool {
    let extent = |side: &[usize]| {
        let top = side
            .iter()
            .map(|i| refs[*i].bbox[1])
            .fold(f64::INFINITY, f64::min);
        let bottom = side
            .iter()
            .map(|i| refs[*i].bbox[3])
            .fold(f64::NEG_INFINITY, f64::max);
        (bottom - top).max(0.0)
    };
    let total = extent(&(0..refs.len()).collect::<Vec<_>>());
    total > 0.0
        && extent(before) >= COLUMN_COVERAGE * total
        && extent(after) >= COLUMN_COVERAGE * total
}

/// Recursive XY-cut. Returns groups of block indices in reading order.
fn xy_cut(blocks: &[Block], min_x_gap: f64, min_y_gap: f64, depth: usize) -> Vec<Vec<usize>> {
    fn recurse(
        blocks: &[Block],
        indices: Vec<usize>,
        min_x_gap: f64,
        min_y_gap: f64,
        depth: usize,
        out: &mut Vec<Vec<usize>>,
    ) {
        if indices.len() <= 1 || depth > 24 {
            out.push(indices);
            return;
        }
        let refs: Vec<&Block> = indices.iter().map(|i| &blocks[*i]).collect();
        // Columns first: a gutter that no run crosses is the strongest signal,
        // but only when both sides of it actually run down the page.
        let split = find_split(&refs, Axis::X, min_x_gap)
            .filter(|(before, after)| both_cover_the_height(before, after, &refs))
            .or_else(|| find_split(&refs, Axis::Y, min_y_gap));
        match split {
            Some((before, after)) => {
                let take = |group: Vec<usize>| {
                    group
                        .into_iter()
                        .map(|local| indices[local])
                        .collect::<Vec<_>>()
                };
                recurse(blocks, take(before), min_x_gap, min_y_gap, depth + 1, out);
                recurse(blocks, take(after), min_x_gap, min_y_gap, depth + 1, out);
            }
            None => out.push(indices),
        }
    }

    let mut out = Vec::new();
    recurse(
        blocks,
        (0..blocks.len()).collect(),
        min_x_gap,
        min_y_gap,
        depth,
        &mut out,
    );
    out
}

/// Strip a leading bullet or numbering, returning the marker and the rest.
fn split_marker(text: &str) -> Option<(String, String)> {
    let trimmed = text.trim_start();
    let bullets = [
        '\u{2022}', '\u{25cf}', '\u{25aa}', '\u{2013}', '\u{2014}', '*', '-',
    ];
    if let Some(first) = trimmed.chars().next() {
        if bullets.contains(&first) {
            let rest = trimmed[first.len_utf8()..].trim_start();
            if !rest.is_empty() {
                return Some((first.to_string(), rest.to_string()));
            }
        }
    }
    // Numbering such as `1.`, `2)`, `iv.`, and the multi-level `1.2` that needs
    // no trailing separator. At most three digits, so a year like `2019.` is not
    // mistaken for a list number.
    let word: String = trimmed.chars().take_while(|c| !c.is_whitespace()).collect();
    if word.len() >= 2 && word.len() <= 8 {
        let digits = word.chars().filter(|c| c.is_ascii_digit()).count();
        let core = word.trim_end_matches(['.', ')', '(']);
        // A numbering segment does not start with a zero, so a decimal such as
        // `0.9` on a chart axis is not mistaken for a list number.
        let segments: Vec<&str> = core.split('.').collect();
        let numbered_segments = segments
            .iter()
            .all(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) && !s.starts_with('0'));
        let dotted = !core.is_empty()
            && digits <= 3
            && numbered_segments
            && core.chars().all(|c| c.is_ascii_digit() || c == '.');
        let roman =
            digits == 0 && !core.is_empty() && core.chars().all(|c| "ivxlcdmIVXLCDM".contains(c));
        let terminates = word.ends_with('.') || word.ends_with(')');
        // A dotted prefix is self-terminating: `1.2 Method` needs no dot after.
        if (dotted && (terminates || core.contains('.'))) || (roman && terminates) {
            let rest = trimmed[word.len()..].trim_start();
            if !rest.is_empty() {
                return Some((word, rest.to_string()));
            }
        }
    }
    None
}

/// Heading depth from a numbering prefix like `2.1 ` or `III.`.
///
/// Depth is the number of dot-separated parts, not the number of digits: `10.2`
/// is a second-level heading.
fn heading_level(marker: Option<&str>) -> i32 {
    let marker = marker.unwrap_or_default();
    let parts = marker
        .trim_end_matches(['.', ')', '('])
        .split('.')
        .filter(|p| !p.trim().is_empty())
        .count();
    parts.max(1) as i32
}

/// Is this marker a section number rather than a list number?
///
/// `3.1` numbers a subsection; `1.` or a bullet numbers an item. Inside a
/// paragraph of prose the distinction has to come from the marker, because a
/// section heading and a list item are otherwise the same size.
fn is_section_number(marker: &str) -> bool {
    let trimmed = marker.trim_end_matches(['.', ')', '(']);
    let parts: Vec<&str> = trimmed.split('.').collect();
    parts.len() >= 2
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

fn starts_with_word(text: &str, words: &[&str]) -> bool {
    let lower = text.trim_start().to_ascii_lowercase();
    words.iter().any(|w| {
        // `is_none_or` is newer than this crate's MSRV, and `map_or(true, ..)`
        // trips a newer clippy lint, so the match says exactly what is meant.
        lower.starts_with(w)
            && !matches!(lower[w.len()..].chars().next(), Some(c) if c.is_alphanumeric())
    })
}

/// Join a paragraph's lines, undoing end-of-line hyphenation.
/// Continue `out` with `text`, deciding what stands between them.
///
/// A hyphen at the end of `out` is the line's own break, not the word's, when the next
/// word starts in lowercase — `hyphen-` + `ation` is `hyphenation`. A compound's own
/// hyphen continues with a capital or a digit and keeps it, with no space: `Batch-` +
/// `Normalized` is `Batch-Normalized`, which is what `math_batchnorm`'s section heading
/// is set as, over two lines and as one item.
fn continue_text(out: &mut String, text: &str) {
    if out.is_empty() {
        out.push_str(text);
        return;
    }
    if out.ends_with('-') {
        match text.chars().next() {
            Some(c) if c.is_lowercase() => {
                out.pop();
                out.push_str(text);
                return;
            }
            Some(c) if c.is_uppercase() || c.is_ascii_digit() => {
                out.push_str(text);
                return;
            }
            _ => {}
        }
    }
    if !out.ends_with(' ') && !text.starts_with(' ') {
        out.push(' ');
    }
    out.push_str(text);
}

fn join_lines(lines: &[String]) -> String {
    let mut out = String::new();
    for line in lines {
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        if out.is_empty() {
            out.push_str(text);
            continue;
        }
        continue_text(&mut out, text);
    }
    out
}

/// A row for paragraph purposes: the runs sharing a baseline, joined.
struct LogicalLine {
    bbox: [f64; 4],
    font_size: f64,
    text: String,
    rotated: bool,
    /// Every glyph on the line is bold.
    bold: bool,
    /// Every run on the line came from OCR.
    ocr: bool,
    /// One of the runs this line is made of came from a row cut at the page's gutter.
    cut: bool,
}

/// The words of a heading, with case, spacing and punctuation removed.
///
/// PDF extraction inserts spaces from glyph placement and small-caps headings
/// arrive as `B ACKGROUND`, so only the letters and digits are compared.
fn outline_key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// Find an outline title at the start or end of a paragraph and split it off.
///
/// Only whole lines take part: a title that ends in the middle of a line cannot
/// be given the heading's own box without guessing at where the glyphs stop, so
/// it is left in the paragraph. A title that is the whole group forces the whole
/// group to the outline's level.
fn groups_with_outline<'a>(
    groups: Vec<Vec<&'a LogicalLine>>,
    hints: &mut Vec<HeadingHint>,
) -> Vec<(Vec<&'a LogicalLine>, Option<i32>)> {
    let mut out = Vec::new();
    for group in groups {
        match outline_split(&group, hints) {
            Some((0, end, level)) if end < group.len() => {
                out.push((group[..end].to_vec(), Some(level)));
                out.push((group[end..].to_vec(), None));
            }
            Some((start, end, level)) if start > 0 && end == group.len() => {
                out.push((group[..start].to_vec(), None));
                out.push((group[start..].to_vec(), Some(level)));
            }
            Some((_, _, level)) => out.push((group, Some(level))),
            None => out.push((group, None)),
        }
    }
    out
}

/// The split an unused outline title makes in `group`, as `(start, end, level)`.
fn outline_split(
    group: &[&LogicalLine],
    hints: &mut Vec<HeadingHint>,
) -> Option<(usize, usize, i32)> {
    for index in 0..hints.len() {
        let key = outline_key(&hints[index].title);
        // A one- or two-letter title matches too much prose to be a signal.
        if key.chars().count() < 4 {
            continue;
        }

        let mut acc = String::new();
        for (line, logical) in group.iter().enumerate() {
            acc.push_str(&outline_key(&logical.text));
            if acc == key {
                let level = hints.remove(index).level;
                return Some((0, line + 1, level));
            }
            if !key.starts_with(&acc) {
                break;
            }
        }

        let mut acc = String::new();
        for (line, logical) in group.iter().enumerate().rev() {
            acc = outline_key(&logical.text) + &acc;
            if acc == key {
                let level = hints.remove(index).level;
                return Some((line, group.len(), level));
            }
            if !key.ends_with(&acc) {
                break;
            }
        }
    }
    None
}

/// What the document, rather than the page, says about itself.
///
/// `title` is the name the file states (`/Info /Title`). `names_headings` is
/// C21's gate on **splitting**: a document whose own outline names its headings
/// keeps the paragraphs the outline laid out, and the shape rule does not cut a
/// bold line out of one. A line that is already its own block is still labelled
/// by its shape (C33): an outline names the numbered headings and not every
/// heading the page sets, so a bold standalone line the outline left as prose is
/// read as a heading.
#[derive(Clone, Copy, Default)]
pub struct DocumentHints<'a> {
    pub title: Option<&'a str>,
    pub names_headings: bool,
}

/// The edge a leaf's continuation lines are set at, when the leaf **is one entry
/// set with a hanging indent**: the entry starts at the leaf's own left edge and
/// every line under it stands a little in from it, at one x.
///
/// The shape is the leaf's own, which is what tells it from a **first-line
/// indent**: an indented paragraph's first line is the farthest left its own leaf
/// goes, so nothing under it is in from *it*, while a hanging entry's continuation
/// is. Read the wrong way round, a bibliography's continuation is taken for a
/// paragraph's opening and a multi-line entry comes apart into its lines.
///
/// The leaf may hold **several** entries, which is what a bibliography's page is:
/// a line back at the leaf's edge begins another entry, and every entry's
/// continuation stands at the one same x. C57 left such a leaf as it was, because
/// the shape cannot say which of its lines begins an entry — but it can: the line
/// that returns to the edge. `math_layernorm` pages 11–12 are the case, 32 entries
/// at x = 108 with their continuations at 118, every one of them read as a
/// paragraph that began with the *previous* entry's tail.
/// A leaf's hanging indent read: the x its continuations stand at, and whether the
/// leaf is a **run** of entries rather than one.
#[derive(Clone, Copy)]
struct Hanging {
    edge: f64,
    /// Several entries: the leaf is a reference list, so a line back at its edge is the
    /// next entry and an indented line is that entry going on, whatever the line above
    /// it measures.
    entries: bool,
}

fn hanging_edge(lines: &[LogicalLine], left: f64) -> Option<Hanging> {
    let first = lines.first()?;
    // The entry has to *start* at the leaf's edge: a leaf whose first line is
    // already in from its own edge is a paragraph indented on its first line. Half
    // an em of slack, because an entry numbered `[10]` stands a hair left of one
    // numbered `[1]`.
    if first.bbox[0] - left > HANGING_INDENT_BASE * first.font_size {
        return None;
    }
    let mut edge: Option<f64> = None;
    // How often a continuation returns to the edge. One return is a paragraph whose
    // neighbour is set with a first-line indent — the same three-geometry shape, and
    // a shape that is not this one; a run of entries returns from the indent again
    // and again.
    let mut returns = 0usize;
    let mut was_indented = false;
    // A run of entries is a run of bibliography entries, not of any paragraph that
    // hangs: the lines standing at the edge have to read as entries (an author list's
    // comma and a year), or a list of definitions set with a hanging indent would be
    // cut apart the same way. Measured over the corpus without this gate the split
    // earned 49 `list_item` agreements and cost 21 `text` ones.
    let mut entries = usize::from(looks_like_an_entry(&first.text));
    for line in &lines[1..] {
        let indent = line.bbox[0] - left;
        // A line back at the edge begins another entry, and that is the shape this
        // leaf is meant to have.
        if indent.abs() <= HANGING_INDENT_TOLERANCE {
            entries += usize::from(looks_like_an_entry(&line.text));
            if was_indented {
                returns += 1;
            }
            was_indented = false;
            continue;
        }
        was_indented = true;
        // A line set anywhere else belongs to the page rather than to this leaf — a
        // second column's line, or a nested block, which nothing here reads.
        if indent < HANGING_INDENT_BASE * line.font_size || indent >= 4.0 * line.font_size {
            return None;
        }
        match edge {
            // One x repeated is every entry's continuation; a second indent under it
            // is a nested block, and nothing here reads one.
            Some(at) if (line.bbox[0] - at).abs() > HANGING_INDENT_TOLERANCE => return None,
            Some(_) => {}
            None => edge = Some(line.bbox[0]),
        }
    }
    // One entry never returns to the edge (C57's shape); a run of entries returns
    // again and again. Exactly one return is the paragraph whose neighbour is
    // indented on its first line, and that shape is the indent rules' to read.
    if returns == 1 || (returns >= 2 && entries < 3) {
        return None;
    }
    Some(Hanging {
        edge: edge?,
        entries: returns >= 2,
    })
}

/// Group a leaf's runs into paragraphs, then label them.
///
/// `page_no`, `page_max` and `page_height` decide whether a block may be the
/// document title, and `title_taken` makes sure only the first one is.
fn paragraphs_in(
    runs: &[&Run],
    body_size: f64,
    page: PageType,
    gutter: Option<Gutter>,
    title_taken: &mut bool,
    hints: &mut Vec<HeadingHint>,
    document: DocumentHints<'_>,
) -> Vec<Element> {
    let page_no = page.number;
    let page_max = page.tallest;
    let page_size = page.size;
    if runs.is_empty() {
        return Vec::new();
    }
    let document_title = document.title;
    let names_headings = document.names_headings;
    let mut sorted: Vec<&Run> = runs.to_vec();
    sorted.sort_by(|a, b| {
        a.row.cmp(&b.row).then(
            a.left()
                .partial_cmp(&b.left())
                .unwrap_or(std::cmp::Ordering::Equal),
        )
    });

    // Runs that share a row are one visual line even when a gutter-looking gap
    // sits between them: the cut already decided that no column separates them — unless
    // it *is* the page's gutter, which [`runs_of`] cuts for a heading set across it. Two
    // runs on either side of that band are two columns' lines that share a baseline, not
    // one line, and joining them is what splices a heading into the column beside it.
    let across_the_band = |last: [f64; 4], run: &Run| {
        run.cut
            && gutter.is_some_and(|band| {
                last[2] <= band.right + GUTTER_TOLERANCE
                    && run.left() >= band.left - GUTTER_TOLERANCE
            })
    };
    // A change of face across a gap wide enough that [`runs_of`] cut the row there is
    // two things on one baseline, not one line whose words stand far apart. `tracemonkey`
    // sets `6.1 Calling Compiled Traces` 23.9 pt past the left column's line, well past
    // the row's own 1.5 em break (13.5 pt), and joining the two splices a heading into
    // the middle of the sentence it stands beside; the cut the row already has is what
    // the line must keep rather than undo.
    let two_faces = |last: [f64; 4], last_bold: bool, run: &Run| {
        run.bold
            && !last_bold
            && run.font_size >= body_size - 0.5
            && run.left() - last[2] >= RUN_GAP_EM * run.font_size
            && split_marker(&run.text).is_some_and(|(marker, _)| is_section_number(&marker))
    };
    // Two displays set on one baseline are two items, not one. The page separates them by
    // more than a word space — `math_layernorm` page 2 sets the three parts of one equation
    // across x = 155…504 at 2 em gaps — and the row cut already runs through those gaps, so
    // joining the runs back undoes it. A number the display carries (`(2)` at the margin) is
    // no equation and stays with the equation it numbers.
    let two_displays = |last: [f64; 4], line: &str, run: &Run| {
        let font = run.font_size.max(4.0);
        run.left() - last[2] >= RUN_GAP_EM * font
            && carries_equation(line)
            && carries_equation(&run.text)
    };
    let mut lines: Vec<LogicalLine> = Vec::new();
    for run in sorted {
        match lines.last_mut() {
            Some(last)
                if last.bbox[1] == run.top()
                    && !across_the_band(last.bbox, run)
                    && !two_faces(last.bbox, last.bold, run)
                    && !two_displays(last.bbox, &last.text, run) =>
            {
                last.bbox = union_bbox([last.bbox, run.bbox].into_iter());
                last.font_size = last.font_size.max(run.font_size);
                last.rotated |= run.rotated;
                last.bold &= run.bold;
                last.ocr &= run.ocr;
                last.cut |= run.cut;
                if !last.text.ends_with(' ') && !run.text.starts_with(' ') {
                    last.text.push(' ');
                }
                last.text.push_str(&run.text);
            }
            _ => lines.push(LogicalLine {
                bbox: run.bbox,
                font_size: run.font_size,
                text: run.text.clone(),
                rotated: run.rotated,
                bold: run.bold,
                ocr: run.ocr,
                cut: run.cut,
            }),
        }
    }
    if lines.is_empty() {
        return Vec::new();
    }

    // A line can carry an equation after its prose — a heading and the display it
    // introduces on one baseline, or a paragraph's equation set in a column beside
    // it. The equation is an item of its own, so the line is cut where the
    // notation starts; the grouping below then breaks the paragraph there for the
    // same reason it breaks at a formula line. The cut is placed by character
    // share, which is what the line's own glyphs can say without re-measuring.
    let mut split_lines: Vec<LogicalLine> = Vec::with_capacity(lines.len());
    for line in lines {
        // A line that is already an equation is one item, not prose and its tail.
        if is_formula_line(&line.text) {
            split_lines.push(line);
            continue;
        }
        let Some((prefix, suffix)) = split_display_equation(&line.text) else {
            split_lines.push(line);
            continue;
        };
        let characters = line.text.chars().count().max(1) as f64;
        let share = prefix.chars().count() as f64 / characters;
        let cut = line.bbox[0] + (line.bbox[2] - line.bbox[0]) * share;
        split_lines.push(LogicalLine {
            bbox: [line.bbox[0], line.bbox[1], cut, line.bbox[3]],
            font_size: line.font_size,
            text: prefix,
            rotated: line.rotated,
            bold: line.bold,
            ocr: line.ocr,
            cut: line.cut,
        });
        split_lines.push(LogicalLine {
            bbox: [cut, line.bbox[1], line.bbox[2], line.bbox[3]],
            font_size: line.font_size,
            text: suffix,
            rotated: line.rotated,
            bold: line.bold,
            ocr: line.ocr,
            cut: line.cut,
        });
    }
    let lines = rejoin_equation_pieces(split_lines);

    let leaf_right = lines
        .iter()
        .map(|l| l.bbox[2])
        .fold(f64::NEG_INFINITY, f64::max);
    let leaf_left = lines
        .iter()
        .map(|l| l.bbox[0])
        .fold(f64::INFINITY, f64::min);
    let hanging = hanging_edge(&lines, leaf_left);
    let full_width =
        |line: &LogicalLine| line.bbox[2] >= leaf_right - 1.5 * line.font_size.max(4.0);
    // A display equation stands apart from the prose it is set between, and that is
    // a second signal beside its shape. C140's census put 58 of the reference's 94
    // textless formulas inside one of our paragraphs, and what keeps them there is
    // `formula_shaped`: a bracket, the 90-character cap, a flattened subscript. The
    // page still sets such an equation as a display — in from the left edge the
    // paragraph's lines stand on, and short of the right one — so a line carrying a
    // relation or a function call at that position is an equation whatever words it
    // holds, and the prose on either side of it is two paragraphs.
    let display_equation = |line: &LogicalLine| {
        let font = line.font_size.max(4.0);
        // A relation, not merely a name with a bracket after it: `5(2), 157–166.` is a
        // bibliography's volume, and the continuation line it stands on is set in from
        // the entry's edge exactly as a display is set in from a paragraph's.
        let relation = line.text.contains('=')
            || line.text.chars().any(|c| NOTATION_MARKS.contains(c))
            || line.text.contains("<-")
            || line.text.contains("->");
        relation
            && carries_equation(&line.text)
            && set_apart_equation_shaped(&line.text)
            && line.bbox[0] - leaf_left >= font
            && !full_width(line)
            // A hanging indent's continuation is set in from its entry's edge and
            // short of the right one too; it is an entry going on, not a display.
            && !hanging.is_some_and(|edge| {
                (line.bbox[0] - edge.edge).abs() <= HANGING_INDENT_TOLERANCE
            })
    };
    // The title's size is the page's largest only when the page sets something
    // larger than its body: on a page whose largest text is the body's own size,
    // a bold line there is a heading, not the title.
    let title_sized = |line: &LogicalLine| {
        page_no == 1
            && page_max > body_size + 0.01
            && line.font_size >= page_max - 0.01
            && line.bbox[1] <= page_size[1] / 3.0
    };
    // A bold line set at or above the body's size. Whether the document's own
    // outline names its headings does not change the shape: `math_batchnorm.pdf`
    // has an outline, and its wrapped headings are still set in bold over two
    // lines.
    let heading_shaped = |line: &LogicalLine| {
        line.bold
            && line.font_size >= body_size - 0.5
            && !title_sized(line)
            && line.text.chars().any(char::is_alphabetic)
    };
    let bold_heading = |line: &LogicalLine| !names_headings && heading_shaped(line);

    let mut groups: Vec<Vec<&LogicalLine>> = vec![vec![&lines[0]]];
    for pair in lines.windows(2) {
        let (prev, next) = (&pair[0], &pair[1]);
        let indent = next.bbox[0] - leaf_left;
        // Two OCR lines stacked at one edge: the pair a page of scanned text has to
        // read from the leading alone, because every other measure is the box the
        // recogniser drew (C311).
        let ocr_at_one_edge =
            prev.ocr && next.ocr && (next.bbox[0] - prev.bbox[0]).abs() <= COLUMN_TOLERANCE;
        // A line that runs across its page is a line of a column, not a label.
        let columnal =
            |line: &LogicalLine| line.bbox[2] - line.bbox[0] >= page_size[0] * COLUMN_LINE_SHARE;
        // The last line of a wrapped paragraph is short, and the recogniser draws a
        // box trimmed to the words it holds: the size step there is the box's, not
        // the page's type (C311).
        let wrapped_last_line = ocr_at_one_edge
            && full_width(prev)
            && (next.bbox[2] - next.bbox[0]) * 2.0 < prev.bbox[2] - prev.bbox[0];
        // A hanging indent's continuation line is set in from the entry's first
        // line, so that indent is the entry going on rather than a paragraph
        // break; the next entry begins at the edge the first line stands on, and
        // the break belongs there instead. Only a line that *wrapped* has a
        // continuation, which is what keeps two short labels in a column apart:
        // a label that ran out of room reaches the edge of its column, and one
        // that simply stopped does not.
        let wrapped = prev.bbox[2] - prev.bbox[0] >= page_size[0] * WRAPPED_LINE_SHARE;
        let continues_an_entry = hanging.is_some_and(|hanging| {
            (next.bbox[0] - hanging.edge).abs() <= HANGING_INDENT_TOLERANCE
                // A reference list's entries are read as a list in any case; one
                // entry's continuation has to be shown to wrap, or two short labels
                // in a column would be read as one entry.
                && (hanging.entries || wrapped)
        });
        // The line that comes back to the leaf's edge after an entry's continuation
        // is the next entry, however little it is in from the line above it: the shift
        // is *negative*, which no indent rule reads.
        let starts_an_entry = !continues_an_entry
            && hanging.is_some_and(|hanging| {
                hanging.entries && (next.bbox[0] - leaf_left).abs() <= HANGING_INDENT_TOLERANCE
            });
        // A paragraph ends where a line stops short *and the next one starts
        // full* — that is the only reliable signal in both justified and ragged
        // text. A short line followed by another short line is just the end of
        // the leaf, and an entry's continuation is not an end at all: see above.
        //
        // A scanned page's right edge is ragged, so a line that starts "full" there
        // proves nothing: two OCR lines stacked at one edge are read from their
        // leading, which is why they are left out here (C311).
        let ends_paragraph =
            !continues_an_entry && !ocr_at_one_edge && !full_width(prev) && full_width(next);
        // A first-line indent is small and deliberate. A large shift in the left
        // edge is a centred line or a different column, and those must not be
        // read as a paragraph of their own.
        let indented =
            !continues_an_entry && indent > 0.5 * prev.font_size && indent < 4.0 * prev.font_size;
        let size_changed = (next.font_size - prev.font_size).abs() > 0.5 && !wrapped_last_line;
        // Every bullet or number is its own item, and so is every display
        // equation: a formula stands on its own, and the prose on either side of
        // it is two paragraphs rather than one that swallowed it.
        let starts_item = split_marker(&next.text).is_some();
        let formula_break = is_formula_line(&next.text)
            || is_formula_line(&prev.text)
            || display_equation(next)
            || display_equation(prev);
        // Two lines on either side of the page's gutter are two columns' lines, not one
        // paragraph. The cut in [`runs_of`] leaves them on one baseline; joining them is
        // what splices a heading into the column set beside it.
        let other_column = (prev.cut || next.cut)
            && gutter.is_some_and(|band| {
                matches!(
                    (band.side(prev.bbox), band.side(next.bbox)),
                    (Some(left), Some(right)) if left != right
                )
            });
        // A line that is bold and set at or above the body's size is a heading
        // by its shape, so it stands on its own even when its size alone would
        // not have split it: `6.1 Order embeddings…` is 10 pt over a 10 pt
        // body (9.96 pt once the page's 0.996 scale is applied). A wrapped
        // title's second line is the same size as the first, so the title's
        // own shape is left whole.
        let bold_break = bold_heading(prev) || bold_heading(next);
        // A heading that wrapped is one heading, not two: its second line is set
        // in the same face and size, starts at the heading's left edge or a
        // little in from it, and does not run past the line it continues — which
        // is the shape a wrapped line has. `irs_f1040.pdf` sets its section
        // heading over two lines, and the reference's heading is the two
        // together, so the anchor is only ever found in a joined item.
        let indent = next.bbox[0] - prev.bbox[0];
        let bold_continuation = heading_shaped(prev)
            && next.bold
            && (next.font_size - prev.font_size).abs() <= 0.5
            && indent >= -COLUMN_TOLERANCE
            && indent <= 3.0 * prev.font_size
            && next.bbox[1] >= prev.bbox[3] - 2.5
            && next.bbox[1] - prev.bbox[3] <= 0.75 * prev.font_size
            && next.bbox[2] <= prev.bbox[2] + 0.5 * prev.font_size
            // A numbered line is a heading of its own (`4.1 Activations over
            // time` under `4 Experiments`), never the tail of the one above.
            && split_marker(&next.text).is_none()
            && next.text.chars().any(char::is_alphabetic);
        // A title can take a second line a step smaller than its first:
        // `math_seq2seq.pdf` sets `NEURAL MACHINE TRANSLATION` over `BY JOINTLY
        // LEARNING TO ALIGN AND TRANSLATE`, both in the same small capitals, and
        // the second line reports the small capitals' size because it opens with
        // one (`BY`) and the first opens with a capital set larger (`N`). It is
        // the same title when it stands directly under it, at its own left edge,
        // still above the body's size and inside the title's zone.
        let title_continuation = page_no == 1
            && title_sized(prev)
            && next.font_size > body_size + 0.5
            && next.bbox[1] <= page_size[1] / 3.0
            && (next.bbox[0] - prev.bbox[0]).abs() <= COLUMN_TOLERANCE
            // Set on the title's own leading, not a heading below it.
            && next.bbox[1] - prev.bbox[3] <= 0.75 * prev.font_size;
        // Two OCR lines stacked at one edge on the page's own leading are two
        // items however close their estimated sizes are: the size is the
        // recogniser's reading of the box, not the page's type (C249). A line that
        // fills its column is a wrapped line rather than a label, and its taller
        // box makes the same leading read narrower against it, so the two kinds of
        // line take two thresholds (C311).
        let label_gap = if columnal(prev) || columnal(next) {
            OCR_WRAPPED_GAP
        } else {
            OCR_LABEL_GAP
        };
        let stacked_labels =
            ocr_at_one_edge && next.bbox[1] - prev.bbox[3] >= label_gap * prev.font_size;
        let line_break = ends_paragraph || indented || size_changed || stacked_labels;
        if (line_break && !title_continuation && !bold_continuation)
            || (bold_break && !bold_continuation)
            || starts_item
            || formula_break
            || other_column
            || starts_an_entry
        {
            groups.push(vec![next]);
        } else {
            groups.last_mut().expect("a group").push(next);
        }
    }

    let groups = groups_with_outline(groups, hints);
    let mut out = Vec::new();
    for (group, forced_level) in groups {
        let bbox = union_bbox(group.iter().map(|l| l.bbox));
        let page_height = page_size[1];
        let font_size = group.iter().map(|l| l.font_size).fold(0.0_f64, f64::max);
        let raw = join_lines(&group.iter().map(|l| l.text.clone()).collect::<Vec<_>>());
        if raw.trim().is_empty() {
            continue;
        }

        let (marker, text) = match split_marker(&raw) {
            Some((marker, rest)) => (Some(marker), rest),
            None => (None, raw),
        };

        // The document's own title, where the page draws it: `/Info /Title` is
        // the author's word for it, and a producer can set that line at body
        // size in the body font (LibreOffice does for the CJK fixtures), where
        // neither the size rule nor the font can see it. It names one whole
        // line in the upper third of the first page; the same words quoted
        // further down that page are body text, and a group the title merely
        // begins is not it either.
        let names_title = page_no == 1
            && group.len() == 1
            && bbox[1] <= page_height / 3.0
            && document_title.is_some_and(|title| outline_key(title) == outline_key(&text));

        // A sideways stamp standing in the page's own margin is the page's, not
        // the document's, whatever size it is set at: `arxiv_attention.pdf`'s
        // arXiv stamp is 20 pt, larger than the title beside it. Docling files
        // those as page furniture, and this is the only thing on a page that
        // argues for it without a second page to compare with.
        let in_margin = bbox[0] >= page_size[0] * (1.0 - MARGIN_STAMP)
            || bbox[2] <= page_size[0] * MARGIN_STAMP;
        // An equation is a formula however large it is set — and an equation is
        // the largest thing on many a first page, so this comes before the title
        // and heading tests rather than after them.
        let formula = group.len() == 1
            && (is_formula_line(&text)
                || is_expression_line(&text)
                || group.first().is_some_and(|line| display_equation(line)));
        // Order matters: a numbered heading is a heading, not a list item, so
        // the size test has to come before the marker test.
        // A heading made by its shape (C21's rule, read from the PDF's text
        // state): every glyph is bold and the line is set at or above the
        // body's size. The size alone only reaches 1.15 of the body, so the bold
        // line's own size is what tells the two rules apart: `6.1 Order
        // embeddings…` in `math_layernorm` is 10 pt over a 10 pt body.
        // Half a point of slack: a page drawn at a 0.996 scale reports a 10 pt
        // line as 9.96 pt, and it is still the body's size.
        // A caption is not a heading however it is set: the ruled-table fixture
        // sets `Table 1. …` in the bold face at the body's size, and the reader
        // has named that line a caption since the table rule landed.
        // The outline gate above stops the shape rule from **cutting** a line out
        // of the paragraph it was set in; it does not hide a line that is already
        // its own block. An outline names a document's numbered headings, not
        // every heading the page sets: `math_layernorm`'s supplementary section
        // headings and `dummy`'s one line are bold at the body's size and named by
        // no outline entry, and relabelling them regroups nothing (C33).
        let bold_shape = group.iter().all(|l| l.bold)
            && font_size >= body_size - 0.5
            && text.chars().any(char::is_alphabetic)
            && !starts_with_word(
                &text,
                &["figure", "fig.", "table", "tab.", "listing", "algorithm"],
            );
        let label = if formula {
            "formula"
        } else if group.iter().all(|l| l.rotated) && in_margin {
            "page_header"
        } else if (font_size > body_size * 1.15 || bold_shape) && text.chars().count() < 200 {
            // The document title is the first block set at the page's largest
            // size, and it must not be numbered: `1.2 Method` is structure.
            // It also has to be in the upper third, set horizontally, and made
            // of words: a margin stamp is not the title even when it outranks it
            // (`arxiv_attention.pdf` carries a sideways 20 pt arXiv stamp above
            // its 17 pt title), and the year an IRS form prints in 24 pt
            // (`2025`) is a stamp too.
            // A page whose largest text is its body has no title it can name by
            // size: `dummy.pdf` sets its one line at one size, and a uniform
            // page's first block is not a title merely for coming first.
            let is_title = page_no == 1
                && !*title_taken
                && marker.is_none()
                && page_max > body_size + 0.01
                && font_size >= page_max - 0.01
                && bbox[1] <= page_height / 3.0
                && page_max > 0.0
                && text.chars().any(char::is_alphabetic)
                && group.iter().all(|l| !l.rotated);
            if is_title {
                *title_taken = true;
                "title"
            } else {
                "section_header"
            }
        } else if forced_level.is_some() || names_title {
            "section_header"
        } else if starts_with_word(
            &text,
            &["figure", "fig.", "table", "tab.", "listing", "algorithm"],
        ) {
            "caption"
        } else if let Some(marker) = marker.as_deref() {
            // `3.1 Encoder and Decoder Stacks` is a heading, not an item, even
            // when the page sets it at body size.
            if is_section_number(marker) {
                "section_header"
            } else {
                "list_item"
            }
        } else {
            "paragraph"
        };

        let level = (label == "section_header").then(|| {
            forced_level
                .or(names_title.then_some(1))
                .unwrap_or_else(|| heading_level(marker.as_deref()))
        });
        // A heading's numbering is structure, its bullet is not: keep the marker
        // only where it genuinely labels the item.
        let marker = match label {
            "section_header" | "list_item" => marker,
            _ => None,
        };

        out.push(Element::Text {
            text,
            label: label.to_string(),
            level,
            marker,
            // Clamped first: a run set a hair past the margin collapses to no
            // width when it is brought back inside it.
            bbox: visible_bbox(clamp(bbox, page_size), page_size, font_size),
        });
    }
    out
}

/// Whether a line is notation that is not an equation: a piece of the display
/// beside it (`√`, `i=1`, `−→`), not something the document asserts.
fn is_formula_piece(text: &str) -> bool {
    let line = text.trim();
    formula_shaped(line) && !carries_equation(line)
}

/// A box the document can place.
///
/// A run whose glyphs report no advance — `math_seq2seq.pdf` sets `Tx × Ty`
/// against the right margin that way — still holds characters, so its box is
/// widened a hair inward rather than left with no area at all.
fn visible_bbox(bbox: [f64; 4], page: [f64; 2], font_size: f64) -> [f64; 4] {
    let hair = (font_size * 0.01).max(0.1);
    let mut bbox = bbox;
    if bbox[2] <= bbox[0] {
        if bbox[0] >= page[0] - hair {
            bbox[0] = (page[0] - hair).max(0.0);
        } else {
            bbox[2] = (bbox[0] + hair).min(page[0]);
        }
    }
    if bbox[3] <= bbox[1] {
        if bbox[1] >= page[1] - hair {
            bbox[1] = (page[1] - hair).max(0.0);
        } else {
            bbox[3] = (bbox[1] + hair).min(page[1]);
        }
    }
    bbox
}

/// Join the pieces a page set on their own lines beside an equation.
///
/// A radical is painted above the line it covers, and a sum's limits below the
/// `∑` they bound: each is a line of its own, and none is an equation. A piece
/// touching an equation — within its height and overlapping it horizontally,
/// above or below — is folded back into it before the paragraphing decides what
/// stands alone. Two complete equations set on consecutive lines are left as
/// two.
fn rejoin_equation_pieces(lines: Vec<LogicalLine>) -> Vec<LogicalLine> {
    let mut joined: Vec<LogicalLine> = Vec::with_capacity(lines.len());
    for line in lines {
        if let Some(prev) = joined.last_mut() {
            let piece = is_formula_piece(&line.text);
            let previous_piece = is_formula_piece(&prev.text);
            let font = prev.font_size.max(line.font_size).max(4.0);
            let gap = line.bbox[1] - prev.bbox[3];
            let overlaps = line.bbox[0] < prev.bbox[2] + font && prev.bbox[0] < line.bbox[2] + font;
            if (piece || previous_piece)
                && formula_shaped(&prev.text)
                && formula_shaped(&line.text)
                && gap >= -font
                && gap <= 0.6 * font
                && overlaps
            {
                prev.text = format!("{} {}", prev.text.trim_end(), line.text.trim_start());
                prev.bbox = [
                    prev.bbox[0].min(line.bbox[0]),
                    prev.bbox[1].min(line.bbox[1]),
                    prev.bbox[2].max(line.bbox[2]),
                    prev.bbox[3].max(line.bbox[3]),
                ];
                prev.font_size = font;
                prev.bold &= line.bold;
                continue;
            }
        }
        joined.push(line);
    }
    joined
}

/// Keep a box inside the page rectangle.
///
/// Content legitimately reaches past the MediaBox (cropped artwork, a producer's
/// over-estimated glyph advance), and a box that leaves the page is not usable
/// by anything downstream.
fn clamp(b: [f64; 4], page: [f64; 2]) -> [f64; 4] {
    let (w, h) = (page[0].max(1.0), page[1].max(1.0));
    [
        b[0].clamp(0.0, w),
        b[1].clamp(0.0, h),
        b[2].clamp(0.0, w),
        b[3].clamp(0.0, h),
    ]
}

/// Analyse one page.
///
/// `pictures` are the page's picture boxes; each is returned as
/// [`Element::Picture`] carrying its index, placed in reading order.
///
/// No rules: this is the shape a page with nothing drawn on it takes, which is what the
/// tests of everything but tables want.
pub fn analyze(spans: &[Span], page_size: [f64; 2], pictures: &[[f64; 4]]) -> Vec<Element> {
    analyze_page(spans, page_size, pictures, &[], &[], 1)
}

/// One page as the caller knows it: its size, its number in the document, and the
/// pictures and rules it drew.
///
/// The tallest type on the page is not the caller's business — it is read from the
/// page's own rows, which is why it is not here.
pub struct Page<'a> {
    /// Width and height in points.
    pub size: [f64; 2],
    /// 1 for the first page, the only one that can carry the document title.
    pub number: i32,
    /// The page's picture boxes, `[l, t, r, b]` with a top-left origin.
    pub pictures: &'a [[f64; 4]],
    /// The horizontal rules the page drew, the same shape.
    pub rules: &'a [[f64; 4]],
    /// The vertical rules the page drew: the same shape turned on its side.
    pub vertical_rules: &'a [[f64; 4]],
}

/// The page a leaf's lines are set on: its size, its number, and the tallest type
/// on it, which is what a line must reach to be read as a title.
#[derive(Clone, Copy)]
struct PageType {
    size: [f64; 2],
    number: i32,
    tallest: f64,
}

/// Analyse one page, knowing which page it is.
///
/// The page number only affects labelling: only the first page can carry the
/// document title. `rules` are the horizontal rules the page drew, `[l, t, r, b]`
/// with a top-left origin — empty for a producer that publishes no drawing, and
/// empty is what every flow format has. They are asked about a table candidate in the
/// page's foot, where the rule above a note stands where a table's top border would:
/// see `groupings_in`. `vertical_rules` are the page's column boundaries: the same
/// shape turned on its side, which place a ruled table's cells on a grid.
pub fn analyze_page(
    spans: &[Span],
    page_size: [f64; 2],
    pictures: &[[f64; 4]],
    rules: &[[f64; 4]],
    vertical_rules: &[[f64; 4]],
    page_no: i32,
) -> Vec<Element> {
    analyze_page_with_headings(
        spans,
        Page {
            size: page_size,
            number: page_no,
            pictures,
            rules,
            vertical_rules,
        },
        &[],
        DocumentHints::default(),
    )
}

/// Analyse one page with the headings its outline names and the title its own
/// metadata states.
///
/// A hint is matched against a paragraph's lines at a line boundary, so a
/// bookmark whose title the page set as its own line is recovered even when the
/// line was grouped with the paragraph after it. A paragraph that begins or ends
/// with the title is split there; the heading half is labelled `section_header`
/// with the outline's depth, and the other half is labelled as it would have
/// been. Every hint is used once, so two sections with the same title do not
/// both claim the first one.
///
/// `document_title` is the title the file states about itself (`/Info /Title`).
/// It names one line, whole, in the upper third of the first page: a producer
/// can set that line at body size in the body font, where neither the size rule
/// nor the font can see it, and the body is free to quote it further down the
/// page, where it is body text.
pub fn analyze_page_with_headings(
    spans: &[Span],
    page: Page<'_>,
    headings: &[HeadingHint],
    document: DocumentHints<'_>,
) -> Vec<Element> {
    let page_no = page.number;
    let page_size = page.size;
    let (pictures, rules, vertical_rules) = (page.pictures, page.rules, page.vertical_rules);
    let mut hints: Vec<HeadingHint> = headings.to_vec();
    let rows = to_rows(spans);
    if rows.is_empty() {
        return pictures
            .iter()
            .enumerate()
            .map(|(index, bbox)| Element::Picture {
                index,
                bbox: clamp(*bbox, page_size),
            })
            .collect();
    }

    // Body size is the most common row size weighted by length: that is what
    // most of the text looks like, which is what "normal" means here.
    let mut weight: HashMap<u32, usize> = HashMap::new();
    for row in &rows {
        let key = (row.font_size * 10.0).round() as u32;
        let chars: usize = row
            .cells
            .iter()
            .map(|c| c.text.chars().count().max(1))
            .sum();
        *weight.entry(key).or_insert(0) += chars;
    }
    let body_key = weight
        .iter()
        // The smaller of two equally common sizes, so that a tie reads the same on
        // every run rather than in the hash map's order.
        .max_by_key(|(size, n)| (**n, std::cmp::Reverse(**size)))
        .map(|(k, _)| *k)
        .unwrap_or(100);
    let body_size = (body_key as f64 / 10.0).max(1.0);

    // Tables first: their columns must not be torn apart by the XY-cut.
    let groupings = groupings_in(&rows, rules, vertical_rules, page_size);
    let gutter = page_gutter(&rows, &groupings, page_size);
    let mut blocks: Vec<Block> = Vec::new();
    let mut index = 0;
    while index < rows.len() {
        if let Some((range, kind)) = groupings.iter().find(|(r, _)| r.start == index) {
            // A grid the page's own gutter runs through is not a table but the page's two
            // columns, and its rows are cut at the band and read left column then right.
            if *kind == Rows::Table
                && gutter.is_some_and(|band| reads_as_columns(&rows[range.clone()], band))
            {
                for offset in 0..range.len() {
                    for run in runs_of(
                        &rows[range.start + offset],
                        range.start + offset,
                        gutter,
                        body_size,
                        true,
                    ) {
                        blocks.push(Block {
                            bbox: run.bbox,
                            kind: BlockKind::Run(run),
                        });
                    }
                }
                index = range.end;
                continue;
            }
            let bbox = union_bbox(rows[range.clone()].iter().map(|r| r.bbox));
            let block = match kind {
                Rows::Table => {
                    let data: Vec<Vec<String>> = rows[range.clone()]
                        .iter()
                        .map(|row| row.cells.iter().map(|c| c.text.clone()).collect())
                        .collect();
                    let grid = ruled_table_grid(&rows[range.clone()], vertical_rules, rules);
                    Block {
                        bbox,
                        kind: BlockKind::Table { rows: data, grid },
                    }
                }
                Rows::Notes => Block {
                    bbox,
                    kind: BlockKind::Notes(
                        rows[range.clone()]
                            .iter()
                            .enumerate()
                            .map(|(offset, row)| {
                                runs_of(row, range.start + offset, None, body_size, false)
                            })
                            .collect(),
                    ),
                },
            };
            blocks.push(block);
            index = range.end;
        } else {
            for run in runs_of(&rows[index], index, gutter, body_size, false) {
                blocks.push(Block {
                    bbox: run.bbox,
                    kind: BlockKind::Run(run),
                });
            }
            index += 1;
        }
    }

    if let Some(band) = gutter {
        join_wrapped_headings(&mut blocks, band, body_size);
    }

    let min_x_gap = body_size.max(9.0);
    let min_y_gap = body_size * 0.8;
    // The title's size is the largest *in the upper third of the page*, and only
    // among horizontal rows: a rotated margin stamp must not raise the bar above
    // the real title's size, however large it is set.
    let title_zone = page_size[1] / 3.0;
    let page_max = rows
        .iter()
        .filter(|r| r.top() <= title_zone && !r.rotated)
        .map(|r| r.font_size)
        .fold(0.0_f64, f64::max);
    let page_type = PageType {
        size: page_size,
        number: page_no,
        tallest: page_max,
    };
    // Only one block per document is the title, so the decision is made once and
    // then remembered across leaves.
    let mut title_taken = false;
    let mut placed = vec![false; pictures.len()];
    let mut out: Vec<Element> = Vec::new();

    for group in xy_cut(&blocks, min_x_gap, min_y_gap, 0) {
        let mut members: Vec<&Block> = group.iter().map(|i| &blocks[*i]).collect();
        members.sort_by(|a, b| {
            a.bbox[1]
                .partial_cmp(&b.bbox[1])
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(
                    a.bbox[0]
                        .partial_cmp(&b.bbox[0])
                        .unwrap_or(std::cmp::Ordering::Equal),
                )
        });
        let group_bbox = union_bbox(members.iter().map(|b| b.bbox));

        // Pictures are emitted before the first block that starts below them: a
        // figure introduces the text that follows it. Anything still unclaimed
        // after the last group was genuinely below all the text.
        let mut here: Vec<usize> = (0..pictures.len())
            .filter(|i| !placed[*i] && pictures[*i][1] < group_bbox[3])
            .collect();
        here.sort_by(|a, b| {
            pictures[*a][1]
                .partial_cmp(&pictures[*b][1])
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for index in &here {
            placed[*index] = true;
        }
        for index in here {
            out.push(Element::Picture {
                index,
                bbox: clamp(pictures[index], page_size),
            });
        }

        let mut pending: Vec<&Run> = Vec::new();
        for block in members {
            match &block.kind {
                BlockKind::Run(run) => pending.push(run),
                BlockKind::Table { rows: data, grid } => {
                    out.extend(paragraphs_in(
                        &pending,
                        body_size,
                        page_type,
                        gutter,
                        &mut title_taken,
                        &mut hints,
                        document,
                    ));
                    pending.clear();
                    out.push(Element::Table {
                        rows: data.clone(),
                        grid: grid.clone(),
                        bbox: clamp(block.bbox, page_size),
                    });
                }
                // Each row is one note, so each row is handed over on its own: two
                // notes joined into one paragraph would read as one note with the
                // second's marker buried in the middle of the text, where nothing
                // looks for it.
                BlockKind::Notes(note_rows) => {
                    out.extend(paragraphs_in(
                        &pending,
                        body_size,
                        page_type,
                        gutter,
                        &mut title_taken,
                        &mut hints,
                        document,
                    ));
                    pending.clear();
                    for row in note_rows {
                        let row: Vec<&Run> = row.iter().collect();
                        out.extend(paragraphs_in(
                            &row,
                            body_size,
                            page_type,
                            None,
                            &mut title_taken,
                            &mut hints,
                            document,
                        ));
                    }
                }
            }
        }
        out.extend(paragraphs_in(
            &pending,
            body_size,
            page_type,
            gutter,
            &mut title_taken,
            &mut hints,
            document,
        ));
    }

    // Anything the XY-cut never assigned (a picture set entirely in the margins)
    // still needs a place; keeping it is better than dropping it.
    for index in (0..pictures.len()).filter(|i| !placed[*i]) {
        out.push(Element::Picture {
            index,
            bbox: clamp(pictures[index], page_size),
        });
    }

    for element in &mut out {
        match element {
            Element::Text { bbox, .. }
            | Element::Table { bbox, .. }
            | Element::Picture { bbox, .. } => {
                *bbox = clamp(*bbox, page_size);
            }
        }
    }

    // A page's reference list is a list, and the reference reads each entry as one (C137).
    for index in reference_list(&out) {
        if let Element::Text {
            label,
            marker,
            level,
            ..
        } = &mut out[index]
        {
            *label = "list_item".to_string();
            *marker = None;
            *level = None;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block_at(bbox: [f64; 4]) -> Block {
        Block {
            bbox,
            kind: BlockKind::Table {
                rows: Vec::new(),
                grid: None,
            },
        }
    }

    /// The split by its definition: every pair of blocks' gap, widest first, taken
    /// when nothing stands in it.
    fn split_by_definition(
        blocks: &[&Block],
        axis: Axis,
        min_gap: f64,
    ) -> Option<(Vec<usize>, Vec<usize>)> {
        let (start, end) = match axis {
            Axis::X => (0, 2),
            Axis::Y => (1, 3),
        };
        let mut bands: Vec<(f64, f64)> = Vec::new();
        for a in blocks {
            for b in blocks {
                let (far, near) = (a.bbox[end], b.bbox[start]);
                if far < near && near - far >= min_gap {
                    bands.push((far, near));
                }
            }
        }
        // Widest band first: a column gutter beats an incidental gap.
        bands.sort_by(|a, b| {
            (b.1 - b.0)
                .partial_cmp(&(a.1 - a.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for (lo, hi) in bands {
            // The band has to be *uncovered*: no block may straddle it. Without this
            // check a band measured between two non-adjacent rows would cut a
            // paragraph in half at a gap no whitespace actually occupies.
            if blocks
                .iter()
                .any(|b| b.bbox[start] < hi && b.bbox[end] > lo)
            {
                continue;
            }
            let mid = (lo + hi) / 2.0;
            let mut before = Vec::new();
            let mut after = Vec::new();
            for (i, block) in blocks.iter().enumerate() {
                if block.bbox[end] <= mid {
                    before.push(i);
                } else if block.bbox[start] >= mid {
                    after.push(i);
                }
            }
            if !before.is_empty() && !after.is_empty() && before.len() + after.len() == blocks.len()
            {
                return Some((before, after));
            }
        }
        None
    }

    #[test]
    fn a_split_is_what_comparing_every_pair_gives() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = |below: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % below) as f64
        };
        let mut splits = 0;
        for round in 0..3_000 {
            let blocks: Vec<Block> = (0..2 + round % 9)
                .map(|_| {
                    let (x, y) = (next(40), next(40));
                    block_at([x, y, x + next(9), y + next(9)])
                })
                .collect();
            let refs: Vec<&Block> = blocks.iter().collect();
            for axis in [Axis::X, Axis::Y] {
                for gap in [0.0, 1.0, 4.0] {
                    let expected = split_by_definition(&refs, axis, gap);
                    splits += usize::from(expected.is_some());
                    assert_eq!(find_split(&refs, axis, gap), expected);
                }
            }
        }
        assert!(splits > 1_000, "only {splits} pages had a band to find");
    }

    fn span(text: &str, l: f64, t: f64, r: f64, b: f64, size: f64) -> Span {
        Span {
            text: text.to_string(),
            bbox: [l, t, r, b],
            font_size: size,
            rotated: false,
            bold: false,
            ocr: false,
        }
    }

    fn bold_span(text: &str, l: f64, t: f64, r: f64, b: f64, size: f64) -> Span {
        Span {
            bold: true,
            ..span(text, l, t, r, b, size)
        }
    }

    fn rotated_span(text: &str, l: f64, t: f64, r: f64, b: f64, size: f64) -> Span {
        Span {
            text: text.to_string(),
            bbox: [l, t, r, b],
            font_size: size,
            rotated: true,
            bold: false,
            ocr: false,
        }
    }

    /// A span whose text came from OCR.
    fn ocr_span(text: &str, l: f64, t: f64, r: f64, b: f64, size: f64) -> Span {
        Span {
            ocr: true,
            ..span(text, l, t, r, b, size)
        }
    }

    /// The fax page's `Date:` and `Pages:` labels, as Tesseract gave them on the
    /// 1.2-degree deskewed page: 8.64 pt apart, 0.83 em of leading on the
    /// estimated 10.368 pt line. The sizes are 0.288 pt apart, so `size_changed`
    /// keeps them together; only the OCR flag separates them (C264).
    ///
    /// The `Date:` line is the widest in its OCR group, so it is the group's own
    /// full width; the rule must not ask it to be narrower.
    #[test]
    fn two_stacked_ocr_labels_are_two_items() {
        let spans = vec![
            ocr_span(
                "Date: 10 December 2026",
                56.52,
                148.32,
                210.60,
                161.28,
                10.368,
            ),
            ocr_span("Pages: 1", 56.16, 169.92, 106.92, 183.24, 10.656),
        ];
        assert_eq!(
            texts(&analyze(&spans, [595.28, 841.89], &[]))
                .into_iter()
                .map(|(text, _)| text)
                .collect::<Vec<String>>(),
            vec!["Date: 10 December 2026".to_string(), "Pages: 1".to_string(),],
            "two stacked OCR labels at one edge are two items"
        );
    }

    /// The label rule's two constants at their edges: 0.39 em of leading is one
    /// item and 0.41 em is two, and a left edge 5.9 pt in from its neighbour's is
    /// the same column while 6.1 pt is not.
    ///
    /// Both lines are set at the same size and reach the leaf's right edge, so
    /// only `OCR_LABEL_GAP` and `COLUMN_TOLERANCE` can cut them: the size rule,
    /// the paragraph end and the indent are all answered "no" by their shape.
    #[test]
    fn the_label_rule_cuts_where_its_constants_say() {
        let pair = |gap: f64, edge: f64| {
            vec![
                ocr_span("Alpha label one", 100.0, 100.0, 300.0, 120.0, 20.0),
                ocr_span(
                    "Beta label two",
                    100.0 + edge,
                    120.0 + gap,
                    300.0 + edge,
                    140.0 + gap,
                    20.0,
                ),
            ]
        };
        let count =
            |gap: f64, edge: f64| texts(&analyze(&pair(gap, edge), [595.28, 841.89], &[])).len();
        assert_eq!(count(7.9, 0.0), 1, "0.395 em of leading is one item");
        assert_eq!(count(8.1, 0.0), 2, "0.405 em of leading is two items");
        assert_eq!(count(8.1, 5.9), 2, "5.9 pt in from the edge is one column");
        assert_eq!(count(8.1, 6.1), 1, "6.1 pt in from the edge is another");
    }

    /// A scanned paragraph stays one item: its lines fill the column, stand at one
    /// edge on the page's own leading, and its last line's shorter box is not a
    /// size step (C311).
    ///
    /// The page is C305's at a 1.3 leading: 297 pt lines on a 15.84 pt pitch, so
    /// the gap between boxes is 3.84 pt — exactly 0.40 em of the estimated 9.6 pt
    /// line, which is the label rule's knife edge. A line that fills its column
    /// takes `OCR_WRAPPED_GAP`, so the paragraph is one item; two column lines on
    /// a wider leading are still two.
    #[test]
    fn a_wrapped_ocr_paragraph_stays_one_item() {
        let column = |lines: usize| {
            (0..lines)
                .map(|row| {
                    let top = 84.0 + row as f64 * 15.84;
                    ocr_span(
                        "a line of the paragraph that fills the column",
                        58.0,
                        top,
                        355.0,
                        top + 12.0,
                        9.6,
                    )
                })
                .collect::<Vec<_>>()
        };
        let got = texts(&analyze(&column(6), [595.28, 841.89], &[]));
        assert_eq!(got.len(), 1, "a wrapped paragraph is one item: {got:?}");

        // The paragraph's last line is short and its box a step smaller: the box
        // is the recogniser's reading, not the page's type.
        let mut spans = column(5);
        let top = 84.0 + 5.0 * 15.84;
        spans.push(ocr_span(
            "and its last line.",
            58.0,
            top,
            180.0,
            top + 9.6,
            7.68,
        ));
        let got = texts(&analyze(&spans, [595.28, 841.89], &[]));
        assert_eq!(
            got.len(),
            1,
            "the short last line stays with its paragraph: {got:?}"
        );

        // Two lines of a column on a wider leading are two items: `14_title`'s
        // three sentences measure 0.50 em apart.
        let pair = |gap: f64| {
            vec![
                ocr_span(
                    "a long line of a column standing alone",
                    60.0,
                    100.0,
                    380.0,
                    112.0,
                    9.6,
                ),
                ocr_span(
                    "another long line under the first",
                    60.0,
                    112.0 + gap,
                    380.0,
                    124.0 + gap,
                    9.6,
                ),
            ]
        };
        let got = texts(&analyze(&pair(0.0), [595.28, 841.89], &[]));
        assert_eq!(got.len(), 1, "two column lines on one leading: {got:?}");
        assert_eq!(
            texts(&analyze(&pair(4.8), [595.28, 841.89], &[])).len(),
            2,
            "0.5 em between two column lines is a cut"
        );
    }

    /// A page of two columns 9 pt apart: `body` lines on each side, and then `crossing`
    /// rows set across the gutter, given as `(left text, left indent, left size, bold)`.
    fn gutter_page(crossing: &[(&str, f64, f64, bool, &str)]) -> Vec<Span> {
        let mut spans = Vec::new();
        // Below the title's third of the page, so the heading is read as a heading and the
        // page has no title to name.
        let mut top = 300.0;
        for _ in 0..12 {
            spans.push(span(
                "the left column's body line runs on",
                72.0,
                top,
                300.0,
                top + 10.0,
                10.0,
            ));
            spans.push(span(
                "the right column's body line runs too",
                313.0,
                top,
                540.0,
                top + 10.0,
                10.0,
            ));
            top += 12.0;
        }
        for (left, indent, size, bold, right) in crossing {
            let box_top = top;
            let cell = |text: &str, l: f64, r: f64, size: f64, bold: bool| {
                let bbox = [l, box_top, r, box_top + size];
                if bold {
                    bold_span(text, bbox[0], bbox[1], bbox[2], bbox[3], size)
                } else {
                    span(text, bbox[0], bbox[1], bbox[2], bbox[3], size)
                }
            };
            spans.push(cell(left, 72.0 + indent, 300.0, *size, *bold));
            spans.push(cell(right, 313.0, 540.0, 10.0, false));
            top += *size + 2.0;
        }
        spans
    }

    #[test]
    fn a_heading_set_across_the_gutter_is_one_item() {
        // `math_batchnorm`'s `3 Normalization via Mini-Batch Statistics`: the heading is
        // bold and set larger than the line of the other column it shares its baseline
        // with, and its second line is indented under it. The gutter is 9 pt wide and the
        // heading's own words are further apart than that, so only the bold cell and the
        // sizes can say the row is two things.
        let spans = gutter_page(&[
            (
                "3 Normalization via Mini-Batch",
                0.0,
                12.0,
                true,
                "a line of the other column stands here",
            ),
            (
                "Statistics",
                21.0,
                12.0,
                true,
                "and another line of that column here",
            ),
        ]);
        let elements = analyze(&spans, [612.0, 792.0], &[]);
        let headings: Vec<(String, String)> = texts(&elements)
            .into_iter()
            .filter(|(text, _)| text.contains("Normalization"))
            .collect();
        assert_eq!(headings.len(), 1, "{:?}", texts(&elements));
        assert_eq!(headings[0].1, "section_header");
        assert_eq!(headings[0].0, "3 Normalization via Mini-Batch Statistics");
        // ...and the column beside it is still its own text, not part of the heading.
        assert!(
            texts(&elements)
                .iter()
                .any(|(text, _)| text.contains("other column")),
            "{:?}",
            texts(&elements)
        );
    }

    #[test]
    fn a_bold_line_level_with_the_column_beside_it_is_not_cut() {
        // A bold line at the size of the column beside it is a sentence with bold in it or a
        // heading set in the body's face; the row is one line, as it was before the gutter
        // was read at all. A cut here is what fragments a page (C38's measurement).
        let spans = gutter_page(&[(
            "a bold phrase inside the body line",
            0.0,
            10.0,
            true,
            "the right column's line on the same baseline",
        )]);
        let elements = analyze(&spans, [612.0, 792.0], &[]);
        let line: Vec<(String, String)> = texts(&elements)
            .into_iter()
            .filter(|(text, _)| text.contains("bold phrase"))
            .collect();
        assert_eq!(line.len(), 1, "{:?}", texts(&elements));
        assert!(
            line[0].0.contains("right column's line"),
            "the row is one line: {:?}",
            line[0]
        );
    }

    #[test]
    fn a_grid_the_pages_gutter_runs_through_is_two_columns_not_a_table() {
        // `tracemonkey`'s page 12: a section heading stands beside the neighbouring
        // column's line, and every row of the band has a cell on each side of the page's
        // own gutter, so the grid `is_table_row` finds is the page's two columns. Read as
        // a table the heading is a cell and never an item; cut at the band it is one.
        let mut spans = Vec::new();
        let mut top = 300.0;
        for _ in 0..12 {
            spans.push(span(
                "the left column's body line runs on to its edge",
                54.0,
                top,
                293.0,
                top + 10.0,
                10.0,
            ));
            spans.push(span(
                "the right column's body line runs on to its edge",
                317.0,
                top,
                556.0,
                top + 10.0,
                10.0,
            ));
            top += 12.0;
        }
        for (left, right) in [
            (
                "clock cycles by the number of bytecodes executed in the base",
                None,
            ),
            (
                "interpreter shows that on average, a bytecode executes in about",
                Some("Trace optimization for dynamic languages. The closest area of"),
            ),
            (
                "35 cycles. Native traces take about 9 cycles per bytecode, a 3.9x",
                Some("related work is on applying trace optimization to type-specialize"),
            ),
            (
                "speedup over the interpreter.",
                Some("dynamic languages. Existing work shares the idea of generating"),
            ),
        ] {
            spans.push(span(left, 54.0, top, 293.0, top + 10.0, 10.0));
            match right {
                None => spans.push(bold_span(
                    "8. Related Work",
                    317.0,
                    top,
                    401.4,
                    top + 10.0,
                    10.0,
                )),
                Some(text) => spans.push(span(text, 317.0, top, 556.0, top + 10.0, 10.0)),
            }
            top += 10.0;
        }
        let elements = analyze(&spans, [612.0, 792.0], &[]);
        assert!(
            !kinds(&elements).contains(&"table"),
            "the grid is the page's columns: {:?}",
            kinds(&elements)
        );
        let heading = texts(&elements)
            .into_iter()
            .find(|(text, _)| text.contains("Related Work"))
            .expect("the heading is read");
        // The section number is the heading's marker, read as one and stripped, as every
        // numbered heading's is.
        assert_eq!(
            heading,
            ("Related Work".to_string(), "section_header".to_string())
        );
        assert!(
            !heading.0.contains("clock cycles"),
            "the heading does not hold the column beside it: {:?}",
            heading
        );
        // The column beside it is still its own text.
        assert!(
            texts(&elements)
                .iter()
                .any(|(text, _)| text.contains("clock cycles")),
            "{:?}",
            texts(&elements)
        );
    }

    #[test]
    fn a_numbered_heading_beside_a_column_line_is_not_spliced_into_it() {
        // `tracemonkey`'s page 8: its top is one column and its bottom two, so the band
        // search finds no gutter there, and the only thing keeping the heading's words out
        // of the line beside it is the cut `runs_of` makes at the 1.5 em break (23.9 pt on
        // the page). The line builder must keep that cut rather than join the two back.
        let mut spans = Vec::new();
        let mut top = 60.0;
        for _ in 0..4 {
            spans.push(span(
                "a full-width line of the page's top, crossing where a gutter would stand",
                54.0,
                top,
                556.0,
                top + 10.0,
                10.0,
            ));
            top += 10.0;
        }
        for (left, heading) in [
            ("the left column's line runs on to its edge", None),
            (
                "nanojit's code generator emits native",
                Some("6.1 Calling Compiled Traces"),
            ),
            ("compiled traces are stored in a cache", None),
        ] {
            spans.push(span(left, 54.0, top, 293.0, top + 10.0, 10.0));
            match heading {
                None => spans.push(span(
                    "the right column's line runs on",
                    317.0,
                    top,
                    556.0,
                    top + 10.0,
                    10.0,
                )),
                Some(text) => spans.push(bold_span(text, 317.0, top, 432.2, top + 10.0, 10.0)),
            }
            top += 10.0;
        }
        let elements = analyze(&spans, [612.0, 792.0], &[]);
        let read = texts(&elements);
        let heading = read
            .iter()
            .find(|(text, _)| text.contains("Calling Compiled"))
            .unwrap_or_else(|| panic!("the heading is read: {read:?}"));
        assert_eq!(heading.1, "section_header", "{heading:?}");
        assert!(
            !heading.0.contains("emits native"),
            "the heading holds the column beside it: {heading:?}"
        );
        assert!(
            !read
                .iter()
                .any(|(text, _)| text.contains("emits native") && text.contains("Calling")),
            "one item holds both: {read:?}"
        );
    }

    fn texts(elements: &[Element]) -> Vec<(String, String)> {
        elements
            .iter()
            .filter_map(|e| match e {
                Element::Text { text, label, .. } => Some((text.clone(), label.clone())),
                _ => None,
            })
            .collect()
    }

    fn kinds(elements: &[Element]) -> Vec<&str> {
        elements
            .iter()
            .map(|e| match e {
                Element::Text { .. } => "text",
                Element::Table { .. } => "table",
                Element::Picture { .. } => "picture",
            })
            .collect()
    }

    #[test]
    fn merges_spans_that_share_a_baseline_into_one_line() {
        let spans = vec![
            span("Hello", 72.0, 100.0, 100.0, 112.0, 12.0),
            span("World", 103.0, 100.0, 133.0, 112.0, 12.0),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert_eq!(
            texts(&out),
            vec![("Hello World".to_string(), "paragraph".to_string())]
        );
    }

    #[test]
    fn joins_lines_into_a_paragraph_and_undoes_hyphenation() {
        // Two full-width lines then a short one: one paragraph, in justified
        // text as in ragged text.
        let spans = vec![
            span("the emul-", 72.0, 100.0, 540.0, 112.0, 12.0),
            span("ation worked", 72.0, 114.0, 540.0, 126.0, 12.0),
            span("and finished here.", 72.0, 128.0, 300.0, 140.0, 12.0),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert_eq!(
            out.len(),
            1,
            "expected one paragraph, got {:?}",
            texts(&out)
        );
        match &out[0] {
            Element::Text { text, .. } => {
                assert!(text.contains("emulation worked"), "{text}");
                assert!(text.contains("and finished here."), "{text}");
            }
            other => panic!("expected text, got {other:?}"),
        }
    }

    #[test]
    fn a_compound_hyphen_keeps_its_hyphen_and_a_soft_one_drops_it() {
        // `math_batchnorm` sets `3.1 Training and Inference with Batch-` over `Normalized
        // Networks`: the hyphen is the compound's own, and joining with a space read
        // `Batch- Normalized`. The line that ends `Net-` over `works` is a soft break.
        assert_eq!(
            join_lines(&[
                "3.1 Training and Inference with Batch-".to_string(),
                "Normalized Networks".to_string()
            ]),
            "3.1 Training and Inference with Batch-Normalized Networks"
        );
        assert_eq!(
            join_lines(&["Convolutional Net-".to_string(), "works".to_string()]),
            "Convolutional Networks"
        );
        assert_eq!(
            join_lines(&["a well".to_string(), "Known phrase".to_string()]),
            "a well Known phrase"
        );
    }

    #[test]
    fn a_short_line_followed_by_a_full_one_ends_a_paragraph() {
        let spans = vec![
            span(
                "first paragraph runs to the margin",
                72.0,
                100.0,
                540.0,
                112.0,
                12.0,
            ),
            span("and ends short.", 72.0, 114.0, 200.0, 126.0, 12.0),
            span(
                "second paragraph starts at the margin",
                72.0,
                130.0,
                540.0,
                142.0,
                12.0,
            ),
            span("and continues here", 72.0, 144.0, 540.0, 156.0, 12.0),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(got.len(), 2, "expected two paragraphs, got {got:?}");
        assert_eq!(
            got[0].0,
            "first paragraph runs to the margin and ends short."
        );
        assert_eq!(
            got[1].0,
            "second paragraph starts at the margin and continues here"
        );
    }

    /// A sub-point move of a box must not repartition a page. A deskew turns a
    /// page by a fraction of a degree, and every paragraph decision here reads
    /// the boxes that turn moved; a decision that flips on the last tenth of a
    /// point is the box noise rather than the page.
    ///
    /// The lines and the sizes are the 2-degree fax page's header as its stored
    /// reading reports them (C248). Each line moves by a different sub-point
    /// amount, which is what a turn by a fraction of a degree does to it, and
    /// the reading has to be the same: same items, same words, same labels. The
    /// one input this does not move is the size the recogniser estimated from
    /// each box's height; [`a_size_estimated_from_a_box_splits_two_short_lines`]
    /// pins that one.
    #[test]
    fn a_sub_point_box_move_does_not_repartition_the_page() {
        let header = |shift: [f64; 4]| {
            let lines = [
                ("To: City Library", [60.5, 101.5, 152.6, 117.0], 11.520),
                ("From: ACME Supplies", [61.2, 123.1, 189.7, 140.0], 11.808),
                (
                    "Date: 10 December 2026",
                    [60.5, 144.7, 214.9, 160.2],
                    11.232,
                ),
                ("Pages: 1", [59.8, 166.7, 110.2, 180.4], 9.504),
            ];
            let spans: Vec<Span> = lines
                .iter()
                .zip(shift)
                .map(|((text, bbox, size), delta)| {
                    let bbox = bbox.map(|edge| edge + delta);
                    span(text, bbox[0], bbox[1], bbox[2], bbox[3], *size)
                })
                .collect();
            analyze(&spans, [595.28, 841.89], &[])
        };
        let still = header([0.0; 4]);
        for shift in [[0.4, -0.4, 0.4, -0.4], [-0.4, 0.4, -0.4, 0.4]] {
            assert_eq!(
                texts(&header(shift)),
                texts(&still),
                "a sub-point move ({shift:?}) repartitioned the page"
            );
        }
    }

    /// Where the reading is **not** stable, pinned: two short OCR lines are one
    /// paragraph or two according to a size the recogniser estimated from their
    /// box heights. The 2-degree fax page's `To:` and `From:` lines are one
    /// paragraph as stored, where Tesseract reported 11.520 and 11.808 pt, and
    /// two when deskewed, where it reported 12.384 and 13.536 pt for the same
    /// 12.24 pt type; `size_changed` breaks at half a point.
    ///
    /// **PDF lines keep this reading.** Splitting any two short lines at one edge
    /// costs the corpus seven documents when it reads every page (`tracemonkey`
    /// rows only ours 97 → 536, 105 of them inside one item of the reference's;
    /// `math_gan` `list_item` agreement 40 → 9), so the estimate keeps its answer
    /// at every size (C249, C252). OCR lines take the label rule instead (C264).
    #[test]
    fn a_size_estimated_from_a_box_splits_two_short_lines() {
        // The labels are not the point here — on a page of four lines the taller
        // one is the title by size — so the words are what this test reads.
        let header = |to: f64, from: f64| {
            let spans = vec![
                span("To: City Library", 60.5, 101.5, 152.6, 117.0, to),
                span("From: ACME Supplies", 61.2, 123.1, 189.7, 140.0, from),
                span("Date: 10 December 2026", 60.5, 144.7, 214.9, 160.2, 11.232),
                span("Pages: 1", 59.8, 166.7, 110.2, 180.4, 9.504),
            ];
            texts(&analyze(&spans, [595.28, 841.89], &[]))
                .into_iter()
                .map(|(text, _)| text)
                .collect::<Vec<String>>()
        };
        // A fifth of a point apart, which is one type size: one paragraph.
        assert_eq!(
            header(11.520, 11.808),
            vec![
                "To: City Library From: ACME Supplies".to_string(),
                "Date: 10 December 2026".to_string(),
                "Pages: 1".to_string(),
            ],
            "the stored page's two labels are one paragraph"
        );
        // A point and a fifth apart, and the same type: two items.
        assert_eq!(
            header(12.384, 13.536),
            vec![
                "To: City Library".to_string(),
                "From: ACME Supplies".to_string(),
                "Date: 10 December 2026".to_string(),
                "Pages: 1".to_string(),
            ],
            "the deskewed page's two labels are two items, on no more than their \
             size estimate"
        );
    }

    #[test]
    fn two_columns_are_read_left_column_first() {
        // Real prose lines, unequal column lengths: a uniform grid would be a
        // table, so the fixture must not be one.
        let mut spans = Vec::new();
        let left = [
            "The left column carries a full sentence of prose.",
            "Its second line keeps running to the same right edge.",
            "A third line continues the same paragraph here.",
            "The fourth line carries on as the sentence unwinds.",
            "And the last line of this column stops early.",
        ];
        for (row, text) in left.iter().enumerate() {
            let y = 100.0 + row as f64 * 14.0;
            spans.push(span(text, 72.0, y, 290.0, y + 12.0, 12.0));
        }
        let right = [
            "The right column is a paragraph of its own.",
            "Its second line is a little longer than that.",
            "Its third and final line ends the column.",
        ];
        for (row, text) in right.iter().enumerate() {
            let y = 100.0 + row as f64 * 14.0;
            spans.push(span(text, 320.0, y, 540.0, y + 12.0, 12.0));
        }
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(got.len(), 2, "expected two column blocks, got {got:?}");
        assert!(
            got[0].0.starts_with("The left column"),
            "left column first: {:?}",
            got[0]
        );
        assert!(
            got[0].0.contains("stops early"),
            "left column read as a unit: {:?}",
            got[0]
        );
        assert!(
            !got[0].0.contains("right column"),
            "columns interleaved: {:?}",
            got[0]
        );
        assert!(got[1].0.starts_with("The right column"), "{:?}", got[1]);
        assert!(got[1].0.contains("ends the column"), "{:?}", got[1]);
    }

    /// A caption set beside column text on one baseline is spliced into it
    /// today, and this pins the splice: the gutter between a column and the
    /// lane beside it is narrower than the gap `runs_of` cuts at, so the row is
    /// one run of three columns' words. `tracemonkey.pdf` reads `Figure 1` and
    /// `Figure 2` exactly this way, which is why five of its twelve captions
    /// are demoted and its block order is 84.1% of its matched pairs.
    ///
    /// The column model (plan.md, C17a) has to turn this page into the left
    /// column's words, the caption and the right column's words — three items,
    /// the middle one a `caption` — and this test is what it replaces.
    #[test]
    fn a_caption_beside_column_text_is_spliced_into_it() {
        let spans = vec![
            span("In this way, the VM", 54.0, 100.0, 250.0, 110.0, 10.0),
            span(
                "Figure 1. Sample program: sieve of Eratosthenes.",
                252.0,
                100.0,
                470.0,
                110.0,
                10.0,
            ),
            span(
                "primes is records a trace tree covering a",
                472.0,
                100.0,
                558.0,
                110.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        // One item, three columns' words in it, and not even a space at the two
        // gutters: a 2 pt gap is below the word-space threshold, so the splice
        // is invisible to every rule that reads a line. (`tracemonkey`'s spans
        // carry the spaces, which is why its splice reads as words rather than
        // as these run-together ones — the defect is the same one.)
        assert_eq!(
            got,
            [(
                "In this way, the VMFigure 1. Sample program: sieve of Eratosthenes.\
                 primes is records a trace tree covering a"
                    .to_string(),
                "paragraph".to_string()
            )],
            "one spliced run today; C17a must make this three items"
        );
    }

    #[test]
    fn a_bigger_font_becomes_a_heading_and_a_numbered_one_keeps_its_level() {
        let spans = vec![
            span("1.2 Method", 72.0, 80.0, 200.0, 98.0, 18.0),
            span(
                "Body text at the body size, running on.",
                72.0,
                110.0,
                540.0,
                122.0,
                12.0,
            ),
            span(
                "More body text at the body size.",
                72.0,
                124.0,
                540.0,
                136.0,
                12.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(got[0].1, "section_header", "{got:?}");
        assert_eq!(got[0].0, "Method", "the number should be kept as a marker");
        match &out[0] {
            Element::Text { marker, level, .. } => {
                assert_eq!(marker.as_deref(), Some("1.2"));
                assert_eq!(*level, Some(2), "`1.2` is a second-level heading");
            }
            other => panic!("expected text, got {other:?}"),
        }
        assert_eq!(got[1].1, "paragraph");
    }

    #[test]
    fn an_unnumbered_first_heading_is_the_title() {
        let spans = vec![
            span("ACME Supplies", 60.0, 60.0, 313.0, 92.0, 20.0),
            span(
                "Body text at the body size, running on.",
                60.0,
                120.0,
                540.0,
                132.0,
                12.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert_eq!(texts(&out)[0].1, "title", "{:?}", texts(&out));
    }

    #[test]
    fn bullets_become_list_items_with_their_marker() {
        let spans = vec![
            span("\u{2022} first thing", 72.0, 100.0, 300.0, 112.0, 12.0),
            span("\u{2022} second thing", 72.0, 114.0, 300.0, 126.0, 12.0),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(got.len(), 2, "each bullet is its own item: {got:?}");
        assert!(got.iter().all(|(_, label)| label == "list_item"), "{got:?}");
        assert_eq!(got[0].0, "first thing");
    }

    #[test]
    fn a_first_line_indent_starts_a_paragraph() {
        // Paragraph two begins two ems in; both paragraphs are otherwise flush
        // to the same margin.
        let spans = vec![
            span(
                "the first paragraph runs all the way out",
                72.0,
                100.0,
                540.0,
                112.0,
                12.0,
            ),
            span(
                "and carries on to its second line",
                72.0,
                114.0,
                540.0,
                126.0,
                12.0,
            ),
            span(
                "a new paragraph starts indented here",
                96.0,
                128.0,
                540.0,
                140.0,
                12.0,
            ),
            span(
                "and continues flush to the margin",
                72.0,
                142.0,
                540.0,
                154.0,
                12.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(got.len(), 2, "expected two paragraphs, got {got:?}");
        assert_eq!(
            got[0].0,
            "the first paragraph runs all the way out and carries on to its second line"
        );
        assert_eq!(
            got[1].0,
            "a new paragraph starts indented here and continues flush to the margin"
        );
    }

    #[test]
    fn a_bibliography_entry_keeps_its_continuation() {
        // One entry set with a hanging indent: the lines under the entry's first
        // line start a little in from its own left edge, so they are the entry
        // going on rather than a paragraph of their own. Docling reads the three
        // lines as one `list_item`.
        let spans = vec![
            span(
                "Bengio, Y., Simard, P., and Frasconi, P. (1994). Learning long-term",
                72.0,
                100.0,
                540.0,
                112.0,
                10.0,
            ),
            span(
                "dependencies with gradient descent is difficult. IEEE Transactions",
                82.0,
                113.0,
                540.0,
                125.0,
                10.0,
            ),
            span(
                "on Neural Networks, 5(2), 157\u{2013}166.",
                82.0,
                126.0,
                300.0,
                138.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(got.len(), 1, "expected one entry, got {got:?}");
        assert_eq!(
            got[0].0,
            "Bengio, Y., Simard, P., and Frasconi, P. (1994). Learning long-term dependencies with gradient descent is difficult. IEEE Transactions on Neural Networks, 5(2), 157\u{2013}166."
        );
    }

    #[test]
    fn a_centred_line_is_not_an_indent() {
        // A narrow, centred line of a paragraph is far from the left edge, but it
        // is a continuation, not a new paragraph.
        let spans = vec![
            span(
                "a line that runs the full width of the measure",
                124.0,
                100.0,
                488.0,
                112.0,
                12.0,
            ),
            span(
                "more of the same line of text here",
                124.0,
                114.0,
                488.0,
                126.0,
                12.0,
            ),
            span("and it ends centred.", 268.0, 128.0, 346.0, 140.0, 12.0),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert_eq!(
            out.len(),
            1,
            "expected one paragraph, got {:?}",
            texts(&out)
        );
    }

    #[test]
    fn a_sub_numbered_line_is_a_section_not_a_list_item() {
        // Papers set section headings at body size, so the numbering is the only
        // signal that `3.1` introduces a section rather than an item.
        let spans = vec![
            span(
                "3.1 Encoder and Decoder Stacks",
                108.0,
                100.0,
                300.0,
                112.0,
                12.0,
            ),
            span(
                "1. first item of a real list",
                108.0,
                130.0,
                300.0,
                142.0,
                12.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(got[0].1, "section_header", "{got:?}");
        assert_eq!(got[0].0, "Encoder and Decoder Stacks");
        assert_eq!(got[1].1, "list_item", "{got:?}");
        match &out[0] {
            Element::Text { marker, level, .. } => {
                assert_eq!(marker.as_deref(), Some("3.1"));
                assert_eq!(*level, Some(2), "`3.1` is a second-level heading");
            }
            other => panic!("expected text, got {other:?}"),
        }
    }

    /// A paper sets its subsections in the bold face at the body's size, so
    /// nothing but the face says they are headings. `math_gan.pdf`'s
    /// `Acknowledgments` and `tracemonkey.pdf`'s `3.2 Trace Trees` are both the
    /// body's size; Docling calls both `section_header`.
    #[test]
    fn a_bold_line_at_the_body_size_is_a_heading_by_its_shape() {
        let spans = vec![
            span("A Paper Title", 72.0, 60.0, 300.0, 78.0, 18.0),
            span(
                "The body of the paper is set in a regular face and runs on",
                72.0,
                100.0,
                540.0,
                112.0,
                10.0,
            ),
            span(
                "for a second line so that the body size is known.",
                72.0,
                114.0,
                540.0,
                126.0,
                10.0,
            ),
            bold_span(
                "Order embeddings and skip-thoughts",
                72.0,
                140.0,
                260.0,
                152.0,
                10.0,
            ),
            span(
                "The regular text resumes here and explains the section.",
                72.0,
                160.0,
                540.0,
                172.0,
                10.0,
            ),
            span(
                "It runs on for a second line of the same paragraph.",
                72.0,
                174.0,
                540.0,
                186.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(
            got,
            [
                ("A Paper Title".to_string(), "title".to_string()),
                (
                    "The body of the paper is set in a regular face and runs on \
                     for a second line so that the body size is known."
                        .to_string(),
                    "paragraph".to_string()
                ),
                (
                    "Order embeddings and skip-thoughts".to_string(),
                    "section_header".to_string()
                ),
                (
                    "The regular text resumes here and explains the section. \
                     It runs on for a second line of the same paragraph."
                        .to_string(),
                    "paragraph".to_string()
                ),
            ],
            "the face alone is what makes the middle line a heading"
        );
    }

    /// A page whose outline names its headings keeps its paragraphs: the shape
    /// rule does not cut a bold line out of the one it was set in (C21's gate,
    /// which since C33 gates the split and not the label).
    #[test]
    fn a_bold_line_the_outline_names_no_heading_for_is_not_cut_from_its_paragraph() {
        let spans = vec![
            span("A Paper Title", 72.0, 60.0, 300.0, 78.0, 18.0),
            span(
                "The body of the paper is set in a regular face and runs on",
                72.0,
                100.0,
                540.0,
                112.0,
                10.0,
            ),
            span(
                "for a second line so that the body size is known.",
                72.0,
                114.0,
                540.0,
                126.0,
                10.0,
            ),
            bold_span(
                "Order embeddings and skip-thoughts",
                72.0,
                140.0,
                540.0,
                152.0,
                10.0,
            ),
            span(
                "The regular text resumes here and explains the section.",
                72.0,
                154.0,
                540.0,
                166.0,
                10.0,
            ),
        ];
        let out = analyze_page_with_headings(
            &spans,
            Page {
                size: [612.0, 792.0],
                number: 1,
                pictures: &[],
                rules: &[],
                vertical_rules: &[],
            },
            &[],
            DocumentHints {
                names_headings: true,
                ..Default::default()
            },
        );
        let got = texts(&out);
        let paragraph = got
            .iter()
            .find(|(text, _)| text.starts_with("Order embeddings and skip-thoughts"))
            .expect("the bold line is kept");
        assert_eq!(
            paragraph.1, "paragraph",
            "the outline names the document's headings, so the line is not cut out of its paragraph"
        );
        assert!(
            paragraph.0.contains("The regular text resumes here"),
            "the bold line stayed with the paragraph it was set in: {got:?}"
        );
    }

    /// A bold line at the body's size that is already its own block is a heading
    /// even when the document names headings in an outline: the outline names the
    /// numbered ones, and `math_layernorm`'s supplementary headings are in none.
    #[test]
    fn a_standalone_bold_line_is_a_heading_when_the_document_names_its_headings() {
        let spans = vec![
            span("A Paper Title", 72.0, 60.0, 300.0, 78.0, 18.0),
            span(
                "The body of the paper is set in a regular face and runs on",
                72.0,
                100.0,
                540.0,
                112.0,
                10.0,
            ),
            span(
                "for a second line so that the body size is known.",
                72.0,
                114.0,
                540.0,
                126.0,
                10.0,
            ),
            bold_span(
                "Order embeddings and skip-thoughts",
                72.0,
                140.0,
                260.0,
                152.0,
                10.0,
            ),
            span(
                "The regular text resumes here and explains the section.",
                90.0,
                160.0,
                540.0,
                172.0,
                10.0,
            ),
        ];
        let out = analyze_page_with_headings(
            &spans,
            Page {
                size: [612.0, 792.0],
                number: 1,
                pictures: &[],
                rules: &[],
                vertical_rules: &[],
            },
            &[],
            DocumentHints {
                names_headings: true,
                ..Default::default()
            },
        );
        let got = texts(&out);
        let heading = got
            .iter()
            .find(|(text, _)| text == "Order embeddings and skip-thoughts")
            .expect("the bold line is kept");
        assert_eq!(heading.1, "section_header", "{got:?}");
        let body = got
            .iter()
            .find(|(text, _)| text.starts_with("The regular text resumes"))
            .expect("the body line is kept");
        assert_eq!(body.1, "paragraph", "{got:?}");
    }

    /// Bold body text below the body's size (a figure's label, a table's
    /// header) is not a heading: only a line at or above the body is.
    #[test]
    fn a_bold_line_below_the_body_size_stays_text() {
        let spans = vec![
            span(
                "The body of the paper is set in a regular face and runs on",
                72.0,
                100.0,
                540.0,
                112.0,
                10.0,
            ),
            span(
                "for a second line so that the body size is known.",
                72.0,
                114.0,
                540.0,
                126.0,
                10.0,
            ),
            bold_span("Step 1: encode", 72.0, 140.0, 180.0, 150.0, 8.0),
            span(
                "The regular text resumes here and explains the figure.",
                72.0,
                158.0,
                540.0,
                170.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert!(
            got.iter().all(|(_, label)| label != "section_header"),
            "{got:?}"
        );
    }

    /// A caption is a caption however it is set. `ruled_table.pdf` sets both
    /// its table captions in the bold face at the body's size, and they must
    /// not become headings by their shape.
    #[test]
    fn a_bold_caption_at_the_body_size_stays_a_caption() {
        let spans = vec![
            span("A Paper Title", 72.0, 60.0, 300.0, 78.0, 18.0),
            span(
                "The body of the paper is set in a regular face and runs on",
                72.0,
                100.0,
                540.0,
                112.0,
                10.0,
            ),
            bold_span(
                "Table 2. A plain ruled table",
                72.0,
                140.0,
                300.0,
                152.0,
                10.0,
            ),
            span(
                "The regular text resumes here and explains the table.",
                72.0,
                176.0,
                540.0,
                188.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert!(
            got.contains(&(
                "Table 2. A plain ruled table".to_string(),
                "caption".to_string()
            )),
            "{got:?}"
        );
    }

    /// A page can set all of its text at one size. Its largest line is then
    /// the body itself, and a bold line in the upper third is still a heading:
    /// the title rule has no larger text to name.
    #[test]
    fn a_bold_heading_on_a_uniform_size_first_page_is_read() {
        let spans = vec![
            span(
                "The body of the paper is set in a regular face and runs on",
                72.0,
                72.0,
                540.0,
                84.0,
                10.0,
            ),
            span(
                "for a second line so that the body size is known.",
                72.0,
                86.0,
                540.0,
                98.0,
                10.0,
            ),
            bold_span(
                "Order embeddings and skip-thoughts",
                72.0,
                110.0,
                260.0,
                122.0,
                10.0,
            ),
            span(
                "The regular text resumes here and explains the section.",
                72.0,
                134.0,
                540.0,
                146.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert!(
            got.contains(&(
                "Order embeddings and skip-thoughts".to_string(),
                "section_header".to_string()
            )),
            "{got:?}"
        );
    }

    /// The same page, with the heading set on the body's own leading: nothing
    /// else can split it off. No size change, no indent, the line above it is
    /// full width and the gap is too small to make a leaf of its own — so the
    /// bold shape is the only rule left, and on a uniform page it must still
    /// fire.
    #[test]
    fn a_bold_heading_on_a_uniform_size_page_splits_off_its_paragraph() {
        let spans = vec![
            span(
                "The body of the paper is set in a regular face and runs on",
                72.0,
                72.0,
                540.0,
                84.0,
                10.0,
            ),
            span(
                "for a second line so that the body size is known.",
                72.0,
                86.0,
                540.0,
                98.0,
                10.0,
            ),
            bold_span(
                "Order embeddings and skip-thoughts",
                72.0,
                104.0,
                260.0,
                116.0,
                10.0,
            ),
            span(
                "The regular text resumes here and explains the section.",
                72.0,
                122.0,
                540.0,
                134.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert!(
            got.contains(&(
                "Order embeddings and skip-thoughts".to_string(),
                "section_header".to_string()
            )),
            "the bold heading stayed in the paragraph before it: {got:?}"
        );
    }

    /// A title wrapped onto a second line is one title: the bold second line is
    /// the page's largest size, so the shape rule must not split it off.
    #[test]
    fn a_wrapped_bold_title_keeps_its_second_line() {
        let spans = vec![
            bold_span(
                "Trace-based Just-in-Time Type Specialization for Dynamic",
                72.0,
                72.0,
                540.0,
                90.0,
                18.0,
            ),
            bold_span("Languages", 72.0, 96.0, 150.0, 114.0, 18.0),
            span(
                "The body of the paper is set in a regular face and runs on",
                72.0,
                140.0,
                540.0,
                152.0,
                10.0,
            ),
            span(
                "for a second line so that the body size is known.",
                72.0,
                154.0,
                540.0,
                166.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(
            got[0],
            (
                "Trace-based Just-in-Time Type Specialization for Dynamic Languages".to_string(),
                "title".to_string()
            ),
            "{got:?}"
        );
    }

    /// A title's second line can be set a step smaller than its first: the page
    /// sets the title in small capitals, so the line opening with a capital set
    /// larger reports the capital's size and the one opening with a small capital
    /// reports the smaller one (`math_seq2seq.pdf`: `NEURAL MACHINE TRANSLATION`
    /// over `BY JOINTLY LEARNING TO ALIGN AND TRANSLATE`). It is one title.
    #[test]
    fn a_title_whose_second_line_is_set_a_step_smaller_stays_one_title() {
        let spans = vec![
            span("NEURAL MACHINE TRANSLATION", 108.0, 76.0, 360.0, 93.0, 17.2),
            span(
                "BY JOINTLY LEARNING TO ALIGN AND TRANSLATE",
                108.0,
                99.5,
                610.0,
                113.0,
                13.8,
            ),
            span(
                "The body of the paper is set in a regular face and runs on",
                108.0,
                140.0,
                540.0,
                152.0,
                10.0,
            ),
            span(
                "for a second line so that the body size is known.",
                108.0,
                154.0,
                540.0,
                166.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(
            got[0],
            (
                "NEURAL MACHINE TRANSLATION BY JOINTLY LEARNING TO ALIGN AND TRANSLATE".to_string(),
                "title".to_string()
            ),
            "{got:?}"
        );
    }

    /// A heading set below the title is its own item, however far under it the
    /// title's own leading would reach: the gap is what says the title ended.
    #[test]
    fn a_heading_below_the_title_is_not_its_second_line() {
        let spans = vec![
            bold_span("NEURAL MACHINE TRANSLATION", 108.0, 76.0, 360.0, 93.0, 17.2),
            span(
                "BY JOINTLY LEARNING TO ALIGN AND TRANSLATE",
                108.0,
                125.0,
                610.0,
                139.0,
                13.8,
            ),
            span(
                "The body of the paper is set in a regular face and runs on",
                108.0,
                160.0,
                540.0,
                172.0,
                10.0,
            ),
            span(
                "for a second line so that the body size is known.",
                108.0,
                174.0,
                540.0,
                186.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(got[0].1, "title", "{got:?}");
        assert_eq!(got[1].1, "section_header", "{got:?}");
    }

    /// One page whose heading runs onto a second line, the second line placed where
    /// the caller says: `irs_f1040`'s `Presidential Election Campaign` is set bold on
    /// two lines at one left edge, and the body below it is a regular face.
    fn wrapped_heading(heading: &str, under: &str, under_left: f64) -> Vec<Span> {
        vec![
            bold_span(heading, 72.0, 100.0, 300.0, 112.0, 10.0),
            bold_span(under, under_left, 114.0, 260.0, 126.0, 10.0),
            span(
                "The body of the paper is set in a regular face and runs on",
                72.0,
                140.0,
                540.0,
                152.0,
                10.0,
            ),
            span(
                "for a second line so that the body size is known.",
                72.0,
                154.0,
                540.0,
                166.0,
                10.0,
            ),
        ]
    }

    /// A wrapped bold heading is one heading: the bold line under it, at the heading's
    /// own left edge, is the heading's second line rather than a heading of its own.
    /// Two lines that only look alike stay apart — a **numbered** line is a heading of
    /// its own (`4.1 Activations over time` under `4 Experiments`), and a line set at
    /// another left edge begins another item.
    #[test]
    fn a_wrapped_bold_heading_joins_only_the_line_set_under_it() {
        let joined = analyze(
            &wrapped_heading("Filing Status", "Head of household", 72.0),
            [612.0, 792.0],
            &[],
        );
        assert_eq!(
            texts(&joined)[0],
            (
                "Filing Status Head of household".to_string(),
                "section_header".to_string()
            ),
            "{:?}",
            texts(&joined)
        );

        let numbered = analyze(
            &wrapped_heading("4 Experiments", "4.1 Activations over time", 72.0),
            [612.0, 792.0],
            &[],
        );
        assert_eq!(
            texts(&numbered)[0].0,
            "4 Experiments",
            "{:?}",
            texts(&numbered)
        );
        assert_eq!(
            texts(&numbered)[1].0,
            "Activations over time",
            "{:?}",
            texts(&numbered)
        );
        match &numbered[1] {
            // The number is the line's own marker, taken off its text: a numbered line
            // begins an item of its own.
            Element::Text { marker, .. } => assert_eq!(marker.as_deref(), Some("4.1")),
            other => panic!("expected text, got {other:?}"),
        }

        let apart = analyze(
            &wrapped_heading("Income", "Wages, salaries, and tips", 112.0),
            [612.0, 792.0],
            &[],
        );
        assert_eq!(texts(&apart)[0].0, "Income", "{:?}", texts(&apart));
        assert_eq!(
            texts(&apart)[1].0,
            "Wages, salaries, and tips",
            "{:?}",
            texts(&apart)
        );
    }

    #[test]
    fn heading_depth_counts_parts_not_digits() {
        assert_eq!(heading_level(Some("3.1")), 2);
        assert_eq!(heading_level(Some("10.2")), 2);
        assert_eq!(heading_level(Some("2.1.3")), 3);
        assert_eq!(heading_level(Some("III.")), 1);
        assert_eq!(heading_level(Some("4)")), 1);
    }

    #[test]
    fn a_decimal_number_is_not_a_list_marker() {
        // Chart axis labels look exactly like multi-level numbering, so the
        // leading zero in `0.9` is what tells them apart.
        for text in ["0.9 without batch norm", "0.5 1.0 1.5 velocity"] {
            let spans = vec![span(text, 72.0, 100.0, 300.0, 112.0, 12.0)];
            let out = analyze(&spans, [612.0, 792.0], &[]);
            assert_eq!(texts(&out)[0].1, "paragraph", "{text:?} became a list item");
        }
    }

    #[test]
    fn a_year_is_not_a_list_marker() {
        let spans = vec![span(
            "2019. Results improved substantially.",
            72.0,
            100.0,
            540.0,
            112.0,
            12.0,
        )];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert_eq!(texts(&out)[0].1, "paragraph", "{:?}", texts(&out));
    }

    #[test]
    fn a_rotated_margin_stamp_does_not_join_the_line_it_crosses() {
        // A sideways stamp in the left margin overlaps a line of body text
        // vertically *and* horizontally, so only the rotation itself separates
        // them - and joining them would corrupt both.
        let spans = vec![
            rotated_span(
                "arXiv:1706.03762v7 [cs.CL] 2 Aug 2023",
                32.0,
                520.0,
                44.0,
                700.0,
                20.0,
            ),
            span(
                "the abstract runs across the measure here",
                108.0,
                531.0,
                461.0,
                543.0,
                12.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(got.len(), 2, "the stamp must stand alone: {got:?}");
        assert!(
            got.iter().any(|(t, _)| t.starts_with("arXiv:1706")),
            "the stamp was swallowed: {got:?}"
        );
        assert!(
            got.iter().any(|(t, _)| t.starts_with("the abstract")),
            "the abstract line was lost: {got:?}"
        );
    }

    #[test]
    fn a_lone_year_is_not_the_title() {
        // The IRS form prints `2025` at 24 pt above everything else. It is a
        // stamp on the page, not the document's name.
        let spans = vec![
            span("2025", 260.0, 40.0, 330.0, 66.0, 24.0),
            span(
                "Department of the Treasury",
                60.0,
                100.0,
                300.0,
                112.0,
                12.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert!(
            got.iter().all(|(_, l)| l != "title"),
            "a year must not be titled: {got:?}"
        );
    }

    #[test]
    fn a_margin_stamp_does_not_reorder_the_page() {
        // Page 3 of `basicapi.pdf`: a heading at the top, a footer line halfway
        // down, and the producer's stamp in the far left bottom corner. A
        // vertical split would treat that stamp as a left column and read it
        // *before* the heading, so the split has to be refused.
        let spans = vec![
            span("Paragraph 1.1", 45.35, 77.88, 175.35, 97.88, 20.0),
            span("page 3 / 3", 389.28, 813.49, 595.28, 825.49, 12.0),
            span(
                "Powered by TCPDF (www.tcpdf.org)",
                2.83,
                839.66,
                18.83,
                840.66,
                1.0,
            ),
        ];
        let out = analyze(&spans, [595.28, 842.0], &[]);
        let got: Vec<String> = texts(&out).into_iter().map(|(t, _)| t).collect();
        assert_eq!(
            got,
            vec![
                "Paragraph 1.1".to_string(),
                "page 3 / 3".to_string(),
                "Powered by TCPDF (www.tcpdf.org)".to_string(),
            ],
            "the page is not in reading order"
        );
    }

    #[test]
    fn a_rotated_stamp_is_never_the_title() {
        // Page 1 of the arXiv paper carries a 20 pt stamp down the left margin
        // and a 17 pt title across the top. The stamp is the largest type on the
        // page and its box reaches into the upper third, so only its rotation
        // keeps it out of the title slot.
        let spans = vec![
            rotated_span(
                "arXiv:1706.03762v7 [cs.CL] 2 Aug 2023",
                32.0,
                100.0,
                44.0,
                500.0,
                20.0,
            ),
            span(
                "Attention Is All You Need",
                211.0,
                145.0,
                400.0,
                162.0,
                17.0,
            ),
            span(
                "The dominant sequence transduction models are based on complex",
                108.0,
                300.0,
                504.0,
                312.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        let title = got.iter().find(|(_, l)| *l == "title");
        assert_eq!(
            title.map(|(t, _)| t.as_str()),
            Some("Attention Is All You Need"),
            "the sideways stamp was titled: {got:?}"
        );
        // And it is the page's, not the document's: Docling files this stamp as
        // `page_header`, and reading it as a section heading put a 20 pt margin
        // note in the document's outline.
        assert!(
            got.iter()
                .any(|(t, l)| t.starts_with("arXiv:1706") && *l == "page_header"),
            "the stamp must survive as the page's furniture: {got:?}"
        );
    }

    #[test]
    fn a_sideways_block_inside_the_text_is_still_the_document() {
        // Rotation alone does not make furniture: a rotated table's cells and a
        // sideways heading are read as text, and only a block in the page's own
        // outer margin is the page's.
        let spans = vec![
            rotated_span("Table 4: hyperparameters", 200.0, 100.0, 212.0, 400.0, 12.0),
            span(
                "The dominant sequence transduction models are based on complex",
                108.0,
                500.0,
                504.0,
                512.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        // Which label it gets is the size rule's business; what matters here is
        // that the page's margin did not claim it.
        assert!(
            got.iter()
                .any(|(t, l)| t.starts_with("Table 4") && *l != "page_header"),
            "a rotated block inside the text is not page furniture: {got:?}"
        );
    }

    #[test]
    fn figure_captions_are_labelled() {
        let spans = vec![span(
            "Figure 3: architecture of the model.",
            72.0,
            500.0,
            300.0,
            512.0,
            10.0,
        )];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert_eq!(texts(&out)[0].1, "caption");
    }

    #[test]
    fn a_picture_lands_before_the_text_below_it() {
        let spans = vec![
            span("text above the figure", 72.0, 100.0, 540.0, 112.0, 12.0),
            span("text below the figure", 72.0, 400.0, 540.0, 412.0, 12.0),
        ];
        let pictures = [[100.0, 200.0, 300.0, 350.0]];
        let out = analyze(&spans, [612.0, 792.0], &pictures);
        assert_eq!(kinds(&out), vec!["text", "picture", "text"], "{out:?}");
    }

    #[test]
    fn a_picture_that_no_text_group_covers_is_still_emitted() {
        let spans = vec![span("only text", 72.0, 100.0, 200.0, 112.0, 12.0)];
        let pictures = [[500.0, 700.0, 560.0, 760.0]];
        let out = analyze(&spans, [612.0, 792.0], &pictures);
        assert!(out
            .iter()
            .any(|e| matches!(e, Element::Picture { index: 0, .. })));
    }

    #[test]
    fn aligned_cells_become_a_table() {
        // One span per cell, which is what a table row actually produces.
        let mut spans = Vec::new();
        for (row, cells) in [
            ["Name", "Qty", "Price"],
            ["Widget", "4", "2.50"],
            ["Gadget", "1", "9.00"],
        ]
        .iter()
        .enumerate()
        {
            let y = 100.0 + row as f64 * 14.0;
            for (left, text) in [(72.0, cells[0]), (200.0, cells[1]), (300.0, cells[2])] {
                spans.push(span(text, left, y, left + 40.0, y + 12.0, 12.0));
            }
        }
        let out = analyze(&spans, [612.0, 792.0], &[]);
        match &out[0] {
            Element::Table { rows, .. } => {
                assert_eq!(rows.len(), 3, "{rows:?}");
                assert_eq!(rows[0], vec!["Name", "Qty", "Price"], "{rows:?}");
                assert_eq!(rows[1][0], "Widget");
                assert_eq!(rows[2][2], "9.00");
            }
            other => panic!("expected a table, got {other:?}"),
        }
    }

    #[test]
    fn a_two_row_marker_block_is_not_a_table() {
        // The dagger footnotes on page 1 of the arXiv paper are two rows with an
        // aligned second column and no number anywhere: a hanging indent.
        let mut spans = Vec::new();
        for (row, (marker, text)) in [
            ("\u{2020}", "Work performed while at Google Brain."),
            ("\u{2021}", "Work performed while at Google Research."),
        ]
        .iter()
        .enumerate()
        {
            let y = 100.0 + row as f64 * 14.0;
            spans.push(span(marker, 108.0, y, 113.0, y + 12.0, 12.0));
            spans.push(span(text, 118.0, y, 300.0, y + 12.0, 12.0));
        }
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert!(
            out.iter().all(|e| matches!(e, Element::Text { .. })),
            "a footnote block became a grid: {out:?}"
        );
    }

    /// The rows of a note block, as `math_seq2seq.pdf` page 4 publishes them: a marker
    /// column and a text column, two rows, each with a number in it.
    fn a_note_block() -> Vec<Span> {
        vec![
            span("3", 120.7, 698.3, 124.0, 704.1, 6.0),
            span(
                "http://www.statmt.org/wmt14/translation-task.html",
                126.0,
                699.0,
                390.5,
                708.1,
                9.0,
            ),
            span("4", 120.7, 709.2, 124.0, 715.0, 6.0),
            span(
                "Implementations are available at https://github.com/lisa-groundhog/GroundHog .",
                126.0,
                710.0,
                479.0,
                719.0,
                9.0,
            ),
        ]
    }

    /// The rule the page draws above those notes.
    const NOTE_RULE: [[f64; 4]; 1] = [[108.0, 697.4, 251.5, 697.4]];

    #[test]
    fn a_note_block_under_the_pages_rule_is_not_a_table() {
        // Every test a table is found by says this is one: two aligned rows, a number in
        // each. The page's own mark is the one thing that says otherwise — it drew a rule
        // over these rows, and a page does not draw one over a table.
        let out = analyze_page(&a_note_block(), [612.0, 792.0], &[], &NOTE_RULE, &[], 4);
        assert!(
            out.iter().all(|e| matches!(e, Element::Text { .. })),
            "a note block became a grid: {out:?}"
        );
        // And two notes stay two notes: a note row is one line of the page's text, and
        // merged with the next the second note's marker ends up in the middle of a
        // paragraph, where nothing looks for it.
        let notes: Vec<&str> = out
            .iter()
            .filter_map(|e| match e {
                Element::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(notes.len(), 2, "{notes:?}");
        assert!(notes[0].starts_with("3 http://"), "{notes:?}");
        assert!(notes[1].starts_with("4 Implementations"), "{notes:?}");
    }

    #[test]
    fn the_same_rows_with_no_rule_over_them_are_a_table() {
        // The rule is what decides it, and nothing else: the numbers that make this a
        // table by the ordinary tests are in the rows either way.
        let out = analyze_page(&a_note_block(), [612.0, 792.0], &[], &[], &[], 4);
        assert!(
            matches!(out.first(), Some(Element::Table { .. })),
            "expected a table with no rule to say otherwise: {out:?}"
        );
    }

    #[test]
    fn a_rule_above_a_note_block_high_on_the_page_does_not_make_it_notes() {
        // The rule has to be the page's *foot* rule: a note is set at the foot of a page,
        // and a table with a rule over it in the body is still a table.
        let mut spans = a_note_block();
        for span in &mut spans {
            span.bbox[1] -= 500.0;
            span.bbox[3] -= 500.0;
        }
        let rules = [[108.0, 197.4, 251.5, 197.4]];
        let out = analyze_page(&spans, [612.0, 792.0], &[], &rules, &[], 4);
        assert!(
            matches!(out.first(), Some(Element::Table { .. })),
            "a table in the body was read as notes: {out:?}"
        );
    }

    #[test]
    fn a_display_equation_is_a_formula_not_a_title() {
        // The largest thing in the upper third of page 1 is the title by the
        // size rule; an equation is a formula first.
        let spans = [span("L(w) = (y - wx)^2", 240.0, 100.0, 372.0, 112.0, 12.0)];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        match &out[0] {
            Element::Text { label, level, .. } => {
                assert_eq!(label, "formula", "{out:?}");
                assert_eq!(*level, None, "a formula is not a heading");
            }
            other => panic!("expected a formula, got {other:?}"),
        }
    }

    #[test]
    fn a_text_run_with_no_advance_still_has_a_box() {
        // `math_seq2seq.pdf` sets `Tx × Ty` past the right margin: clamped, its
        // two edges land on the page's own edge, and the box must not vanish.
        for (left, right) in [(612.0, 612.0), (612.2, 612.4)] {
            let spans = [span("Tx × Ty", left, 100.0, right, 112.0, 10.0)];
            let out = analyze(&spans, [612.0, 792.0], &[]);
            let bbox = match &out[0] {
                Element::Text { bbox, .. } => *bbox,
                other => panic!("expected text, got {other:?}"),
            };
            assert!(bbox[2] > bbox[0], "the box has no width: {bbox:?}");
            assert!(bbox[2] <= 612.0, "the box left the page: {bbox:?}");
        }
    }

    #[test]
    fn a_lone_piece_of_an_equation_is_not_a_formula() {
        for line in [
            "√", "i=1", "j =1", "i=1 i=1", "= 0", "−→", "∫ ∫", "∏T", "∑Tx",
        ] {
            assert!(!is_formula_line(line), "{line:?} was read as an equation");
        }
    }

    #[test]
    fn an_index_under_a_sum_is_rejoined_with_its_equation() {
        let spans = [
            span(
                "μ = 1 ∑D zi, σ = √ 1 ∑D (zi − )2 (16)",
                72.0,
                100.0,
                300.0,
                112.0,
                10.0,
            ),
            span("i=1 i=1", 160.0, 112.0, 200.0, 122.0, 8.0),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert_eq!(out.len(), 1, "the index became an item: {out:?}");
        match &out[0] {
            Element::Text { text, label, .. } => {
                assert_eq!(label, "formula", "{out:?}");
                assert!(text.ends_with("i=1 i=1"), "the index was lost: {text:?}");
            }
            other => panic!("expected a formula, got {other:?}"),
        }
    }

    #[test]
    fn two_equations_on_consecutive_lines_are_not_joined() {
        let spans = [
            span("a = b + c", 72.0, 100.0, 160.0, 112.0, 10.0),
            span("d = e + f", 72.0, 114.0, 160.0, 126.0, 10.0),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let formulas: Vec<&str> = out
            .iter()
            .filter_map(|e| match e {
                Element::Text { text, label, .. } if label == "formula" => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(formulas, ["a = b + c", "d = e + f"], "{out:?}");
    }

    #[test]
    fn the_fixture_equations_are_formula_lines() {
        for line in [
            "L(w) = (y - wx)^2",
            "w = (x y) / (x^2)",
            "w <- w - a * dL/dw",
        ] {
            assert!(is_formula_line(line), "{line:?}");
        }
    }

    #[test]
    fn a_paragraph_that_ends_in_an_equation_is_not_split() {
        // The split is for a heading that names its display; a sentence that
        // reaches its equation through its own words stays one paragraph, even
        // when the notation after it would stand alone.
        let spans = [span(
            "We optimise the weights g2 = 2 (wx - y) x",
            72.0,
            100.0,
            330.0,
            112.0,
            10.0,
        )];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert_eq!(out.len(), 1, "a paragraph was split: {out:?}");
        assert!(
            matches!(&out[0], Element::Text { label, .. } if label != "formula"),
            "a paragraph's equation became a formula: {out:?}"
        );
    }

    #[test]
    fn an_equation_after_a_heading_is_split_off_it() {
        // `math_batchnorm` p.1's opening: the heading and the transform it
        // introduces set on one baseline.
        let spans = [span(
            "1 Introduction ℓ / F2(F1(u; Θ1); Θ2)",
            72.0,
            100.0,
            330.0,
            112.0,
            12.0,
        )];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert_eq!(out.len(), 2, "the equation is an item of its own: {out:?}");
        match (&out[0], &out[1]) {
            (
                Element::Text { text, label, .. },
                Element::Text {
                    label: equation, ..
                },
            ) => {
                assert_eq!(text, "1 Introduction", "the heading keeps its own words");
                assert_ne!(label, "formula", "the heading is not the equation");
                assert_eq!(equation, "formula", "the equation is a formula");
            }
            other => panic!("expected a heading and a formula, got {other:?}"),
        }
    }

    #[test]
    fn a_sentence_that_leads_into_a_formula_is_not_split() {
        // No full stop, and an `=` in the line: the connectors are what say the
        // sentence has not ended, so this stays one paragraph.
        for line in [
            "The value is x = y",
            "The model is x = y.",
            "where x = y is the input",
        ] {
            let spans = [span(line, 72.0, 100.0, 240.0, 112.0, 10.0)];
            let out = analyze(&spans, [612.0, 792.0], &[]);
            assert_eq!(out.len(), 1, "{line:?} was split: {out:?}");
            assert!(
                matches!(&out[0], Element::Text { label, .. } if label != "formula"),
                "{line:?} became a formula: {out:?}"
            );
        }
    }

    #[test]
    fn a_sentence_with_an_equals_sign_is_not_a_formula() {
        let spans = [
            span("The model is x = y.", 72.0, 100.0, 190.0, 112.0, 10.0),
            span(
                "and the rest follows from it.",
                72.0,
                120.0,
                210.0,
                132.0,
                10.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert!(
            out.iter()
                .all(|e| matches!(e, Element::Text { label, .. } if label != "formula")),
            "prose was read as an equation: {out:?}"
        );
    }

    #[test]
    fn an_algorithm_step_with_an_equals_sign_is_not_a_formula() {
        let spans = [span(
            "2: for k = 1 : : : K do",
            72.0,
            100.0,
            240.0,
            112.0,
            10.0,
        )];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert!(
            matches!(&out[0], Element::Text { label, .. } if label == "paragraph"),
            "an algorithm's step became an equation: {out:?}"
        );
    }

    #[test]
    fn a_display_equation_is_its_own_item_between_two_paragraphs() {
        let spans = [
            span("The gradient is", 72.0, 100.0, 160.0, 112.0, 10.0),
            span("g = 2 (wx - y) x", 72.0, 118.0, 180.0, 130.0, 10.0),
            span("and the update follows.", 72.0, 136.0, 210.0, 148.0, 10.0),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let labels: Vec<&str> = out
            .iter()
            .map(|e| match e {
                Element::Text { label, .. } => label.as_str(),
                _ => "other",
            })
            .collect();
        assert_eq!(labels, ["paragraph", "formula", "paragraph"], "{out:?}");
    }

    #[test]
    fn a_missing_column_boundary_merges_the_cells_it_separates() {
        // Three columns and four rows: the first is the header under a heavier
        // rule, and the third draws no boundary between its last two cells — a
        // cell merged across them.
        let mut spans = Vec::new();
        for (y, cells) in [
            (100.0, vec!["Item", "Qty", "Unit"]),
            (126.0, vec!["Widgets", "12", "4.50"]),
            (152.0, vec!["Delivery", "Included"]),
            (178.0, vec!["Tax", "-", "0.50"]),
        ] {
            for (i, text) in cells.iter().enumerate() {
                let left = [72.0, 252.0, 372.0][i];
                spans.push(span(text, left + 6.0, y, left + 46.0, y + 12.0, 10.0));
            }
        }
        let rules = [[72.0, 114.0, 492.0, 115.5], [72.0, 120.0, 492.0, 120.5]];
        let vertical = [
            [72.0, 96.0, 72.5, 192.0],
            [252.0, 96.0, 252.5, 192.0],
            [372.0, 96.0, 372.5, 148.0],
            [372.0, 176.0, 372.5, 192.0],
            [492.0, 96.0, 492.5, 192.0],
        ];
        let out = analyze_page(&spans, [612.0, 792.0], &[], &rules, &vertical, 1);
        match &out[0] {
            Element::Table {
                grid: Some(grid), ..
            } => {
                assert_eq!((grid.num_rows, grid.num_cols), (4, 3), "{grid:?}");
                let merged = grid
                    .cells
                    .iter()
                    .find(|cell| cell.text == "Included")
                    .expect("the merged cell");
                assert_eq!(
                    (merged.start_row, merged.start_col, merged.col_span),
                    (2, 1, 2),
                    "{grid:?}"
                );
                let header: Vec<usize> = grid
                    .cells
                    .iter()
                    .filter(|cell| cell.column_header)
                    .map(|cell| cell.start_row)
                    .collect();
                assert_eq!(
                    header,
                    [0, 0, 0],
                    "the heavier rule did not mark the header"
                );
            }
            other => panic!("expected a ruled table, got {other:?}"),
        }
    }

    #[test]
    fn a_two_row_table_with_a_number_is_a_table() {
        let mut spans = Vec::new();
        for (row, cells) in [["Metric", "Value"], ["Accuracy", "0.94"]]
            .iter()
            .enumerate()
        {
            let y = 100.0 + row as f64 * 14.0;
            for (left, text) in [(72.0, cells[0]), (300.0, cells[1])] {
                spans.push(span(text, left, y, left + 40.0, y + 12.0, 12.0));
            }
        }
        let out = analyze(&spans, [612.0, 792.0], &[]);
        match &out[0] {
            Element::Table { rows, .. } => {
                assert_eq!(rows.len(), 2, "{rows:?}");
                assert_eq!(rows[1], vec!["Accuracy", "0.94"], "{rows:?}");
            }
            other => panic!("expected a table, got {other:?}"),
        }
    }

    #[test]
    fn a_single_span_with_wide_spaces_is_not_a_table() {
        let spans = vec![
            span("Name    Qty    Price", 72.0, 100.0, 400.0, 112.0, 12.0),
            span("Widget    4    2.50", 72.0, 114.0, 400.0, 126.0, 12.0),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert!(
            out.iter().all(|e| matches!(e, Element::Text { .. })),
            "{out:?}"
        );
    }

    #[test]
    fn prose_is_never_mistaken_for_a_table() {
        let spans = vec![
            span(
                "This is an ordinary sentence of prose text.",
                72.0,
                100.0,
                540.0,
                112.0,
                12.0,
            ),
            span(
                "And another one that follows it directly.",
                72.0,
                114.0,
                540.0,
                126.0,
                12.0,
            ),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        assert_eq!(kinds(&out), vec!["text"], "prose became a grid: {out:?}");
        assert_eq!(
            texts(&out)[0].0,
            "This is an ordinary sentence of prose text. And another one that follows it directly."
        );
    }

    #[test]
    fn a_page_with_no_text_keeps_its_pictures() {
        let out = analyze(&[], [612.0, 792.0], &[[0.0, 0.0, 612.0, 792.0]]);
        assert_eq!(out.len(), 1);
        assert!(matches!(out[0], Element::Picture { index: 0, .. }));
    }

    #[test]
    fn a_scan_with_ocr_lines_produces_readable_blocks() {
        // The invoice fixture: a heading, then widely spaced detail lines.
        let spans = vec![
            span("ACME Supplies", 57.6, 62.9, 313.0, 92.6, 20.0),
            span("Invoice Number 12345", 59.5, 119.0, 300.0, 133.4, 12.0),
            span("Date 2026-10-12", 59.5, 157.4, 236.2, 171.8, 12.0),
            span("Widget assembly 42.00", 58.1, 224.6, 323.5, 243.4, 12.0),
            span("Delivery charge 8.00", 59.5, 258.2, 301.4, 277.0, 12.0),
            span("Total Due 50.00", 57.6, 330.7, 259.7, 348.5, 12.0),
        ];
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        // The page's own leading is wider than a paragraph break, so each line is
        // its own block — but nothing is glued together or split mid-line.
        assert_eq!(
            got[0].1, "title",
            "the big first line is the title: {got:?}"
        );
        assert_eq!(got[0].0, "ACME Supplies");
        assert_eq!(
            got.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>(),
            vec![
                "ACME Supplies",
                "Invoice Number 12345",
                "Date 2026-10-12",
                "Widget assembly 42.00",
                "Delivery charge 8.00",
                "Total Due 50.00",
            ],
            "{got:?}"
        );
    }

    #[test]
    fn tightly_spaced_ocr_lines_become_one_paragraph() {
        // The same invoice re-OCR'd with normal single spacing: 12 pt text on a
        // 14 pt pitch leaves a 2 pt gap, which is not a paragraph break.
        let spans = (0..4)
            .map(|row| {
                let y = 100.0 + row as f64 * 14.0;
                span(
                    "a tightly spaced line of scanned text",
                    60.0,
                    y,
                    400.0,
                    y + 12.0,
                    12.0,
                )
            })
            .collect::<Vec<_>>();
        let out = analyze(&spans, [612.0, 792.0], &[]);
        let got = texts(&out);
        assert_eq!(got.len(), 1, "expected one block, got {got:?}");
        assert_eq!(
            got[0].0,
            "a tightly spaced line of scanned text a tightly spaced line of scanned text a tightly spaced line of scanned text a tightly spaced line of scanned text"
        );
    }
}
