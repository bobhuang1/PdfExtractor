#!/usr/bin/env python3
"""Write `french_scan.png`: a French invoice for the `fra` OCR model.

The same 620 x 350, 150 dpi frame as `invoice_scan.png`, so the page is 297.6 x
168 points and the boxes land on it the way the English scan's do. The words are
the ones a language model decides: `Facture`, `Montant`, `Merci`, and the
accents in `SOCIÉTÉ` and `ç` are where an English model tends to lose the
reading, which is what the fixture is for. The layout is Pillow and DejaVu, as
the English scan's is — printed text, not a photograph, so the check is about
the language rather than about image quality.

Tesseract does not ship French data with its English package. The test that
reads this page (`a_french_scan_is_read_with_the_french_model`) needs
`fra.traineddata`, from the pinned `tessdata_fast` commit the CI fetches it
from, from `tesseract-ocr-fra` on Debian/Ubuntu, from `tesseract-lang` on
macOS/Homebrew, or from a `tessdata` directory named by `TESSDATA_PREFIX`.
Without it the run fails by name and the test skips, because a machine without
the data cannot measure the reading.

Regenerate with:

    ~/.venvs/pdfextractor-docling/bin/python test-data/make_french_scan.py
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
TARGET = HERE / "french_scan.png"

#: The scan's frame and resolution, shared with `invoice_scan.png`.
WIDTH, HEIGHT = 620, 350
DPI = (150, 150)

SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

#: The page's five lines, top to bottom. The test asserts each one exactly.
LINES = [
    "SOCIÉTÉ DUPONT",
    "Facture n° 2026-0142",
    "Montant total 1 234,56 €",
    "12 rue de la Paix, 75002 Paris",
    "Merci pour votre confiance.",
]


def invoice() -> Image.Image:
    image = Image.new("RGB", (WIDTH, HEIGHT), "white")
    draw = ImageDraw.Draw(image)
    draw.text(
        (35, 28),
        LINES[0],
        font=ImageFont.truetype(SANS_BOLD, 26),
        fill="black",
    )
    for y, line, size in [
        (88, LINES[1], 20),
        (128, LINES[2], 20),
        (168, LINES[3], 16),
        (208, LINES[4], 16),
    ]:
        draw.text((35, y), line, font=ImageFont.truetype(SANS, size), fill="black")
    return image


def main() -> None:
    image = invoice()
    image.save(TARGET, dpi=DPI)
    print(f"wrote {TARGET} ({TARGET.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
