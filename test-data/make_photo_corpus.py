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
]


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
        drawn = {
            "prose": prose_page,
            "columns": columns_page,
            "headed": headed_page,
        }.get(source, lambda size: page(lines, size))(body)
        picture = photograph(
            drawn,
            angle=angle,
            lighting=lighting,
            blur=blur,
        )
        if storage in ("exif6", "sideways"):
            picture = store_sideways(picture)
        elif storage == "upside-down":
            picture = store_upside_down(picture)
        elif storage != "upright":
            raise ValueError(f"{name}: unknown storage {storage!r}")
        orientation = 6 if storage == "exif6" else (None if storage != "upright" else 1)
        path = OUT / name
        if encoding == "JPEG":
            options = {
                "format": "JPEG",
                "quality": 72 if storage == "upright" else 90,
                "dpi": (DPI, DPI),
            }
            if orientation == 6:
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
                + (" · stored sideways · no EXIF tag" if storage == "sideways" else "")
                + (" · stored upside down · no EXIF tag" if storage == "upside-down" else ""),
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
