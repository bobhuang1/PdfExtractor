#!/usr/bin/env python3
"""Write two fax pages whose damage the passes were not measured on together.

`fax_200dpi_g3_noisy.pdf` is clean and crooked in nothing; `fax_200dpi_g3_skewed`
is crooked and clean. A fax sent down a real line is both: the sheet was laid on
the glass at an angle, and the line dropped pixels. The reader's order is fixed —
the page is turned upright, the specks are removed, then the page is turned
flat — so a speck the turn softened and a line the turn moved are both the
second and third pass's problem.

* `fax_200dpi_g3_noisy_skewed` — the fax page turned 1.5 degrees, thresholded to
  one bit, then 0.15% of its pixels flipped by a fixed generator: the density
  `fax_200dpi_g3_noisy.pdf` was chosen at.
* `fax_200dpi_g3_dropped_rows` — the clean page with 2.05% of its scanlines
  removed in pairs, which is what a fax line does when it falters: whole rows of
  the page are missing, not single pixels.

Each is a Group 3 stream on the same 200 dpi A4 grid, with the inversion
declared, and a manifest of the lines it was drawn from.

Regenerate with:

    ~/.venvs/pdfextractor-docling/bin/python test-data/make_damaged_fax_pages.py
"""

import json
from pathlib import Path

from PIL import Image

from make_fax_page import DPI, HEIGHT, TEXT, WIDTH, fax_image, group3, page as clean_page, pdf, stream
from make_noisy_fax_page import DENSITY, noisy

HERE = Path(__file__).resolve().parent
MANIFESTS = HERE / "manifests"

#: The turn the noisy page carries, in degrees, clockwise about its centre: the
#: turn C245 measured, where the stored reading survives and the pass is asked
#: to earn the page back.
NOISY_SKEW = 1.5

#: The scanlines the dropped-row page loses: 24 pairs, 2.05% of 2339 rows.
DROPPED_PAIRS = 24
DROP_SEED = 20261212


def turned_page(degrees: float) -> Image.Image:
    """The clean fax page turned `degrees`, one bit per pixel."""
    turned = clean_page().convert("L").rotate(
        -degrees, resample=Image.BILINEAR, fillcolor=255
    )
    bilevel = turned.point(lambda value: 255 if value >= 128 else 0)
    return bilevel.convert("1", dither=Image.Dither.NONE)


def dropped_rows(image: Image.Image) -> Image.Image:
    """`image` with `DROPPED_PAIRS` two-row bands of paper cut out of it."""
    width, height = image.size
    grey = image.convert("L")
    pixels = grey.load()
    state = DROP_SEED
    for _ in range(DROPPED_PAIRS):
        state = (1103515245 * state + 12345) & 0x7FFFFFFF
        y = (state >> 8) % (height - 2)
        for row in (y, y + 1):
            for x in range(width):
                pixels[x, row] = 255
    return grey.point(lambda value: 255 if value >= 128 else 0).convert(
        "1", dither=Image.Dither.NONE
    )


def write(stem: str, page: Image.Image, facts: dict) -> None:
    """Write the page as a Group 3 PDF and its manifest, with its own lines."""
    strip = group3(page)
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
    path = HERE / f"{stem}.pdf"
    path.write_bytes(pdf(objects))
    manifest = MANIFESTS / f"{stem}.json"
    manifest.write_text(
        json.dumps(
            {
                "file": path.name,
                "dpi": DPI,
                "encoding": "CCITTFaxDecode Group 3 one-dimensional (/K 0)",
                **facts,
                "lines": [line for _, line, _, _ in TEXT],
            },
            indent=2,
        )
        + "\n"
    )
    print(f"wrote {path} ({path.stat().st_size} bytes)")
    print(f"wrote {manifest}")


def main() -> None:
    write(
        "fax_200dpi_g3_noisy_skewed",
        noisy(turned_page(NOISY_SKEW), DENSITY),
        {
            "skew_degrees": NOISY_SKEW,
            "noise": DENSITY,
            "seed": 20261210,
            "damage": "a 1.5 degree turn, then 0.15% of pixels flipped",
        },
    )
    write(
        "fax_200dpi_g3_dropped_rows",
        dropped_rows(clean_page()),
        {
            "dropped_row_pairs": DROPPED_PAIRS,
            "seed": DROP_SEED,
            "damage": "24 two-row bands of paper cut out of the page",
        },
    )


if __name__ == "__main__":
    main()
