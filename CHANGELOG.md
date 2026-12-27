# Changelog

The full notes for a release are in `docs/release-notes-v<version>.md`, and the
release page carries the same body. This file is the short record: what changed
for users, and the numbers the release was measured at.

## Unreleased

### Fixed

- Without LibreOffice, an EMF or WMF picture in a legacy `.doc` is drawn; it was left empty.
- So are its shapes: every autoshape Word offers, freeforms, connectors, groups and WordArt.
  Its floating pictures are found where they are anchored.
- A shape in a `.docx` or `.pptx` has the outline Office gives it, from the standard's own
  definitions. Many were approximations: a star was too thin, a "no" sign was a ring with a
  hairline, and a cube had no faces. An older `.docx` shape is drawn when the document names
  its type without defining it, and is turned and mirrored as Word shows it.
- A `.docx` page with many shapes converts faster: a shape is no longer painted again for
  every later shape in its paragraph.
- A legacy `.doc` paragraph that holds several pictures keeps them all, not only the last.
- The words in a legacy `.doc`'s shapes and text boxes are read. Without LibreOffice they
  were missing from the output.
- The words in a shape are painted in its picture, and WordArt is drawn in the font the file
  names, in `.doc`, `.docx` and `.pptx`. An older shape has the lighter and darker faces Word
  gives it.
- The words in the text boxes of a legacy `.doc`'s headers and footers are read, and the
  pictures there are kept. The body's own shapes are no longer missed when a header has one.
- A `.docx` paragraph with a text box in it keeps its own words. Those after the box were
  lost, and those before it ran into the box's first line.
- WordArt in an older `.docx` or a `.doc` is bent as Word bends it: waves, arches, rings and
  the rest of the 40 types. The icons, rims and corners of older shapes keep their
  proportions in a wide or a tall shape.
- A slide placeholder with a fill is drawn with its words, set as its layout and master say,
  and is drawn even when only the layout says where it is.
- Text in an EMF drawing stands where the drawing aligns it, in every format that carries
  one. Text aligned on its baseline was drawn low and could be cut at the edge, in WMF too.

## 0.3.3

Released 2026-12-26, tag `v0.3.3`. The full notes are
[docs/release-notes-v0.3.3.md](docs/release-notes-v0.3.3.md).

### Security

- An SVG can no longer copy a local picture file into the output, and an LZW stream or
  a PDF font's widths can no longer take all memory. v0.3.0 to v0.3.2 lack these fixes.
- Spans, repeats, counts and references stated by a file are bounded in every format.

### Fixed

- Two legacy Office files of one name in a folder run could be read as each other. Make
  the outputs of such folders again.
- E-mail subjects and bodies, dropped EPUB chapters, a Markdown panic on a very long table
  cell, `.doc` formatting after an emoji, and headings that varied from run to run.

### Changed

- The pages of one PDF are read side by side, and files converted together hold at most
  256 MB of input between them.
- `--ocr-deskew`'s turn reads the page's own pixels from the raw buffer, with the
  slower path kept for the page's edge: the turn fell 285.2 → 233.9 ms and
  391.5 → 261.1 ms in two interleaved pairs, and the turned page's pixels are
  unchanged.
- Two OCR labels at one edge read as two items: every turned fax page now reads
  8 of 8 lines stored and deskewed (the 0.8°, 1.2°, 1.5° and 2.0° pages gained two
  lines each). PDF paragraphs are unchanged.
- The OCR corpus holds a dense page: a three-line paragraph reads as one item,
  and the ratchet holds all nine scanned pages as rows of its own.
- A scanned page with no English OCR data now fails by name instead of passing;
  `PDFE_OCR_SKIP_SCAN=1` leaves the rows out on purpose.

### The numbers

- Suite: **1,603** tests on Linux.
- Deskew pass: decode 15.0 ms, estimate 50.6 ms, turn 233.4 ms, encode 5.3 ms,
  pass 331.5–371.7 ms (nine runs, median, release).
- Turned fax pages: 8/8 lines at every turn, stored and deskewed; the 2.0 degree
  page reads 97.7% stored and 100.0% deskewed.
- Corpus ratchet: **71** rows, 18 tests green. The baseline gained the nine
  scanned pages (all agreeing, one page each) and no other document moved.
- OCR corpus: **99.6% / 98.7%** over 10 pages; a page that is both noisy and
  skewed reads 8 of 8 lines only when both passes run.

## 0.3.2

Released 2026-12-11, tag `v0.3.2`. The full notes are
[docs/release-notes-v0.3.2.md](docs/release-notes-v0.3.2.md).

### Fixed

- `--ocr-deskew` reads a small tilt on a fax page correctly. A 200 dpi page turned 1.0 degree was
  measured as 8.75 degrees and turned past flat, which merged its lines. It now reads 1.0 degree,
  and the page comes back 8/8 lines at 100.0% / 100.0%, as stored and deskewed.
- A page turned 2.0 degrees gains its two lost lines back when deskewed: 6/8 as stored, 8/8 after
  the pass.

### Changed

- `--ocr-deskew`'s estimate scores **34** candidate angles instead of 97: the reading on the
  1654 × 2339 fax page falls **45.6 → 29.5 ms**, and every angle it reads is unchanged.

### The numbers

- Suite: **1,538** tests.
- Deskew estimate: 97 → 34 candidates, 45.6 → 29.5 ms; the whole pass is unchanged within noise,
  because the turn itself is the cost.

## 0.3.1

Released 2026-12-10, tag `v0.3.1`. The full notes are
[docs/release-notes-v0.3.1.md](docs/release-notes-v0.3.1.md).

### Fixed

- A fax page that stores its runs inverted (`/Decode [1 0]`) is read the right
  way up: it used to arrive as white ink on a black sheet, which only Tesseract's
  own inversion hid.
- A `.doc` metafile no longer takes the next picture's blip: each picture item
  takes one blip, and a metafile none.
- `--ocr-lang deu` with no model exits **1** and writes no document, and names
  the file and the install route.

### Changed

- `--ocr-despeckle` removes a drop of one or two pixels that touches ink, which
  the eight-neighbour rule kept: a 200 dpi Group 3 page with 0.15% of its pixels
  flipped reads 6/8 lines stored and **8/8** despeckled (100.0% / 100.0%).
- The gate installs the pinned German model and reads the German scan: 5/5
  lines at 100.0%.

### The numbers

- Suite: **1,531** tests.
- Clean fax: 8/8, 100.0% / 100.0%, stored and despeckled.
- Noisy fax: 6/8, 96.9% / 91.3% stored; 8/8, 100.0% / 100.0% despeckled.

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
