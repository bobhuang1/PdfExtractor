//! OCR quality over photographed pages: a score per page, and a floor under it.
//!
//! The plain image fixture is a clean scan; a photograph is not. `test-data/photos/`
//! holds drawn pages and photographs of rendered pages — turned a few degrees,
//! lit unevenly, some soft enough to be at the edge of what Tesseract reads — and
//! `corpus.json` beside them holds the exact lines each page was drawn from. This
//! test converts every page through the real binary (`--ocr auto`), compares the
//! recognised text with those lines, and prints the report:
//!
//! ```text
//! cargo test -p pdfextractor-cli --test ocr_quality_test -- --nocapture
//! ```
//!
//! Two numbers are reported for each page. **Characters** is one minus the
//! character edit distance divided by the reference's length: the share of the
//! page's characters the reading got right, counting an insertion, a deletion or a
//! substitution as one error. **Words** is the same measure over whitespace-split
//! tokens, after both sides are lower-cased and their whitespace collapsed. A lost
//! space merges two tokens, which costs two word edits — one token disappears and
//! the other becomes the merged pair — while punctuation inside a token is compared.
//! The aggregate row is weighted by the reference's own length, not an average of
//! percentages, so a short page cannot outvote a long one.
//!
//! Beside the photographs, `test-data/fax_200dpi_g3.pdf` is a fax page as a fax
//! stores one: bilevel at 200 dpi in a Group 3 `/CCITTFaxDecode` stream. It is
//! scored the same way, twice — as stored and after `--ocr-despeckle` — so the
//! pass's gain on a page that needs no cleaning is a number and not a hope.
//!
//! Not every page is a photograph. `test-data/fax_200dpi_g3_skewed_2.pdf` is a
//! scanned 200 dpi fax turned 2.0 degrees, read with `--ocr always --ocr-deskew`;
//! `three_page_scan.pdf` is three sheets of one scan, and `photo_scan.pdf` is a
//! photograph inside a PDF with no text layer. Each is scored in the same
//! aggregate, so the corpus floor covers the deskew pass as well as the
//! photographs, and the manifest's own `path`, `args` and `mimetype` say so
//! rather than the test holding a second list.
//!
//! The floors are the regression. They are recorded from a run that was read and
//! accepted, with a margin: a change that costs a clean page a couple of characters,
//! or the hardest page more than a few points, fails here and prints what was read
//! beside what the page says. Regenerate the corpus with
//! `~/.venvs/pdfextractor-docling/bin/python test-data/make_photo_corpus.py`; its
//! ground truth is written with it, so the images and the reference cannot drift
//! apart.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use serde_json::Value;

/// The floors, per page: `(file, characters, words)`.
///
/// The three sharp pages are read perfectly today; the slightly soft shadow page is
/// read perfectly too, and the softest page (smaller text, blur, lighting and JPEG)
/// sits at about 95.6% characters and 87% words. The margins below are the room a
/// different Tesseract build or a reordered line is allowed without being called a
/// regression.
const FLOORS: &[(&str, f64, f64)] = &[
    ("01_flat.png", 0.98, 0.98),
    ("02_skew.png", 0.98, 0.98),
    ("03_backlit.png", 0.98, 0.98),
    ("04_shadow.png", 0.98, 0.97),
    ("05_photo.jpg", 0.92, 0.82),
    ("06_rotated.jpg", 0.98, 0.98),
    ("07_sideways.jpg", 0.98, 0.98),
    ("08_upside_down.png", 0.98, 0.98),
    // The dense page (C265): a wrapped paragraph and a column of amounts. It
    // reads every line, the paragraph as one item, at 100.0% / 100.0%.
    ("09_prose.png", 0.98, 0.98),
    // The scanned page: 8 of 8 lines deskewed, 100.0% / 100.0%. Its stored
    // reading is 6 of 8 at 97.7% / 95.7%, which is why the corpus reads it with
    // `--ocr-deskew`: a regression in the pass shows here as a lower score.
    ("fax_200dpi_g3_skewed_2.pdf", 0.98, 0.98),
    // The plain scan (C283): four of four lines at 100.0% / 100.0%.
    ("../invoice_scan.png", 0.98, 0.98),
    // The 300 dpi control (C286): 100.0% / 100.0%, like its 150 dpi twin.
    ("11_flat_300dpi.png", 0.98, 0.98),
    // The page with its heading standing apart (C291).
    ("12_heading.png", 0.98, 0.98),
    // The 6° page (C295): six of six lines at 100.0% / 100.0%, turned or not.
    ("13_skew6.png", 0.98, 0.98),
    // The three-page scan (C299): twelve of twelve lines, every page its own.
    ("three_page_scan.pdf", 0.98, 0.98),
    // The title page (C303): four of four lines, the title first.
    ("14_title.png", 0.98, 0.98),
    // The six-line paragraph (C305): all six lines, read as one item (C311).
    ("15_paragraph.png", 0.98, 0.98),
    // The same six lines at 1.3 leading (C309): all six lines, one item too (C311).
    ("16_paragraph_13.png", 0.98, 0.98),
    // Two paragraphs at 1.2 leading (C310): all six lines, read as their two
    // paragraphs (C311).
    ("17_paragraph_pair.png", 0.98, 0.98),
    // The 6.5° page (C310): six of six lines, whole with the automatic turn.
    ("18_skew65.png", 0.98, 0.98),
    // The page stored with EXIF orientation 8 (C310): six of six lines, the tag
    // honoured and the page turned back from landscape.
    ("19_exif8.jpg", 0.98, 0.98),
    // Small print at 8.2 points (C310): six of six lines, at 100.0%.
    ("20_small_print.png", 0.98, 0.98),
    // The indented first line and the bold line (C310): four of four items, and
    // three now that the paragraph's last line stays with the bold line (C311).
    ("21_indent_bold.png", 0.98, 0.98),
    // The photograph as an image-only PDF (C310): six of six lines through the
    // PDF path, which an image input never takes.
    ("photo_scan.pdf", 0.98, 0.98),
    // The ruled table (C312): a heading and three ruled rows, read at 100.0% /
    // 100.0%. The rules are the page's one new thing, so a reader that took a
    // rule for text would fall below this floor and say so.
    ("22_ruled_table.png", 0.98, 0.98),
    // The perspective page (C313): the camera above the sheet, not square to it,
    // so the page is a trapezoid. It reads six of six lines at 100.0% / 100.0%,
    // and the type at one edge is nearly half the other's height, so the floor
    // holds a reading a turn about the centre could not have made.
    ("23_perspective.png", 0.98, 0.98),
];

/// The whole corpus has to hold at least this much of the reference, weighted by
/// the reference's length: a single hard page cannot be traded for a clean one.
const CORPUS_FLOOR: (f64, f64) = (0.96, 0.92);

/// The fax page's floor, as `(characters, words)`.
///
/// The page is clean bilevel text at the standard fax resolution, and both the
/// stored reading and the despeckled one read **every line exactly** today. The
/// margin is the room a different Tesseract build has before a perfect fax page
/// is called a regression.
const FAX_FLOOR: (f64, f64) = (0.98, 0.98);

struct Scratch {
    path: PathBuf,
}

static COUNTER: AtomicUsize = AtomicUsize::new(0);

impl Scratch {
    fn new(tag: &str) -> Self {
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "pdfe-photo-{}-{}-{tag}",
            std::process::id(),
            unique
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create scratch dir");
        Self { path }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One scored page: the ground-truth lines it was drawn from, and the condition
/// it was read under.
///
/// A photographed page needs nothing beyond its name: it lives in `photos/` and
/// is read with `--ocr auto`. A page that arrives another way states the three
/// facts the test would otherwise have to special-case — where it lives, the
/// conversion flags it is read with, and the kind of document it is.
struct Document {
    file: String,
    condition: String,
    /// The document, from the repository root.
    path: String,
    /// The conversion flags, the whole of them: `--ocr auto` when the manifest
    /// says nothing.
    args: Vec<String>,
    /// The prefix the output's origin mimetype must have: `image/` for a page,
    /// `application/pdf` for the scanned fax.
    mimetype: String,
    /// The pages the document holds, from the manifest: one unless it says more.
    pages: usize,
    lines: Vec<String>,
}

/// The corpus manifest the generator wrote beside the images.
fn corpus() -> Vec<Document> {
    let path = repository_root().join("test-data/photos/corpus.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("missing {}: {e}", path.display()));
    let manifest: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("{} is not JSON: {e}", path.display()));
    manifest["documents"]
        .as_array()
        .unwrap_or_else(|| panic!("{} names no documents", path.display()))
        .iter()
        .map(|document| {
            let file = document["file"].as_str().expect("a file name").to_string();
            Document {
                path: document["path"]
                    .as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("test-data/photos/{file}")),
                args: document["args"]
                    .as_array()
                    .map(|args| {
                        args.iter()
                            .map(|argument| {
                                argument.as_str().expect("a conversion flag").to_string()
                            })
                            .collect()
                    })
                    .unwrap_or_else(|| vec!["--ocr".to_string(), "auto".to_string()]),
                mimetype: document["mimetype"]
                    .as_str()
                    .unwrap_or("image/")
                    .to_string(),
                pages: document["pages"].as_u64().unwrap_or(1) as usize,
                condition: document["condition"]
                    .as_str()
                    .expect("a condition")
                    .to_string(),
                lines: document["lines"]
                    .as_array()
                    .expect("ground-truth lines")
                    .iter()
                    .map(|line| line.as_str().expect("a line").to_string())
                    .collect(),
                file,
            }
        })
        .collect()
}

/// Lower-cased, with every run of whitespace one space: what the two readings can
/// honestly be compared on.
fn normalized(text: &str) -> String {
    text.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The Levenshtein distance between two sequences: the fewest insertions,
/// deletions and substitutions that turn one into the other.
fn edit_distance<T: PartialEq>(left: &[T], right: &[T]) -> usize {
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    let mut current = vec![0; right.len() + 1];
    for (i, one) in left.iter().enumerate() {
        current[0] = i + 1;
        for (j, other) in right.iter().enumerate() {
            let substitution = previous[j] + usize::from(one != other);
            current[j + 1] = substitution.min(previous[j + 1] + 1).min(current[j] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[right.len()]
}

/// The share of the reference the reading holds, by characters and by words, as
/// `(held / reference length, errors)` for each.
fn score(reference: &str, recognized: &str) -> ((f64, usize, usize), (f64, usize, usize)) {
    let reference = normalized(reference);
    let recognized = normalized(recognized);
    let reference_chars: Vec<char> = reference.chars().collect();
    let recognized_chars: Vec<char> = recognized.chars().collect();
    let reference_words: Vec<&str> = reference.split_whitespace().collect();
    let recognized_words: Vec<&str> = recognized.split_whitespace().collect();
    let char_errors = edit_distance(&reference_chars, &recognized_chars);
    let word_errors = edit_distance(&reference_words, &recognized_words);
    (
        (
            confidence(reference_chars.len(), char_errors),
            char_errors,
            reference_chars.len(),
        ),
        (
            confidence(reference_words.len(), word_errors),
            word_errors,
            reference_words.len(),
        ),
    )
}

/// One minus the errors over the reference's length, never below zero: a reading
/// that invented more than the page had still holds none of it.
fn confidence(length: usize, errors: usize) -> f64 {
    if length == 0 {
        return 1.0;
    }
    (1.0 - errors as f64 / length as f64).max(0.0)
}

fn floor_of(file: &str) -> (f64, f64) {
    FLOORS
        .iter()
        .find(|(name, _, _)| *name == file)
        .map(|(_, characters, words)| (*characters, *words))
        .unwrap_or_else(|| panic!("no floor recorded for {file}"))
}

/// The items each OCR page reads as today, pinned by name.
///
/// A joined pair lowers a count and a split raises it, and either is a change to
/// the page's reading. The OCR label rule (C264) split `02_skew`'s
/// `Saturday 10:00 to 16:00` | `Closed on public holidays` and `04_shadow`'s
/// `Date: 18 October 2026` | `Bill to: Northwind Traders`, both between whole
/// lines of the page; the other six read the same with the rule and without it
/// (56 → 58 items over the nine pages, as measured on the single-block default
// page mode; C278 changed `05_photo`'s reading afterwards). A threshold that
// split prose would raise
/// one of these counts and fail here by name.
const PINNED_ITEMS: [(&str, usize); 26] = [
    ("01_flat.png", 6),
    ("02_skew.png", 6),
    ("03_backlit.png", 6),
    ("04_shadow.png", 6),
    ("05_photo.jpg", 6),
    ("06_rotated.jpg", 6),
    ("07_sideways.jpg", 6),
    ("08_upside_down.png", 6),
    // The dense page (C265): a three-line paragraph read as ONE item, and the
    // three amounts as three. The paragraph's lines stand 0.3 em apart as box
    // gaps, inside the 0.4 em the label rule cuts at; on a 1.3 leading the same
    // paragraph splits into two items, so this page is the guard that the rule
    // leaves a scanned paragraph whole.
    ("09_prose.png", 4),
    ("fax_200dpi_g3_skewed_2.pdf", 8),
    // The page the Docling corpus already held (C283): four printed lines,
    // read as four items.
    ("../invoice_scan.png", 4),
    // The control page drawn at 300 dpi (C286): the same six lines at
    // twice the pixels.
    ("11_flat_300dpi.png", 6),
    // A heading standing apart (C291): two blocks, six items, the
    // heading its own.
    ("12_heading.png", 6),
    // The page turned 6° (C295): the angle the corpus had none of. It reads its
    // six lines whole with and without the turn, which is what sets the
    // automatic turn's threshold.
    ("13_skew6.png", 6),
    // The one document longer than a page (C299): three sheets, the header and
    // footer repeated on each, four items a page, and the third sheet turned
    // 7° — straightened without a flag, while the 0° and 2.5° sheets are not.
    ("three_page_scan.pdf", 12),
    // The title page (C303): the large title and its paragraph, four items.
    ("14_title.png", 4),
    // The six-line paragraph (C305): ONE item, the paragraph whole (C311). This
    // page pinned the defect at two; the rule now reads the page the way it is set.
    ("15_paragraph.png", 1),
    // The same paragraph at 1.3 leading (C309): ONE item. It read four from the
    // label rule's own knife edge, a box gap of exactly 0.40 em.
    ("16_paragraph_13.png", 1),
    // Two paragraphs at 1.2 leading (C310): TWO items, each paragraph whole and
    // the wider gap between them the only cut.
    ("17_paragraph_pair.png", 2),
    // The 6.5° page (C310): six items, its lines whole.
    ("18_skew65.png", 6),
    // The EXIF 8 page (C310): six items, read upright.
    ("19_exif8.jpg", 6),
    // Small print at 8.2 points (C310): six items.
    ("20_small_print.png", 6),
    // The indented first line and the bold line (C310): THREE items, the heading,
    // the indented first line, and the bold line with the paragraph's last line
    // (C311). The bold line still stands on its own: it is heading-shaped.
    ("21_indent_bold.png", 3),
    // The photograph as an image-only PDF (C310): six items.
    ("photo_scan.pdf", 6),
    // The ruled table (C312): five items — the heading, the header row and the
    // three body rows — and the rules are read as nothing, so no item holds a
    // bar or a rule's run of dashes as characters of its own.
    ("22_ruled_table.png", 5),
    // The perspective page (C313): six items, its six lines, each one whole
    // although the boxes lean and the type shrinks down the page.
    ("23_perspective.png", 6),
];

fn pinned_items(file: &str) -> usize {
    PINNED_ITEMS
        .iter()
        .find(|(name, _)| *name == file)
        .map(|(_, items)| *items)
        .unwrap_or_else(|| panic!("no item count recorded for {file}"))
}

/// The items each page reads as, by name, joined with ` / `.
///
/// A count alone cannot see a boundary move: two lines can join one way and split
/// another and leave six items either way. These are the texts, so a re-split
/// fails by name and prints what it read. `05_photo.jpg` reads the page's six lines
/// and nothing else: with page mode (C278) the softest page's two junk glyphs
/// (`|`, `!`) and the stray colon in `CITY LIBRARY :` stopped being read, and the
/// page's floor says the six lines are not a lost line.
///
/// Most of the corpus is drawn from the same two pages, so their texts are
/// written once here and named in the table below.
const INVOICE_ITEMS: &str = "acme supplies / invoice 12345 / date: 18 october 2026 / bill to: \
    northwind traders / total due 42.50 / thank you for your business.";

/// The six items every page drawn from the library reads.
const LIBRARY_ITEMS: &str = "city library / opening hours / monday to friday 9:00 to 18:00 / \
    saturday 10:00 to 16:00 / closed on public holidays / please return books on time.";

/// The one item both six-line paragraph pages read: the whole paragraph (C311).
const PARAGRAPH_ITEMS: &str = "the harbour office keeps the dredging record in two ledgers, one \
    for the berths and one for the yard, and every entry is signed by the officer on duty when the \
    vessel came in. a missing signature is held over to the next watch and reported to the port \
    authority in the morning.";

const PINNED_TEXTS: [(&str, &str); 26] = [
    ("01_flat.png", INVOICE_ITEMS),
    ("02_skew.png", LIBRARY_ITEMS),
    (
        "03_backlit.png",
        "harbour logistics / memo to all staff / the warehouse closes at 17:30 today. / safety \
         briefing in room 12 at 14:00. / wear your badge in the yard. / sign in at the gate before \
         entry.",
    ),
    ("04_shadow.png", INVOICE_ITEMS),
    ("05_photo.jpg", LIBRARY_ITEMS),
    ("06_rotated.jpg", INVOICE_ITEMS),
    ("07_sideways.jpg", INVOICE_ITEMS),
    ("08_upside_down.png", LIBRARY_ITEMS),
    (
        "09_prose.png",
        "consulting services for the warehouse audit in october: twelve days on site at the leeds \
         depot, including travel, storage and the final report. / subtotal 1320.00 / travel 45.50 \
         / total due 1365.50",
    ),
    (
        "fax_200dpi_g3_skewed_2.pdf",
        "fax / to: city library / from: acme supplies / date: 10 december 2026 / pages: 1 / \
         invoice 12345 / total due 42.50 / thank you for your business.",
    ),
    (
        "../invoice_scan.png",
        "acme supplies / invoice 12345 / total due 42.50 / thank you for your business.",
    ),
    ("11_flat_300dpi.png", INVOICE_ITEMS),
    (
        "12_heading.png",
        "river port authority / berth 4 is closed for dredging until 20 december. / \
         vessels may use berths 6 and 7 without a booking. / waste oil must be left at the \
         north compound. / contact the harbour office for a gate key. / all movements are \
         logged at the weighbridge.",
    ),
    ("13_skew6.png", LIBRARY_ITEMS),
    (
        "three_page_scan.pdf",
        "northwind traders / order 4471 leaves the depot on monday. / two pallets travel by \
         road. / page 1 of 3 / northwind traders / order 4472 waits for the friday van. / one \
         pallet stays in store. / page 2 of 3 / northwind traders / order 4473 is short of one \
         crate. / the supplier ships it direct. / page 3 of 3",
    ),
    (
        "14_title.png",
        "river port / berth 4 is closed for dredging until december. / \
         vessels may use berths 6 and 7 without a booking. / \
         waste oil must be left at the north compound.",
    ),
    ("15_paragraph.png", PARAGRAPH_ITEMS),
    ("16_paragraph_13.png", PARAGRAPH_ITEMS),
    (
        "17_paragraph_pair.png",
        "the dredging record is kept in two ledgers, one for the berths and one for the yard. every \
         entry is signed by the officer on duty when the vessel came in. / a missing signature is \
         held over to the next watch and reported to the port authority in the morning. the office \
         keeps a copy of the record for one year.",
    ),
    ("18_skew65.png", LIBRARY_ITEMS),
    ("19_exif8.jpg", INVOICE_ITEMS),
    ("20_small_print.png", LIBRARY_ITEMS),
    (
        "21_indent_bold.png",
        "harbour office notice / the dredging record is kept in two ledgers, one for the berths \
         and / one for the yard. every entry is signed by the officer on duty when the vessel \
         came in.",
    ),
    ("photo_scan.pdf", LIBRARY_ITEMS),
    // The ruled table (C312): the heading, the header row, and each row whole
    // with its three cells in the order the page sets them.
    (
        "22_ruled_table.png",
        "depot stock report / item count location / cable reel 12 west bay / rope coil 8 east \
         bay / pallet 24 north yard",
    ),
    // The perspective page (C313): the library's six lines, read whole, the same
    // words as every other page drawn from that text.
    ("23_perspective.png", LIBRARY_ITEMS),
];

fn pinned_texts(file: &str) -> &'static str {
    PINNED_TEXTS
        .iter()
        .find(|(name, _)| *name == file)
        .map(|(_, texts)| *texts)
        .unwrap_or_else(|| panic!("no item texts recorded for {file}"))
}

/// The boxes two pages read their items at, in points: `(l, t, r, b)`.
///
/// An item can keep its words and its count and still be placed on another
/// line or at another size, and a count and a text do not see that. These two
/// pages pin every box they read, to half a point: the control page at six
/// items, and the paragraph page whose one item is the whole paragraph (C311).
const PINNED_BOXES: [(&str, &[PinnedBox]); 2] = [
    (
        "01_flat.png",
        &[
            (57.60, 85.43, 253.42, 102.23),
            (59.04, 131.99, 157.91, 143.03),
            (59.04, 163.67, 222.22, 174.71),
            (59.04, 195.34, 239.02, 206.38),
            (57.60, 227.02, 169.91, 238.06),
            (57.60, 258.70, 264.46, 272.62),
        ],
    ),
    ("15_paragraph.png", &[(57.60, 83.99, 354.69, 170.39)]),
];

/// One item's box, in points: `(l, t, r, b)`. Clippy asks for the name.
type PinnedBox = (f64, f64, f64, f64);

fn pinned_boxes(file: &str) -> Option<&'static [PinnedBox]> {
    PINNED_BOXES
        .iter()
        .find(|(name, _)| *name == file)
        .map(|(_, boxes)| *boxes)
}

/// One page of the corpus, read and scored, before the report is assembled in
/// the manifest's order.
struct PageOutcome {
    file: String,
    condition: String,
    /// How many text items the reading is made of.
    items: usize,
    /// The same items as texts, normalized and joined with ` / `.
    items_text: String,
    characters: f64,
    words: f64,
    char_floor: f64,
    word_floor: f64,
    reference_length: usize,
    char_misses: usize,
    word_count: usize,
    word_misses: usize,
    failure: Option<String>,
}

/// Convert one corpus page through the real binary, score it, and say whether it
/// fell below its floor.
fn read_page(scratch: &Scratch, document: &Document) -> PageOutcome {
    let source = repository_root().join(&document.path);
    assert!(source.is_file(), "missing page {}", source.display());
    let output = scratch.path.join(format!("{}.json", document.file));

    let run = Command::new(env!("CARGO_BIN_EXE_pdfextractor-cli"))
        .args([
            "-i",
            source.to_str().expect("input path is utf-8"),
            "-o",
            output.to_str().expect("output path is utf-8"),
        ])
        .args(&document.args)
        .env("RUST_LOG", "warn")
        .output()
        .expect("spawn the CLI binary");
    assert!(
        run.status.success(),
        "{}: the CLI failed\nstdout={}\nstderr={}",
        document.file,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );

    let text = std::fs::read_to_string(&output).unwrap_or_else(|e| {
        panic!(
            "{}: missing output {}: {e}",
            document.file,
            output.display()
        )
    });
    let doc: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("{}: output is not JSON: {e}", document.file));

    // The pages a document holds are the pages it was drawn with, so a page
    // count that moves is a cut or a duplicate. Every page of the corpus is one
    // page except the three-page scan.
    assert_eq!(
        doc["pages"].as_object().map(|pages| pages.len()),
        Some(document.pages),
        "{}: page count",
        document.file
    );
    assert!(
        doc["origin"]["mimetype"]
            .as_str()
            .is_some_and(|mime| mime.starts_with(&document.mimetype)),
        "{}: not read as {}: {}",
        document.file,
        document.mimetype,
        doc["origin"]["mimetype"]
    );

    let items = doc["texts"].as_array().map_or(0, |texts| texts.len());
    let items_text = doc["texts"]
        .as_array()
        .map(|texts| {
            texts
                .iter()
                .map(|item| normalized(item["text"].as_str().unwrap_or_default()))
                .collect::<Vec<_>>()
                .join(" / ")
        })
        .unwrap_or_default();
    let recognized = doc["texts"]
        .as_array()
        .map(|texts| {
            texts
                .iter()
                .map(|item| item["text"].as_str().unwrap_or_default())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    assert!(
        !document.lines.is_empty(),
        "{}: a page with no ground truth cannot be scored",
        document.file
    );
    // A multi-page document is measured page by page: the document score is an
    // average over every item, so one page losing a line can sit inside a
    // document that still clears its floor (C300).
    let pages = document.pages;
    if pages > 1 {
        let items_json = doc["texts"].as_array().cloned().unwrap_or_default();
        let per_page = document.lines.len().div_ceil(pages);
        for number in 1..=pages {
            let on_page = items_json
                .iter()
                .filter(|item| item["prov"][0]["page_no"].as_u64() == Some(number as u64))
                .map(|item| normalized(item["text"].as_str().unwrap_or_default()))
                .collect::<Vec<_>>()
                .join(" ");
            let expected = document
                .lines
                .chunks(per_page)
                .nth(number - 1)
                .unwrap_or(&[]);
            for line in expected {
                assert!(
                    on_page.contains(&normalized(line)),
                    "{}: page {number} lost {line:?}: {on_page}",
                    document.file
                );
            }
        }
    }
    // Every recognised box lands on its page. A reading that puts a line
    // outside the sheet is not a reading of that sheet.
    for item in doc["texts"].as_array().cloned().unwrap_or_default() {
        let number = item["prov"][0]["page_no"].as_u64().unwrap_or(0).to_string();
        let size = &doc["pages"][number.as_str()]["size"];
        let (width, height) = (
            size["width"].as_f64().unwrap_or(0.0),
            size["height"].as_f64().unwrap_or(0.0),
        );
        let bbox = &item["prov"][0]["bbox"];
        let (l, t, r, b) = (
            bbox["l"].as_f64().unwrap_or(0.0),
            bbox["t"].as_f64().unwrap_or(0.0),
            bbox["r"].as_f64().unwrap_or(0.0),
            bbox["b"].as_f64().unwrap_or(0.0),
        );
        assert!(
            l >= -2.0 && t >= -2.0 && r <= width + 2.0 && b <= height + 2.0,
            "{}: a box off page {number} ({width} x {height}): {bbox}",
            document.file
        );
    }
    // The boxes the page reads its items at, where the page pins them.
    if let Some(pinned) = pinned_boxes(&document.file) {
        let read = doc["texts"].as_array().cloned().unwrap_or_default();
        assert_eq!(
            read.len(),
            pinned.len(),
            "{}: {} item(s) for {} pinned boxes",
            document.file,
            read.len(),
            pinned.len()
        );
        for (number, (item, (l, t, r, b))) in read.iter().zip(pinned).enumerate() {
            let bbox = &item["prov"][0]["bbox"];
            let (read_l, read_t, read_r, read_b) = (
                bbox["l"].as_f64().unwrap_or(0.0),
                bbox["t"].as_f64().unwrap_or(0.0),
                bbox["r"].as_f64().unwrap_or(0.0),
                bbox["b"].as_f64().unwrap_or(0.0),
            );
            let moved = (read_l - l)
                .abs()
                .max((read_t - t).abs())
                .max((read_r - r).abs())
                .max((read_b - b).abs());
            assert!(
                moved <= 0.5,
                "{}: item {} moved {moved:.2} pt — read ({read_l:.2}, {read_t:.2}, \
                 {read_r:.2}, {read_b:.2}), pinned ({l:.2}, {t:.2}, {r:.2}, {b:.2})",
                document.file,
                number + 1,
            );
        }
    }
    let reference = document.lines.join(" ");
    let ((characters, char_misses, reference_length), (words, word_misses, word_count)) =
        score(&reference, &recognized);
    let (char_floor, word_floor) = floor_of(&document.file);
    let failure = (characters < char_floor || words < word_floor).then(|| {
        format!(
            "{} ({}): {:.1}% characters, {:.1}% words — floor {:.1}% / {:.1}%\n  \
             expected: {}\n  read:     {}",
            document.file,
            document.condition,
            characters * 100.0,
            words * 100.0,
            char_floor * 100.0,
            word_floor * 100.0,
            normalized(&reference),
            normalized(&recognized),
        )
    });
    PageOutcome {
        file: document.file.clone(),
        condition: document.condition.clone(),
        items,
        items_text,
        characters,
        words,
        char_floor,
        word_floor,
        reference_length,
        char_misses,
        word_count,
        word_misses,
        failure,
    }
}

#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn the_photographed_corpus_is_read_to_its_recorded_quality() {
    let documents = corpus();
    assert!(
        documents.len() >= 5,
        "the corpus is the point: {} page(s)",
        documents.len()
    );

    let scratch = Scratch::new("quality");
    // Four pages at once: each conversion is its own process writing its own
    // file, and the report below is still assembled in the manifest's order.
    let readers = 4.min(documents.len());
    let next = AtomicUsize::new(0);
    let outcomes: Mutex<Vec<Option<PageOutcome>>> =
        Mutex::new((0..documents.len()).map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..readers {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                if index >= documents.len() {
                    break;
                }
                let outcome = read_page(&scratch, &documents[index]);
                outcomes.lock().expect("the outcome list")[index] = Some(outcome);
            });
        }
    });

    let mut failures = Vec::new();
    let mut rows = Vec::new();
    let (mut reference_chars, mut char_errors) = (0usize, 0usize);
    let (mut reference_words, mut word_errors) = (0usize, 0usize);
    for outcome in outcomes.into_inner().expect("the outcome list") {
        let outcome = outcome.expect("every page was read");
        reference_chars += outcome.reference_length;
        char_errors += outcome.char_misses;
        reference_words += outcome.word_count;
        word_errors += outcome.word_misses;
        if let Some(failure) = outcome.failure {
            failures.push(failure);
        }
        let recorded_items = pinned_items(&outcome.file);
        if outcome.items != recorded_items {
            failures.push(format!(
                "{} ({}): {} item(s), recorded {} — the reading split or joined a line",
                outcome.file, outcome.condition, outcome.items, recorded_items,
            ));
        }
        let recorded_texts = pinned_texts(&outcome.file);
        if outcome.items_text != recorded_texts {
            failures.push(format!(
                "{} ({}): the items' texts moved — a line joined or split one item for another\n  \
                 recorded: {}\n  read:     {}",
                outcome.file, outcome.condition, recorded_texts, outcome.items_text,
            ));
        }
        rows.push((
            outcome.file,
            outcome.condition,
            outcome.items,
            outcome.characters,
            outcome.words,
            outcome.char_floor,
            outcome.word_floor,
        ));
    }

    let corpus_characters = confidence(reference_chars, char_errors);
    let corpus_words = confidence(reference_words, word_errors);

    println!(
        "\nOCRed page quality — {} page(s), {} reference words",
        rows.len(),
        reference_words
    );
    println!(
        "{:<30} {:>5} {:>8} {:>8}  {:<40} {:>7}",
        "document", "items", "chars", "words", "condition", "floor"
    );
    for (file, condition, items, characters, words, char_floor, word_floor) in &rows {
        println!(
            "{file:<30} {items:>5} {:>7.1}% {:>7.1}%  {condition:<40} {:>3.0}/{:<3.0}",
            characters * 100.0,
            words * 100.0,
            char_floor * 100.0,
            word_floor * 100.0,
        );
    }
    println!(
        "{:<30} {:>7.1}% {:>7.1}%  {:<46} {:>3.0}/{:<3.0}",
        "aggregate",
        corpus_characters * 100.0,
        corpus_words * 100.0,
        format!("weighted over {} pages", rows.len()),
        CORPUS_FLOOR.0 * 100.0,
        CORPUS_FLOOR.1 * 100.0,
    );

    if corpus_characters < CORPUS_FLOOR.0 || corpus_words < CORPUS_FLOOR.1 {
        failures.push(format!(
            "the corpus as a whole: {:.1}% characters, {:.1}% words — floor {:.1}% / {:.1}%",
            corpus_characters * 100.0,
            corpus_words * 100.0,
            CORPUS_FLOOR.0 * 100.0,
            CORPUS_FLOOR.1 * 100.0,
        ));
    }

    assert!(
        failures.is_empty(),
        "OCR quality fell below the recorded floors:\n\n{}",
        failures.join("\n\n")
    );
}

/// One fax conversion: its recognised text, page size, score, and the turn the
/// estimator logged, if it turned the page at all.
struct FaxReading {
    text: String,
    width: f64,
    height: f64,
    exact: usize,
    characters: f64,
    words: f64,
    angle: Option<f64>,
}

/// The reading the estimator logged, in degrees: `page 1 is 8.75 degrees
/// askew; turned flat`.
fn logged_angle(stderr: &str) -> Option<f64> {
    stderr.lines().find_map(|line| {
        let (_, rest) = line.split_once(" is ")?;
        let (degrees, _) = rest.split_once(" degrees askew")?;
        degrees.trim().parse().ok()
    })
}

/// The recognised text of one fax conversion, its page size, the score, and the
/// angle the debug log names.
fn fax_reading(
    scratch: &Scratch,
    source: &Path,
    despeckle: bool,
    deskew: bool,
    lines: &[String],
) -> FaxReading {
    let tag = match (despeckle, deskew) {
        (false, false) => "stored".to_string(),
        (true, false) => "despeckled".to_string(),
        (false, true) => "deskewed".to_string(),
        (true, true) => "despeckled-deskewed".to_string(),
    };
    let output = scratch.path.join(format!("fax-{tag}.json"));
    let mut command = Command::new(env!("CARGO_BIN_EXE_pdfextractor-cli"));
    command
        .args([
            "-i",
            source.to_str().expect("input path is utf-8"),
            "-o",
            output.to_str().expect("output path is utf-8"),
            "--ocr",
            "always",
        ])
        // Debug only when the log is part of the measurement: a deskewed run
        // names the angle it read.
        .env("RUST_LOG", if deskew { "debug" } else { "warn" })
        .env("OMP_THREAD_LIMIT", "1");
    // The pass is the default for a scanned page now, so the reading without
    // it asks for the page as stored.
    command.arg(if despeckle {
        "--ocr-despeckle"
    } else {
        "--ocr-no-despeckle"
    });
    if deskew {
        command.arg("--ocr-deskew");
    }
    let run = command.output().expect("spawn the CLI binary");
    assert!(
        run.status.success(),
        "{tag}: the CLI failed\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );

    let text = std::fs::read_to_string(&output)
        .unwrap_or_else(|e| panic!("{tag}: missing {}: {e}", output.display()));
    let doc: Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{tag}: output is not JSON: {e}"));
    assert_eq!(
        doc["pages"].as_object().map(|pages| pages.len()),
        Some(1),
        "{tag}: a fax page is one page"
    );

    let (recognized, width, height) = reading(&doc);
    let items: Vec<String> = doc["texts"]
        .as_array()
        .expect("a text list")
        .iter()
        .map(|item| normalized(item["text"].as_str().unwrap_or_default()))
        .collect();
    let exact = lines
        .iter()
        .filter(|line| items.contains(&normalized(line)))
        .count();
    let ((characters, _, _), (words, _, _)) = score(&lines.join(" "), &recognized);
    FaxReading {
        text: recognized,
        width,
        height,
        exact,
        characters,
        words,
        angle: logged_angle(&String::from_utf8_lossy(&run.stderr)),
    }
}

/// A fax page is bilevel at 200 dpi, and its page is a Group 3 stream. That is a
/// different page from every other fixture here — the others are colour or grey,
/// or a codec page binarised from a 150 dpi scan — so it is scored on its own
/// floor, twice: as stored, and after the pass that replaces the isolated pixels
/// a noisy line leaves.
///
/// **The gain today is zero.** Both readings are 8 of 8 lines at 100.0%
/// characters and words, so on a page that needs no cleaning the pass changes
/// nothing; the test pins that it may not change the reading for the worse. The
/// noise the pass is for is `fax_scan.png`, whose own test names the lines it
/// recovers.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn a_200_dpi_g3_fax_page_reads_to_its_floor() {
    let manifest_path = repository_root().join("test-data/manifests/fax_200dpi_g3.json");
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("missing {}: {e}", manifest_path.display())),
    )
    .unwrap_or_else(|e| panic!("{} is not JSON: {e}", manifest_path.display()));
    assert_eq!(manifest["dpi"], 200, "the fax resolution");
    assert!(
        manifest["encoding"]
            .as_str()
            .is_some_and(|encoding| encoding.contains("Group 3")),
        "the page's encoding: {}",
        manifest["encoding"]
    );
    let lines: Vec<String> = manifest["lines"]
        .as_array()
        .expect("the page's own lines")
        .iter()
        .map(|line| line.as_str().expect("a line").to_string())
        .collect();
    assert!(
        !lines.is_empty(),
        "a page with no ground truth cannot be scored"
    );

    let source = repository_root().join("test-data/fax_200dpi_g3.pdf");
    let bytes =
        std::fs::read(&source).unwrap_or_else(|e| panic!("missing {}: {e}", source.display()));
    assert!(
        bytes
            .windows(b"/CCITTFaxDecode".len())
            .any(|window| window == b"/CCITTFaxDecode"),
        "{} is not a CCITT stream",
        source.display()
    );
    assert!(
        bytes.windows(4).any(|window| window == b"/K 0"),
        "{} is not Group 3 one-dimensional",
        source.display()
    );

    let scratch = Scratch::new("fax");
    let stored = fax_reading(&scratch, &source, false, false, &lines);
    let despeckled = fax_reading(&scratch, &source, true, false, &lines);

    for (tag, reading) in [("as stored", &stored), ("despeckled", &despeckled)] {
        // 1654 x 2339 pixels at 200 dpi is an A4 page: 595.44 x 842.04 points.
        assert!(
            (reading.width - 595.44).abs() < 0.5 && (reading.height - 842.04).abs() < 0.5,
            "{tag}: the A4 page of a 200 dpi fax: {} x {}",
            reading.width,
            reading.height
        );
        assert!(
            reading.characters >= FAX_FLOOR.0 && reading.words >= FAX_FLOOR.1,
            "{tag}: {:.1}% characters, {:.1}% words — floor {:.1}% / {:.1}%\n  \
             expected: {}\n  read:     {}",
            reading.characters * 100.0,
            reading.words * 100.0,
            FAX_FLOOR.0 * 100.0,
            FAX_FLOOR.1 * 100.0,
            normalized(&lines.join(" ")),
            normalized(&reading.text),
        );
        assert!(
            reading.exact > 0,
            "{tag}: no line was read exactly from: {}",
            normalized(&reading.text)
        );
    }

    let (stored_text, stored_exact, stored_characters) =
        (&stored.text, stored.exact, stored.characters);
    let (despeckled_text, despeckled_exact, despeckled_characters) =
        (&despeckled.text, despeckled.exact, despeckled.characters);
    println!("\nfax page (200 dpi, Group 3) — {} lines", lines.len());
    for (tag, exact, characters, text) in [
        ("as stored", stored_exact, stored_characters, stored_text),
        (
            "despeckled",
            despeckled_exact,
            despeckled_characters,
            despeckled_text,
        ),
    ] {
        println!(
            "  {tag:<11} {exact:>2}/{:<2} {:>6.1}%  {}",
            lines.len(),
            characters * 100.0,
            normalized(text)
        );
    }
    println!(
        "the pass's gain: {} line(s), {:+.2} character points",
        despeckled_exact as i64 - stored_exact as i64,
        (despeckled_characters - stored_characters) * 100.0,
    );

    assert!(
        despeckled_exact >= stored_exact,
        "the despeckle pass lost a line: as stored {stored_exact}/{}, despeckled \
         {despeckled_exact}/{}\n  as stored: {}\n  despeckled: {}",
        lines.len(),
        lines.len(),
        normalized(stored_text),
        normalized(despeckled_text),
    );
}

/// The fax page with the pixels a line drops: 0.30% of the page's pixels are
/// flipped, one bit each, by a fixed generator (`make_noisy_fax_page.py`).
///
/// The noise costs the stored reading two lines: Tesseract finds a `;` after
/// `Supplies` and a `.` after `12345`, because a drop beside a glyph is not an
/// isolated pixel and the neighbour rule keeps it. The small-ink rule removes a
/// blob of one or two pixels, which is the size a drop has, and the lines come
/// back exact. The clean page's own test pins that the pass does not cost a
/// reading where there is nothing to clean.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn a_noisy_200_dpi_g3_page_is_cleaned_by_the_pass() {
    let manifest_path = repository_root().join("test-data/manifests/fax_200dpi_g3_noisy.json");
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("missing {}: {e}", manifest_path.display())),
    )
    .unwrap_or_else(|e| panic!("{} is not JSON: {e}", manifest_path.display()));
    assert_eq!(manifest["dpi"], 200, "the fax resolution");
    let lines: Vec<String> = manifest["lines"]
        .as_array()
        .expect("the page's own lines")
        .iter()
        .map(|line| line.as_str().expect("a line").to_string())
        .collect();
    assert_eq!(lines.len(), 8, "the fax page's eight lines");

    let source = repository_root().join("test-data/fax_200dpi_g3_noisy.pdf");
    let bytes =
        std::fs::read(&source).unwrap_or_else(|e| panic!("missing {}: {e}", source.display()));
    assert!(
        bytes
            .windows(b"/Decode [1 0]".len())
            .any(|window| window == b"/Decode [1 0]"),
        "{} must declare the inversion the fax stream is written with",
        source.display()
    );

    let scratch = Scratch::new("noisy-fax");
    let stored = fax_reading(&scratch, &source, false, false, &lines);
    let despeckled = fax_reading(&scratch, &source, true, false, &lines);

    let (stored_text, stored_exact, stored_characters, stored_words) =
        (&stored.text, stored.exact, stored.characters, stored.words);
    let (despeckled_text, despeckled_exact, despeckled_characters, despeckled_words) = (
        &despeckled.text,
        despeckled.exact,
        despeckled.characters,
        despeckled.words,
    );
    println!(
        "\nnoisy fax page (200 dpi, Group 3, 0.30% flipped) — {} lines",
        lines.len()
    );
    for (tag, exact, characters, words, text) in [
        (
            "as stored",
            stored_exact,
            stored_characters,
            stored_words,
            stored_text,
        ),
        (
            "despeckled",
            despeckled_exact,
            despeckled_characters,
            despeckled_words,
            despeckled_text,
        ),
    ] {
        println!(
            "  {tag:<11} {exact:>2}/{:<2} {:>6.1}%c {:>6.1}%w  {}",
            lines.len(),
            characters * 100.0,
            words * 100.0,
            normalized(text)
        );
    }

    // The fixture is only worth keeping where the noise shows: a reading of
    // 100% as stored means the page is too clean to test the pass.
    assert!(
        stored_characters < 0.995,
        "the noise no longer costs the stored reading anything: {:.1}%",
        stored_characters * 100.0
    );
    assert!(
        despeckled_characters >= FAX_FLOOR.0 && despeckled_words >= FAX_FLOOR.1,
        "despeckled: {:.1}% characters, {:.1}% words — floor {:.1}% / {:.1}%\n  \
         expected: {}\n  read:     {}",
        despeckled_characters * 100.0,
        despeckled_words * 100.0,
        FAX_FLOOR.0 * 100.0,
        FAX_FLOOR.1 * 100.0,
        normalized(&lines.join(" ")),
        normalized(despeckled_text),
    );
    assert!(
        despeckled_exact > stored_exact,
        "the pass gained no line: as stored {stored_exact}/{}, despeckled \
         {despeckled_exact}/{}\n  as stored: {}\n  despeckled: {}",
        lines.len(),
        lines.len(),
        normalized(stored_text),
        normalized(despeckled_text),
    );
    assert!(
        despeckled_characters >= stored_characters && despeckled_words >= stored_words,
        "the despeckle pass read fewer characters or words: {:.1}% / {:.1}% against \
         {:.1}% / {:.1}%",
        despeckled_characters * 100.0,
        despeckled_words * 100.0,
        stored_characters * 100.0,
        stored_words * 100.0,
    );
}

/// The fax page turned 1.0 degree on the platen (`make_skewed_fax_page.py`).
///
/// C245 measured this page and refused it: the estimator read the 1.0 degree
/// turn as **8.75 degrees**, so `--ocr-deskew` turned the page past flat and its
/// header lines merged. The cause was the estimate's point budget, a regular
/// step across the pixel grid that beat against the shear; stepping through the
/// ink list instead reads 1.0. This page pins both halves: the logged angle is
/// within half a degree of the page's own turn, and turning the page flat keeps
/// the lines it was read from.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn a_slightly_turned_fax_page_is_read_and_turned_flat() {
    let manifest_path = repository_root().join("test-data/manifests/fax_200dpi_g3_skewed.json");
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("missing {}: {e}", manifest_path.display())),
    )
    .unwrap_or_else(|e| panic!("{} is not JSON: {e}", manifest_path.display()));
    assert_eq!(manifest["dpi"], 200, "the fax resolution");
    let turned = manifest["skew_degrees"]
        .as_f64()
        .expect("the page's own turn");
    assert!(
        (turned - 1.0).abs() < 1e-9,
        "the fixture is the small turn C245 measured, not {turned} degrees"
    );
    let lines: Vec<String> = manifest["lines"]
        .as_array()
        .expect("the page's own lines")
        .iter()
        .map(|line| line.as_str().expect("a line").to_string())
        .collect();
    assert_eq!(lines.len(), 8, "the fax page's eight lines");

    let source = repository_root().join("test-data/fax_200dpi_g3_skewed.pdf");
    let bytes =
        std::fs::read(&source).unwrap_or_else(|e| panic!("missing {}: {e}", source.display()));
    for marker in ["/CCITTFaxDecode", "/Decode [1 0]"] {
        assert!(
            bytes
                .windows(marker.len())
                .any(|window| window == marker.as_bytes()),
            "{} must declare {marker}",
            source.display()
        );
    }

    let scratch = Scratch::new("skewed-fax");
    let stored = fax_reading(&scratch, &source, false, false, &lines);
    let deskewed = fax_reading(&scratch, &source, false, true, &lines);

    println!(
        "\nturned fax page (200 dpi, Group 3, {turned} degrees) — {} lines",
        lines.len()
    );
    for (tag, reading) in [("as stored", &stored), ("deskewed", &deskewed)] {
        println!(
            "  {tag:<11} {:>2}/{:<2} {:>6.1}%c {:>6.1}%w  {}",
            reading.exact,
            lines.len(),
            reading.characters * 100.0,
            reading.words * 100.0,
            normalized(&reading.text)
        );
    }

    // The reading the pass logged is the page's own turn. This is the C245
    // defect in one number: 8.75 for a 1.0 degree page turned it past flat.
    let angle = deskewed.angle.unwrap_or_else(|| {
        panic!(
            "deskew turned nothing, so it measured no tilt: {}",
            normalized(&deskewed.text)
        )
    });
    assert!(
        (angle - turned).abs() <= 0.5,
        "a {turned} degree page was read as {angle:.2} degrees and turned by it\n  \
         as stored: {}\n  deskewed:  {}",
        normalized(&stored.text),
        normalized(&deskewed.text),
    );

    // The page keeps the A4 grid of the fax, so the boxes map back onto it.
    assert!(
        (deskewed.width - 595.44).abs() < 0.5 && (deskewed.height - 842.04).abs() < 0.5,
        "the deskewed page is still the A4 fax page: {} x {}",
        deskewed.width,
        deskewed.height
    );
    assert!(
        deskewed.characters >= FAX_FLOOR.0 && deskewed.words >= FAX_FLOOR.1,
        "deskewed: {:.1}% characters, {:.1}% words — floor {:.1}% / {:.1}%\n  \
         expected: {}\n  read:     {}",
        deskewed.characters * 100.0,
        deskewed.words * 100.0,
        FAX_FLOOR.0 * 100.0,
        FAX_FLOOR.1 * 100.0,
        normalized(&lines.join(" ")),
        normalized(&deskewed.text),
    );
    // The turn is small enough that Tesseract already reads the page as stored;
    // the pass may not cost a line. Before the fix it cost four.
    assert!(
        deskewed.exact >= stored.exact,
        "the turn lost a line: as stored {}/{}, deskewed {}/{}\n  as stored: {}\n  \
         deskewed:  {}",
        stored.exact,
        lines.len(),
        deskewed.exact,
        lines.len(),
        normalized(&stored.text),
        normalized(&deskewed.text),
    );
}

/// The fax page turned 2.0 degrees (`make_skewed_fax_page.py`).
///
/// The deskewed page must be clean, and no worse than the page as stored. No line
/// count is held: the pass may read the page as stored or better, and a reading that
/// improves the stored page still passes.
///
/// As stored the reading invents an `ee` beside `fax` and holds 97.7% of the page's
/// characters; turning the page flat removes it and holds 100.0%, with 8 of 8 lines both
/// ways. Neither number is held as a gain: a later reading that removes the `ee` from the
/// stored page improves that page, and this test still passes. C249 measured why the pair
/// was unstable — the recogniser reports the same type at two sizes because the deskew
/// moves the box it measured — and the OCR label rule (C264) now separates it.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn a_two_degree_fax_page_is_clean_and_no_worse_when_deskewed() {
    let manifest_path = repository_root().join("test-data/manifests/fax_200dpi_g3_skewed_2.json");
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("missing {}: {e}", manifest_path.display())),
    )
    .unwrap_or_else(|e| panic!("{} is not JSON: {e}", manifest_path.display()));
    assert_eq!(manifest["dpi"], 200, "the fax resolution");
    let turned = manifest["skew_degrees"]
        .as_f64()
        .expect("the page's own turn");
    assert!(
        (turned - 2.0).abs() < 1e-9,
        "the fixture is the 2.0 degree turn, not {turned} degrees"
    );
    let lines: Vec<String> = manifest["lines"]
        .as_array()
        .expect("the page's own lines")
        .iter()
        .map(|line| line.as_str().expect("a line").to_string())
        .collect();
    assert_eq!(lines.len(), 8, "the fax page's eight lines");

    let source = repository_root().join("test-data/fax_200dpi_g3_skewed_2.pdf");
    let scratch = Scratch::new("skewed-fax-2");
    let stored = fax_reading(&scratch, &source, false, false, &lines);
    let deskewed = fax_reading(&scratch, &source, false, true, &lines);

    println!(
        "\nturned fax page (200 dpi, Group 3, {turned} degrees) — {} lines",
        lines.len()
    );
    for (tag, reading) in [("as stored", &stored), ("deskewed", &deskewed)] {
        println!(
            "  {tag:<11} {:>2}/{:<2} {:>6.1}%c {:>6.1}%w  {}",
            reading.exact,
            lines.len(),
            reading.characters * 100.0,
            reading.words * 100.0,
            normalized(&reading.text)
        );
    }

    let angle = deskewed.angle.unwrap_or_else(|| {
        panic!(
            "deskew turned nothing, so it measured no tilt: {}",
            normalized(&deskewed.text)
        )
    });
    assert!(
        (angle - turned).abs() <= 0.5,
        "a {turned} degree page was read as {angle:.2} degrees and turned by it"
    );
    // Both readings have a floor of their own, because a difference alone is blind to
    // a page that falls on both sides: the stored reading at 90% still leaves the
    // deskewed one a point ahead. The stored floor is the one C248 measured — 97.7%
    // today — and the deskewed page also holds the fax floor below.
    assert!(
        stored.characters >= 0.96 && deskewed.characters >= 0.99,
        "the readings' own floors: as stored {:.1}%, deskewed {:.1}%",
        stored.characters * 100.0,
        deskewed.characters * 100.0,
    );
    // The pass may not lose a character or a word, whatever it gains. A later reading
    // that removes the stored page's spurious `ee` improves the stored page rather than
    // failing this test.
    assert!(
        deskewed.characters >= stored.characters && deskewed.words >= stored.words,
        "the turn read less than the page as stored: as stored {:.1}%c / {:.1}%w, deskewed \
         {:.1}%c / {:.1}%w\n  as stored: {}\n  deskewed:  {}",
        stored.characters * 100.0,
        stored.words * 100.0,
        deskewed.characters * 100.0,
        deskewed.words * 100.0,
        normalized(&stored.text),
        normalized(&deskewed.text),
    );
    assert!(
        deskewed.characters >= FAX_FLOOR.0 && deskewed.words >= FAX_FLOOR.1,
        "deskewed: {:.1}% characters, {:.1}% words — floor {:.1}% / {:.1}%",
        deskewed.characters * 100.0,
        deskewed.words * 100.0,
        FAX_FLOOR.0 * 100.0,
        FAX_FLOOR.1 * 100.0,
    );
}

/// The turn and the ground-truth lines a fax manifest names.
fn fax_manifest(path: &str) -> (f64, Vec<String>) {
    let manifest_path = repository_root().join(path);
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("missing {}: {e}", manifest_path.display())),
    )
    .unwrap_or_else(|e| panic!("{} is not JSON: {e}", manifest_path.display()));
    let turned = manifest["skew_degrees"]
        .as_f64()
        .expect("the page's own turn");
    let lines = manifest["lines"]
        .as_array()
        .expect("the page's own lines")
        .iter()
        .map(|line| line.as_str().expect("a line").to_string())
        .collect();
    (turned, lines)
}

/// The fax page at the turns below the gain: 0.8, 1.2 and 1.5 degrees, pinned at
/// what they read today.
///
/// C248 measured these six readings as 8/8, 6/8, 6/8, 6/8, 6/8, 6/8: a joined pair is
/// one item, so the line count fell while every character was still read. The OCR label
/// rule (C264) separates the `Date:` and `Pages:` pair, and every reading is now 8 of 8.
/// This test fails by name when a reading changes. The pass also may not cost a word or
/// a character at any of the three.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn the_smaller_turns_read_their_recorded_lines() {
    let scratch = Scratch::new("small-turns");
    let mut failures = Vec::new();
    // `(manifest, page, lines as stored, lines deskewed)`. Every turn reads all eight
    // lines both ways: the OCR label rule separates the `Date:` and `Pages:` pair, and
    // a count below 8 is a join that came back.
    for (manifest, stem, stored_lines, deskewed_lines) in [
        (
            "test-data/manifests/fax_200dpi_g3_skewed_08.json",
            "fax_200dpi_g3_skewed_08.pdf",
            8,
            8,
        ),
        (
            "test-data/manifests/fax_200dpi_g3_skewed_12.json",
            "fax_200dpi_g3_skewed_12.pdf",
            8,
            8,
        ),
        (
            "test-data/manifests/fax_200dpi_g3_skewed_15.json",
            "fax_200dpi_g3_skewed_15.pdf",
            8,
            8,
        ),
    ] {
        let (turned, lines) = fax_manifest(manifest);
        let source = repository_root().join("test-data").join(stem);
        let stored = fax_reading(&scratch, &source, false, false, &lines);
        let deskewed = fax_reading(&scratch, &source, false, true, &lines);
        println!(
            "\nturned fax page ({turned} degrees) — {} lines",
            lines.len()
        );
        for (tag, reading) in [("as stored", &stored), ("deskewed", &deskewed)] {
            println!(
                "  {tag:<11} {:>2}/{:<2} {:>6.1}%c {:>6.1}%w  {}",
                reading.exact,
                lines.len(),
                reading.characters * 100.0,
                reading.words * 100.0,
                normalized(&reading.text)
            );
        }
        let angle = deskewed.angle.unwrap_or(-999.0);
        if (angle - turned).abs() > 0.5 {
            failures.push(format!(
                "{turned} degrees: the pass read {angle:.2} and turned by it"
            ));
        }
        if stored.exact != stored_lines || deskewed.exact != deskewed_lines {
            failures.push(format!(
                "{turned} degrees: stored {}/{}, deskewed {}/{} — recorded {stored_lines}/{n} \
                 and {deskewed_lines}/{n}; the reading changed, so re-pin this row if it is \
                 better",
                stored.exact,
                lines.len(),
                deskewed.exact,
                lines.len(),
                n = lines.len(),
            ));
        }
        if deskewed.words + 1e-9 < stored.words || deskewed.characters + 1e-9 < stored.characters {
            failures.push(format!(
                "{turned} degrees: the pass lost a word or a character: as stored \
                 {:.1}%c / {:.1}%w, deskewed {:.1}%c / {:.1}%w",
                stored.characters * 100.0,
                stored.words * 100.0,
                deskewed.characters * 100.0,
                deskewed.words * 100.0,
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "the deskew pass did not read the small turns as recorded:\n\n{}",
        failures.join("\n\n")
    );
}

/// Convert one of the photographed pages through the real binary and return
/// its JSON.
fn convert_photo(scratch: &Scratch, file: &str) -> Value {
    let source = repository_root().join("test-data/photos").join(file);
    assert!(source.is_file(), "missing {}", source.display());
    let output = scratch.path.join(format!("{file}.json"));

    let run = Command::new(env!("CARGO_BIN_EXE_pdfextractor-cli"))
        .args([
            "-i",
            source.to_str().expect("input path is utf-8"),
            "-o",
            output.to_str().expect("output path is utf-8"),
            "--ocr",
            "auto",
        ])
        .env("RUST_LOG", "warn")
        .output()
        .expect("spawn the CLI binary");
    assert!(
        run.status.success(),
        "{file}: the CLI failed\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );

    let text = std::fs::read_to_string(&output)
        .unwrap_or_else(|e| panic!("{file}: missing {}: {e}", output.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{file}: output is not JSON: {e}"))
}

/// The recognised text and the page size of a converted photograph.
fn reading(doc: &Value) -> (String, f64, f64) {
    let size = &doc["pages"]["1"]["size"];
    let width = size["width"].as_f64().expect("a width");
    let height = size["height"].as_f64().expect("a height");
    let text = doc["texts"]
        .as_array()
        .expect("a text list")
        .iter()
        .map(|item| item["text"].as_str().unwrap_or_default())
        .collect::<Vec<_>>()
        .join(" ");
    (text, width, height)
}

/// Every text box is horizontal and inside the page: the only way for a scan
/// to satisfy both is for recognition to have seen upright pixels, measured on
/// the upright page.
fn assert_upright_boxes(doc: &Value, width: f64, height: f64) {
    for item in doc["texts"].as_array().expect("a text list") {
        let bbox = &item["prov"][0]["bbox"];
        let (l, t, r, b) = (
            bbox["l"].as_f64().unwrap(),
            bbox["t"].as_f64().unwrap(),
            bbox["r"].as_f64().unwrap(),
            bbox["b"].as_f64().unwrap(),
        );
        assert!(
            r - l > b - t,
            "a sideways line box was scaled with the stored grid: {bbox}"
        );
        assert!(
            l >= 0.0 && t >= 0.0 && r <= width + 0.5 && b <= height + 0.5,
            "box outside the page: {bbox}"
        );
    }
}

/// A camera held sideways stores the page on its side and says in EXIF how far
/// to turn it back — a tag Tesseract's own loader does not read. The reading
/// has to turn the pixels first, or the lines come back as noise; this pins
/// that turn and the portrait page the lines are measured on.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn a_sideways_camera_scan_is_read_upright() {
    let scratch = Scratch::new("rotated");
    let doc = convert_photo(&scratch, "06_rotated.jpg");

    // The stored grid is 1754 x 1240; EXIF orientation 6 makes the page A4
    // portrait, the same size as the other photographed pages.
    let (recognized, width, height) = reading(&doc);
    assert!(
        width < height,
        "the page is portrait, not the stored landscape grid: {width} x {height}"
    );
    assert!(
        (width - 595.2).abs() < 0.5 && (height - 841.92).abs() < 0.5,
        "the A4 page of a 150 dpi scan: {width} x {height}"
    );
    for line in [
        "ACME SUPPLIES",
        "Invoice 12345",
        "Total Due 42.50",
        "Thank you for your business.",
    ] {
        assert!(
            recognized.contains(line),
            "missing {line:?} in the reading: {recognized}"
        );
    }
    assert_upright_boxes(&doc, width, height);
}

/// A page with **no EXIF tag** says nothing about which way up it is, and
/// Tesseract reads the stored pixels whatever they show. The detector has to
/// find the quarter turn from the pixels alone, and the page, its boxes and the
/// pixels the engine saw all have to agree on the upright page.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn a_sideways_scan_with_no_exif_tag_is_read_upright() {
    let scratch = Scratch::new("untagged");
    let source = repository_root().join("test-data/photos/07_sideways.jpg");
    let bytes = std::fs::read(&source).expect("read the fixture");
    assert!(
        !bytes.windows(6).any(|window| window == b"Exif\0\0"),
        "{} carries an EXIF tag, so it does not test detection",
        source.display()
    );

    let doc = convert_photo(&scratch, "07_sideways.jpg");
    let (recognized, width, height) = reading(&doc);

    // The stored grid is 1754 x 1240 — landscape — and the page that comes
    // back is A4 portrait, the same as the tagged page beside it.
    assert!(
        width < height,
        "the stored landscape grid was not turned: {width} x {height}"
    );
    assert!(
        (width - 595.2).abs() < 0.5 && (height - 841.92).abs() < 0.5,
        "the A4 page of a 150 dpi scan: {width} x {height}"
    );
    for line in [
        "ACME SUPPLIES",
        "Invoice 12345",
        "Total Due 42.50",
        "Thank you for your business.",
    ] {
        assert!(
            recognized.contains(line),
            "missing {line:?} in the reading: {recognized}"
        );
    }
    assert_upright_boxes(&doc, width, height);
}

/// The half turn has no tag either, and it is the harder one: upside-down text
/// still has horizontal baselines, so Tesseract reads it as other words rather
/// than as a page that needs turning.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn an_upside_down_scan_with_no_exif_tag_is_read_upright() {
    let scratch = Scratch::new("upside-down");
    let source = repository_root().join("test-data/photos/08_upside_down.png");
    let bytes = std::fs::read(&source).expect("read the fixture");
    assert!(
        !bytes.windows(6).any(|window| window == b"Exif\0\0"),
        "{} carries an EXIF tag, so it does not test detection",
        source.display()
    );

    let doc = convert_photo(&scratch, "08_upside_down.png");
    let (recognized, width, height) = reading(&doc);
    assert!(width < height, "the page is portrait: {width} x {height}");
    for line in [
        "CITY LIBRARY",
        "Opening hours",
        "Closed on public holidays",
        "Please return books on time.",
    ] {
        assert!(
            recognized.contains(line),
            "missing {line:?} in the reading: {recognized}"
        );
    }
    assert_upright_boxes(&doc, width, height);
}

/// The metric itself, on strings whose scores are countable by hand: a clean copy
/// holds everything, one substituted character costs exactly one character (and its
/// token one word), and a lost space costs two word edits because two tokens became
/// one: a deletion and a substitution.
#[test]
fn the_score_counts_characters_and_words_as_documented() {
    let ((characters, char_errors, _), (words, word_errors, _)) =
        score("Total Due 42.50", "Total Due 42.50");
    assert_eq!(
        (characters, char_errors, words, word_errors),
        (1.0, 0, 1.0, 0)
    );

    let ((characters, char_errors, _), (words, word_errors, _)) =
        score("Total Due 42.50", "Total Due 42.5O");
    assert_eq!(char_errors, 1);
    assert!((characters - 14.0 / 15.0).abs() < 1e-9, "{characters}");
    // The changed character also makes its *word* wrong, though the other two
    // tokens still count.
    assert_eq!(word_errors, 1);
    assert!((words - 2.0 / 3.0).abs() < 1e-9, "{words}");

    let ((characters, _, _), (words, word_errors, _)) =
        score("Please return books", "Please returnbooks");
    assert!(characters <= 1.0);
    assert_eq!(
        word_errors, 2,
        "a lost space deletes one token and merges another"
    );
    assert!((words - 1.0 / 3.0).abs() < 1e-9, "{words}");

    let ((characters, _, _), (words, _, _)) = score("abc", "");
    assert_eq!((characters, words), (0.0, 0.0));
}

/// Convert one page through the real binary and return its JSON.
fn convert_path(scratch: &Scratch, source: &Path, tag: &str) -> Value {
    let output = scratch.path.join(format!("{tag}.json"));
    let run = Command::new(env!("CARGO_BIN_EXE_pdfextractor-cli"))
        .args(["-i", source.to_str().expect("a UTF-8 path")])
        .args(["-o", output.to_str().expect("a UTF-8 path")])
        .args(["--ocr", "always"])
        .env("RUST_LOG", "warn")
        .env("OMP_THREAD_LIMIT", "1")
        .output()
        .expect("spawn the CLI binary");
    assert!(
        run.status.success(),
        "{tag}: the CLI failed\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let text = std::fs::read_to_string(&output)
        .unwrap_or_else(|e| panic!("{tag}: missing {}: {e}", output.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{tag}: output is not JSON: {e}"))
}

/// A page that is noisy **and** skewed (`make_damaged_fax_pages.py`).
///
/// The two passes were measured one at a time: the noisy page is straight, the
/// skewed page is clean. A fax is both, and the reader's order is fixed — turn, then
/// remove specks, then turn flat — so the saved page is the one where a speck the
/// turn softened is the second pass's problem and a line the turn moved is the
/// third's.
///
/// **The gain is the two passes together.** Read as stored, the page carries a
/// stray `ee` beside `FAX` and a `.` after `Supplies`; either pass alone leaves one
/// of the two, and both together read the page's eight lines exactly.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn a_page_that_is_noisy_and_skewed_is_cleaned_by_both_passes() {
    let manifest_path =
        repository_root().join("test-data/manifests/fax_200dpi_g3_noisy_skewed.json");
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("missing {}: {e}", manifest_path.display())),
    )
    .unwrap_or_else(|e| panic!("{} is not JSON: {e}", manifest_path.display()));
    assert_eq!(manifest["dpi"], 200, "the fax resolution");
    let turn = manifest["skew_degrees"].as_f64().expect("the page's turn");
    assert!(
        (turn - 1.5).abs() < 1e-9,
        "the page is the turn the skewed page uses, not {turn} degrees"
    );
    let noise = manifest["noise"].as_f64().expect("the page's noise");
    assert!(
        noise > 0.0 && noise < 0.01,
        "the page's speck density: {noise}"
    );
    let lines: Vec<String> = manifest["lines"]
        .as_array()
        .expect("the page's own lines")
        .iter()
        .map(|line| line.as_str().expect("a line").to_string())
        .collect();
    assert_eq!(lines.len(), 8, "the fax page's eight lines");

    let source = repository_root().join("test-data/fax_200dpi_g3_noisy_skewed.pdf");
    let scratch = Scratch::new("noisy-skewed");
    let stored = fax_reading(&scratch, &source, false, false, &lines);
    let despeckled = fax_reading(&scratch, &source, true, false, &lines);
    let deskewed = fax_reading(&scratch, &source, false, true, &lines);
    let both = fax_reading(&scratch, &source, true, true, &lines);

    println!(
        "\nnoisy, skewed fax page (200 dpi, Group 3) — {} lines",
        lines.len()
    );
    for (tag, reading) in [
        ("as stored", &stored),
        ("despeckled", &despeckled),
        ("deskewed", &deskewed),
        ("both", &both),
    ] {
        println!(
            "  {tag:<11} {:>2}/{:<2} {:>6.1}%c {:>6.1}%w  {}",
            reading.exact,
            lines.len(),
            reading.characters * 100.0,
            reading.words * 100.0,
            normalized(&reading.text)
        );
    }

    assert!(
        both.exact == lines.len(),
        "both passes: {} of {} lines read exactly — {}",
        both.exact,
        lines.len(),
        normalized(&both.text)
    );
    assert!(
        both.characters >= FAX_FLOOR.0 && both.words >= FAX_FLOOR.1,
        "both passes: {:.1}% characters, {:.1}% words — floor {:.1}% / {:.1}%\n  \
         expected: {}\n  read:     {}",
        both.characters * 100.0,
        both.words * 100.0,
        FAX_FLOOR.0 * 100.0,
        FAX_FLOOR.1 * 100.0,
        normalized(&lines.join(" ")),
        normalized(&both.text),
    );
    assert!(
        both.exact > stored.exact,
        "the passes gained no line: as stored {}/{} ({:.1}%), both {}/{} — a page that \
         needs the passes is the fixture's point\n  as stored: {}",
        stored.exact,
        lines.len(),
        stored.characters * 100.0,
        both.exact,
        lines.len(),
        normalized(&stored.text),
    );
    assert!(
        both.angle.is_some(),
        "the deskew pass read no angle on a page turned {turn} degrees"
    );
}

/// The clean page with 2.05% of its scanlines cut out
/// (`make_damaged_fax_pages.py`): what a fax line does when it falters.
///
/// A lost row is not a lost pixel, and no pass can recover it: the page still reads
/// as eight lines, one of them short a character (`Invoice 12345` → `Invoice
/// 123245`), and the despeckle pass — which removes isolated blobs — changes
/// nothing about that. The test holds the reading where the damage leaves it and
/// pins that the pass neither repairs nor worsens it, so a later rule that does
/// change this page has to say so here.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn a_lost_scanline_costs_a_character_and_no_pass_brings_it_back() {
    let manifest_path =
        repository_root().join("test-data/manifests/fax_200dpi_g3_dropped_rows.json");
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("missing {}: {e}", manifest_path.display())),
    )
    .unwrap_or_else(|e| panic!("{} is not JSON: {e}", manifest_path.display()));
    assert_eq!(manifest["dpi"], 200, "the fax resolution");
    let dropped = manifest["dropped_row_pairs"]
        .as_u64()
        .expect("the page's damage");
    assert!(dropped > 0, "a page with no lost row tests nothing");
    let lines: Vec<String> = manifest["lines"]
        .as_array()
        .expect("the page's own lines")
        .iter()
        .map(|line| line.as_str().expect("a line").to_string())
        .collect();

    let source = repository_root().join("test-data/fax_200dpi_g3_dropped_rows.pdf");
    let scratch = Scratch::new("dropped-rows");
    let stored = fax_reading(&scratch, &source, false, false, &lines);
    let despeckled = fax_reading(&scratch, &source, true, false, &lines);

    println!("\ndropped-row fax page (200 dpi, Group 3, {dropped} pairs of rows cut out)");
    for (tag, reading) in [("as stored", &stored), ("despeckled", &despeckled)] {
        println!(
            "  {tag:<11} {:>2}/{:<2} {:>6.1}%c {:>6.1}%w  {}",
            reading.exact,
            lines.len(),
            reading.characters * 100.0,
            reading.words * 100.0,
            normalized(&reading.text)
        );
    }

    assert!(
        stored.exact + 1 == lines.len(),
        "the damage costs one line, not {}: {}",
        lines.len() - stored.exact,
        normalized(&stored.text)
    );
    // One character and one word: the digit the lost row cut out of `12345`.
    assert!(
        stored.characters >= 0.98 && stored.words >= 0.95,
        "a lost scanline is a character, not a lost page: {:.1}% / {:.1}%",
        stored.characters * 100.0,
        stored.words * 100.0
    );
    assert_eq!(
        normalized(&despeckled.text),
        normalized(&stored.text),
        "the despeckle pass changed a page whose damage is a lost row, not a speck"
    );
}

/// A scanned page in two columns (`make_photo_corpus.py`'s `10_columns.png`).
///
/// This is C17a's column model measured on OCR for the first time, and the reading
/// is what that model would replace: the four lines a column shares a baseline with
/// the other column's are read as one item each, so eight column lines are five
/// items — the heading, two spliced pairs and two whole lines. The note is C125's
/// A page set in two columns is cut at the band between them before
/// recognition, so each printed line is one item (C290). Tesseract returns one
/// line per row, which used to give five items for nine lines, two of them
/// holding a left line and the right line beside it.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn a_scanned_two_column_page_is_read_as_whole_lines() {
    let source = repository_root().join("test-data/photos/10_columns.png");
    let scratch = Scratch::new("columns");
    let doc = convert_path(&scratch, &source, "columns");
    let items: Vec<String> = doc["texts"]
        .as_array()
        .expect("a text list")
        .iter()
        .map(|item| normalized(item["text"].as_str().unwrap_or_default()))
        .collect();

    let expected = [
        "harbour logistics",
        "the north gate opens at six and closes at",
        "ten. drivers sign in at the gatehouse and",
        "collect a badge before entering the yard.",
        "a safety briefing runs every monday in",
        "room twelve, and attendance is recorded.",
        "loads over twenty tonnes use the west",
        "entrance, where the weighbridge stands.",
        "report damage to the duty manager.",
    ];
    println!(
        "\ntwo-column scanned page — {} item(s) for nine lines",
        items.len()
    );
    for item in &items {
        println!("    {item}");
    }

    assert_eq!(
        items, expected,
        "the two-column page's reading moved: the nine printed lines, column by \n         column"
    );
    // No item may hold a line of each column: that is the splice the cut removes.
    let spliced = items
        .iter()
        .filter(|item| {
            item.contains("closes at room twelve") || item.contains("gatehouse and loads")
        })
        .count();
    assert_eq!(spliced, 0, "a spliced item is back: {items:?}");
}

/// Convert one page with the flags given, and return its JSON and its bytes.
fn convert(scratch: &Scratch, tag: &str, source: &str, args: &[&str]) -> (Value, Vec<u8>) {
    let path = repository_root().join(source);
    let output = scratch.path.join(format!("{tag}.json"));
    let run = Command::new(env!("CARGO_BIN_EXE_pdfextractor-cli"))
        .args([
            "-i",
            path.to_str().expect("input path is utf-8"),
            "-o",
            output.to_str().expect("output path is utf-8"),
        ])
        .args(args)
        .env("RUST_LOG", "warn")
        .output()
        .expect("spawn the CLI binary");
    assert!(
        run.status.success(),
        "{source}: the CLI failed\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let bytes = std::fs::read(&output)
        .unwrap_or_else(|e| panic!("{source}: missing output {}: {e}", output.display()));
    let doc: Value = serde_json::from_slice(&bytes)
        .unwrap_or_else(|e| panic!("{source}: output is not JSON: {e}"));
    (doc, bytes)
}

/// The recognised text items, in reading order, as the output holds them.
fn items_of(doc: &Value) -> Vec<String> {
    doc["texts"]
        .as_array()
        .map(|texts| {
            texts
                .iter()
                .map(|item| item["text"].as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// The turned photograph, read with `--ocr-deskew` (C310).
///
/// Without the flag the softest page reads six items and one of them joins
/// `Saturday 10:00 to 16:00` to `Closed on public holidays`: a turn is what the
/// page needs and the flag is what asks for it. With the flag the page reads
/// five items, because the deskewed image makes those two lines stand apart.
/// Nothing else in the corpus pins that reading, so a change to the pass shows
/// here by name.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn the_turned_photo_reads_five_items_with_the_deskew_flag() {
    let scratch = Scratch::new("turned-photo");
    let (doc, _) = convert(
        &scratch,
        "05_photo",
        "test-data/photos/05_photo.jpg",
        &["--ocr", "auto", "--ocr-deskew"],
    );
    let items = items_of(&doc);
    let joined = items
        .iter()
        .map(|item| normalized(item))
        .collect::<Vec<_>>()
        .join(" / ");
    assert_eq!(
        items.len(),
        5,
        "the deskewed photo read {} item(s): {joined}",
        items.len()
    );
    assert_eq!(
        joined,
        "city library / opening hours / monday to friday 9:00 to 18:00 / saturday 10:00 \
         to 16:00 closed on public holidays / please return books on time.",
        "the deskewed photo's items moved"
    );
}

/// Every file written beside the corpus is in its manifest, or named as a page
/// written beside it on purpose (C310).
///
/// A page added to `photos/` without a manifest entry is a page no score, no
/// floor and no pin sees: it would sit in the folder and read however it likes.
/// The one excuse is the two-column page, which is held by its own test instead
/// of a floor (C290).
#[test]
fn every_page_written_beside_the_corpus_is_in_its_manifest() {
    /// The one page written beside the corpus and held by its own test (C290).
    const BESIDE: &[&str] = &["10_columns.png"];
    let directory = repository_root().join("test-data/photos");
    let documents = corpus();
    let listed: std::collections::BTreeSet<&str> = documents
        .iter()
        .map(|document| document.file.as_str())
        .collect();
    let unlisted: Vec<String> = std::fs::read_dir(&directory)
        .unwrap_or_else(|e| panic!("read {}: {e}", directory.display()))
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| !listed.contains(name.as_str()) && !BESIDE.contains(&name.as_str()))
        .filter(|name| name != "corpus.json" && name != "README.md")
        .collect();
    assert!(
        unlisted.is_empty(),
        "written beside the corpus and in no manifest: {unlisted:?}"
    );
    for document in &documents {
        assert!(
            repository_root().join(&document.path).is_file(),
            "the manifest names {} and {} does not exist",
            document.file,
            document.path
        );
    }
}

/// The same page read twice writes the same bytes (C310).
///
/// The reading is assembled on a pool, and the same page at two thread counts
/// has to come back identical: a hash order or a thread's completion order
/// would put the same words in a different sequence and change nothing else.
#[test]
#[cfg_attr(
    not(feature = "ocr"),
    ignore = "reads text by OCR: needs the `ocr` feature (Tesseract)"
)]
fn one_page_read_twice_writes_the_same_bytes() {
    let scratch = Scratch::new("twice");
    let (_, one) = convert(
        &scratch,
        "one",
        "test-data/photos/01_flat.png",
        &["--ocr", "auto", "--parallel", "1"],
    );
    let (_, many) = convert(
        &scratch,
        "many",
        "test-data/photos/01_flat.png",
        &["--ocr", "auto", "--parallel", "4"],
    );
    assert!(
        one == many,
        "the same page read at two thread counts wrote {} and {} bytes",
        one.len(),
        many.len()
    );
}
