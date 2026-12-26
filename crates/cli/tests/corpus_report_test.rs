//! The Compare mode over the whole corpus, worst first.
//!
//! `compare_test.rs` looks a few documents over closely; this looks at every
//! document the corpus has a reference for, **in one pass**: a single CLI run
//! over the documents this machine can measure — copied into one folder, so a
//! document it leaves out is never handed to the CLI at all, and *which* those are
//! is the gate's own question, asked of each file's bytes rather than of the name
//! it was saved under — then `diff::compare_document`, the function the window
//! itself calls, for each document, one after another. The point is the order of
//! the output: worst first, so the documents worth a look are at the top of the
//! table rather than buried in 37 rows.
//!
//! It ranks rather than judges: the golden suite is the authority on whether a
//! reading is good enough, and this shows what each document's panel would hold.
//! What it asserts is that the summary is *complete* — every reference in
//! `test-data/golden/docling` was compared, every tally adds up to the rows sent,
//! and no document quietly fell out of the run, because a report missing a
//! document is worse than no report — and nothing got **worse**.
//!
//! The second of those is a ratchet. The numbers a run measured are kept in the
//! repository (`test-data/golden/compare-baseline.json`, one entry per document),
//! and a document whose panel now says more `differs`, more one-sided rows, fewer
//! of the reference's characters, or fewer of its items the panel answered as
//! places than that file remembers fails this test and names itself and the count:
//! a change that helps one document and quietly harms another therefore cannot pass. Accepting a trade is a deliberate act —
//! the update below — and the diff of the baseline file is then the argument for
//! it, in front of the reviewer who reads the baseline beside the change.
//!
//! A second file beside it remembers the corpus's **headings**, one count per document:
//! how many of the reference's heading items the reading met with a heading label. That is
//! the figure the Docling suite holds its own documents to (`HEADING_FLOORS`), over every
//! document the corpus has a reference for — a document whose count falls below the file
//! fails this test, so "no document lost a heading" is this one command rather than a
//! script kept beside the run. It is rewritten with `HEADING_BASELINE=update`, on its own:
//! a row trade and a heading count are different arguments, and neither rewrites the
//! other's file.
//!
//! Run it with `--nocapture` to see the table:
//!
//! ```text
//! cargo test -p pdfextractor-cli --test corpus_report_test -- --nocapture
//! ```
//!
//! It lives in the CLI's package because it drives the CLI's binary, and that is
//! what makes the binary an artifact of the test: `CARGO_BIN_EXE_pdfextractor-cli`
//! is Cargo's own path to the build of the package being tested, so `cargo test`
//! rebuilds it from the tree before the run. A report that found
//! `target/debug/pdfextractor-cli` by hand instead measured whatever build was
//! left there — on a tree mid-change, the build from before the change — and a
//! revert could look like a regression, or a regression look like nothing.
//!
//! and with `CORPUS_BASELINE=update` to rewrite the baseline from a run — which
//! says "the panel is knowingly this much worse (or better)" and nothing else:
//!
//! ```text
//! CORPUS_BASELINE=update cargo test -p pdfextractor-cli --test corpus_report_test
//! ```
//!
//! The rule, the numbers it reads, and the *gate* that applies them are not written
//! here: they are [`diff::Numbers`], `Report::hold_to_floor` and [`gate::Session`], in
//! the library — the same Session the window's panel and the command line's
//! `--compare` mode hold their documents through, so the corpus gate, the panel and the
//! build gate are one gate rather than three that can drift. This run is measured the
//! way the baseline says it was measured (`--ocr never`), so the session holds every
//! document to every rule; a run measured otherwise would be held to the floor alone,
//! which is why the baseline's own recorded measurement is checked below before any
//! document is held.

use pdfextractor_formats::{detect, libreoffice, reads_through_libreoffice, Format};
use pdfextractor_ui::diff;
use pdfextractor_ui::gate;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Rows a document needs before its share is worth ranking.
///
/// A document of two blocks is either 0% or 100% disagreement, which says
/// nothing about the reading and everything about the document's size. Those are
/// listed below the table instead of above it.
const MIN_ROWS_TO_RANK: usize = 10;

/// The rows a panel lists (`diff::MAX_ROWS`), past which a document's rows were cut and
/// its per-page picture may hold items its rows no longer name.
const MAX_LISTED_ROWS: usize = 2000;

/// The environment variable that rewrites the baseline instead of checking it.
const BASELINE_UPDATE: &str = "CORPUS_BASELINE";

/// The environment variable that leaves the OCR rows out instead of failing when
/// this machine has no English OCR data. A row it leaves out is said so by name,
/// and the run ends by counting what it held, so a run that read 61 of 72 rows
/// cannot read as green.
const SCAN_SKIP: &str = "PDFE_OCR_SKIP_SCAN";

/// What a reader who opens the baseline file should know before changing it.
const BASELINE_NOTE: &str = "The Compare mode's numbers per document, as measured by crates/cli/tests/\
     corpus_report_test.rs over test-data/real with --ocr never — except one row: \
     `fax_200dpi_g3_skewed_2` has no text layer, so it is read with --ocr always --ocr-deskew and held \
     to our own reading of it in test-data/golden/ours. A machine without English OCR data leaves \
     that row out and keeps its entry. No document may get worse than this file: \
     more `differs`, more `oursOnly`/`theirsOnly`, a lower `agreement`, a lower reading order over ten \
     or more block pairs, a page count that moves either way, a form-widget count that moves either way, a styled-item count that moves either way, a furniture count that moves either way, fewer of the reference's placed items, or a form line placed as more rows (or \
     drawn as more page pictures) for the same items, or a lower answered or agreed count for a label \
     the file already knows, fails the test. Regenerate deliberately with CORPUS_BASELINE=update and let the diff of this file be the \
     argument. See test-data/golden/README.md.";

/// The environment variable that rewrites the heading baseline instead of checking it.
/// Separate from [`BASELINE_UPDATE`] on purpose: accepting a row trade says nothing about
/// the headings, and a heading count that rose is not a row trade to accept.
const HEADING_UPDATE: &str = "HEADING_BASELINE";

/// The repository's heading counts, beside the row baseline and the references.
const HEADING_BASELINE_FILE: &str = "heading-baseline.json";

/// The labels both readings use for a heading: a section's title, and the document's own.
const HEADING_LABELS: [&str; 2] = ["section_header", "title"];

/// What a reader who opens the heading baseline should know before changing it.
const HEADING_NOTE: &str =
    "The reference's headings each document's reading holds, as measured by \
     crates/cli/tests/corpus_report_test.rs over test-data/real with --ocr never. `kept` is the \
     number of the reference's heading items whose words one of our heading items carries (letters \
     and digits only, three or more of them); `theirs` is how many the reference wrote. A document \
     whose kept count falls below this file fails the test, so no change may lose a heading \
     anywhere in the corpus. Regenerate deliberately with HEADING_BASELINE=update and let the diff \
     of this file be the argument. See test-data/golden/README.md.";

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The command line binary this report measures.
///
/// `CARGO_BIN_EXE_pdfextractor-cli` is the path Cargo gives a test to its own
/// package's binary, and naming it is what makes the binary an artifact of this
/// test: `cargo test -p pdfextractor-cli --test corpus_report_test` builds it
/// from the tree first, so the report can never measure a build older than the
/// source it is reporting on. It lives in this package for that reason alone —
/// the variable does not exist anywhere else, and looking for
/// `target/debug/pdfextractor-cli` by hand made a stale build invisible.
///
/// `PDFEXTRACTOR_CLI` still names a binary explicitly, which is how one build is
/// measured against another; it is a deliberate choice, never a fallback.
fn locate_cli() -> PathBuf {
    if let Some(path) = std::env::var_os("PDFEXTRACTOR_CLI") {
        return PathBuf::from(path);
    }
    PathBuf::from(env!("CARGO_BIN_EXE_pdfextractor-cli"))
}

/// A scratch directory that removes itself.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Scratch {
        let path = std::env::temp_dir().join(format!("pdfe-corpus-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create the scratch directory");
        Scratch(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One document, reduced to what the table shows.
struct Line {
    name: String,
    rows: usize,
    same: usize,
    notation: usize,
    differs: usize,
    /// Rows where the reference's item (or the run of them) lies wholly inside one
    /// of our blocks: Docling cuts a paragraph into lines where we keep it whole.
    contained: usize,
    ours_only: usize,
    /// Of the rows only ours, the ones whose words stand wholly inside one item of the
    /// reference's: the boundary in another place rather than words we did not read.
    inside_ours: usize,
    theirs_only: usize,
    /// Of those, the rows whose reference item has no letters or digits in it at
    /// all (Docling writes an item per rule and per dotted line on a form) *and* was
    /// left one-sided: there is nothing in an item like that to be inside one of our
    /// blocks, so it can only stand alone — and after the placement rule below, only a
    /// document whose reading published no box at all, which is every flow format.
    theirs_only_without_letters: usize,
    /// Rows that stand for a *place* rather than a comparison: the reference's items have
    /// no letters in them at all, and our reading has no block they could be compared
    /// with, so the row says where they lie. Counted apart from `theirs_only`, which means
    /// text we did not read.
    placed: usize,
    /// The items of the reference those rows stand for: the items of one line of a form
    /// are one row, so this is the number a reader would otherwise have to add up from the
    /// rows, and the number that must not look like text we lost when `placed` falls. It
    /// is ratcheted as a floor of its own, because a proportional fall keeps the ratio of
    /// items to rows and a document whose form is answered no more at all is `0` for `0`.
    placed_items: usize,
    /// The boxes the per-page view draws: every placed item on the page it lies on. At
    /// least the items the rows name, and more where a long document's rows were cut to
    /// what a panel lists — the picture is built before the cut.
    placed_boxes: usize,
    /// The pages those boxes are drawn on, one picture each.
    placed_page_pictures: usize,
    joined: usize,
    /// Share of the reference's alphanumeric characters our reading also holds —
    /// the golden suite's own figure, so the two cannot drift apart.
    agreement: f64,
    /// The share of the blocks both readings have that they put in the same relative
    /// order, and how many blocks that was a share of — the count is what tells an
    /// agreeing order from a document with no order to disagree about.
    order: f64,
    order_pairs: usize,
    /// The pages each side published: ours, then the reference's. Held by the ratchet in
    /// both directions — a page lost is text gone and a page gained is a page invented.
    pages_ours: usize,
    pages_theirs: usize,
    /// The AcroForm widgets each side published: ours, then the reference's. Held by the
    /// ratchet in both directions, like the pages — a widget lost is a field our reading no
    /// longer emits and one gained is a field it invented.
    widgets_ours: usize,
    widgets_theirs: usize,
    /// The items each side set in a named style (Docling's `formatting` block): ours, then
    /// the reference's. Held by the ratchet in both directions, like the pages.
    formatted_ours: usize,
    formatted_theirs: usize,
    /// The items each side set as the page's furniture (`content_layer`), ours then the
    /// reference's: the one published cell C111 found real on both sides.
    furniture_ours: usize,
    furniture_theirs: usize,
    /// How each label fared, from [`diff::Summary::labels`]: the per-label precision and
    /// recall the panel shows and this table adds up over the corpus.
    labels: Vec<diff::LabelScore>,
    /// The reference's items no row answers at all, from [`diff::Summary::missing`].
    missing: Vec<diff::MissingLabel>,
    /// The gate's verdict on this document, in the words the panel refuses with and the
    /// command line fails with: the floor it fell through, when it fell. `None` on every
    /// document at or above the floor — and on one the session held to nothing, which
    /// the ratchet below names separately.
    floor: Option<String>,
}

impl Line {
    fn of(name: &str, report: &diff::Report) -> Line {
        // The document's numbers are the ratchet's own, from the same reduction the window
        // makes ([`diff::Numbers::of`]), so the table, the baseline and the panel cannot
        // come to disagree about what a document says. What is added here is the one
        // column the ratchet does not remember: how many of the reference's letterless
        // items are left one-sided, which is a reading of *this* run rather than a number
        // to hold the next one to.
        let numbers = diff::Numbers::of(report);
        Line {
            name: name.to_string(),
            rows: numbers.rows,
            same: numbers.same,
            notation: numbers.notation,
            differs: numbers.differs,
            contained: numbers.contained,
            ours_only: numbers.ours_only,
            inside_ours: numbers.inside_ours,
            theirs_only: numbers.theirs_only,
            theirs_only_without_letters: report
                .rows
                .iter()
                .filter(|row| row.verdict == diff::Verdict::TheirsOnly)
                .filter(|row| {
                    row.theirs
                        .iter()
                        .all(|block| !block.text.chars().any(char::is_alphanumeric))
                })
                .count(),
            placed: numbers.placed,
            placed_items: numbers.placed_items,
            placed_boxes: numbers.placed_boxes,
            placed_page_pictures: numbers.placed_page_pictures,
            joined: numbers.joined,
            agreement: numbers.agreement,
            order: report.summary.order.score,
            order_pairs: report.summary.order.pairs,
            pages_ours: numbers.pages_ours,
            pages_theirs: numbers.pages_theirs,
            widgets_ours: numbers.widgets_ours,
            widgets_theirs: numbers.widgets_theirs,
            formatted_ours: numbers.formatted_ours,
            formatted_theirs: numbers.formatted_theirs,
            furniture_ours: numbers.furniture_ours,
            furniture_theirs: numbers.furniture_theirs,
            labels: report.summary.labels.clone(),
            missing: report.summary.missing.clone(),
            // The gate has already held this report (`gate::Session::compare`), so the
            // complaint it earned — the same sentence the panel refuses with and the
            // command line fails with — rides the line into the ratchet below rather
            // than being recomputed there.
            floor: report.floor.clone(),
        }
    }

    /// The share of rows where the reference does not simply agree with us: a
    /// row the two readings disagree about, or one only we have.
    ///
    /// This is what orders the table, and it leaves two things out on purpose.
    /// Rows only the *reference* has are not counted, because Docling also writes
    /// an empty item where it read a picture area and cuts a line differently from
    /// us — what is left as "only the reference" is mostly its own reading rather
    /// than text we missed, and whether text was missed is a question about
    /// characters, which is what the agreement column answers. (What the reference
    /// cut finer *inside* our blocks is counted on its own, as `cont`, and is not
    /// a one-sided row at all.) Notation rows are not counted either: both readings
    /// found the block and the panel is explaining that an equation's spelling is
    /// LaTeX on one side and Unicode on the other, which is not a defect to rank.
    fn ours_plus_differing(&self) -> f64 {
        fraction(self.differs + self.ours_only, self.rows)
    }

    /// Rows that exist because we read something the reference did not.
    fn ours_alone(&self) -> f64 {
        fraction(self.ours_only, self.rows)
    }

    /// Rows where both readings have the block and disagree about it: the label
    /// or the words.
    fn differing(&self) -> f64 {
        fraction(self.differs, self.rows)
    }

    /// Rows that exist because the reference read something we did not.
    fn theirs_alone(&self) -> f64 {
        fraction(self.theirs_only, self.rows)
    }

    /// Rows where the reference cut one of our blocks into finer items: the same
    /// words, and the two readings disagreeing about where an item ends.
    fn cut_finer(&self) -> f64 {
        fraction(self.contained, self.rows)
    }
}

fn fraction(count: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        count as f64 / total as f64
    }
}

impl Line {
    /// The numbers the ratchet remembers about this document.
    fn numbers(&self) -> diff::Numbers {
        diff::Numbers {
            rows: self.rows,
            same: self.same,
            notation: self.notation,
            differs: self.differs,
            contained: self.contained,
            ours_only: self.ours_only,
            inside_ours: self.inside_ours,
            theirs_only: self.theirs_only,
            placed: self.placed,
            placed_items: self.placed_items,
            placed_boxes: self.placed_boxes,
            placed_page_pictures: self.placed_page_pictures,
            joined: self.joined,
            agreement: self.agreement,
            order: self.order,
            order_pairs: self.order_pairs,
            pages_ours: self.pages_ours,
            pages_theirs: self.pages_theirs,
            widgets_ours: self.widgets_ours,
            widgets_theirs: self.widgets_theirs,
            formatted_ours: self.formatted_ours,
            formatted_theirs: self.formatted_theirs,
            furniture_ours: self.furniture_ours,
            furniture_theirs: self.furniture_theirs,
            labels: self.labels.clone(),
        }
    }

    // `worse_than` — every rule the ratchet applies to a document, the floor among them —
    // and the Session that applies it live in `crates/ui/src/` (`diff.rs` and `gate.rs`),
    // because the panel, the command line's gate and this test all hold a document
    // through the same code, and a rule written twice is a rule that drifts.
}

/// How this test measures the numbers it writes into (and expects from) the baseline.
///
/// Recorded in the baseline itself (`diff::Memory::measured`) so a reader — and the
/// window, which compares its own run's settings against it — can tell what produced the
/// numbers: the corpus and the tool that measured it, and the OCR mode the conversion
/// above ran with. A baseline that says how it was measured can be held against a run
/// made the same way, and one whose recorded settings differ from the run in front of it
/// is a comparison of different readings.
fn measurement() -> diff::Measurement {
    diff::Measurement {
        by: "crates/cli/tests/corpus_report_test.rs".to_string(),
        corpus: "test-data/real".to_string(),
        // `convert_corpus` passes `--ocr never`; this is that flag, named as the
        // memory file names it.
        ocr: "never".to_string(),
        settings: BTreeMap::new(),
    }
}

/// Where the ratchet's memory lives: in the repository, beside the references.
///
/// The same file the window reads, by the same name (`diff::Memory::FILE`) — the window
/// finds it beside the reference folder without being told where it is.
fn baseline_path() -> PathBuf {
    repository_root()
        .join("test-data/golden")
        .join(diff::Memory::FILE)
}

/// The numbers the repository remembers, or a failure that says how to write them.
fn read_baseline(path: &Path) -> diff::Memory {
    let text = std::fs::read_to_string(path).unwrap_or_else(|error| {
        panic!(
            "no baseline at {} ({error}).\n\
             Create it from a run you have looked at: {BASELINE_UPDATE}=update cargo test -p \
             pdfextractor-ui --test corpus_report_test",
            path.display()
        )
    });
    serde_json::from_str(&text).unwrap_or_else(|error| {
        panic!(
            "{} is not the baseline this test writes: {error}",
            path.display()
        )
    })
}

/// Hold this run against the numbers the repository remembers, or rewrite them.
///
/// Returns every complaint — a document that got worse, one the baseline does not
/// have yet, an entry no document produced — so the caller can fail once with all
/// of them rather than one per run. What "worse" means is not decided here either:
/// the lines arrive already held by the gate ([`gate::Session`]), and the floor a
/// document carries is the sentence the panel refuses with.
fn ratchet(
    lines: &[Line],
    baseline: Option<&diff::Memory>,
    update: bool,
    unread: &[String],
) -> Vec<String> {
    let path = baseline_path();
    let now: BTreeMap<String, diff::Numbers> = lines
        .iter()
        .map(|line| (line.name.clone(), line.numbers()))
        .collect();

    if update {
        let mut documents = now;
        // A document this machine could not measure keeps what the file already
        // remembers: rewriting the baseline without LibreOffice must not forget
        // the readings the bridge produced somewhere else.
        if !unread.is_empty() {
            if let Some(previous) = std::fs::read_to_string(&path)
                .ok()
                .and_then(|text| serde_json::from_str::<diff::Memory>(&text).ok())
            {
                for name in unread {
                    if let Some(numbers) = previous.documents.get(name) {
                        documents
                            .entry(name.clone())
                            .or_insert_with(|| numbers.clone());
                    }
                }
            }
        }
        let baseline = diff::Memory {
            note: BASELINE_NOTE.to_string(),
            measured: measurement(),
            documents,
        };
        let json = serde_json::to_string_pretty(&baseline).expect("the baseline serialises");
        std::fs::write(&path, format!("{json}\n")).expect("write the baseline");
        println!();
        println!(
            "The baseline at {} was rewritten from this run: {} document(s).\n\
             It is now what \"no worse\" means — read its diff, and justify it.",
            path.display(),
            lines.len()
        );
        return Vec::new();
    }

    let baseline = baseline.expect("the baseline was read before the run");
    let mut complaints = Vec::new();
    let mut worse = Vec::new();

    // The baseline has to say it was measured the way this run was measured: a file
    // whose recorded settings are not these settings is a record of a different run,
    // and holding this run to its numbers would be holding two readings to one another.
    if baseline.measured != measurement() {
        complaints.push(format!(
            "{}: measured as {:?}, but this run measures {:?} — accept the file's own \
             measurement or regenerate it with {BASELINE_UPDATE}=update",
            diff::Memory::FILE,
            baseline.measured,
            measurement()
        ));
    }
    for line in lines {
        // Held already, by the same Session the panel and the command line's gate use:
        // what is collected here is that gate's own sentence for a document that fell,
        // not a second opinion from the rules. A document the baseline does not have is
        // not a fall — there is nothing to fall from — but it is a gap in the file, and
        // the corpus fails on gaps as well as on falls.
        if baseline.remember(&line.name).is_some() {
            if let Some(floor) = &line.floor {
                worse.push(format!("{}: {floor}", line.name));
            }
        } else {
            complaints.push(format!(
                "{}: not in the baseline (a new document: {BASELINE_UPDATE}=update to add it)",
                line.name
            ));
        }
    }
    for name in baseline.documents.keys() {
        // A document this machine could not measure — a legacy `.doc`, or a
        // format only the bridge reads, with no LibreOffice to read it through —
        // is not a gap in the file: its numbers are remembered from the run that
        // had the bridge, and this run has no reading of the same kind to hold
        // them to.
        if !now.contains_key(name) && !unread.contains(name) {
            complaints.push(format!(
                "{name}: in the baseline, but this run compared no such document"
            ));
        }
    }
    if !unread.is_empty() {
        println!(
            "{} document(s) left out because this machine cannot read them as the baseline was \
             measured, their entries kept: {}",
            unread.len(),
            unread.join(", ")
        );
    }

    println!();
    if worse.is_empty() && complaints.is_empty() {
        println!(
            "Every document is at or better than the baseline it remembers ({}, {} document(s)).",
            path.display(),
            lines.len()
        );
        return Vec::new();
    }
    if !worse.is_empty() {
        println!(
            "{} document(s) now read *worse* than the baseline at {}:",
            worse.len(),
            path.display()
        );
        for line in &worse {
            println!("    {line}");
        }
        println!(
            "Fix the reading, or accept the trade deliberately: {BASELINE_UPDATE}=update cargo \
             test -p pdfextractor-ui --test corpus_report_test"
        );
    }
    if !complaints.is_empty() {
        println!("{} problem(s) with the baseline itself:", complaints.len());
        for line in &complaints {
            println!("    {line}");
        }
    }
    worse.extend(complaints);
    worse
}

/// One document's heading count: the reference's headings the reading holds, and how
/// many the reference wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Headings {
    /// The reference's `section_header` items standing on a row with a `section_header`
    /// item of ours — the same `theirsAgreed` the panel's label table shows.
    kept: usize,
    /// The reference's `section_header` items in all: what `kept` is a count of.
    theirs: usize,
}

/// A heading's words, as the anchor rule compares them: letters and digits only, folded
/// to lower case, so a heading's spacing, its dots and its `$…$` are not part of it.
///
/// A heading whose key is shorter than three characters is not counted: `2` and `3.1` are
/// section numbers, and their words are contained in almost any block of ours, which
/// would count a heading as held wherever the number appeared.
fn heading_key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

impl Headings {
    /// What this document's comparison says about its headings: of the reference's heading
    /// items, the ones whose words one of our heading items carries.
    ///
    /// Not the label score's `theirsAgreed`, which counts a heading as held when our block
    /// on that row is *labelled* a heading: a heading spliced into the paragraph beside it
    /// is on such a row with `section_header` on it, and the words it was spliced over are
    /// exactly what is missing. Nor scoped to one row: a heading of ours and the
    /// reference's can land in different rows — a form's heading inside one of its lines,
    /// ours on its own — and the question is whether the words are held at all. This is the
    /// anchor rule the plan's cycles quote, read off the panel's own rows.
    fn of(report: &diff::Report) -> Headings {
        let heading = |label: &str| HEADING_LABELS.contains(&label);
        let mut ours: Vec<String> = Vec::new();
        let mut theirs: Vec<String> = Vec::new();
        for row in &report.rows {
            for block in row.ours.iter().filter(|block| heading(&block.label)) {
                ours.push(heading_key(&block.text));
            }
            for block in row.theirs.iter().filter(|block| heading(&block.label)) {
                let key = heading_key(&block.text);
                if key.chars().count() >= 3 {
                    theirs.push(key);
                }
            }
        }
        let kept = theirs
            .iter()
            .filter(|key| ours.iter().any(|have| have.contains(key.as_str())))
            .count();
        Headings {
            kept,
            theirs: theirs.len(),
        }
    }
}

/// The heading counts the repository remembers, in the shape of [`diff::Memory`].
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HeadingMemory {
    note: String,
    measured: diff::Measurement,
    documents: BTreeMap<String, Headings>,
}

/// Where the heading counts live: beside the row baseline, in the repository.
fn heading_baseline_path() -> PathBuf {
    repository_root()
        .join("test-data/golden")
        .join(HEADING_BASELINE_FILE)
}

/// The heading counts the repository remembers, or a failure that says how to write them.
fn read_heading_baseline(path: &Path) -> HeadingMemory {
    let text = std::fs::read_to_string(path).unwrap_or_else(|error| {
        panic!(
            "no heading baseline at {} ({error}).\n\
             Create it from a run you have looked at: {HEADING_UPDATE}=update cargo test -p \
             pdfextractor-ui --test corpus_report_test",
            path.display()
        )
    });
    serde_json::from_str(&text).unwrap_or_else(|error| {
        panic!(
            "{} is not the heading baseline this test writes: {error}",
            path.display()
        )
    })
}

/// Every document whose reading now holds fewer of the reference's headings than the
/// baseline remembers, in the words a reader needs: the count now, the count it was, what
/// the count is out of.
///
/// A heading that rose is not a fall and needs no acceptance: the file is a floor, and a
/// document that starts holding a heading it used to lose has nothing to answer for.
fn heading_falls(now: &BTreeMap<String, Headings>, baseline: &HeadingMemory) -> Vec<String> {
    let mut falls = Vec::new();
    for (name, was) in &baseline.documents {
        let Some(have) = now.get(name) else {
            continue;
        };
        if have.kept < was.kept {
            falls.push(format!(
                "{name}: headings held {} → {} of the reference's {}",
                was.kept, have.kept, have.theirs
            ));
        }
    }
    falls
}

/// Hold this run's heading counts against the numbers the repository remembers, or rewrite
/// them.
///
/// Returns every complaint — a document that lost a heading, one the file does not have
/// yet, one whose reference now writes a different number of headings — so the caller can
/// fail once with all of them. The documents this machine could not measure keep what the
/// file remembers, exactly as the row baseline keeps an unbridged document's numbers.
fn heading_ratchet(
    counted: &BTreeMap<String, Headings>,
    baseline: Option<&HeadingMemory>,
    update: bool,
    unmeasured: &[String],
) -> Vec<String> {
    let path = heading_baseline_path();
    let now = counted.clone();

    if update {
        let mut documents = now.clone();
        if !unmeasured.is_empty() {
            if let Some(previous) = std::fs::read_to_string(&path)
                .ok()
                .and_then(|text| serde_json::from_str::<HeadingMemory>(&text).ok())
            {
                for name in unmeasured {
                    if let Some(headings) = previous.documents.get(name) {
                        documents.entry(name.clone()).or_insert(*headings);
                    }
                }
            }
        }
        let baseline = HeadingMemory {
            note: HEADING_NOTE.to_string(),
            measured: measurement(),
            documents,
        };
        let json = serde_json::to_string_pretty(&baseline).expect("the baseline serialises");
        std::fs::write(&path, format!("{json}\n")).expect("write the heading baseline");
        println!();
        println!(
            "The heading baseline at {} was rewritten from this run: {} document(s), {} of {} \
             heading(s) held.\n\
             It is now what \"no document lost a heading\" means — read its diff, and justify it.",
            path.display(),
            now.len(),
            now.values().map(|have| have.kept).sum::<usize>(),
            now.values().map(|have| have.theirs).sum::<usize>()
        );
        return Vec::new();
    }

    let baseline = baseline.expect("the heading baseline was read before the run");
    let mut complaints = Vec::new();
    if baseline.measured != measurement() {
        complaints.push(format!(
            "{HEADING_BASELINE_FILE}: measured as {:?}, but this run measures {:?} — accept the \
             file's own measurement or regenerate it with {HEADING_UPDATE}=update",
            baseline.measured,
            measurement()
        ));
    }
    for (name, have) in &now {
        match baseline.documents.get(name) {
            None => complaints.push(format!(
                "{name}: not in the heading baseline (a new document: {HEADING_UPDATE}=update to \
                 add it)"
            )),
            Some(was) if was.theirs != have.theirs => complaints.push(format!(
                "{name}: the reference writes {} heading(s), the baseline remembers {} — the \
                 reference changed, and the count was measured against another one \
                 ({HEADING_UPDATE}=update)",
                have.theirs, was.theirs
            )),
            Some(_) => {}
        }
    }
    for name in baseline.documents.keys() {
        if !now.contains_key(name) && !unmeasured.contains(name) {
            complaints.push(format!(
                "{name}: in the heading baseline, but this run compared no such document"
            ));
        }
    }

    let mut falls = heading_falls(&now, baseline);
    println!();
    if falls.is_empty() && complaints.is_empty() {
        println!(
            "Every document holds at least the headings the baseline remembers ({} of the \
             reference's {}, {} document(s)).",
            now.values().map(|have| have.kept).sum::<usize>(),
            now.values().map(|have| have.theirs).sum::<usize>(),
            now.len()
        );
        return Vec::new();
    }
    if !falls.is_empty() {
        println!(
            "{} document(s) now hold *fewer* headings than the baseline at {}:",
            falls.len(),
            path.display()
        );
        for line in &falls {
            println!("    {line}");
        }
        println!(
            "Fix the reading, or accept the trade deliberately: {HEADING_UPDATE}=update cargo \
             test -p pdfextractor-ui --test corpus_report_test"
        );
    }
    if !complaints.is_empty() {
        println!(
            "{} problem(s) with the heading baseline itself:",
            complaints.len()
        );
        for line in &complaints {
            println!("    {line}");
        }
    }
    falls.extend(complaints);
    falls
}

/// The documents a reference can be held against, by file stem: the corpus, and
/// the fixtures beside it. A format is held to a real Docling conversion before
/// it joins the corpus (`inventory.xlsx`, the XLSX parser's workbook, lives in
/// `test-data/` with its reference in the same `docling/` folder as the rest),
/// and this ratchet covers every reference the folder holds. The images written
/// beside a document are directories, not documents.
fn corpus_inputs() -> BTreeMap<String, PathBuf> {
    let mut found = BTreeMap::new();
    // `photos/` is scanned for the OCR corpus's own pages: their text exists only
    // through recognition, and the rows that hold them (`scan_rows`) name them by
    // stem like every other document.
    for directory in ["test-data/real", "test-data", "test-data/photos"] {
        let directory = repository_root().join(directory);
        for entry in std::fs::read_dir(&directory)
            .expect("read the document directories")
            .flatten()
        {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if let Some(stem) = path.file_stem() {
                found
                    .entry(stem.to_string_lossy().into_owned())
                    .or_insert(path);
            }
        }
    }
    found
}

/// Every reading the corpus can be compared against, by stem, in a stable order.
///
/// Two folders: `docling/` holds Docling's conversions, and `ours/` holds our own
/// reading of a document Docling has none for — the fax scan, whose page has no text
/// layer.
fn references() -> Vec<(String, PathBuf)> {
    // One reference per document. A page the corpus holds in both folders — a
    // Docling reading and our own of the same scan — is one row, and ours is the
    // reference it is measured against: the scan rows are held to our reading
    // (`test-data/golden/ours`), and the Docling suite keeps its own comparison.
    let mut found: std::collections::BTreeMap<String, PathBuf> = std::collections::BTreeMap::new();
    for folder in ["docling", "ours"] {
        let directory = repository_root().join("test-data/golden").join(folder);
        for path in std::fs::read_dir(&directory)
            .unwrap_or_else(|e| panic!("read {}: {e}", directory.display()))
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("json"))
        {
            if let Some(stem) = path
                .file_stem()
                .map(|name| name.to_string_lossy().into_owned())
            {
                found.insert(stem, path);
            }
        }
    }
    found.into_iter().collect()
}

/// Whether a document is a plain image, whose only text comes from OCR.
///
/// This report is measured with `--ocr never` so its numbers do not depend on
/// the machine's tessdata. An image has no text layer at all, so converting one
/// that way would measure an empty page and remember it as such — a baseline
/// entry that says the document has no content. The image's reference is held
/// by the golden suite, which runs it through OCR and compares the text; the
/// ratchet has nothing to measure here.
///
/// Asked of the file's own bytes ([`Format::Image`]), like the bridge question
/// below, rather than of a list of picture extensions: a scan saved under
/// another name is still an image, and a document that happens to be called
/// `.png` is not taken for one.
fn is_plain_image(path: &Path) -> bool {
    matches!(detect(path), Ok(Format::Image { .. }))
}

/// Whether a document is read through LibreOffice, one way or another.
///
/// A legacy `.doc` is the same file read two ways: through Writer when
/// LibreOffice is installed — headings, list markers, merged tables and pictures
/// — and through the built-in piece-table reader when it is not, which reads the
/// words alone. The other bridged families have no reader here at all and are
/// the bridge's alone. Their numbers therefore depend on an external converter,
/// so a run without one cannot compare them — the same reason a plain image is
/// skipped, stated for the same kind of fact.
///
/// The question is the gate's own ([`reads_through_libreoffice`]), asked of the
/// same file the `--compare` mode asks it of — by its **bytes**, not by the name
/// it was saved under, so a DOCX someone saved as `report.doc` is read here
/// exactly as it would be with the bridge installed, and a Works file whose name
/// says nothing is still the bridge's. A file that cannot be read at all is not
/// left out: there is nothing to say it needs the bridge, and the conversion
/// that follows reports the unreadable file itself, which is the failure a
/// report wants to hear about.
fn is_bridged(path: &Path) -> bool {
    detect(path).map(reads_through_libreoffice).unwrap_or(false)
}

/// Split the documents this run will measure from the ones this machine leaves
/// out, because the device that reads them is LibreOffice and it has none.
///
/// The question is asked **before** anything is converted — the rule the command
/// line's `--compare` mode applies, not a second rule beside it. A legacy `.doc`
/// has a reading here without the bridge, the built-in piece-table reader's, so it
/// could be left out afterwards; a family the bridge is the *only* reader for has
/// no reading to finish, so a run that converted first would stop on the missing
/// tool (`reading it needs LibreOffice (soffice), which is not at any location this
/// looks in`, exit 1)
/// and never reach the leaving-out.
///
/// `bridge` is the answer [`libreoffice`] gives, passed in rather than read here
/// so a test can ask both machines on one of them.
fn partition(
    documents: Vec<(String, PathBuf)>,
    bridge: bool,
) -> (Vec<(String, PathBuf)>, Vec<String>) {
    let mut measured = Vec::with_capacity(documents.len());
    let mut left_out = Vec::new();
    for (stem, path) in documents {
        if is_bridged(&path) && !bridge {
            left_out.push(stem);
        } else {
            measured.push((stem, path));
        }
    }
    (measured, left_out)
}

/// What this run will measure, and what it leaves out: every reference whose
/// document is on this machine, asked the question above.
fn planned(inputs: &BTreeMap<String, PathBuf>) -> (Vec<(String, PathBuf)>, Vec<String>) {
    let scans: Vec<String> = scan_rows().into_iter().map(|row| row.stem).collect();
    let documents = references()
        .into_iter()
        // A page read through OCR is converted apart, with its own flags (§
        // `convert_scan`): handing it to the `--ocr never` run would measure an
        // empty page and then overwrite it, and a run that stops on the missing
        // recogniser would never reach the apart read that says so.
        .filter(|(stem, _)| !scans.contains(stem))
        .filter_map(|(stem, _)| inputs.get(&stem).map(|path| (stem, path.clone())))
        .collect();
    partition(documents, libreoffice().is_some())
}

/// Convert the documents this run is going to measure, in one run of the CLI.
///
/// One process rather than 37: the comparison is what this test is about, and a
/// directory conversion is the same code path the window drives when it is
/// pointed at a folder. The documents are copied into a folder of their own
/// first, because a directory is how the CLI is handed a set — and the set must
/// not hold a document this run leaves out, or the conversion would stop on the
/// missing bridge before the leaving-out could be said. A copy keeps each file's
/// name and bytes, which are what a document records about its origin, so the
/// readings are the ones the references were made from; a document with a
/// reference outside the corpus (`inventory.xlsx`) comes the same way.
fn convert_corpus(cli: &Path, out: &Path, documents: &[(String, PathBuf)]) {
    let staging = out.join("in");
    std::fs::create_dir_all(&staging).expect("create the staging folder");
    for (_, path) in documents {
        let name = path.file_name().expect("a document with a name");
        std::fs::copy(path, staging.join(name))
            .unwrap_or_else(|error| panic!("stage {}: {error}", path.display()));
    }
    let status = Command::new(cli)
        .args(["--input", staging.to_str().expect("a UTF-8 path")])
        .args(["--output", out.to_str().expect("a UTF-8 path")])
        .args(["--parallel", "4"])
        // Deterministic and fast: with OCR off a document's reading is its text
        // layer and its drawings, and nothing depends on a tessdata build.
        .args(["--ocr", "never"])
        // A directory of this run's own: the legacy conversions are cached, and a
        // conversion cached by an earlier run must not be what this one measures — nor
        // may a test fill the user's cache (C154).
        .env("PDFE_CACHE_DIR", out.join("cache"))
        .status()
        .expect("run the CLI over the documents");
    assert!(
        status.success(),
        "the conversion failed: {status} ({:?})",
        documents.iter().map(|(stem, _)| stem).collect::<Vec<_>>()
    );
}

/// The scanned page whose reading the whole ratchet knows by name: the fax scan.
///
/// Its reference is the referee check's subject,
/// `the_fax_rows_reference_is_the_pages_own_lines`.
const OCR_ROW: &str = "fax_200dpi_g3_skewed_2";

/// One page the ratchet reads through OCR: its stem, and the flags its reading
/// takes.
struct ScanRow {
    stem: String,
    args: Vec<String>,
}

/// The rows whose text exists only through recognition, read from the OCR
/// corpus's manifest.
///
/// Every page of `test-data/photos/corpus.json` — the drawn pages, the plain
/// scan, the fax, the three-sheet scan and the image-only PDF — has no text
/// layer, so the corpus's `--ocr never` run reads nothing from it. The manifest
/// is the one statement of which pages those are and the flags each is read
/// with, so the ratchet and the quality test cannot part company: a page added
/// to the corpus is a row here, and one whose reading gets worse fails both.
///
/// Their reference is our own reading, in `test-data/golden/ours`, which is why a
/// page reads with the flags the manifest names rather than the corpus's flag.
fn scan_rows() -> Vec<ScanRow> {
    let path = repository_root().join("test-data/photos/corpus.json");
    let manifest = read_json(&path);
    manifest["documents"]
        .as_array()
        .unwrap_or_else(|| panic!("{} names no documents", path.display()))
        .iter()
        .map(|document| {
            let file = document["file"]
                .as_str()
                .unwrap_or_else(|| panic!("{} names a page with no file", path.display()));
            let stem = Path::new(file)
                .file_stem()
                .expect("a page with a name")
                .to_string_lossy()
                .into_owned();
            let args = document["args"]
                .as_array()
                .map(|args| {
                    args.iter()
                        .map(|argument| {
                            argument
                                .as_str()
                                .unwrap_or_else(|| panic!("{stem}: a flag that is not text"))
                                .to_string()
                        })
                        .collect()
                })
                .unwrap_or_else(|| vec!["--ocr".to_string(), "auto".to_string()]);
            ScanRow { stem, args }
        })
        .collect()
}

/// Convert one OCR page with the flags its manifest gives it.
///
/// Returns false when this machine cannot read it — no English data for Tesseract.
/// That is not a pass: the caller refuses by name and says how to install the data,
/// unless `PDFE_OCR_SKIP_SCAN=1` leaves the rows out on purpose. A skipped row keeps
/// its baseline entry, exactly as a document only the missing bridge can read keeps
/// its entry.
fn convert_scan(cli: &Path, out: &Path, input: &Path, args: &[String]) -> bool {
    let stem = input.file_stem().expect("a document with a name");
    let output = out.join(format!("{}.json", stem.to_string_lossy()));
    Command::new(cli)
        .args(["-i", input.to_str().expect("a UTF-8 path")])
        .args(["-o", output.to_str().expect("a UTF-8 path")])
        .args(args)
        .env("PDFE_CACHE_DIR", out.join("cache"))
        .output()
        .is_ok_and(|run| run.status.success())
}

/// A document only the bridge can read is left out of the conversion, not after
/// it.
///
/// This is the half the legacy `.doc` rule passed over. A `.doc` converts without
/// the bridge — the built-in reader opens it — so its numbers can be left out once
/// they exist; a legacy workbook or a Works file has no reading here at all, so a
/// report that converted the corpus first would stop on the missing tool and never
/// say what it left out. What the CLI is handed is the set already decided, which
/// is the rule the command line's `--compare` mode applies.
#[test]
fn a_document_only_the_bridge_can_read_is_left_out_before_the_conversion() {
    let documents = vec![
        (
            "dummy".to_string(),
            repository_root().join("test-data/real/dummy.pdf"),
        ),
        (
            "two_images".to_string(),
            repository_root().join("test-data/real/two_images.doc"),
        ),
        (
            "ledger".to_string(),
            repository_root().join("test-data/ledger.xls"),
        ),
    ];

    // Without the bridge, both documents it reads are left out and the PDF is not
    // — the `.doc` because its reading would be the built-in reader's, the
    // workbook because there is no reading here at all.
    let (measured, left_out) = partition(documents.clone(), false);
    assert_eq!(
        left_out,
        vec!["two_images".to_string(), "ledger".to_string()]
    );
    assert_eq!(
        measured
            .iter()
            .map(|(stem, _)| stem.as_str())
            .collect::<Vec<_>>(),
        vec!["dummy"]
    );

    // With it, nothing is left out: the rule is about the machine, not the format.
    let (with_bridge, none_left_out) = partition(documents.clone(), true);
    assert!(
        none_left_out.is_empty(),
        "a machine with the bridge left {none_left_out:?} out"
    );
    assert_eq!(with_bridge.len(), 3);

    let cli = locate_cli();

    // The reading the exclusion exists for: handed the workbook, the CLI stops on
    // the missing bridge and converts nothing, which is the failure a report that
    // converted first would take instead of leaving the document out.
    let refusal = Scratch::new("bridge-only-refusal");
    let refused = Command::new(&cli)
        .args([
            "-i",
            documents[2].1.to_str().expect("a UTF-8 path"),
            "-o",
            refusal
                .0
                .join("ledger.json")
                .to_str()
                .expect("a UTF-8 path"),
        ])
        .args(["--ocr", "never"])
        // The machine this test is about, whatever this one has.
        .env("PDFE_SOFFICE", "/nowhere/soffice")
        .output()
        .expect("run the CLI over the workbook");
    assert!(
        !refused.status.success(),
        "the workbook converted without the bridge: {}",
        String::from_utf8_lossy(&refused.stderr)
    );
    assert!(
        !refusal.0.join("ledger.json").exists(),
        "a workbook that could not be read wrote a document anyway"
    );

    // Left out of the set, the same run converts what is left and writes nothing
    // for the two it passed over.
    let scratch = Scratch::new("bridge-only");
    convert_corpus(&cli, &scratch.0, &measured);
    assert!(
        scratch.0.join("dummy.json").exists(),
        "the document this machine reads was not converted"
    );
    assert!(
        !scratch.0.join("two_images.json").exists() && !scratch.0.join("ledger.json").exists(),
        "a document left out of the set was converted anyway"
    );
}

/// A document whose name lies about what it holds is decided by its bytes, the
/// way the compare gate decides it.
///
/// This is the case a list of extensions cannot get right. The run reads the
/// magic ([`pdfextractor_formats::detect`]) and picks a reader from that, so a
/// DOCX somebody saved as `report.doc` is read here exactly as it would be with
/// the bridge installed; a report that asked the name instead would leave it out
/// on a machine without LibreOffice, and say so — a document left out of a gate
/// for the letters in its file name. The other direction is the control: the same
/// name over bytes that only Writer reads is left out, so what decides is the
/// file and not the list the names come from.
#[test]
fn a_document_whose_name_lies_about_its_format_is_held() {
    let scratch = Scratch::new("misnamed");
    // Two documents this machine reads with no bridge at all, saved under names
    // that say otherwise: a PDF as `report.doc`, a Word package as `notes.wps`.
    let misnamed = [
        ("report", "test-data/real/dummy.pdf", "report.doc"),
        (
            "notes",
            "test-data/real/EquationAsScientificNumbering.docx",
            "notes.wps",
        ),
    ];
    let held: Vec<(String, PathBuf)> = misnamed
        .iter()
        .map(|&(stem, source, name)| {
            let copy = scratch.0.join(name);
            std::fs::copy(repository_root().join(source), &copy)
                .unwrap_or_else(|error| panic!("copy {source}: {error}"));
            (stem.to_string(), copy)
        })
        .collect();

    let (measured, left_out) = partition(held.clone(), false);
    assert!(
        left_out.is_empty(),
        "a document the bytes say this machine reads was left out: {left_out:?}"
    );
    assert_eq!(
        measured
            .iter()
            .map(|(stem, _)| stem.as_str())
            .collect::<Vec<_>>(),
        vec!["report", "notes"]
    );
    // With the bridge there is nothing to leave out either, and for the same
    // reason: the question was never about the machine here.
    assert!(partition(held, true).1.is_empty());

    // The control: `report.doc` again, over bytes that really are what the name
    // claims — a Word 97 binary, which only Writer reads the way the baseline's
    // numbers were read. Same name, different file's bytes, different answer.
    let control = Scratch::new("misnamed-control");
    let word = control.0.join("report.doc");
    std::fs::copy(
        repository_root().join("test-data/real/two_images.doc"),
        &word,
    )
    .expect("copy the legacy Word document");
    let (measured, left_out) = partition(vec![("report".to_string(), word)], false);
    assert_eq!(
        left_out,
        vec!["report".to_string()],
        "a document the bytes say needs Writer was read without it"
    );
    assert!(measured.is_empty());
}

/// The fax row's reference is the page's own lines, not a reading that happens to
/// be committed.
///
/// The row is the one document whose reference we wrote ourselves, so nothing
/// outside this tree would notice a later regeneration that accepts a worse
/// reading: the gate would compare that reading with itself and pass. The
/// fixture's manifest is the outside statement — the eight lines the page was
/// drawn from — and the reference has to be exactly them, in order.
///
/// The OCR corpus's manifest carries the same eight lines, and it is what the
/// quality test scores the page against. It is a second copy, so it is held to
/// the first here: a line edited in either place — to make a worse reading look
/// clean — fails by name, whichever side it was edited on.
#[test]
fn the_fax_rows_reference_is_the_pages_own_lines() {
    let manifest_path = repository_root().join(format!("test-data/manifests/{OCR_ROW}.json"));
    let manifest = read_json(&manifest_path);
    let expected: Vec<String> = manifest["lines"]
        .as_array()
        .unwrap_or_else(|| panic!("{} names no lines", manifest_path.display()))
        .iter()
        .map(|line| {
            normalized(line.as_str().unwrap_or_else(|| {
                panic!("{} holds a line that is not text", manifest_path.display())
            }))
        })
        .collect();

    let reference_path = repository_root()
        .join("test-data/golden/ours")
        .join(format!("{OCR_ROW}.json"));
    let reference = read_json(&reference_path);
    let read: Vec<String> = reference["texts"]
        .as_array()
        .unwrap_or_else(|| panic!("{} holds no text", reference_path.display()))
        .iter()
        .map(|item| {
            normalized(item["text"].as_str().unwrap_or_else(|| {
                panic!("{} holds an item with no text", reference_path.display())
            }))
        })
        .collect();

    assert_eq!(
        read, expected,
        "{OCR_ROW}: the committed reference is not the page's own lines — the row would \
         compare a worse reading with itself and pass"
    );

    // The same lines again, in the manifest the quality test scores against.
    let corpus_path = repository_root().join("test-data/photos/corpus.json");
    let corpus = read_json(&corpus_path);
    let scored: Vec<String> = corpus["documents"]
        .as_array()
        .unwrap_or_else(|| panic!("{} names no documents", corpus_path.display()))
        .iter()
        .find(|document| {
            document["file"]
                .as_str()
                .is_some_and(|file| Path::new(file).file_stem().is_some_and(|s| s == OCR_ROW))
        })
        .unwrap_or_else(|| panic!("{} names no {OCR_ROW}", corpus_path.display()))["lines"]
        .as_array()
        .unwrap_or_else(|| panic!("{corpus_path:?} names no lines for {OCR_ROW}"))
        .iter()
        .map(|line| line.as_str().expect("a line").to_string())
        .collect();
    let expected_raw: Vec<String> = manifest["lines"]
        .as_array()
        .expect("the fixture's lines")
        .iter()
        .map(|line| line.as_str().expect("a line").to_string())
        .collect();
    assert_eq!(
        scored, expected_raw,
        "{OCR_ROW}: the OCR corpus manifest and the fixture manifest disagree about the \
         page's lines — one of them would score or hold a worse reading as clean"
    );
}

/// Every OCR row's reference holds the lines its page was drawn from.
///
/// The nine pages besides the fax have no outside conversion, only the manifest's
/// lines, so a reference that lost one of them would be compared with itself and
/// pass. The words have to be there, in whatever item shape the page reads: the
/// softest photograph reads eight items for six lines, and the junk a soft page
/// leaves is not a lost line. The fax's own reference is held exactly, by
/// `the_fax_rows_reference_is_the_pages_own_lines`.
#[test]
fn every_ocr_rows_reference_holds_its_pages_lines() {
    let path = repository_root().join("test-data/photos/corpus.json");
    let manifest = read_json(&path);
    for document in manifest["documents"]
        .as_array()
        .unwrap_or_else(|| panic!("{} names no documents", path.display()))
    {
        let file = document["file"]
            .as_str()
            .unwrap_or_else(|| panic!("{} names a page with no file", path.display()));
        let stem = Path::new(file)
            .file_stem()
            .expect("a page with a name")
            .to_string_lossy()
            .into_owned();
        let reference_path = repository_root()
            .join("test-data/golden/ours")
            .join(format!("{stem}.json"));
        let reference = read_json(&reference_path);
        let read = normalized(
            &reference["texts"]
                .as_array()
                .unwrap_or_else(|| panic!("{} holds no text", reference_path.display()))
                .iter()
                .map(|item| item["text"].as_str().unwrap_or_default())
                .collect::<Vec<_>>()
                .join(" "),
        );
        for line in document["lines"]
            .as_array()
            .unwrap_or_else(|| panic!("{stem}: the manifest names no lines"))
        {
            let line = normalized(line.as_str().expect("a line"));
            assert!(
                read.contains(&line),
                "{stem}: the committed reference does not hold {line:?}, so the row would \
                 compare a worse reading with itself and pass\n  read: {read}"
            );
        }
    }
}

/// Lower-cased, with every run of whitespace one space: what two readings of one
/// page can honestly be compared on.
fn normalized(text: &str) -> String {
    text.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// One committed JSON file, read whole.
fn read_json(path: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("missing {}: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is not JSON: {error}", path.display()))
}

/// Compare every corpus document with its reference and print them worst first.
#[test]
fn the_whole_corpus_compared_worst_first() {
    let cli = locate_cli();

    let scratch = Scratch::new("report");
    // What this machine can measure, decided **before** anything is converted —
    // the same rule the command line's `--compare` mode applies, so the two gates
    // cannot part company. The documents left out here are never handed to the
    // CLI, because for a family only the bridge reads there is no conversion to
    // leave out afterwards: the run would stop on the missing tool first.
    let inputs = corpus_inputs();
    let (documents, unbridged) = planned(&inputs);
    convert_corpus(&cli, &scratch.0, &documents);
    // The pages read through OCR are read apart: none has a text layer, so the
    // corpus's `--ocr never` run reads nothing from them. Each row's reference is
    // our own reading, in `test-data/golden/ours`, and the flags come from the OCR
    // corpus's manifest so the row and the quality test read the page the same way.
    let mut unread = unbridged.clone();
    let scans = scan_rows();
    let mut scan_read: BTreeMap<String, bool> = BTreeMap::new();
    let mut unread_scans = Vec::new();
    for row in &scans {
        let read = inputs
            .get(&row.stem)
            .is_some_and(|input| convert_scan(&cli, &scratch.0, input, &row.args));
        if !read {
            unread_scans.push(row.stem.clone());
            unread.push(row.stem.clone());
        }
        scan_read.insert(row.stem.clone(), read);
    }
    if !unread_scans.is_empty() {
        let rows = unread_scans.join(", ");
        let opt_out = std::env::var(SCAN_SKIP).unwrap_or_default();
        if matches!(opt_out.trim(), "1" | "true" | "yes") {
            println!(
                "skipping {rows} on purpose ({SCAN_SKIP}={opt_out}): their pages need OCR, and \
                 this machine has no English data for it, so this run does not say the rows hold"
            );
        } else if cfg!(feature = "ocr") {
            panic!(
                "{rows}: their pages need OCR, and this machine has no English Tesseract data, \
                 so the rows cannot be read — and a run that does not read them must not report \
                 them as held.\n  \
                 Point TESSDATA_PREFIX at a directory that holds eng.traineddata:\n  \
                 TESSDATA_PREFIX=/path/to/tessdata cargo test -p pdfextractor-cli --test \
                 corpus_report_test\n  \
                 or leave the rows out on purpose, for a run that checks every other document:\n  \
                 {SCAN_SKIP}=1 cargo test -p pdfextractor-cli --test corpus_report_test"
            );
        } else {
            // A build without the `ocr` feature has no recogniser at all, so the
            // rows cannot be read here whatever data the machine has: this is the
            // build's shape, not missing data, and it is said rather than failed.
            println!(
                "skipping {rows}: this build has no `ocr` feature, so their pages cannot be read"
            );
        }
    }

    let golden = repository_root().join("test-data/golden/docling");
    let ours_dir = repository_root().join("test-data/golden/ours");
    // The gate, once, for the whole run: the memory beside those references and this
    // run's measurement (`--ocr never`, the same flag the conversion ran with). The
    // baseline is read here rather than inside the ratchet below because the session
    // needs it to hold each document as it arrives — and in update mode there is
    // deliberately no memory to hold against: the run is what the file becomes.
    let update = matches!(std::env::var(BASELINE_UPDATE).as_deref(), Ok("update"));
    let baseline = (!update).then(|| read_baseline(&baseline_path()));
    let docling = gate::Session::with_memory(&golden, baseline.clone(), measurement());
    // Our own readings are a folder of their own, so they need a gate of their own:
    // the session finds a reference by the input's stem inside the folder it was given.
    let own = gate::Session::with_memory(&ours_dir, baseline.clone(), measurement());
    let mut lines = Vec::new();
    let mut counted: BTreeMap<String, Headings> = BTreeMap::new();
    let mut missing = Vec::new();
    let mut skipped = Vec::new();
    for (stem, reference) in references() {
        let Some(input) = inputs.get(&stem) else {
            missing.push(format!("{stem}: the corpus has no such document"));
            continue;
        };
        if is_plain_image(input) && !scan_read.contains_key(&stem) {
            println!(
                "skipping {stem}: an image's text needs OCR, and this report is measured with --ocr never"
            );
            skipped.push(stem.clone());
            continue;
        }
        if unbridged.contains(&stem) {
            println!(
                "skipping {stem}: it is read through LibreOffice, and this run has none \
                 (it cannot be read the way the baseline's numbers were read)"
            );
            skipped.push(stem.clone());
            continue;
        }
        if scan_read.get(&stem).is_some_and(|read| !*read) {
            // The rows above already said why the page was not read; this line says
            // what it costs — the row is not held — and which switch asked for it, so a
            // run that leaves a row out cannot look like one that held it.
            let why = if matches!(
                std::env::var(SCAN_SKIP).unwrap_or_default().trim(),
                "1" | "true" | "yes"
            ) {
                format!("its page was left out on purpose ({SCAN_SKIP}=1)")
            } else {
                "this build has no `ocr` feature, so its page cannot be read".to_string()
            };
            println!(
                "skipping {stem}: {why} — the row is not held, and its baseline entry is kept"
            );
            skipped.push(stem.clone());
            continue;
        }
        let ours = scratch.0.join(format!("{stem}.json"));
        if !ours.exists() {
            missing.push(format!("{stem}: the conversion wrote no output"));
            continue;
        }
        let session = if reference.starts_with(&ours_dir) {
            &own
        } else {
            &docling
        };
        let report = session.compare(&input.to_string_lossy(), &ours);
        // Compared as paths: Windows spells one path with either separator.
        assert_eq!(
            Path::new(&report.reference),
            reference.as_path(),
            "{stem} was compared with the wrong reference"
        );
        assert!(
            report.problem.is_none(),
            "{stem} could not be compared: {:?}",
            report.problem
        );
        counted.insert(stem.clone(), Headings::of(&report));
        lines.push(Line::of(&stem, &report));
    }

    // Worst first. A tie is broken by the reading itself: two documents with the
    // same share of untouched rows are not equally good if one of them holds
    // less of the reference's text.
    let mut ranked: Vec<&Line> = lines
        .iter()
        .filter(|line| line.rows >= MIN_ROWS_TO_RANK)
        .collect();
    ranked.sort_by(|a, b| {
        b.ours_plus_differing()
            .partial_cmp(&a.ours_plus_differing())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(
                a.agreement
                    .partial_cmp(&b.agreement)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
            .then(a.name.cmp(&b.name))
    });

    println!();
    println!("The Compare mode over the whole corpus — worst first");
    println!();
    println!("Ordered by the share of rows the reference does not simply agree with");
    println!("(rows that differ + rows only we have). `cont` counts the rows where the");
    println!("reference read an item per line inside one block of ours — the same words,");
    println!("cut differently — so `refs` is text we did not read rather than Docling's");
    println!("finer side; `agree` is the share of the reference's characters we also hold,");
    println!("the golden suite's own figure. `plcd` counts the rows that are not a comparison");
    println!("at all: the reference wrote items with no letters in them — a dotted leader,");
    println!("the rule under it — where our reading read no line, so the row says where they");
    println!("lie rather than standing among the text we did not read. Rows, not items: the");
    println!("items of one line of a form are one row, which names how many it stands for and");
    println!("the extent they cover. `order` is the share of the blocks both readings have that");
    println!("they put in the same relative order — the alignment's pairs cannot cross, so what");
    println!("it left one-sided is matched by its words afterwards and a swap between two");
    println!("blocks both readings hold is a discordant pair rather than two lost rows.");
    println!();
    println!(
        "{:<34} {:>5} {:>5} {:>5} {:>6} {:>5} {:>5} {:>5} {:>5} {:>6} {:>7} {:>6} {:>9}",
        "document",
        "rows",
        "same",
        "notn",
        "diff",
        "cont",
        "ours",
        "refs",
        "plcd",
        "joined",
        "agree",
        "order",
        "ours+diff"
    );
    for line in &ranked {
        println!(
            "{:<34} {:>5} {:>5} {:>5} {:>6} {:>6} {:>5} {:>5} {:>5} {:>6} {:>6.1}% {:>6.1}% {:>8.0}%",
            line.name,
            line.rows,
            line.same,
            line.notation,
            line.differs,
            line.contained,
            line.ours_only,
            line.theirs_only,
            line.placed,
            line.joined,
            line.agreement * 100.0,
            line.order * 100.0,
            line.ours_plus_differing() * 100.0,
        );
    }

    // Small documents: a share of two rows says nothing.
    let mut small: Vec<&Line> = lines
        .iter()
        .filter(|line| line.rows < MIN_ROWS_TO_RANK)
        .collect();
    small.sort_by(|a, b| a.name.cmp(&b.name));
    if !small.is_empty() {
        println!();
        println!("Not ranked — fewer than {MIN_ROWS_TO_RANK} rows, where a share means nothing");
        for line in &small {
            println!(
                "    {:<32} {} row(s): {} same, {} notation, {} differ, {} contained, {} only ours, {} only the reference, {} placed",
                line.name, line.rows, line.same, line.notation, line.differs, line.contained, line.ours_only, line.theirs_only, line.placed
            );
        }
    }

    // What the order above deliberately leaves out, shown rather than hidden.
    // What the order above deliberately leaves out, shown rather than hidden:
    // the text of the reference's we do not hold, and each half of "not simply
    // agree" on its own. Small documents are left out of these too.
    let block = |title: &str, shape: fn(&Line) -> f64, detail: fn(&Line) -> String| {
        let mut worst: Vec<&Line> = ranked
            .iter()
            .copied()
            .filter(|line| shape(line) > 0.0)
            .collect();
        if worst.is_empty() {
            return;
        }
        worst.sort_by(|a, b| {
            shape(b)
                .partial_cmp(&shape(a))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.name.cmp(&b.name))
        });
        println!();
        println!("{title}");
        for line in worst.iter().take(5) {
            println!(
                "    {:<32} {:<16} {:>5.1}%",
                line.name,
                detail(line),
                shape(line) * 100.0
            );
        }
    };
    block(
        "Lowest character agreement — the reference's text we do not hold",
        |line| 1.0 - line.agreement,
        |line| format!("{:.1}% held", line.agreement * 100.0),
    );
    block(
        "Most rows only the reference has (text we did not read)",
        Line::theirs_alone,
        |line| {
            format!(
                "{} row(s), {} with no letters, {} placed where we read no line \
                 ({} item(s) of the reference)",
                line.theirs_only, line.theirs_only_without_letters, line.placed, line.placed_items
            )
        },
    );
    block(
        "Most rows where the reference cut one of our blocks finer than we did",
        Line::cut_finer,
        |line| format!("{} row(s)", line.contained),
    );
    block(
        "Most rows only we have (a block the reference read and we did not)",
        Line::ours_alone,
        |line| format!("{} row(s)", line.ours_only),
    );
    block(
        "Most differing rows (both readings have the block and disagree about it)",
        Line::differing,
        |line| format!("{} row(s)", line.differs),
    );

    // Per label, over the whole corpus. Precision is the share of our blocks the
    // reference answered with the same label; recall is the share of its items we met
    // with the label it gave them. `answered` sits between them because the difference
    // between "read as something else" and "not read at all" is the difference between
    // a label defect and a coverage one — the IRS form's checkboxes are answered (their
    // words are inside our lines) and never agreed (we write no checkbox item), which is
    // exactly 51 items of recall that a row count alone cannot name.
    let mut label_totals: BTreeMap<&str, [usize; 6]> = BTreeMap::new();
    for line in &lines {
        for score in &line.labels {
            assert!(
                score.ours_agreed <= score.ours_answered && score.ours_answered <= score.ours,
                "{}: label {} agrees with more of ours than it answered: {score:?}",
                line.name,
                score.label
            );
            assert!(
                score.theirs_agreed <= score.theirs_answered
                    && score.theirs_answered <= score.theirs,
                "{}: label {} agrees with more of the reference's than it answered: {score:?}",
                line.name,
                score.label
            );
            let entry = label_totals.entry(score.label.as_str()).or_insert([0; 6]);
            entry[0] += score.ours;
            entry[1] += score.ours_answered;
            entry[2] += score.ours_agreed;
            entry[3] += score.theirs;
            entry[4] += score.theirs_answered;
            entry[5] += score.theirs_agreed;
        }
    }
    let mut label_totals: Vec<(&str, [usize; 6])> = label_totals.into_iter().collect();
    let recall_of = |totals: [usize; 6]| {
        if totals[3] == 0 {
            1.0
        } else {
            totals[5] as f64 / totals[3] as f64
        }
    };
    // Worst recall first, and a label the corpus has more of before one it has less of:
    // 0/51 checkboxes is not the same finding as 0/1 of something.
    label_totals.sort_by(|one, other| {
        recall_of(one.1)
            .partial_cmp(&recall_of(other.1))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(other.1[3].cmp(&one.1[3]))
            .then(one.0.cmp(other.0))
    });
    println!();
    println!("Labels — precision is the share of our blocks the reference answered with the");
    println!("same label; recall is the share of its items we met with the label it gave them.");
    println!("`answered` is how many of its items a block of ours stands beside at all, so a");
    println!("label answered but never agreed was read as something else, not left unread.");
    println!();
    println!(
        "{:<26} {:>5} {:>6} {:>11} {:>21} {:>19}",
        "label", "ours", "refs", "answered", "precision", "recall"
    );
    for (label, [ours, ours_answered, ours_agreed, theirs, theirs_answered, theirs_agreed]) in
        &label_totals
    {
        let precision = if *ours_answered == 0 {
            "-".to_string()
        } else {
            format!(
                "{}/{} · {:.1}%",
                ours_agreed,
                ours_answered,
                *ours_agreed as f64 / *ours_answered as f64 * 100.0
            )
        };
        let recall = if *theirs == 0 {
            "-".to_string()
        } else {
            format!(
                "{}/{} · {:.1}%",
                theirs_agreed,
                theirs,
                *theirs_agreed as f64 / *theirs as f64 * 100.0
            )
        };
        println!(
            "{:<26} {:>5} {:>6} {:>11} {:>21} {:>19}",
            label,
            ours,
            theirs,
            format!("{}/{}", theirs_answered, theirs),
            precision,
            recall
        );
    }
    // The reference's checkbox labels are the measurement this section exists to make:
    // a reading that wrote no checkbox item at all used to be found by counting the
    // reference's JSON against the output text. If the corpus's references stop naming
    // them, that finding has silently left the report rather than been fixed.
    assert!(
        label_totals
            .iter()
            .any(|(label, totals)| *label == "checkbox_unselected" && totals[3] > 0),
        "the corpus's reference checkbox items are not in the label measurement"
    );

    // What a reading emits nothing for, by the label the reference gave it: the rows
    // only the reference has, counted as items rather than rows so a caption cut into
    // three lines is three items in the group and a reader can compare it with the
    // reference's own census.
    // A reference item whose own text carries no letter or digit is a place, not prose —
    // an empty item beside a picture, a rule, a dotted line — so the group says how many
    // of its items are like that. Without the split the biggest row of the census reads as
    // text we did not read when there was nothing in it to read.
    #[derive(Default)]
    struct Census {
        items: usize,
        letterless: usize,
        samples: Vec<String>,
    }
    let mut gone: BTreeMap<&str, Census> = BTreeMap::new();
    for line in &lines {
        for group in &line.missing {
            let entry = gone.entry(group.label.as_str()).or_default();
            entry.items += group.items;
            entry.letterless += group.letterless;
            if entry.samples.len() < 2 {
                entry
                    .samples
                    .extend(group.samples.iter().take(2 - entry.samples.len()).cloned());
            }
        }
    }
    let mut gone: Vec<(&str, Census)> = gone.into_iter().collect();
    gone.sort_by(|one, other| {
        other
            .1
            .items
            .cmp(&one.1.items)
            .then_with(|| one.0.cmp(other.0))
    });
    println!();
    if gone.is_empty() {
        println!("No reference item stands on a row with no block of ours at all.");
    } else {
        let items: usize = gone.iter().map(|(_, census)| census.items).sum();
        println!(
            "Reference items no row answers at all — what a reading emits nothing for ({items} item(s))"
        );
        for (label, census) in &gone {
            let bare = if census.letterless > 0 {
                format!(", {} with no letters", census.letterless)
            } else {
                String::new()
            };
            println!(
                "    {:<26} {:>4} item(s){}{}",
                label,
                census.items,
                bare,
                census
                    .samples
                    .first()
                    .map(|sample| format!(" · e.g. \"{sample}\""))
                    .unwrap_or_default()
            );
        }
    }

    println!();
    let joined: usize = lines.iter().map(|line| line.joined).sum();
    let contained: usize = lines.iter().map(|line| line.contained).sum();
    let theirs_only: usize = lines.iter().map(|line| line.theirs_only).sum();
    let placed: usize = lines.iter().map(|line| line.placed).sum();
    let placed_items: usize = lines.iter().map(|line| line.placed_items).sum();
    let placed_boxes: usize = lines.iter().map(|line| line.placed_boxes).sum();
    let page_pictures: usize = lines.iter().map(|line| line.placed_page_pictures).sum();
    let matched_pairs: usize = lines.iter().map(|line| line.order_pairs).sum();
    println!(
        "{} document(s) compared, {} without a reading or a reference, {joined} row(s) paired by position,\n\
         the order score measured over {matched_pairs} matched block(s),\n\
         {contained} row(s) where the reference cut one of our blocks finer, {theirs_only} row(s) only it has,\n\
         {placed} row(s) placed where our reading read no line, standing for {placed_items} item(s) of\n\
         the reference, drawn as {page_pictures} page(s) holding {placed_boxes} box(es)",
        lines.len(),
        missing.len()
    );
    // The per-page view: a picture per page, each carrying at least one box, and — for
    // every document whose rows were not cut to what a panel lists — no more boxes than
    // the placed items the rows stand for. A row can name a place the reference gave no
    // size for, and those are named and drawn nowhere, which is why the comparison
    // allows the pictures to hold *fewer* boxes than the rows name rather than requiring
    // equality; it may never hold more.
    assert!(
        page_pictures > 0,
        "no page was drawn for the corpus's placed items"
    );
    for line in &lines {
        assert_eq!(
            line.placed_page_pictures == 0,
            line.placed_boxes == 0,
            "{}: a page picture always carries a box",
            line.name
        );
        if line.rows < MAX_LISTED_ROWS {
            assert!(
                line.placed_boxes <= line.placed_items,
                "{}: {} box(es) drawn for {} placed item(s) the rows name",
                line.name,
                line.placed_boxes,
                line.placed_items
            );
        }
    }
    for note in &missing {
        println!("    {note}");
    }

    // The summary is the point of this test, so it must not be a partial one:
    // every reference is either compared or deliberately skipped, never lost.
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(
        lines.len() + skipped.len(),
        references().len(),
        "{} compared, {} skipped, {} reference(s) in all",
        lines.len(),
        skipped.len(),
        references().len()
    );
    assert!(lines.len() >= 30, "the corpus is bigger than this");
    // How much of the ratchet this run actually held, said in one line: a run that
    // held 61 of 71 rows must read as 61 of 71, not as green.
    println!();
    println!(
        "the ratchet held {} of {} row(s): {} compared, {} skipped",
        lines.len(),
        references().len(),
        lines.len(),
        skipped.len()
    );
    for line in &lines {
        assert_eq!(
            line.rows,
            line.same
                + line.notation
                + line.differs
                + line.contained
                + line.ours_only
                + line.theirs_only
                + line.placed,
            "{}: the verdicts do not add up to the rows sent",
            line.name
        );
        // The measurements are taken from the rows before they are cut to what a panel
        // lists, so they may hold more than the listed rows — never less: a one-sided row
        // is a label's item, and a row only the reference has is an item missing.
        assert!(
            line.missing.iter().map(|group| group.items).sum::<usize>() >= line.theirs_only,
            "{}: {} row(s) only the reference has, but only {} missing item(s) counted",
            line.name,
            line.theirs_only,
            line.missing.iter().map(|group| group.items).sum::<usize>()
        );
        assert!(
            line.labels.iter().map(|score| score.theirs).sum::<usize>() >= line.theirs_only
                && line.labels.iter().map(|score| score.ours).sum::<usize>() >= line.ours_only,
            "{}: a one-sided row is not counted under its label ({} vs {} / {} vs {})",
            line.name,
            line.labels.iter().map(|score| score.theirs).sum::<usize>(),
            line.theirs_only,
            line.labels.iter().map(|score| score.ours).sum::<usize>(),
            line.ours_only
        );
        assert!(
            (0.0..=1.0).contains(&line.order),
            "{}: order score {} is not a share",
            line.name,
            line.order
        );
        // A share below 1 can only come from at least two matched blocks: with fewer
        // there is no pair of pairs for the score to be a share of.
        assert!(
            line.order == 1.0 || line.order_pairs >= 2,
            "{}: order {} measured over {} matched block(s)",
            line.name,
            line.order,
            line.order_pairs
        );
    }

    // The headings, worst first: the corpus-wide count the heading baseline remembers,
    // and the documents holding the least of what their reference wrote. The count is
    // read from the same per-label scores the table above adds up, so a document's
    // number here and its label line are one measurement.
    let mut counts: Vec<(&str, Headings)> = counted
        .iter()
        .map(|(name, headings)| (name.as_str(), *headings))
        .collect();
    let missing_share = |headings: &Headings| {
        if headings.theirs == 0 {
            0.0
        } else {
            (headings.theirs - headings.kept) as f64 / headings.theirs as f64
        }
    };
    counts.sort_by(|one, other| {
        missing_share(&other.1)
            .partial_cmp(&missing_share(&one.1))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(one.0.cmp(other.0))
    });
    let heading_kept: usize = counts.iter().map(|(_, headings)| headings.kept).sum();
    let heading_theirs: usize = counts.iter().map(|(_, headings)| headings.theirs).sum();
    println!();
    println!("Headings — the reference's heading items we met with a heading label");
    println!(
        "    {heading_kept} of {heading_theirs} across {} document(s); the ones holding the least:",
        counts.len()
    );
    for (name, headings) in counts
        .iter()
        .filter(|(_, headings)| headings.kept < headings.theirs)
        .take(5)
    {
        println!("    {:<32} {} of {}", name, headings.kept, headings.theirs);
    }

    // And the two ratchets: what this run measured may not be worse, document for
    // document, than what the repository remembers — the rows in one file, and the
    // headings in the other. This is the only judgement this test makes about the
    // readings, and it is a relative one: the golden suite is still the authority on
    // whether they are good enough.
    let mut unmeasured = unbridged.clone();
    unmeasured.extend(skipped.iter().cloned());
    let heading_update = matches!(std::env::var(HEADING_UPDATE).as_deref(), Ok("update"));
    let heading_baseline =
        (!heading_update).then(|| read_heading_baseline(&heading_baseline_path()));
    let lost = heading_ratchet(
        &counted,
        heading_baseline.as_ref(),
        heading_update,
        &unmeasured,
    );
    assert!(
        lost.is_empty(),
        "the corpus holds fewer headings than {} remembers in {} place(s), listed above.\n\
         A document whose count of the reference's headings falls is a heading lost — fix the \
         reading, or accept the trade deliberately with `{HEADING_UPDATE}=update cargo test -p \
         pdfextractor-ui --test corpus_report_test` and let the diff of {HEADING_BASELINE_FILE} be \
         the argument.",
        HEADING_BASELINE_FILE,
        lost.len()
    );
    let regressions = ratchet(&lines, baseline.as_ref(), update, &unread);
    assert!(
        regressions.is_empty(),
        "the corpus report is worse than the baseline in {} place(s), listed above.\n\
         The baseline is what the panel said when it was last accepted: a document that now \
         says more `differs`, more one-sided rows, or holds fewer of the reference's \
         characters is a regression to fix — or a trade to accept on purpose, by running \
         `{BASELINE_UPDATE}=update cargo test -p pdfextractor-ui --test corpus_report_test` \
         and letting the diff of test-data/golden/compare-baseline.json be the argument.",
        regressions.len()
    );
}

/// The ratchet's own rules, on documents small enough to hold in the hand.
///
/// The corpus run above can only say *that* nothing got worse; these say what
/// "worse" means for the placed rows a form is answered with, which is the one
/// number in the baseline that is not a count of rows but a *shape* — a line of a
/// form is one row, and un-collapsing it multiplies the rows and leaves the items
/// where they were.
mod placed_rows {
    use super::*;

    /// One document's numbers, with the fields this rule reads set and the rest left at
    /// what a document with no comparisons at all would say.
    ///
    /// [`diff::Numbers`] rather than the table's `Line`: the rule is the library's, and
    /// these are the numbers it is written about — the same ones the window reduces its
    /// own report to when it holds a document to the floor.
    fn line(rows: usize, placed: usize, placed_items: usize) -> diff::Numbers {
        diff::Numbers {
            rows,
            same: 0,
            notation: 0,
            differs: 0,
            contained: 0,
            ours_only: 0,
            inside_ours: 0,
            theirs_only: 0,
            placed,
            placed_items,
            placed_boxes: placed_items,
            placed_page_pictures: if placed == 0 { 0 } else { 2 },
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

    /// Whether a run of `rows` for `items` is worse than one that placed the same
    /// items in `was_rows` rows, by the ratchet's own reading of the pair.
    fn comes_apart(now: (usize, usize), was: (usize, usize)) -> Vec<String> {
        line(now.0 + 100, now.0, now.1).worse_than(&line(was.0 + 100, was.0, was.1))
    }

    #[test]
    fn a_form_line_read_dot_by_dot_again_is_a_regression() {
        // `irs_f1040.pdf` as the placement rule left it: 25 rows for 327 items. A change
        // that stopped collapsing them would say one row per item, with every item still
        // there — no other count in the file moves, which is why this one is watched.
        let worse = comes_apart((327, 327), (25, 327));
        assert_eq!(worse.len(), 1, "{worse:?}");
        assert!(
            worse[0].starts_with("form line(s) placed: 25 row(s) for 327 item(s) → 327 row(s)"),
            "{}",
            worse[0]
        );
    }

    #[test]
    fn a_form_line_collapsed_further_is_an_improvement() {
        // The same items in fewer rows, and the same shape as before: neither is worse.
        assert!(comes_apart((25, 327), (327, 327)).is_empty());
        assert!(comes_apart((25, 327), (25, 327)).is_empty());
        assert!(comes_apart((25, 327), (40, 327)).is_empty());
        // ...and the same items in *more* rows is the regression, however few: forty
        // rows for the IRS form's 327 items is a line that has begun to come apart.
        assert_eq!(comes_apart((40, 327), (25, 327)).len(), 1);
    }

    #[test]
    fn placing_more_items_is_not_a_regression() {
        // The direction the rule must not forbid: a document with nothing placed has
        // nothing to come apart, and a reading that finds *less* places more items — as
        // long as the lines it places them on are lines and not dots.
        assert!(comes_apart((69, 380), (0, 0)).is_empty());
        assert!(comes_apart((120, 800), (60, 369)).is_empty());
        // ...and one that places more items *and* comes apart is still refused.
        assert_eq!(comes_apart((800, 800), (60, 369)).len(), 1);
    }

    #[test]
    fn a_form_whose_placed_items_leave_the_panel_is_a_regression() {
        // The ratio is kept and the panel is halved: half the items in half the rows.
        // The cross-multiplication cannot see it — `160 * 25` is not less than
        // `327 * 12` — so the count itself is the rule, and it names the count.
        let worse = comes_apart((12, 160), (25, 327));
        assert_eq!(worse.len(), 1, "{worse:?}");
        assert!(
            worse[0].starts_with("form item(s) placed: 327 → 160 item(s) in 12 row(s)"),
            "{}",
            worse[0]
        );
    }

    #[test]
    fn a_form_answered_no_more_at_all_is_a_regression_and_not_a_rate() {
        // The limit the rate rule cannot reach: no rows and no items is not a ratio, and
        // `0 * 327 < 25 * 0` is false. The panel is empty where the baseline remembered a
        // form, which is the failure this floor exists for.
        let worse = comes_apart((0, 0), (25, 327));
        assert_eq!(worse.len(), 1, "{worse:?}");
        assert!(
            worse[0].starts_with("form item(s) placed: 327 → 0 item(s) in 0 row(s)"),
            "{}",
            worse[0]
        );
    }

    #[test]
    fn the_item_floor_never_stands_on_a_document_that_placed_nothing() {
        // Both directions of the guard: a document with nothing placed has nothing to
        // lose, and items that only ever rose are the improvement the count must allow.
        assert!(comes_apart((25, 327), (0, 0)).is_empty());
        assert!(comes_apart((25, 400), (25, 327)).is_empty());
        assert!(comes_apart((25, 330), (25, 327)).is_empty());
    }

    #[test]
    fn the_floor_the_window_holds_a_document_to_is_the_rule_here() {
        // The window refuses a document that has fallen through one rule of this ratchet
        // (`Report::hold_to_floor`) rather than through all of them, and that rule is this
        // one: half the items in half the rows, the ratio kept. The sentence the panel
        // carries is the sentence this test fails on, word for word, because both come from
        // `diff::Numbers` — a change to one that leaves the other behind fails here.
        let now = line(112, 12, 160);
        let was = line(125, 25, 327);
        let floor = now
            .below_placed_floor(&was)
            .expect("the items left the panel");
        assert!(
            floor.starts_with("form item(s) placed: 327 → 160 item(s) in 12 row(s)"),
            "{floor}"
        );
        // ...and it is the *only* complaint the halved panel earns: the rate is kept.
        assert_eq!(now.worse_than(&was), vec![floor]);
    }

    #[test]
    fn a_form_pattern_drawn_again_one_thumbnail_per_row_is_a_regression() {
        // The per-page view is the same rule one level up: the same boxes in more
        // pictures means the form's leader pattern is being answered row by row again.
        let mut now = line(500, 25, 327);
        now.placed_page_pictures = 25;
        let was = line(500, 25, 327);
        let worse = now.worse_than(&was);
        assert_eq!(worse.len(), 1, "{worse:?}");
        assert!(
            worse[0]
                .starts_with("form pattern drawn: 2 picture(s) for 327 box(es) → 25 picture(s)"),
            "{}",
            worse[0]
        );
        // Fewer pictures for the same boxes is the improvement the view exists for.
        let mut fewer = line(500, 25, 327);
        fewer.placed_page_pictures = 1;
        assert!(fewer.worse_than(&was).is_empty());
    }
}

/// The heading floor's own rules, on a file small enough to hold in the hand.
///
/// The corpus run can only say *that* no document lost a heading; these say what "lost"
/// means for the one number the file remembers, so a rule that never bites — or one that
/// bites on every run — is caught here rather than after four minutes of conversion.
mod heading_floor {
    use super::*;

    fn memory(documents: &[(&str, usize, usize)]) -> HeadingMemory {
        HeadingMemory {
            note: String::new(),
            measured: measurement(),
            documents: documents
                .iter()
                .map(|(name, kept, theirs)| {
                    (
                        name.to_string(),
                        Headings {
                            kept: *kept,
                            theirs: *theirs,
                        },
                    )
                })
                .collect(),
        }
    }

    fn now(documents: &[(&str, usize, usize)]) -> BTreeMap<String, Headings> {
        memory(documents).documents
    }

    #[test]
    fn a_document_that_holds_one_heading_fewer_is_a_fall() {
        let falls = heading_falls(
            &now(&[("math_batchnorm", 12, 19)]),
            &memory(&[("math_batchnorm", 13, 19)]),
        );
        assert_eq!(falls.len(), 1, "{falls:?}");
        assert!(
            falls[0].starts_with("math_batchnorm: headings held 13 → 12 of the reference's 19"),
            "{}",
            falls[0]
        );
    }

    #[test]
    fn holding_the_same_headings_or_more_is_not_a_fall() {
        assert!(heading_falls(
            &now(&[("irs_f1040", 6, 8)]),
            &memory(&[("irs_f1040", 6, 8)])
        )
        .is_empty());
        // A document that starts holding headings it used to lose is what the floor
        // exists to allow: C43 measured 12 of 19 becoming 18 of 19, and a floor is a
        // minimum, not an equality.
        assert!(heading_falls(
            &now(&[("math_batchnorm", 18, 19)]),
            &memory(&[("math_batchnorm", 13, 19)])
        )
        .is_empty());
    }

    #[test]
    fn a_document_the_run_did_not_measure_keeps_its_entry() {
        // An image without OCR and a bridge-only format are in the baseline and not in
        // this run; their remembered counts are not a fall against a run that never read
        // them, which is why the caller names them as unmeasured.
        let falls = heading_falls(
            &now(&[("dummy", 1, 1)]),
            &memory(&[("dummy", 1, 1), ("invoice_scan", 0, 0), ("irs_f1040", 6, 8)]),
        );
        assert!(falls.is_empty(), "{falls:?}");
    }

    #[test]
    fn a_heading_is_its_words_and_nothing_else() {
        // Case, spacing, punctuation and notation are not the heading: the page's kerning
        // and a small-caps setting change them without changing the words.
        assert_eq!(
            heading_key("3.1 Training and Inference with Batch-"),
            "31trainingandinferencewithbatch"
        );
        assert_eq!(
            heading_key("Training b y Reducing"),
            heading_key("Training by Reducing")
        );
        assert_eq!(heading_key("$2$ Towards Reducing"), "2towardsreducing");
        // A section number on its own is not a heading to anchor on.
        assert!(heading_key("2").chars().count() < 3);
        assert!(heading_key("3.1").chars().count() < 3);
    }

    #[test]
    fn a_document_whose_reference_writes_no_headings_is_held_to_none() {
        // `two_images` has pictures and no headings: 0 of 0 must not read as a fall, and
        // must not read as a regression when a heading appears either.
        assert!(heading_falls(
            &now(&[("two_images", 0, 0)]),
            &memory(&[("two_images", 0, 0)])
        )
        .is_empty());
        assert!(heading_falls(
            &now(&[("two_images", 1, 1)]),
            &memory(&[("two_images", 0, 0)])
        )
        .is_empty());
    }
}
