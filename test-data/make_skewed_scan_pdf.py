#!/usr/bin/env python3
"""Write `invoice_scan_skewed.pdf`: the skewed scan as the page of a PDF.

`invoice_scan_skewed.png` is what a plain image input hands the OCR pipeline;
this file is the same pixels reaching it through a PDF, which is the other
deskew call site. The scan's 620 x 350 pixels, at its 150 dpi, are a 297.6 x
168 point picture; the page is deliberately larger, a 330 x 190 point sheet,
and the picture is inset to 12 points from its left edge and 5 from its bottom
(leaving 20.4 at the right and 17 at the top). It is one `/DeviceGray` image, `/FlateDecode`d from the PNG's own grey
bytes: lossless, so the recogniser sees the pixels the PNG path sees.

The inset is the point of the fixture. A recognised line is mapped back
through the turn in the picture's pixel space and then scaled into the
picture's placement on the page, and with the picture covering the whole page
that placement is the page rect, so passing the page where the placement
belongs would be a numeric no-op. Inset, the two differ: a page-space scale
is 1.109 times the placement's, and every box would also lose the 16 and 11
point offsets. Read as stored the footer is wrong, as it is through the PNG
path, and `--ocr-deskew` reads all four lines.

The picture covers 0.797 of the sheet, over the half the pipeline asks of a
picture before it treats one as the page and asks Tesseract which way up it
is, so this page still takes that reading (it answers `AsStored`), as a
scanned page does. The picture is not shrunk to get under that half: the sweep
in `progress.md` (2026-12-01) shows the text loses lines as the page shrinks.

The fixture is a PDF rather than the PNG because the branch under test is the
PDF one; `make_skewed_scan.py` keeps the PNG and the measurement of the angle.
The PDF is written by this script rather than by an office library, as
`make_scan_codec_pdfs.py` is: the fixture is about the page holding the scan,
not a writer's defaults. No timestamp is written, so a regenerated file is
byte for byte the committed one.

Regenerate with:

    ~/.venvs/pdfextractor-docling/bin/python test-data/make_skewed_scan_pdf.py

`invoice_scan_skewed.png` must exist first (`make_skewed_scan.py`); this file
does not regenerate it, since the PNG is a committed fixture of its own.
"""

import zlib
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
SOURCE = HERE / "invoice_scan_skewed.png"
TARGET = HERE / "invoice_scan_skewed.pdf"

#: The scan's declared resolution, which is what makes its picture 297.6 x 168
#: points: pixels at 150 dpi, in points.
DPI = 150

#: The sheet, in points. Larger than the picture on purpose, so the picture's
#: placement is not the page rect and a scale taken from the wrong one shows.
PAGE_WIDTH = 330.0
PAGE_HEIGHT = 190.0

#: Where the picture's lower-left corner sits on the sheet, in points. All four
#: margins differ — 12 points at the left and 20.4 at the right, 5 at the bottom
#: and 17 at the top — so a placement read as the page rect moves the boxes by
#: 12 and 5 points before its scale is even counted, and a mirrored one by 8.4.
INSET_X = 12.0
INSET_Y = 5.0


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


def main() -> None:
    with Image.open(SOURCE) as source:
        grey = source.convert("L")
    width, height = grey.size

    # The picture is the pixel grid at its declared resolution, inset on a
    # larger sheet: a scan sitting on the page it was scanned onto.
    picture_width = width * 72.0 / DPI
    picture_height = height * 72.0 / DPI
    picture = zlib.compress(grey.tobytes(), 9)
    image = (
        f"<< /Type /XObject /Subtype /Image /Width {width} /Height {height}"
        " /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode"
        f" /Length {len(picture)} >>\nstream\n"
    ).encode() + picture + b"\nendstream"
    content = stream(
        f"q {picture_width} 0 0 {picture_height} {INSET_X} {INSET_Y} cm /Im0 Do Q\n".encode()
    )
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        (
            f"<< /Type /Page /Parent 2 0 R"
            f" /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}]"
            " /Resources << /XObject << /Im0 5 0 R >> >>"
            " /Contents 4 0 R >>"
        ).encode(),
        content,
        image,
    ]
    TARGET.write_bytes(pdf(objects))
    print(f"wrote {TARGET} ({TARGET.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
