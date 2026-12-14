#!/usr/bin/env python3
"""Write the photographed-document corpus, with its ground truth.

A scan of a page is clean; a photograph of one is not. The page is turned a few
degrees (the camera was not square to the paper), the light falls unevenly
across it (a window on one side, a shadow in a corner), the hand is not quite
steady, and the encoder adds JPEG artifacts. Those are the conditions an OCR
reading has to survive, and they are what this corpus is for.

Each file is one page of a synthetic document rendered at 150 dpi on
1240 x 1754 pixels (A4), then transformed:

* `01_flat.png` — the control: square to the frame, even light, sharp;
* `02_skew.png` — 2.5° clockwise, even light, sharp;
* `03_backlit.png` — 4° counter-clockwise, a diagonal fall-off from bright to
  dim, as if the lamp were behind the page on one side;
* `04_shadow.png` — 3°, a vignette and a heavier corner shadow, slightly out of
  focus (a little camera shake), smaller body text;
* `05_photo.jpg` — 4°, fall-off and vignette, a little softer still, smaller
  body text, JPEG at quality 72;
* `06_rotated.jpg` — the invoice square to the frame and evenly lit, but the
  camera was held sideways: the pixels are stored 90° counter-clockwise and
  EXIF orientation 6 says to turn them 90° clockwise to read the page;
* `07_sideways.jpg` — the invoice stored 90° counter-clockwise with **no EXIF
  tag at all**, as a scanner or an editor that strips metadata leaves it. The
  pixels are the only statement of orientation, so the page has to be read to
  find which way up it is;
* `08_upside_down.png` — the library hours stored upside down, again with no
  tag: the other way a page arrives the wrong way round.
* `09_prose.png` — the dense page: a paragraph that wraps over three lines at
  ordinary leading, and a column of amounts set apart from it. It is the one
  page where a paragraph's itemisation can be seen, and a split would raise
  its count; the same paragraph on a 1.3 leading splits, so it guards the
  label rule's edge.
* `10_columns.png` — a heading over two columns of four lines. It is written
  beside the corpus but not into its manifest: its reading splices the lines
  the columns share a baseline with, which a floor would record as quality.
* `fax_200dpi_g3_skewed_2.pdf` — not a photograph: a scanned 200 dpi Group 3
  fax turned 2.0 degrees, read with `--ocr always --ocr-deskew`. Its stored
  reading is 6 of 8 lines and its deskewed one is 8 of 8, so the corpus
  aggregate and its floor cover the deskew pass as well as the photographs. Its
  ground truth is the fixture's own manifest in `test-data/manifests/`, and the
  entry states its path, its flags and its kind, because a PDF is not an image.

The frame is cropped to the page rather than expanded to the desk around it:
the desk would add large, dim triangles that the reader is right to pick words
out of, and the corpus is about reading the page, not the table it lies on. The
turn is still visible in the text: every line is tilted.

The last two pages are deliberately at the edge of what the pipeline reads
well. They are where a change to OCR, layout or the image path would show up
as a lower score rather than as a missing word in a clean page.

The text of every page is written to `photos/corpus.json` beside the images:
the recognised text is scored against exactly those lines by
`crates/cli/tests/ocr_quality_test.rs`. Ground truth lives with the images so
the two cannot drift apart.

Everything is deterministic — the lighting masks are computed rather than
sampled, and Pillow's own rotation and blur are — so regenerating the corpus is
a no-op and a diff in the images is a real change to it.

    ~/.venvs/pdfextractor-docling/bin/python test-data/make_photo_corpus.py

Pillow is used only to write the fixtures; the reader and OCR engine under test
never see this script.
"""

import json
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

HERE = Path(__file__).resolve().parent
OUT = HERE / "photos"
DPI = 150
PAGE = (1240, 1754)  # A4 at 150 dpi

SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

# The pages. A heading and a handful of body lines each: enough words to give
# the accuracy a denominator, few enough to see in one look.
DOCUMENTS = {
    "invoice": [
        "ACME SUPPLIES",
        "Invoice 12345",
        "Date: 18 October 2026",
        "Bill to: Northwind Traders",
        "Total Due 42.50",
        "Thank you for your business.",
    ],
    "library": [
        "CITY LIBRARY",
        "Opening hours",
        "Monday to Friday 9:00 to 18:00",
        "Saturday 10:00 to 16:00",
        "Closed on public holidays",
        "Please return books on time.",
    ],
    "logistics": [
        "HARBOUR LOGISTICS",
        "Memo to all staff",
        "The warehouse closes at 17:30 today.",
        "Safety briefing in room 12 at 14:00.",
        "Wear your badge in the yard.",
        "Sign in at the gate before entry.",
    ],
    # The dense page: a paragraph that wraps over three lines at ordinary
    # leading, and a column of amounts set apart from it. The other pages are
    # one short line per item, so none of them can say whether the OCR label
    # rule leaves a scanned paragraph whole.
    "prose": [
        "Consulting services for the warehouse audit in",
        "October: twelve days on site at the Leeds depot,",
        "including travel, storage and the final report.",
        "Subtotal 1320.00",
        "Travel 45.50",
        "Total due 1365.50",
    ],
    # The two-column page: the shape C17a's column model is for, read by OCR
    # here for the first time.
    # The 620 x 350 scan the image parser's fixture is: four printed lines, no
    # date and no bill-to, which is why it is not the `invoice` page above.
    "scan": [
        "ACME SUPPLIES",
        "Invoice 12345",
        "Total Due 42.50",
        "Thank you for your business.",
    ],
    # A six-line paragraph at 1.2 leading (C305). The reader cuts it before its
    # last line and reads two items where the page sets one paragraph. The page is
    # here to hold that reading: the six lines are its ground truth, so the
    # characters still score 100%, and its pin says two items, which a change that
    # makes the reading worse cannot pass silently.
    "wrapped": [
        "The harbour office keeps the dredging record in",
        "two ledgers, one for the berths and one for the",
        "yard, and every entry is signed by the officer",
        "on duty when the vessel came in. A missing",
        "signature is held over to the next watch and",
        "reported to the port authority in the morning.",
    ],
    # A large title set close above its paragraph (C303). Page mode reads the
    # title as its own item and puts it first; the single-block mode loses it and
    # reads the paragraph alone, which is the gain page mode was made the default
    # for (C265, C278).
    "title": [
        "RIVER PORT",
        "Berth 4 is closed for dredging until December.",
        "Vessels may use berths 6 and 7 without a booking.",
        "Waste oil must be left at the north compound.",
    ],
    # A heading that stands apart from its body: the gap under it is wider than
    # the body's leading, so the page is two blocks and not one. It is the page
    # page mode is for (C265, C291).
    "headed": [
        "RIVER PORT AUTHORITY",
        "Berth 4 is closed for dredging until 20 December.",
        "Vessels may use berths 6 and 7 without a booking.",
        "Waste oil must be left at the north compound.",
        "Contact the harbour office for a gate key.",
        "All movements are logged at the weighbridge.",
    ],
    # Two paragraphs on ordinary leading, set apart by a wider gap (C310). The
    # dense page proves one paragraph stays whole; this page asks whether a
    # second paragraph is found as a second item and not joined to the first.
    "pair": [
        "The dredging record is kept in two ledgers, one for the berths and",
        "one for the yard. Every entry is signed by the officer on duty when",
        "the vessel came in.",
        "A missing signature is held over to the next watch and reported to",
        "the port authority in the morning. The office keeps a copy of the",
        "record for one year.",
    ],
    # Small print (C310): 17 px on a 150 dpi page, a little over 8 points, the
    # size a form's terms are set in. Every other page is 24 px or more.
    "small": [
        "CITY LIBRARY",
        "Opening hours",
        "Monday to Friday 9:00 to 18:00",
        "Saturday 10:00 to 16:00",
        "Closed on public holidays",
        "Please return books on time.",
    ],
    # An indented first line and a bold line (C310): the shape of a paragraph
    # whose start is marked twice, by the indent and by the weight.
    "indent": [
        "HARBOUR OFFICE NOTICE",
        "The dredging record is kept in two ledgers, one for the berths and",
        "one for the yard. Every entry is signed by the officer on duty when",
        "the vessel came in.",
    ],
    # A ruled table (C312): grid lines drawn round the text. No other page has a
    # rule on it, so no page says what the reader does with one. The lines are
    # the page's printed lines, one per row, which is what the reader is scored
    # against; the cells are drawn from `RULED_ROWS` below.
    "ruled": [
        "DEPOT STOCK REPORT",
        "Item Count Location",
        "Cable reel 12 West bay",
        "Rope coil 8 East bay",
        "Pallet 24 North yard",
    ],
    "columns": [
        "HARBOUR LOGISTICS",
        "The north gate opens at six and closes at",
        "ten. Drivers sign in at the gatehouse and",
        "collect a badge before entering the yard.",
        "A safety briefing runs every Monday in",
        "room twelve, and attendance is recorded.",
        "Loads over twenty tonnes use the west",
        "entrance, where the weighbridge stands.",
        "Report damage to the duty manager.",
    ],
}

# The dense page's own drawing: the paragraph's lines at ordinary leading, the
# amounts in a column set apart from it.
PROSE_LINES = DOCUMENTS["prose"]
PROSE_PARAGRAPH = slice(0, 3)


def page(lines: list[str], body: int = 30) -> Image.Image:
    """A page of text: the first line a heading, the rest body text."""
    image = Image.new("RGB", PAGE, "white")
    draw = ImageDraw.Draw(image)
    y = 170
    for index, text in enumerate(lines):
        heading = index == 0
        font = ImageFont.truetype(SANS_BOLD if heading else SANS, 46 if heading else body)
        draw.text((120, y), text, font=font, fill=(25, 25, 25))
        y += 100 if heading else int(body * 2.2)
    return image


def prose_page(body: int = 26) -> Image.Image:
    """A page with a wrapped paragraph and a column of amounts.

    The paragraph is set on ordinary leading, 1.2 times the body: its lines
    stand 0.3 em apart as box gaps, inside the 0.4 em the label rule cuts at,
    so the rule must leave the paragraph whole. The amounts stand on a wider
    leading, which is where the rule is meant to fire.
    """
    image = Image.new("RGB", PAGE, "white")
    draw = ImageDraw.Draw(image)
    font = ImageFont.truetype(SANS, body)
    y = 170
    for text in PROSE_LINES[PROSE_PARAGRAPH]:
        draw.text((120, y), text, font=font, fill=(25, 25, 25))
        y += int(body * 1.2)
    y = 470
    for text in PROSE_LINES[PROSE_PARAGRAPH.stop :]:
        width = draw.textlength(text, font=font)
        draw.text((1120 - width, y), text, font=font, fill=(25, 25, 25))
        y += int(body * 1.9)
    return image


def wrapped_page(body: int = 26, leading: float = 1.2) -> Image.Image:
    """A six-line paragraph at 1.2 leading, the page the paragraph defect needs.

    At 1.2 leading the reader cuts one line off the paragraph (C276, C305); at
    1.3 it reads every line as an item of its own. The page holds the 1.2 case,
    and `16_paragraph_13.png` draws the same lines at 1.3 for the other side.
    """
    image = Image.new("RGB", PAGE, "white")
    draw = ImageDraw.Draw(image)
    font = ImageFont.truetype(SANS, body)
    y = 170
    for text in DOCUMENTS["wrapped"]:
        draw.text((120, y), text, font=font, fill=(25, 25, 25))
        y += int(body * leading)
    return image


def title_page(body: int = 26) -> Image.Image:
    """A large title close above a three-line paragraph.

    The title is 70 px on a 150 dpi page, half again the body's size, and the
    paragraph starts 10 px under it. Page mode finds the title as a block of its
    own; the single-block mode reads past it.
    """
    image = Image.new("RGB", PAGE, "white")
    draw = ImageDraw.Draw(image)
    title = ImageFont.truetype(SANS_BOLD, 70)
    font = ImageFont.truetype(SANS, body)
    draw.text((120, 170), DOCUMENTS["title"][0], font=title, fill=(25, 25, 25))
    y = 170 + int(70 * 1.2) + 10
    for text in DOCUMENTS["title"][1:]:
        draw.text((120, y), text, font=font, fill=(25, 25, 25))
        y += int(body * 1.5)
    return image


def pair_page(body: int = 26) -> Image.Image:
    """Two three-line paragraphs at 1.2 leading, a wider gap between them.

    Each paragraph is set as the dense page's is, so each must stay whole; the
    1.8 em gap between them is where a reader is meant to cut.
    """
    image = Image.new("RGB", PAGE, "white")
    draw = ImageDraw.Draw(image)
    font = ImageFont.truetype(SANS, body)
    y = 170
    for paragraph in (DOCUMENTS["pair"][:3], DOCUMENTS["pair"][3:]):
        for text in paragraph:
            draw.text((120, y), text, font=font, fill=(25, 25, 25))
            y += int(body * 1.2)
        y += int(body * 0.6)
    return image


def small_page(body: int = 17) -> Image.Image:
    """The library page at 8.2 points: small print on ordinary leading."""
    image = Image.new("RGB", PAGE, "white")
    draw = ImageDraw.Draw(image)
    y = 170
    for index, text in enumerate(DOCUMENTS["small"]):
        heading = index == 0
        font = ImageFont.truetype(SANS_BOLD if heading else SANS, 28 if heading else body)
        draw.text((120, y), text, font=font, fill=(25, 25, 25))
        y += 46 if heading else int(body * 1.4)
    return image


def indent_page(body: int = 26) -> Image.Image:
    """A paragraph whose first line is indented and whose second is bold."""
    image = Image.new("RGB", PAGE, "white")
    draw = ImageDraw.Draw(image)
    heading = ImageFont.truetype(SANS_BOLD, 44)
    draw.text((120, 170), DOCUMENTS["indent"][0], font=heading, fill=(25, 25, 25))
    regular = ImageFont.truetype(SANS, body)
    bold = ImageFont.truetype(SANS_BOLD, body)
    y = 320
    for index, text in enumerate(DOCUMENTS["indent"][1:]):
        font = bold if index == 1 else regular
        x = 120 + (body * 2 if index == 0 else 0)
        draw.text((x, y), text, font=font, fill=(25, 25, 25))
        y += int(body * 1.2)
    return image


# The ruled table's cells, in reading order: a header row and three rows.
RULED_ROWS = [
    ("Item", "Count", "Location"),
    ("Cable reel", "12", "West bay"),
    ("Rope coil", "8", "East bay"),
    ("Pallet", "24", "North yard"),
]


def ruled_page(body: int = 26) -> Image.Image:
    """A heading over a ruled table: three columns, a header row and three rows.

    The rules are 3 px of 60 grey, and every cell's text sits inside them with a
    cell's padding. Nothing else in the corpus has a rule on the page, so this is
    the page that says what the reader does with one (C312).
    """
    image = Image.new("RGB", PAGE, "white")
    draw = ImageDraw.Draw(image)
    heading = ImageFont.truetype(SANS_BOLD, 46)
    draw.text((120, 170), DOCUMENTS["ruled"][0], font=heading, fill=(25, 25, 25))
    left, right = 120, 1120
    columns = [left, 560, 860, right]
    rows = [300, 396, 492, 588, 684]
    rule = (60, 60, 60)
    for y in rows:
        draw.line([(left, y), (right, y)], fill=rule, width=3)
    for x in columns:
        draw.line([(x, rows[0]), (x, rows[-1])], fill=rule, width=3)
    for row, cells in enumerate(RULED_ROWS):
        font = ImageFont.truetype(SANS_BOLD if row == 0 else SANS, body)
        for column, text in enumerate(cells):
            draw.text(
                (columns[column] + 22, rows[row] + 22), text, font=font, fill=(25, 25, 25)
            )
    return image


def columns_page(body: int = 24) -> Image.Image:
    """A heading over two columns of four lines each."""
    image = Image.new("RGB", PAGE, "white")
    draw = ImageDraw.Draw(image)
    heading = ImageFont.truetype(SANS_BOLD, 44)
    font = ImageFont.truetype(SANS, body)
    draw.text((120, 170), DOCUMENTS["columns"][0], font=heading, fill=(25, 25, 25))
    left, right = DOCUMENTS["columns"][1:5], DOCUMENTS["columns"][5:]
    for column, x in ((left, 120), (right, 660)):
        y = 290
        for text in column:
            draw.text((x, y), text, font=font, fill=(25, 25, 25))
            y += int(body * 1.5)
    return image


def page_300(lines: list[str]) -> Image.Image:
    """The same page drawn at 300 dpi: twice the pixels, the same points.

    A rule that reads box heights and gaps in points has to read this page as
    it reads its 150 dpi twin; the pixels are doubled and nothing else is.
    """
    image = Image.new("RGB", (PAGE[0] * 2, PAGE[1] * 2), "white")
    draw = ImageDraw.Draw(image)
    y = 340
    for index, text in enumerate(lines):
        heading = index == 0
        font = ImageFont.truetype(SANS_BOLD if heading else SANS, 92 if heading else 60)
        draw.text((240, y), text, font=font, fill=(25, 25, 25))
        y += 200 if heading else int(60 * 2.2)
    return image


def headed_page(body: int = 28) -> Image.Image:
    """A page whose heading stands apart from its body.

    The heading is followed by a gap wider than the body's own leading, so the
    page is two blocks. One-block recognition joins the heading and the first
    body line; page mode finds them apart.

    """
    image = Image.new("RGB", PAGE, "white")
    draw = ImageDraw.Draw(image)
    heading = ImageFont.truetype(SANS_BOLD, 46)
    draw.text((120, 170), DOCUMENTS["headed"][0], font=heading, fill=(25, 25, 25))
    font = ImageFont.truetype(SANS, body)
    y = 170 + 46 + 130
    for text in DOCUMENTS["headed"][1:]:
        draw.text((120, y), text, font=font, fill=(25, 25, 25))
        y += int(body * 2.2)
    return image


def lighting_mask(size: tuple[int, int], kind: str) -> Image.Image:
    """A grey mask to multiply the page by: 255 is fully lit, lower is dim.

    The mask is computed on a small grid and enlarged smoothly, which is both
    fast and free of the banding a 1-pixel-per-row gradient can show.
    """
    width, height = size
    grid = 96
    mask = Image.new("L", (grid, grid))
    pixels = mask.load()
    for gy in range(grid):
        for gx in range(grid):
            x = gx / (grid - 1)
            y = gy / (grid - 1)
            # Distance from the middle, normalised so the corners are 1.0.
            edge = min(1.0, ((x - 0.5) ** 2 + (y - 0.5) ** 2) ** 0.5 / 0.7071)
            if kind == "even":
                value = 255
            elif kind == "gradient":
                # Bright at the top-left, dimming towards the bottom-right.
                value = 255 - 55 * (0.65 * x + 0.35 * y)
            elif kind == "shadow":
                # A vignette, plus a heavier fall-off in the bottom-right corner,
                # as if the camera were shading the page with its own body.
                corner = max(0.0, (x + y) / 2 - 0.55) / 0.45
                value = 255 - 30 * edge - 45 * corner
            elif kind == "gradient-shadow":
                corner = max(0.0, (x + y) / 2 - 0.6) / 0.4
                value = 255 - 45 * (0.65 * x + 0.35 * y) - 25 * edge - 25 * corner
            else:
                raise ValueError(f"unknown lighting {kind!r}")
            # Keep the darkest corner readable: a photograph of a page is
            # unevenly lit, not a silhouette, and speckles in a black corner
            # are noise the reader is meant to recognise, not invent around.
            pixels[gx, gy] = int(max(150, min(255, value)))
    return mask.resize(size, Image.Resampling.BICUBIC)


def photograph(
    image: Image.Image,
    *,
    angle: float,
    lighting: str,
    blur: float = 0.0,
) -> Image.Image:
    """Turn a page into a photograph: rotate, light it, soften it."""
    turned = image.rotate(
        angle,
        resample=Image.Resampling.BICUBIC,
        expand=False,
        fillcolor=(252, 252, 250),
    )
    mask = lighting_mask(turned.size, lighting)
    turned = ImageChops.multiply(turned, Image.merge("RGB", (mask, mask, mask)))
    if blur > 0.0:
        turned = turned.filter(ImageFilter.GaussianBlur(blur))
    return turned


# (file, page, body size, skew, lighting, blur, encoding, storage)
#
# `storage` is how the page arrives: upright; turned with an EXIF orientation 6
# tag that says to turn it back; turned with no tag at all; or upside down with
# no tag. The last two are found from the pixels alone.
CASES = [
    ("01_flat.png", "invoice", 30, 0.0, "even", 0.0, "PNG", "upright"),
    ("02_skew.png", "library", 30, 2.5, "even", 0.0, "PNG", "upright"),
    ("03_backlit.png", "logistics", 30, -4.0, "gradient", 0.0, "PNG", "upright"),
    ("04_shadow.png", "invoice", 26, 3.0, "shadow", 0.8, "PNG", "upright"),
    ("05_photo.jpg", "library", 28, 4.0, "gradient-shadow", 0.9, "JPEG", "upright"),
    ("06_rotated.jpg", "invoice", 30, 0.0, "even", 0.0, "JPEG", "exif6"),
    ("07_sideways.jpg", "invoice", 30, 0.0, "even", 0.0, "JPEG", "sideways"),
    ("08_upside_down.png", "library", 30, 0.0, "even", 0.0, "PNG", "upside-down"),
    ("09_prose.png", "prose", 26, 0.0, "even", 0.0, "PNG", "upright"),
    ("12_heading.png", "headed", 28, 0.0, "even", 0.0, "PNG", "upright"),
    # The angle between the corpus's 4° page and its 10° one (C295): turning
    # costs nothing here and the reading is whole both ways, so the automatic
    # turn's threshold is set from what this page shows, not from the gap.
    ("13_skew6.png", "library", 30, 6.0, "even", 0.0, "PNG", "upright"),
    # The title page (C303): page mode reads the title and block mode does not.
    ("14_title.png", "title", 26, 0.0, "even", 0.0, "PNG", "upright"),
    # The six-line paragraph (C305): the page the paragraph defect is measured on.
    ("15_paragraph.png", "wrapped", 26, 0.0, "even", 0.0, "PNG", "upright"),
    # The same six lines at 1.3 leading (C309): the other side of the paragraph
    # defect, where every line is read as an item of its own.
    ("16_paragraph_13.png", "wrapped", 26, 0.0, "even", 0.0, "PNG", "upright"),
    # Two paragraphs at 1.2 leading (C310): the gap between them is the one the
    # reader is meant to cut at, and the lines inside each must stay whole.
    ("17_paragraph_pair.png", "pair", 26, 0.0, "even", 0.0, "PNG", "upright"),
    # The 6.5° page (C310): just past the 6° where leaving a page as stored first
    # loses text. It is the angle the automatic turn is set from.
    ("18_skew65.png", "library", 30, 6.5, "even", 0.0, "PNG", "upright"),
    # Small print at 8.2 points (C310): the size a form's terms are set in.
    ("20_small_print.png", "small", 17, 0.0, "even", 0.0, "PNG", "upright"),
    # An indented first line and a bold line (C310).
    (            "21_indent_bold.png", "indent", 26, 0.0, "even", 0.0, "PNG", "upright"),
    # The other quarter turn the camera can be held at (C310): the pixels are
    # stored a quarter turn clockwise, and EXIF orientation 8 says to turn them
    # back counter-clockwise. Orientation 6 had a page; this one did not.
    ("19_exif8.jpg", "invoice", 30, 0.0, "even", 0.0, "JPEG", "exif8"),
    # The ruled table (C312): grid lines round the text, the corpus's one page
    # that says what the reader does with a rule.
    ("22_ruled_table.png", "ruled", 26, 0.0, "even", 0.0, "PNG", "upright"),
    # The perspective page (C313): the camera is above the sheet, not square to
    # it, so the page is a trapezoid. A turn about the centre cannot undo it.
    ("23_perspective.png", "library", 30, 0.0, "even", 0.0, "PNG", "upright"),
]

# The pages the camera also saw off square: one keystone warp, in pixels of
# inset at the page's bottom edge. Kept out of `CASES` because every other case
# is a turn about the centre, and this is the other kind of projection.
WARP = {
    "23_perspective.png": 110,
}


def keystone(picture: Image.Image, inset: int = 110) -> Image.Image:
    """The page as a camera above and in front of it sees it: a trapezoid.

    The camera is not square to the sheet, so the near edge is wider than the
    far one: the page's bottom edge is sampled from a narrower run of the page
    than its top edge, and the text shrinks towards it. Every line stays
    straight, but no two are parallel and the type at one edge is smaller than
    at the other, so a turn about the centre cannot undo the warp. That is the
    case the corpus holds (C313).
    """
    width, height = picture.size
    # The source quadrilateral: the top row takes the page's whole width, the
    # bottom row a band `inset` in from each side. QUAD maps the output's
    # corners to these four in the order upper-left, lower-left, lower-right,
    # upper-right.
    quad = (
        0,
        0,
        inset,
        height,
        width - inset,
        height,
        width,
        0,
    )
    return picture.transform(
        (width, height),
        Image.Transform.QUAD,
        quad,
        resample=Image.Resampling.BICUBIC,
        fillcolor=(252, 252, 250),
    )


def store_sideways(picture: Image.Image) -> Image.Image:
    """Lay the pixels down the way a camera with EXIF orientation 6 does.

    Orientation 6 is the common one: the phone was turned a quarter turn
    clockwise, so the page is stored a quarter turn counter-clockwise, and a
    viewer that honours the tag turns it back.
    """
    return picture.rotate(
        90,
        resample=Image.Resampling.BICUBIC,
        expand=True,
        fillcolor=(252, 252, 250),
    )


def store_clockwise(picture: Image.Image) -> Image.Image:
    """Lay the pixels down a quarter turn clockwise, for EXIF orientation 8.

    Orientation 8 says the viewer turns the picture a quarter turn
    counter-clockwise to read it, so the file itself holds it the other way.
    """
    return picture.rotate(
        -90,
        resample=Image.Resampling.BICUBIC,
        expand=True,
        fillcolor=(252, 252, 250),
    )


def store_upside_down(picture: Image.Image) -> Image.Image:
    """Lay the page down a half turn round, as an upside-down capture does."""
    return picture.rotate(
        180,
        resample=Image.Resampling.BICUBIC,
        expand=True,
        fillcolor=(252, 252, 250),
    )


def main() -> None:
    OUT.mkdir(exist_ok=True)
    documents = []
    for name, source, body, angle, lighting, blur, encoding, storage in CASES:
        lines = DOCUMENTS[source]
        # A drawer per source, and one named for a page that draws its source's
        # lines a second way: `16_paragraph_13` is the paragraph at 1.3 leading.
        drawers = {
            "prose": prose_page,
            "columns": columns_page,
            "headed": headed_page,
            "title": title_page,
            "wrapped": wrapped_page,
            "16_paragraph_13.png": lambda size: wrapped_page(size, leading=1.3),
            "pair": pair_page,
            "small": small_page,
            "indent": indent_page,
            "ruled": ruled_page,
        }
        drawer = drawers.get(name) or drawers.get(source, lambda size: page(lines, size))
        drawn = drawer(body)
        picture = photograph(
            drawn,
            angle=angle,
            lighting=lighting,
            blur=blur,
        )
        if name in WARP:
            picture = keystone(picture, WARP[name])
        if storage in ("exif6", "sideways"):
            picture = store_sideways(picture)
        elif storage == "exif8":
            picture = store_clockwise(picture)
        elif storage == "upside-down":
            picture = store_upside_down(picture)
        elif storage != "upright":
            raise ValueError(f"{name}: unknown storage {storage!r}")
        orientation = {
            "exif6": 6,
            "exif8": 8,
            "upright": 1,
        }.get(storage)
        path = OUT / name
        if encoding == "JPEG":
            options = {
                "format": "JPEG",
                "quality": 72 if storage == "upright" else 90,
                "dpi": (DPI, DPI),
            }
            if orientation in (6, 8):
                exif = Image.Exif()
                exif[0x0112] = orientation
                options["exif"] = exif
            picture.save(path, **options)
        else:
            picture.save(path, format="PNG", dpi=(DPI, DPI))
        documents.append(
            {
                "file": name,
                "source": source,
                "condition": f"{angle:+g}° · {lighting}"
                + (f" · blur {blur:g}" if blur else "")
                + (" · JPEG 72" if encoding == "JPEG" and storage == "upright" else "")
                + (" · stored sideways · EXIF 6" if storage == "exif6" else "")
                + (" · stored sideways · EXIF 8" if storage == "exif8" else "")
                + (" · stored sideways · no EXIF tag" if storage == "sideways" else "")
                + (" · stored upside down · no EXIF tag" if storage == "upside-down" else "")
                + (" · perspective" if name in WARP else ""),
                "skew_degrees": angle,
                "lighting": lighting,
                "exif_orientation": orientation,
                "lines": lines,
            }
        )
        print(f"wrote {path} ({picture.width}x{picture.height})")

    # The corpus's one scanned page. Its lines are the fixture's own manifest, so
    # the score and the page cannot drift apart; the entry says where the document
    # lives, the flags it is read with and the kind of document it is, which is
    # what the test would otherwise have to special-case.
    fax_manifest = HERE / "manifests" / "fax_200dpi_g3_skewed_2.json"
    if not fax_manifest.is_file():
        raise SystemExit(
            f"{fax_manifest} is missing: run make_skewed_fax_page.py first"
        )
    fax = json.loads(fax_manifest.read_text(encoding="utf-8"))
    documents.append(
        {
            "file": fax["file"],
            "source": "fax",
            "condition": f"+{fax['skew_degrees']:g}° · 200 dpi Group 3 fax · --ocr-deskew",
            "skew_degrees": fax["skew_degrees"],
            "path": f"test-data/{fax['file']}",
            "args": ["--ocr", "always", "--ocr-deskew"],
            "mimetype": "application/pdf",
            "lines": fax["lines"],
        }
    )

    # The photograph as a PDF page with no text layer (C310): the same pixels
    # reaching the reader through the PDF path, which is how a scan-to-PDF
    # arrives from a multi-function printer.
    photo_pdf = HERE / "photo_scan.pdf"
    if not photo_pdf.is_file():
        raise SystemExit(f"{photo_pdf} is missing: run make_image_only_pdf.py first")
    documents.append(
        {
            "file": photo_pdf.name,
            "source": "photo",
            "condition": "+4\u00b0 \u00b7 gradient-shadow \u00b7 blur 0.9 \u00b7 JPEG 72 \u00b7 image-only PDF",
            "skew_degrees": 4.0,
            "path": f"test-data/{photo_pdf.name}",
            "args": ["--ocr", "always"],
            "mimetype": "application/pdf",
            "lines": DOCUMENTS["library"],
        }
    )

    # The one document longer than a page (C299): three sheets of one scan, the
    # same header and footer on each, body lines that differ, and a different
    # angle per sheet (0°, 2.5°, 7°), so page splitting and a turn decided per
    # page have a page to be measured on.
    three = HERE / "three_page_scan.pdf"
    if not three.is_file():
        raise SystemExit(f"{three} is missing: run make_three_page_scan.py first")
    documents.append(
        {
            "file": three.name,
            "source": "three-page scan",
            "condition": "3 pages · 0°, 2.5°, 7° · header and footer on each",
            "skew_degrees": 7.0,
            "path": f"test-data/{three.name}",
            "pages": 3,
            "mimetype": "application/pdf",
            "lines": [
                "NORTHWIND TRADERS",
                "Order 4471 leaves the depot on Monday.",
                "Two pallets travel by road.",
                "Page 1 of 3",
                "NORTHWIND TRADERS",
                "Order 4472 waits for the Friday van.",
                "One pallet stays in store.",
                "Page 2 of 3",
                "NORTHWIND TRADERS",
                "Order 4473 is short of one crate.",
                "The supplier ships it direct.",
                "Page 3 of 3",
            ],
        }
    )

    # The 300 dpi twin of the control page. Every other drawn page is 150 dpi,
    # and the layout reads box heights and gaps in points, so a rule that is
    # right at one rate and wrong at another has no page that says so (C286).
    four_hundred = page_300(DOCUMENTS["invoice"])
    four_hundred.save(OUT / "11_flat_300dpi.png", format="PNG", dpi=(300, 300))
    documents.append(
        {
            "file": "11_flat_300dpi.png",
            "source": "invoice",
            "condition": "0° · even · 300 dpi",
            "dpi": 300,
            "skew_degrees": 0.0,
            "lighting": "even",
            "lines": DOCUMENTS["invoice"],
        }
    )
    print(f"wrote {OUT / '11_flat_300dpi.png'} ({four_hundred.width}x{four_hundred.height})")

    # The two-column page is written but is not a quality page: its reading
    # splices the four lines a column shares a baseline with the other column's
    # (the column model, C17a), so a floor over it would record a defect as
    # quality. Its own test in `ocr_quality_test.rs` holds the reading instead,
    # and it is not a manifest entry.
    columns = photograph(columns_page(24), angle=0.0, lighting="even")
    columns.save(OUT / "10_columns.png", format="PNG", dpi=(DPI, DPI))
    print(f"wrote {OUT / '10_columns.png'}")

    # The page the corpus already had a Docling reference for. `invoice_scan.png` is
    # a plain image in `test-data/`, so the report skipped it as an image it never
    # read; it is a row now, with its own reference, and its count of four is the
    # page's four printed lines (C283).
    documents.append(
        {
            "file": "../invoice_scan.png",
            "source": "invoice",
            "condition": "150 dpi scan \u00b7 even",
            "lines": DOCUMENTS["scan"],
        }
    )

    manifest = OUT / "corpus.json"
    manifest.write_text(
        json.dumps(
            {
                "note": "Generated by test-data/make_photo_corpus.py; "
                "`lines` are the page's ground truth.",
                "dpi": DPI,
                "documents": documents,
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    print(f"wrote {manifest}")


if __name__ == "__main__":
    main()
