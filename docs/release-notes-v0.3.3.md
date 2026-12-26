# Release notes — v0.3.3

*Prepared 2026-12-11 for `v0.3.3` and completed 2026-12-25 with the security and
reliability work. This is a patch release: no new format, no new flag.*

<!-- release-body:start -->

## The version

The last release is **v0.3.2**, published on 2026-12-11. `Cargo.toml`,
`Cargo.lock` and `crates/ui/tauri.conf.json` now say **0.3.3**, and the release
workflow compares the tag with those files and with the `VERSION` inside every
archive. It refuses a tag that disagrees, so the tag must be **v0.3.3**.

## What changed for users

### Security: upgrade if you convert files you did not make

v0.3.0, v0.3.1 and v0.3.2 do not have these fixes.

- An SVG drawing could name a picture file on your computer and have it copied
  into the output.
- A small PDF could take all of a machine's memory, through an LZW stream or
  through a font's list of character widths (a 7 KB file held 821 MB).
- Tables, repeats, spans, counts and cell references in a file are no longer
  taken at their word. Of 62 small hostile files over every format, 28 crashed,
  hung or ran out of memory before; one, a table of a million cells, is slow now.

### Convert these again: old Office files that share a name

Converting a folder that held two legacy files of one name, such as
`2024/report.doc` and `2025/report.doc`, or `report.doc` beside `report.wps`,
could give one the other's text, and the cache kept it. That is fixed and the old
cache entries are ignored. **Outputs made from such folders should be made again.**

### Wrong or missing content

- E-mail: a subject that opens with an accent or an emoji, boundaries that share a
  prefix, and an HTML footer that replaced the message.
- EPUB: a chapter could be dropped without an error.
- Markdown: a table cell past 65,535 characters stopped the conversion.
- Legacy `.doc`: an emoji shifted the formatting of everything after it.
- `.doc`, DOCX and PDF headings no longer vary from run to run when two font sizes
  are equally common.
- `--no-bridge` is honoured for a folder of two or more legacy files.
- The window refuses a token budget such as `1e` instead of using the default.

### Faster on large documents

The pages of one PDF are read side by side: a 400-page file fell from **1.64 s to
0.44 s**, and an HTML table of 20,000 rows from **3.49 s to 0.69 s**. Files
converted together hold at most 256 MB of input between them.

### The deskew turn is faster

The turn reads the page's own pixels directly, with the slower path left to the
page's edge. On the 1654 × 2339 fax page the turn fell **285.2 → 233.9 ms** and
**391.5 → 261.1 ms** in two interleaved comparisons. The turned page's pixels
are unchanged: the same page hashes to the same value both ways.

### Two OCR labels read as two items

A scanned page's `Date:` and `Pages:` lines stand close together, and the reader
joined them into one item. They now read as two. Every turned fax page reads
**8 of 8 lines**, stored and deskewed: the 0.8, 1.2, 1.5 and 2.0 degree pages
gained two lines each. This rule reads OCR text only, so a PDF's paragraphs are
unchanged.

### A scanned page is read as a page

The reader used Tesseract's API starting mode, one block, so a scanned heading
set apart from its body was folded into the line below it. The reader now asks
for page mode (3) unless `--psm` names another mode. Measured over the OCR
corpus and the ratchet's rows: nine of the ten pages read exactly as before, and
the softest one stopped reading two junk glyphs and a stray colon (8 items → 6),
with its reference and baseline entry regenerated on purpose. The ratchet held
71 of 72 rows, with no document worse.

### The scan corpus measures itemisation, and the ratchet holds every scan

The OCR corpus gained a dense page: a three-line paragraph read as **one item**,
not one per line. The paragraph rule now reads a scan's wrapped paragraph whole
at 1.2 and 1.3 leading, so the corpus's paragraph pages guard that rule from
both sides (C311). The ratchet now holds the corpus's scanned
pages as rows of their own — the drawn pages, the plain `invoice_scan.png`, the
fax and the three-sheet scan — for **87 document rows**, each at agreement 1.0.
Among them is the page only page mode reads (C303): a large title set close
above its paragraph, read as four items with the title first, where the
single-block mode reads three and loses the title. The paragraph pages hold the
reading the rule now takes: the six-line paragraph at 1.2 leading and the same
six lines at 1.3 leading each read as **one item** (C305, C309, C311). Six more
rows hold the shapes a scan arrives in: two paragraphs at 1.2 leading (two items),
a page turned 6.5°, a page stored with EXIF orientation 8, 8.2-point print, an
indented first line under a bold one, and the softest photograph as an
image-only PDF (C310). One more is a **ruled table**: a heading over three
columns and three rows, the grid drawn round every cell. It reads five items
with the rules read as nothing, not as characters (C312). The last is
photographed **in perspective**: the camera above the sheet, so the page is a
trapezoid and its type shrinks down the page. A turn about the centre cannot
undo that, and the page reads its six lines whole (C313).

## The numbers

- Suite: **1,603** tests on Linux; the same suite runs at the tag.
- Turn: 285.2 → **233.9 ms** and 391.5 → **261.1 ms** (interleaved pairs).
- Whole deskew pass: decode 15.0 ms, estimate 50.6 ms, turn 233.4 ms, encode
  5.3 ms, pass 331.5–371.7 ms (nine runs, median, release build).
- Turned fax pages: **8/8** lines at every turn, stored and deskewed (the 2.0
  degree page 97.7% stored, 100.0% deskewed; 1.2 and 1.5 degrees 96.9% and 97.7%
  stored, 100.0% both deskewed).
- Turns of 0.8, 1.2 and 1.5 degrees are pinned at 8 lines of 8 both ways, with the
  pass reading each turn within half a degree of the page's own.
- The scanned page stays in the OCR corpus at 100.0% / 100.0%, and the corpus
  aggregate is **100.0% / 100.0% over 26 pages**.
- A page turned **6° or more is straightened without a flag**: the corpus's 4°
  page reads worse turned, and its 6.5° page loses text until it is turned, so
  the turn is taken where it first costs nothing. The 7° sheet of the three-sheet
  scan is turned without a flag, and its 0° and 2.5° sheets are not.
- A page that is both noisy and skewed reads **8 of 8 lines at 100.0%** only
  when both passes run: each pass alone loses lines (97.7% stored, 100.0%
  despeckled, 97.7% deskewed). Its noise was raised from 0.15% to 0.30% because
  page mode reads the lighter page whole, which left the fixture proving nothing.
- The ratchet holds **87** document rows: 74 as before, plus the thirteen added
  since, all agreeing — 87 of 87 compared, none skipped. The baseline gained
  thirteen entries and no other document's numbers moved. 18 tests green.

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

None of the binaries are code-signed, so Gatekeeper and SmartScreen will ask
for confirmation at the first launch.

## What is not in this release

- A scanned page in **three or more columns** is read across the gutters: the
  cut finds one band down the middle, so a page of three columns is still joined
  where it crosses the others.

- The seven `.doc` pictures that are metafiles or drawn shapes: without LibreOffice
  the reader does not draw them, so they are still empty.
- The Windows desktop leg and code signing: they need a Windows host and signing
  identities.
- Model-based layout: it needs a model dependency, which the plan keeps out.
- Non-English OCR data in the archives: every package still carries English
  only (eng 4.1 MB, deu 1.5 MB, fra 1.1 MB; no package's test reads them from an
  archive). `--ocr-lang deu` on a machine without that model exits 1 and names
  the install routes.

<!-- release-body:end -->
