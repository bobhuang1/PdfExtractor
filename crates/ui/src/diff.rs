//! Comparing our output with a Docling reference, block by block.
//!
//! The window has a **Compare** mode: point it at a reference that Docling
//! produced for the same document — a file, or a folder of them named after each
//! document, which is the layout of `test-data/golden/docling/` — and every
//! document that finishes is shown beside the reference, line by line.
//!
//! This is not the golden comparison (`cli/tests/docling_golden_test.rs`). That
//! one decides *pass or fail* against budgets and is the authority on whether
//! our reading is good enough; this one *shows* where the two readings differ,
//! so a person can look. The definitions do have to agree where they overlap —
//! the metric printed under each panel is the same "share of the reference's
//! characters that ours also has", and equations are excluded from it for the
//! same reason (Docling writes LaTeX where we linearise Office Math to Unicode,
//! so an equation's *spelling* is not evidence about anything).
//!
//! How the two documents are lined up: each is reduced to a flat list of blocks
//! in the order its body tree puts them, and the two lists are aligned the way a
//! diff aligns two files — a block is paired with at most one on the other side,
//! pairs never cross, and a block with no counterpart of its own is shown alone
//! on its side. `body.children` is what makes the order the document's own
//! rather than "every text, then every table", and a group (`#/groups/N` —
//! Docling encloses a picture area, a list or a run of formulas in one) is walked
//! where it stands, so a picture inside a picture area still comes out between
//! the paragraphs that surround it. A block the tree never mentions is appended
//! rather than dropped.
//!
//! Where both producers published a box, that box takes part in the score the
//! alignment picks pairs by, not just in the joining afterwards. The words keep the
//! gate — a pair is a link at all only if their words clear `LINK_THRESHOLD`, and
//! no box can invent one or unmake one — but the boxes decide *which* of two links
//! the alignment takes: a pair both producers put in the same place on the same page
//! is worth `PLACE_BONUS` more, which is what tells apart two pairs the words
//! cannot (a picture a document lists twice, in one order on each side: only the box
//! says which copy is which), and a pair they put in different places loses
//! `PLACE_COST`, which is what makes two such pairs lose to the one pair the boxes
//! agree about. A pair the boxes contradict is never hidden by any of this: it is a
//! row like any other, which then says where each reading put the block. Nothing of
//! it happens for a pair of equations (their text is a rendering, not words, so the
//! boxes have nothing to add to what `EQUATION_SIMILARITY` already does) nor for a
//! document without geometry, which is every flow format — a DOCX is compared by
//! content exactly as before.
//!
//! Two readings do not always agree about the order of the same things — a
//! drawing Docling puts after the caption it belongs to and we put before it,
//! say — and an alignment that respects order cannot pair such a pair at all:
//! pairing both would make the pairs cross. The boxes therefore decide which of
//! the crossing pairs the alignment can take (the one they agree about) and which
//! is left standing, and what is left over is joined afterwards, by **page and
//! box**: two blocks that stand alone, are the same kind of thing, and occupy the
//! same place on the same page are one thing read twice, and the row says so.
//! Only leftovers can be joined this way — content still decides everything it
//! can — and only where the producer published a box, which the PDF producers do
//! and the flow formats (DOCX, `.doc`, Markdown) do not, so an ordering
//! disagreement between two readings of a DOCX still shows one row a side. A
//! joined row carries the overlap that joined it, and the summary counts them,
//! because this step is a heuristic rather than a comparison and a reader has to
//! be able to tell the two apart.
//!
//! Docling's side of a PDF is *finer* than ours: its backend writes an item per
//! line, where the layout pass here joins the lines of a paragraph into one block.
//! An alignment that pairs by content alone therefore reports each of those
//! per-line items as one the reference has and we do not, and a panel full of that
//! says "missing" about words we hold in full. A reference item whose own *words*
//! stand, in order, inside one of our blocks is therefore a row of its own kind —
//! [`Verdict::Contained`] — and a run of consecutive items that one block of ours
//! holds is one row, so a paragraph the reference read as a dozen lines is one line
//! of the panel rather than a dozen, and what is left as "only the reference" is
//! text we really did not read. What counts as "inside" is either the reference's
//! letters running from one of our word boundaries to another — a reference item that
//! is a piece of one of our numbers is two readings, not one, and stays one-sided,
//! while a field label our own reading spaced out letter by letter is still
//! recognised as ours — or, for an item the reference wrote with **no letters in it
//! at all**, its box lying inside a block of ours *beside whose words it stands*.
//! That second arm is what a filled-in form looks like: Docling writes a dotted leader
//! or a rule as an item of its own, so on `irs_f1040` a line whose words we hold in
//! full is read by the reference as two or three word fragments with leader items
//! between them, and every leader would otherwise stand as a line saying the reference
//! holds text we do not — 266 such rows of the one form's reading. The alignment can
//! consume a run only while its items *stand together*, so a reference item we do not
//! hold sitting between two we do breaks it: those two words are still ours, and a
//! second step (`fold_contained`) takes them onto the block that holds them, the
//! leader items of the line along with them, which is why it runs before the box
//! joining.
//!
//! Three limits keep that second arm from claiming more than it can show. It decides
//! by *where* alone, so it needs a box from *both* producers (the PDFs publish one,
//! the flow formats do not): a document without geometry is compared by content
//! exactly as before. It is asked only of an item that has nothing else to offer. And
//! it takes such an item only onto a block of ours that already holds *words* of the
//! reference: a leader standing among the fragments of a line we read is part of that
//! line, while a rule standing alone in our block's area is the reference's own
//! reading of it — one thing, not a piece of another — and if the two boxes are simply
//! in the same place then the joining by position is what pairs them, and says on the
//! row that the boxes are what paired them.
//!
//! A table of ours holds a reference item the same way, by its cells' words: a cell's
//! paragraphs are words we read, joined into the row's text, and Docling writes each of
//! them as an item of its own, so a nested table's cell sentences are a containment in the
//! table rather than text we are said not to have read. A table is a holder only and never
//! a piece of one: its text is a rendering this project invented, and one table lying
//! inside another would mean nothing.
//!
//! What that leaves is the rest of a form's dotted leaders: items with no letters in
//! them at all that no block of ours holds and none stands under — lines our reading
//! produced no block for, and rules we did not read as anything. Nothing can be compared
//! with such an item: it carries no letters to match, and there is nothing of ours lying
//! along it. It is therefore **placed** rather than listed: a row that says
//! what Docling wrote and where it lies, counted in [`Summary::placed`] instead of among
//! the rows only the reference has, because a panel that called punctuation its words
//! cannot match "text we do not have" would be claiming to know something it does not.
//!
//! A line of a form is not one item, though: Docling writes *each dot* of a dotted leader
//! as an item of its own, and the rule under them as another, all sharing a line and a
//! vertical range. A row each would make one line of a form twenty-odd rows of the panel —
//! `irs_f1040`'s 327 items stand on 25 lines — and the finding would be buried in the
//! reading of it. So adjacent items standing on one line of one page are placed
//! **together**: one row that names how many items it stands for and the extent they
//! cover, with [`Summary::placed`] counting rows rather than items. What lies between two
//! such items decides whether they are a run at all: they have to be neighbours in
//! *Docling's* order, so a row that holds reference items comes between them and they are
//! placed apart from it — while a block of ours read on that line holds nothing of the
//! reference's and does not, because the line is one line of the form whatever each
//! reading wrote along it.
//!
//! A placement is not left to be read off coordinates, either: the row carries the item's
//! box as fractions of the page it lies on ([`Placement`]), which the panel draws inside an
//! outline of that page — the outline being the page's own size as the reference stated it
//! — so which line of a form a leader belongs to is seen rather than worked out. A page
//! whose size the reference never states has nothing to draw the box *on*: those rows are
//! placed and named like the rest, and drawn nowhere.
//!
//! One row is one line of a form, and a form is many lines: a row's own drawing answers
//! *which line is this item on*, not *what does the form look like*. So the placed items
//! are collected the other way round as well — every one of them, grouped by the page it
//! lies on ([`PlacedPage`]) — and the panel draws each page once, with all of its boxes at
//! once, so a form's leader pattern is one picture rather than one thumbnail per row. It
//! is built before the rows are cut to `MAX_ROWS`, so a long form's page is whole even
//! where its rows are not, and it holds *items* rather than rows: the picture is of what
//! the reference wrote, dot run by dot run, not of the lines the rows were grouped into.
//!
//! What the rows add up to is measured three ways beyond the verdict counts, because
//! two readings can agree on every *block* and still disagree about what it is or where
//! it goes. **Per label** ([`LabelScore`]): of the blocks each reading wrote with a label,
//! how many the other reading answered, and how many it answered with the same label —
//! precision says whether the labels we write are the ones the reference uses for those
//! blocks, recall says which of the reference's labels we never use, so a caption we read
//! but call body text is a low caption recall rather than a finding typed from the
//! output text. **Order** ([`Order`]): of the blocks both readings have, the share that
//! stand in the same relative order on both sides — the alignment itself cannot disagree
//! about order (its pairs never cross), so the blocks it could not pair are matched by
//! their words afterwards, and a swap between two blocks both readings hold is a
//! discordant pair rather than two one-sided rows nobody adds up. And **what we emit
//! nothing for** ([`MissingLabel`]): the reference's items standing on a row with no block
//! of ours at all, grouped by the label the reference gave them, so "51 checkboxes we do
//! not have" is a number with samples rather than a claim about the whole document.
//! None of the three is ratcheted (`Numbers` does not remember them): they measure a
//! reading rather than hold it, and a gate on a label or an order is a decision to take
//! with the numbers in hand.
//!
//! The work is bounded, because a window must not hang on a pathological
//! document: at most `MAX_BLOCKS` blocks a side are aligned (the alignment is
//! quadratic in that), at most `MAX_ROWS` rows are sent to the page, and every
//! text is clipped to `MAX_TEXT` characters. What was left out is counted in
//! [`Summary::truncated`], so a truncated view never claims to be the whole one.
//!
//! A comparison can also be held against a **memory**: the numbers a previous run
//! measured for the same document, kept in the repository beside the references
//! (`test-data/golden/compare-baseline.json`, written and checked by
//! `tests/corpus_report_test.rs`, which also records there *how* it was measured —
//! [`Measurement`]). A document the memory has falls below a [`Report::floor`] and the
//! panel refuses to present it as an ordinary comparison: a reading whose numbers went
//! the wrong way is news, not a list of rows to review. How much of the ratchet is held
//! follows the two measurements: when the run's settings match the remembered ones,
//! every rule applies ([`Numbers::worse_than`]); when they do not — the window's default
//! `--ocr auto` against a baseline measured with OCR off — only the **floor** under a
//! form's placed items applies ([`Numbers::below_placed_floor`]), because that floor is
//! about the reading rather than about how the two readings agree, while `differs` and
//! the character agreement are counts an OCR mode moves. The rules are the corpus
//! report's own and the numbers are [`Numbers`], reduced by [`Numbers::of`] from a
//! [`Report`] on both sides, so the panel, the ratchet and the command line's
//! `--compare` mode (which runs the same [`Report::hold_to_floor`] to fail a build) all
//! mean the same thing.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// How similar two blocks have to be before they are paired. Below this they are
/// two one-sided rows, which is what a shortened or reworded block looks like.
const LINK_THRESHOLD: f64 = 0.5;

/// What a reference item wholly inside one of our blocks is worth to the
/// alignment, *per item*. Runs are made of words ([`contained_runs`]), so what this
/// buys is a line the reference read as several items being one row.
///
/// The alignment maximises its total, so this only has to beat leaving the item
/// alone, which is worth nothing; and it must not outbid a block that really
/// matches another, which clears `LINK_THRESHOLD` — a single contained item ties
/// that at worst. Being per item is what makes a run one row rather than a row for
/// the first item and a one-sided row for each of the rest.
const CONTAINED_SCORE: f64 = LINK_THRESHOLD;

/// Blocks aligned per side. The alignment is quadratic: 2,000 x 2,000 is four
/// million cells, which is a moment's work and a few tens of megabytes.
const MAX_BLOCKS: usize = 2000;

/// Rows sent to the page. A pair of 2,000-block documents cannot produce more
/// than 4,000, and a panel nobody can read is not a diff.
const MAX_ROWS: usize = 2000;

/// Characters kept of each side's text in a row.
const MAX_TEXT: usize = 300;

/// A hair, for a character share that has been through JSON: the baseline file records
/// the exact `f64`, and this only keeps a round-trip from being read as a regression.
const AGREEMENT_EPSILON: f64 = 1e-9;

/// The pairs of blocks both readings need before a document's reading order is held to a
/// figure. A document of two matched blocks is either 100% or 0% in order, which says
/// nothing about the reading and everything about the document's size, and the corpus
/// report already ranks such a document below its tables for the same reason.
pub const ORDER_PAIRS_TO_HOLD: usize = 10;

/// The decimals the reading order is printed with in a regression message.
///
/// Three, not one: the score is a ratio of pair agreements to *all* the pairs of matched
/// blocks, so a document of 168 blocks is scored over 14,028 comparisons and a block that
/// moves costs a few thousandths of a point. `irs_f1040` under C51 printed
/// `96.8% → 96.8%` while the ratchet refused it — the refusal named no change a reader
/// could see, let alone argue with.
const ORDER_DECIMALS: usize = 3;

/// How far the reading order may fall before it is a fall: one digit at [`ORDER_DECIMALS`].
///
/// A smaller difference is one the message renders as the same two numbers, so refusing on
/// it would be a refusal with no change in it. The smallest change the score can express is
/// one comparison — 0.005 points on `math_seq2seq`'s 193 matched blocks, 0.029 on
/// `math_gan`'s 84 — so a real reordering still refuses; only a document of a thousand
/// blocks or more could move by less than this digit in one comparison.
const ORDER_EPSILON: f64 = 1e-5;

/// Samples kept of a [`MissingLabel`]'s text, and characters of each: enough to name the
/// kind of item that is missing (a caption's opening words, a form's checkbox) without
/// sending the whole item a second time — its row already carries the text.
const MISSING_SAMPLES: usize = 3;
const MISSING_SAMPLE_CHARS: usize = 60;

/// The labels both tools use for ordinary body text.
///
/// Docling writes it as `text`; we write it as `paragraph`. The golden
/// comparison treats the whole set as one label for exactly the same reason: a
/// panel that called that a difference on every row of every document would
/// bury the differences a reader is looking for.
const BODY_LABELS: [&str; 4] = ["text", "paragraph", "code", "reference"];

/// How similar two equations are assumed to be.
///
/// An equation's text is never comparable — LaTeX against Unicode — so any two
/// equations are treated as the same equation as far as the *alignment* is
/// concerned, and the row is marked as a notation difference rather than a
/// defect. What the reference has and we do not is still a one-sided row.
const EQUATION_SIMILARITY: f64 = 0.9;

/// The least two pictures are assumed to have in common when nothing says they
/// are different pictures.
///
/// A picture with no image on one side and a PNG on the other are the *same*
/// picture read differently — that is the whole point of the Rasterise mode of
/// this window — but their texts (a media type and a size against "(no image)")
/// share too few bigrams to clear the link threshold on their own. Two pictures
/// are therefore paired as long as nothing better is on offer: a pair whose
/// media type and size agree exactly still scores 1.0 and is preferred. The
/// floor is withheld where the boxes put the two pictures in different places —
/// see [`picture_similarity`].
const PICTURE_FLOOR: f64 = 0.6;

/// How much of the smaller of two boxes has to lie inside the other before the
/// two blocks are taken to be the same thing in the same place.
///
/// Half is deliberately forgiving: two producers draw the box of the same table
/// or drawing slightly differently — one may take in the frame, the other only
/// the pixels — and it is the *ordering* disagreement this rule exists for. Two
/// blocks that merely brush past each other are left alone.
const PLACE_OVERLAP: f64 = 0.5;

/// What the boxes are worth to the alignment *on their own*, where the words put
/// two candidate pairings on the same footing.
///
/// A tenth of what a link is worth: enough to decide between two pairs the words
/// call equally alike — a document that lists the same drawing twice, in one order
/// on each side, where only the box says which drawing is which — and small on
/// purpose, because this nudge is how far the boxes may outweigh the words. It can
/// never make a link of its own: the words keep the gate (see [`link_score`]), so
/// two blocks in the same place whose words are not a link at all are still not
/// one (the joining by position pairs those, and says so on the row).
const PLACE_BONUS: f64 = LINK_THRESHOLD / 10.0;

/// What a pairing the boxes contradict loses to one they agree about.
///
/// As much as a link needs at all (`LINK_THRESHOLD`). The size is not a taste:
/// two identical pictures listed in opposite orders are offered to the alignment as
/// two pairs, each worth the full similarity, while the one pairing the boxes do
/// agree about is worth one such pair plus `PLACE_BONUS`. Losing this much apiece
/// is what makes those two pairs (worth `2 - 2 * PLACE_COST`) lose to the one right
/// one, so the alignment takes the pair the boxes point at and leaves the other two
/// blocks to be joined in the same place afterwards.
///
/// It is a cost in preference, not a veto: the words still decide whether there is
/// a link at all, so a block the reference read somewhere else is still one row — a
/// difference that says where each side put it — rather than two one-sided rows
/// claiming the other reading has nothing there.
const PLACE_COST: f64 = LINK_THRESHOLD;

/// Which array of a Docling document a block came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Text,
    Table,
    Picture,
}

impl Kind {
    /// The kind a body-tree reference names, if it names one at all.
    fn of_ref(reference: &str) -> Option<Kind> {
        match reference.trim_start_matches("#/").split('/').next()? {
            "texts" => Some(Kind::Text),
            "tables" => Some(Kind::Table),
            "pictures" => Some(Kind::Picture),
            _ => None,
        }
    }
}

/// One comparable block of a document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Block {
    pub kind: Kind,
    pub label: String,
    /// What the block carries: a text item's text, a table's cells, or a
    /// picture's media type and size. A picture with no image says so — that is
    /// a reading worth seeing.
    pub text: String,
    /// A table's cells as the document laid them out, when this is a table.
    /// The page paints a block from `text`; the redline report uses this grid
    /// so a cell boundary and its merges survive a narrow viewport.
    #[serde(skip)]
    pub table: Option<TableGrid>,
    /// The page it sits on. Flow formats (DOCX, `.doc`, Markdown) publish no
    /// geometry, so this is absent for them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The box it occupies: what the alignment weighs a pairing by, and what
    /// joins two rows that stand in the same place. Not sent to the page: the page
    /// paints a row from `page`, and a box no reader can see is not worth the
    /// bytes of every row of every document.
    #[serde(skip)]
    pub(crate) place: Option<Place>,
    /// Set when a block of ours covers this item's box although nothing pairs the two:
    /// the item stands on a row of its own, the row keeps that verdict, and the statement
    /// is only that we read something where it lies (C214).
    #[serde(skip)]
    pub(crate) covered_by_ours: bool,
}

impl Block {
    /// The block's box as a page preview needs it, in fractions of its page.
    ///
    /// The comparison keeps `place` private because raw page coordinates are not
    /// useful to a reader; a report still needs the same box in the form the
    /// panel draws. This is that view of the block, and it is absent exactly
    /// when the block has no geometry or its page never stated a size.
    pub fn placement(&self) -> Option<Placement> {
        self.place.and_then(placement_of)
    }
}

/// A table's cells laid out on its grid, with merged cells kept as spans.
///
/// The outer vector is the row, the inner vector the column. A cell appears
/// once, at the slot where its span starts; the slots it covers are `None`.
/// A genuinely blank cell is an empty `TableGridCell`, so the renderer can
/// tell it from a slot a merge has taken.
#[derive(Debug, Clone, PartialEq)]
pub struct TableGrid {
    /// The number of columns every row has, including trailing blank ones.
    pub columns: usize,
    pub rows: Vec<Vec<Option<TableGridCell>>>,
}

impl TableGrid {
    /// Lay out plain rows with no merges, for a table that only publishes text.
    pub fn from_rows(rows: &[Vec<String>]) -> Self {
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        TableGrid {
            columns,
            rows: rows
                .iter()
                .map(|row| {
                    (0..columns)
                        .map(|column| {
                            Some(TableGridCell {
                                text: row.get(column).cloned().unwrap_or_default(),
                                row_span: 1,
                                col_span: 1,
                            })
                        })
                        .collect()
                })
                .collect(),
        }
    }

    /// Whether the grid has no drawable cells.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() || self.columns == 0
    }

    /// The cell starting at a grid position, or `None` when a merge covers it.
    pub fn cell(&self, row: usize, column: usize) -> Option<&TableGridCell> {
        self.rows.get(row)?.get(column)?.as_ref()
    }
}

/// One cell of a [`TableGrid`].
#[derive(Debug, Clone, PartialEq)]
pub struct TableGridCell {
    pub text: String,
    /// Rows and columns the cell covers, at least one each.
    pub row_span: usize,
    pub col_span: usize,
}

/// Where a block sits on its page.
///
/// Both producers publish boxes, but not in the same frame: ours are measured
/// from the page's top-left corner (`CoordOrigin::Topleft`) and Docling's from
/// its bottom-left, and the page's height is what turns one into the other. A
/// `Place` is therefore always top-left — the upper edge is the smaller `y` — so
/// that two boxes can be compared without asking which producer wrote them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Place {
    /// The page, numbered the way both producers number pages: from 1.
    pub page: i64,
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    /// The page's own size in points, when the document states it: what turns a box
    /// into a shape that can be drawn, and nothing else. No comparison uses it — a
    /// document that publishes no page sizes still has geometry wherever its producer
    /// wrote top-left boxes — and it is `None` when the size is not published, in
    /// which case the one row that draws a box draws nothing.
    pub page_size: Option<(f64, f64)>,
}

/// What a row says about the two sides.
/// (Kebab case: the page paints a row by its name, so `ours-only` is a class.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    /// Both sides read the block the same way: same kind, same label, same text.
    Same,
    /// Both sides have the block and only its *notation* differs, which is an
    /// equation written as LaTeX on one side and Unicode on the other.
    Notation,
    /// Both sides have the block, and they disagree about something a reader
    /// would notice: the label, or the words.
    Differs,
    /// Both sides have the block and the reference's part of it lies wholly inside
    /// ours: Docling read an item per line where we read a block per paragraph, so
    /// `ours` holds one block and `theirs` the run of items inside it. The words the
    /// reference has are all there; what the two readings disagree about is where an
    /// item ends. One item of the run may hold no letters at all — a dotted leader or
    /// a rule — and be there for lying along our line, which the row's note says
    /// apart from the ones that were taken by their words.
    Contained,
    /// Only our output has it.
    OursOnly,
    /// Only the reference has it.
    TheirsOnly,
    /// The reference's item has no letters in it at all — a dotted leader, a rule — and
    /// no block of ours holds it or lies along it, so there is nothing to compare and
    /// nothing to miss: the row stands for *where* the item is rather than for text the
    /// other reading lacks. What it is and where it lies are on the row's note, and the
    /// count is [`Summary::placed`].
    Placed,
}

/// One line of the side-by-side comparison.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub kind: Kind,
    pub verdict: Verdict,
    /// Our side of the row: one block, or none when only the reference has this.
    /// A list rather than one field because a row is a *partition* of both
    /// readings, and the reference's finer one can put a run of its items against
    /// a single block of ours — so no block is ever shown in two rows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ours: Vec<Block>,
    /// The reference's side: one block, such a run, or none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub theirs: Vec<Block>,
    /// Why the row is not `same`, in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Where the reference's item lies, on a row that stands for a *place* rather than
    /// for a comparison — the panel draws it, so a reader sees where the item is
    /// instead of reading two pairs of coordinates. Absent on every other row: a box no
    /// reader can see is not worth the bytes of every row of every document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<Placement>,
}

/// A box on a page, in the form a panel draws one: where it is as fractions of the page
/// and what shape that page is.
///
/// Both producers measure in points, so the fractions are of the page's own size, and
/// the outline the panel draws is the shape of the page the item was really found on.
/// Only a row that stands for a place carries one.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    /// The page the item lies on, numbered as both producers number pages: from 1.
    pub page: i64,
    /// The page's size in points, which is the shape the box is drawn in.
    pub width: f64,
    pub height: f64,
    /// The box's left edge and top edge as fractions of the page, and its width and
    /// height the same way, all measured from the page's top-left corner — the frame
    /// the comparison puts both producers' boxes in.
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Every placed item of one page, so the panel can draw a page's leader pattern in one
/// picture rather than one thumbnail per row.
///
/// The rows say *what* was placed, one line of a form at a time; this says where every
/// one of those items lies, together, on the shape of the page they share. It is built
/// from the rows *before* they are cut to `MAX_ROWS`, so a long form's page is whole
/// even where its rows are not — the drawing is a picture of the document, not of the
/// part of it the panel had room to list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacedPage {
    /// The page, numbered as both producers number pages: from 1.
    pub page: i64,
    /// The page's own size in points, the shape the boxes are drawn in. A page whose
    /// size the reference never states has no outline to draw boxes on, so it is not
    /// listed here at all — its items are still named, one line at a time, on their rows.
    pub width: f64,
    pub height: f64,
    /// Every placed item on the page, in the reference's own order, as a box in fractions
    /// of the page — the same fractions a row's own `placement` carries.
    pub boxes: Vec<PlacedBox>,
}

/// One placed item's box, as a page drawing needs it: fractions of the page, and nothing
/// else. The page's number and size live once on [`PlacedPage`] rather than repeated on
/// every box of it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacedBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// What comparing a document found, in numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub rows: usize,
    pub same: usize,
    pub notation: usize,
    pub differs: usize,
    /// Rows where the reference's item (or the run of them) lies wholly inside one
    /// of our blocks: the same words, cut into items by the other reading — or a
    /// dotted leader or a rule, which has no words in it and lies along our line.
    pub contained: usize,
    pub ours_only: usize,
    pub theirs_only: usize,
    /// Rows that stand for a *place* rather than for a comparison: the reference's items
    /// there have no letters in them at all (dotted leaders, a rule), no block of ours
    /// holds them or lies along them, and the row says where they lie. Deliberately not
    /// counted among the rows only the reference has, which mean text we do not hold.
    ///
    /// Rows, not items: the items of one line of a form are placed as one row, which
    /// names how many of them it stands for. Counting items here instead would put a
    /// number in this tally that no row in the panel shows.
    pub placed: usize,
    /// Rows formed by joining two one-sided rows that stand in the same place:
    /// the two readings read the same thing, in a different order. Reported
    /// rather than left implicit, because content did not decide these.
    pub paired_by_position: usize,
    /// Share of the reference's alphanumeric characters that ours also has,
    /// counted as multisets so a repeated character has to be present twice.
    /// Equations are excluded; see the module note.
    pub text_agreement: f64,
    pub pages_ours: usize,
    pub pages_theirs: usize,
    /// The AcroForm widgets each reading published, ours then the reference's: the items
    /// Docling labels `checkbox_*`. Counted from the documents rather than from the rows,
    /// which are cut to what the panel lists, so a long form is counted whole.
    pub widgets_ours: usize,
    pub widgets_theirs: usize,
    /// The items each reading set in a named style, ours then the reference's: Docling's
    /// `formatting` block (bold, italic, underline, strikethrough, script), which the
    /// reference publishes and this reading does not yet emit at all.
    pub formatted_ours: usize,
    pub formatted_theirs: usize,
    /// The items each reading set as the page's furniture, ours then the reference's:
    /// Docling's `content_layer`. C111 found the field on every item of both readings and
    /// held nowhere; this pair is the one cell of that census with values on both sides
    /// (95 against 104), so it is a comparison rather than a placeholder.
    #[serde(default)]
    pub furniture_ours: usize,
    #[serde(default)]
    pub furniture_theirs: usize,
    /// Blocks and rows left out of this view because the work is bounded.
    pub truncated: usize,
    /// What the comparison noticed beyond the block rows: a page missing from
    /// one side, a page measured differently by more than a point.
    pub notes: Vec<String>,
    /// How each reading named the blocks it wrote, and how many of each label the other
    /// reading answered with the same label. One entry per label seen, in label order.
    #[serde(default)]
    pub labels: Vec<LabelScore>,
    /// Of the blocks both readings have, how many stand in the same relative order on
    /// both sides. A document with fewer than two such blocks has no order to disagree
    /// about and scores 1.
    #[serde(default)]
    pub order: Order,
    /// The reference's items no block of ours answers at all, grouped by label: what a
    /// reading emits nothing for, rather than a row only the reference happens to have.
    /// A placed row is not here: its items have no letters and are counted where they lie
    /// ([`Summary::placed`]).
    #[serde(default)]
    pub missing: Vec<MissingLabel>,
}

impl Summary {
    fn of(rows: &[Row]) -> Summary {
        let mut summary = Summary {
            rows: rows.len(),
            same: 0,
            notation: 0,
            differs: 0,
            contained: 0,
            ours_only: 0,
            theirs_only: 0,
            placed: 0,
            paired_by_position: 0,
            text_agreement: 1.0,
            pages_ours: 0,
            pages_theirs: 0,
            widgets_ours: 0,
            widgets_theirs: 0,
            formatted_ours: 0,
            formatted_theirs: 0,
            furniture_ours: 0,
            furniture_theirs: 0,
            truncated: 0,
            notes: Vec::new(),
            labels: Vec::new(),
            order: Order::default(),
            missing: Vec::new(),
        };
        for row in rows {
            match row.verdict {
                Verdict::Same => summary.same += 1,
                Verdict::Notation => summary.notation += 1,
                Verdict::Differs => summary.differs += 1,
                Verdict::Contained => summary.contained += 1,
                Verdict::OursOnly => summary.ours_only += 1,
                Verdict::TheirsOnly => summary.theirs_only += 1,
                Verdict::Placed => summary.placed += 1,
            }
        }
        summary
    }
}

/// How one label fared in the comparison: how many blocks each reading wrote with it, and
/// how many of them met a block of the other reading that carried the same label.
///
/// The two rates answer different questions, and the counts are kept so a reader can see
/// what either rate was a share *of*:
///
/// * **Precision** is `ours_agreed / ours_answered`: of our blocks the reference answered at
///   all, the share it answered with the same label. A block of ours the other reading has
///   nothing beside is left out of the denominator — that is a coverage question, counted as
///   `ours_only`, rather than a question about what we called the block.
/// * **Recall** is `theirs_agreed / theirs`: of the reference's items carrying the label, the
///   share we met with it. An item we do not have at all is in the denominator and not the
///   numerator, which is what makes a label we never write read as a 0 rather than as
///   absent — the IRS form's 51 `checkbox_unselected` items are 0/51 here, and
///   [`Summary::missing`] says which of them no row answers at all.
///
/// The labels are grouped the way the comparison groups them ([`label_group`]): the words
/// the two tools use for ordinary body text (`text`, `paragraph`, `code`, `reference`) are
/// one label, so "paragraph vs text" is not a difference on every row of every document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelScore {
    /// The label, as both readings use it once the body labels are grouped.
    pub label: String,
    /// Blocks of ours carrying it.
    pub ours: usize,
    /// Of ours, the ones standing on a row the reference answered at all.
    pub ours_answered: usize,
    /// Of ours, the ones standing on a row with a reference item of the same label.
    pub ours_agreed: usize,
    /// The reference's items carrying it.
    pub theirs: usize,
    /// Of the reference's, the ones standing on a row with a block of ours at all.
    pub theirs_answered: usize,
    /// Of the reference's, the ones standing on a row with a block of ours of the same label.
    pub theirs_agreed: usize,
}

impl LabelScore {
    fn new(label: &str) -> LabelScore {
        LabelScore {
            label: label.to_string(),
            ours: 0,
            ours_answered: 0,
            ours_agreed: 0,
            theirs: 0,
            theirs_answered: 0,
            theirs_agreed: 0,
        }
    }

    /// Of our blocks of this label that the reference answered, the share it answered with
    /// the same label. `None` when it answered none of them: a rate with nothing in its
    /// denominator is not 0% or 100%, it is unmeasured.
    pub fn precision(&self) -> Option<f64> {
        share(self.ours_agreed, self.ours_answered)
    }

    /// Of the reference's items carrying this label, the share we met with it. `None` when
    /// the reference wrote none, which is every label only we use.
    pub fn recall(&self) -> Option<f64> {
        share(self.theirs_agreed, self.theirs)
    }

    /// Of the reference's items carrying this label, the share a block of ours stands
    /// beside at all — answered, whatever label we gave it. Recall and this together tell
    /// "read as something else" (answered but not agreed) from "not read at all".
    pub fn answered(&self) -> Option<f64> {
        share(self.theirs_answered, self.theirs)
    }
}

fn share(count: usize, total: usize) -> Option<f64> {
    (total > 0).then(|| count as f64 / total as f64)
}

/// How the two readings order the blocks they both have.
///
/// Counted over every pair of blocks the comparison matched — the ones the alignment could
/// pair in order, and the ones it had to leave one-sided whose words the other reading has
/// as well (see [`matched_order`]) — as the share of those pairs of pairs that stand in the
/// same relative order on both sides. A swap between two blocks both readings hold is the
/// one thing a sequence alignment can never say about itself: its pairs do not cross, so the
/// swap arrives as two one-sided rows, and this is where it becomes a number.
///
/// The score is a *share*, not a correlation: `in_order / (in_order + out_of_order)`, 1 when
/// the readings order the blocks they share the same way. A document with fewer than two
/// matched blocks has no order to disagree about, and scores 1 with `pairs` 1 or less — the
/// count is on the struct so a reader can tell "the order agrees" from "there was nothing
/// to order".
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    /// Blocks the comparison matched across the two readings.
    pub pairs: usize,
    /// Pairs of those blocks standing in the same relative order on both sides.
    pub in_order: usize,
    /// Pairs of those blocks standing in opposite orders.
    pub out_of_order: usize,
    /// `in_order / (in_order + out_of_order)`, or 1 when there was nothing to compare.
    pub score: f64,
}

impl Default for Order {
    fn default() -> Order {
        Order {
            pairs: 0,
            in_order: 0,
            out_of_order: 0,
            score: 1.0,
        }
    }
}

impl Order {
    fn of(pairs: &[(usize, usize)]) -> Order {
        let mut order = Order {
            pairs: pairs.len(),
            ..Order::default()
        };
        for (index, (ours, theirs)) in pairs.iter().enumerate() {
            for (other_ours, other_theirs) in &pairs[index + 1..] {
                if ours == other_ours || theirs == other_theirs {
                    continue;
                }
                if (ours < other_ours) == (theirs < other_theirs) {
                    order.in_order += 1;
                } else {
                    order.out_of_order += 1;
                }
            }
        }
        let counted = order.in_order + order.out_of_order;
        if counted > 0 {
            order.score = order.in_order as f64 / counted as f64;
        }
        order
    }
}

/// The reference's items no block of ours answers, grouped by the label the reference gave
/// them.
///
/// Every item counts once, and a row standing for a place is not here: its item has no
/// letters in it and is answered by where it lies ([`Summary::placed`]), which is a
/// different statement from "we read nothing there". The samples are the first few items'
/// words, clipped, so the group can be recognised without opening the rows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissingLabel {
    /// The label, grouped as [`LabelScore`] groups it.
    pub label: String,
    /// How many of the reference's items with it no block of ours answers.
    pub items: usize,
    /// Of those items, the ones whose text carries no letter or digit at all — the
    /// reference writes an empty item beside a picture or a rule, and a census that
    /// counted it beside the prose would say a reading failed to read nothing. They are
    /// counted apart and stay in `items`, because the row is the reference's own. The
    /// count is the report's, not the page's: it is not sent, so the window's shape of a
    /// group stays what the page reads.
    #[serde(skip)]
    pub letterless: usize,
    /// Up to [`MISSING_SAMPLES`] of those items' openings, in the reference's order.
    pub samples: Vec<String>,
}

/// The label a block is counted under: the four spellings of body text share one, and
/// every other label stands for itself.
///
/// The grouping is the comparison's own ([`same_label`]), so a label score can never
/// disagree with a row about whether two labels name the same thing.
fn label_group(label: &str) -> &str {
    if BODY_LABELS.contains(&label) {
        "text"
    } else {
        label
    }
}

/// How each label fared across the rows, excluding the rows that stand for a place: those
/// items were never offered to our reading, and counting them would say a label was read
/// where nothing was.
fn label_scores(rows: &[Row]) -> Vec<LabelScore> {
    let mut scores: BTreeMap<String, LabelScore> = BTreeMap::new();
    for row in rows.iter().filter(|row| row.verdict != Verdict::Placed) {
        let ours: Vec<&str> = row
            .ours
            .iter()
            .map(|block| label_group(&block.label))
            .collect();
        let theirs: Vec<&str> = row
            .theirs
            .iter()
            .map(|block| label_group(&block.label))
            .collect();
        let covered: Vec<bool> = row.theirs.iter().map(|block| block.covered_by_ours).collect();
        for label in &ours {
            let score = scores
                .entry(label.to_string())
                .or_insert_with(|| LabelScore::new(label));
            score.ours += 1;
            if !theirs.is_empty() {
                score.ours_answered += 1;
            }
            if theirs.contains(label) {
                score.ours_agreed += 1;
            }
        }
        for (label, is_covered) in theirs.iter().zip(&covered) {
            let score = scores
                .entry(label.to_string())
                .or_insert_with(|| LabelScore::new(label));
            score.theirs += 1;
            if !ours.is_empty() || *is_covered {
                score.theirs_answered += 1;
            }
            if ours.contains(label) {
                score.theirs_agreed += 1;
            }
        }
    }
    scores.into_values().collect()
}

/// The reference's items standing on a row with no block of ours at all, grouped by label
/// and worst group first.
fn missing_labels(rows: &[Row]) -> Vec<MissingLabel> {
    let mut missing: BTreeMap<String, MissingLabel> = BTreeMap::new();
    for row in rows.iter().filter(|row| row.verdict == Verdict::TheirsOnly) {
        for block in row.theirs.iter().filter(|block| !block.covered_by_ours) {
            let label = label_group(&block.label).to_string();
            let entry = missing
                .entry(label.clone())
                .or_insert_with(|| MissingLabel {
                    label,
                    items: 0,
                    letterless: 0,
                    samples: Vec::new(),
                });
            entry.items += 1;
            if !block.text.chars().any(char::is_alphanumeric) {
                entry.letterless += 1;
            }
            if entry.samples.len() < MISSING_SAMPLES {
                let sample = sample_text(&block.text);
                // An opening with no letters in it names nothing a reader can recognise —
                // a bare quotation mark from a flow document's reading — so the group's
                // samples are taken from what does, and a group of nothing but those has
                // its count and no example.
                if sample.chars().any(char::is_alphanumeric) {
                    entry.samples.push(sample);
                }
            }
        }
    }
    let mut missing: Vec<MissingLabel> = missing.into_values().collect();
    missing.sort_by(|one, other| {
        other
            .items
            .cmp(&one.items)
            .then_with(|| one.label.cmp(&other.label))
    });
    missing
}

/// An opening of a missing item's text, for the group's samples: whitespace collapsed and
/// clipped to [`MISSING_SAMPLE_CHARS`], with the clipping made visible.
fn sample_text(text: &str) -> String {
    let collapsed = normalised(text);
    if collapsed.chars().count() <= MISSING_SAMPLE_CHARS {
        return collapsed;
    }
    let mut clipped: String = collapsed.chars().take(MISSING_SAMPLE_CHARS).collect();
    clipped.push('…');
    clipped
}

/// The blocks the comparison matched across the two readings, in both readings' order.
///
/// The alignment's own pairs come first: it can only pair blocks in order, which is what
/// keeps a reworded block one row rather than a shift of everything after it, and it is
/// therefore silent about exactly the case this measures — two blocks both readings have,
/// put in opposite orders, which it must leave one-sided. So the blocks it left standing
/// are matched afterwards by their words alone, where the *same* text stands on both sides
/// and no order is asked of them: a swap of two blocks that both readings hold is then a
/// pair the sequence alignment could not make, and [`Order::of`] sees the crossing. The
/// matching is first-in-reference-order for a text repeated on both sides, so it is stable
/// rather than arbitrary.
///
/// Identical words only: a block both readings have whose words also differ is a pair the
/// alignment already made where it could, and one it could not is two one-sided rows — the
/// order score does not claim to see a reworded swap, and says how many pairs it counted so
/// a reader knows what the share is a share of.
fn matched_order(
    ours: &[Block],
    theirs: &[Block],
    aligned: &[(usize, usize)],
    theirs_walked: usize,
) -> Order {
    let mut pairs: Vec<(usize, usize)> = aligned.to_vec();
    let mut ours_used = vec![false; ours.len()];
    let mut theirs_used = vec![false; theirs.len()];
    for (one, other) in aligned {
        if let Some(used) = ours_used.get_mut(*one) {
            *used = true;
        }
        if let Some(used) = theirs_used.get_mut(*other) {
            *used = true;
        }
    }

    // The reference's leftovers by kind and words, in its own order: the first one standing
    // with the same text is the counterpart of ours in the alignment's absence.
    let mut waiting: BTreeMap<(u8, String), std::collections::VecDeque<usize>> = BTreeMap::new();
    for (index, block) in theirs.iter().enumerate() {
        if theirs_used[index] {
            continue;
        }
        waiting
            .entry((kind_code(block.kind), Key::of(block).text))
            .or_default()
            .push_back(index);
    }
    for (index, block) in ours.iter().enumerate() {
        if ours_used[index] {
            continue;
        }
        let key = (kind_code(block.kind), Key::of(block).text);
        if let Some(other) = waiting.get_mut(&key).and_then(|queue| queue.pop_front()) {
            pairs.push((index, other));
        }
    }
    pairs.sort_unstable();
    // Our side is read in the order our own body tree gives it: that is this reading's
    // order, and re-ranking it by boxes would replace the reading with the geometry.
    // The reference's side is read in its tree's order too, except for the blocks the
    // tree never reached, which take the place their own boxes name (see
    // [`display_ranks`]): `blocks_with_walked` leaves those at the end so the alignment
    // still sees them, but "after every page" is the comparator's claim, not the document's,
    // and C150 measured 96–100% of the discordant pairs over most documents coming
    // from it.
    let theirs_ranks = display_ranks(theirs, theirs_walked);
    let ranked: Vec<(usize, usize)> = pairs
        .iter()
        .map(|(one, other)| (*one, theirs_ranks[*other]))
        .collect();
    Order::of(&ranked)
}

/// The order the score reads one reading's blocks in, as a rank per block index.
///
/// The blocks the body and furniture trees reached keep the tree's own order: that is
/// the reading order the document states, and on a two-column page it is not the order
/// the boxes would give. The blocks the tree never reached — a figure's axis label, a
/// caption inside a picture group — have no position in the tree at all, and taking the
/// place their own box names is the least the comparison can say about where the
/// document put them; leaving them after every page says something the document never
/// did (C150). Insertion goes after an equal place, so the reference's own array order
/// survives where two items share a box, and a block with no box stays at the end.
fn display_ranks(blocks: &[Block], walked: usize) -> Vec<usize> {
    // The truncation to `MAX_BLOCKS` cuts the walk's own tail after the count is taken,
    // so the count is clamped to what this slice still holds.
    let walked = walked.min(blocks.len());
    let mut order: Vec<usize> = (0..walked).collect();
    for index in walked..blocks.len() {
        let Some(key) = place_key(&blocks[index]) else {
            order.push(index);
            continue;
        };
        let at = order
            .iter()
            .position(|other| place_key(&blocks[*other]).is_some_and(|other| other > key));
        match at {
            Some(at) => order.insert(at, index),
            None => order.push(index),
        }
    }
    let mut ranks = vec![0usize; blocks.len()];
    for (rank, index) in order.into_iter().enumerate() {
        ranks[index] = rank;
    }
    ranks
}

/// A [`Kind`] as a sortable key, for grouping leftovers by kind.
fn kind_code(kind: Kind) -> u8 {
    match kind {
        Kind::Text => 0,
        Kind::Table => 1,
        Kind::Picture => 2,
    }
}

/// One document compared with its reference, as the page receives it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// The document that was converted.
    pub input: String,
    /// The reference it was compared with.
    pub reference: String,
    /// Why there is nothing to compare, when there is nothing to compare.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    pub summary: Summary,
    /// The placed items of the document, grouped by the page they lie on: one picture
    /// per page showing the whole leader pattern, rather than one thumbnail per row.
    /// Empty unless something was placed, and absent from the JSON when it is — a
    /// document with no places pays nothing for the view.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub placed_pages: Vec<PlacedPage>,
    pub rows: Vec<Row>,
    /// The floor this reading fell through, in words, when the memory that lives beside
    /// the reference (`compare-baseline.json`, written by the corpus report) remembers a
    /// form for this document and this run places fewer of the reference's items: the
    /// panel then refuses to present the document as a comparison, because a reading whose
    /// panel has lost items is not a reading to be reviewed row by row. `None` on every
    /// document at or above the floor, and on every run made without a memory beside its
    /// reference — which is every run of a user's own document. See
    /// [`Report::hold_to_floor`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor: Option<String>,
    /// Which rules of the ratchet held this document to the memory, and why — `Some` on
    /// every document the memory has, whether it fell or stood, and `None` where there
    /// was nothing to hold it to (no memory beside the reference, or a memory that does
    /// not know this document). The panel carries the sentence, so "this comparison was
    /// held to the whole ratchet" or "to the floor alone" is read off the panel rather
    /// than guessed from two settings screens. See [`Report::hold_to_floor`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Held>,
}

impl Report {
    fn uncomparable(input: &str, reference: &Path, problem: String) -> Report {
        Report {
            input: input.to_string(),
            reference: reference.display().to_string(),
            problem: Some(problem),
            summary: Summary::of(&[]),
            placed_pages: Vec::new(),
            floor: None,
            held: None,
            rows: Vec::new(),
        }
    }

    /// Hold this reading to the ratchet the memory remembers for it, and answer whether
    /// it fell through.
    ///
    /// When the run's measurement settings match what the memory remembers, every ratchet
    /// rule applies (`Numbers::worse_than`); otherwise only the floor rule under a form's
    /// placed items applies (`Numbers::below_placed_floor`), because settings like OCR can
    /// change agreement counts while the structural floor about placed items remains.
    /// Which of the two it was is recorded on the report itself ([`Report::held`]), in
    /// the same words for the panel and for the command line's gate.
    ///
    /// A document the memory does not have stands under no floor, and is held to nothing.
    pub fn hold_to_floor(
        &mut self,
        memory: &Memory,
        current_measurement: Option<&Measurement>,
    ) -> bool {
        self.floor = None;
        self.held = None;
        let Some(name) = document_name(&self.input) else {
            return false;
        };
        let Some(was) = memory.documents.get(&name) else {
            return false;
        };
        let now = Numbers::of(self);
        let settings_match = match (current_measurement, &memory.measured) {
            (Some(current), measured) => measurements_match(current, measured),
            _ => false,
        };
        // The memory holds this document, so the report says *how* it was held — the
        // whole ratchet when the two measurements agree, the floor alone when they
        // cannot — whether or not anything then fell.
        self.held = Some(Held {
            rules: if settings_match {
                HeldRules::Ratchet
            } else {
                HeldRules::Floor
            },
            why: held_why(current_measurement, &memory.measured, settings_match),
        });
        if settings_match {
            let worse = now.worse_than(was);
            if !worse.is_empty() {
                self.floor = Some(worse.join(", "));
            }
        } else {
            self.floor = now.below_placed_floor(was);
        }
        self.floor.is_some()
    }
}

/// The name a document is remembered under: its file stem.
///
/// The corpus report names every document by its stem (`irs_f1040` for
/// `test-data/real/irs_f1040.pdf`), and a comparison in the window carries the input path
/// the CLI was given, so this is what has to be looked up.
fn document_name(input: &str) -> Option<String> {
    Some(Path::new(input).file_stem()?.to_string_lossy().into_owned())
}

/// One document's numbers: what the panel says about it, in the form a ratchet can keep.
///
/// One struct serves both the corpus report and the window, and deliberately: the report
/// (`tests/corpus_report_test.rs`) reduces every document to these numbers and keeps them
/// in `test-data/golden/compare-baseline.json` under the document's name, and the window
/// reduces each document to the same numbers to hold it against that file. One reduction,
/// one rule ([`Numbers::worse_than`]) and one floor ([`Numbers::below_placed_floor`]) is the
/// only way the panel and the ratchet can be guaranteed to mean the same thing.
/// The share a document with no order to disagree about scores — what a memory written
/// before the reading order was remembered says.
fn agreed_order() -> f64 {
    1.0
}

/// Of the rows only ours, how many hold words that stand wholly inside one item of the
/// reference's — even one already paired with another row.
///
/// The *boundary*, not the reading. C50 measured 83 of 289 such rows by hand on three
/// documents: the reference holds a bibliography entry as one 149-character item and we hold
/// pieces of it as three blocks, which is the same words with the item's edge in another
/// place. Nothing here is a verdict — the row is still only ours — but a refusal can say
/// whether its cost is a boundary to move or words the reference has none of, which are
/// argued differently.
///
/// A piece has to be longer than a label (twelve characters): `i3` or `(a)` lies inside
/// almost any item, and C50 counted those apart.
fn pieces_of_reference_items(rows: &[Row]) -> usize {
    fn anchor(text: &str) -> String {
        text.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(|c| c.to_lowercase())
            .collect()
    }
    let reference: Vec<String> = rows
        .iter()
        .flat_map(|row| row.theirs.iter())
        .map(|block| anchor(&block.text))
        .collect();
    rows.iter()
        .filter(|row| row.verdict == Verdict::OursOnly)
        .filter(|row| {
            row.ours.first().is_some_and(|block| {
                let piece = anchor(&block.text);
                piece.chars().count() > 12 && reference.iter().any(|item| item.contains(&piece))
            })
        })
        .count()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Numbers {
    pub rows: usize,
    pub same: usize,
    pub notation: usize,
    pub differs: usize,
    pub contained: usize,
    pub ours_only: usize,
    /// Of the rows only ours, the ones whose words stand wholly inside one item of the
    /// reference's ([`pieces_of_reference_items`]): the boundary in another place rather
    /// than words we read and the reference has none of. Reported with the refusal, never
    /// ratcheted — it is a share of `ours_only`, which is.
    #[serde(default)]
    pub inside_ours: usize,
    pub theirs_only: usize,
    /// Rows that stand for a *place* rather than for a comparison: the reference's items
    /// with no letters in them at all that our reading has no block for. Counted apart
    /// from `theirs_only`, which means text we did not read.
    pub placed: usize,
    /// The items of the reference those rows stand for — the number a reader would
    /// otherwise have to add up from the rows, and half of what says whether a form's line
    /// is still one row: the same items in more rows is a line that came apart.
    pub placed_items: usize,
    /// The boxes the per-page view draws for those items, and the page pictures it draws
    /// them on. A form's leader pattern is one picture per page it lies on.
    pub placed_boxes: usize,
    pub placed_page_pictures: usize,
    pub joined: usize,
    /// Share of the reference's alphanumeric characters our reading also holds — the
    /// golden suite's own figure, so the two cannot drift apart.
    pub agreement: f64,
    /// Share of the blocks both readings have that they put in the same relative order
    /// ([`Summary::order`]). A document with fewer than two matched blocks has no order to
    /// disagree about and scores 1, so the share means nothing without the pair count.
    #[serde(default = "agreed_order")]
    pub order: f64,
    /// The block pairs the share above is a share of. Held to a figure only from
    /// [`ORDER_PAIRS_TO_HOLD`] up, and counted rather than inferred because 1.0 is both
    /// "every pair in order" and "there was nothing to order".
    #[serde(default)]
    pub order_pairs: usize,
    /// The pages each reading published: ours, then the reference's.
    ///
    /// Held to the count the baseline remembers **in both directions**. Pages have no
    /// better direction: one that disappears is text the reading stopped publishing, and
    /// one that appears is a page it invented, so neither is an improvement to accept
    /// silently. A deliberate change is argued for by regenerating the baseline, like
    /// every other reading change. Defaulted, so a baseline written before this row still
    /// loads; a memory that recorded no page on either side holds none (a document that
    /// published no pages, or one written before the row existed), which is also why the
    /// rule starts with the first regeneration rather than refusing every old memory's
    /// whole corpus as `0 → 14`.
    #[serde(default)]
    pub pages_ours: usize,
    #[serde(default)]
    pub pages_theirs: usize,
    /// The AcroForm widgets each reading published, ours then the reference's — the items
    /// Docling labels `checkbox_*`, which is how a form's boxes travel in its JSON. Held
    /// exactly in both directions like the page counts: a widget that disappears is a
    /// field the reading stopped publishing and one that appears is a field it invented,
    /// so neither is an improvement to accept silently. A memory with no widget on either
    /// side holds none — every document but `irs_f1040` — so the rule starts at the first
    /// regeneration rather than refusing an old memory's whole corpus as `0 → 66`.
    #[serde(default)]
    pub widgets_ours: usize,
    #[serde(default)]
    pub widgets_theirs: usize,
    /// The items each reading set in a named style, ours then the reference's — Docling's
    /// `formatting` block, which says bold, italic, underline, strikethrough or script for
    /// an item. Held exactly in both directions: C98 found the cell uncompared, and the
    /// reference publishes 515 of them while this reading publishes none, so the accepted
    /// reading is 0 on our side and a reading that starts to publish styling is argued
    /// for by regenerating the baseline — the same trade a widget fix is. The reference's
    /// own count is held so an edited reference has to be argued for too, and a memory
    /// with no formatted item on either side holds nothing.
    #[serde(default)]
    pub formatted_ours: usize,
    #[serde(default)]
    pub formatted_theirs: usize,
    /// The items each reading set as the page's furniture, ours then the reference's:
    /// Docling's `content_layer`. C111 found the field on every item of both readings and
    /// held nowhere; this pair is the one cell of that census with values on both sides
    /// (95 against 104), so it is a comparison rather than a placeholder.
    #[serde(default)]
    pub furniture_ours: usize,
    #[serde(default)]
    pub furniture_theirs: usize,
    /// How each label fared, from [`Summary::labels`]: for every label, the reference's
    /// items carrying it, how many of them this reading answered at all, and how many it
    /// answered with the same label.
    ///
    /// Held per label because no document-level count can see a label swap: a caption
    /// answered as body text keeps the row, the one-sided counts and the agreement where
    /// they were — the row already disagreed — so the caption's own recall is the only
    /// number that moves. C97 measured the shape on the built-in `.doc` reader, whose
    /// `list_item 0/16` and `section_header 0/3` moved no held count on two documents.
    #[serde(default)]
    pub labels: Vec<LabelScore>,
}

impl Numbers {
    /// The numbers of a comparison, as the ratchet remembers them.
    ///
    /// The placed items are counted from the *rows* rather than from [`Summary`]: the
    /// items of one line of a form are placed as one row, and the row is what names how
    /// many of the reference's items it stands for. The boxes and the pictures come from
    /// [`Report::placed_pages`], which is built before the rows are cut to `MAX_ROWS`, so
    /// a long form's page is counted whole even where its rows are not.
    pub fn of(report: &Report) -> Numbers {
        let summary = &report.summary;
        Numbers {
            rows: summary.rows,
            same: summary.same,
            notation: summary.notation,
            differs: summary.differs,
            contained: summary.contained,
            ours_only: summary.ours_only,
            inside_ours: pieces_of_reference_items(&report.rows),
            theirs_only: summary.theirs_only,
            placed: summary.placed,
            placed_items: report
                .rows
                .iter()
                .filter(|row| row.verdict == Verdict::Placed)
                .map(|row| row.theirs.len())
                .sum(),
            placed_boxes: report
                .placed_pages
                .iter()
                .map(|page| page.boxes.len())
                .sum(),
            placed_page_pictures: report.placed_pages.len(),
            joined: summary.paired_by_position,
            agreement: summary.text_agreement,
            order: summary.order.score,
            order_pairs: summary.order.pairs,
            pages_ours: summary.pages_ours,
            pages_theirs: summary.pages_theirs,
            widgets_ours: summary.widgets_ours,
            widgets_theirs: summary.widgets_theirs,
            formatted_ours: summary.formatted_ours,
            formatted_theirs: summary.formatted_theirs,
            furniture_ours: summary.furniture_ours,
            furniture_theirs: summary.furniture_theirs,
            labels: summary.labels.clone(),
        }
    }

    /// How this document is worse than the run the baseline remembers, if it is.
    ///
    /// Three counts may only fall, because each is a row a reader will see as a
    /// worse reading: `differs` (both readings have the block and disagree about
    /// it), `ours_only` (a block only we read) and `theirs_only` (a row only the
    /// reference has, which is text we did not read). `agreement` — the golden
    /// suite's own figure, the share of the reference's characters we hold — may
    /// only rise, and so may the **reading order**, the share of the blocks both
    /// readings have that they put in the same relative order: the two blocks are
    /// both read and both agree about their words, and the one thing this ratchet
    /// could not see before is which of them came first. The order is held only where
    /// both readings have [`ORDER_PAIRS_TO_HOLD`] pairs or more to compare — a document
    /// of two blocks scores 0 or 100 and says nothing — and a fall is named with the
    /// pairs it was measured over, so a score that moved because the pairing changed is
    /// read as the change it is and argued for in the baseline's diff like any other.
    ///
    /// Nothing else is ratcheted, and that is on purpose: `same`, `contained`,
    /// `notation` and `joined` may move either way while those hold, because a
    /// row that changes the *way* the two readings agree is not a worsening (a
    /// `same` row that becomes `contained` is the reference's finer reading of the
    /// same words, and the baseline is a record of where they landed anyway). The
    /// one-sided counts are also what keep that from being a loophole: a `differs`
    /// row can only leave the column by becoming another verdict, and the two that
    /// would hide it — `ours_only` and `theirs_only` — are ratcheted themselves.
    ///
    /// The placed rows are ratcheted as a **rate**. A form's letterless items are placed
    /// as one row per line of the form, and one page picture per page: neither the count
    /// of rows nor the count of pictures can be ratcheted on its own, because placing
    /// *more* items is a reading that found less (the improvement direction), and because
    /// a change that may only ever lower one number would forbid the corpus from ever
    /// reading a form as anything but the reading it has today. What may not happen is a
    /// line coming *apart*: the same items standing in more rows, or the same boxes in
    /// more pictures, is a form read dot by dot again, and the ratchet refuses it. The
    /// rows are compared by cross-multiplication — exact on integers, `now.items *
    /// was.rows < was.items * now.rows` — and a document that had nothing placed before
    /// (0 rows, 0 items) is never a regression from nothing. The pictures are counted
    /// rather than multiplied, because one picture covers a whole page: more of them while
    /// the boxes behind them are still there is the fragmentation this guards, and *fewer*
    /// boxes on the same pages is items answered elsewhere. A document with nothing drawn
    /// before — 0 pictures — is, like the rows, never a regression from nothing.
    ///
    /// The **items themselves** are a floor ([`Numbers::below_placed_floor`]), and the rate
    /// above is not a substitute for it.
    ///
    /// The **page counts** are held exactly, both ours and the reference's: a page the
    /// reading stops publishing is text that left it and a page it starts publishing is
    /// one it invented, so neither direction is an improvement and both are named.
    pub fn worse_than(&self, was: &Numbers) -> Vec<String> {
        let mut worse = Vec::new();
        // The list is handed in rather than captured: the `ours only` line below is longer
        // than the counter's own, and the order of the lines is the document's order.
        let count = |worse: &mut Vec<String>, name: &str, now: usize, before: usize| {
            if now > before {
                worse.push(format!("{name} {before} → {now}"));
            }
        };
        // A page-like count — pages, form widgets, styled items, furniture — is held in
        // both directions rather than allowed to rise or fall: `now` is ours and the
        // reference's, `before` the memory's. A memory with no number on either side holds
        // nothing, so one written before the row existed does not refuse its whole corpus;
        // the reference's own count is held too, so an edited reference is argued for.
        let hold = |worse: &mut Vec<String>,
                    name: &str,
                    (ours, theirs): (usize, usize),
                    (before_ours, before_theirs): (usize, usize)| {
            if (before_ours > 0 || before_theirs > 0) && ours != before_ours {
                worse.push(format!(
                    "{name} read: {before_ours} → {ours} (the reference has {theirs})"
                ));
            }
            if before_theirs > 0 && theirs != before_theirs {
                worse.push(format!(
                    "{name} in the reference: {before_theirs} → {theirs}"
                ));
            }
        };
        count(&mut worse, "rows that differ", self.differs, was.differs);
        if self.ours_only > was.ours_only {
            // Say what the extra rows are, when they are the boundary: a run of `ours_only`
            // that is a piece of one reference item is not words the reference lacks.
            let mut line = format!("rows only ours {} → {}", was.ours_only, self.ours_only);
            if self.inside_ours > 0 {
                line.push_str(&format!(
                    ", {} of them a piece of one item of the reference's",
                    self.inside_ours
                ));
            }
            worse.push(line);
        }
        count(
            &mut worse,
            "rows only the reference",
            self.theirs_only,
            was.theirs_only,
        );
        if self.agreement < was.agreement - AGREEMENT_EPSILON {
            worse.push(format!(
                "character agreement {:.1}% → {:.1}%",
                was.agreement * 100.0,
                self.agreement * 100.0
            ));
        }
        // The reading order, held where there is enough of it to measure: the blocks
        // both readings have, in the order each reading put them. Text agreement can be
        // perfect and the order wrong — a page read column by column has every word and
        // the wrong sequence — so the share is ratcheted beside it.
        if self.order_pairs >= ORDER_PAIRS_TO_HOLD
            && was.order_pairs >= ORDER_PAIRS_TO_HOLD
            && self.order < was.order - ORDER_EPSILON
        {
            worse.push(format!(
                "reading order {:.prec$}% → {:.prec$}% over {} matched block(s)",
                was.order * 100.0,
                self.order * 100.0,
                self.order_pairs,
                prec = ORDER_DECIMALS
            ));
        }
        // Pages have no better direction: a page lost is text gone and a page gained is a
        // page the reading invented.
        hold(
            &mut worse,
            "pages",
            (self.pages_ours, self.pages_theirs),
            (was.pages_ours, was.pages_theirs),
        );
        // Form widgets are the page rule's twin, and C98 found them unheld: `irs_f1040`
        // is the corpus's only AcroForm, 51 reference widgets against our 66. A widget the
        // reading stops publishing is a field gone and one it starts publishing is a field
        // it invented, so neither direction is ours to accept silently.
        hold(
            &mut worse,
            "form widgets",
            (self.widgets_ours, self.widgets_theirs),
            (was.widgets_ours, was.widgets_theirs),
        );
        // Styled items are the third cell of the same kind: C98 found that neither side's
        // bold, italic, underline, strikethrough or script is compared. The reference
        // publishes 515 of them and this reading publishes none, so the accepted reading is
        // 0 on our side; a reading that starts to emit styling is a deliberate
        // regeneration, exactly as a widget fix is.
        hold(
            &mut worse,
            "styled items",
            (self.formatted_ours, self.formatted_theirs),
            (was.formatted_ours, was.formatted_theirs),
        );
        // Furniture is the fourth: C111 found `content_layer` on every item of both
        // readings and compared nowhere. Unlike the widgets and the styling it is content
        // on both sides — 95 against the reference's 104 — and it moves with a real reading
        // decision: a header this reading stops calling furniture has moved into the body,
        // and a body line it starts calling furniture has been claimed for the page.
        hold(
            &mut worse,
            "furniture",
            (self.furniture_ours, self.furniture_theirs),
            (was.furniture_ours, was.furniture_theirs),
        );
        // The labels, label by label: `answered` is how many of the reference's items
        // carrying the label stand on a row this reading answered at all, `agreed` how many
        // it answered with the same label. A fall is an item that went unread or one this
        // reading renamed, and only the label's own pair of counts sees it — the row it
        // sits on was already one that differs. Only the labels the memory knows are held:
        // a label it does not have has nothing to fall from, and one that rises is a reading
        // that answered more.
        for before in &was.labels {
            let now = self.labels.iter().find(|score| score.label == before.label);
            let (answered, agreed) = now
                .map(|score| (score.theirs_answered, score.theirs_agreed))
                .unwrap_or_default();
            if answered < before.theirs_answered {
                worse.push(format!(
                    "{} recall: answered {} → {} of the reference's {}",
                    before.label, before.theirs_answered, answered, before.theirs
                ));
            }
            if agreed < before.theirs_agreed {
                worse.push(format!(
                    "{} recall: agreed {} → {} of the reference's {}",
                    before.label, before.theirs_agreed, agreed, before.theirs
                ));
            }
        }
        if self.placed_items * was.placed < was.placed_items * self.placed {
            worse.push(format!(
                "form line(s) placed: {} row(s) for {} item(s) → {} row(s) for {} item(s)",
                was.placed, was.placed_items, self.placed, self.placed_items
            ));
        }
        // ...and the items as a count, because the ratio is kept by any proportional
        // fall, and 0 for 0 is not a ratio at all.
        if let Some(floor) = self.below_placed_floor(was) {
            worse.push(floor);
        }
        // The drawing is where the count *is* the shape: one picture covers a whole page,
        // so the number of pictures says nothing on its own. More pictures for at least as
        // many boxes is the leader pattern answered row by row again; the same boxes in
        // *fewer* pictures is what the view is for, and fewer boxes on the same pages is
        // items the panel now answers elsewhere — an improvement, not a regression.
        if was.placed_page_pictures > 0
            && self.placed_boxes >= was.placed_boxes
            && self.placed_page_pictures > was.placed_page_pictures
        {
            worse.push(format!(
                "form pattern drawn: {} picture(s) for {} box(es) → {} picture(s) for {} box(es)",
                was.placed_page_pictures,
                was.placed_boxes,
                self.placed_page_pictures,
                self.placed_boxes
            ));
        }
        worse
    }

    /// The floor a form's placed items stand under, in words, or `None` when the document
    /// is at or above it.
    ///
    /// The rate above is not a substitute for this: it is kept by any *proportional*
    /// fall — half the items in half the rows is the same ratio and half the panel — and
    /// at the limit a document whose form is answered no more at all is 0 rows for 0
    /// items, which `0 * 327 < 25 * 0` is false for, so the placed items can leave the
    /// panel entirely with nothing else in the file moving. So the count itself may only
    /// fall for a document that placed nothing to begin with, and a fall is named with the
    /// counts (`form item(s) placed: 327 → 160 item(s) in 12 row(s)`).
    ///
    /// It yields to nothing else, because no other count here can tell "answered as text
    /// instead" from "lost": that reading change has to be argued for by regenerating the
    /// baseline, like every other deliberate trade. This is also the one rule that applies
    /// **whatever the run was measured with** — it is about the reading, not about the
    /// settings it was made with — so it is the rule the window and the command line's
    /// `--compare` mode hold a document to even when the two measurements differ; the
    /// other rules join it when they match (see [`Report::hold_to_floor`]), and the corpus
    /// report holds all of them always.
    pub fn below_placed_floor(&self, was: &Numbers) -> Option<String> {
        (was.placed_items > 0 && self.placed_items < was.placed_items).then(|| {
            format!(
                "form item(s) placed: {} → {} item(s) in {} row(s)",
                was.placed_items, self.placed_items, self.placed
            )
        })
    }
}

/// Which of the ratchet's rules held a document, and the sentence saying why.
///
/// The memory beside the reference either speaks for this run's settings — the
/// two measurements match, and *every* rule applies — or it cannot: the settings
/// an OCR mode moves are the counts that measure how the two readings agree, so
/// only the floor under a form's placed items is left, which is about the reading
/// rather than about the settings. Which of the two happened is a fact about the
/// *run*, and a reader of the panel should not have to reconstruct it from two
/// settings screens: the holding records it, in the words the command line's
/// `--compare` gate prints beside the same document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Held {
    pub rules: HeldRules,
    pub why: String,
}

/// The two things "held to the memory" can mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HeldRules {
    /// Every rule of the ratchet: the run's settings match the ones the memory
    /// records, so a `differs` count that rose or an agreement that fell refuses
    /// a document as much as a form leaving the panel does.
    Ratchet,
    /// Only the floor under a form's placed items: the run was measured with
    /// settings the memory cannot vouch for, and the floor is the one rule that
    /// is about the reading rather than about how the two readings agree.
    Floor,
}

/// What a run measured, per document: the ratchet's memory.
///
/// Stored in the repository (`test-data/golden/compare-baseline.json`) so that a change to
/// it is visible in a diff beside the change that caused it: `camelCase`, like the report
/// the page is handed, and one entry per document under the document's own name (its file
/// stem). The corpus report writes it and checks every document against it; the window
/// reads it to hold a document to its numbers, and the command line's `--compare` mode
/// to fail a build on one that fell below them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    /// How it was measured, for a reader who opens the file.
    #[serde(default)]
    pub note: String,
    /// How each baseline was measured, recorded so the window can tell whether its
    /// current run's settings match those the memory remembers.
    #[serde(default)]
    pub measured: Measurement,
    pub documents: BTreeMap<String, Numbers>,
}

/// How the baseline was measured.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Measurement {
    /// What measured the baseline (e.g. the test that produced it).
    #[serde(default)]
    pub by: String,
    /// The corpus the baseline was measured over.
    #[serde(default)]
    pub corpus: String,
    /// The OCR mode used when measuring the baseline (`auto`, `always`, or `never`).
    #[serde(default)]
    pub ocr: String,
    /// Any other settings worth recording.
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
}

impl Measurement {
    pub fn from_ocr(ocr: &str) -> Self {
        Measurement {
            ocr: ocr.to_string(),
            ..Default::default()
        }
    }
}

impl Memory {
    /// The file's name, in the folder that holds the references it is about.
    pub const FILE: &str = "compare-baseline.json";

    /// The memory that belongs to `reference`, when there is one.
    ///
    /// It lives *beside the references*: a reference folder is `test-data/golden/docling/`
    /// and the memory is its parent's `compare-baseline.json`, so both the folder itself
    /// and the folder that holds it are looked in — and, for a single reference file, the
    /// folder it is in and the one above that. A file that is not there is `Ok(None)`: the
    /// compare mode works without a memory, and a document compared against a user's own
    /// reference has none. A file that *is* there and cannot be read or parsed is an
    /// `Err`, because a memory that silently did nothing would be a floor that silently
    /// did nothing.
    pub fn beside(reference: &Path) -> Result<Option<Memory>, String> {
        let folder = if reference.is_dir() {
            reference.to_path_buf()
        } else {
            match reference.parent() {
                Some(parent) => parent.to_path_buf(),
                None => return Ok(None),
            }
        };
        let mut candidates = vec![folder.join(Self::FILE)];
        if let Some(parent) = folder.parent() {
            candidates.push(parent.join(Self::FILE));
        }
        for path in candidates {
            let text = match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
            };
            return serde_json::from_str(&text)
                .map(Some)
                .map_err(|error| format!("{} is not a compare baseline: {error}", path.display()));
        }
        Ok(None)
    }

    /// One document's remembered numbers, by the name it is remembered under.
    pub fn remember(&self, name: &str) -> Option<&Numbers> {
        self.documents.get(name)
    }
}

/// The sentence a held document carries about which rules held it and why.
///
/// Named the way a reader of the panel can check against the two settings screens:
/// the OCR mode each side was measured with is the setting that decides which of the
/// two cases this is, so it is named in the sentence either way it goes.
fn held_why(
    current: Option<&Measurement>,
    remembered: &Measurement,
    settings_match: bool,
) -> String {
    let ocr = |measurement: &Measurement| {
        if measurement.ocr.is_empty() {
            "an OCR mode that is not recorded".to_string()
        } else {
            format!("--ocr {}", measurement.ocr)
        }
    };
    if settings_match {
        if remembered.ocr.is_empty() && remembered.settings.is_empty() {
            "every rule of the ratchet applies: the memory records no settings to differ from"
                .to_string()
        } else {
            format!(
                "every rule of the ratchet applies: this run was measured the way the \
                 memory records ({})",
                ocr(remembered)
            )
        }
    } else {
        match current {
            Some(current) if current.ocr != remembered.ocr => format!(
                "only the floor under a form's placed items applies: this run was measured \
                 with {} and the memory with {}, and OCR moves the counts that measure how \
                 the two readings agree",
                ocr(current),
                ocr(remembered)
            ),
            _ => "only the floor under a form's placed items applies: this run's settings are \
                  not the ones the memory records"
                .to_string(),
        }
    }
}

/// Whether the current run's measurement settings match those the memory remembers.
fn measurements_match(current: &Measurement, remembered: &Measurement) -> bool {
    if !remembered.ocr.is_empty() && current.ocr != remembered.ocr {
        return false;
    }
    // If both specify other settings, require them to match.
    for (key, value) in &remembered.settings {
        if current.settings.get(key) != Some(value) {
            return false;
        }
    }
    true
}

/// Where the reference for a document is.
///
/// A reference is either the document's own reference file or a folder of
/// references named after the documents they belong to (which is what
/// `test-data/golden/docling/` is). The stem is tried first; the whole file name
/// is tried after it, because a run that had to disambiguate two inputs of the
/// same stem writes `report.txt.json` rather than `report.json`.
pub fn reference_for(reference: &Path, input: &Path) -> Option<PathBuf> {
    if reference.is_file() {
        return Some(reference.to_path_buf());
    }
    if !reference.is_dir() {
        return None;
    }
    let file_name = input.file_name()?.to_string_lossy().into_owned();
    let stem = input
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    for candidate in [format!("{stem}.json"), format!("{file_name}.json")] {
        let path = reference.join(candidate);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

/// Compare one finished document with the reference for it, wherever that is.
///
/// `output` is where the CLI wrote our document. A reference that cannot be
/// found for this document is reported rather than skipped: a *mode* that shows
/// nothing at all is indistinguishable from one that is broken, and the reader
/// needs to know the file was not there.
pub fn compare_document(input: &str, output: &Path, reference: &Path) -> Report {
    match reference_for(reference, Path::new(input)) {
        Some(found) => compare_files(input, output, &found),
        None => Report::uncomparable(
            input,
            reference,
            format!("no reference for this document ({})", reference.display()),
        ),
    }
}

/// Read our document and its reference and compare them.
///
/// Never fails: a missing, unreadable or malformed side is reported as the
/// reason the document could not be compared, because that is news for the
/// window rather than an error that should end the run.
pub fn compare_files(input: &str, ours: &Path, reference: &Path) -> Report {
    let ours_value = match read(ours) {
        Ok(value) => value,
        Err(problem) => return Report::uncomparable(input, reference, problem),
    };
    let theirs_value = match read(reference) {
        Ok(value) => value,
        Err(problem) => return Report::uncomparable(input, reference, problem),
    };
    let (rows, summary, placed_pages) = compare_documents(&ours_value, &theirs_value);
    Report {
        input: input.to_string(),
        reference: reference.display().to_string(),
        problem: None,
        summary,
        placed_pages,
        // A comparison knows nothing of any memory: it is the window that holds a document
        // to the floor one remembers (`Report::hold_to_floor`), so that comparing two files
        // stays a pure function of the two files.
        floor: None,
        held: None,
        rows,
    }
}

/// Parse one side of a comparison.
fn read(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} is not Docling JSON: {e}", path.display()))
}

/// Compare two parsed documents: the rows, what they add up to, and the placed items
/// grouped by the page they lie on.
pub fn compare_documents(ours: &Value, reference: &Value) -> (Vec<Row>, Summary, Vec<PlacedPage>) {
    let (mut ours_blocks, _) = blocks_with_walked(ours);
    let (mut theirs_blocks, theirs_walked) = blocks_with_walked(reference);

    let mut summary = Summary::of(&[]);
    summary.truncated = ours_blocks.len().saturating_sub(MAX_BLOCKS)
        + theirs_blocks.len().saturating_sub(MAX_BLOCKS);
    if summary.truncated > 0 {
        summary.notes.push(format!(
            "compared the first {MAX_BLOCKS} blocks of {} ours / {} reference",
            ours_blocks.len(),
            theirs_blocks.len()
        ));
    }
    ours_blocks.truncate(MAX_BLOCKS);
    theirs_blocks.truncate(MAX_BLOCKS);

    // Content first, then position: the alignment pairs what it can without
    // crossing and consumes the runs of reference items our blocks hold where they
    // stand; what it leaves one-sided but *inside* a block of ours is folded onto
    // that block's row; and only the rows still standing alone are joined where
    // they stand in the same place on the same page (see the module note).
    let (rows, pairs) = align(&ours_blocks, &theirs_blocks);
    // Measured from the alignment's own pairs and the blocks it could not pair, not from
    // the rows: a row a fold or a joining changed still stands for the same two blocks, and
    // the order question is about where those blocks stood in each reading.
    let order = matched_order(&ours_blocks, &theirs_blocks, &pairs, theirs_walked);
    let (rows, joined_by_position) = pair_by_place(fold_contained(pair_identical_tables(rows)));
    // A note is not a line of a page: the two readings may put its text in different places,
    // so a note still unanswered on one side is paired with the other side's note of the same
    // words, wherever the two stand (C179).
    let rows = pair_notes(rows);
    // Last, so that it speaks only for what nothing else claimed: an item with no
    // letters in it is answered by the words, by the fold or by the boxes where any of
    // them can, and is *placed* only where none of them can.
    let rows = place_letterless(rows);
    // An item standing alone whose box one of our blocks covers is answered by where it lies,
    // and the answer is recorded on the item: nothing moves, and the row keeps its verdict (C214).
    let mut rows = answer_covered_items(rows);
    // The measurements are taken from the rows *before* they are cut to `MAX_ROWS`: what a
    // label cost or what no row answers is a fact about the comparison, not about how many
    // rows the panel had room to list — and the per-page picture is taken the same way.
    let labels = label_scores(&rows);
    let missing = missing_labels(&rows);
    let placed_pages = placed_pages(&rows);
    if rows.len() > MAX_ROWS {
        summary.truncated += rows.len() - MAX_ROWS;
        rows.truncate(MAX_ROWS);
    }
    for row in rows.iter_mut() {
        clip(row);
    }

    let mut counted = Summary::of(&rows);
    counted.paired_by_position = joined_by_position;
    counted.text_agreement = text_agreement(ours, reference);
    counted.pages_ours = ours["pages"].as_object().map_or(0, serde_json::Map::len);
    counted.pages_theirs = reference["pages"]
        .as_object()
        .map_or(0, serde_json::Map::len);
    counted.widgets_ours = widgets(ours);
    counted.widgets_theirs = widgets(reference);
    counted.formatted_ours = formatted(ours);
    counted.formatted_theirs = formatted(reference);
    counted.furniture_ours = furniture(ours);
    counted.furniture_theirs = furniture(reference);
    counted.notes = page_notes(ours, reference);
    counted.truncated += summary.truncated;
    counted.notes.extend(summary.notes);
    counted.labels = labels;
    counted.order = order;
    counted.missing = missing;
    (rows, counted, placed_pages)
}

/// How many of a reading's text items a predicate keeps.
///
/// Each count below is a reading the block rows cannot carry — a form's box, a styled run,
/// a page's header — so each walks the same `texts` array and keeps its own predicate. The
/// walk lives here so the three cannot drift apart, and so a document with no `texts` at
/// all reads as zero on every one of them.
fn count_texts(document: &Value, keep: impl Fn(&Value) -> bool) -> usize {
    document
        .get("texts")
        .and_then(Value::as_array)
        .map_or(0, |items| items.iter().filter(|item| keep(item)).count())
}

/// How many AcroForm widgets a reading publishes: the items Docling labels `checkbox_*`.
///
/// They are form fields, not text, and no row in the comparison counts them: a box the
/// reading stops emitting leaves the rows without moving any count that says why.
fn widgets(document: &Value) -> usize {
    count_texts(document, |item| {
        item.get("label")
            .and_then(Value::as_str)
            .is_some_and(|label| label.starts_with("checkbox"))
    })
}

/// How many items a reading set in a named style: the ones carrying Docling's
/// `formatting` block (bold, italic, underline, strikethrough, script).
///
/// They are a reading of the page's type, not of its words, and no row in the comparison
/// counts them: a run that stops being read as bold leaves the rows without moving any
/// count that says why.
fn formatted(document: &Value) -> usize {
    count_texts(document, |item| {
        item.get("formatting")
            .is_some_and(|format| !format.is_null())
    })
}

/// How many items a reading set as the page's furniture: the items whose `content_layer`
/// says so.
///
/// C111 found the field carried a value on every item of both readings and compared
/// nowhere. Furniture is where a page's header, its footer and its page number sit apart
/// from the body, so the count is a reading of what belongs to the page rather than to the
/// text — 95 of ours against the reference's 104.
fn furniture(document: &Value) -> usize {
    count_texts(document, |item| {
        item.get("content_layer")
            .is_some_and(|layer| layer == "furniture")
    })
}

/// The blocks of a document, in the order its own body tree puts them.
///
/// `body.children` and `furniture.children` are walked, resolving each `$ref`
/// into the array it names. A block no tree mentions is appended at the end:
/// comparing what the body forgot is still comparing it, and dropping it would
/// make the two sides disagree for a reason that is not in the documents.
#[cfg(test)]
fn blocks(document: &Value) -> Vec<Block> {
    blocks_with_walked(document).0
}

/// The blocks, and how many of them the body and furniture trees reached.
///
/// The count is what tells the order score which blocks have a position in the reading
/// and which were only compared because `blocks()` keeps them (see [`display_ranks`]).
fn blocks_with_walked(document: &Value) -> (Vec<Block>, usize) {
    let mut out = Vec::new();
    let mut seen = vec![
        false;
        document
            .get("texts")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
            + document
                .get("tables")
                .and_then(Value::as_array)
                .map_or(0, Vec::len)
            + document
                .get("pictures")
                .and_then(Value::as_array)
                .map_or(0, Vec::len)
    ];

    for group in ["body", "furniture"] {
        walk(document, &document[group]["children"], &mut out, &mut seen);
    }
    let walked = out.len();
    // Anything the tree did not reach, in array order: the alignment is offered all of
    // it, and the order score reads it where its boxes say (see `display_ranks`).
    let mut index = 0usize;
    for (kind, key) in [
        (Kind::Text, "texts"),
        (Kind::Table, "tables"),
        (Kind::Picture, "pictures"),
    ] {
        for item in document[key].as_array().into_iter().flatten() {
            let reached = seen.get(index).copied().unwrap_or(false);
            index += 1;
            if !reached {
                out.push(block_of(kind, item, document));
            }
        }
    }
    (out, walked)
}

/// A block's place as a sort key: its page, then its top edge, then its left.
fn place_key(block: &Block) -> Option<(i64, f64, f64)> {
    let place = block.place?;
    Some((place.page, place.top, place.left))
}

/// Walk a children list in order, descending into nested groups where they
/// stand.
///
/// Docling's tree has two kinds of child: an item (`#/texts/3`, `#/tables/0`,
/// `#/pictures/1`) and a group (`#/groups/0`), which is a container with
/// children of its own — a picture area, a list, a run of formulas. A group is
/// not a thing to compare, but where it stands is where its children stand, so
/// its children are walked in its place rather than after every paragraph.
fn walk(document: &Value, children: &Value, out: &mut Vec<Block>, seen: &mut [bool]) {
    for child in children.as_array().into_iter().flatten() {
        if let Some(block) = block_of_ref(document, child, seen) {
            out.push(block);
            continue;
        }
        if let Some(nested) = group_children(document, child) {
            walk(document, nested, out, seen);
        }
    }
}

/// A group entry's own children, when the entry is a group.
fn group_children<'a>(document: &'a Value, child: &Value) -> Option<&'a Value> {
    let reference = child["$ref"].as_str()?;
    let index = reference
        .trim_start_matches("#/")
        .strip_prefix("groups/")?
        .parse::<usize>()
        .ok()?;
    document["groups"].as_array()?.get(index)?.get("children")
}

/// The block a body-tree entry points at, marking it as reached.
///
/// The same index space is shared by the three arrays so a `$ref` can be
/// remembered in one `Vec<bool>`, which is enough to tell "the tree placed this"
/// from "the tree never mentioned this".
fn block_of_ref(document: &Value, child: &Value, seen: &mut [bool]) -> Option<Block> {
    let reference = child["$ref"].as_str()?;
    let mut parts = reference.trim_start_matches("#/").split('/');
    let (array, index) = (parts.next()?, parts.next()?.parse::<usize>().ok()?);
    let kind = Kind::of_ref(reference)?;
    let offset = match kind {
        Kind::Text => 0,
        Kind::Table => document["texts"].as_array().map_or(0, Vec::len),
        Kind::Picture => {
            document["texts"].as_array().map_or(0, Vec::len)
                + document["tables"].as_array().map_or(0, Vec::len)
        }
    };
    if let Some(flag) = seen.get_mut(offset + index) {
        *flag = true;
    }
    let item = document[array].as_array()?.get(index)?;
    Some(block_of(kind, item, document))
}

/// One item of a document, as a comparable block.
fn block_of(kind: Kind, item: &Value, document: &Value) -> Block {
    let (text, table) = match kind {
        Kind::Text => (item["text"].as_str().unwrap_or_default().to_string(), None),
        Kind::Table => {
            let grid = table_grid(item);
            (table_text(item), (!grid.is_empty()).then_some(grid))
        }
        Kind::Picture => (picture_text(item), None),
    };
    Block {
        kind,
        label: item["label"]
            .as_str()
            .unwrap_or(match kind {
                Kind::Text => "text",
                Kind::Table => "table",
                Kind::Picture => "picture",
            })
            .to_string(),
        text,
        table,
        page: page_of(item),
        place: place_of(item, document),
        covered_by_ours: false,
    }
}

/// A table's cells placed in the rows and columns the document states.
///
/// A row can begin at a later column (a merged cell on its left) and a cell can
/// span columns, so the cells are not a rectangular array in source order. The
/// grid keeps each merged cell once, at its starting slot, and leaves the slots
/// it covers empty; the redline's table renderer needs the spans rather than a
/// padded copy of the cell's words. A grid larger than this is not worth
/// materialising for a report; the redline falls back to the text form rather
/// than allocating an attacker-sized rectangle from declared row/column counts.
const MAX_TABLE_GRID_CELLS: usize = 1_000_000;

fn table_grid(table: &Value) -> TableGrid {
    let cells = table["data"]["table_cells"]
        .as_array()
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    if cells.is_empty() {
        return TableGrid {
            columns: 0,
            rows: Vec::new(),
        };
    }
    let declared_rows = table["data"]["num_rows"]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(0);
    let declared_columns = table["data"]["num_cols"]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(0);
    let mut row_count = declared_rows;
    let mut column_count = declared_columns;
    let mut placed = Vec::with_capacity(cells.len());
    for (position, cell) in cells.iter().enumerate() {
        let row = cell["start_row_offset_idx"]
            .as_u64()
            .and_then(|value| usize::try_from(value).ok())
            .unwrap_or(position);
        let column = cell["start_col_offset_idx"]
            .as_u64()
            .and_then(|value| usize::try_from(value).ok())
            .unwrap_or(0);
        let row_span = table_span(cell, "end_row_offset_idx", "row_span", row);
        let col_span = table_span(cell, "end_col_offset_idx", "col_span", column);
        row_count = row_count.max(row.saturating_add(row_span));
        column_count = column_count.max(column.saturating_add(col_span));
        placed.push((
            row,
            column,
            row_span,
            col_span,
            cell["text"].as_str().unwrap_or_default().to_string(),
        ));
    }
    // The offsets are untrusted input, so the rectangle is checked before it is
    // allocated. A table too large to draw falls back to the text form.
    if row_count == 0
        || column_count == 0
        || row_count.saturating_mul(column_count) > MAX_TABLE_GRID_CELLS
    {
        return TableGrid {
            columns: 0,
            rows: Vec::new(),
        };
    }
    let blank = TableGridCell {
        text: String::new(),
        row_span: 1,
        col_span: 1,
    };
    let mut rows = vec![vec![Some(blank); column_count]; row_count];
    for (row, column, row_span, col_span, text) in placed {
        let row_end = row.saturating_add(row_span).min(row_count);
        let column_end = column.saturating_add(col_span).min(column_count);
        for covered in &mut rows[row..row_end] {
            for slot in &mut covered[column..column_end] {
                *slot = None;
            }
        }
        rows[row][column] = Some(TableGridCell {
            text,
            row_span,
            col_span,
        });
    }
    TableGrid {
        columns: column_count,
        rows,
    }
}

/// A cell's span from its exclusive end offset, or from its explicit span when
/// an older producer never wrote the end offsets.
fn table_span(cell: &Value, end_key: &str, span_key: &str, start: usize) -> usize {
    cell[end_key]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .filter(|end| *end > start)
        .map(|end| end - start)
        .or_else(|| {
            cell[span_key]
                .as_u64()
                .and_then(|value| usize::try_from(value).ok())
                .filter(|span| *span > 0)
        })
        .unwrap_or(1)
}

/// A table's cells, one row a line and one cell an interval.
///
/// The row is taken from the cell's own index when it states one, so a table is
/// laid out as the document laid it out rather than as the array happened to be
/// ordered.
fn table_text(table: &Value) -> String {
    let cells = table["data"]["table_cells"]
        .as_array()
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    if cells.is_empty() {
        return String::new();
    }
    let mut rows: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    for (position, cell) in cells.iter().enumerate() {
        let index = cell["start_row_offset_idx"]
            .as_i64()
            .unwrap_or(position as i64);
        rows.entry(index)
            .or_default()
            .push(cell["text"].as_str().unwrap_or_default().to_string());
    }
    rows.into_values()
        .map(|cells| cells.join(" | "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A picture's identity: what it is, how big it is, and whether it has pixels.
fn picture_text(picture: &Value) -> String {
    let image = &picture["image"];
    let mime = image["mimetype"].as_str();
    let size = (
        image["size"]["width"].as_f64(),
        image["size"]["height"].as_f64(),
    );
    if mime.is_none() && size.0.is_none() {
        return "(no image)".to_string();
    }
    let mut text = mime.unwrap_or("image").to_string();
    if let (Some(width), Some(height)) = size {
        text.push_str(&format!(" {width:.0}x{height:.0}"));
    }
    if let Some(dpi) = image["dpi"].as_u64() {
        text.push_str(&format!(" @{dpi}dpi"));
    }
    text
}

/// The page an item sits on, from its first provenance entry.
fn page_of(item: &Value) -> Option<i64> {
    item["prov"].as_array()?.first()?.get("page_no")?.as_i64()
}

/// Where an item sits, when its producer published a box and that box can be
/// put in the shared frame.
///
/// A box measured from the bottom-left needs the page's height to be turned
/// around, so a document that does not publish its page sizes leaves that side
/// without geometry rather than compared in a frame of its own: two boxes read
/// in different frames overlap by accident, and a pairing made by accident is
/// worse than the two one-sided rows it would replace.
fn place_of(item: &Value, document: &Value) -> Option<Place> {
    let prov = item["prov"].as_array()?.first()?;
    let page = prov["page_no"].as_i64()?;
    let bbox = &prov["bbox"];
    let (l, t, r, b) = (
        bbox["l"].as_f64()?,
        bbox["t"].as_f64()?,
        bbox["r"].as_f64()?,
        bbox["b"].as_f64()?,
    );
    // Docling's own default is the bottom-left corner, so a box that does not
    // say which frame it is in is one of its.
    let (top, bottom) = match bbox["coord_origin"].as_str().unwrap_or("BOTTOMLEFT") {
        "TOPLEFT" => (t.min(b), t.max(b)),
        "BOTTOMLEFT" => {
            let height = document["pages"][page.to_string()]["size"]["height"].as_f64()?;
            // `t` and `b` are distances from the bottom, so the upper edge is
            // the larger of them and the nearer to the top of the page.
            (height - t.max(b), height - t.min(b))
        }
        // A frame this does not know. Guessing at one would compare
        // coordinates that mean different things on the two sides.
        _ => return None,
    };
    let place = Place {
        page,
        left: l.min(r),
        top,
        right: l.max(r),
        bottom,
        page_size: page_size(document, page),
    };
    // A box with no area is not a place: a deck writes one for an item that is
    // nowhere on its slide (a speaker note), and two of those have not been put
    // in different places. It says no more than a box that is absent.
    (area(place) > 0.0).then_some(place)
}

/// A page's size in points, as the document states it, or `None` where it does not.
fn page_size(document: &Value, page: i64) -> Option<(f64, f64)> {
    let size = &document["pages"][page.to_string()]["size"];
    let width = size["width"].as_f64()?;
    let height = size["height"].as_f64()?;
    (width > 0.0 && height > 0.0).then_some((width, height))
}

/// Pair the two sides up, one block of ours to at most one thing on the other
/// side, in order.
///
/// This is the usual sequence alignment: the best-scoring way to walk both lists
/// together, where pairing two blocks is worth what [`link_score`] makes of their
/// words *and* their boxes, a reference item wholly inside the block of ours is
/// worth [`CONTAINED_SCORE`], and leaving a block unpaired costs nothing. Because
/// a pair is only a move at all where [`link_score`] says the words make it a link
/// — and then only when it is the best use of both blocks — a block that was
/// reworded past recognition (or replaced by something else entirely) shows up as
/// one row a side rather than dragging the rest of the document out of line, and
/// the boxes decide which of two pairings the words cannot tell apart is taken.
///
/// Answers the rows and the pairs of block positions they were formed from: the pairs are
/// what [`matched_order`] measures the order score over, which the rows themselves cannot
/// say — a row knows its blocks, not where in each reading they stood.
fn align(ours: &[Block], theirs: &[Block]) -> (Vec<Row>, Vec<(usize, usize)>) {
    let ours_keys: Vec<Key> = ours.iter().map(Key::of).collect();
    let theirs_keys: Vec<Key> = theirs.iter().map(Key::of).collect();
    let (n, m) = (ours.len(), theirs.len());

    // `score[i][j]`: the best total for ours[..i] against theirs[..j].
    // `paired[i][j]`: whether that best total ends with ours[i-1] beside
    // theirs[j-1], which is what the walk back follows. `grouped[i][j]`: how many
    // reference items it ends with beside ours[i-1] instead, all of them inside it.
    // (`u16` is enough: a run cannot be longer than the reference's own blocks, and
    // only `MAX_BLOCKS` of those are ever aligned.)
    let mut score = vec![vec![0.0f64; m + 1]; n + 1];
    let mut paired = vec![vec![false; m + 1]; n + 1];
    let mut grouped = vec![vec![0u16; m + 1]; n + 1];
    for i in 1..=n {
        // The runs of reference items this block of ours wholly holds, worked out
        // once: every cell of the row below asks how long a run ends at it.
        let runs = contained_runs(&ours[i - 1], &ours_keys[i - 1], theirs, &theirs_keys);
        for j in 1..=m {
            let link = link_score(
                &ours[i - 1],
                &ours_keys[i - 1],
                &theirs[j - 1],
                &theirs_keys[j - 1],
            );
            // A pair is a move at all only where the words make it a link; it is
            // worth what the boxes make of that link.
            let together = match link {
                Some(worth) => score[i - 1][j - 1] + worth,
                None => f64::NEG_INFINITY,
            };
            let run = runs[j];
            let inside = if run > 0 {
                score[i - 1][j - run] + CONTAINED_SCORE * run as f64
            } else {
                f64::NEG_INFINITY
            };
            let ours_alone = score[i - 1][j];
            let theirs_alone = score[i][j - 1];
            score[i][j] = together.max(inside).max(ours_alone).max(theirs_alone);
            // Two moves worth the same prefer the pairing by content: it is the
            // better evidence of the two readings agreeing, and a single contained
            // item is rendered as a containment either way.
            if together >= ours_alone && together >= theirs_alone && together >= inside {
                paired[i][j] = true;
            } else if run > 0
                && inside >= ours_alone
                && inside >= theirs_alone
                && inside >= together
            {
                grouped[i][j] = run as u16;
            }
        }
    }

    let mut rows = Vec::with_capacity(n + m);
    let mut pairs = Vec::new();
    let (mut i, mut j) = (n, m);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && paired[i][j] {
            rows.push(row_for(&ours[i - 1..i], &theirs[j - 1..j]));
            pairs.push((i - 1, j - 1));
            i -= 1;
            j -= 1;
        } else if i > 0 && j > 0 && grouped[i][j] > 0 {
            let run = grouped[i][j] as usize;
            rows.push(row_for(&ours[i - 1..i], &theirs[j - run..j]));
            i -= 1;
            j -= run;
        } else if i > 0 && (j == 0 || score[i - 1][j] > score[i][j - 1]) {
            rows.push(row_for(&ours[i - 1..i], &[]));
            i -= 1;
        } else {
            // A tie goes to the reference, which puts "only ours" above "only the
            // reference" once the rows are turned the right way round: a block we
            // have and Docling does not reads as a line removed, and a diff puts
            // that before the line added.
            rows.push(row_for(&[], &theirs[j - 1..j]));
            j -= 1;
        }
    }
    rows.reverse();
    // Ascending in both readings, which is the order the walk saw the pairs in.
    pairs.reverse();
    (rows, pairs)
}

/// For one block of ours, how many reference items each position of the
/// reference ends with, all of them *by their words* inside it.
///
/// `runs[j]` counts the items `theirs[..j]` ends with — 0 where the item before
/// `j` is not inside ours, which also makes each run the longest one ending there.
/// A run has to be consecutive, so the alignment can consume it in one move without
/// stepping over an item neither reading pairs.
///
/// Words only, unlike [`contained_in`] itself: an item with no letters in it at all
/// is not a run of anything, and where it belongs is settled once, by where it lies,
/// in [`fold_contained`]. Letting the alignment consume one as well would hand it to
/// whichever block the walk happened to reach — and leave the block it lies most
/// inside, which is the line it was written along, reporting a line the reference has
/// and we do not.
fn contained_runs(
    ours: &Block,
    ours_key: &Key,
    theirs: &[Block],
    theirs_keys: &[Key],
) -> Vec<usize> {
    let mut runs = vec![0usize; theirs.len() + 1];
    for j in 1..=theirs.len() {
        // Text blocks only: the fold below is what takes a cell's paragraphs onto the
        // table they belong to, and letting the alignment consume them as a run instead
        // would let a table reach forward over the items standing before it and leave
        // the table they came with unpaired.
        if ours.kind == Kind::Text
            && words_contained(ours, ours_key, &theirs[j - 1], &theirs_keys[j - 1])
        {
            runs[j] = runs[j - 1] + 1;
        }
    }
    runs
}

/// One row, with the verdict its two sides warrant.
///
/// Our side is one block or none; the reference's is one block, a run of items all
/// inside one block of ours, or none.
fn row_for(ours: &[Block], theirs: &[Block]) -> Row {
    let kind = ours
        .first()
        .or_else(|| theirs.first())
        .map_or(Kind::Text, |block| block.kind);
    let (verdict, note) = match (ours.first(), theirs) {
        (Some(ours), []) => (
            Verdict::OursOnly,
            Some(format!("only ours: {}", describe(ours))),
        ),
        (None, []) => (Verdict::Same, None),
        (None, run) => (
            Verdict::TheirsOnly,
            Some(format!("only the reference: {}", describe(&run[0]))),
        ),
        (Some(ours), [theirs]) => one_to_one(ours, theirs),
        (Some(ours), run) => containment_row(ours, run),
    };
    Row {
        kind,
        verdict,
        ours: ours.to_vec(),
        theirs: theirs.to_vec(),
        note,
        // Set afterwards, and only on a row that stands for a place: everything the
        // panel shows about the two readings' words needs no box.
        placement: None,
    }
}

/// The verdict of a row with one block on each side.
fn one_to_one(ours: &Block, theirs: &Block) -> (Verdict, Option<String>) {
    // An equation is the one block whose text is never comparable: we linearise
    // Office Math to Unicode where Docling writes LaTeX. Both sides having one is
    // the fact being compared.
    if ours.label == "formula" && theirs.label == "formula" {
        return (Verdict::Notation, None);
    }
    let label_agrees = same_label(&ours.label, &theirs.label);
    let text_agrees = same_text(ours, theirs);
    let layout_agrees = same_table_layout(ours, theirs);
    // Where the block sits is part of what the row has to say. Two readings that
    // found the same words in different parts of the page have not found the same
    // block, and the row is a difference that names where each of them put it —
    // whether or not the *words* also differ.
    let moved = place_agreement(ours, theirs) == Some(false);
    if label_agrees && text_agrees && layout_agrees && !moved {
        return (Verdict::Same, None);
    }
    let ours_key = Key::of(ours);
    let theirs_key = Key::of(theirs);
    let contained = contained_in(ours, &ours_key, theirs, &theirs_key);
    let mut reasons = Vec::new();
    if !label_agrees {
        reasons.push(format!("label: {} vs {}", ours.label, theirs.label));
    }
    if moved {
        reasons.push(place_reason(ours, theirs));
    }
    if contained {
        // The one item on this row is inside ours either by its words or by where it
        // sits, and the row says which (they cannot both hold: an item with no letters
        // is a run of nothing).
        let by_place = usize::from(letterless_in_place(ours, theirs, &theirs_key));
        reasons.push(containment_reason(1 - by_place, by_place));
    } else if !text_agrees {
        reasons.push("text differs".to_string());
    }
    if !layout_agrees {
        reasons.push("table layout differs".to_string());
    }
    // Only where the words sitting inside ours is the *whole* disagreement is the
    // row a pure containment: a label the readings disagree about is a finding of
    // its own, and must not be swallowed by the words happening to be ours already
    // — and neither is a box the two readings put somewhere else.
    let verdict = if contained && label_agrees && !moved {
        Verdict::Contained
    } else {
        Verdict::Differs
    };
    (verdict, Some(reasons.join("; ")))
}

/// The verdict of a row whose reference side is a run of items all wholly inside
/// the one block of ours: what the readings disagree about is where those items
/// end — unless the reference labels one of them something else, which is a finding
/// this row has to keep.
///
/// Where the run sits is not asked, unlike a one-to-one row: the *words* are what
/// make a run a run, and a block of ours whose paragraph runs over a page break
/// would otherwise have every item on its later half reported as standing somewhere
/// else.
fn containment_row(ours: &Block, theirs: &[Block]) -> (Verdict, Option<String>) {
    let labels = differing_labels(ours, theirs);
    let (by_words, by_place) = containment_counts(ours, theirs);
    // A run the alignment consumed is a run it found *inside* ours, item for item:
    // every one of them is in one of the two counts.
    debug_assert_eq!(by_words + by_place, theirs.len(), "{theirs:#?}");
    let mut reasons = vec![containment_reason(by_words, by_place)];
    if labels.is_empty() {
        return (Verdict::Contained, Some(reasons.join("; ")));
    }
    reasons.push(label_reason(ours, &labels));
    (Verdict::Differs, Some(reasons.join("; ")))
}

/// How a run of the reference's items lies inside one of our blocks: how many of
/// them by their words, and how many by their place alone — an item with no letters
/// in it, which has no words to be inside anything (see [`contained_in`]).
fn containment_counts(ours: &Block, theirs: &[Block]) -> (usize, usize) {
    let ours_key = Key::of(ours);
    theirs
        .iter()
        .fold((0usize, 0usize), |(by_words, by_place), block| {
            let key = Key::of(block);
            if run_of_words(&ours_key, &key) {
                (by_words + 1, by_place)
            } else if letterless_in_place(ours, block, &key) {
                (by_words, by_place + 1)
            } else {
                (by_words, by_place)
            }
        })
}

/// The labels a run of the reference's items carries that ours does not agree
/// with, once each and in a stable order.
fn differing_labels(ours: &Block, theirs: &[Block]) -> Vec<String> {
    // A table is not labelled the way the paragraphs inside it are: Docling writes a
    // cell's paragraph as a `text` item, and "table vs text" is not a disagreement a
    // reader would report — the cell is part of the table by construction.
    if ours.kind == Kind::Table {
        return Vec::new();
    }
    let mut labels: Vec<String> = theirs
        .iter()
        .map(|block| block.label.clone())
        .filter(|label| !same_label(label, &ours.label))
        .collect();
    labels.sort();
    labels.dedup();
    labels
}

/// How a row names a label the two readings disagree about.
fn label_reason(ours: &Block, labels: &[String]) -> String {
    format!("label: {} vs {}", ours.label, labels.join("/"))
}

/// What a row says about the reference's side lying inside ours: the items whose
/// words are ours, and the ones with no letters at all that were taken by where they
/// sit. The two are named apart because only one of them is what the words say: an
/// item with nothing in it is on the row because it lies along a line of ours, and a
/// reader has to be able to tell that from a run of our words.
fn containment_reason(by_words: usize, by_place: usize) -> String {
    let mut reasons = Vec::new();
    match by_words {
        0 => {}
        1 => reasons.push("the reference's item is wholly inside ours".to_string()),
        count => reasons.push(format!(
            "{count} of the reference's items are wholly inside ours"
        )),
    }
    match by_place {
        0 => {}
        1 => reasons.push("an item with no letters in it lies in the same place".to_string()),
        count => reasons.push(format!(
            "{count} items with no letters in them lie in the same place"
        )),
    }
    reasons.join("; ")
}

/// A one-line description of a block, for a one-sided row's note.
fn describe(block: &Block) -> String {
    let text = clip_text(&block.text);
    if text.is_empty() {
        format!("{} with no text", block.label)
    } else {
        format!("{} \"{text}\"", block.label)
    }
}

/// Move the reference's leftover items onto the block of ours that holds them.
///
/// The alignment consumes one of our blocks together with a run of reference items
/// it holds only while those items stand *together*: where the reference puts an
/// item between them that we do not hold, the run breaks and the halves are left
/// standing alone. Their words are still ours, though — a form's field label read
/// in the middle of a line we kept whole is exactly this — so every remaining
/// one-sided item whose letters are a run of words inside a block of ours is moved
/// onto that block's row, which says how many it took. An item with no letters in it
/// at all is moved the same way where its box lies inside the block (a rule along a
/// line we read is part of that line, see [`contained_in`]), and nowhere else. Content
/// decides this wherever there is content to decide it, which is why it runs before
/// the box joining: an item's letters lying inside our block is evidence a shared box
/// never is.
///
/// What the row already disagreed about it keeps: a wording difference the
/// alignment found must not disappear behind a containment. So a row whose only
/// complaint was where an item ended becomes a containment, and one that disagreed
/// about the words stays a difference and gains the containment in its note.
fn fold_contained(rows: Vec<Row>) -> Vec<Row> {
    // The blocks that can take an item, with the key each containment test needs —
    // worked out once, because every leftover asks about every block — and whether
    // the row already holds words of the reference inside it, which is what tells a
    // line of ours from a block that merely stands in the same place.
    let holders: Vec<(usize, Block, Key, bool)> = rows
        .iter()
        .enumerate()
        .filter_map(|(position, row)| {
            let [block] = row.ours.as_slice() else {
                return None;
            };
            let key = Key::of(block);
            let holds_words = row
                .theirs
                .iter()
                .any(|item| words_contained(block, &key, item, &Key::of(item)));
            Some((position, block.clone(), key, holds_words))
        })
        .collect();
    if holders.is_empty() {
        return rows;
    }

    // Each leftover, and the block of ours that holds it. An item with words in it is
    // held by the words, and the *nearest* such block takes it, so a label this
    // document repeats is taken where it stands rather than crossed the document for.
    //
    // An item with no letters in it at all is a different matter twice over. It is
    // taken only by a block whose row already holds *words* of the reference: a leader
    // of a line we read stands among the fragments of that line and is part of it,
    // while a rule standing alone in the area of one of our blocks is the reference's
    // own reading of it — and if the two blocks are simply in the same place, the joining by
    // position pairs them and says that is what paired them, which is the honest
    // answer for a pair whose *content* is nothing at all. And where there is a
    // choice, the block it lies *most* inside takes it, not the nearest one: lying
    // inside is a judgement of degree, and a leader beside the words of one line and
    // the edge of the next belongs to the line it lies mostly in.
    let mut taken = vec![false; rows.len()];
    let mut absorbed: Vec<Vec<(usize, Block)>> = vec![Vec::new(); rows.len()];
    for (position, row) in rows.iter().enumerate() {
        let ([], [item]) = (row.ours.as_slice(), row.theirs.as_slice()) else {
            continue;
        };
        let key = Key::of(item);
        let letterless = key.anchor.is_empty();
        let mut holder: Option<(usize, &Block)> = None;
        for (at, block, block_key, holds_words) in &holders {
            if letterless && !holds_words {
                continue;
            }
            if !contained_in(block, block_key, item, &key) {
                continue;
            }
            let better = match holder {
                None => true,
                Some((held_at, held)) if letterless => {
                    let (here, there) = (place_overlap(block, item), place_overlap(held, item));
                    here > there
                        || (here == there && at.abs_diff(position) < held_at.abs_diff(position))
                }
                Some((held_at, _)) => at.abs_diff(position) < held_at.abs_diff(position),
            };
            if better {
                holder = Some((*at, block));
            }
        }
        if let Some((holder, _)) = holder {
            taken[position] = true;
            absorbed[holder].push((position, item.clone()));
        }
    }
    if !taken.iter().any(|taken| *taken) {
        return rows;
    }

    let mut out = Vec::with_capacity(rows.len());
    for (position, row) in rows.into_iter().enumerate() {
        if taken[position] {
            continue;
        }
        let mut row = row;
        if !absorbed[position].is_empty() {
            // The row's items stand in the reference's order: the ones the fold found
            // *before* the item this row already holds go in front of it and the ones
            // after it go behind. A form line whose label the alignment paired while
            // the field numbers and leaders around it were left over is one row of the
            // line's items in the order the reference wrote them, not the label first.
            absorbed[position].sort_by_key(|(position, _)| *position);
            let mut before = Vec::new();
            let mut after = Vec::new();
            for (at, block) in &absorbed[position] {
                if *at < position {
                    before.push(block.clone());
                } else {
                    after.push(block.clone());
                }
            }
            absorb(&mut row, &before, &after);
        }
        out.push(row);
    }
    out
}

/// Give a row the reference's items that lie inside its block of ours: the ones
/// standing before the item it already holds, and the ones standing after.
///
/// The row is never silent about it: the note is rebuilt from what the row still
/// says and the containment. What the row said is kept where it was about words the
/// two readings really disagree on — a wording difference the alignment found must
/// not disappear behind the fold — and dropped where it was only about an item's
/// edges, because the row now says that from scratch. A label disagreement is named
/// once either way.
fn absorb(row: &mut Row, before: &[Block], after: &[Block]) {
    let ours = row.ours[0].clone();
    let ours_key = Key::of(&ours);
    let was = row.verdict;
    // The item the alignment paired, when it is not one of ours to begin with: the
    // reasons for that pairing are this row's own and stay.
    let paired_inside = row
        .theirs
        .first()
        .is_some_and(|block| contained_in(&ours, &ours_key, block, &Key::of(block)));
    let keeps_reasons = was == Verdict::Differs && !paired_inside;
    let taken: Vec<Block> = before.iter().chain(after.iter()).cloned().collect();

    let mut items: Vec<Block> = Vec::with_capacity(before.len() + row.theirs.len() + after.len());
    items.extend_from_slice(before);
    items.append(&mut row.theirs);
    items.extend_from_slice(after);
    row.theirs = items;
    let (by_words, by_place) = containment_counts(&ours, &row.theirs);
    // Where the pairing's own reasons are kept, the labels they already name are not
    // named a second time: only the ones the fold brought are.
    let labels = if keeps_reasons {
        differing_labels(&ours, &taken)
    } else {
        differing_labels(&ours, &row.theirs)
    };
    let mut reasons: Vec<String> = if keeps_reasons {
        row.note.clone().into_iter().collect()
    } else {
        Vec::new()
    };
    reasons.push(containment_reason(by_words, by_place));
    if !labels.is_empty() {
        reasons.push(label_reason(&ours, &labels));
    }
    row.verdict = match was {
        // Nothing but where the reference's items ended was wrong — or nothing was
        // paired at all — and that is now the whole row.
        Verdict::Same | Verdict::Contained | Verdict::OursOnly if labels.is_empty() => {
            Verdict::Contained
        }
        _ => Verdict::Differs,
    };
    row.note = Some(reasons.join("; "));
}

/// Join the one-sided rows that are the same thing in the same place.
///
/// The alignment above pairs by content and in order, which is what keeps a
/// reworded block one row instead of a shift of everything after it — but it
/// also means two readings that put the same picture or table at the same place
/// in a *different* order cannot pair them all: pairing both would make the pairs
/// cross. The boxes decide which of those crossing pairs the alignment takes (see
/// [`link_score`]), and whichever of them is left standing — one row a side — is
/// what this step joins. So are the blocks the words link nowhere at all: a
/// picture with no image against the drawing the other reading cut out, which are
/// the same box and nothing else.
///
/// The pairing is a heuristic, so it is never silent: a joined row says on
/// itself which page and how much overlap joined it, and the count is reported
/// in the summary. Only leftovers are considered — a row content already paired
/// is not touched — and a joined row takes the place of whichever of the two it
/// replaces came first, so nothing else moves.
fn pair_by_place(rows: Vec<Row>) -> (Vec<Row>, usize) {
    // The rows that stand alone, by the side that has them.
    let mut ours: Vec<(usize, &Block)> = Vec::new();
    let mut theirs: Vec<(usize, &Block)> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        match (row.ours.as_slice(), row.theirs.as_slice()) {
            ([block], []) => ours.push((index, block)),
            ([], [block]) => theirs.push((index, block)),
            _ => {}
        }
    }
    if ours.is_empty() || theirs.is_empty() {
        return (rows, 0);
    }

    // Each alone row names the counterpart it would rather be joined to, and
    // the offers are taken best first with every row used at most once. Asking
    // both sides keeps the work linear in the rows: a page of a document has
    // hundreds of blocks, and pairing them all against each other would be the
    // quadratic blow-up the rest of this module is careful to avoid.
    let mut offers: Vec<(f64, usize, usize, i64)> = Vec::new();
    for (index, block) in &ours {
        if let Some((score, other, page)) = best_place(block, &theirs) {
            offers.push((score, *index, other, page));
        }
    }
    for (index, block) in &theirs {
        if let Some((score, other, page)) = best_place(block, &ours) {
            offers.push((score, other, *index, page));
        }
    }
    // Happening to overlap more joins first; the index in the offer keeps a tie
    // from depending on the order the page happened to be walked in.
    offers.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));

    let mut joined: Vec<(usize, Row)> = Vec::new();
    let mut ours_taken = vec![false; rows.len()];
    let mut theirs_taken = vec![false; rows.len()];
    for (score, ours_at, theirs_at, page) in offers {
        if ours_taken[ours_at] || theirs_taken[theirs_at] {
            continue;
        }
        let ours_block = rows[ours_at]
            .ours
            .first()
            .filter(|block| block.place.is_some());
        let theirs_block = rows[theirs_at]
            .theirs
            .first()
            .filter(|block| block.place.is_some());
        let (Some(ours_block), Some(theirs_block)) = (ours_block, theirs_block) else {
            continue;
        };
        ours_taken[ours_at] = true;
        theirs_taken[theirs_at] = true;
        let mut row = row_for(
            std::slice::from_ref(ours_block),
            std::slice::from_ref(theirs_block),
        );
        note_place(&mut row, page, score);
        joined.push((ours_at.min(theirs_at), row));
    }
    if joined.is_empty() {
        return (rows, 0);
    }

    let count = joined.len();
    joined.sort_by_key(|(position, _)| *position);
    let mut slots: Vec<Option<Row>> = rows.into_iter().map(Some).collect();
    for (index, slot) in slots.iter_mut().enumerate() {
        if ours_taken[index] || theirs_taken[index] {
            *slot = None;
        }
    }
    let mut joined = joined.into_iter().peekable();
    let mut out = Vec::with_capacity(slots.len());
    for (index, slot) in slots.into_iter().enumerate() {
        while matches!(joined.peek(), Some((position, _)) if *position == index) {
            if let Some((_, row)) = joined.next() {
                out.push(row);
            }
        }
        if let Some(row) = slot {
            out.push(row);
        }
    }
    (out, count)
}

/// Pair the tables that stand alone on both sides with the same grid.
///
/// Docling's body tree does not always reach the tables it publishes: `calibre_demo`'s
/// body names three texts, its groups reach 57 items, and five of its six tables are
/// named nowhere. [`blocks`] appends what the tree did not reach after everything it
/// did, in array order — texts first, then tables — so those tables stand at the very
/// end of the reference's order while ours stand beside the paragraph that introduces
/// them. The alignment may not cross, so it cannot bring the two together, and the
/// comparison reported six tables read and six missed on a document whose grids are
/// identical. Two blocks of kind table carrying the same words are that table, and
/// nothing else claims either: pair them where they stand.
fn pair_identical_tables(rows: Vec<Row>) -> Vec<Row> {
    let mut alone_ours: Vec<(usize, String)> = Vec::new();
    let mut alone_theirs: Vec<(usize, String)> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        match (row.ours.as_slice(), row.theirs.as_slice()) {
            ([block], []) if block.kind == Kind::Table => {
                let text = Key::of(block).text;
                if !text.is_empty() {
                    alone_ours.push((index, text));
                }
            }
            ([], [block]) if block.kind == Kind::Table => {
                let text = Key::of(block).text;
                if !text.is_empty() {
                    alone_theirs.push((index, text));
                }
            }
            _ => {}
        }
    }
    if alone_ours.is_empty() || alone_theirs.is_empty() {
        return rows;
    }
    // Each table of ours takes the first table of the reference's with its words,
    // in order, so a document that repeats a grid pairs it with the one beside it.
    let mut joined: Vec<(usize, Row)> = Vec::new();
    let mut spent = vec![false; rows.len()];
    for (ours_at, text) in &alone_ours {
        let Some(position) = alone_theirs.iter().position(|(_, other)| other == text) else {
            continue;
        };
        let (theirs_at, _) = alone_theirs.remove(position);
        joined.push((
            (*ours_at).min(theirs_at),
            row_for(&rows[*ours_at].ours, &rows[theirs_at].theirs),
        ));
        spent[*ours_at] = true;
        spent[theirs_at] = true;
    }
    if joined.is_empty() {
        return rows;
    }
    joined.sort_by_key(|(at, _)| *at);
    let mut joined = joined.into_iter().peekable();
    let mut out = Vec::with_capacity(rows.len());
    for (index, row) in rows.into_iter().enumerate() {
        while matches!(joined.peek(), Some((at, _)) if *at == index) {
            if let Some((_, row)) = joined.next() {
                out.push(row);
            }
        }
        if !spent[index] {
            out.push(row);
        }
    }
    out
}

/// Place the reference's items that carry nothing to compare and that nothing of ours
/// lies along, so that a form's dotted leaders are answered instead of listed.
///
/// A dotted leader or a rule Docling wrote as an item of its own is answered by the fold
/// where a block of ours lies along its line (see [`fold_contained`]) and by the joining
/// by position where a block of ours stands alone in its place. What is left after both
/// is an item with no letters in it at all that no block of ours holds and none stands
/// under: a line of a form our reading produced no block for, or a rule we did not read
/// as anything. Its words cannot be matched — there are none — so a row standing as "text
/// the reference has and we do not" would claim to know what this comparison does not:
/// that we missed words. It is therefore **placed**: a row that says what Docling wrote
/// and where it lies, counted in [`Summary::placed`] rather than among the one-sided rows.
///
/// Only what nothing else claimed is looked at, and only an item that published a box:
/// placing an item takes a place to name, and a document without geometry — every flow
/// format — is compared exactly as before.
/// Answer a reference item that stands on a row of its own with the block of ours whose box
/// covers it.
///
/// Nothing is moved and nothing of the reference's leaves its row: the item keeps its place
/// and its own row, and the row's verdict becomes `Contained`, which is what the comparison
/// says about an item lying inside one of our blocks. Only a row whose every item is covered
/// changes, so a row that holds one covered and one uncovered item is left alone: half a
/// verdict would say the row's own words disagree with its verdict.
///
/// The covering block must stand on a row of its own (`OursOnly`): where our block is already
/// paired or differs, the row says something the words decided, and position must not
/// overwrite it (C214).
fn answer_covered_items(mut rows: Vec<Row>) -> Vec<Row> {
    let covering: Vec<(Place, String)> = rows
        .iter()
        .filter(|row| row.verdict == Verdict::OursOnly && row.theirs.is_empty())
        .flat_map(|row| row.ours.iter())
        // A formula is not a reading of prose: an equation of ours in a paragraph's box is
        // the finding the panel exists to show, not an answer to it.
        .filter(|block| block.kind == Kind::Text && label_group(&block.label) != "formula")
        .filter_map(|block| block.place.map(|place| (place, normalised(&block.text))))
        .collect();
    if covering.is_empty() {
        return rows;
    }
    for row in rows.iter_mut() {
        if row.verdict != Verdict::TheirsOnly || !row.ours.is_empty() || row.theirs.is_empty() {
            continue;
        }
        // A placeholder has no letters of its own, and an equal text is the same words read
        // as one item: those two, and nothing else, are what a covering block can answer. A
        // picture is a reading of its own, and a line of prose beside an equation does not
        // read the equation.
        let answered = |item: &Block| {
            if item.kind != Kind::Text {
                return false;
            }
            let words = normalised(&item.text);
            let same_words = !words.is_empty() && covering.iter().any(|(_, text)| *text == words);
            let placeholder = !words.chars().any(char::is_alphanumeric);
            (placeholder || same_words)
                && item
                    .place
                    .is_some_and(|place| covering.iter().any(|(box_, _)| overlap(*box_, place) >= PLACE_OVERLAP))
        };
        if !row.theirs.iter().all(answered) {
            continue;
        }
        for item in row.theirs.iter_mut() {
            item.covered_by_ours = true;
        }
        row.verdict = Verdict::Contained;
        row.note = Some("the block of ours that covers it reads other words".to_string());
    }
    rows
}

fn place_letterless(mut rows: Vec<Row>) -> Vec<Row> {
    for row in rows.iter_mut() {
        let ([], [item]) = (row.ours.as_slice(), row.theirs.as_slice()) else {
            continue;
        };
        if row.verdict != Verdict::TheirsOnly {
            continue;
        }
        let Some(place) = placed_place(item) else {
            continue;
        };
        row.verdict = Verdict::Placed;
        row.note = Some(placed_reason(place, 1));
        // Drawn as well as named, where the page's own size was published: a placement
        // is about *where* something is, and a box on an outline says that at a glance
        // where two pairs of coordinates have to be read.
        row.placement = placement_of(place);
    }
    collapse_lines(rows)
}

/// How much two boxes may be apart vertically and still be one line.
///
/// A point, which is not a tolerance so much as a rounding: the dots of a form's leader
/// and the rule drawn under them are published as boxes whose edges *meet* rather than
/// overlap, and they are one line of the form. It is a fifth of the shortest line the
/// corpus sets (about 5 pt), so no two lines of text can be joined by it.
const LINE_SLACK: f64 = 1.0;

/// Place the items of one line of a form as one row.
///
/// Adjacency is the *reference's*, not the panel's: what the two items have to be is
/// next to each other in Docling's own order, and a row holding nothing of the
/// reference's — a block of ours read on that line — does not come between them, however
/// the alignment happened to order the rows. A row that *does* hold reference items does
/// come between them, and the two leaders are then placed apart from it. Each group keeps
/// the first row's place in the list, holds every item it stands for, and says on its note
/// how many they are and the box that covers them all.
fn collapse_lines(rows: Vec<Row>) -> Vec<Row> {
    // Whether something of the reference's own stands between the last placed row and the
    // next one. A block of ours holds none of it, so it is not a separation.
    let mut separated = false;
    let mut out: Vec<Row> = Vec::with_capacity(rows.len());
    for row in rows {
        let placed = row.verdict == Verdict::Placed;
        if placed && !separated {
            if let Some(last) = out.last_mut() {
                if last.verdict == Verdict::Placed {
                    let runs_on = match (run_place(last), run_place(&row)) {
                        (Some(one), Some(other)) => on_one_line(one, other),
                        _ => false,
                    };
                    if runs_on {
                        last.theirs.extend(row.theirs);
                        let whole = run_place(last).expect("a placed run has a place");
                        last.note = Some(placed_reason(whole, last.theirs.len()));
                        last.placement = placement_of(whole);
                        continue;
                    }
                }
            }
        }
        separated = !placed && !row.theirs.is_empty();
        out.push(row);
    }
    out
}

/// Whether two places stand on one line of the same page: their vertical ranges meet.
fn on_one_line(one: Place, other: Place) -> bool {
    one.page == other.page
        && one.top <= other.bottom + LINE_SLACK
        && other.top <= one.bottom + LINE_SLACK
}

/// Where a placed row's items lie, taken together: the page they stand on, and the box
/// that covers every one of them.
///
/// `None` unless every item published a place on one page — which is what a row this is
/// asked about always has, and what leaves an item with no box (a flow format) off a row
/// rather than in it.
fn run_place(row: &Row) -> Option<Place> {
    let mut whole: Option<Place> = None;
    for item in &row.theirs {
        let place = item.place?;
        whole = Some(match whole {
            None => place,
            Some(whole) if whole.page == place.page => Place {
                page: whole.page,
                left: whole.left.min(place.left),
                top: whole.top.min(place.top),
                right: whole.right.max(place.right),
                bottom: whole.bottom.max(place.bottom),
                page_size: whole.page_size.or(place.page_size),
            },
            // Two pages in one row: nothing merges them, and the first is what the row
            // already stood for, so it stands as it was.
            Some(whole) => whole,
        });
    }
    whole
}

/// The place of an item this mode can only *place*, or `None` when the item is not one:
/// it has to be ordinary text with no letters in it at all, and it has to publish a box.
///
/// A table's or a picture's "text" is a rendering this project invented rather than words
/// a producer wrote, an equation's is a notation rather than a reading, and an item with
/// no box stands nowhere that can be named — for all of those the row stands as it did.
fn placed_place(block: &Block) -> Option<Place> {
    if block.kind != Kind::Text || block.label == "formula" {
        return None;
    }
    if !anchor_and_ends(&block.text).0.is_empty() {
        return None;
    }
    block.place
}

/// What a placed row says: how many items it stands for, and where they lie in the page's
/// own points.
///
/// The count is on the row's note rather than in a tally because it is a fact about *this*
/// line of *this* form, and the reader of one row wants to know what they are looking at.
fn placed_reason(place: Place, items: usize) -> String {
    if items == 1 {
        return format!(
            "a dotted leader or a rule at page {}, box {:.0},{:.0}–{:.0},{:.0}: an item with no \
             letters in it at all, so there are no words to compare",
            place.page, place.left, place.top, place.right, place.bottom
        );
    }
    format!(
        "{items} items with no letters in them along one line of page {}, box \
         {:.0},{:.0}–{:.0},{:.0}: the dots of a leader and the rule under them, placed as the \
         one line they stand on rather than one row each",
        place.page, place.left, place.top, place.right, place.bottom
    )
}

/// A place as the panel draws it — the box as fractions of its page, and the shape the
/// page is — or `None` where the document never stated the page's size, in which case
/// there is no outline to draw the box on and the row's note is all there is.
fn placement_of(place: Place) -> Option<Placement> {
    let (width, height) = place.page_size?;
    let (x, y, w, h) = fractions(place)?;
    Some(Placement {
        page: place.page,
        width,
        height,
        x,
        y,
        w,
        h,
    })
}

/// A place as `(x, y, w, h)` in fractions of its page, or `None` when the page's size was
/// never stated.
///
/// The fractions are kept inside the page: a box the producer measured a little past an
/// edge is drawn at the edge rather than off it. Shared by the row's own `placement` and
/// by the per-page drawing, so a box is one thing read two ways rather than two sums that
/// could drift apart.
fn fractions(place: Place) -> Option<(f64, f64, f64, f64)> {
    let (width, height) = place.page_size?;
    let inside = |value: f64| value.clamp(0.0, 1.0);
    let x = inside(place.left / width);
    let y = inside(place.top / height);
    Some((
        x,
        y,
        (inside(place.right / width) - x).max(0.0),
        (inside(place.bottom / height) - y).max(0.0),
    ))
}

/// Group the document's placed items by the page they lie on, so the panel can draw a
/// page's whole leader pattern in one picture rather than one thumbnail per row.
///
/// Every *item* is a box of its own, taken from the block's own place rather than from the
/// row's merged extent — the picture is of what the reference wrote, dot run by dot run,
/// not of the lines the rows were grouped into. Pages come in ascending order, and the
/// items on one page stay in the reference's own order. An item whose page stated no size
/// is left out: there is no outline to draw it on, and a page with nothing drawable is not
/// listed at all rather than listed empty.
fn placed_pages(rows: &[Row]) -> Vec<PlacedPage> {
    let mut pages: BTreeMap<i64, PlacedPage> = BTreeMap::new();
    for row in rows {
        if row.verdict != Verdict::Placed {
            continue;
        }
        for item in &row.theirs {
            let Some(place) = item.place else {
                continue;
            };
            let Some((width, height)) = place.page_size else {
                continue;
            };
            let Some((x, y, w, h)) = fractions(place) else {
                continue;
            };
            let page = pages.entry(place.page).or_insert_with(|| PlacedPage {
                page: place.page,
                width,
                height,
                boxes: Vec::new(),
            });
            page.boxes.push(PlacedBox { x, y, w, h });
        }
    }
    pages.into_values().collect()
}

/// The counterpart a lone block would rather be joined to: the one in the same
/// place it shares the most box with, when one shares enough.
///
/// Returns the overlap, the candidate's position in its own list, and the page
/// the two agree on.
fn best_place(block: &Block, candidates: &[(usize, &Block)]) -> Option<(f64, usize, i64)> {
    let place = block.place?;
    let mut best: Option<(f64, usize, i64)> = None;
    for (index, other) in candidates {
        let Some(other_place) = other.place else {
            continue;
        };
        if !same_thing(block, other) {
            continue;
        }
        let score = overlap(place, other_place);
        // A tie keeps the first candidate, which is the one the document's own
        // order puts first.
        if score >= PLACE_OVERLAP && best.is_none_or(|(best, _, _)| score > best) {
            best = Some((score, *index, place.page));
        }
    }
    best
}

/// Whether two blocks are the same kind of thing to compare.
///
/// The kind has to agree, and so does whether the block is an equation: an
/// equation we found and a paragraph the reference read in the same place are
/// not one thing read twice — that one reading found an equation at all is
/// itself the finding, and joining those two rows would hide it. (Two equations
/// in the same place are paired by content instead, as a notation row.)
fn same_thing(one: &Block, other: &Block) -> bool {
    one.kind == other.kind && (one.label == "formula") == (other.label == "formula")
}

/// The share of the smaller of two boxes that lies inside the other.
///
/// 1.0 when one box contains the other, and 0.0 when they are on different
/// pages, do not touch, or either is flat or empty. The *smaller* box is the
/// denominator on purpose: the two sides describe the same thing at slightly
/// different sizes — one may take in a table's frame, the other only the cells —
/// and neither should be punished for the difference at its edge.
fn overlap(one: Place, other: Place) -> f64 {
    if one.page != other.page {
        return 0.0;
    }
    let smaller = area(one).min(area(other));
    if smaller <= 0.0 {
        return 0.0;
    }
    let width = (one.right.min(other.right) - one.left.max(other.left)).max(0.0);
    let height = (one.bottom.min(other.bottom) - one.top.max(other.top)).max(0.0);
    (width * height / smaller).min(1.0)
}

/// How much of its page a place covers.
fn area(place: Place) -> f64 {
    (place.right - place.left).max(0.0) * (place.bottom - place.top).max(0.0)
}

/// Whether the two producers put two blocks in the same place: the same page, and
/// enough of the smaller box inside the other ([`PLACE_OVERLAP`]).
///
/// `None` when either side published no box that can be compared — a flow format,
/// or a bottom-left box on a page whose height the document never states. Position
/// then has nothing to say, and the words decide alone.
fn place_agreement(ours: &Block, theirs: &Block) -> Option<bool> {
    let (ours, theirs) = (ours.place?, theirs.place?);
    Some(ours.page == theirs.page && overlap(ours, theirs) >= PLACE_OVERLAP)
}

/// How much of the smaller of two blocks' boxes the two share, and 0 where either
/// published no box to compare — the answer [`overlap`] gives two blocks that never
/// met, which is what "no box" has to mean to a caller asking which of two blocks a
/// block lies more inside.
fn place_overlap(one: &Block, other: &Block) -> f64 {
    match (one.place, other.place) {
        (Some(one), Some(other)) => overlap(one, other),
        _ => 0.0,
    }
}

/// Say on a row itself why content left it alone and position joined it.
///
/// This is the only thing in the panel that content did not decide, so it is
/// never silent: a reader has to be able to tell "the two readings put this in
/// the same place" from "the two readings read this the same way".
fn note_place(row: &mut Row, page: i64, overlap: f64) {
    let reason = format!(
        "paired by position: page {page}, {:.0}% of the smaller box shared",
        overlap * 100.0
    );
    row.note = Some(match row.note.take() {
        Some(existing) => format!("{existing}; {reason}"),
        None => reason,
    });
}

/// What a row says when the words are the same but the boxes are not: the two
/// producers put the block in different parts of the page, and both are named.
///
/// The mirror of [`note_place`]: that one says the boxes *are* what paired two
/// rows, this one says they are what a row content paired disagrees about.
fn place_reason(one: &Block, other: &Block) -> String {
    let (Some(one), Some(other)) = (one.place, other.place) else {
        return "not in the same place".to_string();
    };
    if one.page != other.page {
        format!(
            "not in the same place: page {} vs page {}",
            one.page, other.page
        )
    } else {
        format!(
            "not in the same place: page {}, {:.0}% of the smaller box shared",
            one.page,
            overlap(one, other) * 100.0
        )
    }
}

/// Whether two labels name the same thing to a reader.
fn same_label(one: &str, other: &str) -> bool {
    one == other || (BODY_LABELS.contains(&one) && BODY_LABELS.contains(&other))
}

/// Whether two blocks carry the same words, case and punctuation included.
///
/// Whitespace is collapsed first: a producer that wraps a line differently has
/// not read different words, and a diff that says so on every row is noise.
fn same_text(one: &Block, other: &Block) -> bool {
    normalised(&one.text) == normalised(&other.text)
}

/// Whether two table blocks occupy the same grid.
///
/// The joined text cannot see a merge: `Region | Revenue` is the same words
/// whether `Revenue` covers one column or two. The grid keeps the spans and the
/// covered slots, so a layout-only change is still a changed row. A block with
/// no grid (the pipe-delimited fallback) has nothing more to compare.
fn same_table_layout(one: &Block, other: &Block) -> bool {
    let (Some(one), Some(other)) = (&one.table, &other.table) else {
        return true;
    };
    one.columns == other.columns
        && one.rows.len() == other.rows.len()
        && one.rows.iter().zip(&other.rows).all(|(one, other)| {
            one.len() == other.len()
                && one
                    .iter()
                    .zip(other)
                    .all(|(one, other)| match (one, other) {
                        (None, None) => true,
                        (Some(one), Some(other)) => {
                            one.row_span == other.row_span && one.col_span == other.col_span
                        }
                        _ => false,
                    })
        })
}

/// Text with its whitespace collapsed, for comparison.
fn normalised(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The comparable parts of a block, worked out once and reused for every
/// candidate pair — the alignment asks for millions of similarities, and no pair
/// may cost an allocation.
struct Key {
    /// Whitespace-collapsed text, for the equality test.
    text: String,
    /// Lower-cased alphanumerics: what the containment test searches, and the
    /// source of the bigrams whose overlap says how similar two blocks are.
    anchor: String,
    /// Where each word of the anchor ends: what tells a word from a piece of one.
    word_ends: Vec<usize>,
    /// Bigrams of the anchor, sorted and deduplicated.
    bigrams: Vec<u32>,
}

impl Key {
    fn of(block: &Block) -> Key {
        let (anchor, word_ends) = anchor_and_ends(&block.text);
        let mut bigrams: Vec<u32> = match anchor.chars().count() {
            0 => Vec::new(),
            1 => vec![anchor.chars().next().unwrap() as u32],
            _ => anchor
                .chars()
                .collect::<Vec<char>>()
                .windows(2)
                .map(|pair| (pair[0] as u32) << 16 | pair[1] as u32)
                .collect(),
        };
        bigrams.sort_unstable();
        bigrams.dedup();
        Key {
            text: normalised(&block.text),
            anchor,
            word_ends,
            bigrams,
        }
    }
}

/// A text's alphanumerics, lower-cased, and where each word of them ends.
///
/// What is compared regardless of how a producer spaced, punctuated or hyphenated
/// its text — and the ends are what keep a containment honest: the reference's text
/// has to begin and end on one of them, so a piece of one of our words is not
/// "inside" it while text our own reading spaced out letter by letter still is.
fn anchor_and_ends(text: &str) -> (String, Vec<usize>) {
    let mut anchor = String::with_capacity(text.len());
    let mut ends = Vec::new();
    let mut in_word = false;
    for character in text.chars() {
        if character.is_alphanumeric() {
            anchor.extend(character.to_lowercase());
            in_word = true;
        } else if in_word {
            ends.push(anchor.len());
            in_word = false;
        }
    }
    if in_word {
        ends.push(anchor.len());
    }
    (anchor, ends)
}

/// Whether the reference's block lies wholly inside ours: either the reference's
/// letters a run of our words, or — for an item with no letters in it at all — its box
/// inside ours.
///
/// The second arm is the one place where *where* a block sits decides a containment,
/// and it is only for what has nothing else to offer: an item with no letters and no
/// digits in it carries nothing to be a run of our words, and Docling writes one for
/// every dotted leader and every rule it meets — one item per line of a form like
/// `irs_f1040`. A rule drawn along the line whose words are ours is part of that
/// line, and reporting it as something the reference has and we do not says
/// "missing" about punctuation we hold. It needs a box from *both* producers to be
/// asked at all (`place_agreement`), which the PDFs publish and the flow formats do
/// not, so a document without geometry is compared exactly as before — and an empty
/// item that sits somewhere else, or beside a picture rather than a line of text, is
/// still the reference's own reading. Whether it stands among words of ours is asked
/// as well, one row at a time: see [`fold_contained`].
fn contained_in(ours: &Block, ours_key: &Key, theirs: &Block, theirs_key: &Key) -> bool {
    words_contained(ours, ours_key, theirs, theirs_key)
        || (comparable(ours, theirs) && letterless_in_place(ours, theirs, theirs_key))
}

/// Pair a note of ours with the reference's note of the same words.
///
/// A `.docx` writes its notes in parts of their own, and the two readings disagree about where
/// that text belongs in the document: this project reads each note at its mark, and Docling
/// lists the notes among its items. A note paired by position answers nothing, so the pairing
/// is by the words — the same text is the same note — and the row keeps the reference's place.
/// Only a note is paired this way: for any other item the same words in two places are a
/// repetition, and pairing them would say the two readings agree about a line they do not.
fn pair_notes(rows: Vec<Row>) -> Vec<Row> {
    let is_note = |label: &str| label == "footnote";
    // Where each unanswered note of ours stands, by its words.
    let mut loose: std::collections::BTreeMap<String, Vec<usize>> = std::collections::BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        if row.verdict != Verdict::OursOnly || !row.theirs.is_empty() {
            continue;
        }
        if let [block] = row.ours.as_slice() {
            if is_note(&block.label) {
                loose.entry(block.text.clone()).or_default().push(index);
            }
        }
    }
    if loose.is_empty() {
        return rows;
    }
    let mut partner: Vec<Option<usize>> = vec![None; rows.len()];
    let mut taken = vec![false; rows.len()];
    for (index, row) in rows.iter().enumerate() {
        if row.verdict != Verdict::TheirsOnly || !row.ours.is_empty() {
            continue;
        }
        if let [item] = row.theirs.as_slice() {
            if !is_note(&item.label) {
                continue;
            }
            if let Some(other) = loose.get_mut(&item.text).and_then(|at| at.pop()) {
                partner[index] = Some(other);
                taken[other] = true;
            }
        }
    }
    let ours_at: Vec<Vec<Block>> = rows.iter().map(|row| row.ours.clone()).collect();
    let mut out: Vec<Row> = Vec::with_capacity(rows.len());
    for (index, mut row) in rows.into_iter().enumerate() {
        if taken[index] {
            continue;
        }
        if let Some(other) = partner[index] {
            row.ours = ours_at[other].clone();
            row.verdict = Verdict::Same;
        }
        out.push(row);
    }
    out
}

/// Whether the reference's item lies inside ours by its *words*: its letters, in
/// order, a run of our words.
///
/// [`contained_in`] is this and the one other way in — where the item sits, for an
/// item with no letters to be a run of — and the alignment uses only this one (see
/// [`contained_runs`]).
fn words_contained(ours: &Block, ours_key: &Key, theirs: &Block, theirs_key: &Key) -> bool {
    comparable(ours, theirs) && run_of_words(ours_key, theirs_key)
}

/// Whether the reference's item can lie inside one of our blocks: it has to be a
/// *text* item — words a producer wrote — and ours a text block or a table, whose
/// cells are the words we read, joined; an equation is never inside anything.
///
/// A table is a holder only, never a piece of one: its "text" is a rendering this
/// project invented (cells joined, a media type and a size) rather than words a
/// producer wrote, so one table lying inside another would mean nothing. A reference
/// *text item* inside a table of ours is another matter — a cell holds paragraphs of
/// its own, a nested table's cell holds the sentences around the table it holds, and
/// Docling writes each of them as an item of its own — so the cell's words are what
/// let such an item be contained (see `nested_table.docx`). Pictures are left out on
/// both sides.
fn comparable(ours: &Block, theirs: &Block) -> bool {
    matches!(ours.kind, Kind::Text | Kind::Table)
        && theirs.kind == Kind::Text
        && ours.label != "formula"
        && theirs.label != "formula"
}

/// Whether an item the reference wrote with no letters in it at all lies inside one
/// of our blocks by where it sits, which is all there is to go on.
///
/// Only a text block takes one this way. A table's rendering is not a line of prose for
/// a leader to stand along — the leadered lines a form has are prose, not cells — so
/// where the words cannot say it, a table does not claim it.
fn letterless_in_place(ours: &Block, theirs: &Block, theirs_key: &Key) -> bool {
    ours.kind == Kind::Text
        && theirs_key.anchor.is_empty()
        && place_agreement(ours, theirs) == Some(true)
}

/// Whether the reference's text is a run of our words: its letters, in order, are
/// one word of ours after another.
///
/// The boundaries are what keep this honest. The reference's text has to begin
/// where one of our words begins and end where one of them ends, so a piece of a
/// word is not inside ours — the reference's `3` is not a piece of our `1937` — and
/// the order is kept, so the words of `the cat sat on the mat` do not make up
/// `the mat sat on the cat`. Text our own reading spaced out letter by letter, as a
/// form's field labels come out, still matches: each letter is a word of ours. Text
/// with no letters in it at all matches nothing here — it is not a run of anything,
/// and [`letterless_in_place`] is what takes those, by where they sit.
fn run_of_words(ours: &Key, theirs: &Key) -> bool {
    let text = theirs.anchor.as_str();
    if text.is_empty() || text.len() >= ours.anchor.len() || !ours.anchor.contains(text) {
        return false;
    }
    // Where the words of ours begin: the start of its text, then each word's end
    // (which is where the word after it begins).
    let mut begins = std::iter::once(0usize).chain(
        ours.word_ends[..ours.word_ends.len().saturating_sub(1)]
            .iter()
            .copied(),
    );
    begins.any(|start| {
        ours.anchor[start..].starts_with(text)
            && ours.word_ends.binary_search(&(start + text.len())).is_ok()
    })
}

/// How similar two blocks are, from 0 (nothing in common) to 1 (the same words).
fn similarity(ours: &Block, ours_key: &Key, theirs: &Block, theirs_key: &Key) -> f64 {
    if ours.kind != theirs.kind {
        return 0.0;
    }
    if ours.label == "formula" && theirs.label == "formula" {
        return EQUATION_SIMILARITY;
    }
    if ours_key.text == theirs_key.text {
        return 1.0;
    }
    let dice = dice(ours_key, theirs_key);
    if ours.kind == Kind::Picture {
        return picture_similarity(ours, theirs, dice);
    }
    dice
}

/// How similar two pictures are, given how similar their texts are.
///
/// The floor is for one picture read twice, so it stands only while nothing
/// says otherwise. Two boxes that do not share a page, or do not touch at all,
/// are two pictures: pairing them would take a row away from the picture each of
/// them really belongs beside, and would report a media type disagreement about
/// a drawing the other reading never claimed to have found there. Where a
/// producer published no box — as the flow formats do — there is nothing to
/// contradict the floor, and it stands.
fn picture_similarity(ours: &Block, theirs: &Block, dice: f64) -> f64 {
    match (ours.place, theirs.place) {
        (Some(ours), Some(theirs)) if ours.page != theirs.page || overlap(ours, theirs) <= 0.0 => {
            dice
        }
        _ => dice.max(PICTURE_FLOOR),
    }
}

/// What the alignment asks of a pair of blocks: whether their words make them a
/// link at all, and what that link is worth once the boxes have had their say.
///
/// `None` is the words saying no: two blocks that do not clear `LINK_THRESHOLD`
/// are two rows, and no box changes that. What the boxes change is *which* link the
/// alignment takes where the words offer it more than one: a pair both producers
/// put in the same place is worth `PLACE_BONUS` more, one they put in different
/// places `PLACE_COST` less. Two pairs are left out of that: two equations, whose
/// text is a rendering rather than words, so that a pair of them is a pair for
/// reasons that have nothing to do with where either sits.
fn link_score(ours: &Block, ours_key: &Key, theirs: &Block, theirs_key: &Key) -> Option<f64> {
    let content = similarity(ours, ours_key, theirs, theirs_key);
    if content < LINK_THRESHOLD {
        return None;
    }
    if ours.label == "formula" && theirs.label == "formula" {
        return Some(content);
    }
    Some(match place_agreement(ours, theirs) {
        Some(true) => content + PLACE_BONUS,
        Some(false) => content - PLACE_COST,
        None => content,
    })
}

/// Dice's coefficient over two keys: the share of the pairs of letters the two
/// texts have in common, which says "mostly the same" for a block that was
/// reworded or had a clause appended.
fn dice(one: &Key, other: &Key) -> f64 {
    if one.bigrams.is_empty() || other.bigrams.is_empty() {
        // Nothing to compare: two blocks with no alphanumerics at all (a rule, a
        // blank line) are only the same if they are the same.
        return 0.0;
    }
    2.0 * shared(one, other) as f64 / (one.bigrams.len() + other.bigrams.len()) as f64
}

/// How many bigrams two keys have in common, both sorted.
fn shared(one: &Key, other: &Key) -> usize {
    let (mut i, mut j, mut common) = (0usize, 0usize, 0usize);
    while i < one.bigrams.len() && j < other.bigrams.len() {
        match one.bigrams[i].cmp(&other.bigrams[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                common += 1;
                i += 1;
                j += 1;
            }
        }
    }
    common
}

/// Clip a row's two sides to what a panel can show.
fn clip(row: &mut Row) {
    for block in row.ours.iter_mut().chain(row.theirs.iter_mut()) {
        block.text = clip_text(&block.text);
    }
}

/// Text clipped to `MAX_TEXT` characters, with the clipping made visible.
fn clip_text(text: &str) -> String {
    if text.chars().count() <= MAX_TEXT {
        return text.to_string();
    }
    let mut clipped: String = text.chars().take(MAX_TEXT).collect();
    clipped.push('…');
    clipped
}

/// Share of the reference's alphanumeric characters that ours also has.
///
/// The same metric the golden comparison prints and `progress.md` quotes: a
/// multiset intersection, so a character the reference repeats twice has to be
/// there twice to count twice. Equations are left out of both sides — their
/// notation differs by design — which is also why an equation pair is a row of
/// its own rather than a character-level loss. Calendar values are left out too,
/// and for the same kind of reason: see [`without_calendar_values`].
fn text_agreement(ours: &Value, reference: &Value) -> f64 {
    let mut available = characters(ours);
    let theirs = characters(reference);
    let mut matched = 0usize;
    for (character, count) in &theirs {
        let left = available.entry(*character).or_default();
        let used = (*count).min(*left);
        matched += used;
        *left -= used;
    }
    let total: usize = theirs.values().sum();
    if total == 0 {
        1.0
    } else {
        matched as f64 / total as f64
    }
}

/// How many groups a rich cell's content may descend through before this stops
/// looking. A cell can hold a table that holds a cell, and no document nests
/// deeper than this; a reference that points back at a group above it adds
/// nothing rather than looping.
const RICH_CELL_DEPTH: usize = 8;

/// The alphanumeric characters of a document's text items and table cells, as a
/// multiset. Math and calendar values are excluded: see [`without_inline_math`]
/// and [`without_calendar_values`].
///
/// A *rich* cell — one whose `ref` names a group of its own content — is counted
/// once, not twice. A producer writes a cell that holds more than one block both
/// as the cell's text (its paragraphs joined) and as the paragraphs themselves,
/// which stand on their own as items inside the cell's group; the same words are
/// then in both places, and a table nested in the cell is a block of its own
/// beside them. So what a rich cell's text contributes is what its group's
/// paragraphs do not already hold. Nothing is taken out for a table under the
/// group: a cell's text is its own paragraphs, never the text of a table nested
/// in it, and those cells are counted where the table stands.
fn characters(document: &Value) -> BTreeMap<char, usize> {
    let mut counts = BTreeMap::new();
    for item in document["texts"].as_array().into_iter().flatten() {
        if item["label"].as_str() == Some("formula") {
            continue;
        }
        add_characters(&mut counts, item["text"].as_str().unwrap_or_default());
    }
    for table in document["tables"].as_array().into_iter().flatten() {
        for cell in table["data"]["table_cells"]
            .as_array()
            .into_iter()
            .flatten()
        {
            merge_characters(&mut counts, cell_characters(document, cell));
        }
    }
    counts
}

/// Add one text's alphanumerics to `counts`, after the math and calendar rules.
fn add_characters(counts: &mut BTreeMap<char, usize>, text: &str) {
    let text = without_calendar_values(&without_inline_math(text));
    for character in text.chars().filter(|character| character.is_alphanumeric()) {
        *counts.entry(character).or_insert(0usize) += 1;
    }
}

/// Add every character of `from` to `counts`.
fn merge_characters(counts: &mut BTreeMap<char, usize>, from: BTreeMap<char, usize>) {
    for (character, count) in from {
        *counts.entry(character).or_insert(0) += count;
    }
}

/// What one table cell contributes: its text, less the paragraphs its rich-cell
/// group already holds as items of their own.
fn cell_characters(document: &Value, cell: &Value) -> BTreeMap<char, usize> {
    let mut counts = BTreeMap::new();
    add_characters(&mut counts, cell["text"].as_str().unwrap_or_default());
    let Some(reference) = cell["ref"]["$ref"].as_str() else {
        return counts;
    };
    for (character, count) in group_paragraphs(document, reference, 0) {
        if let Some(left) = counts.get_mut(&character) {
            *left = left.saturating_sub(count);
            if *left == 0 {
                counts.remove(&character);
            }
        }
    }
    counts
}

/// The characters the paragraphs under a rich-cell group hold.
///
/// Groups are descended through; tables are not. A paragraph that stands under
/// a group further in is the same paragraph the outer cell's text repeats, and a
/// table nested in the cell is not part of that text at all.
fn group_paragraphs(document: &Value, reference: &str, depth: usize) -> BTreeMap<char, usize> {
    let mut counts = BTreeMap::new();
    if depth > RICH_CELL_DEPTH {
        return counts;
    }
    let Some(group) = item_with(document, "groups", reference) else {
        return counts;
    };
    for child in group["children"].as_array().into_iter().flatten() {
        let Some(reference) = child["$ref"].as_str() else {
            continue;
        };
        match item_with(document, "texts", reference) {
            Some(item) if item["label"].as_str() != Some("formula") => {
                add_characters(&mut counts, item["text"].as_str().unwrap_or_default())
            }
            Some(_) => {}
            None => merge_characters(
                &mut counts,
                group_paragraphs(document, reference, depth + 1),
            ),
        }
    }
    counts
}

/// The item a reference names, from one of a document's arrays.
fn item_with<'a>(document: &'a Value, key: &str, reference: &str) -> Option<&'a Value> {
    document[key]
        .as_array()?
        .iter()
        .find(|item| item["self_ref"].as_str() == Some(reference))
}

/// `text` with Docling's `$...$` inline math removed.
///
/// The dollars have to *pair up*: a document that prints a price has a single
/// `$` in an item, and reading it as a delimiter would swallow the rest of that
/// item and make that side look empty. An unpaired dollar is literal text. (This
/// is the rule the golden comparison arrived at the hard way; see bug 48.)
fn without_inline_math(text: &str) -> String {
    let total = text.matches('$').count();
    let unpaired_last = total % 2 == 1;
    let mut seen = 0usize;
    let mut in_math = false;
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if character == '$' {
            seen += 1;
            if unpaired_last && seen == total {
                out.push(character);
                continue;
            }
            in_math = !in_math;
            continue;
        }
        if !in_math {
            out.push(character);
        }
    }
    out
}

/// `text` with every stamp a conversion writes removed: a calendar value and a time
/// of day.
///
/// A `DATE` or `TIME` field has no text of its own: Word, LibreOffice and Docling
/// each put the day *their* run happened — and, for a `TIME` field, the moment — into
/// it when the document is written, so a legacy `.doc` read through the bridge holds
/// today's date and now's time while a reference made from the same file holds the day
/// and the minute its own conversion ran. Neither reading holds what the file stores,
/// and the two never agree — which would make the character share of that document a
/// reading of the calendar and the clock, and have the ratchet refuse a reading that
/// lost nothing the next morning, or across a minute
/// (`test-data/stamp_fields.doc` is the fixture that writes both).
///
/// So a stamp is not counted on either side. What is left out is the *value*, not the
/// fact that something is there: the item still holds its date for the rows, so a
/// reading that lost one is still a row that differs or a row only the reference has,
/// and both of those are ratcheted on their own. Only the digits of the stamp stop
/// feeding this share.
///
/// A calendar value is `a/b/c`, `a-b-c` or `a.b.c` with both separators the same,
/// one of the outer groups a four-digit year, and the middle group a month or a day
/// (`10/12/2026`, `4-26-2006`, `2026.10.12`). A two-digit year is left alone on
/// purpose: `1.2.3` is a version as often as a date, and a stamp is what the fields
/// write with a full year.
///
/// A time of day is `h:mm:ss` or `hh:mm:ss` — three groups separated by colons, hours
/// 0–23 and minutes and seconds 0–59, with nothing numeric glued on either side
/// (`18:06:14`, `9:41:07`). The seconds group is what makes it a stamp: a field writes
/// the format its author chose, and `test-data/stamp_fields.doc` writes seconds, while
/// `3:16` and `10:25` are a verse, a score or a ratio as often as a time.
fn without_calendar_values(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut index = 0;
    while index < characters.len() {
        match calendar_value(&characters, index).or_else(|| time_of_day(&characters, index)) {
            Some(end) => index = end,
            None => {
                out.push(characters[index]);
                index += 1;
            }
        }
    }
    out
}

/// Where the calendar value that starts at `start` ends, or `None` when what starts
/// there is not one ([`without_calendar_values`] for the shape).
///
/// A run is only a value if nothing numeric precedes or follows it, so the tail of a
/// longer number is never taken for a date.
fn calendar_value(characters: &[char], start: usize) -> Option<usize> {
    let digit = |index: usize| characters.get(index).is_some_and(char::is_ascii_digit);
    let separator = |index: usize| matches!(characters.get(index), Some('/' | '-' | '.'));
    if start > 0 && digit(start - 1) {
        return None;
    }
    let group = |index: usize| {
        let mut end = index;
        while digit(end) {
            end += 1;
        }
        (index..end, end)
    };
    let (first, after_first) = group(start);
    if first.is_empty() || first.len() > 4 || !separator(after_first) {
        return None;
    }
    let (second, after_second) = group(after_first + 1);
    if second.is_empty()
        || second.len() > 2
        || characters.get(after_first) != characters.get(after_second)
        || !separator(after_second)
    {
        return None;
    }
    let (third, end) = group(after_second + 1);
    if third.is_empty() || third.len() > 4 || digit(end) {
        return None;
    }
    // One of the outer groups is the year. Without one, `1.2.3` and `10/12/26` would
    // be eaten as dates, and neither is a stamp a field writes.
    if first.len() != 4 && third.len() != 4 {
        return None;
    }
    Some(end)
}

/// Where the time of day that starts at `start` ends, or `None` when what starts there
/// is not one ([`without_calendar_values`] for the shape).
///
/// Three colon-separated groups of one or two digits, in range, so `10:25` — a time of
/// day, but also a verse or a ratio — and `25:00:00` stay text, and the minutes and
/// seconds of a longer number are never taken for a clock.
fn time_of_day(characters: &[char], start: usize) -> Option<usize> {
    let digit = |index: usize| characters.get(index).is_some_and(char::is_ascii_digit);
    if start > 0 && digit(start - 1) {
        return None;
    }
    let mut groups = [0u32; 3];
    let mut index = start;
    for (group, value) in groups.iter_mut().enumerate() {
        let first = index;
        while digit(index) {
            *value = *value * 10 + u32::from(characters[index] as u8 - b'0');
            index += 1;
        }
        if index == first || index - first > 2 {
            return None;
        }
        if group < 2 {
            if characters.get(index) != Some(&':') {
                return None;
            }
            index += 1;
        }
    }
    if digit(index) {
        return None;
    }
    let [hours, minutes, seconds] = groups;
    if hours > 23 || minutes > 59 || seconds > 59 {
        return None;
    }
    Some(index)
}

/// What the two documents say about their pages: how many, how big, and whether
/// one of them is missing a page the other has.
fn page_notes(ours: &Value, reference: &Value) -> Vec<String> {
    let mut notes = Vec::new();
    for (page, size) in reference["pages"].as_object().into_iter().flatten() {
        let Some(theirs) = size.get("size") else {
            continue;
        };
        let Some(ours_size) = ours["pages"].get(page).and_then(|page| page.get("size")) else {
            notes.push(format!("page {page} is missing from our output"));
            continue;
        };
        for side in ["width", "height"] {
            let (a, b) = (ours_size[side].as_f64(), theirs[side].as_f64());
            if let (Some(a), Some(b)) = (a, b) {
                if (a - b).abs() > 1.0 {
                    notes.push(format!(
                        "page {page} {side}: ours {a}, reference {b} (more than a point apart)"
                    ));
                }
            }
        }
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A document with the given blocks, in the given order.
    ///
    /// Built the way a real one is written: the arrays hold the items and the
    /// body tree says what order they come in.
    fn document(blocks: &[Value]) -> Value {
        let mut texts = Vec::new();
        let mut tables = Vec::new();
        let mut pictures = Vec::new();
        let mut children = Vec::new();
        for block in blocks {
            let kind = block["kind"].as_str().unwrap_or("text");
            let item = match kind {
                "table" => {
                    let at = tables.len();
                    tables.push(block.clone());
                    format!("#/tables/{at}")
                }
                "picture" => {
                    let at = pictures.len();
                    pictures.push(block.clone());
                    format!("#/pictures/{at}")
                }
                _ => {
                    let at = texts.len();
                    texts.push(block.clone());
                    format!("#/texts/{at}")
                }
            };
            children.push(json!({ "$ref": item }));
        }
        json!({
            "body": { "self_ref": "#/body", "children": children },
            "furniture": { "self_ref": "#/furniture", "children": [] },
            "texts": texts,
            "tables": tables,
            "pictures": pictures,
            "pages": {},
        })
    }

    fn text(label: &str, text: &str) -> Value {
        json!({ "label": label, "text": text, "prov": [{ "page_no": 1, "bbox": { "l": 0.0, "t": 0.0, "r": 1.0, "b": 1.0 } }] })
    }

    fn picture(mime: &str, width: f64, height: f64) -> Value {
        json!({ "kind": "picture", "label": "picture", "image": { "mimetype": mime, "dpi": 144, "size": { "width": width, "height": height } } })
    }

    fn table(rows: &[&[&str]]) -> Value {
        let mut cells = Vec::new();
        for (row, texts) in rows.iter().enumerate() {
            for (column, text) in texts.iter().enumerate() {
                cells.push(json!({
                    "text": text,
                    "start_row_offset_idx": row,
                    "start_col_offset_idx": column,
                }));
            }
        }
        json!({ "kind": "table", "label": "table", "data": { "table_cells": cells } })
    }

    /// The rows of two documents compared, for terseness in the tests below.
    fn rows(ours: &Value, theirs: &Value) -> Vec<Row> {
        compare_documents(ours, theirs).0
    }

    fn summary(ours: &Value, theirs: &Value) -> Summary {
        compare_documents(ours, theirs).1
    }

    /// The placed items grouped by page, for the tests of the per-page drawing.
    fn page_map(ours: &Value, theirs: &Value) -> Vec<PlacedPage> {
        compare_documents(ours, theirs).2
    }

    fn verdicts(rows: &[Row]) -> Vec<Verdict> {
        rows.iter().map(|row| row.verdict).collect()
    }

    /// A note is read at its mark by this project and listed among its items by Docling, so
    /// the same note stands in two different places in the two readings. It is paired by its
    /// words, not by its position (C179): the row keeps the reference's place and says the two
    /// agree about the note's text.
    #[test]
    fn a_note_is_paired_by_its_words_where_it_stands() {
        let ours = document(&[
            text("paragraph", "The body."),
            text("footnote", "The note."),
        ]);
        let theirs = document(&[
            text("footnote", "The note."),
            text("paragraph", "The body."),
        ]);
        let rows = rows(&ours, &theirs);
        // One row holds the note, and both readings are on it: the words paired the two, and
        // the row took the reference's place — the first row — rather than ours (the last).
        let note_rows: Vec<&Row> = rows
            .iter()
            .filter(|row| {
                row.ours
                    .iter()
                    .chain(&row.theirs)
                    .any(|block| block.label == "footnote")
            })
            .collect();
        assert_eq!(note_rows.len(), 1, "{rows:#?}");
        assert_eq!(note_rows[0].verdict, Verdict::Same, "{rows:#?}");
        assert_eq!((note_rows[0].ours.len(), note_rows[0].theirs.len()), (1, 1));
    }

    #[test]
    fn two_readings_of_the_same_document_agree_row_for_row() {
        let ours = document(&[
            text("title", "A study of things"),
            table(&[&["a", "b"], &["c", "d"]]),
            picture("image/png", 271.0, 291.0),
            text("paragraph", "The body of the text."),
        ]);
        let reference = document(&[
            text("title", "A study of things"),
            table(&[&["a", "b"], &["c", "d"]]),
            picture("image/png", 271.0, 291.0),
            text("paragraph", "The body of the text."),
        ]);

        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Same; 4], "{rows:#?}");
        let compared = summary(&ours, &reference);
        assert_eq!(compared.same, 4);
        assert_eq!(compared.differs, 0);
        assert_eq!(compared.text_agreement, 1.0);
        // Every label the two readings share is met with its own label, so there is no
        // label recall or precision to complain about, and the blocks are in order.
        assert!(compared
            .labels
            .iter()
            .all(|score| score.theirs == score.theirs_agreed && score.ours == score.ours_agreed));
        assert_eq!(compared.order.score, 1.0);
        assert!(compared.missing.is_empty());
    }

    #[test]
    fn a_caption_read_as_body_text_is_a_label_recall_and_not_a_row_count() {
        // The shape of the PDF defect: we read the caption's words inside a body block, so
        // the panel has one row that disagrees about the label — and the measurement says
        // which label lost the block. Both the caption and the form's checkbox are
        // *answered* (their words stand inside ours) and neither is agreed: the caption is
        // read as body text, and no checkbox item is written at all.
        let ours = document(&[json!({
            "label": "paragraph",
            "text": "Single Figure 1. A caption spliced into the column text.",
        })]);
        let reference = document(&[
            json!({"label": "caption", "text": "Figure 1. A caption spliced into the column text."}),
            json!({"label": "checkbox_unselected", "text": "Single"}),
        ]);
        let compared = summary(&ours, &reference);
        let score = |label: &str| {
            compared
                .labels
                .iter()
                .find(|score| score.label == label)
                .unwrap_or_else(|| panic!("no {label} among {:#?}", compared.labels))
                .clone()
        };

        let caption = score("caption");
        assert_eq!(
            (
                caption.theirs,
                caption.theirs_answered,
                caption.theirs_agreed
            ),
            (1, 1, 0),
            "{caption:#?}"
        );
        assert_eq!(caption.recall(), Some(0.0));
        let text = score("text");
        assert_eq!(
            (text.ours, text.ours_answered, text.ours_agreed),
            (1, 1, 0),
            "{text:#?}"
        );
        assert_eq!(text.precision(), Some(0.0));
        let checkbox = score("checkbox_unselected");
        assert_eq!(
            (
                checkbox.theirs,
                checkbox.theirs_answered,
                checkbox.theirs_agreed
            ),
            (1, 1, 0),
            "{checkbox:#?}"
        );
        assert_eq!(checkbox.recall(), Some(0.0));
        // Read as something else, not lost: nothing here is a row with no block of ours.
        assert!(compared.missing.is_empty(), "{:#?}", compared.missing);
    }

    #[test]
    fn the_reference_items_no_row_answers_are_counted_by_label_with_a_sample() {
        // Text we really do not have: each item stands on a row with no block of ours, and
        // the group carries the reference's own label and an opening of the first item, so
        // "51 checkboxes" can be read as a census rather than counted by hand.
        let ours = document(&[json!({
            "label": "paragraph",
            "text": "something else entirely",
        })]);
        let reference = document(&[
            json!({"label": "caption", "text": "Figure 9. A drawing nobody read."}),
            json!({"label": "caption", "text": "Figure 10. Another drawing nobody read."}),
            json!({"label": "checkbox_unselected", "text": "Married filing jointly"}),
        ]);
        let compared = summary(&ours, &reference);
        assert_eq!(compared.theirs_only, 3, "{:#?}", compared.rows);
        assert_eq!(
            compared
                .missing
                .iter()
                .map(|group| (group.label.as_str(), group.items))
                .collect::<Vec<_>>(),
            vec![("caption", 2), ("checkbox_unselected", 1)]
        );
        assert!(
            compared.missing[0].samples[0].starts_with("Figure 9."),
            "{:#?}",
            compared.missing[0]
        );
    }

    #[test]
    fn a_reference_item_with_no_letters_is_counted_apart_from_the_text_we_missed() {
        // A place, not prose: Docling writes an empty item beside a picture or a rule, and a
        // census that counted it with the prose would say a reading failed to read nothing.
        // The item still counts — the row is the reference's own — and is named as bare.
        let ours = document(&[json!({
            "label": "paragraph",
            "text": "something else entirely",
        })]);
        let reference = document(&[
            json!({"label": "text", "text": ""}),
            json!({"label": "text", "text": "words nobody read"}),
        ]);
        let compared = summary(&ours, &reference);
        let text = compared
            .missing
            .iter()
            .find(|group| group.label == "text")
            .expect("the body text of the reference is in the census");
        assert_eq!((text.items, text.letterless), (2, 1), "{text:#?}");
    }

    #[test]
    fn the_order_score_sees_two_blocks_both_readings_have_in_the_other_order() {
        // The sequence alignment cannot pair both of two blocks in opposite orders — its
        // pairs do not cross — so the swap arrives as one one-sided row a side, which is
        // not an order measurement. The leftovers are matched by their words for the score:
        // both blocks are held by both readings, and they are in the other order.
        let word = |text: &str| json!({ "label": "paragraph", "text": text });
        let ours = document(&[word("alpha one"), word("beta two"), word("gamma three")]);
        let reference = document(&[word("beta two"), word("alpha one"), word("gamma three")]);
        let compared = summary(&ours, &reference);
        assert!(compared.order.pairs >= 3, "{:#?}", compared.order);
        assert!(compared.order.out_of_order >= 1, "{:#?}", compared.order);
        assert!(compared.order.score < 1.0, "{:#?}", compared.order);

        // The control: the same blocks in the same order are every pair in order, so the
        // score is a share of a count rather than a constant.
        let same = summary(&ours, &ours);
        assert_eq!(same.order.pairs, 3, "{:#?}", same.order);
        assert_eq!(same.order.out_of_order, 0, "{:#?}", same.order);
        assert_eq!(same.order.score, 1.0);
        assert_eq!(same.order.in_order, 3, "{:#?}", same.order);
    }

    #[test]
    fn blocks_come_out_in_the_order_the_body_tree_puts_them() {
        // A table between two paragraphs must stay between them: ordering by
        // array would put every text first and every table last.
        let ours = document(&[
            text("paragraph", "before"),
            table(&[&["x"]]),
            text("paragraph", "after"),
        ]);
        let blocks = blocks(&ours);
        assert_eq!(
            blocks.iter().map(|b| b.kind).collect::<Vec<_>>(),
            vec![Kind::Text, Kind::Table, Kind::Text]
        );
        assert_eq!(blocks[1].text, "x");
    }

    #[test]
    fn a_table_the_reference_tree_leaves_out_pairs_with_its_grid() {
        // Docling publishes `calibre_demo`'s six grids and its body tree names none of
        // them, so they are appended after every paragraph of the reference and the
        // alignment, which may not cross, never reaches the table read in place. The
        // same words are the same table whatever order the tree put it in.
        let ours = blocks(&document(&[
            table(&[&["a", "b"], &["c", "d"]]),
            text("paragraph", "end"),
        ]));
        let theirs = blocks(&document(&[
            text("text", "end"),
            table(&[&["a", "b"], &["c", "d"]]),
        ]));
        let rows = vec![row_for(&ours[..1], &[]), row_for(&[], &theirs[1..2])];
        let paired = pair_identical_tables(rows);
        assert_eq!(paired.len(), 1, "{paired:#?}");
        assert_eq!(paired[0].verdict, Verdict::Same, "{paired:#?}");
    }

    #[test]
    fn two_different_tables_left_alone_stay_one_row_each() {
        let ours = blocks(&document(&[table(&[&["a", "b"]])]));
        let theirs = blocks(&document(&[table(&[&["a", "c"]])]));
        let rows = vec![row_for(&ours[..1], &[]), row_for(&[], &theirs[..1])];
        let paired = pair_identical_tables(rows);
        assert_eq!(paired.len(), 2, "{paired:#?}");
    }

    #[test]
    fn a_group_is_walked_where_it_stands() {
        // Docling encloses a picture area in a group, so its children belong
        // between the paragraphs that surround it rather than after every
        // paragraph of the document. The inner group is there to prove the walk
        // descends as far as the tree does.
        let ours = json!({
            "body": { "children": [
                { "$ref": "#/texts/0" },
                { "$ref": "#/groups/0" },
                { "$ref": "#/texts/1" },
            ] },
            "furniture": { "children": [] },
            "groups": [
                { "label": "picture_area", "children": [
                    { "$ref": "#/texts/2" },
                    { "$ref": "#/pictures/0" },
                    { "$ref": "#/groups/1" },
                ] },
                { "label": "inline", "children": [ { "$ref": "#/texts/3" } ] },
            ],
            "texts": [
                text("paragraph", "before"),
                text("paragraph", "after"),
                text("caption", "the caption"),
                text("paragraph", "nested"),
            ],
            "tables": [],
            "pictures": [picture("image/png", 10.0, 10.0)],
            "pages": {},
        });

        let texts: Vec<String> = blocks(&ours).into_iter().map(|block| block.text).collect();
        assert_eq!(
            texts,
            vec![
                "before",
                "the caption",
                "image/png 10x10 @144dpi",
                "nested",
                "after",
            ]
        );
    }

    #[test]
    fn a_block_the_tree_never_mentions_is_still_compared() {
        let mut ours = document(&[text("paragraph", "first")]);
        ours["texts"]
            .as_array_mut()
            .unwrap()
            .push(text("paragraph", "orphan"));
        let reference = document(&[text("paragraph", "first")]);

        let blocks = blocks(&ours);
        assert_eq!(blocks.len(), 2, "the orphan was dropped: {blocks:#?}");
        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Same, Verdict::OursOnly]);
    }

    #[test]
    fn a_reworded_block_is_one_row_not_a_shift() {
        // The failure this guards: one changed paragraph dragging every later
        // row out of line, which reads as a document-wide difference.
        let ours = document(&[
            text("paragraph", "The quick brown fox jumps over the lazy dog."),
            text("paragraph", "Second paragraph of the document."),
            text("paragraph", "Third paragraph of the document."),
        ]);
        let reference = document(&[
            text("paragraph", "The quick brown fox jumps over the lazy cat."),
            text("paragraph", "Second paragraph of the document."),
            text("paragraph", "Third paragraph of the document."),
        ]);

        let rows = rows(&ours, &reference);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::Differs, Verdict::Same, Verdict::Same],
            "{rows:#?}"
        );
        assert_eq!(rows[0].note.as_deref(), Some("text differs"));
    }

    #[test]
    fn a_paragraph_that_was_added_or_lost_is_shown_alone() {
        let ours = document(&[
            text("paragraph", "One."),
            text("paragraph", "Two, which the reference does not have."),
            text("paragraph", "Three."),
        ]);
        let reference = document(&[
            text("paragraph", "One."),
            text("paragraph", "Three."),
            text("paragraph", "Four, which we do not have."),
        ]);

        let rows = rows(&ours, &reference);
        assert_eq!(
            verdicts(&rows),
            vec![
                Verdict::Same,
                Verdict::OursOnly,
                Verdict::Same,
                Verdict::TheirsOnly
            ],
            "{rows:#?}"
        );
        assert!(rows[1].theirs.is_empty());
        assert!(rows[1].note.as_deref().unwrap().contains("only ours"));
        assert!(rows[3].ours.is_empty());
    }

    #[test]
    fn ordinary_body_text_is_not_reported_as_a_labelling_difference() {
        // Docling says `text`, we say `paragraph`: the same thing under two
        // names, and a panel full of that would hide everything else.
        let ours = document(&[text("paragraph", "The body of the text.")]);
        for label in ["text", "code", "reference", "paragraph"] {
            let reference = document(&[text(label, "The body of the text.")]);
            let rows = rows(&ours, &reference);
            assert_eq!(
                rows[0].verdict,
                Verdict::Same,
                "{label} was called a difference"
            );
            assert_eq!(rows[0].note, None);
        }
        // A heading against body text is a difference, and still paired.
        let reference = document(&[text("section_header", "The body of the text.")]);
        let rows = rows(&ours, &reference);
        assert_eq!(rows[0].verdict, Verdict::Differs);
        assert_eq!(
            rows[0].note.as_deref(),
            Some("label: paragraph vs section_header")
        );
    }

    /// A paragraph of ours that the reference read as a run of lines: the same
    /// words, cut in a different place.
    fn one_block_against_a_run_of_items() -> (Value, Value) {
        let ours = document(&[text(
            "paragraph",
            "The encoder is composed of a stack of six identical layers.",
        )]);
        let reference = document(&[
            text("text", "The encoder is composed of a stack"),
            text("text", "of six identical layers."),
        ]);
        (ours, reference)
    }

    #[test]
    fn the_reference_cutting_our_block_into_lines_is_one_row_not_two() {
        // The case this rule exists for: Docling writes an item per line, we join
        // a paragraph's lines into one block. Without it both items are rows
        // "only the reference has", which says missing about words we hold in full.
        let (ours, reference) = one_block_against_a_run_of_items();
        let rows = rows(&ours, &reference);

        assert_eq!(rows.len(), 1, "{rows:#?}");
        assert_eq!(rows[0].verdict, Verdict::Contained);
        assert_eq!(rows[0].ours.len(), 1, "our side is the one block");
        assert_eq!(
            rows[0].theirs.len(),
            2,
            "the reference's whole run is kept on the row: {rows:#?}"
        );
        assert!(rows[0].theirs[0].text.starts_with("The encoder"));
        assert!(rows[0].theirs[1].text.starts_with("of six"));
        assert_eq!(
            rows[0].note.as_deref(),
            Some("2 of the reference's items are wholly inside ours")
        );

        let compared = summary(&ours, &reference);
        assert_eq!(compared.contained, 1);
        assert_eq!(compared.theirs_only, 0, "no item of the run is one-sided");
        assert_eq!(compared.rows, 1, "the tally must add up to the rows sent");
        assert_eq!(compared.text_agreement, 1.0);
    }

    #[test]
    fn one_item_of_the_reference_inside_ours_is_a_containment_not_a_wording_difference() {
        // The same rule at its smallest: one item of the reference wholly inside
        // one block of ours is a difference about where an item ends, not a
        // "text differs" about the words.
        let ours = document(&[text(
            "paragraph",
            "The quick brown fox jumps over the lazy dog.",
        )]);
        let reference = document(&[text("text", "quick brown fox jumps")]);

        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Contained], "{rows:#?}");
        assert_eq!(
            rows[0].note.as_deref(),
            Some("the reference's item is wholly inside ours")
        );
        let compared = summary(&ours, &reference);
        assert_eq!(compared.contained, 1);
        assert_eq!(compared.theirs_only, 0);
        assert_eq!(compared.differs, 0, "the words are all there");
    }

    #[test]
    fn sharing_the_words_in_another_order_is_not_being_inside() {
        // Every word of the reference's item is ours, in a different order: two
        // readings, not one reading cut up. Calling this contained would hide a
        // real difference behind a shared vocabulary.
        let ours = document(&[text("paragraph", "the cat sat on the mat")]);
        let reference = document(&[text("text", "the mat sat on the cat")]);

        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Differs], "{rows:#?}");
        assert_eq!(rows[0].note.as_deref(), Some("text differs"));
        assert_eq!(summary(&ours, &reference).contained, 0);
    }

    #[test]
    fn an_item_the_reference_kept_apart_is_folded_onto_the_block_that_holds_it() {
        // The alignment can take a run of items inside one of our blocks only while
        // they stand together, and here the reference puts an item we do not hold
        // between two we do. Those two sets of words are still ours: both are taken
        // onto the block's row rather than shown as text we are missing.
        let ours = document(&[text(
            "paragraph",
            "Field 12 Direct deposit? See instructions. Routing number 45",
        )]);
        let reference = document(&[
            text("text", "Direct deposit?"),
            text("text", "Amount withheld"),
            text("text", "See instructions."),
        ]);

        let rows = rows(&ours, &reference);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::TheirsOnly, Verdict::Contained],
            "{rows:#?}"
        );
        assert!(rows[0].theirs[0].text.contains("Amount withheld"));
        assert_eq!(rows[1].theirs.len(), 2, "{rows:#?}");
        assert_eq!(
            rows[1].note.as_deref(),
            Some("2 of the reference's items are wholly inside ours")
        );

        let compared = summary(&ours, &reference);
        assert_eq!(compared.contained, 1);
        assert_eq!(
            compared.theirs_only, 1,
            "the item we really do not hold stays one-sided"
        );
        assert_eq!(compared.ours_only, 0);
        assert_eq!(compared.rows, 2);
    }

    #[test]
    fn a_cells_sentences_the_reference_lists_separately_are_inside_our_table() {
        // `nested_table.docx`: our reading writes the outer table with each cell's words
        // on its own line, and Docling writes that table *and* an item for each paragraph
        // in the cell — the sentences around the nested table it holds. By content alone
        // those items are text only the reference has; by the cell they lie in, they are
        // words we read.
        let ours = document(&[table(&[
            &["Phase", "Detail"],
            &[
                "Review",
                "The checklist below is a table inside this cell. Those steps are this cell's content too.",
            ],
        ])]);
        let mut first = text("text", "The checklist below is a table inside this cell.");
        first["self_ref"] = json!("#/texts/0");
        let mut second = text("text", "Those steps are this cell's content too.");
        second["self_ref"] = json!("#/texts/1");
        let mut reference = document(&[
            first,
            second,
            table(&[
                &["Phase", "Detail"],
                &[
                    "Review",
                    "The checklist below is a table inside this cell. Those steps are this cell's content too.",
                ],
            ]),
        ]);
        // The shape Docling writes: the cell is a *rich* cell naming the group its
        // paragraphs stand in, which is why the character share counts those words once.
        reference["groups"] = json!([{
            "self_ref": "#/groups/0",
            "children": [{ "$ref": "#/texts/0" }, { "$ref": "#/texts/1" }],
        }]);
        reference["tables"][0]["data"]["table_cells"][3]["ref"] = json!({ "$ref": "#/groups/0" });

        let found = rows(&ours, &reference);
        assert_eq!(verdicts(&found), vec![Verdict::Contained], "{found:#?}");
        assert_eq!(found[0].kind, Kind::Table, "the row is the table's");
        assert_eq!(
            found[0].theirs.len(),
            3,
            "the table and both items: {found:#?}"
        );
        assert_eq!(
            found[0].note.as_deref(),
            Some("2 of the reference's items are wholly inside ours")
        );

        let compared = summary(&ours, &reference);
        assert_eq!(compared.contained, 1);
        assert_eq!(compared.theirs_only, 0, "the cell's sentences are ours");
        assert_eq!(compared.rows, 1);
        assert_eq!(compared.text_agreement, 1.0);

        // A sentence the cell does not hold is still text we did not read: a table holds
        // what its cells say, not whatever stands near it.
        let reference = document(&[
            text("text", "The checklist below is a table inside this cell."),
            text("text", "A sentence the cell never held."),
            table(&[
                &["Phase", "Detail"],
                &[
                    "Review",
                    "The checklist below is a table inside this cell. Those steps are this cell's content too.",
                ],
            ]),
        ]);
        let found = rows(&ours, &reference);
        assert_eq!(
            verdicts(&found),
            vec![Verdict::TheirsOnly, Verdict::Contained],
            "{found:#?}"
        );
        assert!(found[0].theirs[0].text.contains("never held"));
        assert_eq!(
            found[1].note.as_deref(),
            Some("the reference's item is wholly inside ours")
        );
        let compared = summary(&ours, &reference);
        assert_eq!(compared.contained, 1);
        assert_eq!(compared.theirs_only, 1);
    }

    #[test]
    fn a_row_the_readings_agreed_on_gains_the_items_inside_our_block() {
        // Both readings have this line, and the reference also has a piece of it as an
        // item of its own. The row is a containment, and the piece is on it rather
        // than standing alone as text we are missing.
        let ours = document(&[text(
            "paragraph",
            "The board recommends a final dividend of 12p per share.",
        )]);
        let reference = document(&[
            text(
                "text",
                "The board recommends a final dividend of 12p per share.",
            ),
            text("text", "a final dividend of 12p"),
        ]);

        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Contained], "{rows:#?}");
        assert_eq!(rows[0].theirs.len(), 2);
        assert_eq!(
            rows[0].note.as_deref(),
            Some("the reference's item is wholly inside ours")
        );

        let compared = summary(&ours, &reference);
        assert_eq!(compared.contained, 1);
        assert_eq!(compared.same, 0, "the row is about where the items end now");
        assert_eq!(compared.theirs_only, 0);
        assert_eq!(compared.rows, 1);
    }

    #[test]
    fn a_wording_difference_is_not_hidden_by_the_fold() {
        // Our line and the reference's item disagree about the words — 12 against 13 —
        // and the reference also has an item inside ours. Taking that item onto the
        // row must not turn the wording difference into a containment.
        let ours = document(&[text("paragraph", "Average flow was 12 units today")]);
        let reference = document(&[
            text("text", "Average flow was 13 units today"),
            text("text", "flow was"),
        ]);

        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Differs], "{rows:#?}");
        let note = rows[0].note.as_deref().unwrap_or_default();
        assert!(note.contains("text differs"), "{note}");
        assert!(note.contains("wholly inside ours"), "{note}");
        assert_eq!(rows[0].theirs.len(), 2);

        let compared = summary(&ours, &reference);
        assert_eq!(compared.contained, 0, "the words still differ");
        assert_eq!(compared.differs, 1);
        assert_eq!(compared.theirs_only, 0);
    }

    #[test]
    fn a_label_our_reading_spaced_out_letter_by_letter_is_still_ours() {
        // Our reading of a form's field labels comes out letter by letter where the
        // reference writes the words (the IRS form in the corpus does exactly this).
        // The reference's item is still a run of our words — the boundaries are
        // words of ours one character wide — and it is a row of the panel rather
        // than text reported missing.
        let ours = document(&[text(
            "paragraph",
            "35a Direct deposit?S e e  i n s t r u c t i o n s .b Routing number",
        )]);
        let reference = document(&[
            text("text", "Direct deposit?"),
            text("text", "See instructions."),
        ]);

        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Contained], "{rows:#?}");
        assert_eq!(rows[0].theirs.len(), 2, "the whole run is on the row");
        assert_eq!(summary(&ours, &reference).theirs_only, 0);
    }

    #[test]
    fn a_reference_item_that_is_a_piece_of_one_of_our_words_is_not_contained() {
        // Containment is word for word: a character test would call the
        // reference's `3` part of our `1937` and show a shared digit as one
        // reading cut up.
        let ours = document(&[text("paragraph", "Form 1937, filed twice in 1937.")]);
        let reference = document(&[text("text", "3")]);

        let rows = rows(&ours, &reference);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::OursOnly, Verdict::TheirsOnly],
            "{rows:#?}"
        );
        assert_eq!(summary(&ours, &reference).contained, 0);
    }

    #[test]
    fn an_empty_item_of_the_reference_is_not_inside_anything() {
        // Docling writes an item with no characters in it where it read a picture
        // area. It carries nothing to be contained by, and it is shown as the
        // reference's own reading rather than folded into a block of ours.
        let ours = document(&[text("paragraph", "A caption.")]);
        let reference = document(&[text("text", "")]);

        assert_eq!(
            verdicts(&rows(&ours, &reference)),
            vec![Verdict::OursOnly, Verdict::TheirsOnly]
        );
        assert_eq!(summary(&ours, &reference).contained, 0);
    }

    #[test]
    fn a_run_inside_ours_keeps_a_label_the_readings_disagree_about() {
        // We read a heading as the head of a paragraph, so the reference's two
        // items both lie inside our block. The row is about where those items
        // end — but the label is a finding of its own, and a run must not swallow
        // it (the golden suite's label budgets are exactly this).
        let ours = document(&[text(
            "paragraph",
            "3.1 Encoder Stacks and the layers below them",
        )]);
        let reference = document(&[
            text("section_header", "3.1 Encoder Stacks"),
            text("text", "and the layers below them"),
        ]);

        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Differs], "{rows:#?}");
        let note = rows[0].note.as_deref().unwrap_or_default();
        assert!(note.contains("wholly inside ours"), "{note}");
        assert!(
            note.contains("label: paragraph vs section_header"),
            "{note}"
        );
        assert_eq!(rows[0].theirs.len(), 2);
    }

    #[test]
    fn a_mislabelled_block_aligns_and_says_what_disagrees() {
        // The interesting case for this mode: Docling calls it a heading, we
        // call it body text. The words are the same, so the row must pair —
        // showing it as two one-sided rows would hide the disagreement.
        let ours = document(&[text("paragraph", "3.1 Encoder and Decoder Stacks")]);
        let reference = document(&[text("section_header", "3.1 Encoder and Decoder Stacks")]);

        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Differs]);
        assert_eq!(
            rows[0].note.as_deref(),
            Some("label: paragraph vs section_header")
        );
        assert_eq!(rows[0].ours[0].label, "paragraph");
    }

    #[test]
    fn an_equation_is_a_notation_row_not_a_defect() {
        // Docling writes `\sum_{}^{2}x`; we linearise the same equation to
        // `∑^2 x`. Both found the equation, so the row is paired and marked.
        let ours = document(&[text("paragraph", "Around it:"), text("formula", "∑^2 x")]);
        let reference = document(&[
            text("paragraph", "Around it:"),
            text("formula", "\\sum_{}^{2}x"),
        ]);

        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Same, Verdict::Notation]);
        let compared = summary(&ours, &reference);
        assert_eq!(compared.notation, 1);
        assert_eq!(compared.differs, 0);
        assert_eq!(
            compared.text_agreement, 1.0,
            "equation notation must not count against the agreement"
        );
    }

    /// A block placed on a page: the same item, with the box its producer
    /// published for it, in the frame that producer measures in.
    fn at(mut item: Value, page: i64, bbox: [f64; 4], origin: &str) -> Value {
        item["prov"] = json!([{
            "page_no": page,
            "bbox": {
                "l": bbox[0],
                "t": bbox[1],
                "r": bbox[2],
                "b": bbox[3],
                "coord_origin": origin,
            },
        }]);
        item
    }

    /// A page size on a document: what turns a bottom-left box around, and so
    /// what a producer has to publish for its boxes to be comparable at all.
    fn sized(document: Value, width: f64, height: f64) -> Value {
        pages(document, &[(1, width, height)])
    }

    /// The page sizes of a document, as `(page, width, height)`.
    fn pages(mut document: Value, sizes: &[(i64, f64, f64)]) -> Value {
        let mut map = serde_json::Map::new();
        for (page, width, height) in sizes {
            map.insert(
                page.to_string(),
                json!({ "size": { "width": width, "height": height } }),
            );
        }
        document["pages"] = Value::Object(map);
        document
    }

    /// The page is 600 x 800, so a box 200 points below the top is 600 above
    /// the bottom. `top` is the box as we publish it (top-left); this is the
    /// same box as Docling publishes it.
    fn page_box(top: [f64; 4]) -> [f64; 4] {
        [top[0], 800.0 - top[1], top[2], 800.0 - top[3]]
    }

    /// A picture and the paragraph that belongs to it, in opposite orders in
    /// the two readings, with the boxes both producers published for them.
    fn two_readings_in_opposite_order() -> (Value, Value) {
        let caption = [50.0, 40.0, 300.0, 60.0];
        let drawing = [50.0, 200.0, 250.0, 320.0];
        let ours = sized(
            document(&[
                at(picture("image/png", 200.0, 120.0), 1, drawing, "TOPLEFT"),
                at(
                    text("paragraph", "The figure above."),
                    1,
                    caption,
                    "TOPLEFT",
                ),
            ]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    text("text", "The figure above."),
                    1,
                    page_box(caption),
                    "BOTTOMLEFT",
                ),
                at(
                    picture("image/png", 200.0, 120.0),
                    1,
                    page_box(drawing),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );
        (ours, theirs)
    }

    #[test]
    fn a_block_the_readings_ordered_differently_is_one_row_not_two() {
        // The case this rule exists for: a picture the reference puts after the
        // paragraph we put it before. Content cannot pair the two — pairing both
        // pictures *and* both paragraphs would make the pairs cross — so the two
        // one-sided picture rows are joined by the boxes the producers published.
        let (ours, theirs) = two_readings_in_opposite_order();
        let rows = rows(&ours, &theirs);

        assert_eq!(rows.len(), 2, "the join must not add a row: {rows:#?}");
        assert_eq!(verdicts(&rows), vec![Verdict::Same, Verdict::Same]);
        assert_eq!(rows[0].kind, Kind::Picture);
        assert_eq!(rows[1].kind, Kind::Text);

        let compared = summary(&ours, &theirs);
        assert_eq!(compared.paired_by_position, 1, "{compared:#?}");
        assert_eq!(compared.ours_only, 0, "no row is one-sided any more");
        assert_eq!(compared.theirs_only, 0);
        assert_eq!(compared.rows, 2);

        // A pairing content did not decide is never silent.
        let note = rows[0].note.as_deref().unwrap_or_default();
        assert!(note.contains("paired by position"), "{note}");
        assert!(note.contains("page 1"), "{note}");
        assert_eq!(rows[1].note, None, "the paired row says nothing extra");
    }

    #[test]
    fn a_block_the_tree_never_reached_is_ranked_where_its_own_box_stands() {
        // C150: `blocks_with_walked` appends what the tree never reached, so the order
        // score read those blocks as standing after every page. Their boxes are all the
        // document states about them, and `display_ranks` is what puts each one back.
        let first = [50.0, 40.0, 300.0, 60.0];
        let middle = [50.0, 200.0, 300.0, 220.0];
        let last = [50.0, 400.0, 300.0, 420.0];
        let doc = document(&[
            at(text("text", "One."), 1, first, "TOPLEFT"),
            at(text("text", "Two."), 1, last, "TOPLEFT"),
            at(text("text", "Three."), 1, middle, "TOPLEFT"),
        ]);
        let read = blocks(&doc);

        // A document the tree reached whole keeps the tree's own order, even where the
        // boxes would read differently: this is the reading, not the geometry.
        assert_eq!(display_ranks(&read, 3), vec![0, 1, 2]);

        // Reaching only the first two leaves the third unplaced. Its box stands between
        // the two the tree did name, so the score reads it there.
        assert_eq!(display_ranks(&read, 2), vec![0, 2, 1]);

        // A box is not invented: blocks that share one keep the array's order, and a
        // document whose blocks carry none keeps it too.
        let same_box = document(&[
            text("text", "One."),
            text("text", "Two."),
            text("text", "Three."),
        ]);
        assert_eq!(display_ranks(&blocks(&same_box), 2), vec![0, 1, 2]);
        let mut no_box = blocks(&same_box);
        for block in &mut no_box {
            block.place = None;
        }
        assert_eq!(display_ranks(&no_box, 2), vec![0, 1, 2]);
    }

    #[test]
    fn a_tree_that_forgets_a_block_scores_it_where_the_page_put_it() {
        // The reference's tree names the first and last lines and never names the middle
        // one, though it is in the reference's `texts` and carries a box between them.
        // Our reading puts it between them too, so all three pairs agree.
        let (first, middle, last) = (
            [50.0, 40.0, 300.0, 60.0],
            [50.0, 200.0, 300.0, 220.0],
            [50.0, 400.0, 300.0, 420.0],
        );
        let ours = document(&[
            at(text("paragraph", "First line."), 1, first, "TOPLEFT"),
            at(text("paragraph", "Middle line."), 1, middle, "TOPLEFT"),
            at(text("paragraph", "Last line."), 1, last, "TOPLEFT"),
        ]);
        let mut theirs = document(&[
            at(text("text", "First line."), 1, first, "TOPLEFT"),
            at(text("text", "Last line."), 1, last, "TOPLEFT"),
            at(text("text", "Middle line."), 1, middle, "TOPLEFT"),
        ]);
        theirs["body"]["children"] = json!([
            { "$ref": "#/texts/0" },
            { "$ref": "#/texts/1" }
        ]);

        // Read at the end, the forgotten middle line crosses the line after it: 2 of 3.
        // Read where its box stands, nothing crosses.
        let compared = summary(&ours, &theirs);
        assert_eq!(compared.order.pairs, 3, "{compared:#?}");
        assert_eq!(compared.order.out_of_order, 0, "{compared:#?}");
        assert_eq!(compared.order.score, 1.0);
    }

    #[test]
    fn a_joined_row_takes_the_place_of_the_first_of_the_two_it_replaces() {
        // Our order is the one on screen, so the joined row sits where our row
        // was and the paragraphs around it do not move.
        let first = [50.0, 40.0, 300.0, 60.0];
        let drawing = [50.0, 200.0, 250.0, 320.0];
        let last = [50.0, 400.0, 300.0, 420.0];
        let ours = sized(
            document(&[
                at(text("paragraph", "One."), 1, first, "TOPLEFT"),
                at(picture("image/png", 200.0, 120.0), 1, drawing, "TOPLEFT"),
                at(text("paragraph", "Two."), 1, last, "TOPLEFT"),
            ]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(text("text", "One."), 1, page_box(first), "BOTTOMLEFT"),
                at(text("text", "Two."), 1, page_box(last), "BOTTOMLEFT"),
                at(
                    picture("image/png", 200.0, 120.0),
                    1,
                    page_box(drawing),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        let texts: Vec<String> = rows
            .iter()
            .map(|row| {
                row.ours
                    .first()
                    .map_or("-".to_string(), |block| block.text.clone())
            })
            .collect();
        assert_eq!(
            texts,
            vec!["One.", "image/png 200x120 @144dpi", "Two."],
            "{rows:#?}"
        );
        assert_eq!(verdicts(&rows), vec![Verdict::Same; 3]);
        assert_eq!(summary(&ours, &theirs).paired_by_position, 1);
    }

    #[test]
    fn one_block_in_the_same_place_on_another_page_is_not_the_same_block() {
        // The same coordinates, one page later: each reading found *something*
        // here, but not the same thing, and the panel must not join them.
        let caption = [50.0, 40.0, 300.0, 60.0];
        let ours = sized(
            document(&[at(
                text("paragraph", "The figure above."),
                1,
                caption,
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let mut theirs = document(&[at(
            text("text", "Something else entirely"),
            2,
            page_box(caption),
            "BOTTOMLEFT",
        )]);
        theirs["pages"] = json!({
            "1": { "size": { "width": 600.0, "height": 800.0 } },
            "2": { "size": { "width": 600.0, "height": 800.0 } },
        });

        assert_eq!(summary(&ours, &theirs).paired_by_position, 0);
        assert_eq!(
            verdicts(&rows(&ours, &theirs)),
            vec![Verdict::OursOnly, Verdict::TheirsOnly]
        );
    }

    #[test]
    fn boxes_that_barely_touch_do_not_join_two_rows() {
        // A tenth of the smaller box in common is two blocks that happen to be
        // near each other, not one block read twice.
        let ours = sized(
            document(&[at(
                text("paragraph", "A line of text."),
                1,
                [100.0, 300.0, 300.0, 320.0],
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[at(
                text("text", "Quite another line."),
                1,
                page_box([100.0, 318.0, 300.0, 338.0]),
                "BOTTOMLEFT",
            )]),
            600.0,
            800.0,
        );

        assert_eq!(summary(&ours, &theirs).paired_by_position, 0);
        assert_eq!(
            verdicts(&rows(&ours, &theirs)),
            vec![Verdict::OursOnly, Verdict::TheirsOnly]
        );
    }

    #[test]
    fn a_box_without_a_page_size_is_left_to_content() {
        // The reference measured from the bottom-left but published no page
        // size, so its boxes cannot be turned into the shared frame. Comparing
        // them as they stand would compare two different things, so nothing is
        // joined and the picture stays two one-sided rows — which is true.
        let (ours, mut theirs) = two_readings_in_opposite_order();
        theirs["pages"] = json!({});

        let compared = summary(&ours, &theirs);
        assert_eq!(compared.paired_by_position, 0, "{compared:#?}");
        assert_eq!(
            verdicts(&rows(&ours, &theirs)),
            vec![Verdict::OursOnly, Verdict::Same, Verdict::TheirsOnly],
            "the prose was paired by content, the picture was not paired at all"
        );
    }

    #[test]
    fn a_form_line_read_with_its_dotted_leaders_is_one_row_not_five() {
        // The shape `irs_f1040` has, and what this rule is for: a line of the form
        // whose words are ours — the two field numbers and the label — read by the
        // reference as an item per fragment, with the dotted leaders between them as
        // items of their own that carry no letters at all. Two of the fragments are
        // ours word for word, the two leaders have nothing in them to be ours by, and
        // they lie inside the line we read: all four are one row, and none of them is
        // a row saying the reference has text we do not.
        let line = [50.0, 400.0, 550.0, 420.0];
        let ours = sized(
            document(&[at(
                text(
                    "paragraph",
                    "37 38 Estimated tax penalty (see instructions) . . . . . . .38",
                ),
                1,
                line,
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    text("text", "37"),
                    1,
                    page_box([50.0, 400.0, 70.0, 420.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", ". . . . . ."),
                    1,
                    page_box([70.0, 400.0, 400.0, 420.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", ". ."),
                    1,
                    page_box([400.0, 400.0, 410.0, 420.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", "Estimated tax penalty (see instructions)"),
                    1,
                    page_box([410.0, 400.0, 550.0, 420.0]),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(rows.len(), 1, "the whole line is one row: {rows:#?}");
        assert_eq!(rows[0].verdict, Verdict::Contained, "{rows:#?}");
        assert_eq!(rows[0].ours.len(), 1, "our side is the one block");
        assert_eq!(rows[0].theirs.len(), 4, "{rows:#?}");
        assert_eq!(
            rows[0].note.as_deref(),
            Some(
                "2 of the reference's items are wholly inside ours; 2 items with no \
                 letters in them lie in the same place"
            ),
            "the row says which items were taken by their words and which by their place"
        );

        let compared = summary(&ours, &theirs);
        assert_eq!(compared.contained, 1);
        assert_eq!(
            compared.theirs_only, 0,
            "no fragment of the line is one-sided"
        );
        assert_eq!(compared.rows, 1, "the tally must add up to the rows sent");
    }

    #[test]
    fn an_item_with_no_letters_among_our_words_is_taken_but_one_standing_alone_is_not() {
        // Two shapes that look alike and are not. A leader standing *among* fragments
        // of a line we read is part of that line and is taken onto its row. A rule
        // standing alone where we read a caption is not a fragment of anything we read:
        // it is the reference's own reading of that area, and saying what the two
        // readings made of it is the joining by position's job — which pairs them,
        // because they are the same box and nothing else, and says so on the row.
        let line = [50.0, 600.0, 300.0, 620.0];

        // Standing alone: nothing of ours holds its words, so the fold leaves it.
        let theirs = sized(
            document(&[at(
                text("text", ". . . . . ."),
                1,
                page_box(line),
                "BOTTOMLEFT",
            )]),
            600.0,
            800.0,
        );
        let ours = sized(
            document(&[at(text("paragraph", "A caption."), 1, line, "TOPLEFT")]),
            600.0,
            800.0,
        );
        let alone = rows(&ours, &theirs);
        assert_eq!(alone.len(), 1, "{alone:#?}");
        assert_eq!(summary(&ours, &theirs).paired_by_position, 1, "{alone:#?}");
        assert_eq!(alone[0].verdict, Verdict::Contained, "{alone:#?}");
        let note = alone[0].note.clone().unwrap_or_default();
        assert!(
            note.contains("an item with no letters in it lies in the same place")
                && note.contains("paired by position"),
            "the row says what the rule is and that the boxes paired the two: {note}"
        );

        // Among words: the same rule, on a line whose words are ours.
        let ours = sized(
            document(&[at(
                text("paragraph", "A caption. . . . . . more of it"),
                1,
                line,
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    text("text", "A caption."),
                    1,
                    page_box([50.0, 600.0, 200.0, 620.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", ". . . . . ."),
                    1,
                    page_box([200.0, 600.0, 300.0, 620.0]),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );
        let among = rows(&ours, &theirs);
        assert_eq!(among.len(), 1, "{among:#?}");
        assert_eq!(among[0].verdict, Verdict::Contained, "{among:#?}");
        assert_eq!(among[0].theirs.len(), 2, "{among:#?}");
        assert_eq!(
            among[0].note.as_deref(),
            Some(
                "the reference's item is wholly inside ours; an item with no letters in \
                 it lies in the same place"
            )
        );
        let compared = summary(&ours, &theirs);
        assert_eq!(
            compared.theirs_only, 0,
            "the leader is not a line of its own"
        );
        assert_eq!(compared.paired_by_position, 0);
    }

    #[test]
    fn an_item_with_no_letters_somewhere_else_is_placed_not_taken() {
        // The same rule, read a page later: it is not part of the line we read, and
        // taking it would invent an absorption out of two blocks that never met. It is
        // still an item with no letters in it that nothing of ours lies along, so it is
        // **placed** — the row says what Docling wrote and where it is — rather than
        // listed as text we are missing, which for a rule would say we lost words there.
        let line = [50.0, 600.0, 300.0, 620.0];
        let ours = sized(
            document(&[at(text("paragraph", "A caption."), 1, line, "TOPLEFT")]),
            600.0,
            800.0,
        );
        let theirs = pages(
            document(&[at(
                text("text", ". . . . . ."),
                2,
                page_box(line),
                "BOTTOMLEFT",
            )]),
            &[(1, 600.0, 800.0), (2, 600.0, 800.0)],
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::OursOnly, Verdict::Placed],
            "a rule on another page is the reference's own reading, placed where it is"
        );
        // Its own row, not the line's: our caption keeps its row and the rule is
        // answered beside it, with the place and the reason on the note.
        assert!(rows[1].ours.is_empty());
        assert_eq!(rows[1].theirs.len(), 1);
        let note = rows[1].note.clone().unwrap_or_default();
        assert!(note.contains("page 2"), "{note}");
        assert!(note.contains("box"), "{note}");
        assert!(note.contains("no letters"), "{note}");

        let compared = summary(&ours, &theirs);
        assert_eq!(compared.contained, 0);
        assert_eq!(compared.placed, 1, "{compared:#?}");
        assert_eq!(
            compared.theirs_only, 0,
            "a rule with no letters in it is not text we are missing"
        );
        assert_eq!(compared.rows, 2, "the tally must add up to the rows sent");
    }

    #[test]
    fn the_leaders_of_a_form_line_we_did_not_read_are_placed_as_one_row() {
        // The rest of what `irs_f1040`'s panel still showed as "only the reference": a
        // form line our reading produced no block for at all, which Docling read as two
        // runs of dots and the rule under them. None of them is inside our line's block
        // and none stands where a block of ours stands alone, so neither the fold nor the
        // joining by position can answer them — they are placed, and the page and box they
        // name are what says which line of the form they belong to.
        //
        // They are placed as *one* row, though: three items standing on one line of one
        // page are one thing to a reader, and the row names how many it stands for and the
        // extent they cover rather than making the count of rows a property of how finely
        // the other reading cut a line.
        let our_line = [50.0, 600.0, 550.0, 620.0];
        // The line under it, which the reference read as two runs of dots and the rule
        // between them: the same line, cut into items the way Docling cuts a form.
        let their_line = [50.0, 560.0, 550.0, 580.0];
        let left = [their_line[0], their_line[1], 300.0, their_line[3]];
        let right = [300.0, their_line[1], their_line[2], their_line[3]];
        let ours = sized(
            document(&[at(
                text("paragraph", "Estimated tax penalty"),
                1,
                our_line,
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    text("text", "Estimated tax penalty"),
                    1,
                    page_box([50.0, 600.0, 300.0, 620.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", ". . . . . . . "),
                    1,
                    page_box(left),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", ". . . . . ."),
                    1,
                    page_box(right),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", "-"),
                    1,
                    page_box([50.0, 580.0, 550.0, 581.0]),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::Same, Verdict::Placed],
            "the three items of the line are one placed row: {rows:#?}"
        );
        let placed = &rows[1];
        assert!(
            placed.ours.is_empty(),
            "a placed row has no side of ours: {placed:#?}"
        );
        assert_eq!(
            placed.theirs.len(),
            3,
            "the row stands for every item of the line: {placed:#?}"
        );
        let note = placed.note.clone().unwrap_or_default();
        assert!(
            note.starts_with("3 items with no letters in them along one line of page 1, box "),
            "{note}"
        );
        // ...and the extent they cover: from the left-most dot to the right-most, and from
        // the top of the dots down to the rule under them.
        assert!(note.contains("50,560–550,581"), "{note}");
        let placement = placed.placement.expect("a placed row carries its box");
        let near = |one: f64, other: f64| (one - other).abs() < 1e-9;
        assert!(
            near(placement.x, 50.0 / 600.0)
                && near(placement.y, 560.0 / 800.0)
                && near(placement.w, 500.0 / 600.0)
                && near(placement.h, 21.0 / 800.0),
            "the panel draws the extent the row names: {placement:?}"
        );

        let compared = summary(&ours, &theirs);
        assert_eq!(compared.placed, 1, "a placed row is one row: {compared:#?}");
        assert_eq!(
            compared.theirs_only, 0,
            "nothing of the form line is called missing"
        );
        assert_eq!(compared.contained, 0);
        assert_eq!(compared.rows, 2, "the tally must add up to the rows sent");
    }

    #[test]
    fn two_lines_of_a_form_are_placed_apart() {
        // The grouping is per line: items standing on another line of the same page are
        // their own row, with their own extent, even when they are the next thing in the
        // reference's order.
        let first = [50.0, 560.0, 300.0, 580.0];
        let second = [50.0, 520.0, 200.0, 540.0];
        let ours = sized(
            document(&[at(
                text("paragraph", "A line of the form"),
                1,
                [50.0, 600.0, 300.0, 620.0],
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    text("text", ". . . . . ."),
                    1,
                    page_box(first),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", ". . . . . ."),
                    1,
                    page_box(second),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::OursOnly, Verdict::Placed, Verdict::Placed],
            "{rows:#?}"
        );
        assert_eq!(
            rows[1].theirs.len(),
            1,
            "one item on that line: {:#?}",
            rows[1]
        );
        assert_eq!(
            rows[2].theirs.len(),
            1,
            "one item on that line: {:#?}",
            rows[2]
        );
        assert!(
            rows[1]
                .note
                .as_deref()
                .unwrap_or_default()
                .contains("50,560–300,580"),
            "{:#?}",
            rows[1].note
        );
        assert!(
            rows[2]
                .note
                .as_deref()
                .unwrap_or_default()
                .contains("50,520–200,540"),
            "{:#?}",
            rows[2].note
        );
        assert_eq!(summary(&ours, &theirs).placed, 2);
    }

    #[test]
    fn a_block_of_ours_between_two_leaders_does_not_split_them() {
        // Adjacency is the reference's, not the panel's. Docling wrote the two runs of
        // dots next to each other; we read a block of our own on that line, which holds
        // nothing of the reference's and has a row of its own. The two leaders are still
        // one run, one line of the form — and the row's extent covers the block of ours
        // standing between them, which is what the line looks like.
        let left = [50.0, 560.0, 150.0, 580.0];
        let right = [450.0, 560.0, 550.0, 580.0];
        let ours = sized(
            document(&[at(
                text("paragraph", "Our own label"),
                1,
                [220.0, 560.0, 380.0, 580.0],
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(text("text", ". . . . . ."), 1, page_box(left), "BOTTOMLEFT"),
                at(
                    text("text", ". . . . . ."),
                    1,
                    page_box(right),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::OursOnly, Verdict::Placed],
            "{rows:#?}"
        );
        assert_eq!(
            rows[1].theirs.len(),
            2,
            "both leaders are one row: {:#?}",
            rows[1]
        );
        assert!(
            rows[1]
                .note
                .as_deref()
                .unwrap_or_default()
                .contains("50,560–550,580"),
            "{:#?}",
            rows[1].note
        );
        assert_eq!(summary(&ours, &theirs).placed, 1);
    }

    #[test]
    fn an_item_of_the_references_own_between_two_leaders_keeps_them_apart() {
        // The other side of that rule: something the reference *did* write comes between
        // them on the same line — here an item of its own that our reading holds inside
        // our block, so the row between the two leaders is the containment — and they are
        // not a run, because the reference did not write them next to each other.
        let left = [50.0, 560.0, 150.0, 580.0];
        let right = [450.0, 560.0, 550.0, 580.0];
        let ours = sized(
            document(&[at(
                text("paragraph", "Amount withheld 12"),
                1,
                [180.0, 560.0, 400.0, 580.0],
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(text("text", ". . . . . ."), 1, page_box(left), "BOTTOMLEFT"),
                at(
                    text("text", "Amount withheld"),
                    1,
                    page_box([180.0, 560.0, 400.0, 580.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", ". . . . . ."),
                    1,
                    page_box(right),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::Placed, Verdict::Contained, Verdict::Placed],
            "{rows:#?}"
        );
        assert_eq!(rows[0].theirs.len(), 1, "{:#?}", rows[0]);
        assert_eq!(rows[2].theirs.len(), 1, "{:#?}", rows[2]);
        assert_eq!(summary(&ours, &theirs).placed, 2);
    }

    #[test]
    fn a_placed_row_carries_its_box_as_fractions_of_the_page() {
        // The panel *draws* a placement, so what it is sent has to be the box as a share
        // of the page it lies on: the note names the points for a reader, and the drawing
        // needs the shape of the page. Here the page is 600 x 800 and the leader lies from
        // 50,560 to 300,580 of it — an outline of that page, with the box a twelfth of the
        // way in from the left and seven tenths of the way down.
        let leader = [50.0, 560.0, 300.0, 580.0];
        let ours = sized(
            document(&[at(
                text("paragraph", "A caption."),
                1,
                [50.0, 600.0, 300.0, 620.0],
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[at(
                text("text", ". . . . . ."),
                1,
                page_box(leader),
                "BOTTOMLEFT",
            )]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        let placed = rows
            .iter()
            .find(|row| row.verdict == Verdict::Placed)
            .unwrap_or_else(|| panic!("no placed row: {rows:#?}"));
        let placement = placed.placement.expect("a placed row carries its box");
        assert_eq!(placement.page, 1);
        assert_eq!((placement.width, placement.height), (600.0, 800.0));
        assert!((placement.x - 50.0 / 600.0).abs() < 1e-9, "{placement:?}");
        assert!((placement.y - 560.0 / 800.0).abs() < 1e-9, "{placement:?}");
        assert!((placement.w - 250.0 / 600.0).abs() < 1e-9, "{placement:?}");
        assert!((placement.h - 20.0 / 800.0).abs() < 1e-9, "{placement:?}");
        // Inside the page, so the drawing cannot spill out of its outline.
        assert!(placement.x + placement.w <= 1.0, "{placement:?}");
        assert!(placement.y + placement.h <= 1.0, "{placement:?}");
    }

    #[test]
    fn a_placement_with_no_page_size_is_named_but_not_drawn() {
        // A document that states no page sizes still has geometry where its producer
        // wrote top-left boxes, and an item with no letters in it that nothing of ours
        // holds is still *placed* — but there is no outline to draw the box on, so the
        // row carries the note and no drawing rather than a shape invented for it.
        let ours = document(&[at(
            text("paragraph", "A caption."),
            1,
            [50.0, 600.0, 300.0, 620.0],
            "TOPLEFT",
        )]);
        let theirs = document(&[at(
            text("text", ". . . . . ."),
            1,
            [50.0, 560.0, 300.0, 580.0],
            "TOPLEFT",
        )]);

        let rows = rows(&ours, &theirs);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::OursOnly, Verdict::Placed],
            "{rows:#?}"
        );
        assert_eq!(rows[1].placement, None, "nothing to draw the box on");
        assert!(rows[1]
            .note
            .as_deref()
            .unwrap_or_default()
            .contains("page 1, box 50,560–300,580"));
        // ...and the per-page view is the same: a page with no stated size has no
        // outline, so it is not drawn at all rather than given a shape invented for it.
        assert!(
            page_map(&ours, &theirs).is_empty(),
            "a page whose size was never stated is drawn nowhere"
        );
    }

    #[test]
    fn the_placed_items_of_a_page_are_drawn_together() {
        // Two lines of a form on page 1 and one line on page 2. The rows are one per
        // line (see the tests above); the *per-page view* is built from the items, so a
        // page carries its whole leader pattern — and the pages come in order, each with
        // the shape the reference gave it and each box its own item's place.
        let ours = pages(
            document(&[
                at(
                    text("paragraph", "Line one"),
                    1,
                    [50.0, 600.0, 550.0, 620.0],
                    "TOPLEFT",
                ),
                at(
                    text("paragraph", "Line two"),
                    2,
                    [50.0, 600.0, 550.0, 620.0],
                    "TOPLEFT",
                ),
            ]),
            &[(1, 600.0, 800.0), (2, 600.0, 800.0)],
        );
        let theirs = pages(
            document(&[
                at(
                    text("text", "Line one"),
                    1,
                    page_box([50.0, 600.0, 550.0, 620.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", ". . . . . . . "),
                    1,
                    page_box([50.0, 560.0, 300.0, 580.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", ". . . . . ."),
                    1,
                    page_box([300.0, 560.0, 550.0, 580.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", "Line two"),
                    2,
                    page_box([50.0, 600.0, 550.0, 620.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", "-"),
                    2,
                    page_box([50.0, 560.0, 200.0, 580.0]),
                    "BOTTOMLEFT",
                ),
            ]),
            &[(1, 600.0, 800.0), (2, 600.0, 800.0)],
        );

        // The rows still say one line of the form each...
        let compared = summary(&ours, &theirs);
        assert_eq!(compared.placed, 2, "one row per line: {compared:#?}");
        let placed_items: usize = rows(&ours, &theirs)
            .iter()
            .filter(|row| row.verdict == Verdict::Placed)
            .map(|row| row.theirs.len())
            .sum();
        assert_eq!(placed_items, 3, "two items on page 1 and one on page 2");

        // ...and the page view draws every one of those items, on the page it lies on.
        let map = page_map(&ours, &theirs);
        assert_eq!(map.len(), 2, "two pages carry places: {map:#?}");
        assert_eq!(map[0].page, 1, "pages come in order");
        assert_eq!(map[0].boxes.len(), 2, "page 1's two leaders: {:#?}", map[0]);
        assert_eq!(map[1].page, 2);
        assert_eq!(map[1].boxes.len(), 1, "page 2's one: {:#?}", map[1]);
        // The outline is the page's own shape, as the reference stated it...
        assert_eq!((map[0].width, map[0].height), (600.0, 800.0));
        assert_eq!((map[1].width, map[1].height), (600.0, 800.0));
        // ...and a box is *the item's* place, in fractions of that page, kept inside it.
        let first = map[0].boxes[0];
        let near = |one: f64, other: f64| (one - other).abs() < 1e-9;
        assert!(
            near(first.x, 50.0 / 600.0)
                && near(first.y, 560.0 / 800.0)
                && near(first.w, 250.0 / 600.0)
                && near(first.h, 20.0 / 800.0),
            "{first:?}"
        );
        assert!(
            map[1].boxes[0].x + map[1].boxes[0].w <= 1.0,
            "{:#?}",
            map[1]
        );
        // Every placed item is on the map exactly once: the picture is complete.
        let drawn: usize = map.iter().map(|page| page.boxes.len()).sum();
        assert_eq!(drawn, placed_items, "the picture holds every placed item");
    }

    #[test]
    fn an_item_with_letters_and_no_block_of_ours_stays_only_the_reference() {
        // The rule is only ever asked of an item with nothing else to offer. Text the
        // reference read that we did not is text we did not read, however well it stands
        // on its own — that is the finding the row has to keep.
        let line = [50.0, 560.0, 550.0, 580.0];
        let ours = sized(
            document(&[at(
                text("paragraph", "A caption."),
                1,
                [50.0, 600.0, 300.0, 620.0],
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    text("text", "A caption."),
                    1,
                    page_box([50.0, 600.0, 300.0, 620.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", "Line 24 Other taxes"),
                    1,
                    page_box(line),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::Same, Verdict::TheirsOnly],
            "{rows:#?}"
        );
        let compared = summary(&ours, &theirs);
        assert_eq!(compared.placed, 0);
        assert_eq!(compared.theirs_only, 1);
    }

    #[test]
    fn an_item_with_no_letters_and_no_box_is_not_placed() {
        // A flow format publishes no geometry, so there is no place to name and the row
        // stays what it was: this is what keeps every DOCX compared exactly as before.
        let ours = document(&[text("paragraph", "A caption.")]);
        let theirs = document(&[text("text", ". . . . . .")]);

        let rows = rows(&ours, &theirs);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::OursOnly, Verdict::TheirsOnly],
            "{rows:#?}"
        );
        let compared = summary(&ours, &theirs);
        assert_eq!(compared.placed, 0);
        assert_eq!(compared.theirs_only, 1);
    }

    #[test]
    fn the_rows_items_stand_in_the_order_the_reference_wrote_them() {
        // One more thing a form line needs: the alignment pairs the block with the
        // item its words best match, and here that is the field's label at the end of
        // the line — so the field number and the dotted leader standing *before* it are
        // the fold's. The row shows them in the reference's order for all that, not
        // with the label first.
        let line = [50.0, 400.0, 550.0, 420.0];
        let ours = sized(
            document(&[at(
                text(
                    "paragraph",
                    "37 38 Estimated tax penalty (see instructions) . . . . . . .38",
                ),
                1,
                line,
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    text("text", ". . . . . ."),
                    1,
                    page_box([50.0, 400.0, 250.0, 420.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", "37"),
                    1,
                    page_box([250.0, 400.0, 280.0, 420.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", "Estimated tax penalty (see instructions)"),
                    1,
                    page_box([280.0, 400.0, 550.0, 420.0]),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(rows.len(), 1, "{rows:#?}");
        let texts: Vec<&str> = rows[0]
            .theirs
            .iter()
            .map(|block| block.text.as_str())
            .collect();
        assert_eq!(
            texts,
            vec![
                ". . . . . .",
                "37",
                "Estimated tax penalty (see instructions)"
            ],
            "the line's items in the reference's order: {rows:#?}"
        );
        assert_eq!(rows[0].verdict, Verdict::Contained, "{rows:#?}");
        assert_eq!(
            rows[0].note.as_deref(),
            Some(
                "2 of the reference's items are wholly inside ours; an item with no \
                 letters in it lies in the same place"
            )
        );
        assert_eq!(summary(&ours, &theirs).theirs_only, 0);
    }

    #[test]
    fn an_item_with_words_we_do_not_hold_is_not_taken_by_its_box() {
        // Where a block sits is only ever the reason for taking an item that has
        // nothing else to offer. An item with words in it that are not ours is text
        // we did not read, and it keeps its own row however well its box fits inside
        // our block — while the items of ours on either side of it are still taken.
        let line = [50.0, 400.0, 550.0, 420.0];
        let ours = sized(
            document(&[at(
                text(
                    "paragraph",
                    "Field 12 Direct deposit? See instructions. Routing number 45",
                ),
                1,
                line,
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    text("text", "Direct deposit?"),
                    1,
                    page_box([50.0, 400.0, 200.0, 420.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", "Amount withheld"),
                    1,
                    page_box([200.0, 400.0, 350.0, 420.0]),
                    "BOTTOMLEFT",
                ),
                at(
                    text("text", "See instructions."),
                    1,
                    page_box([350.0, 400.0, 550.0, 420.0]),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::TheirsOnly, Verdict::Contained],
            "{rows:#?}"
        );
        assert!(rows[0].theirs[0].text.contains("Amount withheld"));
        assert_eq!(rows[1].theirs.len(), 2, "{rows:#?}");
        assert_eq!(
            rows[1].note.as_deref(),
            Some("2 of the reference's items are wholly inside ours")
        );
        let compared = summary(&ours, &theirs);
        assert_eq!(
            compared.theirs_only, 1,
            "an item we really do not hold stays one-sided"
        );
        assert_eq!(compared.contained, 1);
    }

    #[test]
    fn a_formula_and_a_paragraph_in_the_same_place_are_not_one_thing() {
        // An equation we linearised and a paragraph the reference read in the
        // very same box: joining the two rows would hide that one reading found
        // an equation at all, which is the finding worth seeing.
        let box_at = [50.0, 200.0, 400.0, 240.0];
        let ours = sized(
            document(&[at(text("formula", "x^2 + y^2"), 1, box_at, "TOPLEFT")]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[at(
                text("text", "something written in words"),
                1,
                page_box(box_at),
                "BOTTOMLEFT",
            )]),
            600.0,
            800.0,
        );

        assert_eq!(summary(&ours, &theirs).paired_by_position, 0);
        assert_eq!(
            verdicts(&rows(&ours, &theirs)),
            vec![Verdict::OursOnly, Verdict::TheirsOnly]
        );
    }

    #[test]
    fn two_pictures_on_different_pages_are_not_one_picture() {
        // The floor that pairs "(no image)" with a PNG is for the *same* picture
        // read twice. A drawing of ours on page 1 and a box the reference read
        // on page 2 are two pictures, and calling the row "text differs" would
        // invent a pairing out of two things that never met.
        let box_at = [50.0, 200.0, 250.0, 320.0];
        let ours = sized(
            document(&[at(picture("image/png", 200.0, 120.0), 1, box_at, "TOPLEFT")]),
            600.0,
            800.0,
        );
        let theirs = pages(
            document(&[at(
                json!({ "kind": "picture", "label": "picture" }),
                2,
                page_box(box_at),
                "BOTTOMLEFT",
            )]),
            &[(1, 600.0, 800.0), (2, 600.0, 800.0)],
        );

        assert_eq!(
            verdicts(&rows(&ours, &theirs)),
            vec![Verdict::OursOnly, Verdict::TheirsOnly],
            "a picture on one page and a picture on another are two pictures"
        );
    }

    #[test]
    fn both_readings_swapping_two_pictures_become_one_row_each() {
        // What the corpus actually contains: a picture area of two drawings,
        // listed in one order by Docling and the other by us. Neither reading is
        // wrong, so both drawings pair instead of each being reported missing.
        let first = [50.0, 200.0, 250.0, 320.0];
        let second = [300.0, 200.0, 500.0, 320.0];
        let without = json!({ "kind": "picture", "label": "picture" });
        let ours = sized(
            document(&[
                at(without.clone(), 1, first, "TOPLEFT"),
                at(picture("image/png", 200.0, 120.0), 1, second, "TOPLEFT"),
            ]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    picture("image/png", 200.0, 120.0),
                    1,
                    page_box(second),
                    "BOTTOMLEFT",
                ),
                at(without, 1, page_box(first), "BOTTOMLEFT"),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(verdicts(&rows), vec![Verdict::Same; 2], "{rows:#?}");
        assert!(rows.iter().all(|row| row.kind == Kind::Picture));
        let compared = summary(&ours, &theirs);
        assert_eq!(compared.paired_by_position, 1, "{compared:#?}");
        assert_eq!(compared.rows, 2, "the tally must add up to the rows sent");
    }

    #[test]
    fn two_pictures_the_readings_list_in_opposite_orders_are_paired_by_their_boxes() {
        // Two drawings on one page, each read at its own size, listed the other
        // way round by the reference. The words cannot tell the two pairings
        // apart — each drawing's media type and size is close enough to the
        // other's to link either way — so pairing them by their place in the list
        // reports two pictures at the wrong size, and only the boxes say which
        // drawing is which.
        let left = [50.0, 200.0, 250.0, 320.0];
        let right = [300.0, 200.0, 500.0, 320.0];
        let ours = sized(
            document(&[
                at(picture("image/png", 200.0, 120.0), 1, left, "TOPLEFT"),
                at(picture("image/png", 240.0, 150.0), 1, right, "TOPLEFT"),
            ]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    picture("image/png", 240.0, 150.0),
                    1,
                    page_box(right),
                    "BOTTOMLEFT",
                ),
                at(
                    picture("image/png", 200.0, 120.0),
                    1,
                    page_box(left),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(rows.len(), 2, "{rows:#?}");
        assert_eq!(verdicts(&rows), vec![Verdict::Same; 2], "{rows:#?}");
        for row in &rows {
            // Each row holds the drawing *and* the box the other reading read it
            // in — which is also what makes the two sizes on the row agree.
            assert_eq!(row.ours[0].place, row.theirs[0].place, "{row:#?}");
            assert_eq!(row.ours[0].text, row.theirs[0].text, "{row:#?}");
        }
        let compared = summary(&ours, &theirs);
        assert_eq!(compared.differs, 0, "{compared:#?}");
        assert_eq!(compared.rows, 2, "the tally must add up to the rows sent");
    }

    #[test]
    fn identical_pictures_the_readings_list_in_opposite_orders_agree_row_for_row() {
        // The same drawing twice on one page, listed one way by us and the other
        // way round by the reference. Nothing in the words can tell the two copies
        // apart — same media type, same size — so an alignment that goes by the
        // list pairs each copy with the other's box, and each of those rows then
        // says the two readings put the block in a different place: two
        // differences out of nothing. Where the copies stand is what the pairing
        // has to go on, and going by it leaves two rows that agree.
        let first = [50.0, 200.0, 250.0, 320.0];
        let second = [300.0, 200.0, 500.0, 320.0];
        let ours = sized(
            document(&[
                at(picture("image/png", 200.0, 120.0), 1, first, "TOPLEFT"),
                at(picture("image/png", 200.0, 120.0), 1, second, "TOPLEFT"),
            ]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[
                at(
                    picture("image/png", 200.0, 120.0),
                    1,
                    page_box(second),
                    "BOTTOMLEFT",
                ),
                at(
                    picture("image/png", 200.0, 120.0),
                    1,
                    page_box(first),
                    "BOTTOMLEFT",
                ),
            ]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(rows.len(), 2, "{rows:#?}");
        assert_eq!(verdicts(&rows), vec![Verdict::Same; 2], "{rows:#?}");
        for row in &rows {
            // One pair is the alignment's, taken where the boxes agree; the other
            // is joined afterwards, and says so — but no row claims the two
            // readings put the block somewhere else.
            let note = row.note.as_deref().unwrap_or_default();
            assert!(!note.contains("not in the same place"), "{note}");
            assert_eq!(row.ours[0].place, row.theirs[0].place, "{row:#?}");
        }
        let compared = summary(&ours, &theirs);
        assert_eq!(compared.differs, 0, "{compared:#?}");
        assert_eq!(compared.paired_by_position, 1, "{compared:#?}");
        assert_eq!(compared.rows, 2, "the tally must add up to the rows sent");
    }

    #[test]
    fn a_block_the_readings_put_in_different_places_is_a_difference() {
        // The same words on both sides — but we read them at the foot of the page
        // and Docling at the head of it. Content alone would call that row "same"
        // and say nothing about where it is; the boxes are what make it a
        // difference, and the words are what keep it *one* row rather than two
        // orphans.
        let head = [50.0, 40.0, 300.0, 60.0];
        let foot = [50.0, 700.0, 300.0, 720.0];
        let ours = sized(
            document(&[at(
                text("paragraph", "The figure above."),
                1,
                foot,
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[at(
                text("text", "The figure above."),
                1,
                page_box(head),
                "BOTTOMLEFT",
            )]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(
            rows.len(),
            1,
            "the words agree: one row, not two: {rows:#?}"
        );
        assert_eq!(rows[0].verdict, Verdict::Differs, "{rows:#?}");
        let note = rows[0].note.as_deref().unwrap_or_default();
        assert!(note.contains("not in the same place"), "{note}");
        assert!(note.contains("page 1"), "{note}");
        let compared = summary(&ours, &theirs);
        assert_eq!(
            compared.paired_by_position, 0,
            "the words paired it, not the boxes"
        );
        assert_eq!((compared.ours_only, compared.theirs_only), (0, 0));
    }

    #[test]
    fn a_block_the_readings_put_on_different_pages_is_a_difference() {
        // The same words, and the page each of them sits on is the whole of the
        // disagreement: a block the other reading found a page later is not the
        // same block, and the row names both pages rather than two coordinates.
        let box_at = [50.0, 200.0, 300.0, 220.0];
        let ours = sized(
            document(&[at(
                text("paragraph", "The figure above."),
                1,
                box_at,
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = pages(
            document(&[at(
                text("text", "The figure above."),
                2,
                page_box(box_at),
                "BOTTOMLEFT",
            )]),
            &[(1, 600.0, 800.0), (2, 600.0, 800.0)],
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(rows.len(), 1, "{rows:#?}");
        assert_eq!(rows[0].verdict, Verdict::Differs, "{rows:#?}");
        let note = rows[0].note.as_deref().unwrap_or_default();
        assert!(
            note.contains("not in the same place: page 1 vs page 2"),
            "{note}"
        );
    }

    #[test]
    fn two_items_with_no_box_are_not_in_different_places() {
        // A deck writes a zero box for an item that is nowhere on its slide — a
        // speaker note. Both readings stand the same note at the origin, which is
        // the same absence of a place, not a disagreement about one: the row is
        // about the words, and there is no box to accuse of moving.
        let nowhere = [0.0, 0.0, 0.0, 0.0];
        let ours = sized(
            document(&[at(text("text", "A note."), 1, nowhere, "TOPLEFT")]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[at(text("text", "A note."), 1, nowhere, "TOPLEFT")]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(rows.len(), 1, "{rows:#?}");
        assert_eq!(rows[0].verdict, Verdict::Same, "{rows:#?}");
        assert!(rows[0].note.is_none(), "{rows:#?}");
        assert!(rows[0].ours[0].place.is_none(), "a zero box is no place");
        let compared = summary(&ours, &theirs);
        assert_eq!(compared.placed, 0, "{compared:#?}");
        assert_eq!(compared.differs, 0, "{compared:#?}");
    }

    #[test]
    fn blocks_in_the_same_place_the_words_do_not_link_are_still_joined_by_position() {
        // The bonus is a nudge, not evidence: two blocks that sit in the very same
        // box and share no words are two blocks, and the only thing that may pair
        // them is the joining by position — which says so on the row. It is also
        // what keeps a joined row from being accused of being in the wrong place:
        // the boxes are what paired it.
        let box_at = [50.0, 200.0, 300.0, 220.0];
        let ours = sized(
            document(&[at(
                text("paragraph", "Alpha beta gamma delta."),
                1,
                box_at,
                "TOPLEFT",
            )]),
            600.0,
            800.0,
        );
        let theirs = sized(
            document(&[at(
                text("text", "Nothing alike written here"),
                1,
                page_box(box_at),
                "BOTTOMLEFT",
            )]),
            600.0,
            800.0,
        );

        let rows = rows(&ours, &theirs);
        assert_eq!(rows.len(), 1, "{rows:#?}");
        let note = rows[0].note.as_deref().unwrap_or_default();
        assert_eq!(rows[0].verdict, Verdict::Differs, "{rows:#?}");
        assert!(note.contains("text differs"), "{note}");
        assert!(note.contains("paired by position"), "{note}");
        assert!(!note.contains("not in the same place"), "{note}");
        assert_eq!(summary(&ours, &theirs).paired_by_position, 1);
    }

    #[test]
    fn a_document_without_boxes_is_compared_exactly_as_before() {
        // DOCX, `.doc` and Markdown publish no geometry at all, so nothing can
        // be joined and the rows are the alignment's own. This is the whole
        // golden corpus: it is why the rule above changes nothing there.
        let ours = document(&[
            text("paragraph", "One."),
            at(
                picture("image/png", 10.0, 10.0),
                1,
                [0.0, 0.0, 1.0, 1.0],
                "TOPLEFT",
            ),
        ]);
        let reference = document(&[text("paragraph", "One.")]);

        let compared = summary(&ours, &reference);
        assert_eq!(compared.paired_by_position, 0);
        assert_eq!(
            verdicts(&rows(&ours, &reference)),
            vec![Verdict::Same, Verdict::OursOnly]
        );
    }

    #[test]
    fn an_equation_only_one_side_found_is_a_one_sided_row() {
        // The same sentence, and only we found the equation in it.
        let ours = document(&[text("paragraph", "Which gives:"), text("formula", "x^2")]);
        let reference = document(&[text("paragraph", "Which gives:")]);
        assert_eq!(
            verdicts(&rows(&ours, &reference)),
            vec![Verdict::Same, Verdict::OursOnly],
        );
    }

    #[test]
    fn a_picture_without_an_image_says_so() {
        let ours = document(&[json!({ "kind": "picture", "label": "picture" })]);
        let mut reference = document(&[picture("image/png", 100.0, 50.0)]);
        reference["pages"] = json!({ "1": { "size": { "width": 595.0, "height": 842.0 } } });

        let rows = rows(&ours, &reference);
        assert_eq!(rows[0].ours[0].text, "(no image)");
        assert_eq!(rows[0].theirs[0].text, "image/png 100x50 @144dpi");
        assert_eq!(rows[0].verdict, Verdict::Differs);
    }

    #[test]
    fn a_table_is_read_row_by_row_however_the_cells_are_ordered() {
        let ours = document(&[table(&[&["row one"], &["row two"]])]);
        // The same two rows, with the *cells* in the other order in the array:
        // the row index each cell states is the layout, the array is not.
        let cells_reversed = json!({
            "kind": "table",
            "label": "table",
            "data": { "table_cells": [
                { "text": "row two", "start_row_offset_idx": 1, "start_col_offset_idx": 0 },
                { "text": "row one", "start_row_offset_idx": 0, "start_col_offset_idx": 0 },
            ] }
        });
        let reference = document(&[cells_reversed]);

        let table = &ours["tables"][0];
        assert_eq!(table_text(table), "row one\nrow two");
        assert_eq!(verdicts(&rows(&ours, &reference)), vec![Verdict::Same]);
    }

    #[test]
    fn a_table_grid_keeps_merged_cells_as_spans() {
        let table = json!({ "data": {
            "num_rows": 3,
            "num_cols": 3,
            "table_cells": [
                { "text": "Region", "start_row_offset_idx": 0, "end_row_offset_idx": 1,
                  "start_col_offset_idx": 0, "end_col_offset_idx": 1 },
                { "text": "Revenue", "start_row_offset_idx": 0, "end_row_offset_idx": 1,
                  "start_col_offset_idx": 1, "end_col_offset_idx": 3 },
                { "text": "North South", "start_row_offset_idx": 1, "end_row_offset_idx": 3,
                  "start_col_offset_idx": 0, "end_col_offset_idx": 1 },
                { "text": "42", "start_row_offset_idx": 1, "end_row_offset_idx": 2,
                  "start_col_offset_idx": 1, "end_col_offset_idx": 2 },
                { "text": "7", "start_row_offset_idx": 1, "end_row_offset_idx": 2,
                  "start_col_offset_idx": 2, "end_col_offset_idx": 3 },
                { "text": "18", "start_row_offset_idx": 2, "end_row_offset_idx": 3,
                  "start_col_offset_idx": 1, "end_col_offset_idx": 2 },
                { "text": "3", "start_row_offset_idx": 2, "end_row_offset_idx": 3,
                  "start_col_offset_idx": 2, "end_col_offset_idx": 3 },
            ]
        } });
        let grid = table_grid(&table);
        assert_eq!(grid.rows.len(), 3);
        assert_eq!(grid.columns, 3);
        let revenue = grid.cell(0, 1).expect("the merged header cell");
        assert_eq!(revenue.text, "Revenue");
        assert_eq!(revenue.col_span, 2);
        assert!(
            grid.cell(0, 2).is_none(),
            "the covered slot was still a cell"
        );
        let north = grid.cell(1, 0).expect("the vertically merged cell");
        assert_eq!(north.row_span, 2);
        assert!(
            grid.cell(2, 0).is_none(),
            "the covered slot was still a cell"
        );
    }

    #[test]
    fn an_extra_shape_of_reading_is_counted_one_side_only() {
        let ours = document(&[
            text("paragraph", "Here is the figure:"),
            picture("image/png", 10.0, 10.0),
        ]);
        let reference = document(&[text("paragraph", "Here is the figure:")]);
        let rows = rows(&ours, &reference);
        assert_eq!(verdicts(&rows), vec![Verdict::Same, Verdict::OursOnly]);
        assert_eq!(rows[1].kind, Kind::Picture);
    }

    #[test]
    fn the_agreement_counts_a_repeated_character_twice() {
        // The reference says the word twice, so one copy of it here is half of
        // what the reference has — the multiset rule the golden check uses.
        let ours = document(&[text("paragraph", "abcabc")]);
        let reference = document(&[text("paragraph", "abcabcabcabc")]);
        assert_eq!(summary(&ours, &reference).text_agreement, 0.5);
    }

    #[test]
    fn a_rich_cells_paragraphs_are_counted_once() {
        // What a reading of a table with a table inside a cell comes out as: the
        // cell's text is its two paragraphs joined, and those paragraphs are items
        // of their own inside the cell's group, beside the nested table. Counting
        // the cell's text *and* its paragraphs says the reference holds the words
        // twice, and a reading that holds them once then looks like a loss.
        // Ours: the outer table, whose cell folds its paragraphs into one text,
        // and the nested table as a table of its own under the cell's group.
        let ours = document(&[
            table(&[
                &["Phase", "Detail"],
                &["Review", "Before the table. After the table."],
            ]),
            table(&[&["Draft"]]),
        ]);
        let reference = json!({
            "body": { "self_ref": "#/body", "children": [{ "$ref": "#/tables/0" }] },
            "furniture": { "self_ref": "#/furniture", "children": [] },
            "texts": [
                { "self_ref": "#/texts/0", "label": "text", "text": "Before the table." },
                { "self_ref": "#/texts/1", "label": "text", "text": "After the table." },
            ],
            "tables": [
                { "self_ref": "#/tables/0", "label": "table", "data": { "table_cells": [
                    { "text": "Phase", "start_row_offset_idx": 0, "start_col_offset_idx": 0 },
                    { "text": "Detail", "start_row_offset_idx": 0, "start_col_offset_idx": 1 },
                    { "text": "Review", "start_row_offset_idx": 1, "start_col_offset_idx": 0 },
                    { "text": "Before the table.\nAfter the table.",
                      "start_row_offset_idx": 1, "start_col_offset_idx": 1,
                      "ref": { "$ref": "#/groups/0" } },
                ] } },
                { "self_ref": "#/tables/1", "label": "table", "data": { "table_cells": [
                    { "text": "Draft", "start_row_offset_idx": 0, "start_col_offset_idx": 0 },
                ] } },
            ],
            // The nested table is a child of the cell's group too, and it is *not*
            // taken out of the cell's text: a cell's text is its own paragraphs.
            "groups": [{ "self_ref": "#/groups/0", "children": [
                { "$ref": "#/texts/0" },
                { "$ref": "#/tables/1" },
                { "$ref": "#/texts/1" },
            ] }],
            "pages": {},
        });

        assert_eq!(summary(&ours, &reference).text_agreement, 1.0);
    }

    #[test]
    fn a_rich_cell_keeps_what_its_paragraphs_do_not_say() {
        // A producer can write a cell's text longer than the item it made of the
        // paragraph inside it (`drawing.docx`'s captions are this shape). Only what
        // the paragraph already holds is taken out; the rest is still text the
        // reference has and a reading has to hold.
        let ours = document(&[table(&[&["Moody's rating cut to Aaa"]])]);
        let reference = json!({
            "body": { "self_ref": "#/body", "children": [{ "$ref": "#/tables/0" }] },
            "furniture": { "self_ref": "#/furniture", "children": [] },
            "texts": [{ "self_ref": "#/texts/0", "label": "text", "text": "Moody's rating cut to Aaa" }],
            "tables": [{ "self_ref": "#/tables/0", "label": "table", "data": { "table_cells": [
                { "text": "Moody's rating cut to Aaa today",
                  "start_row_offset_idx": 0, "start_col_offset_idx": 0,
                  "ref": { "$ref": "#/groups/0" } },
            ] } }],
            "groups": [{ "self_ref": "#/groups/0", "children": [{ "$ref": "#/texts/0" }] }],
            "pages": {},
        });

        // The word the cell adds is not in this reading, and it is one loss — not
        // nothing at all, which is what dropping the cell's whole text would say.
        let compared = summary(&ours, &reference);
        assert!(compared.text_agreement < 1.0, "{}", compared.text_agreement);
        assert!(compared.text_agreement > 0.7, "{}", compared.text_agreement);
    }

    #[test]
    fn the_agreement_does_not_move_with_the_calendar() {
        // `FloatingPictures.doc`'s footer, which is a `DATE` field: read through
        // LibreOffice it holds the day that conversion ran, and the reference holds the
        // day Docling's did. Counting the stamp's digits made that document's share a
        // reading of the calendar, and the ratchet refused a reading that lost nothing
        // the next morning. The two footers above are the same words on every day.
        let ours = document(&[text("paragraph", "John Greer\tPage 7\t10/25/2026")]);
        let reference = document(&[text("paragraph", "John Greer\tPage 7\t10/12/2026")]);
        assert_eq!(summary(&ours, &reference).text_agreement, 1.0);

        // The spellings a field writes, and the text that is not one. A two-digit year
        // stays text on purpose: `1.2.3` is a version as often as it is a date.
        assert_eq!(without_calendar_values("10/12/2026"), "");
        assert_eq!(without_calendar_values("4-26-2006"), "");
        assert_eq!(without_calendar_values("2026.10.12"), "");
        assert_eq!(
            without_calendar_values("on 10/12/2026 at 10:25"),
            "on  at 10:25"
        );
        assert_eq!(without_calendar_values("10/12/26"), "10/12/26");
        assert_eq!(without_calendar_values("1.2.3"), "1.2.3");
        assert_eq!(without_calendar_values("12345/6/7890"), "12345/6/7890");
    }

    #[test]
    fn a_time_a_conversion_writes_is_not_counted() {
        // `stamp_fields.doc`'s footer holds a `DATE` field and a `TIME` field, and the
        // bridge writes the moment *it* ran into both. Two footers that differ only in
        // the minute and the second are the same words of the document, so the share
        // must not read the clock any more than it reads the calendar.
        let ours = document(&[text("paragraph", "Printed 10/25/2026 at 18:06:14")]);
        let reference = document(&[text("paragraph", "Printed 10/12/2026 at 09:41:07")]);
        assert_eq!(summary(&ours, &reference).text_agreement, 1.0);

        // The shape a field writes with seconds, and the text that is not one: a verse
        // (`3:16`), a time of day written without seconds, an hour and a minute that
        // are no clock at all.
        assert_eq!(without_calendar_values("18:06:14"), "");
        assert_eq!(without_calendar_values("9:41:07"), "");
        assert_eq!(without_calendar_values("at 18:06:14 sharp"), "at  sharp");
        assert_eq!(without_calendar_values("John 3:16"), "John 3:16");
        assert_eq!(without_calendar_values("at 10:25"), "at 10:25");
        assert_eq!(without_calendar_values("25:00:00"), "25:00:00");
        assert_eq!(without_calendar_values("10:60:00"), "10:60:00");
    }

    #[test]
    fn a_date_a_reading_lost_is_still_a_row_that_differs() {
        // Leaving the *value* out of the character share must not leave the item out of
        // the comparison: a reading whose footer lost its date is not the reference's
        // footer, and the row still says so — which is what the ratchet watches there.
        let ours = document(&[text("paragraph", "John Greer\tPage 7")]);
        let reference = document(&[text("paragraph", "John Greer\tPage 7\t10/12/2026")]);
        assert_ne!(verdicts(&rows(&ours, &reference)), vec![Verdict::Same]);
    }

    #[test]
    fn an_unpaired_dollar_is_literal_text_not_math() {
        // The IRS form prints prices; reading `$15,750` as the start of inline
        // math swallowed the rest of the item and made that side look empty.
        let ours = document(&[text("paragraph", "you want $3 to go to this fund")]);
        let reference = document(&[text("paragraph", "you want $3 to go to this fund")]);
        assert_eq!(summary(&ours, &reference).text_agreement, 1.0);
        assert_eq!(without_inline_math("a $x$ b"), "a  b");
    }

    #[test]
    fn a_page_only_one_side_has_is_noted() {
        let ours = document(&[text("paragraph", "one page")]);
        let mut reference = document(&[text("paragraph", "one page")]);
        reference["pages"] = json!({
            "1": { "size": { "width": 595.0, "height": 842.0 } },
            "2": { "size": { "width": 595.0, "height": 842.0 } },
        });
        let compared = summary(&ours, &reference);
        assert_eq!(compared.pages_ours, 0);
        assert_eq!(compared.pages_theirs, 2);
        assert!(
            compared
                .notes
                .iter()
                .any(|note| note.contains("page 1 is missing")),
            "{:?}",
            compared.notes
        );

        // A page measured differently is worth saying too.
        let mut ours = document(&[text("paragraph", "x")]);
        ours["pages"] = json!({ "1": { "size": { "width": 612.0, "height": 792.0 } } });
        let mut reference = document(&[text("paragraph", "x")]);
        reference["pages"] = json!({ "1": { "size": { "width": 595.0, "height": 842.0 } } });
        let notes = summary(&ours, &reference).notes;
        assert!(
            notes.iter().any(|note| note.contains("page 1 width")),
            "{notes:?}"
        );
    }

    #[test]
    fn a_row_too_long_for_a_panel_is_clipped_visibly() {
        let long = "word ".repeat(200);
        let ours = document(&[text("paragraph", &long)]);
        let reference = document(&[text("paragraph", &long)]);
        let rows = rows(&ours, &reference);
        let shown = &rows[0].ours[0].text;
        assert!(shown.chars().count() <= MAX_TEXT + 1, "{}", shown.len());
        assert!(shown.ends_with('…'), "the clipping was not made visible");
        // The verdict is still about the whole text.
        assert_eq!(rows[0].verdict, Verdict::Same);
    }

    #[test]
    fn a_document_too_large_to_align_is_truncated_and_says_so() {
        let many = |count: usize| {
            document(
                &(0..count)
                    .map(|index| text("paragraph", &format!("block number {index}")))
                    .collect::<Vec<_>>(),
            )
        };
        let ours = many(MAX_BLOCKS + 5);
        let reference = many(MAX_BLOCKS + 5);

        let (rows, summary, _) = compare_documents(&ours, &reference);
        assert_eq!(rows.len(), MAX_ROWS, "the rows sent must be bounded");
        // Five blocks left out of each side.
        assert_eq!(summary.truncated, 10, "{summary:#?}");
        assert!(
            summary
                .notes
                .iter()
                .any(|note| note.contains("compared the first")),
            "{:?}",
            summary.notes
        );
    }

    #[test]
    fn a_different_kind_of_block_is_never_paired() {
        // A table and a paragraph with the same words are not the same thing.
        let ours = document(&[table(&[&["same words"]])]);
        let reference = document(&[text("paragraph", "same words")]);
        let rows = rows(&ours, &reference);
        assert_eq!(
            verdicts(&rows),
            vec![Verdict::OursOnly, Verdict::TheirsOnly],
            "{rows:#?}"
        );
    }

    #[test]
    fn a_reference_is_a_file_or_a_folder_of_them() {
        let dir = scratch("reference-for");
        std::fs::write(dir.join("report.json"), "{}").unwrap();
        std::fs::write(dir.join("notes.txt.json"), "{}").unwrap();
        std::fs::write(dir.join("other.json"), "{}").unwrap();

        // A folder: the document's stem names the reference.
        assert_eq!(
            reference_for(&dir, Path::new("/docs/report.pdf")),
            Some(dir.join("report.json"))
        );
        // A stem that is not there falls back to the whole file name, which is
        // what a colliding output is called.
        assert_eq!(
            reference_for(&dir, Path::new("/docs/notes.txt")),
            Some(dir.join("notes.txt.json"))
        );
        // Neither name: there is nothing to compare, which is not an error.
        assert_eq!(reference_for(&dir, Path::new("/docs/missing.pdf")), None);

        // A file is used as it is, whatever it is called.
        let file = dir.join("other.json");
        assert_eq!(
            reference_for(&file, Path::new("/docs/whatever.pdf")),
            Some(file)
        );
        // A path that is not there at all.
        assert_eq!(
            reference_for(&dir.join("nope"), Path::new("/docs/a.pdf")),
            None
        );
    }

    #[test]
    fn a_reference_that_is_not_readable_is_reported_not_panicked() {
        let dir = scratch("unreadable");
        let ours = dir.join("ours.json");

        let missing = compare_files("doc.pdf", &ours, &dir.join("missing.json"));
        assert!(missing.problem.unwrap().contains("cannot read"));

        std::fs::write(&ours, "{not json}").unwrap();
        let malformed = compare_files("doc.pdf", &ours, &ours);
        assert!(malformed.problem.unwrap().contains("is not Docling JSON"));
        assert_eq!(malformed.rows.len(), 0);
        assert_eq!(malformed.summary.same, 0);
    }

    #[test]
    fn a_whole_comparison_reads_both_files_and_reports_both_paths() {
        let dir = scratch("comparison");
        let ours = dir.join("ours.json");
        let reference = dir.join("theirs.json");
        std::fs::write(&ours, document(&[text("paragraph", "same")]).to_string()).unwrap();
        std::fs::write(
            &reference,
            document(&[text("section_header", "same")]).to_string(),
        )
        .unwrap();

        let compared = compare_files("/docs/doc.pdf", &ours, &reference);
        assert_eq!(compared.problem, None);
        assert_eq!(compared.input, "/docs/doc.pdf");
        assert_eq!(compared.reference, reference.display().to_string());
        assert_eq!(compared.rows.len(), 1);
        assert_eq!(compared.rows[0].verdict, Verdict::Differs);
    }

    /// A report whose placed rows stand for `items` of the reference's items over `lines`
    /// lines of a form, spread as evenly as the count allows.
    ///
    /// Built by hand rather than compared, because the floor reads the rows and nothing
    /// else of the comparison: what it is about is how many of the reference's items are
    /// still answered by a place in the panel.
    fn form_report(input: &str, items: usize, lines: usize) -> Report {
        let rows: Vec<Row> = (0..lines)
            .map(|line| {
                let len = items / lines + usize::from(line < items % lines);
                Row {
                    kind: Kind::Text,
                    verdict: Verdict::Placed,
                    ours: Vec::new(),
                    theirs: (0..len)
                        .map(|_| Block {
                            kind: Kind::Text,
                            label: "text".to_string(),
                            text: ". . . .".to_string(),
                            table: None,
                            page: Some(1),
                            place: None,
                            covered_by_ours: false,
                        })
                        .collect(),
                    note: Some("a line of the form".to_string()),
                    placement: None,
                }
            })
            .collect();
        Report {
            input: input.to_string(),
            reference: "theirs.json".to_string(),
            problem: None,
            summary: Summary::of(&rows),
            placed_pages: Vec::new(),
            floor: None,
            held: None,
            rows,
        }
    }

    /// The numbers a memory would remember for a document: `lines` lines of a form standing
    /// for `items` of the reference, drawn as two pages, which is the shape the rules read.
    /// A per-label score with our side at zero: the ratchet reads the reference's pair, and
    /// the tests here are about that pair.
    fn label(name: &str, theirs: usize, answered: usize, agreed: usize) -> LabelScore {
        LabelScore {
            label: name.to_string(),
            ours: 0,
            ours_answered: 0,
            ours_agreed: 0,
            theirs,
            theirs_answered: answered,
            theirs_agreed: agreed,
        }
    }

    fn remembered(lines: usize, items: usize) -> Numbers {
        Numbers {
            rows: lines,
            same: 0,
            notation: 0,
            differs: 0,
            contained: 0,
            ours_only: 0,
            inside_ours: 0,
            theirs_only: 0,
            placed: lines,
            placed_items: items,
            placed_boxes: items,
            placed_page_pictures: 2,
            joined: 0,
            agreement: 1.0,
            order: 1.0,
            order_pairs: 0,
            pages_ours: 0,
            pages_theirs: 0,
            widgets_ours: 0,
            widgets_theirs: 0,
            formatted_ours: 0,
            formatted_theirs: 0,
            furniture_ours: 0,
            furniture_theirs: 0,
            labels: Vec::new(),
        }
    }

    #[test]
    fn a_row_only_ours_that_lies_inside_a_reference_item_is_counted_apart() {
        // C50's 83 rows: the reference holds the entry whole and we hold a piece of it as a
        // block of our own, so the row is only ours by the boundary and not the words.
        let ours = blocks(&document(&[text(
            "paragraph",
            "the middle of the bibliography entry we read on its own",
        )]));
        let reference = blocks(&document(&[text(
            "text",
            "Author, Title, Venue, 1998. the middle of the bibliography entry we read on its own",
        )]));
        let rows = vec![row_for(&ours, &[]), row_for(&[], &reference)];
        assert_eq!(pieces_of_reference_items(&rows), 1);

        // Words the reference has none of are the other thing, and are not counted here.
        let ours = blocks(&document(&[text(
            "paragraph",
            "a sentence the reference never wrote anywhere in its own reading",
        )]));
        let reference = blocks(&document(&[text("text", "something else entirely")]));
        let rows = vec![row_for(&ours, &[]), row_for(&[], &reference)];
        assert_eq!(pieces_of_reference_items(&rows), 0);
    }

    #[test]
    fn a_label_that_lies_inside_a_reference_item_is_not_a_piece_of_it() {
        // `i3` and `(a)` lie inside almost any item; C50 counted labels of twelve characters
        // or fewer apart from the pieces, and so does this.
        let ours = blocks(&document(&[text("paragraph", "(a)")]));
        let reference = blocks(&document(&[text("text", "Figure 3 (a) and (b) show it")]));
        let rows = vec![row_for(&ours, &[]), row_for(&[], &reference)];
        assert_eq!(pieces_of_reference_items(&rows), 0);
    }

    #[test]
    fn a_refusal_of_rows_only_ours_says_how_many_are_a_piece_of_a_reference_item() {
        // The message C53's precision change is a sibling of: the count is right and does
        // not say what it is made of.
        let was = remembered(1, 1);
        let mut now = remembered(1, 1);
        assert!(now.worse_than(&was).is_empty());

        now.ours_only = 85;
        now.inside_ours = 82;
        let message = now.worse_than(&was);
        assert_eq!(message.len(), 1, "{message:?}");
        assert!(
            message[0].contains(
                "rows only ours 0 → 85, 82 of them a piece of one item of the reference's"
            ),
            "{message:?}"
        );

        now.inside_ours = 0;
        assert_eq!(now.worse_than(&was), vec!["rows only ours 0 → 85"]);
    }

    #[test]
    fn a_reading_order_that_falls_is_a_regression_and_one_that_rises_is_not() {
        // `tracemonkey`'s two readings of the same page set: read column by column the
        // blocks are 84.4% in order and read down the page in rows 95.5%, and every other
        // count in the ratchet can be blind to it — the words are the same either way.
        let mut rows_read = remembered(40, 30);
        rows_read.order = 0.844;
        rows_read.order_pairs = 168;
        let mut columns_read = rows_read.clone();
        columns_read.order = 0.955;
        assert_eq!(columns_read.worse_than(&rows_read), Vec::<String>::new());
        let worse = rows_read.worse_than(&columns_read);
        assert_eq!(worse.len(), 1, "{worse:?}");
        assert!(
            worse[0].starts_with("reading order 95.500% → 84.400% over 168 matched block(s)"),
            "{}",
            worse[0]
        );
        // A document with too few pairs to measure is not held: 0.5 over four pairs is a
        // document of two blocks either way, and its share says nothing about the reading.
        let mut short = remembered(4, 3);
        short.order = 0.5;
        short.order_pairs = ORDER_PAIRS_TO_HOLD - 1;
        let mut shorter = short.clone();
        shorter.order = 0.25;
        assert_eq!(shorter.worse_than(&short), Vec::<String>::new());
    }

    #[test]
    fn a_page_count_that_moves_in_either_direction_is_a_regression() {
        // C98's census: 24 corpus documents publish page counts, and all 24 match the
        // reference's — but no row in the ratchet saw them. Neither direction is the
        // improvement direction, so both are held.
        let mut was = remembered(10, 5);
        was.pages_ours = 3;
        was.pages_theirs = 3;
        assert!(was.clone().worse_than(&was).is_empty());

        // A page the reading stopped publishing is text that left it.
        let mut lost = was.clone();
        lost.pages_ours = 2;
        assert_eq!(
            lost.worse_than(&was),
            vec!["pages read: 3 → 2 (the reference has 3)"]
        );

        // A page it started publishing is a page it invented.
        let mut gained = was.clone();
        gained.pages_ours = 4;
        assert_eq!(
            gained.worse_than(&was),
            vec!["pages read: 3 → 4 (the reference has 3)"]
        );

        // The reference's own count is the other half: a swapped or edited reference is
        // a different comparison and has to be argued for too.
        let mut other_reference = was.clone();
        other_reference.pages_theirs = 4;
        assert_eq!(
            other_reference.worse_than(&was),
            vec!["pages in the reference: 3 → 4"]
        );

        // A memory that recorded no page holds none — a flow document publishes none on
        // either side, and a memory written before this row existed must not refuse every
        // document it has as `0 → 14`.
        let nothing = remembered(10, 5);
        let mut pages_now = nothing.clone();
        pages_now.pages_ours = 14;
        pages_now.pages_theirs = 14;
        assert_eq!(pages_now.worse_than(&nothing), Vec::<String>::new());
    }

    #[test]
    fn a_form_widget_count_that_moves_in_either_direction_is_a_regression() {
        // C98's census: `irs_f1040` is the corpus's only AcroForm, 51 reference widgets
        // against our 66, and no row in the ratchet saw either count — a box we stopped
        // emitting moved no count that said why.
        let mut was = remembered(10, 5);
        was.widgets_ours = 66;
        was.widgets_theirs = 51;
        assert!(was.clone().worse_than(&was).is_empty());

        // A widget the reading stopped publishing is a field it no longer reads.
        let mut lost = was.clone();
        lost.widgets_ours = 65;
        assert_eq!(
            lost.worse_than(&was),
            vec!["form widgets read: 66 → 65 (the reference has 51)"]
        );

        // One it started publishing is a field it invented.
        let mut gained = was.clone();
        gained.widgets_ours = 67;
        assert_eq!(
            gained.worse_than(&was),
            vec!["form widgets read: 66 → 67 (the reference has 51)"]
        );

        // The reference's own count is the other half: a swapped or edited reference is a
        // different comparison and has to be argued for too.
        let mut other_reference = was.clone();
        other_reference.widgets_theirs = 50;
        assert_eq!(
            other_reference.worse_than(&was),
            vec!["form widgets in the reference: 51 → 50"]
        );

        // Every other document publishes no widget on either side, and a memory written
        // before this row existed records none; neither holds anything, so the rule starts
        // at the first regeneration rather than refusing `0 → 66`.
        let nothing = remembered(10, 5);
        let mut widgets_now = nothing.clone();
        widgets_now.widgets_ours = 3;
        assert_eq!(widgets_now.worse_than(&nothing), Vec::<String>::new());
    }

    #[test]
    fn a_styled_item_count_that_moves_in_either_direction_is_a_regression() {
        // C98's census: the reference publishes styling — bold, italic, underline,
        // strikethrough, script — on 515 items and this reading publishes none, and no row
        // saw either count.
        let mut was = remembered(10, 5);
        was.formatted_theirs = 515;
        assert!(was.clone().worse_than(&was).is_empty());

        // A reading that starts to publish styling is a deliberate regeneration, not a
        // silent improvement: the accepted reading is 0, exactly as a widget fix is a
        // regeneration.
        let mut styled = was.clone();
        styled.formatted_ours = 119;
        assert_eq!(
            styled.worse_than(&was),
            vec!["styled items read: 0 → 119 (the reference has 515)"]
        );

        // The reference's own count is the other half: an edited reference has to be
        // argued for.
        let mut other_reference = was.clone();
        other_reference.formatted_theirs = 514;
        assert_eq!(
            other_reference.worse_than(&was),
            vec!["styled items in the reference: 515 → 514"]
        );

        // Every other document has no styled item on either side, and a memory written
        // before this row existed records none; neither holds anything.
        let nothing = remembered(10, 5);
        let mut now = nothing.clone();
        now.formatted_theirs = 3;
        assert_eq!(now.worse_than(&nothing), Vec::<String>::new());
    }

    #[test]
    fn a_furniture_count_that_moves_in_either_direction_is_a_regression() {
        // C111's census: both readings publish `content_layer` on every item and no row
        // saw it — 95 furniture items here against the reference's 104.
        let mut was = remembered(10, 5);
        was.furniture_ours = 95;
        was.furniture_theirs = 104;
        assert!(was.clone().worse_than(&was).is_empty());

        // A header the reading stops calling furniture is a line that moved into the body.
        let mut header_lost = was.clone();
        header_lost.furniture_ours = 94;
        assert_eq!(
            header_lost.worse_than(&was),
            vec!["furniture read: 95 → 94 (the reference has 104)"]
        );

        // One it starts calling furniture is body text claimed for the page.
        let mut header_invented = was.clone();
        header_invented.furniture_ours = 96;
        assert_eq!(
            header_invented.worse_than(&was),
            vec!["furniture read: 95 → 96 (the reference has 104)"]
        );

        // The reference's own count is the other half: an edited reference is argued for.
        let mut other_reference = was.clone();
        other_reference.furniture_theirs = 103;
        assert_eq!(
            other_reference.worse_than(&was),
            vec!["furniture in the reference: 104 → 103"]
        );

        // A memory with no furniture on either side holds none.
        let nothing = remembered(10, 5);
        let mut now = nothing.clone();
        now.furniture_theirs = 8;
        assert_eq!(now.worse_than(&nothing), Vec::<String>::new());
    }

    #[test]
    fn the_cells_count_what_each_reading_says_belongs_to_the_page() {
        // The counts are read from the items, not from the rows: `content_layer` says
        // whether an item belongs to the page, `label` whether it is a form's box, and a
        // `formatting` block whether it carries a style. No row can say any of the three,
        // which is why C98 and C111 found them unheld — and a count that read the wrong key
        // would leave every rule test above passing.
        let mut header = text("section_header", "Quarterly report");
        header["content_layer"] = json!("furniture");
        let mut body = text("text", "The figures are provisional.");
        body["content_layer"] = json!("body");
        let mut page_number = text("page_footer", "1");
        page_number["content_layer"] = json!("furniture");
        let mut watermark = text("text", "DRAFT");
        watermark["content_layer"] = json!("background");
        let mut boxed = text("checkbox_unselected", "");
        boxed["content_layer"] = json!("body");
        let mut bold = text("text", "Headline");
        bold["content_layer"] = json!("body");
        bold["formatting"] = json!({ "bold": true });
        let ours = document(&[header, body, page_number, watermark, boxed, bold]);
        let reference = document(&[text("text", "The figures are provisional.")]);

        let counted = summary(&ours, &reference);
        // Two items are the page's furniture, one is a form's box and one carries a style;
        // the background watermark is neither furniture nor body text.
        assert_eq!((counted.furniture_ours, counted.furniture_theirs), (2, 0));
        assert_eq!((counted.widgets_ours, counted.widgets_theirs), (1, 0));
        assert_eq!((counted.formatted_ours, counted.formatted_theirs), (1, 0));
    }

    #[test]
    fn a_label_that_loses_recall_is_a_regression() {
        // C97's shape: the built-in `.doc` reader answered none of the reference's 16 list
        // items and none of its 3 headings, and no count the ratchet held moved on two of
        // the four documents. The label's own pair says it where nothing else does.
        let mut was = remembered(10, 5);
        was.labels = vec![label("list_item", 16, 16, 16), label("caption", 3, 3, 2)];
        assert!(was.clone().worse_than(&was).is_empty());

        // One list item went unanswered: the reading stopped answering it at all.
        let mut unanswered = was.clone();
        unanswered.labels[0].theirs_answered = 15;
        assert_eq!(
            unanswered.worse_than(&was),
            vec!["list_item recall: answered 16 → 15 of the reference's 16"]
        );

        // One caption was answered with another label: answered, not agreed.
        let mut renamed = was.clone();
        renamed.labels[1].theirs_agreed = 1;
        assert_eq!(
            renamed.worse_than(&was),
            vec!["caption recall: agreed 2 → 1 of the reference's 3"]
        );

        // A label that disappears from the reading falls to nothing, both counts named.
        let mut gone = was.clone();
        gone.labels.remove(0);
        assert_eq!(
            gone.worse_than(&was),
            vec![
                "list_item recall: answered 16 → 0 of the reference's 16",
                "list_item recall: agreed 16 → 0 of the reference's 16",
            ]
        );

        // One that answers more is a better reading, and one the memory never knew has
        // nothing to fall from: only a fall is refused.
        let mut better = was.clone();
        better.labels[1].theirs_answered = 3;
        better.labels[1].theirs_agreed = 3;
        assert!(better.worse_than(&was).is_empty());
        let mut newcomer = was.clone();
        newcomer.labels.push(label("section_header", 4, 4, 4));
        assert!(newcomer.worse_than(&was).is_empty());
    }

    #[test]
    fn a_fall_the_message_would_print_as_the_same_number_is_not_a_regression() {
        // `irs_f1040` under C51 fell by less than the one-decimal rendering could show, and
        // the ratchet refused a row that read `96.8% → 96.8%`. The tolerance is one digit of
        // what the message prints, so a refusal always names two different numbers.
        let mut was = remembered(40, 30);
        was.order = 0.968_4;
        was.order_pairs = 97;
        let mut dust = was.clone();
        dust.order = 0.968_395; // 0.000005 = 0.0005 point, under one printed digit
        assert_eq!(dust.worse_than(&was), Vec::<String>::new());
        let mut moved = was.clone();
        moved.order = 0.968_1; // 0.0003 = 0.03 point, a digit the message prints
        let worse = moved.worse_than(&was);
        assert_eq!(worse.len(), 1, "{worse:?}");
        assert!(
            worse[0].contains("96.840% → 96.810%"),
            "the refused fall is named: {}",
            worse[0]
        );
    }

    #[test]
    fn the_order_tolerance_is_the_digit_the_message_prints() {
        let printed = 10f64.powi(-(ORDER_DECIMALS as i32)) / 100.0;
        assert!(
            (ORDER_EPSILON - printed).abs() <= printed * 1e-12,
            "{ORDER_EPSILON} is not the digit {printed}"
        );
    }

    /// A memory that remembers one document.
    fn memory(name: &str, was: Numbers) -> Memory {
        Memory {
            note: "a memory, for the tests".to_string(),
            measured: Measurement {
                ocr: "never".to_string(),
                ..Default::default()
            },
            documents: BTreeMap::from([(name.to_string(), was)]),
        }
    }

    #[test]
    fn a_report_reduces_to_the_numbers_a_ratchet_can_remember() {
        // The reduction both the corpus report and the window make, so that a document means
        // the same thing to the ratchet and to the panel. The placed items are counted from
        // the *rows* — the items of one line of a form are one row — while the boxes and the
        // pages come from the drawing, which is built before the rows are cut.
        let mut report = form_report("/docs/irs_f1040.pdf", 160, 12);
        report.placed_pages = vec![PlacedPage {
            page: 1,
            width: 600.0,
            height: 800.0,
            boxes: vec![
                PlacedBox {
                    x: 0.1,
                    y: 0.1,
                    w: 0.5,
                    h: 0.01,
                },
                PlacedBox {
                    x: 0.1,
                    y: 0.2,
                    w: 0.5,
                    h: 0.01,
                },
            ],
        }];

        let numbers = Numbers::of(&report);
        assert_eq!(numbers.rows, report.rows.len());
        assert_eq!(numbers.placed, 12, "rows, not items: {numbers:?}");
        assert_eq!(numbers.placed_items, 160, "{numbers:?}");
        assert_eq!(numbers.placed_boxes, 2);
        assert_eq!(numbers.placed_page_pictures, 1);
        assert_eq!(numbers.agreement, report.summary.text_agreement);
    }

    #[test]
    fn the_window_refuses_a_document_below_the_floor_its_memory_remembers() {
        // The halved panel the *rate* cannot see — half the items in half the rows keeps the
        // ratio — and the window refuses it rather than drawing a comparison from a reading
        // whose form has left the panel.
        let was = remembered(25, 327);
        let mut report = form_report("test-data/real/irs_f1040.pdf", 160, 12);
        assert!(report.hold_to_floor(&memory("irs_f1040", was.clone()), None));
        assert_eq!(
            report.floor.as_deref(),
            Some("form item(s) placed: 327 → 160 item(s) in 12 row(s)")
        );
        // The sentence the panel carries is the ratchet's own complaint, and it is the only
        // one: the ratio was kept, so nothing else in the rule set has anything to say.
        assert_eq!(
            Numbers::of(&report).worse_than(&was),
            vec![report.floor.clone().expect("the floor")]
        );
        // The report also says *how* it was held: this run carried no measurement to
        // compare with the memory's, so only the floor rule could have refused it.
        assert_eq!(
            report.held,
            Some(Held {
                rules: HeldRules::Floor,
                why: "only the floor under a form's placed items applies: this run's settings \
                      are not the ones the memory records"
                    .to_string(),
            })
        );
    }

    #[test]
    fn the_window_holds_every_ratchet_rule_when_the_run_matches_the_memorys_measurement() {
        // The memory says how it was measured (`Memory::measured`), and this run was
        // measured the same way: the panel then refuses the document under *every* rule
        // the corpus report fails on — a `differs` count that rose is as much a fall here
        // as it is there, rather than only the floor being left.
        let was = remembered(25, 327);

        // The same form, still whole (327 items in 25 rows, nothing for the floor to
        // catch) — but one row now differs where the memory held none.
        fn with_a_differing_row() -> Report {
            let mut report = form_report("test-data/real/irs_f1040.pdf", 327, 25);
            report.rows.push(Row {
                kind: Kind::Text,
                verdict: Verdict::Differs,
                ours: vec![Block {
                    kind: Kind::Text,
                    label: "paragraph".to_string(),
                    text: "one reading of the sentence".to_string(),
                    table: None,
                    page: Some(1),
                    place: None,
                    covered_by_ours: false,
                }],
                theirs: vec![Block {
                    kind: Kind::Text,
                    label: "paragraph".to_string(),
                    text: "the other reading of it".to_string(),
                    table: None,
                    page: Some(1),
                    place: None,
                    covered_by_ours: false,
                }],
                note: Some("the words disagree".to_string()),
                placement: None,
            });
            report.summary = Summary::of(&report.rows);
            report
        }

        // Measured the way the memory was measured: every rule applies, and the panel
        // carries the ratchet's own complaint word for word.
        let like_the_memory = Measurement::from_ocr("never");
        let mut matched = with_a_differing_row();
        assert!(matched.hold_to_floor(&memory("irs_f1040", was.clone()), Some(&like_the_memory)));
        assert_eq!(
            matched.floor.as_deref(),
            Some("rows that differ 0 → 1"),
            "a matching run is held to the whole ratchet, not only the floor"
        );
        // …and the report says which rules did the refusing, in the words the panel
        // shows: the whole ratchet, because this run was measured as the memory was.
        let held = matched.held.clone().expect("held is recorded");
        assert_eq!(held.rules, HeldRules::Ratchet);
        assert!(held.why.contains("--ocr never"), "{}", held.why);

        // Measured some other way: the counts that measure how the two readings *agree*
        // belong to the settings they were made with, so only the floor under a form's
        // placed items applies — and this document stands above that floor.
        let unlike_the_memory = Measurement::from_ocr("auto");
        let mut differing_settings = with_a_differing_row();
        assert!(
            !differing_settings.hold_to_floor(&memory("irs_f1040", was), Some(&unlike_the_memory))
        );
        assert_eq!(
            differing_settings.floor, None,
            "without matching settings only the floor rule may refuse a document"
        );
        // Held to something, and the report says what and why — a panel a reader can
        // tell "held to the floor alone" on rather than one that looks identical to a
        // whole-ratchet pass.
        let held = differing_settings.held.clone().expect("held is recorded");
        assert_eq!(held.rules, HeldRules::Floor);
        assert!(
            held.why.contains("--ocr auto") && held.why.contains("--ocr never"),
            "the sentence names both measurements: {}",
            held.why
        );
    }

    #[test]
    fn a_document_at_or_above_the_floor_is_shown_as_it_always_was() {
        let was = remembered(25, 327);
        // The same form, still whole: no floor, and the rate is quiet too.
        let mut whole = form_report("test-data/real/irs_f1040.pdf", 327, 25);
        assert!(!whole.hold_to_floor(&memory("irs_f1040", was.clone()), None));
        assert_eq!(whole.floor, None);
        // At or above the floor, but *held* — and the report says to what, so a panel
        // that passed and a panel that was never held are not the same silence.
        assert_eq!(
            whole.held.as_ref().map(|held| held.rules),
            Some(HeldRules::Floor)
        );
        assert!(Numbers::of(&whole).worse_than(&was).is_empty());

        // More items than the memory remembers is the improvement the floor must allow.
        let mut more = form_report("test-data/real/irs_f1040.pdf", 400, 25);
        assert!(!more.hold_to_floor(&memory("irs_f1040", was.clone()), None));
        assert_eq!(more.floor, None);

        // A document the memory never measured stands under no floor: there is nothing for
        // it to fall from — and nothing held it, which the report says too. (The window
        // compares a user's own documents this way, with no memory beside the reference.)
        let mut unknown = form_report("test-data/real/mine.pdf", 12, 3);
        assert!(!unknown.hold_to_floor(&memory("irs_f1040", was.clone()), None));
        assert_eq!(unknown.floor, None);
        assert_eq!(unknown.held, None);

        // ...and neither does a document the memory placed nothing for, however hard this
        // reading places nothing: 0 is not a fall from 0.
        let mut nothing = form_report("test-data/real/dummy.pdf", 0, 0);
        assert!(!nothing.hold_to_floor(&memory("dummy", remembered(0, 0)), None));
        assert_eq!(nothing.floor, None);
        assert_eq!(
            nothing.held.as_ref().map(|held| held.rules),
            Some(HeldRules::Floor)
        );
    }

    #[test]
    fn the_floor_is_found_beside_the_references_the_memory_is_about() {
        // `compare-baseline.json` lives in the folder that holds the references it remembers
        // (`test-data/golden/compare-baseline.json` against `test-data/golden/docling/`), so
        // the window finds it without being told where it is — and a comparison against a
        // reference with no memory beside it is simply not held to one.
        let dir = scratch("memory");
        let references = dir.join("docling");
        std::fs::create_dir_all(&references).unwrap();
        assert_eq!(
            Memory::beside(&references),
            Ok(None),
            "a reference with no memory beside it is not an error"
        );

        let written = Memory {
            note: "written by hand".to_string(),
            measured: Measurement {
                ocr: "never".to_string(),
                ..Measurement::default()
            },
            documents: BTreeMap::from([("irs_f1040".to_string(), remembered(25, 327))]),
        };
        std::fs::write(
            dir.join(Memory::FILE),
            serde_json::to_string(&written).unwrap(),
        )
        .unwrap();

        let found = Memory::beside(&references)
            .expect("read the memory")
            .unwrap();
        assert_eq!(found, written);
        assert_eq!(found.remember("irs_f1040"), Some(&remembered(25, 327)));
        // A single reference file looks the same way: the folder it is in, then the one above.
        assert_eq!(
            Memory::beside(&references.join("irs_f1040.json")),
            Ok(Some(written.clone()))
        );
        // The folder of references itself may hold it too.
        std::fs::write(
            references.join(Memory::FILE),
            serde_json::to_string(&written).unwrap(),
        )
        .unwrap();
        assert_eq!(Memory::beside(&references), Ok(Some(written)));

        // A file that is there and is not a memory is *said*, not passed over: a floor that
        // quietly did nothing would be worse than no floor at all.
        std::fs::write(references.join(Memory::FILE), "{not a memory}").unwrap();
        let problem = Memory::beside(&references).expect_err("a broken memory is reported");
        assert!(problem.contains("is not a compare baseline"), "{problem}");
    }

    /// A scratch directory that removes itself.
    fn scratch(tag: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("pdfe-ui-diff-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create the scratch directory");
        path
    }
}
