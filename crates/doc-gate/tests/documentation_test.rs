//! The counts the repository's own files decide, held to what they are.
//!
//! `plan.md` and the READMEs state how many Docling references are committed,
//! how those split into corpus documents and fixtures, what the ratchet's
//! baseline remembers, and how many crates the workspace holds. Those numbers
//! are useful only while they are true. This test reads them off the disk and
//! holds every sentence to it. A stale count does not stop the gate at the first
//! mismatch: every count is compared, and one failure lists all of them, each
//! with its file, line, nearest heading and the line itself.
//!
//! The counts only `cargo test -- --list` can state — the workspace's total,
//! `cli_test`'s, and the golden binary's divisions — are held by
//! `suite_facts_test`, not here. Listing the workspace's tests builds every test
//! target in it, the desktop shell included, and that is minutes on a fresh
//! clone. This gate stays cheap enough to run alone after a documentation edit;
//! the full gate has already built those targets when the other one runs.
//!
//! The workspace's own size is held here because `cargo metadata --no-deps`
//! answers it without building anything.
//!
//! The golden reference and baseline counts are held the same way: the number
//! of `docling/*.json` references the plan, README and golden README state must
//! equal the files on disk, and README's remembered baseline must equal the
//! entries in `compare-baseline.json`. The same files split those references in
//! two: a reference named after a document in `test-data/real` is a corpus
//! document, one that is not is a fixture beside the corpus (`test-data/*`).
//! Both counts, and the sum the reference count is made of, are read off the
//! disk and held against every file that states them — plan.md's reference
//! count, and README's and the golden README's reference, corpus and fixture
//! counts — so an added or renamed document cannot leave the prose behind.
//!
//! A corpus document with no reference and a reference with no fixture are
//! collected with the stale counts instead of being asserted inside their
//! counting helpers, so one run reports every missing reference and every stale
//! count together.
//!
//! It lives in this crate rather than the CLI's package for the same reason the
//! suite counts are apart: the CLI's dev-dependencies are every parser, and a
//! fresh clone builds minutes of them before this test reads one count.
//!
//! Run it alone with:
//!
//! ```text
//! cargo test -p pdfextractor-doc-gate --test documentation_test
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "common/counts.rs"]
mod counts;

use counts::{check_count, check_repository_count, count_after_in, count_before, count_before_in};

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The number of packages in the workspace, as Cargo resolves it.
///
/// `--no-deps` lists exactly the workspace's members, so a crate added to the
/// `members` list is counted without this test knowing its name. The plan's
/// sentence is held to this number the way its test counts are held to `--list`.
fn workspace_member_count(root: &Path) -> usize {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .current_dir(root)
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .output()
        .expect("could not run `cargo metadata --no-deps`");
    assert!(
        output.status.success(),
        "`cargo metadata --no-deps` failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)
        .expect("`cargo metadata` did not write the JSON it promises");
    metadata["packages"]
        .as_array()
        .expect("`cargo metadata` has a packages list")
        .len()
}

/// The file stems directly inside `dir`, ignoring directories.
fn document_stems(dir: &Path) -> Vec<String> {
    let mut stems: Vec<String> = std::fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", dir.display()))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter_map(|path| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        })
        .collect();
    stems.sort();
    stems
}

/// The stems of the committed Docling references (`test-data/golden/docling/*.json`).
fn reference_stems(root: &Path) -> Vec<String> {
    let dir = root.join("test-data/golden/docling");
    let mut stems: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", dir.display()))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"))
        .filter_map(|path| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        })
        .collect();
    stems.sort();
    stems
}

/// The number of committed Docling references (`test-data/golden/docling/*.json`).
fn reference_count(root: &Path) -> usize {
    reference_stems(root).len()
}

/// The corpus documents (`test-data/real`) and the stem of every one that has
/// no committed reference.
fn corpus_document_count(root: &Path) -> (usize, Vec<String>) {
    let corpus = document_stems(&root.join("test-data/real"));
    let references = reference_stems(root);
    let missing: Vec<String> = corpus
        .iter()
        .filter(|stem| !references.iter().any(|name| name == *stem))
        .cloned()
        .collect();
    (corpus.len(), missing)
}

/// The references that name no corpus document — the fixtures beside the corpus
/// (`inventory.xlsx`, `q3_review_impress.odp`, …) — and the stem of every one
/// that has no file committed under `test-data/`.
fn fixture_count(root: &Path) -> (usize, Vec<String>) {
    let corpus = document_stems(&root.join("test-data/real"));
    let fixtures: Vec<String> = reference_stems(root)
        .into_iter()
        .filter(|stem| !corpus.contains(stem))
        .collect();
    let present = document_stems(&root.join("test-data"));
    let missing: Vec<String> = fixtures
        .iter()
        .filter(|stem| !present.iter().any(|name| name == *stem))
        .cloned()
        .collect();
    (fixtures.len(), missing)
}

/// Add a missing corpus reference or a reference with no fixture to `stale`.
fn check_reference_files(
    stale: &mut Vec<String>,
    missing_corpus_references: &[String],
    missing_fixture_files: &[String],
) {
    if !missing_corpus_references.is_empty() {
        stale.push(format!(
            "the golden set has no Docling reference for corpus document(s) {missing_corpus_references:?}"
        ));
    }
    if !missing_fixture_files.is_empty() {
        stale.push(format!(
            "these Docling references name no fixture under test-data/: {missing_fixture_files:?}"
        ));
    }
}

/// The number of documents the ratchet baseline remembers.
fn baseline_document_count(root: &Path) -> usize {
    let path = root.join("test-data/golden/compare-baseline.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()));
    let baseline: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("could not parse {}: {error}", path.display()));
    baseline
        .get("documents")
        .and_then(serde_json::Value::as_object)
        .map(|documents| documents.len())
        .unwrap_or(0)
}

#[test]
fn documented_test_counts_match_the_test_list() {
    let root = repository_root();
    let plan_path = root.join("plan.md");
    let plan = std::fs::read_to_string(&plan_path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", plan_path.display()));
    let readme_path = root.join("README.md");
    let readme = std::fs::read_to_string(&readme_path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", readme_path.display()));
    let golden_readme_path = root.join("test-data/golden/README.md");
    let golden_readme = std::fs::read_to_string(&golden_readme_path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", golden_readme_path.display()));
    let references = reference_count(&root);
    let baseline_documents = baseline_document_count(&root);
    let (corpus_documents, missing_corpus_references) = corpus_document_count(&root);
    let (fixtures, missing_fixture_files) = fixture_count(&root);
    assert!(
        references > 0 && baseline_documents > 0 && corpus_documents > 0 && fixtures > 0,
        "a reference, baseline, corpus or fixture count came back empty, so this check \
         would pass without checking anything"
    );
    let workspace_members = workspace_member_count(&root);
    assert!(
        workspace_members > 0,
        "the workspace lists no crates, so this check would pass without checking anything"
    );

    let mut stale = Vec::new();
    check_reference_files(
        &mut stale,
        &missing_corpus_references,
        &missing_fixture_files,
    );
    if missing_corpus_references.is_empty() && references != corpus_documents + fixtures {
        stale.push(format!(
            "the {references} committed references are not the {corpus_documents} corpus \
             documents plus the {fixtures} fixtures beside them"
        ));
    }
    // The plan opens with the workspace's size, a count like the others: a crate
    // added or removed moves it, and nothing else holds it true.
    check_repository_count(
        &mut stale,
        "the crates in the workspace",
        &count_after_in(&plan, "A Rust workspace (", "plan.md"),
        workspace_members,
    );
    check_repository_count(
        &mut stale,
        "the committed Docling references",
        &count_before(&plan, " real Docling conversions"),
        references,
    );
    check_repository_count(
        &mut stale,
        "the committed Docling references",
        &count_before_in(&readme, " comparable references", "README.md"),
        references,
    );
    check_repository_count(
        &mut stale,
        "the committed Docling references",
        &count_after_in(&golden_readme, ") — **", "test-data/golden/README.md"),
        references,
    );
    check_repository_count(
        &mut stale,
        "the baseline documents",
        &count_after_in(&readme, "docling · memory: ", "README.md"),
        baseline_documents,
    );
    check_repository_count(
        &mut stale,
        "the corpus documents",
        &count_before_in(&readme, " corpus documents", "README.md"),
        corpus_documents,
    );
    check_repository_count(
        &mut stale,
        "the fixtures beside the corpus",
        &count_before_in(&readme, " fixtures beside them", "README.md"),
        fixtures,
    );
    check_repository_count(
        &mut stale,
        "the corpus documents",
        &count_after_in(
            &golden_readme,
            "every one of the ",
            "test-data/golden/README.md",
        ),
        corpus_documents,
    );
    check_repository_count(
        &mut stale,
        "the fixtures beside the corpus",
        &count_before_in(
            &golden_readme,
            "fixtures beside the corpus",
            "test-data/golden/README.md",
        ),
        fixtures,
    );

    assert!(
        stale.is_empty(),
        "{} stale count(s), missing marker(s) or reference problem(s) in the documentation:\n\n{}\n\n\
         Update the documented counts, markers and reference files in the same change as the suite, references or baseline.",
        stale.len(),
        stale.join("\n\n")
    );
}

#[test]
fn every_stale_count_is_collected_before_the_gate_reports_it() {
    let plan = "## Tests\n\nThe workspace holds 10 tests.\n";
    let readme = "## Golden set\n\nThere are 41 comparable references.\n";
    let workspace = count_after_in(plan, "holds ", "plan.md");
    let references = count_before_in(readme, " comparable references", "README.md");
    let missing = count_after_in("## Tests\n\nNo count here.\n", "holds ", "plan.md");
    let missing_references = count_after_in(
        "## Golden set\n\nNo references here.\n",
        "comparable references",
        "README.md",
    );

    let mut stale = Vec::new();
    check_count(&mut stale, "the workspace suite", &workspace, 11);
    check_count(&mut stale, "the `cli_test` suite", &workspace, 10);
    check_count(&mut stale, "a test count", &missing, 1);
    check_repository_count(
        &mut stale,
        "the committed Docling references",
        &references,
        42,
    );
    check_repository_count(&mut stale, "a reference count", &missing_references, 42);

    assert_eq!(stale.len(), 4);
    assert!(stale[0].contains("plan.md says the workspace suite is 10"));
    assert!(stale[0].contains("lists 11"));
    assert!(stale[0].contains("plan.md:3"));
    assert!(stale[0].contains("section \"Tests\""));
    assert!(stale[0].contains("The workspace holds 10 tests."));
    assert!(stale[1].contains("plan.md no longer contains marker \"holds \""));
    assert!(stale[1].contains("in section \"Tests\""));
    assert!(stale[2].contains("README.md says the committed Docling references is 41"));
    assert!(stale[2].contains("has 42"));
    assert!(stale[2].contains("README.md:3"));
    assert!(stale[2].contains("section \"Golden set\""));
    assert!(stale[2].contains("There are 41 comparable references."));
    assert!(stale[3].contains("README.md no longer contains marker \"comparable references\""));
    assert!(stale[3].contains("in section \"Golden set\""));

    for (report, quoted, number) in [
        (&stale[0], "The workspace holds 10 tests.", "10"),
        (&stale[2], "There are 41 comparable references.", "41"),
    ] {
        let lines: Vec<&str> = report.lines().collect();
        let quoted_line = lines
            .iter()
            .position(|line| line.contains(quoted))
            .unwrap_or_else(|| panic!("the report did not quote {quoted:?}:\n{report}"));
        let caret_line = lines
            .get(quoted_line + 1)
            .unwrap_or_else(|| panic!("the report had no caret after {quoted:?}:\n{report}"));
        assert_eq!(
            caret_line.trim(),
            "^",
            "the caret line held more than its caret:\n{report}"
        );
        assert_eq!(
            caret_line.find('^'),
            lines[quoted_line].find(number),
            "the caret did not point at {number} in {quoted:?}:\n{report}"
        );
    }
}

#[test]
fn two_missing_markers_in_one_document_are_both_collected() {
    let plan = "## Tests\n\nNo counts here.\n";
    let after = count_after_in(plan, "holds ", "plan.md");
    let before = count_before_in(plan, " end-to-end tests", "plan.md");

    let mut stale = Vec::new();
    check_count(&mut stale, "the workspace suite", &after, 1);
    check_count(&mut stale, "the `cli_test` suite", &before, 2);

    assert_eq!(
        stale.len(),
        2,
        "one missing marker stopped the other from being collected: {stale:#?}"
    );
    assert!(stale[0].contains("plan.md no longer contains marker \"holds \" in section \"Tests\""));
    assert!(stale[1]
        .contains("plan.md no longer contains marker \" end-to-end tests\" in section \"Tests\""));
}

#[test]
fn missing_references_are_collected_with_the_other_problems() {
    let root = std::env::temp_dir().join(format!(
        "pdfextractor-documentation-{}-missing-references",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    for directory in ["test-data/real", "test-data/golden/docling"] {
        std::fs::create_dir_all(root.join(directory)).expect("create the temporary test tree");
    }
    for document in ["present.pdf", "absent.pdf"] {
        std::fs::write(root.join("test-data/real").join(document), b"fixture")
            .expect("write a corpus document");
    }
    for reference in ["present.json", "orphan.json"] {
        std::fs::write(root.join("test-data/golden/docling").join(reference), b"{}")
            .expect("write a reference");
    }

    let (corpus_documents, missing_corpus_references) = corpus_document_count(&root);
    let (fixtures, missing_fixture_files) = fixture_count(&root);
    let mut stale = Vec::new();
    check_reference_files(
        &mut stale,
        &missing_corpus_references,
        &missing_fixture_files,
    );

    assert_eq!(corpus_documents, 2);
    assert_eq!(fixtures, 1);
    assert_eq!(missing_corpus_references, vec!["absent".to_string()]);
    assert_eq!(missing_fixture_files, vec!["orphan".to_string()]);
    assert_eq!(stale.len(), 2);
    assert!(stale[0].contains("absent"));
    assert!(stale[1].contains("orphan"));

    let _ = std::fs::remove_dir_all(&root);
}
