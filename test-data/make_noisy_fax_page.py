#!/usr/bin/env python3
"""Write `fax_200dpi_g3_noisy.pdf`: the 200 dpi fax page with a line's dropped pixels.

`fax_200dpi_g3.pdf` is the fax format on its own: bilevel at 200 dpi in a Group 3
stream, and clean. A fax line is not clean. It drops pixels where the line
faltered, and what arrives is the page with isolated black dots on the paper and
white holes in the ink. This fixture is that page: the same A4 grid, same text,
same encoding, with 0.30% of its pixels flipped by a fixed generator.

The density is chosen by measurement, as `fax_scan.png`'s was: at 0.15% the page
read perfectly as stored once the reader took the page's own blocks (page mode,
C278), and at 0.30% the stored reading loses three of its eight lines to the
specks while the pass recovers the page whole. The test that reads this page
(`a_noisy_200_dpi_g3_page_is_cleaned_by_the_pass`) states what the stored reading
loses and what the pass recovers.

The noise is placed by a fixed linear congruential generator, so the fixture is
the same bytes on every machine and in every Python version.

Regenerate with:

    ~/.venvs/pdfextractor-docling/bin/python test-data/make_noisy_fax_page.py
"""

import json
from pathlib import Path

from PIL import Image

from make_fax_page import DPI, HEIGHT, TEXT, WIDTH, fax_image, group3, pdf, stream

HERE = Path(__file__).resolve().parent
PDF = HERE / "fax_200dpi_g3_noisy.pdf"
LINES = HERE / "manifests" / "fax_200dpi_g3_noisy.json"

#: The share of the pixels the line flips: the share at which the stored
#: reading still loses lines under the page's own segmentation (C278).
DENSITY = 0.003
#: The noise's seed, fixed so the fixture is reproducible.
SEED = 20261210


def page() -> Image.Image:
    """The clean page at 200 dpi, one bit per pixel."""
    from make_fax_page import page as clean_page

    return clean_page()


def noisy(image: Image.Image, density: float = DENSITY) -> Image.Image:
    """`image` with `density` of its pixels flipped, one bit each."""
    width, height = image.size
    grey = image.convert("L")
    pixels = grey.load()
    state = SEED
    for _ in range(round(width * height * density)):
        state = (1103515245 * state + 12345) & 0x7FFFFFFF
        x = (state >> 8) % width
        state = (1103515245 * state + 12345) & 0x7FFFFFFF
        y = (state >> 8) % height
        pixels[x, y] = 0 if pixels[x, y] >= 128 else 255
    bilevel = grey.point(lambda value: 255 if value >= 128 else 0)
    return bilevel.convert("1", dither=Image.Dither.NONE)


def main() -> None:
    strip = group3(noisy(page()))
    page_width = WIDTH * 72.0 / DPI
    page_height = HEIGHT * 72.0 / DPI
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
    PDF.write_bytes(pdf(objects))
    LINES.write_text(
        json.dumps(
            {
                "file": PDF.name,
                "dpi": DPI,
                "encoding": "CCITTFaxDecode Group 3 one-dimensional (/K 0)",
                "noise": DENSITY,
                "seed": SEED,
                "lines": [line for _, line, _, _ in TEXT],
            },
            indent=2,
        )
        + "\n"
    )
    print(f"wrote {PDF} ({PDF.stat().st_size} bytes; {DENSITY:.2%} of pixels flipped)")
    print(f"wrote {LINES}")


if __name__ == "__main__":
    main()
