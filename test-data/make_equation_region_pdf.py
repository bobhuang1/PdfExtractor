#!/usr/bin/env python3
"""Write `test-data/equation_region.pdf`, the fixture for PDF equation regions.

The page holds three display equations between four lines of prose, drawn by
hand at exact coordinates so the fixture is deterministic:

* one centred equation high on the first page, set at 12 pt against the 10 pt
  prose. Today it is read as the document's **title**, because it is the
  largest thing in the upper third of the page;
* two more set at 12 pt between prose lines, each on a baseline of its own.
  Today both are read as **section headers**, because the size step from the
  prose is the only structure layout has for them.

An equation is a formula, not a title or a heading. The fixture measures which
label the reading gives it now, so the region work can be held to the reading it
should give instead: three `formula` items and no title or heading among them.

Regenerate with:

    python3 test-data/make_equation_region_pdf.py
"""

from pathlib import Path

HERE = Path(__file__).resolve().parent
TARGET = HERE / "equation_region.pdf"

WIDTH, HEIGHT = 612, 792


def pdf(objects: list[bytes]) -> bytes:
    """Assemble the objects into a file with a classic xref table."""
    out = bytearray(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n")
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


def text(x: float, baseline: float, size: float, font: str, words: str) -> str:
    """A line of text with its baseline `baseline` points below the page's top."""
    y = HEIGHT - baseline
    escaped = words.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")
    return f"BT /{font} {size:g} Tf {x:g} {y:g} Td ({escaped}) Tj ET\n"


def content() -> bytes:
    ops = [
        "0 g\n",
        text(72, 100, 10, "F1", "Display equations"),
        text(72, 130, 10, "F1", "The loss below is minimised over the weight vector."),
        text(240, 170, 12, "F1", "L(w) = (y - wx)^2"),
        text(72, 205, 10, "F1", "It has a closed form, which the next line states."),
        text(250, 245, 12, "F1", "w = (x y) / (x^2)"),
        text(72, 290, 10, "F1", "Equation (3) is the update rule:"),
        text(225, 330, 12, "F1", "w <- w - a * dL/dw"),
        text(72, 370, 10, "F1", "and the result is reported in Table 3."),
    ]
    return "".join(ops).encode("latin-1")


def main() -> None:
    data = pdf(
        [
            b"<< /Type /Catalog /Pages 2 0 R >>",
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            (
                f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {WIDTH} {HEIGHT}]"
                " /Resources << /Font << /F1 4 0 R >> >>"
                " /Contents 5 0 R >>"
            ).encode(),
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica"
            b" /Encoding /WinAnsiEncoding >>",
            b"<< /Length %d >>\nstream\n" % len(content()) + content() + b"\nendstream",
        ]
    )
    TARGET.write_bytes(data)
    print(f"wrote {TARGET} ({TARGET.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
