#!/usr/bin/env python3
"""Write `photo_scan.pdf`: the softest photograph as the page of a PDF.

`05_photo.jpg` reaches the reader as an image input. The same pixels inside a
PDF with no text layer reach it through the PDF path, which is where a scan of a
photograph usually comes from (a multi-function printer's "scan to PDF").
Nothing in the corpus holds that page shape, so the two paths' readings have no
page they can be compared on.

The page is the picture's own size in points, and the picture covers it: one
`/DeviceRGB` image, `/FlateDecode`d, lossless, so the recogniser sees the pixels
the JPEG path sees. No font is written and no text operator is used, so the page
has no text layer and `--ocr auto` reads it by recognition.

No timestamp is written, so a regenerated file is byte for byte the committed
one.

Regenerate with:

    ~/.venvs/pdfextractor-docling/bin/python test-data/make_image_only_pdf.py

`photos/05_photo.jpg` must exist first (`make_photo_corpus.py`).
"""

import zlib
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
SOURCE = HERE / "photos" / "05_photo.jpg"
TARGET = HERE / "photo_scan.pdf"

#: The photograph's declared resolution, which is what turns its pixels into
#: points on the page: 1240 x 1754 at 150 dpi is 595.2 x 841.92 points (A4).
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


def main() -> None:
    picture = Image.open(SOURCE).convert("RGB")
    width, height = picture.size
    page_width = width * 72.0 / DPI
    page_height = height * 72.0 / DPI

    pixels = zlib.compress(picture.tobytes(), 9)
    content = f"q {page_width:.2f} 0 0 {page_height:.2f} 0 0 cm /Im0 Do Q\n".encode()

    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        (
            f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {page_width:.2f} "
            f"{page_height:.2f}] /Resources << /XObject << /Im0 4 0 R >> >> "
            f"/Contents 5 0 R >>"
        ).encode(),
        (
            f"<< /Type /XObject /Subtype /Image /Width {width} /Height {height} "
            f"/ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode "
            f"/Length {len(pixels)} >>\nstream\n"
        ).encode()
        + pixels
        + b"\nendstream",
        (
            f"<< /Length {len(content)} >>\nstream\n".encode()
            + content
            + b"endstream"
        ),
    ]

    TARGET.write_bytes(pdf(objects))
    print(f"wrote {TARGET} ({TARGET.stat().st_size} bytes, {page_width:.2f} x {page_height:.2f} pt)")


if __name__ == "__main__":
    main()
