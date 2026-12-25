#!/usr/bin/env python3
"""Write `fax_200dpi_g3.pdf`: a fax page as a fax actually stores one.

Every other scan fixture here is a colour or grey page, or a codec page
binarised from a 150 dpi scan of one. A fax is neither: it is **bilevel at
200 dpi** (the standard resolution), and its page is a **Group 3** stream. This
script draws the page at that resolution, thresholds it to one bit per pixel
with no dithering, asks Pillow's Group 3 encoder for the strip a fax writes, and
puts that strip in a PDF as `/CCITTFaxDecode` with `/K 0` and `/EndOfLine true`.

The page is 1654 x 2339 pixels — A4 at 200 dpi — placed on an A4 page
(595.28 x 841.89 points), so a recognised line lands where the fax has it and the
page is the size a reader expects.

`manifests/fax_200dpi_g3.json` holds the lines the page was drawn from, so the
quality test scores the reading against the page's own text rather than a copy
of it kept in the test. A manifest lives in that folder, which `.gitignore` does
not reach, so a fixture's ground truth is tracked without an exception.

The page is clean: a fax line drops pixels, but this fixture is about what the
reader does with the resolution and the encoding, not about a particular line's
noise. `fax_scan.png` is the noisy page the despeckle pass is measured on.

Regenerate with:

    ~/.venvs/pdfextractor-docling/bin/python test-data/make_fax_page.py

The PDF is written by this script, as the codec fixtures are: no timestamp is
written, so a regenerated file is byte for byte the committed one.
"""

import json
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
PDF = HERE / "fax_200dpi_g3.pdf"
LINES = HERE / "manifests" / "fax_200dpi_g3.json"

#: The standard fax resolution, and the A4 grid at it.
DPI = 200
WIDTH, HEIGHT = 1654, 2339
#: The A4 page in points: the grid above at 200 dpi.
PAGE_WIDTH = WIDTH * 72.0 / DPI
PAGE_HEIGHT = HEIGHT * 72.0 / DPI

SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

#: What the page says, top to bottom: `(y, line, font size in pixels, bold)`.
TEXT = [
    (140, "FAX", 56, True),
    (300, "To: City Library", 34, False),
    (360, "From: ACME Supplies", 34, False),
    (420, "Date: 10 December 2026", 34, False),
    (480, "Pages: 1", 34, False),
    (640, "Invoice 12345", 44, True),
    (720, "Total Due 42.50", 34, False),
    (800, "Thank you for your business.", 34, False),
]


def page() -> Image.Image:
    """The page at 200 dpi, one bit per pixel, placed where the fax has it."""
    image = Image.new("L", (WIDTH, HEIGHT), "white")
    draw = ImageDraw.Draw(image)
    for y, line, size, bold in TEXT:
        font = ImageFont.truetype(SANS_BOLD if bold else SANS, size)
        draw.text((140, y), line, font=font, fill="black")
    # The rule a fax cover's header carries. It is drawn, not text, so it is not
    # part of the lines the reading is scored on.
    draw.rectangle([140, 232, 560, 236], fill="black")
    # A document scan is a threshold, not a dither: dithering would scatter dots
    # the encoder has to keep and the reader has to ignore.
    bilevel = image.point(lambda value: 255 if value >= 128 else 0)
    return bilevel.convert("1", dither=Image.Dither.NONE)


def tiff_strip(path: Path) -> bytes:
    """The raw fax strip of a one-strip TIFF, without the TIFF header."""
    with Image.open(path) as tiff:
        offsets = tiff.tag_v2[273]
        counts = tiff.tag_v2[279]
        if len(offsets) != 1 or len(counts) != 1:
            raise SystemExit(f"{path}: expected one TIFF strip, got {len(offsets)}")
        raw = path.read_bytes()
        return raw[offsets[0] : offsets[0] + counts[0]]


def group3(image: Image.Image) -> bytes:
    with tempfile.NamedTemporaryFile(suffix=".tif", delete=False) as handle:
        path = Path(handle.name)
    try:
        # One strip for the whole page: a fax stream is one run of rows, and the
        # PDF carries it as a single `/CCITTFaxDecode` stream. Pillow's default
        # rows per strip would cut the page into several, each with its own end
        # of block.
        image.save(path, compression="group3", dpi=(DPI, DPI), tiffinfo={278: HEIGHT})
        return tiff_strip(path)
    finally:
        path.unlink(missing_ok=True)


def pdf(objects: list[bytes]) -> bytes:
    """Assemble the objects into a file with a classic xref table."""
    out = bytearray(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n")
    offsets = []
    for number, body in enumerate(objects, start=1):
        offsets.append(len(out))
        out += f"{number} 0 obj\n".encode()
        out += body
        out += b"\nendobj\n"
    xref = len(out)
    out += f"xref\n0 {len(objects) + 1}\n".encode()
    out += b"0000000000 65535 f \n"
    for offset in offsets:
        out += f"{offset:010d} 00000 n \n".encode()
    out += (
        f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\n"
        f"startxref\n{xref}\n%%EOF\n"
    ).encode()
    return bytes(out)


def stream(data: bytes) -> bytes:
    return f"<< /Length {len(data)} >>\nstream\n".encode() + data + b"\nendstream"


def fax_image(data: bytes) -> bytes:
    """The page as `/CCITTFaxDecode`: Group 3 one-dimensional, with EOL codes."""
    return (
        f"<< /Type /XObject /Subtype /Image /Width {WIDTH} /Height {HEIGHT}"
        " /ColorSpace /DeviceGray /BitsPerComponent 1"
        " /Filter /CCITTFaxDecode"
        f" /DecodeParms << /K 0 /Columns {WIDTH} /Rows {HEIGHT}"
        " /EndOfLine true /EndOfBlock true >>"
        # Pillow writes the run lengths with one as the paper, so the stream's
        # zero samples are paper; PDF reads a zero sample as black unless the
        # file says otherwise, and this is the entry that says so.
        " /Decode [1 0]"
        f" /Length {len(data)} >>\nstream\n"
    ).encode() + data + b"\nendstream"


def main() -> None:
    strip = group3(page())
    body = stream(
        f"q {PAGE_WIDTH:.2f} 0 0 {PAGE_HEIGHT:.2f} 0 0 cm /Im0 Do Q\n".encode()
    )
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        (
            f"<< /Type /Page /Parent 2 0 R"
            f" /MediaBox [0 0 {PAGE_WIDTH:.2f} {PAGE_HEIGHT:.2f}]"
            " /Resources << /XObject << /Im0 5 0 R >> >>"
            " /Contents 4 0 R >>"
        ).encode(),
        body,
        fax_image(strip),
    ]
    PDF.write_bytes(pdf(objects))
    LINES.write_text(
        json.dumps(
            {
                "file": PDF.name,
                "dpi": DPI,
                "encoding": "CCITTFaxDecode Group 3 one-dimensional (/K 0)",
                "lines": [line for _, line, _, _ in TEXT],
            },
            indent=2,
        )
        + "\n"
    )
    print(
        f"wrote {PDF} ({PDF.stat().st_size} bytes; "
        f"{WIDTH}x{HEIGHT} px; G3 strip {len(strip)})"
    )
    print(f"wrote {LINES}")


if __name__ == "__main__":
    main()
