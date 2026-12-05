# Plan: finish, test and fix PdfExtractor

*Rewritten 2026-11-19. The plan this replaces — the full roadmap with Phases 1–11 and
workstreams W1–W7, every ticked box and its evidence — is kept unchanged in
[docs/history/plan-2026-11-19.md](docs/history/plan-2026-11-19.md); the 13,700-line
progress log it pointed at is [docs/history/progress-2026-11-19.md](docs/history/progress-2026-11-19.md).
The monitor for this plan is [progress.md](progress.md).*

## Where the project stands

A Rust workspace (27 crates) that converts PDF, DOCX, legacy `.doc`, ODT/ODS/ODP,
EPUB, e-mail (`.eml`), XLSX, PPTX, RTF, HTML, Markdown, text, CSV and images into
Docling-compatible JSON,
and writes Markdown, HTML, text, YAML and RAG chunks beside it; a Tauri window wraps
the command line. OCR is Tesseract through `leptess`, on by default.

**Done** (verified by the suites, see progress.md): every reader above, the five
writers and the chunker, page ranges, OCR languages/PSM/rotation/auto-upright, PDF
links, footnotes and page furniture, DOCX merged cells and OMML→LaTeX, the window
with its Compare mode, and a corpus ratchet that fails any document whose agreement
with Docling falls. Releases build for Linux, Windows and macOS from a `v*` tag.

**Merged 2026-11-20:** `origin/main` moved on 2026-11-19 by 50 owner commits (shared
resource budgets and fuzz limits, decoded-stream reuse, CCITT G3/G4 and JBIG2 decoding,
redline mode, lint clean-up). They were merged into this branch (`1ceaaba`, a merge, so
the SHAs cited here stay valid), conflicts resolved toward the owner's code; see
progress.md, *2026-11-20 — merge*. CCITT/JBIG2 decoding left the deferred list.

**Merged 2026-11-21:** `origin/main` then gained this finish round itself
(`397168a..0642d2d`: the standard security handler and `--pdf-password`, the
trailer-`/Root` repair, the window's password field, this plan). Merged as
`1fdb79d` together with the budget-flag work (`f593eac`); only `plan.md`
conflicted, and the owner's rewrite was kept whole (the old plan stays in
`docs/history/`). The suite facts below are the merged tree's, and the review
of the merge is logged in progress.md, *2026-11-21*.

**Found on 2026-11-19, before any change:**

1. **This clone's `main` is stale.** The remote's history was rewritten on
   2026-11-03 (attribution lines stripped from every message) and then grew to
   `e8e8267`; the local `main` is the pre-rewrite clone at `e6c0520`, sharing no
   commit with `origin/main`. All work here is on the local branch
   **`finish-plan-2026-11`, cut from `origin/main` (`e8e8267`)**. Local `main` is
   left untouched (see *Blocked* below).
2. **OCR cannot be built natively on this Windows machine**: there is no vcpkg
   Tesseract and no LLVM/libclang. The native suite runs with
   `--no-default-features`; the full suite (OCR on, the window, clippy, rustfmt, the
   compare gate) runs in an `ubuntu:24.04` container built to match the CI image.
3. **Missing capability the old plan still listed as open** and that is in reach
   without ML models: decrypting encrypted PDFs (`--pdf-password`, old W4 step b)
   and a measured answer to "xref repair" (old W4).
4. **A latent PDF bug**: the page tree was taken from whichever `/Type /Catalog` a
   hash map yielded first, not from the trailer's `/Root`, so a file whose
   incremental update added a catalog under a new object number could read either
   revision, differently from run to run.

## Workstreams

Ordered; each has an exit check that is a command or a file, not a judgement.

### WS1 — Baseline on the right history
Branch from `origin/main`, record the divergence, build natively.
**Exit:** `git log -1 origin/main` is an ancestor of `finish-plan-2026-11`; native
`cargo test --workspace --no-default-features --no-run` compiles.

### WS2 — Native Windows suite green
`cargo test --workspace --no-default-features` on Windows (no Tesseract, no
LibreOffice, no Poppler rasteriser); fix every failure that is a defect, and record
every test that skips for a missing tool.
**Exit:** the command exits 0; skips listed in progress.md.

### WS3 — CI-parity Linux run
In a container from `ubuntu:24.04` with the packages `test.yml` installs and
rustc 1.99.0 (the pinned toolchain): `cargo test --workspace --locked` (OCR on,
window built),
`cargo clippy --workspace --all-targets --locked -- -D warnings` (with and without
default features), `cargo fmt --all --check`, and the compare gate
(`pdfextractor-cli --compare` over `test-data/real`, `--ocr never`).
**Exit:** all four exit 0; the documented workspace count below equals
`cargo test --workspace -- --list` there (the documentation test checks it).

### WS4 — Encrypted PDFs, step (b): `--pdf-password`
The standard security handler in `crates/pdf-parser/src/crypt.rs`: RC4 40–128
(revisions 2–3), crypt filters with RC4/AES-128 (revision 4), AES-256 (revisions 5
and 6), user *and* owner passwords, `/EncryptMetadata false`, `/Crypt` identity
streams; decryption before object streams are expanded; cipher primitives from
RustCrypto (`md-5`, `sha2`, `aes`) under the reuse policy, key derivation ours.
CLI: `PDFE_PDF_PASSWORD` (the `--pdf-password` argument is refused, since `ps`
shows it); an empty user password opens
without asking; a wrong or missing password and an unsupported handler are refused
by name with no output written. Fixtures from `test-data/make_encrypted_variants.py`,
each read back by Poppler's `pdftotext -upw`/`-opw` before being committed.
**Exit:** `cargo test -p pdfextractor-pdf-parser --test crypt_test` and
`cargo test -p pdfextractor-cli --test encrypted_test` green; README states it.

### WS5 — Damaged PDFs (xref repair) and the `/Root` fix
The parser already scans every `N G obj` rather than trusting `startxref`, so
"repair" is the normal path; this workstream measures it and fixes the catalog
choice: the newest classic trailer's `/Root`, else the last cross-reference
stream's, else the highest-numbered catalog (deterministic).
**Exit:** `cargo test -p pdfextractor-pdf-parser --test repair_test` green — a lying
`startxref`, no xref/trailer at all, every offset shifted, truncation at 10/50/90%,
and an incremental update that adds a new catalog (read 8 times, same answer).

### WS6 — The window's password
The window offers no PDF password (the old W7 note said there was nothing to send).
Add one: a password field in the settings, passed to the CLI through
`PDFE_PDF_PASSWORD` rather than the argument vector, so it never appears in the
command line the result pane shows or in a process listing.
**Exit:** the UI crate's unit tests pin that the password is in the child's
environment and absent from the argv and the displayed command.

### WS7 — Documentation reset
This plan; progress.md as a monitor (one row per workstream, dated log); README's
PDF row and flag table brought up to the password work; the stale unticked boxes of
the old plan that the code closes noted in progress.md.
**Exit:** `cargo test -p pdfextractor-cli --test documentation_test` green (it holds
the counts below to the suite).

### WS8 — The conversion as a library (pipeline extraction)
`crates/pipeline` (`pdfextractor-pipeline`) holds the conversion and nothing of the
command line's interface: `build_document`/`build_document_with_format`, the reader
dispatch they choose between, the worker OCR engine cache, picture extraction, the
preview writer, `relabel` and the run's budgets. It takes `ConvertOptions` instead of
clap's `Args`, so a caller converts a document without spawning the binary; the CLI
keeps argument parsing, the input walk, the output writers, compare and redline, the
extension gate and its refusals.

**Why a crate and not a `[lib]` target in the CLI.** The one thing the extraction buys
is a dependency graph an embedder can take: the pipeline excludes clap, rayon,
`tracing-subscriber`, `pdfextractor-ui` (the gate and the comparison) and the two
exporters. A library target inside `crates/cli` would drag all of them into any
consumer, which is the cost the split exists to avoid. The window does not embed it — it
spawns the binary and reads its `--progress` records — so the crate's value is the
future embedder, and the plan should not pretend to more than that.

**Phases.** Each phase ends on the same parity checks, so an unfinished phase is a red
check rather than a judgment call. Nothing here restates the counts below; those are the
suite's.

| Phase | What it moves | Parity that must be green |
|---|---|---|
| P1 — the reading (landed in the working tree; the round note below records it) | `build_document`, `build_document_with_format`, the reader dispatch, the worker engine cache, pictures, preview, budgets, `relabel`; `ConvertOptions` replaces clap's `Args`; `crates/cli/src/preview.rs` moves in | `cli_test` unchanged and green — the file not moving is the proof, because it runs the built binary as a child and cannot see a new API; the conversion unit tests move beside the code rather than being rewritten; the CLI's extension and limit-refusal tests stay where they are |
| P2 — the manifest trim (landed; the round note in `progress.md` records it) | the reader crates the CLI no longer calls: `[dev-dependencies]` for the ones only `limits_matrix_test` uses (`pdf-parser`, `docx-parser`, `odt-parser`, `ods-parser`, `odp-parser`, `doc-parser`, `xlsx-parser`, `pptx-parser`, `text-parser`), and deletion for the ones nothing under `crates/cli` names (`chart`, `svg`, `layout`, `ocr-engine`) | the same `cli_test` run, plus `cargo check -p pdfextractor-cli --all-targets --no-default-features`: a binary that no longer links the readers must still convert every fixture, and the test-only paths must still compile |
| P3 — a caller-chosen picture and preview location (landed; the round note in `progress.md` records it) | `image_base: Option<&Path>` and `preview: Option<&Path>` on `ConvertOptions`; `output_path` stops being a required argument to the reading; `image_dir_for` moves back to the CLI as its naming helper | `cli_test`'s picture and `--preview` cases unchanged; the `-o -` note that names the folder still prints the same path; `md-exporter`'s existing `image_base` is the only base an export resolves a relative URI against |
| P4 — a typed boundary and per-conversion limits (landed; the round note in `progress.md` records it) | `PipelineError` at the two public entry points (`Limit(LimitError)`, `Encrypted`, `UnsupportedFormat`, `PageRange`, `OcrLangEmpty`, `Io`, `Other(anyhow::Error)`), with `anyhow` left inside the readers; `limits: Limits` on `ConvertOptions` in place of the `OnceLock` and `set_limits`; the flag-named refusals (`--ocr-lang`, `--psm`, `--page-range`) formatted in the CLI | the CLI's exit status `3` for a budget refusal still comes from matching the typed case; `is_limit_refusal` has one definition, in the CLI, and the public one is gone; two documents converted in one process with different ceilings each get their own |
| Not in this workstream | exporters (`md-exporter`, `json-exporter`), compare/redline/gate (`pdfextractor_ui`), `--progress`, cancellation, publishing the crate | each already has a home, so moving it would duplicate a library that exists; cancellation has no design to extract, and a phase for it would be an API invention rather than a move |

**Parity checks, every phase.** `cargo test -p pdfextractor-cli --test cli_test`;
`cargo test -p pdfextractor-cli --test documentation_test` (this section's crate count is
one of the numbers that test holds, so a new member and this sentence move together);
`cargo build -p pdfextractor-cli --no-default-features` (the `ocr` feature is forwarded
to the pipeline, which forwards it to the engine — a broken forward is only visible in
that build); `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo fmt
--all --check`.

**Order.** P2 first: it is the cheapest, and it is what makes the dependency cut real
rather than nominal. P3 and P4 are independent of each other and each is smaller than
two of the per-file phases a horizontal plan would have produced, which is why the
workstream is four phases and not eight.

## Suite facts (held by `documentation_test`)

The workspace's minimum Rust is 1.92 (`rust-version` in `Cargo.toml`); the toolchain it is
built with is pinned at 1.99.0 in `rust-toolchain.toml`, and README states both.

The workspace builds with zero warnings, and the suite holds 1,490 tests on Linux (`cargo test --workspace -- --list`; Windows lists fewer, `job_test` being Unix-only).
A full-suite run also needs the `docling-core` oracle. `docling_core_accepts_our_documents`
fails rather than passing silently when no interpreter loads it: point `DOCLING_PY` at a
Python with `docling-core` installed (`~/.venvs/pdfextractor-docling/bin/python` on the
machine this was developed on), or opt out in so many words with `DOCLING_SKIP_ORACLE=1`
for a run that checks the schema alone. `scripts/test.sh --full` uses that venv when the
interpreter exists, and otherwise stops before compiling with the same two options; it
never opts out on the caller's behalf, so a gate that stops here reads as setup and not
as a regression.

There are 155 end-to-end tests in `cli_test` that run the built binary as a child process.
The golden binary `docling_golden_test` has forty-four tests in the binary: the corpus-wide conformance check, nineteen fixture checks, a version check, twenty-one comparison units and two acceptance tests.
62 real Docling conversions are committed under `test-data/golden/docling/`.

## Review round — 2026-11-22

A full read of the workspace after the security-handler rounds, with the command line
exercised as a user runs it. The defects found, and what was done:

| Finding | Severity | State |
|---|---|---|
| `-i notes.md --to md` (also `.txt`→`--to text`, `.html`→`--to html`) writes the converted document over the file it read | considered, not a defect | left as it is: in-place normalization is tested behaviour (six `cli_test` cases read the Markdown back after the run), the whole document is read before the first write, and every writer replaces its file through a temporary so a failed write leaves the source whole |
| `-o -` piped into `head` panicked (`failed printing to stdout: Broken pipe`) and exited 101 after the first screenful | crash on documented use | fixed — every stdout write goes through `write_stdout`, which stops quietly on `BrokenPipe`; `a_consumer_that_stops_reading_ends_the_stream_without_a_panic` |
| `-i report.pdf -o out` with `out` an existing folder wrote `out.json` beside the folder instead of `out/report.json` inside it | wrong output path | fixed — an existing folder, or a path ending in a separator, is a destination folder; `an_existing_output_folder_receives_the_document` |
| a symlink back to its own folder was followed until the kernel's 40-symlink limit: 41 conversions of one document and a nested copy of the output tree | duplicated work and litter | fixed — the walk remembers resolved directories; `a_symlink_cycle_is_walked_once` |
| the LibreOffice profile was handed over as `file://{path}`, a URI only when the path is a Unix absolute path — a Windows temporary directory with a space in it or a `#` anywhere produced one LibreOffice cannot open | bridge failure on Windows | fixed — `profile_url` writes forward slashes and percent-encodes; `a_profile_path_is_a_file_uri` |
| `-o -` left extracted pictures beside the input without saying so | surprising side effect | fixed — a stderr note names the folder when the document has pictures it wrote (never in `embedded` mode, whose pictures travel in the stream), and the README's `-o` row says it; a new **Exit status** note documents the budget refusal's `3` |
| `test-data/xref_encrypt_no_type.pdf` is untracked, so a fresh checkout's `crypt_test` fails; `tracked_fixtures_test` walks only the golden directories, so it cannot notice | fixture missing from the repository | fixed — committed with the `/Encrypt` round and its `scripts/fixture-owners.tsv` row; the runner's self-test rejects a row for a file that is not in the index, which is how this was found |
| the encrypted fixtures had no `scripts/fixture-owners.tsv` rows, so `scripts/test.sh --path` fell back to the full suite | slow selection | fixed |
| `./scripts/test.sh --self-test` failed on the committed tree: `test-data/make_encrypted_unicode.sh` is a generator, but the coverage audit exempted only `*.py` generators | gate red on a clean checkout | fixed — the rule is the `make_*` name, and the synthetic coverage case pins a shell generator |
| `plan.md` said the branch was `origin/main` plus four commits; it is eight | stale documentation | fixed |

No reading changed in this round. The README's ⚠️ rows (threaded XLSX comments, PPTX
SmartArt and equations, ODT headers and footers, `.doc` character formatting without
LibreOffice) and the *Deferred* list below remain the open capability work.

## Dependency and gate round — 2026-11-23

The dependencies, the toolchain, and the two checks that run on a schedule rather
than on a push.

| Change | Why |
|---|---|
| `quick-xml` 0.36.2 → 0.42.0, in the workspace and in `fuzz/` | the version `plist`/`tauri` already resolved, so the tree keeps one copy. The reader moved: `QName` is converted at the byte boundary, `normalized_value(XmlVersion::Implicit1_0)` replaces the deprecated `unescape_value`, text and CDATA arrive raw, and a reference is its own `Event::GeneralRef` (handled at every reader through the shared `limits::push_reference`). |
| Text and CDATA read with `xml_content(XmlVersion::Implicit1_0)` at 17 sites | restores XML 1.0's EOL normalization (CRLF and a lone CR are one LF), which reading the event bytes directly had dropped. |
| `test-data/crlf_text.docx`, `test-data/make_crlf_text_docx.py`, and the docx test `crlf_in_text_and_cdata_is_normalized_to_lf` | pins it: CRLF, a bare CR and an LF inside a `<w:t>` and inside a CDATA section. The test fails with the `as_ref()` reading (checked by reverting it), so a later simplification cannot pass silently. |
| `unsafe_code = "forbid"` in `[workspace.lints.rust]`, with `[lints] workspace = true` in every member (24 then, 25 once `crates/pipeline` joined) | a new parser cannot bring `unsafe` in quietly; no dependency was added. |
| `rust-toolchain.toml` pins 1.99.0 (clippy, rustfmt); README states the 1.92 minimum | one rustc for the suite, CI and a release. Every job that runs `cargo` installs the pin in a step of its own — `dtolnay/rust-toolchain`, since its automatic install is deprecated — rather than leaving rustup to fetch it. The gates name 1.99.0 on the action's `toolchain` input; fmt and both release legs read the channel out of `rust-toolchain.toml` and pass it to the action, so a bumped pin cannot leave the formatter or a release on the old toolchain while the file stays the one place the version is written. Fuzz stays on nightly through `cargo +nightly`, which never resolves the pin. |
| `.github/workflows/deny.yml` and `deny.toml` | weekly (Mondays, 05:23 UTC) and by hand: `cargo deny check advisories bans licenses` over the `all-features` graph, with the advisory database cached. |
| `.github/workflows/fuzz.yml` | weekly (Mondays, 04:43 UTC) and by hand: seven targets, a `seconds` bound of 1–600, the corpus seeded and cached, findings uploaded for 30 days. The 110-minute job timeout covers 7 × 600 s plus the build, the seeding and the upload, and a failing target no longer skips the rest: the step runs every target, then fails. README's CI prose and `fuzz/README.md` state these figures, including the 30-day retention. |
| `zip` 2.4.2 → 9.8.2 (`default-features = false, features = ["deflate"]`) and `cookie` 0.18.2 → 0.18.3 | the eight advisories the database lists for `zip` are all in paths this workspace never reaches — `extract()`, `ZipStreamReader`, symlink targets, WinZip AES, the legacy Shrink/Reduce/Implode decoders — and 9.8.2 is above every patched floor they state; upgrading clears them without an ignore in `deny.toml`, and the deflate-only build leaves those paths out of the binary at all. `ZipFile::name()` is fallible now, so an undecodable entry name skips that entry (the package gate reports it as `LimitError::Zip`). `cookie` 0.18.3 clears the advisory the first gate run reported for it. |

`deny.toml` lists no vulnerability: its only ignore remains the unmaintained
`chrono` (`RUSTSEC-2026-0543`), and the check ends `advisories ok, bans ok,
licenses ok`.

Checks run this round: `cargo clippy --workspace --all-targets --locked -- -D
warnings` and `cargo fmt --all --check` clean; the limits, chart, docx, xlsx,
pptx, odp, ods, odt and metafile suites green; `cli_test` 137 passed;
`documentation_test` green with the count at 1,320; `cargo deny check advisories
bans licenses` green. The full workspace suite was not re-run, and no workflow was
dispatched.

## Outline heading round — 2026-11-24

- **Measured first.** Across the nine corpus PDFs, six carry outlines: 89 entries.
  67 already agreed with a `section_header` (62 on the same page, 66 at the
  outline's depth); 15 more sat inside a paragraph block the font heuristic had
  not split; 7 were not in the extracted text at all. The unnamed destinations
  were the reason the first implementation saw nothing on five of the six: the
  parser now reads `/Dests` and `/Names /Dests`, not only inline page arrays.
- **Implementation.** `PdfDocument::outline()` reads titles, nesting and direct
  or named destinations; layout takes per-page `HeadingHint`s, matches them on
  letters and digits at a line boundary, splits a heading off a merged paragraph
  and sets its level from the bookmark depth. The old heuristics remain for
  documents with no outline.
- **On the corpus.** Headings 158 -> 167: seq2seq's appendix `A.1`-`B.2`
  recovered at levels 2/3, and one batch-normalization heading no longer carries
  its following body line. No heading changed on the four outline-less PDFs.
  The corpus ratchet recorded the two resulting deltas as accepted, with the
  argument in `compare-baseline.json`'s `note` and in the round note below.
- **Pinned.** `test-data/outline_headings.pdf` (generated by
  `make_outline_headings.py`) has four 10 pt headings that only the outline
  names, nested one level; `test-data/golden/markdown/outline_headings.md` pins
  the `##`/`###` hierarchy.

## OCR engine reuse round — 2026-11-24

- **Benchmark first.** A small std-clock bench (`engine_cost`, no framework) on a
  real scan measured engine construction at **173–176 ms** against **~460–475 ms**
  for one page (20 iterations, release, Linux x86-64). A document that built its
  own engine therefore spent about a quarter of its OCR time on construction.
- **Reuse.** A thread-local engine per Rayon worker now outlives one document and
  is lent to the next; language and page-segmentation mode are part of the slot,
  so a changed setting rebuilds it. A non-OCR document does not start Tesseract.
- **After.** Ten documents through one engine vs ten fresh builds: **667 ms ->
  468 ms median per document (-29.8%)** in the final bench run; earlier runs of
  the same bench measured 593 -> 503 ms and 606 -> 485 ms, so the range is about
  -15% to -30% on this machine. End-to-end debug batch of 16 scans on 4 workers:
  **~37.0 s -> ~35.9 s** (two runs each), with byte-identical output.

## Pipeline extraction round — 2026-11-24

- **Started with `build_document`.** The conversion code now lives in
  `pdfextractor-pipeline`: `build_document`/`build_document_with_format` and the
  readers they dispatch to, OCR engine cache, picture extraction, preview
  writer, budgets and `relabel`. The crate takes `ConvertOptions` instead of
  clap's `Args`, so a caller converts a file without spawning the binary.
- **What stayed.** Argument parsing, input walking, output writers, compare and
  redline, the extension gate and its user-facing refusals. That gate calls the
  library only after the name is accepted, so its messages are unchanged.
- **Parity.** `crates/cli/tests/cli_test.rs` is untouched and runs against the
  binary built on the pipeline. The conversion unit tests moved beside the code
  to the new crate; the CLI keeps its extension and limit-error tests.
- **What remains.** Nothing: P4 (the typed boundary and per-conversion limits)
  landed on 2026-11-25 with the checks that phase ends on, so all four WS8 phases
  are in.

## Review round — 2026-11-25: efficiency and security

A read of every place an untrusted file meets the process: the budget crate, the
archive and XML gates, the PDF security handler, every program the tool starts,
every file it opens or writes on a document's behalf, and both exporters' HTML.

**What held.** Every spawn takes an argv vector and never a shell (the only
`sh -c` calls are in tests); `pdftoppm` and `soffice` are found at fixed paths
rather than through `PATH`; the PDF password travels in the environment and is
removed from every child; the ZIP gate checks declared size, expansion ratio,
package total *and* the bytes actually read; XML `DOCTYPE`s are refused and its
depth bounded; `open_under` walks a document's directory with `O_NOFOLLOW` from
a descriptor it already holds; each writer replaces its file through an
exclusively created sibling; every HTML text and attribute value goes through
`escape`, embedded `data:` URIs included; and `unsafe_code = "forbid"` covers
every member.

| # | Finding | Kind | State |
|---|---|---|---|
| F1 | `image_data_uri` read the document's `uri` verbatim when the caller named no `image_base`: an absolute path, or one climbing out with `..`, was read and embedded as base64. The read with a base refuses both, so the two paths disagreed — and only the based one was tested. | security: a document could name a local file and have its bytes carried into the output | **fixed** — `read_named` makes the same two refusals without a base; `a_picture_without_a_base_still_cannot_name_a_file_outside` |
| F2 | `Preview::to_html` scanned every box once per page, and counted the five kinds in five separate passes. | efficiency: O(pages × boxes), on the path (`--preview`) whose product is the whole overlay | **fixed** — one grouping pass and one counting pass, measured below |
| F3 | `render_pages` matched each rendered PNG to its page with a linear search. | efficiency: O(files × pages) | **fixed** — one page-number map |
| F4 | `Limits::check_zip` read every non-XML entry into a fresh `Vec` only to count it, so the gate held a package's largest picture in memory for nothing. | efficiency: peak memory | **fixed** — non-XML entries are counted through one reused 64 KiB buffer, the actual-byte guarantee unchanged (`a_streamed_count_stops_one_byte_past_the_ceiling`) |
| F5 | `Package::read_name` is a linear scan per part. | efficiency | **fixed, in the half that mattered** — a present name was already a hash after the `zip` 9.8.2 upgrade, but a *miss* fell back to decoding every name: 10,000 absent lookups over 10,000 entries took 19.0 s. `Package` settles that fallback in one walk, and only for a package that stores a name which does not decode to its own bytes; the same misses take 29 ms, flat against a 100-entry package. `a_cp437_name_is_found_by_the_text_it_decodes_to` pins the decode path. |
| F6 | The gate decompresses every entry and the reader decompresses it again. | efficiency | **by design**, measured: the gate must read every entry itself — that is what makes a lying central directory harmless — and the reader's own read is what charges its budget. On a 1.3 MB corpus package the gate pass took 246–290 ms against 199–208 ms for one full reader pass. |

**Measured (F2).** The new `preview_cost` bench (ignored by default; 2,000 pages
× 20 boxes = 40,000 boxes) on this machine, the HTML byte-identical both ways
(18,025,839 bytes): per-page scan **6.18 s**, grouped **1.07 s** — **−83%**.

**Measured (F5, F6).** A present part was already a hash (`zip` 9.8.2 indexes the
central directory): 1,000 reads took 45 ms on both a 100-entry and a 10,000-entry
package. A *miss* was not — the CP437 fallback decodes every name — and readers
ask about parts a package may not have, so 10,000 absent lookups took **19.0 s**
over 10,000 entries (167 ms over 100). Settling the fallback once: **29 ms**, and
13 ms over 100 entries. On `test-data/real/calibre_demo.docx` (1,311,881 bytes,
2,571,770 expanded across 32 parts) the gate's pass took **246–290 ms** against
**199–208 ms** for one full reader pass; that gap is F6, and it stays because it
is the guarantee.

**Plan and outcome.** R1 the no-base image read (fix, test); R2 the overlay's
grouping and the renderer's page map (fix, bench, an ordering test that the
grouping is an index rather than a sort); R3 the streaming count in the ZIP gate
(fix, unit test); R4 the round's parity: `cli_test` 140 unchanged,
`documentation_test` green with the suite at 1,364, the limits, exporter and
pipeline unit suites green, and workspace clippy `-D warnings` with `cargo fmt
--all --check` clean.

## Blocked — needs a decision only the owner can make

- **Pushing the branch.** The rounds recorded above and in `progress.md` are on
  `main` on top of `origin/main` (`ad82c90`), unpushed; nothing here pushes
  without the owner asking.
- **Code signing** of the installers: needs signing identities that are not in this
  repository.
- **macOS testing**: no Mac here; the release workflow's macOS job is the only check.
- **Releasing** (tag, push, publish): the owner pushes after review.

## Next workstreams — started 2026-11-26

The *Deferred* list below is the previous plan's record. Each item there is a workstream
of its own; this section orders them and states the first result, so the next round starts
from a measurement rather than from scratch.

| # | Item | First phase | Exit check |
|---|---|---|---|
| 1 | OCR preprocessing | **landed**: despeckle (`--ocr-despeckle`) and deskew (`--ocr-deskew`), with the measurements below | `cargo test -p pdfextractor-ocr-engine --lib preprocess::` |
| 2 | Vector-page rasterising | **landed** (`--ocr-vector-pages`), with the renderer rule recorded below | `a_page_whose_text_is_vector_art_is_rasterised_and_read` |
| 3 | Non-English and fax fixtures | **landed**: the fax fixture (`fax_scan.png`) and the German scan (`german_scan.png`, from `make_german_scan.py`) | `despeckle_recovers_words_a_faxed_scan_loses`; the German words read when `deu` is installed, and the test skips by name without it |
| 4 | PDF tables and spans | **landed 2026-12-02** (F2): the reader keeps vertical rules, and layout places each ruled row's cells between the boundaries its own band draws, a missing one being a cell's `col_span` | `the_ruled_table_fixture_reads_as_the_grid_its_rules_draw`; no corpus document's agreement falls |
| 5 | Formula regions | **landed 2026-12-02** (F3): a display equation is a `formula` item through layout and the pipeline, standing alone or named by the numbered heading on its baseline | `the_display_equation_fixture_reads_its_equations_as_formulas`; `FORMULA_COUNTS` holds the corpus figures without an accepted delta |
| 6 | EPUB and e-mail | **landed 2026-12-01**: `epub-parser` (container → OPF → spine → the HTML reader) and `eml-parser` (RFC 5322 headers → the MIME tree → the body readers), with a fixture for each | `an_epub_book_is_read_in_its_spine_order`; `an_email_is_read_from_its_headers_and_parts` |
| 7 | Benchmarks with varied sizes | **landed**: `document_cost` over a short brief, a three-page PDF and a fourteen-page paper, serial against a four-thread pool, with the numbers below | `cargo bench -p pdfextractor-cli --bench document_cost` |
| — | GPU, service mode | **priced, not started**: both are the owner's decision, with the cost, what each would remove and what would falsify it in [docs/a5-decision-notes.md](docs/a5-decision-notes.md) — the GPU has no path on Tesseract 5.x at all and no hardware here to measure one, and service mode is not a line in `requirements.md` | the owner's |

**1 — despeckle.** `--ocr-despeckle` replaces the
pixels no neighbour agrees with — a dark speck on paper, a light one inside ink — before
recognition, when the caller asks for it. It keeps the page's grid, so the boxes scale
onto the page exactly as they do without it; a page without specks comes through
unchanged, and a photograph's grain fails the same test, so a photograph is not smoothed.

**Deskew, and the measurement that unblocked it.** `--ocr-deskew` turns a page flat
before recognition. Two earlier estimators were measured on rendered fixtures and
rejected. The profile that replaced them was first written with its shear on the wrong
axis — ink binned along `x - t*y`, which straightens upright strokes — so it answered
zero to a page whose text descends four degrees. Binning along the direction the text
runs (`y - t*x`) reads the tilt: on the real scan turned 2, 4 and 6 degrees and back it
returned exactly those angles, and zero on the upright page. The estimate is acted on
only from half a degree up, so a straight page is never resampled; the turn is about the
centre on the same grid, and the boxes are mapped back through it. `invoice_scan_skewed.png`
(`make_skewed_scan.py`: the scan shrunk to 85 percent inside its frame, then turned ten
degrees about the centre) holds it: turned inside its margin the page loses nothing, and
as stored every line comes back wrong (`ACME SUPPLigg`, `IMvoice 12345`, `Total Due 42 50`,
`TPMK You for your business,`) where the turn reads all four. A CLI sweep at 0.83, 0.85 and
0.87 of the scan's size and 8, 10 and 12 degrees showed that all-four-lost read is a
sampling phase, not a plateau: at 8 degrees the title and the invoice line read as stored,
and `Invoice 12345` returns at 0.84, 0.86, 9 and 12 degrees. The test therefore holds the
stored read to the footer — the one line wrong at every measured point — and to all four
lines after the turn. `invoice_scan_skewed.pdf` (`make_skewed_scan_pdf.py`) is the same
pixels as a picture inset on a larger 330 x 190 point sheet, so the PDF-image path runs
the same measurement, turn and mapping, and the placement its boxes are scaled into is not
the page rect: a scale or an origin taken from the page instead moves every box by 10.9
percent and by 12 and 5 points, where a picture covering the whole sheet would make that
swap a numeric no-op. The test holds the boxes to the page, to the picture's placement,
and to reading order — a mapping applied backwards would put the footer above the title —
and, since a scale a few percent out still lands boxes inside the page, to the boxes the
same scan gives through the image path, placed on the picture at the scan's declared 150
dpi rather than by the ratio of the two pages' sizes: scaling by each page's size also
agrees on failures, a sheet that states the pixel grid as its own size at 0.000 against
99.3 to 152.9 points this way, a picture drawn 3 percent large at 0.000 against 4.2.
Measured, the four lines agree to float noise (2.8e-14 point) in every corner, so the
test allows one pixel of the scan (0.48 point) rather than a fitted number.

**3 — the fax fixture measures the pass.** `fax_scan.png` is the scan with two percent of
its pixels replaced — salt on paper, pepper inside the ink — placed by a fixed generator so
the file is reproducible (`test-data/make_fax_scan.py`). Read as stored, the specks split
the glyphs and Tesseract returns `invoice, 12345` and `Tétal:Duie 42.50`; read with
`--ocr-despeckle` it returns `Invoice 12345` and `Total Due 42.50`, so the two lines the
noise costs are the two the pass recovers. The page is 297.6 x 168 points and one page
either way, and the boxes stay inside it: the pass filters pixels and does not move the
grid. The recovery is partial in the last line (`THiank you for your business.`), which is
what the test asserts instead of claiming the pass restores the scan.

**3 — the German fixture is the language check.** `german_scan.png` is the same 620 x
350 page laid out in German — `Rechnung`, `Gesamtbetrag`, the umlaut in `für`, the `ß` in
`Musterstraße` — so the words under test are ones an English model loses rather than ones
the OCR path already reads. The test runs the CLI with `--ocr-lang deu` and asserts those
lines. Tesseract's German data is a separate install — `tesseract-ocr-deu` on
Debian/Ubuntu, `tesseract-lang` on Homebrew, or `deu.traineddata` in the `tessdata`
directory `TESSDATA_PREFIX` names — and without it Tesseract prints `Failed loading
language 'deu'` and returns an empty page, so the test prints those routes and skips
rather than passing an empty document off as a reading. **The reading was not measured
on the machine this was written on**, which has only `eng` and `osd`: the fixture's
layout is fixed and the German words are asserted, not recorded.

**2 — the rasteriser, and how extraction may use a renderer.** `vector_text.pdf` is the
invoice laid out as text and flattened by Ghostscript with `-dNoOutputFonts`: no font, no
text-showing operator, no image, only filled paths, and `pdftotext` finds nothing on it. A
page like that had no text to read and no image to recognise, so `--ocr-vector-pages`
renders it and recognises the render, and the four lines come back on the page's own 612 x
792 grid.

The documented rule is that the extractor never depends on an external renderer. It holds
because the renderer is *asked for*, never assumed: with the flag off, no lookup and no
process spawn happen, and every document is still read from its own bytes; the preview's
best-effort backdrop is the only other caller. With the flag on and no `pdftoppm`, the
conversion stops at the page that needed it, naming the page and the install — a caller
who asked and cannot be served is told, not handed a page with its text missing. The
lookup itself moved to `crates/pipeline/src/renderer.rs` so both callers share one rule:
fixed install paths or `PDFE_PDFTOPPM`, never `PATH`.

One page per invocation, drawn as displayed, so the page's `/Rotate` is applied once and
the recognised boxes are scaled from the render's grid back to points. The render is at
150 dpi: 150, 200 and 300 each read all four fixture lines, so the cheapest grid that was
measured is the one taken.

**A figure is not a picture.** The first rule also required a page to have no figures,
on the reading that a page with a figure already has something to extract. A real outlined
export breaks that reading: `gs -dNoOutputFonts` on the 14-page TraceMonkey paper produced
**figures on 13 of its 14 pages, 3 to 83 each** — its paragraphs and headings, not
pictures — and outlining `basicapi.pdf` gave one on its first page, which then read
nothing while pages 2 and 3 read. The rule now asks for no text and no **raster** picture; the figure boxes are
still reported, and the render supplies the words. `vector_text_figure.pdf`
(`make_vector_text_pdf.py`, the invoice's lines set 16 points apart) pins it down: one
figure, no text, and all four lines read with the flag.

**7 — three sizes, and what parallel conversion buys.** `document_cost`
(`crates/cli/benches/document_cost.rs`; `cargo bench -p pdfextractor-cli --bench
document_cost`) uses the same std-clock shape as `engine_cost`: `harness = false`, a
warm-up outside the samples, and min/median/p95/mean in milliseconds. It lives in the
CLI because that is where `rayon` and the `--parallel` pool already are; the reading
itself is the pipeline's, called directly so process startup is not in the numbers, and
pictures are described rather than written so the cost is the reading's. The three
fixtures are `brief.docx` (49,679 bytes, 12 text items), `real/basicapi.pdf` (105,779
bytes, 3 pages) and `real/tracemonkey.pdf` (1,016,315 bytes, 14 pages, 296 text items).
Each is timed alone (10 samples), then as four copies — one thread in sequence, then a
four-thread pool (5 samples) — which is what `--parallel 1` and `--parallel 4` do to
four inputs. Medians of one run; a second run reproduced them within 8%:

| fixture | one document | 4 serial | 4 parallel | speedup |
|---|---:|---:|---:|---:|
| `brief.docx` | 9.4 ms | 36.7 ms | 20.8 ms | 1.76x |
| `basicapi.pdf` | 261 ms | 1,121 ms | 596 ms | 1.88x |
| `tracemonkey.pdf` | 124 ms | 521 ms | 264 ms | 1.98x |

The machine measured on has **two physical cores and four hardware threads**
(`i7-3687U`), so just under 2x is its ceiling; 1.76x on the smallest document is the
fixed per-document cost and the pool's dispatch showing. The 3-page PDF costs more than
the 14-page paper because its pages are font- and vector-heavy (TCPDF output), so the
ladder is by document size, not by page count, and the numbers should be read that way.

## Review round — 2026-12-01: the whole project, and what is left

**Run, not read.** `cargo fmt --all --check` clean; `cargo clippy --workspace
--all-targets --locked -- -D warnings` clean; the compare gate over the corpus
(`--input test-data/real --output … --ocr never --parallel 4 --compare
test-data/golden/docling`) exit 0, every held document at or above the whole
ratchet (`tracemonkey.pdf` 99.1%, every other one 100.0%); conversions of a PDF,
a DOCX, a PPTX, an XLSX and a scan through `--to json/md/html/chunks`; and
`--page-range 99` on a three-page file refused with exit 1, the page count and
no output file. Nothing in `crates/` carries a `TODO`, `FIXME`, `todo!()` or
`unimplemented!()`.

**What is actually missing.**

| # | Gap | Evidence | Kind |
|---|---|---|---|
| R1 | EPUB was detected and refused | `formats::zip_family`; the refusal test | capability — **landed this round** |
| R2 | E-mail (`.eml`) was read as plain text | no reader and no accepted extension | capability — **landed this round** |
| R3 | PDF tables are flat rows | `layout::Element::Table { rows: Vec<Vec<String>> }`: no per-cell box, span or header flag; the DOCX/ODT/XLSX grids carry all three | capability |
| R4 | PDF formulas are text | no region heuristic; DOCX OMML already becomes LaTeX | capability, needs a measurement |
| R5 | `.doc` without LibreOffice has no formatting | README's ⚠️ row | capability, low value |
| R6 | Flow formats publish no pages | DOCX/RTF/HTML/EPUB/e-mail; Docling publishes none either | parity — stated, not fixed |
| R7 | `requirements.md` asks for OCR written from the ground up | the OCR is Tesseract through `leptess` | owner decision, deferred |
| R8 | macOS is unverified; Windows was last run on 2026-11-19 | the release workflow is the only macOS check | verification |
| R9 | `Blocked` said `main` was `origin/main` plus one commit | it is the rounds in this plan, unpushed | documentation — fixed here |

**The order left.** R3 and R4 are the work; each is one cycle of the shape
this round used for EPUB and e-mail — a measurement or a pinned fixture first,
the reader or the layout change second, the corpus ratchet as the regression
net.

| Step | Exit check |
|---|---|
| F1 — e-mail: `.eml` headers, `multipart/alternative`, attachments | **landed**: `an_email_is_read_from_its_headers_and_parts` — the generated `message.eml` converts with its subject as the title, its HTML alternative read once, and both picture attachments written beside the JSON |
| F2 — PDF tables on a real grid: cell boxes, spans from ruling lines, header row | **landed 2026-12-02**: the reader keeps vertical rules, layout places each ruled row's cells between the boundaries its own band draws (a missing one is a cell's `col_span`) and marks the row above the heavier rule a header, and the pipeline emits a `GridTable` — `test-data/table_grid.pdf` reads as one 4 x 3 grid with `Included` spanning the last two columns | a pinned fixture's grid matches cell for cell, and no corpus document's agreement falls without an accepted `compare-baseline.json` delta — **met**: the pin asserts the grid cell for cell, the corpus stays 45 tables / 400 cells / none spanning, and `our_output_agrees_with_real_docling_conversions` is green |
| F3 — PDF formula regions | **landed 2026-12-02**: a display equation is a `formula` item through layout and the pipeline whether it stands alone or is named by the numbered heading on its baseline — the nine corpus PDFs read **39** formulas (2/3/2/22/10 on the five equation-bearing documents, none on the four prose-only ones; 40 before C14's font correction stopped one `math_layernorm` split), every one carrying a relation or a function call and standing inside a Docling formula box — and `test-data/equation_region.pdf` reads its three equations as three formulas with no title or heading among them. The corpus delta is accepted in `compare-baseline.json`, with the argument in its `note` | a pinned display equation becomes one `formula` item, the corpus formula count is held per document by `FORMULA_COUNTS`, and the ratchet does not move without an accepted delta — **met**; a piece of an equation (`√`, `i=1`, `−→`) is not an item but is folded back into the equation it touches, and inline math inside a sentence stays in its sentence |
| F4 — `.doc` formatting without the bridge | **landed 2026-12-02**: the fallback reader now reads the paragraph properties — `PAPX` runs from their FKPs and the style index into the `STSH` names — so a `Title`/`Heading` style is a `section_header` with its depth, and a paragraph in a table is a cell: its cell marks build the row, and the row-end mark's `TDefTable` gives each cell its width and vertical-merge bits. With `PATH=/nonexistent`, `legacy_brief.doc` reads `Quarterly Brief` and `Summary` as headings and its table as one 3 x 3 grid with `Revenue` spanning two columns and `North South` spanning two rows. List markers, run (character) formatting and picture pixels are still the bridge's work, not the fallback's. |
| F5 — platform and release | the Windows suite re-run on a Windows host, macOS through the release workflow, signing from the owner; no matrix on a push |

**F2 — landed.** A ruled table's columns are the page's own drawing, so the
reader now keeps the vertical rules it used to drop: `PageContent.vertical_rules`
is the thin-tall counterpart of `rules`, and `ExtractedPage` carries it. Layout
asks them about one row's band at a time — a merge is the boundary that band
does not draw — and groups a table's rows by the columns they share instead of
by equal cell counts, which is what a merged row used to end. Each cell's
`col_span` counts the boundaries it crosses, a rule heavier than the grid's
hairlines marks the row above it a header, and `Element::Table` carries an
optional `TableGrid` beside its flat rows. The pipeline emits that grid as a
`GridTable` with page geometry; a table the page did not place on a grid keeps
the flat reading, unchanged. On `test-data/table_grid.pdf` Table 1 is one **4 x 3**
grid (`Included` spanning the last two columns, the header row marked) and Table 2
is still 3 x 3; the pin that held the flat reading is replaced, not loosened, by
`the_ruled_table_fixture_reads_as_the_grid_its_rules_draw`. The corpus holds:
the nine PDFs read **45 tables and 400 cells, none spanning**, the baseline
unchanged, and the comparison gate passed without a `compare-baseline.json`
delta.

**F3 — landed, as the label.** A display equation is now recognised by its own shape
rather than by its size: `is_formula_line` (`crates/layout`) accepts a line of at most
90 characters that ends no sentence, names an operation (`=` or one of the TeX operators,
or an arrow for an assignment) and holds no word longer than three letters outside a
short list of function names — `L(w) = (y - wx)^2` and `w <- w - a * dL/dw` are formulas,
`The model is x = y.` and `2: for k = 1 : : : K do` are not. The label is applied before
the title and heading tests, so an equation can no longer become a document's title or a
section header by being large, and a formula line always starts an item of its own.
`test-data/equation_region.pdf` now reads three `formula` items between its paragraphs;
the pin that held the flat reading is replaced by
`the_display_equation_fixture_reads_its_equations_as_formulas`. On the corpus the rule
finds **15 formulas** (arxiv 2, gan 2, layernorm 7, seq2seq 4) — all 15 inside Docling's
formula boxes, and none on `tracemonkey`, `irs_f1040`, `basicapi` or `dummy` — against
the **94** empty formula boxes the references mark. The panel pairs what it can as
notation rows; the rest stand one-sided because the reference wrote no text there, and
the characters of a formula are not in the agreement count on either side. The ratchet's
delta is accepted with that argument in `compare-baseline.json`'s `note`.

**F3 phase 2 — the split, and its limit.** A numbered heading that carries its
display is cut where the notation starts: `split_display_equation` takes the first point
at which the rest of the line is a display equation and the part before it has stopped
being a sentence (it ends in a word, not in a connector such as `is`/`of`/`the`, and
holds nothing only code writes), and the suffix must carry notation a sentence would
not — a digit, a TeX operator, a function call or an arrow. The cut line's two halves
are logical lines of layout: the heading keeps its words and label, and the equation
becomes one `formula` item. `math_batchnorm`'s `1 Introduction ℓ / F2(F1(u; Θ1); Θ2)`
now reads as the heading `1 Introduction` and the formula `ℓ / F2(F1(u; Θ1); Θ2)`, and
`3 Normalization via Mini-Batch BN γ,β : x1:::m → y1:::m` as its heading and formula.
A sentence is not cut: the prose test also has to see a heading prefix (a number and at
most eight words). Spanning the corpus, the split took the count from **15 to 76**;
requiring the suffix to carry an equation and folding pieces back took it to **53**,
and comparing that against headings-only (40) and no split at all (38) showed the wider
split mostly moved rows from the reference's side to ours (+10 `oursOnly`, −9
`theirsOnly`) and cost 0.1% agreement, so it was narrowed: the nine PDFs read **40**
formulas (arxiv 2, batchnorm 3, gan 2, layernorm 23, seq2seq 10), still none on the four
prose-only PDFs, with `FORMULA_COUNTS` holding the per-document numbers and the ratchet
delta accepted with its argument in `compare-baseline.json`'s `note`. C14's font
correction later stopped one `math_layernorm` split, so the current counts are **39**
(2/3/2/22/10). What the split
does **not** do: find an equation set beside body columns when no heading introduces it
(that is a geometric problem, not a prose one), or read inline math inside a sentence,
which stays in its sentence.

Not in this order: R6 (parity, stated), R7 (an owner decision — a model-scale
project, not a finishing pass), and the *Deferred* list below, which stays
deferred for the reasons it gives.

## Project review — 2026-12-02: what is left, and the order that finishes it

A read of this plan, `requirements.md`, the README's format table and the tree, with the
corpus and the Docling references measured rather than remembered. The health gate — the
full workspace suite over the current tree — is recorded in `progress.md`.

**What the project is.** A 27-crate Rust workspace, 1,428 tests on Linux, every reader the
plan lists (PDF, DOCX/DOC, ODT/ODS/ODP, EPUB, e-mail, XLSX, PPTX, RTF, HTML, Markdown,
text, CSV, images), five writers, the RAG chunker, page ranges, OCR with preprocessing, the
Tauri window, and a ratchet that compares nine corpus PDFs, the DOCX/XLSX/ODT/ODS/ODP
fixtures and the golden documents with real Docling conversions. Clone, push, sign and
tag are the owner's; nothing here spends CI minutes.

**The gaps, measured now.**

| # | Gap | Evidence | Kind |
|---|---|---|---|
| A1 | F3 — a PDF equation is read as a paragraph | Docling's nine PDF references hold **94 formula items** (`arxiv_attention` 6, `math_batchnorm` 19, `math_gan` 10, `math_layernorm` 35, `math_seq2seq` 24; `tracemonkey`, `irs_f1040`, `basicapi`, `dummy` none), **every one with empty text** — they are boxes, not notation. Ours held **0** before C3, **15** after it, **76** once the split landed, **53** when C6 required a formula to carry an equation and folded pieces back, and **40** once C7 narrowed the split to numbered headings, every one inside a Docling formula box. The split takes a heading and the display it introduces (`1 Introduction ℓ / F2(F1(u; Θ1); Θ2)`) apart into two items; the rejoin puts a radical above its line and a sum's limits below it back with the equation; a sentence that reaches an equation stays one paragraph, and inline math inside it stays in its sentence. | capability — **closed** for display equations |
| A2 | F4 — legacy `.doc` without LibreOffice | `crates/doc-parser` reads the container, Fib, piece table, subdocuments and now the paragraph properties: `PAPX` runs from the FKP pages, their style index into the `STSH` style names, the `fInTable`/`fTtp` flags and the row-end `TDefTable`. So a `Title`/`Heading N` style is a `section_header` at its depth and a table is a real grid with column and row spans (`C4`). `CHPX` (character properties) is read over the piece table (`C25`): a run's bold and its size, so a paragraph whose every run is bold and set above the body's size is a `section_header` — a headline the document makes by its formatting alone, which the bridge read and the fallback did not. The model has no field for a face or an italic, so neither is read, and a picture is a placeholder with no pixels. The fallback path now has its own end-to-end check, `a_legacy_doc_reads_its_headings_and_table_without_libreoffice`, which runs the built CLI with `PATH=/nonexistent`; the bridge test still holds `legacy_brief.doc` to `brief.docx` item for item where LibreOffice is installed. | capability — **closed** for headings, table grids, lists, formatted headlines and a run's emphasis (`C26`); a face and picture pixels remain |
| A3 | Housekeeping | The EPUB/e-mail round, the F2 measurement, the F2 grid round, the legacy `.doc` paragraph work and the F3 rounds are committed locally (`af691f0`, `6e2edbc`, `9a5a0d0`, `86401c1`, `866244a`), as are the two reviews and the A5/A4 notes (`bbd4f6f`, `675194f`, `606da4a`); nothing is pushed. | process |
| A4 | Release verification | The Windows suite was last run on 2026-11-19 (`--no-default-features`, 1,220 passed on the merged tree); macOS has never run a test, and `test.yml` has only Linux legs. Signing identities are not here, so the release stays unsigned on purpose. The rehearsal is written out command by command — what to capture and how to read a failure — in [docs/a4-release-rehearsal.md](docs/a4-release-rehearsal.md): the Windows suite, the oracle choice and lints, the vcpkg OCR build the suite cannot cover, then the macOS leg from a `v*` tag (pre-flight version check, per-job green meaning, `otool` and checksum verification, failure table). The release workflow runs no tests, so a green tag is a packaging result, not a suite result. | owner |
| A5 | Requirements that conflict with the plan | `requirements.md` asks for OCR written from the ground up and a GPU path if one is detected; the **service mode this row used to name is not in the brief** — it is the old plan's parity row against `docling-serve`, recorded as out of scope, and the notes correct that. The OCR is Tesseract through `leptess`. Each ask's cost, what it would remove, and what would falsify the recommendation is in [docs/a5-decision-notes.md](docs/a5-decision-notes.md): **keep Tesseract** (the reuse boundary already names `leptess`; the borrowed part is `recognize()`, ~30 lines), **drop GPU as stated** (Tesseract 5.4.0 deleted OpenCL; the LSTM engine never had it; no GPU here or in CI to measure a win), **defer service mode** (a product, not a finishing step). | owner decision |
| A6 | Documentation drift | The README fixture tree did not list `book.epub`, `message.eml` or `table_grid.pdf` (fixed with the first review). The second review found the README still saying the built-in `.doc` reader cannot read headings or table grids, which C4 landed; the `.doc` row and its limitations entry are corrected here. | documentation |

**The order.** Each cycle ends on a command or a file, and the corpus ratchet is the
regression net for every reading change.

| Cycle | Work | Exit check |
|---|---|---|
| C0 | The health gate over the current tree: the full workspace suite, the compare gate and the documented counts. | **landed 2026-12-02**: `scripts/test.sh --full` exit 0 — 102 targets, 1,401 passed, 0 failed, 1 ignored (the `preview_cost` bench), the Works bridge test skipping by name without `PDFE_WORKS_SAMPLES`; the compare gate ran inside `docling_golden_test` with `DOCLING_PY` set; `documentation_test` green at the counts below. |
| C1 | Housekeeping: the README's fixture tree (done above) and the three landed rounds committed locally, one per round. Nothing is pushed. | `git status` clean; `git log` names the EPUB/e-mail round, the F2 measurement and the F2 grid. |
| C2 | F3 phase 1 — measure first: a hand-drawn display-equation fixture and a pinned test of today's flat reading, beside the corpus measurement above. | **landed 2026-12-02**: `test-data/equation_region.pdf` (`make_equation_region_pdf.py`) pins the reading — the first equation becomes the document's **title** and the other two become **section headers**, and no item is a formula; the corpus measurement is the A1 row. No layout change. |
| C3 | F3 phase 2 — split a display equation off the line it shared with prose, label it `formula`, and keep the corpus honest. | **landed 2026-12-02**: the equation fixture reads three `formula` items with no title or heading among them; `is_formula_line` labels a display line and `split_display_equation` cuts a heading or paragraph at the point its notation starts; the nine PDFs read 76 formulas when this landed (C6 later required each item to carry an equation and rejoined pieces, for 53), the delta is accepted in `compare-baseline.json` with its argument in the `note`, and `FORMULA_COUNTS` holds the current counts. Inline math stays in its sentence. |
| C4 | F4 — the paragraph properties (`PAPX`) over the existing piece-table reader: the style index into the `STSH` names for headings, and `fInTable`/`fTtp`/`TDefTable` for a real grid with its spans. | **landed 2026-12-02**: with `PATH=/nonexistent` (no LibreOffice), `legacy_brief.doc` reads `Quarterly Brief` and `Summary` as `section_header` items (level 1 for `Summary`) and its table as one 3 x 3 grid — `Revenue` spanning columns 1–2 and `North South` spanning rows 1–2, the covered slot not written — pinned by `a_legacy_doc_reads_its_headings_and_table_without_libreoffice`; the bridge test is unchanged and green where LibreOffice is present. `CHPX` (list markers, hyperlink formatting) is not read: a list entry stays a paragraph, as stated in A2. |
| C5 | F5 — the release rehearsal: the Windows suite on a Windows host and the macOS leg from a `v*` tag are the owner's; here, the workflow is read against the suite the release builds. | the owner's run; no push and no dispatch from here. |
| C6 | F3 refinement — a formula must carry an equation: a relation with an operand on each side or a named call, and a piece the page set on its own line is folded back into the equation it touches rather than labelled. | **landed 2026-12-02**: `carries_equation` gates the label, so `√`, `i=1`, `= 0` and `−→` stop being `formula` items, and `rejoin_equation_pieces` folds a radical above or a sum's limits below into its line. The nine PDFs read **53** formulas (3/10/4/25/11); math_layernorm pairs 22 notation rows for 25 items (was 22 of 30) with `oursOnly` 88 → 71, and the ratchet deltas are accepted in `compare-baseline.json` with the argument in its `note`. C7 then measured and narrowed the split itself. |
| C7 | F3 scoped — question the split as a whole: compare the full split, splitting only heading-introduced displays, and no split, on formula count and on the ratchet; keep the narrowest that earns its rows. | **landed 2026-12-02**: the three policies over the corpus read 53 formulas (41 notation, 473 `oursOnly`, 155 `theirsOnly`), 40 (35, 463, 164) and 38 (33, 463, 165); the full split mostly moved rows from the reference's side to ours and cost agreement, so `heading_prefix` now limits the split to a numbered heading that carries its display. The nine PDFs read **40** formulas at that point (2/3/2/23/10; C14's font correction later stopped one `math_layernorm` split, for 39), agreement is 0.9929 / 0.9992 / 0.9975 / 0.9993 / 0.9992, and the deltas against the split acceptance are in `compare-baseline.json`'s `note`. |
| C8 | Second review — check the tree, `requirements.md` and the README against what the suites now prove, then run the full local gate. | **landed 2026-12-02**: the README still said the built-in `.doc` reader read no headings and flattened tables to tabs, which C4 landed; the `.doc` row and its limitations entry now state the PAPX reading (headings, table grids with spans) and keep list markers and run formatting as the bridge's. `scripts/test.sh --full` then ran over the committed tree: **102 targets, 1,419 passed, 0 failed, 1 ignored** (the `preview_cost` bench), exit 0, with the Docling oracle on `~/.venvs/pdfextractor-docling` and the corpus compare gate inside it. No code changed. |
| C9 | Third review — audit the tree, the *Deferred* list and the README against the landed rounds, and measure one reading-order question the ratchet cannot see. | **landed 2026-12-02**: no in-scope code gap. Drift fixed: the README's release example still said `v0.1.0` (`v0.2.0` now), the *Deferred* list still named table cells/spans and heuristic formula regions, both landed as F2/F3, and the GPU/service row now points at the A5 notes. The measurement: the six PDF references that carry captions hold **45**; ours labels **7 of `tracemonkey`'s 12**, and the other five are spliced into column text (the *Deferred* entry above states it). `scripts/test.sh --changed --since 866244a` selected the documentation test, **4 passed**; no code changed. |
| C10 | First follow-up after the finishing pass: make the comparison report *measure* what row counts could not — per-label precision and recall, a block-order score, and the reference's items we emit nothing for. | **landed 2026-12-02**: `diff::Summary` carries `labels` (per label: ours, its answered/agreed counts, the reference's the same way; precision is agreed over answered, recall is agreed over all of the reference's items), `order` (the share of matched block pairs in the same relative order — the alignment's own pairs cannot cross, so the blocks it left one-sided are matched by their words for the score) and `missing` (the reference's items on a row with no block of ours, grouped by label with clipped samples). The panel draws them, the CLI prints them under each document's line, and the corpus report adds an `order` column, a whole-corpus label table and a missing-items section. Measured: `checkbox_unselected` **0/51** recall (47 of the 51 answered with another label), `caption` **27/56**, `text` 2181/2956; order over **1,616** matched blocks (`tracemonkey` 84.1% of 165, `irs_f1040` 97.9% of 49); **559** reference items stand on no row of ours (`text` 367, `formula` 59, `caption` 20, `checkbox_unselected` 4). None of the three is in `Numbers`: they measure a reading rather than hold it, so the baseline is unchanged and the ratchet still passes. |
| C11 | Second follow-up after the finishing pass, measured before any reading change: four one-page CJK and right-to-left PDF fixtures with real Docling references, and a pinned record of what the reader holds today. | **landed 2026-12-02**: `test-data/make_multiscript_pdfs.py` writes `cjk_chinese.pdf`, `cjk_japanese.pdf`, `rtl_hebrew.pdf` and `rtl_arabic.pdf` (a heading and two paragraphs each, Noto fonts), and `test-data/golden/docling/` carries Docling's reading of each. Measured (`--ocr never`, against the references): Chinese **100%** agreement and Japanese **100%**, all three paragraphs of each verbatim; the Japanese heading reads as body text (one demotion in `LABEL_BUDGETS`). Hebrew **6.0%** and Arabic **7.4%**: the letters are gone and only digits, punctuation and `PDF` survive. Cause, proven with a two-font probe: LibreOffice draws a right-to-left line in more than one font — digits and punctuation in a Latin face, letters in the Hebrew/Arabic one, inside the same text object — and the content reader fixes the line's decoder at line start (`line_font_name` in `crates/pdf-parser/src/content.rs`), so the letters are decoded through the Latin font's `/ToUnicode` and dropped as unmapped codes. `multiscript_test.rs` pins today's letters-absent reading, `TEXT_FLOORS` records 0.06/0.07, and the four documents were added to `compare-baseline.json` with no existing entry changed. The fix — switching the decoder on `Tf` within a line — is the next follow-up; no reading code changed here. |
| C12 | Third follow-up: compile the Windows suite's configuration on Linux by cross-compilation, so a Windows-only break is caught without a Windows host or a CI minute. | **landed 2026-12-02**: `rustup target add x86_64-pc-windows-msvc`, then `cargo check --workspace --all-targets --no-default-features --target x86_64-pc-windows-msvc --locked` exits 0 in 1m13s: every target of the suite's no-window, no-OCR configuration, `cfg(windows)` code and test targets included. It found a real break: `crates/md-exporter`'s picture walk called `MetadataExt::volume_serial_number` and `file_index`, which are behind the unstable `windows_by_handle` feature, so a Windows build could not compile them. `open_under` now holds the opened file to the path with `same-file` handles (already resolved in the lockfile), reading the same two values through `GetFileInformationByHandle`; the Unix `openat` walk and its identity test are unchanged. README and `docs/a4-release-rehearsal.md` (W0a) state the command; no CI job was added, the check being local by design. |
| C13 | Fourth follow-up: a determinism check over the corpus — the same input must write byte-identical JSON at `--parallel 1` and at a higher thread count, so hash order or a thread's completion order cannot silently reorder output. | **landed 2026-12-02**: the check found the defect it exists for before it could pass. `DoclingDocument::pages` was a `HashMap`, so even two one-thread runs wrote its page keys in a different order (the thread count only widened the spread). It is now a `BTreeMap<i32, Page>`, ordered by page number and serialized as Docling's string keys. `crates/cli/tests/determinism_test.rs` converts `test-data/real` as a directory at `--parallel 1` and 4 with `--ocr never` and the LibreOffice bridge off, then compares every JSON file byte for byte, naming the document and the first differing byte. 183 s; nothing else in the output changed. |
| C14 | Fifth follow-up, the first reading fix of the finishing pass: decode each text run with the font in effect at that point, not the font the line began with, so a `Tf` switch inside a line reaches its run. | **landed 2026-12-02**: `decoder!` now prefers `font_name` (`crates/pdf-parser/src/content.rs`), and the span still reports the line's first font. The two right-to-left pages hold every character their references hold, agreement **0.0603 → 1.0** and **0.0738 → 1.0**; the same correction reaches mid-line font switches in the TeX papers (arxiv_attention 0.9929 → 0.9933, math_batchnorm 0.9992 → 0.99997, math_gan 0.9975 → 0.9997, math_layernorm 0.9993 → 0.9998, math_seq2seq 0.9992 → 0.9995, tracemonkey 0.99071 → 0.99077), and the three small count regressions are rows re-split by the corrected widths. The deltas are accepted in `compare-baseline.json`'s `note`; `TEXT_FLOORS` drops both RTL entries (a follow-up records them again at the measured 1.0, so that measurement is held rather than the global 0.85); `multiscript_test.rs` now asserts the reference's letter counts and pins the still-visual word order. One `math_layernorm` display stopped being split from its heading (formulas 23 → 22, all of Docling's text-bearing equations still read), so `FORMULA_COUNTS` and the README state 39; the corpus report, `documentation_test`, the Docling acceptance test and the format goldens pass (the `irs_f1040` YAML's eight box values were regenerated for the corrected widths). |
| C15 | Bidi ordering: put a right-to-left line back into reading order. Reverse the visual run **at glyph-cluster level** (a lam-alef glyph maps to two characters and must stay whole), re-reverse the Latin/digit runs inside it, and place runs by their x position rather than stream order; spaces collapse to one. | **landed 2026-12-03**: `crates/pdf-parser/src/bidi.rs` reverses a right-to-left line at glyph-cluster level. `FontDecoder::decode_glyphs` keeps one string per glyph, so a lam-alef glyph (`لا`) is one unit and is never split; a combining mark is folded into the glyph it follows, each Latin/digit run is re-reversed, whitespace takes the paragraph's direction (which keeps `New York` whole) and collapses to one space, and runs are placed by the x of their first glyph — the producer's own kern and glyph advances (`pen_em` in `content.rs`), not the text object's origin, because LibreOffice places a line's punctuation and spaces by kerning. Such a line arrives in several text objects on one baseline, so `join_right_to_left` first joins the pieces that share a baseline, are contiguous and read right to left together. A line whose right-to-left letters do not outnumber its Latin ones, and a pen that travels left (already in reading order), are left as drawn. `multiscript_test.rs` now asserts the generator's own sentences — both headings exactly and every word of both paragraphs in order — and the letter counts of the references: the Hebrew and Arabic pages read `בדיקת חילוץ טקסט` / `اختبار استخراج النص`, with `2026` and `PDF` forwards and the Arabic damma on its letter. Punctuation keeps the space the page draws before it (`בעברית .`), which is how Docling reads it too. The corpus report is byte-identical to the run before this change, order column included — only the two RTL fixtures carry a bidi line, and their rows stay 3 (1 differs, 2 only ours) because Docling merges each page into a single text item. |
| C16 | CJK heading detection: the Japanese heading is 10.5 pt, the same size as the body, because LibreOffice ignored the 18 pt bold style; the size rule cannot see it. Read the font's weight/`BaseFont` — or, when the font says nothing, the title the document states about itself. | **landed 2026-12-03**: the weight is not there to read. `cjk_japanese.pdf` draws its heading with `/F1 10.5 Tf`, the face and size its paragraphs use, and that face's descriptor is `/Flags 4` (no ForceBold), `/StemV 80`, `/FontName CAAAAA+NotoSansCJKjp-Regular`; `cjk_chinese.pdf` is the same, so no weight or `BaseFont` rule could have found either heading. What both files do state is their own title: the trailer's `/Info` carries `/Title` as UTF-16BE — `日本語の組版と抽出` and `中文排版与文本抽取`, the headings themselves. `PdfDocument::title()` (`crates/pdf-parser/src/parser.rs`) reads the newest trailer's (or cross-reference stream's) `/Info /Title`, decodes the UTF-16BE byte-order mark the lexer keeps as one char per byte, and refuses a title with no letter or digit in it; `crates/pipeline/src/lib.rs` hands it to `analyze_page_with_headings` beside the outline hints, and a group is a level-1 `section_header` when it is page 1, one whole line in the upper third, and its words are the title's — a title-styled line still takes the size rule first (`dummy.pdf` keeps its `title`), and the same words quoted in the body stay body text. Both CJK fixtures read their heading this way with their text unchanged, and `LABEL_BUDGETS` has no entry for `cjk_japanese` (or for any document's heading: 10 rows to 9). The corpus ratchet is unchanged, labels not being in its `Numbers`, and the corpus text, the Docling acceptance test and the format goldens hold. |
| C17 | Caption and reading order around a full-width block on a two-column page. `tracemonkey` labels 7 of 12 captions; five are spliced into column text because the caption shares a baseline with the column and no gap cuts the run. Use the caption's geometry (short line, small type, proximity to a figure/table, column overlap) and the column model rather than a label-only rule. | exit: caption recall on `tracemonkey` 12/12 and the block-order score above 95% of its matched blocks; corpus agreement holds or rises and every delta is accepted in the baseline's `note`. |
| C18 | **Landed.** Legacy `.doc` without LibreOffice: list markers and `HYPERLINK` results over the existing piece table, so a list entry is a list item and a link is not flat text. `sprmPIlfo`/`sprmPIlvl` are read from the paragraph and its style, and the marker is the style's own name (`List Bullet` → `\u{F0B7}`, `List Number` → `1.`): the fixture's list tables name no level text (`rgistd` `0x0FFF`, `PlfLfo` `-1`) and its link is a field, not a `0x080A` run — both measured. | met: the fallback test asserts four `list_item`s with their markers and the link's URL with `PATH=/nonexistent`; the bridge test passes unchanged with LibreOffice present. |
| C19 | Remaining format geometry: DOCX page size/margins, a rotation angle on page boxes, and slide transitions in PPTX/ODP. | exit: each is read into the document model and pinned by its format suite; the Docling schema and corpus ratchet still pass. |
| C20 | Release verification (owner): the Windows suite on a Windows host, the macOS leg from a `v*` tag, signing, and the OCR-from-scratch/GPU decision. | the owner's run; no push, dispatch or signing from here. |

## Project review — 2026-12-03: the measured gaps, and the cycles that finish them

**Health, run not read.** At `171bcfe` the full local gate is green — **104 targets,
1,437 passed, 0 failed, 1 ignored** (the `preview_cost` bench), zero compiler warnings,
the Docling oracle on, the corpus compare gate inside it — and so are
`documentation_test` (the suite lists 1,446 tests) and `cargo fmt --all --check`. No
crate carries a `TODO`, `FIXME`, `todo!()` or `unimplemented!()`. Nothing is pushed.

**What is left, measured now.** The suites hold text well (corpus agreement 99.1–100%)
and structure less well. These are the gaps, each with the number that says so:

| # | Gap | Measurement | Kind |
|---|---|---|---|
| B1 | Reading order on a page set in two columns with a full-width block | **Measured on the C59 tree** (the 2026-12-03 figures are in C17's row): `tracemonkey` reads **447 rows — 39 `same`, 144 `differs`, 96 only ours — and 85.2% of 182 matched blocks in order**, from 432 / 25 / 139 / 84 / 84.1% of analogue pairs at C17. C47's gutter cut, C57's bibliography joins and C59's table guard are what moved it; C59 read the seven grids built over its two columns as the columns themselves, which took `Abstract` and five section headings out of table cells. Seven of its captions are `caption` items and two still carry a column line (`Figure 7 shows … applied to a nested Later, the program mi…`, `Figure 12. … The speedup vs. interpreter is s…`): the caption's spans share a baseline with the column and no gap in that row is wide enough for `runs_of` to cut, which is C17b's closed question. | reading — largely closed; the caption splice is the residue and is measured |
| B2 | Captions across the corpus | `caption` recall **30/56** with **18** reference captions we emit nothing for (C17b measured 27/56 on the 2026-12-04 tree); ours **59** items, precision **30/47 · 63.8%**. C17b's four builds are the record of what a boundary cannot buy here: a caption in these PDFs is a full-width justified short line, which is what a paragraph's last line is. | reading — closed on geometry; the remainder is a vision model's question |
| B3 | Headings | **226 of 234** reference headings held (96.6%), and the label table's `section_header` recall **186/220 · 84.5%**, from 158/196 · 0.806 on 2026-12-03. What is left is one each on `tracemonkey` (`6.1 Calling Compiled Traces`, spliced on a page whose gutter `page_gutter` does not find — the bandless cut C43, C45 and C48 refused), `math_gan` (a table row of digits Docling labels a heading), `arxiv_attention` (the same two labels in the other order) and `master_animations_impress` (the slide's own `draw:name`), and three on `drawing` (two strings Docling emits both as a table cell and as a `section_header`, and one whose words the reference holds differently). | reading — direct formatting, closed to reference artefacts plus the bandless cut |
| B4 | Form checkboxes | **Closed by C22**: `irs_f1040`'s `checkbox_unselected` recall is **47/51** (92.2%), from **0/51** — the form's `/Widget` annotations are items of their own now, and the four boxes still unanswered are C24's measurement. | capability — landed |
| B5 | `.doc` without the bridge | `CHPX` is read for a run's bold, italic and size (`C25`/`C26`), carried beside the model like a quotation, so a formatted headline is a heading and a bold or italic paragraph is `**…**`/`*…*` in the Markdown — read back on the paragraph path and written `<strong>`/`<em>` in the HTML (`C28`); lists and links are read (`C18`). A face has no field, and pictures stay placeholders (A2/C4/C25/C26 state it). | capability |
| B6 | Format geometry | **Decided 2026-12-04.** Slide transitions are read (C19). DOCX page size is read from `w:sectPr`'s `pgSz` but not published, and `w:pgMar` margins and a rotation angle on boxes stay deferred: a Docling page is `size` and `page_no` only, and 38 of the 62 references — every flow document — publish `"pages": {}`, so there is no field to hold either and no reference to pin one. | capability, low value each — deferred on the Docling schema |
| B7 | Release verification | The Windows suite last ran 2026-11-19; macOS never; the release is unsigned on purpose. `docs/a4-release-rehearsal.md` is the script. | owner |

**The cycles that finish it.** Each starts with a measurement or a pinned fixture and
ends on a command; the corpus ratchet is the regression net, budgets may only shrink,
and a baseline delta needs its argument in `compare-baseline.json`'s `note`.

| Cycle | Work | Exit check |
|---|---|---|
| C17a | **Measured, not shipped.** The column model: find the page's gutters (vertical corridors no cell crosses) and cut rows at them, so a caption set between two columns is its own item and the columns read whole. Three corridor cuts and then the lane model were written and measured on 2026-12-03 (below); every one lost to the ratchet, so none is in the tree — the lane model read `tracemonkey` 432 → 1,220 rows with placed items 41 → 23 in 16 and 7 corpus documents worse. | Deferred to the lane model: no document's `differs`, `oursOnly`, agreement or block order worse, and `tracemonkey`'s spliced Figures 1 and 2 read as their own items — the numbers in `progress.md`'s C17a record. |
| C17b | **Closed 2026-12-04 — measured and refused, moved to *Deferred*.** Four builds measured against the ratchet, every one either costing documents or changing no reading, and no working signal among them: a caption in these PDFs is a full-width justified short line, exactly what a paragraph's last line is. Caption boundaries after C17a: a `Figure N.`/`Table N.` line that stands in its own column is a `caption` and does not merge with the paragraph below it. The lane model (caption cell as its own run, lanes from the uncovered bands, lane breaks) is one build; the caption line's own boundary (a line opening `Figure`/`Table` that stops short of its column's right edge starts and ends its own item; a full-width line opening the same way stays prose) is the second, measured 2026-12-04. | `caption` recall over the corpus **27/56 → ≥ 45/56** not reached: the lane build left it **27/56** and cost 7 documents (`progress.md` C17a); the caption line's boundary read **28/56** (ours 57 → 67) and the ratchet refused it on **5** documents; the boundary's third build — lanes from the blocks' heights and common left and right edges before any cut, a sentence ended above it — reached **28/56** (ours 57 → 59) and read **2 documents worse** by one one-sided row each (`math_layernorm` 71 → 72, `math_seq2seq` 101 → 102), refused too; the gap below a caption line (a figure follows it, so the next line begins more than its own height below) read exactly the baseline's **27/56** (ours 57), no document better or worse — the boundary never cuts in the corpus — so it ships nothing and is reverted — `tracemonkey` rows 432 → 438 (`differs` 139 → 142, `oursOnly` 84 → 89), `arxiv_attention` 97 → 100 / 117 → 120, `math_seq2seq` 119 → 123 / 101 → 106, `math_layernorm` 79 → 81 / 71 → 73 and `math_gan` 88 → 90 — recorded here and in `progress.md`'s C17b, whose ignored spec was dropped on 2026-12-04 so nothing in the tree pins a refused reading. **The floor: geometry is exhausted.** Four builds measured every shape a reader can see — the line's own width, the lane a caption sits in, the mark it opens with, the gap below it — and each either cost documents or changed no reading, so no further geometric variant is measured. **The 20 missing captions stay missing**: no plan item claims them; they stay counted in the report's missing section (`caption` **20** of 559) as the record of what these readers do not read, and they are read again only when Docling's reference or the visual comparison names a marker the corpus has — a caption's own column, a smaller type, a box the figure states — none of which the four builds found. |
| C21 | **Landed.** DOCX heading properties: `word/styles.xml` is read for a style's *name* and the `w:b`/`w:sz` it states, a run is read for its own, and a paragraph whose runs are all bold and set above the body size is a `section_header` — gated to documents whose style table names no heading, because `drawing.docx` sets its article titles in bold at 13–14 pt over 12 pt body text and Docling keeps those as text. | `drawing.docx`'s demotions **15 → 0** and `LABEL_BUDGETS` shrank with it; every other DOCX fixture and the ratchet unchanged. |
| C22 | **Landed.** AcroForm widgets: a `/Btn` widget's `/Rect` and its `/AS` (or the field's `/V`) become a `checkbox_unselected` (or `checkbox_selected`) item carrying its line's words, which leave the prose. | `irs_f1040`'s `checkbox_unselected` recall **0/51 → 47/51** (92.2%); agreement 1.0 → 0.999, order 0.979 → 0.968 and the ratchet moved with an accepted delta (below) — the caption cells a vision model finds are not guessed here. |
| C18 | **Landed.** `.doc` `CHPX`: list markers (`sprmPIlfo`/`sprmPIlvl` from the paragraph and its style; the marker is the style's name, since the list tables name no level text) and a `HYPERLINK` field's URL. | the fallback test reads the fixture's four list entries as `list_item`s with `\u{F0B7}`, `1.` and `2.`, and `The filing` with its URL; the bridge comparison unchanged and passing. |
| C19 | **Landed (transitions); DOCX page margins and a page's rotation angle stay deferred — decided 2026-12-04.** A slide's `p:transition` is read into `Transition` (`crates/pptx-parser`) — the effect element, its `dir`/`orient`, the slide's `spd` and `advTm` — and becomes one notes-layer item in the ODP reader's text (`Transition: fade (speed slow, advance 2000 ms)`), pinned by `a_transition_is_a_notes_item` on `transition_deck.pptx` (authored by `make_transition_pptx.py`) and two parser tests. Neither remaining gap gets a field: a Docling page is `size` and `page_no` only, `BoundingBox` is `l, t, r, b, coord_origin` and `Provenance` is `page_no, bbox, charspan`, so a margin and a rotation have nowhere to go in the model the output is compared against. The page size a DOCX does state is read from `w:sectPr`'s `pgSz` as a parser fact (`DocxDocument`, pinned by `reports_the_section_page_size`) and is *not published*, because 38 of the 62 Docling references — every flow document — publish `"pages": {}`: a page no block sits on is the claim bug 46 removed, and `w:pgMar` being unread costs nothing while that holds. Both are read again when Docling's model names a margin or a rotation angle; the README's flow-format and rotation rows and `progress.md` state both reasons in the same words. | the transition is pinned by its format suite; the Docling schema and the ratchet pass, and no reference publishes a page for a margin or a rotation to disagree on. |
| C23 | **Landed.** Closing review: the tree, `requirements.md` and the README against what the suites now prove, then the full local gate. | `scripts/test.sh --full` exit 0, **104 targets, 1,444 passed, 0 failed, 2 ignored**, no warnings — and it found `irs_f1040`'s HTML, text, YAML and Markdown goldens stale since C22, now regenerated. Every count in `plan.md`, `progress.md`, the README and `documentation_test` matches the tree; C17b is closed (2026-12-04), C18 and C19 landed, and C27 is the next cycle. |
| C24 | **Measured, not shipped.** `irs_f1040`'s four unanswered boxes are three defects: a widget on no text line that Docling's region joins to the prose (`Check here if your main home…`), a `Single` our reading places on page 2, and two captions the box's own line does not reach (`(6)` ends 18.75 pt away, past the 18 pt field gap). Measured again 2026-12-03: 24 pt → `48/51` and a row only the reference has; 19 pt → `47/51`, `(6)` answered for `(7) Credits`; straddling the box → `40/51`. | No reading change: every candidate moves the ratchet or the recall, and the cut is pinned by `cutting_the_wide_widget_claim…` on `irs_f1040` — placed items 359 → 354 in 29 → 28 rows, the income headings merged — so the reading is byte-identical and the corpus report passes (61 documents). The wide-widget `inside` branch stays; the numbers and the two discarded column readings are `progress.md` C24. |
| C25 | **Landed.** `.doc` character properties (`CHPX`): the FKPs `PlcfBteChpx` names give a run its `sprmCFBold` and `sprmCHps`, read over the piece table's FC space, and a paragraph whose every run is bold and whose words are set above the body's size is a `section_header` — a stylesheet-named heading still wins. | `headline_in_formatting.doc` (`make_legacy_doc.py`) reads `Outlook` as a `section_header` with `PATH=/nonexistent`, pinned by `a_legacy_doc_reads_a_headline_by_its_formatting_without_libreoffice` and `a_headline_in_formatting_is_a_heading`; the brief pair's fallback and bridge comparisons, every other fixture and the corpus ratchet unchanged. |
| C26 | **Landed.** A `.doc` run's formatting carried through: `sprmCFItalic` joins bold and size, the paragraph's `DocFormat` (every run bold/italic, the size its words are set in) rides on `DocItem::Text` and on `TextItem::formatting` — beside the model and skipped in the JSON, the way a quotation is — and the Markdown writer sets a paragraph in `**…**`/`*…*`/`***…***`. | `headline_in_formatting.doc` writes `## Outlook` and `**Directions held.**` with `PATH=/nonexistent`, pinned by the fallback CLI test and the parser's `DocFormat` assertions; the bridge comparison, the Markdown fixed points (17) and the corpus ratchet (11) unchanged. |
| C27 | **Already landed by C21 — not open.** The row named a run's own `w:rPr` `w:b`/`w:sz` read beside its style; C21 already reads exactly that (`count_run` asks the run's own property first and the paragraph's style second), so the row needed no code and is recorded as covered rather than measured again. What B3 still missed is a *PDF* heading by shape, which C31 below has since landed. | `section_header` **167/220 · 75.9%** rises or holds over all 61 compared documents and no document is worse: `math_seq2seq` **10**, `math_layernorm` 4, `math_gan` 3, `FloatingPictures.doc` 3 and one each on `dummy`, `irs_f1040`, `tracemonkey` are the misses to read; the corpus ratchet passes. |
| C28 | **Landed.** The formatting read back, and in the HTML: a paragraph whose whole words sit inside `***…***`, `**…**` or `*…*` reads as bold, italic or both (`read_emphasis`), the label `**Notes:**` stays a label (the reader strips it in `note_text`), and the HTML writer wraps the same item in `<strong>`, `<em>` or both. | `/tmp` Markdown read with `-o -`: `**Directions held.**`, `*softly spoken words*` and `***Both at once.***` come back byte-identical, `A **middle** mark, and a price of $15,750.` keeps its marks and its dollars, and `--include-notes` keeps `> **Notes:** …` with the HTML `<strong>Notes:</strong>` inside the aside; Markdown fixed points **17 passed**, md-exporter **130 passed**, `documentation_test` 4 passed at 1,455. |
| C29 | **Landed.** The legacy-DOCX fixture generator keeps an unchanged pair: `write_pair` writes the native document into a scratch directory and compares its zip parts with the committed one (`package_parts`, the entries' own bytes and never their headers), copying the pair only when they differ, and `stamp_fields.doc` is written once and only again with `--force`. | Two runs in the tree left `git status` with the script alone; a deleted pair came back with parts equal to the committed one; a script one paragraph longer rewrote the pair with `document.xml` changed; `--force` rewrote the stamped file; `cli_test`'s `.doc` tests **6 passed**. |
| C30 | **Landed.** A legacy `.doc` picture's OfficeArt blip: the Data stream's blip records are scanned in order (instance `0x46A`/`0x46B` JPEG, `0x6E0`/`0x6E1` PNG, `0x7A8`/`0x7A9` DIB), the body read after the `rgbUid`s and tag (17 bytes, 33 when the instance's low bit is set), so `DocItem::Picture { image }` carries its own bytes and media type and the pipeline writes the image beside the JSON. | `legacy_brief.doc`'s picture carries a JPEG: the body is **15,684 bytes** at 398 + 17 (the record's 15,701 bytes hold the 17-byte `rgbUid` and tag), and `two_pictures.doc` (by `make_legacy_doc.py`) carries a JPEG and then a PNG, **15,684 and 11,520 bytes** at 222 and 16,154 — so the k-th picture character takes the k-th blip in its own place and media type; both are pinned by `a_legacy_picture_carries_its_own_bytes_and_media_type`; the bridge comparison and the `.doc` tests **6 passed**, the corpus ratchet **11 passed**, the parser **16 + 13**, and the furniture pictures stay placeholders. |
| C31 | **Landed.** A PDF heading by its shape, C21's DOCX rule read from the text state: the font's own statement of weight makes a string bold (`/FontDescriptor` `/Flags` bit 19 ForceBold, `/FontWeight` ≥ 600, or the face's name — `Medi`, `CMBX`, `Bd`/`Blk`/`Demi`), synthetic bold `Tr 2` counts, and a line whose every string is bold and set at or above the body's size (half a point of slack for a page drawn at a 0.996 scale) is a `section_header`, standing on its own out of the paragraph it was set beside. Under C21's gate: a document whose outline names headings keeps them and the face is not read to cut a line out of a paragraph (C33 opened the label half of that gate; the split stays closed). A bold second line of a first-page title stays the title, and a page whose largest text is the body itself has no title to name — a bold line in its upper third is read as a heading. | `section_header` **167 → 170/220 · 77.3%**; ours **221 → 224** items, matched **169/200 · 84.5%**; `math_gan` and `tracemonkey` are the only readings that moved (`math_gan`'s three misses — `Acknowledgments` and the two `end for` lines — now read, and `tracemonkey`'s four subsections split off their body text); the other 59 — `arxiv_attention`, `irs_f1040`, `math_layernorm` and the rest — are byte-identical, diffed rather than inferred from the ratchet: all 61 documents converted by the tree before C31 (`3898f89`) and by the C31 tree, `diff -rq` over the JSON naming exactly those two files, and two runs of one tree differing in nothing; the corpus ratchet **11 passed** over 61 documents with no document worse. A caption keeps its label however it is set (`Table 1. …` in the ruled-table fixture is bold at the body's size). Each weight path is pinned on its own: descriptor `/Flags` bit 19 and `/FontWeight` by `a_font_descriptor_states_its_own_boldness`, `Tr 2` by `a_render_mode_that_strokes_the_glyphs_is_bold`, and the face name by `a_font_name_says_whether_its_face_is_bold`. The heading rule itself by `a_bold_line_at_the_body_size_is_a_heading_by_its_shape`, `a_bold_body_size_line_is_text_when_the_document_names_its_headings`, `a_bold_line_below_the_body_size_stays_text`, `a_bold_caption_at_the_body_size_stays_a_caption` and `a_wrapped_bold_title_keeps_its_second_line`. |
| C32 | **Landed.** A heading the page letter-spaces: `math_seq2seq` sets every heading as a large capital and then small capitals (`A BSTRACT`, `N EURAL M ACHINE`), and the tracking between the two was read as a word. A same-line `Td` that changes the font size is now compared in points — an advance is counted in em of the face that drew it, so the old em arithmetic compared two different units across a size switch — and, when it follows an uppercase letter and lands within **0.15 em**, is read as that capital's own tracking rather than a word gap. The uppercase letter is the guard: `math_batchnorm`'s `for k`, `Figure 3: For` and `batch x` are the same magnitudes after a lowercase letter, a digit or punctuation and keep their spaces. | Heading recall — the text-anchored measure the Docling acceptance makes — for `math_seq2seq` **0 → 33 of 35** reference headings kept, 1 read as body text (`The translation by the RNNencdec-50 is`) and the whole title line not found because the page sets it as a title plus a heading where the reference states one; corpus-wide **202 of 228** kept (0.886), 8 read as body text, 18 not found. The corpus label table, which matches by position rather than by words, holds at `section_header` **170/220 · 77.3%**. The ratchet passes over 61 documents with no document worse, and the whole-corpus byte diff moves exactly `math_seq2seq.json` and `tracemonkey.json` — `math_batchnorm.json` byte-identical — with `math_seq2seq`'s rows reading `same` **54 → 84** and `differs` **119 → 89**, and `tracemonkey` `same` **25 → 27** and `differs` unchanged at 139 (rows 432 → 436); every tracemonkey change is tracking removed before punctuation and inside `FORCESSTACK`. Pinned by `tracking_after_a_larger_capital_is_not_a_space`, `a_word_gap_after_a_capital_at_a_size_change_is_a_space` and `a_small_gap_after_a_lowercase_letter_is_a_space`, and `LABEL_BUDGETS` tightens `math_seq2seq` **10 → 1**. |
| C33 | **Landed.** C21's outline gate was read two ways. Opening it whole — the shape rule both splitting and labelling — was measured and refused: heading recall rises, but `arxiv_attention` reflows and gains 2 one-sided rows (`117 → 119`), and `math_layernorm`'s three authors are labelled headings. The gate now stops only the **split**: a bold block that is already its own item is labelled by its shape even when the document's outline names headings, because an outline names the numbered headings and not every heading the page sets. Nothing regroups, so no paragraph moves. | `section_header` **170 → 176/220 · 80.0%**; ours **224 → 234** items, matched **169/200 → 175/207 · 84.5%**; the corpus ratchet **11 passed** twice on one binary with identical tables and no document worse. The Docling acceptance: **202 → 207 of 228** reference headings kept (0.908), **8 → 3** read as body text — `math_layernorm` **25 kept / 4 demoted → 29 / 0** and `dummy`'s one heading found. Exactly three corpus JSONs move — `dummy`, `math_layernorm`, `math_seq2seq` — by ten labels and no text (three of `math_layernorm`'s eight are its authors); `dummy`'s Markdown, HTML and YAML goldens are regenerated (`## Dummy PDF file`), and `LABEL_BUDGETS` tightens `math_layernorm` **4 → 0** and `dummy` **1 → 0**. Pinned by `a_standalone_bold_line_is_a_heading_when_the_document_names_its_headings` and `a_bold_line_the_outline_names_no_heading_for_is_not_cut_from_its_paragraph`. |
| C34 | **Measured, not shipped.** `math_batchnorm`'s six not-found reference headings (`2`, `3`, `3.1`, `3.2`, `3.3`, `3.4`) are reading order, not a heading rule. The page is set in two columns **9.9 pt apart** — 1.1 em over its 9.96 pt body, under `RUN_GAP_EM`'s 1.5 em — and the fonts it sets its body in (non-embedded Times-Roman/Bold/Italic) declare no `/Widths`, so every span box is the average-glyph estimate of 0.5 em per character and runs past the gutter: the line `not have to readjust to compensate for the change in the` ends at **301.1** in glyphs and at **351.0** in our box, 40 pt into the next column. Nothing separates the columns, so each row reads as one line of both and a heading is spliced with the text beside it. A page gutter read from where a quarter of the rows open a second run, cut into runs and split at by the XY-cut, recovers all six. | Variant A (the run boxes clipped at the gutter so the split can see it) takes the document's reference headings **13 → 19 of 19**, and the acceptance with it (**207 → 213 of 228**), but its paragraph grouping then over-splits: **196 → 312** items against the reference's 207, because an estimated right edge cannot say that a line stops short. The ratchet refuses: `math_batchnorm` `differs` **86 → 105** and only-ours **82 → 156**, `tracemonkey` only-ours **84 → 148**. Variant B (the cut marked on the runs, the box left honest) never separates the columns at all — a one-cell line whose estimated box straddles the gutter tears the group — so heading recall holds at **13 of 19**, and the wrapped-heading join it carried along puts `math_batchnorm` at **86 → 88** and `tracemonkey` at **139 → 140** with **84 → 86** one-sided rows. Both are worse than the baseline, so no reading changed: the tree is byte-identical and the corpus report passes (**11 passed**, 61 documents, no document worse). What would unblock it is a parser step, named here rather than started: read the standard-14 metrics when a font declares no `/Widths`, which is what lets a column say where its own lines end. **C39's cheap test of that last sentence (2026-12-05) says the widths are not the over-split's cause:** with a page-gutter cut re-built on top of a Times-like average, the reading of `math_batchnorm` goes 196 items → **325** at 0.5 em, → **332** at 0.45 em and → **366** at 0.40 em (the document's own glyph average, from `pdftotext`), so sharpening the estimate does not thin the over-split at all; the fragmentation is the cut itself (formula rows, short lines and two-line headings each an item), and an *average*, however tuned, cannot make a per-line box exact enough for `full_width`'s 5 pt tolerance. What the standard-14 table would buy is the gutter being visible without a gutter heuristic — C38's and C39's six headings — not a better paragraph split. The heading halves do read correctly now (`2 Towards Reducing Internal` and `Covariate Shift` as two adjacent heading items), so the six stay unfound only because a wrapped bold heading is still cut in two. |
| C35 | **Landed.** `math_seq2seq`'s title is set as two blocks and Docling states one heading: `NEURAL MACHINE TRANSLATION` over `BY JOINTLY LEARNING TO ALIGN AND TRANSLATE`, the whole title in small capitals. The page opens the first line with a capital set larger (`N`, reported at 17.22 pt) and the second with a small capital (`BY`, 13.77 pt), and a line's size is read from the string it opens with, so `size_changed` cut the title in two and the halves were labelled `title` and `section_header`. A title's second line is now part of the title when it stands under the title-sized line at its own left edge, above the body's size, inside the title's third of the page and on the title's own leading (0.75 em); a marker on it still breaks it, so a numbered heading under a title is not its second line. | The Docling acceptance for the document goes **33 → 34 of 35** reference headings kept (0 not found, 1 demoted — `The translation by the RNNencdec-50 is`, a caption line Docling calls a heading), and corpus-wide **206 → 207 of 228** (0.908; **19 → 18** not found — counted with the comparison's own anchor, which reads the tree C34 left at 206). The reading moves exactly one document: `math_seq2seq.json` **321 → 320** items, the two blocks merged and no text changed, and all 61 corpus JSONs were diffed rather than inferred — the whole corpus converted by the tree before and after (`--ocr never`), `diff -rq` naming only that file. The corpus ratchet **11 passed** with every document at or better; the baseline is unchanged because no floor moved, and the panel's label table is identical before and after (ours **233**, `section_header` **175/220 · 79.5%**). Pinned by `a_title_whose_second_line_is_set_a_step_smaller_stays_one_title` and, for the boundary, `a_heading_below_the_title_is_not_its_second_line`; the suite holds **1,471** tests. |
| C36 | **Refused.** `tracemonkey`'s five missing and one demoted reference headings are one cause, and it is not the label rules: the page's **boxes are twice as wide as they are drawn**. `pdftotext -bbox` puts `primarily algebraic identities that allow DOUBLE to be replaced` at x 66.95–293.1 (226 pt); our span was 67–508.3 (441 pt). An instrumented trace of the content stream says why: the producer draws the line word by word and positions the next word with a same-line `Td dx=142.70`, and `line_advance += jump` added that jump on top of the advances already counted — with `jump = dx / font_size` measured in the *following* run's size (7.17 pt small capitals over an 8.97 pt line), 19.9 em instead of 15.9 — while the box is `line_advance * line_font_size`, so a smaller face's advance was then multiplied by the larger line's size. The left column's lines therefore reached across the 24 pt gutter into the right one, no vertical band was left uncovered, and the XY-cut never split the page: it was read column-interleaved by baseline, which is why `5.2 Register Allocation`, `6.4 Preemption`, `6.6 Correctness`, `Abstract` and `8. Related Work` were inside sentences rather than items. A second, smaller cause stood behind it on page 8: the two-row table rule accepted `5.2 Register Allocation` beside `called as functions using standard native calling conventions` as a table, and that block spanned the page. | Measured with both fixed (the pen counted in points, and a two-row grid required to be short entries on both sides): the document goes **22 kept / 1 demoted / 5 missing → 25 / 0 / 3** and the corpus **207 → 210 of 228** (the 61 documents measured with the comparison's own anchor, which reads this tree at 207: the C35 row's 208 is one above it, so it is the per-document figures, not these totals, that the rows compare). The ratchet then refused **seven documents**, so nothing was kept: `arxiv_attention` differs 97 → 112 and only-ours 117 → 134, `irs_f1040` only-ours 20 → 59 with character agreement 99.9% → 99.4% and placed items 359 → 352, `math_batchnorm` 86/70, `math_gan` only-ours 88 → 95, `math_layernorm` differs 76 → 78 and 34 → 41, `math_seq2seq` differs 89 → 107, `tracemonkey` only-ours 84 → 169 — eight of the 61 readings move. A narrower variant (the jump alone, width left in em) does not split the columns, so it recovers no heading. All three edits were reverted; the reading is unchanged and this row is the measurement. |
| C37 | **Landed.** The Docling acceptance printed the headings we hold but only **budgeted** the demoted ones, so a heading lost outright passed silently: a regression in C32's letter-spaced capitals would not demote a heading, it would splice one into a body line, and `headings_demoted` would not move. `HEADING_FLOORS` in `crates/cli/tests/docling_golden_test.rs` now holds each document's **kept** count at the value this run measured — 23 documents, **207** headings, `math_seq2seq` at **34 of 35**, `math_layernorm` 29 of 29, `calibre_demo` 17 of 17, `tracemonkey` 22 of 28 — and every document not listed is held to none, so a document that starts keeping headings is free to. The comparison now carries `headings_missing` next to `headings_demoted` and reports both, the failure names the headings that are gone or read as body text, and the note every document prints reads `N heading(s) kept, M demoted, K not found`. | The floors are the acceptance as this tree reads it: **44 passed** with the oracle on (the Docling suite, 61 documents), `documentation_test` **4 passed**, `cargo fmt --all --check` clean. They may only rise, and `test-data/golden/README.md` records the reason each figure is where it is: C35's joined title is why `math_seq2seq` reads 34, and the floor is what keeps that gain from going quietly back. |
| C38 | **Refused.** `math_batchnorm`'s six missing reference headings — `2 Towards Reducing Internal Covariate Shift`, `3 Normalization via Mini-Batch Statistics`, `3.1 Training and Inference with BatchNormalized Networks`, `3.2 Batch-Normalized Convolutional Networks`, `3.3 Batch Normalization enables higher learning rates`, `3.4 Batch Normalization regularizes the model`, on pages 2, 3, 4, 4, 5 and 5 — were measured one by one, and each sits on a baseline it shares with the **neighbouring column's line**: the page's two columns are a consistent **9.8–10.0 pt** apart (1.0 em of its 9.96 pt body), which is *narrower* than the space between the heading's own words (15.3 pt = 1.5 em, measured on `3 Normalization via Mini-Batch`: 182.0→197.3 and 215.6→230.9), so no gap can separate the columns without cutting the heading into words. Worse, our row's **cells overlap**: on page 4 at y=662.2 the left line's cell is `[72.0..346.0]` and the heading's `[311.0..544.2]`, where the left line truly ends at **301.0** — the fonts declare no `/Widths`, so the box is the average of 0.5 em per character and reaches 45 pt too far, past the gutter and into the heading; `cell.left - previous.right` is negative and the run is never cut. The three headings that wrap (`3`, `3.1`, `3.3`) have their second line on another item — `Statistics` at x=93, indented 21 pt, on a row that also carries the right column's formula (`BN γ,β : x1...m→ y1...m`) — so the wrap is the same splice, not a second cause. | This cycle's own attempt, a `heading_continuation` that joins a heading's second line when it stands at the heading's own size and edge (suppressing `bold_break`), measured **no change at all**: `math_batchnorm` stays at **13 kept of 19, 196 items**, because those second lines are indented and their rows are shared with the neighbour column, so the rule never fires. What the six need is two changes and both are larger than one cycle: the **standard-14 widths** for fonts that declare none — the unblocker C34 named, and it must come *first*, since without it there is no gap to cut at — and then a run break at the page's own gutter (**1.0 em**, under `RUN_GAP_EM`'s 1.5). C34 measured the shortcut, clipping the run boxes at the gutter, and the ratchet refused it (196 → 312 items). No reading changed: the tree is identical, `pdfextractor-layout` **72 passed**, `cargo fmt --all --check` clean. |
| C39 | **Refused.** The fourteen headings the reference still does not find were measured one by one, and they have **three** causes, none of them a label:

* `math_batchnorm`'s six (C38): the page's gutter is 9.8–10.0 pt, under the 15.3 pt between the heading's own words, and the row's cells overlap (`[72..346]` beside `[311..544]`) because the fonts declare no widths and every box is the 0.5 em average.
* `tracemonkey`'s five: each sits **inside a table**. The page's two-column band is read as a grid when one cell of a row is short — and the heading is that short cell (`Abstract | and is used for the application logic…`, five rows; `5.2 Register Allocation | called as functions…`; `6.4 Preemption` in the right column of four rows; `6.6 Correctness | call-threaded…`; `8. Related Work` in the right column of four rows). We build 7 tables on this document; Docling builds 2.
* `drawing.docx`'s three: they are **inside a table cell** — table 1's cell is `'Ведомости и МАЗАЙ Вкратце 13.04.2006,'`, two headings joined in one cell, and Docling itself emits those strings both as cells and as section headers; the third, `Moody's присвоило корпоративный рейтинг «Саа1» компании Омск Водоканал`, is a paragraph whose words are not the reference's.

| The cycle's rule: a table continues only into a row that is a table row itself (`is_table_row` on every continuation, not only the first). Measured over the 62-document corpus: **one document moved** — `tracemonkey`, kept **22 → 26**, missing **5 → 1**, items 301 → 305, tables 7 → 3, recovering `Abstract`, `6.4 Preemption`, `6.6 Correctness` and `8. Related Work`; `5.2` stayed a table (both its rows carry a short cell — `5.2 Register Allocation`, 24 characters, and `FASTCALL on x86).`, 17 — and its section number satisfies the two-row "carries a number" test). But the four came back **spliced with the neighbouring column's line** (`'6.6 Correctness call-threaded JavaScript interpreter used in Apple's WebKit, and During development,'`, `'clock cycles by the number of bytecodes executed in the base 8. Related Work'`): dropping the table leaves the band as one leaf, so the columns' lines join. The ratchet refused it — `tracemonkey: form line(s) placed: 34 row(s) for 41 item(s) → 35 row(s) for 42 item(s)`, **1 document worse** — and the +4 was a spliced anchor, not a better reading of the page. Reverted: tree identical, `pdfextractor-layout` 72 passed, `cargo fmt --all --check` clean. The Docling suite was not run — the ratchet refused first. |
| C40 | **Measured, refused.** C34's unblocker was built and measured: the standard 14's own advances for a font that declares no `/Widths` (a `standard14` table from the URW base-35 AFMs — Times and Helvetica in four styles plus Courier at 600 — for the codes 32..=126, keyed by `/BaseFont` with the subset prefix dropped and the style read off the name, reached only when the font states no widths, and used for the **box** only: the pen's travel and the `Td` reading are untouched, so C36's finding is not reopened). | **The byte diff is small and the ratchet still refuses.** 6 of 61 documents change at all (`arxiv_attention`, `basicapi`, `math_batchnorm`, `math_gan`, `math_layernorm`, `math_seq2seq`); only `math_batchnorm` moves in structure (196 → 210 items) and **no document loses a heading** — 207 kept before and after, 3 demoted, 18 not found. The report refuses it on one line: `math_batchnorm: rows that differ 86 → 102`. The same document's other numbers move the other way in the same run — rows 272 → 264, `same` 18 → 23, rows only ours 82 → 74, character agreement 99.997% → **100.0%** — so the sixteen new `differs` are rows that used to be one-sided and now pair up and disagree, which the ratchet counts in one direction only. **Re-trying the column split with the widths in place does not unblock it:** C39's gutter cut, which gave 325 items against the 0.5 em average, gives **342** with the metrics, and `math_batchnorm` still reads **13 of 19** headings. Its six are read correctly now (`2 Towards Reducing Internal` and `Covariate Shift` as two adjacent `section_header`s), so what keeps them out is that a wrapped bold heading is still cut in two — not the widths, and not the columns. Reverted: tree identical, `pdfextractor-pdf-parser` 82 passed, `pdfextractor-layout` 73 passed, `cargo fmt --all --check` clean. The trade is recorded rather than taken: accepting it is a deliberate `CORPUS_BASELINE=update`, and that is the owner's call. |
C41 took the decision C40 left open: the advances are kept, the baseline is rewritten from the run (`math_batchnorm` differs 86 → 102 while its one-sided rows fall 30 and it gains the equation `z = g (W u + b)`), and the Docling acceptance passes 44 of 44 — after `FORMULA_COUNTS` records the fourth formula, which is the equation the sentence around it used to hold. Heading totals are unchanged at 207 kept, 3 demoted, 18 not found, and `math_batchnorm` now reads 1.000 text agreement with all 13 of its headings kept.
C42 landed the wrapped-heading join on its own: a bold heading and the bold line it continues are one item, which recovers `irs_f1040`'s `Presidential Election Campaign` (corpus 207/3/18 → 208/2/18, ratchet 11/11, Docling acceptance 44/44). `math_batchnorm`'s six stay out, and the reason is measured rather than guessed: the column cut that makes their halves clean takes the document to 17 of 19 but the ratchet refuses six documents, because the cut also clips the lines that really do span both columns.
| C41 | **Landed.** C40's advances, rebuilt and kept, with the baseline update taken deliberately. `crates/pdf-parser/src/standard14.rs` holds the eight proportional faces of the standard 14 (Times and Helvetica in four styles, from the URW base-35 AFMs, metric-compatible to Adobe's) plus Courier at 600, for the codes 32..=126; `FontDecoder::standard_width` reads it only when the font declares no `/Widths`, only for a simple font, and only for printable ASCII, and the flush in `content.rs` uses it for the **box** — the pen's travel and the `Td` reading are untouched, so C36's finding stands. | **The readings it changes, and the trade it was accepted with.** 6 of 61 documents change; none of them loses a heading — the corpus totals are **207 kept, 3 demoted, 18 not found**, identical to `HEAD` — and only `math_batchnorm` moves in structure, 196 → 210 items. It gains a **fourth real equation**: `z = g (W u + b)` used to be spliced into the sentence beside it (`...unaffected by the scale of z = g (W u + b) its parameters...`) and is now an item of its own, with the sentence reading whole. The baseline was then rewritten on purpose (`CORPUS_BASELINE=update`), and its diff is nine lines in two documents: `math_batchnorm` rows 272 → 264, `same` 18 → 23, notation 3 → 4, `differs` 86 → 102, only ours 82 → 74, only Docling's 68 → **46**, joins 16 → 31; `math_seq2seq` rows 370 → 369, only ours 101 → 100. The sixteen new `differs` are rows that used to be one-sided and now pair; the one-sided rows fell by 30. With that baseline the ratchet passes, 11 of 11. |
| C42 | **Kept, one heading.** A heading that wraps over two lines is one heading: `paragraphs_in` now keeps a bold, heading-sized line together with the bold line directly under it when it starts at the heading's own left edge (or up to three em in from it), does not run past the line it continues, and is not numbered — and a run's boldness is now its own cells' rather than its row's, so a heading set beside another column's body text no longer loses the bold that says what it is. | **The measurement.** One document changes: `irs_f1040`, where `Presidential Election Campaign` was read as body text (a demotion) and is now a `section_header`, at the same 151 items. The corpus goes **207 kept / 3 demoted / 18 not found → 208 / 2 / 18**: one heading more, no heading lost, and the ratchet passes 11 of 11. **`math_batchnorm`'s six do not move** (still 13 of 19, 210 items): without the columns cut apart their two halves arrive with the other column's text spliced into them — `…the change in the 2 Towards Reducing Internal distr…` — so there is nothing clean to join. **The columns, measured and refused:** C39's gutter cut rebuilt with this join turns the six into clean pairs and takes `math_batchnorm` from 13 to **17** (corpus 213 / 1 / 14), but the ratchet refuses six documents — `irs_f1040`, `math_batchnorm` (rows only ours 74 → 155, items 210 → 305), `math_gan`, `math_layernorm`, `math_seq2seq`, `tracemonkey` (rows only ours 84 → 176, items 301 → 505) — because clipping every run that straddles the gutter also cuts the lines that legitimately span both columns, the abstract and the algorithm boxes among them. Reverted; the wrapped heading is landed on its own. |
| C43 | **Refused.** A wrapped heading that the other column's line sits inside was measured with a page-level gutter band and **no** page cut: the band is found from the page's own rows (`page_gutter`), a row's runs are separated only where a **heading** of a different size sits across it, and the heading's second line is then joined across the intervening other-column line. All six of `math_batchnorm`'s reference headings come out as one `section_header` each (`2`, `3`, `3.1`, `3.2`, `3.3`, `3.4`), the document holds **18 of the reference's 19** headings (12 at `HEAD`), and its items go 210 → 208. **The ratchet refuses it at two documents, by one row each:** `math_layernorm` rows only ours 71 → 72 (its author grid is read as three columns where the reference reads one block) and `tracemonkey` rows that differ 139 → 140. Three variants were measured: splitting **every** row that crosses the gutter (refused on four documents — `math_batchnorm` only ours 74 → 115, `math_layernorm` 71 → 90, `math_seq2seq` 100 → 113, `tracemonkey` 139 → 156 with only ours 84 → 176, placed 34 rows → 27); the heading-only, size-changing split above; and that split with a heading that never wrapped put back into its row, which again refused the same two. The six are readable; the row radar charges a page whose gridded lines the reference holds as one, which is the page-level column model's work, not a paragraph rule's. | **Reverted.** The rule and the three refused variants are recorded in `progress.md`; the tree is at `HEAD` (`39521f6`). |
| C44 | **Landed.** The corpus's heading count is a file and a gate rather than a script. `test-data/golden/heading-baseline.json` remembers, per document, how many of the reference's headings have their words carried by a heading item of ours (`kept`) and how many headings the reference wrote (`theirs`), read off the panel's own rows with the anchor rule the cycles quote — letters and digits only, three or more of them. A document whose `kept` falls fails `corpus_report_test` naming both counts (`math_batchnorm: headings held 14 → 13 of the reference's 19`); a document whose count rises passes, because the file is a floor; and a document this machine cannot measure keeps what the file remembers, as it does in the row baseline. At `HEAD` the corpus holds **215 of 234** headings across 61 documents (`math_batchnorm` 13 of 19 and `irs_f1040` 6 of 6, the figures C40–C43 quote). `HEADING_BASELINE=update` rewrites the file on its own, apart from `CORPUS_BASELINE=update`, because a row trade and a heading count are different arguments. | **Checks.** The plain command passes 16 tests; with one document's remembered count raised by one the run fails naming that document and both counts; the `heading_floor` rules (5) pass; `cargo fmt --all --check` clean. |
| C45 | **Refused.** The page-level column model, built and measured: `page_gutter` accepts a band only when the page's own rows run down both sides of it — a quarter of its height on each side, at most half its rows crossing, at least a quarter of its rows standing on both sides, and each side opening at one left edge for half its lines, so a figure's labels and a page of centred equations make no band; `column_bands` reads the page as a sequence of bands — a run of column blocks read down the left and then down the right — with every block that reaches across the band kept whole and placed by its own y, and a run of spanning blocks (a title's lines, a caption's) kept as one group rather than one each; a row's runs are cut at the band only where the two pieces together fill half the page, so a figure's label is not torn from the figure, and a masthead or a foot line (in the margin and isolated, or with a blank wider than half the page) is read across the page; a heading set bold beside a label's row is its own item; and a note's marker is not a form's line number (`5a Pensions` is a digit, one letter and then the text, where `1https://…` is note 1). | **The measurement, and the refusal.** `math_batchnorm` reads all six reference headings as one `section_header` each and holds **19 of 19** (13 at `HEAD`), `irs_f1040` holds 6 of 6, and the corpus goes **215 → 222 of 234** with every document at or above its baseline — the heading ratchet passes with a rise, and `pdfextractor-layout` (73 unit + 6 corpus tests) is green. **The row ratchet refuses it:** `math_batchnorm` rows only ours 74 → 192 (rows that differ 102 → 115), `tracemonkey` only ours 84 → 168 (differs 139 → 159), `math_layernorm` only ours 71 → 72, `math_seq2seq` differs 89 → 92. Read as a column, a leaf's right edge is the column's, so `paragraphs_in` ends a paragraph at every short line: our items go 210 → 347 for a reference of 207, and a reading finer than the reference's paragraph-level items leaves them one-sided. Two wider variants were measured and refused harder (every wide blank splitting a line: only ours 74 → 232 and 84 → 254), and one narrower (no line split but the header rows merging as at `HEAD`) costs `math_batchnorm`'s `2 Towards…` and `irs_f1040`'s `Presidential Election Campaign`. The residue is the paragraph rule's assumption that a leaf is a page. | **Reverted.** The model and its variants are recorded in `progress.md`; the tree is at `HEAD` (`0b94453`). |
| C46 | **Landed.** The ratchet measures reading order. C45 was refused on `rows only ours` alone — the one number that rises when a reading is *finer* than the reference's — while the two readings were measurably further apart on the thing B1 is about: read with the page-level model, `tracemonkey` puts **95.5%** of its 193 matched block pairs in the reference's order against `HEAD`'s **84.4%** of 168, holds **29** rows only the reference against 89 and reads **99.47%** of the reference's characters against 99.08%, and `math_batchnorm` goes 0.941 → **0.970** with `theirsOnly` 46 → 23; `irs_f1040` 0.968 → 0.973 and `math_seq2seq` is unchanged at 0.9435, both in the tree already. `diff::Numbers` now carries that share and the pair count beside `agreement` (`order`, `orderPairs`, `serde(default)` so a memory written before them still reads), and `Numbers::worse_than` refuses a document whose share falls from **ten pairs or more** on either side (`ORDER_PAIRS_TO_HOLD`), naming it `reading order 95.5% → 84.4% over 168 block pair(s)`. The baseline is regenerated: two keys per document, and `irs_f1040`'s C42 join recorded (`same` 27 → 28, `differs` 83 → 82, no document worse). | the corpus ratchet **16 passed** over 61 documents both with `CORPUS_BASELINE=update` (which wrote the new keys) and against it; `pdfextractor-ui` **125 passed**, the compare mode **17 passed**, `cargo fmt --all --check` clean. Pinned by `a_reading_order_that_falls_is_a_regression_and_one_that_rises_is_not` (a fall of 11.1 points over 168 pairs refuses; the same rise passes; a share that moves over fewer than ten pairs is not held). Not landed: C45's model itself, which still costs `rows only ours` — the next cycle's question is the mirror verdict, a block of ours lying wholly inside one item of the reference's, which is what those 168 rows are. |
| C47 | **Landed.** C43's gutter join, rebuilt and kept. `page_gutter` finds the page's own blank band — at least 5 pt wide, prose down both sides for a quarter of its height, at most half its rows crossing it and at least a quarter of its rows with text on both sides without crossing; `heading_across` cuts a row at that band when one side is wholly bold at the body's size or larger and set larger than the other, non-bold side; `join_wrapped_headings` joins the heading's second line back across the other column's line (bold, the heading's size, indented 0.6 em or more, on the heading's side, with at least one far-side line between the two); a `Run.cut` flag makes the paragraphing read a cut row as two columns' lines rather than one; and a run carries its own size now instead of its row's, which is what stops a cut row's body line being labelled by the heading beside it. All six of `math_batchnorm`'s reference headings are one `section_header` each — `2 Towards Reducing Internal Covariate Shift`, `3 Normalization via Mini-Batch Statistics`, `3.1 …Batch- Normalized Networks`, `3.2 …Net- works`, `3.3 …enables higher learning rates`, `3.4 …regularizes the model` — the document holds **19 of 19** (13 at `HEAD`) and its item count is unchanged at **210**; no other document's headings move (corpus kept **215 → 221 of 234**). | The corpus ratchet passes with a **deliberate baseline update** (C41's route), four documents, each argued by its diff: `math_batchnorm` `same` 23 → 33, `differs` 102 → 98, `oursOnly` 74 → 73, order 0.9414 → 0.9438; `tracemonkey` `same` 27 → 33, `theirsOnly` 89 → 87, `contained` 63 → 48, placed 34 → 44 rows for 41 → 51 items, order 0.8441 → 0.8492; `irs_f1040` `same` 28 → 30, `differs` 82 → 78, `theirsOnly` 24 → 23; `math_layernorm` `oursOnly` 71 → 72 — its author grid read as one more item, the tick C43 was refused on, **taken rather than fixed**, with its order 0.8439 → 0.8513. The Docling acceptance passes **44 of 44**; `HEADING_FLOORS` raises `math_batchnorm` **13 → 19** and `heading-baseline.json` records the rise. Pinned by `a_heading_set_across_the_gutter_is_one_item` and `a_bold_line_level_with_the_column_beside_it_is_not_cut`; layout **76 passed** and its corpus tests **6 passed**, `cargo fmt --all --check` clean. |
| C48 | **Refused.** The page-level column model, rebuilt on C47's band. `crosses_the_band` cuts every row whose cell boundary falls inside the band (C47 cut only rows with a heading on one side), and `heading_beside` still cuts a row whose one side is a heading end to end and whose other side has no bold in it, where the space between them is wider than a word space — a form sets its heading 45 pt past its line and the boundary is nowhere near the page's band. A page with a band stops being a set of XY-cut leaves and becomes one: its blocks are partitioned into left, right and spanning, and each column is handed to `paragraphs_in` as its own flow, so a column's lines share the column's own edges and its paragraphs join; spanning blocks (a title's lines, a full-width figure) are kept whole, the ones above the columns first, the ones between the columns between, the ones below last. A heading set in its own box beside a line on the same baseline starts its own line rather than the line's continuation, which is what `irs_f1040`'s `State ZIP code Presidential Election Campaign` needed. | **The measurement, and the refusal.** All six of `math_batchnorm`'s reference headings are one `section_header` each and the corpus keeps **221 of 234**, `irs_f1040` 6 of 6: the headings the row-level split tore come out whole, and `math_batchnorm`'s page 3 reads as two columns of real paragraphs — `vector, and X be the set of these inputs over the training` is the opening of a nine-line left-column paragraph, not nine items. **The row ratchet refuses it harder than C45 refused the first page model:** six documents worse — `math_batchnorm` rows only ours 73 → 153 (rows that differ 98 → 109), `tracemonkey` only ours 84 → 199 (differs 139 → 157), `math_layernorm` 72 → 75, `math_seq2seq` differs 89 → 92 *and* reading order 94.4% → 91.6%, `math_gan` order 93.7% → 93.6%, `irs_f1040` only ours 23 → 27 (29 → 30 rows placed for 359 → 365 items). Read as a column, the paragraph rule's "does the line fill its leaf" is "does the line fill its column": a ragged last line that fills the page but not the column ends a paragraph, and an equation in mid-column breaks the flow on both sides of it — our items go **210 → 305** on `math_batchnorm` and **292 → 517** on `tracemonkey`. The page as one leaf also loses what the XY-cut kept apart: a heading in its own box, a figure's caption, a table's note. The residue is the same one C45 named: the paragraph rule assumes a leaf is a page, and re-cutting the page into columns does not change what the rule is asked. | **Reverted.** The model, its three findings and its numbers are in `progress.md`; the tree is at `HEAD` (`13e2a4d`). |
| C49 | **Refused.** The page-level column model on C47's band, cutting nothing: a page with a band keeps every block whole and is read as left, right and spanning — `column_groups` puts each block on the side its box stands, keeps a block that reaches across the band whole (a title's lines, an abstract, an algorithm box) and places it by its own y (above the columns, between the two column flows, below), and hands each column to `paragraphs_in` as a group of its own so a column's lines are read on the column's edges. Two guards came over from C48: `heading_across` also cuts a row whose right side is a wholly bold box at the body's size with no bold on its left and more than a word space between them (`irs_f1040`'s `Presidential Election Campaign`), and a bold body-size run set 1.5 em past the run it shares a baseline with starts its own line rather than the line's continuation. | **The measurement: the heading baseline passes with a rise, the row ratchet refuses.** The corpus goes **221 → 222 of 234** with no document losing a heading — `tracemonkey` 22 → 23 of 28 is the one that rises — `math_batchnorm` holds **19 of 19** and `irs_f1040` 6 of 6, and nothing is cut to get them: the abstract and the algorithm boxes stay whole, which is what C43's row cut could not promise. **Six documents are worse**, and the pattern is C45's and C48's both times over: `math_batchnorm` rows only ours 73 → 152 (differs 98 → 116), `tracemonkey` only ours 84 → 170 (differs 139 → 161, placed 51 → 42 items in 35 rows), `math_layernorm` 72 → 74, `math_seq2seq` differs 89 → 93 and only ours 100 → 104 with **reading order 94.4% → 86.9%**, `math_gan` order 93.7% → 93.6%, `irs_f1040` only ours 23 → 27 (29 → 30 rows placed for 359 → 365 items). Our items go 210 → 305 on `math_batchnorm` and 292 → 490 on `tracemonkey` against a reference of 207 and 292. Read on a column's edges, a paragraph ends at every last line that fills the page but not the column, and an equation in mid-column breaks the flow on both sides of it; the +1 heading is on the document that pays the most for it, and a 7.5-point fall in reading order is a regression by C46's own rule. | **Reverted.** The model, its guards and its numbers are in `progress.md`; the tree is at `HEAD` (`5f23cf1`). |
| C50 | **Measured, nothing changed.** The `rows only ours` surplus read rather than argued, on the three documents it is largest on: every `Verdict::OursOnly` row from `diff::compare_documents`, printed with label, page and text by a throwaway example, and sorted against the reference's own items into a verbatim piece of an item, the reference's words with no single item holding them, a label or number of twelve characters or fewer, words the reference does not hold, and an equation. | **`arxiv_attention` 117, `math_gan` 88, `tracemonkey` 84 — 289 rows, and 195 of them (67%) are the same words with the boundary in another place:** 83 are a verbatim piece of one reference item (the reference holds a bibliography entry as one 149-character item and we hold it as three rows, so `arxiv_attention`'s pages 11–12 alone give 48), and 112 are the reference's words with no single item holding them of which 29 demonstrably hold another reference item's opening mid-row — prose welded to the code box beside it (`… guards (checks) required4 for (var k = i + i; …)`, `… function boundariestrace activation record`), a table read cell by cell and glued across cells (`math_gan`'s page 7, 30 rows). The rest is small: 53 labels and numbers of twelve characters or fewer (trace-tree diagram `i1`…`i7`, `(a) (b)`, `(no image)`), 31 rows of words the reference has none of (a mathematical table's cells), 10 equations. The cause is the item boundary in two opposite directions — a wrap rule for items the reference holds whole (83 rows, cheapest on the bibliography) and a cut rule for the things a page sets side by side on one baseline (112 rows) — which is what the next cycle is aimed at. | **Nothing changed.** The example was removed; the tree is at `HEAD` (`f07bb85`), `git status` clean; the numbers are the CLI's reading of that commit against the committed Docling references. |
| C51 | **Refused.** The paragraph rule made column-aware, with no page-level column model. A line's fullness is measured against its own column's edge: `column_edge` reads the page's existing gutter, so a line left of the band is compared with the left column's prose edge and a line right of it with the right column's, where before both were compared with the widest line on the page; a group's left margin is the edge most of its lines start at rather than the leftmost one; and a display equation standing on one side of the gutter (`in_flow`) neither ends the paragraph above it nor opens a new one below, so `formula_break` and `ends_paragraph` both leave it in the column's flow. | **The measurement: the `rows only ours` cost is gone, the reference-side cost is not.** With both rules, `pdfextractor-layout` **77 passed** (the new `an_equation_set_inside_a_column_does_not_break_its_flow` pins the equation inside the paragraph), the headings hold **221 of 234 with no document worse**, and **no document is refused on `rows only ours`** — the number C45, C48 and C49 each paid 80–200 rows on. The row ratchet refuses five documents on the other side: `math_batchnorm` rows only the reference 45 → 47, `math_gan` reading order 93.7% → 93.5% over 84 pairs, `math_seq2seq` 94.4% → 94.3% over 193, `irs_f1040` 96.8% → 96.8% over 97, `tracemonkey` rows only the reference 87 → 90, order 84.9% → 84.9% over 167 and form items placed 51 → 48 in 41 rows. Measured apart, the fill half alone (`in_flow` disabled) refuses the same four documents with `math_batchnorm` not among them, so the equation merge costs that document's two rows and nothing else: each half is refused on its own. | **The reading.** The paragraph rule *was* the bulk of the page model's cost: the +80/+200 rows of C45/C48/C49 do not appear, and the whole regression is 1–3 rows per document instead of 152 and 170. But 221 headings is what `HEAD` already holds, so the change buys no heading and gives up four rows of answer — refused rather than taken as a baseline update (C47's precedent was six headings for four documents, this is none for five). The page-level column model is **not** unblocked: with the paragraph rule reading columns correctly, the column's paragraphs now disagree with the reference's boundaries in the other direction — slightly *coarser*, not 2–3× finer — which is a new and much cheaper failure to argue. | **Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` 77 passed with the change in the tree; the corpus report **refused, 15 passed / 1 failed** in both measurements (114 s and 113 s), headings 221 of 234 in both; the tree is reverted to `HEAD` (`a15d9d6`) and `cargo build -p pdfextractor-cli` re-run so the ratchet's binary is the reverted source; the Docling acceptance was not run, because the row ratchet refused first. |
| C52 | **Measured, nothing changed.** C51's refusal read block by block rather than by its net rows: the `HEAD` and C51 builds of the five refused documents compared with `compare_documents` against the committed Docling references, printing every reference block `HEAD` answered and C51 does not, the row that answered it, where its words now live, and the reference runs folded into one block of ours whose count grew. The example was a throwaway and is deleted. | **The changed blocks are ours, not the reference's, in two named shapes.** The equations come first: 16 of `math_batchnorm`'s 26 changed blocks are display equations (`p1` 4, `p3` 6, `p4` 3, `p5` 3) that `in_flow` folded into the paragraph beside them, all 12 of `math_seq2seq`'s (`p2` 1, `p3` 3, `p13` 6, `p14` 2) and 3 of `math_gan`'s 4; at `HEAD` each was its own `formula` item and the reference's formula item was answered, which is the ratchet's own witness that the reference's boundary is the right one there. The bibliography comes second: `math_batchnorm`'s other 9 changed blocks and `tracemonkey`'s 9 are entries `common_left` merged two and three to an item, because in a hanging-indent bibliography the modal left edge *is* the continuation edge, so no line reads as indented — the shape C50 named as cheapest, falsified by the rule meant to serve it. What is neither is churn: `tracemonkey`'s 5 `text` blocks (`p6`, `p11`, `p12`) sit inside paragraphs that splice two columns line by line (`… {iFor example, the program might exit at i55, iand record a branch7 …`), which `HEAD` does as well, so the loss is a pairing that moved, not a boundary C51 broke. | **Where the reference is the artefact.** `irs_f1040` lost no block at all: it emits thirteen `.` as thirteen text items, three and four repeated `Full-time student` checkboxes, and a table one cell at a time, all of which our paragraph or table holds. `math_seq2seq`'s `p6` folds eight single-word reference items (`agreement`, `signed`, `noted` …) and `tracemonkey`'s `p6` folds seven figure labels (`Trace 1`, `Trace 2`, `Boolean`) into prose; there the reference's itemisation is its own, though ours is not right either, since a figure's labels belong to the picture and not to the sentence. | **The order dips are small and real; this record first read them as arithmetic.** The score is a ratio over *all* pairs of matched blocks, so one inverted comparison costs 0.029 points over `math_gan`'s 84 blocks (3,486 comparisons) and 0.005 over `math_seq2seq`'s 193 (18,528), not 1.19 and 0.52: printed to three decimals (C53) the falls are `93.662% → 93.517%`, `94.354% → 94.322%`, `96.832% → 96.778%` and `84.924% → 84.886%`, about five or six comparisons on each — a real, tiny reordering rather than dust. `irs_f1040` lost no block, so its two and a half comparisons are the pair set changing under the merges; the one-decimal message printed that one as `96.8% → 96.8%`, which is why C53 changes the message. | **Checks.** The example was removed, the tree is at `HEAD` (`6318ef5`), `cargo build -p pdfextractor-cli` re-run so the binary is the reverted source, `git status` clean. No ratchet was re-run and nothing landed; the numbers are the two builds' readings of the same commit against the committed references. |
| C53 | **Landed.** The ratchet's reading-order refusal names the order it refuses. `Numbers::worse_than` prints the share to three decimals — `reading order 96.832% → 96.778% over 97 matched block(s)` — and the tolerance is one digit of what it prints (`ORDER_DECIMALS` 3, `ORDER_EPSILON` 1e-5, tied to each other by `the_order_tolerance_is_the_digit_the_message_prints`), so a difference the message would render as two equal numbers is not a refusal; `a_fall_the_message_would_print_as_the_same_number_is_not_a_regression` pins both sides of it. The count is renamed too: `order_pairs` is the number of matched **blocks** the share is computed over, and the comparisons are that count choose two, which the old `block pair(s)` wording understated by a factor of the block count. | **Why, and what it shows.** C51 was refused on `irs_f1040` with `reading order 96.8% → 96.8% over 97 block pair(s)`, a refusal whose message named no change. Re-measured through the new message, the same reading says `irs_f1040` `96.832% → 96.778%`, `math_gan` `93.662% → 93.517%`, `math_seq2seq` `94.354% → 94.322%`, `tracemonkey` `84.924% → 84.886%`: falls of 0.03 to 0.15 points, five or six comparisons of the thousands the score counts, and every one still refused. The same three decimals correct C52's arithmetic — one comparison costs `1/(n(n-1)/2)`, 0.029 points on `math_gan`'s 84 blocks, not 1.19. | **Checks.** `pdfextractor-ui --lib` **127 passed** with the two new tests; the compare mode **17 passed**; `cargo fmt --all --check` clean; the corpus ratchet with C51 re-applied **refused, 15 passed / 1 failed**, naming the five documents with the new precision; the reverted tree's ratchet **16 passed** with no refusal printed. One sibling of the same defect is left alone: character agreement still prints to one decimal with a 1e-9 tolerance and can refuse a sub-tenth fall the same way. |
| C54 | **Refused.** C50's cut rule, built without a page-level column model: `looks_like_code` calls a side of a row a program when it carries a statement terminator or a brace pair and at least two of `= + < > !`, and `code_across` makes such a row two runs at the page's gutter — the cut C47 already makes for a heading — so the paragraphing cannot join the code box to the prose. Two unit tests pin it (`a_code_box_beside_the_prose_is_two_items`, `a_sentence_that_quotes_a_line_of_code_is_not_code`) and `pdfextractor-layout` passes **78**. | **The measurement, and the refusal.** The headings hold **221 of 234** with no document worse, but the row ratchet refuses two documents: `math_batchnorm` rows only ours 73 → 74, and `tracemonkey` rows that differ 139 → 140, rows only ours 84 → 85, form items placed 51 → 44 in 37 rows. Read off the two readings, the cost is the rule firing where there is no code: `math_batchnorm`'s page 2 sets `x = u + b, X = {x1...N} is the set of values…` — braces and an `=` inside a sentence — and `tracemonkey`'s page 10 figure is set in an encoded font (`7<>;.?:2/>9<F.A897#3*4$56#`), whose marks read as operators. | **Why narrowing cannot save it.** On the rows the rule was built for — `tracemonkey`'s page 2 — the cut is made and the splice survives: `Hence, recording and compiling a trace speculates that the path and 1 for (var i = 2; i < 100; ++i) {` is still one item, because the prose line and the code box do not share a baseline after all (y 718 against 719), so they reach the paragraphing as two *sequential lines of one leaf* and a row cut cannot separate two lines. The splice is the page model's problem, which is what C43 and C48 each concluded from the other side. | **The other two shapes, inspected and not cut.** C50's figure labels (`i1`…`i7`, `Trace 1`, `Boolean`) are already separate items of ours; the reference holds them inside a picture, so their surplus is a containment question rather than a boundary. `math_gan`'s page 7 grid is a table with merged cells and two baselines per visual row: a cut would turn it into *more* items where the reference holds one table, so it needs grid grouping, which is its own cycle. | **Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **78 passed** with the rule in the tree; the corpus report **refused, 15 passed / 1 failed** (115 s), headings 221 of 234; the tree is reverted to `HEAD` (`c2b3dd0`) and the CLI rebuilt, where the ratchet **16 passed**; the Docling acceptance was not run, because the row ratchet refused first. |
| C55 | **Refused.** `layout_table` finds a grid with no rule by its columns instead of by matching cell counts: a band of three or more rows, at least two of them holding three or more cells, at least three column edges the cells repeat, every row's cells landing on an edge of their own — and the band stops at a row `reads_as_a_heading` calls a heading, so a heading it would have swallowed keeps its label. Two tests (`a_grid_of_three_columns_with_no_rule_is_a_table`, `two_columns_of_prose_are_not_a_grid`); `pdfextractor-layout` **78**. | **The measurement, and the refusal.** `math_gan`'s page 7 does group — 37 items become 19 — and the reading is worse for it: the table's header and the figure's plot labels land in one band and the rows come out scrambled (`Inception 2.1 · 106 73.0% BN-x5`, `0.5 BN−x5 BN−x30`, `69.8% BN-x5-Sigmoid`). `math_batchnorm` loses a heading (19 → 18: the first line of `3 Normalization via Mini-Batch Statistics` is inside a band and `Statistics` is left standing alone), so the heading gate refuses first; with that gate opened for the measurement the row ratchet still refuses **three documents**. | **Why the guard did not catch it.** `reads_as_a_heading` asks for bold cells at the body's size, and the page-3 heading row of `math_batchnorm` grouped anyway — the bold it carries is not on the cells that test reads, so the guard cannot stand in for the heading test the reading already has. | **What the shape is.** The band is real on both pages: page 7 of `math_gan` is a layout table, and page 7 of `math_batchnorm` is a table set beside a figure's axis. What is not real is the *rows*: they arrive already fragmented by the XY-cut, so the cells that land in one band belong to different objects, and folding them into a table glues a figure's label to a table's cell. A grid needs the rows to be right first — the page model C54 named — which is why this cannot be added without it, and why 37 → 19 items is not a gain. | **Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **78 passed** with the change; the corpus report refused (`15 passed / 1 failed`), headings `math_batchnorm` 19 → 18 of the reference's 19; the tree is reverted to `c2b3dd0` and the CLI rebuilt, where the ratchet **16 passed**; the Docling acceptance was not run, because the row ratchet refused first; no push. |
| C56 | **Landed.** C46's next question, built: `Numbers.inside_ours` (**`insideOurs`** in the baseline) counts, of the rows only ours, the ones whose words stand wholly inside one item of the reference's — even one already paired with another row — as `pieces_of_reference_items` reads them (lower-cased alphanumerics, longer than a label's twelve characters). It is not a verdict and not ratcheted: the row is still only ours, and `ours_only` is what the ratchet holds. What it buys is the refusal's third word — `rows only ours 84 → 85, 82 of them a piece of one item of the reference's` — which tells a boundary to move from words the reference has none of, the two being argued differently. Three tests: `a_row_only_ours_that_lies_inside_a_reference_item_is_counted_apart`, `a_label_that_lies_inside_a_reference_item_is_not_a_piece_of_it`, `a_refusal_of_rows_only_ours_says_how_many_are_a_piece_of_a_reference_item`. | **The measurement, and what it says about the plan.** The baseline is regenerated by keys alone — 61 insertions, no deletions, no document worse, `serde(default)` so a memory written before it reads as 0. Read over the corpus, **225 of the 649 `rows only ours` are a piece of one reference item** (35%): `arxiv_attention` 54 of 117 and `math_seq2seq` 50 of 100 have the most, then `math_gan` 25 of 88, `math_layernorm` 22 of 72, `math_batchnorm` 20 of 73, `tracemonkey` 15 of 84, the README 17 of 25 and `drawing` 7 of 23. C50 read this by hand on three documents and counted 83 of 289 (29%); the automatic reading adds no new class, so the boundary C50 called the cheapest is still the cheapest, and it is now a number every refusal carries. | **Checks.** `pdfextractor-ui --lib` **130 passed** (three new); the compare mode **17 passed**; the corpus ratchet **16 passed** both with `CORPUS_BASELINE=update` (which wrote the keys) and against it; `cargo fmt --all --check` clean; `documentation_test` names the counts the suite moved (1471 → 1488 in the tree as it stands, 130 lib tests from 127) and they are updated with this record; `Line` and the compare-mode fixtures gained the field so the mirror of the reading is carried, not defaulted, by the tests that build their own. The Docling acceptance was not re-run: no reading changed. |
| C20 | Release verification (owner) | as above. |

**C17a, measured.** The corridor model was built three ways and measured against the
corpus ratchet; none is in the tree, and the spec that pinned the reading was
dropped on 2026-12-04 — the numbers here, not an ignored test, keep it.

- **Every row cut at a corridor** — gutters from the cells of non-table rows, a row cut
  where no cell crosses, `xy_cut` split at the gutter's edges. `tracemonkey` read 447 rows
  for 432 with `same` 25 → 29 and order 84.1% → 84.3%, but six documents came out worse
  (`arxiv_attention` differs 97 → 106, `math_seq2seq` 119 → 124, `math_layernorm` 79 → 85,
  `math_batchnorm` 86 → 88, `math_gan` ours-only 88 → 90, `tracemonkey` 139 → 153) and
  corpus caption recall fell 27/56 → 26/56.
- **Only caption rows cut, plus a caption paragraph break** — five documents worse
  (`differs` +3 to +5, `oursOnly` +2 to +5) for one caption (recall 28/56).
- **The cut alone** — inert: 432 rows, 27/56, order 84.1%, every document at its baseline.
  A 25-character cell chunk rarely leaves a corridor clear, and a 2 pt gutter between two
  columns is also a word gap.

What the three say is that the corridor is not the signal at page level: the lane a caption
sits in has to be established from the page's blocks — their heights and common left edges —
before any row is cut, and the caption's boundary has to come from that lane rather than
from the first word of a line, because `Figure 3 shows…` opening a paragraph is prose.
That widened C17b, which measured four boundaries and **closed on 2026-12-04**
(below). C17b, C21, C22, C18, C19 and C23 have landed or closed in that order —
reading before capability, because the ratchet can hold a reading change and cannot
see a missing one — and **C31 landed** (2026-12-04): C21's style-based reader read
`drawing.docx`'s fifteen demotions to zero, and its PDF counterpart reads the
heading the font states, taking `section_header` **167 → 170/220 · 77.3%** with no
document worse. Both caption specs were dropped on 2026-12-04 (`1,457 → 1,455` tests, the
layout lib `63 passed, 0 ignored`), so the finishing plan leaves no ignored spec
pinning a refused reading: only the `preview_cost` bench stays ignored.

**C23, the closing review.** The docs still described the reading C22 replaced, and are
now the corpus report's own numbers: the README's `checkbox_unselected 0/51`, `text
2181/2956`, 34 missing reference items and 435 `tracemonkey` rows read `47/51`
(92.2%), `text 2140/2930`, 24 (`text 20, picture 2, checkbox_unselected 1,
section_header 1`) and 432. Its status table never said a form's boxes are read; the
layout row states that reader and the trade it makes (a form's row of boxes is its
boxes' captions, not the grid its printed cells look like). `plan.md` closes B4, partly
closes B3 (C21's `drawing.docx` 15 → 0) and marks C23 landed; `requirements.md` is
met except R7 (the owner's decision) and the GPU question (Phase 9 in *Deferred*). The
gate found the one real defect: C22 changed `irs_f1040` and left its HTML, text, YAML and
Markdown goldens stale — all four are regenerated, the word multiset changing only by
the caption split's concatenations and the dependents grid becoming paragraphs, which is
C22's accepted delta. It now exits 0 with **104 targets, 1,444 passed, 0 failed, 2
ignored** (`preview_cost` and C17a's pinned reading) and no warnings.

**Finishing criteria.** The in-scope work is done when C15–C19 and C21–C23 are landed or explicitly moved to
*Deferred* with a measurement, every count in `plan.md`, `progress.md`, the README and
`documentation_test` matches the tree, the corpus ratchet and the Docling acceptance test pass over
the final code, and the full local gate (`scripts/test.sh --full`) is green with no document and no
format worse than its recorded reading. C20 is the owner's and stays open until a signed release is
built on the owner's machines.

R6 (flow formats publish no pages) stays as stated parity, R7 (OCR from the ground up) as
the owner's decision, and the *Deferred* list below for the reasons it gives.

**Closing review — 2026-12-04.** `scripts/test.sh --full` exits 0 over the tree with C31
landed: **104 targets, 0 failed, 1 ignored** (the `preview_cost` bench), no
warnings, the Docling oracle on, the corpus gate inside it (`section_header` 170/220 ·
77.3% over 61 documents, no document worse), and `documentation_test` agrees with the
tree. The gate found one regression C31 had introduced: `ruled_table.pdf`'s bold
`Table 1. …` captions had become headings, and the caption rule now wins over the face
(`a_bold_caption_at_the_body_size_stays_a_caption`), after which the whole gate passed.
The in-scope work is done — C15–C19 and C21–C23 are landed or measured into *Deferred*,
C24 is measured and refused with its numbers, C31 is landed — and only C20 (the owner's
signed release) and the *Deferred* list stay open. B3's remainder is named in C27/C31,
and `math_seq2seq`'s letter-spaced capitals — the PDF draws each word's first letter a
size larger — were the first measurement of the round after the plan: C32 reads them as
small capitals rather than as a space, and 33 of the document's 35 reference headings
are now kept. C33 then lifted the **label** half of C21's outline gate: a bold block
that is already its own item is read as a heading whether or not the document has an
outline, which takes the reference headings held to **207 of 228** with no document
worse; the split half stays shut, because opening it reflows `arxiv_attention`. C34 then measured
`math_batchnorm`'s six spliced headings and refused the column split they need: the page's gutter
is 9.9 pt (1.1 em, under `RUN_GAP_EM`) and its fonts declare no widths, so every box is an
estimate that reaches over the gutter; cutting the columns at it recovers all six headings
(13 → 19 of 19) and over-splits the page's paragraphs instead (196 → 312 items against the
reference's 207), which the ratchet refuses. C35 then joined `math_seq2seq`'s split title: its two lines are the same small capitals opened by different sizes, so the second line reports the smaller one; read as the title's own, it takes the reference headings held to **207 of 228** with no document worse and only that document's JSON moved.
C36 turned to `tracemonkey`'s six headings and found the page's own geometry at fault, not the labels: span boxes twice as wide as drawn, from a same-line `Td` counted on top of the advances and an em mixed between faces, so the two columns were never split. Fixed, it recovers three headings (207 → 210 of 228) and leaves the ratchet seven documents worse; refused, and the measurement stands for whoever takes up the widths.
C37 then put a floor under the count the acceptance prints but did not hold: the kept headings, document by document, at what the tree reads today. The budgets could only see a heading demoted, so a heading spliced into a line of text (C32's letter-spaced capitals, C35's split title) could go back without a failure; `math_seq2seq`'s **34 of 35** is now a floor.
C38 took `math_batchnorm`'s six remaining headings and measured each one: all six share a baseline with the neighbouring column, 9.8–10.0 pt away — half the space the heading's own words sit apart — and our cells overlap across that gutter because the fonts declare no widths and every box is the 0.5 em average (346 pt for a line that ends at 301). Cutting there needs the standard-14 widths first and a run break at the page's own gutter second, which is two cycles' work and not one; nothing was kept.
C39 took the fourteen headings the reference still misses and found three causes: six are the `math_batchnorm` gutter (C38), five are `tracemonkey` headings swallowed by a false table over the page's two-column band (we build 7 tables where Docling builds 2), and three are paragraphs inside a `drawing.docx` table cell. Refusing false tables whose every row carries a short cell recovered four headings on `tracemonkey` alone — 22 → 26 kept — but only by joining the two columns' lines, which the ratchet refused as a worse document; nothing was kept.
C40 built the unblocker C34 named — the standard 14's own advances for fonts that declare no widths — and measured it: 6 of 61 documents change, no document loses a heading, and the ratchet refuses `math_batchnorm` on `rows that differ 86 → 102` while that document's agreement rises to 100.0% and its one-sided rows fall 82 → 74. Re-trying the column split with the widths in place fragments the page further (342 items) and still finds 13 of 19 headings, so the widths were never what kept the six; a wrapped bold heading being cut in two is. Reverted; the trade is recorded for the owner to accept deliberately.
| C57 | **Landed.** The item boundary C56 quantified, read from the other side: `hanging_edge` finds a leaf that **is one entry** set with a hanging indent — its first line at the leaf's own left edge, every line under it a little in from that edge (0.6 em to 4 em) at one x (±1 pt) — and `paragraphs_in` joins those lines into the entry, breaks where a line starts back at the leaf's edge (`starts_an_entry`, which could only guess between a continuation and the next entry), and reads neither `indented` nor `ends_paragraph` inside such a leaf: an overflowing continuation line is no evidence the entry ended, and a label that stopped where its words ended did not wrap (`WRAPPED_LINE_SHARE`, a quarter of the page — `irs_f1040`'s `You were a dual-status alien`). The leaf that holds two entries, or a second column's line, is left exactly as it was (`math_layernorm`, `math_gan`, `math_batchnorm`'s spliced bibliography page), because the shape cannot say which of its lines begins an entry. | **The measurement, and what it buys.** Over the corpus **649 → 553** `rows only ours`, of which **225 → 157** are a piece of one reference item (C56's class): `arxiv_attention` rows 287 → 279, `differs` 97 → 95, rows only ours 117 → 67 and pieces 54 → 20; `math_seq2seq` rows 369 → 327, pieces 50 → 18, rows only ours 100 → 59; `math_batchnorm` rows 263 → 259, pieces 20 → 17, rows only ours 73 → 69. No document's headings move (**221 of 234**) and no document is worse, `differs` 757 → 755 on the same contained 315 and `theirsOnly` 520: the joins were the reference's reading, not a guess. The two reference pages now read item for item — `math_seq2seq` 19 items on page 10 and 17 on page 11 against Docling's 19 and 17; `arxiv_attention` 17 and 21 against 15 and 21. | **Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **77 passed** (one new test, `a_bibliography_entry_keeps_its_continuation`); the corpus ratchet **16 passed** with `CORPUS_BASELINE=update` (14 insertions / 14 deletions, four documents, no document worse) and **16 passed** against the written baseline (113 s); the compare mode **17 passed**; the documented suite count is 1,488 → 1,489. The leaf that holds several entries was measured and **refused first**: joining there cost `math_layernorm`'s `differs` 76 → 77 and its order 85.134% → 85.125%, and `math_gan`'s order 93.662% → 93.645%, so the reading was narrowed to the leaf that is one entry. |
| C58 | **Refused.** The heading the page sets at the **body's own size**, spliced with the other column's line: `tracemonkey`'s `Abstract` (54..94.8), `6.2 Trace Stitching` (54..132.5) and `8. Related Work` (317..401.4) each share a baseline with the other column's line, and `heading_across` asked the two sides to be set at different sizes, so the row read as one line. The rule gains a second way to say the two sides are two things: the bold side is wholly bold at the body's size and **stops short of its column's edge**, where the line beside it runs on to the gutter; a bold phrase that fills its column still reaches the gutter and is not cut. | **The measurement, and the refusal.** Four rows split cleanly — `tracemonkey`'s `6.2 Trace Stitching`, `4.1 Nesting Algorithm` and `5.1 Optimizations` (items 292 → 297) and `math_batchnorm`'s `4.2.2 Single-Network Classification` (206 → 207) — but **none of the six misses moved**, the headings held at **221 of 234** (`tracemonkey` still 22 of 28), and the ratchet refused two documents by one one-sided row each: `math_batchnorm` rows only ours 69 → 70, 18 of them a piece of a reference item, reading order 94.379% → 94.349% over 111 matched blocks, and `tracemonkey` 84 → 85. A stray one-letter `T` heading appears on `tracemonkey` page 7. Four of the six (`5.2 Register Allocation`, `6.4 Preemption`, `6.6 Correctness`, `8. Related Work`) never reach our text at all — they are cells of the false tables C39 found, and `runs_of` cuts rows, not the rows of a table — so the clause fires only on headings the reference already holds, and the four clean splits are headings whose text was spliced with a neighbour. | **Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **78 passed** with the change (one new test, `a_heading_at_the_body_size_is_cut_from_the_column_beside_it`) and **77 passed** reverted; the corpus report refused (`15 passed / 1 failed`, 113 s); the tree was reverted to `1e965c5` with `git checkout -- crates/layout/src/lib.rs`, the CLI rebuilt, and the ratchet read **16 passed** (117 s). The Docling acceptance was not run — the ratchet refused first. No push. |
| C59 | **Landed.** C39's false tables, read as what they are: a grid whose **every** row carries a cell on each side of the page's own gutter and nothing crossing it is the page's two columns — the grid's columns are the page's — when at least half its cells are longer than an entry (`PROSE_CELL_CHARS`, 30 characters), so a real table's own column boundary standing at the gutter (`math_batchnorm`'s network table) is still a table, and `math_batchnorm` and `math_layernorm` are byte-identical. `runs_of` takes whether the row is cut at the band as a parameter now, and a refused grid's rows are cut at the band and read as two flows (`run.cut`, C47's machinery), left column then right, instead of a `Table` block. | **The measurement.** `tracemonkey` alone changes — the whole corpus converted by both trees and `diff -rq`'d, one file different — and it changes where B1 and B3 are short: its seven false grids go to one (the page-2 code box, whose rows pair a short code line with prose), text items 292 → 317, and the reference's headings it holds **22 → 27 of 28**: `Abstract`, `5.2 Register Allocation`, `6.4 Preemption`, `6.6 Correctness` and `8. Related Work` are one `section_header` each now, only `6.1 Calling Compiled Traces` still spliced on a row whose other side is the page's body text. Corpus headings **221 → 226 of 234**. The baseline is rewritten deliberately (C41's route), 13 insertions and 13 deletions in one document: rows 435 → 447, `same` 33 → 39, `differs` 139 → 144, `contained` 48 → 44, only ours 84 → 96 of which a piece of one reference item 15 → 25, only the reference's 87 → 79, placed 44 rows for 51 items → 45 for 52, reading order **84.924% → 85.174%** over 173 → 182 pairs, agreement unchanged at 99.08%. The +12 one-sided rows are the finer boundary C56 named (10 of them a piece of one reference item) against 8 fewer reference items unread, 4 fewer blocks inside the reference's and 6 more rows read `same`. | **Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **78 passed** (`a_grid_the_pages_gutter_runs_through_is_two_columns_not_a_table`) and the guard that refused the first build is the same count; the corpus ratchet **16 passed** with `CORPUS_BASELINE=update` and **16 passed** against the written baseline (118 s); `HEADING_BASELINE=update` raises `tracemonkey`'s memory **22 → 27**, `HEADING_FLOORS` its floor (**22 → 27**), the compare mode **17 passed**, `documentation_test` **4 passed** at 1,490; the Docling acceptance **44 passed**. No push. |

## Deferred — recorded, not in this plan

Each is real work that is larger than a finishing pass, or needs measurement on the
Linux OCR floors, or ML; the old plan's text for each is in
[docs/history/plan-2026-11-19.md](docs/history/plan-2026-11-19.md).

- OCR: the German-scan fixture. Despeckle, deskew and the vector-page rasteriser have
  landed, and what is left is sequenced in *Next workstreams* above.
- PDF: reading order around a full-width block on a page set in columns. Docling's
  `tracemonkey` reference carries 12 captions; ours labels 7, and five are spliced
  into a paragraph whose words interleave both columns (“… the VM Figure 1. Sample
  program: … primes is records a t”), because the caption's spans share a baseline
  with the column text and no gap in that run is wide enough to cut. The text ratchet
  cannot see this — agreement compares a character multiset, not order — which is why
  C10 added the measurement: `caption` recall is **1/12** on `tracemonkey` (27/56 over the
  corpus) and the block-order score is 84.1% of its 165 matched blocks. Fixing it is
  still reading order, not a caption label, so the workstream stays here. C34 measured the same
  boundary from the other side: `math_batchnorm` sets its two columns 9.9 pt apart and its body
  fonts declare no `/Widths`, so every box is a 0.5 em estimate reaching over the gutter; a page
  gutter cut recovers its six spliced headings (**13 → 19 of 19**) and over-splits its paragraphs
  instead (**196 → 312** items), which the ratchet refuses. Reading the standard-14 metrics when a
  font declares none is the step that would let either reading be measured honestly. A rotation
  angle on boxes is still open too.
- Captions: a `Figure N.` line as its own `caption` item (C17a/C17b). **Geometry
  is exhausted** for this boundary — four builds measured, none shipped — and the
  20 missing captions stay in the report's missing section as the record of what
  these readers do not read. Measured
  2026-11-26–12-04: the gutter/corridor model (five documents worse), the boundary
  alone (five worse), the lane from the blocks plus a sentence ended above (two worse
  by one one-sided row each), the caption's own mark or the picture it names (three
  worse) and the gap below the line (inert, `caption` 27/56 unchanged). On the C59 tree
  the corpus reads **30/56** with **18** captions unanswered, the later rows' reading
  rather than a new boundary: B2's row carries it. A caption in
  these PDFs is a full-width justified short line — what a paragraph's last line is —
  so no boundary a reader can see separates the two; it is read again when Docling's
  reference or the visual comparison names a marker the corpus has, and the README's
  layout row and `progress.md` C17b state the numbers.
- Formats: `.doc` character formatting without LibreOffice; DOCX page geometry
  (**decided 2026-12-04: not published**, because every flow document publishes
  no pages — 38 of the 62 Docling references, all of them flow formats, have
  `"pages": {}` — so the `w:sectPr` `pgSz` size the parser reads stays a parser
  fact, and `w:pgMar` margins get no field: a Docling page is `size` and
  `page_no` only); a rotation angle on boxes (Docling's `BoundingBox` is `l, t, r,
  b, coord_origin` and `Provenance` is `page_no, bbox, charspan`, so a rotation
  has no field to go in). Slide transitions have landed (C19).
- GPU (Phase 9), a custom OCR engine, a service mode, model-based layout.
