# Changelog

The full notes for a release are in `docs/release-notes-v<version>.md`, and the
release page carries the same body. This file is the short record: what changed
for users, and the numbers the release was measured at.

## 0.3.0

Released 2026-12-10, tag `v0.3.0` at `e3aaad4`. The full notes are
[docs/release-notes-v0.3.0.md](docs/release-notes-v0.3.0.md).

### Added

- **EPUB** books, **e-mail** messages, and **OpenDocument** text, spreadsheets
  and presentations. Each has its own reader and a Docling reference.
- **`--redline`**: an HTML report of two versions of the same PDF or DOCX, with
  pages grouped and the changed words side by side.
- **Encrypted PDFs**: user or owner password, from `PDFE_PDF_PASSWORD` or a file
  named by `--pdf-password-file`.
- **Damaged PDFs** are read from their object declarations: a broken `startxref`,
  a missing xref table or trailer, lying offsets, a truncated tail.

### Changed

- A note is read where its mark stands, not at the end of the document.
- A page's reference list is read as a list of items.
- A display equation is split off the paragraph it was set on.
- A PDF heading is found by its shape, under the outline gate.
- A right-to-left line is put back into reading order.
- The order score uses the boxes the reference itself states.
- A legacy `.doc` heading is found by its style, and its pictures are written as PNG.

### Speed

- OCR is built only when a page needs it: 13 documents 5.84 → 2.38 s.
- One recognition per thread: the gate 2,323 → 664 s.
- A page flush on its left skips the half turn: `scanned.pdf` 57.8 → 37.8 s.
- A bridged `.doc` conversion is kept between runs: 7.59 → 2.95 s.

### The numbers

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

- Rows **3,133**; reading order **1,726** matched pairs with **49 inverted**.
- Headings **227 of 234**.
- The suite: **105 targets, 1,521 passed, 0 failed, 1 ignored**, green at `7769304`.

## 0.2.0

Published 2026-11-03. See the release page.

## 0.1.0

Published 2026-10-14. See the release page.
