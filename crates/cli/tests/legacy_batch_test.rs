//! A run's legacy documents share one LibreOffice start.
//!
//! A conversion is almost all of the office suite's own start-up — a one-line
//! document costs 2.5 s with a profile already built — so a run that holds
//! several legacy files hands them over together rather than paying it once
//! each. `soffice` is replaced here by a script that records how it was called
//! and writes a document this tool can read, so what the run did with the
//! bridge can be asserted without LibreOffice installed.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A scratch directory that goes away with the test.
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(tag: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("pdfe-legacy-batch-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("make the scratch directory");
        Self { path }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the crate sits two levels under the root")
        .to_path_buf()
}

/// A `soffice` that records its command line and copies a readable package to
/// the output directory for every input, so the run reads something real.
fn fake_soffice(scratch: &Path, log: &Path, package: &Path) -> PathBuf {
    let script = scratch.join("soffice");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\n\
             printf '%s\\n' \"$*\" >> '{log}'\n\
             outdir=''\n\
             prev=''\n\
             for arg in \"$@\"; do\n\
             \tif [ \"$prev\" = '--outdir' ]; then outdir=\"$arg\"; fi\n\
             \tprev=\"$arg\"\n\
             done\n\
             for arg in \"$@\"; do\n\
             \tcase \"$arg\" in\n\
             \t-*|*/*) [ -f \"$arg\" ] || continue ;;\n\
             \t*) continue ;;\n\
             \tesac\n\
             \t[ \"$prev\" = '--outdir' ] && continue\n\
             \tname=$(basename \"$arg\")\n\
             \tstem=\"${{name%.*}}\"\n\
             \tcp '{package}' \"$outdir/$stem.docx\"\n\
             done\n",
            log = log.display(),
            package = package.display(),
        ),
    )
    .expect("write the fake soffice");
    let mut permissions = std::fs::metadata(&script)
        .expect("stat the fake soffice")
        .permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&script, permissions).expect("make the fake soffice executable");
    script
}

fn run(args: &[&str], soffice: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pdfextractor-cli"))
        .args(args)
        .env("PDFE_SOFFICE", soffice)
        // The tests here count LibreOffice's starts, so the conversion cache must not
        // answer for a fixture this machine converted before (C154).
        .env("PDFE_CACHE_DIR", "")
        .env("RUST_LOG", "info")
        .env("OMP_THREAD_LIMIT", "1")
        .output()
        .expect("spawn the CLI binary")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Two legacy documents in one run start LibreOffice once, and both are read.
#[test]
fn a_runs_legacy_documents_are_converted_together() {
    let scratch = Scratch::new("together");
    let root = repository_root();
    let docs = scratch.path.join("docs");
    std::fs::create_dir_all(&docs).expect("make the input directory");
    for name in ["equation.doc", "two_images.doc"] {
        std::fs::copy(root.join("test-data/real").join(name), docs.join(name))
            .expect("copy a legacy fixture");
    }
    let log = scratch.path.join("invocations.log");
    let soffice = fake_soffice(
        &scratch.path,
        &log,
        &root.join("test-data/real/calibre_demo.docx"),
    );
    let out = scratch.path.join("out");
    std::fs::create_dir_all(&out).expect("make the output directory");

    let output = run(
        &[
            "-i",
            docs.to_str().expect("a UTF-8 path"),
            "-o",
            out.to_str().expect("a UTF-8 path"),
            "--ocr",
            "never",
            "--parallel",
            "1",
        ],
        &soffice,
    );
    assert!(output.status.success(), "{}", text(&output.stderr));

    let invocations: Vec<String> = std::fs::read_to_string(&log)
        .expect("the fake soffice was never asked to convert")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        invocations.len(),
        1,
        "one start for the run, not one per document: {invocations:?}"
    );
    assert!(
        invocations[0].contains("equation.doc") && invocations[0].contains("two_images.doc"),
        "both documents were handed over together: {}",
        invocations[0]
    );
    for name in ["equation.json", "two_images.json"] {
        assert!(
            out.join(name).is_file(),
            "{name} was not written\n{}",
            text(&output.stderr)
        );
    }
}

/// One legacy document in a run is converted on its own, as it always was.
#[test]
fn a_single_legacy_document_is_still_converted() {
    let scratch = Scratch::new("single");
    let root = repository_root();
    let log = scratch.path.join("invocations.log");
    let soffice = fake_soffice(
        &scratch.path,
        &log,
        &root.join("test-data/real/calibre_demo.docx"),
    );
    let out = scratch.path.join("out");
    std::fs::create_dir_all(&out).expect("make the output directory");

    let output = run(
        &[
            "-i",
            root.join("test-data/real/equation.doc")
                .to_str()
                .expect("a UTF-8 path"),
            "-o",
            out.to_str().expect("a UTF-8 path"),
            "--ocr",
            "never",
        ],
        &soffice,
    );
    assert!(output.status.success(), "{}", text(&output.stderr));
    let invocations = std::fs::read_to_string(&log).expect("the fake soffice was never asked");
    assert_eq!(invocations.lines().count(), 1, "{invocations}");
    assert!(out.join("equation.json").is_file());
}
