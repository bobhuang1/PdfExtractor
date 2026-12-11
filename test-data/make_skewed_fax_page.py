#!/usr/bin/env python3
"""Write the fax page turned slightly on the platen, at five turns.

A fax is a sheet laid on the glass by hand, so its lines are seldom level. C245
turned `fax_200dpi_g3.pdf` by 0.8, 1.0 and 1.5 degrees and found that the stored
reading survives the smaller turns while `--ocr-deskew` lost the page at every
one: the estimator read a 1.0 degree turn as **8.75 degrees** and turned the
page past flat until its lines merged. C247 fixed the estimate and pinned the
1.0 degree page; C248 pinned the 2.0 degree page, the one turn where the pass
gains lines back.

Each fixture is a Group 3 PDF and a manifest of its own lines:

* `fax_200dpi_g3_skewed` — 1.0 degree, the page C245 measured; stored and
  deskewed both read 8/8 lines. It also writes its bilevel PNG, which the
  estimator's unit test reads without Tesseract.
* `fax_200dpi_g3_skewed_2` — 2.0 degrees; stored reads 6/8 and the pass reads
  8/8, so the gain is pinned where it happens.
* `fax_200dpi_g3_skewed_08`, `_12` and `_15` — 0.8, 1.2 and 1.5 degrees, the
  turns C248 measured: the pass reads the page as stored or joins two lines
  into one item, and it must never lose a word there.

The turn is clockwise about the page's centre on white paper. The page is then
thresholded to one bit and written as a Group 3 stream with the inversion
declared, exactly as `fax_200dpi_g3.pdf` is.

Regenerate with:

    ~/.venvs/pdfextractor-docling/bin/python test-data/make_skewed_fax_page.py
"""

import json
from pathlib import Path

from PIL import Image

from make_fax_page import DPI, HEIGHT, TEXT, WIDTH, fax_image, group3, page as clean_page, pdf, stream

HERE = Path(__file__).resolve().parent

#: The fixtures: `(turn in degrees, file stem, write the bilevel PNG)`. The PNG
#: exists for the estimator's unit test, which reads the page without a PDF;
#: only the 1.0 degree page has one. `Image.rotate` turns anticlockwise, so a
#: positive value here stores lines that run downhill to the right — the sign
#: the estimator reports as positive.
FIXTURES = [
    (0.8, "fax_200dpi_g3_skewed_08", False),
    (1.0, "fax_200dpi_g3_skewed", True),
    (1.2, "fax_200dpi_g3_skewed_12", False),
    (1.5, "fax_200dpi_g3_skewed_15", False),
    (2.0, "fax_200dpi_g3_skewed_2", False),
]


def page(degrees: float) -> Image.Image:
    """The clean fax page turned `degrees` on white paper, one bit per pixel."""
    turned = clean_page().convert("L").rotate(
        -degrees, resample=Image.BILINEAR, fillcolor=255
    )
    bilevel = turned.point(lambda value: 255 if value >= 128 else 0)
    return bilevel.convert("1", dither=Image.Dither.NONE)


def main() -> None:
    page_width = WIDTH * 72.0 / DPI
    page_height = HEIGHT * 72.0 / DPI
    for degrees, stem, bilevel_png in FIXTURES:
        turned = page(degrees)
        strip = group3(turned)
        body = stream(
            f"q {page_width:.2f} 0 0 {page_height:.2f} 0 0 cm /Im0 Do Q\n".encode()
        )
        objects = [
            b"<< /Type /Catalog /Pages 2 0 R >>",
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            (
                f"<< /Type /Page /Parent 2 0 R"
                f" /MediaBox [0 0 {page_width:.2f} {page_height:.2f}]"
                " /Resources << /XObject << /Im0 5 0 R >> >>"
                " /Contents 4 0 R >>"
            ).encode(),
            body,
            fax_image(strip),
        ]
        path = HERE / f"{stem}.pdf"
        path.write_bytes(pdf(objects))
        if bilevel_png:
            (HERE / f"{stem}.png").write_bytes(_png(turned))
        manifest = HERE / "manifests" / f"{stem}.json"
        manifest.write_text(
            json.dumps(
                {
                    "file": path.name,
                    "dpi": DPI,
                    "encoding": "CCITTFaxDecode Group 3 one-dimensional (/K 0)",
                    "skew_degrees": degrees,
                    "lines": [line for _, line, _, _ in TEXT],
                },
                indent=2,
            )
            + "\n"
        )
        print(f"wrote {path} ({path.stat().st_size} bytes; turned {degrees} degrees)")
        if bilevel_png:
            print(f"wrote {path.with_suffix('.png')}")
        print(f"wrote {manifest}")


def _png(image: Image.Image) -> bytes:
    """The page as PNG bytes, with no timestamp, so a rerun is byte-identical."""
    from io import BytesIO

    buffer = BytesIO()
    image.save(buffer, format="PNG")
    return buffer.getvalue()


if __name__ == "__main__":
    main()
