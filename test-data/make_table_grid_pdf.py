#!/usr/bin/env python3
"""Write `test-data/table_grid.pdf`, the pinned fixture for PDF tables on a grid.

The page holds two ruled tables, drawn by hand at exact coordinates so the
fixture is deterministic:

* **Table 1** has a header row separated by a heavier rule, and one data row
  whose last cell is merged across the last two columns — the vertical rule at
  `x = 372` is missing inside that band, which is how a ruled table says "one
  cell covers these columns".
* **Table 2** is a plain three-by-three ruled table with no merge, so the
  reading before and after the grid work can be compared on the case that
  already works.

The rules are filled rectangles: a horizontal one is wide and thin (the shape
the PDF reader keeps as a `rule`), a vertical one is thin and tall. The
generator writes nothing temporal, so a regenerated file is byte for byte the
committed one.

Regenerate with:

    python3 test-data/make_table_grid_pdf.py
"""

from pathlib import Path

HERE = Path(__file__).resolve().parent
TARGET = HERE / "table_grid.pdf"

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


#: Fill colour of the rules: black.
INK = "0 g\n"


def rule(x: float, y_top: float, width: float, thickness: float) -> str:
    """A filled rectangle `thickness` points tall, top edge at `y_top`."""
    y = HEIGHT - y_top - thickness
    return f"{x:g} {y:g} {width:g} {thickness:g} re f\n"


def vertical(x: float, y_top: float, height: float, thickness: float = 0.5) -> str:
    """A filled rectangle `thickness` points wide, top edge at `y_top`."""
    y = HEIGHT - y_top - height
    return f"{x:g} {y:g} {thickness:g} {height:g} re f\n"


def text(x: float, baseline: float, size: float, font: str, words: str) -> str:
    y = HEIGHT - baseline
    escaped = words.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")
    return f"BT /{font} {size:g} Tf {x:g} {y:g} Td ({escaped}) Tj ET\n"


def content() -> bytes:
    ops: list[str] = [INK]

    # --- Table 1: a header row, and a cell merged across two columns ---------
    ops.append(text(72, 100, 11, "F2", "Table 1. A ruled table with a merged cell"))
    for left, right, top, bottom, thickness in [
        (72, 492, 120, 120, 1.0),  # top border
        (72, 492, 148, 148, 1.5),  # the header's heavier rule
        (72, 492, 174, 174, 0.5),
        (72, 492, 200, 200, 0.5),
        (72, 492, 226, 226, 0.5),  # bottom border
    ]:
        ops.append(rule(left, top, right - left, thickness))
    for x in (72, 252, 492):
        ops.append(vertical(x, 120, 106))
    # The boundary at 372 is drawn for the header and the first row, and for the
    # last row, but not across the merged row: that gap is the merge.
    ops.append(vertical(372, 120, 54))
    ops.append(vertical(372, 200, 26))

    ops.append(text(80, 141, 10, "F1", "Item"))
    ops.append(text(260, 141, 10, "F1", "Qty"))
    ops.append(text(380, 141, 10, "F1", "Unit"))
    ops.append(text(80, 167, 10, "F1", "Widgets"))
    ops.append(text(260, 167, 10, "F1", "12"))
    ops.append(text(380, 167, 10, "F1", "4.50"))
    ops.append(text(80, 193, 10, "F1", "Delivery"))
    ops.append(text(300, 193, 10, "F1", "Included"))
    ops.append(text(80, 219, 10, "F1", "Tax"))
    ops.append(text(260, 219, 10, "F1", "-"))
    ops.append(text(380, 219, 10, "F1", "0.50"))

    # --- Table 2: a plain ruled grid -----------------------------------------
    ops.append(text(72, 300, 11, "F2", "Table 2. A plain ruled table"))
    for top in (320, 346, 372, 398):
        ops.append(rule(72, top, 380, 0.5))
    for x in (72, 222, 332, 452):
        ops.append(vertical(x, 320, 78))
    ops.append(text(80, 341, 10, "F1", "Region"))
    ops.append(text(230, 341, 10, "F1", "Units"))
    ops.append(text(340, 341, 10, "F1", "Share"))
    ops.append(text(80, 367, 10, "F1", "North"))
    ops.append(text(230, 367, 10, "F1", "120"))
    ops.append(text(340, 367, 10, "F1", "40%"))
    ops.append(text(80, 393, 10, "F1", "South"))
    ops.append(text(230, 393, 10, "F1", "180"))
    ops.append(text(340, 393, 10, "F1", "60%"))

    return "".join(ops).encode("latin-1")


def main() -> None:
    data = pdf(
        [
            b"<< /Type /Catalog /Pages 2 0 R >>",
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            (
                f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {WIDTH} {HEIGHT}]"
                " /Resources << /Font << /F1 4 0 R /F2 5 0 R >> >>"
                " /Contents 6 0 R >>"
            ).encode(),
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica"
            b" /Encoding /WinAnsiEncoding >>",
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold"
            b" /Encoding /WinAnsiEncoding >>",
            b"<< /Length %d >>\nstream\n" % len(content()) + content() + b"\nendstream",
        ]
    )
    TARGET.write_bytes(data)
    print(f"wrote {TARGET} ({TARGET.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
