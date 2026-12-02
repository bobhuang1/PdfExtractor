//! The corpus, read twice: once with one conversion thread and once with more,
//! has to write byte-identical JSON.
//!
//! The reading is a parallel one — pages and documents are converted on a rayon
//! pool — and JSON is where a reordering would show silently: a `HashMap`'s
//! iteration order or a thread's completion order could put the same items in a
//! different sequence without changing a word. The documents in `test-data/real`
//! are read as a directory, the way a batch is run, at `--parallel 1` and at a
//! higher thread count, and every output is compared byte for byte.
//!
//! The first run of this test found the defect it exists for: `pages` was a
//! `HashMap`, so even two one-thread runs wrote its keys in a different order.
//! It is a `BTreeMap<i32, Page>` now, ordered by page number.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A scratch directory removed when the test ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("pdfe-determinism-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create the scratch directory");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Convert the corpus into `out` with `parallel` conversion threads.
fn convert_corpus(out: &Path, parallel: usize) {
    let root = repository_root();
    let output = Command::new(env!("CARGO_BIN_EXE_pdfextractor-cli"))
        .args([
            "-i",
            root.join("test-data/real")
                .to_str()
                .expect("a UTF-8 corpus path"),
            "-o",
            out.to_str().expect("a UTF-8 output path"),
            "--to",
            "json",
            "--ocr",
            "never",
            "--parallel",
            &parallel.to_string(),
        ])
        // The LibreOffice bridge is a second reader whose own output is not this
        // test's subject, and whose availability varies by machine. Naming a
        // file that does not exist turns it off, so both runs read the same way
        // everywhere: through the built-in reader.
        .env("PDFE_SOFFICE", "/nonexistent/soffice")
        .output()
        .expect("run the CLI over the corpus");
    assert!(
        output.status.success(),
        "the corpus did not convert at --parallel {parallel}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Every JSON written under `dir`, by file name, in a fixed order.
fn json_outputs(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut found: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("json"))
        .map(|path| {
            let name = path
                .file_name()
                .expect("a file name")
                .to_string_lossy()
                .into_owned();
            let bytes =
                std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
            (name, bytes)
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Where two outputs first differ, as a message a reader can act on.
fn difference(name: &str, one: &[u8], many: &[u8]) -> String {
    if one == many {
        return String::new();
    }
    let shared = one.len().min(many.len());
    let at = (0..shared)
        .find(|&index| one[index] != many[index])
        .unwrap_or(shared);
    let start = at.saturating_sub(40);
    let end_one = (at + 80).min(one.len());
    let end_many = (at + 80).min(many.len());
    format!(
        "{name} differs at byte {at} ({} vs {} bytes)\n  one:  {:?}\n  many: {:?}",
        one.len(),
        many.len(),
        String::from_utf8_lossy(&one[start..end_one]),
        String::from_utf8_lossy(&many[start..end_many]),
    )
}

#[test]
fn the_corpus_writes_byte_identical_json_at_more_than_one_thread() {
    let scratch = Scratch::new("corpus");
    let one = scratch.0.join("one");
    let many = scratch.0.join("many");

    convert_corpus(&one, 1);
    convert_corpus(&many, 4);

    let one = json_outputs(&one);
    let many = json_outputs(&many);

    assert!(
        one.len() >= 30,
        "the corpus wrote only {} JSON file(s); did the directory selection change?",
        one.len()
    );
    let one_names: Vec<&str> = one.iter().map(|(name, _)| name.as_str()).collect();
    let many_names: Vec<&str> = many.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        one_names, many_names,
        "the two runs wrote different documents"
    );

    let mut differing = Vec::new();
    for ((name, a), (_, b)) in one.iter().zip(&many) {
        if a != b {
            differing.push(difference(name, a, b));
        }
    }
    assert!(
        differing.is_empty(),
        "{} document(s) are not byte-identical at --parallel 1 and 4:\n\n{}",
        differing.len(),
        differing.join("\n\n")
    );
}
