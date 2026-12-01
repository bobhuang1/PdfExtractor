#!/usr/bin/env python3
"""Write `invoice_scan_skewed.pdf`: the skewed scan as the page of a PDF.

`invoice_scan_skewed.png` is what a plain image input hands the OCR pipeline;
this file is the same pixels reaching it through a PDF, which is the other
deskew call site. The page is a 297.6 x 168 point sheet (620 x 350 pixels at
150 dpi) holding one `/DeviceGray` image, `/FlateDecode`d from the PNG's own
grey bytes, drawn over the whole page. Lossless and placed exactly, so the
recogniser sees the pixels the PNG path sees; what is different is where the
boxes are: the page's size and the picture's placement come from the PDF, and
a recognised line is mapped back through the turn in pixel space and then
scaled into that placement. A box mapped, scaled or clipped wrongly lands off
the page here even though the image path would pass.

The fixture is a PDF rather than the PNG because the branch under test is the
PDF one; `make_skewed_scan.py` keeps the PNG and the measurement of the angle.
Read as stored the footer is wrong, as it is through the PNG path, and
`--ocr-deskew` reads all four lines. The PDF is written by this script rather
than by an office library, as `make_scan_codec_pdfs.py` is: the fixture is
about the page holding the scan, not a writer's defaults. No timestamp is
written, so a regenerated file is byte for byte the committed one.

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

#: The scan's declared resolution, which is what makes its page 297.6 x 168
#: points: pixels at 150 dpi, in points.
DPI = 150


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

    # The page is the pixel grid at its declared resolution, and the picture is
    # drawn over all of it: a scan handed over as a PDF page.
    page_width = width * 72.0 / DPI
    page_height = height * 72.0 / DPI
    picture = zlib.compress(grey.tobytes(), 9)
    image = (
        f"<< /Type /XObject /Subtype /Image /Width {width} /Height {height}"
        " /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode"
        f" /Length {len(picture)} >>\nstream\n"
    ).encode() + picture + b"\nendstream"
    content = stream(
        f"q {page_width} 0 0 {page_height} 0 0 cm /Im0 Do Q\n".encode()
    )
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        (
            f"<< /Type /Page /Parent 2 0 R"
            f" /MediaBox [0 0 {page_width} {page_height}]"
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
