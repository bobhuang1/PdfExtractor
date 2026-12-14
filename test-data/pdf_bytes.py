#!/usr/bin/env python3
"""Assemble PDF objects into a file: the writer the image-only PDF fixtures share.

`pdf()` takes the objects in file order, numbers them from 1 and writes a
classic xref table. Nothing in the file depends on the clock or the machine, so
the same objects written twice give the same bytes.

The other fixture writers in this folder (the fax pages, the encrypted PDFs, the
table grid) each carry their own copy of this builder. These two share one.
"""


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
