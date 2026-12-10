# Release notes — v0.3.0

*Draft, 2026-12-10. Written from `progress.md` and `plan.md` at `7769304`. The branch is
pushed; nothing here is tagged or published.*

## The version

The last published release is **v0.2.0**, on 2026-11-03, built from `ae4f14d`. It stays as it
is: eight assets, its own notes, no changes.

`main` is more than **400 commits** ahead of that release, and the version is now **0.3.0**.
`Cargo.toml`, `Cargo.lock` and `crates/ui/tauri.conf.json` all say so. The release workflow
compares the tag with those files and with the `VERSION` inside every archive. It refuses a tag
that disagrees, so the tag must be **v0.3.0**.

These notes describe the v0.3.0 tree, `cd3f5aa` plus the notes and workflow commits after it,
compared with the published v0.2.0. Rebuild the release binary before the tag, so `--version` and the archive's
`VERSION` file both say `pdfextractor-cli 0.3.0`.

<!-- release-body:start -->

## What changed for users

### New formats

Five formats that the published v0.2.0 refused now have their own readers:

| Format | What is read |
|---|---|
| **EPUB** (`.epub`) | The package's spine is the reading order. Chapters are read by the HTML reader. Pictures are taken from inside the package. |
| **E-mail** (`.eml`) | Headers are unfolded and RFC 2047 words decoded. `multipart/alternative` gives one body. Picture parts are written beside the JSON. The subject is the title. |
| **OpenDocument text** (`.odt`) | Paragraphs, headings, lists, hyperlinks, tables with real spans, pictures and footnotes. |
| **OpenDocument spreadsheets** (`.ods`) | A sheet is a page of cells. Merged cells keep their spans. Boolean and date cells read as a reader sees them. Pictures, charts and cell comments are read too. |
| **OpenDocument presentations** (`.odp`) | A slide is a page. Text, tables, pictures, notes, comments, charts and transitions are read. |

Every one of these has a Docling reference in `test-data/golden/docling/`. The ODT fixture
holds **text agreement 1.000** and the ODS booleans fixture the same, so the ratchet covers
them.

### Encrypted and damaged PDFs

- An **encrypted** PDF is decrypted with the standard security handler: RC4 40–128 bit,
  AES-128 and AES-256, revisions 2–6. The password comes from `PDFE_PDF_PASSWORD` or a file
  named by `--pdf-password-file`. `--pdf-password` is refused, because `ps` shows it.
- A wrong or missing password is refused by name, and nothing is written.
- A **damaged** file is read from its object declarations: a `startxref` that points nowhere,
  no xref table or trailer, offsets that lie, or a truncated tail. The newest `/Root` wins
  when a file holds more than one.

### Redline mode (`--redline`)

`--input new.docx --redline old.docx` converts both versions and writes one self-contained
HTML report. Rows are grouped by the page each side published, so a moved row says
`Page 3 → 5`. Changed words show side by side in `<del>` and `<ins>`. PDF rows also carry
before/after SVG placement previews. Only two versions of the same family are accepted:
a PDF against a DOCX is refused before conversion.

### A better reading of notes, lists and equations

These are measured changes to the document tree that users see in the JSON and the exports:

- **A note is read where its mark stands**, not at the end of the document. `calibre_demo`'s
  order rose **87.6% → 90.5%**.
- **A page's reference list is read as a list.** A run of entries at one edge becomes
  `list_item`. That row went from **117 to 184** rows and from **70 to 136** agreed items
  of the reference's 301.
- **A display equation is split off** the paragraph it was set on. The `formula` row holds
  **101** items, **86** of them agreed, of the reference's 132.
- **A PDF heading is found by its shape** — a line whose every glyph is bold and set at or
  above the body size — under the gate that a document with an outline keeps its headings.
  The corpus holds **227 of 234** headings.
- **A right-to-left line is put back into reading order**: its pieces are joined, the line is
  reversed at glyph level, and its Latin and digit runs are turned back around.

### Legacy `.doc` files without LibreOffice

Three defects of the built-in `.doc` reader are fixed, so a machine without LibreOffice reads a
legacy document as CI does:

- **A heading is found by the style its paragraph names.** `FloatingPictures.doc` now reads its
  `Heading 1`, `Heading 2` and `Heading 3`.
- **A picture with no stated size gets 72 dpi**, the value Docling gives these documents, so no
  picture is written without a resolution.
- **A picture is written as PNG**, the media type every reference uses; 22 of the 29 picture items
  in the four corpus `.doc` files carry one. The rest are metafiles and drawn shapes, which state
  no pixels.

### Speed

Measured on this machine, each against a byte-identical output:

| Change | Result |
|---|---|
| The OCR engine is built only when a page needs it | 13 one-document runs **5.84 → 2.38 s** |
| One recognition per test thread | the gate **2,323 → 664 s** |
| A page flush on its left skips the half turn | `scanned.pdf` **57.8 → 37.8 s**, `invoice_scan` **20.7 → 11.8 s**, 166 outputs byte-identical |
| The conversion crates are optimized in the debug build | about **49 s** off the gate |
| A bridged `.doc` conversion is kept between runs | four `.doc` in one run **7.59 → 2.95 s**, output byte-identical |

The `.doc` cache lives under the user's own cache directory (`$PDFE_CACHE_DIR`, else
`~/.cache/pdfextractor/bridge` on Linux). An empty path turns it off. An entry goes after
**30 days unused** or at **512 MiB**. A cold run pays nothing for the feature.

### Compare mode

The comparison panel now shows per-label precision and recall, a block-order score, and the
reference's items that no row answers. The order score uses the boxes the reference itself
stated. That correction alone moved `tracemonkey` from **85.2% to 98.6%**.

## The numbers

The corpus numbers are from the accepted baseline, and the `.doc` work does not move them: those
documents are not held by the ratchet. The gate at `7769304` ran the corpus ratchet and passed, so
these numbers stand for the tree the tag names.

Against Docling's 62 committed conversions of 61 documents:

| Row | Agreed | Of the reference's | Share |
|---|---:|---:|---:|
| `text` | 2,155 | 2,919 | 73.8% |
| `list_item` | 136 | 301 | 45.2% |
| `formula` | 86 | 132 | 65.2% |
| `table` | 58 | 77 | 75.3% |
| `section_header` | 187 | 220 | 85.0% |
| `caption` | 30 | 56 | 53.6% |
| `page_footer` | 60 | 70 | 85.7% |

- **Rows:** 3,133 — 857 same, 86 notation only, 723 differ, 341 contained, 556 only ours,
  485 only the reference's, 85 placed.
- **Reading order:** 1,726 matched pairs, **49 inverted**.
- **Placed rows:** 85 rows for 424 items over 8 pages.
- **Headings:** 227 of 234.
- **`calibre_demo`:** 115 rows, 86 same, order 90.50%.
- **`tracemonkey`:** order 98.6% of 183 matched blocks.

Read the list-item share with care. Most of the gap is a naming difference, not a missing
item: the reference calls a bibliography entry a `list_item`, and in some places it types
a marker we keep in the words. The plan records each such case with its measurement.

The suite holds **1,522** tests on Linux. The local gate at `7769304` passed **105
targets, 1,521 passed, 0 failed, 1 ignored**. The ignored test is a cost bench. The corpus ratchet passed
**16 of 16**, so every document is at or better than the accepted baseline.

The release artifacts measured on this host at `e3dac77`, before the bump: the release binary is **35.7 MB**
and states `pdfextractor-cli 0.2.0`. The Linux `tar.gz` is **14,108,097 bytes** and carries the binary,
`README.md`, `tessdata/eng.traineddata` and `VERSION`. Extracted outside the tree with no
`TESSDATA_PREFIX`, it reads `ACME SUPPLIES` and `Invoice 12345` from the invoice photo in
**16.37 s**, and it converts `tracemonkey.pdf` to Markdown in **0.22 s** (641 lines).

## What each package needs

- **Windows (`.zip`, `.msi`)**: nothing else — the command line and the
  window carry Tesseract and its English data.
- **Linux command line (`.tar.gz`)**: `libtesseract5`
  (`sudo apt install libtesseract5` on Debian/Ubuntu); the OCR data is
  in the archive.
- **Linux window (`.deb`, `.AppImage`)**: the deb declares its own
  dependencies; for the AppImage, `libtesseract5` on the host.
- **macOS (`.tar.gz`, `.dmg`)**: `brew install tesseract` — the binaries
  link Homebrew's Tesseract.

None of the binaries are code-signed, so Gatekeeper and SmartScreen
will ask you to confirm the first launch.

## What did not change

Seven measured rounds (C102–C226) found no reading or comparison rule that raises one held
number without lowering another. Each candidate was built, measured over the whole corpus,
and then reverted byte-identical when a document read worse. The last priced item was
measured three times and refused. The remaining gap to the reference is item granularity
and the reference's own conventions, not a boundary this reading can draw. The record for
each refusal is in `progress.md`.

<!-- release-body:end -->

## What is still blocked

- **The version and the tag.** Resolved: the version is 0.3.0 and the tag must be v0.3.0.
  The owner tags and publishes.
- **The Windows suite (W1, W1c).** Needs a Windows host. The run is
  `cargo test --workspace --locked --no-default-features`, because OCR needs libraries a
  plain Windows host has not got.
- **The Windows release build (W2).** Needs `vcpkg` and the MSVC linker. The Linux half of
  this check passed: the archive's own `tessdata` is the data Tesseract loads.
- **The macOS legs (M0–M6).** No Mac here. The release workflow builds and publishes on
  macOS but runs no tests at all. No workflow runs a macOS suite.
- **Code signing.** The identities are not in this repository. The binaries stay unsigned,
  so Gatekeeper and SmartScreen will ask on the first launch.
- **Remote CI.** No workflow was run and no Actions minutes were spent for this draft. Every
  check above ran on this machine.
