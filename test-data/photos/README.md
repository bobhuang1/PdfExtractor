# Photographed pages — the OCR quality corpus

A clean scan proves the pipeline can read a page that was already a picture of
text. These files are photographed pages: turned a few degrees, lit unevenly,
and — on two of them — soft and small enough that recognition is not perfect.
Four are stored the wrong way round: two say how to turn them back in an EXIF
tag (orientation 6 and orientation 8), and two have no tag at all — one is
sideways and one is upside down, and those two can only be found by reading the
pixels. They exist so that OCR quality has a number, and a floor under it, that
a change has to move.

Two pages answer questions a plain photograph cannot. `09_prose.png` is a **dense**
page — a paragraph that wraps over three lines at ordinary leading, and a column
of amounts — so itemisation has a page where a split would be visible; the
paragraph reads as one item, and the same paragraph on a 1.3 leading splits, so
it guards the rule's edge. `12_heading.png` is the page **page mode is for**: a heading standing apart from
its body by a gap wider than the body's own leading, so the page is two blocks.
The heading is read as its own item, and its six items are pinned.

`11_flat_300dpi.png` is the `01_flat.png` page drawn at
**300 dpi** — twice the pixels, the same points — because every other drawn page
is 150 dpi and the layout reads box heights and gaps in points.

`three_page_scan.pdf` is the one document **longer than a page**: three sheets
of one scan, the header `NORTHWIND TRADERS` and a `Page N of 3` footer repeated
on each, body lines that differ, and a different angle per sheet — 0°, 2.5° and
7°. It reads twelve items, four a page, and `prov.page_no` places them on the
three pages. Only the 7° sheet is turned, and it is turned without a flag (C299).

`15_paragraph.png` is the **six-line paragraph at 1.2 leading**: the page the
paragraph defect is measured on. The reader cuts it before its last line and
reads two items where the page sets one paragraph, while all six lines are read.
It is pinned as it reads (two items) and its six lines are its ground truth, so a
change that makes it worse fails here and a change that fixes it asks first
(C305).

`16_paragraph_13.png` is **the same six lines at 1.3 leading**: the other side of
the paragraph defect, where the reader cuts the paragraph apart instead of
leaving it whole. The page reads four items today — the cut after the second line
and after the fourth — while all six lines are read. It is pinned as it reads
(four items), with the same six lines as its ground truth (C309).

`17_paragraph_pair.png` is **two paragraphs at 1.2 leading**, set apart by a
gap of 0.6 em. The dense page proves one paragraph stays whole; this page asks
whether a second paragraph is found as a second item. It reads three items today
— the cut before the first paragraph's last line, then the second paragraph — and
all six lines are read, so the characters still score 100% (C310).

`18_skew65.png` is the clean page turned **6.5°**, just past the 6° above which
the automatic pass turns a page. It reads its six lines whole (C310).

`19_exif8.jpg` is the invoice stored a quarter turn **clockwise** with EXIF
orientation 8, the other quarter turn from `06_rotated.jpg`'s orientation 6. The
tag is honoured: the page comes back portrait and reads six items (C310).

`20_small_print.png` is the library page at **8.2 points** — 17 px on the 150 dpi
page, the size a form's terms are set in — and nothing else in the corpus is
under 24 px. It reads six items (C310).

`21_indent_bold.png` is a paragraph whose **first line is indented** and whose
**second line is bold**: the start of the paragraph is marked twice. It reads
four items — the heading and the three lines (C310).

`photo_scan.pdf` is the softest photograph as an **image-only PDF**: one
picture, no text layer, the shape a scan-to-PDF makes. It reads six items
through the PDF path, which no image input takes (C310).

`14_title.png` is the page **page mode reads and the single-block mode does
not**: a 70 px title, `RIVER PORT`, set 10 px above a three-line paragraph. Page
mode reads four items with the title first; `--psm 6` reads three and loses the
title. The page is the gain C278 made the default for, now held by a row (C303).

`13_skew6.png` is the page turned **6°**. The corpus had 4° as its most turned
photograph and 10° as its least turned page mode cannot read, and nothing
between, so the automatic turn's threshold rested on the gap. The 6° page reads
its six lines whole either way, so the turn is taken from 6° without a measured
cost, just under the 6.5° where leaving it as stored first loses text (C295).

`10_columns.png` is a **two-column** page. It is not in the quality corpus — its
nine lines are pinned by their own test rather than a floor — and it reads as
nine whole lines since C290: the page is cut at the band between its columns
before recognition, because the recogniser returns one line per row with both
columns already joined.

| File | Page | Condition |
|---|---|---|
| `01_flat.png` | ACME invoice | square to the frame, even light, sharp |
| `02_skew.png` | City Library hours | 2.5° clockwise, even light, sharp |
| `03_backlit.png` | Harbour Logistics memo | 4° counter-clockwise, diagonal fall-off |
| `04_shadow.png` | ACME invoice | 3°, vignette and corner shadow, slight blur |
| `05_photo.jpg` | City Library hours | 4°, fall-off and shadow, softer, JPEG 72 |
| `06_rotated.jpg` | ACME invoice | held sideways: pixels stored 90° counter-clockwise, EXIF orientation 6 |
| `07_sideways.jpg` | ACME invoice | pixels stored 90° counter-clockwise, **no EXIF tag**: the orientation has to be found from the page |
| `08_upside_down.png` | City Library hours | pixels stored upside down, **no EXIF tag**: the half turn has to be found from the page |
| `09_prose.png` | ACME consulting memo | a wrapped paragraph at ordinary leading, and a column of amounts |
| `11_flat_300dpi.png` | ACME invoice | the `01_flat` page at 300 dpi: twice the pixels, the same points |
| `12_heading.png` | River port notice | a heading standing apart from its body: two blocks, six items |
| `13_skew6.png` | City library notice | the clean page turned 6°: six lines, whole with or without the turn |
| `14_title.png` | River port notice | a large title close above its paragraph: page mode reads four items, block mode loses the title |
| `15_paragraph.png` | Harbour office notice | a six-line paragraph at 1.2 leading: read as two items, the cut before the last line |
| `16_paragraph_13.png` | Harbour office notice | the same six lines at 1.3 leading: read as four items, the cuts after lines two and four |
| `17_paragraph_pair.png` | Harbour office notice | two paragraphs at 1.2 leading: three items, the cut before the first paragraph's last line |
| `18_skew65.png` | City library notice | the clean page turned 6.5°: six lines, turned by the automatic pass |
| `19_exif8.jpg` | ACME invoice | pixels stored a quarter turn clockwise, EXIF orientation 8: read upright |
| `20_small_print.png` | City library hours | body text at 8.2 points: six lines |
| `21_indent_bold.png` | Harbour office notice | an indented first line and a bold line: four items |
| `photo_scan.pdf` | City library hours | the `05_photo` pixels as an image-only PDF: six lines through the PDF path |
| `three_page_scan.pdf` | Northwind orders, three sheets | the only multi-page scan: header and footer repeated, a different angle per page |
| `10_columns.png` | Harbour Logistics notice | two columns of four lines under a heading |

The photographs are A4 pages at 150 dpi, so the page size the reader reports is
the same for each. `06_rotated.jpg`, `07_sideways.jpg` and `19_exif8.jpg` are
stored as a 1754 × 1240 landscape grid, the way a phone held on its side writes
it; the two `06` and `19` files carry an EXIF tag (orientation 6 and orientation
8) that says which way to turn them back, while `07_sideways.jpg` has no tag and
its pixels are all the file says. `08_upside_down.png` keeps the portrait grid
and turns the text round instead. The page and the text of all four are measured
upright.

`corpus.json` is the ground truth: generated with the images, one entry per page
with the exact lines it was drawn from and the condition it was photographed
under. The images and the reference cannot drift apart because one script writes
both.

Everything is written by [`make_photo_corpus.py`](../make_photo_corpus.py):

```bash
~/.venvs/pdfextractor-docling/bin/python test-data/make_photo_corpus.py
```

Regeneration is deterministic — the lighting masks are computed and Pillow's
rotation and blur are — so identical bytes come back until the script changes.

## The report

`crates/cli/tests/ocr_quality_test.rs` converts every page through the real
binary with `--ocr auto`, compares the recognised text with `corpus.json`, and
prints the scores:

```bash
cargo test -p pdfextractor-cli --test ocr_quality_test -- --nocapture
```

A reading taken by hand — `./target/release/pdfextractor-cli` on one page — must
come from a binary built after the last source change. An older build has given
three wrong readings (C284, C294, C295), so take it first and let it refuse:

```bash
cargo build --release -p pdfextractor-cli
scripts/check-binary-fresh.sh
```

The check exits 1 when the binary is older than the newest source file, and
names the file.

* **characters** — one minus the character edit distance over the reference's
  length: the share of the page's characters the reading holds, where an
  insertion, deletion or substitution is one error;
* **words** — the same over whitespace-split tokens, after both sides are
  lower-cased and whitespace is collapsed. A lost space merges two tokens, which
  costs two word edits (one token disappears, another absorbs it).

The aggregate is weighted by the reference's length rather than averaged, so a
short page cannot outvote a long one.

Measured with the corpus as committed:

```text
01_flat.png        100.0%   100.0%
02_skew.png        100.0%   100.0%
03_backlit.png     100.0%   100.0%
04_shadow.png      100.0%   100.0%
05_photo.jpg       100.0%   100.0%
06_rotated.jpg     100.0%   100.0%
07_sideways.jpg    100.0%   100.0%
08_upside_down.png 100.0%   100.0%
09_prose.png       100.0%   100.0%
fax_200dpi_g3_skewed_2.pdf 100.0%   100.0%
../invoice_scan.png 100.0%   100.0%
11_flat_300dpi.png 100.0%   100.0%
12_heading.png     100.0%   100.0%
13_skew6.png       100.0%   100.0%
three_page_scan.pdf 100.0%  100.0%
14_title.png       100.0%   100.0%
15_paragraph.png   100.0%   100.0%
16_paragraph_13.png 100.0%   100.0%
aggregate          100.0%   100.0%   (eighteen pages)
```

The test's floors sit a margin below those numbers (98/98 on the clean pages,
92/82 on the hardest one, 96/92 over the corpus). `a_sideways_camera_scan_is_read_upright`,
`a_sideways_scan_with_no_exif_tag_is_read_upright` and
`an_upside_down_scan_with_no_exif_tag_is_read_upright` hold the three turned
pages to a stronger reading still: each page is A4 portrait (595.2 × 841.92 pt) and every
line of it comes back upright and inside the page — which is only true if
recognition saw upright pixels measured on the upright grid. The untagged pair
is also checked to carry no `Exif` marker, so the test cannot pass because of a
tag the fixture happened to grow. A change that costs the clean pages a couple of
characters, or the hard page several points, fails and prints what was read
beside what the page says. The floors are in the test rather than here so that
the accepted numbers and the thing holding the build to them are in one place.
