#!/usr/bin/env python3
"""Write `three_page_scan.pdf`: a three-page scan of one document.

Nothing in the corpus is longer than one page, so three things it never
measures have no page: the split into pages, a header and footer repeated on
every page, and a different angle on each page. This file is all three: the
same header and footer on three sheets, body text that differs, and the sheets
turned 0°, 2.5° and 7° — the last above the automatic turn's six degrees, the
middle under it.

The pages are drawn at 150 dpi, turned with the same helper the photo corpus
uses, and written as one PDF page each, the picture covering the page. No
timestamp is written, so a regenerated file is byte for byte the committed one.

Regenerate with:

    python3 test-data/make_three_page_scan.py
"""

import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from PIL import Image, ImageDraw, ImageFont  # noqa: E402

from make_photo_corpus import photograph  # noqa: E402

HERE = Path(__file__).resolve().parent
TARGET = HERE / "three_page_scan.pdf"

DPI = 150
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

#: The header and footer every page repeats, and each page's own two lines.
HEADER = "NORTHWIND TRADERS"
BODY = [
    ["Order 4471 leaves the depot on Monday.", "Two pallets travel by road."],
    ["Order 4472 waits for the Friday van.", "One pallet stays in store."],
    ["Order 4473 is short of one crate.", "The supplier ships it direct."],
]

#: The angle each page was scanned at, in degrees.
ANGLES = [0.0, 2.5, 7.0]


def page(number: int, body: list[str]) -> Image.Image:
    image = Image.new("RGB", (1240, 1754), (252, 252, 250))
    draw = ImageDraw.Draw(image)
    header = ImageFont.truetype(SANS_BOLD, 34)
    line = ImageFont.truetype(SANS, 28)
    footer = ImageFont.truetype(SANS, 24)
    draw.text((120, 170), HEADER, font=header, fill=(25, 25, 25))
    y = 320
    for text in body:
        draw.text((120, y), text, font=line, fill=(25, 25, 25))
        y += 62
    draw.text((120, 1560), f"Page {number} of 3", font=footer, fill=(25, 25, 25))
    return image


def stream(data: bytes) -> bytes:
    return f"<< /Length {len(data)} >>\nstream\n".encode() + data + b"\nendstream"


def main() -> None:
    grey_pages = []
    for index, body in enumerate(BODY, start=1):
        drawn = page(index, body)
        picture = photograph(drawn, angle=ANGLES[index - 1], lighting="even")
        grey_pages.append(picture.convert("L"))

    width, height = grey_pages[0].size
    page_width = width * 72.0 / DPI
    page_height = height * 72.0 / DPI

    # Object 1 is the catalogue, 2 the page tree; each sheet takes a page
    # object, a content stream and one image, three objects at a time.
    objects: list[bytes] = [b"<< /Type /Catalog /Pages 2 0 R >>"]
    kids = " ".join(f"{3 + index * 3} 0 R" for index in range(len(grey_pages)))
    objects.append(f"<< /Type /Pages /Kids [{kids}] /Count {len(grey_pages)} >>".encode())
    for index, grey in enumerate(grey_pages):
        page_object = 3 + index * 3
        content_object = page_object + 1
        image_object = page_object + 2
        picture = zlib.compress(grey.tobytes(), 9)
        image = (
            f"<< /Type /XObject /Subtype /Image /Width {width} /Height {height}"
            " /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode"
            f" /Length {len(picture)} >>\nstream\n"
        ).encode() + picture + b"\nendstream"
        content = stream(
            f"q {page_width} 0 0 {page_height} 0 0 cm /Im0 Do Q\n".encode()
        )
        objects.append(
            (
                f"<< /Type /Page /Parent 2 0 R"
                f" /MediaBox [0 0 {page_width} {page_height}]"
                f" /Resources << /XObject << /Im0 {image_object} 0 R >> >>"
                f" /Contents {content_object} 0 R >>"
            ).encode()
        )
        objects.append(content)
        objects.append(image)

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
    TARGET.write_bytes(bytes(out))
    print(f"wrote {TARGET} ({TARGET.stat().st_size} bytes, {len(grey_pages)} pages)")


if __name__ == "__main__":
    main()
