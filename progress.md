# Progress — monitor for [plan.md](plan.md)

*Started 2026-11-19 on branch `finish-plan-2026-11` (cut from `origin/main` at
`e8e8267`). The history before this plan — every verified-status row, the bug list,
the known limitations — is [docs/history/progress-2026-11-19.md](docs/history/progress-2026-11-19.md).*

## Workstreams

| WS | What | Status | Evidence |
|---|---|---|---|
| WS1 | Baseline on the right history | done | `finish-plan-2026-11` from `origin/main` (`e8e8267`); local `main` untouched |
| WS2 | Native Windows suite green (`--no-default-features`) | done | `cargo test --workspace --no-default-features --no-fail-fast`: **1,063 passed, 0 failed, 14 ignored** (the OCR tests, ignored without the `ocr` feature); `cargo clippy --workspace --all-targets --locked --no-default-features -- -D warnings` clean; `cargo fmt --all --check` clean |
| WS3 | CI-parity Linux run | done (re-run after the 2026-11-20 merge: 1,282 passed) | `ubuntu:24.04` container, rustc 1.98.1, the `test.yml` packages: `cargo test --workspace --locked` **1,105 passed, 0 failed**; clippy `-D warnings` clean with and without default features; `cargo fmt --all --check` clean; `--list` counts **1,105**; compare gate (`--compare test-data/golden/docling`, `--ocr never`) exit 0, every document at or above the ratchet, 4 `.doc` not held (no LibreOffice) |
| WS4 | Encrypted PDFs: `--pdf-password` | done | `crypt_test` 5/5, `crypt` unit tests 4/4, CLI `encrypted_test` 6/6 (empty password, user and owner passwords, env var, missing and wrong password refused with nothing written); fixtures read back by Poppler `pdftotext -upw user` / `-opw owner` and refused with no password |
| WS5 | Damaged PDFs and the `/Root` fix | done | `repair_test` 5/5: lying `startxref`, no xref/trailer, every offset shifted, truncation at 10/50/90%, an incremental update adding a new catalog read 8× with the same answer |
| WS6 | The window's password | done | `the_pdf_password_travels_in_the_environment_only`, `no_password_adds_nothing_to_the_environment`, `the_page_sends_the_password_as_pdf_password` pass; field in `dist/index.html`, sent as `PDFE_PDF_PASSWORD` through `Job::spawn_with_env` |
| WS7 | Documentation reset | done | plan.md, progress.md, README rows; `documentation_test` passes on both platforms (counts 1,105 / 128 / 35 / 49) |

All workstreams finished, and v0.3.3 was published on 2026-12-26. What is left is
listed in plan.md under *What is left*: code signing and small differences in drawn shapes.

## Log

### 2026-11-19

- Found this clone's `main` (`e6c0520`) to be the pre-rewrite history: it shares no
  commit with `origin/main` (`e8e8267`, 62 commits). Work moved to
  `finish-plan-2026-11` from `origin/main`; local `main` untouched.
- Old `plan.md` and `progress.md` moved to `docs/history/`.
- CLI linked Tesseract even with `--no-default-features` (README said otherwise): the
  CLI now has an `ocr` feature (default) gating `pdfextractor-ocr-engine/tesseract`.
- Added the standard security handler (`crates/pdf-parser/src/crypt.rs`), `--pdf-password`
  / `PDFE_PDF_PASSWORD`, three encrypted fixtures (`make_encrypted_variants.py`), the
  trailer-`/Root` fix, `repair_test`, and the window's password field.

### 2026-11-20

- **Found on the untouched `origin/main` in the Linux container** (baseline run): clippy
  failed (`type_complexity` in `crates/ods-parser`, then `large_enum_variant` in
  `md-exporter`, `enum_variant_names` in the CLI, a lint-only `drop` in `cli_test`);
  `cargo fmt --check` failed on comment alignment in three CLI test files; the plan's
  documented workspace total (1,080) was 4 short of the list (1,084). All fixed.
- Golden and stdout suites failed on Windows only because `core.autocrlf=true` turned the
  byte-exact goldens into CRLF: `.gitattributes` now checks text out as LF everywhere
  (`fdd4ea8`).
- OCR tests gated on the CLI's `ocr` feature; the documentation test lists the suite with
  the features it was built with (`2ff6af8`). Clippy/fmt clean and the count set to 1,105
  (`87636dd`).
- Final runs: native 1,063 passed / 14 ignored / 0 failed; Linux 1,105 passed / 0 failed;
  clippy ×2, fmt and the compare gate green.

### 2026-11-20 — merge of `origin/main`

- `origin/main` moved on 2026-11-19 by 50 owner commits (`e8e8267..397168a`: shared
  resource budgets and fuzz limits, decoded-stream reuse, CCITT G3/G4 and JBIG2 decoding,
  redline mode, lint clean-up, 178 files). Merged with `git merge` (`1ceaaba`), not a
  rebase, so the SHAs above stay valid. Local `main` still untouched.
- Conflicts and how they were resolved (the owner's side wherever both solved the same
  thing):
  - `crates/pdf-parser/src/parser.rs`: the owner's `Limits`, deadline, document total and
    decoded-stream cache kept whole; the password and `/Root` work joined through a new
    `parse_with_limits_and_password` (with `parse`, `parse_with_password` and
    `parse_with_limits` delegating to it). Decryption still runs after stream lengths are
    honoured and before object streams are expanded, so the owner's cache only ever holds
    plain bytes.
  - `crates/cli/src/main.rs`: the owner's `read_input` and run budgets, with our password
    and refusals in place of the old "cannot decrypt" bail.
  - `crates/ui/src/main.rs`: the owner's start path, spawning through
    `Job::spawn_with_env` so the password stays out of the argv.
  - `crates/ods-parser`, `crates/md-exporter/src/chunks.rs`, the golden test tables and
    `Cargo.lock`: the owner's versions (their own lint and fmt fixes); the lock regains our
    `md-5`/`sha2`/`aes` entries.
  - `crates/cli/tests/documentation_test.rs`: the owner's structured counts, plus our
    feature-aware listing and the non-Unix `dead_code` allowance.
  - `README.md`: our PDF text row (decryption, damaged files) beside the owner's new PDF
    pictures row (CCITT, JBIG2).
  - `plan.md`/`progress.md`: ours kept; the owner's latest versions archived as
    `docs/history/plan-2026-11-19.md` and `docs/history/progress-2026-11-19.md`. Suite
    facts updated to the merged suite: 1,282 / 130 / 43 (19 fixture checks) / 58.
- What the merge broke, and the fix: four new owner tests read text by OCR
  (`a_ccitt_or_jbig2_scan_is_read_end_to_end` and three animated-frame page-range tests)
  and failed in a build without Tesseract; gated on the `ocr` feature like the others
  (`f181351`).
- Verification after the merge:
  - Linux (`ubuntu:24.04`, rustc 1.98.1, the `test.yml` packages, a venv with
    `docling-core==2.101.1` as `DOCLING_PY`, like CI): `cargo test --workspace --locked`
    **1,282 passed, 0 failed**; `--list` **1,282**; clippy `-D warnings` clean with and
    without default features; `cargo fmt --all --check` clean; compare gate exit 0, every
    document at or above the ratchet (4 `.doc` not held, no LibreOffice).
  - Windows (`--no-default-features`, no Tesseract): workspace run 1,220 passed with only
    the 4 OCR tests above and `docling_core_accepts_our_documents` (no `DOCLING_PY` set)
    failing; after the gating, `cargo test -p pdfextractor-cli --no-default-features`
    with `DOCLING_PY` pointing at the local Python: **325 passed, 0 failed, 18 ignored**.
    Native clippy (`--no-default-features`, `-D warnings`) and `cargo fmt --check` clean.

### 2026-11-21 — merge 397168a..0642d2d and the review round

- `origin/main` moved by nine commits: the standard security handler and
  `--pdf-password`, the trailer-`/Root` repair and its measurements, the window's
  password field, the plan rewrite and the lint/fmt/OCR-feature fixes. Merged as
  `1fdb79d` on top of the budget-flag work (`f593eac`). The only conflict was
  `plan.md`; the owner's rewrite was taken whole (the old plan stays archived in
  `docs/history/`).
- Suite facts after the merge: the workspace lists **1,285** tests — 1,282 from the
  merged tree, the two budget tests from `f593eac`, and one new crypt unit test.
  `plan.md` states 1,285 and `documentation_test` is green.
- Full workspace run (`DOCLING_SKIP_ORACLE=1 cargo test --workspace --locked
  --no-fail-fast`): every target passed except **one** UI test,
  `a_refresh_re_resolves_the_cli_named_by_the_environment`, which met `ETXTBSY`
  (“Text file busy”) executing its stand-in CLI while another test thread forked.
  The two tests that write and run a stand-in CLI now retry that transient
  themselves (`answered_while_busy`), because only a test writes the executable it
  runs; production keeps a single `exec`. `cargo test -p pdfextractor-ui --lib`
  passes 8/8 consecutive runs (121 tests each).
- Review pass on the two fixes: the `/CFM`→method mapping is now one helper
  (`method_of`); an absent `/CFM` is the identity, as the specification says (it
  used to fall back to `/StmF`); a stream naming a filter `/CF` does not define
  still uses `/StmF`, now with that choice written down; and the `ETXTBSY` retry
  moved out of production into the tests that create the race. The EXIF turn's
  library contract is pinned where it lives too:
  `the_exif_turn_is_held_to_the_callers_budget_and_returns_upright_pixels` in
  `crates/image-parser/tests/limits_test.rs` checks the typed refusal and the
  swapped axes, not only the CLI wrapper. Suite count 1,294.
- Security and efficiency review of the whole workspace (no `unsafe` anywhere;
  the PDF parser, budgets, bridge and exporters were read end to end). Fixed
  now: the PDF password is removed from the CLI's environment after its args are
  parsed and from the bridge child's environment explicitly, so LibreOffice no
  longer inherits `PDFE_PDF_PASSWORD`; bridge and redline scratch directories are
  freshly created, private (`0700`) and unpredictable instead of a fixed
  `pid`-named path that was removed and reused; both exporters create their
  sibling temporary file with `O_EXCL` and retry a different name, so a planted
  symlink is never followed or truncated; embedded Markdown/HTML pictures are
  read only from inside the reading's own directory, so a document cannot embed
  an absolute path or one that climbs out with `..`; and JSON export streams the
  pretty form through a `BufWriter` instead of holding a second full copy of the
  document in memory. Flow readers were held to the same containment later: a
  page's own `<img src>` / `![](...)` path is read only from inside the
  document's directory, so an absolute path, a `..` climb or a symlink out
  names no picture. Decryption's plaintext is now charged to the
  whole-document budget before any of it is allocated (below). Left as
  follow-ups: `--pdf-password` appeared in argv (it is now refused; the
  environment and `--pdf-password-file` are the routes), the filters now read
  the stored payload instead of copying it before decoding, and `soffice` was
  found by `PATH` (now a fixed install path or `PDFE_SOFFICE`, never `PATH`).
- Crypt review: RC4-40/128, AES-128 and AES-256 (revisions 2–6) key derivation,
  padding, the `/Encrypt`-dictionary and object-stream exemptions, and the
  trailer-`/Root` choice hold up; `crypt_test` 5/5 at that point (6 with the
  decryption-budget test below) and the CLI `encrypted_test` 6/6 pass against
  the Poppler-verified fixtures. One gap fixed: a stream whose own
  `/Filter /Crypt` names a filter other than `/Identity` was decrypted with `/StmF`;
  it now uses that `/CF` entry's method
  (`crypt::tests::a_stream_naming_its_own_crypt_filter_uses_that_filter`).
- The EXIF turn is budgeted too: `orient_for_ocr` now calls
  `image_parser::upright_png_checked` with the run's `Limits`, so
  `--max-image-pixels`/`--max-image-dimension`/`--max-image-alloc-bytes` govern it
  exactly as they govern the detected quarter turn
  (`a_one_pixel_ceiling_refuses_the_exif_turn`). Suite count moved to **1,286**.
- Left as a follow-up: the OCR photo corpus costs about three minutes a page in a
  debug build, which dominates a local workspace run.
- A budget refusal from the LibreOffice bridge is now the document's failure, not
  a reason to read it another way: the `Format::Doc` arm re-raises any error whose
  chain holds a `LimitError`, so `--bridge-timeout 0` and
  `--max-bridge-output-bytes 1` exit 3 and name the flag instead of converting
  through the built-in reader. A missing or unusable LibreOffice still falls back
  (checked by hand with `PATH=/nonexistent`, which converts `legacy_brief.doc`
  through the built-in reader, exit 0). New test
  `a_bridge_budget_refusal_fails_the_legacy_document`; suite counts 1,287 / 131.
- The orientation check's decode is budgeted too: `OcrEngine::detect_upright`
  takes the run's `Limits` (there is no defaulting wrapper to call by accident),
  decodes the reduced detection copy through `image_parser::decode_checked`, and
  both
  CLI call sites pass `&budgets()`. A page the image budgets refuse yields that
  `LimitError` (the command line keeps the stored orientation and reads on, as it
  does for a refused page turn). New test
  `a_one_pixel_ceiling_refuses_the_orientation_decode`; suite count 1,288.
- Flow readers were held to the exporters' containment rule: a picture path
  written in an untrusted HTML or Markdown document (`local_image_path`) is
  resolved against the document's own directory and read only when the
  canonical file is still under it. An absolute path, a `..` climb or a symlink
  leading out names no picture instead of an arbitrary local file. New tests
  `an_absolute_picture_path_is_not_read_from_a_flow_page` and
  `a_picture_path_cannot_climb_out_of_the_documents_directory`; the existing
  in-directory picture tests still pass. Suite counts 1,296 / 133.
- Decryption is charged before it allocates. The handler's plaintext length
  sums the payload of every stream the handler decrypts plus every string the
  file holds (stream dictionaries included); `PdfDocument::decrypt` charges
  that total to the whole-document budget, excluding the `/Encrypt` object's own
  strings, and returns on a refusal before a single plaintext buffer exists, so
  the parse reports the refusal before object streams are expanded. New test
  `a_lowered_document_budget_refuses_decryption` lowers the document ceiling to
  32 bytes against a fixture whose plaintext is 45, and confirms the default
  budget still opens it. Suite counts 1,297 / 133.
- Extraction refuses a locked file instead of reading its ciphertext.
  `PdfDocument::extract_checked` returns an error carrying the `CryptError`
  when `locked` is set, with a context naming the encryption, so a caller that
  did not check `locked` itself cannot get noise shaped like a document; the
  log of the un-fallible `extract` says the same and yields no pages. The
  command line keeps its own message, which names `--pdf-password`. New test
  `a_locked_document_is_refused_rather_than_read_as_ciphertext` opens each
  encrypted fixture with `user` (its page reads), then with `guess` and checks
  the typed refusal, the message and the empty facade. Suite counts 1,298 / 133,
  `crypt_test` 7/7.
- Streams are decrypted where they stand. `SecurityHandler::decrypt_object` no
  longer builds a fresh ciphertext-sized buffer per stream; RC4 XORs the payload
  in place, AES-CBC decrypts each 16-byte block in place and drops the IV and
  PKCS#7 padding by moving the plaintext down over them, and an Identity stream
  is left untouched rather than copied for nothing (a string's bytes are built
  once and decrypted where they lie). The payload's buffer was already charged
  to the document budget when the parser copied it out of the file, and
  decrypting in place allocates nothing more, so a file of many encrypted
  streams has no second ciphertext-sized copy to spend. New unit test
  `crypt::tests::a_stream_is_decrypted_where_it_stands` holds RC4, AES-128 and
  Identity streams to the same buffer address and the same bytes; the encrypted
  fixtures still read end to end. Suite counts 1,299 / 133, `crypt` unit tests
  7.
- Extraction fails closed on any document the security handler did not open,
  not only on a recorded `locked` reason: `extract_checked` refuses when
  `encrypted` is set and `opened_with` is `None`, carrying the `CryptError`
  when the parse recorded one and saying the pages are still ciphertext when it
  did not (a malformed `/Encrypt` whose handler never ran). A gap in the parser
  therefore cannot surface as a partial read. New test
  `extraction_fails_closed_when_no_handler_opened_the_file` marks a parsed
  plain file encrypted and checks the refusal and the empty facade; the
  wrong-password test from the previous round still covers the `locked` case.
  Suite counts 1,300 / 133, `crypt_test` 8/8.
- Decryption has a fuzz target and an aggregate test. `fuzz/fuzz_targets/crypt.rs`
  overwrites every stream payload in two committed fixtures with the input (the
  real `/Encrypt` authenticates, so `decrypt_object` runs on arbitrary
  ciphertext) and also parses a minimal PDF whose `/Encrypt` dictionary body is
  the input; every refusal must carry a `CryptError` or a `LimitError`, so an
  untyped failure is a finding. The deterministic half is
  `crypt_fuzz_test::every_mutation_is_read_or_refused_with_a_typed_error`: a
  seeded xorshift loop flips bytes in all four fixtures under three passwords
  and feeds 256 synthesized security dictionaries straight to
  `SecurityHandler::authenticate`, asserting the same property; a dictionary
  that does authenticate decrypts an arbitrary payload. The first local run
  found a real panic — a `/V 5` handler naming a legacy revision took the
  AES-256 key length into the 16-byte MD5 derivation and sliced past it — now a
  typed `Unsupported` refusal, pinned by
  `an_aes256_key_length_with_a_legacy_revision_is_refused`. Local runs:
  `cargo +nightly fuzz run crypt fuzz/corpus/crypt -- -runs=4000
  -max_total_time=45` → 302 executions, no crash (the corpus is seeded from
  `test-data/encrypted*.pdf`); no workflow was dispatched. Suite counts
  1,302 / 133, `crypt` unit tests 8.
- The document budget now counts the bytes the parser and the object-stream
  expansion actually copy. A stream payload's copy out of the file is charged
  to the whole-document total before it is made (a lowered ceiling now refuses
  the file at parse, encrypted or not); `honour_stream_lengths` reuses the
  payload's own buffer and charges only the   growth a longer `/Length` needs; and an object stream is decoded straight
  from the store rather than cloned, with its decoded contents charged before
  they are parsed. Decryption no longer charges the stream plaintext a second
  time — it decrypts in the buffer that copy already paid for — so
  `SecurityHandler::rebuilt_string_bytes` counts only the string buffers
  decryption rebuilds, and the budget is one charge per buffer. The filter chain hands
  back the stored payload as a borrow when no filter could read it, so the
  fallback copy is charged before it is owned, not after. New tests
  `a_stream_payload_is_charged_when_the_parser_copies_it_out_of_the_file` and
  `expanding_an_object_stream_is_charged_for_its_decoded_copy`;
  `a_lowered_document_budget_refuses_decryption` still passes, the 32-byte
  ceiling now refusing the fixture's 45-byte payload as it is copied. The
  refusal matrix (`limits_matrix_test`) and the decryption fuzz aggregate still
  pass. Suite counts 1,304 / 133.
- Encryption stated only in a cross-reference stream is detected without `/ID`.
  A PDF 1.5 file can put `/Encrypt` in an xref stream's own dictionary instead
  of a classic trailer; the parser required `/ID` in that dictionary before
  believing the entry, so a file whose only `/Encrypt` sat there without one
  parsed as if it were plain and its ciphertext was read as text. The entry now
  counts on its own — `/ID` is what a handler authenticates against, not what
  makes the bytes ciphertext — and the newest such stream wins, by file offset,
  as the newest classic trailer does. With no `/ID` the handler authenticates
  against an empty first element and refuses, so the document is refused with
  its `CryptError` instead of read. New fixture
  `test-data/xref_encrypt_no_id.pdf` and test
  `an_xref_stream_encrypt_without_an_id_is_refused_not_read`. Suite counts
  1,305 / 133, `crypt_test` 9/9.
- Picture containment holds the read to the file it checked. Both places that
  read a picture named beside a document — the Markdown/HTML writers embedding
  it as a `data:` URI, and the command line reading a flow picture back — used
  to canonicalize the path, confirm it sat under the document's directory, and
  then open the same name again. A symlink swapped in between resolution and
  open escaped containment because only the earlier check was believed. Both now
  open inside the check: the canonical path is stat'ed (a path that has become a
  symlink is refused), the handle is opened, and its identity (`dev`/`ino`, or
  `volume serial`/`file index` on Windows) is compared with the file the
  canonical path named. `read_input` likewise reads the handle it measured
  rather than reopening the name. New unit tests
  `a_picture_is_embedded_only_from_the_readings_own_directory` and
  `a_handle_is_held_to_the_file_the_path_names` (md-exporter) and
  `a_flow_picture_is_opened_only_from_the_documents_own_directory` (cli).
  Suite counts 1,308 / 133.
- Non-ASCII passwords are written the way the file's revision writes them.
  `SecurityHandler::authenticate`, and with it `parse_with_password` and
  `parse_with_limits_and_password`, take the password as text (`&str`) rather
  than bytes: a revision 4 or older file stores it in PDFDocEncoding and a
  revision 6 file stores UTF-8 after SASLprep (RFC 4013 — B.1 dropped, C.1.2
  mapped to a space, then NFKC; the prohibition and bidi checks are not
  repeated, because refusing text no prepared password can hold and rejecting a
  wrong password are the same answer). Revision 5 stays UTF-8 as typed, and the
  127-byte truncation applies after preparation. A password the encoding cannot
  write is refused as a wrong password instead of being hashed as the terminal's
  UTF-8. New qpdf fixtures (11.9.0, `test-data/make_encrypted_unicode.sh`):
  `encrypted_pdfdoc.pdf` (revision 4, `Grüße`) and
  `encrypted_r6_saslprep.pdf` (revision 6, composed `päss`). New tests
  `a_pdfdocencoding_password_opens_a_revision_four_file` and
  `an_r6_password_is_prepared_with_saslprep` (parser), the CLI's
  `a_non_ascii_password_is_encoded_for_the_files_revision`, and unit tests for
  the encoding table and RFC 4013's own examples. Suite counts 1,313 / 133.
- A cross-reference stream's encryption is read from its shape as well as its
  type. Detection keyed on `/Type /XRef`, so a PDF 1.5 file whose `/Encrypt`
  sat in an xref stream dictionary without the type — a repaired or
  hand-written file, `--object-streams` output edited by another tool — parsed
  with `encrypted` false and its page read as plaintext. Detection now asks
  nothing of the dictionary but the entry: a stream that names `/Encrypt` is a
  trailer, whether or not it says `/Type /XRef` or carries `/W` and `/Size`, so
  a file that lost them is still refused rather than read. With no `/ID` the
  handler cannot authenticate, and the document comes back with its
  `CryptError` instead of text. The `/Root` lookup reads the catalog from a
  stream dictionary the same way. New fixture
  `test-data/xref_encrypt_no_type.pdf` and test
  `an_untyped_xref_stream_encrypt_is_refused_not_read`. Suite counts 1,314 / 133.
- The same rule is now exercised on a whole file, not only a rebuilt one.
  Detection must not depend on `/Type /XRef`: a stream that names `/Encrypt` is
  a trailer, and a valid file can lose the marker while `startxref` and every
  offset stay intact. The earlier fixture was hand-made around a lost xref
  (`startxref 0`), so it only proved the repair path. qpdf 11.9.0 wrote
  `test-data/encrypted_xref_no_type.pdf` with object streams, making its xref
  stream the trailer; `/Type /XRef` was then blanked in place at equal length,
  so what is left is a whole file with only the marker missing. Test
  `a_valid_xref_stream_without_its_type_is_refused_not_read` checks that
  `startxref` names the stream object and `/Encrypt` sits in its dictionary,
  that the ciphertext is refused without a password, and that the same bytes
  open with the file's own password — so the refusal is the encryption seen,
  not an unindexable file. `test-data/make_xref_no_type.sh` regenerates it.
  Suite counts 1,343.

### 2026-11-22 — full review of the workspace

Read the workspace end to end after the security-handler rounds, exercising the command line as
a user runs it. Three defects were found and fixed, one suspicion was rejected on the evidence,
and two repository gates were already red.

- **`-o -` piped into `head` panicked** (`failed printing to stdout: Broken pipe`) and exited
  101 after the first screenful. Every stdout write now goes through `write_stdout`, which treats
  `BrokenPipe` as the end of the stream; `--progress` records do the same, so a parent that stops
  reading cannot stop the run. Test
  `a_consumer_that_stops_reading_ends_the_stream_without_a_panic` (a corpus JSON far larger than
  a pipe buffer, its reader dropped after 64 bytes).
- **`-i report.pdf -o out` with `out` an existing folder** wrote `out.json` beside the folder
  instead of `out/report.json` inside it, and a path ending in a separator did the same. Both are
  a destination folder now. Test `an_existing_output_folder_receives_the_document`.
- **A symlink back to its own folder** was followed until the kernel's 40-symlink limit: 41
  conversions of one document and a nested copy of the output tree. The walk remembers resolved
  directories, so an alias and its target are one folder. Test `a_symlink_cycle_is_walked_once`
  (Unix).
- **The LibreOffice profile URI was built by concatenation** (`file://{path}`), which is a URI
  only when the path is a Unix absolute path: a Windows temporary directory with a space in it
  (`C:\Users\John Smith\…`) or a `#` anywhere produced one LibreOffice cannot open. `profile_url`
  writes `file:///` + forward slashes + percent-encoding; unit test
  `a_profile_path_is_a_file_uri`. The Unix spelling is unchanged byte for byte.
- **`-o -` leaves extracted pictures beside the input**, which is where the default output would
  have gone. That is now said on stderr when the document has pictures — a document without
  any leaves no folder, and `embedded` writes none (the review found the gap the hard way: a probe left three
  PNGs in `test-data/real/arxiv_attention_images/`, hidden from `git status` by `*_images/`, and
  only `tracked_fixtures_test` noticed). The README's `-o` row and a new **Exit status** note
  document both it and the `3` a budget refusal exits with.
- **Rejected as a defect:** `-i notes.md --to md` rewrites the Markdown in place. Six `cli_test`
  cases depend on that normalization, the document is read whole before the first write, and
  every writer replaces its file through a temporary, so a failed write leaves the source whole.
  Left as it is, and said so in `convert_one`.
- Repository gates that were red on the committed tree:
  - `./scripts/test.sh --self-test` failed: `test-data/make_encrypted_unicode.sh` is a generator,
    but the coverage audit exempted only `*.py`. The rule is the `make_*` name now, and the
    synthetic coverage case adds a shell generator.
  - The encrypted fixtures from the handler rounds had no `scripts/fixture-owners.tsv` rows, so
    `--path` fell back to the full suite; they do now.
  - `plan.md` said the branch was `origin/main` plus four commits; it is eight.
- `test-data/xref_encrypt_no_type.pdf` was missing from the index, so a fresh checkout's
  `crypt_test` would fail. It went in with the `/Encrypt` round, together with its
  `scripts/fixture-owners.tsv` row: the runner's self-test refuses a row for a file that is not
  tracked, which is how this surfaced.
- Checks: `cli_test` **136 passed, 0 failed**; `documentation_test` 4/4 with the counts at
  1,318 / 136; `pdfextractor-formats` suite green; `tracked_fixtures_test` green;
  `./scripts/test.sh --self-test` green; `cargo fmt --all --check` clean; the workspace clippy
  run (`-D warnings`) clean; full workspace run **95 targets, 94 green** — the one failure was
  the probe litter above, and the target re-ran green once it was removed.

### 2026-11-23 — quick-xml 0.42, workspace lints and the scheduled gates

- `quick-xml` 0.36.2 → 0.42.0 in the workspace and in `fuzz/`: `plist`/`tauri` already
  resolved 0.42, so the tree keeps one copy. The nine reader files that moved to the new API:
  `QName` converted at the byte boundary, `normalized_value(XmlVersion::Implicit1_0)` in
  place of the deprecated `unescape_value` (12 sites), text and CDATA raw, and
  `Event::GeneralRef` arms so a reference between two runs is still text — one shared
  `limits::push_reference` instead of eight copies, with an undeclared entity keeping
  its spelling.
- EOL normalization restored: 17 text/CDATA sites read through
  `xml_content(XmlVersion::Implicit1_0)` (docx body and chart title, pptx, xlsx, odt,
  ods, odp, the ods chart and the chart reader). The fixture `test-data/crlf_text.docx`,
  written by `test-data/make_crlf_text_docx.py`, carries CRLF, a bare CR and an LF in a `<w:t>` and
  CRLF/CR in a CDATA section; `crlf_in_text_and_cdata_is_normalized_to_lf` fails if the
  event bytes are read directly (verified by temporarily reverting the docx arms).
- `unsafe_code = "forbid"` in `[workspace.lints.rust]`, every one of the 24 members opting
  in with `[lints] workspace = true`; neither `crates/` nor `fuzz/src` contains `unsafe`.
- Toolchain: `rust-toolchain.toml` pins 1.99.0 (clippy, rustfmt), README states the 1.92
  minimum and the 1.99.0 build, and both release jobs install the pin explicitly — the
  toolchain action publishes no per-version tag, so the version goes to its `toolchain`
  input. Since 2026-11-25 the release legs and `fmt.yml` read the channel out of
  `rust-toolchain.toml` instead of repeating it.
- The dependency gate: `.github/workflows/deny.yml` (Mondays 05:23 UTC, dispatch,
  cargo-deny 0.22.0, advisory-db cache) with `deny.toml` (`all-features`, licence allow
  list, duplicate versions and wildcards warn). Its first runs found the zip advisories
  (eight ids, named by id in `deny.toml`) and one cookie advisory: `zip` is 9.8.2 with only `deflate` enabled and `cookie` is
  0.18.3, so the gate is green without an ignore list. `ZipFile::name()` being fallible is
  threaded through the limits crate and the readers (an undecodable name skips the entry;
  the package gate reports it as `LimitError::Zip`).
- The fuzz smoke: `.github/workflows/fuzz.yml` (Mondays 04:43 UTC, dispatch, a `seconds`
  bound of 1–600, seven targets, corpus seeding and caches, findings uploaded for 30 days).
  The timeout is 110 minutes so the 600 s maximum can finish, and a failing target no longer
  skips the ones after it: the step collects the failures, runs the whole list, then fails.
- Documentation: README's CI prose covers both gates and its `test-data` tree lists the CRLF
  fixture; `fuzz/README.md` gained *The scheduled smoke*; `plan.md`'s crate count (24) is
  held by `documentation_test`, and its stale local-commit count is corrected to eleven.
- Checks: clippy (`-D warnings`) and `fmt --check` clean; limits, chart and the six office
  readers' suites green; `cli_test` 137 passed; `documentation_test` green with 1,320;
  `cargo deny check advisories bans licenses` green. The full workspace suite was not
  re-run, and no workflow was dispatched.
- PDF outlines as a heading signal. Measured first: six of the nine corpus PDFs carry
  outlines (89 entries); 67 already agreed with a `section_header`, 15 sat in an
  unsplit paragraph, 7 were absent from the extracted text. `PdfDocument::outline()`
  reads titles, nesting and both inline and named (`/Dests`, `/Names /Dests`)
  destinations, which is what five of the six files use; layout takes per-page
  `HeadingHint`s, matches on letters and digits at a line boundary, splits a heading
  off a merged paragraph and sets its level from the bookmark depth. Corpus headings
  158 -> 167 (seq2seq appendix `A.1`-`B.2` at levels 2/3; one batchnorm heading no
  longer carries the body line that followed it), no change on the four outline-less
  PDFs. Pinned by `test-data/outline_headings.pdf` (four 10 pt headings only the
  outline names, direct and named destinations, nested one level;
  `make_outline_headings.py`) and `test-data/golden/markdown/outline_headings.md`
  (`##`/`###` hierarchy). `md_golden_test`, `tracked_fixtures_test`, layout tests,
  clippy and fmt green.
- OCR engine reuse, measured first. `crates/ocr-engine/benches/engine_cost.rs` (std
  clock, `harness = false`, `cargo bench -p pdfextractor-ocr-engine --bench
  engine_cost`) times construction and one-page recognition, then ten documents
  with a fresh engine against ten through one. Release medians on `01_flat.png`:
  construction 173-176 ms, one page 458-476 ms; fresh documents 593-667 ms,
  worker engine 468-503 ms (-15% to -30% across runs). The CLI now keeps a
  thread-local engine per Rayon worker, keyed by language and psm; PDF and image
  readers borrow it instead of constructing one per document, and non-OCR formats
  never start Tesseract. The file-size ceiling is still checked before `detect`
  reads the input. End-to-end debug batch (16 scans, `-p 4`): ~37.0 s before,
  ~35.9 s after, byte-identical output. Checks: `pdfextractor-ocr-engine` 5
  passed, CLI `scan` 3, `image` 6, `ocr_languages` 1, bench run, clippy/fmt.

### 2026-11-24 — pipeline extraction

- **The conversion is a library.** `crates/pipeline` (`pdfextractor-pipeline`)
  now holds `build_document`, `build_document_with_format`, every reader dispatch
  and its helpers, the OCR worker cache, picture extraction, the preview writer,
  `relabel` and the run's budgets (`limits`/`set_limits`). It takes
  `ConvertOptions` instead of clap's `Args`, so an embedder converts without
  spawning the binary.
- **The CLI keeps its edges.** Argument parsing, the input walk, output writers,
  compare/redline, the extension gate and its refusals stay in `main.rs`; the
  gate calls the library after the name is accepted. `crates/cli/src/preview.rs`
  moved into the crate.
- **Checks.** `cli_test` unchanged: **140 passed, 0 failed** (the parity proof;
  Works case skipped without `PDFE_WORKS_SAMPLES`). Pipeline unit tests **23
  passed**, CLI binary unit tests **12 passed**, `documentation_test` **4 passed**
  with the workspace count at 25; focused clippy `-D warnings` clean and
  `cargo fmt --all --check` clean. The full workspace suite was not re-run.

### 2026-11-25 — the toolchain in every gate, and the zip decision recorded

- **Every cargo job installs the pin, and says which.** rustup's automatic install of
  a missing toolchain is deprecated, so the pin is fetched by a step that either
  succeeds or fails on its own line. Clippy, both test jobs, both compare-gate jobs,
  bridge and deny name `toolchain: 1.99.0` (with `clippy`/`rustfmt` components where the
  job uses them). `fmt.yml` and the two release legs read the channel out of
  `rust-toolchain.toml`, pass it to the action's `toolchain` input and log it: the
  install stays explicit, and a bumped pin cannot leave the formatter or a release on
  the old one. `fmt.yml` had been installing floating stable that `rust-toolchain.toml`
  then overrode. Fuzz stays on nightly (`@nightly`, `cargo +nightly`), which never
  resolves the pin. No job, matrix leg or path filter was added; the install is the
  cached one.
- **The zip advisories are documented, not ignored.** `deny.toml` names them by id
  with their patched floors; the zip entry below records the eight ids and why none can
  apply. They are absent from `ignore` on purpose: an ignore cargo-deny never meets
  would silence a real hit if the dependency moved back.
- **The smoke, as it now stands.** Seven targets, a 110-minute job timeout so a manual
  600 s maximum can finish, findings kept 30 days, and a failing target does not skip
  the rest. README's CI prose was corrected to those numbers and `fuzz/README.md`
  already matched.
- **Checks.** `cargo deny check advisories bans licenses` green with `chrono` the only
  ignore; `cargo test -p pdfextractor-cli --test cli_test` 140 passed; the zip-reading
  crates' suites green; `documentation_test` green with the suite at 1,352 then (1,358
  after the six CRLF tests added later) and the workspace at 25 crates; focused clippy
  `-D warnings` and `cargo fmt --all --check` clean. The full workspace suite ran
  separately at that point: 1,347 passed with the corpus ratchet's two heading-driven
  regressions still open.

### 2026-11-25 — zip 2.4.2 → 9.8.2

- **One version, not two.** `zip` moved to 9.8.2 in the workspace and in `fuzz/`;
  `cargo tree -d` reports no duplicate, so the readers and the fuzzer build the same
  copy.
- **Deflate only.** `default-features = false, features = ["deflate"]` leaves out the
  bzip2/LZMA/XZ/Zstd/PPMd/Deflate64 decoders and the WinZip AES path — code none of
  the readers calls, and their licences with it.
- **A fallible entry name.** `ZipFile::name()` returns a `Result` in this release, so
  an entry whose name cannot be decoded is skipped rather than panicking, and the
  package gate reports the same condition as `LimitError::Zip`; every reader goes
  through that one wrapper instead of repeating the rule.
- **The weekly gate is green without an ignore.** The extraction advisories the first
  `cargo deny` run found — `extract()`, `ZipStreamReader`, symlink targets, AES — are
  all paths this workspace never calls, and 9.8.2 sits above every patched floor the
  database states for them (the highest is `>= 9.0.5`). `deny.toml` names all eight ids
  with those floors instead of ignoring them, and `cargo deny check advisories bans
  licenses` ends `advisories ok, bans ok, licenses ok`.
- **So no zip id sits in `ignore`, and none should be added.** An ignore is only right
  for an advisory the tree actually matches; these no longer match, and cargo-deny
  reports an ignore it never met, so one here would make the gate noise today and go
  on silencing a real hit if `zip` ever moved back below a floor. The ids live in the
  comment block beside `ignore` for that reason — read it before re-adding one.
- **Checks.** The zip-reading crates (`docx`, `xlsx`, `odt`, `ods`, `odp`, `pptx`,
  `metafile`, `limits`) green, and the full workspace suite ran to completion with the
  oracle live: 1,351 passed then, the only failure the corpus ratchet's two
  heading-driven regressions (the six CRLF tests added afterwards bring the workspace
  listing to 1,358).

### 2026-11-25 — WS8 P2: the CLI's manifest trimmed to what it names

- **Nine readers moved to `[dev-dependencies]`.** `pdf-parser`, `docx-parser`,
  `odt-parser`, `ods-parser`, `odp-parser`, `doc-parser`, `xlsx-parser`,
  `pptx-parser` and `text-parser` are reached by `limits_matrix_test` and the
  fixture suites directly; `src/` names none of them, because every document is
  converted through `pdfextractor-pipeline`. They now compile for the tests only.
- **Four dependencies deleted.** `chart`, `svg`, `layout` and `ocr-engine` were
  named nowhere under `crates/cli` — the pipeline carries them — so they left the
  manifest rather than being moved.
- **The `ocr` feature now forwards one hop.** It used to name
  `pdfextractor-ocr-engine/tesseract` as well as `pdfextractor-pipeline/ocr`; with
  the engine gone from the manifest it forwards to the pipeline only, and the
  pipeline still enables the same engine feature. `--no-default-features` still
  builds a binary with no Tesseract to link.
- **The cut is visible in the graph.** The CLI's normal edges
  (`cargo tree --no-default-features --edges normal --depth 1`) are ten workspace
  crates with no reader; the readers remain only below `pdfextractor-pipeline`.
- **Checks.** `cargo build -p pdfextractor-cli --no-default-features` and
  `--all-targets --no-default-features` green (the test-only paths still compile),
  the default build green (the single-hop forward works), `cli_test` 140 passed —
  unchanged — and `documentation_test` 4 passed. The workspace listing stays 1,360.

### 2026-11-25 — the corpus ratchet's outline-round delta accepted, with the argument

- **What moved.** The outline round changed two corpus documents. `math_batchnorm`:
  `4.2.1 Accelerating BN Networks` is split off the paragraph it was glued to (the
  reference holds it as its own `section_header`). `math_seq2seq`: nine paragraphs the
  document's own outline names become `section_header`, and `B.1 PARAMETER
  INITIALIZATION` is split off the line of arrows that follows it.
- **Why the counters moved.** Both splits are what the reference does. `math_batchnorm`
  ends with 2 fewer rows, one more `same`, 2 fewer `oursOnly`, 3 fewer `theirsOnly` and
  3 more `differs` — the `differs` are a pairing shift on page 6, where both readings
  garble the same two columns, so items that were one-sided now pair. `math_seq2seq`
  gains one `oursOnly`: the arrow line, a figure the reference carries no text for.
- **Decision.** Accepted, not "fixed": the reading is closer to the reference in both
  documents, no reference item was lost, and nothing was read differently — the split
  itself is the whole delta. Rewriting it would mean undoing correct structure to hold
  a counter. The baseline was regenerated with `CORPUS_BASELINE=update` and its `note`
  records this argument, so the diff of `test-data/golden/compare-baseline.json` is the
  record a reviewer reads beside the change.
- **Checks.** `cargo test -p pdfextractor-ui --test corpus_report_test` green (11
  passed) against the regenerated baseline; the diff touches those two documents only.

### 2026-11-25 — WS8 P3: the picture and preview location chosen by the caller

- **Two paths on `ConvertOptions`, not one output.** `image_base: Option<&Path>`
  is the folder a conversion writes its extracted pictures into, and
  `preview: Option<&Path>` is the output the overlay is written beside, as
  `<stem>.preview.html`. `build_document(path, options)` and
  `build_document_with_format(path, detected, options)` no longer take an output
  path at all: the reading writes the document nowhere, so it is not handed the
  document's path.
- **The naming went back to the CLI.** `image_dir_for` — `<stem>_images` beside
  the output — is the command line's convention, so the helper lives there now
  and is used twice: to name the folder handed to the pipeline, and to name it
  again in the `-o -` note. An embedder passes whatever folder it wants, and
  `None` for pictures as facts without pixels.
- **The output directory is the caller's too.** The pipeline used to create
  `output_path`'s parent; with no output path it cannot, so `convert_one` creates
  it before the first conversion. `-o out/nested/doc.json` still lands.
- **A flow page's kept picture follows the folder.** `write_kept_image` writes
  `images/scan.jpg` beside the document, which is the picture folder's parent —
  the one place the reading still knows where the document sits.
- **Checks.** `cli_test` 140 passed, unchanged, including the picture file
  cases, both `--preview` cases and the `-o -` picture note;
  `documentation_test` 4 passed; `cargo build -p pdfextractor-cli
  --no-default-features` green; workspace clippy and `cargo fmt --all --check`
  green.

### 2026-11-25 — efficiency and security review

- **Read the boundaries, not the middle.** The budget crate, the ZIP and XML
  gates, the PDF security handler, every spawned program, every file opened or
  written on a document's behalf, and both exporters' HTML. What held: argv-only
  spawns (no shell), `pdftoppm`/`soffice` by fixed path, the password through the
  environment and removed from children, the four-way ZIP check, `DOCTYPE`
  refusal, the `O_NOFOLLOW` walk in `open_under`, `O_EXCL`+rename in every
  writer, and escaping of every HTML text and attribute value.
- **Fixed — F1, security.** `image_data_uri` read the document's `uri` verbatim
  when no `image_base` was given, so an absolute name or a `..` was read and
  embedded; the based path refused both. `read_named` now makes the same two
  refusals on the no-base path, and the doc comment says what the code does
  (it previously claimed an absolute URI ignored the base, which the base path
  never did). New test: `a_picture_without_a_base_still_cannot_name_a_file_outside`.
- **Fixed — F2/F3, quadratic overlay.** `Preview::to_html` scanned all boxes once
  per page and counted the kinds five more times; `render_pages` linearly
  searched the page list per rendered file. Both are now one pass. Bench
  (`preview_cost`, ignored, 2,000 pages × 20 boxes, 18,025,839-byte HTML
  identical): **6.18 s → 1.07 s, −83%**.
- **Fixed — F4, the gate's memory.** `Limits::check_zip` collected every
  non-XML entry into a `Vec` to count it. Those entries now stream through one
  reused 64 KiB buffer; XML parts are still collected because the depth walk
  reads them. The actual-byte accounting is unchanged.
- **Recorded, not fixed.** `Package::read_name` is a linear scan per part, and
  the gate decompresses each entry the reader then decompresses again — both are
  small beside the guarantee the double read buys.
- **Checks.** `cargo test -p pdfextractor-limits -p pdfextractor-md-exporter
  -p pdfextractor-pipeline --lib` green (limits 13, exporter 130, pipeline 25
  passed + 1 ignored bench); `cli_test` 140 unchanged; `documentation_test`
  green with the suite at 1,364; no-default-features build, workspace clippy
  `-D warnings` and `cargo fmt --all --check` green.

### 2026-11-25 — a typed boundary and per-conversion limits (WS8 P4)

- **A typed boundary, not a different error type inside.** The two public entry
  points now return `PipelineError`: `Limit(LimitError)`, `Encrypted { path, why }`
  (`NeedsPassword` / `WrongPassword` / `Unsupported(cipher)`), `UnsupportedFormat`,
  `PageRange { path, range, total, unit }`, `OcrLangEmpty`, `Io { path, source }`
  and `Other(anyhow::Error)`. The readers still speak `anyhow`: their context is
  kept, `Other` carries it whole, and `source()` exposes the chain so a caller's
  `{:#}` reads as it always did. The specific cases travel through `?` as
  themselves and `classify` takes the outermost one; a budget refusal is found
  wherever it sits in the chain, because a reader may add context as it passes
  one on.
- **The process's limits became the conversion's.** The `OnceLock`, `limits()`,
  `set_limits` and `budgets()` are gone; `ConvertOptions.limits` is a `Limits`
  value, threaded to every reader, picture transcode and OCR deadline. The
  command line builds one from its flags — `install_budgets` now returns it —
  and hands it to each conversion. New test
  `two_conversions_in_one_process_each_get_their_own_ceiling`: a Markdown file
  read under a four-byte ceiling is refused as `PipelineError::Limit`, then the
  same bytes read under the defaults succeed in the same process.
- **The flag names moved to the flag's owner.** The library no longer writes
  `--ocr-lang`, `--page-range` or `--psm`: `OcrLangEmpty` and `PageRange` carry
  data, the CLI's `flag_named` writes the sentence a user reads (with the
  workbook/deck wording the tests assert), and the four password-source words sit
  with `Encrypted::NeedsPassword`. The `--psm` note is now "page segmentation
  mode N refused", which is what the pipeline actually knows. The page-range log
  line reads "a page range applies to pages".
- **One refusal predicate, in the CLI.** The public `is_limit_refusal` is gone;
  the CLI's own matches the typed case or a `LimitError` anywhere in the chain,
  so exit status `3`, `error_kind` and `raise_flag` are unchanged. The pipeline
  keeps only `budget_refusal`, which answers *which* refusal rather than yes/no,
  for the one internal decision that needs it (the `.doc` bridge fallback) and
  for `classify`.
- **Checks.** `cli_test` 140 passed; `documentation_test` 4 passed with the
  suite at 1,365; pipeline lib 26 passed + 1 ignored bench, CLI unit tests 12;
  the refusal tests that read the moved sentences — `page_range_test`,
  `ods_test`, `odp_test`, `encrypted_test` — green; `cargo build -p
  pdfextractor-cli --no-default-features` green; workspace clippy `-D warnings`
  and `cargo fmt --all --check` green.

### 2026-11-26 — F5 closed, and the package's one door

- **F5 was real, in the fallback half.** `zip` 9.8.2 resolves a *present* part
  through its `IndexMap` — 1,000 reads took 45 ms on a 100-entry and on a
  10,000-entry package — but a miss falls back to decoding every name (CP437),
  and readers ask about parts a package may not have (footnotes, styles, a
  relationship file). 10,000 absent lookups took **19.0 s** over 10,000 entries
  against 167 ms over 100. `Package` now walks the directory once, and only when
  the package stores a name that does not decode to its own bytes, then answers
  misses from that walk: **29 ms**, 13 ms over 100 entries — no map, no extra
  memory. `a_cp437_name_is_found_by_the_text_it_decodes_to` stores a non-UTF-8
  name and pins both halves: the decoded spelling finds the part, and the UTF-8
  spelling the package does not store does not.
- **The package has one door.** `Package` no longer dereferences to
  `zip::ZipArchive` and no longer hands out `archive_mut`; the gate is
  `Package::gate`, which runs `Limits::check_zip` over the private archive, so
  the only unbudgeted reads are the gate's own and every part a reader takes
  goes through `read_name`. pptx's `enumerate_slides` and `read_parts` were the
  only callers of the removed door (they read names through `by_index`); they
  use `entries()` like the other five readers. The unused `read_zip_entry`
  wrapper went with it; the crate's tests call `ZipBudget::read_entry`.
- **F6 stays, measured.** The gate's pass over
  `test-data/real/calibre_demo.docx` (1,311,881 bytes, 2,571,770 expanded across
  32 parts) took 246–290 ms against 199–208 ms for one full reader pass. The
  gate decompresses every entry itself — that is what makes a lying central
  directory harmless — so the second read is the guarantee, not slack.
- **Checks.** `pdfextractor-limits`: lib 13, `entity_test` 3,
  `zip_and_xml_test` 12 (one of them new); the six package readers 65 + 16 + 11
  + 14 + 9 + 31 + 5 + 2 + 2 + 22 + 6 passed; `cli_test` 140 passed;
  `documentation_test` 4 passed with the suite at 1,366; workspace clippy
  `-D warnings` and `cargo fmt --all --check` clean.

### 2026-11-26 — the gate finds its own oracle

- **The ambiguity.** `./scripts/test.sh --full` ran `cargo test --workspace
  --locked` with the caller's environment untouched, so a machine that had
  `~/.venvs/pdfextractor-docling` still failed
  `docling_core_accepts_our_documents` with "DOCLING_PY is unset" — a release
  gate that could not be told apart from a regression without reading the
  message.
- **Resolved by the runner.** The full path adopts that interpreter when it is
  executable, stops before compiling with the test's own instruction when there
  is neither it nor `DOCLING_PY`, and only ever honours `DOCLING_SKIP_ORACLE` —
  it never sets it. `--no-run` and a sharded `--full` take the venv when present
  without failing over one; `--list`/`--json` exit before the check.
- **The self-test could not run at all.** It was red on a clean tree:
  `test-data/crlf_text.docx` and `test-data/encrypted_cryptfilter_aesv2.pdf`
  were tracked with no `scripts/fixture-owners.tsv` row, and `fail()` exits at
  the coverage assertion, so no assertion after it ran. Both owners were read
  off the code (`crates/docx-parser#lib` for the docx's lib unit test,
  `crates/pdf-parser/tests/crypt_test.rs` for the crypt fixture) and added. The
  stub `cargo` now records `DOCLING_PY` and the full-path cases redirect `HOME`,
  so the answer does not depend on the machine running the tests.
- **Checks.** `./scripts/test.sh --full --filter
  docling_core_accepts_our_documents` green, the gate naming the venv
  (215.47 s); `cli_test` 140 passed; `documentation_test` 4 passed; the runner
  self-test 89 ok with exit 0.

### 2026-11-26 — the fax fixture measures the pass

- **A page whose noise the pass can be held to.** `test-data/make_fax_scan.py`
  writes `fax_scan.png`: `invoice_scan.png` with two percent of its pixels
  replaced — salt on paper, pepper inside ink — placed by a fixed LCG so a
  regenerated file is byte for byte the committed one (checked: same sha256 on
  two runs). Two percent was chosen from a sweep, not guessed: at one percent
  the page reads as stored, at three the despeckled page still returns `Thank
  yau` because the noise has landed on the glyphs themselves, and at two the
  loss is the isolated pixels the pass is there to remove.
- **What the noise costs, and what the pass recovers.** Read as stored, the
  scan returns `invoice, 12345` and `Tétal:Duie 42.50`; read with
  `--ocr-despeckle` it returns `Invoice 12345` and `Total Due 42.50`. The
  recovery is partial in the last line (`THiank you for your business.`), so
  the test asserts the two recovered phrases and that the page is one page of
  the scan's own grid either way — not that the pass restores the page.
- **Checks.** `cli_test` 142 passed (two new: the flag on the clean scan, the
  fax comparison); `documentation_test` 4 passed with the suite at 1,372;
  `cargo fmt --all --check` clean.

### 2026-11-26 — vector-only text, rendered on request

- **The fixture.** `test-data/make_vector_text_pdf.py` writes `vector_text.pdf`:
  the invoice set as text, then flattened by Ghostscript with `-dNoOutputFonts`.
  `pdffonts` lists nothing, `pdftotext` returns only a form feed, and the
  extractor's own reading has no span and no picture — the words are filled
  paths. The stamps Ghostscript writes are pinned at the same width so every
  cross-reference offset still holds, and two runs hash the same.
- **The rule, kept by asking.** `--ocr-vector-pages` is opt-in: with it off no
  renderer is looked for and no process is spawned, so extraction still reads
  every document from its own bytes. With it on and no `pdftoppm`, the
  conversion stops at that page and names the install; with `--ocr never` it is
  refused before reading anything. The lookup moved to
  `crates/pipeline/src/renderer.rs`, and the preview uses the same one — fixed
  install paths or `PDFE_PDFTOPPM`, never `PATH`.
- **The reading.** One `pdftoppm` call per page at 150 dpi (150, 200 and 300
  each read all four lines of the fixture, so the cheapest grid was taken),
  drawn as displayed so the page's `/Rotate` is applied once, recognised like a
  scan, and scaled back onto the page's points: the lines land on 612 x 792
  with every box inside it. A page that has pictures is not rendered — the
  CCITT scan with the flag reads through its images exactly as before.
- **Checks.** `cli_test` 143 passed (one new); `documentation_test` 4 passed
  with the suite at 1,373; the pipeline's renderer lookup test passed;
  workspace clippy `-D warnings` and `cargo fmt --all --check` clean; manual
  runs for the `--ocr never` refusal and for a scanned PDF with the flag.

### 2026-11-26 — deskew, measured on a real skewed scan

- **The bug behind the earlier failures.** The projection profile was sheared
  the wrong way — ink binned along `x - t*y`, which straightens upright
  strokes — so it answered zero to a page whose text descends. Binning along
  the direction the text runs (`y - t*x`) reads the tilt exactly: on
  `invoice_scan.png` turned 2, 4 and 6 degrees and back the estimator returned
  those angles, and zero on the upright page.
- **Implementation.** `preprocess::skew_angle` bins the ink once and scores
  each candidate by how sharply the rows separate; `deskew_page` turns the page
  about its centre on the same grid. `--ocr-deskew` acts only from half a
  degree up, so a straight page is never resampled, and both OCR paths (a PDF's
  images and a picture handed in) map the recognised boxes back through the
  turn before scaling them onto the page.
- **The fixture.** `invoice_scan_skewed.png` (`make_skewed_scan.py`) is the
  scan shrunk to 85 percent inside its frame and then turned ten degrees about
  the frame's centre. The shrink is what keeps the whole page in the picture:
  a ten-degree turn about a frame the text already fills carries the title's
  corner out of it, which is how the first version of the fixture lost a line.
  Turned inside its margin the page loses nothing — the ink clears the top edge
  by seventeen pixels and the rest by more — and the estimator's 9.75 degrees
  (still, on the shrunk page) turns it flat and reads all four lines. As
  stored every line is wrong (`ACME SUPPLigg`, `IMvoice 12345`,
  `Total Due 42 50`, `TPMK You for your business,`), so the test asserts all
  four are lost before the turn and all four read after it.
- **Checks.** ocr-engine preprocess tests 7 passed (three new); `cli_test` 144
  passed; `documentation_test` 4 passed with the suite at 1,377; workspace
  clippy `-D warnings` and `cargo fmt --all --check` clean.

### 2026-11-27 — benchmarks over three sizes, serial and parallel

- **The bench.** `crates/cli/benches/document_cost.rs` (`harness = false`, std
  clock, the min/median/p95/mean report `engine_cost` uses), run with `cargo
  bench -p pdfextractor-cli --bench document_cost`. It sits in the CLI because
  `rayon` and the `--parallel` pool already do; the reading is
  `pdfextractor_pipeline::build_document` called directly, so process startup
  is not in the numbers, and pictures are described rather than written. The
  fixtures are `brief.docx` (49,679 B, 12 text items), `real/basicapi.pdf`
  (105,779 B, 3 pages) and `real/tracemonkey.pdf` (1,016,315 B, 14 pages, 296
  text items). Each is timed alone (10 samples), then as four copies on one
  thread and across a four-thread pool (5 samples), which is what `--parallel
  1` and `--parallel 4` do to four inputs. `BENCH_ITERS` / `BENCH_BATCH_ITERS`
  override the sample counts.
- **The numbers**, medians of two runs on a 2-core/4-thread `i7-3687U`:

  | fixture | one doc | 4 serial | 4 parallel | speedup |
  |---|---:|---:|---:|---:|
  | `brief.docx` | 9.4 / 9.3 ms | 36.7 / 37.8 ms | 20.8 / 25.3 ms | 1.76x / 1.49x |
  | `basicapi.pdf` | 261 / 280 ms | 1,121 / 1,089 ms | 596 / 601 ms | 1.88x / 1.81x |
  | `tracemonkey.pdf` | 124 / 125 ms | 521 / 543 ms | 264 / 249 ms | 1.98x / 2.18x |

- **What it says.** With two physical cores the ceiling is just under 2x, and
  the middle and large documents reach 1.8–2.2x; the small one gains least
  because a 9 ms conversion is mostly fixed per-document cost. The 3-page PDF
  costs more than the 14-page paper — its pages are font- and vector-heavy
  (TCPDF), not text-heavy — so the ladder is by document size, not page count.
- **A rejected fixture.** `real/math_gan.pdf` (9 pages) looked like a better
  medium, but its figures go through OCR: one conversion took **24.4 s**, so
  it would have made the batch impossible and is not representative of the
  reading's ordinary cost.
- **Checks.** The bench ran twice, exit 0 both times (compile 7m48s the first
  time; the run itself ~20 s); `cargo clippy -p pdfextractor-cli --benches --
  -D warnings` and `cargo fmt --all --check` clean. No suite count moves: a
  `harness = false` bench is not part of `cargo test --list`.

### 2026-11-27 — the German scan, and the test that skips without `deu`

- **The fixture.** `test-data/german_scan.png` (14,548 bytes) from
  `test-data/make_german_scan.py`: the invoice's 620 x 350 frame at 150 dpi,
  laid out in German — `MUSTER GMBH`, `Rechnung Nr. 4711`, `Gesamtbetrag
  1.234,56 €`, `Musterstraße 7, 10115 Berlin`, `Vielen Dank für Ihr
  Vertrauen.` — with the umlaut and `ß` rendered as Pillow's DejaVu writes them.
  The fixture is owned by `crates/cli/tests/cli_test.rs` in
  `scripts/fixture-owners.tsv`.
- **The test.** `a_german_scan_is_read_with_the_german_model` runs the built
  binary with `--ocr always --ocr-lang deu`, then asserts the page is
  297.575 x 167.986 points and the text carries `MUSTER GMBH`, `Rechnung`,
  `Gesamtbetrag`, `Vielen Dank` and `für`.
- **The skip, measured.** This machine has only `eng` and `osd`, and a `deu`
  run does not fail: Tesseract writes `Failed loading language 'deu'` and
  `Tesseract couldn't load any languages!` to stderr, then hands back an empty
  page with **exit 0** and a 594-byte JSON. The test therefore looks for
  `deu.traineddata` or `Failed loading language 'deu'` on stderr, prints the
  install routes and returns. Measured here: 1 passed, 144 filtered out, 0.05 s,
  with the skip line printed under `--nocapture`. The silent empty page at the
  library boundary is noted, not changed here.
- **Not measured: the German reading itself.** No `deu.traineddata` is
  installed on this machine, so the asserted words are the fixture's, not a
  recorded recognition. `tesseract-ocr-deu` (Debian/Ubuntu),
  `tesseract-lang` (Homebrew) or `deu.traineddata` in the `TESSDATA_PREFIX`
  directory is what makes the check measure something; README and plan.md say
  so.
- **Docs and counts.** plan.md's workstream 3 is marked landed with the new
  paragraph; the suite counts moved 1,377 -> 1,378 and `cli_test` 144 -> 145;
  README gained the German-data requirement and the fixture in its tree.
- **Checks.** `cargo fmt --all --check` clean; `cargo clippy -p
  pdfextractor-cli --tests -- -D warnings` clean; the new test passed (with
  the skip); `documentation_test` 4 passed, reading the new counts.

### 2026-11-27 — outlined text grouped into a figure is read too

- **The question.** The rasteriser required a page to have no figures, on the
  reading that a figure is a picture. If the figure pass groups a page's own
  outlined text into a box, the page would never be rendered — so the first
  thing to establish was whether a real outlined export does that.
- **Yes, on real files.** Outlining with `gs -dNoOutputFonts`:
  - `test-data/real/basicapi.pdf` (3 pages, no images) gave page 1 one figure,
    `[46.0, 119.1, 532.9, 144.5]` — a header line — and pages 2 and 3 none. With
    `--ocr-vector-pages`, pages 2 and 3 read (`Chapter 1`, `page 2/3`) and page
    1 stayed empty.
  - `test-data/real/tracemonkey.pdf` (14 pages) gave figures on 13 of the 14
    pages, 3 to 83 each (17 on page 2, 83 on page 11); only the pages that
    also carry raster images had anything to recognise.
  - The invoice laid out with its lines 16 points apart gave exactly one figure
    and no text; the flag returned nothing.
  - `brief.docx` outlined also carries its embedded invoice picture: OCR
    recovered that picture's words (`ACME SUPPLIES`, ...) while the outlined
    text around it stayed missing. Pages with raster images are still not
    rendered whole, so that case is unchanged.
- **Decision: cover it.** The gate now asks for no text layer, no placed image
  and no image, and ignores figures: a vector box is not a picture, and on a
  page with no pixels the only thing the renderer can lose is a genuine chart's
  box, which is still reported. The figure boxes are still emitted as pictures
  alongside the recognised text — on the dense fixture the output is four lines
  plus one figure box.
- **The fixture and the test.** `test-data/vector_text_figure.pdf` is written by
  `make_vector_text_pdf.py` (the same invoice, lines 16 points apart);
  `a_page_whose_outlined_text_is_grouped_into_a_figure_is_rasterised` checks
  that it has no text and one picture as stored, then that the flag reads all
  four lines on 612 x 792. Owned in `scripts/fixture-owners.tsv`.
- **The generator's reproducibility claim was stale.** Ghostscript 10 writes
  the run's clock into an XMP packet and a per-run UUID into
  `xapMM:DocumentID`, neither of which the normalisation covered, so
  regenerating did not reproduce the committed bytes. Both are pinned now
  (same width), the output is byte-stable across runs, and `vector_text.pdf`
  was regenerated — same 10,457 bytes, metadata only.
- **Docs and counts.** README's `--ocr-vector-pages` row and fixture tree, the
  plan's rasteriser section and this note; suite 1,378 -> 1,379 and `cli_test`
  145 -> 146.
- **Checks.** The new test passed (6.0 s); the existing
  `a_page_whose_text_is_vector_art_is_rasterised_and_read` still passed;
  `cargo clippy -p pdfextractor-pipeline -p pdfextractor-cli --tests -- -D
  warnings` and `cargo fmt --all --check` clean; `documentation_test` 4 passed
  with the new counts.


### 2026-11-28 — review round: hostile input, external programs, Windows

- **Pulled first.** Local `main` was the pre-rewrite clone (`e6c0520`, no commit shared
  with GitHub); it now points at `origin/main` (`c9115cb`) and the old one is kept as
  `backup/stale-main-e6c0520`. The round's commits are on `finish-plan-2026-11`, on top
  of `c9115cb`; nothing is pushed.
- **What landed** (findings R1–R16 in
  [docs/history/review-2026-11-28.md](docs/history/review-2026-11-28.md)):
  `d53b58b` LZW/RunLength ceilings and the predictor row check, with a libtiff LZW
  vector that showed the test encoder widening a code early; `9d1c4d2` SVG images only
  from `data:`; `1beb68f` safe link schemes in HTML/Markdown, and `md-exporter` building
  on Windows again; `2878dfd` every `pdftoppm` run bounded, `--preview-dpi` 36–600;
  `569a0c7` a timed-out LibreOffice stopped with its converter; `86033ad`
  `OMP_THREAD_LIMIT=1` from the window and no per-object clone in the PDF parser;
  `35b7d71` Actions pinned to commits; `c9db480` metafile record and time caps;
  `7320d0b` `--no-bridge`; `721a0ec` the window's CSP; `44c0094` three fuzz targets;
  `d650976` the Windows-only test failures and this round's lints.
- **Checks, Linux** (`ubuntu:24.04` with the `test.yml` packages, rustc 1.99.0,
  `docling-core==2.101.1` as `DOCLING_PY`): `cargo test --workspace --locked`
  **1,393 passed, 1 ignored** (the German scan, no `deu` model), the one failure the
  count this note corrects (1,379 → **1,395** listed; `cli_test` **146**);
  `cargo clippy --workspace --all-targets --locked -- -D warnings` clean with and without
  default features; `cargo fmt --all --check` clean; the compare gate exit 0, every
  document at or above the ratchet (4 `.doc` not held, no LibreOffice).
- **Checks, Windows** (`--no-default-features`, `DOCLING_PY` set): the workspace run
  **1,315 passed, 25 ignored** (OCR tests), its 3 failures the Windows-only tests fixed in
  `d650976`, which then passed alone (`tracked_fixtures_test`, `documentation_test` 4/4,
  the two Markdown picture tests); clippy `-D warnings` and `cargo fmt --check` clean;
  `pdfextractor-ui --selftest` converted with the CSP in force, Compare panel included.
- **Fuzz smoke, Linux nightly:** `drawings` (142,933 runs), `legacy_doc` (7,910),
  `flow_text` (13,739) and `pdf` (2,458), 60 s each from the fixture seeds, no finding.

### 2026-12-01 — the skewed fixture's all-four-lost read is a narrow island

- **The question.** The fixture demonstrates deskew only while its stored read
  stays broken for nearby parameters. Swept through the CLI (`--ocr always`,
  then the same with `--ocr-deskew`), each page composed the way
  `make_skewed_scan.py` does: shrunk, centred in the 620 x 350 frame, turned
  about the frame's centre.
- **The grid.** Scales 0.83, 0.85 and 0.87 at 8, 10 and 12 degrees: at 8 the
  title and the invoice line read at every scale (0.83 reads the total too),
  so only 0.85/10 loses all four. Refining, 0.84 and 0.86 at 10 and 12 degrees
  read `Invoice 12345`, and 0.85 at 9 and 12 does; only 0.85 at 10 and 11
  loses all four.
- **Some neighbours lose a deskewed line.** 0.83/10, 0.78 at 11 and 12, and
  0.60/0.65 at 8 return three lines after the turn, the footer lost.
- **Other levers do not widen it.** Gaussian blur 0.8 and JPEG q35 at 0.85/8
  keep the first two lines; binarising loses all four stored but leaves one
  after deskew. Drawn pages with 16 and 18 px leading at 10 degrees lose all
  four stored and read all four after the turn, but 20 px restores the invoice
  line and loses the footer after it, and 22, 26 and 30 px lose all four only
  at 26 — another island, on drawn text rather than this scan. Turns of 13, 14
  and 15 degrees lose all four at 13 and 15 but read the total at 14, and sit
  beyond the estimator's 12 anyway.
- **Only the footer is robustly lost.** Across the 38 stored reads, including
  the blur and the turns past the estimator's range, `Thank you for your
  business.` is absent every time; the title is absent in 25, the total in 34
  and `Invoice 12345` in 10. So the test now asserts the footer absent as
  stored and all four present after the turn, the fixture stays at 0.85/10,
  and `make_skewed_scan.py`'s docstring points here for the envelope.
- **Checks.** `cli_test a_skewed_scan_is_turned_flat_and_read` passed with the
  narrowed claims; `cargo fmt --all --check` and `cargo clippy -p
  pdfextractor-cli --tests -- -D warnings` clean.

### 2026-12-01 — review of the deskew path, and the fixes it found

- **The claims first.** The narrowed test's own doc comment said the total read
  at 8 degrees; it reads only at 0.83, so the sentence now says that. README's
  `--ocr-deskew` row said the page is turned flat and stopped there: the grid is
  kept, so content within a few degrees' reach of the corners can be turned out
  of frame, and the row now says so (the fixture is shrunk inside its frame for
  that reason). `plan.md`'s deskew paragraph gained the sweep and the test's
  narrowed stored assertion.
- **The estimator's own statements.** `SKEW_RANGE` said a page turned further
  than 12 degrees is "stored on its side"; the 13/14/15-degree sweep measured
  otherwise (14 still reads the total), so the comment now says the band is not
  confidently sideways and that the quarter-turn reading decides a page stored
  on its side. `skew_angle` said a photograph reads zero; it reads noise (the
  5-photo returned -4.00), and only a page with under 16 ink points reads zero.
  Both statements corrected; no behaviour changed, so a photograph handed in
  with the flag can still be turned by its own noise.
- **Dead code and a half pixel.** The estimator allocated bins outside the page
  for sheared rows, then skipped every such point, so the margin never held
  anything; the bins are one per row with a rounded-index guard now. `unskew_bbox`
  mapped box corners without the pixel-centre offset `rotate_about_centre` uses,
  shifting a box half a pixel; the offset is in, and a known box at ten degrees
  is pinned to `[103, 47, 204, 75]` — the old in-page check would have passed a
  mirrored mapping too.
- **The straight-page gate had no test.** `a_straight_page_is_left_alone_by_deskew`
  reads `invoice_scan.png` with and without the flag and holds the texts, boxes
  and page size identical; a regression that resampled every page would fail it.
- **Two decodes, twice.** The measure- then-turn pair decoded the page twice at
  each of the two pipeline call sites. `preprocess::skew_and_deskew` now decodes
  once, reads the angle and returns the turned PNG (`None` under the caller's
  half-degree threshold), and both paths call it; the README's cost sentence
  went from two passes to one decode and a re-encode.
- **Not fixed, and why.** The PDF-image deskew branch still has no integration
  test: it needs a fixture PDF whose page is the skewed scan, and the PNG path
  already covers the estimator, the turn and the box mapping (closed the same
  day — see the next note). Photograph noise
  is documented rather than guarded: telling a photograph from a page needs a
  confidence measure this pass does not have.
- **Counts and checks.** Suite 1,379 -> 1,382 (the straight-page test, the
  pipeline box test and the one-decode engine test); `cli_test` 146 -> 147.
  `cargo test -p pdfextractor-ocr-engine --lib preprocess::` 8 passed; the skew
  and straight-page `cli_test` cases passed; the pipeline box test passed;
  `documentation_test` 4 passed with the new counts; `cargo fmt --all --check`
  and clippy over the three crates clean. The full workspace suite was not run.

### 2026-12-01 — the PDF-image deskew branch gets its own test

- **The gap.** `skew_and_deskew` is called from two places: the plain-image
  path, covered by `a_skewed_scan_is_turned_flat_and_read`, and the PDF page's
  pictures, covered by nothing. The two do not share their last step: the PDF
  path maps a recognised line back through the turn in the picture's pixel
  space and *then* scales it into the picture's placement on the page, so a
  mapping applied in the wrong space, a missing scale, or a scale against the
  pixel grid instead of the page all pass the image test and land boxes off the
  page here.
- **The fixture.** `test-data/invoice_scan_skewed.pdf`
  (`make_skewed_scan_pdf.py`) is the skewed PNG's grey bytes as one
  `/FlateDecode` `/DeviceGray` image over the whole of a 297.6 x 168 point
  page — the PNG's own 620 x 350 at 150 dpi, lossless, so the recogniser sees
  the same pixels as through the image path. Written by the script with no
  timestamp, as `make_scan_codec_pdfs.py` is, so a regenerated file is byte for
  byte the committed one. The PNG is left alone; the PDF is made from it.
- **What the test asserts.** `cli_test a_skewed_scan_pdf_is_turned_flat_and_read`
  reads `--ocr always` with and without `--ocr-deskew`: as stored the footer is
  the line the tilt costs (`TPMK You for your business,`), the same loss the
  PNG path has; after the turn all four lines are back, in reading order, which
  a mapping applied backwards would not give (it would put the footer above the
  title); the page is the PDF's 297.6 x 168 points rather than the 620 x 350
  pixel grid; and every box has area and lies on the page. Measured through the
  CLI before the assertions were written.
- **Ownership and documentation.** `scripts/fixture-owners.tsv` gains the PDF
  beside the PNG, both owned by `cli_test`; README's fixture tree names it;
  `plan.md`'s deskew paragraph says what the PDF page adds, and its counts move
  to 1,383 tests and 148 in `cli_test`.

### 2026-12-01 — the full workspace suite after the shared decode

- **The run.** `./scripts/test.sh --full --no-fail-fast`: **98 targets, 1,382
  passed, 0 failed, 1 ignored** (`preview::tests::preview_cost`, a bench run by
  hand). The one-decode `skew_and_deskew`, the half-pixel box inverse, the
  narrowed skewed-scan test and the new PDF-page test all pass in it, and so do
  the photograph floors and the Docling schema and comparison suites.
- **The first attempt was not a code failure.** A bare `cargo test --workspace`
  stops at `docling_core_accepts_our_documents`, which refuses to report the
  corpus accepted when nothing can load docling-core: `DOCLING_PY` was unset.
  The gate runner names the machine's venv itself, so the rerun through it ran
  the oracle rather than skipping it; no test was weakened and no code changed.
- **Nothing to fix.** The refactor broke no other target: the deskew path's
  callers, the box mapping and the image and PDF fixtures agree with what the
  suite expects, with no baseline or golden updated.
- **Documented counts unchanged.** The suite total is still 1,383 as `plan.md`
  states (1,382 run plus the ignored bench), and `documentation_test` passes
  against the live list.

### 2026-12-01 — the PDF test's boxes, held to the image path's

- **Why.** Staying on the page does not show the placement mapping is right: a
  turn, an unskew or a scale a few percent out still lands every box inside a
  297.6 x 168 sheet. The PDF test now also reads `invoice_scan_skewed.png`
  with `--ocr-deskew` and holds each of the four lines to the box the image
  path gives for the same line.
- **The measurement.** Through the CLI, the four deskewed lines come back in
  both paths and agree **exactly** — 0.000 point in every corner — once each
  box is measured against its own page (the PNG declares 297.575 x 167.986, the
  PDF 297.6 x 168, a 0.025 point difference). The tolerance is therefore one
  pixel of the scan, 0.48 point at 150 dpi, which is the smallest step the two
  paths share and covers that rounding; it is not fitted to the measurement.
- **What it catches, measured.** A probe PDF whose picture is drawn 3 percent
  larger than the sheet (306.5 x 173.0 on a 297.6 x 168 page, every box still
  inside it) moves the four lines' corners by 3.5 to 4.8 points: about ten
  times the bound.
- **What it does not catch, and why it is stated.** The comparison is
  page-relative, so a page whose *size* is wrong outright cancels: a probe with
  the 620 x 350 pixel grid as the sheet measured 0.000 too. That failure is
  held by the page-size assertion beside it, not by this one, and the test's
  doc comment says so rather than implying the comparison covers it.
- **Checks.** The PDF and PNG skewed-scan `cli_test` cases pass; `cargo fmt
  --all --check` and clippy over `pdfextractor-cli`'s tests are clean. Counts
  are unchanged — the third CLI run adds no test.

### 2026-12-01 — review of the PDF-page test: the placement had to differ

- **The finding.** The fixture drew the scan over the whole page, so the
  picture's placement *was* the page rect: passing the page where the placement
  belongs was a numeric no-op, and the test's "scaled into the picture's
  placement" claim was unearned. The cross-path comparison was also flattered
  by it, the two paths' scaled boxes reducing to the same expression.
- **The fix.** `invoice_scan_skewed.pdf` is now a 330 x 190 point sheet with
  the 297.6 x 168 picture inset 12 points from the left and 5 from the bottom,
  leaving 20.4 at the right and 17 at the top, so all four margins differ.
  Measured through the CLI: page 330 x 190, the picture's box
  `[12, 17, 309.6, 185]`, every line read after the turn, and the image path's
  boxes mapped into that placement still agree to 2.8e-14 point.
- **A page-rect swap is caught, measured.** Scaling into the page instead of
  the picture moves the four lines by 0.9 to 16.0 points; the test's bound is
  0.5. Probed by patching the pipeline's placement argument to the page rect:
  the test failed with `left corner at 51.63, where the image path puts it at
  58.56`, and passed again once the line was restored.
- **The test is pinned to the placement it assumes.** It asserts the picture's
  four edges, so the rect the boxes are scaled into is checked rather than
  presumed, and it reads both fixtures through the file's `fixture()` helper
  and keeps one phrase list.
- **Documented, not hidden.** The picture covers 0.797 of the sheet, over the
  half the pipeline asks before treating a picture as the page, so the page
  still takes Tesseract's orientation reading (it answers `AsStored`) before
  OCR. A failure that is not a turn or a mapping can be that reading, and
  there is no flag to pin it; the test's comment says so.
- **Suite record, re-run on this commit.** `./scripts/test.sh --full
  --no-fail-fast` at `6200c41`: **98 targets, 1,382 passed, 0 failed, 1
  ignored** (`preview::tests::preview_cost`, a bench run by hand), exit 0, 47
  minutes. `cli_test` ran all 148 in 199 s. These are the same totals as the
  gate the earlier note records, which is the shape this change should have:
  the placement assertion and the cross-path bound went into the existing PDF
  test, not in as new cases. No baseline or golden was touched, so the gate is
  the same suite reading the changed fixture and test body.
- **The machine, not the code.** Load average sat between 6 and 18 through the
  run, so it took 47 minutes rather than the usual 30 to 45; the runner
  restarted partway and `cargo` carried on, leaving one continuous log and a
  single `EXIT:0`. Nothing in the output is a retry or a resumed target.

### 2026-12-01 — the box comparison made absolute, so a wrong picture shows

- **The gap.** The PDF-to-PNG comparison scaled the image path's boxes by the
  ratio of the two pages' sizes, so a mapping that is a scale applied to both
  sides cancels. Probed with a sheet whose page *and* picture are the 620 x 350
  pixel grid, one point per pixel (`target/box-agreement/grid_page.pdf`, made
  by `make_probe.py`): every corner came out **0.000 point** page-relative, and
  the page-size assertion beside it was the only thing between that file and a
  pass.
- **The variant.** The comparison now carries the image path's boxes across by
  the scan's declared resolution instead: 620 x 350 pixels at 150 dpi is 297.6
  x 168 points, so a pixel is 72/150 = 0.48 point inside the picture, wherever
  the picture's edges fall, plus the placement's origin. On the shipped file
  the picture's placement is exactly that nominal size (309.6 - 12 = 297.6),
  so the two mappings are the same expression there: agreement is still
  **2.8e-14 point** and the 0.48 point bound is unchanged.
- **The grid page is now caught, measured.** At the declared dpi the four
  lines miss by **99.3 to 152.9 points** (the left corner of `ACME SUPPLIES`
  at 97 where the scan puts it at 46.56), 200 to 300 times the bound. Run
  through the test itself: with the fixture swapped for the grid-page probe and
  only the page-size and picture-edge expectations moved to the probe's own
  numbers, the test fails in the box assertion —
  `the PDF puts "ACME SUPPLIES"'s left corner at 97, where the image path puts
  it at 46.56000000000001` — where the page-relative mapping agreed to 0.000.
  The fixture and the test file were restored from byte copies afterwards; the
  PDF's SHA-256 is still `496e6107…`.
- **A correction to the note above.** The placement-relative comparison could
  not see a wrongly *sized* picture either: a sheet with the fixture's page and
  inset but the picture drawn 3 percent large, 306.5 x 173.0
  (`scale103_new.pdf`), also came out **0.000** page-relative. At the declared
  dpi it misses by **4.2 points**, about nine times the bound. So "a scale a
  few percent out shows here", as the test comment said, was true only before
  the comparison moved into the placement; the comment and `plan.md` now say
  what each probe actually measures.
- **What the absolute reading assumes.** That this fixture's picture is its
  pixels at the dpi it declares, which is what `make_skewed_scan_pdf.py`
  writes: a scan placed at another size is a mapping the PNG alone cannot
  judge. The test says so, and the picture's own edges stay asserted beside the
  comparison rather than being presumed by it.
- **Checks.** `cargo fmt --all --check` clean; `cli_test`'s PDF case passes
  (1 passed, 147 filtered); `documentation_test` passes; the grid-page probe
  fails as above. The full gate predates this change and no test was added, so
  its counts (98 targets, 1,382 passed) still hold.


### 2026-12-01 — whole-project review, and the EPUB reader

- **Review, run rather than read.** `cargo fmt --all --check` clean; `cargo
  clippy --workspace --all-targets --locked -- -D warnings` clean; the compare
  gate over `test-data/real` (`--ocr never --parallel 4 --compare
  test-data/golden/docling`) **exit 0**, every held document at or above the
  whole ratchet (`tracemonkey.pdf` 99.1%, every other one 100.0%); smoke
  conversions of a PDF, a DOCX, a PPTX, an XLSX and a scan through
  `--to json/md/html/chunks`; `--page-range 99` on a three-page file refused
  with exit 1, the count, and no file written. No `TODO`, `FIXME`, `todo!()` or
  `unimplemented!()` in `crates/`.
- **What the review found.** The lanes left are e-mail (`.eml`), PDF table
  cells and spans (the layout's `Table` is `Vec<Vec<String>>` — no cell box, no
  span, no header flag, where the Office grids carry all three), PDF formula
  regions, `.doc` formatting without LibreOffice, and the platform/release
  checks (macOS unverified; Windows last run 2026-11-19). Flow formats publishing
  no pages is Docling parity, not a defect, and the OCR-from-the-ground-up ask in
  `requirements.md` is an owner decision, not a finishing pass. `plan.md` now
  carries the ordered finish list beside these findings, and `Blocked` no longer
  claims `main` is `origin/main` plus one commit.
- **EPUB, landed.** `crates/epub-parser` reads `META-INF/container.xml` for the
  package document, the OPF's manifest for every part's name and media type, and
  its spine for the reading order — not a directory listing and not a name sort.
  Each spine document is XHTML and goes to the HTML reader, so headings,
  paragraphs, lists and tables are that reader's blocks. A picture a chapter
  names is resolved against the chapter's own directory, looked up in the
  manifest and read from the package under its budget, then written into the
  chapter as the `data:` URI the flow readers already carry; the pipeline turns
  those into the same picture item and file any other format produces. A
  reference that climbs above the package root, a remote URL or an existing
  `data:` URI is left as written and becomes no picture. The OPF's `dc:title` is
  the document's title only when no chapter states one.
- **The new crate reuses the shared gates.** ZIP entry count, declared and
  actual expansion, ratio and XML depth come from `limits::Package` — the same
  gate a DOCX or an ODF package passes — and the flow budget is charged on the
  running total of the book's flow units (`text-parser`'s `flow_units`, now
  public): a chapter is priced as it is read, and a table costs its cells rather
  than its one block, so a book of many small tables is bounded by what it
  holds. The `.xhtml` parts are not XML-walked,
  because real chapters carry a `<!DOCTYPE html>` the OOXML/ODF gate refuses by
  design; the HTML reader bounds them instead.
- **The fixture.** `test-data/book.epub` (1,949 bytes) is written by
  `test-data/make_book_epub.py`: a container, an OPF with the title, a nav part
  outside the spine, two chapters (one carrying a DOCTYPE) and a 4 x 4 PNG. It
  has **no Docling reference** — Docling has no EPUB backend — so the CLI test is
  the pin, and the 58 references and the corpus ratchet are untouched.
- **Checks.** `epub-parser` 7 unit tests green, including a three-chapter book
  whose tables hold twelve cells against a six-unit budget and is refused at
  eight; `an_epub_book_is_read_in_its_spine_order`
  green (spine order, title/paragraph labels, exactly one picture whose bytes are
  the PNG); `pdfextractor-formats` 24 tests green with EPUB detection under a
  `.wps` name; `tracked_fixtures_test` green; `documentation_test` green with the
  suite at 1,391 and `cli_test` at 149. The full workspace suite was not re-run;
  the compare gate was run before this round's code and cannot see an EPUB (no
  corpus document is one).

### 2026-12-01 — the e-mail reader (`.eml`)

- **The gap and the shape.** R2's evidence was that `.eml` had no reader and no
  accepted extension, so a message was read as plain text. `crates/eml-parser`
  now reads one: the RFC 5322 header block (unfolded, its RFC 2047 encoded words
  decoded, so a subject written `=?UTF-8?B?…?=` is the title the writer meant),
  and the MIME tree beneath it — `multipart/alternative` read once from the
  richest alternative it offers (HTML over plain), `multipart/mixed` and its kin
  walked part by part, base64 and quoted-printable transfer encodings undone,
  and every picture part — an attachment or an inline picture — carried as the
  `data:` URI the flow readers already read. The subject is the document's
  `title`; a non-picture attachment is left unread, because the model has
  nowhere to put its bytes.
- **Budget and bounds.** The body reader prices its own blocks; the subject and
  the pictures are blocks of the same document, so the whole is charged to
  `max_flow_blocks` through the public `flow_units`. Nesting is bounded at 16
  levels and 256 parts, so a hostile tree is refused by name rather than walked.
- **Wiring.** `Format::Eml` (named by its extension: the bytes are prose, so the
  name is the only thing that says message), the pipeline's `convert_eml`
  through the shared `document_from_blocks`, the CLI's `.eml` extension, its
  `E-mail` family under `--help` and `--list-input-formats`, the refusal
  sentence in `bytes_say_what_it_is` — plus the limits-matrix row and the
  fixture sweep, which read the new fixture at the defaults.
- **The fixture.** `test-data/message.eml` (1,166 bytes) is written by
  `test-data/make_email_eml.py`: a folded subject as an encoded word, a
  `multipart/alternative` whose HTML part is quoted-printable (`=2C` and a soft
  line break) and whose plain part must not be read, and two PNG attachments (a
  red chart and a blue logo) as base64. A message has no Docling reference, so
  the CLI test is the pin and the 58 references and the corpus ratchet are
  untouched.
- **Checks.** `eml-parser` 7 unit tests green (encoded-word subject,
  alternative read once, attachment bytes carried, quoted-printable, folded
  headers and boundary, no body refused, flow budget refused with the title
  charged); `an_email_is_read_from_its_headers_and_parts` green (mimetype
  `message/rfc822`, no pages, the subject title, both paragraphs, two pictures
  written under `message_images/` with their own PNG bytes and distinct);
  `pdfextractor-formats` 25 green (`.eml` named, the same text under another
  name left text); `limits_matrix_test` 3 green with the new row and
  `message.eml` in the fixture sweep; `cargo clippy --workspace --all-targets
  -- -D warnings` clean; `cargo fmt --all --check` clean. The full workspace
  suite was not re-run then; the note below records the run that closed it.

### 2026-12-01 — the full workspace suite at the deskew-box commit

- **The run.** `./scripts/test.sh --full --no-fail-fast` at `081b764` ("Compare
  the deskew boxes at the scan's dpi, so a wrong picture shows"), with the EPUB
  and e-mail work staged in the tree but not committed: **102 targets — 76 test
  binaries and 26 doc-test targets — 1,399 passed, 0 failed, 1 ignored**, exit
  0, 56 minutes. The ignored one is `preview::tests::preview_cost`, a bench run
  by hand. `cli_test` ran all 150 in 160 s; the OCR quality suite and the
  page-range suite are in the run, and the Docling schema and comparison suites
  took the machine's venv
  (`DOCLING_PY=/home/bob/.venvs/pdfextractor-docling/bin/python`).
- **What it closes.** The suite record this replaces was measured at `6200c41`
  (98 targets, 1,382 passed, 1 ignored), before the EPUB reader, the e-mail
  reader and the absolute-box deskew comparison existed. This run carries all
  three: the new crates' unit tests, the two end-to-end tests, and every target
  the old record held. No test was added to the tree for the run itself, so the
  totals are the suite's, not a subset's.
- **Counts.** 1,399 passed plus the 1 ignored is the 1,400 tests `plan.md`
  states, and `cli_test` is the 150 it states; `documentation_test` passes
  against the live list. Nothing was skipped, weakened or re-baselined to reach
  exit 0, and no baseline or golden was touched.
- **The self-skip.** `works_documents_are_read_through_libreoffice` printed its
  own "SKIPPED: the Works bridge test — PDFE_WORKS_SAMPLES is not set" line and
  still reports `ok`, as in the earlier records: no Works sample is on this
  machine, so that one test asserted nothing. It is neither the ignored test nor
  a failure.

### 2026-12-01 — F2 measured: the ruled-table fixture and the corpus baseline

- **The fixture, before any layout change.** `test-data/table_grid.pdf` (1,963
  bytes) is written by `test-data/make_table_grid_pdf.py`, which draws the rules
  as filled rectangles at exact coordinates: two ruled tables on one page.
  Table 1 has a header row, a heavier rule under it (1.5 pt against 0.5 pt), and
  one data row whose last cell is merged across the last two columns — the
  vertical rule at `x = 372` is drawn for the header and the first row and for
  the last row, and missing across the merged band, which is how a ruled table
  states a merge. Table 2 is a plain 3 x 3 grid, so the case that already works
  is pinned beside the case that does not.
- **What it measures today.** Table 1 is read as a **2 x 3** table (header and
  first data row) and the rest of it falls out as five loose paragraphs —
  `Delivery`, `Tax`, `-`, `Included`, `0.50` — because a row whose cells do not
  line up with the first row ends the table (`continues_table` compares cell
  lefts, and the merged row has two cells, not three). Table 2 is read whole:
  3 x 3, every cell a single slot, the first row marked a column header. Across
  both tables every `row_span` and `col_span` is 1: there is no cell box to
  carry a merge, because `Element::Table` hands the pipeline
  `Vec<Vec<String>>`.
- **Why the merge cannot be seen.** The PDF reader keeps only *horizontal*
  rules: `PageContent.rules` selects painted paths that are wide and thin (a
  page's separator above a footnote), so a vertical rule — thin and tall — is
  dropped as neither a rule nor a figure. Layout therefore never learns where a
  column boundary is, let alone where one is missing.
- **The corpus baseline, measured.** The nine corpus PDFs read with `--ocr
  never` give **45 tables and 400 cells, none spanning** (`arxiv_attention` 12
  tables/74 cells, `irs_f1040` 10/94, `math_batchnorm` 7/112, `math_gan` 1/9,
  `math_layernorm` 6/53, `math_seq2seq` 2/16, `tracemonkey` 7/42, `basicapi` and
  `dummy` none). Those are the numbers a grid change must keep or raise without
  an accepted `compare-baseline.json` delta.
- **The pin.** `the_ruled_table_fixture_is_pinned_to_the_flat_reading` runs the
  CLI on the fixture and asserts the measurement cell for cell: the two tables,
  their rows and words, the five paragraphs the merged table lost, and that no
  cell spans. Its comment says what the grid work must turn it into — one 4 x 3
  grid with `Delivery` across the last two columns and its header row marked —
  so the next phase replaces the assertion rather than loosening it.
- **No layout change was made.** This round is the measurement the plan asks for
  first; `Element::Table`, the table detection and the pipeline's
  `add_table_item` are untouched.
- **Checks.** The new test green; `cargo fmt --all --check` clean;
  `documentation_test` green with the suite at 1,401 and `cli_test` at 151. The
  full workspace suite and the compare gate were not re-run: no reader or
  layout code changed in this round.

## 2026-12-02 — F2 landed: PDF tables on the grid their rules draw

- **The reader keeps the other rule.** `PageContent.vertical_rules` is the
  thin-tall counterpart of `rules`: painted paths at most `RULE_MAX_THICKNESS`
  (3 pt) wide and at least `VERTICAL_RULE_MIN_HEIGHT` (12 pt) tall, as
  `[l, t, r, b]` top-left. It is built from the same `drawn` paths after the
  form XObjects are walked in, so a table a producer draws in a form is seen
  too. `ExtractedPage.vertical_rules` carries it to layout; the horizontal
  `rules` list is untouched.
- **Layout reads them a row at a time.** `ruled_columns` collects the vertical
  rules that cross a row's own band; `cells_fit` requires one cell per slot and
  every cell inside its slot; `continues_ruled` lets a row continue a table
  when its own boundaries are a subset of the table's, which is how a merged
  row — fewer boundaries, fewer wider cells — no longer ends the table.
  `ruled_table_grid` unions the rows' boundaries into the table's columns,
  gives each cell its `start_col` and `col_span` (`end - start`), and returns
  `None` when any row's rules disagree with its text, so the flat reading is
  the fallback and costs nothing. `header_row` marks the row whose box stands
  within 0.8 em above a rule at least 1.2 pt thick that runs under at least
  half the table; with no such rule the first row is the header, as before.
  `Element::Table` now carries `grid: Option<TableGrid>` (`TableGrid` /
  `TableCell`) beside its flat `rows`, and `analyze_page` /
  `analyze_page_with_headings` take the page's vertical rules beside its
  horizontal ones.
- **The pipeline emits the grid.** `DocumentBuilder::add_table_grid_item` is the
  page-geometry form of `add_table_grid` (provenance from the page rectangle,
  body layer), and the PDF path calls it when layout resolved a grid. `row_span`
  stays 1 — a row merge would need the same missing-line evidence in a
  horizontal rule, which the fixture and corpus do not draw — and `row_header`
  keeps the flat reading's first-column meaning, so an unmerged ruled table's
  model is the same as before. A table with no grid takes `add_table_item`
  exactly as before; the OCR path passes no vertical rules.
- **The fixture now reads as a grid.** Table 1 is one **4 x 3** table whose
  `Included` cell starts at column 1 and spans 2, with the header row marked by
  the 1.5 pt rule; Table 2 is still 3 x 3 with every span 1. The pin that held
  the flat reading is replaced by
  `the_ruled_table_fixture_reads_as_the_grid_its_rules_draw`, and a layout unit
  test (`a_missing_column_boundary_merges_the_cells_it_separates`) pins the same
  geometry without the CLI.
- **The corpus did not move.** The nine corpus PDFs, `--ocr never`, read
  **45 tables and 400 cells, none spanning** — per document: `arxiv_attention`
  12/74, `irs_f1040` 10/94, `math_batchnorm` 7/112, `math_gan` 1/9,
  `math_layernorm` 6/53, `math_seq2seq` 2/16, `tracemonkey` 7/42, `basicapi` and
  `dummy` none — identical to the baseline, so no `compare-baseline.json` delta
  was needed or made.
- **Checks.** `layout` 50/50 (one new); `real_corpus_test` 6/6 over the corpus
  pages (315 s); the `pdf-parser` crate green; `compare_mode_test` 17/17;
  `docling_golden_test` 43/43 with `DOCLING_PY` set — without it the only
  failure is that test's own "DOCLING_PY is unset" guard, as recorded before;
  `cargo clippy --workspace --all-targets -D warnings` clean; `cargo fmt --all
  --check` clean; `documentation_test` 4/4 with the suite at 1,402. The full
  workspace suite was not run this round (≈56 min); it is the final gate before
  a release, and this change has been through the corpus, schema and comparison
  gates that hold it.

## 2026-12-02 — project review, the finish plan, and F3 measured

- **The review.** `plan.md`, `requirements.md`, the README's format table and
  fixture tree, the crate list and the corpus/golden references were read and
  measured against each other, and the whole workspace suite was run over the
  current tree rather than trusted from an earlier one. The findings and the
  ordered finish plan are in `plan.md`, *Project review — 2026-12-02*.
- **The health gate.** `./scripts/test.sh --full --no-fail-fast` over the current
  tree: **102 targets, 1,401 passed, 0 failed, 1 ignored**, exit 0. The ignored
  test is the `preview_cost` bench, run by hand. The Works bridge test prints
  `SKIPPED` — `PDFE_WORKS_SAMPLES` is not set — and counts as passed; the
  docling-core oracle ran (the script found
  `~/.venvs/pdfextractor-docling/bin/python`), so the compare gate is included.
  `documentation_test` green at 1,402 before this round's new test, 1,403 after.
- **What the review found.** The remaining capability work is F3 (PDF equations:
  Docling's nine PDF references hold **94 formula items**, all with empty text,
  and ours holds **0**; 8, 21, 18, 42 and 18 of our blocks overlap those boxes
  but are paragraphs and headings — the equations are merged with the prose
  beside them) and F4 (the legacy `.doc` fallback reads container, Fib and piece
  table but no `PAPX`/`CHPX`, so headings, list markers, grids and pictures are
  lost without LibreOffice). The rest is process or the owner: three rounds are
  staged on `081b764` uncommitted, Windows was last run on 2026-11-19, macOS
  never, and `requirements.md`'s OCR-from-scratch, GPU and service-mode asks are
  still the owner's decisions. The README's fixture tree was missing
  `book.epub`, `message.eml` and `table_grid.pdf`; it now lists those and the new
  equation fixture.
- **F3 phase 1, measured.** `test-data/equation_region.pdf`
  (`make_equation_region_pdf.py`, 1,090 bytes, deterministic) sets three display
  equations between four prose lines: one centred 12 pt equation high on the
  first page, two more at 12 pt between prose lines. Read today, the first is
  the document's **title** (largest thing in the upper third and first on page
  1), the other two are **section headers** (the size step from 10 pt prose is
  the only structure layout has), and `formulas` is absent from the output. That
  is the reading the pin holds —
  `the_display_equation_fixture_is_pinned_to_the_flat_reading` — and the
  assertion F3's region work replaces with three `formula` items and no title or
  heading among them.
- **Checks.** The new pin green; `documentation_test` green with the suite at
  1,403 and `cli_test` at 152; `tracked_fixtures_test` green after the fixture
  and its owner row were added; `cargo fmt --all --check` and
  `cargo clippy -p pdfextractor-cli --all-targets -D warnings` clean.
- **The full suite, after F2 and C2.** `./scripts/test.sh --full --no-fail-fast`
  over this tree (`081b764` plus the staged rounds): **102 targets, 1,402
  passed, 0 failed, 1 ignored**, exit 0. The ignored test is the `preview_cost`
  bench, run by hand; the Works bridge test prints `SKIPPED`
  (`PDFE_WORKS_SAMPLES` is unset) and counts as passed;
  `docling_core_accepts_our_documents` ran with the venv's Python, so the
  compare gate is inside this run; `cli_test` holds its 152 tests. This is the
  current record — the 1,401-passed run earlier in this file predates the
  equation fixture and its pin.

## 2026-12-02 — F3 landed: a display equation is a formula

- **The rule is the line's shape, not its size.** `is_formula_line`
  (`crates/layout/src/lib.rs`) accepts a trimmed line of at most 90 characters
  that ends in no sentence mark, names an operation (an `=`, one of
  `∑∫√∂∇≤≥→∏±`, or an arrow for an assignment such as `w <- w - a * dL/dw`), and
  holds no word of four letters or more outside a short list of function names
  (`softmax`, `tanh`, `log`, `max`, `attention`, …). Twenty prose words —
  `the`, `and`, `for`, `do`, `if`, `each`, … — reject a line outright, which is
  what keeps an algorithm's `2: for k = 1 : : : K do` from being an equation.
  A producer's mis-decoded glyphs (`<`, `>`, `?`, `$`, `%`, `&`, brackets,
  backslashes) also reject it, so a garbled run is never promoted on the `=` it
  happens to carry; arrows are the one exception.
- **Layout labels it before it can be a title.** The formula test runs before
  the page-header, title and heading tests, so the largest thing in a page's
  upper third can no longer become the document's title by being an equation,
  and `title_taken` is never set by one. A formula line also always starts a
  group of its own, so the prose on either side stays two paragraphs.
- **The fixture.** `test-data/equation_region.pdf` now reads **three `formula`
  items** — `L(w) = (y - wx)^2`, `w = (x y) / (x^2)`, `w <- w - a * dL/dw` —
  between its four paragraphs, with no title and no section header. The pin
  that held the flat reading is replaced by
  `the_display_equation_fixture_reads_its_equations_as_formulas`; four layout
  unit tests hold the rule (`a_display_equation_is_a_formula_not_a_title`,
  `a_sentence_with_an_equals_sign_is_not_a_formula`,
  `an_algorithm_step_with_an_equals_sign_is_not_a_formula`,
  `a_display_equation_is_its_own_item_between_two_paragraphs`) and a fifth the
  fixture's three lines through `is_formula_line` itself.
- **The corpus.** Nine PDFs, `--ocr never`: **15 formulas** — arxiv 2, gan 2,
  layernorm 7, seq2seq 4 — every one inside a Docling formula box (15/15), and
  none on `tracemonkey`, `irs_f1040`, `basicapi` or `dummy`. The references
  mark 94 formula regions and write no text in any of them.
- **The baseline delta, accepted deliberately.** The panel does not pair an
  equation with a paragraph, so a formula pairs with the reference's formula
  item in the same place as a **notation** row or stands alone. Notation rows
  rose from 0 to 2 (arxiv), 1 (batchnorm), 4 (gan), 25 (layernorm) and 11
  (seq2seq); `theirsOnly` fell on all five (28→26, 69→68, 13→9, 54→30, 36→23),
  and `oursOnly` rose where the reference marked a region and wrote no item
  (arxiv −1, gan +1, layernorm +6, seq2seq +7). Agreement fell only by the
  characters that left the compared pool with the label — 0.9937→0.9929 on
  arxiv, 0.99935→0.99929 on batchnorm, 0.99933→0.99923 on seq2seq, unchanged on
  gan and layernorm. The argument is in `compare-baseline.json`'s `note`; a
  place-aware pairing of two equations was tried and reverted, because it made
  layernorm and seq2seq slightly worse than this.
- **What is still open.** An equation that shares its visual line with prose is
  still prose (`math_batchnorm` p.1's `1 Introduction ℓ / F2(F1(u; Θ1); Θ2)` is
  one heading). The corpus formula item is a standalone display line; the
  within-line split is recorded as the residual in `plan.md`'s A1 row.
- **Checks.** `layout` 55/55 (five new); the pinned fixture test green;
  `corpus_report_test` 11/11 over the corpus; `docling_golden_test` 43/43 with
  `DOCLING_PY` set; `documentation_test` 4/4 with the suite at 1,408 and
  `cli_test` at 152; `cargo clippy --workspace --all-targets -- -D warnings`
  and `cargo fmt --all --check` clean. The full workspace suite was not re-run
  this round (≈1 h); it is the gate before the release cycle.

## 2026-12-02 — F3 phase 2 landed: the equation is split off its line

- **The split rule.** `split_display_equation` walks a logical line's whitespace
  boundaries and cuts at the first point where the rest of the line is a display
  equation and the prose before it has stopped: the prefix ends in a letter (not
  a semicolon or an operator), holds nothing only code writes (`< > { } [ ] \\
  $ % & ;`), and its last word is not one a sentence uses to lead into a formula
  (`is`, `of`, `the`, `with`, …). The suffix must be `is_formula_line`, or a
  displayed expression that names a function call (`ℓ / F2(F1(u; Θ1); Θ2)`),
  and must carry notation a sentence would not — a digit, a TeX operator, a
  function call or an arrow — so `x = y` at the end of prose is not enough. A
  line that is already one formula is never split, which is what keeps
  `L(w) = (y - wx)^2` one item; `for (int i = 0; i < 100; k += i)` is rejected
  by the prefix rule and stays code.
- **The line becomes two.** The halves are pushed as two logical lines with the
  cut placed by character share, so the existing grouping breaks the paragraph
  at the equation exactly as it breaks at a formula line: the heading keeps its
  words and its label and the equation is one `formula` item. The shape checks
  that `is_formula_line` used are now `formula_shaped` (length, sentence end,
  mis-decoded glyphs, word rules), and the short function words (`to`, `of`,
  `in`, `on`, `at`, `by`, `or`, `is`, `be`, `we`, `it`) reject a line that is
  prose — `≥to10000 ˙ 2≥. We` and `p( y j x ) . In` no longer qualify.
- **What the corpus reads now.** `math_batchnorm` p.1: section header
  `1 Introduction`, formula `ℓ / F2(F1(u; Θ1); Θ2)`; p.3: section header
  `3 Normalization via Mini-Batch`, formula `BN γ,β : x1:::m → y1:::m`. The nine
  PDFs read **76 formulas** — arxiv 3, batchnorm 12, gan 8, layernorm 30,
  seq2seq 23 — up from 15, and the four prose-only PDFs still read none.
  `docling_golden_test` holds those numbers per document in `FORMULA_COUNTS`, so
  a later change that moves one has to say so; the fixture's three formulas and
  its pin are unchanged.
- **The ratchet delta, accepted deliberately.** Notation rows rose (batchnorm
  1→8, gan 4→6, seq2seq 11→14) and `theirsOnly` fell on four documents
  (68→59, 9→7, 30→32, 23→19); `oursOnly` rose where the reference marked a
  region and wrote no item for the equation piece. Agreement fell only by
  characters that became notation — arxiv 0.9929→0.9927, batchnorm
  0.9993→0.9983 — and layernorm's notation count fell 25→22 because one
  equation painted in several vertical pieces now pairs as several rows rather
  than one. The argument is in `compare-baseline.json`'s `note`.
- **Limits, stated.** The split does not rejoin one equation's vertical pieces
  (`√`, `i=1`, an arrow alone are items of their own), and inline math inside a
  sentence stays in its sentence; both are consequences of reading the page's
  lines, not of the label.
- **Checks.** `layout` 57/57 (two new: the heading split and the sentence that
  leads into a formula); the pinned equation fixture unchanged and green;
  `corpus_report_test` 11/11 over the corpus; `docling_golden_test` 43/43 with
  `DOCLING_PY` set, including the new per-document formula count;
  `documentation_test` 4/4 with the suite at 1,410 and `cli_test` at 152;
  `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo fmt --all --check` clean. The full workspace suite was not re-run this
  round (≈1 h); it is the gate before the release cycle.

### 2026-12-02 — F4: the legacy `.doc` fallback reads structure, not only words

- **Measured first.** With `PATH=/nonexistent` (the bridge cannot find
  `soffice`), `legacy_brief.doc` read 11 paragraphs and no table: `Quarterly
  Brief` and `Summary` were body text, the list items kept no marker, and the
  table was flattened to `Region\tRevenue\t\tNorth / South\t42\t7\t…`.
- **What the binary holds.** The Fib's `fcPlcfbtePapx` (pair 13) names the FKP
  pages: each holds `crun`, the run's file-offset boundaries, and a byte offset
  to the run's PAPX (`bOffset*2`, a first byte of zero meaning the real length
  is the next byte, doubled). A PAPX is a style index (`istd`) and a grpprl;
  the grpprl's sprms carry `fInTable` (`0x2416`), `fTtp` (`0x2417`) and, on the
  mark that ends a row, `TDefTable` (`0xD608`): `itcMac`, `itcMac+1` boundary
  twips and one 20-byte cell block each (flags at +0 — bit 5 continues a
  vertical merge, bit 6 starts one — width at +2).
- **The stylesheet.** `fcStshf` (pair 1) holds `STSHI` and `cstd` `STD`
  records; a zero length is an empty slot, otherwise the base record, then the
  style's name in UTF-16. `Normal`, `Heading 1`–`9`, `Title` are the names that
  matter: `Title` and `Heading N` become `section_header` (the depth kept as
  `level`), everything else stays `paragraph`.
- **The grid.** Cell widths are the ratio of a cell's boundaries to the row's
  narrowest cell, so row 1's `Revenue` (5760 twips against `Region`'s 2880)
  spans two columns and row 2's three cells line up under them. A cell mark
  whose paragraph is in the table pushes the cell's text (paragraphs inside one
  cell joined with a space), the row-end mark flushes the row with its grid, and
  a vertical-merge continuation grows the cell above instead of writing a new
  one. The pipeline emits `GridTable` with row 0 as the header row, exactly as
  the DOCX reader maps the same markup.
- **The fallback reading now.** With `PATH=/nonexistent`: 10 texts, 1 table,
  1 picture placeholder — `Quarterly Brief` and `Summary` as `section_header`,
  the table 3 x 3 with `Revenue` `col_span` 2 and `North South` `row_span` 2 at
  (1,0), and no cell at (2,0). List items remain paragraphs and the hyperlink's
  text is flat, because `CHPX` is not read; the picture stays a placeholder.
- **Limits, stated.** Run (character) properties are not decoded, so a list
  style's marker and hyperlink styling still need the bridge; OfficeArt pixels
  are still not extracted. The bridge test is unchanged.
- **Checks.** `doc-parser` 14 unit tests (three new: style names, row layout
  and merge assembly, and sprm framing of `fInTable`/`fTtp`/`TDefTable`) and
  its integration tests green; `cli_test` 153/153 including the new fallback
  test (3/3 filtered `a_legacy_doc`) and the unchanged LibreOffice bridge;
  `documentation_test` 4/4 with the suite at 1,415 and `cli_test` at 153;
  `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo fmt --all --check` clean. The full workspace suite was not re-run this
  round (≈1 h); it is the gate before the release cycle.

### 2026-12-02 — F3 scoped: the split is for headings, the pieces rejoin

- **What the split got wrong.** It shipped 76 formulas, 23 of them pieces the
  page painted on its own line beside an equation: `√`, `i=1`, `= 0`, `−→`,
  `∫ ∫`, `∏T`. A piece is not an equation, and labelling it as one inflated the
  count and the ratchet.
- **The piece rule, kept.** `carries_equation` now gates the label — a named
  call or a relation (`=`, `≤`, `≥`, `→`, `←`) with at least three
  alphanumerics — and `rejoin_equation_pieces` folds a radical above or a sum's
  limits below into the equation it touches, only when the gap and the
  horizontal overlap say so. That took the corpus from 76 formulas to **53**,
  and the pieces stopped being items.
- **Then the split itself was questioned.** Three policies were measured over
  the same corpus: the full split read **53** formulas (41 notation rows, 473
  `oursOnly`, 155 `theirsOnly`), headings only **40** (35, 463, 164), and no
  split at all **38** (33, 463, 165). The full split mostly moved rows from the
  reference's side to ours (+10 `oursOnly`, −9 `theirsOnly`) and cost 0.1% of
  agreement on `math_batchnorm`, so it was buying relabelling, not reading. It
  still produced fragments (`γ,β(xi)g`, `Tx × Ty`, `3 3= 1 56 56 192 1 64 192`),
  because a column-set equation and a table row look the same to a prose-suffix
  test.
- **Narrowed.** `heading_prefix` now limits the split to a numbered heading that
  carries its display (`1 Introduction ℓ / F2(F1(u; Θ1); Θ2)`,
  `BN γ,β : x1:::m → y1:::m`). A sentence that reaches an equation stays one
  paragraph, pinned by
  `a_paragraph_that_ends_in_an_equation_is_not_split`. The nine PDFs read **40**
  formulas: `arxiv_attention` 2, `math_batchnorm` 3, `math_gan` 2,
  `math_layernorm` 23, `math_seq2seq` 10, none on the four prose-only documents.
  `math_layernorm` pairs 21 notation rows for its 23 items.
- **Ratchet, against the split acceptance.** `arxiv_attention` agreement 0.9927
  → 0.9929 and `oursOnly` 119 → 117; `math_batchnorm` notation 8 → 3,
  `oursOnly` 94 → 86, agreement 0.9983 → 0.9992; `math_gan` notation 6 → 2,
  `oursOnly` 93 → 89; `math_layernorm` `oursOnly` 88 → 70; `math_seq2seq`
  notation 14 → 7, `oursOnly` 109 → 101. `theirsOnly` rises on four documents
  (61 → 67 on batchnorm, 27 → 28 on seq2seq, 10 → 11 on gan, 31 → 32 on
  layernorm): a piece that stops being a formula returns its characters to
  prose, and the reference marked those places as boxes with no text, so neither
  side can pair them. No document lost a word; the argument is in
  `compare-baseline.json`'s `note`.
- **A zero-area box, found on the way.** `math_seq2seq.pdf` page 12 sets
  `Tx × Ty` past the right margin; clamping it inside the page put both edges on
  the edge, so the item had no area. A text box is now clamped and then widened a
  hair inward when either dimension collapsed, and
  `a_text_run_with_no_advance_still_has_a_box` pins it.
- **Checks.** `layout` lib 62/62 (the new paragraph pin included);
  `real_corpus_test` 6/6; `cli_test` 153/153; `docling_golden_test` 43/43 with
  `DOCLING_PY` set, including the per-document counts; `corpus_report_test` 11/11
  with the baseline regenerated and again unchanged; `documentation_test` 4/4
  with the suite at 1,420 and `cli_test` at 153;
  `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo fmt --all --check` clean. The full workspace suite was not re-run this
  round (≈1 h).

## 2026-12-02 — second review: README drift fixed, and the full gate

- **What was reviewed.** `plan.md`'s gap table and cycles, `requirements.md` (the
  original brief), the README's format table and limitations, the crate list, and
  the tree at `866244a`. No in-scope code gap is left: A1 (F3) and A2 (F4) are
  closed as stated, A3 is now only "nothing pushed", and the rest is A4 (the
  owner's Windows/macOS release rehearsal), A5 (the brief's OCR-from-scratch, GPU
  and service-mode asks, which the plan records as the owner's decision) or the
  deferred list.
- **Drift found and fixed.** The README's `.doc` row and its limitations entry
  still said the built-in reader needs `PAPX`/`CHPX` and reads no headings, with
  tables flattening to tabs. C4 landed the paragraph properties, so the fallback
  reads `Title`/`Heading N` styles and table grids with their spans; the rows now
  say that, and keep list markers, run formatting and picture pixels as the
  bridge's work. `plan.md`'s A3 and A6 rows are updated to the committed F3 cycle
  and this review.
- **The full local gate.** `scripts/test.sh --full` over `866244a`: **102 targets,
  1,419 passed, 0 failed, 1 ignored** (the `preview_cost` bench), exit 0. The
  Docling oracle ran against `~/.venvs/pdfextractor-docling/bin/python`, so
  `docling_golden_test`, the corpus compare (`the_whole_corpus_compared_worst_first`)
  and `documentation_test` at 1,420 are all inside that pass. This is the first
  full run since C0's 1,401: the 19 further tests are C3–C7's.
- **No code changed.** The two README rows, `plan.md` and this entry are the
  review's diff; nothing is pushed.

## 2026-12-02 — A5 decision notes: the three asks priced

- **What was written.** `docs/a5-decision-notes.md`, pointed at from A5 — the cost and the
  change for a ground-up OCR, a GPU path when one is detected, and a service mode, against
  the Tesseract-through-`leptess` design, with what each would remove as well as cost, and
  what would falsify each recommendation.
- **What it measured.** The borrowed part is `recognize()` — set the image, supply a dpi,
  get text and TSV — about thirty lines of a 740-line crate; the orientation detector,
  datapath, preprocessing (469 lines) and every mapping into page space are ours. Tesseract's
  own pages give the GPU answer: 4.0's OpenCL worked only for the legacy engine and "does not
  improve the performance", 5.4.0 (June 2024) deleted it (+60/−3,900, PR #4220), and the CUDA
  request was closed unplanned because GPU helps training rather than recognition (issue
  #4129). From the tree: one page recognises in 458–476 ms at 150 dpi, four threads give
  1.76–2.18×, `--parallel` already spans to 256 workers, and a service mode would add the
  workspace's first async runtime (no tokio/axum/hyper in any manifest).
- **What it corrected.** Service mode is not a line in `requirements.md`; it is the old
  plan's parity row against `docling-serve`, recorded there as deliberately out of scope. The
  brief asks two things — the recogniser and the GPU — and A5's row now says so.
- **Recommendations.** Keep Tesseract (the reuse boundary already names `leptess`; a
  replacement would land behind the existing four-method seam, not in this plan); drop GPU as
  stated (no path on the current engine, no hardware here to measure one); defer service mode
  (or the loopback `serve` after A4, without an async runtime). Nothing here changes the
  finishing plan. The doc test is the only gate the change touches.

## 2026-12-02 — A4 release-rehearsal checklist

- **What was written.** `docs/a4-release-rehearsal.md`, pointed at from A4: the Windows suite
  command, the Docling-oracle choice, the corpus ratchet and the two lint gates; the vcpkg
  build the suite cannot cover (the suite is `--no-default-features`, the shipped zip links
  Tesseract); the macOS route in three forms — a local suite (the only macOS test that would
  ever run, since both `test.yml` jobs are Linux), a `workflow_dispatch` build that publishes
  nothing, and the `v*` tag — with the pre-flight version check, what green means per job,
  artifact verification (`otool -L`, checksums, a tessdata-backed OCR smoke) and a failure
  table per platform.
- **What it is grounded in.** `scripts/test.sh` has no `--no-default-features` path, so the
  Windows run is cargo directly (the command WS2 used); `release.yml` runs no tests at all, so
  a green tag is a packaging result; Tesseract on Windows comes from
  `vcpkg install tesseract:x64-windows` with `VCPKGRS_DYNAMIC=1` and the DLLs beside the exe;
  `eng.traineddata` is the workflow's pinned commit and hash; the tag must equal `Cargo.toml`
  and `tauri.conf.json` (0.2.0 today) and `finalize` refuses otherwise.
- **The failure reading it records.** The one historical Windows-only class was CRLF in the
  byte-exact goldens (`core.autocrlf`, fixed by `.gitattributes`); `docling_core_accepts_our_documents`
  fails by design without an oracle; the macOS `leptonica-sys` bind and the Homebrew
  `Cellar`-path risk are the two that would bite a release.
- **Checks.** `documentation_test` 4/4 green after the change; no code touched.

## 2026-12-02 — third review: the plan is complete, and one reading-order finding

- **What was reviewed.** The tree at `606da4a`, the plan's gap table, cycles and *Deferred*
  list, `requirements.md`, the README's format and limitation rows, the window's settings,
  and a label census of the Docling references against ours.
- **What is left in scope.** Nothing: A1 and A2 are closed as stated, A3 is housekeeping,
  A4 (release rehearsal) and A5 (the brief's asks) are the owner's and now both have their
  commands and their prices written down. No `TODO`, `FIXME`, `todo!()` or `unimplemented!()`
  in `crates/`; the window's parallelism is 1–1000 with the CLI's 256 clamp shown in its log.
- **Drift fixed.** The README's release example still said `v0.1.0` for version `0.1.0`
  (now `v0.2.0` / `0.2.0`); the *Deferred* list still named PDF table cells/spans and
  heuristic formula regions, both landed as F2/F3; the GPU/service workstream row now points
  at `docs/a5-decision-notes.md` and A3 lists the three documentation rounds.
- **The measurement.** Docling's PDF references that carry captions hold **45** of them
  (`tracemonkey` 12, `math_layernorm` 9, `arxiv_attention` 9, `math_seq2seq` 5,
  `math_gan` 5, `math_batchnorm` 5). Ours labels **7 of `tracemonkey`'s 12**; the other five
  are not missing but **spliced into column text** — e.g. “... the VM Figure 1. Sample
  program: sieve of Eratosthenes. primes is records a t”, one paragraph whose words
  interleave the left column, a full-width caption and the right column. Cause: `to_rows`
  merges every span that shares a baseline and `runs_of` cuts a run only at a gap of
  `RUN_GAP_EM * font_size`, so a caption whose spans sit on a column baseline, with no wide
  gap on either side of it, joins the column's line. The text ratchet cannot see this —
  agreement compares a character multiset, not order — which is why it is written down as a
  Deferred workstream with its numbers rather than attempted here: the fix is reading order,
  not a caption label.
- **Checks.** `scripts/test.sh --changed --since 866244a` selected the documentation test:
  **4 passed**, exit 0. No code changed, so the corpus and the workspace suite were not
  re-run; the last full gate remains the one recorded in C8.

## 2026-12-02 — the comparison measures labels, order, and what it emits nothing for

- **What changed.** `diff::Summary` now carries three measurements beside the verdict
  counts. `labels`: one entry per label with how many blocks of ours carried it, how many
  the reference answered at all and how many with the same label, and the reference's
  items the same way — precision is agreed/answered, recall is agreed/all of the
  reference's items, and a label's `answered` share separates "read as something else"
  from "not read at all". `order`: over the blocks both readings matched (the alignment's
  in-order pairs plus the leftovers it left one-sided, matched by identical words for the
  score alone), the share standing in the same relative order on both sides, with the
  count it is a share of. `missing`: the reference's items standing on a row with no block
  of ours, grouped by the label the reference gave them, worst group first, with up to
  three clipped samples. They are reporting, not ratchet: `Numbers` is untouched, so no
  baseline was regenerated and no document's hold changed.
- **Why.** The caption splice and the absent IRS checkboxes were findings typed from the
  output text — "7 of 12 captions", "0 of 51 checkboxes" — because no number in the panel
  named a label the reference uses and we do not, or two blocks both readings have in
  opposite orders. Now they are measurements any run prints, including the command line's
  `--compare`, which shows them under each document's line and still exits only on the
  memory's floor.
- **Measured (corpus report, `--ocr never`, 57 documents).** `checkbox_unselected` recall
  **0/51** — 47 of the 51 answered by a block of ours, none agreed, so they are label
  misses and not text misses; `caption` **27/56** (`tracemonkey` **1/12**), `list_item`
  70/301 (23.3%), `formula` 73/132, `table` 49/77, `section_header` 158/219, `text`
  2181/2956 (73.8%). The order score is measured over **1,616** matched blocks;
  `tracemonkey` reads **84.1% of 165** and `irs_f1040` **97.9% of 49**. **559** reference
  items stand on no row of ours (`text` 367, `formula` 59, `caption` 20,
  `checkbox_unselected` 4, `picture` 25); on `tracemonkey` 93 items, 8 of them captions.
  The caption splice C9 recorded is therefore a `caption 1/12` recall and an 84% order
  score rather than a reading of the panel.
- **Where it shows.** The panel prints `order: …`, `label recall: …`, `label precision: …`
  and `nothing emitted for …` above its rows; the CLI prints the same four under each
  document's line, lists cut to six entries; the corpus report gained an `order` column, a
  whole-corpus label table with precision and recall, and a missing-items section with
  samples. Three unit tests pin the semantics (a caption read as body text, the missing
  groups and their samples, the swapped-block order score) and the JSON keys the page reads
  are pinned in `ui`'s contract test.
- **Checks.** `cargo test -p pdfextractor-ui --lib` **124 passed** (76 in `diff`);
  `compare_test` **5 passed**; `compare_mode_test` **17 passed**; corpus report **11
  passed in 102 s**, every document at or better than the untouched baseline;
  `documentation_test` **4 passed** after the workspace count moved 1,420 → 1,423 (the
  three new tests). The full workspace suite was not re-run: no reader or exporter
  changed, and the targeted suites exercise every touched path.

## 2026-12-02 — the CJK and right-to-left fixtures, and what the reader holds today

- **What changed.** Four one-page fixtures and their real Docling references:
  `test-data/cjk_chinese.pdf`, `cjk_japanese.pdf`, `rtl_hebrew.pdf` and
  `rtl_arabic.pdf`, written by `test-data/make_multiscript_pdfs.py` (a heading and two
  paragraphs each, Noto fonts, flat ODT → PDF through LibreOffice, dates pinned), and
  `test-data/golden/docling/{cjk_chinese,cjk_japanese,rtl_hebrew,rtl_arabic}.json` from
  `regenerate.py` (Docling 2.138.0). No reading code changed: this round is the
  measurement the fixtures exist for.
- **Measured (`--ocr never`, against the references).** Chinese **100%** agreement, order
  100% of 2 pairs, all three paragraphs verbatim; Japanese **100%**, order 100% of 3
  pairs, all three paragraphs verbatim, but its heading reads as body text (Docling:
  `section_header`) — one demotion, added to `LABEL_BUDGETS`. Hebrew **6.0%** agreement,
  Arabic **7.4%**: every letter is gone; what survives is what the Latin face also maps,
  the digits, the punctuation and `PDF` — `'.2 06, 2 .PDF6 62026.'` for a Hebrew
  sentence whose reference holds the letters.
- **Cause.** LibreOffice sets a right-to-left line in more than one font — digits and
  punctuation in `NotoSans`/DejaVu, letters in a simple TrueType subset with its own
  `/ToUnicode` — and switches with `Tf` **inside one text object**, after a
  text-matrix move that stays on the same baseline. The content reader fixes the
  line's decoder at line start (`line_font_name`, `crates/pdf-parser/src/content.rs`),
  so the letters are decoded through the Latin font's map, which does not cover them,
  and are dropped as unmapped codes. A two-font probe (one text object, `/F1` then
  `/F2`, each with a `/ToUnicode` that maps only its own code) lost the second run the
  same way, which is why the cause is stated as font switching rather than as a
  missing CMap. `pdftotext` reads the letters, and Docling's references hold them, so
  the loss is ours.
- **Where it is held.** `crates/cli/tests/multiscript_test.rs` pins today's reading:
  the two CJK texts exactly, the Japanese labels, and for Hebrew and Arabic that the
  reference holds the letters while ours holds at most two of them and still has
  `2026`/`PDF`. `TEXT_FLOORS` records 0.06 and 0.07 so the golden acceptance test
  stays green and a fix reads as an improvement; `compare-baseline.json` gained the
  four documents with no existing entry changed (57 → 61). README and golden README
  counts moved to 62 references / 25 fixtures / 61 documents, and the plan's C11 row
  records the round; the fix (a `Tf` change switching the decoder mid-line) is the next
  follow-up and is not started here.
- **Checks.** `multiscript_test` **4 passed**; `docling_golden_test
  our_output_agrees_with_real_docling_conversions` **1 passed in 144 s** (it failed
  before the floors, on exactly the Japanese demotion and the two RTL agreements);
  corpus report **11 passed in 102 s** against the restored baseline; `documentation_test`
  **4 passed** after the counts moved; `cargo fmt --all --check` clean;
  `cargo clippy -p pdfextractor-cli --all-targets --locked -- -D warnings` clean. The
  full workspace suite was not re-run: no reader or exporter changed.

## 2026-12-02 — the Windows configuration compiles from Linux

- **What changed.** `crates/md-exporter`'s non-Unix picture walk no longer names
  `std::os::windows::fs::MetadataExt::volume_serial_number` and `file_index`: both are
  behind the unstable `windows_by_handle` feature (E0658), so the Windows suite could
  not have compiled that code. `open_under` now takes a `same_file::Handle` of the
  canonical path **before** the link test, compares it with a handle on the file it
  opened, and refuses when they differ. `same-file` 1.0.6 was already in
  `Cargo.lock` (transitive); it is now a `cfg(windows)` dependency of the crate, so the
  Linux build is unchanged. The handle is taken before the link test on purpose: a link
  swapped in before the test is refused by the test, and one swapped in after it is a
  different file from the handle already named. The Unix `openat` walk and its identity
  test are untouched; the identity test is now `#[cfg(unix)]`, since the metadata
  helper it exercises only exists there.
- **Why.** The Windows suite (no window, no OCR: `--no-default-features`) has never run
  in CI — `test.yml` has only `ubuntu-24.04` jobs — and its last native run was
  2026-11-19. A `cfg(windows)` block that does not compile is invisible on Linux and
  costs a Windows host or CI minutes to find. The MSVC target's std is enough for
  `cargo check`, which compiles every target without linking:
  `cargo check --workspace --all-targets --no-default-features --target
  x86_64-pc-windows-msvc --locked`. It is documented in the README's *Build and test*
  section and as W0a of the Windows release rehearsal, so the owner runs it before
  booking a host.
- **Found.** The first run exited 101 on four `E0658` uses of `windows_by_handle` in
  `md-exporter` (the unstable `volume_serial_number`/`file_index` pair). After the fix
  the same command exits 0 in 1m13s (cold dependencies), and `--locked` exits 0 in
  0.7s warm; the Linux build and unit tests are unchanged.
- **Checks.** `cargo check --workspace --all-targets --no-default-features --target
  x86_64-pc-windows-msvc` **exit 0** (the failing run and the passing rerun both
  inspected); the same command with `--locked` **exit 0**; `cargo test -p
  pdfextractor-md-exporter --lib --locked` **130 passed**; `cargo check -p
  pdfextractor-md-exporter --all-targets --locked` clean; `cargo fmt --all --check`
  clean; `documentation_test` **4 passed** after the README/plan/progress edits. The
  cross-target clippy is **not** clean, but for a reason this change did not introduce:
  `pdfextractor-ocr-engine`'s `engine_cost` bench trips `clippy::drop_non_drop` under
  `--no-default-features` on **both** Linux and the Windows target, so it is recorded
  rather than fixed here. No Windows host was available: behaviour is untested, and the
  window is outside this configuration (its bin needs the `desktop` feature).

## 2026-12-02 — the corpus writes the same JSON at any thread count

- **What changed.** `DoclingDocument::pages` is a `BTreeMap<i32, Page>` instead of a
  `HashMap<String, Page>`, ordered by page number; serialization still writes Docling's
  string page keys. `crates/cli/tests/determinism_test.rs` converts `test-data/real` as
  a directory at `--parallel 1` and `--parallel 4` (`--to json --ocr never`, with
  `PDFE_SOFFICE` naming a nonexistent file so both runs use the built-in reader), then
  compares every output byte for byte and reports the document and first differing byte.
  The runner's fixture table gives it ownership of `test-data/real/*`.
- **Why, and what it found.** The request was to stop hash order or threading from
  silently reordering output. The first run showed the current tree was already
  nondeterministic: `tracemonkey.pdf` and `math_layernorm.pdf` differed between
  `--parallel 1` and 4, and the only difference was the order of the `pages` object's
  keys. A second one-thread run differed too, with keys like `1, 2, 8, 3, 5, 4, 14, 6`:
  the map's `RandomState` decided the order, so thread count was not even needed. The
  reading itself (body, texts, tables, pictures) was identical, which is exactly the
  failure a byte comparison catches and a value comparison does not. The ordered map
  makes page order numeric and stable; the rest of the output is unchanged.
- **Checks.** `cargo test -p pdfextractor-cli --test determinism_test` **1 passed in
  182.43 s** after the fix (it failed on two PDFs before it); `cargo test -p
  pdfextractor-core --lib` **5 passed**; `formats_golden_test` **11 passed** (the first
  map change broke the YAML fixed point on integer keys, which is why the keys now
  cross the format boundary as strings); corpus report **11 passed**; the Docling
  acceptance test **1 passed in 120.84 s** (its `docling-core` model still accepts the
  output, string page keys included); `documentation_test` **4 passed** after the
  workspace count moved 1,427 → 1,428; `cargo fmt --all --check` clean.
  `scripts/test.sh --self-test` is green after adding the four CJK/right-to-left
  fixtures from C11 to the ownership table — they had been unowned since that round.
  The full workspace suite was not re-run.

## 2026-12-02 — a font switch inside a line no longer drops its run

- **What changed.** The content reader's decoder now follows the font in effect
  (`font_name`) rather than the font the line began with (`line_font_name`):
  `crates/pdf-parser/src/content.rs`, in the `decoder!` macro, with the reason
  recorded beside it. A span still reports the line's first font; only the
  mapping each run is decoded and measured through changes. The two
  right-to-left fixtures' tests now assert the reference's letter counts and pin
  today's remaining defect — the words are in the PDF's visual order, not reading
  order — and `TEXT_FLOORS` no longer carries their 0.06/0.07 entries.
- **Why, and what it measured.** This is C14 of the finishing plan, the fix C11
  named as the next follow-up. LibreOffice sets a right-to-left line's digits and
  punctuation in a Latin face and its letters in a Hebrew or Arabic subset,
  switching with `Tf` inside one text object; decoding the letters through the
  Latin font's `/ToUnicode` dropped them. Both pages now hold every character
  their Docling references hold: agreement **0.0603 → 1.0** (`rtl_hebrew`) and
  **0.0738 → 1.0** (`rtl_arabic`), with the Hebrew page now splitting into its
  heading and two paragraphs (`rows` 2 → 3, `oursOnly` 1 → 2). The same
  correction reaches mid-line font switches in the TeX corpus: arxiv_attention
  0.9929 → 0.9933, math_batchnorm 0.9992 → 0.99997, math_gan 0.9975 → 0.9997,
  math_layernorm 0.9993 → 0.9998, math_seq2seq 0.9992 → 0.9995, tracemonkey
  0.99071 → 0.99077. Three count regressions (math_layernorm `oursOnly` +1 and
  `theirsOnly` +2, tracemonkey `differs` +1) are rows re-split by the corrected
  widths, not text lost; the deltas and that argument are accepted in
  `compare-baseline.json`'s `note`. One `math_layernorm` display stopped being
  split from its heading (formulas 23 → 22; every equation Docling gives text to
  is still read), so `FORMULA_COUNTS`, the README and the plan state 39 over the
  nine PDFs.
- **What remains.** Word order. The glyphs are drawn from the line's right edge,
  so the reading is the visual order (the Hebrew heading is
  `טסקט ץוליח תקידב` where Docling has `בדיקת חילוץ טקסט`); character agreement
  cannot see order. C15 in `plan.md` is the bidi reordering at glyph-cluster
  level, with the fixtures' own test as its exit check.
- **Checks.** `cargo test -p pdfextractor-cli --test multiscript_test` **4
  passed**; `corpus_report_test` **11 passed in 102.95 s** against the updated
  baseline, then again in its ratchet mode **11 passed**; `documentation_test`
  **4 passed**; `cargo fmt --all --check` clean; `cargo clippy -p
  pdfextractor-pdf-parser -p pdfextractor-cli --all-targets` clean. The Docling
  acceptance run found the pinned formula count (42 passed, 1 failed on
  `math_layernorm: 22 formula item(s), the count held is 23`); the count was
  corrected and the Docling acceptance test then passed **1 passed in 206.52 s**.
  The full workspace suite then stopped at the format goldens: `irs_f1040.pdf`'s
  YAML pinned eight bounding boxes from the old run widths (seven right edges and
  one top), and `UPDATE_GOLDEN_FORMATS=1` regenerated that file; the diff is those
  eight numbers only, and `formats_golden_test` then passed **11 passed**. The full
  gate then passed over the final tree: **104 targets, 1,427 passed, 0 failed, 1
  ignored** (the `preview_cost` bench), with the Works bridge test skipped by name
  because `PDFE_WORKS_SAMPLES` is unset; the Windows configuration was then
  cross-checked with `cargo check --workspace --all-targets --no-default-features
  --target x86_64-pc-windows-msvc --locked` **exit 0**.

## 2026-12-03 — a right-to-left line is put back into reading order

- **What changed.** `crates/pdf-parser/src/bidi.rs` (new) reverses a line that
  reads right to left at **glyph-cluster** level. `FontDecoder::decode_glyphs`
  (`crates/pdf-parser/src/encoding.rs`) now returns one string per glyph instead
  of the concatenation, so the Arabic lam-alef ligature — one glyph whose
  `/ToUnicode` entry is `لا` — is a single unit and a reversal cannot swap its
  two letters. A combining mark is folded into the glyph it follows before the
  line is reversed, which leaves the Arabic damma after the letter it belongs
  to. Each run of strong left-to-right characters is turned back around after
  the line reversal, and whitespace takes the paragraph's direction, so `2026`,
  `PDF` and `New York` read forwards. Runs are placed by the x of their first
  glyph rather than by stream order.
- **Why more than a reversal was needed.** LibreOffice sets such a line in
  several text objects on one baseline: the Hebrew or Arabic words in one font,
  the digits and Latin acronym in another, the space glyphs and the full stop in
  a third — each drawn where it sits, each closed by its own `ET`, and each
  placed with kerning inside the line. Two things follow, and both are in the
  code. `content.rs` now tracks the pen in em since the text was last
  positioned (`pen_em`, reset by `Tm`/`Td`/`T*`/`'`/`"`/`BT`/`Q` and advanced by
  each glyph and `TJ` kern), so a run's x is where it really was drawn rather
  than the text object's origin. And `join_right_to_left` joins the pieces of a
  line before reversing it: two spans join only when they share a baseline, are
  contiguous, and read right to left together. A second column at the same
  height never joins, a form's spans carry no runs and never join, a line whose
  right-to-left letters do not outnumber its Latin ones is left as drawn, and so
  is a line whose pen travels left (that producer already wrote it in reading
  order).
- **What it reads now.** The Hebrew page's heading is `בדיקת חילוץ טקסט` and its
  first paragraph `זהו מסמך לבדיקת חילוץ טקסט בעברית . הוא כולל מספרים 2026 וראשי
  תיבות PDF.`; the Arabic page reads `اختبار استخراج النص` and `هذا مستند لاختبار
  استخراج النص العربي . يحتوي على أرقام 2026 واختصار PDF.`, with the damma in
  `تُكتب` on its letter. The words are the generator's, in the generator's order;
  the punctuation keeps the space the page draws before it (`בעברית .`), which is
  how Docling reads it too. `multiscript_test.rs` now asserts the heading exactly
  and every word of both paragraphs against the sentences
  `make_multiscript_pdfs.py` writes, instead of pinning the visual order.
- **What it did to the corpus.** Nothing. The corpus report was run before this
  change (from a stash of the old tree) and after it, and the two printed tables
  — including the `order` column — are byte-identical; only the two right-to-left
  fixtures carry a bidi line, and their rows stay 3 (1 differs, 2 only ours)
  because Docling merges each page into a single text item, so the block pairing
  does not change. No baseline delta was needed.
- **What the gate caught.** The first full run failed `formats_golden_test`:
  `irs_f1040`'s text and HTML gained a second space at every word gap (`. .` →
  `.  .`, `h Other` → `h  Other`). `show!` put the separator space on `line` as
  well as on the run, and `line` then received the run's text — which begins
  with that space — a second time. The comparison report could not see it (its
  text agreement counts alphanumeric characters) and the Docling suite passed;
  the format goldens compare the text exactly, which is what they are for. The
  space is now added once, on the run only, and `irs_f1040`'s text golden diffs
  clean again while the two right-to-left pages read exactly as above.
- **Checks.** `cargo test -p pdfextractor-pdf-parser --lib bidi::` **9 passed**;
  `cargo test -p pdfextractor-cli --test multiscript_test` **4 passed**; the
  Docling golden suite **43 passed in 525.79 s** with the oracle on; the corpus
  report **11 passed in 101.85 s** (and again at 140 s for the pre-change tree);
  `cargo fmt --all --check` clean; `cargo clippy -p pdfextractor-pdf-parser -p
  pdfextractor-cli --all-targets` clean. `documentation_test` then failed on the
  only count this change moves — the workspace suite 1,428 → 1,437 — and passed
  once `plan.md` stated it. The first full gate stopped at `formats_golden_test`
  on the doubled space recorded above; after that fix `irs_f1040`'s text golden
  diffs clean and the full gate passed over the final tree: **104 targets, 1,436
  passed, 0 failed, 1 ignored** (the `preview_cost` bench), zero compiler
  warnings, with the Docling oracle on `~/.venvs/pdfextractor-docling` — the
  Docling golden suite green at 43 tests in 480 s and the corpus compare gate
  green inside it.

## 2026-12-03 — a CJK heading at body size, named by the document's own title

- **The premise was wrong, and measuring it was the first step.** C16 said the
  Japanese heading is 10.5 pt because LibreOffice ignored the generator's 18 pt
  bold style, leaving the font's weight as the signal to read. The size is right;
  the weight is not there. `cjk_japanese.pdf` draws its heading with `/F1 10.5
  Tf`, the same resource and size its paragraphs use, and that resource's
  descriptor is `/Flags 4` (no ForceBold), `/StemV 80`, `/FontName
  CAAAAA+NotoSansCJKjp-Regular`; `cjk_chinese.pdf` is identical. There is no bold
  face, no larger size, no structure tag and no outline bookmark on either file,
  so a weight or `BaseFont` rule could not have found these headings — the
  mechanism the plan named was unbuildable here.
- **What the files do state is their own title.** Both carry an `/Info`
  dictionary whose `/Title` is the heading, in UTF-16BE behind a byte-order mark:
  `日本語の組版と抽出` and `中文排版与文本抽取`. That is the author's own word
  for the line, the same kind of signal the outline's bookmarks already are.
- **The reader.** `PdfDocument::title()` reads it: the newest trailer's — or
  cross-reference stream's — `/Info` (a new field, captured beside `/Root`), its
  `/Title`, and `pdf_text_string` decodes the UTF-16BE form the lexer keeps as
  one char per byte. An empty title, or one with no letter or digit in it, is
  refused, and so is any title from a file whose strings were never decrypted.
  The pipeline hands it to `analyze_page_with_headings` beside the outline
  hints, and a group is a level-1 `section_header` when all three hold: it is on
  page 1, it is one whole line in the upper third, and its words — compared
  after `outline_key` — are the title's. The size rule still runs first, so
  `dummy.pdf`'s larger single line stays the `title`; a paragraph further down
  that quotes the title is not a whole line in the upper third and stays body
  text; and a title the page never draws matches nothing.
- **What it reads now.** `cjk_japanese`'s heading is `section_header` at the head
  of two unchanged paragraphs, and the fixture's `LABEL_BUDGETS` entry is gone —
  the array now has no heading entry for any document (10 rows to 9).
  `cjk_chinese`'s heading reads the same way by the same rule, its text verbatim;
  Docling merges that heading into the first text item, so the comparison still
  sees one item fewer there than we do. `multiscript_test.rs` asserts both labels
  and the demotion comment is gone; the corpus report is unchanged — labels are
  not in its `Numbers` — so no baseline delta was needed or made.
  `test-data/golden/README.md` now states **158 of 196** reference headings held
  (0.806) and records why the Japanese row left the budget table.
- **Checks.** `cargo test --locked -p pdfextractor-pdf-parser -p
  pdfextractor-layout --lib` green — the parser's 80 include the new
  `a_document_states_its_title_in_its_info_dictionary`; `cargo test --locked -p
  pdfextractor-cli --test multiscript_test` **4 passed**;
  `cargo test --locked -p pdfextractor-ui --test corpus_report_test` **11 passed
  in 99.63 s** with no delta; `DOCLING_PY=~/.venvs/pdfextractor-docling/bin/python
  cargo test --locked -p pdfextractor-cli --test docling_golden_test` **43 passed
  in 403.38 s** with the Japanese budget removed; `cargo fmt --all --check`
  clean. The full local gate then ran over the final tree: **104 targets, 1,437
  passed, 0 failed, 1 ignored** (the `preview_cost` bench), zero compiler
  warnings, exit 0, with `documentation_test` green at the count this change
  moves — the suite lists 1,437 → 1,438 tests, the new one being
  `a_document_states_its_title_in_its_info_dictionary` — and the Docling oracle
  on `~/.venvs/pdfextractor-docling`, the corpus compare gate green inside it.
  The run takes the better part of an hour on this machine, the OCR and Docling
  targets carrying almost all of it.

## 2026-12-03 — the right-to-left pages hold the measurement they reached

- **The reading was already fixed, and this round says so with a floor.** The
  mid-line font switch C11 recorded as the next follow-up landed as C14 — the
  content reader's `decoder!` follows the font in effect at each run
  (`font_name`) rather than the font the line began with (`line_font_name`), so
  the Hebrew and Arabic letters are no longer decoded through the Latin face's
  `/ToUnicode` — and C15 put the lines back into reading order. Both pages were
  re-measured here rather than assumed: `rtl_hebrew` and `rtl_arabic` each
  report **3 rows, agreement 100.0%** through the CLI's compare mode, against
  the 0.0603 and 0.0738 C11 measured, and `multiscript_test` holds both
  headings and both paragraphs word for word.
- **What was missing was the record.** C14 dropped the two 0.06/0.07 entries
  from `TEXT_FLOORS`, which left both documents on the global 0.85 floor — a
  floor a page that reads the reference's every character should not sit on.
  They are now listed at **1.0**, the agreement they measure, so a character
  lost on either page fails the Docling suite by name; the comment in
  `docling_golden_test.rs` and the "Known limits" section of
  `test-data/golden/README.md` state why the measurement is the floor rather
  than the global default.
- **Checks.** `cargo test --locked -p pdfextractor-cli --test multiscript_test`
  **4 passed**; the two fixtures compared one at a time with
  `pdfextractor-cli --compare test-data/golden/docling --ocr never`, each
  `3 row(s), agreement 100.0% · at or above the whole ratchet`; the Docling
  golden suite **43 passed in 460.27 s** with the 1.0 floors in place, which is
  only possible if both pages hold every character — a floor of 1.0 fails on
  anything less; `cargo fmt --all --check` clean; `documentation_test` **4
  passed**. No reading code changed in this round.

## 2026-12-03 — project review, the finishing plan, and C17a's first pin

- **The review, run not read.** At `171bcfe` the full local gate is green (104
  targets, 1,437 passed, 1 ignored, zero warnings), `documentation_test` agrees
  with the tree, `cargo fmt --all --check` is clean and no crate carries a
  `TODO`/`FIXME`/`todo!()`/`unimplemented!()`. Text is held well — corpus
  agreement 99.1–100% — and structure is what is left.
- **What is left, measured.** `tracemonkey` reads **432 rows: 25 `same`, 139
  `differs`, 84 only ours**, with the block-order score at **84.1%** of 1,620
  matched blocks, because a caption that shares a baseline with a column's line
  is spliced into it (`the VM Figure 1. Sample program: … primes is records a
  t`): the seven captions that are labelled still pair as `same` only once, so
  caption recall is 1/12 there. Corpus-wide, `caption` recall is **27/56** and
  **20** reference captions stand on no row of ours; headings are **158/196**
  (0.806) with `drawing.docx`'s 15 large-bold headlines — direct formatting the
  DOCX reader does not read — the largest single group; `irs_f1040`'s form
  checkboxes are **0/51** (Docling reads AcroForm widgets, we read their printed
  glyphs); `.doc` list markers and `HYPERLINK` links are read now (C18);
  DOCX page geometry, box rotation and slide transitions are unread.
- **The plan.** `plan.md` records the gaps as B1–B7 and the cycles that close
  them: **C17a** (the column model: gutters found from the cells, every row cut
  at them, columns read whole, full-width blocks in their own band), **C17b**
  (caption boundaries once columns exist), **C21** (DOCX run properties, so a
  large bold line is a heading), **C22** (AcroForm checkbox widgets), **C18**
  (`.doc` `CHPX`), **C19** (format geometry: read it or defer it with a reason),
  **C23** (closing review and full gate), with C20 the owner's release. Each
  starts from a measurement, and the corpus ratchet is the net.
- **Started: C17a.** `a_caption_beside_column_text_is_spliced_into_it`
  (`crates/layout`) pins today's reading of the shape: one item holding three
  columns' words, with no space at either gutter because a 2 pt gap is below the
  word-space threshold as well as below `runs_of`'s cut. Its comment names the
  three items the column model must replace it with.
- **Checks.** `cargo test -p pdfextractor-layout --lib` **63 passed** (62 plus
  the new pin); `cargo fmt --all --check` clean. The measurements above come from
  a `tracemonkey` conversion (297 items, 7 captions labelled), its Docling
  reference (12 captions) and the corpus report (`--nocapture`, order and label
  tables). No reading code changed in this round.

## C17a — the corridor model, measured and set aside (2026-12-03)

- **What was built, three ways.** The page's gutters were derived from the cells of
  non-table rows (a corridor covered by at most a third of the eligible rows, with text on
  both sides and clear of the margin, at least three ems wide), every row that no cell
  crossed was cut at the gutter's edges, `LogicalLine` grew a `row` index so pieces of two
  rows never merge, and `xy_cut` learned to split a group at a gutter's edge. Variants: the
  cut on every row; the cut on caption rows only plus a paragraph break at a line opening
  with `Figure`/`Table`; and the caption-only cut without the break.
- **The corpus ratchet said no to all three.** Every row cut: `tracemonkey` 447 rows for
  432, `same` 25 → 29, order 84.1% → 84.3%, corpus caption recall 27/56 → 26/56 — but six
  documents worse (`arxiv_attention` differs 97 → 106, `math_seq2seq` 119 → 124,
  `math_layernorm` 79 → 85, `math_batchnorm` 86 → 88, `math_gan` ours-only 88 → 90,
  `tracemonkey` 139 → 153). Caption rows plus the break: five documents worse for recall
  28/56. The cut alone: inert (432 rows, 27/56, order 84.1%, every document at baseline).
- **Why.** A 25-character cell chunk rarely leaves a corridor clear, and the 2 pt gap
  between two columns is also a word gap; the corridor is not the signal at page level. The
  lane a caption sits in has to come from the page's blocks — their heights and common left
  edges — and the caption's boundary from that lane, not from a line's first word (a
  paragraph opening `Figure 3 shows…` is prose). `plan.md`'s C17a is recorded as measured
  and deferred, and the reading was pinned by
  `a_caption_in_the_gutter_is_its_own_item` (`#[ignore]`d) until 2026-12-04, when
  the spec was dropped: the numbers in this note keep it, beside the passing
  `a_caption_beside_column_text_is_spliced_into_it` that pins today's splice.
- **Checks.** `cargo test -p pdfextractor-layout --lib` **63 passed, 1 ignored**;
  `cargo test -p pdfextractor-ui --test corpus_report_test the_whole_corpus_compared_worst_first
  -- --nocapture` back at every baseline (61 documents); `cargo fmt --all --check` pending the
  final pass. No reading code changed in the end.
- **The lane model, built and measured again (2026-12-03).** A caption cell is its
  own run (`names_a_caption`: `Figure 1.`/`Table 2:`, not `Figure 3 shows…`), the
  leaf's lanes are the bands with text down both sides that at most a third of the
  runs cross, a line belongs to a lane by its centre, and a line in another lane
  starts a new item. The ratchet said no: `tracemonkey` **432 → 1,220 rows**,
  `differs` 139 → 228, `oursOnly` 84 → 820, placed items **41 → 23** in **16**
  rows, order **84.1% → 71.5%**, caption recall **1/12** unchanged; corpus caption
  recall **27/56** unchanged with **7 documents** worse, and the ignored spec read
  the left column as eight paragraphs — the caption's own band was rejected by the
  column-height coverage, so the split landed on the column. Reverted:
  `crates/layout/src/lib.rs` back at its `sha1`, the layout suite **63 passed, 1
  ignored**, `tracemonkey` **432 rows, order 84.1%, at or above the whole
  ratchet**, the corpus report **passed** with caption recall 27/56.

## C21 — DOCX headings read from the style table and the run properties (2026-12-03)

- **What the document states.** `drawing.docx`'s nineteen headings are paragraphs
  whose style *ids* are bare numbers (`1`, `2`, `3`, `4`); the style table's
  `w:name` says `heading 1`–`heading 4`, and the bold and the 14–16 pt size live
  in each style's `w:rPr`, not in the paragraph's runs. Reading the id alone left
  every one of them body text — the fifteen demotions the budget recorded.
- **What is read now.** `word/styles.xml` is parsed into a table (name,
  `w:basedOn`, `w:b`, `w:sz`), a paragraph's `w:pStyle` resolves through it to the
  *name* for the label, and a run carries its own `w:b`/`w:sz` with the style's as
  the fallback. A part is then read once more with the body's size known: a
  paragraph whose every run is bold and whose words are set above that size is a
  `section_header` — but only in a document whose style table names no heading.
  `drawing.docx` sets its article titles in bold at 13–14 pt over 12 pt body text,
  Docling keeps those as text, and labelling them headings cost four boundaries
  the reference holds (`drawing: 4 block(s) merged across a boundary, 0 allowed`).
  With the gate the labels are the style's, and the bold-and-larger rule is the
  fallback for the documents that state none.
- **A repeated sentence is not a lost boundary.** The reference prints
  `ОАО "ОмскВодоканал" - первое коммунальное предприятие России` twice, once as a
  heading and once as text; a body block whose exact words the reference also
  prints as a heading is now skipped by the boundary check (it anchors to the
  heading copy), with a unit test and the rule written into the golden README.
- **Measured.** `drawing.docx`: **15 demotions → 0**, and `LABEL_BUDGETS`
  `("drawing", 15, 0)` → `("drawing", 0, 0)`. Three of the nineteen come back
  inside one item — the paragraphs a table cell concatenates, whose words the
  cell's item holds under the label of the paragraph that ended it — so they are
  kept, but as cell text rather than as headings of their own; that is the next
  gap, not this cycle's. Every other DOCX fixture unchanged (`calibre_demo` 17
  headings as before, the math and picture fixtures none).
- **Checks.** `cargo test -p pdfextractor-docx-parser` **68 lib + 16 real fixtures**
  (three new: a heading named by its style, a bold paragraph above the body size
  labelled, bold at body size left prose); the Docling suite **44 passed** with
  `DOCLING_PY` set (the boundary check's new unit test is the forty-fourth); the
  corpus report **exit 0**, every one of its 61 documents at or better than its
  baseline; `documentation_test` **4 passed** at 1,446 tests; `cargo fmt --all
  --check` clean.

## C22: AcroForm checkboxes

- **What is read now.** A page's `/Widget` annotations with `/FT /Btn` are its
  form's boxes: the `/Rect` says where the page draws one and the `/AS` (or the
  field's `/V`) names its state — `Off` is empty, any other appearance is the
  one the document drew. `/FT` and `/Ff` are inheritable, and `irs_f1040.pdf`
  states them on the widget rather than on the `/Parent` it names, so a reader
  that took the type from the parent alone found none of the 73. A push button
  (bit 17), a hidden widget and a box with no area are left out; the rest reach
  the pipeline as `PageCheckbox { rect, selected }`, turned with the page's
  rotation as a link is.
- **What it emits.** A box becomes a `checkbox_unselected` (or
  `checkbox_selected`) item whose text is its line: the runs beside the box, out
  to a gap a reader would read as a field boundary or the next box on the line,
  and — before any of that — the runs inside a wide box. Those runs are taken
  out of the page's text before layout, because Docling reads the caption with
  the box rather than with the line, and the item takes its place in reading
  order before the first block that starts below it.
- **Measured.** `irs_f1040`: 73 boxes (53 on page 1), all unselected on the
  blank form; `checkbox_unselected` recall **0/51 → 47/51** (92.2%), corpus
  47/51. Agreement 1.0 → 0.999 and order 0.979 → 0.968; 36 more `differs` rows
  and 16 more `oursOnly`, which are the words that moved from the prose line to
  the box's item — accepted with the argument in `compare-baseline.json`'s note,
  because Docling's box-and-caption cell is a vision model's reading and the
  caption boundary here is a gap rule. Every other document unchanged.
- **The duplication rule.** A form prints one label under every box of a row (four
  `(a) Yes` captions in `irs_f1040`), and Docling's own reading repeats it for
  each box: two `checkbox_*` items with the same caption in a row are that print,
  not a block written twice, and the rule says so now (`test-data/golden/README.md`).
  Every other block is still a defect.
- **Checks.** `cargo test -p pdfextractor-pdf-parser` every suite passes, with
  two new tests (the form's 73 boxes; a hand-written page whose boxes state
  `/Off` and an on-state, through the repair path); the corpus report exit 0
  against the updated baseline; the workspace suite 1,444 → **1,446** tests;
  `cargo fmt --all --check` clean and clippy adds no warning.
- **Review.** Each caption rule was taken out on its own and measured against
  `irs_f1040`'s reading: the inside-of-the-box branch, the `previous` and `next`
  box bounds and the heading-size gate each change the text when removed (a
  caption takes a neighbouring box's caption, the previous column's words or a
  heading into itself), so they stay. Three things the measurement does not need
  are gone: the x-overlap half of the "another box on this line" test (a box on
  the row already overlaps it in y), the intermediate `line` vector (the left and
  right walks ask one predicate directly) and the one-use `span_gap` helper,
  inlined into the 18 pt walk. The parser test's "every box has an area" could
  never fail — `page_checkboxes` drops a box with no area before it is one — and
  is cut. C22 had also landed between `link_covering`'s doc comment and the
  function, so the link's docs described the checkbox reader; the comment is back
  on the function it describes. The reading is byte-identical, the corpus report
  exits 0 with all 61 documents at their baseline, the pipeline and parser suites
  pass and `cargo fmt --all --check` is clean.

## C23: closing review and the full local gate

- **The docs against the tree.** Three places still described the reading C22 replaced.
  The README's compare section called `irs_f1040`'s boxes `0/51` "none agreed" and
  quoted the corpus label table at `text 2181/2956`, its census example at 34 missing
  items and a `tracemonkey` sample at 435 rows — all measured before C14/C16/C22. They
  now read `47/51` (92.2%), `text 2140/2930`, 24 missing items (`text 20, picture 2,
  checkbox_unselected 1, section_header 1`) and 432 rows, which is what the corpus report
  and `--compare` print. The status table never said a form's boxes are read; the layout
  row states it now, with the trade it makes (a form's row of boxes is its boxes'
  captions, not the grid its printed cells look like).
- **The gate found the real defect.** `scripts/test.sh --full` failed on
  `formats_golden_test`: C22 changed `irs_f1040`'s reading and left its rendered
  goldens stale. The HTML, text and YAML were regenerated, and the next run found the
  same for the Markdown golden (`md_golden_test`). All four are regenerated: the word
  multiset changes only by the caption split's concatenations (`301.9100-2Combat` →
  `301.9100-2` + `Combat`) and by the dependents grid becoming paragraphs, which is
  C22's accepted delta. The JSON golden and the corpus ratchet were already right.
- **`plan.md` and `requirements.md`.** B4 closes (`checkbox_unselected` 0/51 → 47/51,
  one reference box still unanswered), B3 records C21's `drawing.docx` closure beside
  the corpus label table's current `section_header` 167/220, and C23 is marked landed;
  the plan is not finished, C17/C17b and C19 being open and C20 the owner's.
  Every sentence of `requirements.md` is met except R7 (OCR from the ground up — the
  owner's decision, recorded) and the GPU question (Phase 9 in *Deferred*);
  `--parallel` is 1–1000 clamped to 256, as the README states.
- **Checks.** `scripts/test.sh --full` **104 targets, 1,444 passed, 0 failed, 2 ignored**
  (`preview_cost` and `a_caption_in_the_gutter_is_its_own_item`), no compiler warnings,
  exit 0; `documentation_test` agrees with the tree (1,446 tests), and `cargo fmt --all
  --check` is clean. The four format goldens are in the tree from this round; the Docling
  suite, the corpus report and the determinism test are the gate's own.

## C22 coverage: the widget paths with no fixture

- **What the hand-written page pins now.** Its form grows from two widgets to
  six: `/AS /Off` and an on-state as before, plus a push button (`/Ff` bit 17)
  and a hidden widget (`/F` bit 2), which are not boxes, and two widgets with no
  `/AS` whose state is their field's `/V` on the `/Parent` they name — `/V /Yes`
  is the box drawn and `/V /Off` an empty one. The old two assertions are
  unchanged, and the count and the two new states are what pin the new paths.
- **Checks.** `cargo test -p pdfextractor-pdf-parser --test parser_test`
  **2 passed**; with each of the three guards removed in turn (the push-button
  bit, the hidden `/F` check, the `/V` fallback) the test **fails** (1 passed,
  1 failed), so the page pins all three and not only the old two; the reader is
  byte-identical to the tree. `cargo fmt --all --check` is clean. No reading
  code changed, so the corpus report, the Docling suite and the format goldens
  are untouched.

## C24: the boxes irs_f1040 leaves unanswered

- **The four, measured again 2026-12-03.** Of the reference's 51 `checkbox_unselected` items, 47
  stand on a row with a box of ours (precision 39/54); the four that stand on none are three
  different defects:
  - `Check here if your main home…` — Docling's vision model read one region over the prose line
    (the words at `l470..575.4`, y131.9..138.9) *and* the widget 8 pt below it (`l568..576`,
    y146.75..154.75), which lies on no text line at all. Its caption is empty, the reader drops
    the box, and ours keeps the prose as a `paragraph`.
  - `Single` — ours places it as a `list_item` on **page 2**, and that is the block the
    reference's page-1 box pairs with; our own page-1 `Single` box stands alone (`ours only`).
  - `(5) Check if lived with you more than half of 2025` — the widget at `l169.6 y359` gets
    `"(a) Yes"`: the run `(5) C heck if lived ` spans `93.6..184.28` *across* the box, so it is
    neither wholly left nor wholly right and no walk takes it; the walk takes `(a)` 6 pt left
    (`155.44..163.6`) and `Yes` 3.4 pt right (`181..192.8`) instead.
  - `(6) Check if` — the widget at `l148 y383` gets `Full-time student`: its own caption run ends
    at `129.25`, **18.75 pt** away, past the 18 pt field gap, so the walk takes the next field's
    words on the right (`159.6..188.8`) instead.
- **The boundary, measured again and discarded.** 24 pt: recall **47/51 → 48/51** (precision
  **39/54 → 41/56**) but rows only the reference go **24 → 25**, which the ratchet rejects;
  19 pt: recall stays **47/51** — `(6)` is answered and `(7) Credits` loses its box instead — and
  rows only the reference still go **24 → 25**, so the ratchet rejects it too.
- **The wide-widget `inside` branch stays.** All 73 of `irs_f1040`'s `/Btn` widgets are
  **8 × 8** (53 on page 1, 20 on page 2), so the branch is only meant for a caption set *inside*
  a wide widget; it fires exactly three times — `dI f you are married filing separately…` on page
  1, and `d You:` and `Spouse:` on page 2. Cutting it (read the line only) loses the form's
  placed items **359 → 354** in **29 → 28** rows (re-measured 2026-12-03 with `Numbers::of`;
  recall stays **47/51**) and merges the income prose: `Income` runs into `Income 1a
  Total amount from Form(s) W-2…`, and `Attach Form(s) W-2 here…` and `Attach Sch. B if required.`
  splice into it. The narrower claim — a widget wider than it is tall, a run wholly inside it
  (`wide_widgets && rect[2] - rect[0] > rect[3] - rect[1]`) — keeps recall **47/51**,
  precision **39/54**, order **97.1%** of 94 pairs and loses the same placed items
  (**359 → 354** in **28** rows), re-measured 2026-12-03 with that patch, so the corpus report
  rejects it.
- **The column reading's target is prose.** The `irs_f1040` row's column target —
  `Check if`, `Full-time student`, `Permanently and totally disabled`, one each — is
  recorded here and in `plan.md`'s C17b rather than as a test, because an ignored
  failing test is not a gate and it put the suite's ignored count out of step with
  `plan.md` (the `preview_cost` bench and C17a's layout spec are its ignored tests).
  The real-form pin `the_filing_status_row_reads_its_neighbour_and_the_straddling_run`
  is the gate this row has.
- **The four variants re-applied, re-measured on the final tree, reverted 2026-12-03.**
  Each was patched back into `crates/pipeline/src/lib.rs` as a temporary `checkbox_caption`
  (the rule is the sentence after each name below, written in place of the line walk), built
  with `cargo build -p pdfextractor-cli` and measured with `--compare … -o /tmp/c24/<name>.json`
  on `irs_f1040`; `lib.rs` was then restored (`sha1` unchanged, the reading `cmp`-identical)
  and the gate refused every re-application. Every figure here is that run's, and
  `python3 scripts/c24_variants.py` re-runs the baseline and all four variants through
  the same gate in one command (outfiles go to a temporary directory; `midpoint` is the
  reconstruction its docstring and `--help` name).
  - Straddle branch (the run the box lies inside becomes its caption): recall **39/51**,
    precision **34/56**, agreement **99.9%**, order **96.9%**, form lines **29 rows for 359
    items → 34 for 408**, rows only ours **20 → 26**, rows only the reference **24 → 26**.
  - Midpoint bounds (a run's centre between the neighbouring boxes): the rule that measured
    the earlier figures is not in the tree. The script's gap-midpoint reconstruction (top and
    bottom grown to the gaps' midpoints) reads **30/51**, agreement **100.0%**, order
    **93.1%** of 44 pairs, four rows for 46 items — not the earlier 46/51, 36/58, 99.9% →
    99.4%, 95.8%, 35/422, so those figures are not carried.
  - `checkbox_owners` (each run the nearest box only): recall **46/51**, precision **36/57**,
    rows only ours **20 → 21**, agreement **99.9% → 99.9%**, order **95.6%**, form lines
    **29/359 → 35/422**; the grid reads **4 + 4** captions (`Full-time student`,
    `Permanently and totally disabled`) plus one `(6) Check if Full-time student` merge.
  - None is kept: the earlier record's code is not in the tree.
- **The cut's cost is pinned.** `crates/pipeline/src/lib.rs`:
  `cutting_the_wide_widget_claim_loses_the_form_and_merges_the_income` builds `irs_f1040`
  both ways through the `wide_widgets` flag `convert_pdf` now takes (the tree passes `true`;
  `false` is the cut, which is not a reading the tree offers) and asserts, in-process:
  66 → 65 checkbox captions, the three inside captions lost (`Spouse:`, `d You:`,
  `dI f you are married filing separately`), the two line captions gained
  (`You were a dual-status alien`, `Are blind`), the income headings `Income` /
  `1a Total amount…` merged, and — through `diff::Numbers::of` and
  `diff::compare_document` — placed items **359 → 354** in **29 → 28** rows, refused by
  `form item(s) placed: 359 → 354 item(s) in 28 row(s)`. The pipeline's
  `[dev-dependencies]` gain `pdfextractor-ui` (no desktop features) and `serde_json`;
  `Cargo.lock` gains those two edges.
- **Checks.** `cargo test -p pdfextractor-pipeline
  cutting_the_wide_widget_claim_loses_the_form_and_merges_the_income` **passed** (2.8 s);
  `cargo test -p pdfextractor-ui --test corpus_report_test
  the_whole_corpus_compared_worst_first` **passed** (exit 0, 61 documents at or better than the
  baseline); the CLI's `irs_f1040` reading is `cmp`-identical to the one measured before the
  flag (its `--compare` still reads `47/51`, `39/54`), so the tree's reading did not change;
  `cargo test -p pdfextractor-pipeline` **29 passed, 1 ignored**; `cargo fmt --all --check`
  clean; `documentation_test` **4 passed** — the fixture's two tests became one, so
  plan.md's suite total moved **1,449 → 1,448**.
  Re-measurement: `crates/pipeline/src/lib.rs` was patched per variant, rebuilt
  (`cargo build -p pdfextractor-cli`) and restored bit-for-bit (`sha1` unchanged); each
  `--compare … -o /tmp/c24/<variant>.json` refused `irs_f1040`, and the restored tree's
  reading stayed `cmp`-identical to the one above.

### 2026-12-03

- **C24's row pinned on the real form.** `crates/pipeline/src/lib.rs` (`mod tests`):
  `the_filing_status_row_reads_its_neighbour_and_the_straddling_run` parses
  `test-data/real/irs_f1040.pdf` and finds the two widgets by their own boxes — `(6)`
  at **l148 y383** and `(5)` at **l169.6 y359** — then asserts, on the converted
  document, that the caption item covering each widget reads `Full-time student` and
  `(a) Yes`. The `(6)` box's own caption `Check if` ends at 129.25, **18.75 pt** to
  its left (0.75 past the 18 pt field gap), so the walk reads the next field's words;
  `(5)`'s run `(5) C heck if lived …` straddles the box, so no walk takes it and it
  reads `(a) Yes`. The hand-written `filing_status_row()` page and its ignored column
  target are gone; the real 18.75 pt geometry now pins both readings. The column
  reading's target — `Check if`, `Full-time student`, `Permanently and totally
  disabled`, one each — lives in this note's prose (C24 and `plan.md`'s C17b), not as
  an ignored test: an ignored failing test is not a gate, and it put the suite's
  ignored count out of step with `plan.md`, which counts the `preview_cost` bench and
  C17a's layout spec only. No reading code changed.
- **Checks.** `cargo test -p pdfextractor-pipeline --lib the_filing_status_row`
  **1 passed**; the pipeline suite **29 passed, 1 ignored** (the `preview_cost` bench);
  `cargo fmt --all --check` clean; `documentation_test` **4 passed** after plan.md's
  suite total moved **1,449 → 1,448** (the fixture's two tests became one). Clippy
  could not run over the change on this host: `-D warnings` stops in the untouched
  `pdfextractor-layout` crate (`too_many_arguments`, 2 errors), as it does on the
  unmodified tree.
- **C18 landed.** A legacy `.doc` read without LibreOffice reads its lists and its
  links now. `DocItem::Text` gained `marker` and `hyperlink`; `ParagraphFacts`
  reads `sprmPIlfo` (0x460B) and `sprmPIlvl` (0x260A) from a paragraph's
  properties, and the stylesheet reads the same two from each style's first UPX.
  The fixture's list tables name no style for a level (`PlcfLst`'s `rgistd` are
  `0x0FFF`, `PlfLfo`'s overrides `-1`), so the marker is the style's own name —
  `List Bullet` prints `\u{F0B7}`, `List Number` counts its place (`1.`, `2.`) —
  which is what the fixture's native twin states in its numbering. Its link is a
  `HYPERLINK` field and not a `0x080A` run (the character stream reads
  `\x13 HYPERLINK "https://example.com/filing" \x01\x14The filing\x15`), so the
  field's result is its own item with the URL. `crates/pipeline` passes both to
  `add_labeled_item_with_link`. Tests: `a_hyperlink_field_is_its_own_item_with_the_url`
  and `a_list_style_names_its_marker` in the doc parser (16 passed), and the
  fallback test asserts the four `list_item`s with `\u{F0B7}`, `1.`/`2.` and the
  link's URL. The bridge test still passes with LibreOffice present, so its
  whole-document comparison is unchanged. The suite total moved **1,448 → 1,450**
  for the two new doc-parser tests.
- **The C24 variants re-measured on the final tree.** Straddle **39/51** (precision
  34/56, form lines 29/359 → 34/408, rows only ours 20 → 26); midpoint: its rule is not
  in the tree (the script's reconstruction reads 30/51, not 46/51, so the earlier figures
  are not carried); owners **46/51** (precision
  36/57, rows only ours 20 → 21, agreement 99.9% → 99.9%, form lines 29/359 → 35/422,
  the grid **4 + 4** captions plus one `(6)` merge). Each was a temporary
  `checkbox_caption` built as the CLI and measured with `--compare … -o /tmp/c24/`
  on `irs_f1040`, then reverted (`sha1` unchanged, the tree's reading `cmp`-identical).
  The earlier record's figures are not carried anywhere: its code is not in the tree.
  The narrower claim (a widget wider than tall) was also re-measured: recall 47/51,
  precision 39/54, order 97.1% of 94 pairs, placed items 359 → 354 in 28 rows, 65 captions.
  No test or shipped code changed.
### 2026-12-04 — C19: PPTX slide transitions read, the rest deferred

- **A slide's transition is read.** `crates/pptx-parser` gained `Transition`
  (`effect` from the transition's first element child that is not `sndAc`,
  `direction` from its `dir` or `orient`, `speed` from `spd`, `advance` from
  `advTm`) and `Slide::transition`; `crates/pipeline` writes it as one notes-layer
  item in the ODP reader's text, `Transition: fade (speed slow, advance 2000 ms)`.
- **Pinned by its format suite.** `test-data/make_transition_pptx.py` authors
  `transition_deck.pptx` (the `q3_review.pptx` package with a transition on slide
  1); `a_transition_is_a_notes_item` reads page 1's notes items — the speaker
  notes first, then the transition — and the parser's two tests hold the effect,
  the direction, a transition with no effect and a slide with none.
- **The rest deferred, measured.** DOCX page size: the parser already reads
  `w:sectPr`'s `pgSz`, but every flow document publishes no pages (38 of the 62
  Docling references carry `"pages": {}`), and a page no block sits on is the
  claim bug 46 removed; `w:pgMar` margins are unread. Rotation: `BoundingBox` is
  `l, t, r, b, coord_origin` and `Provenance` is `page_no, bbox, charspan`, so
  Docling's model has no field for a rotation angle. Both are recorded in
  `plan.md`'s *Deferred*.
- Checks: `pdfextractor-pptx-parser` lib 33 passed, `a_transition_is_a_notes_item`
  1 passed, `documentation_test` 4 passed; the suite total moved
  **1,450 → 1,453** for the parser's two tests and the CLI's one.

- **C17a's lane model, built, measured, reverted.** A caption cell became a run of
  its own, lanes came from the bands with text down both sides, a line's lane from its
  centre and a lane change broke a paragraph; the ratchet said no — `tracemonkey`
  1,220 rows, placed items 41 → 23 in 16, ours-only 84 → 820, caption recall 1/12,
  corpus 7 documents worse — so it is not in the tree. The layout suite, `tracemonkey`
  and the corpus report are back at their baselines.

### 2026-12-04 — C19 closed: page margins and rotation stay deferred, decided

- **The decision: neither gets a field.** `w:pgMar` margins and a page's rotation
  angle stay in `plan.md`'s *Deferred* (C19 and B6), read again when Docling's
  model has somewhere to put them. The reason is the model itself, checked in every
  committed reference: a page is `size` and `page_no` only, `BoundingBox` is `l, t,
  r, b, coord_origin` and `Provenance` is `page_no, bbox, charspan`, so a margin
  or a rotation has nowhere to go in the model the output is compared against, and
  no reference publishes one for a format suite to pin. The size a DOCX does state
  stays a parser fact — `w:sectPr`'s `pgSz` read into `DocxDocument`, pinned by
  `reports_the_section_page_size` — and is not published: 38 of the 62 references,
  every flow document, publish `"pages": {}`, so a page no block sits on is the
  claim bug 46 removed, and an unread `w:pgMar` costs nothing while that holds.
- **Agreement fixed.** `plan.md`'s C19 row and `B6` still said slide transitions
  and the DOCX page size were *unread* (C19 landed the first, and the parser reads
  the second — it is the *publication* that is missing), and the README's
  flow-format row gave no reason for a margin or a rotation. All three now state
  the reasons above in the same words, the C19 exit check no longer asks for a
  field the schema refuses, and the rotation has its own README row.
- Checks: `documentation_test` 4 passed (the counts and reference markers in
  `plan.md` and the README are the tree's), `pdfextractor-docx-parser` lib 68 passed
  (`reports_the_section_page_size`, `reports_a4_page_size`),
  `flow_documents_report_no_page_and_pdfs_report_theirs` 1 passed. No code changed,
  so no golden and no ratchet moved.

### 2026-12-04 — C17b measured again: the caption's own boundary, refused

- Built the third reading: establish the lane a caption sits in from the page's
  blocks — their heights and common left edges — before any boundary, so a short
  line in a short lane with a sentence ended above it starts and ends its own
  item. Measured with the CLI rebuilt: `caption` recall **27/56 → 28/56**, ours
  57 → **59**, and **2 documents worse** by one one-sided row each
  (`math_layernorm` rows only ours 71 → 72, `math_seq2seq` 101 → 102). The
  ratchet refuses it, so it is reverted and the boundary reading stays out;
  `a_caption_in_its_own_column_is_its_own_item` stays ignored with these
  numbers, and `plan.md`'s C17b carries them.

- **The build.** A line that opens `Figure`/`Fig.`/`Table`/`Tab.`/`Listing`/
  `Algorithm` and stops short of its column's right edge starts and ends its own
  item, so the caption does not merge with the paragraph above it or the one
  below; a line that runs full width and opens the same way stays prose
  (`Figure 3 shows…` opening a paragraph is a sentence).
- **Measured, refused.** `caption` recall **27/56 → 28/56** (ours 57 → 67,
  precision 27/44 → 28/44) for **5 documents worse**: `tracemonkey` rows
  **432 → 438** (`differs` 139 → 142, `oursOnly` 84 → 89),
  `arxiv_attention` 97 → 100 / 117 → 120, `math_seq2seq` 119 → 123 /
  101 → 106, `math_layernorm` 79 → 81 / 71 → 73 and `math_gan` 88 → 90.
  `the_whole_corpus_compared_worst_first` named all five ("the corpus report
  is worse than the baseline in 5 place(s)"), so the rule is not in the tree:
  one caption for 22 one-sided rows is not a trade worth accepting.
- **What it says.** The caption's boundary is not the line's words and width:
  `Figure 3:` and `Figure 3 shows` differ by the column the line stands in,
  which is the lane model C17a measured and lost. The spec was pinned by
  `a_caption_in_its_own_column_is_its_own_item` (`#[ignore]`d) until
  2026-12-04, when it was dropped: these numbers, in this note and `plan.md`'s
  C17b, are what keep the reading.
- Checks: `pdfextractor-layout` lib **63 passed, 0 ignored**; the corpus
  report **11 passed** with the baseline restored (61 documents at or better);
  `documentation_test` 4 passed, the suite listing **1,455** tests (the
  `preview_cost` bench is the one ignored test left).

### 2026-12-04 — C25: `.doc` character properties read, a formatted headline is a heading

The deferred run-formatting gap is closed over the piece table. `PlcfBteChpx`
names the FKPs a run's `CHPX` lives on, and `sprmCFBold` and `sprmCHps` are read
there: a run's bold and the size it is set in. The piece table is what turns a
file offset into a character position, and that was where the reading had been
wrong: the piece's `fc` and an FKP's `fc` are in the same FC space, two to a
character for 8-bit text, so the halved byte offset the decoder uses mapped
nothing. A paragraph whose every run is bold and whose words are set above the
body's size is a `section_header`, the shape the DOCX reader reads (C21), gated
to a document that already names no heading — and the gate is the items read
rather than the stylesheet's definitions, because a style LibreOffice writes into
the table is not one the document uses.

New fixture `headline_in_formatting.docx` / `.doc` by `make_legacy_doc.py`: a
16 pt bold `Outlook` over 12 pt body text, no style naming a heading. Read with
`PATH=/nonexistent` it comes out a `section_header`, pinned by
`a_legacy_doc_reads_a_headline_by_its_formatting_without_libreoffice` in
`cli_test` and `a_headline_in_formatting_is_a_heading` in the parser's suite.
The brief pair's fallback test and its bridge comparison
(`a_legacy_doc_is_read_through_libreoffice_as_a_document`) hold to what they
said, and every other `.doc` fixture and the corpus ratchet are unchanged:
`caption` 27/56 and `section_header` 167/220 · 75.9%. The tree listed 1,457
tests, 155 of them end-to-end in `cli_test` (1,455 since the two caption specs
were dropped on 2026-12-04).

### 2026-12-04 — C26: the formatting carried beside the model, and into the Markdown

`sprmCFItalic` joins bold and size, so a run's emphasis is read whole from the
`CHPX` over the piece table. The paragraph's formatting — every run bold and
italic, the size its words are set in — rides on `DocItem::Text`, and the
pipeline puts it on `TextItem::formatting`, skipped when the document is
written exactly as `quote` is: Docling's text item has no field for it
(`extra_forbidden`), so the JSON is unchanged and the fact lives beside the
model. The Markdown writer sets a paragraph in `**…**`, `*…*` or `***…***`
from it; a size has no Markdown, and it is what already raises a formatted
headline.

The fixture gained a bold line *at* the body's size (`Directions held.`), so
the fallback writes `## Outlook` and `**Directions held.**` while the JSON
carries neither — pinned in the fallback CLI test and by the parser's
`DocFormat` assertions. The bridge comparison, the Markdown fixed points and
the corpus ratchet are unchanged. Reading the emphasis back and the same facts
in HTML landed in C28 (below), with the `**Notes:**` label a note
is written with would be read as emphasis on the note's first words.

### 2026-12-04 — C17b: the gap below a caption line, inert and reverted

Measured a boundary the ratchet had not seen: a line opening `Figure`/`Table`
starts its own item when the next line begins more than its own height below
it — a figure stands between the caption and the paragraph above it, where a
paragraph's last line is followed by its next paragraph at the leading. The
corpus report read exactly the baseline's `caption` **27/56** (ours 57), with
no document better and none worse: the boundary never cuts in these
documents, so it improves nothing and is reverted rather than shipped. The
three earlier C17b builds stay as recorded: the boundary alone (28/56, 5
documents worse), the lane build (28/56, 2 worse by one one-sided row each)
and the caption's own mark or picture (3 worse).

### 2026-12-04 — C17b closed: four builds measured, no working signal

The caption boundary the plan left open closes rather than being measured again.
Four builds stand against the ratchet, and every one either costs corpus
documents or changes no reading:

| Build | `caption` | ours | Cost |
|---|---|---|---|
| Boundary alone (short line, own column) | 28/56 | 67 | 5 documents worse |
| Lane from the blocks + sentence end above | 28/56 | 59 | 2 worse, one one-sided row each |
| Caption's own mark / the picture it names | 28/56 | 58 | 3 worse |
| Gap below the line | 27/56 | 57 | none — inert |

So the shape has no working signal in this corpus: the builds that cut cost
documents, and the one that costs nothing cuts nothing. A caption line here is a
full-width, justified, short line set at the body's size — geometrically the same
object a paragraph's last line is — so a reader cannot separate them without the
figure's picture or the text's own cue, neither of which the corpus gives.

The plan moves to its next in-scope item, C27: a DOCX run's *direct* bold and
size (`w:rPr`'s `w:b`/`w:sz`, where the paragraph's style names no heading),
which stands between `section_header` 167/220 and the reference's 220 with
`math_seq2seq` 10, `math_layernorm` 4, `math_gan` 3, `FloatingPictures.doc` 3
and one each on `dummy`, `irs_f1040` and `tracemonkey` still missing. C21's
style-based reader is the working signal it widens.

### 2026-12-04 — the ignored caption specs dropped

Both specs pinned a reading the ratchet refused: `a_caption_in_the_gutter_is_
its_own_item` (C17a) and `a_caption_in_its_own_column_is_its_own_item` (C17b).
They were removed rather than kept, because an ignored test reads as open work —
a promise that fails the day someone runs it — and the readings are kept where
they belong: the five numbers in `plan.md`'s C17a/C17b rows and in
`progress.md`'s two sections.

The suite went `1,457 → 1,455` tests (`cargo test --workspace --locked --
--list`), `crates/layout`'s lib reads **63 passed, 0 ignored**, and the one
ignored test left is the `preview_cost` bench (run by hand with
`--ignored --nocapture preview_cost`). The passing
`a_caption_beside_column_text_is_spliced_into_it` still pins today's splice.

### 2026-12-04 — C28: the emphasis read back, and the same facts in HTML

`sprmCFItalic`/`sprmCFBold` had reached the Markdown and stopped there: a
paragraph written `**…**` read back as its own words, and the HTML writer
dropped the fact. Both are closed. `read_emphasis` reads a paragraph whose
whole words sit inside `***…***`, `**…**` or `*…*` as bold, italic or both and
strips the marks, so the writer's output is its inverse and the Markdown round
trip holds. Mixed emphasis (`A **middle** mark`) is left as written, because
the model holds one format per item and claiming the whole paragraph bold would
widen it; headings, list items, code and formulas keep their words; and a
note's `**Notes:**` label is stripped as a label by `note_text`, so it never
reaches a paragraph — the label the HTML writer puts in `<strong>` stays the
label, not a formatting.

Measured end to end with the CLI on a scratch Markdown file (`-o -`):
`**Directions held.**`, `*softly spoken words*` and `***Both at once.***` came
back byte-identical in `--to md`; `A **middle** mark, and a price of $15,750.`
kept its marks and its dollars; `--include-notes` kept `> **Notes:** Say the
picture…` and the HTML wrote `<aside class="notes"><p><strong>Notes:</strong>`
with the words plain. The HTML wrote `<strong>Directions held.</strong>`,
`<em>softly spoken words</em>` and `<strong><em>Both at once.</em></strong>`.

Checks: Markdown fixed points **17 passed**, `pdfextractor-md-exporter` **130
passed**, `documentation_test` **4 passed** (the suite stays 1,455 — no test
added), `cargo fmt --all --check` clean. `cargo clippy --no-deps` on the
pipeline still refuses on a pre-existing lint: `convert_pdf` has eight
arguments (`crates/pipeline/src/lib.rs:763`), untouched by this change, so the
pipeline's clippy is reported as failing rather than claimed clean.

### 2026-12-04 — C29: the fixture generator keeps an unchanged pair

Running `test-data/make_legacy_doc.py` rewrote `brief.docx`,
`legacy_brief.doc` and `stamp_fields.doc` with nothing changed. The cause is
the clock, and it is in both halves:

- `brief.docx` — the generator's own zip writer: `python-docx` stamps every
  entry with the moment it was written, so the parts were byte-identical
  (compared entry by entry, `docProps/core.xml` included) while 108 bytes of
  the local headers differed (offsets 11–13 and 468–469, two entries' time).
- `legacy_brief.doc` — LibreOffice: the conversion writes its clock into the
  FIB, 8 bytes in two four-byte fields (offsets 2494–2497, 2506–2509).
- `stamp_fields.doc` — LibreOffice again, and by design: the footer's `DATE`
  and `TIME` fields are the conversion's clock, which is the whole point of
  the fixture.

So neither half could be compared by bytes. `write_pair` now saves the native
document into a scratch directory and compares its *parts* with the committed
pair (`package_parts`: each entry's bytes, never the header's clock), copying
both halves only when a part differs. `stamp_fields.doc` has no twin to
compare against, so it is written on a first run and left alone after, with
`--force` as the way to write it again; its docstring says why.

Measured: two runs in the tree left `git status` with the script alone; a
deleted `brief.docx`/`legacy_brief.doc` came back with parts equal to the
committed one (49,679 / 36,864 bytes); a script one paragraph longer rewrote
the pair with `document.xml` changed; `--force` rewrote `stamp_fields.doc`
(hash changed). `cli_test`'s `.doc` tests **6 passed** on the fixtures as
they are.

### 2026-12-04 — C30: a legacy `.doc` picture carries its own bytes

The deferred format gap: a `.doc` picture was a placeholder because the
OfficeArt blip records were not read. They are now.

The chain is `sprmCPicLocation` → a `PICF` in the Data stream (`lcb`,
`cbHeader`, then `mfp.mm` = `0x0064` for an OfficeArt inline shape) → the
drawing container → the shape's blip. Two of those steps did not hold in the
pair, so the reader does not follow them: `sprmCPicLocation` is a *paragraph*
sprm, not a character one, and the bytes after the `PICF` are a
`OfficeArtDggContainer` whose nesting varies with the producer. The blip
records are therefore scanned for, in order, and the k-th picture character
takes the k-th blip.

What the pair holds, byte for byte: the Data stream is **16,099 bytes**; the
only `0x0064` is the `PICF` at 168; the blip record is at 390 — instance
`0x46A` (JPEG), type `0xF01D`, length `0x3D55` — and its body is a
**15,701-byte JPEG** at 398 + 17 (`rgbUid1` and the tag). The instance's low
bit says whether a second `rgbUid` is there: 17 bytes or 33.

`DocItem::Picture` now carries `Option<DocImage>` (media type and bytes), the
pipeline writes the image beside the JSON (`pg1_N`), and the furniture
pictures still hold their place without pixels. Pinned by
`the_legacy_picture_carries_its_own_bytes_and_media_type` on the pair.

Checks: `pdfextractor-doc-parser` **16 + 13 passed**; the `.doc` CLI tests —
the bridge comparison, the fallback and the budget refusal — **6 passed**; the
corpus ratchet **11 passed**; `cargo fmt --all --check` clean. Clippy on the
doc-parser is clean; the pipeline still refuses on the pre-existing
eight-argument `convert_pdf`, untouched by this change.

### 2026-12-04 — C17b's floor: geometry is exhausted

C17b closes with a floor rather than another measurement. Four builds stand
against the ratchet, and between them they measure every shape a reader can
see from the page — the line's own width against its column, the lane a
caption sits in from the blocks, the mark it opens with or the picture it
names, and the gap below it. Each either cost documents (5, 2, 3) or changed
no reading (0), so no further geometric variant is measured: the boundary's
geometry is exhausted for this corpus.

The 20 missing captions stay missing — **18** today, **20** when this was
written. Nothing in the plan claims them: they stay in the report's missing
section (`caption` **18** of **503** reference items on no row of ours, not 20 of
559), which is where a consumer learns what these readers do not read. They are read again only when Docling's reference or the visual
comparison names a marker the corpus has — a caption's own column, a smaller
type, a box the figure states — and none of the four builds found one.

The plan moves to its next open item, C27: a DOCX run's own `w:b`/`w:sz` where
no style names a heading, against `section_header` 167/220 · 75.9%, with
`math_seq2seq` 10, `math_layernorm` 4, `math_gan` 3, `FloatingPictures.doc` 3
and one each on `dummy`, `irs_f1040` and `tracemonkey` still missing.

### 2026-12-04 — C27 was already landed; the next item is C31

Checked the plan's next open item before writing code for it: C27 named a
DOCX run's own `w:rPr` `w:b`/`w:sz` read beside its style, and that is
exactly what C21's reader does — `count_run` asks the run's own property
first and the paragraph's style second (`crates/docx-parser/src/parser.rs`).
So C27 needed no code; the row is recorded as covered by C21 rather than
measured again, and no test was added for a second reading of the same fact.

What B3 still misses is a *PDF* heading by shape: the seven documents still
short are PDFs (`math_seq2seq` 10, `math_layernorm` 4, `math_gan` 3,
`tracemonkey` 1, `irs_f1040` 1, `dummy` 1, `FloatingPictures.doc` 3). C31 is
the next item: read a line whose every glyph is bold and set above the body's
size from the text state (`/Font`, `Tf`/`Tr`) and raise it under C21's gate,
against `section_header` 167/220 · 75.9% with the missing section as the
first measurement.

Checks for this record: `documentation_test` 4 passed, `cargo fmt --all
--check` clean; no code changed, so no suite was re-run.

### 2026-12-04 — the blip scan is pinned by a two-picture fixture

The review's gap: a legacy `.doc` picture is found by scanning the Data
stream for OfficeArt record headers, and only the pair's one picture pinned
the scan — a scan that took one blip for both picture characters, or found
the second before the first, would still have passed.

`test-data/two_pictures.doc`, by `make_legacy_doc.py`, is that fixture: its
Data stream's first blip is a JPEG (at 222, instance `0x46A`, type `0xF01D`,
15,701 bytes — 15,684 after the `rgbUid` and tag), and the second is a PNG
(at 16,154, instance `0x6E0`, type `0xF01E`, 11,537 bytes — 11,520 after).
The scan already read them in that order, so the reader needed no change;
the gap was the pin.

`a_legacy_picture_carries_its_own_bytes_and_media_type` now reads both
documents: the pair's one picture stays a JPEG, and the fixture's two are a
JPEG and then a PNG, each with its own signature. The fixture has no native
twin, like `stamp_fields.doc`, because no bridge comparison reads it; it is
written once and only again with `--force`, the conversion's clock being in
its FIB.

The C30 row's 15,701-byte claim was the record's length rather than its
body; the row now states the body's 15,684 and the new fixture's two bodies.

Checks: `cargo test -p pdfextractor-doc-parser --locked --test
real_doc_test` **13 passed**, `documentation_test` **4 passed**, `cargo fmt
--all --check` clean. No code changed.

### 2026-12-04 — a PDF heading is read by its shape (C31)

The last measurable miss B3 named was a PDF heading the page states in its
text state: a paper sets a subsection in the bold face at the body's own size,
so neither the size rule (1.15 of the body) nor the numbering sees it. C31 is
C21's DOCX shape rule over the PDF: the font's own statement of weight makes
a string bold — `/FontDescriptor` `/Flags` bit 19 (ForceBold), `/FontWeight`
of 600 or more, or the face's name (`Medi`, `CMBX`, `Bd`/`Blk`/`Demi`, and
the plain `bold`/`black`/`heavy` words) — and text render mode `Tr 2` counts
as synthetic bold. A line is bold when every string shown on it is bold, after
the right-to-left pieces and the logical lines are merged, and the merge keeps
the flag.

A bold line at or above the body's size is a `section_header` and stands on
its own out of the paragraph beside it. "At" and not only "above": a page
drawn at a 0.996 scale reports a 10 pt heading as 9.96 pt over a 10 pt body
(`math_layernorm`'s `Order embeddings and skip-thoughts`), so the comparison
carries half a point of slack. A bold second line of a first-page title stays
the title, and a bold line below the body's size (a figure's label, a table's
header) stays text, and a caption is still a caption however it is set:
`ruled_table.pdf` sets both `Table 1. …` lines in the bold face at the body's
size, and the shape rule must not take them from the caption rule.

C21's gate is the document's: a PDF whose outline names headings keeps them,
and the face is not read. On the corpus that is what keeps `arxiv_attention`
(whose table headers are bold) and `math_layernorm` (whose bibliography
entries Docling calls headings) exactly as they were.

Measured on the corpus report: `section_header` **167 → 170/220 · 77.3%**,
ours **221 → 224** items with **169/200 · 84.5%** matched. Two documents moved: `math_gan`'s three misses now read (`Acknowledgments` and
its two `end for` lines), and `tracemonkey`'s four subsections split off the
body text they were merged with. The other 59 — `arxiv_attention`,
`irs_f1040`, `math_layernorm` and the rest — are byte-identical to before.

That last sentence is a measurement, not an inference from the ratchet, which
only says no document got *worse*. All 61 documents were converted into one
folder and handed to the CLI (`--ocr never`, `--parallel 4`) by the tree before
C31 (`3898f89`) and by the C31 tree in two separate runs, and the output
folders compared with `diff -rq`: exactly two files differ, `math_gan.json` and
`tracemonkey.json`, and the 59 others — sidecar pictures included — match byte
for byte. The same tree converted twice differs in nothing at all, so the
difference is C31's and the identical files are identical rather than merely
no worse. Inside the two, the change is the labels and the paragraphs they
split: `math_gan` relabels 3 items (194 texts either way: `paragraph` 147 →
144, `section_header` 11 → 14) and `tracemonkey` relabels 60 over 4 more items
(297 → 301) as the four subsections leave the paragraphs they were merged with.

The three follow-ups changed no corpus reading either: the C31 tree and HEAD
write identical JSON for all 61 documents, so the caption rule and the
uniform-size title guard cost nothing anywhere in the corpus. The ratchet
passes over 61 documents with no document worse.

Pinned by `a_bold_line_at_the_body_size_is_a_heading_by_its_shape`,
`a_bold_body_size_line_is_text_when_the_document_names_its_headings`,
`a_bold_line_below_the_body_size_stays_text`,
`a_bold_caption_at_the_body_size_stays_a_caption`,
`a_wrapped_bold_title_keeps_its_second_line` and
`a_font_name_says_whether_its_face_is_bold`. The caption rule was found by
the full gate's `the_ruled_table_fixture_reads_as_the_grid_its_rules_draw`,
which C31 had moved.

Checks: `cargo test -p pdfextractor-layout --lib` **68 passed** and its
`real_corpus_test` **6 passed**, `cargo test -p pdfextractor-pdf-parser`
**81** lib tests and all **13** integration targets passed,
`cargo test -p pdfextractor-ui --test corpus_report_test --locked --
--nocapture` **11 passed** (61 documents, no document worse), `cargo fmt --all
--check` clean. Clippy's `-D warnings` still stops on the pre-existing
eight-argument lints — `paragraphs_in` and `analyze_page_with_headings` in
layout (8/7, as at HEAD) and `convert_pdf` in the pipeline — untouched.

### 2026-12-04 — closing review: the full gate after C31

`scripts/test.sh --full` over the tree with C31 landed exits 0: **104 targets,
1,461 passed, 0 failed, 1 ignored** (`preview_cost`), no warnings, the Docling
oracle on, the corpus gate inside it (`section_header` 170/220 · 77.3% over 61
documents, no document worse) and `documentation_test` agreeing the suite holds
1,462 tests.

It found one regression C31 had introduced. `ruled_table.pdf` sets both its
`Table 1. …` captions in the bold face at the body's size, and the shape rule
took them before the caption rule could: the fixture read `title` and
`section_header` instead of two `caption`s. Caption-opening lines are now
excluded from the shape test (the break still stands them off the table), and
`a_bold_caption_at_the_body_size_stays_a_caption` pins it; the corpus report is
unchanged at 170/220 and the suite moved 1,461 → 1,462.

The in-scope cycles are all landed or measured into *Deferred*, so the plan is
closed apart from C20 (the owner's signed release) and the deferred list.
B3's remaining PDF headings are not a heading rule: `math_seq2seq` draws each
word's first capital a size larger than the rest, so its headings read
`A BSTRACT` and `N EURAL M ACHINE` — `pdftotext` reads the same spacing — and
the text match, not the label, is what misses. That spacing is the first
measurement of a future round.

### 2026-12-04 — a uniform-size first page has no title to suppress

The title-sized guard C31 added asked only whether a line was as large as the
page's largest text. On a page where the body is the largest text — every line
the same size — that is true of every line, so a bold heading in the upper
third was never split off its paragraph. The guard now also requires the page
to set something larger than its body, and the title rule requires it too: a
uniform page's first block is not a title merely for coming first.

Pinned by `a_bold_heading_on_a_uniform_size_first_page_is_read`; the layout
lib is **69 passed**, the corpus report is unchanged (`section_header` 224
ours, **170/220 · 77.3%**, no document worse) and the suite holds 1,463 tests.

### 2026-12-04 — the other two bold paths are pinned

C31's weight was pinned by the face name alone. The parser's
`a_font_descriptor_states_its_own_boldness` now holds `/Flags` bit 19
(ForceBold) and `/FontWeight` 700 to bold, and a regular weight with no
ForceBold to text, all with a non-bold `ArialMT` name so neither test can
pass through the name path. The content reader's
`a_render_mode_that_strokes_the_glyphs_is_bold` holds `Tr 2` to bold and
`Tr 0` back to plain text on a Helvetica run.

Checks: `cargo test -p pdfextractor-pdf-parser --lib --test content_test`
**82 + 4 passed**; the suite holds 1,465 tests.

### 2026-12-04 — a letter-spaced heading is read as small capitals (C32)

`math_seq2seq` sets every heading as a large capital followed by small capitals,
and read `A BSTRACT`, `N EURAL M ACHINE`, `1 I NTRODUCTION`. Every character was
there, so character agreement never noticed; the reference headings could not be
found by the Docling acceptance's text-anchored heading measure, because `A
BSTRACT` anchors to `ABSTRACT` and the reference is `ABSTRACT`.

The gap was the em arithmetic at a size switch. `line_advance` sums each glyph's
advance in em of the face that drew it, and a `Td` was divided by the *current*
size before the two were subtracted, so a jump that merely carried the small
caps' letter-spacing (0.049–0.063 em) came out as 0.18–0.24 em and earned a
space. The comparison is now in points (`drawn_pt`/`anchor_pt`), accumulated
only where the font declares `/Widths`: the average-width fallback is a guess
that the old code deliberately did not count as travel. A size-changing jump
that follows an uppercase letter and lands within `SIZE_CHANGE_GAP_EM` = 0.15 em
is the capital's own tracking. Measured on the corpus, the tracking is
0.049–0.063 em (and one 0.108 em before a closing parenthesis), while the
narrowest gap a producer really means as a word across a size change is
0.252 em. The uppercase letter is the guard: `math_batchnorm`'s `for k`,
`Figure 3: For`, `batch x`, `P.(3)` and `IEEE ,` are the same magnitudes after a
lowercase letter, a digit or punctuation and keep their spaces. The first draft
without that guard merged them, and the whole-corpus diff caught it before the
ratchet did.

Measured: `math_seq2seq`'s Docling heading recall **0 → 33 of 35 kept** (1 read
as body text, `The translation by the RNNencdec-50 is`; 1 not found — the title
line, which the page sets as a title plus a heading where the reference states
one). Corpus-wide **202 of 228** reference headings are kept (0.886), 8 read as
body text and 18 not found. The corpus report's label table pairs blocks by
position rather than by words and is unchanged at `section_header` **170/220 ·
77.3%**, so the rise is in the text-anchored measure rather than the label rate.

The ratchet passes over 61 documents with no document worse, and diffing every
document's output before and after finds exactly two changed files:
`math_seq2seq.json` (35 texts — every heading, the title split in two, and
`2.1 RNN ENCODER–DECODER`) and `tracemonkey.json` (4 texts: `NANOJIT ,` →
`NANOJIT,`, `INT .` → `INT.`, `F ORCES S TACKor` → `FORCESSTACK or`,
`JSFUNFUZZ ,` → `JSFUNFUZZ,`); `math_batchnorm.json` and the other 58 are
byte-identical. In the ratchet `math_seq2seq` reads `same` **54 → 84** and
`differs` **119 → 89**, and `tracemonkey` `same` **25 → 27** with `differs`
unchanged at 139 (rows 432 → 436). The baseline was regenerated: its diff moves
those two entries and also `math_gan` (`same` 30 → 33, `differs` 73 → 70), the
three headings C31 had already read and the earlier ratchet runs had passed
without writing down — every field that moved across the three documents is an
improvement or neutral, and no document gained a `differs`, a one-sided row or
lost a character.

Pinned by `tracking_after_a_larger_capital_is_not_a_space`,
`a_word_gap_after_a_capital_at_a_size_change_is_a_space` and
`a_small_gap_after_a_lowercase_letter_is_a_space`;
`LABEL_BUDGETS` tightens `math_seq2seq` **10 → 1**, and its row in
`test-data/golden/README.md` now names the one remaining demoted heading.

Checks: `cargo test -p pdfextractor-pdf-parser` **82 lib + 7 content passed**,
the corpus report **11 passed** (61 documents, no document worse), the Docling
acceptance **1 passed** (44 filtered, 148 s), `documentation_test` **4 passed**
at 1,468, `cargo fmt --all --check` clean. Clippy still stops on the
pre-existing eight-argument lints, untouched.

## 2026-12-04 — C33: the label half of C21's outline gate

C21's gate had been doing two jobs at once: a document whose outline names its
headings kept them, and the shape rule was not read at all — neither to label a
line nor to cut one out of its paragraph. Opening it whole was measured first,
and refused: `arxiv_attention` reflows (its 117 one-sided rows become 119, so the
ratchet fails) and `math_layernorm`'s three authors are labelled headings. The two
jobs are now separated: the gate still stops the **split**, so no paragraph moves,
and a bold block that is already its own item is labelled by its shape even when
the outline names headings. That is what the outline leaves out: it names the
numbered headings, not the supplementary sections `math_layernorm` sets in bold at
the body's size, nor `dummy`'s one line.

Measured on one binary, twice, with identical tables: `section_header`
**170 → 176/220 · 80.0%** (ours **224 → 234** items, matched
**169/200 → 175/207 · 84.5%**), the corpus ratchet **11 passed** with no document
worse, and the Docling acceptance **202 → 207 of 228** reference headings kept
(0.908) with **8 → 3** read as body text — `math_layernorm` **25 kept / 4 demoted
→ 29 / 0** and `dummy` found. Only three corpus JSONs differ: `dummy`,
`math_layernorm` and `math_seq2seq`, by ten labels and no text (three of
`math_layernorm`'s eight are its authors, and `math_seq2seq`'s is one more);
`dummy`'s Markdown (`## Dummy PDF file`), HTML (`<h2>`) and YAML
(`section_header` + `level: 1`) goldens are regenerated. The baseline records the
improvement — `dummy` `same` **0 → 1**, `differs` **1 → 0**; `math_layernorm`
`same` **82 → 85**, `differs` **79 → 76** — and `LABEL_BUDGETS` tightens
`math_layernorm` **4 → 0** and `dummy` **1 → 0**.

Pinned by `a_standalone_bold_line_is_a_heading_when_the_document_names_its_headings`
and `a_bold_line_the_outline_names_no_heading_for_is_not_cut_from_its_paragraph`
(the second sets a bold line flush with the body text inside a paragraph, which
stays prose).

Checks: `pdfextractor-layout` **70 lib passed**, the corpus report **11 passed**
(baseline regenerated, 61 documents), the Docling suite **44 passed** with the
tightened budgets and the oracle on (426 s), the Markdown goldens **17 passed** and
the format goldens **11 passed** after regeneration, `documentation_test` **4
passed** at 1,469, and `cargo fmt --all --check` clean.

## 2026-12-04 — the letter-spaced-capitals lead: already closed by C32

The next measured lead named `math_seq2seq`'s `A BSTRACT` / `N EURAL` as a
text-spacing defect. It was taken by C32 (`1130099`) and is not open: the reading
emits `ABSTRACT` and `NEURAL MACHINE TRANSLATION`, no document among the 61
readings contains `A BSTRACT` or `N EURAL` (the corpus JSONs were searched, not
sampled), and `tracking_after_a_larger_capital_is_not_a_space` passes. The
document's remaining reference-heading miss is not spacing: the page sets its
title as a title plus a heading where Docling states one heading, and Docling's
own reference prints `A BSTRACT`, so the text-anchored acceptance keeps **33 of
35** headings (1 demoted, 1 not found). No code changed; the corpus label table
and ratchet stand at C33's reading — `section_header` **176/220 · 80.0%** and
**11 passed** over 61 documents with no document worse.

## 2026-12-04 — C34: `math_batchnorm`'s six spliced headings, measured and set aside

The next measured lead named `math_batchnorm`'s six not-found reference headings
(`2 Towards Reducing Internal Covariate Shift`, `3 Normalization via Mini-Batch
Statistics`, `3.1 …`, `3.2 …`, `3.3 …`, `3.4 …`) and the guess that the algorithm
column splices into them. The guess is right about the symptom and wrong about the
cause: the reading already keeps 13 of the document's 19 reference headings, six are
not found and none is read as body text, and the six are **reading order**, not a
heading rule.

**The cause, measured in the PDF.** Two things, and neither is a label:

- The page is set in two columns **9.9 pt apart** (`pdftotext -bbox`: the left
  column's last word ends at 301.1, the right column's first begins at 311.0). Over
  the document's 9.96 pt body that is 1.1 em, under `RUN_GAP_EM`'s 1.5 em, so
  `runs_of` never cuts a row and the XY-cut never finds a corridor.
- The fonts are not embedded and declare no `/Widths` (`pdffonts`: `Times-Roman`,
  `Times-Bold`, `Times-Italic`, all `emb no`), so every span's box is the fallback
  estimate of `AVG_GLYPH_WIDTH` — 0.5 em per character. 686 lines of the eleven
  pages take that path. The estimate is a fifth too wide for Times: the line
  `not have to readjust to compensate for the change in the` ends at **301.1** in
  glyphs and at **351.0** in our box, 40 pt into the neighbouring column.

So every row of pages 2–11 reads as one line of *both* columns — `Fixed distribution
of inputs to a sub-network would We define Internal Covariate Shift as the change in
the …` — and a heading is spliced into the text beside it (`2 Towards Reducing
Internal` + the left column's fragment, with `Covariate Shift` on the next row), or
lost its second line to the algorithm's. `1 Introduction`, `4 Experiments` and
`4.2.1` survive only because the left column happens to be empty on their rows.

**What was built and measured, twice.**

*Variant A* — the page's gutter read from where a quarter of the rows open a second
run (`gutters_in`), each run marked with the gutter it was cut at, the run's box
clipped at the gutter so the XY-cut has a corridor, and `split_at_gutter` ahead of
`find_split` in the XY-cut. It works: heading recall for the document goes
**13 → 19 of 19** (all six found, none demoted), and the Docling acceptance with it
(**207 → 213 of 228**). It also over-splits: **312** items where the document has
196 and the reference 207, and the ratchet refuses — `math_batchnorm` `differs`
**86 → 105**, rows only ours **82 → 156**; `tracemonkey` rows only ours
**84 → 148**. The over-split is the estimated right edge: once a column is its own
leaf, "this line stops short while the next starts full" is decided against a
right edge that is ±10% per line, so paragraphs break line by line.

*Variant B* — the cut marked on the run and the box left honest (no clip), so a
column's paragraph measurement keeps the edge it had. The column then never
separates: a one-cell line whose estimated box straddles the gutter is a block the
split will not tear, so `split_at_gutter` refuses the page. Heading recall holds at
**13 of 19**, and the one rule that does fire — joining a wrapped heading's
indented second line when both lines are larger than the body — is worth nothing
here while costing `math_batchnorm` **86 → 88** `differs` and `tracemonkey`
**139 → 140** `differs`, **84 → 86** one-sided rows.

Neither variant is admissible under the standing gate (heading recall must rise,
the ratchet must pass, no document may be worse), so **no reading changed**: both
source files are back at `b5073f4`, the corpus JSONs are byte-identical, and the
corpus report passes — **11 passed** over 61 documents, no document worse. The six
headings stay in the report's missing section.

**What would unblock it.** The box, not the boundary: read the standard-14 metrics
when a font declares no `/Widths` (the standard 14 a viewer must supply metrics for),
so a line's box ends at its glyphs. That
turns both variants into measurements rather than estimates — the gutter cut can
then be judged on its paragraphs instead of on box noise. It is a parser change
with its own corpus measurement, not a finisher for this one.

**Checks.** The corpus report **11 passed** (61 documents, none worse) on the
reverted tree; the layout library **70 passed** with the first variant in place;
`math_batchnorm` and `tracemonkey` were converted and their reference headings
counted against Docling's JSON by the acceptance's own anchor (letters and digits
only, formulas excluded), which is how the 13 → 19 and 22 figures above were taken.

## 2026-12-04 — C35: `math_seq2seq`'s split title, joined

`math_seq2seq` was the last document whose one not-found reference heading was the
title. The page sets it as two blocks where Docling states one heading:
`NEURAL MACHINE TRANSLATION` and then `BY JOINTLY LEARNING TO ALIGN AND TRANSLATE`.
The cause is not the layout of the page — it is what each line reports about itself:

- Both lines are the same small capitals. `pdftotext -bbox` puts the capitals of
  both at y 81.6–97.0 and 101.6–117.0 (15.4 pt tall) and the small capitals at
  84.0–96.3 and 103.9–116.2 (12.3 pt).
- A line's size is the size of the string that opens it. The first line opens with
  `N`, a capital set larger, so it reports **17.22 pt**; the second opens with `BY`,
  which is set in the small capitals, so it reports **13.77 pt** over a 9.96 pt
  body. `size_changed` (half a point) therefore cut between them, and the two halves
  were labelled `title` and `section_header`.

**The rule.** A title's second line is part of the title when it stands under the
title-sized line at the same left edge, is still above the body's size, sits inside
the page's title third, and stands on the title's own leading (no more than 0.75 em
below it). A marker on the line still breaks it, because `starts_item` is checked
outside the suppressed breaks, so a numbered heading under a title is not its second
line — and the first page only, because a title exists only there.

**Measured.** The document's reference headings go **33 → 34 of 35** kept, **1 →
0** not found (the one demoted stays `The translation by the RNNencdec-50 is`, a
caption line Docling calls a heading); corpus-wide the text-anchored acceptance goes
**207 → 208 of 228** (0.912), 17 not found. The reading moves **one document**: the
whole 61-document corpus was converted by the tree before the change and by the tree
after it (`--ocr never`, the same flag the report uses), and `diff -rq` over the two
output trees names only `math_seq2seq.json` — **321 → 320** items, the two blocks
merged into one `title`, no text added or lost. The corpus ratchet **11 passed** with
every document at or better, and the baseline is **unchanged**: no floor moved
(`math_seq2seq`'s rows read 370 → 369 and its only-ours 101 → 100, a gain, and the
gate holds it at or better without an update). The panel's label table is identical
before and after — ours 233, `section_header` 175/220 · 79.5%, matched 174/206 —
measured on `b5073f4` and on this tree in the same session.

**One observation, recorded rather than acted on.** A `CORPUS_BASELINE=update` run
taken while the Docling suite was converting the corpus on the same machine measured
`arxiv_attention` at **333** rows against **331** in two idle runs, with a
byte-identical reading (`arxiv_attention.json` was in neither side of the corpus
diff). The baseline was restored rather than rewritten: the gate's numbers can move
by a row or two under that load, and a floor lowered from one such run would fail a
later idle one.

**Checks.** `pdfextractor-layout` **72 lib passed** (70 plus the two pins above); the
corpus report **11 passed** over 61 documents, every document at or better; the
Docling suite **44 passed** with the oracle on (372 s, `DOCLING_PY` set); the
Markdown and format goldens are untouched (`math_seq2seq` has none); `cargo fmt
--all --check` clean. Pinned by
`a_title_whose_second_line_is_set_a_step_smaller_stays_one_title` (the page's own
two sizes, joined into one `title`) and
`a_heading_below_the_title_is_not_its_second_line` (the same shape one title's
leading lower stays two items). `test-data/golden/README.md` records the new
acceptance (208 of 228, 17 not found) and `math_seq2seq`'s row.

## 2026-12-04 — C36: `tracemonkey`'s six headings, measured and refused

`tracemonkey` was the document with the most reference headings still missing after
C35: `Abstract`, `5.2 Register Allocation`, `6.4 Preemption`, `6.6 Correctness` and
`8. Related Work` not found, and `6.1 Calling Compiled Traces` held as body text.
All six have one cause, and it is not a label rule.

**The cause, measured in the PDF.** The page's **span boxes are twice as wide as the
glyphs they hold**. `pdftotext -bbox` puts the line `primarily algebraic identities
that allow DOUBLE to be replaced` at x 66.95–293.1, a 226 pt line; our span was
67.0–508.3, 441 pt. An instrumented trace of the content stream (a temporary print in
`advance!`, the `TJ` kern arm and the same-line `Td` arm) says why:

- The producer draws the line word by word and positions each next word with a
  same-line `Td`. `tracemonkey` gives `Td dx=142.70` before the small-capital
  `DOUBLE`; `line_advance += jump` added that jump **on top of** the advances already
  counted for the words drawn, so the pen's travel was counted twice.
- `jump = dx / font_size` is measured in the size of the run that *follows* the jump
  (7.17 pt small capitals) while `line_advance` is kept in em of the **line's** first
  size (8.97 pt), so that one jump alone counted 19.9 em for a 15.9 em move.
- The box is `line_advance * line_font_size`, so a run set in a smaller face had its
  advance counted in its own em and then multiplied by the larger line's size: the
  small-capital words (`DOUBLE`, `INT`, `FORCESSTACK`) each came out 25% too wide.

With the left column's lines reaching from 54 to 508 instead of 54 to 293, the 24 pt
gutter (left column ends at 293.1, right starts at 317.0) is covered by our own boxes,
no vertical band is left uncovered, and the XY-cut never splits the page. The page was
therefore read **column-interleaved by baseline**: `5.2 Register Allocation` was read
as the first half of a line whose second half is in the other column, and so was each
of the others. That is why five headings were "not found" — not lost, spliced.

A second, smaller cause stood behind it on page 8. The two-row table rule accepts two
aligned rows if either cell is short and one carries a number, and page 8 sets
`5.2 Register Allocation` (24 characters) beside `called as functions using standard
native calling conventions` (67). That two-row "table" spanned the page from 54 to
556.1 and blocked the column split on its own, even with the boxes right.

**What the two fixes measured.** The pen is counted in points (a `Td` sets the
position, advances add to it, and the width is the furthest the pen went), and a
two-row grid must be short entries on *both* sides. With them:

- `tracemonkey`'s reference headings go **22 kept / 1 demoted / 5 missing → 25 / 0 /
  3** (the three left are `Abstract`, `6.4 Preemption` and `8. Related Work`, which
  the reference writes as `RelatedWork` in one word), and the page's items go
  **321 → 479**, with page 8 read as four left-column leaves then four right-column
  ones instead of one interleaved leaf.
- Corpus-wide the headings held rise by three, **207 → 210 of 228** measured with the
  comparison's own anchor over the same 61 documents.
- Eight of the 61 readings move: `arxiv_attention`, `dummy`, `irs_f1040`,
  `math_batchnorm`, `math_gan`, `math_layernorm`, `math_seq2seq`, `tracemonkey`.

**The ratchet refused seven documents**, so no change was kept:
`arxiv_attention` rows that differ 97 → 112 and rows only ours 117 → 134 (and its form
pattern 1 → 3 pictures for 14 boxes), `irs_f1040` only-ours 20 → 59 with character
agreement 99.9% → 99.4% and placed items 359 → 352, `math_batchnorm` only-ours 82 → 86
and theirs 68 → 70, `math_gan` only-ours 88 → 95, `math_layernorm` differs 76 → 78
with 71 → 77 and 34 → 41, `math_seq2seq` differs 89 → 107, `tracemonkey` only-ours
84 → 169 and placed items 41 → 35. A paragraph-merge rule for the sizes inside the
body's band (a line opening on a 7.17 pt small capital is still 8.97 pt text) was
measured with them and moved `tracemonkey`'s only-ours 182 → 169 without changing the
verdict. A narrower variant — the jump made absolute, the width left in em — does not
separate the columns at all (page 8 still reads interleaved), so it recovers nothing.

All three edits (the parser width, the two-row grid, the band rule) are reverted; the
reading is byte-identical to C35's and the corpus report passes again. What the next
attempt needs is not the widths but the reading *around* them: with correct boxes we
emit one item per line where Docling has a paragraph, and `irs_f1040`'s form loses
0.5% of its characters, so the paragraph and table passes have to come with the widths.

**Also found, not fixed:** with the corrected reading the report itself panicked in
debug, `attempt to multiply with overflow` in `time_of_day` (`crates/ui/src/diff.rs`),
on a merged chart-label run of a dozen digits (`math_layernorm`'s
`100200300400500600700800`): the accumulator loops over the whole digit run before the
"more than two digits" guard rejects it. No reading at `16ef44a` produces such a run,
so the guard was reverted with the rest and is written down here instead.

**Checks.** The reverted tree is byte-identical to `16ef44a`: `pdfextractor-layout`
**72 lib passed**, `cargo fmt --all --check` clean, and the corpus report passes over
61 documents with no document worse. The measurements above ran the report the same
way (`cargo test -p pdfextractor-ui --test corpus_report_test -- --nocapture`), and
the corpus byte diff over all 61 documents converted both trees (`--ocr never`).

## 2026-12-04 — C37: a floor under the headings kept

The Docling acceptance prints the headings it holds for every document and
budgets the **demoted** ones, but nothing held the kept count. A heading we lose
outright is not a demoted heading: C32 joined the letter-spaced capitals that set
`math_seq2seq`'s `A BSTRACT`, and a regression there would splice a heading into a
body line — `headings_demoted` would stay exactly where it was, and the acceptance
would pass while a heading disappeared. C35's joined title had the same exposure
from the other side: nothing but the reader's memory kept `math_seq2seq` at 34.

**What was added** (`crates/cli/tests/docling_golden_test.rs`):

- `HEADING_FLOORS`, 23 `(stem, kept)` pairs at what this run measured, 207
  headings in all: `math_seq2seq` **34 of 35**, `math_layernorm` 29 of 29,
  `arxiv_attention` 29 of 30, `calibre_demo` 17 of 17, `drawing` 15 of 18,
  `math_gan` 15 of 16, `math_batchnorm` 13 of 19, `tracemonkey` 22 of 28,
  `irs_f1040` 5 of 6, and the rest as they read. A document not listed is held to
  none, so a document that starts keeping headings never trips the floor, and the
  figures may only rise.
- `Agreement::headings_missing`, so the failure can name what is gone: the
  comparison previously dropped a heading that was in neither a heading label nor
  body text without a word ("text agreement measures that loss already").
- The per-document note now reads `N heading(s) kept, M demoted, K not found`, and
  a document under its floor fails with `N reference heading(s) kept, X at the
  floor` and the headings that are missing or read as body text.

**Measured.** The suite with the floors in place: **44 passed** with the oracle on
(314.86 s, `DOCLING_PY` set, 61 documents) — every document meets the figure it is
held to, which is also how the table was checked against the comparison's own
count rather than against a script that copied its anchor. That the guard bites was
measured too: `math_seq2seq` raised to 35 by hand makes the comparison fail with
`math_seq2seq: 34 reference heading(s) kept, 35 at the floor` and the demoted
caption line named underneath; the file was put back at 34, and that exact
configuration is the one the 44-test run passed with.

`test-data/golden/README.md`'s budgets section now says what the floors are, why a
demoted budget cannot stand in for them, and where the figures come from.

**Checks.** `documentation_test` **4 passed**, `cargo fmt --all --check` clean, and
the Docling suite **44 passed** as above. No reading changes: the corpus bytes are
untouched, and this cycle adds no test to the suite count (the floors live inside
the comparison that was already there).

## 2026-12-04 — C38: `math_batchnorm`'s six headings, measured and refused

The six reference headings the document still misses are `2 Towards Reducing
Internal Covariate Shift` (p2), `3 Normalization via Mini-Batch Statistics` (p3),
`3.1 Training and Inference with BatchNormalized Networks` and `3.2
Batch-Normalized Convolutional Networks` (p4), `3.3 Batch Normalization enables
higher learning rates` and `3.4 Batch Normalization regularizes the model` (p5).
Each was measured, and none is a label rule or a missing line of text.

**What each one is.** Every one of the six shares its baseline with a line of the
**neighbouring column**, and the page's column gap is a consistent **9.8–10.0 pt**
(1.0 em of its 9.96 pt body):

| Heading | Page | Its row, left column | Right column |
|---|---|---|---|
| `2 …` | 2 | `not have to readjust to compensate for the change in the` (ends 301) | `2 Towards Reducing Internal` (starts 311) |
| `3.2 …` | 4 | `according to Alg. 1. Any layer that previously received` (ends 301) | `3.2 Batch-Normalized Convolutional Net-` (starts 311) |
| `3.4 …` | 5 | `size m and feature maps of size p × q, we use the effec-` (ends 301) | `3.4 Batch Normalization regularizes the` (starts 311) |

The gap is **narrower than the space between the heading's own words**: on
`3 Normalization via Mini-Batch` the words sit at 182.0→197.3 and 215.6→230.9,
15.3 pt apart. A gap threshold therefore cannot separate the columns here without
cutting the heading into its words, whatever the threshold is set to.

**Why the reader does not cut at all.** Worse than a wrong threshold, the row's
**cells overlap**. On page 4 at y=662.2 the row is two cells — the left line
`[72.0..346.0]` and the heading `[311.0..544.2]` — where the left line truly ends
at **301.0**. Its fonts declare no `/Widths` (C34 measured that), so its box is the
average of 0.5 em per character, and 58 characters at 9.96 pt come to 346 pt
instead of 301: 45 pt too far, past the gutter and into the heading.
`runs_of` asks whether `cell.left - previous.right >= break_at`, gets −35, and keeps
one run — which is why C34's variant B, marking the cut on the runs, recovered
nothing, and why the two columns read as one leaf.

**The three that wrap.** `3`, `3.1` and `3.3` are long enough to wrap inside their
column, and their second line (`Statistics` for `3`) is an item of its own: at
x=93, indented 21 pt from the heading's 72, on a row that also carries the right
column's formula (`BN γ,β : x1...m→ y1...m`). So the wrap is the same splice seen
from the other side, not a second cause — a rule that joins a heading to its second
line cannot fire while the row between them belongs to the other column.

**This cycle's attempt, and its null result.** A `heading_continuation` in the
paragraph loop — a heading's second line stays the heading when it is set at the
heading's own size (within 0.5 pt), at its left edge (within 6 pt) and directly
beneath it on its own leading (0.75 em), suppressing `bold_break` — was built and
measured: `math_batchnorm` stays at **13 kept of 19, 196 items**, the whole document
byte-identical. The rule never fires, for the reasons above. It was reverted.

**What it would take.** Two changes, in this order, and both are larger than one
measured cycle:

1. **The standard-14 widths** for fonts that declare no `/Widths` — the unblocker
   C34 named. Without it the left line's box runs 45 pt past where it ends and
   there is no gap at the gutter to cut at; nothing downstream can see the columns
   apart. This is a table of advance widths per face (Times, Helvetica, Courier and
   the two symbol faces), keyed by the base font name, used only where a font
   declares none.
2. **A run break at the page's own gutter** — 1.0 em here, under `RUN_GAP_EM`'s 1.5
   — because the gutter of this page is narrower than a heading's word space. That
   is the column signal C34 measured twice: clipping the run boxes at the gutter
   recovered all six headings (13 → 19 of 19) and over-split the page's paragraphs
   (196 → 312 items), and the ratchet refused it.

**Checks.** No reading changed: the tree is byte-identical to `3779d3f`,
`pdfextractor-layout` **72 lib passed**, `cargo fmt --all --check` clean, and the
Docling acceptance is unchanged (the per-document note and the C37 floor both read
13 kept for this document, which is what the floor holds it to). Not run this
cycle: the Docling suite again — no reading moved, so its numbers cannot move.

## 2026-12-04 — C39: the fourteen remaining headings, measured and refused

The reference still does not find fourteen headings: `math_batchnorm` 6,
`tracemonkey` 5 (and 1 demoted), `drawing.docx` 3. Each was measured, and they
have three different causes.

**`math_batchnorm`'s six** are C38's: the gutter is 9.8–10.0 pt, under the
15.3 pt between the heading's own words, and the row's cells overlap across it
because the fonts declare no widths and every box is the 0.5 em average
(`[72..346]` where the line ends at 301, beside a heading at `[311..544]`).

**`tracemonkey`'s five are inside tables.** A run of rows is a table when one cell
of a row is short (`MAX_CELL_CHARS` is 25) and the following rows line up — and on
this page the short cell *is the heading*:

| Our table | Rows | Cells | Heading |
|---|---|---|---|
| 0 | 5 | `Abstract` / `and is used for the application logic…` | `Abstract` |
| 3 | 2 | `5.2 Register Allocation` / `called as functions…` | `5.2 Register Allocation` |
| 4 | 4 | `The job of the trace recorder…` / `6.4 Preemption` | `6.4 Preemption` (right column) |
| 5 | 2 | `6.6 Correctness` / `call-threaded JavaScript…` | `6.6 Correctness` |
| 6 | 4 | `clock cycles by the number…` / `8. Related Work` | `8. Related Work` (right column) |

Each of those bands is the page's two-column layout, not a grid: the row is a
"table row" only because a heading is short beside a sentence. We build **7**
tables on this document; Docling builds **2**, and none of its tables holds these
strings.

**`drawing.docx`'s three are inside a table cell.** Table 1's cell is
`'Ведомости и МАЗАЙ Вкратце 13.04.2006,'` — two of the three headings joined in
one cell — and Docling itself emits those strings *both* as cells and as section
headers. The third, `Moody's присвоило корпоративный рейтинг «Саа1» компании Омск
Водоканал`, is a paragraph whose words are not the reference's at all.

**The cycle's rule and its measurement.** A table continues only into a row that
is a table row itself — `is_table_row(next)` in `groupings_in`, so a row of two
prose cells ends the run. Over the 62-document corpus **one document moved**,
`tracemonkey`, and nothing else at all:

| | kept | demoted | missing | items | tables |
|---|---|---|---|---|---|
| HEAD | 22 | 1 | 5 | 301 | 7 |
| with the rule | 26 | 1 | 1 | 305 | 3 |

`Abstract`, `6.4 Preemption`, `6.6 Correctness` and `8. Related Work` came back —
but **spliced with the neighbouring column's line**, because dropping the table
leaves the band as one leaf and the two columns' lines join:

- `'Abstract and is used for the application logic of browser-based productivity'`
- `'6.6 Correctness call-threaded JavaScript interpreter used in Apple's WebKit, and During development,'`
- `'clock cycles by the number of bytecodes executed in the base 8. Related Work'`

`5.2 Register Allocation` stayed a table: both its rows carry a short cell (the
heading, 24 characters, and `FASTCALL on x86).`, 17), and its section number
satisfies the two-row "carries a number" test. `6.1 Calling Compiled Traces`
stayed demoted, as before.

**Refused by the ratchet.** `the_whole_corpus_compared_worst_first` names it:

    tracemonkey: form line(s) placed: 34 row(s) for 41 item(s) → 35 row(s) for 42 item(s)

1 document worse, so the +4 headings are not a better reading of the page: they
are a spliced anchor in a band whose two columns were never cut apart. The change
was reverted; the tree is identical to `314e743`, `pdfextractor-layout` **72 lib
passed**, `cargo fmt --all --check` clean. The Docling suite was not run — the
ratchet refused first, and no reading was kept.

**What the three causes need.** The `tracemonkey` four and the `math_batchnorm`
six are the *same* missing thing: the two columns have to be **cut apart** at the
gutter, which needs the standard-14 widths first (C38's order). `drawing.docx`'s
three cannot be recovered by layout at all — their text is a table cell's, and
Docling recovers them by splitting the cell's paragraphs into headings, a rule
this reader does not have and should not invent from a cell.

### 2026-12-05 — the uniform-size heading, pinned on both rules

`7c6e590` guarded two places: the paragraph-splitting `title_sized` and the
label's `is_title`. Its test covered only the label, because the heading in that
fixture also stood far enough below the body to make a leaf of its own. The new
test sets the same bold 10 pt heading on the body's own leading under a
full-width line, where no size, indent, full-width or gap rule can split it: only
the bold shape can, and removing the `page_max > body_size` guard leaves the
heading in the paragraph above. `pdfextractor-layout` 73 passed; no reading
changed.

### 2026-12-05 — C34's over-split, tested with a Times-like average

C34 named the standard-14 widths as the unblocker and recorded the over-split as *the
estimated right edge*: "once a column is its own leaf, 'this line stops short while
the next starts full' is decided against a right edge that is ±10 % per line, so
paragraphs break line by line." Before building a width table, that claim was tested
with an average instead.

**What was built (and reverted).** Three temporary pieces: `PDFE_AVG_GLYPH` overrode
`AVG_GLYPH_WIDTH` for fonts with no `/Widths`; `page_gutter` found the x where a
quarter of the rows open a later cell (`311.0` on pages 2–9 of `math_batchnorm`);
and `runs_of` cut a run where a cell opens at that x, with the XY-cut forced through
the gutter at the top of the page. A `PDFE_NO_GUTTER` switch kept the baseline
readable from the same binary. All three were removed afterwards.

**Measured** (`math_batchnorm`, `--ocr never`, the acceptance's own anchor):

| fallback average | items | paragraph items | kept | missing |
|---|---|---|---|---|
| none (HEAD) | 196 | 147 | 13 | 6 |
| 0.50 em, gutter cut | 325 | 244 | 13 | 6 |
| 0.45 em, gutter cut | 332 | 249 | 13 | 6 |
| 0.40 em, gutter cut | 366 | 283 | 13 | 6 |

0.45 em is the Times-Roman average over its lowercase and space; 0.40 em is what this
document's glyphs actually average (`pdftotext -bbox`: a 229 pt line of 58 characters
at 9.96 pt).

**What it says.** The over-split does **not** come from the width estimate. Moving the
estimate to Times' average, and then to the document's own, makes the reading *worse*
(325 → 332 → 366 items), so C34's reading of its own numbers was wrong: the boxes are
why the gutter could not be *seen* (at 0.5 em a line's box ends 40 pt past it), not why
the page over-splits once it is cut. The fragments at 0.40 em are formula and algorithm
rows (`m ∂ Θ .`, `ℓ = F2(x, Θ2).`), short lines and headings — the cut's own work. And
an average cannot fix a per-line box at all: a 10 % deviation on a 500 pt line is 50 pt,
ten times `full_width`'s tolerance, so only per-glyph widths could ever make those
decisions exact.

**Caveat, stated plainly.** This kernel is a re-build, not C34's code (which was never
committed): it gives 325 items where C34 recorded 312, and it does not recover the six
headings where C34's variant A did (13 → 19). The comparison between averages was made
inside one kernel, so it answers the question it was asked, and reproduces C34's
direction — the cut fragments the document badly — without reproducing its exact
figures. The six headings now read *correctly* and in two pieces (`2 Towards Reducing
Internal` / `Covariate Shift`), so the remaining defect for them is that a wrapped bold
heading is still split in two, not reading order.

**Checks.** The tree is back at `HEAD` (both files restored, `git status` clean),
`pdfextractor-layout` **73 passed**, and no corpus reading changed — the experiment was
run against `math_batchnorm` alone, so the corpus report and the Docling acceptance
were not re-run.

### 2026-12-05 — C40: the standard 14's advances, built, measured and refused

C34 named the unblocker and C39's cheap test said an average cannot be it: only per-glyph
advances make a span's box end at its glyphs. So the advances were built.

**What was built.** `crates/pdf-parser/src/standard14.rs`: the URW base-35 AFMs
(`NimbusRoman`, `NimbusSans` — metric-compatible with Adobe's standard 14), eight
proportional faces for the codes 32..=126 plus Courier at 600 for every glyph. The face
is found from `/BaseFont` with the subset prefix dropped and the style read off the name
(`NimbusRomNo9L-Regu`, `Arial-BoldMT`, `Times-Italic`); `FontDecoder::standard_width`
answers `None` whenever the font declares widths of its own or the line holds a
character outside ASCII, and the caller keeps its average. Only the **box** width uses
the table; the pen's travel and the `Td` reading are untouched, so C36's finding is not
reopened.

**The byte diff.** 6 of the 61 documents change at all:

| document | items | kept headings |
|---|---|---|
| `math_batchnorm` | 196 → 210 | 13 → 13 (6 not found) |
| `arxiv_attention` | 284 → 284 | 29 → 29 |
| `basicapi` | 9 → 9 | 3 → 3 |
| `math_gan` | 194 → 194 | 15 → 15 |
| `math_layernorm` | 303 → 303 | 29 → 29 |
| `math_seq2seq` | 320 → 320 | 34 → 34 |

**No document loses a heading:** 207 kept before and after, 3 demoted, 18 not found.

**The ratchet refuses it, on one line.**

    math_batchnorm: rows that differ 86 → 102

The same document's other numbers move the other way in the same run: rows 272 → 264,
`same` 18 → 23, rows only ours 82 → 74, character agreement 99.997% → 100.0%. The sixteen
new `differs` are rows that used to be one-sided and now pair up and disagree — the
ratchet counts `differs` in one direction, and this is the trade it says may be accepted
on purpose with the baseline diff as the argument. That is a decision for the owner, so
the change is reverted and the trade recorded.

**Re-trying the column split with the widths in place.** C39's gutter cut, rebuilt on the
metrics instead of the average:

| reading | items | kept | missing |
|---|---|---|---|
| HEAD | 196 | 13 | 6 |
| metrics only | 210 | 13 | 6 |
| metrics + gutter cut | 342 | 13 | 6 |
| gutter cut, 0.5 em average (C39) | 325 | 13 | 6 |

So the widths do not unblock the split either: the page fragments further and the six
headings stay out. They now read *correctly* — `2 Towards Reducing Internal` and
`Covariate Shift` are two adjacent `section_header` items — which means the defect that
keeps them unfound is that **a wrapped bold heading is still cut in two**. That is the
next lead, and it is a layout rule, not a metrics one.

**Checks.** `pdfextractor-pdf-parser` **82 passed** and `pdfextractor-layout` **73
passed** with the change in place; corpus conversion of the 61 documents (exit 0); the
corpus report ran the whole ratchet (11 tests, 1 failure, the line above). The Docling
acceptance was not run: the ratchet refused first, and nothing was kept. The tree is back
at `HEAD` (`git status` clean, `standard14.rs` removed).

### 2026-12-05 — C41: the standard 14's advances, landed, with the baseline update taken

C40 measured the advances and left the decision to the owner: the panel got better,
the ratchet's one-directional `differs` refused it. The owner took the trade, so this
cycle lands the code, rewrites the baseline from a run, and runs the acceptance on top.

**The code.** `crates/pdf-parser/src/standard14.rs`: the URW base-35 advances (metric-
compatible with Adobe's Times and Helvetica to the unit) for eight faces, plus Courier at
600, over the codes 32..=126. `FontDecoder::standard_width` answers only for a simple
font with no `/Widths` of its own and only for printable ASCII; the face comes from
`/BaseFont` with the subset prefix dropped and the style read off the name; the flush in
`content.rs` uses the sum for the **box**, while the pen's travel and the `Td` reading
stay as they were (C36's finding is not reopened). Narrow and condensed cuts, faces
outside the fourteen, and non-ASCII text keep the average.

**What it changes.** 6 of 61 documents; heading totals identical to `HEAD` — **207 kept,
3 demoted, 18 not found**:

| document | items | tables | kept headings |
|---|---|---|---|
| `math_batchnorm` | 196 → 210 | 6 → 6 | 13 → 13 |
| `arxiv_attention` | 284 → 284 | 12 → 12 | 29 → 29 |
| `basicapi` | 9 → 9 | 0 → 0 | 3 → 3 |
| `math_gan` | 194 → 194 | 1 → 1 | 15 → 15 |
| `math_layernorm` | 303 → 303 | 6 → 6 | 29 → 29 |
| `math_seq2seq` | 320 → 320 | 2 → 2 | 34 → 34 |

`math_batchnorm` gains a **fourth real equation**. With an average glyph width the box of
`z = g (W u + b)` reached into the sentence beside it, and the reading held
`...unaffected by the scale of z = g (W u + b) its parameters...` as one paragraph. With
its own advances the equation has its own box: it is a `formula` item, and the sentence
reads `...unaffected by the scale of its parameters`. That is one equation more and one
sentence repaired, which is why the Docling suite's exact formula count had to move.

**The baseline, rewritten deliberately.**

    CORPUS_BASELINE=update cargo test -p pdfextractor-ui --test corpus_report_test

The diff is nine lines in two documents:

| document | rows | same | notation | differs | ours only | theirs only | joined |
|---|---|---|---|---|---|---|---|
| `math_batchnorm` | 272 → 264 | 18 → 23 | 3 → 4 | 86 → 102 | 82 → 74 | 68 → 46 | 16 → 31 |
| `math_seq2seq` | 370 → 369 | 84 | 7 | 89 | 101 → 100 | 26 | 26 |

The sixteen new `differs` are rows that used to be one-sided and now pair up: the
one-sided rows fell by 30 across the two counts, five more rows agree outright, and the
document reports **1.000** text agreement in the Docling run, the figure the panel rounds
to 100.0%. Nothing else in the baseline moved.

**The acceptance, and the pin it moved.** The first Docling run failed one test:

    math_batchnorm: 4 formula item(s), the count held is 3

`FORMULA_COUNTS` is exact by design, and the fourth formula is the equation above, so
the pin moves to 4 with the reason written beside it. The rerun after that:

    test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 333.77s

with `math_batchnorm` at 11/11 pages, text agreement **1.000**, 13 headings kept and 0
read as body text, 4 of Docling's 19 equation regions read as formula items.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-pdf-parser` **84 passed**
(including the two new `standard14` tests); the corpus ratchet **11 passed** against the
rewritten baseline; the Docling acceptance **44 passed**. Corpus conversion of the 61
documents exited 0. The heading totals were measured with the anchor script the corpus
test uses: 207 kept / 3 demoted / 18 not found, the same as `HEAD`.

### 2026-12-05 — C42: a wrapped bold heading is one heading

C40 and C41 left a finding rather than a fix: with the columns cut apart, `math_batchnorm`'s six missing
headings read correctly, each as two adjacent `section_header` items, and the anchor never matched.
This cycle asked the narrow question — does joining a bold heading's own second line raise heading
recall? — and answered it with a measurement.

**The rule.** `paragraphs_in` keeps a bold, heading-sized line together with the bold line directly
under it when

* it starts at the heading's own left edge, or up to three em in from it (a display block's second line
  is not always flush),
* the second line does not run past the first one's right edge — the shape a wrapped line has,
* the gap between them is within the heading's own leading (and a small overlap is allowed: the boxes of
  two lines set on the same leading touch or cross by a point or two),
* it is not numbered (`4.1 Activations over time` under `4 Experiments` is a heading of its own),
* and the first line is not the document title (`title_sized`).

Two supporting changes came with it. **A run's boldness is now its own cells'**, not its row's: a heading
set beside another column's body text shares its baseline with non-bold cells and was being reported
un-bold, which is exactly the flag this rule reads. And the heading-shape test (`heading_shaped`) is
separate from `bold_heading`, which the outline gate turns off: a document whose outline names its
headings still sets them in bold over two lines, and the join is about the shape, not the labels.

**What it changes.** One document: `irs_f1040`, at the same 151 items.

| reading | kept | demoted | not found |
|---|---|---|---|
| `HEAD` (C41) | 207 | 3 | 18 |
| this cycle | **208** | **2** | 18 |

`Presidential Election Campaign` was read as body text — a demotion — and is now a `section_header`.
That is the one heading the corpus gains, and no document loses one. The ratchet passes **11 of 11**.

**What it does not change.** `math_batchnorm` stays at 13 of 19 (210 items). Without the columns cut,
its two heading halves arrive with the other column's text spliced into them —
`…not have to readjust to compensate for the change in the 2 Towards Reducing Internal distr…` — so
there is no clean pair to join. The join cannot act before the cut exists.

**The columns, rebuilt and refused.** To measure the setting the finding described, C39's page-gutter
cut was rebuilt on top of this join: the widest blank band that both columns' text runs down, runs
split at it, straddling runs clipped to it, and a forced first split at the page's own level. It does
work on the headings:

| reading | batchnorm kept | batchnorm items | corpus kept / demoted / missing |
|---|---|---|---|
| `HEAD` | 13 | 210 | 207 / 3 / 18 |
| cut + join | **17** | 305 | 213 / 1 / 14 |

The two still missing are `3.1 Training and Inference with Batchnorm Networks` (its first line is drawn
in the same run as the algorithm box's `12: end for`) and `3.2 Batch-Normalized Convolutional Networks`
(its page's gutter is not detected — the full-width boxes cross more than half the page's prose rows).

The ratchet refuses all of it — six documents worse, on every row measure:

    irs_f1040: rows that differ 83 → 91, rows only ours 20 → 29, rows only the reference 24 → 26,
               form line(s) placed: 29 row(s) for 359 item(s) → 49 row(s) for 494 item(s)
    math_batchnorm: rows that differ 102 → 108, rows only ours 74 → 155
    math_gan: rows that differ 70 → 71, rows only ours 88 → 101
    math_layernorm: rows only ours 71 → 75, rows only the reference 34 → 35
    math_seq2seq: rows that differ 89 → 102, rows only ours 100 → 133, form item(s) placed: 12 → 10
    tracemonkey: rows that differ 139 → 143, rows only ours 84 → 176, form item(s) placed: 41 → 23

The cause is structural, and it is the reason the cut cannot be landed as a repair: clipping every run
that straddles the gutter also cuts the lines that **legitimately** span both columns — the abstract,
the algorithm boxes, the equations — and each of them becomes a left-column block whose text no longer
lines up with the reference. "Rows only ours" doubling is that: text the reference pairs with one block,
split into pieces that pair with nothing. Reverted. A column split that keeps spanning blocks whole is a
different change from this one, and it is not a one-line rule.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **73 passed**; the corpus ratchet
**11 passed** against the unchanged baseline; the Docling acceptance **44 passed** in 317.46 s; corpus
conversion of the 61 documents exit 0. The heading totals were measured with the anchor script the
corpus test uses, over the same 61 readings. `HEADING_FLOORS` was left at `irs_f1040`'s 5: the passing
Docling run prints its per-document lines only on failure, so its own count for the document was not
read, and a floor is a minimum.

### 2026-12-05 — C43: a wrapped heading across the gutter, measured and refused

C42 could not reach `math_batchnorm`'s six because their two halves arrive spliced with the other
column's text. This cycle asked the narrower question the finding pointed at: with **no** page cut, can
the heading's two lines still be joined across the gutter, and does the ratchet allow it?

**The rule measured.** A band in the middle of the page, at least 5 pt wide, with the page's own prose
running down both sides of it for a quarter of its height and no more than half its rows crossing it —
`math_batchnorm`'s own band is 9.8–10.0 pt at x 304.96–311.04 on page 2. A row that crosses the band is
cut into runs only where a **bold, body-sized or larger** cell sits on one side of it *and* the two sides
are set at different sizes; the heading's second line is then joined to the first by walking past the
lines that lie wholly on the far side of the band. Nothing else is cut: the abstract, the algorithm boxes
and the equations that span both columns stay in one run, which is what C42's clip got wrong.

**The measurement.** All six reference headings now read as one item each:

    '2 Towards Reducing Internal Covariate Shift'
    '3 Normalization via Mini-Batch Statistics'
    '3.1 Training and Inference with Batch- Normalized Networks'
    '3.2 Batch-Normalized Convolutional Net- works'
    '3.3 Batch Normalization enables higher learning rates'
    '3.4 Batch Normalization regularizes the model'

| reading | heading anchors held | batchnorm items |
|---|---|---|
| `HEAD` (C42) | 12 of 19 | 210 |
| gutter band + heading split + join | **18 of 19** | **208** |

The one still missing is the title, whose reference spelling is split by the page's own kerning
(`Training b y Reducing`), not a heading the paragraphing can reach.

**The ratchet refuses it, by one row in each of two documents:**

    math_layernorm: rows only ours 71 → 72
    tracemonkey: rows that differ 139 → 140, form line(s) placed: 34 row(s) for 41 item(s) → 44 row(s) for 51 item(s)

Three variants were measured before the refusal was recorded. Splitting **every** row that crosses the
gutter — the version that re-reads the page column by column — fragments the blocks that legitimately
span both columns and is refused on four documents: `math_batchnorm` rows that differ 102 → 104 and only
ours 74 → 115, `math_layernorm` only ours 71 → 90, `math_seq2seq` only ours 100 → 113, `tracemonkey`
rows that differ 139 → 156 with only ours 84 → 176 and placed rows 34 → 27. Restricting the split to
heading rows of a different size, and then putting back any heading that never wrapped (its joined line
is one row tall, not two), kept all six and still refused the same two documents.

The residue is not the heading rule: `math_layernorm`'s page 1 is a three-column author grid that the
reference holds as one block per author, and `tracemonkey`'s separated headings are ones its reference
does not have (C36's finding). Both are the page-level column model's business — a split that keeps
spanning blocks and gridded blocks whole, and places them between the two column flows — not a paragraph
rule's. Reverted; the tree is at `HEAD` (`39521f6`).

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **73 passed** on each of the
measured builds; the corpus ratchet **refused** (10 passed, 1 failed) with the two documents above;
nothing was committed but this record.

### 2026-12-05 — C44: the corpus's heading count, committed as a ratchet

C42's gain and C43's measurement were both judged by a script kept beside the run: count the
reference's headings a reading holds, document by document, and compare. `HEADING_FLOORS` in
the Docling suite pins the same figure, but for 23 documents and only under that suite; a cycle
that lost a heading in any other document had nothing to fail against. This cycle commits the
count, one entry per document, and holds every run to it.

**The file.** `test-data/golden/heading-baseline.json`, in the shape of `compare-baseline.json`:
a note, the `measured` block the row file already carries (`--ocr never`), and one entry per
document with two numbers — `kept`, the reference's heading items whose words one of our heading
items carries, and `theirs`, how many the reference wrote. The words are letters and digits only,
folded to lower case, three or more of them, which is the anchor rule the cycles quote: `2` on
its own is a section number, not a heading, and `Training b y Reducing` is the same heading as
`Training by Reducing`. The count is read off the comparison's own rows, so the number in the
file and the label line in the report are one measurement.

**The gate.** A document whose `kept` falls below the file fails the corpus test and names itself
and both counts:

    math_batchnorm: headings held 14 → 13 of the reference's 19

A rise is not a fall — the file is a floor, which is what lets C43's kind of gain pass on its
own — and a document whose reference now writes a different number of headings is a complaint
about the file rather than a fall, since the count would then be measured against a different
reference. A document this machine cannot measure (an image without OCR, a format only the bridge
reads) keeps what the file remembers, exactly as the row baseline keeps an unbridged document's
numbers. `HEADING_BASELINE=update` rewrites the file and does not touch `compare-baseline.json`:
accepting a row trade and accepting a heading count are different arguments, and the diff of each
file is the argument for its own.

**The measurement at `HEAD`** (`39521f6`, converted with `--ocr never`): **215 of 234** headings
held across 61 documents, with the documents that matter to recent cycles reading the same as the
plan quotes — `math_batchnorm` 13 of 19, `irs_f1040` 6 of 6, `math_layernorm` 29 of 29,
`math_seq2seq` 34 of 35, `README` 7 of 7. The report now prints the corpus-wide figure and the
five documents holding the least before the row table's ratchet runs.

**Checks.** `cargo test -p pdfextractor-ui --test corpus_report_test -- --nocapture` passes
(16 tests, 111 s); with `math_batchnorm`'s remembered count raised from 13 to 14 the same command
fails naming `headings held 14 → 13 of the reference's 19`, so the ratchet bites; the
`heading_floor` unit tests (5) pass, covering a fall, a rise, an unmeasured document and a
reference with no headings; `cargo fmt --all --check` clean. No push.

### 2026-12-05 — C45: the page-level column model, measured and refused

C42–C44 left `math_batchnorm`'s six headings unreachable because their two halves arrive spliced with the other
column's text, and C43's narrower join was refused by one row in each of two documents. This cycle built the model
both records pointed at: the page read as **bands**, not as a paragraph rule.

**What was built.** A band in the middle of the page is a column gutter only where the page's own rows say so: at
least a quarter of the text height on each side of it, at most half the rows crossing it, at least a quarter of the
rows standing on both sides, and each side opening at one left edge for half its lines. That last test is what
keeps `tracemonkey`'s figure pages out (its figure's labels open at 330, 335, 337, 425 — items 583 → 477 without
it) and `math_layernorm`'s centred equations from making a band. The page is then read as a sequence of bands: the
left column's blocks down the page, then the right column's, with every block that reaches across the band kept
whole and placed by its own y — the abstract, the algorithm boxes, a full-width caption. A run of such spanning
blocks is one group, not one each, so a title's or a caption's lines can still be joined into the paragraph they
are. A row is cut at the band only where the two pieces together fill half the page, so a figure's label at the far
edge is not torn from the line beside it. A page's masthead and its foot line are read across the page — they stand
in the margin and clear of the body, or their cells stand more than half a page apart — which is what lets
`irs_f1040`'s `Form 1040 (2025) · Tax and Credits · Page 2` stay one row and its small print one line. A heading set
bold at the right of a form line is its own item even though it shares the baseline with the line's label, which is
how `Presidential Election Campaign` is held. And a note's marker is not a form's line number: `5a Pensions and
annuities` is a digit, one letter and then the text, where `1https://…` is note 1 — without that rule the two lines
of the return read as notes (26 against the corpus's 23).

**The measurement.**

| reading | `math_batchnorm` headings | corpus headings | `math_batchnorm` items |
|---|---|---|---|
| `HEAD` (C44) | 13 of 19 | 215 of 234 | 210 |
| the column model | **19 of 19** | **222 of 234** | 347 |

`irs_f1040` holds 6 of 6 and `math_seq2seq` 34 of 35, and no document falls below its heading baseline.

**The ratchet refuses it, on rows:**

    math_batchnorm: rows that differ 102 → 115, rows only ours 74 → 192
    tracemonkey:    rows that differ 139 → 159, rows only ours 84 → 168
    math_layernorm: rows only ours 71 → 72
    math_seq2seq:   rows that differ 89 → 92

Read as a column, a leaf's right edge is the column's, so `paragraphs_in` reads a short line followed by a full one
as a paragraph's end — which is right for a page and wrong for a column, where the next line may open the next
paragraph of the same column. The reading is finer than the reference's: 347 items against 207, and an item the
reference does not have on a row of its own is a row only we have. Two wider variants were measured first and
refused harder — splitting every blank wide enough to hold a word (only ours 74 → 232 and 84 → 254) — and one
narrower, with no line split at all, keeps `HEAD`'s merging and loses `math_batchnorm`'s `2 Towards Reducing…`
(18 of 19) and `irs_f1040`'s `Presidential Election Campaign` (5 of 6).

**The residue** is not the model's band or its grouping but the paragraph rule's assumption that a leaf is a page:
`full_width`, the title's zone and the indent test all read the leaf's own edges. Landing the model needs the
column leaf to carry its column's width and its column's left edge, and `math_layernorm`'s author grid (one block
per author in the reference) will still be the second question.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **73 passed** and its corpus tests **6 passed**
(page numbers, footnotes, characters, pictures, boxes, order); the corpus ratchet **refused** (15 passed, 1 failed)
with the four documents above; the Docling suite was not run, because the row ratchet refused first. Reverted; the
tree is at `HEAD` (`0b94453`), and this record is the only change.

## C46 — the ratchet measures reading order (2026-12-05)

**Why.** C45's page-level column model was refused by the row ratchet, and the numbers that refused it were the ones
blind to what it fixes. Measured from the two readings' own JSON, compared with `diff::compare_documents` against
`test-data/golden/docling` (a scratch probe over the saved outputs, deleted after the measurement):

| document | reading | rows | oursOnly | theirsOnly | agreement | order |
|---|---|---|---|---|---|---|
| `math_batchnorm` | `HEAD` | 264 | 74 | 46 | 1.0000 | 0.9414 (105 pairs) |
| `math_batchnorm` | model | 378 | 192 | 23 | 1.0000 | **0.9696** (129) |
| `tracemonkey` | `HEAD` | 436 | 84 | 89 | 0.9908 | 0.8441 (168) |
| `tracemonkey` | model | 551 | 168 | 29 | **0.9947** | **0.9553** (193) |
| `irs_f1040` | `HEAD` | 212 | 20 | 24 | 0.9987 | 0.9683 (101) |
| `irs_f1040` | model | 210 | 15 | 25 | 0.9987 | 0.9729 (104) |
| `math_seq2seq` | both | 369 | 100 | 26 | 0.9995 | 0.9435 (193) |

So the model holds more of the reference's text (character agreement up), answers more of its items
(`theirsOnly` 89 → 29 on `tracemonkey`, 46 → 23 on `math_batchnorm`) and puts the blocks both readings have in the
reference's order far more often — and it is refused because its paragraphs are finer than Docling's, which only
`rows only ours` can see. The gate had nothing to say about the reading order it was arguing about.

**What landed.** `diff::Numbers` carries `order` (the share, `serde(default)` 1.0) and `order_pairs` (the pairs it is
a share of) beside `agreement`; `Numbers::worse_than` refuses a fall of the share once **both** readings have
`ORDER_PAIRS_TO_HOLD` (10) pairs or more, with the sentence `reading order 95.5% → 84.4% over 168 block pair(s)`.
Ten is the corpus table's own `MIN_ROWS_TO_RANK` line: two matched blocks score 0 or 100 and say nothing about a
reading. The baseline's note, `test-data/golden/README.md`'s list of the rules, and the panel/`--compare` gate pick the
rule up from the same function, so the three cannot drift.

**The baseline diff.** Two keys per document, and `irs_f1040` recorded at C42's reading — `same` 27 → 28 and
`differs` 83 → 82, an improvement C42 did not have to write down because the ratchet only refuses rises. No other
value moved; the twelve re-written lines are the note and the `agreement` lines that gained a comma.

**Checks.** `cargo fmt --all --check` clean; the corpus ratchet **16 passed** over 61 documents with
`CORPUS_BASELINE=update` (115 s) and **16 passed** against the file it wrote (113 s), headings included; `pdfextractor-ui`
**125 passed** with the new `a_reading_order_that_falls_is_a_regression_and_one_that_rises_is_not`; the compare mode
**17 passed**. `documentation_test`'s `documented_test_counts_match_the_test_list` still fails on this machine for its
pre-existing reason (`plan.md` says 1,471 tests, `--list` lists 1,479 — 1,480 with this cycle's test), untouched here.

**Not landed.** C45's model. The next cycle's question is its mirror verdict: a block of ours lying wholly inside one
item of the reference's is the same words cut the other way, and those are the 168 rows `tracemonkey` is refused on.

## C47 — the gutter join, re-landed (2026-12-05)

C43 measured this rule and was refused by one row in each of two documents; C45's page-level model was refused by the
rows those two documents cost. This cycle rebuilt the rule, and where it still costs a row it took the cost
deliberately, the way C41 took the standard-14 widths.

**What the rule is.** A *band* (`page_gutter`): a blank corridor in the page's middle half, at least 5 pt wide, with the
page's prose running down both sides of it for a quarter of the page's height, at most half the page's rows crossing it,
and at least a quarter of its rows with cells on both sides of it that do not cross — the last is what tells a gutter
from the ragged right edge of a single-column page (`math_batchnorm`'s page 11 has a 26 pt corridor at x 441 that passes
every other test). A *cut* (`heading_across` + `runs_of`): a row that crosses the band is cut into runs when one side of
it is wholly bold, set at the body's size or larger and set *larger* than the other side, which is not bold. A *join*
(`join_wrapped_headings`): a bold, heading-sized run set to the band whose next run on its own side is bold, the same
size and indented 0.6 em or more, with at least one run of the other column between the two, is the same heading — one
run with the two texts joined.

**What it took to make the cut mean something.** Three things, each measured rather than assumed:

* `Run.cut` — a row cut at the gutter is two columns' lines that share a baseline, so `paragraphs_in` must not merge its
  runs back into one visual line (the comment there says the cut already decided no column separates them), and the
  paragraph loop must break across the band. Without the flag the rule fires on every gap-split row a page already has,
  and `math_batchnorm` reads **465** items: a page read line by line, not paragraphs.
* `finish_run` took its **row's** size, and a row holds a 14.3 pt heading beside a 10 pt body line, so the body line was
  labelled a `section_header` by the size rule beside it — the Docling comparison refused exactly that (`not have to
  readjust …` read as a heading). A run's size is the largest of its own cells now.
* The join walks past the far-side runs only: a heading that did not wrap has no other-column line between it and the
  line under it, so nothing joins it (C42's rule is untouched).

**The reading.** All six of `math_batchnorm`'s reference headings are one item each:

    '2 Towards Reducing Internal Covariate Shift'
    '3 Normalization via Mini-Batch Statistics'
    '3.1 Training and Inference with Batch- Normalized Networks'
    '3.2 Batch-Normalized Convolutional Net- works'
    '3.3 Batch Normalization enables higher learning rates'
    '3.4 Batch Normalization regularizes the model'

| reading | `math_batchnorm` headings held | items | corpus headings |
|---|---|---|---|
| `HEAD` (C46) | 13 of 19 | 210 | 215 of 234 |
| gutter join | **19 of 19** | **210** | **221 of 234** |

No other document's heading count moves — the Docling comparison was read document by document, and `math_batchnorm` is
the only line that changed. Its item count does not move either: each heading row's other-column line becomes an item of
its own and each wrapped heading's two halves become one, which is a wash on this page.

**The baseline update.** The row ratchet refused four documents. Each was read against its diff and accepted:

    irs_f1040:      rows 212 → 210, same 28 → 30, differs 82 → 78, theirsOnly 24 → 23   (a gain: C42's heading, joined)
    math_batchnorm: same 23 → 33, differs 102 → 98, oursOnly 74 → 73, order 0.9414 → 0.9438
    math_layernorm: oursOnly 71 → 72, order 0.8439 → 0.8513    (its author grid read as one more item)
    tracemonkey:    same 27 → 33, theirsOnly 89 → 87, contained 63 → 48, order 0.8441 → 0.8492,
                    placed 34 → 44 rows for 41 → 51 items

`math_layernorm`'s single row is the tick C43 was refused on: the page is a three-column author grid that Docling holds
as one block per author and this reading holds as one more item. It was **taken, not fixed** — the argument is the same
one the rest of the diff makes (the document's own reading order rises 0.74 points in the same run) and the alternative
was the page-level model, which C45 measured and refused. `tracemonkey`'s placed rows rise with its placed items (34 for
41 items → 44 for 51), which the rate rule allows and the floor keeps.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **76 passed** (74 before, + this cycle's two) and its
corpus tests **6 passed** (330 s); the corpus ratchet **16 passed** with `CORPUS_BASELINE=update` (113 s) and **16
passed** against the file it wrote (113 s), and again after the heading floor rose (112 s); the Docling acceptance **44
passed** (318 s, and 329 s with the raised floor). The two pinned tests bite: with the join disabled
`a_heading_set_across_the_gutter_is_one_item` reads two items, and with the cut disabled it reads the heading spliced
into the other column's line. `HEADING_FLOORS` holds `math_batchnorm` at **19** and `heading-baseline.json` records it.
`documentation_test`'s `documented_test_counts_match_the_test_list` still fails on this machine for its pre-existing
reason (`plan.md` says 1,471 tests, `--list` lists 1,479), untouched here.

**Left open.** `tracemonkey`'s `contained` 63 → 48 is the other face of the cut: the reference's items that used to sit
inside one of ours are now our items inside them. That is the mirror verdict C46's record named — a block of ours lying
wholly inside one item of the reference's — and it is the next cycle's question, not this one's.

## C48 — the page-level column model, rebuilt on the band, measured and refused (2026-12-05)

C45 built the page model on C44's band and was refused by `rows only ours` on five documents. C47 then found the
band again, and this cycle rebuilt the model on the machinery C47 landed — the same band, the same `Run.cut`, the
same paragraphing — to ask the question C45 could not answer: does reading each column as its own flow reach
`math_batchnorm`'s headings *without* the tear that refused the row-level split?

**What the model is.** `crosses_the_band` cuts *every* row whose cell boundary falls inside the band, not only the
rows with a heading on one side. A page with a band stops being a set of XY-cut leaves and becomes one leaf: its
blocks are partitioned into left, right and spanning, and each column is handed to `paragraphs_in` as a flow of its
own — a column's lines share the column's own left and right edges, which is the whole point. Spanning blocks (a
title's lines, a full-width figure) are kept whole and placed by their own y: the ones above the columns first,
the ones between the two column flows between them, the ones below last.

**Three things it took to make the model mean something**, each found by measuring rather than by reading:

* *A flow is not "consecutive runs".* The first version grouped consecutive `Run` blocks, and since the left and
  right runs of a page alternate down the page, that merged both columns back into one flow: **526 items**, one per
  line, left and right alternating. Each column has to start a flow of its own.
* *The XY-cut has to go on such a page.* With every crossing row cut, the XY-cut's vertical splits fall between
  single runs (one leaf per row pair), so the paragraphing never sees a column's lines together — 526 items again,
  and 531 with one group and a single flow. The page is one leaf or the columns are never read as columns.
* *A form's heading is not at the page's band.* `irs_f1040` sets `City, town, or` to 304, then `State` at 335, `ZIP
  code` at 400 and `Presidential Election Campaign` at 473, while the page's band is at **314.8–335.2**: C47's
  `heading_across` was the only thing cutting that row, and a heading set at the body's size (not larger) beside a
  plain line is not what it looks for. `heading_beside` cuts a row whose one side is a heading end to end — wholly
  bold, at the body's size or larger — and whose other side has no bold in it at all, when the space between them is
  wider than a word space (0.4 em). A bold label opening a sentence is 3 pt from its text and is left alone.
* *A heading beside a line is not its continuation.* Inside a flow, `paragraphs_in` merged every run sharing a
  baseline, so the row's right side read `State ZIP code Presidential Election Campaign` as one paragraph. A bold
  run at the body's size or larger set more than 1.5 em past the run before it starts its own line.

**The reading.** All six of `math_batchnorm`'s reference headings are one `section_header` each — the row-level
split's goal — and they are whole *and* the column beside them is a paragraph: page 3's `vector, and X be the set of
these inputs over the training` opens a nine-line left-column paragraph instead of being nine items, which is what
C45 could not do.

| reading | `math_batchnorm` headings | `math_batchnorm` items | corpus headings | `irs_f1040` headings |
|---|---|---|---|---|
| `HEAD` (C47) | 19 of 19 | 210 | 221 of 234 | 6 of 6 |
| page model | **19 of 19** | **305** | **221 of 234** | **6 of 6** |

**The row ratchet refuses it — harder than it refused C45.** Six documents worse, against C45's five:

    irs_f1040:      rows only ours 23 → 27, placed 29 → 30 rows for 359 → 365 items
    math_batchnorm: rows only ours 73 → 153, rows that differ 98 → 109
    math_gan:       reading order 93.7% → 93.6%
    math_layernorm: rows only ours 72 → 75
    math_seq2seq:   rows that differ 89 → 92, reading order 94.4% → 91.6%
    tracemonkey:    rows only ours 84 → 199, rows that differ 139 → 157

Read as a column, the paragraph rule's question — does this line fill its leaf? — becomes *does it fill its column*,
and in a two-column paper almost no last line does, so paragraphs end one line early; and an equation set in
mid-column breaks the flow on both sides of it. Our items go **210 → 305** on `math_batchnorm` (a reference of 207),
**292 → 517** on `tracemonkey`, **304 → 308** on `math_layernorm`, **194 → 185** on `math_gan` and **150 → 133** on
`irs_f1040`. Read as one page, the model also loses what the XY-cut kept apart — a heading in its own box, a figure's
caption, a table's note — which is where `math_seq2seq`'s reading order goes: its two-column pages interleave the
columns' floats.

The residue is the one C45 named, sharper now that the columns themselves are right: **the paragraph rule assumes a
leaf is a page.** Handing a column over as its own flow changes the edges the rule reads but not the rule, and a
column needs a different test — one that knows the column's lines are ragged *because* the column is narrow, and that
an equation between two sentences does not end the paragraph. That is the next cycle's question, not this one's.

**Checks.** `cargo fmt --all --check` clean; the tree is reverted (`git checkout -- crates/layout/src/lib.rs`), so
`HEAD`'s reading is what a checkout gives; `pdfextractor-layout` **76 passed** and the corpus ratchet **16 passed**
(114 s) on the reverted tree — the same numbers C47 committed. The Docling acceptance was **not** re-run: nothing
landed, and its 44 of 44 at `HEAD` (C47) is the state the tree is in.

## C49 — the page-level column model without a cut, measured and refused (2026-12-05)

C45 and C48 both refused a page model that cut rows at the band: the cuts reached `math_batchnorm`'s headings but tore
the abstract and the algorithm boxes with them. This cycle took the other shape — **split the page into left, right
and spanning blocks and cut nothing** — and measured the question C43 raised: does the heading ratchet hold 18 of 19
(or 19 of 19) on `math_batchnorm` when the join comes from the columns rather than from a cut?

**What the model is.** `column_groups` takes the page's own blocks and puts each on the side its box stands (`side`
— wholly left of the band, wholly right, or `None` for one that reaches across), then reads the page as: the spanning
blocks above the columns, the left column, the spanning blocks between the two flows, the right column, the spanning
blocks below. Each column is one group handed to `paragraphs_in`, so a column's lines are read on the column's own
left and right edges. Nothing is cut: a title's lines, the abstract and an algorithm box are one block each and are
placed by their own y. The only cut left is C47's `heading_across`, which cuts a row only where a heading is set
across the band, and `join_wrapped_headings`, which joins that heading's second line back across the other column's
line.

**Two guards the measurement forced**, both carried over from C48:

* `heading_across` did not cut `irs_f1040`'s form row, so `Presidential Election Campaign` was lost (6 → 5 of 6). A
  form sets its heading at the body's size, 5 pt past `ZIP code`, so the size rule says nothing: the row is also cut
  when its **right** side is a wholly bold box at the body's size, its left side has no bold at all, and more than a
  word space stands between them. Scoping it to the right side is what C38's rule needs — a bold line *inside* the
  left column is a sentence with bold in it, and `a_bold_line_level_with_the_column_beside_it_is_not_cut` refused the
  wider version of the rule in the same run.
* Inside a flow, `paragraphs_in` merged every run sharing a baseline, so the same row still read `State ZIP code
  Presidential Election Campaign`. A bold body-size run set more than 1.5 em past the run before it starts its own
  line.

**The reading.** The heading ratchet passes, with a rise and no loss:

| reading | corpus headings | `math_batchnorm` | `irs_f1040` | `tracemonkey` |
|---|---|---|---|---|
| `HEAD` (C47) | 221 of 234 | 19 of 19 | 6 of 6 | 22 of 28 |
| column model | **222 of 234** | **19 of 19** | **6 of 6** | **23 of 28** |

And nothing is torn to get there: `math_batchnorm`'s abstract and its algorithm lines are whole blocks, which is the
thing the row cut could not promise.

**The row ratchet refuses it — six documents, the same pattern as C45 and C48.**

    irs_f1040:      rows only ours 23 → 27, placed 29 → 30 rows for 359 → 365 items
    math_batchnorm: rows only ours 73 → 152, rows that differ 98 → 116
    math_gan:       reading order 93.7% → 93.6%
    math_layernorm: rows only ours 72 → 74
    math_seq2seq:   rows that differ 89 → 93, only ours 100 → 104, reading order 94.4% → 86.9%,
                    placed 12 → 11 items in 8 rows
    tracemonkey:    rows only ours 84 → 170, rows that differ 139 → 161, placed 51 → 42 items in 35 rows

Our items: `math_batchnorm` 210 → 305, `tracemonkey` 292 → 490, `math_layernorm` 304 → 309, `math_seq2seq` 320 →
333, `math_gan` 194 → 185, `irs_f1040` 150 → 133 — against references of 207 and 292.

The mechanism is the one C45 and C48 named, now isolated: read on a column's edges, the paragraph rule's "does this
line fill its leaf?" asks whether a last line fills a *column*, which almost none do, and an equation set in
mid-column breaks the flow on both sides. Removing the row cuts does not help that at all, because the cuts were
never the thing that made the paragraphs — the edges were.

**Why it was refused rather than taken as a deliberate update.** C47 took an update for four documents because the
heading gain was six headings on the document the rule was built for. Here the gain is **one** heading, and it is on
`tracemonkey`, the document that pays the most for it (84 → 170 rows only ours, 292 → 490 items). `math_seq2seq`'s
reading order falls 7.5 points, and C46's rule is that a fall in reading order is a regression, not a trade to be
argued. The heading ratchet passing with a rise is what makes this a real measurement rather than a failure — but the
row ratchet is the one that keeps the reading honest, and it refuses.

**Checks.** With the model in the tree: `pdfextractor-layout` **76 passed** (its two gutter tests green, with the
right-side scope of the form rule); the corpus report **222 of 234** headings with the heading ratchet passing and the
row ratchet naming six documents; `HEADING_BASELINE=update CORPUS_BASELINE=update` confirmed the one rise
(`tracemonkey` 22 → 23) and both baseline files were restored. The tree is reverted to `HEAD` (`5f23cf1`), where
`pdfextractor-layout` **76 passed** and the corpus ratchet **16 passed** (112 s). The Docling acceptance was **not**
re-run: nothing landed. One thing the checks taught: the corpus report measures
`target/debug/pdfextractor-cli`, so a revert needs `cargo build -p pdfextractor-cli` before the ratchet is read again
— the first post-revert run measured the model's own binary (222 headings, six documents worse) while the source was
already `HEAD`'s, and the run after the rebuild read 221 with the ratchet's 16 passing.

## C50 — what "rows only ours" actually are, on three documents (2026-12-05)

C45, C48 and C49 were each refused on `rows only ours`, and each time the number was argued rather than read. This
cycle read it: every row our reading has and the reference has not, on `arxiv_attention`, `math_gan` and
`tracemonkey`, by label, by page and by what its words are — before any fix, so that the next cycle fixes the cause
that is biggest rather than the one that is nearest.

**How it was read.** `diff::compare_documents(ours, reference)` returns the rows, so a throwaway example
(`cargo run --example ours_only`) printed each `Verdict::OursOnly` row with its label, page, length and text; the
reference is `test-data/golden/docling/<document>.json` and ours is the CLI's JSON, which is what the corpus report
compares. Each row was then sorted by its words against the reference's own items:

* **a piece of a reference item, verbatim** — the row's text is inside one reference item's text, so we split it;
* **the reference's words, but no single item holds them** — every word (80% or more) is in the reference's
  vocabulary and no one item holds the row's words: we cut the item at a place the reference did not, or glued two
  of its items into one row (29 rows hold *another* reference item's opening in the middle of the row, which is a
  glue beyond doubt);
* **a label or a number** — twelve characters or fewer;
* **words the reference does not hold at all** — the reference has nothing with these words;
* **an equation the reference holds as a formula** — `=`, `·`, `−`, `∑`.

**The three documents, 289 rows only ours at `HEAD`:**

| document | rows only ours | piece of an item | cut or glued | label or number | not in the reference | equation |
|---|---|---|---|---|---|---|
| `arxiv_attention` | 117 | 47 | 34 | 17 | 13 | 6 |
| `math_gan` | 88 | 20 | 26 | 20 | 18 | 4 |
| `tracemonkey` | 84 | 16 | 52 | 16 | 0 | 0 |
| **all three** | **289** | **83** | **112** | **53** | **31** | **10** |

**The biggest systematic cause: the item boundary — 195 of 289 rows (67%) hold the reference's own words and are
one-sided only because the boundary between items falls elsewhere.** No text is missing and nothing is misread in
those rows. It appears in two directions, and each document shows one more sharply than the others:

* **`arxiv_attention` — we split where the reference has one item (81 of 117).** Pages 11 and 12 alone give 48 rows:
  the bibliography. The reference holds one entry as one 149-character item
  (`Dzmitry Bahdanau, Kyunghyun Cho, and Yoshua Bengio. Neural machine translation by jointly learning to align and
  translate. CoRR, abs/1409.0473, 2014.`); we hold it as three rows, so the entry's second and third lines are rows
  only ours — `machine translation. CoRR, abs/1406.1078, 2014.`, `preprint arXiv:1610.02357, 2016.` and one per
  entry on both pages. Page 9's 15 rows are the same shape in a table's cells, page 5's 14 the same in a caption's
  wrap, and page 1's 9 are the author block: the reference holds each name as its own item, we hold four names glued
  into one row (`Ashish Vaswani∗ Noam Shazeer∗ Niki Parmar∗ Jakob Uszkoreit∗`) and the rest one per row.
* **`tracemonkey` — we glue where the reference has two items (52 of 84, 62%).** Pages 8, 11, 14 and 2 give 36 rows
  of prose joined to the next region's text on the same baseline: `Every compiled trace contains all the guards
  (checks) required4 for (var k = i + i; i < 100; k += i)` is a body line glued to the code box beside it, and
  `Function inlining. LIR traces can cross function boundariestrace activation record` is two regions' lines welded
  at a word (`boundaries`+`trace`). Page 7's 16 short rows are the trace-tree diagram's labels (`i1` … `i7`,
  `Outer Tree`, `(a) (b)`), which the reference does not emit as items at all.
* **`math_gan` — both, on one page (46 of 88).** Page 7 gives 30 rows: a model-comparison table read cell by cell and
  glued across cells (`discriminator with and power of the generator. reconstruction Helvetica. generation Learned
  MCMC-based` is four cells of two rows in one row of ours), and page 3's 14 rows are Figure 1's labels and caption
  merged with its equation (`minmaxV (D, G) = Ex∼pdata(x)[log D (x)] + …` as a paragraph). Pages 8 and 9 are
  bibliography continuations again.

The remaining third is small and of different kinds: 53 rows are labels and numbers twelve characters or fewer (the
trace-tree diagram's `i1`…`i7`, `(a) (b) (c) (d)`, `(no image)` pictures, table figures), 31 rows hold words the
reference does not have at all (`math_gan`'s comparison table's cells, `arxiv_attention`'s table on page 9), and 10
are equations the reference writes as formula items.

**What this names for the next cycle.** Not "read more text": two-thirds of the surplus is the paragraph and item
boundary, and the two forms want opposite fixes — a *wrap rule* for items the reference holds whole and we hold a
line at a time (bibliographies, abstracts, captions in narrow columns — the `arxiv_attention` shape, 83 rows
verbatim), and a *cut rule* at the boundaries a page draws between two things that share a baseline (a code or figure
box beside the prose, a table's cell grid, a figure's labels — the `tracemonkey` and `math_gan` shape, 112 rows).
The bibliography alone is 48 rows on one document's two pages, and it is the cheapest: the reference's own label for
it is `reference`, its lines are the same size and its left edge is fixed.

**Checks.** No source change was kept: the throwaway example was removed after the run, the tree is at `HEAD`
(`f07bb85`) with `git status` clean, and the numbers are read from the CLI build of that commit against the
committed Docling references. `pdfextractor-layout` and the corpus ratchet were not re-run: nothing landed, and this
cycle is a reading of the ratchet's own numbers (`arxiv_attention` 117, `math_gan` 88, `tracemonkey` 84 rows only
ours, which is what `compare-baseline.json` holds for them).

## C51 — the paragraph rule made column-aware, measured and refused (2026-12-05)

C45, C48 and C49 each refused the page-level column model on `rows only ours`, and each named the same residue: the
paragraph rule asks "does this line fill its leaf?" of a column's lines, and a leaf is not a page. C50 then read the
surplus and found two-thirds of it the item boundary in two directions. This cycle changed the rule instead of the
model, on the two shapes those records named, and asked whether the column reading can land without the row cost.

**What was built.** Three changes, all inside `paragraphs_in`, none of them a new grouping:

* *Fullness is measured against the line's own column.* `column_edge` reads the page's existing gutter (`page_gutter`,
  C47) and compares a line left of the band with the left column's prose edge and a line right of it with the right
  column's, where before every line was compared with the widest line of the leaf. A leaf that holds both columns
  therefore had one "full" width — the page's text — so no line of the left column could ever be full. The edges are
  read off prose only, so an equation set past the column does not move them either.
* *The left margin is the edge most of a group's lines start at*, not the leftmost one (`common_left`), so one hanging
  indent, outdented marker or centred display no longer makes the rest of the block read as indented.
* *An equation inside a column does not break the flow.* `in_flow` is a formula line standing wholly on one side of
  the gutter; `formula_break` and `ends_paragraph` both leave it where it is, so the prose above and below it stay one
  paragraph. On the page reading these equations were never seen on their own — each shared its baseline with the
  other column's line and was merged into it — which is what C48 recorded as "an equation in mid-column breaks the
  flow on both sides".

**The measurement.**

| reading | headings | documents refused | the cost |
|---|---|---|---|
| `HEAD` (C50) | 221 of 234 | — | — |
| both rules | 221 of 234 | 5 | `math_batchnorm` theirsOnly 45 → 47; `math_gan` order 93.7% → 93.5% (84 pairs); `math_seq2seq` 94.4% → 94.3% (193); `irs_f1040` 96.8% → 96.8% (97); `tracemonkey` theirsOnly 87 → 90, order 84.9% → 84.9% (167), placed 51 → 48 items in 41 rows |
| fill half only | 221 of 234 | 4 | the same four, `math_batchnorm` not among them |

`pdfextractor-layout` passes **77 tests** with the change in the tree, including the new
`an_equation_set_inside_a_column_does_not_break_its_flow`; no document loses a heading; and **no document is refused
on `rows only ours`** — the number C45, C48 and C49 each paid 152, 170 and 192 rows on. Measured apart, the equation
half alone accounts for `math_batchnorm`'s two rows only the reference and for nothing else, so each half is refused
on its own rather than one hiding the other.

**Why it was refused rather than taken as an update.** The heading count does not move: 221 of 234 before and after,
where C47's deliberate update was argued with six headings on the document the rule was built for. What the change
gives up is four to five rows of the reference's answer, and C46's rule is that a fall in reading order is a
regression and not a trade. There is nothing on the other side of the argument to weigh against them.

**What this says about a fourth attempt at the model.** The paragraph rule *was* the bulk of the measured cost: the
+80/+200 `rows only ours` of C45, C48 and C49 do not appear, and the entire regression is 1–3 rows per document
instead of 152 and 170. But the direction has changed — with columns read on their own edges, our paragraphs are now
slightly *coarser* than Docling's where they used to be 2–3× finer, so three of `tracemonkey`'s blocks and two of
`math_batchnorm`'s go unanswered. That is a different question from the one the three refusals asked, and a much
cheaper one: it is per-document and small enough to name line by line, which is what a fourth attempt would have to
answer — whether these boundaries are right and the reference's wrong, or the reverse — rather than whether the
paragraph rule can survive being handed a column.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **77 passed** with the change in the tree; the
corpus report **refused, 15 passed / 1 failed**, in both measurements (114 s and 113 s, headings 221 of 234 in both);
the tree was reverted to `HEAD` (`a15d9d6`) and `cargo build -p pdfextractor-cli` re-run before the ratchet was read
again, because the corpus test measures the built CLI rather than the library. The Docling acceptance was **not**
run: the row ratchet refused first. No push.

## C52 — the C51 regression read block by block (2026-12-05)

**Why.** C51 made the paragraph rule column-aware, removed the `rows only ours` cost the page model had been refused
on three times, and was itself refused on five documents by one to three net rows and three order dips of 0.1 to 0.2
points. Before a fourth attempt at the page model, the question those numbers could not answer is whether the
boundaries they charge are ours to fix or the reference's to concede.

**How it was read.** Two readings of the same five documents — the `HEAD` build and the C51 build — through
`compare_documents` against the committed Docling references, by a throwaway example (deleted after the run). For each
document it printed every reference block `HEAD` answered and C51 does not, the row that answered it at `HEAD`, where
its words now live in C51's reading, and every reference run folded into one of our blocks whose count grew.

**The blocks.**

| document | `theirsOnly` | blocks that changed side | what they are |
|---|---|---|---|
| `math_batchnorm` | 45 → 47 | 26 lost, 24 gained | 16 display equations (`p1` 4, `p3` 6, `p4` 3, `p5` 3), 9 bibliography entries (`p9`), 1 prose block (`p3`) |
| `tracemonkey` | 87 → 90 | 15 lost, 12 gained | 9 bibliography entries (`p14`), 5 prose blocks (`p6`, `p11`, `p12`), 1 figure label and 1 picture (`p7`) |
| `math_gan` | 11 → 11 | 4 lost, 4 gained | 3 equations (`p4`), 1 bibliography entry (`p9`) |
| `math_seq2seq` | 26 → 26 | 12 lost, 12 gained | 12 display equations (`p2` 1, `p3` 3, `p13` 6, `p14` 2) |
| `irs_f1040` | 23 → 23 | 0 lost | none — folds only |

**Whose boundary.** Ours, in the two shapes C51 introduced, and the ratchet's own comparison is the witness:

* *The equations.* At `HEAD` every one of those reference formula items was answered by a `formula` item of ours; under
  C51 the same items are unanswered because `in_flow` folded the equation into the paragraph beside it. A display
  equation set between two lines of a paragraph is still an item, and folding it makes our text item *coarser* than the
  reference's — the opposite error to C45's and C48's, and the reason the cost changed side rather than disappearing.
* *The bibliography.* `common_left` takes the edge most of a group's lines start at. In a hanging-indent bibliography
  most lines are continuations, so the modal edge is the *continuation* edge, every first line reads outdented and no
  line reads indented — so adjacent entries join, two and three to an item. That is the 48-row shape C50 named as the
  cheapest place to start, and the rule written for it made it worse.

What is neither ours nor the page's is churn: `tracemonkey`'s five prose blocks sit inside paragraphs that splice two
columns line by line (`… {iFor example, the program might exit at i55, iand record a branch7 …`), which `HEAD` does
too. There the loss is a pairing that moved when C51 changed where the splice breaks, not a boundary C51 broke.

**Where the reference is the artefact.** `irs_f1040` lost nothing, and its whole regression is folds: thirteen `.` as
thirteen text items, three and four repeated `Full-time student` checkboxes, and a table one cell at a time, all of
which our paragraph or table holds. `math_seq2seq`'s `p6` folds eight single-word items (`agreement`, `signed`,
`noted`, …) and `tracemonkey`'s `p6` folds seven figure labels (`Trace 1`, `Trace 2`, `Boolean`) into prose. Those are
the reference's itemisation rather than the page's — though ours is not right either where a figure's labels end up in
a sentence instead of with the picture.

**The order dips are arithmetic, not order.** One inverted pair costs 1.19 points over `math_gan`'s 84 pairs and 0.52
over `math_seq2seq`'s 193, while the falls are 0.2 and 0.1; `irs_f1040` lost no block and its `theirsOnly` and
`oursOnly` are unchanged over 97 pairs. A fall smaller than one pair cannot be a pair that went the wrong way — the
share moved because the set of blocks that pair changed, which is what a merge does.

**What it settles.** C51's two rules are falsified separately and for different reasons: the equation rule by the
formula items it stops answering, the modal-left rule by the bibliography it was meant to join. Neither is the page
model's problem, and the fourth attempt is not what the numbers are waiting for — what they are waiting for is a
boundary rule that keeps a display equation an item and joins a bibliography entry by its hanging indent rather than
by the modal margin, and both of those are visible in this table without any column model at all.

**Checks.** The throwaway example was removed; the tree is at `HEAD` (`6318ef5`); `cargo build -p pdfextractor-cli`
was re-run so the binary is the reverted source; `git status` clean. No ratchet was re-run and nothing landed: the
numbers are the two builds' readings of the same commit against the committed Docling references. No push.

## C53 — the reading-order refusal names the order it refuses (2026-12-05)

**Why.** C51 was refused on `irs_f1040` with `reading order 96.8% → 96.8% over 97 block pair(s)` — a refusal whose
message named no change, and therefore one no reader could see, check or argue with. The score is a ratio of agreeing
comparisons to *all* pairs of matched blocks, so a real reordering costs a few thousandths of a point, far below the
one decimal the message printed.

**What landed.** `Numbers::worse_than` prints the share to three decimals and names the count for what it is:

    irs_f1040:      reading order 96.832% → 96.778% over 97 matched block(s)
    math_gan:       reading order 93.662% → 93.517% over 84 matched block(s)
    math_seq2seq:   reading order 94.354% → 94.322% over 193 matched block(s)
    tracemonkey:    reading order 84.924% → 84.886% over 167 matched block(s)

The tolerance is one digit of what the message prints: `ORDER_DECIMALS` is 3, `ORDER_EPSILON` is `1e-5` (0.001 points),
and `the_order_tolerance_is_the_digit_the_message_prints` holds the two together so they cannot drift. A fall below
that digit is a difference the message would render as the same two numbers, so it is not a refusal — the smallest
change the score can express is one comparison (0.005 points on `math_seq2seq`), which is above the digit on every
document of the corpus. `a_fall_the_message_would_print_as_the_same_number_is_not_a_regression` pins both sides: a
0.0005-point fall passes, a 0.03-point fall refuses and its message reads `96.840% → 96.810%`.

The count is also renamed. `order_pairs` is the number of matched **blocks** the share is computed over (`Order::pairs`
is `pairs.len()`), and the comparisons are that count choose two; the old wording called the count "block pair(s)",
which understates the denominator by a factor of the block count — and is what let C52 divide by the wrong number.

**Measured.** With C51 re-applied the ratchet still refuses the same five documents, now naming every fall:
`irs_f1040` 0.054 points, `math_gan` 0.145, `math_seq2seq` 0.032, `tracemonkey` 0.038 — five or six comparisons of
3,486 and 18,528 — so the tolerance suppresses nothing real. The same numbers correct C52: its "the order dips are
arithmetic, not order" paragraph divided one point by the block count instead of by the comparisons, and its verdict
there should read that each dip is a small real reordering. The rest of C52 stands: the equations and the bibliography
are the blocks C51 folds, and those are ours.

**Checks.** `pdfextractor-ui --lib` **127 passed** (125 before, plus the two new tests); the compare mode **17
passed**; `cargo fmt --all --check` clean; the corpus ratchet with C51 in the tree **refused, 15 passed / 1 failed**
(113 s) and printed the four order lines above; the reverted tree's ratchet **16 passed** with no order line printed.
`git status` clean at `HEAD` plus this cycle's `diff.rs` and records. No push.

**Left for a later cycle.** Character agreement has the same shape — printed to one decimal, refused at a 1e-9
tolerance — so it can refuse a sub-tenth fall and render it as `99.9% → 99.9%`. It was not changed here because the
request was the reading-order line.

## C54 — C50's cut rule for the code box, measured and refused (2026-12-05)

**Why.** C50 read the `rows only ours` surplus and named two forms of the item boundary: 83 rows where the reference
holds an item whole and we hold it in pieces, and 112 where two things the page set side by side are glued into one
row. C51 then showed the paragraph rule was the bulk of the page model's cost but not the boundary itself. This cycle
took the second form as a cut rule on its own: the code box beside the prose, the table cell grid, and the figure
labels — without a page-level column model.

**What was built.** `looks_like_code` reads a side of a row as a program when it carries a statement terminator or a
brace pair and at least two of `= + < > !` — a sentence that quotes one `x = f(y);` has one terminator and one
operator, so it does not qualify. `code_across` applies it to the two sides of a row at the page's gutter, and
`runs_of` cuts such a row into two runs exactly where it cuts a heading: the run carries `cut`, so `paragraphs_in`'s
`across_the_band` will not join the code box back to the prose. Pinned by `a_code_box_beside_the_prose_is_two_items`
and `a_sentence_that_quotes_a_line_of_code_is_not_code`.

**The measurement.**

| reading | headings | refused documents | the cost |
|---|---|---|---|
| `HEAD` (C53) | 221 of 234 | — | — |
| the cut rule | 221 of 234 | 2 | `math_batchnorm` rows only ours 73 → 74; `tracemonkey` differs 139 → 140, only ours 84 → 85, placed 51 → 44 items in 37 rows |
| reverted | 221 of 234 | — | — |

`pdfextractor-layout` passes **78 tests** with the rule in the tree. Read off the two readings, the two documents' cost
is the rule firing where there is no code at all:

* `math_batchnorm`'s page 2 sets `x = u + b, X = {x1...N} is the set of values…`: braces and an `=` inside a sentence.
* `tracemonkey`'s page 10 figure is set in an encoded font — `7<>;.?:2/>9<F.A897#3*4$56#` — and its marks read as
  operators.

**Why narrowing is not the fix.** On the rows the rule was built for, `tracemonkey`'s page 2, the cut is made and the
splice survives:

    Hence, recording and compiling a trace speculates that the path and 1 for (var i = 2; i < 100; ++i) {

is still one item. The prose line sits at y 718 and the code box at y 719, so they do not share a baseline: they reach
the paragraphing as two *sequential lines of one leaf*, on either side of the gutter, and a cut at the gutter cannot
separate two lines — `paragraphs_in` joins them as a paragraph's continuation. That is the page model's work, and it
is the conclusion C43 and C48 each reached from the other direction.

**The other two shapes, inspected and not cut.** C50's figure labels (`i1`…`i7`, `Trace 1`, `Boolean`) are already
separate items in our reading; the reference holds them inside a picture, so their surplus is a containment question
and cutting cannot reduce it. `math_gan`'s page 7 grid is a table with merged cells and two baselines per visual row
(`y 134.5` and `y 139.5`); a cut makes it *more* items where the reference holds one table, so it wants grid grouping
— column edges found across the band, cells placed in them — which is a cycle of its own.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **78 passed** with the change; the corpus report
**refused, 15 passed / 1 failed** (115 s) with headings 221 of 234; the tree was reverted to `HEAD` (`c2b3dd0`), the
CLI rebuilt, and the ratchet read **16 passed**. The Docling acceptance was **not** run: the row ratchet refused first.
No push.

## C55 — the page-7 grid grouped, measured and refused (2026-12-05)

**Why.** C54 refused a *cut* for the table on `math_gan`'s page 7 and named the reason: the reference holds the grid
as one table, so cutting its cells apart makes more items, not fewer. The direction left open was the opposite one —
group the cells into a band — and that is this cycle.

**What was built.** `layout_table` does not ask a row to hold the same cells as the row above (`continues_table`'s
test, which a layout table fails by design: it merges a cell across two columns in one row and splits it in the next).
It asks where the cells start: a band of at least three contiguous rows, at least two of them holding three or more
cells (a two-column page can set a stray third cell, but not rows of them), at least three column edges within
`COLUMN_TOLERANCE`, and every row's cells landing on an edge of their own. The band stops at any row
`reads_as_a_heading` calls a heading, so a heading inside it keeps the label it had. `groupings_in` tries it before
`is_table_row`, and takes `body_size` for that test. Tests: `a_grid_of_three_columns_with_no_rule_is_a_table` (three
and four cells a row, ragged, one table) and `two_columns_of_prose_are_not_a_grid`.

**The measurement.**

| reading | headings | refused documents | the reading |
|---|---|---|---|
| `HEAD` (C54) | 221 of 234 | — | — |
| the grid grouping | 220 of 234 | heading gate: 1; rows: **3** | `math_gan` page 7 37 → 19 items, scrambled; `math_batchnorm` page 3 loses a heading |
| reverted | 221 of 234 | — | — |

`pdfextractor-layout` passes **78** with the change. What the two readings show:

    HEAD  [paragraph]     'Model'
    HEAD  [paragraph]     'Inception'
    HEAD  [paragraph]     'BN-Baseline BN-x5 BN-x30 BN-x5-Sigmoid'
    HEAD  [section_header] '13.3 · 106 72.7%'

    C55   [paragraph]     'Inception 2.1 · 106 73.0% BN-x5'
    C55   [section_header] '2.7 · 106 74.8% BN-x30'
    C55   [paragraph]     '0.5 BN−x5 BN−x30'

and on page 3, the heading's first line is inside a band, leaving `[section_header] 'Statistics'` alone.

**Why the guard is not the fix.** `reads_as_a_heading` asks for bold cells at the body's size or above. The page-3
heading row of `math_batchnorm` grouped anyway: the bold arrives on the run, not on the cell the test reads, so this
guard cannot stand in for the heading test the reading already applies. Widening it would start refusing the bold
header rows real tables have.

**What the shape actually is.** The band is real on both pages — page 7 of `math_gan` is a layout table, and page 7 of
`math_batchnorm` is a table set beside a figure's axis — but the *rows* are not: they reach the grouping already
fragmented by the XY-cut, so one band's cells belong to a table, a plot's label column and a caption. Folding them
into a table glues a figure's label to a table's cell, which is worse than reading them separately. A grid needs its
rows first, and the rows are the page model's work — the conclusion C54 reached from the cut side, arrived at again
from the grouping side. The item count falling 37 → 19 is not a gain; it is one object's cells being read as
another's.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **78 passed** with the change; the corpus report
refused (`15 passed / 1 failed`, 115 s), the heading gate naming `math_batchnorm` 19 → 18 of the reference's 19, and
with the heading gate opened for the measurement the row ratchet refused three documents; the tree was reverted to
`HEAD` (`c2b3dd0`), the CLI rebuilt, and the ratchet read **16 passed**. The Docling acceptance was **not** run. No push.

## C56 — the refusal says how many of its rows are a piece of a reference item (2026-12-05)

**Why.** C46 landed the reading-order share and left its own next question unbuilt: the mirror verdict, *a block of
ours lying wholly inside one item of the reference's.* C50 then measured that class by hand — 83 of 289 one-sided rows
on three documents, a bibliography entry the reference holds as one 149-character item and we hold as three blocks —
and every reading cycle since (C51, C54, C55) has been refused without the ratchet being able to say whether its cost
was that boundary or words the reference has none of.

**What was built.** `pieces_of_reference_items` walks the comparison's rows, collects every reference item's
lower-cased alphanumerics, and counts the rows only ours whose own alphanumerics (more than twelve characters, so a
label like `i3` or `(a)` is not a piece of anything) appear inside one of them — including an item already paired with
another row, which is what a piece of a consumed item looks like. `Numbers` carries it as `inside_ours` (`insideOurs`,
`serde(default)`, so a baseline written before it reads as 0) and `Numbers::worse_than` appends it to the one line it
already wrote:

    rows only ours 84 → 85, 82 of them a piece of one item of the reference's

Nothing is ratcheted by it: the row is still only ours, and `ours_only` is what the ratchet holds. This is the message
that C53's precision change is the sibling of — a count that is right and does not say what it is made of.

**The measurement.** The baseline is regenerated by added keys alone — **61 insertions, no deletions**, no document
worse, ratchet **16 passed** with the update and **16 passed** against it. Over the corpus:

| document | rows only ours | of those, a piece of one reference item |
|---|---|---|
| `arxiv_attention` | 117 | 54 |
| `math_seq2seq` | 100 | 50 |
| `math_gan` | 88 | 25 |
| `math_batchnorm` | 73 | 20 |
| `math_layernorm` | 72 | 22 |
| `tracemonkey` | 84 | 15 |
| `README` | 25 | 17 |
| `drawing` | 23 | 7 |
| **all 61** | **649** | **225** |

C50's hand count was 83 of 289 (29%) on three documents; the automatic reading over the whole corpus is 225 of 649
(35%). No new class appears, so the conclusion stands and is now carried by every refusal: the item boundary is the
largest single share of `rows only ours`, and the bibliography is the cheapest place to move it.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-ui --lib` **130 passed** (three new tests); the compare
mode (`pdfextractor-cli --test compare_mode_test`) **17 passed**; the corpus ratchet **16 passed** with
`CORPUS_BASELINE=update` and **16 passed** against the written baseline (117 s and 116 s); `documentation_test` now
passes with the documented counts updated (the workspace suite 1,471 → 1,488 as it stands). `Line` in the corpus test
and the two `Numbers` literals in the compare-mode test gained the field, so the tests that build their own numbers
carry the real value rather than a default. The Docling acceptance was **not** re-run: no reading changed.

## C57 — a bibliography entry is kept whole, one entry to a leaf (2026-12-05)

**Why.** C56 measured the item boundary by counting, and the count said it was the largest share of
`rows only ours`: 225 of 649 (35%), `arxiv_attention` 54 of its 117 and `math_seq2seq` 50 of its 100 the
most. C51's `common_left` and C52's diagnosis had both named the same boundary from the other side — a
bibliography entry the reference holds as one item and we hold as several blocks — so the reading that
joins an entry's lines was tried next, from the leaf's own geometry.

**What was built.** `hanging_edge` reads a leaf as **one entry set with a hanging indent**: its first line
starts at the leaf's own left edge (within 0.6 em, because an entry numbered `[10]` stands a hair left of one
numbered `[1]`) and every line under it is set a little in from that edge — 0.6 em to 4 em — at one x
(±1 pt). `paragraphs_in` then joins those continuation lines into the entry, breaks where a line starts back
at the leaf's edge, and reads neither `indented` nor `ends_paragraph` inside such a leaf. The gap is what a
label's own words are not: `irs_f1040.pdf` page 2's `You were a dual-status alien` stops where its words
ended and did not wrap, so `WRAPPED_LINE_SHARE` (a quarter of the page) keeps it a label of its own.

**What was refused first, and why.** The leaf that holds several entries was tried on the way (a plurality of
indented lines, then a single base line): it cost `math_layernorm`'s `differs` 76 → 77 and reading order
85.134% → 85.125% over 198 matched blocks, and `math_gan`'s order 93.662% → 93.645% over 111 — one or two
inverted pairs apiece, the arithmetic the alignment re-pairs when a block's boundaries move (C52's finding).
The narrowed rule refuses those leaves outright (`hanging_edge` returns `None`), so they are read exactly as
they were.

**The measurement.** Baseline regenerated: **14 insertions / 14 deletions** over four documents, no document
worse, ratchet **16 passed** with the update and **16 passed** against it (117 s). Over the corpus
**649 → 553** `rows only ours`, of which **225 → 157** are a piece of one reference item:

| document | rows only ours | of those, a piece of one reference item |
|---|---|---|
| `arxiv_attention` | 117 → 67 | 54 → 20 |
| `math_seq2seq` | 100 → 59 | 50 → 18 |
| `math_batchnorm` | 73 → 69 | 20 → 17 |
| `basicapi` | 2 → 1 | 0 → 1 |

`arxiv_attention` rows 287 → 279 (`differs` 97 → 95), `math_seq2seq` 369 → 327 (`contained` 53 → 52),
`math_batchnorm` 263 → 259; corpus `differs` 757 → 755 on the same `contained` 315 and `theirsOnly` 520, and
the order score holds over **1695** matched blocks (1687), where no document is refused. The headings hold
**221 of 234** across 61 documents. Two reference pages now read item for item: `math_seq2seq` page 10's 19
items against Docling's 19 (ours was 43) and page 11's 17 against 17 (41); `arxiv_attention` page 10's 17
against 15 and page 11's 21 against 21.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **77 passed** (76 + `a_bibliography_entry_keeps_its_continuation`);
the corpus ratchet **16 passed** with `CORPUS_BASELINE=update` and **16 passed** against the written baseline (113 s);
the compare mode **17 passed**; `documentation_test` passes with the documented suite count 1,488 → 1,489;
and the Docling acceptance (`DOCLING_PY=…/pdfextractor-docling/bin/python`) **44 passed**, 0 failed.

## C58 — the heading the page sets at the body's size, measured and refused (2026-12-05)

**Why.** The heading floor's largest remaining gap is `tracemonkey`'s six — **22 of 28** of the reference's
headings, with `drawing.docx` 15 of 18 and one each on `math_seq2seq`, `math_gan`, `arxiv_attention` and
`master_animations_impress` behind it. Read off the page before anything was built, each of the six is a bold
heading set at the **body's own size**, sharing its baseline (within 4–5 pt) with the other column's line:
`Abstract` at 54..94.8 beside a right-column line at 317..556, `6.2 Trace Stitching` at 54..132.5 beside the same,
`8. Related Work` at 317..401.4 beside a left-column line at 54..293. `heading_across` asked the two sides of the
row to be set at different sizes (C47's rule, which `math_batchnorm`'s larger headings need), so none of these rows
was cut and each heading read as one line with the column beside it.

**What was built.** A second way for `heading_across` to say the two sides are two things: the bold side is wholly
bold at the body's size and **stops short of its column's edge**, where the line beside it runs on to the gutter —
`left.2 < band.left - GUTTER_TOLERANCE` on the left, mirrored on the right. The guard C47 set is untouched: a bold
phrase that fills its column reaches the gutter and is not cut (`a_bold_line_level_with_the_column_beside_it_is_not_cut`,
which still passes). Pinned by `a_heading_at_the_body_size_is_cut_from_the_column_beside_it`: a page of two columns
whose crossing row is `6.2 Trace Stitching` at 54..132.5 beside `In some cases achieving this equivalence is
difficult` at 317..556 — the heading comes out a `section_header` of its own and does not hold the other column.

**The measurement.**

| reading | headings | refused documents | the reading |
|---|---|---|---|
| `HEAD` (C57) | 221 of 234 | — | `tracemonkey` 292 items, `math_batchnorm` 206 |
| the body-size cut | 221 of 234 | rows: **2** | `tracemonkey` 297, `math_batchnorm` 207 |
| reverted | 221 of 234 | — | — |

    the corpus report:
    math_batchnorm: rows only ours 69 → 70, 18 of them a piece of one item of the reference's,
                    reading order 94.379% → 94.349% over 111 matched block(s)
    tracemonkey:    rows only ours 84 → 85, 15 of them a piece of one item of the reference's

Four rows split cleanly — `tracemonkey`'s `6.2 Trace Stitching`, `4.1 Nesting Algorithm` and `5.1 Optimizations`,
and `math_batchnorm`'s `4.2.2 Single-Network Classification`:

    HEAD  [section_header] '6.2 Trace Stitching In some cases achieving this equivalence is difficult since Spi- …'
    C58   [section_header] '6.2 Trace Stitching'
    C58   [paragraph]      'In some cases achieving this equivalence is difficult since Spi- …'

    HEAD  [section_header] '4.1 Nesting Algorithm the call, and side exit if the property does not hold. …'
    C58   [section_header] '4.1 Nesting Algorithm'
    C58   [paragraph]      'the call, and side exit if the property does not hold. …'

None of the six misses moved, and one defect came with the four splits: a stray one-letter `section_header` (`T`) on
`tracemonkey` page 7, a bold single glyph short of its column's edge.

**Why the six stay.** Four of the six — `5.2 Register Allocation`, `6.4 Preemption`, `6.6 Correctness` and
`8. Related Work` — never reach the text at all: the strings are absent from the reading, because they are cells of
the false tables C39 found over the page's two-column band, and `runs_of` cuts a row, not a table's rows. `Abstract`
is inside page 1's merged paragraph and `6.1 Calling Compiled Traces` inside a body line, and neither row is one
`heading_across` sees whole. So the clause fires only on headings the reference already holds — the four clean splits
were headings whose text was spliced with a neighbour, which is a better line but not a heading gained — and the
ratchet's one-row cost on each of two documents is charged for a paragraph the reference keeps merged. The six are
the table and page-1 paragraph work, not this rule, and the row refuses the cycle as it stands.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **78 passed** with the change (one new test,
`a_heading_at_the_body_size_is_cut_from_the_column_beside_it`) and **77 passed** after the revert; the corpus report
refused (`15 passed / 1 failed`, 113 s), naming the two documents above; the tree was reverted to `HEAD` (`1e965c5`)
with `git checkout -- crates/layout/src/lib.rs`, the CLI rebuilt from it, and the ratchet then read **16 passed**
(117 s). The Docling acceptance was **not** run — the ratchet refused first. No push.

## C59 — a grid the page's own gutter runs through is the page's two columns (2026-12-05)

**Why.** C58 closed the body-size heading rule and named what its six misses actually are: four of
`tracemonkey`'s are cells of the false tables C39 found over its two-column band, and one (`Abstract`) is the
abstract's own grid. C39 refused dropping those tables because dropping one leaves the band’s rows as leaves and
the two columns’ lines then splice (`6.6 Correctness call-threaded JavaScript interpreter …`). C47 has since landed
the page's gutter and the `run.cut` flag that keeps a cut row's runs apart in the paragraphing, so the same question
can be asked again with a real answer behind it.

**What was built.** `reads_as_columns` reads a `Rows::Table` grouping as the page's two columns when every one of
its rows carries a cell on each side of the page's own gutter and nothing crossing it; the cells must also be
*lines*, at least half of them longer than `PROSE_CELL_CHARS` (30 characters). That second half is what a first
build without it lacked: the band alone refused `math_batchnorm`'s network table (page 11) and `math_layernorm`'s
figure numbers (page 8), whose own column boundary happens to stand at the page's gutter, and cost them rows only
ours 69 → 80 and 72 → 79 with `math_layernorm`'s order 85.134% → 82.755% over 205 blocks. `runs_of` takes the cut as
a parameter now (`two_columns`), and a refused grid's rows are cut at the band with `run.cut` set, so `paragraphs_in`
reads them as two columns' lines and two flows instead of one `Table` block. Pinned by
`a_grid_the_pages_gutter_runs_through_is_two_columns_not_a_table`: a page of two columns whose crossing rows pair a
section heading with the neighbouring column's line — no table comes out, `Related Work` is a `section_header` of
its own, and the column beside it keeps its text.

**The measurement.**

| reading | headings | tables on `tracemonkey` | document(s) refused |
|---|---|---|---|
| `HEAD` (C58) | 221 of 234 | 7 | — |
| the band alone | 226 of 234 | 0 | **3** (`math_batchnorm`, `math_layernorm`, `tracemonkey`) |
| the band and the lines | 226 of 234 | 1 | 0 after the accepted delta |
| `HEAD` again, corpus diff | — | — | only `tracemonkey.json` differs |

`tracemonkey` alone moves, and its reading where B1 and B3 are short:

    HEAD  [table]          'Abstract | and is used for the application logic …'   (the abstract, as 2 cells a row)
    C59   [section_header] 'Abstract'
    C59   [paragraph]      'Dynamic languages such as JavaScript are more difficult to com- …'

    HEAD  [table]          '6.4 Preemption | The job of the trace recorder is to emit LIR …'
    C59   [section_header] 'Preemption'          (the section number is the marker, as for every heading)
    C59   [paragraph]      'The job of the trace recorder is to emit LIR with identical semantics …'

**The accepted delta**, on the C41 route, 13 insertions and 13 deletions in one document:

    rows 435 → 447, same 33 → 39, differs 139 → 144, contained 48 → 44,
    oursOnly 84 → 96 (insideOurs 15 → 25), theirsOnly 87 → 79,
    placed 44 rows / 51 items → 45 / 52, order 84.924% → 85.174% over 173 → 182 pairs,
    agreement 0.9907711988 unchanged

Read together: six more rows read the same, eight fewer reference items we read nothing for, four fewer of our
blocks lying inside one of the reference's, and the reading order up a quarter of a point. The cost is twelve more
one-sided rows, ten of them the finer boundary C56 exists to name — our paragraphs where the reference holds one
block — which is the class C45 and C48 were refused on and the class this row buys a heading for. Corpus totals
move from rows 3130 / same 830 / differs 755 / contained 315 / oursOnly 553 (157 pieces) / theirsOnly 520 to
3142 / 836 / 760 / 311 / 565 (167) / 512, headings 221 → 226. `HEADING_BASELINE` rises with it, `tracemonkey`
22 → 27, and so does `HEADING_FLOORS`.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-layout` **78 passed** (77 + the new test); the corpus
ratchet **16 passed** with `CORPUS_BASELINE=update` (13 insertions / 13 deletions, one document, and the one that
was worse holds the accepted delta) and **16 passed** against the written baseline (118 s); the heading memory
written with `HEADING_BASELINE=update` (**226**); the compare mode **17 passed**; `documentation_test` **4 passed**
at the documented 1,490; the Docling acceptance (`DOCLING_PY=…/pdfextractor-docling/bin/python`) **44 passed**.
No push.

## C60 — the plan's claims against the tree: zero warnings, and the status rows brought up to the measurements (2026-12-05)

**Why.** The plan's finishing criteria say every count in `plan.md`, `progress.md`, the README and
`documentation_test` must match the tree. Two claims did not: the health line said the workspace builds with *zero
warnings* while it built with five (`Row.bold` never read and `Gutter::reaches` never used in layout, and a dead
`last_show_size` store in the content-stream parser's `begin_line!`), and the status rows still carried the figures
of the rounds that opened them — B1 at 432 `tracemonkey` rows and 84.1%, B2 at 27/56 captions, B3 at 158/196
headings — where C47, C57 and C59 have since moved them. Workstreams 4 and 5 (PDF tables and spans, formula
regions) were still unmarked although F2 and F3 landed them on 2026-12-02.

**What was removed.** Three dead pieces, nothing else: `Row.bold` (every span in a row is bold; `finish_run` reads
the run's own cells, which is C42's rule) with the computation that filled it, `Gutter::reaches` (its caller went
with C58's revert) and the `last_show_size = font_size` store in `begin_line!`, which the first `show` overwrites
before any read — the parser's own warning says so. `cargo build --workspace` now prints **0** warnings.

**The measurements the rows then quoted** (the C59 tree, from the corpus report and its label table):

| | measured | the row said |
|---|---|---|
| `tracemonkey` (B1) | 447 rows · same 39 · differs 144 · only ours 96 · order **85.174%** of 182 blocks | 432 · 25 · 139 · 84 · 84.1% |
| captions (B2) | recall **30/56**, **18** unanswered, ours 59, precision 30/47 · 63.8% | 27/56, 20 unanswered |
| headings (B3) | **226 of 234** held, label table `section_header` **186/220 · 84.5%** | 158/196 · 0.806, `section_header` 167/220 |

The residue B3 names, read off the references rather than guessed: `tracemonkey`'s `6.1 Calling Compiled Traces`
is spliced on a page whose gutter `page_gutter` does not find (the bandless cut C43, C45 and C48 refused);
`math_gan`'s is a **table row of digits** Docling labels a heading; `arxiv_attention`'s is the same two labels in
the other order (`Attention Visualizations` / `Input-Input Layer5`); `master_animations_impress`'s is the slide's
own `draw:name` (`page2`), which is not text in the file; and `drawing.docx`'s three are two strings Docling emits
both as a table cell and as a `section_header`, and one whose words the reference holds differently. Nothing in
that list is a reading this layout can find.

**Checks.** `cargo fmt --all --check` clean; `cargo build --workspace` **0 warnings** (from 5); the parser's own
suites passed (**84** in the lib, then 7, 1, 20, 1, 5, 4, 9, 1 and 2 across its targets); `pdfextractor-layout`
**78 passed**; the corpus ratchet
**16 passed** against the written baseline (no reading changes — the removals are dead code); `documentation_test`
**4 passed** at the documented 1,490. No push.

## C61 — the formats and Markdown gates were red since C41, C42 and C47; the goldens are regenerated (2026-12-05)

**Why.** C60 ran the plan's own gate (`scripts/test.sh --full`) for the first time since the label rounds, and it came
back **exit 101**: `formats_golden_test` failed on `hello.yaml` and the `hello.*` siblings, and once those were
regenerated it failed again on `irs_f1040`'s five renderings, and `md_golden_test` on `irs_f1040`'s Markdown. The
suite the plan's health line claims has been red since the golden files were last written (`d1c3dd7`, C23): the
cycles after it changed readings and nothing regenerated the files that record them.

**What the diff is, exactly** (six files, **+40 / −70** lines, all of it the cycles' own readings):

* **C40/C41's standard-14 advances**, on two fixtures whose fonts declare no `/Widths`, so a box that was the
  0.5 em estimate is now the face's own: `hello.pdf`'s `r` **166.0 → 162.004**, `link_annotations.pdf`'s
  **205.0 → 190.286** and **138.0 → 142.716**. Nothing else in either file moves.
* **C42's wrapped heading**: `Presidential Election Campaign` is a `section_header` now, so
  `## Presidential Election Campaign` in the Markdown and `<h2>…</h2>` in the HTML.
* **C47's run-own-size rule**, which is what stops a form's label being labelled by the heading beside it:
  `1a Total amount from Form(s) W-2 …`, `Preparer’s name`, `Preparer’s signature`, `Date`, `PTIN` and `Check if:`
  read as `paragraph` now instead of `section_header`, and the two labels on one line that the form sets side by
  side — `Email address` and `Preparer’s signature` — are **one paragraph**, which is the one item the document
  loses (151 → 150).

No text is lost beyond that merge, and the document's corpus figures are unchanged: `irs_f1040` is byte-identical
in the corpus JSON, so nothing here is a new reading — the files had simply stopped recording the old one.
Regenerated with the suites' own switches, `UPDATE_GOLDEN_FORMATS=1` and `UPDATE_GOLDEN_MD=1`, which is what their
failure messages name.

**Checks.** `formats_golden_test` **11 passed** after the regeneration (from 9 passed / 2 failed);
`md_golden_test` **17 passed** (from 16 / 1); `scripts/test.sh --full` **exit 0** over the tree with
`DOCLING_PY` set — **104 targets, 1,489 passed, 0 failed, 1 ignored** (the `preview_cost` bench), **zero warnings**,
the corpus ratchet and the Docling oracle inside it — which is the gate the plan's health line claims. No push.

## C62 — the two largest remaining gaps, measured to their step (2026-12-05)

**Why.** With B1/B2/B3 closed to their residues and the gates green, the next measurable questions are the label
table's worst row (`list_item`, 116 of 301) and B3's one remaining heading (`tracemonkey`'s `6.1 Calling Compiled
Traces`, the floor's 27 of 28). Both were measured before any code was written; neither turned out to be a reading
to change.

**`tracemonkey` `6.1` — the row is not the problem.** A temporary print in `runs_of` (removed before committing)
showed the row at y 571.1..581.7 holding exactly two cells: `54.0..293.1`, 8.97 pt, not bold — "the backward filter
pipeline, nanojit's code generator emits native" — and **`317.0..432.2`, 8.97 pt, bold, "6.1 Calling Compiled
Traces"**. The 23.9 pt gap is well past the 1.5 em break (13.5 pt), so the row *is* cut and the heading is already a
run of its own; `heading_across` was never needed here, and C58's rule — which changed whether the row is cut — could
not have gained it, which is what its measurement said.

The loss is one step later. The page's prose is one column at the top and two at the bottom, so the band search
finds no gutter (`paired` and coverage both fail), and the paragraph builder therefore has no columns to keep
apart: item 171 spans **t 562.8..604.0** and reads "After a LIR instruction is successfully read (“pulled”) from the
backward filter pipeline, nanojit’s code generator emits native **6.1 Calling Compiled Traces** machine
instruction(s) for it. Compiled traces are stored in a trace cache…" — the left column's line, the heading's run and
the right column's paragraph, merged in y order. The reference has it as `section_header`, exactly as we label a
heading of that shape; the words are all present, in the wrong order, which is why the text ratchet (a character
multiset) cannot see it.

The fix is page-level column tracking on a page whose band is not found — the lane model C43/C45/C48 refused (five
documents worse; then two worse by one one-sided row each). Nothing about the row cut or the label changes it, so it
is recorded here and not retried.

**`list_item` 116/301 — the reference's own labels.** Per document, the whole gap is six PDFs: `arxiv_attention`
43 → 3, `irs_f1040` 34 → 2, `math_layernorm` 32 → 2, `math_seq2seq` 29 → 0, `math_gan` 41 → 13, `tracemonkey` 39 → 22,
`math_batchnorm` 17 → 5. Reading them, they are **bibliographies** (43 of `arxiv_attention`'s are its reference
entries, 29 of `math_seq2seq`'s the same), a **form's field labels** (`irs_f1040`: "First name", "SSN", "1 a Total
amount…", "z Add lines 1a through 1h"), and a few table rows. Docling calls a hanging-indent entry a list item
because of its indent, not because of a marker; none of these lines starts with one. Every flow format agrees
exactly — `FloatingPictures` 16/16, `q3_review` and `q3_review_impress` 6/6, `brief_odt` 4/4 — so what we detect as a
list is the same thing the reference does, and the remaining gap would be copied, not read (C33's rule).

**Checks.** The print was removed and the tree is byte-identical to `fe3b334`; `cargo build --workspace` 0 warnings;
`cargo fmt --all --check` clean; `documentation_test` 4 passed. No reading changed, so the earlier full gate (exit 0,
104 targets, 1,489 passed, 1 ignored, corpus ratchet and Docling oracle inside it) stands over the same tree. No push.

## C63 — the last reachable heading, and the trade it costs (2026-12-05)

**The rule.** C62 showed the row is already cut and the loss is the line builder: `runs_of` splits the row at a
23.9 pt gap, and `paragraphs_in` joined the two runs straight back, because runs on one baseline are one visual line
unless a page band says their sides are two columns — and page 8 has no band (its top is one column, so the band
search's coverage and `crossings` tests both fail). The line builder now keeps a cut the row already has when the
later run is a **numbered** bold phrase set at the body's size: `split_marker`'s marker read by `is_section_number`
(`6.1`, not `1.`). Nothing about where rows are cut changes, so the rule cannot reach the one-sided rows C58's rule
cost; and the number is an independent signal, so an unnumbered bold label beside a column's line is left exactly as
it was.

**The measurement.** The whole corpus converted by both trees: one file different, `tracemonkey`. The heading is now
one `section_header` — `6.1 Calling Compiled Traces`, `317.0..432.2`, 8.97 pt bold, no longer spliced into
"…emits native 6.1 Calling Compiled Traces machine instruction(s)…" — and the reference holds exactly that item.
Headings on that document **27 → 28 of 28** (corpus **226 → 227 of 234**), `same` 39 → 40.

**The trade, accepted deliberately.** Rows 447 → 449 and one more one-sided row (97, one of them a piece of one
reference item): the heading's own row matches the reference's heading, and the sentence fragment left beside it is
a row the reference keeps inside its paragraph. The order score moves the right way and barely: **85.17394% →
85.17985%** over 182 → 183 pairs. That is C59's route (C41's before it): the ratchet fails on the accepted reading,
the baseline is rewritten, and the diff of `compare-baseline.json` is the argument — four numbers up in a document
where the reference's own item is now met, one row coarser.

**Checks.** `pdfextractor-layout` **79 passed**, the new one being
`a_numbered_heading_beside_a_column_line_is_not_spliced_into_it`; `cargo fmt --all --check` clean; the corpus ratchet
**16 passed** against the written baseline after `CORPUS_BASELINE=update`; `HEADING_BASELINE=update` raises
`tracemonkey`'s memory to **28**, `HEADING_FLOORS` its floor to **28**; `compare_mode_test` **17 passed**;
`documentation_test` **4 passed** at the plan's new 1,491; the Docling acceptance **44 passed**; and
`scripts/test.sh --full` **exit 0** over the changed tree — **104 targets, 1,490 passed, 0 failed, 1 ignored** (the
`preview_cost` bench), **zero warnings** — so the plan's gate covers this reading and not only the earlier one. No push.

## C64 — the tables we build and the reference does not: two rules measured, both refused (2026-12-05)

**The measurement.** `tables` blocks corpus-wide: **90** ours to the reference's **78**, and the excess is one
document's grid geometry rather than a rule that generalises. Per document the worst are `arxiv_attention` **12** to
its 4, `irs_f1040` **8** to its 0, `drawing` 12 to 7, `math_batchnorm` 6 to 3 and `math_layernorm` 6 to 3. The tax
form's eight are the form's own grid, which Docling models as `form_items` rather than a table — a taxonomy
difference, and the reason `irs_f1040`'s label table has no `table` row at all.

**Build 1 — join grids that meet.** `continues_table` follows a band by every row's cells landing on the *first*
row's own lefts and having its cell count, so a header row that merges a column ends the band and the rows under it
start a second "table". A post-pass joining consecutive `Rows::Table` ranges when they are contiguous, within 3 em and
start on the same edge took `arxiv_attention` from 12 tables to 11 — and the merged grid **lost five rows**
(`GNMT + RL [38] 24.6 39.92 2.3 · 10`, `ConvS2S [9] …`, `MoE [32] …` and their two parameter cells: 20 cells to 12),
because the fragments are separated by a row `is_table_row` rejects and the grid builder needs its band's rows
contiguous. A merge that puts a hole in the band silently drops the rows that were the reason to merge.

**Build 2 — a band through a merged row.** Allowing the band to continue through a row with fewer cells, each of its
cells starting where one of the first row's does (what `continues_ruled` already permits for ruled tables), went the
other way: `arxiv_attention` read **32** tables with the page's prose inside them (74 cells → 344, and the document's
text items changed). Its cell boxes are estimates — the page's fonts declare no `/Widths`, and a single cell's box
reaches 697.6 over a 482 pt-wide table — so a permissive band cannot tell a merged cell from the sentence beside it.

**Refused, both reverted.** The residue is the table count itself, recorded here rather than chased: the ruled-table
path (`F2`) already allows merged cells because the page draws the boundaries, and the unruled path needs reliable
boxes to do the same, which is the font-metrics question C34/C41 measured from the other side.

**Checks.** `cargo fmt --all --check` clean; `cargo build --workspace` **0 warnings**; the tree is byte-identical to
`18c0e4c` (`arxiv_attention` back to 12 tables and the same texts), so the corpus ratchet (**16 passed**) and the full
gate (**exit 0**, 104 targets, 1,490 passed, 1 ignored) stand over it. No push.

## C65 — a compound's hyphen is not a line's break (2026-12-05)

**Where it came from.** Measuring the heading precision (the 47 of our `section_header` blocks the reference does
not answer with the same label) split them into 32 whose text differs, 6 the reference labels something else and 9 it
has no item for. The 32 are mostly text boundaries, and one of them was a defect: `math_batchnorm`'s
`3.1 Training and Inference with Batch- Normalized Networks` — the page sets the heading as `… with Batch-` over
`Normalized Networks`, and the join put a space between the hyphen and the capital, where the reference has
`Batch-Normalized`. The same rule read `Convolutional Net- works` for a line that ends `Net-` over `works`.

**The rule.** `continue_text` decides what stands between two pieces and both joins use it — `join_lines` and the
wrapped-heading join, which had its own `format!("{} {}")`: a hyphen at the end of the first piece takes **no space**
before a capital or a digit, because that hyphen is the compound's own (`Batch-` + `Normalized`), and is **dropped**
before a lowercase continuation, because that one is the line's break (`hyphen-` + `ation`). Anything else gets one
space, as before.

**The measurement.** Four documents' text items change: `arxiv_attention`, `math_batchnorm`, `math_seq2seq`, and
`tracemonkey` (whose item count moved at C63). The corpus is one row better on the document the defect was found on:
`math_batchnorm` **`same` 33 → 34, `differs` 98 → 97**, its rows, one-sided rows and reading order unchanged, and
the label table's `section_header` recall **187/220 · 85.0%** with precision **186/208 · 89.4%**. The baseline is
rewritten deliberately and its diff is exactly those two numbers.

**Checks.** `pdfextractor-layout` **80 passed**, the new one being
`a_compound_hyphen_keeps_its_hyphen_and_a_soft_one_drops_it`; `cargo fmt --all --check` clean; `cargo build
--workspace` **0 warnings**; the corpus ratchet **16 passed** against the written baseline; `formats_golden_test`
**11**, `md_golden_test` **17**, `documentation_test` **4** at the plan's new 1,492; the Docling acceptance **44
passed**; and `scripts/test.sh --full` **exit 0** over the changed tree — **104 targets, 1,491 passed, 0 failed, 1 ignored**
(the `preview_cost` bench), **zero warnings**. No push.

## C66 — the heading labels the reference disagrees with, and the rule the corpus refused (2026-12-05)

**The measurement.** C65 found the heading-precision number is smaller than it looks (47 unmatched of 235, not 34
mislabels). C66 took the 15 that are not text differences and read them: **5 are author and affiliation lines** on a
first page (`math_batchnorm`'s `Christian Szegedy` and its two `Google Inc.` lines, `math_layernorm`'s `Jimmy Lei Ba`
and `Geoffrey E. Hinton`, `tracemonkey`'s author line) — the reference calls every one of them `text`; **5 are prose
lines** (`no duplication. Otherwise, if loops are nested…` and `ingly, the two techniques produced nearly the same…` in
`tracemonkey`, `classification. Furthermore, by combining multiple models…` in `math_batchnorm`, and two fragments in
`math_seq2seq`) that the reference has no item for at all; and 2 are `drawing` strings with no reference item either.

**The rule, and why it failed.** A heading starts a line of its own, so a heading-shaped block that begins in
lowercase is a sentence going on. The guard went into `bold_shape` and into the size branch. Measured: **227 → 221 of
234** headings, `tracemonkey` `differs` 144 → 146 and `contained` 44 → 42. A length condition — `end for` is seven
characters and starts lowercase, and the reference holds `math_gan`'s two as headings — kept those back but the corpus
still lost **four headings**: **223 of 234**, with `section_header` precision improving only from 186/208 · 89.4% to
182/203 · 89.7%. Docling labels this kind of line in a two-column paper a `section_header`, so the change trades a
measured heading for an unmeasurable label fix; the ratchet refuses it and the tree is reverted.

**What it did find.** `math_batchnorm`'s `classification. Furthermore…` is heading-shaped for a reason worth
recording: `rejoin_equation_pieces` folded a **14.35 pt** display fragment into its line, and a line carries the
largest of its cells' sizes, so a 10 pt body line is measured at 14.35 pt against a 10 pt body and passes the
`> 1.15 × body` size test. Fixing that means carrying a joined fragment's size apart from the prose it was folded
into — which regroups text, and is a separate cycle rather than a label guard.

**Checks.** The tree is byte-identical to `ba06974` (`tracemonkey` reads its 28 headings again), so the corpus ratchet
(**16 passed**) and the full gate (**exit 0**, 104 targets, 1,491 passed, 1 ignored) stand over it. No push.

## C67 — the paragraph split the plan asked for, measured and refused (2026-12-05)

**What was built.** C62 traced `tracemonkey`'s `6.1 Calling Compiled Traces` to the paragraph builder: page 8 is one
column at the top and two under it, so the band search finds no gutter and the paragraphing runs one column's lines
into the other's by y order. The plan's next step was to split the paragraph where a line starts a second x-group
under a full-width block, rather than model the page's lanes. Two builds did that, with the x-groups taken from the
page itself — the left edges at least three of its rows begin at (`tracemonkey` page 8: 54 and 317) — and a jump of
more than 0.4 of the page's width from the line before it marking a column's start.

**Build 1 — rows cut as well as paragraphs.** A run that starts one of those edges, far across the page from what the
row already holds, is the other column's line, so the row becomes two lines. Page 8 reads correctly for the first
time: `machine instruction(s) for it.` at 54..156 and `Compiled traces are stored…` at 317..612 as two paragraphs,
the heading alone between them. The corpus refuses it outright: **4 documents worse**, `tracemonkey` rows only ours
**97 → 743** and `differs` 144 → 222, `math_batchnorm` 69 → 95, `math_layernorm` 72 → 83 with its reading order
85.134% → 82.744%, `math_seq2seq` 59 → 63 with 94.354% → 93.788%.

**Build 2 — paragraphs only.** The same test on the line before, rightward into a recurring right-hand edge: page 8
still reads correctly, the damage is smaller, and the corpus still refuses. **3 documents worse**: `tracemonkey`
`differs` 144 → 170 and rows only ours 97 → 128 over 449 → 488 rows; `math_batchnorm` 69 → 71; `math_seq2seq` 59 →
60. The heading baseline never moves in either build (**227 of 234**), and `tracemonkey`'s order *rises* 85.174% →
85.600%.

**Why both fail is the finding.** With no band the rows are already merged — one visual line holds both columns —
so wherever only one column has a line on a baseline the rule fires, and there is one such baseline at every column
boundary of every two-column page. The gain is reading order on one page; the cost is the row pairing the reference
compares by position, in four documents. That is why the page-level cut C43/C45/C48 refused cannot be replaced by a
line-level one: the line cannot see the column the row has already lost.

**Refused, both reverted.** The tree is byte-identical to `63531ac`; `cargo build --workspace` is 0 warnings and
`tracemonkey` reads its 28 headings and 319 items again, so the corpus ratchet (16 passed) and the full gate (exit 0,
104 targets, 1,491 passed, 1 ignored) stand over it. No push.

## C68 — the README's measurements, made to match the tree (2026-12-06)

**What was wrong.** The README quoted figures that C63 and C65 had already moved past, in three places:

- the label table's example (`checkbox_unselected 47/51`, `caption 27/56`, `text 2140/2930`) was C10's reading;
- the `--compare` block example was C17's: `tracemonkey` 432 rows, order 84.1% of 165 pairs, `section_header 20/28`,
  89 reference items on no row;
- and the report's reach — "all 37 corpus documents (and the twenty-five fixtures beside them)" — which is 62
  documents, of which the ratchet converts 61: `invoice_scan` is a plain image whose only text is OCR, held by the
  golden suite instead (`is_plain_image`), so its baseline entry would otherwise remember an empty page.

**What the tree measures.** A clean-tree corpus report, exit 0, 227 of 234 headings over 61 documents: `caption`
recall **30/56** (precision 30/47 · 63.8%, ours 59), `text` recall **2176/2919** (74.5%, ours 1639), and `--compare`
on `tracemonkey` printing **449 row(s), agreement 99.1%, order 85.2% of 183 pair(s)**, `section_header 27/28` recall
and `26/27` precision, and **79 reference item(s)** on no row (`text 63`, `caption 8`, `list_item 4`, `picture 2`,
`table 2`). Each quote in the README now matches that output verbatim, and the sentence about the report's reach
names the 61 documents and the one it leaves to the golden suite.

**Not changed.** B1–B3 already carried the current figures (449 rows / 85.2% of 183; caption 30/56; 227 of 234 and
187/220 · 85.0%, precision 186/208 · 89.4%), and the `C10` row's 2140/2930 is that round's own record, so no plan
number moved. No code changed.

**Checks.** Corpus report on the clean tree **exit 0** (227 of 234, 61 documents) — the source of every figure
quoted; `documentation_test` **4 passed** twice, once after the label/compare edits; `--compare` on `tracemonkey`
was run and its output pasted into the README, not typed from memory. No push.

## C69 — the missing-items census, tested for what it claims (2026-12-06)

**The doubt.** The corpus report then said **512** reference items stood on no row of ours (it says **503**
today: C73's table pairing took nine off), and the README calls that "a census, not a claim about the reading".
But `drawing.docx` agrees with the reference on **100.0%** of its characters and still has **51** such items, and
its missing items are the same Cyrillic sentences we read in full — merged, by our paragraphing, into blocks the
alignment paired with other items. So the census could have been counting merged paragraphs as unread text.

**What was built.** `MissingLabel` grew a `held` count, taken with the very test `fold_contained` uses — `comparable`
plus `run_of_words` — asked of every block of ours for every item on a row with no block of ours, and `--compare`
printed it as `(N of them stand inside a block of ours that answered something else)`.

**Measured: 0 everywhere.** `drawing.docx` 0 of 51, `tracemonkey` 0 of 79, `README.md` 0 of 44, `irs_f1040` 0 of 23,
and no document in `test-data/real` printed the clause at all: the 37 corpus documents hold **494** such items between
them, in 23 documents, and not one of them has its words inside a block of ours. That run's 512 covered those 494
plus the 18 in the fixtures beside them.

**What that means.** The fold already absorbs every text item whose words we hold, so the census is exactly what it
says — text no block of ours holds — and the README's sentence needs no qualifier. The items the test cannot speak for
are the kinds containment never applies to: `formula` **59**, `table` **19** and `picture` **25** are counted missing
by label, not by reading (`comparable` requires a text item inside a text block or a table; the table count was **28**
when this was measured, C73's pairing taking nine off).

**Refused, reverted.** The field and its line are removed and the tree is byte-identical to `f4df96f`
(`cargo build --workspace` 0 warnings, `git status` clean), so the corpus ratchet and the full gate stand unmeasured
but unchanged. No push.

## C70 — `list_item`, the label table's worst row, classified item by item (2026-12-06)

**Why.** `list_item` is the table's worst row, and the plan's account of it is C62's, which read the table's `ours`
column (116) as the recall. The table now prints `list_item` **117** ours against the reference's **301**, **275 of
301** answered, precision **70/95 · 73.7%** and recall **70/301 · 23.3%**. So **231** of the reference's list items
are not met with our label, and nothing had sorted them.

**What was measured, and how.** A temporary example ran `diff::compare_documents` — the comparator the panel, the gate
and the report all use — over each of the 37 corpus documents' fresh output and its reference, and listed every
reference `list_item` with its row's verdict and our label; `pdftotext -bbox` was then asked where the page draws a
bullet. The example was deleted before committing.

**Where the 301 are.** `FloatingPictures` 16/16 and `calibre_demo` 19/19 hold all of theirs, the three flow fixtures
add 15 of 16, and the misses are nine documents: README 0/15, `arxiv_attention` 0/43, `irs_f1040` 0/34,
`math_gan` 10 of 41, `tracemonkey` 8 of 39, `math_batchnorm` 1 of 17, `math_layernorm` 1 of 32, `math_seq2seq` 0 of 29.

**The 230 corpus misses, partitioned exactly** — by the comparator's own verdict and the reference's own References
heading:

- **155** stand on pages from a References heading: 148 answered by one of our paragraphs, 7 on a row with no block
  of ours at all. Every one is a bibliography entry.
- **34** are `irs_f1040`'s form field labels — "First name", "SSN", "z Add lines 1a through 1h" — 25 answered by a
  paragraph and 9 lying inside a table of ours (the form's own grid).
- **12** are `tracemonkey`'s body bullets (the optimizations, the implementation notes, the results) and **11** are
  `math_batchnorm`'s algorithm steps (`1:` … `12: end for`).
- **3** are `arxiv_attention` paragraphs the reference tags as list items ("In “encoder-decoder attention” layers…").
- **15** are README's list items with no text at all.

**The reference's labelling or a reading gap.** 207 of the 230 are the reference's own labelling: not one of the 301
begins with a bullet or a numbering marker, so a bibliography's hanging indent and a form's field grid are a layout
model's inference rather than a mark the page draws, and labelling them would copy the reference (C33's rule, C62's
finding, now counted rather than assumed). The other 23 are a real gap: `tracemonkey` draws `•` at x 59.2 on pages 2
and 6–11 (pdftotext), and `math_batchnorm`'s steps are numbered on the page. Of those 23 only **two** carry words we
do not hold — `1: Ntr BN ←N // Training BN network` and `7: Ninf BN ← Ntr BN // Inference BN network with frozen //
parameters`. The other 21 we read: the bullet is spliced onto the end of the paragraph above it (`…that per-• Two
programs trace well…`) and an algorithm step is merged with the display equation beside it. Our reading already emits
22 `list_item`s in `tracemonkey`, but each carries the line beside it in the other column (`We validate our tracing
techniques in an implementation based which describes the activities…`), so the label alone cannot make the
reference's item.

**The rule tried, and its measurement.** The line builder keeps a cut the row already has when a run opening with a
bullet glyph stands across the gap — on both sides, so the bullet's own line is not extended by the column beside it
— and only for `• ◦ ▪`, which is what keeps a figure's `VM.` and a citation's `300.` from being read as numbering
(the numbered arm of `split_marker` had taken both, once in `tracemonkey`'s figure, and produced nonsense items from
glyph runs). Measured: `list_item` **70 → 71 of 301**, `tracemonkey`'s **8 of 39** unchanged, and `math_batchnorm`
**69 → 70** rows only ours, 18 of them a piece of one reference item. The corpus report failed on exactly that
document, so the rule is refused and reverted.

**What the 23 still need.** Page-level column tracking — the lane model C43/C45/C48 and C62/C67 refused — because a
bullet's item only becomes one block when the builder knows which column each run belongs to. Nothing smaller has
moved the count: C67's paragraph split, C63's line cut and this bullet cut each cost a document and gained one item
between them.

**Checks.** With the rule in place the corpus report printed **15 passed, 1 failed** — `math_batchnorm: rows only
ours 69 → 70` — while the headings held (227 of 234). Reverted, the tree is byte-identical to `168c41d`
(`git diff --stat` empty, `cargo build` clean), so the report run on the clean tree stands: **exit 0**, 61 documents,
227 of 234 headings, `list_item` 70/301. `cargo fmt --all --check` clean, `documentation_test` **4 passed**. No push.

## C71 — the status rows and the Deferred list, checked against the tree (2026-12-06)

**Why.** C68 corrected the README against a measured run; the plan's own health rows had never had the same
treatment, and the cycles above them moved the numbers they quote. The audit read every figure in B1–B3 and every
claim in *Deferred* against the corpus report and the two baselines, and changed nothing that was true.

**What the corpus report printed at this audit** (clean tree, **exit 0**, 61 documents): `caption` **59** ours to
the reference's **56**, **38 of 56** answered, precision **30/47 · 63.8%**, recall **30/56 · 53.6%**; `list_item` **117** to **301**,
**275 of 301** answered, precision **70/95 · 73.7%**, recall **70/301 · 23.3%**; `section_header` **235** to **220**,
**204 of 220** answered, precision **186/208 · 89.4%**, recall **187/220 · 85.0%**; **512** reference items on no row
(**503** today — C73's pairing took nine off), of which `caption` **18**; headings **227 of 234** across 61
documents, the ones holding the least being
`master_animations_impress` 0 of 1, `drawing` 15 of 18, `math_gan` 15 of 16, `arxiv_attention` 29 of 30 and
`math_seq2seq` 34 of 35.

**Five pieces of drift, corrected.**

- **B1's tree.** The row said its figures were measured on the **C59** tree; 447 rows over 182 pairs is C59's, and
  **449 rows, 40 `same`, 144 `differs`, 97 only ours, order 85.2% of 183** is C63's — the numbered-heading cut that
  added two rows. The row now says C63 and lists that cut among the causes, beside C47, C57 and C59.
- **B3's missing heading.** The row named six of the seven: **227 of 234** leaves one on `math_seq2seq` (**34 of 35**),
  and it is `The translation by the RNNencdec-50 is` — the caption line Docling calls a heading that C35's row
  recorded. It is named now, so the enumeration adds to seven.
- **The `tracemonkey` caption figures in *Deferred*.** The bullet quoted C10's **27/56** and the order score of
  **84.1% over 165 matched blocks**; the tree reads **30/56** and **85.2% of 183**, B1's and B2's own numbers. The
  rest of that bullet held — 12 reference captions, 7 of ours, 5 spliced (Figures 1, 2, 6, 9 and 11 each stand inside
  a paragraph of ours, checked one by one), and the quoted `… the VM Figure 1. Sample program: …` is still the text
  we read.
- **The missing captions and C17a's cost.** The captions bullet said **20** missing captions; the report's census
  counts **18**. It also put the gutter/corridor model at **five** documents worse; `progress.md`'s C17a record says
  **seven** (`tracemonkey` 432 → 1,220 rows, placed items 41 → 23 in 16), so the bullet says seven.
- **`.doc` character formatting.** *Deferred* still listed it as outstanding, but C25/C26 landed the `CHPX` run
  properties and both readers use them (B5). The item now names the residue those cycles left: pictures stay
  placeholders and a run's face has no field in the model.

**What was checked and found true, and left alone.** B1's 449/40/144/97 and its seven `caption` items, the two of them
that still carry a column line (`Figure 7 shows … applied to a nested Later, the program mi…`, `Figure 12. … The speedup vs.
interpreter is s…`); B2's 18 unanswered and 59 of ours; B3's 227 of 234, its `section_header` precision and recall, C63's
`6.1 Calling Compiled Traces` and C65's two `math_batchnorm` headings (the document holds 19 of 19); its per-document
stories — `math_gan`'s digit row `1 1 1 { 5 5 5 5 5 5 7 7 9 9 9 9 1 / / /`, `arxiv_attention`'s one item
`Input-Input Layer5Attention Visualizations` (the same two labels the other way round), `master_animations_impress`'s
heading `page2`, which is the deck's own `draw:name`, and `drawing`'s three (`Ведомости и МАЗАЙ`, `Вкратце` and the
Moody's sentence); 38 of the 62 references publishing `"pages": {}`; C41's standard-14 widths and C62's page-8
measurement that *Deferred* quotes; the OCR workstreams' despeckle, deskew and vector-page rasteriser, all landed and
pinned by the tests the table names; and the example files *Deferred* points at
(`docs/history/plan-2026-11-19.md`, `docs/a5-decision-notes.md`, `docs/a4-release-rehearsal.md`).

**Checks.** The figures are the clean-tree corpus report's own table (**exit 0**, 61 documents, 227 of 234 headings);
`heading-baseline.json` and `compare-baseline.json` for the per-document counts and B1's rows and order; the reference
JSONs for the 38-of-62 page count and for every caption and heading text quoted. `documentation_test` **4 passed**.
Docs only — no source file touched, so the ratchet stands over the same tree and the full gate was not rerun. No push.

## C72 — the formula gap, classified and refused (2026-12-06)

**Why.** `formula` was the label table's last unclassified row, and the census said **59** reference formulas stood on
no row of ours — never examined since F3, while `list_item` (C70), the captions (C17b) and the status rows (C71) had
all been taken apart. The row is not the worst by count (`text` is), but by the share of the reference's items we meet
it was second to `list_item`: **73 of 132 · 55.3%**.

**Where the 59 are.** The reference writes 132 formulas over the corpus, and **38** of them are DOCX equations
(`math-mso2k7`, `math-subscripts`, the bold/italic fixtures), all met. The other **94** are the five maths PDFs
(`math_layernorm` 35, `math_seq2seq` 24, `math_batchnorm` 19, `math_gan` 10, `arxiv_attention` 6), and we met **35**
of them, so the whole gap is those documents. Read box against box (the reference's `BOTTOMLEFT` provenance against
our `TOPLEFT`), the 94 fall **30** on one of our `formula` items, **63** inside a paragraph and **1** inside a caption.

**Why the 63.** `pdftotext -bbox` says which of them stand on their own baseline: **48** share it with no other word —
display equations we swallowed into a paragraph — and **16** share it with prose, inline math inside a sentence that
Docling lifts out as its own item. Fifteen of the sixteen are `math_batchnorm`, whose introduction is the paper's
prose with formulas set into it (`Deep learning has dramatically advanced the state of the art in …`); that reading is
C11's accepted scope, not a defect. The 48 are the gap, and their cause is one arm of `formula_shaped`: a word of four
letters or more outside the sixteen-word `FORMULA_WORDS` vocabulary makes the line prose, so an equation that names its
own objects is refused — `MultiHead(Q, K, V ) = Concat(head1, …, headh)W O`, `FFN(x) = max(0, xW1 + b1)W2 + b2`,
`P E(pos,2i)= sin(pos/100002i/dmodel)`, `lrate = d−0.5model · min(step_num−0.5, step_num · warmup_steps−1.5)`.

**The rule tried.** A second arm, `names_a_relation`, beside `formula_shaped` in `is_formula_line`: a line carrying a
relation (`=`, `<-`, `->`) or one of the TeX notation marks, with no word from `PROSE_WORDS` in it, no sentence's
ending and no mark a mis-decoded font leaves (brackets, `$ % & ? < > \`), is an equation whatever its names are long.
It is deliberately weaker evidence than the vocabulary arm, so it asks for the two things a vocabulary cannot: a
relation, and the absence of the words a sentence is made of.

**What it measured.** `formula` **73 → 93 of 132** — the largest recall gain any cycle has measured — precision
**93/95 · 97.9%**, ours **80 → 110**: the softmax/MultiHead/PFFN displays of `arxiv_attention`, the objective and
gradient lines of `math_gan`, layernorm's equations 7–14, seq2seq's attention and decoder lines, and batchnorm's
`BNγ,β : x1...m→ y1...m`. And the ratchet refused it on the rows: `arxiv_attention` rows only ours **67 → 68** with
character agreement **99.3% → 98.8%**, `math_batchnorm` **69 → 73** with **100.0% → 99.7%**, `math_gan` differs
**70 → 71**, `math_layernorm` differs **76 → 78**, `math_seq2seq` rows only ours **59 → 60**; `table` recall fell
**49 → 48 of 77** and `text` **2176 → 2168** of 2919. Splitting a paragraph around an equation is what the reference
does, but our split leaves the pieces one-sided where the reference keeps one item, which is the same cost C3 and C7
measured before on the same boundary.

**Two repairs made on the way, worth recording.**

- **The heading on the equation's own baseline.** Reading the whole line first took `math_batchnorm`'s `1 Introduction`
  heading with the display it introduces (`1 Introduction ℓ = F2(F1(u, Θ1), Θ2)`), dropping the document to **18 of 19**
  headings. The split now runs before the whole-line test, so C7's case still splits and the heading returns.
- **Table headers.** Batchnorm's AlexNet table header (`type patch size/ output depth #1×1#3×3…`) read as a formula
  because `×` is a notation mark; `#` is a column header's mark and no equation's, so it now rejects such a line. That
  also restored `3.3 Batch Normalization enables higher learning rates`, which the alignment had lost.

**After both.** Headings **227 of 234** (the accepted count), `section_header` **235 / 204 answered / 187 · 85.0%** and
`caption` and `list_item` unchanged, `formula` at 93 — and still the five documents above. Refused.

**Checks.** The corpus report three times with the rule in place: first (rule without the split order)
`math_batchnorm: headings held 19 → 18`; second (split first) headings held, `3.3 …` unmet; third (with `#`)
**15 passed, 1 failed** on the five documents, 227 of 234 headings, 61 documents. Reverted, `git status` clean and
`git diff --stat` empty against `55f531b`, so the accepted tree is the one the baselines were recorded on.
`cargo fmt --all --check` clean, `documentation_test` **4 passed**. Docs only in this commit — no source file is
changed from the accepted tree. No push.

## C73 — the table row, and the half of it that was the comparison's own (2026-12-06)

**Why.** `table` was the last row of the label table nobody had taken apart: the reference writes **77** tables over the
corpus, we emit **90**, **48** were answered — precision **48/66 · 72.7%**, recall **48/77 · 62.3%**, the worst recall
after `list_item`. C72 had just taken `formula` apart by the same method, so this row went the same way.

**What the rows say.** Over the 37 documents of `test-data/real`, **34** reference tables stand on a row, **16** on no
row of ours, and **40** of our own tables on a row with no reference table. The missing sixteen were not a reading at
all. `calibre_demo` publishes six grids and its body tree names **three texts**; its groups reach 57 items, and **one**
of the six tables is referenced anywhere in the tree. `blocks()` appends what the tree never reached after everything it
did, in array order — every text, then every table — so the reference's tables stand at the very end of its order while
ours stand beside the paragraph that introduces them. The alignment may not cross, so it cannot reach across those
hundred-odd blocks, and it reported the same six grids twice: five of them with **identical text** in both readings
(`ITEM | NEEDED / Books | 1 / Pens | 3 / …`), one row "only ours" and one "only the reference" for the same table.

**What was built.** A pass after the alignment, `pair_identical_tables`: two blocks of kind `table` that stand alone on
either side, carrying the same normalised words, are that table whatever order a producer put it in. Each table of ours
takes the first unclaimed table of the reference's with its words, in order, so a document that repeats a grid pairs it
with the one beside it; both sides must have carried words, and a table whose row already holds a counterpart is never
touched. The joined row is the comparator's own `row_for`, so it carries the usual verdict and can say `Same` when the
cells and the label agree.

**What it measured.** `table` **48 → 58 of 77** answered, precision **48/66 → 58/73 · 79.5%**, recall **62.3% →
75.3%**; the 37-document census goes **16 → 8** reference tables on no row and **40 → 32** of ours on a row without one.
`text` moves with the join — **1630 → 1639** ours, **2586** answered, recall **2176/2919** unchanged, precision
**1051/1222 → 1054/1225** — and nothing else does: `list_item` 70/301, `caption` 30/56, `formula` 73/132,
`section_header` 187/220, headings **227 of 234**.

**What is left, and it is a reading.** The eight still missing are every one of them a PDF table our reader takes for a
paragraph or a picture: `arxiv_attention` p6 (the layer-complexity table), `math_batchnorm` p7 (steps to accuracy),
`math_gan` p7 (graphical vs undirected models), `math_layernorm` p4 and p8 (weight-matrix and SICK tables),
`math_seq2seq` p15 (source sentences) and `tracemonkey` p8 and p12 (tag and loop tables). The other side of the row is
the 32 tables of ours with no reference table on the row — `irs_f1040`'s form lines, `math_layernorm`'s number grids,
`math_batchnorm`'s architecture rows, `drawing`'s empty grids — which is the reader splitting a table the reference kept
as one item. That split is the next cycle's question on this row, not this one's.

**Checks.** Corpus report with the pass in place: **16 passed, 0 failed** — 61 documents, 227 of 234 headings, the label
table and census above — so the ratchet and the heading baseline both stand without an update. `cargo test
-p pdfextractor-ui --lib`: **132 passed**, including the two new tests (a grid the reference tree leaves out pairs with
its own words; two different grids left alone stay two rows). `cargo fmt --all --check` clean; `documentation_test`
**4 passed**. No push.

## C74 — the last two rows classified: `title`, and the table row's reading half (2026-12-06)

**Why.** C73 left the table row's reading half named but not read, and `title` was the only row of the label table never
examined. Both were measured this cycle; neither turned out to be a rule.

**`title`.** ours **20**, the reference's **16**, **13** answered, precision **12/20 · 60.0%**, recall **12/16 ·
75.0%**. Over the 37 corpus documents we write nine titles, and the comparison's verdict on each is the whole story:
README's one is the reference's title; **seven** are the papers' own titles that Docling files as `section_header` —
`Attention Is All You Need`, `Generative Adversarial Nets`, `Layer Normalization`, `Batch Normalization: Accelerating …`,
`NEURAL MACHINE TRANSLATION …`, `Trace-based Just-in-Time …` and `basicapi`'s `Table Of Content`; **one** is
`irs_f1040`'s form banner, `Department of the Treasury—Internal Revenue Service`, where the reference has the OMB number
as text and no title at all. A paper's title is a title: no page-given rule would call it a section header without
copying Docling, which is C33's rule, and the form's banner is the largest line of the page it heads. Refused before a
rule was built.

**The table row's reading half.** C73's eight remaining reference tables split by cause, four and four.

- **Four pages draw no vertical rule at all.** booktabs sets a table with horizontal rules only (`arxiv_attention` p6,
  `math_batchnorm` p7, `math_layernorm` p8, `tracemonkey` p12), and the reader's grid is built from **vertical** rules
  (`ruled_columns`, `is_table_row`, `continues_table`), so the tables' text stays a paragraph — `Layer Type Complexity
  per Layer Sequential Operations …` — and on `math_batchnorm` p7 four of the rows come out as `section_header`
  (`2.7 · 106 74.8% 69.8%`, `2.1 · 106 73.0%`, `13.3 · 106 72.7%`, `31.0 · 106 72.2%`).
- **Four are pictures of ours with no image.** `math_gan` p7, `math_layernorm` p4, `math_seq2seq` p15 and
  `tracemonkey` p8 each carry a picture whose `image` is `{mimetype: null, size: null}` — a vector region filed as a
  figure — with the table's own text standing inside its box as separate paragraphs.

**The reach test.** The obvious rule for the second half — a picture with no image whose region holds text is a table
— was measured against the corpus before being built: **38** no-image pictures over the 37 documents, **23** of them
with our own text items wholly inside, and only **four** of the 23 are the reference's tables. The other nineteen are
real figures with labels set as text (`arxiv_attention`'s attention visualisations, 7 to 23 items each; `tracemonkey`'s
figures), so the rule would reclassify nineteen figures to win four tables. Not built.

**What the row needs instead.** A detector for a table drawn by horizontal rules alone — rows whose cells line up
between a pair of rules — and, for the vector regions, a way to tell a table's aligned cells from a figure's scattered
labels. Both are features, not rules, and both are the next cycle's work on this row.

**Checks.** The censuses are geometry over the converted corpus in `/tmp/c70` (C73 changed only the comparator, so that
reading is current) with `pdftotext -bbox` for the baselines; the tree is byte-identical to `074e4c7` — `git status`
clean, no source file touched — so C73's corpus report (**16 passed, 0 failed**, 61 documents, 227 of 234 headings) and
`pdfextractor-ui`'s **132 passed** stand over it. `documentation_test` **4 passed** after the edit. No push.

## C75 — the column that need not line up, and the tables it does not win (2026-12-06)

**Why.** C74 left the table row with two named gaps and no fix: four booktabs tables whose pages draw no vertical rule,
and four vector regions filed as pictures. The first looked like a one-line miss, because the reader already starts
tables without vertical rules — `is_table_row` asks only for two short cells and `continues_table` carries the run on.

**What the page says.** Turned on `arxiv_attention` page 6, the complexity table's rows are there, split into cells, and
they fail `continues_table` by one cell: `[151, 303, 429]` and `[173, 303, 429]`. The first column's *start* moves with
the word in it — `Self-attention` against `Recurrent` — while the second and third stand at 303 and 429 in every row.
`continues_table` asks every cell's left to agree within 6 pt, so one centred or indented column loses a table whose
other columns line up exactly.

**The rule tried.** Continue when at least **two** cells agree and they are at least half the row — the weakest test a
table with one uneven column needs. It found six tables and none of them the reference's: `arxiv_attention` **12 → 13**,
`math_batchnorm` **6 → 9**, `tracemonkey` **1 → 2**, `math_layernorm` unchanged at 6. Over the corpus: `table` recall
**58/77 → 58/77** (unchanged), ours **90 → 96**, precision **58/73 → 58/74**; `caption` **30 → 28** of 56 (precision
28/45), `text` **2176 → 2175**, `section_header` ours **235 → 233**; and two documents read worse — `math_batchnorm`
rows only the reference **45 → 47**, `tracemonkey` rows only ours **97 → 99**, 25 of them a piece of one reference item.
The rows the rule groups are not the reference's tables: on `arxiv_attention` the new table stands at t≈335, not at the
complexity table's 112–187, and on `math_batchnorm` at t≈84 with two rows of the six. Refused; reverted.

**What this says about the detector.** A column boundary is not where a cell's text starts. The booktabs tables centre
their entries, and what stays put across their rows is the *extent* — the row's right edge and the rightmost column —
not the lefts. A detector built on lefts alone cannot find them; it needs the rules the page draws (the horizontal
pair above and below the run) or the gaps between the columns. That is the next cycle's starting point, and it is a
detector, not a looser threshold.

**Checks.** Corpus report with the rule in place: **15 passed, 1 failed** on the two documents above (61 documents,
227 of 234 headings, label table as recorded). The five documents converted by hand gave the per-document table counts.
Reverted, the tree is byte-identical to `5fd847b` — `git status` clean, `git diff --stat` empty — so C73's report
(**16 passed**) and C74's numbers stand over it. `cargo fmt --all --check` clean, `documentation_test` **4 passed**.
No push.

## C76 — the cycle rows' present-tense figures, audited against the tree (2026-12-06)

**Why.** C71 audited B1–B3 and *Deferred* but left the cycle rows alone, on the argument that they record what was
measured when they were written. That is right for a figure tied to a named build; it is not right for a row that says
what the **tree** measures now. `C17b` is the clean example: "**The 20 missing captions stay missing** … they stay
counted in the report's missing section (`caption` **20** of **559**)" — the report counts **18** of **503** today.
Same idiom as C71, one layer down.

**The policy applied.** A figure that names its build or says "measured then" stays as written (C17a's 1,220 rows,
C33's 117 → 119, C44's "at `HEAD` 215 of 234", C56's 84 → 85, C63's 226 → 227, C71's own record of its run). A sentence
that states the tree's, the report's or the baseline's **current** content, or speaks in the present about them, gets
today's number or becomes past tense.

**Twelve statements in nine rows, fixed.**

- **C17b** — the missing captions: "**20** when this was written, **18** today", and the census is `caption` **18** of
  **503**, not 20 of 559.
- **C37** — `HEADING_FLOORS` "now holds … 23 documents, **220** headings today (**207** when this was written)": the file
  has grown by C40–C65's headings (verified by parsing the array: 23 entries, sum 220).
- **C43** — `math_batchnorm` "held 18 of the reference's 19" … "**19 of 19** today, C65's compound hyphen".
- **C46** — the `irs_f1040` order share: the page-model build's **0.973** was not kept; the baseline records **0.968**,
  `math_seq2seq` at **0.9435**.
- **C60** — "the status rows **now** quote" became "**then** quoted", with C71's re-audit beside it (B1 **449 rows · 40
  `same` · 144 `differs` · 97 only ours · 85.2% of 183**; B3 **227 of 234**).
- **C62** — "*`list_item` recall 116/301*" was the `ours` column in the recall position; it now says **116 of the
  reference's 301**, the `ours` column, corrected by C70 and **117** today.
- **C69** — the census is **503** items with **19** tables, not 512 with 28; C73's pairing took nine off, and the
  sentence says so.
- **C24** — "four unanswered boxes **are** three defects" → "**were**": one box is unanswered today and four disagreed.
- **C66** — the 47-block tally is "at this measurement", with its parts in the past tense, since two more
  `section_header` disagreements have accrued since.

**Checked and left true.** The label table exactly as C70–C75 state it (`list_item` 117/301/275; `caption` 59/56/38 with
precision 30/47; `formula` 73/132; `text` 2176/2919; `table` 90/77/58; `section_header` 235/220/204 with 186/208 and
187/220; `picture` 86/111; `page_footer` 60/70); C68's whole block (`tracemonkey` 449 rows, agreement 99.1%, order
85.2% of 183, `section_header` 27/28 and 26/27, **79** items on no row, **61** documents, `caption` 30/56, `text`
2176/2919), confirmed against `--compare` and the baseline; C65's 187/220 and 186/208; the **38 of 62** references with
`"pages": {}`; the document facts C16, C18, C21, C31, C32, C34, C35, C38, C41, C42, C47–C49, C54, C57 and C59 state;
and every historical measurement that names its build.

**Checks.** Each figure was re-read from the accepted tree's corpus report (`/tmp/c73-report.txt`: **exit 0**, 61
documents, 227 of 234 headings, the label table and the 503-item census), from
`test-data/golden/compare-baseline.json` (`tracemonkey` 449/40/144/97, agreement 0.9908, order 0.8518 over 183;
`irs_f1040` 0.9683; `math_seq2seq` 0.9435), from the `HEADING_FLOORS` array (23 entries, sum 220), and from `--compare`
on `tracemonkey` (27/28, 26/27, 79 items on no row) and `irs_f1040` (`checkbox_unselected` 47/51 and 39/54, **1** on no
row) — `--compare` then exported its JSON beside the input (it is now refused without `-o`, so it cannot write
there), and the two files it wrote in `test-data/real` were removed again (they are gitignored, and
`documentation_test` counts that directory's files, which is how they were caught). Docs only — no source file touched, `git status` clean against `701cbc4`, so C73's report and
`pdfextractor-ui`'s **132 passed** stand over the tree. `documentation_test` **4 passed**. No push.

## C77 — the release gate over the finished tree (2026-12-06)

**Why.** With the cycle table closed at C76, "finish" is the plan's own health gate over the tree
that is being handed over: rustfmt, the workspace clippy at `-D warnings`, and
`scripts/test.sh --full` with the Docling oracle, the corpus ratchet and `documentation_test`
inside it.

**The first run found a real failure.** `cargo fmt --all --check` exit 0; `scripts/test.sh --full`
exit 0 (**104 targets, 1,493 passed, 0 failed, 1 ignored**); `cargo clippy --workspace
--all-targets --locked -- -D warnings` **exit 101**. Five findings:

| Where | Lint | Fix |
|---|---|---|
| `crates/layout/src/lib.rs:1735` | `too_many_arguments` 9/7 — `paragraphs_in` | its page is one `PageType` value now |
| `crates/layout/src/lib.rs:2264` | `too_many_arguments` 8/7 — `analyze_page_with_headings` | its page is one `Page<'_>` value now |
| `crates/pipeline/src/lib.rs:763` | `too_many_arguments` 8/7 — `convert_pdf` | `preview` + `preview_dpi` became one `Preview<'_>` |
| `crates/pdf-parser/src/content.rs:1059` | `manual_range_contains` | `(0.0..=SIZE_CHANGE_GAP_EM).contains(&gap)` |
| `crates/docx-parser/src/parser.rs:2707` | `while_let_loop` | `while let Ok(event) = reader.read_event_into(&mut buf)` |

The layout pair and `convert_pdf` were recorded as pre-existing on 2026-12-04, when a narrow run
reported them and left them; the other two had never been seen because clippy stops compiling at
the first failing crate, so the DOCX and PDF readers were never linted in that run. None is a
behaviour change, and none is silenced: the arguments that made the functions wide were a page's
five facts, a page's three type facts and a preview's two, so each became a value.

- **`Page<'a>`** — `size`, `number`, `pictures`, `rules`, `vertical_rules` — is the public
  `analyze_page_with_headings` page argument. The tallest type on the page stays out of it: the
  function measures it from the page's own rows.
- **`PageType`** (private, `Copy`) — `size`, `number`, `tallest` — is built once inside
  `analyze_page_with_headings` and handed to each of the four `paragraphs_in` calls, which no
  longer repeat three arguments apiece.
- **`Preview`** (private, `Copy`) — `path`, `dpi` — is `convert_pdf`'s preview argument.

Each function keeps its old locals (`let page_no = page.number;` …), so the bodies and the
reading are untouched; `analyze_page`, `analyze` and every other public signature are unchanged.
Call sites changed: 3 in layout (the wrapper and two tests), 1 in the pipeline.

**The second gate.** `cargo fmt --all --check` **0**, `cargo clippy --workspace --all-targets
--locked -- -D warnings` **0**, `scripts/test.sh --full` **0** — **104 targets, 1,493 passed, 0
failed, 1 ignored** (`preview_cost`), the Docling oracle through
`~/.venvs/pdfextractor-docling/bin/python`, the Works bridge test skipping by name
(`PDFE_WORKS_SAMPLES` unset), and `documentation_test` green at 1,494 listed tests. The corpus
report and the heading baseline are among the 104, so the ratchet confirms the refactor read
nothing differently.

**Also recorded.** `--compare` then exported its JSON beside the input: two such files landed in
`test-data/real/` during C76's audit (gitignored, so `git status` stayed clean) and
`documentation_test`, which counts that directory's files, caught them. Removed; the fixture
tree is back to 37. **Fixed after this record:** a comparison run is now refused without `-o`,
so it cannot write beside the corpus it reads (commit `639292e`).

Local only, no push.

## C78 — the rules that bracket a table, and the columns inside the span (2026-12-06)

**Why.** C75 ended on a detector, not a threshold: "A column boundary is not where a cell's text
starts … it needs the rules the page draws (the horizontal pair above and below the run) or the
gaps between the columns. That is the next cycle's starting point." This cycle built the rules
half.

**What the page draws.** Our own rows and the page's published rules, printed from a temporary
dump (removed with the cycle):

- `arxiv_attention` p6 draws **three** rules, all spanning 118.6–493.4, at y 113.2, 138.6 and
  186.9. Between the outer two stand rows 3–8 — the header (`Layer Type Complexity per Layer …`,
  then `Operations`) and the four data rows — every one of them beginning its first cell at 125.
- `math_layernorm` p8 draws **four**, all 111.0–498.7, at 320.3, 335.3, 350.2 and 384.9. Rows 38–42
  stand between the outer pair, all beginning at 117.
- `tracemonkey` p12 draws **two**, at 82.2 (65.4–544.7) and 352.5 (54.0–556.1). Rows 1–26 stand
  between them, all beginning at 71; the header row 0 stands *above* the first rule and is left as
  text.
- `math_batchnorm` p7 draws **one**, at 154.4 across 87.3–301.8 — the left column's chart box. Its
  table is in the right column, x 329–533, with no rule near it. The fourth booktabs table is still
  out of reach, and that is a fact about the page, not a threshold to loosen.

**The rule.** `bracketed_runs` pairs the page's horizontal rules whose ends agree — within 5% of
the narrower width, at least 90% of it shared, which admits `tracemonkey`'s top rule ending 11 pt
inside its bottom one and rejects a footnote separator crossing a table's rule — and which stand
outside the page's furniture bands. Every row whose centre stands between the pair and inside its
width belongs to it, provided the rows are contiguous, sit at the page's row pitch (3 em between
boxes), and — the test applied to the **outermost** pair beginning at a row — mostly (three in
four) begin on the first column's edge. The outermost is what keeps an algorithm's caption from
becoming a table when the listing under it is refused.

**What it found, and what it cost.** `table` ours **90 → 94**; the reference's tables answered
**58 → 62 of 77** — recall **75.3% → 80.5%**, precision **62/78 · 79.5%** (unchanged). `text`
falls as the tables rise (**2176 → 2136** of 2919, ours **1639 → 1628**), `caption` loses one
(**59 → 58**), `section_header` is unchanged at 235, headings stay **227 of 234**. The ratchet
refused it in three places: `arxiv_attention` rows that differ **95 → 96**, `math_layernorm`
**76 → 78**, and `tracemonkey` reading order **85.180% → 85.036%** over 183 matched blocks.

**The guards, measured.** Without the margin rule, `basicapi` p1's own border — rules at 19.5 and
813.5 of 842 pt, bracketing the title `Table Of Content` and two contents lines whose lefts are
238, 45 and 61 — is a table, and the title is lost (**0 → 1**). Without the outermost and alignment
tests, `math_gan` p4's algorithm box — rules at 82.3, 115.6 and 340.7 across 108–504, 21 rows
beginning at 108, 108, 108, 118, 128, 138 … — is a table, and its two `end for` lines stop being
headings (**1 → 3** tables, headings **224 of 234** against the baseline's 227). With both guards,
headings are back to 227 and the ratchet's three regressions are all that is left.

**What this says about the detector.** A bracketed run is a table, but the reading still has **one
cell per row**: these producers emit a row as a single span (`3d-cube 25 27 29 3 0 1.1 1.1 1.2
2.20x`, `Method SICK(r ) SICK(ρ) …`), so the columns live inside the string and the comparison has
no cells to line up against the reference's. The next cycle's work is therefore inside the span —
the gaps between its fields, read from the words' own positions — measured on these same three
pages, not another rule about which rows are a block.

**Checks.** The corpus report with the detector and the CLI rebuilt: **15 passed, 1 failed**, the
ratchet naming the three documents above (61 documents, 227 of 234 headings). Reverted,
`git status` clean and the same report **16 passed, 0 failed** with the baseline's own numbers
(`table` **90 · 58/77 · 75.3%**, headings **227 of 234**), so the ratchet and heading baseline
stand over the committed tree. `documentation_test` **4 passed** after this record. One trap worth
writing down: `corpus_report_test` converts with `target/debug/pdfextractor-cli`, which
`cargo test -p pdfextractor-ui` does not build — a run of new layout code needs
`cargo build -p pdfextractor-cli` first, and one measurement here read the previous binary before
that was noticed. No source kept, no push.

## C79 — the section records' present-tense figures, audited against the tree (2026-12-06)

**Why.** C76 audited the plan's cycle rows; `progress.md`'s sections are where those rows' numbers come from, and they
carry the same idiom one layer down — a sentence about what the report or the census says now, written when it said
something else. C71's audit covered B1–B3 and *Deferred* only, so the sections themselves had not been read against
the accepted tree since.

**The policy.** C76's, applied to sections: a figure tied to a named build or a dated measurement stays as written
(C17a's 1,220 rows, C24's "measured again 2026-12-03", C33's 207 in that gate's record, C43's refused-build table,
C44's "at `HEAD` 215", C71's own run, the Workstreams table's dated runs); a sentence that states what the report, the
census or `--compare` holds **now** gets today's number or becomes past tense.

**Eight statements in six sections, fixed.**

- **C17b's floor** — "The 20 missing captions stay missing … they stay in the report's missing section (`caption`
  **20** of 559 …)" now says **18** today (**20** when this was written) and `caption` **18** of **503**, not 20 of
  559.
- **C60** — "the measurements the rows **now** quote" → "**then** quoted": C59's table is still the table's, but C71
  and C76 have moved the rows that quote it since.
- **C69** — the census sentence is past tense ("then said **512** … it says **503** today: C73's table pairing took
  nine off"), the label list reads `table` **19** where it said 28 (with "28 when this was measured" beside it), and
  "The report's 512 covers those 494 plus the 18" is "That run's 512 covered".
- **C71** — "**What the corpus report prints now**" → "**printed at this audit**", with "(**503** today — C73's
  pairing took nine off)" beside its 512.
- **C76** — its Checks said "`--compare` exports its JSON beside the input", which `639292e`'s refusal (a comparison
  run with no `-o` exits 1) makes false; it reads "then exported … it is now refused without `-o`".
- **C77** — the same sentence in its "Also recorded" paragraph → "then exported" (the paragraph's own "Fixed after
  this record" note already carries the refusal).

**Checked and left true.** The label table exactly as C70–C75 state it (`list_item` 117/301/275, `caption` 59/56/38
with 30/47 and 30/56, `formula` 80/132 and 73/132, `text` 2176/2919 with 1639/2586/1054-1225, `table` 90/77/58,
`section_header` 235/220/204 with 186/208 and 187/220, `title` 20/16/13 with 12/20 and 12/16, `picture` 129/111 and
86/111, `page_footer` 65/70); C68's block (`caption` 30/56, `text` 2176/2919, `tracemonkey` 449 rows, 99.1%, 85.2%
of 183, 61 documents, 79 items on no row); C71's least-heading list (`master_animations_impress` 0 of 1, `drawing` 15
of 18, `math_gan` 15 of 16, `arxiv_attention` 29 of 30, `math_seq2seq` 34 of 35); C73's table 58/77 and text
1639/2586; C74's title row; C75's and C78's refused records; C37's `HEADING_FLOORS` "at what this run measured, 207"
(23 entries, sum 220); C46's baseline pair (0.9683 HEAD, 0.9729 the refused model); the **38 of 62** references with
`"pages": {}`; and every dated measurement — C17a's 1,220 rows, C24's "measured again 2026-12-03" with its four boxes,
C33's 207 in that gate's record, C43's refused-build table (18 of 19, the build the ratchet refused), C44's 215 at
`HEAD`, C62's 116 with C70's correction recorded beside it, C64's "90 ours to the reference's 78" (its own
measurement, beside C73's 77 in the label table), and the Workstreams table's dated runs.

**Checks.** Each figure was re-read from the accepted tree's corpus report (`/tmp/report-reverted.log`: **16 passed,
0 failed**, 61 documents, 227 of 234 headings, `table` **90 · 58/77 · 75.3%**, the **503**-item census with `table`
19 and `caption` 18) and from `test-data/golden/compare-baseline.json` (`tracemonkey` 449/40/144/97, agreement 0.9908,
order 0.8518 over 183; `irs_f1040` 0.9683; `math_seq2seq` 0.9435). Docs only: no source file was touched, so C73's
report and `pdfextractor-ui`'s **132 passed** stand over the tree. `documentation_test` **4 passed** after the edits;
`cargo fmt --all --check` clean. No push.

## C80 — the columns inside the span, and the three rows they still cost (2026-12-06)

**Why.** C78 found the booktabs tables from the pair of rules bracketing their rows, and the ratchet refused them because
the producers set each row as one span: the table arrived with one column per row, and a comparison cannot line one
column up with the reference's four. C75 had already measured that the columns cannot be recovered from cell lefts — the
first column is centred, so its left moves with the word in it — and C78 named the next step as the columns *inside* the
span, the gaps between fields, measured on the same three pages. This cycle took that step.

**What was built.** The parser now records the blanks a run holds. A same-line `Td` that opens a blank at least an em
wide, or a `TJ` whose kern moves the pen at least an em, appends a `RunGap` to the `TextSpan`: the byte offset where the
blank opens and the fractions of the run's own width where the text on either side of it ends and starts, measured from
where the pen really was and not from a count of glyphs. A rotated run carries none, and neither does a right-to-left
line: its text is put back into reading order, so the drawn text's byte offsets are not the reading order's — the first
build panicked on `rtl_arabic` and `rtl_hebrew` for exactly that reason, and the gaps are now dropped where the letters
move.

The gap crosses the pipeline as `SpanGap` on `Span` and changes nothing about how a line is read: `to_rows` builds each
row's `entries` — its spans split at the blanks — beside `cells`, one per span, and the page's runs, headings, columns
and paragraphing are all read from `cells` as before. Only a table the rules bracket reads the entries.

`bracketed_runs` is the detector C78 built, rebuilt on those entries. It pairs the page's horizontal rules that stand
outside its furniture bands and are at least 15% of the page wide when the two agree at both ends (within 5% of the
narrower width and with 90% shared), and takes the rows whose centres stand between them and over them: contiguous, at
one pitch, at least three of them, and with three in four opening a cell on the first column's edge. The outermost pair
wins, so a mid-rule cannot read half a table; the page's own vertical rules still win where they place a row, so a ruled
table keeps its grid. A wrapped header line — a row with no entries of its own, standing close under the row above and
inside its width — is folded into the cell whose span holds it, which is what turns `Sequential` over `Operations` into
one cell.

**What it reads.** `arxiv_attention` p6's complexity table is now a four-column table with the reference's own header
(`Layer Type · Complexity per Layer · Sequential Operations · Maximum Path Length`) and its four rows — the structure
C78 could not produce at any cell left — and `math_layernorm` p8's Table 3, `tracemonkey` p12's SunSpider table and one
more are tables too. `basicapi`'s border is not a table (the pair it draws is a box, not two rules agreeing over rows) and
`math_gan`'s algorithm box keeps its single table, so C78's two guards hold without their margin and outermost tests.

`table` ours **90 → 94**, the reference's tables answered **58 → 62 of 77** — recall **75.3% → 80.5%** — with
precision **62/79 · 78.5%** and `text` falling with the tables (**2176 → 1626** of 2919, ours). Headings are unchanged
at **227 of 234**. A minimum of two rows instead of three with the same detector finds two more tables — **98** ours,
**63/77 · 81.8%**, precision **63/82 · 76.8%** — and costs one more `math_layernorm` row; both were measured.

**The ratchet.** It refuses both readings, by one row in each of three documents, and the three are the same ones C78
named: `arxiv_attention` rows that differ **95 → 96**, `math_layernorm` **76 → 78** (77 with the two-row minimum),
`tracemonkey` **144 → 145** with rows only ours **97 → 98**. The tables are found and their cells now line up; what the
comparison still counts is a row of a table the reference sets one way and we set another, and three of those are enough
to make three documents read worse. Nothing was kept.

**Checks.** With the detector and the CLI rebuilt, the corpus report **15 passed, 1 failed**, the ratchet naming those
three documents (61 documents, 227 of 234 headings); the two-row variant the same, with its own three lines. Reverted,
`git status` clean and the tree byte-identical to `5fb4d9a`: the corpus report **16 passed, 0 failed** with the baseline's
own numbers (`table` **90 · 58/77 · 75.3%**, headings **227 of 234**), `cargo fmt --all --check` clean, and
`documentation_test` **4 passed** after this record. No source kept, no push.

## C81 — the vector-region tables, and the figures a grid rule takes with them (2026-12-06)

**Why.** C74 opened the table row's second half and measured its naive reach: four reference tables — `math_gan` p7,
`math_layernorm` p4, `math_seq2seq` p15 and `tracemonkey` p8 — stand as pictures of ours that carry no image, and
reading every no-image picture that holds text as a table reclassified nineteen figure regions to win those four. C74
concluded that the next attempt needed a sharper rule and named the other half as still open. This cycle measured that
sharper rule before building it: not "this region holds text" but "the text inside this region is laid out as cells".

**The rule measured.** For each no-image picture in the converted corpus, the words `pdftotext -bbox` places inside its
box, on the picture's page. Rows are words whose baselines agree within 2 pt. Cells within a row are split at blanks of
at least one em (the region's median word height). A **column boundary** is an x the rows' blanks cover in most rows —
a table's columns are blank bands its rows share, which stays true when the cells are centred, the reason C75 found
that shared cell lefts do not work. A region reads as a grid when at least three rows carry cells and the region holds
two boundaries shared by three rows in four (strict), or one boundary shared by three rows in five (loose).

**What the corpus holds.** 38 no-image pictures; 35 have words inside their box; 12 of those 35 overlap a reference
table. Strict, 16 regions read as grids — 8 over a reference table, 8 over none — and only **two** of C74's four are
among them: `math_layernorm` p4 (five boundaries, all five rows agreeing) and `tracemonkey` p8. `math_gan` p7 fails at
the share: 34 rows, 27 with cells, and its best shared band covers 67% of them. The three `math_seq2seq` p15 boxes hold
six rows each and share exactly one band, the source|target rule, at 100% — one boundary, not two.

**Why it is not built.** Loose catches all four and the other eight tables already read, but flags 25 of the 35
regions, 13 of them no table at all. At the share that finds the four, two figure regions are claimed for every table
won, and the rule would replace a picture and its paragraph with a table — the false claims are readings lost, not
labels. The four tables cannot be told from the figures by the blanks inside the region, so the table row's last half
is geometry-exhausted the way the caption boundary was in C17b, and the four stay counted in the report's missing
section. Recorded, refused before building; no source file touched.

**Checks.** The probe reads `/tmp/c70` and `pdftotext -bbox`, both read-only. The tree is byte-identical to `39ffb4b`;
the accepted corpus report stands over it — **16 passed, 0 failed**, 61 documents, `table` **90 · 58/77 · 75.3%**,
headings **227 of 234**. `documentation_test` **4 passed** after this record and `cargo fmt --all --check` clean. No
source kept, no push.

## C82 — the census's biggest row, taken apart: what the 503 items are (2026-12-06)

**Why.** C81 closed the table row's last half, which leaves the census as the biggest unexplained
number in the report: **503** reference items stand on no row of ours, and **333** of them are
`text` — the row a reader would take for prose we failed to read. The `formula` row's 59 sits
beside it the same way. This cycle asked what those items actually carry, and made the report say
it, because a census that cannot separate "nothing to read" from "text we did not read" is not a
measurement a cycle can be planned from.

**What changed.** `MissingLabel` (`crates/ui/src/diff.rs`) gained `letterless`, a count of the
group's items whose own text has no letter or digit in it — the reference's empty placeholder
beside a picture, a rule or a drawn equation. `missing_labels` fills it, the count is the report's
own and is not sent to the page (the window's shape of a group is what `page_shape` pins), and the
corpus report prints it beside each group (`333 item(s), 172 with no letters`), the way a row
already tells its letterless items from prose. A unit test pins an empty item counted in `items` and in `letterless`.

**What the report now says.** `text` **333, 172 with no letters**; `formula` **59, all 59 with no
letters** — every missing formula item is empty text, Docling's placeholder for an equation it
drew rather than read, so the formula row's census is not 59 equations we failed on; `list_item`
**26, 15 bare**; `table` **19, 3**; `section_header` **16, 2**. **251 of the 503** items carry no
text at all.

**The word-bearing 161, classified.** Read from the report's own rows (the panel caps a
document's rows, which leaves two of the 333 unread) and matched by their words against our
reading: **102 hold every word** — the reference writes a text item per line where we keep the
paragraph, and these stand alone on rows the pairing could not join; **28 are flow-format
fragments** whose page the format never states (a hyphenation join in `calibre_demo`, README's
shell comments, one comment field in `FloatingPictures`); **17 lie inside a picture of ours**, 13
of them inside an **image** — `arxiv_attention`'s `Add & Norm`, `Nx`, `MatMul`, `Masked`, the
diagram's labels, which we read as a picture and never as text; and **14 stand on a page outside
any picture** — form digits and check labels (`1b`, `1c`, `$15,750`, "Department of the Treasury…").
So the text row's apparent gap is mostly bookkeeping and boundary, and what we truly do not read is
a few dozen short labels inside figures — precisely the region where C74's naive rule and C81's
grid rule both measured a cost larger than the win.

**Checks.** `cargo test -p pdfextractor-ui --lib -- letters` **5 passed**. The corpus report
**16 passed, 0 failed** in 112.6 s with the new census line and every ratchet line unchanged
(`text` **1639** ours, **2176/2919 · 74.5%** recall; `table` **90 · 58/77 · 75.3%**; `formula`
**80 · 73/132 · 55.3%**; headings **227 of 234**), because the field is additive and no row,
label or verdict changed. `documentation_test` **4 passed** and `cargo fmt --all --check` clean.
The classification read the converted corpus and both JSONs offline; no reading was touched. No
push.

## C83 — the closing gate over the tree C82 left (2026-12-06)

**Why.** The plan closes with the release gate over a finished tree: format, the lint gate with
`-D warnings`, and the full workspace suite, which carries the corpus ratchet and
`documentation_test` inside it. C77 ran it last, before C78–C82; C82 changed code and added a test,
so the gate was run again on that tree rather than taken on trust.

**What the lint gate found.** One finding, and it was C82's own: the corpus report's census map held
a `(usize, usize, Vec<String>)` tuple, which `clippy::type_complexity` refuses at `-D warnings`. The
fix names the row instead of allowing the lint — `struct Census { items, letterless, samples }`,
`#[derive(Default)]`, filled and sorted by field — so the finding is gone by structure and the
report prints what it printed before. `cargo clippy --workspace --all-targets -- -D warnings` then
exits 0 with no finding at all, and `cargo fmt --all --check` is clean.

**The full suite — 52 minutes, no CI.** `scripts/test.sh --full` is `cargo test --workspace --locked`
and nothing else; no workflow was dispatched, re-run or depended on. It exits 0 with **104 targets,
1,495 passed, 0 failed, 1 ignored** (the `preview_cost` bench), no compiler warning, the Docling
oracle on and the Works bridge test skipping by name because `PDFE_WORKS_SAMPLES` is not set. That
is two tests more than C77's gate, both C82's: the census test and the count `documentation_test`
holds. The slow part is unchanged — the photo and OCR targets each run the CLI over
`test-data/photo` and take ten minutes at 90% CPU, and the corpus report's 16 tests run inside this
same gate, printing every ratchet line as before (`text` **1639**, `table` **90 · 58/77 · 75.3%**,
headings **227 of 234**).

**What is left.** Nothing in the plan's scope: C0–C83 are landed or measured into *Deferred*, and
what remains is the owner's — pushing the branch, code signing, the macOS run and the release tag,
all named under *Blocked*. The counts in *Where the project stands* now say 1,495 and C0–C83, and
`documentation_test` was re-run after those edits in this same change.

## C84 — the runner's fixture ledger, and the self-test the gate does not run (2026-12-06)

**Why.** C83 closed the gate, and the next step in the plan's own pattern is a closing review:
every figure the documents quote read against the tree, then the checks the gate itself does not
run. The figures held — 27 crates, 62 references of which 38 publish empty `pages`, 61 documents
compared, `text` 1639 · 2176/2919 · 74.5%, `table` 90 · 58/77 · 75.3%, `caption` 59 · 30/56,
`formula` 80 · 73/132, headings 227 of 234, no `TODO`/`FIXME`/`todo!()` in any crate — but
`scripts/test.sh --self-test`, which `--full` never invokes, failed.

**Two drifts, both under `scripts/`.** The runner's fixture-owner table (`scripts/fixture-owners.tsv`)
had no row for five tracked fixtures — `headline_in_formatting.doc` and its `.docx` twin,
`two_pictures.doc`, `transition_deck.pptx` and `golden/heading-baseline.json` — so editing any of
them selected the full workspace instead of the tests that hold them. Seven rows now name their
owners: `cli_test` for the formatted headline and the transition deck, `doc-parser`'s
`real_doc_test` for the headline pair and the two-picture document, and `corpus_report_test` for the
heading memory it writes. And one expectation in `scripts/test_runner_test.sh` was stale: the
clean-archive case asserted that a `test-data/real/*.pdf` selects **three** targets, while the table
owns it four ways — `determinism_test`, `docling_golden_test`, `real_corpus_test` and
`corpus_report_test`, the last because the corpus report converts the whole corpus — so the count
is four and the membership is asserted, not loosened.

**Why the gate missed it.** The runner selects `scripts/` targets only when `scripts/` changes, and
`--full` is `cargo test --workspace` alone; nothing in the workspace suite reads the ledger or its
self-test. C83's "the gate is green" was true of the gate and not of the tree, which is the reason
the review is a cycle.

**Checks.** `scripts/test.sh --self-test` exit 0 — `all test-runner self-tests passed`, with the
fixture-coverage check and the four-owner assertion among them; `cargo fmt --all --check` clean;
`documentation_test` **4 passed** after these records. No Rust file touched and no test added or
removed, so the workspace suite stays **104 targets, 1,496 listed, 1,495 passing**. No push.

## C85 — the pages that read across their own gutter: B1's reach, before any code (2026-12-06)

**Why B1 and not something else.** Every other open row is closed, small or the owner's: B2's caption
boundary is geometry-exhausted after four measured builds, B3 is seven headings out of 234, the census's
remainder is a few dozen short figure labels C81 showed no rule can separate from figures, and the rest
of the plan is release work or ML. B1 is the one open reading gap with size to it — `tracemonkey` alone
carries **144 `differs` rows** and an order score of **85.2% of 183 matched blocks**, five of its twelve
captions are spliced into prose, and C62 named the cause precisely: rows are not cut at the page's
corridor, so the paragraph builder joins a left-column line, a heading run and the right column's
paragraph into one item.

**The measurement.** For each reference page: the widest x band that at most 5% of its text items cross,
with at least five items on each side and each side running over at least 45% of the page height. Then
every text item of ours whose box crosses that band, matched against the reference's items lying more
than half inside it. Read-only: our converted corpus (`/tmp/c82out`, the C82 tree) and the reference
JSONs, both normalized to top-left coordinates (Docling's `BOTTOMLEFT` flipped by page height).

**The reach.** **22 two-column pages** in **6 documents** hold such a corridor *by this rule* — it
is C85's own (≥ 8 pt, ≤ 5% crossing, ≥ 5 items a side over ≥ 45% of the page height, measured on
the reference's boxes), not the corridor census's: C89's definition finds **24** of these six
documents' pages and **25** of the seven (C89b), so the two counts are different quantities and
are not compared. **317** of our items
cross it, and **123** of those splice two lanes the reference keeps apart — `tracemonkey` **54**,
`math_seq2seq` **18**, `math_batchnorm` **16**, `math_layernorm` **13**, `irs_f1040` **12**,
`arxiv_attention` **10**. **6** of the spliced items hold a reference caption. **32** crossings are
genuinely wide in both readings — titles, tables, full-width figures — and a column cut must keep them
whole; the remaining **162** cross with no reference item inside their box, the chart and diagram
labels. The lane order itself switches more than the reference's on **7 of the 22** pages (3–6 switches
against the reference's 1), which is the order half of the same defect.

**What it sizes.** A page-level column model has a real target — 123 blocks in six documents, six
captions among them — and a cost it must beat that is already measured: C17a's corridor and lane cuts
made seven documents worse, and C34's gutter cut took `math_batchnorm` from 196 to 312 items. The
build that follows is judged on the ratchet and the heading baseline like every other, and the 32
legitimately wide crossings are the false-positive set it has to leave alone.

**Checks.** No source file touched; `cargo fmt --all --check` clean and `documentation_test` **4 passed**
after this record. No push.

## C86 — the sixteen section-header items the census counts, classified (2026-12-06)

**Why.** `section_header` was the last label row with a census count of its own: **16 items** on no row of
ours, 2 of them bare. B3's heading gap is 7 of 234, and this row's 16 is what the report says we read
nothing for, so either a rule exists that wins them or the row is another artifact of the comparison.

**What the sixteen are.** Ten already stand in our output as a `section_header` with the identical text —
`FloatingPictures`' `Heading 2` and `Heading 3`, README's `Bugs the Docling comparison exposed`,
`Regenerating` and `Licensing`, and five of `drawing`'s Russian items. Three hold their words in another
shape: `irs_f1040`'s `U.S. Individual Income Tax Return` is inside the `title` block we merge with the OMB
line, `arxiv_attention` p13's two labels come out as one header with the words in the other order, and one
`drawing` item differs only in spacing. One is genuinely absent — `math_gan` p7's `1 1 1 { 5 5 5 …` chart
ticks, inside the vector region C81 measured and refused. Two are bare, with nothing in them to read.

**Why the ten do not pair.** The comparison reads the reference's **body tree**, and `FloatingPictures`'
body carries `Heading 1` only: `Heading 2`/`Heading 3` are texts Docling never linked into its reading, so
they are appended after the body, where an order-preserving alignment cannot pair them with our items at
the top without giving up the pairs in between. README holds the same **7 headers** as its reference over
**98 items against 255**, so their relative positions drift and the alignment takes the path with more
pairs. `irs_f1040`'s is inside a `title` block, and the label it would need is one the `title` row already
holds. The header counts confirm it: README **7/7**, `FloatingPictures` **3/3**, `arxiv_attention` **30/30**;
only `drawing` **15/19** and `math_gan` **14/16** differ.

**No rule was built.** Every rule that would move these numbers is a rule about the readers' order —
matching Docling's order for texts it never linked into its own reading — or about relabelling a title,
and neither wins a document: the corpus ratchet and the heading baseline (**227 of 234**) can only move
backwards. So the measurement is the cycle, and the census keeps the row as the record of what a body tree
without its floating shapes costs.

**Checks.** Read-only: our converted corpus (`/tmp/c82out`), the reference JSONs, and `compare_files` per
document through a temporary example (removed before the record). No source file touched; `cargo fmt
--all --check` clean and `documentation_test` **4 passed** after this record. No push.

## C87 — the list_item row: the reference's list items are its layout model's (2026-12-06)

**Why.** `list_item` is the label table's worst row by recall — **70 of 301 · 23.3%** at precision
70/95 — and after C86 it was the last body-label row never classified. If a rule reaches the other 231,
it is worth more than any heading cycle.

**What the 301 are.** **70** already carry our label. **205** we answer with a paragraph (195), a table
(9) or a checkbox (1). **26** stand on no row at all: **15 have no text**, and the other 11 are algorithm
lines (`5: end for`) inside blocks we read as tables. Broken down by document, the 205 are
`arxiv_attention` 43, `irs_f1040` 34, `math_gan` 30, `math_seq2seq` 29, `math_layernorm` 28,
`tracemonkey` 27, `math_batchnorm` 14 — the flow documents (`FloatingPictures`, `README`, `calibre_demo`,
the `q3_review` pair, `brief_odt`) are already exact, 0 other-labelled.

**What the page draws before them.** Of the 205, **159 stand flush with nothing drawn before the first
word** — `arxiv_attention`'s bibliography entries sit 5 pt from the page edge under their heading, and
body sentences such as "In encoder-decoder attention layers, the queries…" the same; **26 are indented
with nothing drawn**; **23 cannot be located by their opening words** because our paragraphs merge lines
or carry a marker into the text; one line was not found at all. The only drawn marks anywhere in the set
are inside algorithm blocks: a `•` and the `i=1` of a `for` loop. `irs_f1040` is its own case: 34 form
field labels (`First name`, `SSN`, `Relationship`) that Docling calls list items.

**Why no rule was built.** A rule on a drawn bullet reaches essentially none of them. A rule on
indentation reaches the 26 and mislabels ordinary indented prose with it — and precision has only **25 of
95 to lose**: 47 of our 117 list items are already not list items to the reference (README 16,
`tracemonkey` 14, `math_batchnorm` 4, the rest single lines). Trading a real 70/95 for a larger, less
precise number on a signal the page does not carry would move `differs` rows in documents that read
correctly today, which the ratchet would refuse. Docling's label here is its layout model's reading of a
bibliography's hanging indent and of LaTeX `\item` bodies, not a mark; matching it is a layout model, not
a rule, and the plan's *Deferred* already holds model-based layout for that reason.

**Checks.** Read-only: `compare_files` over every corpus document through a temporary example (removed
before the record), then `pdftotext -bbox` over the pages those items sit on, against our own converted
JSON. No source file touched; `cargo fmt --all --check` clean and `documentation_test` **4 passed** after
this record. No push.

## C88 — the closing gate over the tree C87 left, and the plan finished (2026-12-06)

**Why.** The last cycle is the plan's final gate over the finished tree — the same one C83 ran, over the
tree C84–C87 left behind, so that "the gate is green" is a statement about this tree and not the one three
records ago.

**What it ran.** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`scripts/test.sh --self-test`, and `scripts/test.sh --full` (`cargo test --workspace --locked`, Docling
oracle on, the corpus ratchet and `documentation_test` inside it).

**What it found.** Nothing. fmt exit 0; clippy exit 0 with **zero findings**; the runner's self-test
`all test-runner self-tests passed`; the full suite **exit 0 — 104 targets, 1,495 passed, 0 failed, 1
ignored** (the `preview_cost` bench), no compiler warning, every corpus ratchet line unchanged, the Works
bridge test skipping by name because `PDFE_WORKS_SAMPLES` is not set. The counts are C83's exactly, which
is the expected outcome and also the check that C84–C87 changed only `scripts/` and these two documents:
no test target and no reading moved.

**Where the plan stands.** Every workstream WS1–WS8, every gap A1–A6/R1–R9 the plan could reach, and every
cycle C0–C88 is landed or measured into *Deferred*. The three questions left open when C84 closed the first
time are now measured and refused on their numbers: B1's reach (C85, 123 spliced lanes and no rule that
keeps the row pairing), the census's sixteen `section_header` items (C86, ten already read with the same
label, the rest the reference's own order or an absent vector region), and the `list_item` row (C87, 159 of
the 205 standing flush with nothing drawn before them — the reference's layout model, not a mark). What is
left is the owner's and is listed under *Blocked*: push, code signing, macOS verification, the release tag.

**Checks.** The four commands above; logs at `/tmp/c88-full.log`, `/tmp/c88-clippy.log`,
`/tmp/c88-selftest.log`. No CI dispatched, nothing pushed.

## Round 2 — the plan written, 2026-12-06

Round 1 closed at C88 and its plan is archived unchanged at
[docs/history/plan-2026-12-06.md](docs/history/plan-2026-12-06.md). The new plan keeps the
suite facts `documentation_test` holds and the owner-only *Blocked* list, and rearranges what
is left into two workstreams and one rule.

**Why these two.** The three refusals that closed round 1 — `list_item` (C87), the census's
`section_header` items (C86) and the caption boundary (C17b) — are one missing thing seen from
three sides: Docling's layout model reading the page as a page. The geometric half of it has a
measured reach and a page that nobody has written: **22 two-column pages in 6 documents, 317
crossings, 123 spliced lanes** (C85), with four separate row-level builds (C58, C59, C62, C67)
all pointing at a column set the readers never derive. That is workstream A, in four measured
phases from a read-only census (C89) to captions (C92). The other half — a learned labeller —
is not in this plan, and C87's numbers say what it would be worth.

**And one axis never measured.** Every cost claim in this repository is an observation of a
test run: the gate takes 52 minutes, the corpus report 113 seconds, and no conversion's time
or memory has ever been measured. Workstream B measures it before anything is changed, then
changes only what the measurement names, behind the same ratchet and with byte-identical
output.

**The rule** is round 1's, unchanged: one measured cycle at a time, the whole corpus converted
by both trees, keep a change only if no document reads worse, otherwise revert to a
byte-identical tree and record the measurement. No CI, no push; `scripts/test.sh --full` run
locally is the gate.

**First cycle.** C89 — the page's columns measured corpus-wide, read-only: the corridors that
span each page's text band, the column set they imply, and what fraction of the reference's
blocks on that page the set would order correctly. If that census does not cover the
reference's own grouping, there is nothing to build and the round ends there.

## C89 — the page's columns measured corpus-wide (2026-12-06)

**Why.** A1 of round 2: before building anything, establish whether the page's own whitespace
carries the columns, and whether those columns explain the reference's order. Read-only.

**What a corridor is here.** ≥ 12 pt of x over which no word of the page stands for at least
55% of its text band (`pdftotext -bbox` words, so the evidence is the page and not either
reading). A stricter test — no word anywhere in the band, so the page is columns from top to
bottom — is reported beside it.

**What it found.** Of the **80 PDF pages** of the corpus's referenced documents, **25 carry a
corridor** under that definition (12 of `tracemonkey`'s 14; 3 each of `math_layernorm`,
`math_seq2seq` and `math_batchnorm`; 2 of `arxiv_attention`; 1 each of `irs_f1040` and
`math_gan`). **On 20 of them** — the ones where the corridor separates at least four reference
blocks, the lane test this section's script also applied and then reported as "carry one"
(corrected in C89b) — the reference
holds **1,154 text blocks wholly inside a lane** and **39 crossing the corridor** — 10 in
`tracemonkey` (C85's spliced captions) and 20 in `irs_f1040` (a form whose fields span the
page). Ordering the lane blocks by **(lane, top)** reproduces the reference's own body order on
**97.42% of 1,126 pairs** (`tracemonkey` 100.0% of 632, `math_seq2seq` 100% of 91,
`math_layernorm` 100% of 91, `math_gan` 100% of 105, `arxiv_attention` 100% of 36,
`math_batchnorm` 83.0% of 171). **Our reading on the same 17 pages agrees on 87.66% of 632
matched pairs**, and every inversion is `tracemonkey` (76) or `math_layernorm` (2).

**The strict corridor**, spanning the whole band: 17 pages, **97.92% of 2,162 pairs**, nothing
crossing it — the same answer from the strict side, which is what makes the 55% figure safe
rather than a guess.

**What it decides.** A2 is worth building and its size is known: about **10 points of block
order on ~630 pairs**, essentially `tracemonkey`, if the readers derive the corridor and order
lanes left then right with the 39 crossing blocks as separators. The census also names A2's
hazard in advance: the set must not fire on a page whose corridor exists only because the page
is a form (`irs_f1040`) or on a lane that is a figure.

**Checks.** Read-only — `pdftotext -bbox` per page (`/tmp/c89_census2.py`, `/tmp/c89_ours.py`)
over 80 pages against `/tmp/c82out` and `test-data/golden/docling`; no source file, no test
target and no reading touched. `cargo fmt --all --check` clean and `documentation_test` **4
passed** after this record. No push.

## C90 — the column set applied to ordering: three builds, all refused (2026-12-06)

**Why.** A2 of round 2: C89 showed the page's corridors order the reference's own blocks to
97.4% where our reading managed 87.66%. This cycle built the reader side of that and measured
it against the ratchet.

**Build A — the page's groups from the gutter, plus the row cut.** `gutter_groups` replaced
the XY-cut on a guttered page: a block that reaches across the band opens a band, the left
column is one group and the right another, and inside a group the existing order stands. With
`runs_of` cutting every prose row at the band as well, the corpus report refused on headings
first: **227 → 225 of 234**, `irs_f1040` holding 6 → 5 of its 6 and `tracemonkey` 28 → 27 of
28.

**Build B — the row cut alone.** Same run cut, grouping untouched. Headings held at 227, but
**five documents read worse**: `tracemonkey` `differs` 144 → 218 and only-ours 97 → **685**,
377 of those a piece of one reference item, its form items placed 52 → 31; `math_batchnorm`
97 → 115 `differs`, only-ours 69 → 396; `math_layernorm` order **85.134% → 79.757%**;
`math_seq2seq` **94.354% → 73.045%**, only-ours 59 → 104; `irs_f1040` `differs` 78 → 84.

**Build C — the grouping alone.** Headings still 225 (the same two), and `tracemonkey` 449
rows → **655** with `differs` 144 → 170 and only-ours 97 → 260. Its order score rose
**85.18% → 96.6%** — the C89 model, delivered — and the report was worse anyway.

**What it means.** The column set is right about order: build C reaches 96.6% where the lane
model promised 97.4%. What it cannot do is keep itemisation: our paragraphs are built *by*
merging a row's two column lines — the splice is the paragraph — so honouring the band either
splits every paragraph (685 one-sided rows) or fragments the groups enough to inflate the row
count (655). The wall is not the band; it is that item boundaries are made from merged rows.
A3 is therefore a rebuild of that construction, not a rule riding on it, and the round should
not pretend otherwise.

**Checks.** Three builds, each converted over the whole corpus and each put through
`cargo test -q -p pdfextractor-ui --test corpus_report_test` (`/tmp/c90-report.log`,
`/tmp/c90b-report.log`, `/tmp/c90c-report.log`). Both refused, so the tree is reverted
byte-identical (`git status` clean, no `gutter_groups`, no debug print) and C88's gate stands
over it. No push.

## Round 2 reordered — workstream B first, workstream A held (2026-12-07)

**Why this is a cycle of its own.** C89, C90 and C90a are three measurements pointing one way,
and the plan still had A3 as the next cycle. Judged as a whole, workstream A no longer earns
that slot, and the round's rule is that a refused build is the measurement — so the reordering
is recorded here before anything is built.

**What the three builds cost and bought.** A2 was the only phase that could say whether the
page's columns are worth honouring, and it answered three ways: A (gutter groups + row cut)
lost two headings, 227 → 225 of 234; B (row cut alone) held the headings and cost five
documents, `tracemonkey` `differs` 144 → 218 with only-ours 97 → 685; C (grouping alone) held
the headings and *reached the census's target* — `tracemonkey` order **85.18% → 96.6%**, against
the 97.4% C89 predicted — while its rows went 449 → 655, `differs` 144 → 170 and only-ours
97 → 260. Build C is therefore not a near miss: it is the ceiling, measured, and it is worse.

**The judgement.** A3's prize is one metric (block order), essentially on one document — 76 of
the census's 78 order inversions are `tracemonkey`'s and the other 2 are `math_layernorm`'s —
and order is not among the six headline rows the project is judged on. Its cost is a rebuild of
the paragraph builder and run cutter — the single function that makes every item in
all 61 documents — and there is no invariant it can hold on the way: the merge that must be
removed *is* the boundary being preserved, and the order score is only credited over blocks
that still match, so build B's order scores *fell* (85.134% → 79.757%, 94.354% → 73.045%) the
moment items were split. There is also no smaller gate to fail at; the only gate is the whole
corpus, so the rebuild has to be right in one step or not at all. Against that, workstream B's
first phase is read-only, cannot be refused, and measures the 52-minute gate and 113-second
report that every later cycle spends. B first, therefore, not as a retreat but because it is the
cheaper measurement with the wider reach.

**What is held, and on what condition.** A3 is not dropped outright, because the census result
is real and a design could still earn it. It is held behind a written admission test: a build
that produces per-column groups **and** reproduces `tracemonkey`'s accepted itemisation exactly
— **449 rows, `differs` 144, only-ours 97, form items 52** — before the ordering change is
counted. All three C90 builds fail that test on their own numbers, so nothing measured so far
would be admitted; a later cycle that passes it can be scheduled without re-arguing this. A4
(captions judged with the column set) is dropped with it: no column set survives C90 on a page
that holds a caption, and C17b already records the boundary as refused.

**What the round now is.** B1 — per-document cost through the built binary, read-only — which
is C92 as the plan stands, because C91 was taken first as A3 at the owner's request (below);
C92 = B2, only what B1 names, kept only on byte-identical output and a lower cost on the same
measurement; C93 = A3, held. The C89 census and the C90 refusals stay in the record as the
finding they are — the page's own whitespace explains 97.4% of the reference's two-column order,
and our reading was 87.66% on the same pages — so a future round starts from that number
instead of paying for it again.

**Checks.** Documentation only: `plan.md` (workstream A rejudged, the admission test, the
cycles table) and this section. `cargo fmt --all --check` clean, `cargo test -q -p
pdfextractor-cli --test documentation_test` **4 passed**; the suite facts it holds are
untouched. No source file changed, no corpus run needed, no push.

## C91 — the item-boundary rebuild: nine builds, all refused (2026-12-07)

**Why.** A3 of round 2, taken before B1 at the owner's request: rebuild how item boundaries are
made from rows so a page's columns can be honoured without fragmenting paragraphs. The C90
builds had established that the band is right about order and that honouring it splits or
inflates items, because a paragraph is currently *made* by merging a row's two column lines.

**What was built.** The rebuild, in the layout crate: a page whose rows share a gutter is read as
**lanes** — a row whose band is clear is cut at it, a block that reaches across the band
separates the page, and each lane's blocks are handed to the paragraphing on their own — so a
line's "full width", its leaf's left edge and its hanging indent are its column's rather than the
page's. Nine builds measured the parts of that.

**The best build.** `tracemonkey` **differs 144 → 106**, only-ours **97 → 89**, only-reference
**79 → 13**, order **85.18% → 94.40%** (rows 449 → 452); `math_batchnorm` 97 → 93 differs,
69 → 68 only-ours, 45 → 28 theirs, order 94.38 → 96.80; `math_layernorm` 76 → 65, 72 → 59, order
85.13 → 89.50; `math_gan` 70 → 58, 88 → 56, order 93.66 → 93.90. The lane model delivers the
order C89 promised: 94.40% against the census's 97.42% ceiling, with `tracemonkey`'s
reference-only rows falling from 79 to 13.

**Why it is still refused.** Three documents read worse: `math_seq2seq` differs **89 → 104** and
order **94.35% → 92.90%**, `irs_f1040` only-reference 23 → 24 and order 96.83 → 96.60,
`arxiv_attention` order 95.84 → 95.80 (one pair). Headings fell to **223 of 234**: `cjk_japanese`
1 → 0 and `math_batchnorm` 19 → 16. The ratchet refuses on all three counts, and the rule is that
no document may read worse.

**What the nine builds found, in the order they were found.**

1. *A paragraph flows across the column break.* `tracemonkey`'s abstract ends `…type informa-`
   at the foot of the left column and continues `tion to generate…` at the head of the right. As
   spliced rows that is one item; as lanes it is two, and the reference holds it as one. Lanes do
   not remove the loss, they move it from order to itemisation.
2. *A full-width block set in word-sized cells looks like a row to cut.* `tracemonkey`'s author
   block is one line of names across the page; cutting every row that crosses the band split it
   into two half-lines. Requiring the band to be clear in the row before cutting fixed that case
   and read worse overall, because the rows it stopped cutting then had to be classified some
   other way.
3. *A leaf's edge has to be the column's.* With the leaf's outermost edge, one superscript `∗`
   beside `tracemonkey`'s abstract made every line after it "indented" and every paragraph a line
   (452 breaks on the document). The densest-edge fix repaired the abstract and moved
   `cjk_japanese`'s heading and two of `math_batchnorm`'s, so it had to be scoped to lanes, where
   it also needed the edge shift to be read in both directions.
4. *Page selection is the crux and has no clean rule yet.* The strict test — both sides of the
   band are columns of prose, half their lines longer than a table entry — gives the best build.
   Keeping a page's gutter while declining to read it as lanes reads *worse* than either
   extreme, because the heading rules still cut rows on a page that has no lanes. The loose test
   (one prose line on a side) admits pages whose right side is an algorithm box or a strip of
   display equations (`math_seq2seq` page 14), and those pages fragment.
5. *The C90b admission test was met on one document, not the corpus.* The best build reproduces
   `tracemonkey`'s itemisation better than baseline (452 rows / 106 / 89 against 449 / 144 / 97)
   and still loses `math_seq2seq`, `irs_f1040` and `arxiv_attention`. The test was written to ask
   exactly that question, and the answer is no.

**Reverted.** `git checkout -- crates/layout/src/lib.rs`; `git status` clean, no debug hooks, no
test touched. `cargo test -p pdfextractor-layout` **80 unit + 6 corpus tests passed**;
`cargo test -q -p pdfextractor-ui --test corpus_report_test` green over the C88 tree (**16
passed**, 227 of 234 headings), so the accepted baseline stands and the nine builds' logs are the
measurement (`/tmp/c91-report.log`, `/tmp/c91b…c91i-report.log`, best at `/tmp/c91c-report.log`).

**One trap worth recording.** `cargo test -p pdfextractor-ui --test corpus_report_test` builds
the ui test crate but **not** `pdfextractor-cli`, which the report drives; after a revert the
first run measured the stale binary from the last build and reported the refused reading
(`tracemonkey` 186 differs) as if it were the reverted tree. `cargo build -p pdfextractor-cli`
first, then the report — the second run was green.

**What it means for the round.** Workstream A's geometry is confirmed right about order and its
item-boundary price is now measured corpus-wide, not predicted: a rebuild that reads lanes without
a paragraph model that can span a column break, and without a per-page rule for full-width blocks
set in cells, cannot be kept. That is the finding. The round goes to B1 (C92) as C90b decided, and
A3 stays held behind the same admission test.

## C92 — what a corpus document costs: one document is half of it (2026-12-07)

**Why.** B1 of round 2, taken before another ordering build as C90b decided: the 52-minute gate
and the 113-second corpus report are paid every cycle and nobody had measured where either goes.
Read-only by design — it prices what B2 (C93) may then change, and cannot be refused.

**How it was measured.** `cargo build --release -p pdfextractor-cli`, then the corpus report's own
62 documents (`corpus_inputs`, `crates/ui/tests/corpus_report_test.rs`) through the CLI with the
report's condition `--ocr never` and the CLI's default thread count `--parallel 1` — there is no
rayon inside `crates/pipeline` or `crates/pdf-parser`, so a document's own work is already serial
and `--parallel` only sets how many documents run at once. One warm run to page the file in, then
three timed runs; wall clock from `perf_counter`, peak RSS from GNU `time -f %M`, median of the
three. Each phase ran with nothing else converting; one earlier set of numbers, taken while a
second conversion was running, came out 6–10× high and was discarded.

| Document | Reader | Pages | Median s | Peak MiB | JSON KB |
|---|---|---:|---:|---:|---:|
| `math_gan` | PDF text (.pdf) | 9 | 25.403 | 601.1 | 184 |
| `FloatingPictures` | LibreOffice bridge (.doc) | — | 4.037 | 250.9 | 62 |
| `testPictures` | LibreOffice bridge (.doc) | — | 3.443 | 217.3 | 7 |
| `two_images` | LibreOffice bridge (.doc) | — | 3.311 | 217.3 | 2 |
| `equation` | LibreOffice bridge (.doc) | — | 3.235 | 217.3 | 1 |
| `math_layernorm` | PDF text (.pdf) | 14 | 0.857 | 56.4 | 299 |
| `arxiv_attention` | PDF text (.pdf) | 15 | 0.453 | 58.7 | 250 |
| `basicapi` | PDF text (.pdf) | 3 | 0.362 | 35.4 | 6 |
| `tracemonkey` | PDF text (.pdf) | 14 | 0.328 | 27.9 | 357 |
| `math_batchnorm` | PDF text (.pdf) | 11 | 0.201 | 24.2 | 249 |
| `math_seq2seq` | PDF text (.pdf) | 15 | 0.195 | 25.3 | 278 |
| `chart_types_impress` | flow (.odp) | 1 | 0.121 | 23.5 | 20 |
| `irs_f1040` | PDF text (.pdf) | 2 | 0.119 | 26.5 | 129 |
| `VariousPictures` | flow (.docx) | — | 0.115 | 23.6 | 4 |
| `drawing` | flow (.docx) | — | 0.102 | 24.4 | 274 |
| `calibre_demo` | flow (.docx) | — | 0.101 | 24.3 | 132 |
| `dummy` | PDF text (.pdf) | 1 | 0.092 | 21.6 | 1 |
| `notes_odt` | flow (.odt) | — | 0.087 | 20.0 | 5 |
| `brief_odt` | flow (.odt) | — | 0.078 | 20.4 | 7 |
| `math-matrix` | flow (.docx) | — | 0.078 | 20.4 | 1 |
| `q3_review_impress` | flow (.odp) | 3 | 0.076 | 23.7 | 23 |
| `math-mso2k7` | flow (.docx) | — | 0.074 | 20.8 | 5 |
| `q3_review` | flow (.pptx) | 3 | 0.072 | 21.5 | 24 |
| `late_header` | flow (.html) | — | 0.070 | 20.3 | 4 |
| `mathtype` | flow (.docx) | — | 0.069 | 22.4 | 1 |
| `merged_table` | flow (.rtf) | — | 0.068 | 20.0 | 6 |
| `shapes-with-text` | flow (.docx) | — | 0.068 | 22.8 | 5 |
| `master_animations_impress` | flow (.odp) | 2 | 0.065 | 20.9 | 6 |
| `chart_cross_sheet_calc` | flow (.ods) | 2 | 0.061 | 20.7 | 17 |
| `EquationAsScientificNumbering` | flow (.docx) | — | 0.060 | 20.9 | 1 |
| `math-subscripts` | flow (.docx) | — | 0.060 | 20.3 | 2 |
| `math-escaping` | flow (.docx) | — | 0.060 | 20.4 | 1 |
| `late_merged_header` | flow (.html) | — | 0.059 | 20.2 | 5 |
| `rtl_hebrew` | PDF text (.pdf) | 1 | 0.058 | 21.3 | 3 |
| `inventory_calc` | flow (.ods) | 3 | 0.057 | 20.5 | 12 |
| `EquationWithAboveAndBelowCaption` | flow (.docx) | — | 0.057 | 20.6 | 2 |
| `chartex` | flow (.docx) | — | 0.056 | 21.1 | 3 |
| `math-nary` | flow (.docx) | — | 0.055 | 20.3 | 2 |
| `filler_rows_over_cap_calc` | flow (.ods) | 1 | 0.055 | 20.4 | 4 |
| `cjk_chinese` | PDF text (.pdf) | 1 | 0.055 | 21.6 | 3 |
| `inventory` | flow (.xlsx) | 3 | 0.051 | 20.3 | 12 |
| `invoice_scan` | image (.png) | 1 | 0.049 | 20.2 | 1 |
| `math-bold-italic` | flow (.docx) | — | 0.049 | 20.8 | 4 |
| `worksheet_pictures_calc` | flow (.ods) | 2 | 0.049 | 22.6 | 10 |
| `README` | flow (.md) | — | 0.048 | 20.4 | 72 |
| `math-rad` | flow (.docx) | — | 0.044 | 20.2 | 1 |
| `headerPic` | flow (.docx) | — | 0.041 | 20.9 | 1 |
| `rtl_arabic` | PDF text (.pdf) | 1 | 0.041 | 21.4 | 3 |
| `chart_sheet_calc` | flow (.ods) | 2 | 0.041 | 20.8 | 20 |
| `filler_rows_calc` | flow (.ods) | 2 | 0.040 | 20.4 | 5 |
| `math-literal` | flow (.docx) | — | 0.039 | 20.3 | 1 |
| `math-accents` | flow (.docx) | — | 0.037 | 20.4 | 1 |
| `booleans_calc` | flow (.ods) | 1 | 0.036 | 20.5 | 6 |
| `header_footer_odt` | flow (.odt) | — | 0.036 | 20.3 | 2 |
| `floatingtbl_with_formula` | flow (.docx) | — | 0.035 | 20.6 | 11 |
| `math-lim` | flow (.docx) | — | 0.033 | 20.3 | 1 |
| `math-placeholders` | flow (.docx) | — | 0.033 | 20.5 | 1 |
| `nested_table` | flow (.docx) | — | 0.033 | 20.1 | 7 |
| `math-overstrike` | flow (.docx) | — | 0.032 | 20.6 | 1 |
| `cjk_japanese` | PDF text (.pdf) | 1 | 0.031 | 21.5 | 3 |
| `annotations_calc` | flow (.ods) | 1 | 0.031 | 20.6 | 5 |
| `math-vertical_stacks` | flow (.docx) | — | 0.031 | 20.6 | 2 |

**By reader.** PDF text: 13 documents, **28.20 s** in total, median 195 ms, peak 601 MiB — but
twelve of them are **2.79 s**, and the thirteenth is the whole number. The LibreOffice bridge:
4 `.doc` documents, **14.03 s**, median 3.38 s, peak 251 MiB. Flow formats: 44 documents,
**2.56 s in total**, median 57 ms, peak 24 MiB — 5.7% of the corpus's time for 71% of its
documents. Image: 1, 49 ms, because `--ocr never` reads nothing from a photograph, which is why
the report skips it.

**The phases, priced with the flags the binary already has** (no instrumentation added):

| Phase | Price | How it was isolated |
|---|---:|---|
| Process, nothing converted | **32 ms / 19 MiB** | `--list-input-formats`, five runs, 30.2–43.3 ms |
| Reading, laying out and writing one PDF | 195 ms median | `--ocr never`, `--to json` |
| … the same document as `math_gan` | **25.40 s / 601 MiB** | |
| The `.doc` bridge, per document | **3.38 s / ~220 MiB** | `ps` during a run: a fresh `oosplash` → `soffice.bin --convert-to docx` in its own temp profile |
| Recognition on a photographed page | **21.4 s** | `--ocr always` − `never`: `invoice_scan` 49 ms → 21.41 s |
| Recognition on pages with a text layer | 0 | `cjk_chinese`, `cjk_japanese`, `dummy`, `tracemonkey`, `basicapi`, `irs_f1040`, `math_*` unchanged within 0.1 s |
| Recognition on a page of scanned figures | **+63.7 to +69.9 s** | `math_gan` 25.40 → 89.11 s, `arxiv_attention` 0.45 → 70.39 s |
| Five extra writers (`md`, `html`, `text`, `yaml`, `chunks`) | within noise | `--to json` against six `--to`: median **+1 ms** over 12 documents, −61…+37 ms |
| Batched, `--parallel 1` → `4` | **41.33 s → 29.86 s** (1.38×), 604 → 653 MiB | one process over `test-data/real` |

**The hot spot: `PdfDocument::forms_of`.** Named by sampling, not by profiling — `perf` is locked
here (`perf_event_paranoid` = 4), so the process was sampled twice with `gdb`, 15 s apart, and
both stacks were the same chain: `forms_of` → `fonts_of` → `build_font_decoder`, with `forms_of`
six frames deep into itself and a hashbrown `reserve_rehash` of `HashMap<String, FontDecoder>`
on top.

The mechanism is in `crates/pdf-parser/src/parser.rs:1706`. `forms_of` walks a `/Resources`
dictionary's `/XObject`s to `MAX_FORM_DEPTH` (8) so the content walk can descend into a form
wherever it is drawn, and at **every** level it calls `fonts_of(own)` to build a fresh
`HashMap<String, FontDecoder>`. The `path` guard refuses only a form that is its own ancestor, so
a resources dictionary that carries its sibling forms is re-entered once per path: the tree is
walked rather than memoised, and every node decodes every font again. `math_gan` is the document
that makes that expensive and nothing about it is large — 530 KB, 9 pages, 189 objects, 20 form
XObjects, 113 font objects, a 184 KB JSON output.

What makes it the corpus's number is that the cost is **fixed per document, not per page**:
`--page-range 1` costs **25.33 s** and all nine pages **25.40 s**, so it is paid while the
document is prepared. It is CPU, not I/O: `strace -c` on the full run shows **1.7 s of syscalls in
25 s** (almost all `futex`) with **35,002 `mprotect`** calls — allocator churn from the maps being
rebuilt. And it is **56.7%** of the corpus's 44.83 s, which is why a four-thread batch scales
**1.38×** rather than 4×: 41.33 s ÷ 4 is 10.3 s, but no schedule finishes `math_gan` before 25 s.

**What B2 may now do (not done here).** This is a cache miss rather than an algorithm: the form
tree of a given `/Resources` object does not change between visits and a font map belongs to a
resources dictionary rather than to a path, so memoising either by object id leaves the output
identical by construction — which is exactly the shape C93's rule asks for (byte-identical corpus
output, lower cost on this same measurement). The `.doc` bridge is a different finding: a fixed
external cost per document that only reusing one `soffice` process would remove, and reuse is not
byte-identical by construction, so it needs its own decision rather than B2's.

**Checks.** Read-only: no source file changed, so no corpus run, layout test or clippy pass was
needed; `cargo fmt --all --check` clean and `cargo test -q -p pdfextractor-cli --test
documentation_test` **4 passed**. The harness and its JSON are under `/tmp`
(`/tmp/b1_measure.py`, `/tmp/b1-measure/*.json`, `/tmp/b1-docs.log`, `/tmp/b1-ocr.log`,
`/tmp/b1-writers.log`, `/tmp/b1-batch.log`), not in the repository. The numbers are wall clock on
a shared four-core desktop with Xorg and this session's editor up, so medians of three runs are
what compares; a single sample was not enough for the writers, which is why that phase was
taken three times.

**Re-taken (2026-12-07, same tree).** B1 was asked for again after C89b and C90c; no source file
has changed since the first measurement (`crates/` is untouched between `fa68cd4` and `HEAD`), so
this is a reproducibility check, not a new reading. It reproduces: **45.52 s** in total against
44.83 s (+1.5%), the same **601 MiB** peak, `math_gan` **25.59 s** against 25.40 s, the other
twelve PDFs 2.83 s against 2.79 s, the `.doc` bridge 14.54 s against 14.03 s, the 44 flow
documents 2.50 s against 2.56 s, and the image's 49 ms. Batch `--parallel 1` **41.58 s** →
`--parallel 4` **31.39 s** (1.32×, 605 → 675 MiB) against 41.33 → 29.86 s: the ratio is the same
because `math_gan` sets the floor either way. The per-document medians move by a median of 23%
in relative terms but only by tens of milliseconds, the largest being `equation` at 341 ms of
`.doc` bridge start-up; on this run the process floor measured 32–197 ms where the first run had
30–43 ms, so the startup sample is the noisy one. The hot spot and its size do not move: the
recognition and writer prices in the table above are the first run's, on the same binary.

**Re-taken on the tree C93 and C94 changed (2026-12-07, read-only).** Everything above was
measured before C93 built each font's decoder once and before C94 gave a run's legacy documents
one LibreOffice start, so it prices a tree that no longer exists; the reader split was implicit
in it too. Same method — release binary, the report's 62 documents, `--ocr never`, a warm run
then three timed, median wall and max peak RSS — at `--parallel 1` and with `--parallel` left
off. The default is **1**, so those are the same setting and agree: **18.55 s** against
**18.70 s**, the largest per-document gap 287 ms and the median 20 ms. A reader is the
format the document actually is; the phases are measured separately below.

| reader | docs | total | share | median | peak |
|---|---:|---:|---:|---:|---:|
| legacy Word, through the bridge | 4 | **13.65 s** | **73.6%** | 3.35 s | 251 MiB |
| PDF | 13 | 2.37 s | 12.8% | 157 ms | 94 MiB |
| Office packages (docx, odt, ods, odp, xlsx, pptx, epub, eml) | 40 | 2.29 s | 12.3% | 47 ms | 25 MiB |
| flow text (md, html, txt, csv, rtf) | 4 | 0.21 s | 1.1% | 51 ms | 20 MiB |
| image | 1 | 0.03 s | 0.2% | 34 ms | 20 MiB |
| **the corpus** | **62** | **18.55 s** | | | **251 MiB** |

The eight slowest, and the whole of the tail above a third of a second:
`FloatingPictures` **3.713 s**, `testPictures` 3.367, `two_images` 3.326, `equation` 3.240 (all
four the bridge), then `math_gan` **0.523 s**, `arxiv_attention` 0.417, `tracemonkey` 0.288,
`math_layernorm` 0.243. **One process over `test-data/real`** (49 documents, the report's
folder) costs **5.79 s at `--parallel 1`** (median of three 6.01) and **5.08 s at four threads**
(median 5.16) — **1.14×**, 272 MiB both, because the four `.doc` now share a start (C94) and
nothing else in the corpus is long enough to schedule around.

**Phases.** The process floor is **44 ms / 18.9 MiB** (`--list-input-formats`). Recognition,
with the report's `--ocr never` off: `math_gan` **387 ms → 69.36 s** and `arxiv_attention`
**425 ms → 74.61 s**, `tracemonkey` only **280 → 512 ms** (born digital, nothing to recognise),
and a `.doc` unchanged (`equation` 3.25 → 3.22 s). Writing, on C92's twelve-document sample,
six writers instead of one add a median **16.7 ms** (min +3.9, max +58.8: `calibre_demo`
122.5 → 181.3 ms, `arxiv_attention` 428.9 → 487.5 ms, `tracemonkey` 276.3 → 315.1 ms). And the
bridge's share of a legacy document, measured by converting each `.doc` with `soffice` directly
and then reading the converted package alone: 3.24–3.71 s total against **39–111 ms** for the
package, so **96.7–98.8% of it is LibreOffice** (`FloatingPictures` 3713/77 ms, `equation`
3240/39, `testPictures` 3367/111, `two_images` 3326/90).

**The hot spot is the bridge, and now nothing else is close.** 73.6% of per-document corpus time
and 4.2 s of the 5.8 s batch are the four legacy `.doc` — the same four, through a start-up that
is 2.46 s with a warm profile and 3.16 s with a new one for a *one-line* document (C94), which
is the whole of the cost. The second reader is PDF at 12.8%, whose slowest document is
`math_gan` at **0.52 s** where it was 25.59 s before C93. No other document is above 0.6 s,
and no reader's own work is above a tenth of a second.

**Against the reading above:** corpus **45.52 → 18.55 s**, peak **601 → 251 MiB**; `math_gan`
25.59 → 0.52 s; the PDF group 28.43 → 2.37 s; the four `.doc` 14.54 → 13.65 s (unchanged per
document — C94's saving is in a run that holds several, 13.92 → 4.20 s); the flow and package
documents 2.56 → 2.50 s; the image 49 → 34 ms. Read-only: no source file changed. Harness
`/tmp/c92_retake.py`, numbers `/tmp/c92-retake/{docs-1,docs-default,batch,floor,writers,ocr,bridge-read}.json`.

## C89b — one corridor count: C89's 20 was its own filter, C85's 22 its own rule (2026-12-07)

**Why.** C89 recorded "**20** pages carry a corridor" and C85 "**22** two-column pages" across the
same six documents, and A2 cannot be sized against two numbers. Both cycles' scripts survive
(`/tmp/c89_census2.py`, `/tmp/c85_order2.py`), so the reconciliation re-runs them instead of
re-reading their rows, and then applies one definition to both sources: printed words and the
reference's own boxes. Read-only.

**What each number is.**

| Rule | Measured on | 7 referenced documents | C85's six |
|---|---|---:|---:|
| C89's corridor: ≥ 12 pt of x, no word over 55% of the band | `pdftotext` words | **25** | **24** |
| the same, plus C89's script's unstated `lanes >= 4` | `pdftotext` words | 20 | 19 |
| C89's corridor, same rule | reference boxes | 22 | 21 |
| C85's gutter: ≥ 8 pt, ≤ 5% crossing, ≥ 5 a side over 45% | reference boxes | 22 | **22** |

**Which record was wrong: C89's.** Its definition is the first row, so the count is **25** pages —
`tracemonkey` 12 of 14, `math_layernorm` 3, `math_seq2seq` 3, `math_batchnorm` 3,
`arxiv_attention` 2, `irs_f1040` 1, `math_gan` 1. The 20 it recorded is the same rule with a
condition only the script carried (`if len(lanes) < 4: continue`): pages whose corridor holds at
least four reference blocks inside a lane. That is a real and useful set — it is where the
**1,154 lane blocks**, the **39 crossings** and the **1,126 order pairs** were measured — but the
row called it "pages that carry a corridor", and the script's own label ("pages with a corridor
over 55% of the band: 20") repeated the conflation. Corrected in both records: 25 carry a
corridor, 20 of them are the analysed subset.

**Why C85's 22 is not that count.** C85's rule is looser in the band (≥ 8 pt), tolerant of
crossings (up to 5% of the reference's items may cross), and measured on the reference's boxes
rather than printed words. Re-running `c85_order2.py` reproduces 22 exactly: `tracemonkey` 9,
`math_batchnorm` 7, `arxiv_attention` 2, `irs_f1040` 2, `math_layernorm` 1, `math_seq2seq` 1.
Its page set is not C89's — 7 of its 22 are `math_batchnorm`, where C89's floor finds 3 — and even
C89's rule on the same reference boxes gives 22 with a third set (`math_batchnorm` 1,
`math_layernorm` 3). The totals coincide; the pages do not.

**The floor is the real variable.** Sweeping the corridor width over the printed words: **37**
pages at 5 pt, **34** at 8, **25** at both 10 and 12, **24** at 15. So 25 is not a knife-edge, but
the 12 pt floor is a modelling choice with a document under it: `math_batchnorm`'s columns are
9.8–10 pt apart (C34, C38), which leaves it 11 corridor pages at an 8 pt floor and 3 at 10–12 pt,
and the engine's own `page_gutter` takes 5 pt (C47). C85's extra `math_batchnorm` pages are that
floor difference, not a counting error.

**The number A2 is sized against: 25 pages.** Of the 80 referenced pages, 25 carry a corridor under
the census's definition (24 of them in C85's six documents, 22 when measured on the reference's own
boxes), and **20** of the 25 are the pages where the corridor separates reference blocks and A2's
ordering gain is measurable. Both records now carry the 25 as the corridor count, C85's 22 as its
own rule's figure, and the C89 row's 1,154 / 39 / 1,126 figures attached to the 20 they were
measured on. A2 therefore names its floor: it builds to the census's 12 pt, and the
`math_batchnorm` question (3 pages at that floor, 11 below it) is a separate decision rather than
part of its size.

**Checks.** Read-only, no source file touched: `/tmp/reconcile.py` (both rules, both sources, per
page) plus `c89_census2.py` and `c85_order2.py` re-run unchanged. `cargo fmt --all --check` clean,
`cargo test -q -p pdfextractor-cli --test documentation_test` **4 passed**. No push.

## C90c — the corridor as the column set: order won, itemisation lost (2026-12-07)

**Why.** C89 left one question A2 could answer cheaply: whether the corridor itself — the band
C89 measured, not `page_gutter`'s narrower one — applied to block ordering, can be kept. C90's
three builds took their column set from `page_gutter` (5 pt, paired baselines) and cut rows at
it; this build takes the census's own definition and does not cut anything: the blocks that
cross the corridor are separators.

**What was built.** `page_corridor` in `crates/layout/src/lib.rs`: over the page's block boxes,
a band at least **12 pt** wide where the blocks standing at no x cover more than **45%** of the
text band's height, with at least two blocks on each side. `corridor_groups`: within each band
the left lane top to bottom and then the right, and every block that crosses the corridor
emitted as a **separator** between the bands it divides. `xy_cut` is unchanged and still runs on
pages with no corridor, so the build only speaks where the measurement found a column set.

**What it measured** (corpus report, `--ocr never`, against `test-data/golden/compare-baseline.json`):

| document | rows | differs | only ours | only refs | order |
|---|---:|---:|---:|---:|---:|
| `tracemonkey` | 449 → **600** | 144 → 158 | 97 → **211** | 79 → 12 | 85.18% → **96.50%** |
| `math_batchnorm` | 259 → **483** | 97 → 115 | 69 → **292** | 45 → 18 | 94.38% → 96.70% |
| `math_layernorm` | 353 → 375 | 76 → 78 | 72 → 94 | 34 → 33 | 85.13% → 86.80% |
| `math_seq2seq` | 327 → 350 | 89 → 95 | 59 → 80 | 26 → 24 | 94.35% → 93.70% |
| `math_gan` | 218 → 223 | 70 → 71 | 88 → 93 | 11 → 11 | 93.66% → 93.60% |
| `arxiv_attention` | 279 → 298 | 95 → 98 | 67 → 85 | 26 → 26 | 95.84% → 96.30% |
| `irs_f1040` | 210 → 210 | 78 → 78 | 20 → 20 | 23 → 23 | 96.83% → 96.80% |

**Why it is refused: three gates, three refusals.** *Rows:* `differs` rises on six of the seven
documents and only-ours on every one that moved — `tracemonkey` 151 more rows and 114 more of
them ours alone, `math_batchnorm` 224 and 223. *Headings:* **227 → 225 of 234**
(`math_batchnorm` 19 → 18, `tracemonkey` 28 → 27); the report's heading ratchet panicked on
exactly those two and stopped the test. *Order:* it rises where the model does its work, but it
**falls** on `math_seq2seq` (94.35 → 93.70), `math_gan` (93.66 → 93.60) and `irs_f1040` (96.83 →
96.80), and the rule is that no document may read worse.

**The reading.** This is C90a's finding reached from the ordering side, and it is the cleanest
demonstration of it: the census's 97.4% ceiling is reachable — 96.50% on `tracemonkey`, with its
reference-only rows down from 79 to 12 — and the price is the item. A corridor cut is a
paragraph end, so every paragraph that crosses the column break is split, and the ratchet
charges the split (151 rows on one document) rather than crediting the order. C91 tried to pay
that price by rebuilding item boundaries and lost three documents doing it; this build does not
touch itemisation at all and loses six. The two results agree on the boundary: the column set is
right, and it cannot be kept until an item can span the corridor break, which is C90b's
admission test. A3 stays held, and `page_corridor` is not kept in the tree.

**Reverted.** `git checkout -- crates/layout/src/lib.rs`; `git status` clean at `dddc101`. The
build passed `pdfextractor-layout` (**80 unit + 6 corpus tests**), and the report over the reverted
tree is green: **16 passed**, 227 of 234, after rebuilding `pdfextractor-cli` first — the report
drives the debug binary, which `cargo test` does not rebuild, so measuring straight after the
revert would have read the refused build again. Logs: `/tmp/c90-report.log` (the build,
`report=101`) and `/tmp/c90c-revert-report.log` (green).

## C93 — the form walk's fonts, built once: 59% of the corpus's time, output identical (2026-12-07)

**Why.** B2 of round 2, and only what B1 named: `PdfDocument::forms_of` walked every
`/Resources` dictionary's form XObjects to a depth of eight and rebuilt every form's font decoders
at every one of those nodes, which cost `math_gan` 25.4 s and 601 MiB once per document. The rule
for the phase is byte-identical output and a lower cost on the same measurement.

**Two attempts, the first refused by its own numbers.** Sharing the maps was the obvious reading
of the profile and it changed nothing: `ContentParser` held the font map by value and `enter()`
deep-copied it for every form placement, so making `fonts` and `forms` `Arc`s removed the copies
and the document still took **25.73 s against 25.79 s**. That is worth recording because it is the
kind of change that looks like the fix. Sampling the walk again under `gdb` on that build put
every stack in the same place — `forms_of` → `fonts_of` → `build_font_decoder` →
**`parse_type1_encoding`** — so the cost was not copying the decoders but *building* them, 113 of
them at each node.

**What was built.** `PdfDocument::font_decoders`, a `RefCell<HashMap<ObjId, Arc<FontDecoder>>>`,
and `font_decoder(id, dict)`: a font dictionary's decoder depends on that dictionary alone, so the
first visit builds it and the rest reuse it, keyed on the font's own object id (a `Ref`) rather
than on any address. `fonts_of` now hands out `Arc<FontDecoder>`s, `FontMap`
(`Arc<HashMap<String, Arc<FontDecoder>>>`) is the shared type in `content.rs`, `FormXObject.fonts`
and the parser's own map are that type, and `with_shared_fonts` lets the page hand its map to the
walk without copying it. Nothing else in the layout, pipeline or writers changed.

**Byte-identical, proved twice.** All 62 documents were converted with the released binary from
before the change (`/tmp/c93-before-cli`) and after it, each into its own directory, and
`diff -r` over the JSON and image output is **empty** — 0 lines — on the first build and again on
the final one after the `FontMap` aliases. The corpus report agrees: **16 passed**, 227 of 234
headings, no document worse.

**The same measurement B1 took** (report's 62 documents, `--ocr never`, `--parallel 1`, median of
three runs, peak RSS from `time -f %M`):

| | before | after |
|---|---:|---:|
| corpus total | 45.52 s | **18.73 s** |
| corpus peak | 601 MiB | **250 MiB** |
| PDF documents (13) | 28.43 s | **2.33 s** |
| PDF peak | 601 MiB | **94 MiB** |
| `math_gan` | 25.593 s / 601.4 MiB | **0.405 s / 93.9 MiB** |
| `.doc` bridge (4) | 14.54 s | 13.92 s |
| flow documents (44) | 2.50 s | 2.44 s |
| image (1) | 0.05 s | 0.04 s |
| batch `--parallel 1` | 41.58 s / 605 MiB | **15.23 s / 251 MiB** |
| batch `--parallel 4` | 31.39 s / 653 MiB | **7.86 s / 251 MiB** |

`math_gan` goes from 56% of the corpus to 2%, and the parallel batch's one-document floor is gone.
The flow documents barely move because they were never font-heavy: at 30–60 ms each they are
process start and format reading, and the 44 of them together cost less than one `.doc`. What the
corpus now is: **the LibreOffice bridge, 13.92 s of 18.73 s (74%)** — four documents at 3.2–4.1 s
and ~217–251 MiB each for a fresh `oosplash` per conversion. That is the next cost to measure, and
it is not this phase's shape: reusing one office process would need its own argument about what
it does to output before it could be considered byte-identical.

**Checks.** `cargo test -q -p pdfextractor-pdf-parser` passed; `pdfextractor-layout` **80 unit + 6
corpus** passed; corpus report **16 passed**, 227 of 234; `cargo fmt --all --check` clean and
`cargo clippy --workspace --all-targets -- -D warnings` clean (it named the complex `Arc` type,
which is why `FontMap` and `SharedFonts` exist). Logs: `/tmp/c93-checks.log`,
`/tmp/c93-final-checks.log`, `/tmp/c93-report2.log`, identity `/tmp/c93-final.diff` (empty),
measurement `/tmp/b1-measure/docs.json` against `/tmp/b1-measure/docs-c93-before.json`.

## C94 — one LibreOffice start for a run's legacy documents (2026-12-07)

**Why.** C93 left the bridge at 13.92 s of the 18.73 s corpus: four legacy documents at
3.2–4.1 s and ~217–251 MiB each, with a fresh `oosplash` and a fresh profile per conversion.
The next cost to measure was that bridge, and the measurement said where it goes.

**The floor is start-up.** A one-line `.doc` converts in **2.46 s with a profile already built
and 3.16 s with a new one**, so the document is a few hundred milliseconds and everything else
is LibreOffice arriving. Four real documents converted by **one** invocation cost **4.20 s**
where one invocation each cost 13.92 s. That is the whole cycle: hand a run's legacy documents
over together. (Their `.docx` containers differ from the per-document ones — zip entry order
and timestamps — while the unzipped contents are identical, which is what the reader sees.)

**What was built.** `formats::preconvert` converts a run's legacy inputs in as few invocations
as their targets allow and keeps each result in a process-wide cache (`Conversions`), which
`bridge_with_limits` returns in place of starting another conversion; `bridge_command` now
carries every input and `wait_for_bridge` watches every output, so one start is bounded by the
same time and size budgets as one document was; `Bridged` shares its scratch directory through
an `Arc<Scratch>`, so a batch's converted files are removed together. The CLI asks
`bridge_target` of each input before the pool starts and runs the pre-pass when a run holds
more than one legacy document. `preconvert` is best effort and takes no `Result`: a document it
could not convert is simply not cached, so its own read reports the failure with its own label
and the built-in `.doc` fallback still applies.

**Byte-identical, both ways.** The batch run's 112 output files match the per-document C93
outputs file for file, the four legacy documents included, and the 62-document per-document
sweep against the C93 binary differs in **0 files**. The corpus report is green: **16 passed,
227 of 234**.

| | before | after |
|---|---:|---:|
| batch `--parallel 1` | 15.23 s | **5.98 s** |
| batch `--parallel 4` | 7.86 s | **5.41 s** |
| batch peak | 250 MiB | 271 MiB |
| the four legacy documents | 13.92 s | **4.20 s** |
| corpus, one run per document | 18.73 s | 18.50 s |

The peak rises because one office process holding four documents is heavier than one holding
one. The per-document sweep does not move, and that is the honest shape of this cycle: a run
that reads one legacy document still pays its start-up, and only a long-lived office instance
could change that — a different kind of change, and not this one.

**The first attempt found nothing.** `bridge_target` judged from an 8 KiB head, and a `.doc`'s
`WordDocument` stream is named in a directory sector that can sit past that, so all four were
missed and the run took 15.68 s. The head is now only used to rule out what can never be
bridged — a PDF, a package, an image — and everything else is read in full; only compound and
unknown files are read twice, never the PDFs.

**Checks.** `pdfextractor-formats` 28 tests (including `bridge_target` on a compound head and
on a PDF, and `bridge_command` carrying two inputs); `legacy_batch_test` in the CLI, which runs
a fake `soffice` that records how it was called: two legacy documents in one run make **one**
invocation naming both, and a single legacy document is still converted; corpus report **16
passed/227**; `pdfextractor-layout` **80 unit + 6 corpus**; `cargo fmt --all --check` and
`cargo clippy --workspace --all-targets -- -D warnings` clean. Logs: `/tmp/c94-checks.log`,
`/tmp/c94-report.log`, `/tmp/c94-clippy2.log`, identity `/tmp/c94-sweep2.diff` (0 lines) and
`/tmp/c94-sweep.diff`, measurement `/tmp/b1-measure/docs.json` against
`/tmp/b1-measure/docs-c93-final.json`.

## C95 — where the gate's 52 minutes go (2026-12-07)

**Why.** Round 2's first follow-up, and the gate cost C90b priced every later cycle
against: the 52 minutes C83 and C88 observed had never been opened. B1 measured what a
document costs; nothing measured what *the suite* costs, per binary or per test. This is
read-only: no source change, no conversion, no build kept.

**What was run.** `cargo test --workspace --locked --no-run` (warm target dir: 1.1 s) to
have Cargo name every test executable, then each executable run **once** from its package
root at the gate's own settings — default harness threads, four on this machine — under
`/usr/bin/time -f '%e\t%M'`; then `cargo test --workspace --locked --doc` for the doctest
pass. Result: **79 executables, 2,275.6 s, 1,500 passed, 1 ignored (`preview_cost`), 0
failed, peak 302 MiB**; the 26 doctest targets add **71.2 s of compilation and run 0
tests**. The gate on this tree is therefore **2,346.7 s — 39.1 minutes**, not 52.

The harness is `/tmp/gate-census/run.py`; `results.json` holds each suite's wall, RSS and
counts, `per_test.json` the per-test split. Ambient load: the desktop held about 1.6 of
the four cores throughout and the load average moved between 5 and 17 while the census
ran, so absolute seconds are this machine's and the split is the measurement.

**By suite** (each executable once, the gate's threads):

| Suite | Seconds | Share |
|---|---:|---:|
| `ocr_quality_test` | 1,051.6 | 44.8% |
| `page_range_test` | 443.6 | 18.9% |
| `docling_golden_test` | 204.8 | 8.7% |
| `cli_test` | 149.1 | 6.4% |
| `ocr_integration` | 80.1 | 3.4% |
| `real_corpus_test` | 48.3 | 2.1% |
| `ui_process_test` | 41.1 | 1.8% |
| `determinism_test` | 30.6 | 1.3% |
| `corpus_report_test` | 29.4 | 1.3% |
| `picture_fixed_point_test` | 26.1 | 1.1% |
| 69 other suites | 170.9 | 7.3% |

The top five suites are **82.2%** of the gate and the top ten **89.7%**; **62 suites run
in under 10 s each and together cost 67.2 s (2.9%)**. By package, `pdfextractor-cli`
is 2,010.4 s (85.7%) and everything else together 336.3 s.

**By test.** Stable libtest exposes no per-test clock (`--report-time` and `--format
junit` are both nightly-only), so the split inside a suite comes from a second,
sequential run whose result lines are timestamped as they arrive: suites under 60 s were
re-run at `--test-threads 1` (74 of them, 456.4 s, 1,275 tests) and the five larger ones
re-run the same way (1,667.8 s). Five result lines were split by Tesseract or LibreOffice
output written to the same line — four in `docling_golden_test` and one in `cli_test` —
and those five tests were timed with `--exact` and subtracted from the neighbour that had
absorbed them. The sequential numbers are one-at-a-time, not the gate's parallel times.

| Test | Suite | Seconds |
|---|---|---:|
| `the_photographed_corpus_is_read_to_its_recorded_quality` | `ocr_quality_test` | 458.1 |
| `a_sideways_scan_with_no_exif_tag_is_read_upright` | `ocr_quality_test` | 143.0 |
| `a_sideways_page_is_found_without_a_tag` | `ocr_integration` | 121.5 |
| `an_upright_page_is_left_as_stored` | `ocr_integration` | 100.3 |
| `out_of_order_frames_keep_file_order_and_their_page_numbers` | `page_range_test` | 76.4 |
| `a_single_page_keeps_its_original_page_number` | `page_range_test` | 75.8 |
| `an_animations_frames_are_pages_of_their_own` | `page_range_test` | 69.8 |
| `our_output_agrees_with_real_docling_conversions` | `docling_golden_test` | 61.0 |
| `an_upside_down_scan_with_no_exif_tag_is_read_upright` | `ocr_quality_test` | 54.2 |
| `docling_core_accepts_our_documents` | `docling_golden_test` | 44.6 |
| `an_upside_down_page_is_turned_round` | `ocr_integration` | 40.3 |
| `a_page_segmentation_mode_can_be_chosen` | `ocr_integration` | 36.6 |
| `the_corpus_writes_byte_identical_json_at_more_than_one_thread` | `determinism_test` | 31.9 |
| `the_whole_corpus_compared_worst_first` | `corpus_report_test` | 29.5 |
| `libreoffice_opens_and_resaves_the_oriented_fixture_packages` | `cli_test` | 26.4 |

**Five tests are 899.3 s — 38.3% of the gate**, and all five OCR `test-data/photos` or
rotation scans of a photographed page. One test, `the_photographed_corpus…`, is 19.5% of
the whole gate on its own: it converts each photographed page of
`test-data/photos/corpus.json` through the CLI with `--ocr auto`, one process per page.
The three OCR suites together are 1,575.3 s, **67.1%**.

**The harness's threads cost the OCR suites and pay the CLI ones.** The same tests, run
one at a time:

| Suite | Gate (4 threads) | One at a time |
|---|---:|---:|
| `ocr_quality_test` | 1,051.6 s | **670.4 s** |
| `page_range_test` | 443.6 s | **240.6 s** |
| `docling_golden_test` | 204.8 s | 160.5 s |
| `cli_test` | 149.1 s | 295.0 s |
| `ocr_integration` | 80.1 s | 316.6 s |
| `real_corpus_test` | 48.3 s | 79.3 s |

The two big OCR suites lose **584 s (9.7 min)** to concurrency — four tests at once each
starting a CLI whose Tesseract threads then compete for the same cores — while the suites
whose `#[test]`s spawn one CLI process each gain from it (`ocr_integration` nearly four
times over). Run every suite serially the census's own sequential passes total 2,124.2 s
against 2,275.6 s, so the default is roughly a wash overall and wrong in both directions;
the serial passes were taken at a lower ambient load, so that net is an observation and
not a claim.

**What it prices.** (1) Serialising the two OCR suites behind one lock — the gate's own
four threads are the only reason they cost 1,495.2 s instead of 911.0 s — is worth about
**9.7 minutes of the gate** on this measurement and needs no reading to move, but it is a
test-runner change and not this cycle. (2) The doctest pass compiles 26 targets for 0
tests in 71.2 s; `cargo test --workspace` always builds them. (3) The 39.1 minute gate
against C83/C88's 52 is at least partly C93: the corpus report's suite is 29.4 s here
where the plan records ~113 s. The rest of the difference was not re-measured; the build
was warm (1.1 s) in this census and the historical figure's build state is not recorded.

**Checks.** No source change: this section and C95's row in `plan.md` are the record.
`documentation_test` re-run after the edits (4 passed) — the counts it holds did not move,
because no test was added, removed or renamed and the census added no documentation
numbers to any count it reads.

## C96 — OCR on the corpus: `auto` recognises no PDF page (2026-12-07)

**Why.** The second follow-up after C91. B1 measured what `--ocr always` adds and C92b
put a scanned page at ~7.7 s, but nobody had measured what the *default* (`auto`) does to
the corpus: which pages it recognises, on what evidence, and what it costs when it
recognises nothing. Read-only: no source change.

**What was run.** The **13 PDFs** the golden references name (**88 pages**), each document
in its own process at `--ocr auto` and `--ocr never`, one warm run then three timed, the
last output of each mode kept. Auto and never were then compared byte for byte and page
by page, and each document had a `RUST_LOG=pdfextractor_pipeline=debug,pdfextractor_ocr_engine=debug`
run to catch the pipeline's own OCR lines and the orientation readings. The corpus's one
non-PDF document (`invoice_scan.png`) was measured the same way, and then
`test-data/ccitt_scan.pdf` — the only multi-page image-only PDF in the tree — was broken
down page by page with `--page-range`, medians of three, with the Tesseract command line
timed on the same pixels.

**The rule, from the code.** `needs_ocr = page.spans.is_empty() || reading.ocr ==
OcrMode::Always` (`crates/pipeline/src/lib.rs:969`): `auto` recognises a page only when
the parser found **no text span at all** on it. The engine itself is built by
`with_worker_ocr_engine` for every mode except `never`, before the conversion — so `auto`
constructs Tesseract even when no page needs it.

**The corpus, auto against never:**

| Document | Pages | auto | never | delta | Peak RSS (auto) | Pages recognised |
|---|---:|---:|---:|---:|---:|---:|
| `arxiv_attention.pdf` | 15 | 0.640 s | 0.400 s | +0.241 s | 76 MiB | 0 |
| `basicapi.pdf` | 3 | 0.436 s | 0.192 s | +0.244 s | 51 MiB | 0 |
| `cjk_chinese.pdf` | 1 | 0.286 s | 0.040 s | +0.246 s | 39 MiB | 0 |
| `cjk_japanese.pdf` | 1 | 0.317 s | 0.031 s | +0.285 s | 39 MiB | 0 |
| `dummy.pdf` | 1 | 0.302 s | 0.030 s | +0.272 s | 39 MiB | 0 |
| `irs_f1040.pdf` | 2 | 0.382 s | 0.095 s | +0.287 s | 43 MiB | 0 |
| `math_batchnorm.pdf` | 11 | 0.527 s | 0.222 s | +0.305 s | 41 MiB | 0 |
| `math_gan.pdf` | 9 | 0.630 s | 0.373 s | +0.257 s | 110 MiB | 0 |
| `math_layernorm.pdf` | 14 | 0.533 s | 0.262 s | +0.272 s | 47 MiB | 0 |
| `math_seq2seq.pdf` | 15 | 0.461 s | 0.205 s | +0.256 s | 42 MiB | 0 |
| `rtl_arabic.pdf` | 1 | 0.376 s | 0.066 s | +0.311 s | 39 MiB | 0 |
| `rtl_hebrew.pdf` | 1 | 0.402 s | 0.067 s | +0.335 s | 39 MiB | 0 |
| `tracemonkey.pdf` | 14 | 0.551 s | 0.265 s | +0.286 s | 45 MiB | 0 |
| **all 13** | **88** | **5.84 s** | **2.25 s** | **+3.59 s** | | **0** |

**Output is byte-identical in all 13**, and the delta is the shape of engine construction,
not of recognition: it stays at **+0.24 to +0.34 s whatever the page count** (one page or
fifteen), every `auto` run carries **six Tesseract `ObjectCache` warnings** and no `never`
run carries one, peak RSS is **17–18 MiB higher**, and the debug run finds **no orientation
reading and no OCR line** on any document. The boundary is "no text at all", not "little
text": `basicapi.pdf` page 2, whose entire text layer is `page 2 / 3` (15 characters), and
`dummy.pdf` (12 characters, one span) both keep their text layer and are not re-read — so
a scan that carries a one-line text layer is never recognised under `auto`.

**The corpus's one recognised page** is not a PDF page: `invoice_scan.png` (the only
non-PDF document in the 62) has no text layer, so `auto` reads it — **25.86 s** against
**0.02 s** at `never`, 4 text items, and the correct `Invoice 12345` where the fax reads
`Inveice`. So of the corpus's 89 pages (88 PDF + 1 image), exactly **one** is recognised
under the default.

**The scanned document, page by page.** `test-data/ccitt_scan.pdf`: 2 pages, 620 × 350 pt,
one 1-bit CCITT image per page (3067 B and 754 B) at 72 dpi, no text layer; `--ocr never`
writes the two pages with no text in **0.03 s**. `--ocr auto` recognises both:

| Page | Image | auto (median of three) | Runs | Recognised |
|---|---|---:|---|---|
| 1 | 620×350, 1-bit CCITT, 3067 B | **42.52 s** | 42.52 / 31.40 / 47.17 | 4 items, 69 characters |
| 2 | 620×350, 1-bit CCITT, 754 B | **46.67 s** | 46.67 / 47.46 / 45.31 | 4 items, 69 characters |
| whole document | | 88.39 s | | 8 items (sum of the pages) |

Both pages carry the same invoice and read the same four lines — `ACME SUPPLIES`,
`Inveice 12345`, `Total Due 42.50`, `Thank you for your business.` — the second page's
image being the same page in a four-times denser CCITT encoding. The process floor is
0.05 s.

**Where a scanned page's seconds go.** With no `/Rotate` and no text layer the page is put
through orientation detection: the stored reading scores **5325** and the 180° reading
**786**, so only those two are read (the 90°/270° pair is read only when the stored score
is under 1500), and then the page is read for the document — **three `recognize` calls**.
Each `recognize` asks Tesseract for the UTF-8 text and for the TSV, and Tesseract
recognises the page for each — about **six engine runs per page**. The engine is the cost:
`tesseract` alone takes **13.65 s** (psm 3) / **10.46 s** (psm 6) on page 1's own pixels,
and **4.76 s** on the 1275×1650 invoice photo, which is why the tiny 72-dpi fax page costs
more than the photo despite a quarter of the pixels. Page 1's spread (31.4–47.2 s) is
Tesseract's own variance under the desktop's load; the medians are the numbers above.

**What it means.** On this corpus `--ocr auto` is a **+0.28 s per document no-op** (engine
construction) and one recognised page in 89; forced OCR is what C92b's 7.7 s/page figure
was measuring. The interesting case for later cycles is the `auto` boundary itself: a page
with a 15-character text layer is not re-read, so a scan with a typed header is silently
left as its text layer says — measured, not changed here.

**Checks.** No source change: this section and C96's row in `plan.md` are the record.
`documentation_test` re-run after the edits (4 passed). Harness `/tmp/ocr-census/measure.py`;
numbers `/tmp/ocr-census/results.json` and `summary.json`, page JSONs under
`/tmp/ocr-census/s/`.

## C97 — the four legacy `.doc`, bridge against built-in (2026-12-07)

**Why.** C94 left the LibreOffice bridge at 13.92 s of the 18.73 s corpus and the next
follow-up asked the question that figure raises: the built-in piece-table reader also
reads a `.doc`, in milliseconds, so is the bridge buying anything but start-up? Read-only:
the same four documents read both ways and held against the same Docling references.

**How the fallback was forced.** `PDFE_SOFFICE` names the program the bridge runs, and a
value that names an executable which fails makes `bridge_with_limits` return an error,
which the pipeline answers by logging `reading the legacy Word document with the built-in
reader` and calling `convert_doc` — the same fallback a machine without LibreOffice takes.
A `/tmp/fake-soffice` that exits 1 is therefore enough, and it is better than
`PDFE_SOFFICE=/nowhere/soffice` here: `libreoffice()` still reports a program, so the gate
**holds** the documents instead of leaving them out as unbridgeable, while the reading
that reaches the comparison is the built-in one. Both readings were then run through the
corpus report (`--ocr never`, the measurement the baseline records) and through
`--compare` per document for the order share.

**The four documents against their references. `diff` is rows that differ, `ours`/`refs`
the one-sided rows, `agree` character agreement, `order` the share of matched blocks in
the same relative order:**

| Document | Reader | Rows | Same | Differs | Only ours | Only refs | Agree | Order | Headings | Pictures with bytes |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `equation.doc` | bridge | 1 | 0 | 1 | 0 | 0 | 100.0% | — | 0/0 | 1/1 |
| | built-in | 1 | 0 | 1 | 0 | 0 | 100.0% | — | 0/0 | **0/1** |
| `FloatingPictures.doc` | bridge | 203 | 104 | 23 | 5 | 70 | 99.4% | 96.9% (130) | 3/3 | 20/20 |
| | built-in | **204** | 86 | **35** | 6 | **76** | **97.1%** | 96.8% (123) | **0/3** | 15/18 |
| `testPictures.doc` | bridge | 44 | 8 | 8 | 1 | 27 | 100.0% | 100.0% (16) | 0/0 | 8/8 |
| | built-in | 44 | 8 | 7 | 1 | **28** | **94.1%** | 100.0% (15) | 0/0 | 5/8 |
| `two_images.doc` | bridge | 6 | 2 | 1 | 1 | 2 | 100.0% | 100.0% (3) | 0/0 | 2/2 |
| | built-in | 6 | 2 | 1 | 1 | 2 | 100.0% | 100.0% (3) | 0/0 | 2/2 |

**The report's verdict.** Through the bridge the corpus report passes — **16 tests, 0
failed, 30.49 s**. Through the built-in reader it is **15 passed, 1 failed (25.18 s)**, and
the failure is the comparison itself: `FloatingPictures` is `below the floor · rows that
differ 23 → 35, rows only ours 5 → 6, rows only the reference 70 → 76, character agreement
99.4% → 97.1%, reading order 96.935% → 96.828% over 123 matched block(s)`, `testPictures`
is `below the floor · rows only the reference 27 → 28, character agreement 100.0% →
94.1%`, and the heading ratchet reports **`FloatingPictures: headings held 3 → 0 of the
reference's 3`**. `equation` and `two_images` are at or above the whole ratchet in both
readings.

**What the built-in reader actually loses.** On `FloatingPictures` the bridge keeps all
three of the heading baseline's headings (3 of 3) and its label recall line is `picture
19/20, section_header 1/3, text 94/162` with no `list_item` entry at all — 16 of 16 list
items. The built-in reader's line is `list_item 0/16, picture 17/20, section_header 0/3,
table 0/1, text 92/162`: every list item, every heading (the heading ratchet's own count
3 → 0) and the table are gone, and the reference's texts it labels fall 94 → 92 of 162.
The item counts say the same: 112 texts / 1 table / 20 pictures against 110 / 0 / 18. On
`testPictures` the recall is identical (`picture 7/8, text 8/35`) but one more reference
text goes unread (27 → 28) and the characters read drop from 100% to 94.1%; on
`equation`, the rows agree but the one picture arrives with **no image payload** where the
bridge wrote a 172 × 30 PNG at 144 dpi. `two_images` is the one document where both
readings carry both pictures' bytes.

**Cost.** Medians of three runs at `--ocr never`, one document a run: `equation` **3.07 s →
0.07 s**, `FloatingPictures` **3.85 s → 0.06 s**, `testPictures` **3.30 s → 0.07 s**,
`two_images` **3.15 s → 0.06 s** — **13.37 s against 0.26 s, 51×**. The built-in reader is
not slower than the bridge; it is a different reading, and the difference is exactly the
structure the reference holds.

**What it means for later cycles.** The bridge is not replaceable by the built-in reader
for the corpus: the fallback fails the whole ratchet on two of four documents and loses
`FloatingPictures`' list items, headings and table, so the 13.65 s C93/C94 left in the
corpus is the price of the reading, not only of LibreOffice's start-up. What the
measurement does price is a narrower idea: a `.doc` with no lists, tables or pictures —
`equation`, `two_images` — reads the same either way, so a bridge that could be skipped
when the document holds none of those would keep the gate green for some inputs. It is
not a rule this cycle can write from four documents, and it is not attempted here.

**Checks.** No source change: this section and C97's row in `plan.md` are the record. The
bridge run of the corpus report is green (16 passed); the built-in run is red by design —
the measurement is what the ratchet refuses — and `documentation_test` is re-run after the
edits (4 passed). Logs `/tmp/doc-bridge.log` and `/tmp/doc-builtin.log`; the eight outputs
and their comparison under `/tmp/doc-cmp/`.

## C98 — what the 62-document corpus exercises (2026-12-07)

**Why.** C95–C97 priced the corpus and one family of documents; this asks the other
question the floor rests on: of the features a reader can get wrong — forms, tables,
multi-column pages, rotated text, embedded fonts, scans, page counts — which does the
corpus actually contain, and which of those does the comparison look at? A feature no
document holds is an empty cell, and an empty cell is a regression the ratchet cannot
catch.

**How.** Three sources, all read-only. (1) The 62 Docling references: their item labels,
`prov` boxes and `pages` sizes. (2) The 13 text PDFs themselves, through poppler —
`pdfinfo` for pages and per-page rotation, `pdffonts` for embedded faces, `pdftotext
-bbox-layout` for line boxes, and a byte scan for `/AcroForm`. (3) Our own reading of all
62 documents staged from `origin.filename` and converted with the report's settings
(`--ocr never --parallel 4`, 5.30 s for the set), parsed for items, labels and pages.
Heuristics, so later cycles can repeat them: a page is multi-column when at least 25
poppler lines start in a 25–37 pt band at the left margin and at least 25 more in a band
at 0.46–0.55 of the page width on the same page (cross-checked against the references'
boxes, which find 10 of `tracemonkey`'s and 5 of `math_batchnorm`'s pages — paragraph
boxes that span a column edge hide the gutter from that measure); a reference text is
rotated when its box is more than 2.2× as tall as it is wide and the text is 8+ characters;
a document is a scan when its pages hold no text layer.

**The corpus by format.** 24 DOCX, 14 PDF (the 14th “PDF” is `invoice_scan`, a PNG the
reference records with a PDF mimetype), 8 ODS, 4 DOC, 3 ODT, 3 ODP, 2 HTML, 1 RTF, 1
PPTX template, 1 Markdown, 1 XLSX.

**The seven features.**

| Feature | Documents | What the corpus holds | Our reading | Does the ratchet see it? |
|---|---|---|---|---|
| Forms | 1 (`irs_f1040`) | 2 pages, AcroForm, 51 checkbox rows, 912 reference texts | 66 checkbox rows; 47/51 recall, 39/54 precision | only the checkbox rows, as text |
| Tables | 29 | 78 reference tables (77 body, 1 invisible in `inventory`) | 90 tables | yes, by cell words |
| Multi-column pages | 2 (`tracemonkey`, `math_batchnorm`) | 12 of 14 pages at 54/317 of 612; 6 of 11 pages at 72/303 | box geometry | only through order and placement |
| Rotated text | 5 (arXiv PDFs) | 5 margin stamps 17 pt wide × 341–356 pt tall; figure labels 18 + 16 + 9 | read, as ordinary text rows | no angle is recorded or compared |
| Embedded fonts | 13 text PDFs | 192 faces, all embedded, 21 Type 3 in 3 documents | nothing (no font in the output) | no |
| Scans | 0 of the 62 | `invoice_scan` is an image the report skips; `ccitt_scan`, `jbig2_scan`, `scanned`, `scanned_rotated` have no reference | — | no |
| Page counts | 24 | 109 pages: 88 PDF, 1 image, 20 sheet/presentation | every count matches | indirectly, through missing rows |

**The 13 text PDFs, row by row** (`chars` is `pdftotext`'s text layer; a scan would be 0):

| Document | Pages | 2-col pages | Rotated text | Fonts (Type 3) | Chars |
|---|---:|---:|---|---:|---:|
| `arxiv_attention` | 15 | 0 | stamp + 18 labels | 34 (0) | 33,625 |
| `basicapi` | 3 | 0 | — | 6 (0) | 218 |
| `cjk_chinese` | 1 | 0 | — | 2 (0) | 283 |
| `cjk_japanese` | 1 | 0 | — | 2 (0) | 265 |
| `dummy` | 1 | 0 | — | 1 (0) | 12 |
| `irs_f1040` | 2 | 0 | — | 9 (0) | 7,973 |
| `math_batchnorm` | 11 | 6 | stamp | 18 (0) | 38,436 |
| `math_gan` | 9 | 0 | stamp | 29 (4) | 24,703 |
| `math_layernorm` | 14 | 0 | stamp + 16 labels | 33 (13) | 39,258 |
| `math_seq2seq` | 15 | 0 | stamp + 9 labels | 28 (4) | 42,775 |
| `rtl_arabic` | 1 | 0 | — | 3 (0) | 290 |
| `rtl_hebrew` | 1 | 0 | — | 3 (0) | 277 |
| `tracemonkey` | 14 | 12 | — | 24 (0) | 69,416 |

No page in any of those 13 PDFs is rotated; `scanned_rotated.pdf` is a rotated *image*
outside the references, not a rotated page. All 13 carry a text layer (`dummy`'s is the 12
characters `“Hello World”`), so none of them is a scan.

**What the features look like when they are present.**

- **The form.** `irs_f1040.pdf` is the only AcroForm in the corpus (2 `/AcroForm`
  mentions, 2 pages, 9 fonts) and the only document whose reference holds
  `checkbox_unselected` items: 51 of them. Our reading writes 66, and the report's label
  score already holds it: 50 of the 51 answered, 39/54 precision (72.2%) and 47/51 recall
  (92.2%), with the missed row named in its list (`“5) Check if lived with you more than
  half of 2025”`). The reference holds no `form_items` or `key_value_items` for it —
  Docling wrote the form as text and checkboxes — so nothing in the corpus is a structured
  form to compare against.
- **Tables.** 29 documents, 78 tables (77 with `content_layer: body`; `inventory`'s fourth
  is `invisible` and the comparison leaves it out). Our reading writes 90. The count
  differences are splits, not losses, except where a document has no table at all:
  `basicapi` (1 → 0); `irs_f1040` (0 → 8, a form read as tables); `arxiv_attention` 4 → 12
  and `drawing` 7 → 12 (one reference table read as several), `math_batchnorm` 3 → 6 and
  `math_layernorm` 3 → 6; `worksheet_pictures_calc` 10 → 3, `chart_sheet_calc` 4 → 2,
  `chart_cross_sheet_calc` 3 → 2, `annotations_calc` 2 → 1, `math_gan` 2 → 1,
  `math_seq2seq` 3 → 2, `tracemonkey` 2 → 1. The report compares cell words, so the split
  does not fail a document by itself.
- **Multi-column.** Only the two papers: `tracemonkey` (line starts 54 and 317 on 12 of its
  14 pages) and `math_batchnorm` (72 and 303 on 6 of its 11; pages 7, 8 and 11 mix columns
  with wide figures). `arxiv_attention`, despite being the Transformer paper, is *single
  column in this file*: every body line on page 2 starts at 108 and the text runs to 506.
  The fold is what the order metric measures — the report holds 85.2% order on
  `tracemonkey` and 94.4% on `math_batchnorm` — but no metric counts columns or checks a
  column break.
- **Rotated text.** All five arXiv PDFs carry the sideways margin stamp (17 pt wide, 341–356
  pt tall, e.g. `arXiv:1706.03762v7 [cs.CL] 2 Aug 2023`); three of them additionally hold
  rotated figure labels — `arxiv_attention` 18 (`majority`, `American`, …),
  `math_layernorm` 16 (`mean Recall@1`, `validation error rate`, …), `math_seq2seq` 9
  (`BLEU score`, `agreement`, …). Our reading emits them as text rows (the strings are in
  the output) and the reference boxes place them, so the words and boxes are compared — but
  neither side records an angle, and no page is rotated.
- **Fonts.** 192 faces across the 13 PDFs, every one embedded (`pdffonts` reports no
  unembedded face), with Type 3 glyph fonts in three: `math_layernorm` 13, `math_gan` 4,
  `math_seq2seq` 4 — 21 faces. Not one font name, weight or embedding flag reaches our
  output: a text item is `self_ref`, `parent`, `children`, `content_layer`, `label`, `orig`,
  `text`, `prov`, and the reference has no font field either.
- **Scans.** None of the 62 is a scan. The only scan-like reference is `invoice_scan`
  (`origin.filename` is the PNG, 4 texts), and the report prints
  `skipping invoice_scan: an image's text needs OCR, and this report is measured with
  --ocr never`. The four scan PDFs that do exist — `ccitt_scan.pdf`, `jbig2_scan.pdf`,
  `scanned.pdf`, `scanned_rotated.pdf` — have no reference, and are held by the OCR and
  golden-image suites instead.
- **Page counts.** 24 references carry pages (13 PDFs 88 pages, `invoice_scan` 1, ten
  spreadsheets/presentations 20) and our reading matches all 24; the other 38 are flow
  formats (24 DOCX, 4 DOC, 3 ODT, 2 HTML, 1 RTF, 1 Markdown, 3 ODP) with no page model on
  either side.

**The labels the gate scores, for completeness** (from the report's own table): tables
90/77 visible, pictures 129/111, section headers 235/220, page footers 65/70, footnotes
26/28, checkboxes 66/51, page headers 21/20, titles 20/16. The weak ones are worth naming:
`code` is 88 reference items in three documents and we write 1 (none in `drawing` or
`tracemonkey`); `list_item` is 301 items and we write 117, with `math_seq2seq` 0 of 29;
`formula` 132 against 80. Those are compared — they are loss, not blindness.

**The empty cells — where the ratchet cannot catch a regression.**

1. **Scans.** No scanned document is in the ratchet at all: the one image reference is
   skipped by design and the four scan PDFs have no reference. A regression in OCR
   reading (quality, rotation, codecs) has no corpus row; C96 measured it as a cycle, the
   OCR and golden-image suites hold it, but the floor does not.
2. **Embedded fonts.** Nothing records a font on either side. A regression in font
   selection, embedding or Type 3 glyph construction is visible only if the words change;
   the 21 Type 3 faces in three documents are the corpus's whole Type 3 surface.
3. **Rotation.** No angle exists in our output or the reference, and no page is rotated. The
   43 rotated figure labels are compared as ordinary text with boxes; a wrong orientation
   that keeps the words and boxes would pass.
4. **Forms.** The 51 checkbox rows are compared as text and scored by label recall; the
   AcroForm itself — field names, field values, widget geometry — is compared by nothing,
   and there is only one form to size any future rule against.
5. **Page counts.** The gate has no page-count rule: a lost page shows as a page's worth of
   missing rows (which the floor would catch as worse), but a page gained, a re-paginated
   DOCX or a wrong page size has no row. 38 documents have no page model at all.
6. **Multi-column.** Two documents, and only the order metric (plus placement) witnesses
   the fold; a column count, a column break or a two-column page read as one column is not
   a thing the gate names.

**What a later cycle could hold.** The cheapest empty cell to fill is the scan: promoting
one of the scan PDFs (`ccitt_scan`, whose 2 pages C96 already timed at 42.5 and 46.7 s) into
`test-data/golden/docling/` would put a scan under the ratchet, at a measured price. Fonts
and rotation cannot be added to the comparison until the reading records them; page counts
can only be checked where the reference has pages (24 of 62). None of these is attempted
here.

**Checks.** No source change: this section and C98's row in `plan.md` are the record. Our
reading ran over the 62 staged documents (`--ocr never --parallel 4`, 5.30 s, 62 outputs);
the reference, poppler and output parses are in `/tmp/census-refs.json`,
`/tmp/census-ours.json`, with inputs in `/tmp/census-in/` and outputs in `/tmp/census-out/`.
`documentation_test` re-run after the edits (4 passed).

## C99 — C91's best build's ratchet per document, and the cross-gutter continuations (2026-12-07)

**Why.** Follow-up 4 of the round: print where C91's best build hurts, document by document,
and count the paragraphs a lane cut splits — the continuations the lane model would have to
join to keep its 94.40% order on `tracemonkey` without losing its itemisation.

**The build cannot be re-run, and this is the honest substitute.** C91 reverted it
byte-identically (`git checkout -- crates/layout/src/lib.rs`) and kept no copy: there is no
branch, stash or patch, and `git fsck`'s lost blobs hold no layout file with the lane code
(the two older layout blobs are 2,350 and 2,522 lines and contain no `paragraphs_in` with
lanes). What survives is the best build's own report run — `/tmp/c91c-report.log` — plus
per-document outputs of some builds. So this re-prints that run's ratchet against
`test-data/golden/compare-baseline.json`, per document, and measures the continuations on
the current tree and the committed references. No build was recompiled, and nothing below
claims a fresh build.

**The ratchet per document** (the best build's table, all ranked documents; `order` is the
share of matched blocks in the same relative order):

| Document | Rows | Differs | Only ours | Only refs | Order |
|---|---:|---:|---:|---:|---:|
| `FloatingPictures` | 203 | 23 | 5 | 70 | 96.9% |
| `README` | 144 | 38 | 25 | 44 | 90.4% |
| `VariousPictures` | 12 | 5 | 0 | 5 | 100.0% |
| `arxiv_attention` | 255 | 91 | 43 | 26 | 95.8% |
| `brief_odt` | 12 | 1 | 0 | 0 | 100.0% |
| `calibre_demo` | 117 | 3 | 7 | 19 | 87.6% |
| `chart_types_impress` | 11 | 0 | 0 | 0 | 100.0% |
| `chartex` | 19 | 0 | 2 | 12 | 100.0% |
| `drawing` | 248 | 14 | 21 | 48 | 93.9% |
| `irs_f1040` | 207 | 75 | 20 | 24 | **96.6%** |
| `math-mso2k7` | 10 | 0 | 0 | 1 | 100.0% |
| `math_batchnorm` | 247 | 93 | 68 | 28 | 96.8% |
| `math_gan` | 179 | 58 | 56 | 10 | 93.9% |
| `math_layernorm` | 311 | 65 | 59 | 31 | 89.5% |
| `math_seq2seq` | 320 | **104** | 45 | 26 | **92.9%** |
| `q3_review` | 20 | 1 | 0 | 0 | 91.6% |
| `q3_review_impress` | 21 | 2 | 3 | 1 | 90.0% |
| `shapes-with-text` | 12 | 1 | 6 | 0 | 100.0% |
| `testPictures` | 44 | 8 | 1 | 27 | 100.0% |
| `tracemonkey` | **452** | **106** | **89** | **13** | **94.4%** |
| `worksheet_pictures_calc` | 15 | 1 | 0 | 7 | 85.7% |

**Where it harms.** Three documents read worse than the baseline, and two headings fall:

- **`math_seq2seq`**: differs **89 → 104** and order **94.35% → 92.90%** (rows 327 → 320;
  only-ours 59 → 45 improved). This is the lane model admitting pages whose right side is an
  algorithm box or a strip of display equations — C91a's loose-test failure, now named on
  the document.
- **`irs_f1040`**: only-reference **23 → 24** and order **96.83% → 96.60%** (rows 210 → 207;
  differs 78 → 75 improved). The form's fields span the gutter, so the lane split cuts items
  that are one row to the reference.
- **`arxiv_attention`**: order **95.84% → 95.80%** — one pair, invisible at the printed
  tenth — and agreement 99.33 → 99.30, while its differs 95 → 91 and only-ours 67 → 43
  improved.
- **Headings**: **227 → 223 of 234**, with `cjk_japanese` **1 → 0** and `math_batchnorm`
  **19 → 16**; the heading ratchet refuses before the row check runs.

Everything else held or improved, most of all `tracemonkey` (differs 144 → 106, only-ours
97 → 89, only-reference 79 → 13, order 85.18 → 94.40 — rows 449 → 452) and
`math_layernorm` (differs 76 → 65, only-ours 72 → 59, order 85.13 → 89.50); the small
documents' lines are unchanged except `cjk_japanese`'s heading.

**The cross-gutter continuations.** A continuation is an item Docling itself holds across
the gutter: a text whose `prov` has two spans on one page, the left span's box under the
right span's (left `t` ≤ right `b` in the reference's bottom-left coordinates) and a gap
between them wider than 4 pt. That is precisely the paragraph a lane cut makes into two
items, and the count is what a join rule would have to act on:

| Document | Page | Left lane ends | Right lane begins |
|---|---:|---|---|
| `tracemonkey` | 3 | `…code fragment that can be entered if the` | `interpreter PC and the types of values…` |
| `tracemonkey` | 7 | `…are nested to a depth k, and each` | `loop is entered with m different type…` |
| `tracemonkey` | 8 | `…where each v is referred to. Then the` | `heuristic selects v with minimum vm.` |
| `tracemonkey` | 10 | `…handling of type-unstable` | `loops and heavily branching code…` |
| `tracemonkey` | 12 | `…compiler (V8) and the` | `fastest available JavaScript inline t…` |
| `tracemonkey` | 13 | `…Researchers have shown how to gen-` | `erate native code with nearly the same…` |
| `math_batchnorm` | 3 | `…identity transform. To accomplish this,` | `we introduce, for each activation x(k)…` |
| `math_batchnorm` | 5 | `…layer parameters, which then amplify` | `the gradient during backpropagation…` |
| `math_batchnorm` | 6 | `…has no fully-connected layers. More` | `details are given in the Appendix…` |
| `math_batchnorm` | 7 | `…networks with Batch Normalization` | `to be trained when sigmoid is used…` |
| `math_batchnorm` | 8 | `…Other notable differe-` | `ntiating characteristics of Batch Norm…` |

**Eleven joins in the corpus**: 6 on `tracemonkey`, 5 on `math_batchnorm`, and none in the
other 60 documents. Two of the eleven are hyphenated at the break (`tracemonkey` p13
`gen-`/`erate`, `math_batchnorm` p8 `differe-`/`ntiating`); Docling's own text removes the
hyphen — the character before the cut is a letter in every one of the eleven — so the join
rule has to dehyphenate those two and leave the other nine to a space. A poppler check on
the same pages confirms the boundary lines, and shows why a plain boundary rule is not
enough on three of them (`tracemonkey` pp 8 and 12, `math_batchnorm` p7): the right lane's
first line is a table or figure label sitting above the continuation, so the rule has to
skip float text and take the first prose line below it.

**Sizing the rule against 94.40%.** The lane build has 452 rows and 89 only-ours on
`tracemonkey`; joining its six continuations can remove at most six rows (452 → 446, three
below the 449 baseline, because the alignment already absorbs part of each split) and cannot
lower the order: the two fragments are adjacent in lane order — last line of the left lane,
first line of the right — so the join moves no block relative to any other and creates no
discordant pair. That is the rule's whole price on the document the build was aimed at:
**6 joins, 2 of them hyphenated, 11 corpus-wide**. What it does not do is rescue the build:
`math_seq2seq`'s order and differs, `irs_f1040`'s extra reference row and order, the one
`arxiv_attention` pair and the two heading falls are all outside the continuation rule. So a
join rule is a precondition for A3's itemisation, not its completion, and the build stays
refused.

**Checks.** No source change (`git status` clean at `6087b05`); the ratchet above is parsed
from the preserved `/tmp/c91c-report.log` and held against `test-data/golden/compare-baseline.json`
and `heading-baseline.json`; the continuation count is computed from the 62 committed
references, with the boundary lines checked against `pdftotext -bbox-layout` of the two
PDFs. `documentation_test` re-run after the edits (4 passed).

## C100 — the closing gate over the tree this round left (2026-12-07)

**Why.** The plan's cycles are spent: A1 measured (C89), A2 refused in three builds (C90),
A3 taken at the owner's request and refused (C91, its continuations sized at C99), A4 dropped
with A3 (C90b), B1 measured (C92, re-taken at C92b) and B2 landed twice (C93's font cache,
C94's single LibreOffice start), with C95–C99 pricing the gate, OCR, the bridge, the corpus's
uncovered features and C91's ratchet. Nothing in the plan remains to build, so the round
closes the way C88 closed the last one: the whole gate over the tree these cycles left, and
the numbers recorded.

**What the gate found: a stale owner, not a regression.** `cargo fmt --all --check` and
`cargo clippy --workspace --all-targets -- -D warnings` are clean. The runner self-test
failed on its first run: nine rows of `scripts/fixture-owners.tsv` and three expectations in
`scripts/test_runner_test.sh` still named `crates/ui/tests/corpus_report_test.rs` (package
`pdfextractor-ui`) although the corpus report moved to `crates/cli/tests` in **3bff476**
("Make the corpus report depend on the CLI binary it measures"), which landed *after* C88's
closing gate — so C88's self-test was green legitimately and this was the first gate to see
the move. The map's last edit was C84's (402a295), before it. All twelve now name
`crates/cli/tests/corpus_report_test.rs` / `-p pdfextractor-cli`; the self-test's direct and
clean-archive checks (the latter exports the staged tree, so a clean checkout is proven to
select the report for `test-data/golden/docling/*`, `test-data/real/*` and the three
baselines) both pass. The fix changes no test and no reading: it is the fixture ledger
catching up with the report's home.

**The full suite.** `scripts/test.sh --full` — one `cargo test --workspace --locked` at the
default four threads — exited **0** in **2,323 s (38.7 min)**: **105 targets, 1,500 passed,
0 failed, 1 ignored** (the ignored one is `preview_cost`, as C95 recorded). The 105 are the
79 test executables plus 26 doctest targets, and the doctest targets hold no doctests — C95's
census. The per-target times sum to **2,315.6 s**, within 8 s of the wall clock, so nothing
ran twice. The corpus report is one of those targets and green within it.

**The round's balance** (each cycle's row above holds its numbers):

- **cost**: the corpus 45.52 → 18.73 s and 601 → 250 MiB (C93), a legacy batch 15.23 → 5.98 s
  (C94), every output byte-identical and the ratchet unchanged;
- **what the gate costs**: 2,346.7 s by C95's per-target census, 2,323 s in this single run,
  67.1% of it OCR and five tests 38.3%;
- **what cannot be cut**: the `.doc` bridge is the reading, not the speed (C97 — the built-in
  reader loses `FloatingPictures`' table 1 → 0, its list items 16 → 0 and its headings 3 → 0),
  and `--ocr auto` recognises no corpus PDF page (C96 — byte-identical outputs, ~0.28 s a
  document for building the engine);
- **what the ratchet cannot see**: fonts, rotation, form widgets, scans and page counts (C98);
- **what A3 would still pay**: 11 cross-gutter continuations, 6 on `tracemonkey`, 2
  hyphenated (C99) — necessary for a join rule, not sufficient for the build, which stays
  refused behind C90b's admission test.

**Checks.** fmt clean; clippy clean; runner self-test green (direct and clean-archive);
`scripts/test.sh --full` exit 0 — 1,500 passed, 1 ignored, 0 failed, 105 targets, 2,323 s;
`documentation_test` re-run after these edits (4 passed). No reading moved: the only source
change this cycle is the fixture ledger and the runner's own expectations.

## C101 — the ratchet sees the page count (2026-12-07)

**Why.** C98's census found five feature classes with no ratchet row at all. Page count is
the one where the two readings already agree, so it is the cheapest to pin and the first
one a regression could hide in: 26 corpus documents publish a page count (23 whose pair
matches their reference's — 108 pages either side — plus the three presentations Docling
publishes no pages for), and `compare-baseline.json` held none of them.

**What changed.** `diff::Numbers` gained `pages_ours` and `pages_theirs`, both
`serde(default)` so a memory written before the row still loads; `Numbers::of` reads the
comparison's own `Summary`, so the corpus table, the panel and the command line cannot
disagree about what a document publishes. `worse_than` holds the pair **exactly, in both
directions**: a page the reading stops publishing is text that left it, and a page it starts
publishing is one it invented, so neither is an improvement to accept silently — the message
names both counts and the reference's (`pages read: 3 → 4 (the reference has 3)`), and the
reference's own count is held too, so a swapped or edited reference is argued for as well.
A memory that recorded no page on either side holds none, which is what keeps a flow
document (0/0 by design) and a memory written before this row existed from being refused
wholesale as `0 → 14`; the rule starts with the first regeneration. The table's `Line` carries
the pair into the ratchet, the baseline's note and `test-data/golden/README.md` list it
beside the other held figures, and a unit test holds both directions, the reference's count
and the no-page memory.

**The regenerated memories, and what their diff argues.** `CORPUS_BASELINE=update
HEADING_BASELINE=update cargo test -p pdfextractor-cli --test corpus_report_test` — 16
passed — added `pagesOurs`/`pagesTheirs` to all 61 entries. It also corrected both files'
`measured.by`, which still said `crates/ui/tests/corpus_report_test.rs` after the report
moved to the CLI crate (3bff476); the heading memory refused the run outright until it was
rewritten, which is the same stale-provenance class C100 fixed in the fixture ledger. And it
tightened five documents whose numbers had improved since the last regeneration, which the
ratchet had let pass without recording:

| Document | Moved | Held? |
|---|---|---|
| `calibre_demo` | rows 122 → 117, same 79 → 84, only-ours 12 → 7, only-reference 24 → 19 | yes, all improvements |
| `drawing` | rows 251 → 248, same 132 → 134, only-ours 23 → 21, only-reference 51 → 48 | yes, all improvements |
| `merged_table` | rows 10 → 9, only-reference 3 → 2 | yes, improvement |
| `chart_sheet_calc` | joined 1 → 0 | no (reported, not held) |
| `worksheet_pictures_calc` | joined 1 → 0 | no (reported, not held) |

No document reads worse; the page pairs the new row pins are 23 exact matches and the three
presentation pairs (`chart_types_impress` 1/0, `master_animations_impress` 2/0,
`q3_review_impress` 3/0), where the reference publishes no page and ours publishes the
slides it reads. `invoice_scan` stays unheld because the report skips it under `--ocr never`.

**What the row would catch, and what it deliberately would not.** A PDF that stops
publishing a page, an ODS that invents one, or a reference that was swapped now fails the
corpus report, the panel and `--compare` alike. A document that published no pages before is
never a regression from nothing, and neither is a memory that predates the row: those have to
be regenerated before the rule can speak, which is the same deliberate trade every other
reading change is argued with.

**Checks.** `pdfextractor-ui` — 134 lib + 29 across its other targets, all passed;
`corpus_report_test` 16 passed clean (30.1 s); `compare_mode_test` 18 passed;
`docling_golden_test` 44 passed with the oracle (188.1 s — the package run without
`DOCLING_PY` failed that one target by design, and it was re-run with the venv);
`documentation_test` 4 passed after the suite count moved 1,501 → 1,502 (the new unit test);
`cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings`
clean. Not run: the full workspace suite — only the two affected packages, as the change
touches nothing outside `pdfextractor-ui`'s ratchet and `pdfextractor-cli`'s report.

**The gate, run after the fact (2026-12-07).** C101 was kept without the exit check the rule
calls for — the corpus report ran, the full suite did not — so it was run over that exact tree
(`2d1a441`, a detached worktree at `/tmp/c101-gate` with its own `CARGO_TARGET_DIR`, log
`/tmp/c101-gate.log`): **exit 0 — 105 targets, 1,501 passed, 1 ignored, 0 failed**. The test
targets' own times sum to **2,561 s (42.7 min)** on a tree that predates C105's cap, and the
wall time was **58.6 min** including a from-scratch build; C100's gate over the C93/C94 tree was
2,323 s warm, so the page-count row cost nothing measurable. No failure occurred and none was
skipped.

## C102 — the OCR engine is built when a page needs it (2026-12-07)

**Why.** C96 measured the eager build and named its price: every born-digital PDF at
`--ocr auto` paid **+0.24 to +0.34 s and 17–18 MiB** for an engine no page used — zero pages
recognised, byte-identical outputs — because `with_worker_ocr_engine` built the worker's
engine before the file was even parsed. `auto` is the CLI's default, so this was the default
path of every PDF conversion.

**What changed.** `with_worker_ocr_engine` now lends a **`LazyOcr`** holder rather than an
`Option<&mut OcrEngine>`: it borrows the worker's cached engine and leaves the slot untouched
until the conversion calls `get()`, which builds it (keyed by language and psm, as before) on
the first page that actually needs it. `build_with_engine`, `convert_pdf` and `convert_image`
take the holder; the only call that can build is the one behind `needs_ocr` — a page with no
text layer, or `--ocr always` — so a born-digital PDF never builds one, while an image (whose
orientation and text are read by the engine) and a scanned PDF still do. `LazyOcr::off()` is
what a format with no pages, or OCR turned off, passes instead of `None`.

**The measurement** (each of the 13 golden PDFs converted by one CLI invocation at
`--ocr auto --parallel 1`, medians of three, `/tmp/cli-before` against `/tmp/cli-after`):

| Measurement | Before | After |
|---|---|---|
| 13 one-document runs, total | **5.84 s** | **2.38 s** (−59%) |
| Per document | 0.30–0.72 s | 0.03–0.47 s |
| `dummy.pdf` peak RSS | 40,420 KiB | 21,560 KiB |
| `dummy.pdf` wall | 0.39 s | 0.09 s |
| `test-data/real` batch (49 documents, defaults) | 6.07 s | 5.83 s |

The batch moves only a little because an engine is cached per worker: a batch builds it once
and reuses it for every document, so C96's per-document figure was a per-*process* figure.
The saving is therefore per invocation — one file converted by one process, which is the
common case — and it is 0.28 s and ~19 MiB each.

**Output and recognition.** All 13 PDFs' `auto` outputs are **byte-identical** to the old
binary's and to `--ocr never` (`diff -r` empty over all 15 output entries). The engine still
builds on demand where recognition is the reading: `invoice_scan.png` at `--ocr auto` takes
18.4 s and reads `Invoice 12345`, and `invoice_scan_skewed.pdf` (one page, no text layer, no
rotation tag) takes 17.2 s and reads the page's text (the skew's own misreadings:
`IMvoice 12345`, `ACME SUPPLigg`).

**Checks.** `pdfextractor-pipeline` 29 passed (1 ignored); `cli_test` 155 passed;
`ocr_integration` 5 passed (76.0 s); `corpus_report_test` 16 passed (29.8 s);
`cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings`
clean. Not run: `ocr_quality_test` and `page_range_test`, the two long OCR suites — what they
measure is recognition quality, which this change does not touch, and `ocr_integration` plus
the image and scan runs above cover the engine being built on demand — and the full workspace
suite.

## C103 — where a scanned page's OCR time goes: the refused text/TSV split (2026-12-07)

**Why.** C96 measured `ccitt_scan.pdf` at 88.4 s for two pages and broke the cost into "about
six engine runs per page": orientation (stored against 180°, the 90°/270° pair when the stored
score is under 1500), the final reading, and — its inference — the text and TSV getters each
recognising. If that last part were true, halving it would cut a third off every scanned page
without touching the reading.

**What was tried.** (1) Call Tesseract's explicit `recognize` once between `set_image` and the
getters, so the pair would share one recognition. (2) Drop `get_utf8_text` altogether and
build `OcrResult.text` by joining the TSV's lines — the pipeline builds the page from `lines`,
and orientation detection scores `words`, so neither reads the field the getter filled.

**What the measurements say.** (1) made the single-page invoice **slower**, 18.4 → 20.6 s:
the explicit call runs recognition again rather than saving one. (2) left the outputs
**byte-identical** (`cmp` on the invoice and on the skewed scan) and moved CPU time not at
all — **29.40 s before against 29.33 s after** (min of two each; the machine was at a load
average of 8.5, which is why the wall times, 21.1–21.8 s, are noise). The getters therefore
reuse the recognition the first one leaves behind.

**The corrected model.** A page at `--ocr auto` costs the orientation readings (`stored`
always, `180°` always, `90°`/`270°` when the stored score is under 1500) plus the final
reading: three to five recognitions, the orientation ones on a downscaled sample. C96's six
is the right order for a page that reads all four turns and then the page, but the text/TSV
pair is one run, not two.

**What a later cycle would attack, and its gate.** The orientation readings themselves: a
strong stored score (the invoice's 5325) is evidence enough that the page is upright, so the
180° reading could be skipped — one run a page saved on the common case. That needs a
threshold measured on the rotation fixtures and the four rotation tests as the gate
(`a_sideways_scan_with_no_exif_tag_is_read_upright`,
`a_sideways_page_is_found_without_a_tag`, `an_upright_page_is_left_as_stored`,
`an_upside_down_scan_with_no_exif_tag_is_read_upright`). It is not taken here.

**Checks.** The refused build ran `pdfextractor-ocr-engine`'s 19 unit and 5 integration tests
green (80.1 s) before it was reverted; after the revert the same 24 pass (76.8 s),
`documentation_test` 4 passed (8.5 s), the release binary was rebuilt from the reverted tree,
and `git status` is clean at HEAD. No source change is kept.

## C104 — the orientation-reading cut, refused by the fixtures' own scores (2026-12-07)

**Why.** C103 named the orientation readings as the OCR cost left on the table: three to five
recognitions a page at `--ocr auto`, and a strong stored score looked like enough evidence
that the page is already upright, so the 180° reading could be skipped.

**The scores**, from the engine's own debug line (`RUST_LOG=debug`, the released CLI on each
image; the last two are `01_flat.png` and `invoice_scan.png` rotated 180° by hand):

| Image | Stored | 180° | 90° / 270° |
|---|---:|---:|---|
| `01_flat.png` (upright) | **9421** | 656 | not read (stored ≥ 1500) |
| `invoice_scan.png` (upright) | **5546** | 464 | not read |
| `07_sideways.jpg` | 482 | 384 | **9419** / 801 |
| `08_upside_down.png` | **3484** | **10513** | not read |
| `01_flat` rotated 180° | 593 | **9435** | 541 / 246 |
| `invoice` rotated 180° | 464 | **5546** | 115 / 116 |

**Why it is refused.** A threshold would have to sit above the highest stored score an
upside-down page can reach and below the lowest upright page one would want to skip: here
**3484 against 5546**, a 1.59× margin measured on a single photo. The synthetic flips score
low (593, 464), so 3484 is not a hard ceiling for inverted text either — nothing in these six
images shows where the ceiling is, and the price of setting it too low is a page read upside
down, precisely the case the four rotation tests exist to catch. The saving would be the 180°
recognition, the cheapest of a page's three (it reads the downscaled detection sample), while
the final reading stays.

**What would make it sound.** A signal that does not depend on Tesseract's own reading of the
page: a `/Rotate` tag or EXIF orientation (the image path already trusts EXIF and skips
detection when it is declared), or a second measure — the share of confident words that are
dictionary words, say — calibrated on a corpus of inverted pages. Neither is available here.

**Checks.** No source change; the probe is the released CLI with `RUST_LOG=debug` over the
four orientation fixtures and the two flipped copies, `git status` clean at HEAD, and no
tests were run because nothing was changed.

## C105 — one recognition at a time: the gate at 11 minutes (2026-12-07)

**Why.** C95's census put the three OCR suites at 67.1% of the gate, and found them *cheaper*
run one test at a time — `ocr_quality_test` 670.4 s against 1,051.6, `page_range_test` 240.6
against 443.6 — which is the signature of oversubscription, not of work: each Tesseract
recogniser opens its own OpenMP pool, so four test processes at a time put many more threads
than four cores to work on the same pages. C95 read it as "the default four threads pay where
a test is one CLI process and cost where Tesseract's own threads compete". The fix is to let the
harness own the parallelism: one thread per recognition, four recognitions at once.

**The measurement**, same tree, run back to back (uncapped first, capped second):

| Suite | Uncapped | `OMP_THREAD_LIMIT=1` |
|---|---:|---:|
| `ocr_quality_test` (5 tests) | 1,051.6 s (C95) | **61.9 s** |
| `page_range_test` (16 tests) | **448.6 s** | **15.0 s** |
| `ocr_integration` (5 tests) | 80.1 s | **22.4 s** |
| `cli_test` (155 tests) | 149.1 s | 154.0 s |

The cap is not hiding a failure: every suite passed in both runs, and `page_range_test`'s
animation tests assert the recognised words of the frames they keep, so a recognition that
did not happen would fail them.

**What changed.** `scripts/test.sh` exports `OMP_THREAD_LIMIT="${OMP_THREAD_LIMIT:-1}"` after
it enters the workspace, with the numbers in the comment; the caller can still override it.
The two full-suite jobs in `.github/workflows/test.yml` (the push job and the Docling job)
carry the same variable, so a runner spends minutes on the suite instead of on contention.
No product code changed. A single conversion still uses Tesseract's threads, where they help
(invoice 29.40 s CPU against 21 s wall, C103), and a bare `cargo test` outside the harness is
unchanged — this is the gate's setting, not the binary's.

**The gate under the cap.** `scripts/test.sh --full`: **exit 0, 105 targets, 1,501 passed,
1 ignored, 0 failed, 664 s (11.1 min)**; the target times sum to 655.9 s, so little is spent
outside them. C100's same gate over the same target set was **2,323 s (38.7 min)**, so the
round's closing gate now costs **2.8× less wall time** for the same assertions — `preview_cost`
is still the one ignored test.

**Checks.** The full suite above; the four per-suite runs in the table; `bash -n
scripts/test.sh`; `test.yml` parses as YAML. Nothing else changed, so fmt and clippy have
nothing new to see.

**Limits.** The gate ran under a load average of 5–8 from this desktop's own applications, so
the wall time will vary; the per-suite pairs were taken minutes apart on the same tree, which
is what makes the cap rather than the machine the explanation. The cap is set in the harness
and the two CI jobs only — a developer running `cargo test` by hand with four threads still
sees the old contention, and the harness's own `--shard` mode benefits only because every
shard inherits the variable.

## C106 — ordering without regrouping, refused: the loss is inside the items (2026-12-07)

**Why.** Round 3's plan (A1) asked whether any design can pass A3's admission test — the
accepted `tracemonkey` itemisation, 449 rows / `differs` 144 / only-ours 97 / form items 52 —
and still buy the column order C89 promised. C90's three builds all changed the itemisation;
the one route nobody had measured is the opposite: keep every item and only move it.

**The design.** The page pass already cuts a page into XY-cut groups and the paragraph builder
cuts a row at the page's gutter, so a band can hold both lanes' items in row order — left,
right, left, right. `order_in_columns` re-read a page's items into its columns: a band is the
run of items between two that reach across the gutter (a title, a wide heading, a merged
paragraph), and inside a band the left lane's items come before the right's. Nothing is split,
joined or relabelled — the same `Vec<Element>`, reordered.

**The admission test passes exactly, and buys nothing.** The corpus report over the whole
corpus with the pass reports the same itemisation everywhere — rows, `differs`, only-ours,
placed items and headings are unchanged (227 of 234) — and moves the order score by:

| Document | Order | Δ | Pairs |
|---|---:|---:|---:|
| `tracemonkey` | 85.180 → **85.186%** | +0.006 | 183 |
| `math_batchnorm` | 94.379 → **94.395%** | +0.017 | 110 |
| `irs_f1040` | 96.832 → **96.812%** | −0.020 | 101 |

Only three documents moved at all, and the ratchet refuses on `irs_f1040`, a form whose fields
the lane order crosses. Two hundredths of a point is the whole reach of the route.

**Why it is so small, measured.** On `tracemonkey`'s 14 pages, **200 of our 319 items (63%)
cross the page's corridor** — the band between the left blocks' right edge and the right
blocks' left edge, computed from the reference's own block boxes — page by page from 7 of 11
to 27 of 46. Those items are the merged paragraphs C62 and C90 named, and a reorder may not
touch them without splitting them; the movable minority is 119 items, and moving it changes
almost nothing, which is what the score says.

**Why A3 is now refused, not held.** The admission test was written to stop A3 paying for
order with itemisation. C106 shows it is satisfiable and worthless: honouring the columns
without splitting items reaches ±0.02 points, because the text that reads out of order sits
inside the 63% of items a reorder may not split. The only route into them is regrouping, which
is C90's build C — 96.6% at 655 rows and 260 only-ours — and the ratchet refuses it. Keeping
the itemisation and gaining the order are the same choice from opposite sides on this corpus.
Workstream A closes; round 3 moves to B.

**Checks.** With the pass: `cargo test -q -p pdfextractor-layout` exit 0, and the corpus report
**15 passed, 1 failed** — only the whole-corpus comparison,
on `irs_f1040`'s order. To read every moved field, the baseline was regenerated with
`CORPUS_BASELINE=update` into a copy, diffed against the saved one, and then restored; the
only fields that moved are the three documents' order scores. The pass was reverted
byte-identical (`git status` clean) and is the measurement; no gate run, because nothing was
kept.

## C107 — the ratchet holds a form's widget count (2026-12-07)

**Why.** C98's census found five cells the gate does not compare: fonts, rotation angle, page
rotation, AcroForm widgets and scans. Page counts got a row at C101. Of the rest, only the
widgets have data on both sides — no font is recorded in either JSON (C98: the reading has no
font at all), rotation has no field in Docling's `Provenance`, page rotation is 0 pages, and
the corpus's scans have no references. It is also the one with a measured gap: `irs_f1040` is
the corpus's only AcroForm, and its **51 checkbox rows** stand against our **66** (C98: 47/51
recall, 39/54 precision).

**What changed.** `diff::Summary` and `diff::Numbers` gained `widgets_ours`/`widgets_theirs`:
the items whose label is Docling's `checkbox_*`, counted from each document whole rather than
from the rows, which are cut to what the panel lists — the same reason the placed pictures are
counted before the cut. `Numbers::worse_than` holds the pair exactly in both directions, under
the page rule's argument: a widget the reading stops publishing is a field gone, one it starts
publishing is a field invented, and a swapped reference is a different comparison to argue
for. A memory with no widget on either side holds none, so the rule starts at the first
regeneration instead of refusing every other document as `0 → …`. The corpus report's
`BASELINE_NOTE` and `test-data/golden/README.md` say what the row holds and why.

**Measured.** Regenerating the baseline moved **only** the widget pair and the note:
`irs_f1040` **66 ours / 51 the reference's**, the other 60 documents 0/0, and no other field
of any document changed (diffed field by field against the previous baseline). The row is not
decorative: with `widgetsOurs` temporarily 65 in the baseline, the report failed naming
*"irs_f1040: form widgets read: 65 → 66 (the reference has 51)"*, and passed again once the
baseline was regenerated.

**Checks.** `pdfextractor-ui` lib **135 passed**, including the new rule's test (both
directions, the reference's count, and the empty-memory guard); the corpus report **16 passed**
on the regenerated baseline and 15 passed/1 failed on the mutation, as intended;
`documentation_test` green after the suite count moved to **1,503**. Nothing in the reading
changed: the only source touched is the ratchet and its tests.

## C108 — the OCR suites at other thread counts: no count beats the cap (2026-12-07)

**Why.** C95 measured `ocr_quality_test` and `page_range_test` cheaper one test at a time —
670.4 s against 1,051.6 and 240.6 against 443.6 — and read it as the harness's four test
threads competing with Tesseract's own. C105 then gave each recognition one thread, and the
same suites fell to 61.9 s and 15.0 s at the default four. That leaves C95's finding untested
under the harness that now exists: does one test thread, or more than four, still win?

**Measured**, `OMP_THREAD_LIMIT=1` throughout, same tree, runs back to back, on four cores at
a load average of 7.5–8 — so the ratios are what is read, not the seconds:

| Suite | 1 thread | 2 threads | 4 (default) | 8 threads |
|---|---:|---:|---:|---:|
| `ocr_quality_test` (5 tests) | 79.1 s | 70.4 s | **64.8 s** | **64.2 s** |
| `page_range_test` (16 tests) | 30.7 s | — | 19.1 s | **16.4 s** |

Every run passed every test; the assertions are the ones the gate runs.

**Refused: no count is worth the gate's shape.** One thread is **22% slower** than four on the
quality suite and **61% slower** on the page-range one — C95's advantage is gone, because the
contention it named is what C105 removed, and serialising now only spends parallelism a
four-core box can use. Eight threads buys **2.7 s** on the page-range suite and nothing outside
noise on the quality one, and taking it would mean running the gate's targets one invocation at
a time with a thread count per target, replacing the one `cargo test --workspace` the harness
documents. The OCR suites are now **~80 s of an ~11-minute gate, not 67% of it**: there is no
thread count left to buy.

**The gate re-run**, over the tree C107 left (`scripts/test.sh --full`): **exit 0, 105 targets,
1,502 passed, 0 failed, 1 ignored, 698 s (11.6 min)** — C105's 664 s plus this machine's load,
with one more test than C105 counted (C107's rule test, the suite now 1,503).

**Checks.** The eight suite runs above (5 and 16 tests passing at every count) and the full
suite above. No source change: the cycle is the measurement.

## C109 — the orientation signal a scan does not carry (2026-12-07)

**Why.** C104 refused a stored-score threshold for the 180° reading (3484 against 5546, a 1.59×
margin from one photo) and named what would make a cut sound: a signal independent of
Tesseract's own reading. C96 had put a page at two detection passes (stored + 180°) plus the
final one, four when the stored reading is weak enough to try the quarter turns. C109 measures
whether the page's own ink can decide the turn before any recognition happens.

**The measures**, both computed on the grey page with no OCR (`/tmp/c109-probe`, a standalone
binary against the cached `image` crate; the source is in that directory):

- **line strength** — the standard deviation of the row-ink profile over its mean: upright text
  makes horizontal lines and a strong profile, a sideways page makes columns and a weak one.
- **aligned edge** — the text lines (rows above a share of the darkest row's ink) are grouped,
  and the share of them whose left edge (and right edge) stands within 2% of the page's own
  extreme is counted. Upright text is left-aligned and right-ragged; turned over, the same page
  is right-aligned and left-ragged.

**Measured**, at 150 dpi for the rendered pages (`pdftoppm`), the four turns scored in memory:

| Page | left/right at 0° | at 180° | strength 0° | strength 90° |
|---|---|---|---:|---:|
| `photos/01_flat.png` (upright) | **1.00**/0.25 | 0.25/**1.00** | 3.78 | 1.63 |
| `photos/07_sideways.jpg` | 0.90/**1.00** | **1.00**/0.90 (at 90°: **1.00**/0.22) | 1.63 | 3.78 |
| `photos/08_upside_down.png` | 0.14/**1.00** | **1.00**/0.14 | 3.63 | 1.58 |
| `invoice_scan.png` | **1.00**/0.17 | 0.17/**1.00** | 2.74 | 1.59 |
| `jbig2_scan.pdf` p1 | **1.00**/0.20 | 0.20/**1.00** | 2.59 | 1.54 |
| `scanned.pdf` p1 | **1.00**/0.33 | 0.33/**1.00** | 2.75 | 1.31 |
| `scanned_rotated.pdf` p1 | **1.00**/0.33 | 0.33/**1.00** | 2.76 | 1.43 |
| `tracemonkey` p1 (justified) | 0.56/0.60 | 0.60/0.56 | 1.28 | 0.55 |
| `tracemonkey` p2 (justified) | 0.76/0.51 | 0.51/0.76 | 1.19 | 0.61 |

**What separates.** On the seven left-aligned pages the aligned edge decides upright from
upside-down by **3.0–7.1×** (the weakest is `scanned`'s 1.00 against 0.33), on two independent
sets — the photographed fixtures and the rendered scans. It **fails where both edges are
justified**: `tracemonkey`'s pages read 0.56/0.60 and 0.76/0.51, margins of 1.1–1.5×, the same
order as C104's refused 1.59×. Line strength separates upright from sideways by only
**1.7–2.3×** (`invoice_scan` 1.59 against 2.74 is the weakest) — not well clear of the refused
margin, so the quarter turns stay Tesseract's.

**What the engine reads today** (`RUST_LOG=debug`): `jbig2_scan` stored **5613** / 180° **687**;
`scanned` **8516** / **697**; `ccitt_scan` both pages **5325** / **786**; and `scanned_rotated`
**no reading at all** — its `/Rotate` is honoured, so the detector never runs, which is the
signal C104 named already in use. The photographed fixtures are C104's: 9421/656, 5546/464,
07_sideways 482/384/9419/801, 08 3484/10513.

**What it would save.** Every scan the detector runs on reads **two detection passes** (stored
and 180°) when the stored score is settled; `scanned_rotated` reads none, because its `/Rotate`
is honoured. On the five pages it does run on whose measure is left-aligned —
`invoice_scan.png`, `jbig2_scan`, `scanned` and `ccitt_scan`'s two — the edge decides the pair
without either pass, so B2 can skip **two passes a page** and use the final reading as its
confirmation. Sideways pages, whose strength margin is not clear, keep all four. That is the
whole prize, and it is small: the gate's OCR suites are ~80 s since C105, and a detection pass
reads a 1000 px sample.

**Limits.** `ccitt_scan`'s raster could not be rendered (`pdftoppm` rejects its stream: two
`syntax error` lines), so its measure is unmeasured — its stored score (5325) has the settled
shape the others have, but that is an inference, not a row in the table. The measured pages are
nine, five of them one photo set; a justified *scan* is in neither set, and the measure is
expected to fail on one, which is why B2 skips a pass only above a 3× edge margin and leaves
everything else to Tesseract.

**Checks.** Read-only: the probe above, `pdftoppm` renders, and the engine's own debug lines;
no source change, no test run beyond the builds the probe needed.

**The cost half, measured (C109b).** The census says what a rotation-independent signal
separates; it does not say what a skipped pass is worth. Read from the engine's own debug
timestamps on a cap-limited run (`--parallel 1`), the two sample passes — stored and 180°,
downscaled to a 1000 px longest side — are **71–72% of a scanned page's wall time**:
`jbig2_scan` 29.0 s in total with its reading at 20.6 s (71%), `scanned` 44.7 s with its
reading at 32.1 s (72%), `ccitt_scan` 90.6 s for two pages with page 1's reading at 29.4 s and
page 2's at 74.2 s — about **15 s per sample pass** against **13–16 s for the final full-page
read**. Recognition time is set by the page's lines, not by its pixels, so a 1000 px sample
costs what the full read costs.

**The decision.** B2 is worth building, in **one form only**. The two-pass skip — both passes
gone, trusting the final read's own orientation — is refused: there is no signal to act on
before the passes run. The one-pass form is admitted: read the final at stored orientation, and
skip the 180° verification only when that reading's aligned-edge share clears the 3× margin
(3.0–7.1× on left-aligned scans; 1.1–1.5× justified and 1.7–2.3× sideways fall back to the
pass). That is **~15 s, a third of a confident scanned page** — ~70 s across the corpus's five
scanned pages, about a minute in the eleven-minute gate. Its price is a failure mode: an
upside-down page whose rows align as well as an upright one would now be missed, which is why
the four rotation tests and a byte-identical corpus are the build's gate. Not started.

## C110 — the last published cell: styled items, held at 0 against 515 (2026-12-07)

**Why.** C98 named five cells the gate does not compare: fonts, rotation angle, page rotation,
AcroForm widgets and scans. Widgets went on the ratchet at C107, page counts at C101. C110 was
to take the next one, and the measurement says which is left.

**Fonts cannot be held at all.** Neither side publishes a font: of the 62 references' 4,430
items the keys are `self_ref`, `parent`, `children`, `content_layer`, `label`, `prov`, `orig`,
`text`, `captions`, `references`, `footnotes`, `data`, `annotations`, `meta`, `level`,
`enumerated`, `marker`, `formatting`, `hyperlink`, `image`, `code_language`, `comments`; the
`prov` keys are `page_no`, `bbox`, `charspan`; the tables' `data` keys are `table_cells`,
`num_rows`, `num_cols`, `orientation`, `grid`; and `meta` is empty. The four files that match
`font` do so inside their prose ("Fun with fonts", "embedded the Ubuntu fo…"), not in a key.
This reading publishes the same key set and also carries none, and the model says so
outright: `convert_doc`'s comment — "the model, which has no field Docling publishes for it".
A ratchet row needs two readings; a font row has none.

**What *is* published is the styling.** Docling's `formatting` block (`bold`, `italic`,
`underline`, `strikethrough`, `script`) is on **515 items in 17 documents**: `drawing` 238,
`FloatingPictures` 115, `calibre_demo` 87, `README` 34, `testPictures` 9, and twelve more with
1–7. Of the flags: **119 bold, 18 italic, 6 underlined, 2 struck through, 4 superscript, 4
subscript**. This reading publishes none — zero `formatting` blocks in every conversion sampled
and in the whole run.

**What changed.** `diff::Summary` and `diff::Numbers` gained `formatted_ours`/`formatted_theirs`:
the items carrying a `formatting` block, counted from each document whole. `Numbers::worse_than`
holds the pair exactly in both directions, like the page and widget rows, with the empty-memory
guard. Today the pair is **0 ours against the reference's 515**, and that is deliberate: a
reading that starts to emit styling is argued for by regenerating the baseline — the same trade
a widget fix is — rather than sliding past unseen.

**Measured.** Regenerating the baseline moved **only** the styled-item pair and the note: 515
total on the reference side, 0 on ours, and no other field of any document changed (diffed field
by field). The row bites: with `drawing`'s reference count temporarily 237, the report failed
naming *"drawing: styled items in the reference: 237 → 238"*, and passed again after the
baseline was regenerated.

**What the row cannot do.** Our side is 0 by construction, so nothing this reading does today
can regress it: the row's live half is the reference's count (an edited reference is refused)
and its future half is the day styling is read. That is the honest limit of closing a blind
spot whose cell this reading has never filled — the same reason fonts are refused rather than
held at 0 for no reference at all.

**Checks.** `pdfextractor-ui` lib **136 passed**, including the new rule's test (both
directions, the reference's count, the empty-memory guard); the corpus report **16 passed** on
the regenerated baseline and 15 passed/1 failed on the mutation; `compare_mode_test` 18,
`documentation_test` after the suite count moved to **1,504**, `cargo fmt --all --check` and
clippy on the touched crates clean.



## C117 — the form's 27 surplus and 4 missing checkbox rows (2026-12-07, read-only)

**Why.** C107 put the form's widget count on the ratchet: 66 ours against the reference's 51.
The row holds the pair but cannot say why they differ, and C98's "15 extra, 4 missing" was never
itemised. This census pairs every row of the comparison (`compare_documents`, our `irs_f1040`
reading against its reference) and classifies each non-agreed item.

**Measured.** 66 ours, 51 theirs, **39 agree by label** (precision 39/54 answered, recall 47/51,
as the panel prints). The surplus is **27 items, not 15**: 15 stand on rows where the reference
answers with *text* rather than a checkbox and **12 on rows with nothing at all on the reference's
side** — C98's 15 counts only the answered ones. The reference's 51 all sit on page 1 (its page 2
publishes 550 text items and no checkbox); ours split **49 on page 1, 17 on page 2**.

Per page the rows read: page 1 — 37 agreed, 1 answered by text, 11 alone, 3 of the reference's
unanswered; page 2 — 2 "agreed" (only through the alignment pairing them with page-1 boxes by
words), 14 answered by text, 1 alone, 1 of the reference's unanswered.

**Where the 27 surplus items come from.**

- **17 — page 2, where the reference types no checkbox at all.** The PDF carries 20 widgets
  there (73 in all: 53 on page 1); the reference reads their captions as `text`. 14 are answered
  by text (`b Spouse itemizes…`, `Is blind`, `8814 2`, `c Type: Checking`, `Yes. Complete below.
  No`, …), 1 stands alone (`Spouse:`), and 2 count as agreed only because the row alignment
  matched our page-2 caption to a page-1 box by its words.
- **6 — page 1, alone.** `Combat zone` (the reference merges it into `Filed pursuant to section
  301.9100-2 Combat zone`, one item for two boxes), `than half of 2025 (b)` (a fragment of `(5)`'s
  line), and the radio captions `You`, `You Spouse`, `Single`, `Yes`.
- **5 — page 1, alone: duplicate captions on the dependent table.** `student Full-time Permanently
  and totally disabled` three times and `disabled and totally Permanently Full-time student`
  twice — one line's words emitted for every box in the row, in two rotations of the same phrase.
- **1 — page 1, answered by text.** `dI f you are married filing separately…`, where the
  reference has a `list_item` and a `text` item.
- **4 missing.** `Check here if your main home…`, `(5) Check if lived with you more than half of
  2025`, `(6) Check if` (page 1) and `Single` (which this reading places on page 2) — C24's boxes,
  each already refused three ways.

**Verdict — what a fix could and could not be.** Nothing reaches 51. 17 of the surplus would have
to be *withheld*: the page-2 fields the reference does not type. That is reading less of the form,
and no ratchet row can call it an improvement. The page-1 merges and fragments are the reference's
own itemisation, not defects to copy. **Five items are a defect on our side only** — the duplicate
captions — and a fix for them is keepable in principle: only `irs_f1040` has widgets, so the blast
radius is that one document. It is a measured build, not a census: it changes the held count
(66 → 61) and moves the rows those captions sit on, so the baseline is regenerated deliberately
and every other field on the document has to hold. Priced as **C118; not started.**

**Checks.** Read-only: one conversion (`--ocr never`), one `--compare` run, and a throwaway
example over `compare_documents` (deleted after the census; no source file left behind).
## C118 — the form's duplicate captions: two builds, both refused (2026-12-07)

**Why.** C117 found the one defect on our side among the form's 27 surplus checkbox rows: five
duplicate captions on the dependent table (`student Full-time Permanently and totally disabled`
three times, `disabled and totally Permanently Full-time student` twice). The table sets eight
boxes 50 pt apart under phrases 90 pt wide, so the corridor between two boxes offers both
phrases to each of them.

**Attempt 1 — nearest owner.** A run belongs to the box standing nearest it. `irs_f1040`:
widgets **66 → 57** (nine boxes left wordless and dropped), `checkbox_unselected` recall
**47 → 38** of 51, precision 39/54 → 38/51, character agreement 99.9 → **99.4%**, reading order
96.832 → **94.586%**, reference-only rows 23 → 27. Refused; reverted.

**Attempt 2 — nearest owner, with the line walk as a fallback** so no box is left wordless. The
widget count holds at **66** and precision rises **39/54 → 44/59**, but recall falls 47 → **46**
of 51, character agreement 99.9 → **99.4%**, reading order 96.832 → **95.109%** over 112 pairs,
and the form's placed items fall **359 → 346** in 28 rows. The compare mode refused the document
(*below the floor*).

**Why the defect cannot be fixed alone.** The five duplicates are our row's *shape*: one item
holding the line's phrase per box is what keeps 359 items in 29 rows aligned with the reference's
51 checkbox items and 462 text items. Giving each box its own phrase is more precise per item
(44/59 against 39/54) and reads worse per document — agreement, order and placed items all fall —
and this round keeps documents, not items. Left as recorded; the ratchet still holds 66 / 51.

**Checks.** Two release builds, one conversion and one compare run each; the tree was reverted
byte-identical (`git status` clean) and the restored reading compares *at or above the whole
ratchet* (66 widgets, 47/51, 99.9%, order 96.8%); the throwaway example is deleted. No source
change kept.
## C111 — the published-but-unheld fields: one holdable pair (2026-12-07, read-only)

**Why.** C110's key census said the references carry fields the ratchet never sees. This cycle
counts, per side and per document, which of those fields actually carry *values* — a key present
but empty is not a reading to hold.

**Method.** All 62 committed references converted beside them: our reading into `/tmp/c111-out`
(`--ocr never`, 62/62 converted, no input missing), then every item of each `texts` array read for
each field. Read-only.

**Measured over the corpus (62 documents):** ours 2,328 items, the reference's 4,241.

| field | ours (items / docs) | reference (items / docs) | holdable? |
|---|---|---|---|
| `content_layer` | 2,328 / 53 — body 2,218, furniture **95**, notes 15 | 4,241 / 54 — body 4,131, furniture **104**, notes 6 | **yes, both sides** |
| `hyperlink` | 19 / 7 | 33 / 9 | **yes, both sides** |
| `captions` | 0 | 3 / 1 | no — one side only |
| `code_language` | 0 | 88 / 3 | no — one side only |
| `annotations`, `references`, `footnotes`, `image`, `meta` | no values | no values | nothing to compare |

**The furniture split, document by document** (ours → theirs), the 17 documents with any on
either side: `FloatingPictures` 8 → 8, `arxiv_attention` 15 → 16, `basicapi` 3 → 3,
`math_batchnorm` 12 → 11, `math_gan` 10 → 10, `math_layernorm` 14 → 14, `math_seq2seq` 31 → 31,
`calibre_demo` 0 → 2, `irs_f1040` 1 → 5, `floatingtbl_with_formula` 1 → 0, `headerPic` 0 → 1,
`late_header` 0 → 1, `late_merged_header` 0 → 1, `notes_odt` 0 → 1; the remaining four documents
have none on either side.

**The pair C112 holds: `content_layer`'s furniture count, per document.** Both readings publish
it on every item, the two already nearly agree (95 against 104, exact on nine of the seventeen
documents), and it is the one field whose value tracks a real reading decision — which lines are
the page's furniture rather than its body — so a change that starts calling body text furniture,
or stops finding a header, moves a number that is a comparison and not a placeholder. It is
carried in the ratchet exactly like the page count: `furniture_ours` / `furniture_theirs`, held in
both directions, with a memory that has no furniture on either side holding none.
`hyperlink` (19 against 33) is a sound second pair if a later cycle wants it; it is not built
first because its population is a quarter of the furniture's and a link regression is visible in
the items' text as well.

**Checks.** Read-only: 62 conversions, one census script, no source change.

## C112 — the ratchet holds the page's furniture (2026-12-07)

**Why.** C111 found exactly one published cell with values on both sides: `content_layer`,
whose `furniture` value marks the items that belong to the page rather than to its text —
95 of ours against the reference's 104. Nothing in the ratchet saw either count.

**What changed.** `diff::Summary` and `diff::Numbers` carry `furniture_ours` /
`furniture_theirs`; `furniture()` counts the items of each `texts` array whose
`content_layer` is `furniture`; `worse_than` holds the pair **exactly in both directions** on
the page rule's argument (a header that stops being furniture has moved into the body, a body
line that starts being furniture has been claimed for the page, and a swapped reference is a
different comparison), with the empty-memory guard so a document with none on either side
holds nothing. A unit test pins both directions and the reference's own count;
`BASELINE_NOTE`, `test-data/golden/README.md` and the plan state the rule.

**Measured.** Baseline regenerated: **95 ours / 104 reference**, and the diff of the file adds
only `furnitureOurs`/`furnitureTheirs` — no other value moved. Per document: exact on nine of
the seventeen that have any (`FloatingPictures` 8/8, `basicapi` 3/3, `math_gan` 10/10,
`math_layernorm` 14/14, `math_seq2seq` 31/31, and four with none either side);
`arxiv_attention` 15/16, `math_batchnorm` 12/11, `calibre_demo` 0/2, `irs_f1040` 1/5,
`floatingtbl_with_formula` 1/0, `headerPic`, `late_header`, `late_merged_header`, `notes_odt`
0/1 each.

**The mutation.** With `irs_f1040`'s remembered count edited to 2 the report refuses by name —
`irs_f1040: furniture read: 2 → 1 (the reference has 5)` — and passes again after regeneration.

**The honest limit.** The pair records a gap where it exists: five documents read no furniture
here and one to five items there, and `floatingtbl_with_formula` the other way. The row does
not close those gaps; it makes any change to them — including a fix — a deliberate baseline
regeneration with the per-document diff as its argument.

**Checks.** `pdfextractor-ui` lib **137** passed (the new test among them); `corpus_report_test`
**16** (green after regeneration, and the 30-second report run twice more for the mutation and
its restore); `compare_mode_test` **18**; `documentation_test` **4** after the suite count moved
1,504 → **1,505**; `cargo fmt --all --check` clean; clippy on the touched crates clean.
## C113 — A3's denominator, corpus-wide (2026-12-07, read-only)

**Rule.** C89b's corridor, re-run from its own surviving script (`/tmp/c89_census2.py`): a
2 pt grid over the page's words, a column is corridor where less than 55% of the text band's
height is covered, ≥ 12 pt wide, pages with 8+ words. Items are the `texts` of each reading
(ours from the C111 conversions in `/tmp/c111-out`, the references committed); an item crosses
when its x-range overlaps the corridor. A *splice* is a crossing item of ours whose normalised
text contains two or more reference lane blocks' texts — the shape a reorder may not split.

**The pages and the crossings** (27 pages carry a corridor; C89b's 25 plus `basicapi`'s two,
which have fewer than four blocks a side):

| document | pages | ours crossing | of ours on them | the reference crossing | of the reference's |
|---|---|---|---|---|---|
| `arxiv_attention` | 2 | 7 | 25 | 72 | 81 |
| `basicapi` | 2 | 6 | 6 | 5 | 5 |
| `irs_f1040` | 1 | 24 | 62 | 25 | 552 |
| `math_batchnorm` | 3 | 15 | 31 | 6 | 27 |
| `math_gan` | 1 | 0 | 15 | 0 | 15 |
| `math_layernorm` | 3 | 27 | 48 | 13 | 37 |
| `math_seq2seq` | 3 | 40 | 55 | 12 | 158 |
| `tracemonkey` | 12 | 165 | 271 | 10 | 416 |
| **all** | **27** | **284** | **513** | **143** | **1,291** |

**`tracemonkey`'s 200/319 does not re-derive, and the reason is the build.** C106 measured it
on C90c, whose itemisation was finer and was reverted byte-identical (C99: no branch, stash or
blob holds it). Today the same twelve corridor pages hold **271** of our items, **165 of them
crossing (60.9%)** — the *share* C106 reported (62.7%) reproduces, the absolute cannot, because
the item count it was a share of was that build's.

**The splices — the denominator A3 actually needs** (crossing items holding two or more
reference lane blocks):

| document | our crossing items | holding 2+ lane blocks | lane blocks held |
|---|---|---|---|
| `tracemonkey` | 165 | **49** | 269 |
| `math_seq2seq` | 37 | **23** | 416 |
| `irs_f1040` | 21 | **16** | 114 |
| `math_layernorm` | 26 | 1 | 2 |
| `arxiv_attention`, `basicapi`, `math_batchnorm`, `math_gan` | 34 | 0 | 0 |
| **all** | **277** | **89** | **801** |

`math_seq2seq`'s 416 is inflated by containment on short lane blocks (a "the" inside a
paragraph), so the item count matters more than the block count there; `arxiv_attention` shows
the other edge of the rule — the reference itself crosses the corridor on 72 of its 81 items,
so crossing alone is not the loss. What the loss is: **89 items of ours holding two or more of
the reference's lane blocks**, 49 of them `tracemonkey`'s.

**A3's admission test, restated corpus-wide.** No design passes unless it **lowers the 89
splices** while raising neither `rows`, `differs` nor `only-ours` on any document; on
`tracemonkey` alone it must still hold **449 rows / 144 differs / 97 only-ours / 52 form
items**, and today also its **165 of 271** crossing share. C90c and C91 failed exactly here
(rows 449 → 600 and 452; `math_seq2seq` and `irs_f1040` worse), so the restated test is the
same refusal with its scope measured.

**Checks.** Read-only: `pdftotext -bbox` over the corpus's PDFs, the C111 conversions, C89b's
own corridor script. No source change, no test run.
## C114 — the gate re-censused at the cap (2026-12-07, read-only)

**Why.** C95's per-target census is from before C105's cap, and C108 only measured two suites.
The gate is now the round's slowest single check (about eleven minutes), and no cycle since has
said where the minutes sit.

**The run.** `scripts/test.sh --full`, **exit 0 — 105 targets, 1,504 passed, 1 ignored, 0
failed**, **666 s wall** and **658.5 s summed over the targets** (the rest is linking and the
harness's own start-up). This is also the first gate over the furniture row (`0a4860c`).

| target | tests | seconds |
|---|---|---|
| `tests/cli_test.rs` | 155 | **147.2** |
| `tests/docling_golden_test.rs` | 44 | **63.1** |
| `tests/ocr_quality_test.rs` | 5 | **61.8** |
| `tests/real_corpus_test.rs` | 6 | 48.1 |
| `tests/ui_process_test.rs` | 16 | 40.4 |
| `tests/determinism_test.rs` | 1 | 32.2 |
| `tests/corpus_report_test.rs` | 16 | 29.3 |
| `tests/picture_fixed_point_test.rs` | 5 | 26.5 |
| `tests/ocr_integration.rs` | 5 | 22.4 |
| `tests/limits_matrix_test.rs` | 3 | 21.7 |
| `tests/md_golden_test.rs` | 17 | 16.1 |
| `tests/crypt_fuzz_test.rs` | 1 | 15.5 |
| `tests/compare_test.rs` | 5 | 15.4 |
| `tests/page_range_test.rs` | 16 | 15.3 |
| `tests/real_world_test.rs` | 12 | 14.1 |
| `tests/formats_golden_test.rs` | 11 | 12.7 |
| `tests/fixture_test.rs` | 16 | 10.7 |
| `tests/documentation_test.rs` | 4 | 8.7 |
| `ui` lib unittests | 137 | 7.1 |
| `tests/compare_mode_test.rs` | 18 | 5.4 |
| the other 85 targets | — | 44.7 in all (max 4.7) |

**What the cap changed.** C95's census had `ocr_quality_test` at 1,051 s and `page_range_test`
at 444 s; at one thread per recognition they are **61.8 s** and **15.3 s**. The hot spots now
are not OCR: **`cli_test` at 147 s** (155 runs of the child binary), the Docling oracle at 63 s
and the OCR suites at 62 s between them.

**The priced candidate: the debug binary the end-to-end tests spawn.** Every `cli_test` case
runs `target/debug/pdfextractor-cli` as a child, and a debug conversion is **6.1× slower** than
the release one on the same document — `tracemonkey` **1.87 s** debug against **0.31 s**
release, `irs_f1040` 0.40–0.56 s debug. That is the shape of `cli_test`'s 147 s: 155 child runs
at 0.95 s apiece, mostly conversion. The lever is a dev-profile `opt-level` for the conversion
crates (or pointing the end-to-end tests at the release binary); its price is measured — an
incremental debug rebuild of pipeline plus CLI is **9.7 s** on this machine, and a cold one is
a minute or so — against a plausible 60–90 s off the gate. Priced here, not built: the next
cost cycle takes it.

**Checks.** Read-only: the gate itself (green), plus the debug/release conversion timings and
one incremental rebuild. No source change.
## C119 — C109 re-measured across the scan set: B2 refused (2026-12-07, read-only)

**Why.** C109 admitted B2 narrowly on a probe of the scans it had. This re-runs the census over
the whole set the record names — the four scan PDFs, the photograph, the four orientation
fixtures and C104's flipped copies — measures the detector page by page, and applies the bar
the owner set: **refuse B2 unless the rotation-independent margin is well clear of C104's
1.59×**.

**The detector's cost, page by page** (`RUST_LOG=debug`, `--parallel 1`, the readings timestamp
against process start):

| document | total | detection (both passes) | final read |
|---|---|---|---|
| `ccitt_scan` p1 | — | **26.7 s** | ≈ 15 s |
| `ccitt_scan` p2 | 83.7 s both pages | ≈ 26.7 s (42.2 s from p1's reading to p2's, less p1's final) | 14.8 s |
| `jbig2_scan` | 26.6 s | **19.2 s** | 7.4 s |
| `scanned` | 48.2 s | **32.1 s** | 16.1 s |
| `photos/05_photo.jpg` | 59.7 s | **36.9 s** | 22.8 s |
| `scanned_rotated` | 18.1 s | **0** — its `/Rotate` is honoured | 18.1 s |

Detection is 62–72% of a scanned page, so one skipped pass is **9.6–18.5 s** a page. The prize
is real but small: five pages in a 61-document corpus.

**The rotation-independent measure** (C109's probe, `aligned_edges`: the share of text lines
whose left, and whose right, edge stands within 2% of the page's own edge; every fixture at
0°/90°/180°/270°):

| document | upright (left / right) | turned 180° (left / right) |
|---|---|---|
| `ccitt_scan` p1, p2 | 1.00 / 1.00 | 1.00 / 1.00 — **no signal at all** (the raster decodes to a flat page, strength 0.04) |
| `jbig2_scan` | **1.00** / 0.20 | 0.20 / **1.00** |
| `scanned` | **1.00** / 0.33 | 0.33 / **1.00** |
| `scanned_rotated` | **1.00** / 0.33 | 0.33 / **1.00** |
| `05_photo.jpg` | **0.67** / 0.22 | 0.22 / **0.67** |
| `01_flat.png` | **1.00** / 0.25 | 0.25 / **1.00** |
| `06_rotated.jpg` (correct turn 90°) | 1.00 / 0.22 | 0.22 / 1.00 |
| `07_sideways.jpg` (correct turn 90°) | 1.00 / 0.22 | 0.22 / 1.00 |
| `08_upside_down.png` | **1.00** / 0.14 at 180° | 0.14 / 1.00 at 0° |
| `/tmp/c104-flip-flat.png` | 1.00 / 0.25 | 0.25 / 1.00 |
| `/tmp/c104-flip-invoice.png` | 1.00 / 0.17 | 0.17 / 1.00 |

**Verdict: refuse B2.** Three facts, in order of weight:

1. **The measure does not identify the page's top — it identifies the flush edge.** Every
   turned copy has its *opposite* edge at 1.00, so the symmetric reading of the signal (an edge
   is flush) separates 0° from 180° by **1.0×**: nothing. Only the *left* edge discriminates,
   and only on the assumption that the document is left-aligned — which is the assumption the
   rule would need to be valid. A right-aligned or centred page (in no fixture here) upright
   scores left 0.17–0.33, right 1.00: exactly a left-aligned page flipped, so the rule would
   turn it upside down, silently. The corpus cannot falsify this because every scan in it is
   left-aligned.
2. **The margin is not well clear of 1.59×.** The weakest real case is the photograph at
   **3.0×** (0.67 against 0.22) and `scanned` the same; C109's justified measurement was
   **1.1–1.5×**, below the bar. The two strongest cases (7.1× `08_upside_down`, 5.9× the
   invoice flip) are the fixtures built to be easy.
3. **One page has no signal at all:** `ccitt_scan` renders flat (strength 0.04, both edges
   1.00 at every turn), and the engine still reads it — so a rule built on the render would
   fall back to the score on that page anyway, which is C104's 1.59× signal.

**What the refusal costs.** A skipped pass is 9.6–18.5 s on each of the corpus's five scanned
pages — about 70 s a corpus run, a minute of the gate — bought with a failure mode that reads a
whole page upside down. Not ours to accept silently.

**Checks.** Read-only: `pdftoppm -r 150` renders, the surviving C109 probe
(`/tmp/c109-probe`, release), five `--ocr auto` runs at `--parallel 1` with `RUST_LOG=debug`.
No source change, no test run.
## C120 — C112 reviewed: one walk for the three counts, one rule for the four holds (2026-12-07)

**Why.** C112 added the furniture pair by copying the widget pair twice: a third identical
traversal of `texts`, and a fourth identical pair of `worse_than` clauses. Read with fresh eyes
against three questions — is the counting the simplest form, is the exact-hold rule, and do the
new rows duplicate what the page and widget rows already do.

**The counting.** `widgets`, `formatted` and `furniture` were three copies of the same nine-line
walk, differing only in the predicate — and each copy handled `texts` absent on its own. They now
keep only their predicate under one walk:

| count | keeps |
|---|---|
| `widgets` | `label` starts with `checkbox` |
| `formatted` | `formatting` present and not null |
| `furniture` | `content_layer` is `furniture` |

`pages` is a different one-liner (the length of the `pages` map) and stays as it was.

**The rule.** Pages, widgets, styled items and furniture each spelled out the same ten lines:
hold ours both ways inside a zero-memory gate, and hold the reference's own count. That is now one
`hold` closure called four times, with the bytes of every message unchanged —
`furniture read: 95 → 96 (the reference has 104)`, `styled items in the reference: 515 → 514` —
which is why the baseline did not move.

**The tests.** C112's test was necessary: it pins the refusal wording, the argument order and the
zero-memory rule, and the four rule tests together are what keeps `hold` honest. It was not
sufficient: **nothing exercised the counters themselves.** A `furniture` that counted `body`, or a
`widgets` that kept every label, would have left all four rule tests passing and only the corpus
baseline (`95/104`) to catch it — a slow, whole-corpus palingenesis for a one-key mistake. One test
now builds six items (a header, body text, a page number, a background watermark, a checkbox, a
styled run) and reads the three pairs off `compare_documents`: **2/0 furniture, 1/0 widgets, 1/0
styled**, with the watermark counted as neither furniture nor body.

**Two limits recorded, not changed.**

1. The zero-memory gate is kept as the page rule has it, so a document whose memory is `0/0` that
   starts emitting furniture reads `0 → n` without a refusal. That exists so a memory written
   before the row did not refuse its whole corpus; after C112's regeneration a `0/0` entry means
   genuinely nothing, so on that one input the furniture row is looser than its own argument. It is
   the same shape as pages, widgets and styling, and changing one of the four alone would be the
   inconsistency.
2. `BASELINE_NOTE` now enumerates four "a … count that moves either way" clauses where one would
   read better. The note is written into `compare-baseline.json`, so rewording it means
   regenerating the baseline for a wording change; left alone deliberately.

**Checks.** `cargo fmt --all --check` clean. `pdfextractor-ui` **138** tests (137 + the counter
test), `compare_mode_test` **18**, `cargo test --workspace --list` **1,506** (was 1,505).
`test-data/golden/compare-baseline.json` **byte-identical** — the refactor changed no reading.
The full workspace suite was not re-run; only the crates this touched.
## C116 — the legacy bridge re-taken: 13.12 s of a 17.19 s corpus, accepted (2026-12-07)

**Why.** C3's last cycle, and the only number round 4 had never re-taken on the current tree:
C93 left the bridge at 74% of the corpus and C94 bought the one-run case, but the per-document
sweep did not move, so the price of a `.doc` had not been measured since C120's changes.

**The current tree** (release binary, `--ocr never`, one run per document, medians of three):

| measurement | seconds |
|---|---:|
| `equation.doc` | 3.16 |
| `FloatingPictures.doc` | 3.89 |
| `testPictures.doc` | 3.39 |
| `two_images.doc` | 3.27 |
| **four legacy documents, one invocation** (median of 3: 4.28 / 4.45 / 4.46) | **4.45** |
| **corpus, one run per document** (62 documents, summed / wall) | **17.19 / 18.65** |
| of which the four legacy documents | **13.12 — 76.3%** |

So the tree has not drifted: C93 measured 18.73 s total and 13.92 s of it bridge, C94's one-run
case 4.20 s. What has not changed is the per-document floor — **two conversions cannot share a
start-up**, and 3.0–3.6 s of each 3.2–3.9 s is LibreOffice arriving.

**Two builds measured, both refused.**

| candidate | measurement | verdict |
|---|---|---|
| server-start flags (`--invisible --nodefault --nolockcheck --nologo --nofirststartwizard`) | 3.68 s fresh against **3.68 s** with them (median of 3, `FloatingPictures`) | **0.00 s** — no flag buys anything on a headless start |
| one profile reused by later conversions | 3.83 s fresh against **3.23 s warm**, five interleaved pairs — **0.60 s a conversion, 15.7%** | refused: see below |

The profile is the only real saving, and it cannot be taken safely. **Two conversions at once on
one profile lose one of them:** the second process exited 1 and its output directory was empty —
exactly the lock the per-conversion profile exists to avoid (`UserInstallation` is fresh because a
locked profile makes `--headless` exit without converting). The CLI offers `--parallel` up to 1000
and the gate runs four harness threads, so a shared profile would silently drop legacy documents.
Copying the 556 KiB warm profile per process would avoid the lock, but it needs a persistent,
LibreOffice-version-keyed template directory that a run writes and never removes — against the
design's rule that a run leaves nothing behind — for 2.4 s of a 30 s corpus report.

**Two facts that had to be measured before the refusal was honest.**

1. LibreOffice's `.docx` is **not reproducible run to run**: two fresh conversions of
   `FloatingPictures` differ in the OLE object's `ObjectID` (`_2098896507` against `_539404983`)
   and in the embedded workbook. Byte-identity in this project has always meant *our* output, and
   C93/C94's `diff -r` was over that.
2. A warm profile's conversion **reads identically through our reader**: `FloatingPictures` and
   `equation` converted with a reused profile parse to the same document as the bridge's own
   output (name and origin aside). So the refusal rests on the lock, not on a suspected change of
   reading — a distinction worth recording, because it is what a later cycle would have to undo.

**The accept.** The bridge costs **13.12 s of the 17.19 s corpus and 4.45 s a run**, and the only
saving left is a persistent profile cache (2.4 s of a corpus report) or a cross-process conversion
cache: the latter would remove the whole 13.12 s from every run after the first, and it is a
different kind of change — a document's converted text left at rest in a directory the user did
not ask for, keyed by content and LibreOffice version. That is the owner's decision, not a cost
tweak, and it is not built here. Recorded as the accept C3 allows, with 76.3% of the corpus.

**Checks.** Read-only plus one release build (`cargo build --release -p pdfextractor-cli`, 1 m 34 s):
twelve per-document runs, three per-run runs, the 62-document sweep, twelve raw `soffice`
conversions for the flag and profile probes, two concurrent conversions on one profile, and two
reader comparisons. No source change, no test run. Load 6.5 during the measurements.
## C121 — the label rows held: 206 per-label counts over 61 documents (2026-12-07)

**Why.** C97 measured the built-in `.doc` reader answering **0 of `FloatingPictures`' 16 list
items and 0 of its 3 headings**, and C117 found 15 of our surplus boxes answered by the
reference's *text* — both visible only in the label table, which no ratchet held. A caption
answered as body text keeps its row, the one-sided counts and the agreement exactly where they
were, the row already being one that differs, so the reading could lose a label's recall with
every held number standing still. The owner asked for the per-label answered and agreed counts
to be held, with the corpus report as the gate.

**What is held.** Per label, the reference's pair: **answered** (items carrying the label standing
on a row this reading answered at all) and **agreed** (answered with the same label). A fall in
either is a refused document, named in the label table's own words:

```
list_item recall: answered 16 → 15 of the reference's 16
caption recall: agreed 2 → 1 of the reference's 3
```

A label that disappears from the reading falls to nothing and is named twice (both counts); a
count that rises is a reading that answered more, and passes; a label the memory does not know
holds nothing. The pair lives in [`diff::Numbers`] beside the page, widget, styled and furniture
counts, so the window, the command line's gate and this test hold a document through the same
rule.

**Why only the reference's pair.** Our side's counts move with itemisation: `ours_agreed` counts
our blocks on a row, so splitting one caption into two moves it without losing anything to read
(C90c and C118 are that territory), and `ours_answered` is precision's denominator, where a fall
is an improvement in precision. Recall is the reference's pair, and recall is what C97 lost.

**The baseline.** 61 documents, **206 label rows**, 2,038 lines added; the only lines removed are
the note — which now names the rule — and the `furnitureTheirs` lines whose comma moved. A
scripted comparison of every previously held field against `HEAD`'s file: **none moved.**

**The gate proved it refuses.** With `irs_f1040`'s `list_item` agreed edited to 12:

```
irs_f1040: list_item recall: agreed 12 → 0 of the reference's 34
test result: FAILED. 15 passed; 1 failed
```

restored byte-identical from `/tmp` afterwards, and the restored file is green (16 passed).

**What it freezes today, as real gaps now written down:** `irs_f1040` `list_item` answered 34/34
but agreed **0/34**, and its `page_footer` 5/5 answered, **0/5** agreed; `tracemonkey`'s `caption`
4/12 answered, **1/12** agreed and its `list_item` 8/39; `FloatingPictures`' `section_header`
**1/3** agreed. Those are the next readings to take, and they can no longer drift silently.

**Checks.** `cargo fmt --all --check` clean; `pdfextractor-ui` **139** (138 + the label test);
corpus report **16 passed** after the regeneration; `compare_mode_test` **18**; `documentation_test`
**4** (after `plan.md`'s suite count moved to 1,507); `cargo clippy --workspace --all-targets --
-D warnings` clean.
## C122 — the debug binary optimized: the gate at 619 s, and 47 s of it is not where C114 said (2026-12-07)

**Why.** C114's priced candidate: every `cli_test` case spawns `target/debug/pdfextractor-cli`,
a debug conversion is 6.1× the release one (`tracemonkey` 1.87 s against 0.31 s), and `cli_test`
was the gate's largest target at **147.2 s**. The build: an `opt-level` for the conversion crates
in the dev profile only.

**The change.** Four `[profile.dev.package.*]` tables in the root `Cargo.toml` — `core`,
`pdf-parser`, `layout`, `pipeline` — each `opt-level = 3`. Nothing else changes: the release
profile, the test crates' own compilation and every dependency outside those four stay as they
were.

**It works on the document it was priced on.** The debug binary on `tracemonkey`, three runs
each: **2.99 s → 0.56 s** (5.3×; release is 0.31 s). On a one-page document it is unchanged
(0.03–0.04 s), so process start-up was never the cost and the lever is exactly the conversion.

**The price.** An incremental debug rebuild after the profile changes: **3 m 10 s** (the four
crates plus every dependent, the 357 MB binary included); warming every test binary with
`cargo test --workspace --locked --no-run`: **3 m 33 s**. C114's 9.7 s was an incremental rebuild
of one crate without the new profile, so it under-priced this by a little more than 3 minutes,
once.

**The gate.** `scripts/test.sh --full`, `DOCLING_PY` set: **exit 0 — 105 targets, 1,506 passed,
1 ignored, 0 failed**, **619.04 s wall** and **609.0 s summed over the targets**. C114's run was
**666 s / 658.5 s**. So the gate is **47 s faster (−7.1%)**.

| target | tests | now | C114 | change |
|---|---:|---:|---:|---:|
| `tests/cli_test.rs` | 155 | **144.5** | 147.2 | **−2.7** |
| `tests/ocr_quality_test.rs` | 5 | 63.6 | 61.8 | +1.8 |
| `tests/docling_golden_test.rs` | 44 | **50.7** | 63.1 | **−12.4** |
| `tests/ui_process_test.rs` | 16 | 41.0 | 40.4 | +0.6 |
| `tests/documentation_test.rs` | 4 | **33.0** | 8.7 | **+24.3** |
| `tests/corpus_report_test.rs` | 16 | 27.3 | 29.3 | −2.0 |
| `tests/picture_fixed_point_test.rs` | 5 | 25.8 | 26.5 | −0.7 |
| `tests/real_corpus_test.rs` | 6 | **24.9** | 48.1 | **−23.2** |
| `tests/ocr_integration.rs` | 5 | 22.2 | 22.4 | −0.2 |
| `tests/determinism_test.rs` | 1 | **20.6** | 32.2 | **−11.6** |
| `tests/limits_matrix_test.rs` | 3 | 20.1 | 21.7 | −1.6 |
| `tests/md_golden_test.rs` | 17 | 15.8 | 16.1 | −0.3 |
| `tests/page_range_test.rs` | 16 | 14.8 | 15.3 | −0.5 |
| `ui` lib unittests | 139 | 7.0 | 7.1 | — |
| the other 64 targets | — | 52.8 in all | 44.7 | +8.1 in all |

**The candidate's premise did not hold.** `cli_test` — the target the lever was priced on — is
**flat at 144.5 s**, 2.7 s better than C114's 147.2. Its 155 cases average 0.93 s, and a
one-page conversion is 0.03 s either way, so its time is not the debug conversion of a large
document: it is the `.doc` bridge, the OCR cases and the fixture work, which the profile does not
touch. What did fall is where the binary converts *big* documents in bulk: `real_corpus_test`
48.1 → 24.9, `determinism_test` 32.2 → 20.6, `docling_golden_test` 63.1 → 50.7 — 47 s between
them, which is the whole of the gate's gain.

**One target grew, and it is the arithmetic.** `documentation_test` **8.7 → 33.0 s**. Its four
tests each shell out to `cargo test <args> -- --list` (they hold the documentation's test counts
against the real list), so they take the target directory's lock from inside a test binary. Alone
the suite takes **8.4 s** on this tree; inside the gate it takes 33 s. The profile change is what
the nested invocations now have to look at: their `--list` builds carry the same dev profile, and
the first of the four pays for whatever the outer run has not written yet.

**Caveats on the comparison.** C114's 666 s was measured before C120's ratchet review and C121's
label rows, so this is not a controlled A/B of the profile alone: the tree also grew one test and
206 held label rows in the corpus report. The machine's load was 8–12 during this run, which
C114 did not record. A same-tree A/B — revert the four tables, rebuild, re-run — would attribute
the 47 s exactly, and is the honest next step if the delta is to be banked as this change's.

**Checks.** `cargo fmt --all --check` clean; `cargo build -p pdfextractor-cli` (the price above);
the gate itself, exit 0. No test suite was run besides the gate.

## C115 — a page that stands flush on one edge does not read its half turn (2026-12-07)

**Why.** C109 priced the detector at 62–72% of a scanned page, and the half turn (180°) is the
most expensive of the four readings it takes — on `invoice_scan` and `scanned.pdf` it was a large
share of the OCR pass. Most documents are left-flush: their ink starts at the left margin and
stops short of the right one. If the stored page is flush on its left, a page read *upside down*
would have to be flush on its right, so the half turn cannot win and need not be read.

**The build.** Before the four readings, the decoded page is sampled once at a seventh of its
size and its ink measured. Two numbers are taken: the page's **left edge** — the distance the
ink stands from the leftmost column of ink on the page, over that span — and its **right edge**
the same way from the right. A page counts as flush on the left when its left edge is at least
`DETECT_EDGE_LEFT` (0.5) times its right edge, with a margin of `DETECT_EDGE_MARGIN` (2.0) over
it, and it carries at least `INK` lines of ink: then the `Clockwise180` candidate is dropped and
the reading decides among the three turns that remain. A page that does not clear the rule reads
all four turns exactly as before. The measure is the page's own leftmost and rightmost line, not
the page edge — C115's first attempt measured Tesseract's trimmed line boxes and **never fired**
on any fixture, which is what forced the port to page ink.

**What the rule decides** (`RUST_LOG=debug`, edges left/right, then the reading):

| fixture | edges | turn 180 | readings |
|---|---|---|---|
| `photos/01_flat.png` | 1.00 / 0.25 | **not read** | `AsStored` 9421 |
| `invoice_scan.png` | 1.00 / 0.17 | **not read** | `AsStored` 5546 |
| `scanned.pdf` | 1.00 / 0.33 | **not read** | `AsStored` 8516 |
| `photos/08_upside_down.png` | 0.14 / 1.00 | read | `AsStored` 3484, `Clockwise180` 10513 → **180** |

The upside-down page is the control: it is flush on its right, does not clear the rule, and still
finds its turn. `07_sideways.jpg` is read quarterly as before.

**The saving** (release, two runs each, `--ocr auto`):

| fixture | before | after | saving |
|---|---:|---:|---:|
| `scanned.pdf` | 61.87 / 56.34 s | 36.68 / 38.88 s | **−20.0 s (−35%)** |
| `invoice_scan.png` | 22.50 / 18.91 s | 11.03 / 12.56 s | **−8.9 s (−43%)** |

`scanned.pdf` was 58 s at C115's baseline and is 37.8 s now; `invoice_scan` 20.7 → 11.8. The
detector is still the bulk of a scanned page (C109), but a third of it is gone on pages that clear.

**Checks.** `cargo fmt --all --check` clean; `ocr-engine` unit tests 20 passed (the new
`a_page_flush_on_the_left_does_not_read_the_half_turn` among them); the four rotation tests in
`cli_test` **4 passed**; `ocr_quality_test` **5 passed** in 1,013.6 s on the final measure; the
identity sweep over the 62-document corpus and every OCR input (8 photos, `invoice_scan`,
`german_scan`, `fax_scan`, `scanned`, `scanned_rotated`, `jbig2_scan`, `ccitt_scan`,
`ccitt_g3_2d_scan`) — **166 files each side, `diff -r` empty**.

**What it does not cover.** The rule is one-sided on purpose: a page flush on its *right* is not
skipped, because a right-aligned page stored upright is exactly that and its half turn is not
provably wrong. A right-aligned page stored upside down would appear left-flush and would be
skipped — no fixture is, and the identity sweep would have caught it if one were. C119's refusal
reason — that the measured margin on the shipped corpus did not clear the noise the detector
already shows — is answered by the census above and by 20 s on the one fixture that matters most.

## C123 — `irs_f1040`'s `list_item` row is a label, not a miss (2026-12-08)

**Why.** C121 froze one row that still reads as a loss: on `irs_f1040` the reference's 34
`list_item` items are **answered 34 of 34 and agreed 0 of 34**. Every one of them stands beside
one of our blocks, and none of our blocks carries that label, so either our reader drops the
form's list items or the difference is in the naming. This cycle finds out which, read-only.

**The counts on both sides.**

| label | ours | the reference |
|---|---:|---:|
| `text` / `paragraph` | 69 `paragraph` | 816 `text` |
| `checkbox_unselected` | 66 | 51 |
| `list_item` | **2** | **34** |
| `list` (container) | 0 | 30 |
| `section_header` | 11 | 6 |
| `table` | 8 | — |
| `page_footer` | 0 | 5 |

**What the reference's 34 are.** All on page 1: the dependents block's four headings (`First
name`, `Last name`, `SSN`, `Relationship`) and the income lines `1 a Total amount from Form(s)
W-2…` through `d Medicaid waiver payments…`, `7a Capital gain or (loss)…`, `8 Additional income…`,
`9 Add lines 1z, 2b…`, `10 Adjustments to income…`, `11a Subtract line 10 from line 9…`. They are
the form's numbered lines, two per row on the paper, and Docling's list heuristic numbers them
from their `1 a` / `b` / `c` markers.

**Where they are for us.** 22 of the 34 are words our **paragraphs** carry. The other 12 are
inside **one of our eight tables** — the block the form's income section is read as — which is
why they answer: the row alignment finds them, in a cell, not in a paragraph. Not one of the 34
is missing from our output.

**So the row cannot be closed by a reading fix.** Reading those lines as list items would mean
adopting the reference's marker heuristic (`1 a`, `b …`) on form lines, and C118 already measured
what a per-item relabelling of a form costs the document: agreement 99.9 → 99.4%, order 96.832 →
95.109%, placed items 359 → 346 — the compare mode itself refused it. Our own two `list_item`
blocks are page 2 fragments (`Single or Married filing…`) and are not the reference's items at
all; the honest reading of the row is that our form reader keeps the income section as a table,
and that the reference splits it into 34 labelled lines.

**Checks.** A conversion of `test-data/real/irs_f1040.pdf` and the label census over both JSON
documents. No build, no test suite — this cycle changes nothing.

## C124 — `tracemonkey`'s five missing captions are one splice, and one spurious caption (2026-12-08)

**Why.** C121 froze the form's `list_item` row and left this one beside it: on `tracemonkey` the
reference's 12 captions are **4 answered and 1 agreed** — the worst coverage row in the ratchet,
and unlike C123's it is not a naming difference. This cycle finds where the eight are.

**The counts.** Ours labels 7 items `caption`; the reference 12. Six of our seven agree with a
reference caption; the seventh is **spurious**. Of the reference's 12, **five are inside our
paragraphs**, spliced into the neighbouring column's words:

| page | the reference's caption | where it is for us |
|---|---|---|
| 2 | `Figure 1. Sample program: sieve of Eratosthenes.` | inside a 259-character paragraph |
| 2 | `Figure 2. State machine describing the major activities of T…` | inside a paragraph |
| 6 | `Figure 6. We handle type-unstable loops by allowing traces t…` | inside a paragraph |
| 8 | `Figure 9. Tagged values in the SpiderMonkey JS interpreter.` | inside a paragraph |
| 10 | `Figure 11. Fraction of dynamic bytecodes executed by interpr…` | inside a paragraph |

The splice is visible in the text: `…In this way, the VM Figure 1. Sample program: sieve of
Eratosthenes.` — the left column's sentence, then the caption's words, then the right column's,
with no boundary at either gutter.

**It is a known defect, pinned by a test.** `crates/layout`'s
`a_caption_beside_column_text_is_spliced_into_it` asserts exactly this shape and says the column
model must turn that page into "the left column's words, the caption and the right column's words
— three items, the middle one a `caption`". The mechanism is `runs_of` (`RUN_GAP_EM` = 1.5 em):
the gutter between a column and the caption's lane is narrower than the run cut, so the row is
one run and the caption never becomes an item of its own. Both of `tracemonkey`'s first two
captions are that shape.

**Two priced builds, neither taken this cycle.**

1. **Cut the run at a caption's own lane** (`runs_of`): a row whose cells hold a caption marker
   inside the run, with column text on both sides, becomes three runs. Price: the layout change
   and the pinned test rewritten to expect three items; the risk is that every page with a
   `Figure`/`Table` word mid-row changes its block structure, so it needs `docling_golden_test`,
   `determinism_test`, `real_corpus_test` and the corpus ratchet regenerated and read. This is
   what recovers the five.
2. **Require a marker number on the caption rule** (the `starts_with_word` arm): our spurious
   caption is `Figure 7 shows basic trace tree compilation (11) applied to…` — a sentence *about*
   Figure 7, labelled a caption because it begins with the word. Measured over the committed
   Docling references: 56 captions, **45 start with the word and a number**, and the 11 that do
   not are all Office chart titles (`Revenue by region`, `my chart looks nice`), which reach
   `caption` through the docx/ods/odp parsers and not through this rule — so the number can be
   required on the PDF path without touching them.

**Checks.** A conversion of `test-data/real/tracemonkey.pdf` and a census of both JSON documents
against every committed reference's caption labels. No build, no test suite — nothing changed.

## C125 — both caption builds refused, one on a span and one on eleven good captions (2026-12-08)

**Why.** C124 priced two builds for `tracemonkey`'s five spliced captions and one spurious one:
cut the run at the caption's lane, and require a marker number on the PDF caption rule. This
cycle built enough of each to measure it, and refused both.

**The first is not a threshold at all.** C124 read the splice as `runs_of`'s `RUN_GAP_EM` (1.5 em)
being wider than the gutter beside a caption. Instrumenting `runs_of` to dump the rows that carry
`Figure 1`/`Figure 2`, the row is **two cells**, not three:

```
ROW 7  cells=2  size=9.0
  [54.0->311.4 @9.0]  trace starting at the exit to cover the new path. In this way, the VM
  [317.0->781.9 @9.0] Figure 1. Sample program: sieve of Eratosthenes. primes is
```

The caption and the right column's first line arrive as **one PDF span** — no gap exists between
them for any cut to find, whatever `RUN_GAP_EM` is set to. And the caption's own continuation is
not beside them: the reference's Figure 1 caption reads `…Eratosthenes. primes is initialized to
an array of 100 false values…`, while our flow reads `…Eratosthenes. primes is records a trace
tree covering all the hot paths…`. The caption's lines and the neighbouring column's lines share
baselines and interleave in reading order, so recovering the reference's item is not a split but a
reconstruction — the column model the pinned test names (C17a, plan.md), and the reason that test
asserts the defect rather than the fix. **Refused: not a narrow build.**

**The second costs eleven captions to gain one.** C124 measured the marker number over the
*reference's* captions (45 of 56 start word+number, and the eleven that do not are Office chart
titles). Measuring our own side over the whole corpus — 62 documents converted with `--ocr never`
and every `caption` item censused — **16 of our 59 captions carry no marker number**, and **11 of
those 16 agree with a reference caption**:

| without a number | agrees with the reference? |
|---|---|
| `Revenue by region`, `Cross-sheet revenue`, `Units by region` (×2), `Quarterly trend`, `Signal by sample`, `my chart looks nice`, `This is a line chart I just made`, `This is a radar chart`, `This is a stock chart` | **yes, 11** |
| `scientific I`, `Equation 1`, `Equation 2`, `this is a box and whisker chart`, `this is a sunburst chart` | no, 5 |

The rule would demote all 16 to reach the one spurious caption this cycle started from
(`Figure 7 shows basic trace tree compilation…`, `tracemonkey` page 6, which agrees with nothing).
Eleven agreements lost for nothing held: **refused, no build**. C124's reading of that price was
taken from the reference's side and does not survive our own; the 45-of-56 figure is right and
irrelevant, because the Office chart titles reach `caption` through the same label rule in the
pipeline's flow, not only through the format parsers.

**What this settles.** `tracemonkey`'s caption row (4 answered, 1 agreed of 12) cannot be closed
inside this round: five captions need C17a's column model and the sixth is a sentence this reader
cannot tell from a caption by its opening word alone. The row stays as C121 froze it, now with its
scope stated: one caption's worth of precision, eleven captions' worth of risk.

**Checks.** The 62-document corpus converted (`--ocr never`, 62 files written) and censused; the
instrumented layout dump, then `git checkout` of the instrumented file (`git status` clean before
this record). No test suite run — the tree is unchanged.

## C126 — the profile's own 49 s, and `documentation_test` was never the profile (2026-12-08)

**Why.** C122 banked 47 s for the dev-profile `opt-level` tables against C114's 666 s — a
different tree, a different load, and a different suite (C120, C121, C123–C125 all landed since).
This cycle re-measures it as an A/B on one tree, two runs, one file differing, and audits C122's
own claim that `documentation_test`'s 8.7 → 33.0 s came from its nested `cargo test -- --list`
calls.

**The A/B.** Both runs are `scripts/test.sh --full` at `04062b8` plus nothing but `Cargo.toml`;
the tree was warmed with `cargo test --workspace --locked --no-run` before each (46 s at the dev
profile, 1.1 s with the tables re-applied, whose artifacts cargo had kept). Both exit 0, both
**1,507 passed, 1 ignored, 105 targets**, both 79 test-result lines.

| | no profile tables | with them | difference |
|---|---:|---:|---:|
| wall | **674.58 s** | **611.93 s** | **−62.7 s** |
| summed over targets | **665.9 s** | **604.5 s** | **−61.3 s** |

**Per target, the same tree both ways:**

| target | no profile | with | difference |
|---|---:|---:|---:|
| `real_corpus_test` | 48.1 | **25.2** | **−22.9** |
| `docling_golden_test` | 63.0 | **50.2** | **−12.8** |
| `determinism_test` | 31.8 | **19.8** | **−12.0** |
| `corpus_report_test` | 29.4 | 26.1 | −3.4 |
| `cli_test` | 144.0 | 140.9 | −3.0 |
| `documentation_test` | 20.7 | **8.4** | **−12.2** (cold start, not the profile — below) |
| `ocr_quality_test` | 61.5 | 61.3 | −0.2 |
| `ui_process_test` | 41.7 | 40.6 | −1.0 |
| `limits_matrix_test` | 21.8 | 20.5 | −1.3 |
| `picture_fixed_point_test` | 26.1 | 25.1 | −0.9 |
| `md_golden_test` | 15.4 | 15.7 | +0.3 |
| `ocr_integration` | 20.6 | 21.4 | +0.8 |

**The attribution.** 61.3 s summed, of which `documentation_test`'s 12.2 s is the cold target
directory both runs inherited (it is 8.4 s on a warm tree, and 20.7 s on the first run after a
rebuild, with or without the profile). The conversion suites — `real_corpus_test`,
`docling_golden_test`, `determinism_test`, `corpus_report_test`, and `cli_test`'s tail — are
**49.1 s**. So the profile is worth about **49 s**, not 47 and not the ~90 s the candidate
implied: C122's number was roughly right by luck, and its explanation of the `cli_test` flatness
stands (144.0 against 140.9 here).

**`documentation_test` was never the profile, and there is nothing to cut.** Measured four ways
with the profile applied:

| context | time |
|---|---|
| the suite alone, 4 tests in parallel | **8.67 s** |
| the suite alone, `--test-threads=1` | **8.95 s** |
| in the workspace's context (`--workspace -p … --test documentation_test`, warm) | **8.82 s** |
| inside a warm full gate (C126's second run) | **8.44 s** |
| inside a full gate on the first run after a rebuild | **20.66 s** (no profile) / **33.0 s** (C122) |

Its cost is four cargo processes — `--list` for the workspace, for `cli_test`, for
`docling_golden_test`, and `cargo metadata --no-deps` for the member count — at about 2 s each,
the same with or without the tables. The 33.0 s C122 reported was that first gate after the 3 m 33 s
profile rebuild, when the nested cargo had a cold target directory to re-fingerprint; it never
returned. A cut was considered and refused: `cargo test … -- --list` prints **no** `Running
<target>` headers (checked: zero lines), so one workspace listing cannot be split into
`cli_test`'s and `docling_golden_test`'s counts, and the three calls cannot be merged; the metadata
call is a single process and is what the workspace-member count is held to.

**Checks.** The two full gates above (both exit 0, 1,507 passed, 1 ignored), the four
`documentation_test` timings, one `cargo test --workspace -- --list` (1,508 lines, no compilation),
and `git status` clean with `Cargo.toml` byte-identical to `04062b8` — the profile stays.

## C127 — the footer rule refused by the ratchet, and round 4 closed (2026-12-08)

**Why.** Workstream A's last frozen row: on `irs_f1040` the reference's 5 `page_footer` items are
**answered 5 of 5 and agreed 0 of 5**. C123's `list_item` row turned out to be a naming
difference; this one looked like a rule this reader lacks, so it was built rather than argued.

**The row first.** All five of the reference's footers are in our output as **paragraphs**:
`For Disclosure, Privacy Act, and Paperwork Reduction Act Notice…`, `Cat. No. 11320B`, `Form 1040
(2025) Created 9/5/25`, `Go to www.irs.gov/Form1040 for instructions…`, `Form 1040 (2025)`. Ours
labels exactly one item `page_header` (`Form1 040`) and no `page_footer` at all. Across the whole
corpus the reference states **70 footers in 7 documents**, so a rule would be worth something.

**The build.** A line is the page's footer when it is words, at most 140 characters, and stands in
the bottom 5.5% of its page (`FOOTER_BAND`; an inch of bottom margin is 9% on 792 pt, so the band
sits inside the margin every fixture keeps). Placed just before the `paragraph` fallback, so a
footer cannot take a heading's or a caption's label.

**The ratchet refused it, and named the cost.** `corpus_report_test`: **2 documents read worse than
the baseline**.

```
basicapi:   rows that differ 1 → 2, furniture read: 3 → 4 (the reference has 3), text recall: agreed 1 → 0 of the reference's 1
irs_f1040:  furniture read: 1 → 6 (the reference has 5), text recall: agreed 315 → 310 of the reference's 457
```

On the form the rule does what it was built for — furniture 1 → 6, and the reference has exactly 5
footers — but it takes **five of the reference's `text` items with it**: five body lines at the
bottom of the form's pages stand inside the band too, and are demoted from paragraph. `basicapi`
loses its one text agreement the same way. Five agreements for five recalls is not a trade to
accept on purpose, and the band cannot tell a stamp from the last line of a column: what separates
them is that a footer **returns** on the next page, and that is document-level state the page
analyser does not hold.

**Refused, reverted byte-identical** (`git checkout crates/layout/src/lib.rs`, `git status` clean).
What a later round would need: a document pass that reads the bottom band of every page and labels
a line a footer when it recurs there (modulo the page number and date) — the same repeat evidence
`page_header` already has on the header side.

**Checks.** `pdfextractor-layout` 80 unit tests green with the rule in; `corpus_report_test` **15
passed, 1 failed** — the ratchet above; the tree reverted, so nothing is held by this cycle.

## C128 — round 5 opens: the caption splice is 7 of 56, and cutting it costs three documents (2026-12-08)

**Why.** Round 4 closed with the column model as round 5's first item. It is the plan's largest
deferred piece, so this cycle measures its target before designing anything, then builds the one
narrow cut the measurement supports.

**The scope, measured.** "A caption marker mid-paragraph" is not the splice: 48 of our paragraphs
carry one and almost all are citations (`… see Figure 1 for …`, `In Table 2, the test set results
are reported …`). The splice is a *reference caption* inside one of our blocks, and there are
**7 of them, in 2 documents**:

| document | spliced | of its captions |
|---|---:|---:|
| `tracemonkey` | **6** | 12 |
| `math_batchnorm` | **1** | 5 |

That is the whole caption half of the column model across the 62-document corpus: seven items, two
documents. (The reference is not cleaner than we are: Docling's own `Figure 1` caption continues
with the right column's words — `… Eratosthenes. primes is initialized to an array …` — so what is
being matched is where an item *ends*, not its text.)

**The build and why it is the narrow form.** A splice begins a **cell**: the PDF starts a span at
`Figure 1.` (C125's dump shows the caption and the right column's first line arriving as one span,
`[317.0→781.9]`). A citation keeps the marker inside a span. So the cut is placed where the row's
cell opens with a caption word and a number — two rules, one in `runs_of` (break the row there) and
one in the line assembly (do not merge that run back into the line before it, which is what the
splice does downstream). Both are registered on `starts_caption_marker`, and the pinned test
`a_caption_beside_column_text_is_spliced_into_it` was rewritten to its new contract — it now reads
two items, the second labelled `caption`.

**The ratchet refused it, with the cost in full.**

```
math_batchnorm: rows only ours 69 → 70, 18 of them a piece of one item of the reference's, text recall: agreed 105 → 104 of the reference's 136
math_layernorm: text recall: agreed 280 → 278 of the reference's 363
tracemonkey:    rows that differ 144 → 147, rows only ours 97 → 99, 27 of them a piece of one item of the reference's
```

The caption becomes an item with the right label, but its **bbox is the whole cell** — 317 → 781.9,
the caption's words *and* the right column's — so the row still does not stand beside the
reference's caption, and the item is counted as one of ours the reference has nothing on. Three
documents get worse and no caption agrees: refused, reverted byte-identical
(`git checkout crates/layout/src/lib.rs`).

**What this leaves.** The caption's **extent**: the item has to end where its lane ends, and the
lane's right edge is not in the PDF's spans — it is in the neighbouring rows, where the right
column's own cells stop at 556 and this cell runs on to 781.9. That is the column model proper
(C17a), and this cycle prices it: seven captions in two documents, reached by giving a run the
extent of its lane rather than the extent of its cell.

**Checks.** `pdfextractor-layout` **80 passed** with both rules in (the rewritten test among
them); `corpus_report_test` **15 passed, 1 failed** — the ratchet's three lines above; the tree
reverted, so nothing is held. No suite beyond those two, and no gate: nothing changed.

## C129 — the caption's lane is exact, and it is what C128's cut was missing (2026-12-08)

**Why.** C128 refused the row cut because the caption's item kept the whole cell's extent — the
caption's words and the right column's together — so it never stood beside the reference's caption.
This cycle dumps the rows around the splice and asks whether the caption's own extent can be read
from the page's geometry at all.

**The rows** (`LAYOUT_DUMP=1`, `tracemonkey` page 2, `--ocr never`; the dump is temporary and was
reverted):

```
ROW 7  y=140.7  [54.0->311.4] trace starting at the exit to cover the new path. In this way, the VM  |  [317.0->781.9] Figure 1. Sample program: sieve of Eratosthenes. primes is
ROW 8  y=150.7  [54.0->346.1] records a trace tree covering all the hot paths through the loop.     |  [317.0->686.1] initialized to an array of 100 false values on entry to this code
ROW 9  y=160.7  [66.0->293.1] Nested loops can be difficult to optimize for tracing VMs. In        |  [317.0->345.2] snippet.
```

Three things fall out of it.

1. **The caption is complete in our data.** The lane at x = 317 holds `Figure 1. Sample program:
   sieve of Eratosthenes. primes is`, then `initialized to an array of 100 false values on entry to
   this code`, then `snippet.` — and their concatenation is **byte-identical to the reference's
   caption**, character for character (checked against `test-data/golden/docling/tracemonkey.json`).
   Nothing is missing from the page; only the item boundary is.
2. **Our assembler crosses the lane.** After `primes is` it takes the *next row's left column*
   (`records a trace tree covering all the hot paths…`) rather than the caption's continuation at
   the same x. That is the splice: a paragraph that reads `… In this way, the VM Figure 1. Sample
   program: sieve of Eratosthenes. primes is records a trace tree covering all the hot paths …`.
3. **The lane is a left edge, and it is stable.** 317.0 on every row of the caption; the left
   column's own lines start at 54.0 or 66.0. The right column's cells on the figure rows above stop
   at 470, 505, 430 — so the *ends* are unreliable (a span's box can run past the page), and the
   *starts* are what the page lets a reader trust (C38's finding, and the same rule the gutter cut
   already uses).

**The design this settles.** C128's row cut stays, and the caption's extent comes from the lane: a
line that opens a caption collects the following lines whose left edge is the same x, in row order,
until a row has no line at that x — then it ends. On this page that is rows 7, 8 and 9, and the
item is the reference's caption exactly. The caption's bbox becomes the union of those three cells
(317 → the lane's own extent), which is the extent C128's item lacked.

**What it is worth.** The caption half of the column model is 7 captions in 2 documents (C128):
`tracemonkey`'s `Figure 1` (rows 7–9) and `Figure 2` (rows 32–?) are this shape, and the four others
in that paper plus `math_batchnorm`'s one are to be checked against the lane rule when it is built.
The reference's own text is no cleaner — its caption is precisely what the lane says — so a lane
build has a byte-exact target to hit rather than a fuzzy one.

**Checks.** The row dump (temporary instrumentation, reverted with `git checkout`; `git status`
clean), and the concatenation compared against the committed reference. No build, no test suite:
nothing changed. C130 implements the lane pass.

## C130 — the document-level footer rule: 2 footers gained, 1 text agreement lost (2026-12-08)

**Why.** Round 5's workstream B, scoped by C127: a bottom-band line is a `page_footer` when it
**returns on the next page**, which is the evidence a page analyser cannot hold.

**What already existed.** `crates/layout/src/furniture.rs` runs exactly this pass — `mark_furniture`
keeps a set of (key, side) pairs that stand in a page's margin on **two or more** pages, where the key
folds case, spacing and every digit run to `#`. That is why the seven real PDFs' page numbers and
running heads are furniture. It is what leaves `irs_f1040`'s five footers as paragraphs: each is on
one page, and the two that come back differ in their tail — `Form 1040 (2025) Created 9/5/25` under
page 1 against `Form 1040 (2025)` under page 2.

**The build.** A foot line is furniture when, on **neighbouring** pages, its key and the other's
share a **run of whole words**: eight characters, two words, either key inside the other. Only the
foot band (7% of the page) and only page *n* against page *n+1*: those are the two things a page's
own foot leaves behind. Two unit tests were added (the form's revision stamp pairs; the form's
disclosure line and its `Go to www.irs.gov…` line do not), and the existing
`a_margin_line_on_one_page_only_is_left_as_text` still passes untouched — its two lines share no
opening words, which is exactly the pair the rule must not invent.

**What it fires on.** **1 of the 62 corpus documents** — `irs_f1040`, which gains **2 `page_footer`
items**: page 2's `Form 1040 (2025)`, and page 1's foot, which this reader files as one paragraph
carrying three of the reference's five (`For Disclosure…`, `Cat. No. 11320B`, `Form 1040 (2025)
Created 9/5/25`). Every other document's output is byte-identical.

**Two things the diagnosis had to learn first.** The form's foot is **one merged paragraph**, not
three items, so a prefix rule had nothing to pair — the stamp is *inside* page 1's line, which is why
the test is a word-run rather than a `starts_with`. And `furniture_key` drops the space before a
digit run (`Form 1040` → `form#`, `form# (#)` = 9 characters and 2 words), so the thresholds are
eight characters and two words, not ten and three.

**The gate refused it on one held number.**

```
irs_f1040: furniture read: 1 → 3 (the reference has 5), text recall: agreed 315 → 314 of the reference's 457
```

`corpus_report_test` **15 passed, 1 failed**; `pdfextractor-layout` **82 passed** (both new tests
among them). The trade is **+2 furniture (page_footer recall 0 → 2 of the reference's 5, furniture
1 → 3 of 5) against −1 text agreement**: the page-1 block that becomes a footer was, until then,
holding one of the reference's `text` rows. The criterion set for this cycle was *keep only if no
held number falls*, and one did.

**Refused, reverted byte-identical** (`git checkout crates/layout/src/furniture.rs`). The build is
recorded here in full, and the deliberate-accept path is the repository's own:
`CORPUS_BASELINE=update` on `corpus_report_test`, with the `compare-baseline.json` diff as the
argument. The argument it would make is two footers for one body row — the owner's call, not a
cycle's.

**Checks.** `pdfextractor-layout` 82 green with the rule; `corpus_report_test` 15/1 with the exact
line above; the 62-document corpus converted and compared byte-for-byte (1 changed); the tree
reverted.

## C131 — the half-turn check's own weight (2026-12-08)

**Why.** C115's rule was kept on its numbers, not on its diff. Read for what it carried, the
254-line change held one real defect and four things to cut:

| what it carried | what replaces it |
|---|---|
| `read_turn` widened to `Result<OcrResult>`, and all three call sites re-scored it with `reading_score(&…)` | `Result<f64>` again: the score is the only thing anyone reads |
| `ink_span` walked every line band a second time, keeping rows above `threshold * 0.5` — a 7.5% cutoff with no measurement behind it | folded into `ink_lines`: one pass counts a row's ink and finds its extent together, so the second threshold has nothing left to do |
| `.max(3.0)` pixel floor, unnamed | `DETECT_EDGE_FLOOR_PX` |
| `edges` then `cleared` — the same `Option` before and after a filter — with two `debug!` lines | one `is_some_and` and one line that prints the pair and the verdict |
| consts and four helpers outside `#[cfg(feature = "tesseract")]` | gated like everything that uses them: a no-feature build had gained `aligned_edges` and `edges_clear` `never used` warnings |
| `INK = 160` beside `preprocess::INK = 128` | `SAMPLE_INK`, with the reason it differs — the detector measures a downscale, whose glyph edges are grey |

The comments were the other half: `DETECT_EDGE_MARGIN` now says that the *turned* class is
excluded by `DETECT_EDGE_MIN_SHARE` and that what the margin rejects is justified text (1.0
against 1.0, and 1.1–1.5× measured), calibrated to the tightest true positive — `scanned.pdf`'s
1.00 against 0.33, 3.03. `DETECT_EDGE_LINES` now says four lines are two flush ones.
`DETECT_EDGE_TOLERANCE` is stated as a share of the **sample**, which is what it measures.

**The proof that no decision moved.** The rule consumes the edge shares and nothing else, so the
four fixtures were re-read under the new code (`RUST_LOG=pdfextractor_ocr_engine=debug`):

| fixture | edges | half turn | readings |
|---|---|---|---|
| `photos/01_flat.png` | 1.00 / 0.25 | not read | `AsStored` 9421 |
| `invoice_scan.png` | 1.00 / 0.17 | not read | `AsStored` 5546 |
| `scanned.pdf` | 1.00 / 0.33 | not read | `AsStored` 8516 |
| `photos/08_upside_down.png` | 0.14 / 1.00 | read | `AsStored` 3484, `Clockwise180` 10513 → **180** |

Byte-for-byte the table C115 recorded. The one semantic difference the fold introduces — extents
now include every inked row of a band, not only those above 7.5% of the darkest row, which can
only widen a line — does not show in a single share on any fixture, and a share is the whole
input to the rule.

**Checks.** `rustfmt --check` clean; `cargo clippy -p pdfextractor-ocr-engine --all-targets
--locked -- -D warnings` clean; `ocr-engine` **20 unit + 5 integration tests passed** (42.7 s,
the upright/sideways/upside-down photo decisions among them); `cargo check --no-default-features`
now emits **0 warnings**, where it emitted the two new dead-code ones before; and the four OCR
inputs C115 kept as its after-tree — `01_flat`, `02_skew`, `03_backlit`, `invoice_scan` — come
out **byte-identical** to it (`diff` empty), so the widening did not reach a single JSON. No
timing claim: the runs above are the dev profile, and the change removes work rather than adding
it. Not re-run: the full 62-document sweep and the 17-minute `ocr_quality_test` — the shares are
the rule's whole input and did not move on any fixture, which is the narrower check for a
refactor that touches nothing else.

**What it leaves.** The rule, its constants and their values are untouched: this cycle cut weight
and wrote down the calibrations, so the next question about `DETECT_EDGE_MARGIN` starts from the
3.03 rather than from 3.0. Dropping the margin to 2.0 for headroom is the review's one remaining
offer, and it is a behaviour change, priced and not taken.

## C132 — the caption lane is exact on its target and splits a second document (2026-12-08)

**Why.** C129 designed it and C130 took the footer instead: C128's row cut plus a lane pass, where
a line that opens a caption collects the lines below it at the same x until a row has none, and
the item's extent is the lane's rather than the cell's. This cycle built it.

**The build.** Four rules, all registered on `starts_caption_marker` — a caption word, a number,
and the punctuation after it (`Figure 1.`, `Table 2:`), so `Figure 1 shows …` stays a citation:

1. `runs_of` breaks before a cell that opens a caption and after it, however narrow the row's
   gaps: the caption's box runs on past its lane (C129's `[317.0→781.9]`), so the gap is not the
   space between two runs.
2. A caption that stands **beside** text (not first in its row) opens a **lane** at its left
   edge, remembered for the rest of the page: a cell at that x opens its own run on every row
   below.
3. The line assembly will not merge a caption run with the text beside it in either direction,
   nor a cell at a lane with a cell off it.
4. `caption_lanes` collects each lane's lines in row order into one group, back in document
   order among the rest.

**What it gets exactly right.** `tracemonkey`'s `Figure 1`, against the committed reference:

| | text | x | rows |
|---|---|---|---|
| reference | `Figure 1. Sample program: sieve of Eratosthenes. primes is initialized to an array of 100 false values on entry to this code snippet.` | 317.01 | 3 |
| ours, built | the same string, character for character | 317.01 | 3 (140.7 → 170.2) |
| ours, before | one paragraph spliced with the left column's words | 54.0 | 2 |

That is C129's design met exactly — the caption's text and its extent, both.

**The ratchet refused it on a second document, and the cost is a different defect.**

```
math_batchnorm: rows that differ 97 → 98, rows only ours 69 → 81, 18 of them a piece of one
                item of the reference's
math_seq2seq:   rows only ours 59 → 60
```

The 12 new `math_batchnorm` items are **not captions**: its page has no gutter cut, and its right
column starts at 311–319 — the x its captions register lanes at — so every row below is split
into a left-column item and a right-column item. The old reading spliced those two columns
(`… over the training we introduc…`); the new one separates them, which would be an improvement
of a different kind, but it is 12 items the reference does not have as items, and the cycle's
criterion is that no held number falls. `tracemonkey` improved on the measures that matter most —
rows only ours 97 → 96, rows only the reference 45 → 44 — and still shows +3 differing rows,
because the caption now agrees while the rows around it move.

**Refused and reverted byte-identical** (`git checkout crates/layout/src/lib.rs`), the pinned test
back to the splice contract. Recorded, not held.

**What it leaves.** The lane rule is right about captions and too broad about x. The condition
that separates the two pages is in the data C129 and this cycle measured: `tracemonkey`'s caption
stands **in the other column** — its lane is at or past the page's gutter, with running text on
the far side of it — while `math_batchnorm`'s captions stand inside a column whose own x is the
lane. A lane registered only when the caption starts at or after a **known gutter** is the narrow
form to try, and `tracemonkey`'s `Figure 2` (rows 32–?) is the second target it must still hit.

**Checks.** With the build in: `pdfextractor-layout` **80 unit + 6 corpus tests passed** (the
rewritten three-item test among them — the caption, the left column and the right column as three
items), `corpus_report_test` **15 passed, 1 failed** on the two lines above. After the revert:
`corpus_report_test` **16 passed** and `git status` clean.

## C133 — the lane gated by the gutter, and why the gate cannot work yet (2026-12-08)

**Why.** C132 refused the ungated lane and named the narrow form: register a lane only where the
caption stands at or past a **known gutter**, since `math_batchnorm`'s captions sit inside
columns whose own x is the lane. This cycle built that gate — and, when it did not hold, the
stricter one it implies.

**The build.** `caption_beside(gutter, left)` (`left >= band.left - GUTTER_TOLERANCE`) on every
caption rule: the row break at `runs_of`, the line-assembly merge guard, and `caption_lanes`. A
new test, `a_caption_across_the_gutter_is_an_item_of_its_own`, builds a two-column page whose
caption wraps over two rows and requires one `caption` item reading
`Figure 1. Sample program: sieve of Eratosthenes. primes is` with the left column as its own item.

**The target, again exact.** `tracemonkey`'s `Figure 1` comes back at x = 317.01 over its three
rows, character for character the reference's caption — the second build to hit C129's design
exactly. The ratchet still refuses it:

```
math_batchnorm: rows only ours 69 → 79, 18 of them a piece of one item of the reference's,
                text recall: agreed 105 → 104 of the reference's 136
tracemonkey:    rows that differ 144 → 146, rows only ours 97 → 101, reading order
                85.180% → 83.992% over 187 matched block(s), picture recall: answered 5 → 4,
                form item(s) placed: 52 → 51 item(s) in 44 row(s)
```

**Why the gutter does not separate the two pages.** `math_batchnorm`'s captions are measured at
**311.0, 319.3 and 328.7** — genuinely at or past its own gutter, so the gate lets them through.
What actually separates the pages is that `math_batchnorm`'s body rows are **spliced across two
columns** — its gutter is never cut — so every caption split also separates the row's left column
from its right column, and the 10 new items are that separation, not the caption. The lane does
not break that page; it exposes that the page's columns were never cut.

**The stricter gate, measured in the same cycle.** Registering a lane only where the column cut
**already ran** (`run.cut` on the caption's own run, and `cut` on every lane line) is the gate that
would make the lane cost-free — and it makes the caption disappear. `tracemonkey`'s caption rows
are *not* cut: the caption's box reaching past the page (`[317.0→781.9]`) is exactly what makes
`reads_as_columns` reject those rows, so the rows that need the lane are the rows the cut refuses.
The gate is unsatisfiable where it is needed.

**Refused and reverted byte-identical**, both gates (`git checkout crates/layout/src/lib.rs`); the
pinned test is back to the splice contract, the tree is as committed.

**What it leaves.** A caption's box has no width authority (C38's finding), and this cycle shows
its consequence at the cut rather than in the item: the caption's row is refused as a column row
*because the caption's box runs on*, so the row is never cut, so no lane can be a consequence of
the cut. The next form starts one step earlier: let the column test ignore a **caption cell's**
right edge when it reads a row (a caption has no column of its own past its lane), so the caption's
row is cut at the gutter like the rows around it. Then the lane has rows that are already two
runs, and `math_batchnorm`'s spliced body is left exactly as it is.

**Checks.** Each build: `pdfextractor-layout` **80 unit + 6 corpus tests passed**, `corpus_report_test`
**15 passed, 1 failed** on the lines above. After the revert the library is byte-identical to
`HEAD` (`git checkout`), `pdfextractor-layout` **80 + 6 passed** again, and the ratchet is the green
baseline C132 recorded (**16 passed**).

## C134 — the caption is exact and its column's ordering is the last cost (2026-12-08)

**Why.** C133 left one step: the column test should ignore a caption cell's right edge, so the
caption's row can be a lane's. This cycle took the simpler version of that idea — read the lane at
the **run** level, and let a cell whose box runs past the page be a lane's first cell.

**The build.** Three rules, no change to the merge or to any page's column cut:

1. `runs_of` breaks before a cell that opens a caption **when its box runs past the page** — the
   shape C129 measured, `[317.0→781.9]` on a 612 pt page — and remembers that cell's x as a lane
   for the rest of the page, so a cell at that x opens its own run on the rows below.
2. `caption_lanes` takes, from the sorted runs, each cut-or-overrunning run that opens a caption
   and has another run on its row, plus the runs at the same x in the rows below until a row has
   none — and builds the caption's line from them directly.
3. The caption is put back among the paragraphs by its first line's `(top, left)`.

**What it gets exactly right.** `tracemonkey`'s `Figure 1` at x = 317.01 over rows 140.7–170.2,
carrying the reference's text character for character. And — the gate C132 and C133 lacked — the
box-runs-past-the-page test leaves `math_batchnorm` **untouched**: its rows, recall and reading
order are identical to the baseline (`69 / 97 / 45`, 64%), because its captions' boxes stop inside
the page (543.5, 542.1, 534.0).

**The one number that falls.**

```
tracemonkey: reading order 85.180% → 84.462% over 184 matched block(s)
```

Nothing else moves, on any document. The reason is visible in the two readings' item order: the
reference puts the caption at index 35, **after** the right column's code block (rows 73–130) and
after the left column's text (rows 66–164); we put it at index 23, among the left column's
paragraphs, because a group is placed by its first line's top. The caption's extent is right; what
is missing is the ordering half of the column model — a caption belongs to the column it stands in,
not to the row it starts at.

**Refused and reverted byte-identical** (`git checkout crates/layout/src/lib.rs`). The pinned test is
back to the splice contract; `pdfextractor-layout` **80 unit + 6 corpus tests passed** after the
revert and the ratchet is the green baseline (**16 passed**).

**What it leaves.** One step, and it is the ordering half of C17a: insert the caption after the
group it sits under **in its own x range** — the right column's code block — instead of by its top.
The lane, its gate and the extents are now measured and understood; only the placement is left, and
it is one comparison in the group ordering, not another rule about captions.

## C135 — the caption's placement is not a paragraphing question (2026-12-08)

**Why.** C134 priced the caption lane to one line: `tracemonkey` reading order 85.180% → 84.462%,
because the caption was placed by its first line's top and landed among the left column's
paragraphs. Its next step was named as a comparison in the group ordering — insert the caption
after the group it sits under **in its own x range**.

**The build.** C134's lane, unchanged, plus that rule: a caption goes after the last group whose
first line starts at or right of it and above it, falling back to the `(top, left)` place when the
leaf holds no such group.

**What happened: nothing moved.** The caption is still at index 23 and the ratchet's line is
identical, `tracemonkey: reading order 85.180% → 84.462% over 184 matched block(s)` — the same one
line C134 measured. The reason is in the readings, not in the rule: the block the reference puts
before its caption is the right column's **code listing** (its `code` element at x = 317, rows
73–130), and our reading has no text element carrying that listing at all. Inside the caption's
leaf there is no group at x ≈ 317 above it, so the insertion rule has nothing to move the caption
after.

**So the caption lane is finished, and its last cost is not local.** Five cycles have now measured
it: C128 (cut, no extent), C129 (the lane is exact), C132 (ungated, splits `math_batchnorm`), C133
(gutter gate, same cost), C134 (overrun gate — the caption exact, `math_batchnorm` untouched, one
line of ordering), C135 (placement inside its leaf — no change, because the ordering is decided
above the paragraphing). The lane's own rules are settled: `runs_of` breaks a caption cell whose
box runs past the page, remembers its x, and `caption_lanes` collects the runs at it.

**Refused and reverted byte-identical.** `pdfextractor-layout` **80 unit + 6 corpus tests passed**
after the revert; tree clean.

**What it leaves.** Two things, in order:

1. The ordering half of C17a is a **block/leaf-order** change — a page read column by column, the
   left column's text before the right column's, which is how the reference reads `tracemonkey` —
   and it is where the caption lane has to be re-landed, because only then does its exact extent
   also stand where the reference reads it.
2. The right column's **code listing** is missing from our reading entirely, and it is the block
   that precedes the reference's caption. Without it no ordering can put the caption at index 35.

The plan's stopping rule has now had five cycles on this one item with a refusal each time. The
caption lane should be parked at C134's measurement and the next cycle taken from another
workstream — B's footer pass or C's `.doc` cache (the owner's decision) — unless the ordering half
is scoped deliberately as its own cycle.

## C136 — the caption lane is worth zero on every held number (2026-12-08)

**Why.** C128–C135 measured the caption lane six ways and refused each build, but always on the
same question: what it costs. This cycle measures what it **buys**, so the trade can be decided on
numbers rather than on the caption reading well.

**The measurement.** C134's exact build (the overrun gate: `runs_of` breaks a caption cell whose
box runs past the page, remembers its lane, `caption_lanes` collects it) run against the whole
corpus, with the full label panel on both sides:

| panel line | baseline | with the lane |
|---|---|---|
| `caption` — ours / refs | 60 / 56 | **60 / 56** |
| `caption` — answered | 39 / 56 | **39 / 56** |
| `caption` — agreed | 31 / 56 · 55.4% | **31 / 56 · 55.4%** |
| reference captions no row answers | 17 | **17** |
| `text`, `list_item` and every other label | — | **identical** |
| `tracemonkey` reading order | 85.180% | **84.462%** |

Not one held number improves. The six captions the lane makes exact were already counted as agreed
while they were spliced into their paragraph — the panel matches them by position and most of
their text — so the lane's whole effect on the ratchet is the one order line it costs, −0.72 points
on `tracemonkey`, measured in C134 and unchanged here.

**What that means.** The caption half of workstream A is not worth the ratchet's currency: the gain
is that a reader gets `Figure 1. Sample program: sieve of Eratosthenes. primes is initialized to an
array …` where it used to get the left column's sentence with the caption's words inside it, and
that is a **quality** gain the panel cannot see. Its only measured effect is negative. The lane's
rules are settled and its extent is exact (C134); what is left — the column-by-column block order
and the missing code listing (C135) — is the ordering half of C17a, and it would have to be
justified on its own.

**Refused and reverted byte-identical.** `pdfextractor-layout` **80 unit + 6 corpus tests passed**
after the revert; tree clean.

**What it leaves.** Workstream A's caption half closes here, priced at zero on every held number and
−0.72 order on one document. The next cycle comes from the panel's largest measured lever instead:
`list_item` is **275 of the reference's 301 answered and only 70 agreed** — 205 items read as some
other label, the largest single block of disagreement in the corpus, and C123 already explained its
worst case (`irs_f1040`'s 34 form lines, read as `paragraph`).

## C137 — the reference list is `list_item`, and the trade is the owner's (2026-12-08)

**Why.** C136 closed the caption half of A and pointed the next cycle at the panel's largest lever:
`list_item`, 301 items in the reference, 275 answered and only **70 agreed** — 205 read as another
label.

**The census.** The gap is not spread over the corpus: 184 of it sits in seven documents, and every
one is a **bibliography**:

| document | ours | reference | gap |
|---|---:|---:|---:|
| `arxiv_attention` | 3 | 43 | +40 |
| `irs_f1040` | 2 | 34 | +32 |
| `math_layernorm` | 2 | 32 | +30 |
| `math_seq2seq` | 0 | 29 | +29 |
| `math_gan` | 13 | 41 | +28 |
| `tracemonkey` | 22 | 39 | +17 |
| `math_batchnorm` | 5 | 17 | +12 |

Docling reads every reference entry as a `list_item`; we read every one as a `paragraph`. The
entries are each a block of their own and reach the paragraphing as **separate leaves**, so no
paragraph rule can see a list — which is why three variants of a leaf-level rule (hanging edge,
entry shape, two-in-three) fired on nothing in a build.

**The build.** A post-pass on the page's elements (`reference_list`): three or more consecutive
`paragraph` items at one left edge, each carrying an entry's comma within its first 20 characters
and a four-digit year, are relabelled `list_item`. The first-20-characters comma is the measured
discriminator: a comma anywhere in the paragraph is 45% precise over both readings (54 of 98
relabels are not the reference's list items), the same test on the first 20 characters is 70%
(10 of 33).

**What the ratchet says.**

| panel line | baseline | with the build |
|---|---|---|
| `list_item` — ours | 117 | **153** |
| `list_item` — agreed | 70 / 301 · 23.3% | **105 / 301 · 34.9%** (+35) |
| `list_item` — precision | 73.7% | **80.8%** |
| `text` — agreed | 2176 / 2919 | **2169 / 2919** (−7) |
| and the two lines it costs: | | `arxiv_attention` text recall 373 → 368, `math_seq2seq` 248 → 246 |

Net **+28 agreements** across the corpus, but the ratchet holds each label's agreement per
document, so the seven bodies it relabels as entries are a refusal: `text recall` falls by five on
one document and two on another.

**Refused and reverted byte-identical** (the patch is kept at `/tmp/c137-list_item.patch` for a
re-apply). `pdfextractor-layout` **80 unit + 6 corpus tests passed** with the build and after the
revert; tree clean.

**Where the census was wrong.** Reading the two documents the build cost, the reference does not
call their entries `list_item` at all: `arxiv_attention`'s and `math_seq2seq`'s bibliographies are
read by Docling as **`page_footer`** — the footer band of the page, where a reference list that runs
off the body sits. So five of the seven documents' gaps are `list_item` (the rule earns its +35
there) and two are footer furniture it cannot earn: every entry it relabels there was a body
paragraph (`In "encoder-decoder attention" layers, the queries …`, five in `arxiv_attention`) or an
already-unanswered footer row. `page_footer` itself is unchanged at 65 rows, 60 agreed, with the
build and without it, which is why the panel could look like a pure win and the ratchet still
refuse it.

**The decision this leaves is the owner's**, exactly as C130's was: the trade is +35 `list_item`
for −7 `text` (and a precision gain on the label), so keeping it means re-applying the patch and
accepting the baseline move with `CORPUS_BASELINE=update`. The alternative — tightening the entry
test until the seven bodies fall out — gives up `arxiv_attention`'s entries, whose author lists
carry no initials, and its 20 items are the largest single gain in the set — and its entries are not `list_item` in
the reference anyway, so a rule scoped to entries the footer band did not take is the version
worth building next.

## C138 — the seven losses are the answer key, not the labels (2026-12-08)

C137 left the reference-list pass refused on seven `text` agreements (`arxiv_attention` −5,
`math_seq2seq` −2). This cycle went after them.

**One predicate tried and refused.** An entry opens with its author; a body paragraph that
happens to carry a year opens with a sentence. Adding forty sentence openers (`in`, `the`, `this`,
`we`, `…`) to the entry test changed **nothing** on the panel — the same 153 `list_item` rows, the
same 2169 `text` agreements — so the seven were not body paragraphs at all, and the predicate went
with them.

**What the seven are.** Diffing the patched build's labels against the baseline's, item by item,
says the losses are matching artifacts of the answer key:

- `arxiv_attention` — the ten relabelled items are the numbered entries `[7]Junyoung Chung, Çaglar
  Gülçehre, …`, and the reference's own text carries no `[7]`: nothing in the golden file can
  match them, whatever label we give. We were reading them as `paragraph`, which the key also
  cannot match, so the item leaves the `text` answerable set when it becomes a `list_item`.
- `math_seq2seq` — the two are `Cho, K., van Merri ¨ enboer, B., …`: the glyph cluster that our
  reading keeps as `Merri ¨ enboer` and the reference sets as `Merrienboer`. Same text, different
  bytes, no match either way.

So the label is right where the key can see it (`math_seq2seq` agrees 24 of its 26 relabelled
entries) and the −7 measures the key's reach, not a mislabelling. That is a better case for the
owner's accept than C137 could make — but it is still the owner's, and the ratchet still refuses,
so the build is **reverted byte-identical** again.

**Correcting C137.** C137's note said the reference reads `arxiv_attention`'s and
`math_seq2seq`'s bibliographies as `page_footer`. It does not necessarily: the prefix matcher used
there took the first golden text that contained our prefix, and for the numbered `arxiv` entries
that finds nothing at all. `math_seq2seq`'s 24 matching entries are `list_item` in the reference;
the footer reading came from the duplicate Docling keeps for the same page. The conclusion that
stands is the measured one — the pass earns on five of the seven documents and the seven rows it
costs are unmatchable key entries.

**Checks.** `pdfextractor-layout` 80 unit + 6 corpus tests green with the openers test and after the
revert; the ratchet ran once (15 passed, 1 failed — the two `text recall` lines). Tree clean.

## C139 — the bracketed number is structure, and that is all it is (2026-12-08)

C138 left one defect on the table: `arxiv_attention`'s entries are read as `[7]Junyoung Chung, …`,
with the bibliography's number glued into the text, where the reference has `Junyoung Chung, …`.
Three builds this cycle, all refused.

**1. The number as a marker in `split_marker`.** Adding a bracketed-number branch (one to four
characters, first a digit, followed by a letter) looked like the obvious shape, and it moved the
panel a long way: `list_item` 117 → **199** rows, agreed 70 → **142**, precision 83.5%. It also
broke a layout invariant: `layout_never_loses_or_duplicates_a_character` caught
`arxiv_attention.pdf` page 7 losing a `[` — a paragraph's marker is deliberately dropped ("a
heading's numbering is structure, its bullet is not"), so a `[7]` on a paragraph that the cascade
then declines to call an item takes its brackets out of the document with it. `math_gan` paid too
(rows only ours 88 → 112: 24 paragraphs relabelled as entries).

**2. The number as a marker only inside the reference-list pass.** With the generic list arm
guarding against `[` markers, the panel read `list_item` 162 rows / 114 agreed, `text` unchanged,
and the tournament still refused it: `math_gan` lost a `list_item` agreement (10 → 9) and
`tracemonkey` gained three differing rows. The layout suite went red on the same invariant, then
green — the build stayed refused on the panel.

**3. The number split off in the post-pass, where the marker is kept.** This is the version that
respects the invariant: `reference_number` strips `[7]` from an entry's text into its `marker`
after the pass has decided it is an entry, so the brackets survive in the marker the invariant
counts (`text_of` reads marker and text together). `pdfextractor-layout` **80 unit + 6 corpus tests
green**. The panel is **identical to C137's** — `list_item` 153 rows, 105 agreed, 80.8%, `text`
2169 — so the strip earns nothing the ratchet can see, and the same two `text recall` lines refuse.

**Why the family stops here.** The number, the comma, the year, the sentence openers, the run
length: five predicates across three cycles, and every version that fires earns `list_item` and
loses the same seven rows — items the answer key cannot match under any label (C138). The
`list_item` line is now blocked on the baseline decision, not on another predicate.

**Checks.** Per build: `pdfextractor-layout` (80 + 6) and the full ratchet. Build 1 failed
`layout_never_loses_or_duplicates_a_character`; builds 2 and 3 passed the layout suite and failed
the ratchet's `text recall` lines (15 passed, 1 failed). Tree clean; nothing pushed.

## C140 — where the formula gap is, and the shape that holds it (2026-12-08)

**Why.** `formula` is the panel's widest remaining gap without a decision attached: 132 items in
the reference, 80 of ours, 73 answered and **73 agreed** (97.3% precision) — the missing 59 are rows
nothing of ours answers at all, and every one of them, the report says, has "no letters".

**The answer key.** Docling writes a display equation as a `formula` item whose `text` is **empty**
and whose `orig` holds the reading (`ali = wli⊤hl hl+1i = f (ali + bli) (1)`). Of the corpus's 132
formula items **94 have no text at all**, so the comparison can only pair them by position — which
is why the panel's 73 agreements are 73 matches by place, and why 59 rows stand where our reading
has no block to put beside them.

**The census.** Flipping the golden's bottom-left boxes into our top-left frame (page height minus
the y) and asking which of our blocks stands under each of the 94:

| what stands where the reference has the equation | count |
|---|---:|
| one of our **paragraphs** (the equation is inside the prose) | **58** |
| one of our **formula** items (already right) | 25 |
| nothing at all | 8 |
| a `list_item` | 2 |
| a `caption` | 1 |

So the lever is not the label but the **cut**: a display equation set between prose lines stays in
the paragraph, and the paragraph swallows it.

**Why it stays there.** `formula_shaped` is what a line must pass to be `is_formula_line`, and the
merged equations in the census fail it three ways: the bracket blacklist (`Ex∼pdata(x)[log D(x)]` —
`[` `]` are treated as marks a mis-decoded font leaves), the 90-character cap (a GAN objective), and
the word rule (`pdata` is a flattened subscript, five letters, not one of the sixteen allowed
names).

**The build, and its refusal.** One relaxation, the most defensible of the three: brackets no longer
disqualify a line. It moved `formula` 80 → **86** rows and 73 → **75** agreed (97.4%), held `text`
at 2176 — and cost a `caption` (60 rows / 31 agreed → 59 / 30: a bracketed caption line is a
`formula` by the cascade's order) and a `math_seq2seq` row only ours (59 → 60). Two held numbers
fall for two agreements, so it is **refused and reverted byte-identical**.

**Checks.** `pdfextractor-layout` **80 unit + 6 corpus tests green** with the build and after the
revert; the ratchet failed on the two lines above. A throwaway probe in
`crates/pdf-parser/tests/tmp_spans_probe.rs` confirmed the reader *does* see the layernorm equation's
spans (`ali = wil⊤hl …` at y 256–272) — the loss is in the layout's cut, not in extraction — and was
deleted afterwards; the tree is clean.

**What the next cycle can take from this.** The remaining 58 need the cut, and the constraint the
build showed is that `formula` sits **above** the caption test in the cascade: any widening of
`formula_shaped` reaches captions first. Either the caption test moves above the formula test (a
change of its own, with its own measurement), or the cut is made by line position — an equation
centred or indented inside a paragraph breaks the group — which regroups without widening the shape
rule at all.

## C141 — the reference list read as a list, and the trade taken (2026-12-08)

**Why.** C137 built this reading and the ratchet refused it; C138 priced its seven `text` losses
and found they are the answer key's, not ours; C139 exhausted the predicate family that might have
recovered them. What the three cycles left behind was a decision — take 35 `list_item` agreements
for seven `text` ones — and this cycle takes it, deliberately, through `CORPUS_BASELINE=update`.

**The build, as C137 left it.** `git apply /tmp/c137-list_item.patch` on `b39c162` is clean; the
formatter then rewrapped it (69 → 72 inserted lines, `cargo fmt --all` silent afterwards). It adds
two helpers and one post-pass in `crates/layout/src/lib.rs`: `looks_like_an_entry` (a comma within
the first 20 characters, and a four-digit year anywhere — comma-in-20 measured 70% precise against
45% for comma-anywhere) and `reference_list`, which finds runs of **three or more** `paragraph`
items sharing one left edge where every item is an entry, and labels them `list_item` with no
marker. It fires on **2 of 62 documents** — the corpus's bibliography pages — which is its whole
scope.

**The measurement, before and after.**

| row | before | after |
|---|---:|---:|
| `list_item` ours | 117 | **153** (+36) |
| `list_item` agreed | 70 | **105** (+35) |
| `list_item` precision / recall | 73.7% / 23.3% | **80.8% / 34.9%** |
| `text` ours | 1639 | 1603 |
| `text` agreed of the reference's 2919 (recall) | 2176 · 74.5% | **2169 · 74.3%** (−7) |

Every other label line is identical (`caption` 59 / 30 agreed, `formula` 80 / 73, `table` 90 / 58,
`section_header` 235 / 187, `page_footer` 65 / 60, `footnote` 26 / 24), headings hold at **227 of
234**, and the census of reference items no row answers stays **503** (333 text, 172 bare; 59
formula). The two documents: `arxiv_attention` `list_item` 3 → **13** rows, 0 → **10** agreed, its
`text` agreed 373 → 368; `math_seq2seq` `list_item` 0 → **26**, 0 → **25** agreed, its `text`
agreed 248 → 246.

**Why the seven are unmatchable key entries, not losses.** Each is a reference `text` item that is
still answered — the label table's `answered 275/301` moves with the new labels, not against them —
but a pair agrees only when both readings give it the same label, so an item answered by our
`list_item` no longer agrees at `text`. C138 showed relabelling cannot recover them either: the
`arxiv_attention` entries are numbered list entries (`[7]…`) whose words the golden's `text` does not
carry, and the `math_seq2seq` ones read `Merri ¨ enboer` against the key's `Merrienboer`. Neither a
label nor a position can pair those, so accepting the trade loses seven agreements that no reading
of ours earns, whatever the label.

**The baseline diff, read before it was taken.** 20 lines in two documents, 61 entries:
`arxiv_attention` `differs` 95 → **87** and `contained` 19 → **27**, `math_seq2seq` `same` 84 → **93**
and `differs` 89 → **80**. Those moves are the price of the labels being right — a reference list
item standing beside a paragraph of ours was a differing row, and beside a `list_item` of ours it is
one the alignment pairs and agrees with — with `oursOnly`, `theirsOnly`, agreement, reading order
and every heading count unchanged. No document is worse on any held number after the seven.

**Checks.** `pdfextractor-layout` **80 unit + 6 corpus tests green** with the build; the plain
ratchet **refused it by name** (`arxiv_attention: text recall: agreed 373 → 368 of the reference's
401`, `math_seq2seq: text recall: agreed 248 → 246 of the reference's 268`, 15 passed / 1 failed);
`CORPUS_BASELINE=update` rewrote the file from that run (16 passed) and the plain run then passes
**16** against it; the whole `pdfextractor-cli` crate green — **18 targets, exit 0**, `cli_test` 155,
`docling_golden_test` 44, `compare_mode` 18, `documentation_test` 4, `real_corpus_test` 1;
`cargo fmt --all --check` clean. Nothing pushed.

**What is left of `list_item`.** The row is 105 of 301 agreed. What still stands behind it is
the rest of C137's census: `math_layernorm`'s 32 and `irs_f1040`'s 34, the first a bibliography whose
entries arrive merged into fewer leaves than the run rule needs, the second a form's field labels,
which are the reference's own reading of a grid rather than a list the page draws.

## C142 — the display cut, measured by position (2026-12-08)

**Why.** C140's census: 58 of the reference's 94 textless formulas sit inside one of our paragraphs,
and the shape route to them — relaxing `formula_shaped` — reached the caption test first and was
refused. This cycle takes the other route C140 named: **cut by position**. A line that carries a
relation or a notation mark, is set in from the body's left edge and stops short of its right one,
breaks the group, and a one-line group at that position is labelled `formula`. `formula_shaped`
itself is not touched, so the caption cascade is not reopened.

**Three builds, each measured.**

1. **Position alone** (`carries_equation`, a left inset of an em, not full width). `formula`
   80 → **132** rows and 73 → **99** agreed (precision 96.1%, recall 55.3% → 75.0%), `text` agreed
   2169 → 2170 over 2916 reference items (three of them moved to `formula`). **Refused on five
   documents:** `math_batchnorm` `differs` 97 → 99, only ours 69 → 70, agreement 100.0% → 99.9%;
   `math_gan` 70 → 72 and 88 → 92; `math_layernorm` 76 → 78 and 72 → 75; `math_seq2seq` 80 → 83
   and 59 → 66; `tracemonkey` only ours 97 → 110, text agreed 238 → 234, agreement 99.1% → 98.3%.
   Read off its 13 new formulas, the false positives are two kinds: prose lines that happen to hold
   an `=` (`i=2. This is the first iteration of the outer loop…`) and page 13's mis-decoded code
   (`4:<8+=7/,<6:F+?564#0D1(23#`), which is indented and short exactly as a display is.
2. **With `formula_shaped`'s own ending rule** (a display ends no sentence: no trailing `.:;,!?`).
   `formula` 80 → **119** rows, 73 → **93** agreed, `text` back to 2169; still five documents worse,
   `tracemonkey` only ours 97 → 108 and three `text` agreements, so the guard is right and not
   enough.
3. **With the shape a set-apart equation has** — `set_apart_equation_shaped`, which is
   `formula_shaped` with exactly C140's three blockers relaxed and nothing else: a bracket is a
   mark rather than a mis-decoding, there is no 90-character cap (a GAN objective is longer than a
   line of prose), and one unknown long word is a name (`pdata`) while two make a sentence. The
   mis-decoding marks (`<>?$%&{}\\`) stay disqualifying, and a line at a hanging indent's edge is
   excluded — it is an entry's continuation, not a display (the first build read a bibliography's
   `5(2), 157–166.` as a call). **`formula` 80 → 88 rows, 73 → 81 agreed** (97.6% precise, recall
   61.4%), **`text` agreed 2169 → 2172**, ours 1603 → 1610.

**The refusal, and what it is worth.** Build 3's cost is four documents and five one-sided rows:
`math_batchnorm` `differs` 97 → 98; `math_gan` 70 → 71 and only ours 88 → 90; `math_layernorm`
76 → 78 and 72 → 73; `math_seq2seq` only ours 59 → 60. Every new formula is a real display — `σ`,
`μ`, `E`, `Var`, `tanh`, `V(G, D)` — so this is not a misreading, it is the row count: eight
`formula` agreements and three `text` ones bought with five rows the reference does not have.
Refused and reverted byte-identical; patch kept at `/tmp/c142-display_cut.patch`. The accept would
be the owner's call, as C141's was, and it is a much smaller argument than C137's.

**Why the rows are structural.** Our line builder sets several displays on **one baseline**.
`math_layernorm` page 2's cut line holds **three** equations (`ali = σ… μli = … σil = …`) on one
printed line at y ≈ 402, and the row cut had already run through the 2 em gaps between them before
`paragraphs_in` joined the runs back; so one cut earns one agreement, and the paragraph it came out
of stops agreeing. The same shape on `math_gan` page 4, `math_batchnorm` page 1 and `math_seq2seq`
page 13. The position is right; the line is too wide. **C143 then measured what is on the key's side
of that line, and it is not three items:** the reference holds one `formula` there, its text
carrying all three parts, so the split is right about the page and finer than the key.

**Checks.** `pdfextractor-layout` **80 + 6 green** on all three builds; the ratchet refused each
with the lines quoted above; after `git checkout -- crates/layout/src/lib.rs` the tree is
byte-identical to `9542979`, whose ratchet passes 16. Nothing pushed.

**What the next cycle can take from this.** The merge, not the label: split a line at the gap the
page sets between two displays, so a line holding three is three items. Build 3's numbers are the
price of the cut; **C143** built the split and found what the key does with the three parts.

## C143 — the split, and what the key does with three parts (2026-12-08)

**Why.** C142 closed with the merge named as the whole of its residual cost, and the round's first
item for a round 6 was the split: break a line where the page breaks it, so three equations set on
one baseline are three items.

**The geometry, first.** `math_layernorm` page 2's merged line is one printed line at y ≈ 402 with
the three parts at x **155.05**, **250.87** and **341.73** — gaps of ~21 pt, 2.1 em at 10 pt — and
the equation number `(2)` at x 492.4. The row cut already runs through those gaps (`RUN_GAP_EM` =
1.5 em); `paragraphs_in` was joining the runs back on their shared baseline.

**The build.** C142's position cut, plus a line-assembly rule: two runs are not joined when the gap
between them is at least 1.5 em and both carry an equation (`carries_equation`), so a display the
page sets beside another is a line of its own. A number the display carries is no equation and stays
with the equation it numbers. With both rules the three parts become three `formula` items.

**The measurement.** `formula` 80 → **101** rows and 73 → **86** agreed (97.7% precise, recall 55.3%
→ 65.2%), `text` agreed 2169 → **2172**; and the ratchet refused it on four documents —
`math_batchnorm` `differs` 97 → 98 and only ours 69 → **73**, `math_gan` 70 → 71 and 88 → 90,
`math_layernorm` 76 → 78 and 72 → **77**, `math_seq2seq` only ours 59 → 60: **12 one-sided rows and
4 differing rows**.

**What the split found, and what it corrects in C142.** The split reads the page right and lands its
target — page 2 now holds `¯ali = σgilil (ali − μli)`, `μli = x∼P (x)E [ali]` and
`σil = √x∼P (x)E [(ali − μli)2] (2)` as three items at y 386.3–419.2 where it held one. **The
reference holds one item there too**: a single `formula` at t 394.1–420.5 whose text carries all
three parts. So the finer reading is two rows the key does not have, and only one of the three can
agree. C142 recorded "three reference formulas" on that page; that was the page's total formula
count, not this line's, and the sentence above it is corrected. **The residual cost of the position
cut is the answer key's tolerance for a merged display, not our line builder.**

**The refusal.** Thirteen `formula` agreements and three `text` ones for twelve one-sided rows and
four differing rows in four documents: a held number falls, so the build is revoked byte-identical —
C142's patch and the split kept together at `/tmp/c143-display_split.patch` (137 lines), which the
ratchet will accept only as a deliberate `CORPUS_BASELINE=update`.

**Checks.** `pdfextractor-layout` **80 + 6 green** with both rules; the ratchet refused it with the
lines quoted above; after `git checkout -- crates/layout/src/lib.rs` the tree is byte-identical to
`4dcc2ec`, whose ratchet passes 16. Nothing pushed.

**What this leaves.** The `formula` family now stands where `list_item`'s did after C140: the
reading is better on both sides of the panel (`formula` 86 of 132 against 73, `text` +3) and every
rule that reaches it costs one-sided rows, because the comparison's key merges what we read apart.
What is left is the owner's accept decision, not another predicate.

## C144 — the code listing, counted (2026-12-08)

**Why.** The round's second item is the column-by-column block order, and C135 named its first
prerequisite: the block the reference puts before `tracemonkey`'s caption is the right column's code
listing, which our reading holds only as paragraph fragments. This cycle counts what that block is
worth before anything is built.

**What the reference has.** `code` is the one Docling label we never emit, and the corpus's
reference holds **88** of them in three documents: `README` **84**, `tracemonkey` **3**, `drawing`
**1**. But **85 of the 88 carry `prov: []`** — no page and no box — so no reading of ours can pair
them at all: the panel has no `code` row, the report's "items no row answers at all" census (503)
excludes them for the same reason, and `drawing`'s one is not even a listing (a Russian news digest
the reference calls code). **Three items can ever be scored**: `tracemonkey` page 2 (one, lines 1–6
at x 317–505, y 72.8–130.0) and page 3 (two), each a numbered listing the reference holds whole.

**What we hold there.** All three sit inside one of our paragraphs. Page 2 shows the shape: lines
3, 5 and 6 are paragraphs of their own at x = 317 (`5 primes[k] = false;`), while lines 1, 2 and 4
are spliced into the left column's prose — the row `Every compiled trace contains all the guards
(checks) required4 for (v…` is the sentence and the listing's line 4 on one baseline. So the block
is neither missing nor read: it is cut by the page's gutter and rejoined by `paragraphs_in`, which
is C132's lane problem exactly.

**Why no build is taken.** Reaching those three needs the lane that cuts them from the column, and
C132/C133 measured it: `math_batchnorm` rows only ours 69 → **81** and 69 → **79**, `math_seq2seq`
59 → 60, `tracemonkey` −4 items and 1.2 points of order; C134's gated lane costs 0.7 points of
`tracemonkey` order instead. Three placeable agreements do not pay for either, so item (2)'s
prerequisite closes as **priced, not built**.

**A second reason, and the plumbing it would need.** `Run` carries `font_size`, `bold`, `rotated`,
`row` and `cut` — **no face** — so a monospaced-listing rule is not available where the paragraphing
decides. The face is known to the parser (`/BaseFont` is read, and `standard14::face` recognises
Courier), but carrying it to the layout is new plumbing across two crates for the same three items.

**Checks.** Read-only: no source changed, the tree is byte-identical to `58595d2`, nothing rebuilt
and nothing pushed. Every figure above is read off the committed references and the C115 reading of
the three documents.

**What this leaves for the plan.** The ordering half of C17a remains a **quality** item — the
caption has nothing to follow only because the listing is fragments — and its panel value is three
agreements, not the 88 the label suggests. The next item with a real number behind it is
`list_item`'s remainder: `math_layernorm`'s merged bibliography and `irs_f1040`'s 34 form labels.

## C145 — the bibliography's hanging indent, split by its returns (2026-12-08)

**Why.** `list_item`'s remainder: `math_layernorm`'s **32** reference entries on pages 11–12, every
one read as a paragraph. The census shows why C141's pass could not reach them. The entries stand at
x = 108 with their continuations at 118, and our paragraphing **broke on that 108 → 118 indent**, so
each paragraph began with the previous entry's tail and swallowed the next entry's first line:
`'networks. In NIPS, 2012. Geoffrey Hinton, Li Deng, Dong Yu, Georg…'`. `hanging_edge` could not help
because it is C57's reading of a leaf that is **one** entry, and a bibliography's page is thirty.

**The shape, and what separates it from the other one.** A leaf whose lines return to its edge from
one indent is a run of entries; the line that comes back to the edge begins the next entry, and that
shift is *negative*, which no indent rule reads. Geometry alone cannot tell it from a paragraph whose
neighbour is indented on its first line — both are edge, indent, edge — so the discriminator had to
be **repetition**: exactly one return is the paragraph shape (`a_first_line_indent_starts_a_paragraph`
holds that), no return is C57's single entry (`a_bibliography_entry_keeps_its_continuation` holds
that), and two or more is a run.

**Three builds, each measured.**

1. **The multi-entry leaf, with no content test.** `list_item` 153 → **185** rows and 105 → **154**
   agreed (85.0% precise, recall 34.9% → 51.2%), `text` agreed 2169 → 2148. Refused on **five**
   documents: `math_gan` `text` 67 → 48 and order 93.662% → 93.471%, `math_seq2seq` only ours
   59 → 75 and `differs` 80 → 84, `tracemonkey` only ours 97 → 121 and `differs` 144 → 150,
   `arxiv_attention` −1, `math_layernorm` −1.
2. **+ the leaf must read as a reference list** (three of its edge lines with an author list's comma
   and a year). `list_item` 171 / **133** (83.2%), `text` 2154; two documents worse — `math_gan`
   and `math_seq2seq`.
3. **+ a reference list keeps continuations of any length** (`Hanging.entries`, so the `wrapped`
   guard C57 needs for two short labels does not apply). `list_item` **184** rows / **136** agreed
   (84.5% precise, 45.2% recall), `text` agreed 2152; **one** document worse — `math_gan` `text`
   67 → 50.

**Why the last one is refused, and where its cost is.** In `math_gan` the new paragraphing puts the
**algorithm's steps** (`Sample minibatch of m noise samples…`, `Update the discriminator by
ascending…`), a crop label (`d)`) and the advantages prose (`Learned approximate inference can be
performed…`, `Efficiency improvements: training could…`) each on its own line at one edge, and C141's
reference-list pass then reads those runs as entries too: 43 `list_item` items against the
reference's 41, where the reference calls that text. So the cost is not the paragraphing but
**C141's pass reaching runs it was never measured on**, and the +31 agreements it earned elsewhere
are real. A held number falls, so the build is reverted byte-identical; the patch is at
`/tmp/c145-hanging-list.patch`.

**Checks.** `pdfextractor-layout` **80 + 6 green** on all three builds and after the revert, both of
C57's and C128's pinned shapes among them; the ratchet refused each with the lines quoted; the tree
is byte-identical to `b4f6888`. Nothing pushed.

**What the next cycle should take.** The gate belongs on C141's post-pass, not on the hanging edge:
require the run to stand under a reference heading, or to reach the page's right margin as a set of
entries does, so a page's algorithm steps and its advantages list stay prose. Build 3's numbers are
what that gate has to keep.

## C146 — what the pass costs on the new paragraphing, isolated (2026-12-08)

**Why.** C145 named the gate as the next cycle's opening measurement, but the first question is
which of the two rules the `math_gan` loss belongs to. So the cycle isolates them: C145's hanging
split alone, with C141's reference-list pass switched off.

**The isolation.** `reference_list`'s loop short-circuited (`take(0)`) over C145's patch, and the
ratchet run: `text` agreed **2176** — seven better than the accepted baseline's 2169, and **no
document reads worse** (the only two refusals are `arxiv_attention` and `math_seq2seq`, and both
only because the pass is off: `list_item` recall 10 → 0 and 25 → 0). `list_item` falls to 116 rows /
70 agreed for the same reason. **So the hanging split is a pure gain on `text`, and the whole of
`math_gan`'s loss is the pass's behaviour on the new paragraphing.**

**The pair, and why it cannot be split.** C145's build 3 over the pass: `list_item` 153 → 184 rows /
105 → **136** agreed, `text` 2169 → 2152 with `math_gan` the only document worse. `math_gan`'s own
**character agreement stays 100.0%** and its rows go 192 → 206: every character the reference holds
is still read, and 17 `text` pairs became `list_item` ones. And the split cannot land alone: with
the pass off, `list_item` returns to 116 / 70, which un-earns C141's accepted 153 / 105.

**The refusal, and the decision it leaves.** The pair is +31 `list_item` agreements for −17 `text`
agreements with math_gan's characters intact — a trade the ratchet holds, so it is **refused and
reverted byte-identical**; C145's patch stays at `/tmp/c145-hanging-list.patch` and is the build an
accept would take. The `list_item` family now couples two rules, and the question for the owner is
the pair, not the hypothesis.

**Checks.** `pdfextractor-layout` **80 + 6 green** with the patch and with the pass short-circuited;
the three ratchet runs quoted (C145's builds 1–3 and this isolation); tree byte-identical to
`a30b3c5` after `git checkout --`, `documentation_test` unaffected, nothing pushed.

## C147 — where the pair's text loss is, and why a gate cannot reach it (2026-12-08)

**Why.** Round 6's closure named C146's isolation as the next thing to build: exclude the pass from
pages that are not reference lists, keep the bibliography's relabels, and take `text` **2176** with
no document worse. The first question is what a gate could even change, so the cycle measures
where the pair's −17 sits, item by item, before building one.

**What the gate cannot be.** A printed marker would have been ideal, and the corpus has none: of
the reference's `list_item`s, **0** begin with `[n]` in any document — `arxiv_attention` 43,
`math_seq2seq` 29, `math_layernorm` 32, `math_gan` 41, `tracemonkey` 39, `irs_f1040` 34, all prose
beginnings, because Docling strips the enumeration. `math_gan` is the one document whose entries are
printed `[2] Bengio…` *in our own reading*, so a bracket test would keep that page and lose
`arxiv_attention`, `math_seq2seq` and `math_layernorm` entirely.

**Where the pair's items move.** Page by page, `math_gan` at HEAD against the pair: pages 1–6 are
**identical** (`paragraph` 6/6/16/19/14/8, the five `list_item`s on page 4, the two `formula`s).
Page 7 goes 30 → 27 `paragraph`s, page 8 **3 → 18 `list_item`s and 27 → 7 `paragraph`s**, page 9
**2 → 17 `list_item`s and 18 → 0 `paragraph`s**. The reference's own page 8 holds 18 `list_item`s
and 2 `text`, page 9 holds 16 and none — so the bibliography is read item for item, and the 40 new
items on one page are the only structural change in the document.

**Why the 17 is not a label effect.** `label_group` folds `paragraph`, `text`, `code` and
`reference` into one group, so a paragraph read as `text` is *not* a lost agreement (C137's note in
`diff.rs`). Re-pairing the reference's 70 `text` items by place over both readings answers **58** of
them with a body-labelled block in *both* — the same rows unmet in both — so no word moved and no
row changed owner. The fall is therefore produced by the comparison's document-wide sequence
alignment reacting to four hundred extra items' worth of change on page 8, not by the reading.

**So the accept question stands as C146 put it**, with one correction to how the next cycle reads it:
a gate on `reference_list` cannot recover those 17 rows, because they were never a labelling
mistake. What the next cycle should measure is the alignment itself — `pair_by_place` runs *after*
the order alignment, and a 40-item insertion on one page is the case that keeps it from re-joining
what it should.

**Checks.** Read-only: two readings compared item by item (`/tmp/c146/out` at HEAD, `/tmp/c145/out`
from C145's build 3), the reference's `list_item` markers counted in six documents, no build, no
patch, tree unchanged at `2d0af0e`.

## C148 — where the 17 are: the reference's own fragments, on the wrong pages (2026-12-08)

**Why, and what it refuted first.** C147 put the pair's −17 on the comparison's document-wide
alignment and named confirming that against the aligner as the next job. The code refutes it before
any measurement did: `align` is a full global DP over up to `MAX_BLOCKS` **2,000** blocks and
`MAX_ROWS` is **2,000**, so math_gan's 194 blocks are never truncated, and a global optimum's prefix
(for pages 1–6, identical in both readings) cannot move because of items inserted later on page 8.

**The measurement.** A temporary dump in `compare_document` — `PDFEXTRACTOR_ROW_DUMP`, printing every
row whose reference side carries a `text` item — run for `math_gan` at HEAD and with C145's patch, and
reverted after:

- **48** such rows in both readings, and they are the *same* 48 rows.
- **26** reference `text` items carry `prov` pages **3 and 6** while standing on a row our reading
  places on another page — Docling's own fragments of bibliography entries, split off and given the
  wrong page. They span **eleven** rows: six on page 8, three on page 9, and one each on pages 4 and 7.
- At HEAD our block on the page-8/9 rows is `paragraph@8` / `paragraph@9`, the body label group, so the
  fragments on them count as `text` agreements. Under the pair the same block is `list_item@8` /
  `list_item@9`, a different group, so the same fragments become *answered and not agreed*.

**Where the other nine go.** Twenty-six fragments and a loss of seventeen means nine never move, and
`label_scores`' own rule says which (a reference item is agreed when *any* block of ours on its row
shares its grouped label), so both dumps re-read row by row give:

| our row's page | fragments | agreed at HEAD | agreed under the pair |
| --- | --- | --- | --- |
| 4 | 2 | 2 | 2 |
| 7 | 2 | 0 | 0 |
| 8 | 15 | 15 | 4 |
| 9 | 7 | 6 | 0 |
| **total** | **26** | **23** | **6** |

23 − 6 is the ratchet's 67 → 50 of the reference's 70, and the nine that do not move fall in two
shapes:

- **Six stay agreed because the pair never relabels their row.** Two are page-6 fragments in page 4's
  "Note that the training objective…" paragraph, and four are page-3 fragments in the `paragraph@8`
  row whose own words are just `z`, a table remnant our reading leaves as a paragraph. Neither block
  is a bibliography entry — page 4 carries no reference list, and a lone `z` is not an entry — so the
  pass leaves both as body text and both readings agree on all six.
- **Three were never agreements at HEAD.** The page-7 entry's two fragments stand in a row already
  labelled `list_item@7` — `looks_like_an_entry` takes it at HEAD — and Smolensky's page-9 fragment
  stands in `list_item@9`. Answered and unagreed in *both* readings: in the 26, outside the loss.

The other seventeen sit on the seven rows the pair relabels — Bengio 2, Breuleux 2, Glorot 4, Hinton 2,
LeCun 3, Tieleman 3 and the single `O` row. That is where the "seven" came from: it was the number of
rows the relabel reaches, not the number of rows carrying one of the 26.

**The rows the pair re-cuts.** The recut moves fragments between rows without making or losing one:
page 8's six fragment rows become five (the `O` row is gone, and the only run that grew is Breuleux's
2 → 3, which is where the arithmetic puts it), and page 9's three become four (3 / 1 / 3 →
3 / 1 / 1 / 2, the three-fragment run now on the Rezende row). Page 8 carries 15 fragments either way
and page 9 seven, so the regrouping itself costs nothing: the seventeen are the same items, read on a
row of the other label group.

**The correction, and why it matters.** C147's inference was wrong: the loss is neither the alignment
nor the reading. It is seventeen reference fragments the key labels `text` on the wrong page, and our
relabel tells the truth about them. Nothing on our side recovers them except keeping a wrong label.

**What that does to the accept.** The pair's cost is now accounted item for item: +31 `list_item`
agreements (35 entries read one to one) against −17 on fragments of those same entries. The ratchet is
right that a held number falls and wrong about what it means, which is the strongest form the case for
the pair can take.

**Checks.** Two corpus runs with the dump (26 s each, `/tmp/c148-head.dump` and `/tmp/c148-pair.log`),
then both stored dumps re-read row by row under `label_scores`' rule for the table above (no new build,
no probe), probe reverted, tree byte-identical to `d422891`, `documentation_test` 4 passed after the
record, nothing pushed.

## C149 — the `list_item` pair lands, on the owner's accept (2026-12-08)

**What landed.** The owner took the accept round 6 left open, so C145's build — `/tmp/c145-hanging-list.patch`,
73 insertions and 14 deletions in `crates/layout/src/lib.rs` — re-applied clean to `65df38d`
(`git apply --check` first, then `git apply`), and the baseline was rewritten from the run it produced
with `CORPUS_BASELINE=update`. This is the repository's second deliberate accept after C141, and the
first whose cost was accounted item for item before the decision (C148).

**The panel, as the corpus report prints it.** `list_item` **184** rows / **136** agreed of the
reference's 301 — 84.5% precise, **45.2%** recall, from 153 / 105 (80.8%, 34.9%) — and `text`
**1,559** / **2,152** of 2,919 — 73.7%, from 1,603 / 2,169 (74.3%). The reference's own answered count
is **unchanged at 2,586** for `text` and **rose by one** for `list_item` (275 → 276), so nothing the
reference wrote lost its row: the whole `text` loss is agreement on items still answered, which is the
distinction a fragment accounting has to make.

**The trade, against C148's count.** +31 `list_item` agreements for −17 `text` ones, and the seventeen
are the fragments C148 named: of the 26 reference `text` items carrying `prov` pages 3 and 6 on rows
our reading places elsewhere, 23 agreed at HEAD and 6 under the pair; the nine that do not move are
six on rows that stay body text and three already `list_item` at HEAD (C148's table). The rest of the
panel's move is our own counts: `text` loses 44 blocks (1,603 → 1,559) because the hanging split reads
a library's leaf as a run of entries rather than of lines, and 31 of them are the new `list_item`s
(`oursAnswered` 130 → 161, `oursAgreed` 105 → 136).

**What the baseline diff says.** 29 lines in 2 documents, each an improvement or the accepted relabel:

- `math_gan`: rows 218 → 206, `differs` 70 → 47, `contained` 14 → 36, only ours 88 → 77, only the
  reference 11 → 10, `joined` 8 → 6; characters 99.968% → **99.978%**, order 93.66% → 93.71% over
  115 pairs (from 112). Its `list_item` 13 / 10 → 43 / 40 agreed and its `text` 67 → 50 — the corpus's
  one document worse on `text`, and the seventeen are those.
- `math_seq2seq`: rows 327 → 325, only ours 59 → 57, `list_item` 26 → 27 ours / 25 → 26 agreed, `text`
  ours 160 → 157.
- Nothing else moved: headings 227 of 234, `tracemonkey` order 85.2% of 183 matched blocks, and
  `formula`, `caption`, `table`, `section_header` identical to the digit. Census 503 → **502**, one
  fewer unanswered reference `list_item`.

**What it closes.** Round 6's first accept decision: `list_item` is no longer a held row waiting on an
owner. What remains of it is `irs_f1040`'s 34 form labels (C123: −0.5 agreement and −1.7 order to
close) and `math_layernorm`'s merged bibliography, both already refused by measurement. The `formula`
split stays blocked on the same decision it was, with its patch kept.

**Checks.** `git apply --check` clean, one corpus run with `CORPUS_BASELINE=update` (**16 passed**, 26 s)
that rewrote `test-data/golden/compare-baseline.json` (29 lines, 2 documents), a plain run over the
written file (**16 passed**), `pdfextractor-layout` **80 unit + 6 corpus**, `pdfextractor-ui` **139 + 5
+ 1 + 7 + 16** (its compare-mode suite among them), `documentation_test` **4 passed** after this
record. Nothing pushed.

## C150 — the order number's loss is the comparator's append, not the reading (2026-12-08)

**Why, and what it measured first.** Round 7's second item is the column-by-column block order,
C17a's ordering half, and C144 priced its prerequisite — `tracemonkey`'s code listing — at three
placeable agreements against a lane that costs 10–12 one-sided rows. Before paying that, the cycle
asked *where* the order score loses. A temporary `PDFEXTRACTOR_ORDER_DUMP` in `matched_order` printed
every discordant pair-of-pairs (both blocks' pages, our label, the clipped text) for the whole corpus,
run once (28 s) and reverted:

- **9,531** discordant pairs over 61 documents, and the pages say the loss is not inside a page: the
  eight largest signatures on `tracemonkey` are one page-7 block against pages **8, 10, 13, 9, 7, 14,
  11, 12** — 2,280 of its 2,468 — with pages 8–14 standing *after* page 7 in the reference's body
  (its runs are 1 → 14, in order) but *before* it in the pairs.
- The cause is `blocks()`: items the body tree never reaches — a figure's axis labels, a caption
  inside a picture group — are **appended at the end**, after every page. The reference holds 209 such
  texts in `tracemonkey` (of 471), 293 in `math_layernorm` (of 487), 348 in `arxiv_attention`, 173 in
  `math_seq2seq`, 31 in `math_gan`. Each appended item pairs by identical words, and every pair it
  makes crosses every pair whose block of ours stands before it. Measured by index against the walked
  block list: **96.3%** of `tracemonkey`'s discordant pairs have an appended item on the early side,
  **97.9%** of `math_layernorm`'s, 100% of `math_gan`'s, `drawing`'s, `calibre_demo`'s and `README`'s,
  95.3% of `math_batchnorm`'s, 80.5% of `arxiv_attention`'s, 75.5% of `math_seq2seq`'s — against 6.2%
  of `irs_f1040`'s, the one form whose items the tree reaches.

**The build.** Insert an unreached item where its own box says it stands: the first block standing
after it on its page (or the first of a later page) is where it goes, keyed by `(page, top, left)`,
after an equal place so the reference's array order survives; a block with no box, or one standing
after everything, stays at the end. Nothing in the reading changes.

**What it did to the order score, and why it was refused.** Order rose in **eight** documents and fell
in **none** — `tracemonkey` **85.2% → 98.6%**, `math_layernorm` 85.1 → 99.5, `math_seq2seq` 94.4 →
99.3, `math_batchnorm` 94.4 → 99.7, `arxiv_attention` 95.8 → 99.2, `math_gan` 93.7 → 98.3, over 1,713
matched blocks (from 1,708) — and the ratchet still refused it, in five documents:

- `irs_f1040`: rows only the reference 23 → 25, `text` answered 438 → 436, agreed 315 → 311.
- `math_batchnorm`: rows only ours 69 → 72 (19 a piece of one reference item), `text` answered 110 →
  109, agreed 105 → 104.
- `math_layernorm`: `text` answered 354 → 353.
- `math_seq2seq`: rows only the reference 26 → 27, `caption` agreed 3 → 2, placed 10 rows for 12 items
  → **2 rows for 2 items**.
- `tracemonkey`: rows only the reference 79 → 82, `text` answered 275 → 268.

The losses are the alignment's, not the reading's: an item that stood at the end paired there by its
words alone, and standing among the body text the sequence DP pairs it differently — the seven
`tracemonkey` reference items it stops answering are that, and the placed collapse on `math_seq2seq`
is `place_letterless` no longer finding those rows alone. Fifteen of sixteen corpus tests passed; the
report's own line names the five.

**Refused and reverted byte-identical** (`git checkout -- crates/ui/src/diff.rs`; `git status
--porcelain` empty at `753646b`), the probe with it. The corpus passes 16 again on the reverted tree.

**What it leaves.** The order number is not measuring our column order first — it is measuring where
the comparator put items the reference's tree forgot — so C144's listing cannot be the lever for it,
and the listing stays priced at three items and unbuilt. Two ways forward, both needing the record
rather than another predicate: order *the score's pairs* by box while the compared sequences stay as
they are (a measurement change, so the owner's, beside `formula`'s accept), or find a rule that puts
the forgotten items in place without changing what the alignment is offered (an insertion that leaves
the DP's sequence alone). Neither is taken here; this cycle's work is the cause, priced.

## C151 — the `formula` split lands, the last measured accept (2026-12-08)

**Why.** Round 6 closed with two measured builds waiting on the owner; C149 took the first, and this
cycle took the second, which had waited since C143. The patch is
`docs/history/patches/c143-display_split.patch` (kept in the tree from this cycle on, not in `/tmp`).

**The build, and the one rebase hunk.** It re-applied to `f369fe5` with a single compile error: its
`display_equation` reads `hanging.edge`, because C149's landing turned `hanging_edge` from a bare
`f64` into a `Hanging`. One line, `(line.bbox[0] - edge.edge)`, and the rest applied as written.

**The refusals, measured before the accept.** The ratchet named four documents, exactly C143's cost:

- `math_batchnorm`: `differs` 97 → 98, rows only ours 69 → 73 (18 of them a piece of one item of the
  reference's).
- `math_gan`: `differs` 47 → 48, rows only ours 77 → 79 (22 pieces).
- `math_layernorm`: `differs` 76 → 78, rows only ours 72 → 77 (23 pieces).
- `math_seq2seq`: rows only ours 57 → 58 (16 pieces).

**What the accept bought, as the panel reads it.** `formula` 80 → **101** rows and 73 → **86** agreed
of the reference's 132 — 65.2% recall, 97.7% precise — with `math_layernorm` 22 / 20 → **32 / 25**,
`math_batchnorm` 4 / 4 → **11 / 8**, `math_gan` 2 / 2 → **5 / 5** and `math_seq2seq` 10 / 7 → 11 / 8.
`text` moved 1,559 → **1,567** ours and 2,152 → **2,155** agreed. The reference's unanswered `formula`
items fell **59 → 46**, and the census with them, 502 → **487**. Notation rows rose with the labels
(`math_layernorm` 20 → 25, `math_batchnorm` 4 → 8): the split reads a display's parts as the
reference's own notation does. The cost, in full, is the four documents' one-sided pieces — the key
holds one item where the page sets three parts, which is C143's measurement and not a misreading.

**Checks.** `pdfextractor-layout` **80 + 6**, `pdfextractor-ui` **139 + 5 + 1 + 7 + 16**, the corpus
**16 passed** with `CORPUS_BASELINE=update` and **16 passed** again over the written file.

## C152 — the order score stops reading the comparator's append (2026-12-08)

**Why.** C150 measured that 96–100% of the order score's discordant pairs over most documents came
from `blocks()` appending the reference items its tree never reached *after every page*, and refused
the build that inserted them because it cost five documents' rows.

**The change, and what it does not touch.** `matched_order` now reads the reference's side in its
tree's order, except for the blocks the tree never reached: those take a rank at the place their own
boxes name (`display_ranks`, keyed by page, top, left, after an equal place). Our side keeps its own
body order — re-ranking it by boxes would replace the reading with the geometry — and the compared
sequences, the alignment, the rows and both readings are untouched. This is a correction to what the
score reads, not to what either reading did, and it is taken on the owner's decision like an accept.

**The score.** Seven documents rose and one fell:

| document | order | note |
| --- | --- | --- |
| `tracemonkey` | 85.2% → **98.6%** | the C150 crossings, gone |
| `math_layernorm` | 85.1% → 99.0% | 197 → 204 pairs |
| `math_batchnorm` | 94.4% → 98.5% | 110 → 117 pairs |
| `math_gan` | 93.7% → 98.8% | 115 → 118 pairs |
| `math_seq2seq` | 94.4% → 97.8% | 193 → 194 pairs |
| `arxiv_attention` | 95.8% → 99.2% | |
| `q3_review` | 91.6% → 100.0% | |
| `irs_f1040` | 96.832% → 96.733% | five crossings, all on page 2's form cells |

That last line is the cost, and it is the honest one: `irs_f1040`'s unreached items are 500-odd form
cells and their dotted leaders, which the reference's tree never orders at all — the score now reads
them where their boxes stand instead of after the page, and five pairs of pairs disagree that they
did not before. No row, label or character moved with it: the baseline diff is one `order` line per
changed document.

**Checks.** `cargo build --workspace` 0 warnings, the corpus **16 passed** with the update and **16
passed** plain, `pdfextractor-layout` **80 + 6**, `pdfextractor-ui` **139 + 5 + 1 + 7 + 16**,
`documentation_test` 4 passed after the records. The two patches landed this cycle are archived under
`docs/history/patches/` with their status.

## C153 — the order loss left after the fix is the readings' own, and the figure order is refused (2026-12-08)

**Why.** C152 took the comparator's append out of the order score and seven documents rose, but
`tracemonkey` still reads 98.6% — 239 crossings over 183 pairs. This cycle asks what the residual is,
and whether the reading side has a cheap way to take it.

**The map, measured read-only.** The order probe re-run over the corpus after C152 names **2,955
crossings across 16 documents**, spread as:

| document | crossings | of them letterless |
|---|---:|---:|
| `drawing.docx` | 762 | 196 (26%) |
| `calibre_demo.docx` | 509 | 0 |
| `math_seq2seq.pdf` | 408 | 0 |
| `FloatingPictures.doc` | 257 | 2 |
| `tracemonkey.pdf` | 239 | 0 |
| `math_layernorm.pdf` | 207 | 0 |
| `irs_f1040.pdf` | 165 | 0 |
| `arxiv_attention.pdf` | 116 | 0 |

By the labels of the pair: **headings 1,183 (40%)**, tables 633 (21%), pictures 340 (12%),
paragraph against paragraph 384 (13%). It is not one artifact but the page assembly's own order
against Docling's — every document's remaining loss is here, and no single build closes a quarter of
it.

**The build, and its refusal.** `tracemonkey`'s crossings are figures: our page 2 sets the drawing
first, the reference sets it after a paragraph. So the build places each picture where its own top
falls among the group's blocks instead of before every line of the group. Refused:

- `tracemonkey`: order **98.565% → 98.415%**, rows that differ 144 → **148**, `list_item` agreed
  8 → **7** of 39, `picture` answered and agreed 5 → **4** of 7 — the one figure moved is one the
  reference does state first.
- `math_layernorm`: order 99.000% → **98.995%**, rows only ours 77 → 78.

The reference's convention is the one we already had: a figure introduces the text after it. The
crossings where a picture is involved are pairing differences (any figure pairs with any figure on
the page), not placement. Reverted byte-identical.

**What this settles.** The comparator's half of C17a is done (C152); the reading's half is a
column-model question whose first candidate is priced and refused, and whose remaining loss is
headings and tables — 40% and 21% of 2,955 — not pictures. The plan's item (2) has no comparator
artifact left in it, and no cheap reading-side build either.

**Checks.** Layout **80 + 6** with the build in place, the corpus **15 passed, 1 failed** on the
build's two documents (the refusal), and after the revert `git status` clean. No source change kept.

## C154 — the `.doc` conversion cache lands (2026-12-08)

**Why.** The plan's last open item, and the one thing left that only the owner could decide: C116
priced it at the whole 13.12 s of the corpus's legacy time after the first run, and held it because it
puts extracted text at rest. The owner asked for it.

**Where it lives.** Under the platform cache directory, never beside the documents: `$PDFE_CACHE_DIR`
when set (an empty value turns the cache off), else `$XDG_CACHE_HOME/pdfextractor/bridge` or
`~/.cache/pdfextractor/bridge` on Linux, `~/Library/Caches/pdfextractor/bridge` on macOS, and
`%LOCALAPPDATA%\pdfextractor\bridge` on Windows.

**How long it persists.** An entry unused for **30 days** is removed by the next entry written, and the
directory is held to **512 MiB**, oldest-used first; a hit refreshes the entry's age, so a document in
regular use never expires. Age is housekeeping rather than correctness: the key is the document's own
bytes, so an edited document is a different entry and an unedited one is the same conversion.

**What the key is.** SHA-256 over a version marker, the target extension, the LibreOffice program's
path, size and mtime, and the input's bytes — the path is not in it, so the same document in two
folders is one entry, and an upgraded LibreOffice misses rather than serving a package it did not
write.

**The measurement, four `.doc` in one run** (debug CLI, `--ocr never`, the same folder each time):

| run | wall | entries |
| --- | ---: | ---: |
| cold cache | **7,589 ms** | — |
| warm cache | **2,951 ms** | 4 |
| no cache at all | 7,555 ms | 0 |

**4,638 ms off — 61%** — and the 2.95 s that is left is the DOCX parse the bridge always had. A cold
run with the cache enabled costs the same as a run without it (7,589 against 7,555 ms, the difference
being the copy into the cache).

**The reading is unchanged.** The four documents' JSON and Markdown output compared with `diff -r`
cold, warm and cacheless: identical. The corpus ratchet is the other half: `corpus_report_test`
**16 passed**, and two runs of it with the cache in the environment differed only in the timing line.
That harness now hands the CLI a cache directory inside its own scratch directory, so a conversion an
earlier run cached is never what a run measures, and a test never fills the user's cache.

**What it does and does not do.** It stores the converted package, not our reading: the writer, the
labels, the order and the character counts are recomputed from the same DOCX every run, so no
improvement or regression can hide behind a hit. Entries are written to a name of their own and
renamed into place, so a reader never sees half a package; pruning only removes what is old, and a
conversion that failed is never stored.

**Checks.** `pdfextractor-formats` **31 passed** (three new: reuse for the same bytes and a miss for
edited ones, pruning by age and by size, the directory's resolution); the corpus **16 passed** cold and
warm; `legacy_batch_test` **2 passed** (its runs switch the cache off, or the LibreOffice starts it counts
would be zero on a machine with a warm cache); `documentation_test` green with the plan's suite count
moved to 1,513.

## C155 — round 7's first target: twelve headings that carry the line under them (2026-12-08)

**Why.** Round 7 opened on the largest held gap that a build can reach: `section_header` is
**235 rows / 186 agreed of the reference's 220**, and the panel's heading count **227 of 234**.
This cycle finds what the 34 unagreed items are, read-only, so the round does not start on a guess.

**Method.** The eleven documents with any unagreed heading converted with `--ocr never` into
`/tmp/c155-out` (11 of 11 written), then every `section_header` item of each committed reference
matched by normalised text against our reading, and each miss classified by where its words are for
us.

**The four classes.**

- **6 titles.** The reference labels a paper's title `section_header`; we label it `title`
  (`attention is all you need`, `generative adversarial nets`, `layer normalization`, …). A naming
  difference, and the one the ratchet's `title` row already records.
- **12 swallowed lines.** Our heading carries the paragraph after it: `3.1 Traces Type
  specialization.`, `3.3 Blacklisting Guard`, `4.1 Nesting Algorithm the call, and side exit if the
  prope…`, `5.1 Optimizations Tag JS Type Description…`, `6.2 Trace Stitching In some cases…`
  (`tracemonkey` 8), `4.2.2 Single-Network Classification to be trained when sig…`,
  `Abstract Using mini-batches…` (`math_batchnorm` 3, one of them `references` reading as the
  sentence before it), and arxiv's visualisation heading, whose words we hold with the layer label
  around them. The paragraph that gave the words is then a heading in our reading where the
  reference's is body text — one defect, two rows.
- **8 absent headings.** `drawing` 3 (its Russian headings sit in a table-like area of the DOCX and
  our reading has their words inside other items or not at all), `math_batchnorm` 2, `tracemonkey`
  2 (`8. RelatedWork`, `10. FutureWork` — our text runs the number into the word), `math_layernorm`
  1 (`6.4 …`, absent), and README's one empty string.
- **8 whose words are not the reference's**: `irs_f1040`'s `Form 1040 (2025)` against `Form 1040`,
  `Income` against `U.S. Individual Income Tax Return`, and `dependents` against a checkbox caption;
  `drawing`'s `Ведомости` against `Ведомости и Мазай`.

**The price of the one build this names.** The swallowed lines come from the paragraphing
(`bold_continuation`, `heading_shaped`) and `join_wrapped_headings` after it: a heading that keeps
the lines in its own face and size, and gives the rest back to a text of their own. That is C156's
candidate, with its cost named: the rows of twelve paragraphs change, and the corpus ratchet decides.

**Checks.** A conversion of the eleven documents and a census of both sides' JSON documents. No
build, no suite — nothing changed.

## C156 — the heading that swallows a line is the column splice, not the heading rule (2026-12-08)

**Why.** C155 named the round's first build: twelve reference headings that live inside one of our
headings, and the paragraphs whose words they took. The plan priced it at the paragraphing's
`bold_continuation` and `heading_shaped` rules.

**The build, and its measurement.** Both rules join a heading to a continuation line only when that
line is bold, and a run-in phrase under a numbered heading usually is. So the first build was one
condition: a numbered heading never takes a tail (`split_marker(&prev.text).is_none()`). Layout **80 +
6** passed, the corpus **16 passed** — and the baseline came back **byte-identical**: not one of the
61 documents moved, so the join is not in that rule at all.

**The probe, and what it found.** A dump of the multi-line blocks showed `tracemonkey` page 7's
`4.1 Nesting Algorithm` block:

```
GROUP "Nesting Algorithm the call, and side exi" page 7 lines 12
   8.97pt bold=false [54.0,357.7-556.1,369.2] "4.1 Nesting Algorithm the call, and side"
   8.97pt bold=false [317.0,367.6-556.1,376.6] "reason for the inner tree not to return "
```

The heading and the neighbouring column's line arrive as **one span across the page's width**
(54.0 → 556.1) — the same splice C125 found under `tracemonkey`'s captions, now on a heading. The
run cut cannot see a gap inside one span, and [`TextSpan`] carries a text and a box, not a position
per glyph: there is nothing in the layout to cut at. `3.1 Traces Type specialization.` is the same
shape on one line.

**Refused, reverted byte-identical.** The rule that changes nothing is not kept, and the probe with
it. The price is now named one layer down: a gap inside a span is a `TJ` adjustment, so the split
belongs in the PDF reader, at the same cut the run rules use (1.5 em), and it is a build that
touches the reading of every document with a wide kerning jump — the corpus ratchet decides.

**What this changes in round 7.** The twelve are not a heading defect but the column splice, which
is also C125's reason the five captions cannot be recovered. The round's first item is therefore the
same column model C17a named, and its first slice is the parser's span cut, priced above.

**Checks.** Layout **80 + 6** with the build, the corpus **16 passed** and a byte-identical baseline
(both reverted afterwards), one instrumented conversion of `tracemonkey.pdf`, and `git status`
clean.

## C157 — the lane cut, three thresholds, all refused: the splice is inside one string (2026-12-08)

**Why.** C156 priced the twelve swallowed headings at the PDF reader: a gap inside a span is a pen
jump, so the run should end at it. This cycle built that cut in each operator that can carry the
jump, and measured all three.

**1. A `TJ` offset past 1.5 em ends the run.** The parser's `TJ` arm already reads a wide offset as a
word gap (`SPACE_KERNING`, 0.12 em); at 1.5 em the run was ended instead. Refused: `math_batchnorm`
headings held **19 → 17** of the reference's 19, `math_seq2seq` order 97.821% → **97.1%**, rows moved
in three math documents.

**2. The same cut at 8 em.** A dump of every jump the parser sees shows `tracemonkey`'s at 2–9 em
(90 of them at 3 em, 84 at 5 em) and `math_batchnorm`'s at 2–5 em, so 8 em was tried as the band
above the maths documents' spacing. Refused: `math_gan` rows that differ 48 → **49** and rows only
ours 79 → **83**, `math_seq2seq` order 97.821% → **97.666%**, caption recall 3 → **2** of 5, placed
items 12 → **10**.

**3. A same-line `Td` past 8 em ends the run.** The jump that joins the heading to its neighbour is
not a `TJ` at all (the probe never saw 13 em), so the cut moved to `Td`, which keeps a span open
across a pen move. Refused: `irs_f1040` headings **6 → 5**, the corpus **227 → 226 of 234**, and the
math documents' rows moved again (`math_seq2seq` rows 326 → 336 at 8 em). `tracemonkey` did not move
at all: its headings stood where they were.

**What the three refusals settle.** The heading and the neighbouring column's line are not separated
by a pen move the reader can see in `TJ` or `Td`: they arrive in one shown string, so their gap is a
space or a kerning a producer wrote inside the string, and no rule can tell that space from the
document's own. Docling's finer itemization is not reproduceable from the operators here without
guessing.

**Reverted byte-identical** after each measurement; `git status` clean. Round 7's item (1) is closed
by this: not a heading rule (C156), not a lane jump (C157). The round moves to the eight headings our
reading does not have at all.

## C158 — the eight "absent" headings are six spellings and a title; round 7 closes (2026-12-08)

**Why.** Round 7's second item was the eight reference headings our reading was said not to have:
`drawing` 3, `math_batchnorm` 2, `tracemonkey` 2, `math_layernorm` 1, and README's empty string.
This cycle looks for their words in our reading, read-only.

**What they are.**

- `tracemonkey`'s `8. RelatedWork` and `10. FutureWork`: **ours reads `8. Related Work` and
  `10. Future Work`** as `section_header`. The reference runs the number into the word, and no
  reading should reproduce that.
- `math_layernorm`'s `6.4 modeling binarizedmnist using draw`: **ours reads `6.4 Modeling
  binarized MNIST using DRAW`**. The reference's item is the same heading without its spaces.
- `math_batchnorm`'s `3.1 training and inference with batchnormalized networks`: ours reads `3.1
  Training and Inference with Batch-Normalized Networks` — the reference's own text writes the
  compound without its hyphen.
- `math_batchnorm`'s `Batch Normalization: Accelerating…`: ours is the same words labelled
  **`title`** — C155's six-title class, a naming difference.
- `drawing`'s `Ведомости и Мазай` and `Moody’s …`: our items read `Ведомости` and the Moody's
  sentence as **paragraphs**, with the reference's heading carrying more of the line than its own
  heading line. One of the three, `вкратце`, is genuinely not in our reading.
- README's heading is the empty string on the reference's side.

**So it is not a build.** Six of the eight are spellings where our text is the better one, one is the
title's label, and one word (`вкратце`) does not appear in `drawing`'s reading at all. A rule that
made our headings agree with the reference here would reproduce its typos and truncations — the
opposite of what the row is for.

**Round 7 closes.** Its first item was closed by measurement (C156, C157: the heading that swallows a
line is a splice inside one string, unreachable from the reading side), its second by this census,
and its third — the census tail and the order residual — is carried, priced, into round 8. Nothing in
the round landed a code change, and the panel stands where C154 left it.

**Checks.** A conversion of the five documents and a lookup of the eight headings' words in our
reading. No build, no suite — nothing changed.

## C159 — the `.doc` cache reviewed: a budget on a hit, private entries, nothing else (2026-12-08)

**Why.** The owner asked for fresh eyes on C154's cache before a push: a better alternative where
there is one, less code, and nothing kept that is not needed.

**What changed.**

- **A cached package is held to this run's output budget.** `--max-bridge-output` is a flag, so a
  limit lowered after an entry was written could not refuse the reading: the cache answered first.
  `cached_entry` now returns the entry and its size, and `bridge_with_program` checks
  `check_bridge_output` before serving it. The refusal names the limit and starts no conversion.
- **The entries are the user's alone.** The directory is created `0700` and each entry is copied
  `0600` (`create_cache_dir`, `keep_private`); it was `0644` inside a `0755` tree, so another local
  user could read a converted document the user had opened.
- **`store_entry` returns nothing.** Its `Option<PathBuf>` was built for every entry and used by
  nobody: both callers read their own scratch file or their own path.

**What did not change, and why.** The key stays the input's bytes plus the LibreOffice that read
them: that is what makes an edited document a different entry and the same document in two folders
one entry. A path-and-mtime key is cheaper by one read of each legacy file — milliseconds against a
2.5 s start-up — and would serve a stale entry after a copy that keeps its mtime. The lookup still
hashes once per read and the store hashes again; that second read of the document does not reach the
measured cost. The in-memory map, the atomic rename, the age and size pruning, and the seams the
tests need all stay.

**Checks.** `pdfextractor-formats` **32 passed**, the new one being a cached package over this run's
budget refused with no conversion started; clippy `-D warnings` clean; fmt clean; the workspace
builds with no warning; `corpus_report_test` 16 passed; `documentation_test` 4 passed.

## C160 — the census tail: what the 487 are, and the one build worth pricing (2026-12-08)

**Why.** Round 8's first item was the census: **487** reference items stand on no row of ours
(331 `text`, 46 `formula`, 25 `list_item`, 25 `picture`, 19 `table`, 18 `caption`,
16 `section_header`, 3 `title`, 2 `footnote`, 2 `code`, 1 `document_index`, 1
`checkbox_unselected`). This cycle asks what they are and prices the build that would take them.

**How it was read.** A temporary `CENSUS_ITEMS` dump in `corpus_report_test.rs` printed one line per
item — document, label, the row's placement as page fractions, text — and the harness was reverted
byte-identical afterwards. 62 documents were converted with the CLI to `/tmp/c159/out` (`--ocr
never`), and each item was measured against our own blocks' boxes and words: is it a run of one
block, are all its words somewhere in our reading, and does its box lie inside one of our blocks?

**What they are.**

| | a run of one block | words spread | words absent | no letters |
|---|---|---|---|---|
| no geometry (flow) | 1 | 0 | 57 | 189 |
| inside one of our text blocks | 7 | 56 | 25 | 35 |
| inside one of our other blocks | 0 | 2 | 24 | 1 |
| partly over one of our blocks | 2 | 40 | 17 | 13 |
| on a page with nothing of ours there | 0 | 10 | 8 | 0 |

- **238 have no letters at all** — nothing to read. 189 are in the documents that publish no
  geometry (`FloatingPictures` 64, `drawing` 37, `README` 27, `testPictures` 26, `calibre_demo` 9),
  so there is no box to place them by; the other 49 are on pages and are **46 empty formula
  placeholders and 3 table placeholders**.
- **131 are words our reading does not hold**: 57 in flow documents (`README`'s code lines,
  `FloatingPictures`' picture entries, `drawing`'s Cyrillic headings), 24 inside one of our pictures
  — 14 of them `arxiv_attention`'s diagram labels (`Add & Norm`, `Nx`, `Masked`), which are text in
  a figure we read as a picture — 25 inside a text block of ours (`tracemonkey` 11), 17 beside one
  (`tracemonkey` 11), 8 on a page with nothing of ours there (`irs_f1040`'s `$15,750`).
- **108 hold all their words somewhere in our reading but never as one block.** Joining our blocks
  onto the reference's item is not a build: only **15 of 97** join exactly in our order, and only
  **1** of those has blocks adjacent to each other. The rest are a fragment of the item in a long
  paragraph of ours, which is a boundary the comparison should keep showing.
- **10 are a contiguous run of one block of ours and still unpaired.** The fold cannot take them:
  `comparable` wants a text item in a text or table block (so `tracemonkey`'s table and the captions
  inside our pictures are out), and `run_of_words` asks for a strict subset, so an item that is the
  whole block is out too. Relaxing either takes ten items and risks pairing a caption with the
  paragraph it sits in.

**The priced build: the 49 placeholders.** `placed_place` refuses a letterless item that is not text
and a letterless item labelled `formula`, and `place_letterless` never asks what stands at the box;
so a placeholder that lies inside an equation or a chart table of ours stays on a row that says we
read nothing there, only because the block of ours it lies in is already paired with something else.
The build: place a letterless item where a block of ours already covers its box, paired or not.

- **Takes:** the census **487 → 438** (−49), `theirs_only` down on `math_seq2seq` 16,
  `math_batchnorm` 11, `math_layernorm` 10, `math_gan` 5, `arxiv_attention` 4, `chart_sheet_calc` 2,
  `chart_cross_sheet_calc` 1.
- **Costs:** about twenty-five lines in `diff.rs` (a pass over the rows' own blocks by
  `place_overlap`, the note naming the box, and the two guards in `placed_place`), one test that
  pins a placeholder in a paired block, and the corpus report's numbers on those six documents. No
  output changes: the comparison moves rows, not the reading.
- **Why it needs no accept:** every held direction is favourable — `theirs_only` falls and
  `placed` rises — so the ratchet passes without a baseline update, and the owner's decision is
  whether the census should count a placeholder our equation answers as an item we did not read.

**Checks.** The corpus report with the temporary dump: **16 passed**; the census printed **487** and
the dump's 487 lines summed to the report's 487. Harness reverted (`git status` clean); `cargo build --workspace`
**0 warnings**; the corpus report again **16 passed**; `documentation_test` **4 passed**. No build
landed, so no output and no baseline changed.

## C161 — the eight headings: where each one's words are, and the one narrow build (2026-12-08)

**Why.** Round 7's third item was the eight reference headings our reading was said not to have
(C155: `drawing` 3, `math_batchnorm` 2, `tracemonkey` 2, `math_layernorm` 1). C158 answered them from
the words; this cycle asks the question again with the measure in front of it: for each item, where
are its words in our reading, and what would a narrow build cost?

**How it was read.** A temporary `HEADING_ITEMS` dump in `corpus_report_test.rs` printed every
reference heading with the key the anchor rule reads off it; the harness was reverted
byte-identical. The 62 documents of C160's conversion were then matched block by block, and the
three page cases were checked against `pdftotext -layout` and the DOCX's own XML.

**The eight, one at a time.**

| the reference's heading | where its words are for us | the measure |
|---|---|---|
| `tracemonkey` `8. RelatedWork` | our `section_header` `8. Related Work` | held — the key is the same; only the space differs |
| `tracemonkey` `10. FutureWork` | our `section_header` `a relative of tracing. A region is an subprogram worth optimizing 10. Future Work` | held — ours carries the column's line in front (C156's splice) |
| `math_layernorm` `6.4 modeling binarizedmnist using draw` | our `section_header` `6.4 Modeling binarized MNIST using DRAW` | held — capitals and spaces |
| `math_batchnorm` `3.1 training and inference with batchnormalized networks` | our `section_header` `3.1 Training and Inference with Batch-Normalized Networks` | held — capitals and the hyphen |
| `math_batchnorm` `Batch Normalization: Accelerating…` | our `title` | held — a title counts as a heading |
| `drawing` `Ведомости и МАЗАЙ` | table 1's cell: `Ведомости и МАЗАЙ Вкратце 13.04.2006,` | **not held** — the words are a table's cell, not an item |
| `drawing` `Вкратце` | the same cell | **not held** — the same cause |
| `drawing` `Moody's присвоило … «Саа1» …` | table 4's cell, word for word | **not held** — the same cause |

So five of the eight are already held by the anchor rule — C158's finding, now with the exact block
in front of it — and the three that are not are one cause: **`drawing.docx` lays its newspaper
columns out as tables**, and a cell's text is a table's text, so the heading style on those
paragraphs is lost. The DOCX's own XML says `w:pStyle w:val="1"`, and the reader already maps a
style named `heading 1` to a heading — the test
`a_heading_named_by_its_style_is_a_section_header` uses the very paragraph `Вкратце` for it.

**The narrow build: a one-row table of prose is a layout table.** A `w:tbl` with one row and at most
two columns, whose cells hold styled paragraphs, is the document's layout and not a grid: read its
paragraphs as items, with their styles. Then `Ведомости и МАЗАЙ` and `Вкратце` become
`section_header`s through the style path that exists.

- **Takes:** 2 of the 8 — `drawing` **15 → 17 of 18**, the corpus **227 → 229 of 234** headings, and
  `section_header` recall **187 → 189 of 220**.
- **Costs:** our `table` count falls by the tables it unwraps: the corpus has **six** one-row,
  one-or-two-column tables that hold prose — `drawing` 0, 1 and 4, `worksheet_pictures_calc` 0 and 2,
  `calibre_demo` 3 — in four documents, so `table` **90 → 84** at most. The reference holds 7 tables
  in `drawing` and 10 in `worksheet_pictures_calc`, so the ratchet is what says whether any of the six
  was a table it counted. Two tests: the DOCX one above with a one-row table around it, and the corpus
  numbers.
- **What it does not take:** the remaining six words of the eight are spellings or labels the measure
  already forgives, and no build should reproduce them (C158).

**Refused, measured.** (1) *A short body-size line above a table or a picture is a heading*: the
corpus has **36** such lines (27 above tables, 9 above pictures), and the reference calls **every one**
of them `table`, `picture` or `text` — none a heading, and none of them is one of the 7 the anchor
rule misses. A rule with no thin edge. (2) *A heading joined out of order in the match*: the 7 the
anchor rule misses include `arxiv_attention`'s `Attention Visualizations Input-Input Layer5`, which we
hold as a `section_header` reading `Input-Input Layer5Attention Visualizations` — and `pdftotext
-layout` prints `Input-Input Layer5` over `Attention Visualizations`, so the page's own order is ours
and the reference reversed it. (3) The other four misses have no signal to read: `math_seq2seq`'s
`The translation by the RNNencdec-50 is` is a body-size, unmarked line at the margin that we hold
exactly as a paragraph (the reference's item publishes no `formatting` at all — Docling's layout model
called it); `math_gan`'s `1 1 1 { 5 5 5 …` is the digits of a matrix above two images;
`master_animations_impress`'s `title` `page2` has no `prov`, so there is no box and no text to read.

**Checks.** The corpus report with the dump: **16 passed**, `227 of 234` headings. The harness was
reverted (`git status` clean); `cargo build --workspace` **0 warnings**; the corpus report again
**16 passed**; `documentation_test` **4 passed**. No build landed, so no output moved.

## C162 — the `TJ` span cut at 1.5 em, remeasured on today's tree: refused (2026-12-08)

**Why.** Round 7's remaining item was the parser's span cut that C156 named and C157 tried:
a `TJ` offset is the one place a producer can put a lane jump into a run, so a jump past the
layout's own **1.5 em** (`RUN_GAP_EM`) should end the run and hand the layout two spans to cut.
C157 refused three thresholds; this cycle builds the 1.5 em cut once more, on the tree C152–C161
left, and reads it against the corpus ratchet.

**The build.** A constant `LANE_GAP_EM = 1.5` in `crates/pdf-parser/src/content.rs`. In the `TJ`
arm, an offset wider than 1.5 em flushes the run, moves the text matrix by the pen's travel and
starts the next string as its own span; no space is made of the jump. Every narrower offset is read
as before (`SPACE_KERNING`, 0.12 em, still a word gap).

**The measurement.** `cargo test -p pdfextractor-cli --test corpus_report_test` **failed**: the
ratchet names **7 documents worse**.

| document | what fell |
|---|---|
| `arxiv_attention` | rows only ours 67 → **72** (23 of them a piece of one reference item), rows only the reference 26 → **27**, order 99.173% → **99.170%** over 167, table recall 3 → **2** answered and agreed of 4 |
| `math_batchnorm` | rows only ours 73 → **83** (20 pieces), rows only the reference 40 → **41**, order 98.497% → **98.486%** over 116, table recall 2 → **1** of 3 |
| `math_gan` | rows only ours 79 → **84** (22 pieces) |
| `math_seq2seq` | rows that differ 80 → **81**, rows only ours 58 → **63** (16 pieces), order 97.821% → **97.666%** over 213, placed items 12 → **10** in 8 rows |
| `rtl_arabic` | rows only ours 2 → **6** (2 pieces) |
| `rtl_hebrew` | rows only ours 2 → **7** (3 pieces) |
| `tracemonkey` | rows that differ 144 → **145**, rows only the reference 79 → **82**, text recall answered 275 → **271** and agreed 238 → **229** of the reference's 338 |

The headings did not move (**227 of 234**), so the cut takes none of the headings it was built for.
The census rose **487 → 491** (`text` 331 → 334, `table` 19 → 21, `caption` 18 → 17): the cut
fragments runs that were one item of ours into several one-sided rows.

**What that says.** A wide kerning inside a `TJ` is not the lane jump the heading needs. The runs it
finds are this reading's own lines — a table's cells, a figure's labels, a right-to-left line's
pieces — and cutting them costs one item of text on `tracemonkey` and rows on every document that
sets wide kerning for spacing rather than for a column. C157's conclusion stands on today's tree: the
heading and the neighbouring column's line are inside one shown string with no operator between
them, and no threshold on what *is* there finds the boundary.

**Refused and reverted byte-identical.** `git status` clean after `git checkout`; the corpus report
on the restored tree **16 passed**, `227 of 234`, census **487**. No output changed.

## C163 — the census tail classified, and the two classes a build can reach (2026-12-08)

**Why.** C160 priced one class of the 487 and left the rest; the owner asked for the whole tail
classified, with a verdict per class on whether a build can reach it.

**A correction to C160's own census.** C160's word test read our `texts`, `tables` and `pictures`
by their `text` field, and our tables carry their words in `data.table_cells`, not in `text` — so a
cell's words were invisible to it, and `drawing`'s eleven items looked absent when they were in a
cell of ours all along. This cycle's test reads the cells too, so the classes below are the honest
ones: the "a run of one block" class is **27**, not 10, and the flow "words absent" class is **26**,
not 57. The census itself is unchanged: **487** on today's tree (16 passed, `227 of 234` headings).

**The seven classes.**

| class | items | can a build reach it? |
|---|---|---|
| no letters, no geometry (a flow document) | **189** | **No.** `FloatingPictures` 64, `drawing` 37, `README` 27, `testPictures` 26. There is no box to place them by and no words to read. |
| no letters, on a page | **49** | **Yes** — the placement build C160 priced. 46 empty formula placeholders and 3 table placeholders, lying inside an equation or a chart table of ours whose row is already paired. |
| words that are one block of ours, left unpaired | **27** | **Yes** — a fold that accepts equality. 26 are *the whole text* of a block of ours, one is a run inside one. |
| words held, spread over several blocks (page) | **109** | **No.** `tracemonkey` 52, `math_batchnorm` 17, `irs_f1040` 15. C160 measured the join: 15 of 97 exact, 1 with adjacent blocks. |
| words held, spread over several blocks (flow) | **14** | **No**, and for the same reason: `README` 11. |
| words we do not hold (page) | **73** | **No narrow build.** `tracemonkey` 26, `arxiv_attention` 16 (14 are diagram labels inside a picture of ours), `math_batchnorm` 11. Needs the figure's text or the column model. |
| words we do not hold (flow) | **26** | **No narrow build.** `calibre_demo` 7, `chartex` 6, `drawing` 6: picture media strings, code lines, fragments of a sentence the reference spelled differently. |

**The two builds, priced.**

1. **The 49 placeholders.** `placed_place` refuses a letterless item that is not text and one
   labelled `formula`; allow a place where a block of ours already covers the box, paired or not.
   The census **487 → 438**, `theirs_only` down on `math_seq2seq` 16, `math_batchnorm` 11,
   `math_layernorm` 10, `math_gan` 5, `arxiv_attention` 4 and the two chart sheets 3. About
   twenty-five lines, one test, no output change, and `theirs_only` only falls — no accept.
2. **The 27 equal-text items.** The fold's `run_of_words` asks for a **strict** subset, so an item
   whose whole text is a block of ours cannot be folded even when that block's row is already taken
   by another item of the reference's. Accept equality for a fold onto a text or table block: the
   census **487 → 460**, `theirs_only` down and `contained` up on 13 documents. `contained` is
   deliberately not ratcheted ("a `same` row that becomes `contained` is the reference's finer
   reading of the same words"), so no held number falls and no accept is needed. One condition and
   one test.

**Together:** the census **487 → 411** (−76, −15.6%) for comparator work alone. Neither build reads
a new word, and neither claims a document reads better: they stop the report counting an item as
unread when our reading already holds it or reads the place it lies in.

**What is left.** The other **411** are not a narrow build: **238** have nothing to read, **123**
are a boundary where we split an item the reference kept whole, and **50** are words we do not hold
at all (the figure labels and the spliced captions among them). A round that wants the census lower
than 411 has to read something new — the text in a figure, or the column model — and neither is one
rule away.

**Checks.** The corpus report on today's tree: **16 passed**, census **487**, `227 of 234` headings.
No code changed in this cycle; `cargo build --workspace` **0 warnings**, `documentation_test`
**4 passed**.

## C164 — the layout-table rule built, refused, and reverted (2026-12-08)

**The rule as C161 priced it.** A table of one row and one or two cells whose paragraphs the
document styled is layout, not a grid: read its paragraphs as items, with the label the style gave
each one. Built in `crates/docx-parser/src/parser.rs`: the cells keep their paragraphs as
(words, label) as they close; when the table closes it is resolved and offered to `layout_items`,
which takes it when there is one row, at most two cells, no cell holds a grid, and at least one
paragraph carries a label other than `paragraph`; a picture in a cell stands with them, and a table
written in a cell is read with the table when it is layout the same way.

**What the build found before it fired.** The obvious narrow form — top-level tables only, no
picture inside — fires on nothing in the corpus: `drawing.docx` sets its layout as a 1×2 table
whose first cell holds a picture and whose second holds another 1×2 table, two levels down, and
that inner table is the one with the styled paragraphs. Allowing a picture to stand as an item and
reading a nested layout table with its parent is what makes the rule reach the document at all.

**Measured, and refused.** With the rule in tree the corpus ratchet refuses `drawing`:

| | before | with the rule |
|---|---|---|
| rows only the reference has | 48 | **51** |
| reading order | 93.856% of 157 | **93.802%** |
| `section_header` answered | 12 of 19 | **10 of 19** |
| `table` answered | 7 of 7 | **6 of 7** |

The panel moves the same way: `table` matched 58 → 57, `section_header` answered 204 → 202 of 220,
the census 487 → **490** (`section_header` 16 → 18, `table` 19 → 20), paired blocks 1726 → 1725.

**Why it loses.** C161's price said the drawing's three headings were *inside our table cells* and
would be gained. They are inside a cell, but they are already **held**: the cell is one item of ours,
and the anchor rule meets the reference's heading block with it. Splitting that cell into two
`section_header` items and a paragraph breaks the anchor — the reference has one heading block there,
and two items do not stand in for it — so two headings go unanswered, the reference's table item
loses its match, and two items join the census. C161's direction was wrong: the build would lose two
headings, not gain two.

**Refused and reverted byte-identical.** `crates/docx-parser/src/parser.rs` is back at `c468ee8`;
`git status` is clean. After the revert: docx parser 68 tests, the corpus report 16 passed, census
**487**, headings **227 of 234**, `cargo build --workspace` 0 warnings.

## C165 — the placeholder placement built, refused on the placed rate (2026-12-08)

**The rule as C160 priced it.** `placed_place` refused a letterless item that is not text and a
letterless item labelled `formula`; the build places a letterless item where a block of ours already
covers its box, paired or not. Built in `crates/ui/src/diff.rs`: `place_letterless` now takes our
blocks, and when `placed_place` refuses an item it offers `covered_place`, which takes a letterless
item with a box that shares at least `PLACE_OVERLAP` (half) of the smaller box with one of our
blocks. The note names the box and says the covering block is the answer, and the row is `Placed`.

**The census fell exactly as priced.** 487 → **438**: the 46 empty formula placeholders and 3 table
placeholders are answered, `theirs_only` 487 → 438, placed rows 85 → 134, placed items 424 → 473.
The label panel shows the same: `formula` answered 86/86 of the reference's 86 (all of them), `table`
answered 58/74.

**But the placed rows are held as a rate, and it is refused.** The ratchet stops two documents:

| document | before | with the rule |
|---|---|---|
| `math_seq2seq` | 10 placed row(s) for 12 item(s) | **26 row(s) for 28 item(s)** |
| `math_seq2seq` | 2 picture(s) for 12 box(es) | **6 picture(s) for 28 box(es)** |
| `arxiv_attention` | 1 picture(s) for 1 box(es) | **4 picture(s) for 5 box(es)** |

Sixteen placeholders on `math_seq2seq` become sixteen placed rows of one item each, and the placed
drawing gains a page picture for the new pages they stand on. That is the direction the placed
measure exists to refuse: a form read dot by dot, the same items standing in more rows. C160's
"needs no accept: every held direction is favourable" was wrong — `theirs_only` falling is
favourable, but `placed` rising is not free, because the *rate* of rows to items is held.

**Why the shape is wrong.** A placeholder is not a line of a form. It lies inside the equation or
chart table of ours that answers it, so the honest reading is a **fold onto that row**, not a row of
its own. The fold's `comparable` takes a text item into a text or table block and refuses a formula
item, and C160 already measured that relaxing it takes ten different items and risks pairing a
caption with the paragraph it sits in. So the 49 stay on the census until a fold that takes a
letterless item onto the row of the block that covers it is designed — a different build from this
one, and not a placement.

**Refused and reverted byte-identical.** `crates/ui/src/diff.rs` is back at `27c8813`; `git status`
is clean. After the revert: the corpus report **16 passed**, census **487**, headings 227 of 234,
`cargo build --workspace` **0 warnings**. No unit test was added, since the change did not land.

## C166 — round 8 opens on the order residual: the map, and the furniture candidate refused (2026-12-08)

**Why.** C153 priced what order is left (2,955 crossings, 40% headings) and refused the figure
candidate. Round 8 opens with that residual: pick one measurable candidate, measure it, keep or
refuse it.

**The map, re-measured on today's tree.** A temporary `PDFEXTRACTOR_ORDER_DUMP` in `matched_order`
printed every discordant pair with its two labels, its two boxes and its opening words (a marker in
`corpus_report_test.rs` named the document); both were reverted. The corpus: **2,955 crossings over
1,726 matched blocks**, the same figure C153 found.

- **1,188 involve a heading** (40.2%). The shape `paragraph/text × section_header/section_header` is
  **541**, and **457 of those are `drawing` alone**; the mirror shape (a heading first on our side) is
  218. `drawing` holds 762 crossings, `calibre_demo` 509, `FloatingPictures` 257, `math_seq2seq` 408,
  `tracemonkey` 239, `irs_f1040` 165, `math_batchnorm` 102.
- **1,627 are in flow documents** (no geometry at all), so `drawing` + `calibre_demo` +
  `FloatingPictures` are 1,528 of them: two style catalogues and an ebook, whose order is the file's
  own list order. 919 of the heading crossings have no box on either side, and those are these.
- Where both sides publish boxes: **145** have our order agreeing with our own boxes and the
  reference's agreeing with its own, and **122** have the reference's order contradicting its own
  boxes — its tree's convention, not its geometry.
- **327 involve the page's furniture**, 288 of them in `math_seq2seq`.

**The candidate: leave the page's furniture out of the order pairs.** A header or a footer is stated
for the page, not for the text; Docling reaches it through a tree of its own and states it at the
page's end, ours put it where the box lies. Comparing a convention with a convention is not
comparing an order with an order. Built: `page_furniture` drops either side of a pair labelled
`page_header` or `page_footer`, and `order.pairs` says what is left.

**Measured, and refused.** `math_seq2seq` rose **97.8% → 99.1%**, and five documents fell:
`math_batchnorm` 98.5 → 98.2, `math_gan` 98.8 → 98.7, `arxiv_attention` 99.2 → 99.1,
`math_layernorm` 99.0 → 98.9, `irs_f1040` 96.7 → 96.6; matched blocks 1,726 → 1,636. The footers
were mostly **in** order, so removing them takes more good pairs than bad ones: the residual is not
bias in the denominator. Reverted byte-identical; after the revert the corpus report is 16 passed,
census 487, headings 227 of 234, and `cargo build --workspace` has 0 warnings. The ui suite passed
with the rule in tree (142 + 5 + 1 + 7 + 16, the new test among them), so the refusal is the corpus's,
not a compile or test failure.

**What round 8 has to beat.** The heading class is not where the count looks: 1,019 of its 1,188 are
`drawing` and `FloatingPictures`, whose items are a style catalogue read as a list by both readings.
The real documents' heading crossings — `math_seq2seq` 72, `irs_f1040` 65 — sit on grid items: the
layout tables C164 refused and the form's cell grid. The next candidates, in order: the form's
checkboxes (`irs_f1040` 53 checkbox × checkbox crossings, a grid read cell by cell) and
`calibre_demo`'s 509, the largest single flow document outside the two catalogues.

## C167 — the note's place: a footnote is read where its mark stands (2026-12-08)

**Why.** Round 8's first candidate, named by C166. `calibre_demo` held 509 of the residual's 2,955
crossings, and its largest single class was the notes: **174 of the 509** had a `footnote` on both
sides of the pair, with no third kind between them. The cause was in the reading, not the measure:
the DOCX reader pulled `word/footnotes.xml` and `word/endnotes.xml` after the body and appended every
note at the end of the document, which is Docling's own bug-46 convention for the format — so every
note crossed every paragraph it came before. A note is displayed at the foot of the page its mark
stands on; the mark is in the paragraph that refers to it.

**The build.** `w:footnoteReference` and `w:endnoteReference` are empty elements, so they arrive in
the extractor's empty-element handler: the paragraph records which kind of note it refers to, and at
its close, the number of items before it (a mark inside a table cell keeps no body position, so that
note stays at the end). Word writes each note part in the order its marks appear, so the k-th note of
a part is the k-th mark of that kind; `place_notes` pairs them and inserts each note at its mark,
walking the items once with a map from position to notes, so two parts placed one after the other
cannot shift each other's positions. A note the body never refers to keeps its place at the end.

**Measured.** `calibre_demo`'s reading order rose **87.6% → 89.0%**; every other line of the report
is identical to the run before it — rows 117, ours 84, same 0, notation 3, differs 4, contained 7,
only ours 19, only the reference's 0, placed 0, agreement 100.0% — and the ratchet passes with
**16 passed**, no baseline update. The docx parser's own suite is **69** (was 68): the new test pins
a note between the paragraph that refers to it and the one after it.

**What is left in `calibre_demo`.** The same document's table class: 174 crossings of `table × table`
and 95 of `table × table`/`list_item` (the table of contents and the demo tables), and the note
crossings that remain after the move. `irs_f1040`'s checkbox grid (98 of its 165) is the other named
candidate.

**Checks.** docx parser **69 + 16**, the corpus report **16 passed** with census **487** and headings
**227 of 234**, `cargo build --workspace` **0 warnings**, `documentation_test` **4 passed** after the
suite count moved to **1,515**. The workspace gate's three known failures (C165) are untouched by
this cycle and still stand.

## C168 — the residual after C167, and the two named candidates closed (2026-12-08)

**Why.** C167 moved the notes and left two candidates named for the round: `irs_f1040`'s checkbox
grid and `calibre_demo`'s table class. This cycle re-measured the residual on today's tree and asked
of each whether a build could fairly take it.

**The residual after C167.** The same temporary dump as C166 (both it and the harness marker
reverted): **2,895 crossings** (was 2,955; C167's note move took 60) over 1,726 matched blocks.
`calibre_demo` fell 509 → **449**, and its note crossings 174 → **114**. **1,179 involve a heading**
(40.7%) and **1,560 are in flow documents** (53.9%). By document: `drawing` 762, `calibre_demo` 449,
`math_seq2seq` 408, `FloatingPictures` 257, `tracemonkey` 239, `math_layernorm` 207, `irs_f1040` 165,
`arxiv_attention` 116.

**Candidate 1, `irs_f1040`'s checkbox grid: closed, nothing to fix.** 165 crossings, of which **54 are
`checkbox × checkbox` and every one of them has `o=< t=<`**: our reading puts `You` before `Single`,
and *both* readings' own boxes say the same. Only the reference's tree order differs, because
Docling orders a form's cells by its own traversal. A build that matched it would put our words out of
the page's order, so the crossing is the reference's convention and stays.

**Candidate 2, `calibre_demo`'s tables: not an order build.** 449 crossings, led by **174
`table × paragraph`** and **105 `table × list_item`**: our reading reads a table where the reference
has paragraphs and list items (the demo's "One", "Two" lists). That is a **label and boundary**
question, not an order one — the neighbouring builds were measured and lost (C164's layout tables,
C165's placements), and a table-vs-list rule would be a new reading, not a reordering.

**`tracemonkey`'s 112.** It is the largest cluster of pairs where our order disagrees with our own
box order, and it is the page's **two columns**: ordering blocks by `(top, left)` interleaves the
lanes, while the body tree reads one lane after the other. The tree is right and the boxes are the
wrong test, so there is nothing here either.

**What this closes.** Round 8's order work has no cheap candidate left: the residual's 2,895 divide
into conventions (the form's cells, the page's furniture — C166), columns (`tracemonkey`), and the two
style catalogues (`drawing` + `FloatingPictures`, 1,019). A lower number now needs a table-versus-list
reading (C164's and C165's neighbour) or the column model, and both are reading rounds, not order
rounds.

**Checks.** The dump ran over the reverted tree; after the revert `git status` is clean and the corpus
report is **16 passed**, census **487**, headings **227 of 234**, identical to C167's run.

## C169 — round 8 closed, and the plan states the gate as it is (2026-12-08)

**Why.** C168 closed the order work by measurement; this cycle closes the round in `plan.md` and puts
the project's own state into it, so the next round starts from what is true rather than from what was
true two rounds ago.

**What round 8 did.** It inherited the census's two priced builds and the order residual.
**One build landed**: C167, a note read where its mark stands (`calibre_demo`'s order 87.6 → 89.0%,
every other number unchanged). **Four were refused after measurement**: C164's layout tables (two
headings lost), C165's placements (the census 487 → 438, but a form read dot by dot), C166's
furniture cut (five documents' order fell), and nothing of C168's two candidates survived as a
build. The order residual went **2,955 → 2,895**, and what remains is conventions, columns and two
style catalogues. Census **487**, headings **227 of 234** and the rest of the panel are as round 7
left them.

**What the plan now says that it did not.** `Where the suite stands` was "gate **exit 0** at
611.93 s"; it now states the gate as C165 measured it — **red**, 1,409 s, 1,509 passed, 4 failed,
1 ignored, three of them real: the stale `FORMULA_COUNTS` (C151 changed the reading and the table was
not updated), and the two `.doc` tests that pass cold and fail warm because a cache hit returns before
the bridge runs and the tests share the user's cache. The blocked section's commit count is **213**,
not the 142 it had carried since round 2.

**What round 9 takes, in order.** The gate first (its three failures, and the unpushed branch);
then the table-versus-list boundary in `calibre_demo` (449 crossings, 279 of them our table where the
reference has paragraphs or list items); then the column model, which is one shape behind
`tracemonkey`'s five captions, its 112 column crossings and `arxiv_attention`'s 14 figure labels.

**Checks.** `documentation_test` **4 passed** over the edited plan (the suite count and the
end-to-end count still agree with the tree); the corpus report is unchanged at **16 passed**, census
**487**, headings **227 of 234**. No code changed in this cycle; `git status` is clean after the
commit.

## C170 — the census pair built and refused twice (2026-12-08)

**Why.** C163 priced two builds that read nothing new and take the census from 487 to 411: place the
49 letterless items whose box one of our blocks covers, and fold the 27 items whose whole text is one
of our blocks. C165 measured the first alone and refused it, and the two were never measured together.
This cycle built both, separately and as a pair.

**The 27: equality in the fold.** `run_of_words` asks for a strict part of a block, so an item that
*is* one of our blocks cannot be folded when that block's row is already taken by another item.
`same_words` joins `contained_in`: the fold alone asks it, so the sequence alignment is untouched (an
item it can pair is still paired by it). The census fell **487 → 458** (C163 priced 460), and the
ratchet refused in three places:

- `arxiv_attention`: rows only ours **67 → 68**.
- `irs_f1040`: rows only ours **20 → 22**.
- `math_seq2seq`: `text` recall agreed **246 → 245** of 268, and the placed rows **10 for 12 → 11 for
  13**.

The mechanism is the fold's own: an item taken by the fold is an item the joining by position no
longer sees, so a block of ours that would have been paired with it stands alone — the two rows-only-ours
rises — and one item's words fall from agreed to contained, which recall counts.

**The 49: placement where a block covers the box.** `covered_place` takes a letterless item that
shares at least half of the smaller box with one of our blocks, paired or not, and the row is
`Placed`. The census fell **487 → 438** exactly as priced, and the ratchet refused it precisely where
C165 did: `math_seq2seq` **10 placed rows for 12 items → 26 for 28**, its drawing 2 pictures for 12
boxes → 6 for 28, and `arxiv_attention` 1 picture for 1 box → 4 for 5. A placeholder inside an
equation is not a line of a form, and one row per placeholder is that line read dot by dot.

**Neither was committed.** The instruction was to commit only if no held number falls; both fall, on
held measures (rows only ours, text recall, the placed rate), and the pair cannot be reached by
adding them because their costs land on the same two documents. Both patches are reverted
byte-identical: `git status` is clean, the corpus report is **16 passed** with census **487**,
headings **227 of 234**, and `cargo build --workspace` has 0 warnings.

**What the pair teaches.** C163's two "reachable" classes were reachable on paper only: placement
pays the placed rate that C165 named, and equality folding pays the position joins and one item's
recall. The census's remaining 487 is not a comparator problem after all; what is left of it is
reading (the figure's text, the column boundary) or the reference's conventions.

## C171 — C161's layout-table rule re-built and re-refused (2026-12-08)

**Why.** C164 built the rule and refused it; the round has since landed C167 (notes) and C169/C170
closed the census, so this cycle re-measured the rule on today's tree rather than trusting the
record — `drawing`'s headings are the one number the rule was priced to raise.

**The build.** As C161 priced it: a cell keeps its paragraphs as (words, label) as it closes; a table
of one row and one or two cells, at least one paragraph whose label the style gave it, no grid in a
cell and a picture standing as an item — with a layout table written in a cell read with its parent —
is the document's layout, and its paragraphs are the items with their labels.

**Measured: identical to C164, to the number.** The ratchet refuses one document:

| | before | with the rule |
|---|---|---|
| `drawing` rows only the reference has | 48 | **51** |
| reading order | 93.856% of 157 | **93.802%** |
| `section_header` answered | 12 of 19 | **10 of 19** |
| `table` answered / agreed | 7 / 7 | **6 / 6** |
| census | 487 | **490** |

The heading panel does not move at all: `drawing` stays **15 of 18**. What moves is the ratchet's
"answered" count, which counts the reference's heading blocks a block of ours stands beside — and the
cell was standing beside three of them as one item. Splitting it into two `section_header` items and a
paragraph loses two, so the rule does not gain headings; it loses the anchor that was holding them.

**Refused, reverted byte-identical.** `git status` is clean; the corpus report is **16 passed**, census
**487**, headings **227 of 234**. Nothing was committed but this record. C161's price is corrected a
second time: the rule cannot raise `drawing`'s headings, and any build that splits the cell must
answer the heading block it becomes one item of.

## C172 — the Windows compile pre-flight, run locally (2026-12-08)

**What ran.** `docs/a4-release-rehearsal.md`'s W0a, unchanged: the target was already installed on
this machine (`x86_64-pc-windows-msvc`, rustc 1.99.0), and

    cargo check --workspace --all-targets --no-default-features \
      --target x86_64-pc-windows-msvc --locked

returned **exit 0 in 32 s with zero errors and zero warnings**. Twelve workspace crates were
re-checked in that run (the leaf format crates were already current in the target directory), and the
UI library was checked on its own afterwards to be sure it was covered:

    cargo check -p pdfextractor-ui --all-targets --no-default-features \
      --target x86_64-pc-windows-msvc --locked      # exit 0, 66 s, 0 warnings

**What it proves.** Every `cfg(windows)` block in the workspace's Rust sources compiles against the
MSVC target, and every test target compiles for it too — the platform `test.yml` never runs.

**What it does not prove**, exactly as the rehearsal document says: nothing links (no MSVC linker is
used), no test runs on Windows, and `--no-default-features` turns the UI's `desktop` feature off, so
the Tauri window and the webview leg are not compiled here — that is the vcpkg build on a Windows
host, and the suite there is the no-OCR one.

**Cost and state.** No CI minutes spent, no workflow touched, no file changed: `git status` is clean
and the only output is the 864 MB `target/x86_64-pc-windows-msvc` tree, which is local build output.

## C173 — C165's fold of the letterless items, built and refused (2026-12-08)

**The build C165 named.** `contained_in` took an item with no letters only when `comparable` let
every word test through, which never for an equation's placeholder; and `letterless_in_place` took
the item only onto a *text* block. This cycle dropped `comparable` from that arm and let the holder be
a text block or a table, keeping the two guards that make a fold honest: the item has no letters of
its own and the block shares at least half of the smaller box, and the item is not a picture. The
item then goes onto the covering block's row as a run, and no `Placed` row is made.

**Measured: refused.** The census fell only **487 → 476** — 11 of the 49, not 49 — and three
documents' rows that differ rose:

- `math_gan` **48 → 50**.
- `math_layernorm` **78 → 79**.
- `math_seq2seq` **80 → 84**.

The placed rate did not move at all: no row was placed, as the fold intends. Rows only the
reference fell 487 → 476 and the reference's finer cuts 341 → 334, so the fold does reach the
comparator; it reaches too little and pays too much.

**Two causes, both in the fold's own rules.**

1. *Only 11 fold.* A letterless item is taken only by a block whose row **already holds words of the
   reference** (see `fold_contained`). A formula placeholder that sits inside one of our equations
   with nothing else on that row has no such holder: the guard refuses it. So the fold reaches the
   placeholders that share a row with a caption or a label, and not the ones that stand alone in an
   equation — which is most of the 49.
2. *The 11 that do fold make their rows worse.* A placeholder is not a run of our rendered
   equation's words, so a row that was "only the reference" becomes "differ": the comparison now says
   our equation and their placeholder disagree, which is true but counts against us. Folding is for
   items that are *pieces of* a row; a placeholder that stands for the whole equation is not one.

**Refused and reverted byte-identical.** `git status` is clean; the corpus report is **16 passed**,
census **487**, rows only the reference **487**, headings **227 of 234**, and the three math documents'
differ counts are back. Nothing was committed but this record.

**What a fourth shape would have to do.** Take a placeholder that stands alone onto a row *without*
making that row differ — the reference's placeholder has to count as the equation it stands for, not
as words our equation lacks. That is a comparison rule (a placeholder agreeing with the block that
covers it), not a folding rule, and it is the next thing to measure if the census is to fall by 46.

## C174 — the equal-text class priced, built and refused again (2026-12-08)

**The price.** C163 counted 27 items whose whole text is one of our blocks; folding them was priced
at census **487 → 460**. C170 built it as a fold that keeps `comparable` — an item equal to one of our
**text** blocks folds, and a `formula` block is never a candidate — and measured **458**, refused on
three documents.

**What this build changed, against C170's.** Two things, and they are the reason its numbers differ:

1. `same_words` joins `contained_in` **without the `comparable` guard on the equality arm**. The item
   is folded on its letters alone, so an item equal to one of our **formula** blocks folds too — the
   class C163 counted as 27 becomes **35**, and the block it folds was never a text block.
2. That reaches a document C170 never named: **`basicapi`**, whose `differs` goes 1 → 2 (and whose
   rows go 9 → 8, `contained` 0 → 1). C170's three refusals stand; this build has four.

**The rule itself.** `same_words` sits beside `run_of_words` in `contained_in`: same letters, same
words, same order, and not empty. `run_of_words` asks for a strict part, so an item that repeats a
whole block is not a run of it; the fold is where an item that *is* the block belongs, and the joining
by position never pairs a block with itself.

**Measured.** The census fell **487 → 452** — **35** items, more than C163's 27 because the formula
equality now counts — and the `contained` count rose on every document the fold reached (measured
again in C189: `arxiv_attention` 27 → 52, `math_seq2seq` 52 → 88, `tracemonkey` 44 → 68, `irs_f1040`
30 → 42, `calibre_demo` 4 → 6). Four documents are worse, and the ratchet names the cause itself:

| document | before | with the fold |
|---|---|---|
| `arxiv_attention` rows only ours | 67 | **70**, 21 of them a piece of one item of the reference's |
| `irs_f1040` rows only ours | 20 | **22**, 3 of them a piece of one item |
| `basicapi` rows that differ | 1 | **2** |
| `math_seq2seq` `text` recall agreed | 246 of 268 | **245** |
| `math_seq2seq` form lines placed | 10 rows for 12 items | **11 for 13** |

The mechanism is the same as C170's and is now measured on a second tree: an item the fold takes is
an item the joining by position no longer sees, so the pieces of *our* block that the reference split
finer stand alone — the ratchet's "a piece of one item of the reference's" is exactly that — and one
item's words fall from agreed to contained, which recall counts.

**Refused and reverted byte-identical.** `git status` is clean; the corpus report is **16 passed**,
census **487**, rows only the reference **487**, headings **227 of 234**, and every `contained` count
back to its held value. Nothing was committed but this record.

**Re-measured for this record (C189).** The rule was re-applied to today's tree and run again, because
the entry above was written from a build the tree no longer holds. The run output says the same four
places in the same words: `arxiv_attention` rows only ours **67 → 70**, 21 of them a piece of one
item; `basicapi` rows that differ **1 → 2**; `irs_f1040` **20 → 22**, 3 of them a piece of one item;
`math_seq2seq` `text` recall **246 → 245 of 268**, form lines placed **10 rows for 12 items → 11 for
13**. Unanswered reference items **487 → 452**, which is **35** taken. Reverted again byte-identical;
the corpus report is **16 passed**.

**The class is closed.** Priced at 460, measured at 458 (C170) and 452 (this build), refused both
times on the same four documents. Folding cannot take an item the reference also reads as its own
row without leaving our side of that row behind.

## C175 — the place taken on the covering block's row, and refused (2026-12-08)

**The build.** Where a letterless item is left as a row of its own and exactly one block of ours
covers its box (at least half of the smaller box, the test the fold uses), the item is taken off that
row and put on the row of the covering block, and that row is marked `Placed`. No item is given a row
of its own, which is what C165 and C170's placement did and what made the placed rate fall.

**Measured: refused, and it does not do what it was priced to do.**

- The census did **not** move: **487**. A placed row still answers for the items on it, so moving an
  item from its own placed row onto another placed row changes neither count.
- Rows placed **85 → 65**, standing for **424 → 486** items: the same items, collected onto fewer and
  larger rows.
- Three documents' recall fell, because `label_scores` skips `Verdict::Placed` rows outright:
  `irs_f1040` `list_item` answered **34 → 24**, `text` answered **438 → 389** and agreed **315 → 313**;
  `tracemonkey` `list_item` **35 → 33**; `arxiv_attention` pictures **6 → 5** answered and agreed.

**Why.** A block of ours large enough to cover a placeholder is usually a row that already answers
for text or labels. Marking it `Placed` takes the whole row out of the label and recall denominators
— and one such row can carry scores of reference items, which is why `irs_f1040` lost ten `list_item`
answers from a handful of rows. The covering row was answering *better* than the row it replaced.

**Refused and reverted byte-identical.** `git status` is clean; the corpus report is **16 passed**,
census **487**, rows only the reference **487**, placed **85 rows for 424 items**, headings **227 of
234**. Nothing was committed but this record.

**What this closes.** The third way to take the 49 — after placing each on its own row (C165, C170:
placed rate falls) and folding it into the covering row (C173: rows differ rise) — fails because the
row that covers a placeholder is a row that is already doing work. Taking the item onto it costs the
work. A placeholder has to be **answered by its own row** — the reference's placeholder agreed with
the block that covers it, without either row changing class — and that is a comparison rule on the
existing rows, not a move between them.

## C176 — the item taken off its row and placed, and refused (2026-12-08)

**The build.** A letterless item whose box exactly one block of ours covers — paired with it or not —
is taken off the row it stood on and given a row of its own marked `Placed`, keeping the row order.
The row it left keeps what is left of it: a row that held nothing but the item is gone, one that held
a block of ours becomes "only ours". This is C165's "place it where a block covers the box, paired or
not" shape, built on a tree that also has the placed rows of `collapse_lines`.

**Measured: refused, and it is not C165's build.**

- Census **487, unchanged**: taking an item off a row and giving it another row answers for the same
  items, and the count of items with no row does not see class.
- Rows placed **85 → 81**, and the items they stand for **424 → 309**: 115 items left the placed rows
  they had been grouped into, because every letterless item of a placed row was taken out and put
  back one row at a time, so `collapse_lines` regrouped a different set.
- Four documents worse:

| document | before | with the build |
|---|---|---|
| `irs_f1040` `text` answered | 438 of 457 | **204** |
| `irs_f1040` `text` agreed | 315 | **102** |
| `irs_f1040` form lines placed | 29 rows for 359 items | **26 for 245** |
| `math_gan` rows only ours | 79 | **80** (22 a piece of one item) |
| `math_gan` `text` answered / agreed | 70 / 50 | **69 / 49** |
| `arxiv_attention` form items placed | 1 | **0** |
| `tracemonkey` form items placed | 52 | **51** |

**Why.** The split does not stop at items that were on a *paired* row: it also takes the letterless
items that `collapse_lines` had already grouped into one placed row of a form, and puts each back on
its own. A form's leader pattern is exactly those items, so `irs_f1040` loses most of the placed items
that were answering for its text — text answered and agreed halve. The build is therefore not C165's
438: it disturbs the placed grouping as well as the pairing, and C165's own measurement (438, refused
on the placed rate) remains the record for that shape.

**Refused and reverted byte-identical.** `git status` is clean; the corpus report is **16 passed**,
census **487**, rows only the reference **487**, placed **85 rows for 424 items**, headings **227 of
234**. Nothing was committed but this record.

**What it adds.** Taking an item off its row is not free even when the row is a placed one: a form's
placed row is a *group* the drawing and the recall both use, and pulling one item out of it moves 115
items and halved a document's text recall. Whatever shape is tried next must leave placed rows alone
and work on the pairing, not on the rows.

## C177 — the gate's three failures fixed, and the gate is green (2026-12-08)

**What was wrong.** The gate had three real failures, and a cold cache showed two more.

1. `our_output_agrees_with_real_docling_conversions` held the formula counts in a copied table,
   `FORMULA_COUNTS`. C151 moved the reading and the copy was not moved with it: it said
   `math_batchnorm` 4, `math_gan` 2, `math_layernorm` 22, `math_seq2seq` 10, while the accepted
   baseline holds **11, 5, 32, 11** — one table to keep in step that nobody was keeping.
2. `a_bridge_budget_refusal_fails_the_legacy_document` and
3. `a_legacy_doc_reads_its_headings_and_table_without_libreoffice` ran against the machine's cache.
   A conversion cached by another test or an earlier run was served, so the refusal test got a
   document where it asked for exit 3, and the fallback test could pass on a bridged reading it never
   made.

**The fixes.**

- The docling test no longer holds the numbers. `held_formula_count` reads
  `test-data/golden/compare-baseline.json` — the file the ratchet already accepts and refuses on —
  and takes each document's `formula` label count from it. A count can now change in one place: a run
  somebody looked at, written with `CORPUS_BASELINE=update`. A golden conversion of a document the
  ratchet does not measure has no count held, as before.
- Both `.doc` tests run with `PDFE_CACHE_DIR` set to a directory inside their own scratch workspace,
  so the cache starts empty and is deleted with the test. The refusal test also asserts that the
  refused run left nothing in it: a refusal that cached a reading would be a hit next time.

**The two more that a cold cache found.** `markdown_matches_the_golden_files` and
`html_text_and_yaml_match_the_golden_files` failed on `calibre_demo.docx`: the note
"In paged media, footnotes are usually displayed…" now reads where its mark stands, inside the
Footnotes section, instead of at the end of the document. That is C167's rule, accepted in the corpus
baseline (order 87.6% → 89.0%); the goldens predated it and had never been regenerated. They were
regenerated with `UPDATE_GOLDEN_MD=1` and `UPDATE_GOLDEN_FORMATS=1` on a cold cache, and the diff is
that one paragraph moving, in the Markdown, the HTML, the text and the YAML.

**The gate, cold.** `PDFE_CACHE_DIR=$(mktemp -d) scripts/test.sh --full --no-fail-fast`, with the
Docling Python named:

- **rc=0 in 458 s**, 105 targets, **1,514 passed, 0 failed, 1 ignored** (`preview_cost`, a bench run by
  hand).
- Before the fixes the same command gave rc=101 in 529 s: 1,512 passed, 2 failed — the two goldens —
  with the three named tests already green.

**State.** `git status` shows the two test files and the four `calibre_demo` goldens; nothing else
changed. No CI was dispatched, and no workflow was touched.

## C178 — the note marks paired by id, and the placement simplified (2026-12-09)

**Why.** C167 placed a note where its mark stood by *counting*: the k-th note item of a part was
taken to be the k-th mark. That holds only while every note is one item, and it is not: a note of two
paragraphs is two items, the separator notes Word writes are extra notes, and a paragraph can carry
two marks. None of those shifts had been measured.

**The change.**

- A mark is recorded as `(kind, id, position)`, reading the `w:id` of `w:footnoteReference` /
  `w:endnoteReference`, and a paragraph keeps a *list* of marks — `get_or_insert` used to drop a
  second mark in the same paragraph.
- A notes part is read for its note elements: `<w:footnote>` or `<w:endnote>` opens a span at the
  item count it starts on, `end` closes it with the id it carried. A note is one element with one id,
  however many paragraphs it holds.
- A mark is answered by the note of its own kind **with its id**, so the separators, the note order
  in the part, and a note of several paragraphs cannot move any other note. A note no mark names
  keeps its place at the end, in part order.

**Cases removed.** The `usize::MAX` sentinel and the `if pairs.is_empty()` early return in
`place_notes` (the trailing notes are passed as their own list now), the always-true
`start <= self.items.len()` guard, and one paragraph → one mark.

**What it found.** `calibre_demo.docx` carries a footnote and an endnote whose marks stand in the
*same* paragraph (ids 2 and 2). Count pairing placed the footnote correctly and left the endnote at
the end of the document. With ids, both notes read after that paragraph, footnote then endnote in
mark order — the correct reading — and the four `calibre_demo` goldens were regenerated again for it.

**Tests.** `a_mark_answers_the_note_with_its_own_id`: both kinds, the parts written out of body
order, and a two-paragraph note; it fails against the old counting. The docx suite is **70 passed**,
the corpus report **16 passed** with every held number unchanged.

**The gate, cold.** `PDFE_CACHE_DIR=$(mktemp -d) scripts/test.sh --full --no-fail-fast`: **rc=101 in
538 s**, 1 failure — `documented_test_counts_match_the_test_list`, which holds the suite size in
`plan.md`: 1,515 → **1,516** for the new test. That line is updated, and the failing target re-run on
its own: **4 passed**. No other target failed.

**Not re-run.** The whole gate after that one-line documentation fix: the fix is the count the test
reads, and the test is the check for it.

## C179 — round 9 opened: the census in calibre_demo, and a note rule measured (2026-12-09)

**The premise did not hold, and the census says so.** `calibre_demo` has **117 rows**, not 279 — 279 is
`arxiv_attention`'s row count in the baseline. And the table-versus-list boundary is **not crossed
in this document at all**:

| rows | count |
|---|---|
| our table against the reference's table, `same` | 6 of 6 |
| our table against paragraphs or list items | **0** |
| our list item against the reference's list item, `same` | 19 of 19 |
| our list item against the reference's plain text, `differs` | 2 |

The two list rows are our list items the reference reads as text (label precision 19 of 21); they are
a marker question, not a boundary crossing. So round 9 on *this document* is not a table-versus-list
round, and pretending it was would have measured nothing.

**What the 117 rows do hold.** 84 same, 3 differ, 4 contained, 7 rows only ours, 19 rows only the
reference's, 0 placed. The 19 reference-only rows are:

- **13 `text`** — 9 of them letterless; the rest are Docling splitting one sentence of ours at its
  super- and subscripts: `script`, `and a sub`, `script` against the one paragraph we read.
- **4 `picture`** — `image/png` boxes by size, which our reading does not emit here.
- **2 notes** — the footnote and the endnote. We read each at its mark (C167, C178); Docling lists
  them among its first items.

**The rule measured: a note is paired by its words, not its place.** `pair_notes` pairs a footnote
still unanswered on one side with the other side's footnote of the same text, and the row keeps the
reference's place. Only notes are paired this way: for any other item the same words in two places are
a repetition, and pairing them would claim an agreement about a line the two readings do not share.

**Measured, with the corpus ratchet.**

| | before | with the rule |
|---|---|---|
| rows | 117 | **115** |
| `same` | 84 | **86** |
| rows only ours | 7 | **5** |
| rows only the reference's | 19 | **17** |
| `footnote` recall | 0 of 2 | **2 of 2** |
| reading order | 90.5% of 91 pairs | **90.5% of 91 pairs** |

The ratchet reports **16 passed**; no held number fell, so the rule lands. The new
`a_note_is_paired_by_its_words_where_it_stands` pins it in the comparison's own tests (ui 142 passed),
and `documentation_test` holds the suite at 1,517.

**What round 9 still holds, in size order.** The 13 unanswered `text` items — the super/subscript
fragments, where the reference reads a piece of our word and `run_of_words` refuses a piece on
purpose — then the 4 pictures. Neither is a table/list question.

## C180 — a note named twice is read once, and the id pairing is pinned (2026-12-09)

**What was already true.** C178 replaced the counting with ids: a mark records the note's `w:id`,
a note element's items are its span, and a mark answers the note of its own id. So a reused or
out-of-order id no longer shifts a later note onto the wrong paragraph, and
`a_mark_answers_the_note_with_its_own_id` already covers the out-of-order part.

**What this cycle adds.** The one case the pairing had not settled: two marks naming one id. Word can
point a second mark at the same note. The note is one item of the reading, so it is read **once**,
after the first paragraph that names it; the second mark adds nothing, because the same note twice
would be a repetition the document does not have. The pairing now skips an emptied span explicitly
(`position(|(note_id, span)| *note_id == id && !span.is_empty())`) rather than relying on `mem::take` leaving an
empty one, and says so in the comment.

**Test.** `a_note_referenced_twice_is_read_once_at_its_first_mark`: one note of id 2, marked in two
paragraphs; the reading is `One`, `Shared note.`, `Two`, `Three`.

**Checks.** Docx suite **71 passed**, corpus report **16 passed** with every held number unchanged,
`documentation_test` **4 passed** with the suite at **1,518**.

## C181 — round 9's table boundary censused, one rule built, and refused (2026-12-09)

**The numbers named were not found, and the census says why.** C168's "calibre_demo's 174 table ×
paragraph and 105 table × list_item crossings" do not reproduce on this tree:

- at **row** level, `calibre_demo` holds 6 tables against the reference's 6 and **no row** puts a
  table of ours opposite a paragraph or a list item (C179);
- at **cell** level, 4 reference `text` items and 12 `list_item`s lie inside one of our tables' cells,
  with 79 outside; 137 of our cells hold the text of a reference paragraph exactly. Neither number is
  174 or 105, and neither is a crossing of *reading*: the document's tables are the reference's tables.

**Where the boundary really is, corpus-wide.** Counting the documents whose table counts differ in the
accepted baseline: `irs_f1040` **8 against 0**, `arxiv_attention` 12 against 4, `drawing` 12 against 7,
`math_layernorm` 6 against 3, `math_batchnorm` 6 against 3. `irs_f1040` is the purest case: we read 8
tables and the reference reads none — it reads 457 `text` items and 34 `list_item`s where we see a
two-column grid.

**What those 8 tables are.** Every one is two columns, and every left cell ends in a dot leader with
the line's number to its right: `1d`, `7a`, `14`, `21`, `25a`. They are the *lines of the form*, not a
grid — and label precision says so: `table 0/8`, none of ours answered.

**The rule built.** In the layout, a run of table rows whose every row has two cells and whose left
cell ends in a leader of five or more dots/spaces is a form's lines: read each row's runs as text
instead of emitting a table (`is_form_lines`, `ends_in_leader`).

**Measured: refused.** `irs_f1040` reads worse — **rows that differ 78 → 85**, and **form items placed
359 → 124 in 10 rows**. The second number is the cause: those dot leaders are what the placed drawing
groups into a form's line, and reading them as text takes the leaders out of the geometry the placed
rows are made from. The rule answered the difference count and broke the form.

**Refused and reverted byte-identical.** `git status` is clean; the corpus report is **16 passed**,
census 487, headings 227 of 234, and `irs_f1040` is back to 8 tables, 78 differs, 359 placed items.
Nothing was committed but this record.

**What round 9 learns.** A table of ours answered by no table of the reference is not always a
misread grid: on `irs_f1040` it is the form's rows, and the placed drawing depends on them. A rule for
this boundary has to keep the leaders' places, or place what it converts.

## C182 — the checkbox grid tried twice, and refused twice (2026-12-09)

**The census first, and it corrects the premise.** `irs_f1040` reads **66** checkbox items
(`checkbox_unselected`), and the reference reads **51** of its own — with **50 answered and 47 agreed**
before any change. The boxes are not noise the reference lacks; they are a label both readings share.
So the 98 order crossings are not "boxes that should not be there": they are boxes placed, or paired,
in a different order.

**Candidate 1 — the box is a mark on its line, not an item.** Where a line of ours holds the box's
vertical span, the caption is merged into that line's text and no checkbox item is made. Refused:
`irs_f1040` **rows only the reference 23 → 29**, **checkbox recall answered 50 → 48**, **agreed 47 → 13**,
`text` recall 438 → 437, placed items 359 → 356. Merging the caption back removes the item the
reference has.

**Candidate 2 — insert the box before the block it stands on.** The existing rule inserts before the
first block whose *top* is below the box's top; a box is small and sits beside its caption, so that
puts it after the whole line. Inserting before the block whose vertical span holds the box refused as
well: **rows only ours 20 → 24**, **rows only the reference 23 → 28**, **reading order 96.733% →
95.925% over 88 matched blocks**, **checkbox answered 50 → 45, agreed 47 → 43**, `section_header`
agreed 3 → 2.

**Both reverted byte-identical.** `git status` is clean; corpus report **16 passed**, pipeline suite
29 passed (1 ignored bench). Nothing was committed but this record.

**What it teaches.** The current rule — the box before the first block that starts below it — is the
best of the three measured positions, and the order loss is not in where the box is put. Moving it
earlier costs agreement with the reference's own order (it reads a line's text before the box), so the
remaining 98 crossings are a *pairing* question again, not a placement one. On this document the
readings' orders differ because Docling reads the caption with the line and we read the box beside
it — and that difference cannot be closed by moving a box.

## C184 — the grid read row by row, and refused (2026-12-09)

**The census first.** `irs_f1040` compares in 210 rows: 30 same, 78 differ, 30 contained, 20 only ours,
23 only the reference's, 29 placed. Our 8 grids appear as **8 rows**, each `Contained`, and each of
them absorbs four to six items of the reference at once: one row of ours holds
`6b`, `7a Capital gain…`, `7a`, `8 Additional income…`, `8`. The reference reads a form's line as a
label *and* its number; we read the whole grid as one block. So the crossings are inside those 8
contained rows, and the number of items a row holds is the reason.

**The rule built: a grid row is one line.** After layout, each table element is unrolled into one text
item per row, its cells joined in the order they stand — a row is what the reference reads as a line.

**Measured: refused, and hard.** Seven documents read worse:

- `irs_f1040`: **form items placed 359 → 19** (29 rows → 3), **rows that differ 78 → 87**.
- `arxiv_attention`: **rows only ours 67 → 86** (26 a piece of one item), **rows only the reference
  26 → 29**, **table recall answered 3 → 0 of the reference's 4**, agreed 3 → 0, order 99.173% →
  99.168%.

The placed count is the cause, again: the reference's dot leaders are placed only where a block of
ours covers them, and a grid is that block. Without the grid, 340 placed items lose their cover and
fall back to one-sided rows.

**Refused and reverted byte-identical.** `git status` is clean; corpus report **16 passed**, census
487, headings 227 of 234, `irs_f1040` back to 78 differs and 359 placed items. Nothing was committed
but this record.

**What it closes.** C181 refused the same unrolling at the layout stage for the same reason; this
cycle shows the pipeline stage pays it too, and that the crossings are *inside* a contained row, not
between rows. A grid of a form cannot be split into lines while the placed drawing needs the grid to
cover the leaders. Round 8's checkbox-and-grid residual on `irs_f1040` is closed as a reading
question that the placement rules forbid.

## C188 — a cell keeps its lines (2026-12-09)

**The census first, and the premise corrected.** The request said 174 crossings are our table where the
reference has paragraphs and 105 where it has list items. The first is a misreading of C167's record,
which says "174 crossings of `table × table` and 95 of `table × table`/`list_item`" — not table against
paragraphs. On today's tree `calibre_demo` compares in **115 rows**, and **6 of them hold one of our
tables, each against one of the reference's 6 tables, `Same` in all 6**. There is no row in either
direction where our table stands against the reference's text or list items.

**What the 6 tables actually are.** Cell for cell, all six grids are identical to the reference's —
sizes 6×2, 6×6, 8×4, 1×2, 2×2 and 13×13, same words in the same slots — with **one** difference: the
2×2 demo table's first cell holds two paragraphs, and we joined them as `One Three` where the
reference keeps `One` and `Three` on their own lines. The crossings C167 counted are cell order inside
a table both readers agree is a table, not a misread kind.

**The rule.** A cell holds paragraphs, and the line between two of them is part of what it holds: the
cell's text joins its paragraphs with a newline, not a space.

**Measured — no held number falls.** Corpus ratchet **16 passed**; `calibre_demo` stays 115 rows, 86
same, 3 differ, 4 contained, 5 only ours, 17 only the reference's, agreement **100.0%**, order **90.5%
of 91 pairs**; census 487, headings 227 of 234. The rule moves no number because the ratchet compares a
table as one block.

**Checks.** docx parser **71** (its `a_table_in_a_cell_belongs_to_the_cell` now pins `outer\nafter`),
formats goldens **11**, markdown goldens **17**, corpus **16**. One golden moved:
`test-data/golden/yaml/calibre_demo.yaml` now writes the cell as two lines.

**Kept.** The cell text is what a reader of the model sees, and `One Three` says the two lines are one
row of words. The rule costs nothing on the ratchet and is the only defect the six grids have.

## C189 — the C174 record corrected, and its numbers run again (2026-12-09)

**What was wrong.** C174's entry read as though its build were C170's, priced again: it gave the 35
items and the 452 census without saying that those numbers come from a *different* fold, and it did
not say that the extra refusal is a document C170 never named. The commit message had it; the record
did not.

**What the build actually changed, against C170's.** `same_words` joins `contained_in` with the
`comparable` guard removed from the equality arm, so an item equal to one of our **formula** blocks
folds as well as one equal to a text block. C170's guarded build took **27** items and measured **458**
on three refused documents; this one takes **35** and measures **452** on four.

**Checked against a run, not the note.** The rule was re-applied to today's tree and the corpus
report run with `--nocapture`. It prints, in the ratchet's own words:

```
4 document(s) now read *worse* than the baseline:
    arxiv_attention: rows only ours 67 → 70, 21 of them a piece of one item of the reference's
    basicapi: rows that differ 1 → 2
    irs_f1040: rows only ours 20 → 22, 3 of them a piece of one item of the reference's
    math_seq2seq: text recall: agreed 246 → 245 of 268, form line(s) placed: 10 row(s) for 12 item(s) → 11 for 13
```

Unanswered reference items **487 → 452** (35 taken); `basicapi` 9 rows → 8 with `contained` 0 → 1;
`contained` rises `arxiv_attention` 27 → 52, `math_seq2seq` 52 → 88, `tracemonkey` 44 → 68,
`irs_f1040` 30 → 42, `calibre_demo` 4 → 6.

**One claim withdrawn.** The entry said the `contained` rows "rose only 2 → 7". That is not what the
report shows: `contained` rises on every document the fold reached, as listed above. The 2 → 7 was a
count of something narrower that the entry did not name, so it is replaced by the measured rise.

**Reverted byte-identical again.** `diff.rs` is back to the tree's text; corpus report **16 passed**;
`calibre_demo` 115 rows, 86 same, 4 contained; `irs_f1040` 78 differ, 359 placed items. Only this
record and the `plan.md` paragraph are committed.

## C192 — C188 broke the .doc bridge test, and it now has its own cache (2026-12-09)

**The failure.** `a_legacy_doc_is_read_through_libreoffice_as_a_document` failed at
`cli_test.rs:14491`, "no cell saying `North South`". The merged cell of the fixture's table holds
`North` above `South`, and C188 made a cell keep the line between its paragraphs — so the cell reads
`North\nSouth` and the assertion no longer found it. The test was green before C188 and the gate that
proved it ran before C188, so the change landed with a stale expectation. It fails with and without a
cold cache: it was not a cache problem.

**The two fixes.** The assertion expects `North\nSouth`, with the reason in a comment. And the test now
runs the CLI with a cache of its own (`PDFE_CACHE_DIR` = its workspace's `cache` folder), as the other
two bridge tests already did, so a conversion cached by another test or an earlier run cannot answer
for the bridge.

**Checked.** `a_legacy_doc_is_read_through_libreoffice_as_a_document` **1 passed** with a cold cache
and again with the default one; `a_bridge_budget_refusal_fails_the_legacy_document` **1 passed**;
`our_output_agrees_with_real_docling_conversions` **1 passed** (the formula table is read from
`compare-baseline.json` and is not stale); the whole `cli_test` target **155 passed**; the documentation
test **4 passed** at 1,518.

## C193 — a row across the band, measured and found inert (2026-12-09)

**The candidate.** `reads_as_columns` decides whether a grid the page's gutter runs through is a
table or the page's two columns. It refused on the first cell that reached across the band — "a table
with one is a table". The candidate: a row set through the columns (a heading across them, a wide
figure's caption) is passed over instead, and only a grid whose **most** rows cross stays a table
(`across * 4 <= rows.len()`).

**Measured: nothing moves.** The corpus ratchet passes with **16 passed** — no held number falls — and
no held number rises either. Regenerating `tracemonkey`, `arxiv_attention`, `math_seq2seq`,
`math_batchnorm`, `math_gan`, `math_layernorm` and `irs_f1040` gives **byte-identical JSON** to the
run before the change (`diff` finds no difference in any of the seven). The layout suite is **80
passed** and the markdown goldens **17 passed**, unchanged.

**What that means.** The guard never fired on the corpus: no grid on these pages has a crossing row
that `reads_as_columns` refuses, so this is not where the column boundary is decided. The two-column
pages are split by the XY-cut above it, and their order is already 98.5–99.2%.

**Refused and reverted byte-identical.** A rule that changes no output is not a rule this project can
defend; `git status` is clean and the corpus report is **16 passed**. The column model's next candidate
must be found on a page where a boundary is actually misread, and this cycle's census did not find one.

## C196 — the redline showed a cell's two lines as one (2026-12-09)

**What the full gate found.** The suite was **1,514 passed, 3 failed**: the three docx redline tests
that render a merged table cell —
`docx_redline_renders_a_changed_table_cell_as_a_structured_table`,
`docx_redline_keeps_cell_markers_on_values_after_a_row_is_inserted` and
`..._after_a_row_is_removed`. All three failed on the same assertion: the merged cell was expected as
`<td rowspan="2">North South</td>`.

**Why.** C188 made a table cell keep the line between its paragraphs, so the cell's text is
`North\nSouth`. The redline wrote that text straight into the cell, and the assertions still asked for
the space-joined words.

**The fix.** `table_cell_html` turns a cell's newlines into `<br>`. A report is HTML, where a raw
newline collapses to a space, so the two lines have to be a line break to be two lines. The three
assertions expect `<td rowspan="2">North<br>South</td>`, and the negative check that the cell is not
`North South | 42 | 7` stays as it is.

**The full suite afterwards.** **rc=0 in 463 s, 105 targets, 1,517 passed, 0 failed, 1 ignored**
(`preview_cost`). The redline target is **19 passed**; the formats goldens are **11 passed** and did not
move, so no report golden changes.

**The two items this cycle was asked for were already in place.** `FORMULA_COUNTS` is gone and the
docling test reads `compare-baseline.json`; both `.doc` bridge tests (and the refusal test) set
`PDFE_CACHE_DIR` to their own workspace folder. Neither caused a failure in this run.

## C197 — a placeholder answered by the covering block, measured and refused as inert (2026-12-09)

**The rule, as asked for.** A reference item with no letters that stands alone on its row is answered
by the block of ours whose box covers it: not a row of its own, not a row that differs.
`answer_placeholders` ran after the fold and the note pairing and before `place_letterless`. It took
the item onto the row of a covering block of ours — a text block, not a formula — that held nothing of
the reference's yet, and set that row `Contained`, by place.

**Measured: it never fires.** Corpus ratchet **16 passed**, no held number falls, and the unanswered
census is **485 before and 485 after** the rule (measured twice: HEAD without it, then with it). The
debug counter on `irs_f1040` says why:

```
candidates=359 targets=20 answered=0 with_place=359 same_page_pairs=2510 best_overlap=0.000
item=Place { page: 1, left: 396.0, top: 490.0, right: 398.2, bottom: 497.0 }
```

**Why.** `irs_f1040`'s 359 placeholders are thin boxes — 2 pt wide, 7 pt tall, a dot of a leader — and
they lie on rows our blocks already share with the reference's own items. The rows of ours that stand
with nothing of the reference's are **20**, and none of them covers a placeholder: over 2,510 same-page
pairs, the best share of the smaller box is **0.000**. The relationship the refusal imagined — a
placeholder standing inside a block of ours that stands alone — does not occur at row level.

**What this says about the residual.** The 359 placeholders of `irs_f1040` are not unanswered: the
placement rule (`place_letterless`) answers every one of them, and it never asks whether a block
covers the box. The census's 485 is therefore not a place where "the block that covers it" is the
missing rule; this build could not move it by a single item.

**Refused and reverted byte-identical.** `git status` is clean and the corpus report is **16 passed**
with the census at **485**. A rule that fires zero times cannot be defended, and no held number moved
in either direction.

## C198 — C173's fold re-measured with its guard kept: the 11 still cost (2026-12-09)

**What was built.** C173's fold exactly, on today's tree: `letterless_in_place` no longer asks
`comparable`, and a table may hold a letterless item, while the guard C173 kept is still there — a
holder's row has to hold words of the reference already, so no placeholder stands alone and no row is
turned into a disagreement by one.

**Measured.** The census falls **485 → 474**: **the same 11** C173 folded. The costs are the same three
the ratchet named then, and they are the whole of what the 11 buy:

```
3 document(s) now read *worse* than the baseline:
    math_gan: rows that differ 48 → 50
    math_layernorm: rows that differ 78 → 79
    math_seq2seq: rows that differ 80 → 84
```

**So the 11 are not free.** Six rows that agreed or were contained before now differ, across three
mathematics documents, and the guard the request asked to keep was already in C173's build — it is what
leaves the other 38 out, and it does nothing for these 11. The cost is not a placeholder standing
alone: it is an equation's letters. A formula block whose text is `x = 1` and an item of the
reference's that says the same thing are not the same words in two producers' hands, and folding one
onto the other moves a row from `Same` or `Contained` to `Differs`.

**Refused and reverted byte-identical.** `git status` is clean, the corpus report is **16 passed**, the
census is back to **485**, and the three documents' `differs` are back to 48, 78 and 80. A held number
fell, so the rule is refused.

## C199 — the caption beside a column, cut and refused (2026-12-09)

**The known cause.** The layout's own test says it: a caption set in the lane beside column text is
spliced into it, because the gutter between a column and that lane is narrower than the gap `runs_of`
cuts at. `tracemonkey` reads 7 captions where the reference has 12, and the test names the five.

**The rule, in two parts.** A cell that begins a *numbered* caption — `Figure 2.`, `Table 1:` — starts
a new run (`starts_a_numbered_caption`, so `Figure 7 shows …` does not), and that run is marked `cut`
so the paragraphing does not join it back.

**Measured, and refused.** The cut alone changes nothing at all: 449 rows before and after, because the
paragraphing joins the run straight back. With the run marked `cut`, the printed captions rise to 11 of
12 and the census falls **485 → 481**, but two documents read worse:

| document | before | with the rule |
|---|---|---|
| `tracemonkey` rows that differ | 144 | **149** |
| `tracemonkey` rows only ours | 97 | **101**, 28 of them a piece of one item |
| `tracemonkey` text recall agreed | 238 | **235** of 338 |
| `tracemonkey` order | 98.565% over 183 | **98.527% over 184** |
| `math_batchnorm` rows only ours | 73 | **74**, 19 of them a piece of one item |
| `math_batchnorm` text recall agreed | 106 | **105** of 136 |

**What it teaches.** The captions are recovered, but the price is the paragraph they were spliced into:
cutting them out splits a column's line away from its own text, and the reference reads that line whole.
Four items are answered and nine rows are lost. The placed cover is untouched, so this is not C182's
cost — it is the splice itself: the paragraph and the caption beside it are one row of the page and two
items of the reading, and this rule says one of them (the caption) at the other's expense.

**Refused and reverted byte-identical.** `git status` is clean, corpus report **16 passed**, census
**485**, `tracemonkey` 144 differs and 97 only ours. Round 10's caption line is closed at this price:
the caption cannot be cut out of the line without cutting the line.

## C200 — the page and the pair the plan asked for (2026-12-09)

**What was asked.** The plan's last step: do not write another boundary rule until one page and one
pair say where the reading goes wrong. This cycle names them, read-only.

**`tracemonkey`, page 8.** Our reading puts `6. Implementation` — right column, 317 pt from the left,
317 pt down — **before** `5.2 Register Allocation` — left column, 54 pt from the left, 601 pt down. The
reference reads the left column first and then the right. Those two headings are a genuine order error
of ours, and so is page 10's pair: `7. Evaluation` (right, 430) before `6.6 Correctness` (left, 621).
Both pages are read **row by row across the gutter** where the page's own columns say otherwise.

**The other inversion named on the way.** `arxiv_attention` has exactly one, on page 4: the reference
lists the figure's label `Multi-Head Attention` *after* `Figure 2: …`, at the top of the page where its
twin label stands. The reference is wrong there; our order is the page's. It must not be chased.

**Where the fault is, in code terms.** `xy_cut` splits on the widest uncovered band and requires each
side to cover a quarter of the height (`COLUMN_COVERAGE`, `both_cover_the_height`). On these two pages
the split is not made, so the runs are ordered by their rows. The candidate is a page whose blocks form
two columns with a full-width block among them: the split has to be taken at the gutter and the band
closed at that block, which is C193's rule and was inert *only* because it was asked at the grid stage
instead of the XY-cut.

**Nothing built.** `git status` is clean; corpus **16 passed**, census **485**.

## C201 — the gutter closed at a spanning block: measured and refused (2026-12-09)

**The rule.** `tracemonkey` pages 8 and 10 are one column above and two below (C200). The XY-cut is
refused there because a block reaches across the would-be gutter. The build cut the page under the
lowest such block — `split_below_the_span`, taking the widest x band whether or not anything crosses it
— so each half finds its own columns.

**Measured: eight documents worse.** The census falls **485 → 396**, and the ratchet names eight
documents:

| document | before | with the rule |
|---|---|---|
| `arxiv_attention` rows that differ | 87 | **114** |
| `arxiv_attention` rows only ours | 67 | **153**, 63 of them a piece of one item |
| `arxiv_attention` caption recall agreed | 5 of 9 | **2** |
| `arxiv_attention` list_item recall agreed | 10 of 43 | **8** |
| `irs_f1040` rows that differ | 78 | **90** |
| `irs_f1040` text recall answered | 438 | **391** of 457 |
| `irs_f1040` text recall agreed | 315 | **279** |
| `irs_f1040` form lines placed | 29 rows for 359 | **33 rows for 407** |
| `basicapi` rows only ours | 1 | **2** |

**Why it fails.** The widest x band on a page is not always a gutter: `arxiv_attention`'s pages carry
figure labels and margin stamps that leave the widest gap beside them, and cutting there tears the
figure's words away from the caption and the body. `irs_f1040`'s form is one page of lines with a wide
blank between its label column and its amount column; cutting under a spanning block there reorders the
form's own lines. The band is a *width*, and a gutter is a width plus both sides running the page — the
guard this rule dropped, `both_cover_the_height`, is what keeps the page intact.

**Refused and reverted byte-identical.** `git status` is clean, corpus report **16 passed**, census
**485**. `tracemonkey`'s three pairs stay the price of the guard that protects the other eight
documents, and this cycle closes the band-closing candidate at the XY-cut stage as well.

## C202 — the guard put to the test: it is right on every page it refuses (2026-12-09)

**What the plan required.** No further boundary rule until a page is shown where
`both_cover_the_height` refuses a split the page's own columns call for. This cycle looked for that
page, on the seven two-column documents, with the guard instrumented to print each refusal and the two
sides' share of the page height.

**What it found.** **18 refusals**, and not one of them is a column:

```
tracemonkey      left=0.08 right=1.00 of  98pt      irs_f1040   left=1.00 right=0.15 of  67pt
tracemonkey      left=0.16 right=1.00 of  52pt      irs_f1040   left=0.21 right=1.00 of  57pt
math_seq2seq     left=1.00 right=0.05 of 141pt      math_layernorm left=0.12 right=1.00 of 31pt
math_seq2seq     left=0.07 right=0.89 of  98pt      tracemonkey left=0.35 right=0.18 of  23pt
```

Every one has a side covering **0.21 or less** of the page: a caption's lane, a margin stamp, a single
figure label, or a 23 pt fragment. The guard is doing exactly what it says — refusing a split where one
side is not a column — and the accepted splits are where both sides do run the page. There is no page
in this corpus where the guard is wrong.

**What that settles.** The column boundary is closed with evidence, not with a failed build: the three
pairs it would buy on `tracemonkey` are the price of a guard that is right 18 times out of 18. No
further gutter, band-closing or grid rule will be built.

**Where the mass actually is.** The label table, from the same run:

| label | ours | reference | answered | agreed | recall |
|---|---|---|---|---|---|
| `list_item` | 184 | 301 | 276/301 | **136** | **45.2%** |
| `caption` | 59 | 56 | 38/56 | 30 | 53.6% |
| `formula` | 101 | 132 | 86/132 | 86 | 65.2% |
| `text` | 1567 | 2919 | 2588/2919 | 2155 | 73.8% |

`list_item` is the single largest gap on a number we already hold: **140 items we meet and label
`paragraph`**, against 165 we never meet at all. That is a labelling rule, not a boundary, and it is
where this project's next measurable gain is.

**Nothing built.** Instrumentation reverted byte-identical; `git status` clean; corpus **16 passed**,
census **485**.

## C203 — the bibliography marker `[5]`, measured and refused (2026-12-09)

**The census that chose it.** Of the reference's **301** `list_item`s, 62 match one of our blocks with the
same label, and **221** are inside a block of ours. The largest family among them is the bibliography:
the reference's item is `Kyunghyun Cho, Bart van Merrienboer, …`, and our block is
`[5]Kyunghyun Cho, Bart van Merrienboer, …` — the marker glued to the words, so our reading has no marker
to split and labels the line `paragraph`. The reference's item carries **no** `[5]` at all: among all 301,
**0** begin with one.

**The rule.** `split_marker` takes a bracketed number as a marker: `[5]` is the marker, the rest its
words, so the line is a `list_item` whose text matches the reference's.

**Measured: three documents worse.**

| document | before | with the rule |
|---|---|---|
| `arxiv_attention` rows only ours | 67 | **72**, 25 of them a piece of one item |
| `arxiv_attention` text recall agreed | 368 | **359** of 401 |
| `math_gan` rows that differ | 48 | **64** |
| `tracemonkey` rows that differ | 144 | **146** |
| `tracemonkey` text recall agreed | 238 | **234** of 338 |

The census falls **485 → 483** — only 2 items answered — and 30 rows change for the worse.

**Why.** The marker is not the words: taking `[5]` out of the text makes our block say less than the
page does, and where the marker stands *inside* a joined block (`…[4]A. Author…[5]B. Author…`) the
split fires once and leaves the rest unsplit, which is the `math_gan` cliff (48 → 64 differs). A
bibliography is a list to the reference and a run of paragraphs to us, and the number is part of the
words in one reading and not in the other; the rule cannot have both.

**Refused and reverted byte-identical.** `git status` is clean, corpus **16 passed**, census **485**,
`arxiv_attention` 67 only ours and 368 recalled, `math_gan` 48 differs, `tracemonkey` 144 and 238.

## C204 — the full gate on today's HEAD (2026-12-09)

Run cold: `PDFE_CACHE_DIR=$(mktemp -d) DOCLING_PY=… ./scripts/test.sh --full --no-fail-fast`.

**rc=0 in 524 s, 105 targets, 1,517 passed, 0 failed, 1 ignored** (`preview_cost`, a bench run by hand).

**No test was failing before the run.** `FORMULA_COUNTS` does not exist in `crates/` (0 files), and the
docling test reads `compare-baseline.json`; `cli_test.rs` sets `PDFE_CACHE_DIR` in **3** places, so all
three bridge tests own their cache. The three failures this cycle was asked about were the redline tests
C196 fixed, and this run confirms they stay fixed.

## C205 — the line across the gutter, measured and refused twice (2026-12-09)

**What the census said.** `tracemonkey` page 8's paragraphs are interleaved: `Every time the trace
recorder emits a LIR instruction, the in- Figure 9. Tagged values… struction is immediately pa…`. The
row itself is cut (the instrumentation shows a left cell at 54–293 and a right cell at 317–556, 24 pt
apart, past the row's own 13.4 pt break), and the **logical-line join** puts the two back together
because no gutter was found on the page to mark the cut.

**The rule.** Two runs on one baseline further apart than the row's own break are two lines: `far_apart`
in the line join, the same gap `runs_of` cuts at.

**First measurement — a heading lost.** Census **485 → 454** (31 items), but `irs_f1040` loses a heading,
6 → 5 of 6, and the panel fails: 227 of 234 headings becomes 226.

**Second measurement — prose only.** The rule restricted to runs longer than `PROSE_CELL_CHARS` (a form's
label and value are one item). Four documents read worse:

| document | before | with the rule |
|---|---|---|
| `tracemonkey` rows that differ | 144 | **156** |
| `tracemonkey` rows only ours | 97 | **125**, 41 of them a piece of one item |
| `tracemonkey` reading order | 98.565% | **98.436%** over 187 |
| `tracemonkey` placed items | 52 in 32 rows | **39** |
| `math_batchnorm` rows that differ | 98 | **103**, only ours 73 → **105** |
| `math_layernorm` rows that differ | 78 | **80** |
| `irs_f1040` rows that differ | 78 | **79** |

**Why.** The interleaving is real, but the two halves of the interleaved line are **one item to the
reference** as well: Docling reads the left column's line and the right column's line as the same block
when they stand on one baseline. Splitting them at our end answers 19 to 31 items and costs 40 rows on
the documents that carry columns. The page's own columns are not a line boundary; they are a block
boundary, and the XY-cut is where a block boundary is made — C201 measured that and it cost eight
documents.

**Refused and reverted byte-identical.** `git status` is clean, corpus **16 passed**, census **485**,
headings **227 of 234**, `tracemonkey` 144 differs and 97 only ours.

## C206 — a placeholder answered by its cover, no row changing class (2026-12-09)

**The rule.** C197 asked this of blocks whose row held nothing of the reference's and found none, because
it used `place_agreement`. This build searches **every** block of ours and asks only that the item's own
box be half covered by it (`overlap_place` over the item's box): the item goes onto that block's row, the
row keeps its verdict and its note, and the item's own row goes away. No row changes class.

**Measured: it fires, and the placed rows pay for it.** The census stays at **485** — the items were
never unanswered — and three documents lose their placed items:

| document | before | with the rule |
|---|---|---|
| `irs_f1040` form items placed | 359 in 29 rows | **351 in 27 rows** |
| `math_seq2seq` form items placed | 12 | **0** |
| `tracemonkey` form items placed | 52 in 32 rows | **0** |

**Why.** These items were already answered: `place_letterless` gives each letterless item a `Placed`
row, and that row is the answer. Moving the item onto a block's row, with no class change, does not add
an answer — it takes the item off the placed row that held it, and the placed count is what the corpus
holds. The two rules are asking the same question and only one can hold the item.

**What that settles.** The letterless class is not a comparison gap at all. Each of those items either
stands on a placed row (answered) or has no box to be placed by (unanswerable). There is nothing for a
"covering block" rule to add, and three builds have now said so from three directions: C170's
`covered_place`, C197's row-level search, and this one.

**Refused and reverted byte-identical.** `git status` is clean, corpus **16 passed**, census **485**,
`irs_f1040` 359 placed items in 29 rows.

## C207 — what a column boundary would change, measured before any code (2026-12-09)

**`drawing` is not a column document.** It is a `.docx`: one page, 172 text blocks, 12 tables, 16
pictures, and no page layout to put in columns. Its order — 93.9% of 158 pairs, 9.7 inverted — is the
order of the Word file's own body, not a reading of a page. **A column boundary changes nothing there**,
and no layout rule can be measured against it.

**`tracemonkey` is the case, and its ceiling is 3 pairs.** Its inversions are the two pages and the three
pairs C200 named (`6. Implementation` before `5.2 Register Allocation` on page 8; `7. Evaluation` before
`6.6 Correctness` on page 10). Reading those pages in column order takes the order from **98.565% of 183
pairs to 100%** — **+1.435 points, +3 pairs** — and nothing else moves.

**The headings do not move at all.** A column boundary changes where a block stands in the reading, not
what it is labelled. Measured on `tracemonkey` today: the reference has **28** `section_header`s, our
reading meets **18** of them by their own text and gives all **18** a heading label. The other **10**
(`3.1 Traces`, `Type specialization.`, `3.3 Blacklisting`, …) are not met at all — their words stand
inside longer blocks of ours — which is a reading question about joining, and no reordering can answer
it. So: **order +3 pairs, headings +0.**

**And the three ways to get those 3 pairs have all been measured and refused** in this round: the guard
is right 18 times out of 18 (C202), the band-closing rule costs 8 documents (C201), and the line-level
split costs 4 documents and an `irs_f1040` heading (C205).

**Nothing built.** `git status` is clean; corpus **16 passed**, census **485**.

## C208 — the full workspace gate on today's HEAD (2026-12-09)

Run cold: `PDFE_CACHE_DIR=$(mktemp -d) DOCLING_PY=… ./scripts/test.sh --full --no-fail-fast`.

**rc=0 in 565 s, 105 targets, 1,517 passed, 0 failed, 1 ignored** (`preview_cost`). Not one failure to
report.

**On the premise.** The last two full gates ran *after* C188, not before it: C196 (`c89fccb`) is the run
that found the three redline failures C188 caused and fixed them, and C204 (`7c1ba9d`) re-ran the whole
suite green after that. The bridge test C192 fixed was the third of C188's stale expectations. All three
of C188's stale expectations — the bridge test's merged cell, and the redline's three assertions — were
found by those runs and corrected; this one confirms none is left.

## C209 — `tracemonkey` page 8 printed both ways: the swapped pairs named (2026-12-09)

Read-only. Our blocks and the reference's, in each reading's own order, with boxes. The page is 612 ×
792 pt; the reference's `t` is bottom-up, so it is flipped here to read the same way as ours.

**The reference reads two narrow columns.** Its 29 blocks are at most **239 pt wide**: the left column at
l=54…293 and the right at l=317…556, with the left column read whole (its 0–16, ending `5.2 Register
Allocation` at t=604) and then the right (17–28, starting `Figure 9` at t=160).

**Our reading merges most rows.** Of our 35 blocks, 20 are **489–558 pt wide** — the left column's line
joined to the right column's on the same baseline. Our block 1 is `Every time the trace recorder emits a
LIR instruction, the in- … struction is immediately pa…`: the left line (l 54–293) and the right line
(l 317–556) as one paragraph. The narrow blocks we do keep are the bold ones (`6. Implementation` l=317
w=94, `6.1 Calling Compiled Traces` l=317 w=115, `5.2 Register Allocation` l=54 w=94) and the list items
that end a bullet's words.

**The pairs that are swapped, exactly.** Ours is row-major; the reference's is column-major, so three
pairs invert:

| | our block | box | our # | their # |
|---|---|---|---|---|
| A | `6. Implementation` | l=317 t=317 (right column) | 9 | 19 |
| A | `5.2 Register Allocation` | l=54 t=601 (left column) | 30 | 14 |
| B | `6.1 Calling Compiled Traces` | l=317 t=571 (right column) | 28 | 25 |
| B | `5.2 Register Allocation` | l=54 t=601 (left column) | 30 | 14 |
| C | `called as functions using standard native call…` | l=317 t=601 (right) | 31 | 26 |
| C | `We use a simple greedy register allocator…` | l=54 t=615 (left) | 32 | 15 |

Page 10 repeats shape A: ours puts `7. Evaluation` (l=317, t=430) before `6.6 Correctness` (l=54, t=621).

**What the evidence says the fault is.** Two faults, and they are separable: (1) the line join folds the
two columns' lines into one 489–558 pt block for body text but not for bold headings, and (2) the blocks
that survive the join are ordered by y, so a right-column heading lands before the left column's end. A
column boundary must fix both, and C205 measured (1) alone at four documents worse.

**Nothing built.** `git status` is clean; corpus **16 passed**, census **485**.

## C210 — the reading change with the most reach, and its refusal (2026-12-09)

**Which single change has the most reach.** Measured before building: our reading emits **2,344** text
blocks where the reference has 2,919 items, and **1,404 of our blocks hold two or more of the reference's
items**. No other candidate in this project touches more than 140 items. The mass is not in a boundary;
it is in the **granularity** of the blocks we emit.

**The change tried.** `paragraphs_in` breaks a paragraph on a short line, an indent or a size change, and
**never on a vertical gap**. The rule: a gap wider than half the line's size ends the block, which is the
only signal that survives justified text (where a paragraph can end on a full line).

**Measured: six documents worse.** Census 485 → 478 — **7 items** — for this:

| document | before | with the rule |
|---|---|---|
| `math_seq2seq` rows that differ | 80 | **100** |
| `math_seq2seq` rows only ours | 58 | **74** |
| `math_layernorm` rows that differ | 78 | **85** |
| `math_layernorm` rows only ours | 77 | **109**, 52 of them a piece of one item |
| `math_gan` rows that differ | 48 | **52**, only ours 79 → **91** |
| `irs_f1040` rows that differ | 78 | **84**, text answered 438 → **424**, agreed 315 → **302** |
| `arxiv_attention` rows that differ | 87 | **91** |
| `math_batchnorm` rows that differ | 98 | **99** |

**Why.** The reference's fine items are not paragraphs we failed to break: they are **lines and fragments
of the same paragraph**, and Docling's item boundaries fall inside our sentences. Splitting at our own
gaps cuts where the reference does not, so each split makes a row the reference does not have — the
"rows only ours" rise on every mathematics document is exactly that.

**What it settles.** Our coarser granularity is not a missed break. Matching the reference's item count
would mean reading at *its* boundaries, which are not in the page's whitespace; the 5.3 items per square
inch it reports are partly its own conventions (a text item per line of a formula, per reference entry,
and per limb of a figure). No gap, indent or size rule can recover that, and this is the fifth class to
show it.

**Refused and reverted byte-identical.** `git status` is clean, corpus **16 passed**, census **485**.

## Closing summary — the column and boundary work (2026-12-09)

**What was measured.** Eight candidates at the column boundary and the row boundary, each built,
measured against the corpus ratchet and reverted byte-identical. The measurements that decide the
question:

- The guard `both_cover_the_height` inside the XY-cut refuses **18** splits across the seven two-column
  documents, and every one has a side covering **0.21 of the page or less** (caption lanes, margin
  stamps, one figure label, a 23 pt fragment). It never refuses a column (C202).
- `tracemonkey` is the only real column case, and its whole return is **3 pairs** — 98.565% of 183 →
  100% — on pages 8 and 10, where our reading is row-major: `6. Implementation` (right column, t=317)
  before `5.2 Register Allocation` (left column, t=601) (C200, C209).
- Its headings are not affected: **28** reference `section_header`s, **18** met with a heading label
  today, and a boundary changes where a block stands, not what it is called (C207).
- `drawing` is a `.docx` with one page and no columns; the column model cannot touch it (C207).
- The line join is where the two columns' lines are merged into 489–558 pt blocks, so the page is *also*
  read line by line, not only ordered by rows (C205, C209).

**What was refused, and why.** The load-bearing reason is the same every time: the guard being removed
is what protects the rest of the corpus.

| build | its number | why refused |
|---|---|---|
| a row across the grid band (C193) | none | inert: the guard never fired |
| the gutter closed at a spanning block (C201) | census 485 → 396 | 8 documents worse; the widest band is not a gutter |
| a caption cut out of a column line (C199) | 4 items, captions 7 → 11 of 12 | 9 rows lost on 2 documents; the caption and the line are one item |
| the line split across the gutter (C205) | census 485 → 454 | 4 documents worse, or an `irs_f1040` heading lost |
| the bibliography marker `[5]` (C203) | 2 items | 30 rows; the marker is words in one reading only |
| equal-text fold, guarded and unguarded (C173, C174) | 11 / 35 items | 3 and 4 documents worse: the equations' letters differ |
| the placeholder answered by its cover (C197, C206) | 0 / 0 | the items are already answered by their placed rows; the rule moves answers |
| a paragraph break on a vertical gap (C210) | 7 items | 6 documents worse: the reference's items are fragments inside our sentences |

**State of the corpus.** Tree clean; **105 targets, 1,517 passed, 0 failed, 1 ignored** on the full gate
(C208); corpus ratchet **16 passed**; census **485**; headings **227 of 234**; **3,135 rows** (855 same,
723 differ, 558 only ours, 487 only the reference's) and **51 inverted order pairs of 1,726**. No held
number has fallen; none has risen since round 8, because every rule that moved one moved another the
wrong way.

**What is left, priced.** Order **+3 pairs** (`tracemonkey` 98.565% → 100%) by re-ordering only the narrow
blocks of a two-column page; census **−11** at 6 rows' cost; recall **+11 items** at a row cost; rows
**0**. Order is the only one of the four that moves without changing what we read.

## C213 — does any other paper interleave two columns? (2026-12-09)

Read-only. Test over all **61** documents: a page counts only when the reference itself reads it
column-major — a split x with 3+ blocks on each side where **every** left block comes before **every**
right one in the reference's own order. Then count the matched pairs we put the wrong way round across
that split.

| document | pages the reference reads column-major | pairs we invert across the split |
|---|---|---|
| `tracemonkey` | 2, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14 | **3** (p8 `6. Implementation` and `6.1 Calling Compiled Traces` before `5.2 Register Allocation`; p6 `Branch Trace` before `4. Nested Trace Tree Formation`) |
| `math_batchnorm` | 2–9 | **2** (p5 `3.4 Batch Normalization regularizes…` before `3.3 …enables higher learning`; p6 `4.2.1 Accelerating BN Networks` before `4.2 ImageNet classification`) |
| `math_layernorm` | 1 | **1** at most (`Geoffrey E. Hinton`'s author block, l=391 w=81…97, read before `Abstract`) — and that band is 97 pt, one of the C202 guard's refusals |
| `math_gan` | 6, 8 | **0** (its flags are figure axis labels) |
| the other 57 | none | — |

**So 3 is not the limit: the column shape is worth about 5 pairs, not 3.** `math_batchnorm` is a second
genuine two-column body — both columns are 229 pt wide at l=72 and l=311 — and its 98.497% of 117 pairs
is entirely this shape, so a column fix would take it to 100%.

**And the other 46 inversions are not columns.** `irs_f1040` shows 24 inversions of column *shape* by the
loose test (`Last name` at l=256 before `Home address` at l=36), but the reference reads no page of it
column-major: it is a form read row by row, and a column fix there is C201's 8 documents worse.
`math_seq2seq` and `arxiv_attention` have no column-major page at all.

**Revised ceiling.** `tracemonkey` 3 + `math_batchnorm` 2, plus at most 1 for the author band the guard
must refuse: **+5 pairs of 1,726**, corpus inversions 51 → 46. No code.

## C214 — the last open shape built: a placeholder answered where it stands (2026-12-09)

**The rule.** After `place_letterless`, a reference item standing on a row of its own whose box one of
our blocks covers by half (`PLACE_OVERLAP`) is answered by that block **where the item stands**: no block
moves, no block changes its label, and the item keeps its place. Only a row whose items are *all*
answered changes, and it changes to `Contained` — which is what the comparison says about an item inside
one of our blocks, and keeps the panel's own arithmetic (an item answered cannot sit on a row that still
says the reference alone has it). The covering block must stand on a row of its own (`OursOnly`), and it
must be prose: an equation or a picture of ours is never a candidate. The item must be a placeholder — no
letter or digit of its own — or the same words as the covering block, read as one item.

**Measured, and it holds.**

| number | before | with the rule |
|---|---|---|
| unanswered census | **485** | **464** (−21) |
| rows only the reference has | 485 | **464** |
| `formula` answered | 86 of 132 | **107**, agreed unchanged at 86 |
| rows where the reference cut a block of ours finer | 341 | **362** (+21) |
| **placed** | **85 rows for 424 items** | **85 rows for 424 items — unchanged** |
| every other label, rows, differs, ours-only, order, headings | — | unchanged |

Corpus ratchet **16 passed**: all 61 documents at or better than the baseline. UI library **142 passed**,
redline **19 passed**.

**The three guards, and why each is there.**

1. **Pictures and equations are not answered by prose.** Without that guard the rule took **30** items
   (`formula` answered 86 → 107, `picture` 86 → 89) and the census fell to 455 — but a paragraph beside an
   equation does not read the equation, and the unit test
   `a_formula_and_a_paragraph_in_the_same_place_are_not_one_thing` says so. With the guard, all 21 that
   remain are placeholder equations and captions of letters-free drawings.
2. **The covering block must stand alone.** Where our block is paired or differs, the words decided and
   position must not overwrite them.
3. **The whole row must be answered.** A row with one answered and one unanswered item would carry a
   verdict its own contents contradict.

**What this closes.** The plan's last open shape is built. It is the first rule since round 8 to move a
held number the right way with no other number falling: the census falls 21 and the placed rate does not
pay, because nothing leaves a placed row — the item was never on one.

## C215 — the ledger closed: plan updated, full gate at HEAD (2026-12-09)

Plan updated: the closed question now records **C214 as the shape that held**, the census ceiling is
recorded as **reached (−21, 485 → 464)**, and a closing section states the tree, the gate and what is
left to the owner.

**Full workspace gate, cold, at the tree of `135800e`:** `PDFE_CACHE_DIR=$(mktemp -d) DOCLING_PY=…
./scripts/test.sh --full --no-fail-fast` → **exit 0 in 105 targets, 1,517 passed, 0 failed, 1 ignored**,
no compiler warnings.

**The baseline accept was not taken.** `CORPUS_BASELINE=update` was run, its diff read, and the file
reverted: besides C214's 21 answered items it would record `calibre_demo` rows 117 → 115, `same`
84 → 86, `oursOnly` 7 → 5, order 87.57% → 90.50% and `footnote` answered 0 → 2 — improvements no cycle
in this session measured, so accepting them would put a number in the ratchet that nobody has argued.
The file is byte-identical to its state before the run; the ratchet passes against it (all 61 documents
at or better).

## C216 — C214's gain without its field (2026-12-09)

**The question.** C214 moved 21 items in `formula`'s *answered* column, left agreed at 86, raised the
finer-cut count 341 → 362, and paid for it with a `covered_by_ours` flag threaded through every block, its
clone sites, its test fixtures and two counting functions.

**Measured answer: the flag was not needed.** The row already carries the statement. The pass sets the
row `Contained`; `missing_labels` counts only `TheirsOnly` rows, so the census falls by itself; and
`label_scores` needs one condition, not a field: a `Contained` row that holds an item of the reference's
and no block of ours answers for that item.

**The numbers are identical to C214's**, so nothing was traded for the simplification: census **464**,
`formula` answered **107** of 132 with agreed 86, finer cuts **362**, placed **85 rows for 424 items**,
`text` precision **90.0%** and every other held number unchanged. Ratchet **16 passed**, UI library
**142 passed**.

**A second variant measured and refused.** Moving the item onto the covering block's row (no verdict
change, no field, `fold_contained`'s shape from the boxes) gives the same census and the same formula
column — but `text` precision falls **90.0% → 88.5%**: our block now stands on a row the reference
answers, so 20 blocks that can never agree enter the precision denominator. Attaching costs a reported
number; answering in place does not.

**Net.** −33 lines and +13 in `diff.rs`; the field, its four literals and its four test-fixture lines are
gone. C214's gain stays, at the price of one 45-line pass and one condition.

## C217 — the class could not be kept: C214 is reverted (2026-12-09)

**The requirement was "both rows keep their class".** C214 did not keep it: it turned the reference's
row from `TheirsOnly` to `Contained`. This cycle asked whether the class can be kept, and it cannot.

**Why — the panel's own arithmetic.** `corpus_report_test` asserts, per document,
`missing items >= rows only the reference has`. A row is in that tally precisely because one of its items
answers nothing, so a `TheirsOnly` row must keep at least one unanswered item. Answering its items while
the verdict stays `TheirsOnly` fails the check immediately — the first build at C214 failed exactly there:
*"arxiv_attention: 26 row(s) only the reference has, but only 0 missing item(s) counted"*. There is no
third state: either the verdict changes (C214), or the census cannot move.

**Measured before the revert, so the number is not lost.** With the verdict changed: census **485 → 464**
(−21), `formula` answered 86 → 107 of 132, agreed unchanged at 86, rows where the reference cut our block
finer 341 → 362, placed 85 rows for 424 items unchanged, every other held number unchanged, ratchet 16
passed. The simplification (C216) gave the same numbers with no field on `Block`, carried instead by the
verdict — and the attachment variant was refused for `text` precision 90.0% → 88.5%.

**Reverted, byte-identical.** `git revert` of C214 and of C216 beyond it; `diff.rs` and `ui/src/lib.rs`
now match their pre-C214 text, with no trace of the pass, the field, or the `Contained` condition in
`label_scores`. Measured on the reverted tree: census **485**, `formula` answered **86/132**, finer cuts
**341**, placed **85 rows for 424 items**, UI library **142 passed**, corpus ratchet **16 passed**, and the
full workspace gate **exit 0, 105 targets, 1,517 passed, 0 failed, 1 ignored**.

**What would take the 21 without a class change.** Either the panel drops its invariant — a decision for
the owner, because the invariant is what keeps the census and the rows about the same thing — or the item
moves onto our block's row, which costs `text` precision. Neither is taken.

## C218 — the heading cut, built twice and refused (2026-12-09)

**The rule, as the C212 price asked for it.** Split a logical line where a **bold run ends its own
line**: a wide gap (`RUN_GAP_EM`) after the bold run, or before a bold run that starts one, ends the
item there. A bold lead-in — `Dead code elimination. This eliminates…` — runs on into its sentence at a
word space, so the gap is what tells them apart. Placed in `paragraphs_in`'s line loop, beside
`two_faces`, `across_the_band` and `two_displays`.

**Build 1, the shape as priced (bold run + gap, any bold text).** Refused on three documents:

| document | before | with the rule |
|---|---|---|
| `tracemonkey` rows | 449 | **491**, `differs` 144 → **148**, only ours 97 → **129** (32 a piece of one item), order 98.565% → **98.325%** |
| `tracemonkey` `section_header` agreed | 27 of 28 | **26** |
| `math_batchnorm` only ours | 73 | **75**, order 98.497% → 98.433% |
| `irs_f1040` only ours | 20 | **21**, placed items 359 → **356** |

**Build 2, narrowed to numbered headings** (`split_marker` + `is_section_number`) so that only
`4.1…`, `5. Trace…`, `10. Future…` and their like can cut. Still refused, on two documents:
`tracemonkey` rows 449 → **454**, only ours 97 → **99** (26 a piece of one item), order 98.565% →
98.537%, `section_header` agreed 27 → **26**; `math_batchnorm` only ours 73 → **74**.

**Why it fails even where it aims.** The cut does separate the heading — the row count rises by exactly
the cuts — but the **remainder** of the block stops being the item the reference has, so each cut trades
one `differs` for one exact heading row *and* one one-sided remainder. And the heading does not gain
agreement at all: `tracemonkey`'s agreed headings fall 27 → **26**. The eight blocks are not a heading
with a sentence stuck to it; they are **two columns on one baseline**, and every one of these items came
from the column join (C209). Cutting the line at the bold run cuts the gutter where the gutter is not
declared, which is the class C201, C202 and C205 each lost.

**Refused and reverted byte-identical.** `crates/layout/src/lib.rs` is back to the tree's text
(`git status` clean, no diff). Corpus ratchet **16 passed**, census **485**, headings **227 of 234**.

## C219 — C214 reviewed with fresh eyes: the flag and two guards were redundant (2026-12-09)

**Note first.** C214 is not in the tree: C217 reverted it because the row's class changed and the panel's
arithmetic does not allow both. This cycle reviewed the reverted code (`135800e`) and measured a
simplified form of it; the tree is unchanged.

**What was cut, and what it costs — nothing.**

| cut | why it goes |
|---|---|
| `covered_by_ours` on `Block` | `label_scores` reads it once. The row's verdict already says the item is answered, so `by_place = row.verdict == Verdict::Contained` replaces the field, its initialiser and its eight test literals. |
| `&& row.theirs.is_empty()` on the covering row | `OursOnly` is set only when the reference side is empty (`verdict` at `diff.rs:2531`), so the test can never be false. |
| `&& !row.ours.is_empty()` on the target row | the same, on the other side: `TheirsOnly` is set only when ours is empty. |
| the `same_words` (equal-text) arm | dead on this corpus: an equal text is paired by the alignment before this pass, so no `TheirsOnly` row ever carries one. Dropping the arm changed no number. |
| the `Place`/text pair for the covering blocks | only the box is read once `same_words` is gone. |

**Measured, identical to C214.** The simplified pass: census **464**, `formula` answered **107** of 132,
`text` precision **90.0%**, finer cuts **362**, placed **85 rows for 424 items**, ratchet **16 passed**.
C214 measured the same numbers with 78 changed lines; the simplified form is **23 lines** in one function
plus one line in `label_scores`.

**What is still needed, out of three guards.** The prose guard on the covering block (a formula or picture
of ours answers nothing) is load-bearing: without it the rule takes 30 items and breaks
`a_formula_and_a_paragraph_in_the_same_place_are_not_one_thing`. The prose test on the item is the same
guard from the other side. The all-items rule is needed: rows of two items exist among the 29 converted.

**Not applied.** With only the placeholder arm, the rule answers 21 placeholders — but it still changes the
row's class to `Contained`, which C217 refused. The simplified form is ready as one commit if the class
change is ever accepted.

## C220 — why `calibre_demo` beats the stored baseline, and the accept (2026-12-09)

**The baseline was stale, not the tree.** It was last accepted at `5e22643` (2026-12-08). Two deliberate
changes landed after it on this document and neither was accepted:

| change | commit | what it does |
|---|---|---|
| a note is read where its mark stands | C167 `e07b9dc`, refined by C178 `0bbcfaa` and C180 `774349f` | the `.docx` note text now sits in document order at its mark instead of at the end, so the pairs stop inverting |
| a note is paired with the reference's by its words | C179 `8360c84` | the two notes stand on rows the reference answers instead of alone |

**Attribution, measured by swapping one file at a time.**

| tree | rows | same | only ours | only refs | order | `footnote` answered |
|---|---|---|---|---|---|---|
| baseline's own `diff.rs` and reader (`5e22643`) | 117 | 84 | 7 | 19 | 87.6% | 0 |
| current reader, `diff.rs` before C179 | 117 | 84 | 7 | 19 | **90.5%** | 0 |
| old reader, `diff.rs` with C179 | 115 | 86 | 5 | 17 | 87.6% | **2** |
| HEAD | **115** | **86** | **5** | **17** | **90.5%** | **2** |

So the row merges and the two footnotes are C179's, and the 2.9 order points are the note reading. The
two are independent, and together they account for the whole difference: 87.6 + 2.9 = 90.5.

**Nothing regressed.** `CORPUS_BASELINE=update` changed **7 fields, all on `calibre_demo`**, and every one
is an improvement: `rows` 117 → 115, `same` 84 → 86, `oursOnly` 7 → 5, `theirsOnly` 19 → 17, `order`
87.57% → 90.50%, `insideOurs` 2 → 0, and `footnote` answered **0 → 2** (agreed 0 → 2). No other document
changed a field, so nothing was hidden by the accept.

**Accepted.** `test-data/golden/compare-baseline.json` now records the better reading; the ratchet passes
**16 passed** against it, both under the update run and again after it.

## C221 — the plan continued to its end: the accept recorded, the gate re-run (2026-12-09)

**What "continue" left to do.** The ledger's last open row was the baseline accept, which C220 took. This
cycle records it in `plan.md` (the row now says *taken*, with the seven fields and the two commits that
earned them), closes the three rounds the plan ended on (C218 heading cut, C214/C217 in-place answer,
C201–C213 column model), and re-runs the workspace gate against the accepted baseline.

**Full workspace gate, cold, at HEAD with the new baseline:** `PDFE_CACHE_DIR=$(mktemp -d)
DOCLING_PY=… ./scripts/test.sh --full --no-fail-fast` → **exit 0, 105 targets, 1,517 passed, 0 failed,
1 ignored** (`preview_cost`), no failures, no warnings. Corpus ratchet **16 passed** inside it, so every
document is at or better than the accepted baseline.

**Also checked, and not a win: the footer pass the plan's round-5 list names.** The furniture pass already
does it (repetition across pages, `crates/layout/src/furniture.rs`, 85 items over the seven real PDFs), so
the item is built. What remains of `page_footer` is **6 one-off lines** on two documents — `irs_f1040`'s
form small print (5) and `arxiv_attention`'s NIPS 2017 line (1) — and they never repeat on a second page,
so no repetition rule can see them; relabelling a bottom-band line on its band alone is the rule the
furniture pass's own note refuses (`math_batchnorm`'s page-2 paragraph opens 31.6 pt from the top).

**State.** Tree clean; census **485**, headings **227 of 234**, **3,133 rows** (857 same, 723 differ,
556 only ours, 485 only the reference's), order **49 inverted of 1,726**, placed **85 rows for 424
items**, `calibre_demo` now held at its better reading. Nothing is pushed; 29 commits sat on `main` on
top of `origin/main` at this cycle's close, and **39** do today.

## C222 — the last priced item, re-measured on today's tree and refused (2026-12-09)

**The item.** The plan's ceiling table still listed the census's **−11** as "priced, unbuilt": C173/C198's
fold, which drops `comparable` from `contained_in`'s letterless arm and lets a table hold a letterless
item. It was last measured at C198, on a tree four rounds older and against the previous baseline. This
cycle re-applied it exactly and measured again.

**Measured on today's tree, against the accepted baseline.** The census does fall **485 → 474** (−11), and
`formula` answered rises 86 → 97 of 132 with agreed unchanged at 86 — but three documents get worse:

| document | before | with the fold |
|---|---|---|
| `math_gan` rows that differ | 48 | **50** |
| `math_layernorm` rows that differ | 78 | **79** |
| `math_seq2seq` rows that differ | 80 | **84** |

Same three documents, same counts as C173 (2026-12-08) and C198 (2026-12-09). The mechanism has not
changed: an item the fold takes is an item the joining by position no longer sees, so a block of ours that
would have been paired with it stands alone, and the row that held both becomes a differing row.

**Refused and reverted byte-identical.** `crates/ui/src/diff.rs` is back to the tree's text
(`git status` clean); corpus ratchet **16 passed**, census **485**, headings **227 of 234**.

**What this settles.** The last priced item in the plan is now measured on the same tree as the accepted
baseline, and it still costs three documents for eleven items. The plan has no item left that a rule can
win; the census's 485 is reading and the reference's conventions, not comparison.

## C223 — round 10 opens: the release rehearsal's local half, run (2026-12-09)

**Why a round here.** Round 9 closed every rule candidate with a measured refusal (C222 was the last,
re-measured on today's tree). What the plan still lists as unfinished is the release, and its first half
needs no owner: the rehearsal document's pre-flight, the release build, and the binary run the way an
archive's user runs it.

**Pre-flight, all as `docs/a4-release-rehearsal.md` states it.** Clean tree at `0de33f8`; `rustc` and
`cargo` **1.99.0** as pinned; workspace version **0.2.0** and `crates/ui/tauri.conf.json` **0.2.0**; **0**
files checked out with CRLF; Tesseract **5.3.4** present.

**Build and run.** `cargo build --release --locked -p pdfextractor-cli` → **exit 0**, no warnings, 35.7 MB,
`--version` says `pdfextractor-cli 0.2.0`. OCR forced on `test-data/photos/01_flat.png` → **16.37 s** and
the Markdown holds `ACME SUPPLIES` and `Invoice 12345`. `tracemonkey.pdf` to Markdown → **0.22 s**, 641
lines. Tesseract read `target/release/tessdata/eng.traineddata` — the "tessdata beside the binary" layout
the archive ships, which is what W2 exists to prove, proved here on Linux.

**Notes.** Tesseract prints an `ObjectCache(): WARNING! LEAK!` line at exit; it is Tesseract's own cache at
teardown, after the output is written, and no status changes because of it. The Windows legs (W2 needs
vcpkg and the MSVC linker; W1/W1c need a Windows host) and the macOS legs stay blocked and are already
listed as the owner's.

## C224 — every number the plan and this monitor state as current, checked against a fresh report (2026-12-09)

**What was compared.** The corpus report was re-run at HEAD (`--nocapture`, 16 passed) and the full gate
was re-run from a cold cache (`PDFE_CACHE_DIR=$(mktemp -d)`, **exit 0, 105 targets, 1,517 passed, 0 failed,
1 ignored**). Every number presented as today's state in `plan.md` and in this monitor was checked against
those two runs; figures that are dated records of a cycle's own measurement were left as they were read.

**Corrections (five in `plan.md`, one here).**

| where | said | fresh |
|---|---|---|
| `plan.md`, *Where the record stands* | census **487** | census **485** (331 text, 172 bare; 46 formula) |
| `plan.md`, C211's corpus line | **3,135 rows** — 855 same, 558 only ours, 487 only the reference's | **3,133 rows** — 857 same, 86 notation, 341 contained, 556 only ours, 485 only the reference's, 85 placed |
| `plan.md`, C211's order line and ceiling | **51 inverted**; "+3 pairs … 51 → 48" | **49 inverted**; "+3 pairs … 49 → 46" |
| `plan.md`, C215's *The tree* | **3,135 rows** (855 same, 558 only ours), **51 inverted** | **3,133 rows** (857 same, 556 only ours), **49 inverted** |
| `plan.md`, the ledger's push row | **28 commits** above `origin/main` | **39** (`git rev-list --count origin/main..HEAD`) |
| this monitor, C221's *State* | 3,135 rows, 51 inverted, 29 commits | 3,133 rows, 49 inverted, 29 then and 39 now |

The row and inversion corrections are the C220 accept's, not new movement: `calibre_demo`'s better
reading is 115 rows (2 fewer), `same` 84 → 86, only ours 7 → 5, only the reference 19 → 17, and its order
87.57% → 90.50% takes 3 pairs out of the inverted total. The 49 is the same arithmetic C211 used —
`(1 − order) × orderPairs` summed over the baseline, 48.6 rounded — and it sums to the **1,726** pairs the
report prints.

**Verified and left unchanged.** `text` 1,567 / 2,155 of 2,919 (73.8%), `list_item` 184 / 136 of 301
(45.2%), `caption` 59 / 30 of 56, `formula` 101 / 86 of 132 (65.2%), `table` 90 / 58 of 77,
`section_header` 235 / 187 of 220, `page_footer` 60 of 70, headings **227 of 234**, `tracemonkey` order
**98.6% of 183** matched blocks (the baseline's `orderPairs`), census **485**, finer cuts **341**, placed
**85 rows for 424 items** over **8** pages, the corpus's **61** documents, `calibre_demo` **115 rows / 86
same / 90.50%**, the suite's **1,518** tests (1,517 passed and `preview_cost` ignored) over **105** targets,
and the release round's **0.2.0**, **35.7 MB** and its two runs.

**Left as written, because they are records and not claims.** 487 stands in round 7's and round 8's
opening panels and in C208's pass — it was the census when those were measured — and so do the older
inversion counts (51, 2,955, 2,895 crossings) in the entries that measured them. The top of `plan.md`
and the two ledger tables are the places that say *today*, and those are the ones corrected here.

## C225 — the release archive assembled and run, exactly as the workflow assembles it (2026-12-09)

**Why.** C223 proved the release build and the binary run from `target/release`; the release job does more
than that. Its *Package* step fixes what an archive holds and checks it can start before upload. This cycle
ran that step here, on the same tree, with the workflow's own pins.

**What ran, as written in `.github/workflows/release.yml`.** `eng.traineddata` from
`tessdata_fast@923915d4` downloaded into `target/package-tessdata/` and checked against the workflow's
sha256 — **OK**. Then `dist/pdfextractor-cli-C225-x86_64-unknown-linux-gnu/` with the binary, `README.md`,
`tessdata/eng.traineddata`, and `VERSION` written from `--version` (**`pdfextractor-cli 0.2.0`**), archived
as `tar -czf` → **14,108,097 bytes**.

**The archive run as a user runs it.** Extracted into an empty directory outside the project, with no
`TESSDATA_PREFIX` and no working directory inside the tree, the copy states its version and its OCR on
`test-data/photos/01_flat.png` reads **`ACME SUPPLIES`** and **`Invoice 12345`**. The engine's own log names
`/tmp/c225/…/tessdata/eng.traineddata` as the data it loaded, so the archive carries its OCR data and uses
it — the Linux half of what W2 checks on Windows.

**Note.** The Tesseract `ObjectCache(): WARNING! LEAK!` line at exit appears here too, after the output is
written; it changes no exit status, as at C223.

**Scope.** Nothing in the tree changed: the package work is under `target/` and `dist/`, both ignored.
Windows (vcpkg, the DLL copy) and macOS (the `.app`, signing) stay blocked.

## C226 — round 10 closed, and the plan with it (2026-12-09)

**The closing gate.** `PDFE_CACHE_DIR=$(mktemp -d) DOCLING_PY=… ./scripts/test.sh --full --no-fail-fast`
at HEAD: **exit 0, 105 targets, 1,517 passed, 0 failed, 1 ignored** (`preview_cost`), no `FAILED` line, no
warnings. The corpus ratchet ran inside it and is green, so all 61 documents are at or better than the
baseline accepted at C220 — census **485**, headings **227 of 234**, `calibre_demo` at its better reading.

**What round 10 added.** C223's pre-flight (`rustc`/`cargo` 1.99.0, version 0.2.0 in both manifests, 0 CRLF
files, Tesseract 5.3.4), the release build (exit 0, no warnings, 35.7 MB), the binary's own runs (OCR
16.37 s with `ACME SUPPLIES` and `Invoice 12345`; PDF to Markdown 0.22 s for 641 lines), C225's package
(sha256 OK on the pinned tessdata, a 14,108,097-byte `tar.gz` that starts and does OCR outside the tree from
its own `tessdata`), and C224's check of every current number in the plan and this monitor.

**What stays open, and whose it is.** The push (**42 commits** on `main` above `origin/main`), the tag and
release, the Windows legs (W1, W1c, W2 with vcpkg and the MSVC linker) and the macOS legs (M0–M6), and code
signing. None of them is a cycle this machine can run, and none of them was run here.

**The plan is finished.** Every question it opened has a measured answer in this file; every candidate that
would move a held number has been built and either landed (C149, C151, C152 on the owner's accepts) or
refused and reverted byte-identical. The remaining distance to the reference is item granularity (C210) and
the reference's own labelling conventions (C209, C212), which no boundary rule this reading may draw can
close.

## C227 — the 0.3.0 release prep, and its green gate (2026-12-09)

**The bump.** `Cargo.toml`'s `[workspace.package]`, `Cargo.lock` (its 27 `pdfextractor-*` entries, through
`cargo update --workspace --offline`) and `crates/ui/tauri.conf.json` now say **0.3.0**. `cargo metadata
--locked --offline` passes, and the debug CLI prints `pdfextractor-cli 0.3.0`.

**The notes are the release body.** `docs/release-notes-v0.3.0.md` carries the user-facing changes and
the held numbers between `<!-- release-body:start -->` and `<!-- release-body:end -->`. The workflow's
`draft` job extracts that block, refuses a body without *What changed for users*, *The numbers*,
*What each package needs* or the unsigned-binaries line, and passes it with `--notes-file`;
`--generate-notes` is gone.

**The tag gate and the archive run.** A `gate` job runs `cargo test --workspace --locked` at the tag
(`DOCLING_SKIP_ORACLE=1`, `OMP_THREAD_LIMIT=1`) beside the builds, and `finalize` now needs `draft`,
`gate`, `cli` and `window`. `finalize` also extracts the Linux `tar.gz` into a clean directory, runs
`--version`, and OCRs `test-data/photos/01_flat.png` with only the Tesseract runtime installed, so that
run can pass only on the `tessdata` the archive ships.

**The gate is green.** The first run stopped while compiling `pdfextractor-pipeline`:
`rustc-LLVM ERROR: IO failure on output stream: No space left on device` (os error 28). That was the
host's disk, not a test result. With `target/` cleared, the gate ran at HEAD `9b8b349` and passed:
**exit 0, 105 targets, 1,517 passed, 0 failed, 1 ignored** (`preview_cost`), with the Docling oracle
in use. The log is `/tmp/gate-head.log`.

**Scope.** Local only: six commits above `origin/main` (`9cc7c08` the bump, `638993a` the notes and the
workflow, `cd3f5aa` the changelog and the doc versions, `8ceffce` this entry, `a195f84` the notes
pointed at the tree, `9b8b349` the archive guards). No tag, no push, no workflow run.

## C228 — the tag gate's two `.doc` defects fixed, and the branch pushed (2026-12-10)

**Why.** The `workflow_dispatch` rehearsal of the 0.3.0 release at `3cee20b` failed the tag gate's suite
job in **4m31s**: the schema named **22 pictures** with no `dpi` (15 `FloatingPictures`, 5 `testPictures`,
2 `two_images`), and the comparison named `FloatingPictures: 0 reference heading(s) kept, 3 at the floor`.
Both were defects of the built-in `.doc` reader. Local runs had hidden them because `/usr/bin/soffice`
bridged `.doc` to DOCX; CI has no LibreOffice.

**The causes and the fixes.** FKP `fcStart`/`fcEnd` are byte offsets, but the style lookup used the piece
table's doubled FC base for 8-bit text, so a heading's characters missed the style it names;
`crates/doc-parser/src/word.rs` now compares in byte space, with width 1 for 8-bit text and 2 for UTF-16
(`Piece.fc_fc`, now unused, is gone). `describe_image` left a picture with no stated size without a `dpi`;
it now writes **72**, Docling's own value. `FloatingPictures.doc` gives `section_header` `Heading 1/2/3` at
levels 1/2/3, and the 22 pictures carry `dpi: 72`.

**The guard.** `crates/cli/tests/docling_golden_test.rs` sets `PDFE_SOFFICE=/nonexistent/soffice` on every
CLI conversion (`const NO_BRIDGE`), so the schema and comparison tests always read the built-in reader, on
a machine with LibreOffice or without it; the duplicate bridge-off preflight left `scripts/test.sh` for
that reason. `--full` now runs `cargo fmt --all --check` before `cargo test --workspace --locked`, and the
runner's self-test expects those two cargo calls. `docs/a4-release-rehearsal.md` records the rehearsal, the
failure, why the local gate missed it, the reproduce command and the guard.

**The checks.** With the bridge off: `cargo test -p pdfextractor-doc-parser` **13 passed**;
`docling_golden_test` **44 passed** (72.51 s); `corpus_report_test` **16 passed**; clippy and rustfmt clean.
The full gate on that tree: **exit 0, 105 targets, 1,517 passed, 0 failed, 1 ignored**.

**The JSON view.** `--full --list --json` named only the workspace command, while `--list` printed the
formatting check before it, so a script reading the JSON could not see the whole gate. It now emits one
record per step `--list` prints, in that order: `cargo fmt --all --check`, then the workspace suite, whose
record's reason names the missing LibreOffice bridge. The runner self-test compares the JSON commands with
`--list`'s lines; `documentation_test` **4 passed**.

**Pushed.** At the owner's request, `c8f88a7..c3467bc` went to `origin/main` (`06cfd7b` the fixes,
`c3467bc` the JSON view). The push ran four workflows: formatting, clippy, compare (corpus and ratchet) and
test. All passed; the test gate's Docling oracle job was skipped by design. No workflow was dispatched or
re-run, and no schedule ran.

**What stays open.** The tag and release, the Windows and macOS legs, and code signing: the owner's, as
under *Blocked*.

## C229 — the release candidate's own gate (2026-12-10)

**Why.** The last full gate ran at `06cfd7b`'s tree. Two pushes followed, and the second changed the
runner itself (`--full --list --json`); a tag would carry the tip, so the tip needs its own green gate.

**The first measurement, read-only.** `git diff 06cfd7b..1a05c53` touches six files and no Rust source:
`README.md`, `scripts/test.sh`, `scripts/test_runner_test.sh`, `plan.md`, `progress.md` and
`docs/a4-release-rehearsal.md`. The tag's prerequisites hold: `0.3.0` in `Cargo.toml`, in
`crates/ui/tauri.conf.json` and in `Cargo.lock`'s 29 workspace entries; the notes carry both
`release-body` markers and the four sections the `draft` job requires.

**The exit check.** `PDFE_CACHE_DIR=$(mktemp -d) ./scripts/test.sh --full --no-fail-fast` at `1a05c53`:
**exit 0, 105 targets, 1,517 passed, 0 failed, 1 ignored**, with the Docling oracle from the machine's
venv. The run exercised the changed `--full` path itself: `cargo fmt --all --check` first, then
`cargo test --workspace --locked`, the golden tests with the bridge off. The runner's own self-test
passed at the change (C228).

**State.** The tree is clean at `1a05c53` and matches `origin/main`. Nothing in the tree changed in this
cycle. The tag `v0.3.0` on this commit is the one step left; it publishes and spends the release
workflow's minutes, so it is the owner's.

## C230 — round 11 opens: the `.doc` pictures, counted on both sides (2026-12-10)

**Why.** The plan's Deferred list still said "`.doc` pictures (still placeholders)". C228's fix gave
an unsized picture `dpi: 72`, so the claim needed a count, not a restatement.

**What was counted.** The four `.doc` documents of `test-data/real`, converted with
`PDFE_SOFFICE=/nonexistent/soffice`, against their committed references:

| document | picture items ours / reference | with an image ours / reference | ours carries | left empty |
|---|---|---|---|---|
| `equation` | 1 / 1 | 0 / 1 | — | one EMF blip |
| `FloatingPictures` | 18 / 20 | 15 / 20 | 15 PNG | one EMF blip, two items with no blip |
| `testPictures` | 8 / 8 | 5 / 8 | 3 JPEG, 2 PNG | one WMF blip, one DIB blip, one item with no blip |
| `two_images` | 2 / 2 | 2 / 2 | 1 JPEG, 1 PNG | — |

**The totals.** **22 of our 29 picture items carry an image**, against the reference's **31 of 31**, and
**4 of our 22 images are JPEG** where the reference writes PNG. Every image on both sides says
`dpi: 72` (C228).

**The blips.** The Data stream carries **26** blips: `FloatingPictures` 16 (15 PNG, 1 EMF),
`testPictures` 7 (2 JPEG, 2 PNG, 1 WMF, 1 JPEG, 1 DIB), `equation` 1 (EMF) and `two_images` 2 (JPEG,
PNG). The reader's byte-by-byte rescan after a kind it does not know is the likely reason the WMF
hides the JPEG and the DIB behind it: it filled five pictures in `testPictures`, not six.

**What this settles.** The Deferred line was stale: most `.doc` pictures are no longer placeholders.
The round takes the rest: C231 walks the stream's records and carries the skipped kinds; C232 asks
whether the media type should be PNG as the reference writes it. The README's `.doc` row said "images
remain placeholders" and now says what the census found.

**State.** No code changed. The tree is clean at `1a05c53`; the round is recorded in `plan.md`.

## C231 — the metafile blips: named, stepped over, not carried (2026-12-10)

**What the three metafiles hold.** `equation`'s EMF, `FloatingPictures`' EMF and `testPictures`' WMF
each carry a zlib stream after the `rgbUid` and the 34-byte `OfficeArtMetafileHeader`. Inflated, they
are valid pictures: **6356** and **4412** bytes of EMF (`01 00 00 00`) and **3004** of WMF
(`01 00 09 00`).

**Why they are not carried.** `ImageRef` needs a pixel width and height, and the metafile states its
box in device units and millimetres: `equation`'s frame is **3035×526** in 0.01 mm, while the
reference's PNG is **157×21** at 72 dpi — Docling rendered it, and that size is the rendering's. So the
picture keeps its place with no image, as a furniture picture does.

**The keepable change.** A metafile record (`0xF01A` EMF, `0xF01B` WMF) is now recognised and stepped
over whole. Before, the scan slid byte by byte through its payload, where a shape can look like a blip
header: the "DIB blip" C230 counted in `testPictures` was exactly that, not a picture. The four
documents' output is unchanged — **22 images**, the same mimes and positions — and a unit test puts a
fake JPEG blip inside a WMF record and asserts it is not carried.

**Checks.** `cargo test -p pdfextractor-doc-parser` **31 passed** (18 lib, 13 integration); clippy
`-D warnings` clean; rustfmt clean; `docling_golden_test` **44 passed** with the bridge off; the census
of the four documents the same as C230's.

**State.** C230's DIB claim is corrected in `plan.md` and here. The round's one remaining question is
C232's media type: our four JPEGs against the reference's PNG.

## C232 — the `.doc` pictures in the reference's media type (2026-12-10)

**The first measurement.** The four references write **31 PNG** images. Ours carried 22: **18 PNG and
4 JPEG** — three JPEGs in `testPictures`, one in `two_images` — with the same pixel sizes and
`dpi: 72`.

**The build.** The `.doc` picture path now re-encodes a picture that is not PNG with the `image` crate
and writes it as PNG, the type Docling's legacy backend writes for every picture. A picture the
decoder cannot read keeps its own bytes and media type: losing it would be worse than a media type
the reference does not use.

**Measured after.** All **22** images we carry are PNG, with the same pixel sizes (800×600, 286×246,
140×135, 100×75, 20×20 …) and `dpi: 72`; the image files are `pg1_1.png` … as the extension follows
the type. The three metafiles and four drawn objects still carry no image (C231, C230), so 22 is the
count that can match.

**Checks.** `cargo test -p pdfextractor-pipeline --locked --lib` **31 passed, 1 ignored** (the two new
tests encode a JPEG and read it back as the same-size PNG, and hold an undecodable picture to its own
type); clippy `-D warnings` clean; rustfmt clean; `docling_golden_test` **44 passed** with the bridge
off; `documentation_test` green after the suite count moved to **1,522**.

**State.** Round 11's three cycles are done. The `.doc` table reads 22 of 29 picture items with a PNG
image; what remains is the three metafiles and four drawn objects, which state no pixels.

## C233 — the tag's tree gated, and `v0.3.0` tagged (2026-12-10)

**The gate at the tree the tag names.** `PDFE_CACHE_DIR=$(mktemp -d) ./scripts/test.sh --full
--no-fail-fast` at `7769304`: **exit 0, 105 targets, 1,521 passed, 0 failed, 1 ignored**, with the
Docling oracle from the machine's venv and the golden tests with the bridge off.

**The notes.** `docs/release-notes-v0.3.0.md` and `CHANGELOG.md` now state that tree: what the
`.doc` reader does (headings by style, 72 dpi on an unsized picture, every picture PNG), the suite's
**1,522** tests, and the gate above in place of the older `9b8b349` numbers.

**Pushed and tagged.** The owner asked to finish, so the three local commits went to `origin/main`
(`59ebbf9..e3aaad4`). The four push workflows passed at `e3aaad4`: formatting, clippy, compare
(corpus and ratchet) and test. The tag **`v0.3.0`** was created on that commit and pushed.

**The release run** (https://github.com/bobhuang1/PdfExtractor/actions/runs/48484185109). All nine
jobs passed: the draft release, **the suite at the tag** in 7m42s — the job that failed at `3cee20b`
and started all of this work — the three command-line legs, the three window legs and `finalize`.
The run ended **success**.

**Published.** https://github.com/bobhuang1/PdfExtractor/releases/tag/v0.3.0 is public, not a draft,
with eight assets: `pdfextractor-cli-v0.3.0-x86_64-unknown-linux-gnu.tar.gz` (14,386,629 bytes),
`…-x86_64-pc-windows-msvc.zip` (19,625,719), `…-aarch64-apple-darwin.tar.gz` (13,028,334),
`pdf-extractor-v0.3.0-x86_64-unknown-linux-gnu.AppImage` (100,436,472) and `.deb` (19,716,118),
`…-x86_64-pc-windows-msvc.msi` (24,674,304), `…-aarch64-apple-darwin.dmg` (17,515,136) and
`SHA256SUMS.txt`.

**The project is finished.** What stays blocked is what was blocked before: a Windows host for W1/W1c,
vcpkg and the MSVC linker for W2, and signing keys. None of them held this release.

## C234 — the published Linux artifact, read as a user reads it (2026-12-10)

**What ran.** The release page's own `pdfextractor-cli-v0.3.0-x86_64-unknown-linux-gnu.tar.gz`,
downloaded with `gh release download` rather than taken from `dist/`, and its `SHA256SUMS.txt`:

| check | result |
|---|---|
| sha256 against `SHA256SUMS.txt` | **OK** |
| the archive's entries | `pdfextractor-cli`, `README.md`, `tessdata/eng.traineddata`, `VERSION` |
| `--version` | **`pdfextractor-cli 0.3.0`** |
| OCR of `test-data/photos/01_flat.png`, extracted outside the tree with no `TESSDATA_PREFIX` | the Markdown carries **`ACME SUPPLIES`** and **`Invoice 12345`** |
| the data Tesseract loaded | the archive's own `tessdata/eng.traineddata`, named in its log |

The OCR took **41.3 s** on this run; C225 measured **16.37 s** for the same photo with the same
archive layout. The host was busy with the release run's own work at the time. Both runs read the
same two strings. Tesseract prints its `ObjectCache()` leak warning at exit here too, after the
output is written (C223).

**State.** Nothing changed. The published artifact starts outside the tree, states its version, and
reads the invoice photo from the `tessdata` it ships.

## C235 — the published artifact's OCR time, re-measured under load (2026-12-10)

**Why.** C234 measured **41.3 s** for the invoice photo, against C225's **16.37 s** for the same
photo and the same archive layout. A 2.5× gap is worth a number, not a shrug.

**What ran.** The same published `tar.gz`, three runs, `--ocr always --to md`, on this host:
**30.86 s, 18.70 s and 30.08 s**, while the load average read **6.86, 6.16 and 5.92** on four
cores. Every run read `ACME SUPPLIES` and `Invoice 12345`.

**What it settles.** The spread is the host's free cores, not the artifact or its build. The fastest
run, **18.70 s**, is within two and a half seconds of C225's idle-host figure, and the slowest is
close to C234's. No byte of output differs. The OCR time in the notes is an idle-host figure; the
same work on a busy host takes up to twice as long. That is what `OMP_THREAD_LIMIT=1` in the gate
and `--parallel` in the corpus run are for.

**State.** Nothing changed; `main` is at `2eb3665`.

## C236 — the picture a metafile used to steal (2026-12-10)

**The measurement.** `testPictures`' reference has eight pictures in order: 800×600, 800×600,
434×326, 286×246, 140×135, 430×469, 800×600, 593×123. Our five images sat on picture items 1–5,
which put the **800×600 after the WMF in the WMF's place**: the filler paired the carried images with
picture items one by one, and the metafile consumed no image.

**The fix.** `pictures_in` returns one entry per blip, `None` for a metafile, and `fill_picture_images`
takes one entry per picture item. A metafile now holds its own place, so the raster after it stays on
its own picture. `testPictures` reads 800×600, 800×600, 286×246, 140×135, **NONE** (the WMF),
800×600 — the reference's pictures 1, 2, 4, 5 and 7 on their own items.

**What is left on the four documents.** The empty items are the pictures with no pixels: `equation`'s
EMF; `FloatingPictures`' EMF and two drawn shapes; `testPictures`' WMF and two drawn shapes. The
reference renders every one of them (157×21, 659×142, 434×326, 430×469, 593×123). `FloatingPictures`
has a second gap: **18** picture items against the reference's **20**, and 15 blips for its 19 small
pictures, so a blip is reused or not reached. That is round 11's last cycle: pair each picture with the
blip its own character names, so a reused blip fills every place.

**Checks.** `cargo test -p pdfextractor-doc-parser` **32 passed** (19 lib, 13 integration); clippy
`-D warnings` clean; rustfmt clean; `docling_golden_test` **44 passed** with the bridge off;
`documentation_test` green after the suite count moved to **1,523**.

**State.** The change is committed and not pushed; `main` is one commit above `origin/main`.

## C237 — the OCR census, read-only: what the fixtures and the language data read (2026-12-10)

**The round.** Round 12 opens on the Deferred list's last line: the non-English and fax coverage
beyond the German scan and the fax fixture. This cycle is read-only: it measures, and names the one
defect a build would take.

**The language data.** Tesseract 5.3.4, `--list-langs` = **eng, osd**, `TESSDATA_PREFIX` unset, the
system directory `/usr/share/tesseract-ocr/5/tessdata`. The published archive ships
**`tessdata/eng.traineddata`** only. For the German measurement the model was fetched into `/tmp`
from the pinned `tessdata_fast` commit the CI action uses — `deu.traineddata`, sha256
`19d219bb…b22d`, 1,525,436 bytes — and removed afterwards.

**The reads.** The CLI at `f54be44`, `--ocr always`, one line **exact** when a text item equals it,
characters `1 − edit distance / reference length` per page:

| fixture | language | items | exact lines | characters |
|---|---|---|---|---|
| `invoice_scan.png` | `eng` | 4 | **4/4** | 100.0% |
| `german_scan.png` | `eng` | 5 | 3/5 | 97.3% |
| `german_scan.png` | `deu` | 5 | **5/5** | **100.0%** |
| `german_scan.png` | `eng+deu` | 5 | **5/5** | **100.0%** |
| `german_scan.png` | `deu`, data absent | **0** | 0/5 | 0.0% |
| `fax_scan.png` as stored | `eng` | 4 | 0/4 | 54.2% |
| `fax_scan.png` despeckled | `eng` | 4 | 0/4 | 75.0% |
| `jbig2_scan.pdf` | `eng` | 4 | **4/4** | 100.0% |
| `ccitt_scan.pdf` (2 pages) | `eng` | 4 a page | 3/4 a page | 98.6% a page |
| `ccitt_g3_2d_scan.pdf` | `eng` | 4 | 3/4 | 98.6% |

**The German page needs its model.** With `eng` it loses two glyphs — `Musterstraße` →
`musterstrabe`, `für` → `fiir` — and with `deu` it reads every line exactly. The model is worth
**2.7 points of characters and 2 lines**, and the release ships the other model.

**The defect.** A language that is not installed is not an error. `--ocr-lang deu` without
`deu.traineddata` exits **0**, writes a document with **0 text items**, and says so only on stderr
(`Failed loading language 'deu'`). On a release install, which ships `eng` alone, a user who asks
for German gets an empty page and a success code. C239 is the fix: refuse the request, name the
file and the install route, write no document.

**The fax.** The pass is real and measurable — 54.2% to 75.0% — but the page is a noisy colour PNG
at 150 dpi, not a fax: **no line is exact** either way and the pass leaves junk tokens (`.`, `~ : :`)
in the items. The corpus's only true fax codecs are `ccitt_scan.pdf` and `ccitt_g3_2d_scan.pdf`, both
binarised from that same 620-pixel, 150 dpi scan; they read 3 of 4 lines a page
(`Invoice` → `inveice`), and `jbig2_scan.pdf` reads all four. C239 starts from a 200 dpi bilevel G3
page and a per-line floor.

**Checks.** Read-only: no code changed, no test added. `documentation_test` green at the unchanged
count (the plan gained a round, not a test).

**State.** Unpushed, as C236 was; `main` is two commits above `origin/main` when this is committed.

## C238 — the blip a picture's own character names (2026-12-10)

**What it was for.** C236 left the pictures paired by the stream's order: a picture item took the next
blip found in the Data stream. That cannot read a picture whose blip is not next, and it cannot read
one that two characters share. The four corpus documents, converted with the bridge off, read **22 of
29** picture items with an image before this cycle.

**The change.** Each picture character's `sprmCPicLocation` (`0x6A03` in the CHPX) is the offset of
its `PICF` in the Data stream. The reader now takes that location and reads the blip inside the
picture's own `PICF`, whose first field is the length of its data. A metafile is still named and not
carried; a drawn shape that names no location keeps its place without bytes; a document where no
picture names a location falls back to the stream's order, as before.

**The measurement.**

| document | items | images before | images now | reference |
|---|---|---|---|---|
| `equation` | 1 | 0 | 0 | 1 |
| `FloatingPictures` | 18 | 15 | **17** | 20 |
| `testPictures` | 8 | 5 | 5 | 8 |
| `two_images` | 2 | 2 | 2 | 2 |
| total | 29 | 22 | **24** | 31 |

`FloatingPictures` gains two pictures. All 17 of its places carry the same 100 × 75 PNG, byte for
byte, and the file stores **16 copies** of those bytes: **one blip fills two places**, so the reuse
this cycle names **is** in the corpus, and `a_reused_blip_fills_every_picture_that_names_it` pins the
rule. The cycle's first record said the 17 were distinct and that no corpus document reused a blip;
re-measured at `8a3d203`, one 16,633-byte blob sits in 16 places and serves 17. The reference places
the logo 19 times plus one 659 × 142 rendering; we place 17 logos.

`testPictures` keeps five images and now puts each on its own item: 800×600, 800×600, —, 286×246,
140×135, —, 800×600, — against the reference's 800×600, 800×600, 434×326, 286×246, 140×135,
430×469, 800×600, 593×123. The empty items are the EMF, the WMF and the two drawn shapes.

**The defect found on the way.** The first bound was 64 KiB past the location, and `testPictures` item
3 then read the *next* picture's 286×246 blip — a duplicate — because a drawn shape's data holds no
blip of its own. The `PICF`'s length is the bound;
`a_shape_with_no_blip_does_not_read_the_next_picture` pins it.

**Checks.** doc-parser **35 passed** (22 lib, 13 integration; three tests new); clippy `-D warnings`
clean; rustfmt clean; `docling_golden_test` **44 passed** with the bridge off; `cli_test`'s picture
tests **40 passed**; `documentation_test` green after the count moved to **1,526**.

**What is left.** 7 reference pictures: `equation`'s EMF, `testPictures`' two drawn shapes and its WMF,
and `FloatingPictures`' EMF plus the two items our body walk never makes. The metafiles and drawings
need a renderer.

**State.** Committed and not pushed. The cycle is numbered C238 because C237 was the OCR census; the
round-11 record called it C237 before that number was taken, and the plan now says C238.

## C239 — a language that is not installed is a refusal (2026-12-10)

**What it was for.** C237's census: `--ocr-lang deu` with no `deu.traineddata` exited **0**, wrote a
document with **0 text items**, and left only Tesseract's two stderr lines. The German read with the
data present was **5/5** lines at 100.0% characters.

**The defect, on the published binary.** C237 read this from the source tree and the archive's
contents. This cycle ran it. `pdfextractor-cli-v0.3.0-x86_64-unknown-linux-gnu.tar.gz` from the
v0.3.0 release (sha256 `a1c871ad…c048`), checked against `SHA256SUMS.txt`, was extracted into `/tmp`:
`VERSION` = `pdfextractor-cli 0.3.0`, and `tessdata/` holds `eng.traineddata` alone. With
`TESSDATA_PREFIX` unset and the working directory outside the tree, `--ocr always --ocr-lang deu` on
`german_scan.png` **exited 0** and wrote a **592-byte** JSON document with **0 text items** on
**1 page**. Its stderr names `/usr/share/tesseract-ocr/5/tessdata/deu.traineddata`, so the empty page
is the missing language data in the directory Tesseract looked in. The archive's own `tessdata/` is
not used for a `deu` request, and a machine with no Tesseract data of its own fails in that same
directory. The census's claim holds; its cause is the missing data, not the packaging alone.

**The change.** The engine no longer fails quietly. `OcrEngine::new` maps Tesseract's refused build to
`MissingLanguageData`, whose sentence names `<lang>.traineddata` and the install routes
(`tesseract-ocr-<code>` on Debian/Ubuntu, `tesseract-lang` on Homebrew, or the tessdata directory
`TESSDATA_PREFIX` names). The pipeline turns it into the typed
`PipelineError::OcrLangMissing { lang }`, and `LazyOcr::get` returns the error instead of `None`, so
the conversion stops before it writes a document. A page segmentation mode Tesseract refuses is still
a warning, not an error.

**The measurement.** The pinned `deu.traineddata` (sha256 `19d219bb…b22d`, 1,525,436 bytes) in a
directory named by `TESSDATA_PREFIX`:

| request | exit | document | stderr |
|---|---|---|---|
| `--ocr always --ocr-lang deu`, data absent | **1** | none written | one line: `error: test-data/german_scan.png: Tesseract has no` `deu.traineddata` `for` `deu`: install the language data — `tesseract-ocr-deu` on Debian/Ubuntu, `tesseract-lang` on Homebrew — or put `deu.traineddata` in the tessdata directory TESSDATA_PREFIX names |
| `--ocr always --ocr-lang deu`, data present | 0 | written | — |
| `--ocr-lang deu` on a PDF with a text layer | 0 | written | — (no page needed recognition) |
| `--ocr never --ocr-lang deu` | 0 | written | — |

The German page with the data still reads **5 of 5** lines exactly (`MUSTER GMBH`, `Rechnung Nr. 4711`,
`Gesamtbetrag 1.234,56 €`, `Musterstraße 7, 10115 Berlin`, `Vielen Dank für Ihr Vertrauen.`) at
**100.0%** characters, exit **0**.

**The first message was printed twice.** The refusal first arrived as an `Other(anyhow)` error, and
`PipelineError::Other`'s `Display` and `source()` both show the top sentence, so the CLI printed it
twice before `TessInitError{-1}`. `MissingLanguageData` is a typed case now, and the sentence appears
once.

**Checks.** `a_missing_language_is_refused_by_name_and_writes_no_document` (new) sets `TESSDATA_PREFIX`
to a new empty directory, so the refusal is pinned on a machine that has the data as well: non-zero
exit, `deu.traineddata`, `tesseract-ocr-deu`, `tesseract-lang`, `TESSDATA_PREFIX`, and no output file.
The German test still reads the five lines when `deu` is installed and skips with the routes when it
is not. Pipeline and ocr-engine suites **57 passed** (20 lib, 5, 32; 1 ignored); `cli_test` **156**;
`docling_golden_test` **44 passed** with the oracle; clippy `-D warnings` clean; rustfmt clean;
`documentation_test` green after the count moved to **1,527**.

**What moved.** No document reads worse: no fixture's output changed. The cycle moves the exit status
and the sentence only, which is the defect C237's census named.

**Read the refusal instead of the page.** A machine without the language data now stops with a
sentence a user can act on, rather than a blank document that looks successful.

## C240 — a fax page at 200 dpi, as stored and despeckled (2026-12-10)

**What it was for.** C237's census left the fax open. `fax_scan.png` is a colour page with
salt-and-pepper noise, so its 54.2% → 75.0% measures the despeckle pass and not a fax. A fax is
bilevel at 200 dpi, and its page is a Group 3 stream. No fixture had both: `ccitt_scan.pdf`'s Group 3
page was binarised from a 150 dpi colour scan, and `ccitt_g3_2d_scan.pdf` is 620 × 350 pixels.

**The fixture.** `test-data/make_fax_page.py` draws an A4 page at 200 dpi (1654 × 2339 pixels) — a
cover header and three invoice lines — thresholds it to one bit per pixel with no dithering, asks
Pillow's Group 3 encoder for one strip, and writes that strip as `/CCITTFaxDecode` with `/K 0` and
`/EndOfLine true` on a 595.44 × 842.04 point page. `fax_200dpi_g3.json` beside it holds the eight
lines the page was drawn from, so the test scores the reading against the page's own text. Pillow's
first attempt cut the page into 8 TIFF strips, each with its own end of block; `RowsPerStrip` set to
the page height gives the one stream a fax is.

**The measurement.** One page, `--ocr always`, then the same with `--ocr-despeckle`, scored per line
and by characters and words (the `ocr_quality_test` measure):

| reading | exact lines | characters | words |
|---|---|---|---|
| as stored | **8/8** | **100.0%** | **100.0%** |
| `--ocr-despeckle` | **8/8** | **100.0%** | **100.0%** |

The page reads 595.44 × 842.04 points, A4, as the grid says. A second generation of the fixture
wrote the same bytes for both files.

**The gain is zero.** Both readings carry the same eight text items, so on a page that needs no
cleaning the pass changes no word. The noise it is for stays `fax_scan.png`, whose test names the
lines it recovers. The census's second gap is answered the other way round: the 54.2% was the noise,
not the resolution or the codec, and a 200 dpi bilevel Group 3 fax page reads exactly.

**The floor.** `a_200_dpi_g3_fax_page_reads_to_its_floor` pins both readings at **0.98 / 0.98**, the
margin a different Tesseract build has before a perfect page is called a regression, and pins that
the despeckled reading loses no line. It also checks the fixture's claims: `/CCITTFaxDecode`, `/K 0`,
200 dpi in the manifest, and the A4 page. Its report prints the pass's gain, which is 0 lines and
+0.00 character points.

**Checks.** `ocr_quality_test` **6 passed** (the new test and the five it was added to); clippy
`-D warnings` clean; rustfmt clean; `documentation_test` green after the count moved to **1,528**.

**What is left.** A fax line's damage: dropped rows and threshold loss after transmission. This page
is what the fax format holds, not what a line did to it. A noisy 200 dpi Group 3 page would be a new
fixture, and the pass's gain is the number to read first.

**State.** Committed and not pushed. The request called this cycle C239, but C239 is the language
refusal; the fax build keeps the plan's number, C240.

## C241 — the closing gate (2026-12-10)

**What it measured.** The whole workspace at the tip of rounds 11 and 12, after C236–C240:
`PDFE_CACHE_DIR=$(mktemp -d) ./scripts/test.sh --full --no-fail-fast`, with the Docling oracle from
the machine's venv.

**The result.** exit **0**, **105 targets**, **1,527 passed, 0 failed, 1 ignored** — the **1,528**
tests the plan states. The run covers the formatting check, the picture pairing, the OCR refusal and
the fax floor, and every target reported `ok`.

**The record corrections.** The CHANGELOG said `0.3.0` was "not tagged yet", and
`docs/release-notes-v0.3.0.md` called itself a draft. Both said so after the tag and the public
release at https://github.com/bobhuang1/PdfExtractor/releases/tag/v0.3.0. They now say published
2026-12-10 at `e3aaad4`. The Deferred list's OCR line is marked done, and round 12 is closed.

**What it closes.** Round 12 (C237–C240), round 11's last cycle (C238), and the Deferred list's OCR
line. Nothing in the code is open.

**State.** Seven local commits were unpushed when the gate ran; this record makes eight. A push is
the owner's, and it runs the four gates. A release after `v0.3.0` is the owner's decision too. The
Windows desktop leg and code signing need a Windows host and signing identities.

## C242 — the noisy fax page, refused (2026-12-10)

**What it was for.** C240's page is the fax format alone: clean bilevel at 200 dpi in a Group 3
stream. A fax line drops pixels, and `fax_scan.png` cannot say what that costs at 200 dpi, because it
is a grey page at 150 dpi.

**The first measurement, named before the build.** The clean page's **8/8** at 100.0% is the
baseline; the number the cycle opens with is the density at which the stored reading first loses a
line. It is **0.10%** of the pixels flipped.

**The measurement.** The clean page's eight lines are the reference, and each reading is scored per
line and by characters and words, in the manner of `ocr_quality_test`:

| pixels flipped | as stored | `--ocr-despeckle` | the pass's gain |
|---|---|---|---|
| 0.05% | 8/8, 100.0% | 8/8, 100.0% | **0** |
| 0.10% | 7/8, 98.5% | 7/8, 98.5% | **0** |
| 0.15% | 6/8, 96.9% | 6/8, 96.9% | **0** |
| 0.20% | 6/8, 95.4% | 6/8, 95.4% | **0** |

The readings are identical in both runs at every density. The specks turn `From: ACME Supplies` into
`From: ACME Supplies ;`, and at 0.15% and above `Invoice 12345` into `Invoice 12345 .`. The junk
survives the pass in both.

**Why the gain is zero.** The pass replaces a dark speck only when all eight neighbours are light,
and a light one only when all eight are dark. A speck that changes a line **touches ink** — that is
why Tesseract reads it as punctuation — so the rule leaves it. The specks the rule removes sit in
whitespace, where recognition already ignores them. On a bilevel page the pass is inert. Its measured
gain on `fax_scan.png` (54.2% → 75.0%) came from a **grey** page, where the noise changed what
binarisation saw.

**The refusal.** The cycle's exit check said that if no density gave the pass a measurable gain, the
fixture is refused with the numbers. It is: no fixture is committed, no floor is recorded, and the
generator was deleted. The cycle is the measurement, and the suite stays at **1,528** tests.

**What is left.** The rule is the blocker, not the fixture. A pass that replaces a speck one or two
pixels from ink, or a hole inside a stroke, would have something to recover on this page; it needs
its own first measurement (the clean page's 8/8, this page's 6/8) and a floor that no clean page
falls below.

**State.** Committed and not pushed.

## C243 — the German read in CI (2026-12-10)

The German test skipped on every machine that had no model, and the gate skipped it too. The CI job
now installs the pinned `deu` (tessdata_fast `923915d4…`, sha256 `19d219bb…`) beside `eng`.

The first local run with the model passed in 1.04 s — the skip line was printed. The check looked for
`deu.traineddata` in stderr, and Tesseract's exit warnings name the loaded file on success. **The
floor had never run anywhere.** The skip now keys on a non-zero exit whose message names the file; a
success is read, and any other failure fails the test. With the model: **5 German lines, 23 s,
passed.** Without it: skip, 0.25 s.

## C244 — the fax polarity and the small-ink rule (2026-12-10)

C242's refusal named the rule. The rule was written (a 4-connected dark blob of at most 2 pixels,
painted white where the page is two-tone), and the PDF still read 6/8, while a PNG of the same pixels
read 8/8. The fax PDFs had no `/Decode [1 0]`: the pages were **inverted** (render dark share
0.995), and Tesseract's own inversion hid it. The parser now honours `/Decode` for CCITT, the
generator writes it, and both fixtures are regenerated (dark share 0.005).

| page | as stored | `--ocr-despeckle` |
|---|---|---|
| clean | 8/8, 100.0 / 100.0 | 8/8, 100.0 / 100.0 |
| noisy 0.15% | 6/8, 96.9 / 91.3 | **8/8, 100.0 / 100.0** |

Floor: `a_noisy_200_dpi_g3_page_is_cleaned_by_the_pass`, 0.98 / 0.98 despeckled, at least one line
gained, stored below 99.5%. Suite **1,531**.

## C245 — the skewed fax page (refused, 2026-12-10)

A 200 dpi Group 3 page turned 0.8°, 1.0° and 1.5° reads 8/8 stored at 1.0° or less. `--ocr-deskew`
loses it at every turn: the lines merge (`From: ACME suppliesDate: 10 December 2026Pages: 1`). The
debug log names the cause: **`page 1 is 8.75 degrees askew`** for a 1.0° turn. The estimator over-reads
a bilevel page at small angles, and the pass turns it past flat. No fixture committed; generator
removed. The estimator is open.

**C243 (continued, 2026-12-11).** The German step no longer repeats the commit: it reads
`TESSDATA_COMMIT` from `.github/actions/pinned-tessdata/action.yml`, the action that fetches `eng`, so the
two languages cannot drift. The hash is `deu`'s own (`19d219bb…b22d`). A new step runs the German test
with `--nocapture` and **fails on the skip line**, so a green run proves the five lines were read. The
weekly Docling job installs the same file. Local simulation of the step's own logic: commit
`923915d4…`, `tesseract --list-langs` = `deu, eng`, and the test passed in **1.1 s** with no skip line.

## C246 — the French scan (2026-12-11)

`french_scan.png` (620 × 350, 150 dpi) is read with `fra.traineddata` from the pinned commit the `eng`
action names, sha256 `ced03756…45ca`. Census on the five lines: `fra` **4/5 exact, 99.2% characters,
95.2% words**; `eng` 3/5, 97.5%, 90.5%. The model decides the title (`SOCIÉTÉ` against `SOCIETE`); both
drop the footer's full stop. Floor: at least 4 of 5 exact plus the two decisive phrases, skip when the
data is missing (same failure-keyed rule as German). CI installs `deu` and `fra` from the `eng`
action's commit, checks both hashes and `--list-langs`, and fails on a skip line. Suite **1,532**.

## C247 — the estimator's small-angle reading (2026-12-11)

C245's defect is fixed. The estimate's 400,000-point budget stepped over the pixel grid — every ninth
pixel of a 200 dpi fax page — and that period beat against the shear: a 1.0° turn scored highest at
**8.75°**, so the pass turned the page past flat. The budget now steps through the ink list, which
has no period. The same page reads 0.00 / 0.75 / **1.00** / 1.50 / 2.00 / 4.00 / 10.00 degrees for
turns of 0 / 0.8 / 1.0 / 1.5 / 2.0 / 4.0 / 10.0. `fax_200dpi_g3_skewed.pdf` (1.0°, Group 3,
`/Decode [1 0]`) reads 8/8 at 100.0 / 100.0, stored and deskewed, and the log names 1.00°. Floor:
`a_slightly_turned_fax_page_is_read_and_turned_flat`. Suite **1,533**.

### 2026-12-11 — C248: the deskew's neighbouring turns, the guard and the cost

- **The neighbours re-read, item by item.** C247 left 0.8/1.2/1.5 degrees at 6/8 deskewed. The
  CLI run at 0.8, 1.0, 1.2, 1.5 and 2.0 printed the items, not only the count: at 0.8 `To: City
  Library` and `From: ACME Supplies` come back as one item; at 1.2 and 1.5 `Date: 10 December 2026`
  and `Pages: 1` do. Every word is present. The merged item is the reading's paragraphing, not a
  lost line.
- **The cause, measured, and the estimator cleared.** The logged angles are the turns (0.75, 1.00,
  1.25, 1.50, 2.00). The deskewed PNG read by `tesseract` alone is 8/8 at every angle, and so is the
  float-arithmetic copy rotated by the crate's own bilinear sampler. The engine returns eight
  separate line boxes for that PNG. The deskew moves each box by under a point (`From` 182.88 →
  183.24 pt), which flips `paragraphs_in`'s `full_width` test and joins two lines. No build: the fix
  is a paragraph rule that must pass the 62-document ratchet, and the next step is named in the plan.
  *(Corrected by C249: the join is `size_changed` reading the box-height estimate, 11.520/11.808 pt
  against 12.384/13.536 pt; see C249 below. The widths stay as measured.)*
- **The gain pinned where it happens.** `fax_200dpi_g3_skewed_2.pdf` (2.0 degrees, Group 3,
  `/Decode [1 0]`) reads 6/8 at 97.7% / 95.7% stored and **8/8 at 100.0% / 100.0%** deskewed, logged
  2.00 degrees. The test then named `a_two_degree_fax_page_gains_its_lines_back` holds the gain and
  the angle.
- **The Tesseract-free guard.** The generator also writes each page's bilevel PNG.
  `a_bilevel_fax_turned_one_degree_is_read_as_one` reads it through `skew_angle` and requires
  1.0 ± 0.5 degrees without a recogniser, a CLI or a PDF; it also asserts the page is large enough
  for a grid step to drop pixels. Re-applying the old grid sampling in place made it read
  **9.50 degrees** and fail in a build with no `ocr` feature; restored, it passes. The bench's
  `drop(engine)` is now `black_box(engine)`, so the no-feature clippy gate is clean too. The 1.0
  PDF still regenerates byte-identical (md5 `cd018c70266e6157b6944ddb1ca79fdb`).
- **The cost.** The ignored release test prints the estimator's time on the 1654 × 2339 page:
  **303 ms**, reading 1.00 degrees.
- **The list's decisions.** No angle in the JSON — Docling's page object has no field for it, and
  the debug line stays the record. Archives stay English-only; a missing model exits 1 with the
  install routes. `.doc` metafiles, Windows/signing and model layout stay blocked/deferred.
- **Release 0.3.2 prepared.** `Cargo.toml`, `Cargo.lock` and `tauri.conf.json` say 0.3.2;
  `docs/release-notes-v0.3.2.md` and the CHANGELOG entry are written. The tag, push and publish are
  the owner's.
- **Checks.** `ocr_quality_test` **9 passed**; `pdfextractor-ocr-engine --lib preprocess::` **11
  passed, 1 ignored**; `cargo build` clean. Suite **1,536**.

### 2026-12-11 — C249/C250/C251: the paragraph rule, the search, the manifests

- **The paragraph rule measured, and refused.** C248's cause is corrected: the merge is
  `size_changed`, not `full_width`. The 2-degree page's `To:`/`From:` read 11.520 and 11.808 pt as
  stored (0.288 apart) and 12.384 and 13.536 pt deskewed (1.152 apart) for the same type. Splitting
  two short lines at one edge reads the stored page 8/8 too, so the gain test fails, and the ratchet
  has 7 documents worse (`tracemonkey` only ours 97 → 536, `math_gan` `list_item` agreed 40 → 9); a
  10% size tolerance reads the deskewed page 6/8. C248's line gain is this instability; the pass
  earns characters (97.7% → 100.0%). Refused.
- **The stability test landed.** `a_sub_point_box_move_does_not_repartition_the_page` holds the
  reading under ±0.4 pt moves; `a_size_estimated_from_a_box_splits_two_short_lines` pins the defect
  and names the refused rule. layout **82 passed**, ratchet **16 passed**, OCR **9 passed**.
- **The deskew search kept, timed stage by stage.** One-degree sweep plus quarter-degree
  refinement: 97 → 34 candidates, and on the fax page (nine runs, median) decode 15.3 ms both
  ways, estimate **53.0 → 23.7 ms**, turn and encode 292.2 → 286.9 ms, whole pass **365.7 →
  338.4 ms** (−7.5%). The turn is 85% of the pass. Both searches return 1.00 degree and the
  deskewed 2.0° page's eight items are byte-identical, so no reading changed. C248's 303 ms did
  not reproduce.
- **Manifests by rule.** The four fax manifests moved to `test-data/manifests/`, which
  `/test-data/*.json` does not reach; the generators write there and the per-file `!` exceptions
  are gone. `tokenizer-mini.json` keeps its exception (a vocabulary, not a manifest). Four rows in
  `scripts/fixture-owners.tsv`.
- **The deskewed page in the OCR corpus.** Its ninth page is `fax_200dpi_g3_skewed_2.pdf` with
  `--ocr always --ocr-deskew`, 8/8 at 100.0% / 100.0%; the aggregate is 99.5% / 98.5% over 9 pages.
- **`deu`/`fra`: English only, decided.** eng is 4.1 MB, deu 1.5 MB, fra 1.1 MB, so both add
  2.6 MB to each artifact; no test reads them from an archive, and a missing model exits 1 with the
  install routes. Revisit only for a release that must read them out of the box.
- **Blocked, unchanged.** `.doc` metafiles (no renderer), the Windows leg and signing (no host,
  no identities).
- **Checks.** `ocr_quality_test` **9 passed**; `documentation_test` green; fmt and clippy clean;
  suite **1,538**.
- **C254 — the search cut back to one sweep.** `SKEW_COARSE_STEP` and the refinement loop are gone:
  one quarter-degree sweep over ±12°. Nine-run medians put the estimate at **50.6 ms** (coarse
  23.7), the turn and encode at 289.7 (286.9) and the pass at **371.7 ms** (338.4): the 33.3 ms the
  coarse search saved was the estimate's whole share, and the turn did not move. Angles unchanged
  (1.00° on the page, bars `0, 2, −4.25, 5.75, 10`); `ocr_quality_test` **9 passed**.
- **C253 — the 2-degree gain re-pinned on characters.** The test holds
  `deskewed.characters > stored.characters + 0.01` instead of a line count: stored 97.7% /
  95.7% (the spurious `ee`), deskewed 100.0% / 100.0%, 2.3 points of margin. The 6/8 and 8/8 stay
  in the printed table. A paragraph rule that separates the pair on the stored page no longer fails
  it; losing the character gain does. `ocr_quality_test` **9 passed** (112 s).
- **C252 — the leading rule, built and refused.** Two short lines more than 0.4 em apart are two
  items (`stacked_labels`). It reads 8/8 deskewed at 0.8, 1.0 and 2.0 degrees, stored 8/8 at all
  five turns, but **6/8 at 1.2 and 1.5**, where `Date`/`Pages` sit under 0.4 em apart. The ratchet
  refused it on **6 documents** (`irs_f1040` text agreed 315 → 295, `math_seq2seq` 80 → 102 rows
  that differ, `math_layernorm` only ours 77 → 110). Reverted byte-identical; the layout cannot tell
  an OCR label column from a form's rows.
- **Review cuts.** The unused 2.0° PNG is no longer written (only the 1.0° page's guard reads
  pixels), the budget is one `step_by`, the ink-budget note is stated once in the module doc, and
  the guard's `MAX_POINTS` assert is gone. The fax fixtures and manifests regenerate
  byte-identical and the guard still reads 1.00°.

### 2026-12-11 — C255–C258: the OCR source flag, three turns, and the turn priced

- **C255 — the leading rule, scoped to OCR and landed.** `Span` carries `ocr`, threaded through
  `Cell`, `Run` and `LogicalLine`; the pipeline sets it on OCR spans and clears it on a text layer's
  spans. Two short OCR lines at one edge with 0.4 em (`SHORT_LINE_GAP`) of leading are two items.
  The stored 2.0 degree page reads **8/8** (was 6/8), the deskewed 0.8 degree page **8/8** (was
  6/8), and the stored 1.2/1.5 pages **8/8** (was 6/8); the 1.2/1.5 deskewed pages still read 6/8
  because `Date`/`Pages` stand under 0.4 em apart — C252's number. The 2.0 degree character gain
  (97.7% → 100.0%) is unchanged, so C253's pin holds. layout **83 passed**, `real_corpus_test` **6
  passed**, ratchet **16 passed with the baseline unchanged**, `ocr_quality_test` **10 passed**.
- **C256 — the three smaller turns pinned.** `_08`, `_12` and `_15` fixtures with manifests; the
  1.0/2.0 pages and the guard's PNG regenerate byte-identical.
  `the_smaller_turns_read_their_recorded_lines` holds the angle (±0.5°), the exact-line counts as
  recorded (8/8 and 8/8 at 0.8°; 8/8 and **6/8** at 1.2° and 1.5°, where `Date:`/`Pages:` stand
  under 0.4 em apart), and that the pass costs no character or word. Readings: 0.8° 8/8 both ways
  at 100.0% / 100.0%; 1.2° stored 8/8 at 96.9% / 95.7%, deskewed 6/8 at 100.0% / 100.0%; 1.5°
  stored 8/8 at 97.7% / 95.7%, deskewed 6/8 at 100.0% / 100.0%. A paragraph rule that separates the
  pair moves the 6 and fails by name, so the gain is recorded.
- **C257 — the turn priced and cheaper.** Nine-run medians: decode 15.0 ms, estimate 50.6, turn
  **233.4**, encode 5.3, pass 331.5–371.7 ms; the turn is 70–78% of the pass. `sample` now reads
  the page's own pixels from the raw buffer, with the old path only at the edge. Interleaved pairs:
  turn 285.2 → **233.9 ms** and 391.5 → **261.1 ms**. The turned page's pixels hash
  `dfd68dc377baabff` both ways, so no reading changed.
- **C258 — skipping the estimate on later pages refused.** It saves 50.6 ms a page, and a turned
  page after a straight first page loses 2.3–3.1 character points (the C255 readings). Read-only.
- **C259 — one scan in the Docling ratchet: open.** The fax page has no Docling reference, so the
  row must hold our own reading, and that regenerates `compare-baseline.json` — the owner's call.
- **C260 — the OCR suite's pages read four at a time.** The photographed-corpus test fell from
  59.5 s to **30.3 s** (two readers: 39.7 s) and the whole suite from 111.4 s to **104.5 s**, with
  every printed number identical; the test builds its report in manifest order.
- **Checks.** fmt and clippy clean; suite **1,540**.

- **C260 — the suite's pages read together, and the 2-degree pin made stable.** The
  photographed-corpus test reads up to four pages at a time and reports in manifest order:
  59.5 → **30.3 s** for that test, 111.4 → **104.5 s** for the suite, every number identical.
  `a_two_degree_fax_page_is_clean_and_no_worse_when_deskewed` now holds that the deskewed page is
  clean (`FAX_FLOOR`) and no worse than the stored page in characters and words; the 1-point gain
  is no longer asserted, so a stored reading that loses its `ee` passes. `ocr_quality_test` **10
  passed** (111.8 s).

- **C255's plumbing priced.** The flag alone is four fields (`Span`, `Cell`, `Run`, `LogicalLine`),
  three setters in `crates/pipeline/src/lib.rs` (1230 and 3355 for the OCR lanes, 1025 clears a
  text layer's spans), one test constructor line and the propagation line: about 20 lines in four
  files, no dependency, one byte per span. With `stacked_labels` disabled, `corpus_report_test` is
  **16 passed** in 26.9 s and prints the pre-flag numbers (1,726 pairs, 341 contained, 485 only the
  reference's, 85 placed, headings 227 of 234). The flag itself costs the corpus nothing.

### 2026-12-12 — C261: the leading rule removed, the flag kept

- **The rule is out.** C255 landed `stacked_labels` with the OCR flag, but the request was
  the flag only. `SHORT_LINE_GAP`, the rule's term in the paragraph break and its unit test
  are removed. The flag is `Span.ocr` alone: set at the two OCR lanes, cleared for a text
  layer's spans. The `Cell`, `Run` and `LogicalLine` copies are cut — nothing reads them.
- **Review cuts on the unpushed commits.** `sample` now builds its four weights once and uses
  them on both paths; the corpus test no longer counts the reference words twice; the split
  history's pointer to C238 names `plan.md` rather than "below".
- **The readings without it.** 0.8° stored 8/8, deskewed 6/8. 1.0° 8/8 both ways. 1.2° and
  1.5° 6/8 both ways. 2.0° stored 6/8 at 97.7% / 95.7%, deskewed 8/8 at 100.0% / 100.0%.
  `the_smaller_turns_read_their_recorded_lines` is re-pinned to these counts.
- **Checks.** layout **82 passed**; `ocr_quality_test` **10 passed**; `corpus_report_test`
  **16 passed** (26.7 s), baseline unchanged; fmt clean. Suite **1,539**.
- **C262 — the fax scan in the Docling ratchet.** Our own reading of
  `fax_200dpi_g3_skewed_2.pdf` (`--ocr always --ocr-deskew`: 1 page, 8 texts, 1 picture) is
  committed in `test-data/golden/ours/` as the row's reference. The ratchet reads both folders
  and converts the fax apart from the corpus's `--ocr never` run; without English OCR data it
  leaves the row out and keeps the entry. The row holds 9 rows, all same, agreement 1.000,
  order 1.000, 1 page. The baseline gained one entry and no other document moved; the heading
  baseline gained the fax's 1 of 1. The run compares **62** documents, order over **1,735**
  blocks, 341 contained, 485 only the reference's, 85 placed with 424 items, headings **228 of
  235**; `corpus_report_test` **16 passed** (65.8 s), and 16 passed again with the row skipped
  (28.1 s).
- **C263 — the documentation gate made cheap.** A fresh clone's `documentation_test` was ~488 s:
  it listed the workspace's tests (building every target, the desktop shell among them) and lived
  in the CLI's package, whose dev-dependencies built 1.4 GB / 744 files first. The suite counts
  moved to `suite_facts_test`, and both gates moved to `crates/doc-gate`, whose only dependency is
  `serde_json`. Fresh clone: **12 s** total (0.09 s of test); warm: **0.10 s**. `suite_facts_test`
  is **14.2 s** on the built tree and runs in the full gate. Suite **1,540**, crates **28**.
- **C264 — two OCR labels at one edge are two items.** The fax's `Date:` and `Pages:` pair read
  as one item at 1.2° and 1.5° (sizes 0.288 pt apart, 0.83 em of leading). A rule for OCR lines
  only — one left edge, 0.4 em of leading — splits them; PDF lines keep their size rule (C252's
  refusal). All five turns now read **8/8** stored and deskewed: 0.8° 8/8 / 8/8 (was 8/8 / 6/8),
  1.2° and 1.5° 8/8 / 8/8 (was 6/8 both), 2.0° 8/8 / 8/8 (was 6/8 stored), the last at 97.7% /
  100.0%. The ratchet is unchanged: its one OCR row reads the deskewed page, whose eight items it
  already held — **16 passed** (74.1 s). layout **83 passed**; `ocr_quality_test` **10 passed**
  (111.9 s); clippy and fmt clean. Suite **1,541**.
- **C264 review.** The flag rides on the row, not on each cell, so it takes the steps `rotated`
  takes; the constant is `OCR_LABEL_GAP` (the lines need not be short). Docs corrected: the 2.0°
  and small-turn test docs said 6/8 where the page now reads 8/8, two cycle references named
  C262, and the release notes and changelog counted one gained line where each page gained two.
  Re-ran: layout **83**, `ocr_quality_test` **10** (111.0 s), ratchet **16** (70.5 s).
- **C264 on the nine scans.** Read as the quality test reads them, with the rule and with it
  switched off: **56 → 58 items**. Seven pages identical; `02_skew` split `Saturday 10:00 to
  16:00` | `Closed on public holidays`, and `04_shadow` split `Date: 18 October 2026` | `Bill to:
  Northwind Traders`. Both parts are whole lines, so the rule split labels and list lines, not
  prose.
- **C264 item pins.** The photographed-corpus test now holds each page's item count by name (6, 6,
  6, 6, 8, 6, 6, 6; the fax 8) and prints it. A mutated pin (`02_skew` 6 → 7) failed by name; the
  count was restored byte-identical (`cmp`).

### 2026-12-12 — round 13: ten follow-ups for the OCR reading and the ratchet (C265–C274)

- **C265, the dense page.** `09_prose.png` (a three-line paragraph at 1.2 leading
  and a column of amounts) reads **4 items with the label rule and 4 without**: the
  paragraph whole either way. On a 1.3 leading the same paragraph splits at a
  **3.84 pt gap on a 9.6 pt line (0.40 em)**, so the page guards the rule's edge.
  Found beside it: the page's heading, set apart above the paragraph, is lost to
  Tesseract's single-block default; `--psm 3` reads **7 lines / 6 items** where the
  default reads **6 / 5**. Named, not fixed.
- **C266, the texts.** `PINNED_TEXTS` holds all ten pages' item lists; the counts
  are still held beside them (`09_prose` = 4). A pin edited to `invoice 12346`
  fails by name on the four pages that carry the line; restored byte-identical.
- **C267, the referee.** The fax reference must be the manifest's eight lines, and
  `every_ocr_rows_reference_holds_its_pages_lines` holds each OCR row's reference
  to its page's lines. A reference edited to `Pages: 2` fails by name. The OCR
  corpus manifest's copy of the eight lines is held to the fixture manifest, so
  editing either side fails by name.
- **C268, the skip.** Without English data the row now fails with the install
  routes and `PDFE_OCR_SKIP_SCAN=1`; the opt-out and `--no-default-features` keep
  the row out on purpose. 16/17 and 17 passing runs. Each row left out says so by
  name, and the report ends `the ratchet held 61 of 72 row(s): 61 compared, 11
  skipped` — 71 of 72 with the data.
- **C269, noisy and skewed.** Stored **7/8 at 96.2% / 91.3%** (`ee`, `.`);
  despeckled **8/8 at 97.7%** (the `ee` left); deskewed **8/8 at 98.5%** (the `.`
  left); **both 8/8 at 100.0% / 100.0%**.
- **C270, the pitch scale.** Refused: every deskewed turn already reads 8 items, and
  the label gap measures 0.83 em at 1.2 degrees and 0.67 at 1.5 while the dense
  page's prose sits at 0.30 and 0.40 em. No page reads wrong; the constant is
  unchanged.
- **C271, the columns.** `10_columns.png` reads **5 items for nine lines**, two of
  them splicing a left line with the right column's line on its baseline. Pinned,
  not built.
- **C272, the constants.** 0.395 em = one item, 0.405 = two; 5.9 pt = one column,
  6.1 pt = another. layout **84 passed**.
- **C273, the ratchet.** Nine new rows from the quality corpus's manifest, our
  reading in `ours/`: **71 documents**, all new rows at agreement 1.0 and order
  1.0; the baseline gained nine entries (414 + 36 inserted lines, no deletions);
  `corpus_report_test` **18 passed**.
- **C274, the lost row.** 24 pairs of rows cut (2.05%): **7/8 at 99.2% / 95.7%**
  both stored and despeckled, `Invoice 12345` → `Invoice 123245`; the pass changes
  nothing, and the test pins that.
- **Checks.** layout **84**; `ocr_quality_test` **13** (155 s), corpus
  **99.6% / 98.7% over 10 pages**; `corpus_report_test` **18** (95 s);
  `documentation_test` **4**; `suite_facts_test` **1**; clippy and fmt clean.
  Suite **1,547**.

- **C276, a six-line paragraph, refused.** A page with a six-line paragraph at
  1.2 leading and three amounts reads **5 items with the label rule and 5
  without**, the same texts: the paragraph is cut between lines 5 and 6. The
  cut is `size_changed`'s, not the label rule's — the sixth line's OCR box is
  20 px (7.68 pt) against 25 px (9.60 pt), 1.92 pt apart. The page is not kept;
  the candidate is to skip `size_changed` between two OCR lines.

- **C277, the size rule skipped between two OCR lines, refused.** The six-line
  page reads **4 items instead of 5** (the paragraph whole), but the corpus
  breaks: `03_backlit.png` **6 → 3** (four body lines joined into one) and
  `05_photo.jpg` **8 → 6**. Their lines are under 0.4 em apart, so the label rule
  does not cut them, and their box heights differ by over half a point, so the
  size rule was the only cut. The ratchet stayed green (71 of 72 rows) because
  those references are our own reading; the quality floors caught it. Reverted;
  layout 84, ocr_quality 13, corpus 18 pass.

- **C278, page mode, kept.** `DEFAULT_PSM = 3`: nine of ten OCR pages read
  exactly as before, `05_photo.jpg` **8 → 6 items** (the two junk glyphs and the
  stray colon gone; six lines unchanged). Its reference and pin were regenerated
  and its baseline entry moved in one field (rows 8 → 6). The noisy fax page then
  read 8/8 as stored, so its fixture proved nothing: density **0.15% → 0.30%**,
  stored **5/8 at 97.7% / 82.6%**, despeckled **8/8 at 100.0% / 100.0%**; the
  noisy+skewed page keeps its two-pass guard. `fax_scan.png` at 2% also read the
  phrase as stored, so a 4% `fax_scan_heavy.png` was added for
  `despeckle_recovers_words_a_faxed_scan_loses`; the 2% page stays (embedded in
  `legacy.doc`). 13 quality, 18 corpus, 84 layout, 2 fixture tests pass.

- **C279, a column model, refused.** Two line-stage rules (two OCR runs on one
  baseline a whole em apart are two lines; lines either side of a blank band are
  read column by column) left `10_columns.png` at the same **5 items**. The cause
  is the engine: it returns one box per row with the columns already joined,
  `[120, 295, 1160, 318]`. Cropping the page at the band and recognising each
  half reads **5 + 4 whole items**, but that split must happen in the pixels
  before recognition. Reverted; layout 84 and the splice pin pass.

- **Round 14 (C276–C279) closed.** Two kept, two refused. Page mode is the
  default now (C278): nine pages unchanged, `05_photo` 8 → 6 items with its
  reference, pin and baseline entry regenerated, two noise fixtures re-chosen
  (fax 0.15% → 0.30%, new 4% `fax_scan_heavy.png`), corpus **100.0% / 100.0**.
  The size-rule skip (C277) and a line-stage column model (C279) were measured
  and refused; the column model's next step is a cut in the pixels. See the
  plan's round block and *What is left*.

- **C281, the pitch rule, refused.** Replacing the size rule between OCR lines
  with the page's pitch was measured three ways: pair-height em joins
  `03_backlit`'s body lines (5 items, pair at 0.95 em of its own box), 09's
  paragraph splits (6 items); `font_size` em splits 09 and joins 03. The pitch
  separates them (1.19 em against 2.4 em of true type) but the only em the
  layout has is the box, which is the noise. Reverted; 6/6/4/8 items, layout 84.

- **C282, both passes by default, refused.** Eight of nine pages read the same
  items and texts with `--ocr-deskew --ocr-despeckle`; the straight page is left
  alone. `05_photo.jpg` reads **5 instead of 6**: deskew alone splices
  `Saturday 10:00 to 16:00` and `Closed on public holidays`. Despeckle alone
  changes nothing on any page. Nothing kept; no ratchet run.

- **C283, `invoice_scan` gets a row.** The ratchet counted 72 references and held
  71 because the page is a plain image and the report runs `--ocr never`. It has
  a manifest entry now (`../invoice_scan.png`, four lines, written by the
  generator), an `ours` reference of four items, a pin of 4, a text pin, a floor
  of 0.98/0.98, and one entry in each baseline. `references()` keeps one
  reference per stem (`ours` over `docling`), because the page was in both and
  the report read it twice. Ratchet **72 of 72, 0 skipped**; quality 13 over
  **11 pages** at 100.0% / 100.0%; fixtures 2.

- **C284, page segmentation as the default: already the default.** `DEFAULT_PSM`
  has been 3 since C278, so `--psm 3` and no flag are the same reading. Measured
  eleven rows at four modes: default = `--psm 3` = `--psm 4` everywhere (JSON
  byte-identical on `05_photo`); `--psm 6` worse on `05_photo` (8 items, junk).
  The 6-against-7 came from `target/release`, built before C278. Nothing kept.
  Noted: `invoice_scan_skewed.png` reads 0 under page mode, 4 with `--ocr-deskew`.

- **C285, deskew and despeckle by default, refused.** Twenty pages read four ways:
  despeckle changed nothing anywhere; deskew cost an item on `05_photo.jpg`
  (6 → 5) and on `fax_200dpi_g3_noisy_skewed.pdf` (8 → 7 alone, 8 with both).
  A skew test cannot help: the estimator reads `05_photo` at −4.00° and the 2°
  fax at +2.00°, and the page that gains is the less turned one. All nine fax
  files read 8 items stored; what the 2° page loses stored is characters
  (97.7% against 100.0%), not items. Nothing kept.

- **C286, a drawn page at 300 dpi.** The corpus was all 150 dpi, so no page tested
  the points a rule reads against another pixel rate. `11_flat_300dpi.png` is the
  `01_flat` invoice at 2480 x 3508 (twice the pixels, the same points): 6 items,
  the same six texts, 100.0% / 100.0%, A4 in points. Kept; pin 6, text pin,
  floor 0.98/0.98, both baselines 72 → 73, ratchet **73 of 73**, aggregate
  **100.0% / 100.0% over 12 pages**.

- **C287, release rebuilt.** `cargo build --release` (6m24s) against the tree;
  default and `--psm 3` read `05_photo` at 6 and the fax at 8, `--psm 6` reads 8
  and 9 with junk. The release and debug builds now agree.

- **C288, despeckle by default, kept.** A recognised page is despeckled unless
  `--ocr-no-despeckle` says otherwise; `--ocr-despeckle` still names the pass.
  The two stored-reading comparisons now ask for the page as stored. Floors:
  `ocr_quality_test` 13 passed, aggregate 100.0% / 100.0% over twelve pages.
  Ratchet **73 of 73, 0 skipped**, no document worse.

- **C289, a badly turned page straightens itself.** `invoice_scan_skewed.png` is
  10.00° askew: page mode reads 0 items stored (and 0 after a 2x upscale), 4
  garbled items despeckled, and 4 clean items turned flat. `AUTO_DESKEW = 5.0`
  turns a page that far without the flag; the flag keeps 0.5, and
  `--ocr-no-deskew` removes the turn. No row turns (4.00° is the most turned),
  floors 13 passed, ratchet 73 of 73.

- **C290, the two-column cut, kept.** A 25 px band at x = 636–661 separates the
  columns of `10_columns.png`; cropped there, the halves read 5 + 4 whole lines.
  The engine finds such a band (middle half, 1% ink, a fiftieth wide, ink on both
  sides) and cuts before recognition. The page now reads nine whole lines in
  column order; `09_prose` is the only corpus page cut, with the same four items;
  floors 13 passed, ratchet 73 of 73.

- **C291, a heading standing apart.** `12_heading.png` (150 dpi, upright,
  heading + a 130 px gap + five body lines) reads six items, the heading its own,
  at 100.0% / 100.0%; pinned at 6 items and its six texts, floor 0.98/0.98, both
  baselines 73 → 74, ratchet 74 of 74. Note: `--psm 6` reads the same six here,
  so this page pins the default's answer, not C265's merge.
- **C292, the overlap join, refused.** A rule that joins two OCR lines only
  when their boxes overlap leaves `03_backlit` and `05_photo` at 6 items and
  repairs the deskew splice (turned 5 → 6), but splits the drawn six-line
  paragraph 2 → 6 and reads `09_prose` worse (4 → 6). Nothing kept.
- **C293, the turned size and the column cut.** Taking `font_size` from the
  box as recognised leaves `05_photo` turned at 5 items and moves the splice;
  refused. The column cut fires on the two column pages only, and a stale
  binary now fails `scripts/check-binary-fresh.sh`.
- **C294, one enum for three states.** `Deskew { Auto, Always, Never }`
  replaces the `deskew`/`no_deskew` pair; readings unchanged, gate 1,546
  passed.
- **C295, the 6° page and the threshold.** `13_skew6.png` is the 14th page;
  the turn costs nothing at 6° and gains from 6.5°, so `AUTO_DESKEW` is 6.0
  from the table, not the gap. Baselines 74 → 75; gate 1,546 passed.
- **C296, the estimate in a batch.** It adds 35–50 ms per page (2.4–3.3% of
  a 20-page run); the point cap 400k → 40k cuts the 300 dpi page 277 → 230 ms
  with every angle still exact, and a downscaled estimate was refused as
  slower. Gate 1,546 passed.
- **C297, the auto-turn reviewed.** `no_deskew` was already one enum value
  (C294); `AUTO_DESKEW` stays as the single named place the measured 6.0 is
  read; the three duplicated test closures became one `read_ocr` helper.
  Gate 1,546 passed.
- **C298, the turn from the reading, refused.** A retry on a weak stored
  reading (no words or mean confidence under 92) moved `13_skew6`'s first
  item from `paragraph` to `title` after the double read; the ratchet read
  one document worse, so nothing was kept.
- **C300, page by page.** The quality test now holds each page of a
  multi-page scan to its own lines and every box to its page; the OCR cache
  question was measured and closed (the cache is the bridge's packages).
- **C301, refused.** The size cut on the line's own height reads 05_photo
  turned as 4 items and 13_skew6 as 5 (pinned 6); reverted. Deskew as the
  default was measured over the corpus: 14 documents identical, 05_photo
  6 → 5, so the 6-degree default stays.
- **C302, one decode per page.** The despeckle pass, the skew estimate and
  the column cut now share one decode; readings, floors and ratchet
  unchanged. Wall clock unchanged too — the decode was not the cost.
- **C303, the title page.** `14_title.png` reads four items with the title
  first; `--psm 6` reads three and loses it. Pinned, referenced, both
  baselines 77 rows. No page was found that folds a heading into the body
  line: the single-block mode drops it instead.
- **C304, refused.** The splice read from the page's own leading: every
  pair on the turned page is exactly 29.28 pt apart, so the ratio is 1.00
  for the spliced pair too. A short-lines rule also left it joined (left
  edges drift 2.88 pt). 05_photo turned still reads 5 items; reverted.
- **C305, the paragraph page.** `15_paragraph.png` holds the six-line
  paragraph at 1.2 leading, read as two items with the cut before the last
  line. Pinned as it reads, referenced, both baselines 78 rows.
- **C306, the image path decodes once.** Despeckle, the skew estimate, the
  turn and the column cut share one decode for a picture page, as C302 did
  for a PDF page. Readings identical; the decode is 11-19 ms of a ~350 ms
  pass here, so the end-to-end gain is inside the spread.
- **C308, the column band.** A unit test holds the band to `09_prose` and
  `10_columns` (cut at 0.66 and 0.52 of the width) and to none of the other
  thirteen drawn pages.
- **C309, the paragraph page at 1.3.** `16_paragraph_13.png` draws C305's six
  lines at 1.3 leading, where the reader cuts the paragraph apart instead of
  leaving it whole. It reads four items, not six: the cut falls after line two
  and after line four. Pinned as it reads and referenced, both baselines 79 rows.

- **C310, the ten follow-ups.** `17_paragraph_pair`, `18_skew65`,
  `19_exif8`, `20_small_print`, `21_indent_bold` and `photo_scan.pdf` joined
  the OCR corpus (24 scored pages, all at 100.0% / 100.0%, aggregate 100.0% /
  100.0%); `05_photo` turned is pinned at five items; the manifest, the boxes of
  two pages and a repeated reading are held by their own tests. Both baselines
  85 rows; suite 1,552. The EXIF 8 page first read sideways because the
  generator wrote no tag for it; with the tag, the reader turns it back.
- **C311, the paragraph rule reads a scan whole.** `stacked_labels` takes 0.45 em
  for a line that fills its column and 0.4 em for a label; `ends_paragraph` does
  not cut two OCR lines at one edge; `size_changed` does not cut a wrapped line
  from a short last line. `15_paragraph` 2 → **1 item**, `16_paragraph_13` 4 → **1**,
  `17_paragraph_pair` 3 → **2**, `21_indent_bold` 4 → **3**; every other page
  unchanged, the fax turns still 8/8. Pins, four references and the baseline moved
  with the reading; `ocr_quality_test` 16 passed at 24 pages 100.0% / 100.0%.
  Checks: layout 85 + real_corpus 6; `ocr_quality_test` 16 passed in 284 s at 24
  pages 100.0% / 100.0%; `corpus_report_test` moved to green by
  `CORPUS_BASELINE=update` (18 passed, four rows fewer items, no characters
  lost); the full gate `exit 0, 108 targets, 1,551 passed, 0 failed, 2 ignored`;
  clippy and rustfmt clean; suite 1,553.
- **C312, the ruled table.** `22_ruled_table.png` draws `DEPOT STOCK REPORT` over
  three columns and four rows, with 3 px rules on every boundary. It reads five
  items at 100.0% / 100.0% — the heading, the header row and each body row whole
  — and the rules are read as nothing. Floor 0.98/0.98, item and text pins, the
  `ours/22_ruled_table.json` reference, and both baselines at 86 rows.
  Checks: `ocr_quality_test` 16 passed in 290 s, the page at 100.0% / 100.0% and
  the aggregate at 100.0% / 100.0% over 25 pages; `corpus_report_test` 18 passed
  after both baselines were regenerated; the full gate exit 0, 108 targets,
  1,551 passed, 0 failed, 2 ignored; clippy and rustfmt clean; suite 1,553.
- **C313, a page in perspective.** `23_perspective.png` is the library page
  warped into a trapezoid — the top row the page's whole width, the bottom row a
  band 110 px in from each side — so its lines are straight but no two are
  parallel and its type shrinks down the page (16.8 pt to 11.0). A turn about the
  centre cannot undo that. It reads six items at 100.0% / 100.0%, with a 0.98
  floor, item and text pins, its own reference, and both baselines at 87 rows.
  Checks: `ocr_quality_test` 16 passed in 296 s, the page at 100.0% / 100.0% and
  the aggregate at 100.0% / 100.0% over 26 pages; `corpus_report_test` 18 passed
  after both baselines were regenerated; the full gate exit 0, 108 targets,
  1,551 passed, 0 failed, 2 ignored; clippy and rustfmt clean; suite 1,553.
- **C314, the uncommitted preprocess and PDF-writer changes, reviewed.**
  `preprocess::skew_angle` and `deskew_page` had no caller but their own tests
  after C302, so both are gone; their coverage sits in
  `one_decode_measures_and_turns` and the fax budget test, and the suite is
  1,552. The two image-only PDF fixtures share `test-data/pdf_bytes.py`, and a
  one-use `stream()` is inline; both PDFs regenerate byte for byte.
  Checks: ocr-engine lib 23 passed, 1 ignored; clippy and rustfmt clean; both
  PDFs regenerate byte for byte; doc gate 4 + suite count 1; full gate exit 0,
  108 targets, 1,550 passed, 0 failed, 2 ignored; suite 1,552.

### 2026-12-25 — review cycles over the merged tree

The 2026-11-28 review round had never reached origin, so v0.3.0 to v0.3.2 shipped
without it (the SVG file read and the LZW ceiling among it). It is merged here with the
353 commits after `c9115cb`, and the tree was then read and attacked in cycles.

**Cycle 1, by reading the code added since** (each fixed with a test that failed first):

- *Wrong content.* A folder's legacy documents went to one LibreOffice run with one
  output directory, named by stem: `2024/report.doc` and `2025/report.doc`, or
  `report.doc` beside `report.wps`, were read as each other, and the disk cache kept
  the answer for a month. No batch holds two of one stem now, a failed batch keeps
  nothing, and the cache's key moved on. `--no-bridge` did not stop this step; it does.
- *E-mail.* Subjects that open with an accent or an emoji, boundaries that share a
  prefix, unpadded base64, and a later HTML part replacing the message.
- *EPUB.* A chapter dropped silently when the package budget ran out, pictures whose
  name holds `&`, and a scan that cost the square of the picture count.
- *Legacy `.doc`.* A stated character count sized two arrays (gigabytes from a small
  file); an emoji shifted the formatting of everything after it.
- *Ties.* The most common font size was picked in hash order in the `.doc`, DOCX and
  layout readers, so a tie could read differently from run to run.
- *OCR preprocessing* held every ink pixel of a dark page; right-to-left lines cost
  the square of a run of punctuation.

**Cycle 2, by running 62 small hostile files through the command line** with every
output format: 28 crashed, hung or took all memory. Spans, repeats, space counts and
cell references are bounded where they are read, and the grid where it is built; the
Markdown writer no longer panics on a cell past 65,535 characters. `claims_test.rs`
holds the shapes. **After: 1 of 62**, a table of a million cells, which is the stated
limit.

**Cycle 3, 37 further files** (cycles, nesting, numbering, image headers, drawings):
no crash, no panic, nothing past 1.5 GB. A slide of hundreds of large shapes is slow, in
proportion: each is drawn, at about 0.3 s for the worst shape in a debug build.

**Cycles 4 to 7, by corrupting the repository's own fixtures** (numbers, tags and bytes,
181 files, every format, overflow checks on). Two panics in 3,258 runs: a preset shape
whose computed bounds crossed, and a polygon billions of units off the canvas. Both are
fixed with a test. The three cycles after the last fix were clean: 3,258 further runs
with three new seeds, and the suites below.

**Checks on the final tree.** Linux with OCR: 1,594 passed and 2 ignored, the one failure
the count this entry corrects (**1,597** listed); clippy `-D warnings` clean with and
without default features; rustfmt clean; the compare gate exit 0, every held document at
or above the ratchet. Windows without OCR: 1,496 passed, 42 ignored. Fuzzing:
`drawings`, `legacy_doc`, `flow_text`, `mail_book` and `pdf`, 60 s each, no finding.

## 2026-12-25 — the slow spots, the shared bounds, and the window

What the review cycles had left as known and slow, measured in a **release** build on
Windows before and after:

| Case | Before | After | What changed |
|---|---:|---:|---|
| 400-page PDF | 1.64 s | 0.44 s | pages are read and laid out side by side |
| HTML table of 20,000 rows | 3.49 s | 0.69 s | header rows are found in two walks, not one per row |
| 20,000 nested HTML tables | 1.11 s | 0.31 s | the same: it was the rows, not the nesting |
| table of 1,000,000 cells, as JSON | 4.6 to 6.1 s | 2.9 to 3.7 s | the 365 MB file is written in 1 MiB pieces |
| slide of 240 large stars | 1.83 s | 1.70 s | a solid fill lays its row down at once |
| PDF page of 30,000 text runs | 0.49 s | 0.39 s | rows and column gaps are found in one walk |

The machine was busy throughout, so single runs vary. The JSON and Markdown of every
document under `test-data`, 949 files with their pictures, are byte for byte the same
before and after.

- **One pool of cores** (`limits::workers`). A document takes only cores nobody holds and
  never waits for one, so `--parallel` runs do not oversubscribe the machine.
- **A bound on input across documents.** Documents converted side by side hold no more
  input between them than one file may (`max_input_bytes`); the rest wait. It counts the
  files' own bytes, not what they expand to: that stays each document's own budget.
- **The window.** The number boxes for the token budget and overlap took `1e` for an empty
  box and ran with the default; it is refused now. Checked by typing it into the page.

**Real LibreOffice** (24.2.7, in the container): two `report.doc` in different folders keep
their own text. All 37 documents hold the compare ratchet, the four `.doc` among them; that
needs the usual fonts installed, since without them `FloatingPictures.doc` breaks its pages
elsewhere and falls to 99.3%. The `pdf` fuzz target ran 15 minutes on three processes with
no finding.

**One more from corrupted copies.** 816 runs over the changed readers found a panic in a PDF
font's `/W` widths, and beside it a real memory bill: a range is three numbers and set up to
65,536 entries, uncounted, so a 7 KB file held 821 MB (12 MB now). Ids past 65,535 do not
exist and are not kept. The three runs after the fix, 2,333 files, were clean.

**The window on Windows.** `ui_process_test` is Linux-only, so its cases and the other
`--selftest` modes were run by hand against a build of this tree: ready, convert, compare
(DOCX and PDF), chunks, stop, reveal, and each refusal. All behave as the README says.

**OCR on Windows, for the first time.** Built against vcpkg's Tesseract 5.5.6, with every
feature on. Two things kept it from running, both in the project and not in this work:

- A build of the whole workspace could not link: for the window, Tauri puts an empty
  `msvcrt.lib` on the link path, which reached the command line and its tests. A debug
  build no longer asks for that static runtime; a release build, which is what ships, does.
- Two legacy-document tests blanked `PATH` to hide LibreOffice. The program does not look
  for it there, and on Windows it hid Tesseract's DLL instead. They pass `--no-bridge` now.

**Result: 1,555 passed and 2 ignored** in the full run, and the two tests above, with the
test-count check (which collides with other running tests, and passes alone), pass since.
Two tests still report one photograph, `03_backlit.png`, where this newer Tesseract reads a
comma for a full stop. The floors were left as they are.

## 2026-12-26 — v0.3.3 is published

`main` took the review branch as a fast-forward and the release was built from `af2a41b`:
seven packages and their checksums, with the suite run again at the tag.

- **The compare gate** had failed on `main`: its corpus report reads scanned pages and the
  workflow installed no English OCR data. It does now, and the gate passes.
- **The first release build failed** on the Windows installer: the action that installs the
  Tauri bundler needs `unzip`, which the runner did not have. Cargo builds the bundler there
  now. The draft was deleted and the tag moved from `ecf0b59` before anything was published.
- **The second waited for macOS runners** GitHub did not have free; those jobs were run again.

The Windows installer was built and unpacked on a PC, and its command line and window read a
three-page scan. The published packages have not been installed, and nothing was run by hand
on macOS.

## 2026-12-26 — the `.doc` metafiles are drawn

Without LibreOffice, an EMF or WMF picture in a legacy `.doc` was left empty, and the plan
said no renderer was in the build. `crates/metafile` had been one for DOCX and RTF all along:
the reader now inflates the blip, within `max_decoded_stream_bytes`, and plays it at the size
its header states. A drawing is played once for each place in the Data stream, however many
characters name it, and only when a picture uses it.

Drawing `equation.doc` showed two faults in the text position, for every format:

- An EMF text record took its alignment from its own options, not from `SetTextAlign`.
- The built-in font's baseline sat two rows above the foot of its letters.

**Before and after**, over 100 office, mail and book files without LibreOffice: four differ.
`equation.doc`, `FloatingPictures.doc` and `testPictures.doc` gained their drawing, and the
equation in `mathtype.docx`, which was cut to a fragment, reads *a = b/c*. The month names in
`FloatingPictures.doc` overlap, as the built-in font is wider than the one named.

## 2026-12-26 — the shapes and floating pictures of a `.doc`

Without LibreOffice, `testPictures.doc` left its shape and its WordArt empty and
`FloatingPictures.doc` gave 18 pictures of the reference's 20. Three causes:

- **Several pictures in one paragraph** kept only the last. All are kept now.
- **A drawing that floats** is in the table stream, found by its character position in
  `PlcfSpaMom`. That was never read, so its picture took the wrong bytes or none.
- **A shape or a WordArt has no picture behind it.** Its OfficeArt properties are the ones
  VML writes as attributes, so `office_art.rs` writes it as VML and the DOCX reader's own
  renderer paints it. That renderer moved to `crates/drawingml`.

Every picture in the four real `.doc` files has an image now, as many as the reference has.
The WordArt is drawn in the built-in font and one colour, the mean of its shading.

## 2026-12-26 — every shape outline, in `.doc`, `.docx` and `.pptx`

The painter knew some presets by hand-made outlines, and a legacy `.doc` drew three. It now
evaluates the definitions Office itself uses:

- **`presets.txt`**, the 187 presets of ECMA-376, and **`vml_presets.txt`**, 146 numbered VML
  types, are made by `scripts/make_shape_presets.py`. About 1,700 lines of outlines went.
- **A `.doc` shape** is written as VML with its type number and handles, and a freeform with
  its own points. Rotation and mirroring are read too.
- **A `.docx` with many shapes** in one paragraph painted all of them again at each new one.
  Only the shape just read is checked now.

Word 2013 saved one of every shape, and its PDF was the reference. `.doc` went from 3 images
of 137 to 137. The modern set of 182 is complete as `.docx` and as `.doc`.

**Before and after**, over 100 files without LibreOffice: six differ, all in shapes, and each
changed picture was looked at. 623 damaged `.doc` files ran with no crash or hang.

**Limits.** An old shape's lighter and darker faces are one colour, and words inside a shape
are not painted.

**Checks.** Lint is clean. The Windows suite gave 1,525 passed, 1 failed and 42 ignored; the
failure was a test that expected the old outline of the flowchart document, corrected and
passing since. `a_zero_deadline_is_a_parser_timeout_with_a_stage_name` failed once in an
earlier run and passed in the two after it: a zero deadline is only over once the clock has
moved, so the test depends on the clock's precision.

## 2026-12-26 — shading and words in shapes, and the timeout test

- **Shading.** VML leaves the lighter and darker parts of a type, such as a cube's top, to
  the application. `make_shape_presets.py` now states them for the 25 types that have any.
- **Words.** A shape's picture shows its words, in `.doc`, `.docx` and `.pptx`. They are
  still the document's text, and a box with nothing but words is no picture. Office pictures
  are not read by OCR, so no word is read twice.
- **Fonts.** These words and WordArt are set in the host's fonts, through the database the
  SVG reader already loads, and letters are smoothed at their edges. With no font at all the
  built-in one is drawn. EMF and WMF text is unchanged.
- **`.doc` text boxes.** Their words are a story of their own that was never read, so they
  were missing without LibreOffice. The length taken for the endnotes was the text boxes':
  each count after the headers was read one place too late.
- **The timeout test.** A zero deadline was over only once the clock had moved. A deadline is
  now spent when its limit is reached, so zero is over from the start.

Word 2013 saved shapes with words in five fonts (`test-data/word_shape_words.*`), and its
PDF was the reference: line breaks, alignment, colours and turned words agree. The shaded
types agree with Word's own page of all 137 old shapes.

**Before and after**, over 103 files without LibreOffice: nine differ, only in their
pictures, and each kind of change was looked at. The crates that draw were also tested with
the fonts switched off, as on a Linux host with none.

**Limits.** Bent WordArt is drawn straight. The icon on an old action button stretches with a
wide button. A filled slide placeholder is drawn without its words. The words in a `.doc`'s
header text boxes are not read.

**Checks.** Lint and formatting are clean. The Windows suite gave 1,541 passed, none failed
and 42 ignored, without OCR and without the Docling oracle test. About 620 damaged copies of
the new `.doc` ran with no crash or hang.

## 2026-12-26 — header text boxes, bent WordArt, icons and placeholders

- **`.doc` header text boxes.** The headers' boxes are a story of their own, after the
  body's, and their shapes a drawing of their own. Both are read now, and a header's pictures
  with them. The body's drawing was looked for only where the first one stands, so a header's
  shape hid every shape of the body: also fixed.
- **`.docx` words beside a text box.** Found while comparing the two formats: a paragraph
  that anchors a text box lost its words after the box, and those before it were joined to
  the box's first line. The anchoring paragraph now waits while the box's are read. The order
  is Docling's own: the box, then the paragraph.
- **WordArt.** Word's definitions of types 136 to 175 are in `vml_presets.txt`. Their paths
  are guides: letters are bent to reach from one to the next, or stand on a single one.
- **`limo`.** Twenty-two types state it. The unit of such a type stays square in a shape that
  is not, so an icon, a rim, a corner or a cube's depth is no longer stretched.
- **Slide placeholders.** What a placeholder's words inherit, from the layout, the master's
  placeholder and the master's text styles, is put on the shape before it is painted. Levels,
  margins and bullets are drawn. A placeholder that only its layout places is drawn too.

Word's PDF of all 40 WordArt types and PowerPoint's picture of the filled placeholders were
the references, and each drawing was looked at beside them. A `.doc` states a WordArt of a
hand-written file about a tenth smaller than its `.docx`, and Word opens it at that size too.

**Before and after**, over 111 files without LibreOffice: thirteen differ, five of them the new
fixtures. No words are lost, and the changed pictures are shapes this change is about.

**Limits.** A filled shape whose words a modern file bends (`a:prstTxWarp`) has them drawn
straight, and a placeholder's numbered lines have no numbers in the picture.

**Checks.** Lint and formatting are clean. The Windows suite gave 1,552 passed, none failed
and 42 ignored, without OCR and without the Docling oracle test. The four crates that read
and draw shapes also pass with the fonts switched off. 164 damaged `.doc` copies ran with no
crash or hang.
