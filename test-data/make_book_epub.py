#!/usr/bin/env python3
"""Write `test-data/book.epub`, the fixture the EPUB test reads.

The book is deliberately small and deterministic: a container, a package
document that states the title and the reading order, two chapters and one
picture. The first chapter carries a `<!DOCTYPE html>`, which real books do and
which is why the spine's XHTML is read by the HTML reader rather than by an XML
one.
"""

import struct
import zlib
import zipfile


def png(width: int, height: int, rgb: tuple[int, int, int]) -> bytes:
    """A PNG of one solid colour, written by hand so the fixture is exact."""
    scanlines = b"".join(b"\x00" + bytes(rgb) * width for _ in range(height))

    def chunk(tag: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(scanlines, 9))
        + chunk(b"IEND", b"")
    )


CONTAINER = """<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>
"""

OPF = """<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="book-id">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="book-id">urn:uuid:00000000-0000-4000-8000-000000000001</dc:identifier>
    <dc:title>A Small Book</dc:title>
    <dc:language>en</dc:language>
  </metadata>
  <manifest>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="chapter-1" href="chapter1.xhtml" media-type="application/xhtml+xml"/>
    <item id="chapter-2" href="text/chapter2.xhtml" media-type="application/xhtml+xml"/>
    <item id="dot" href="images/dot.png" media-type="image/png"/>
  </manifest>
  <spine>
    <itemref idref="chapter-1"/>
    <itemref idref="chapter-2"/>
  </spine>
</package>
"""

NAV = """<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
  <head><title>Contents</title></head>
  <body>
    <nav epub:type="toc"><ol>
      <li><a href="chapter1.xhtml">The First Chapter</a></li>
      <li><a href="text/chapter2.xhtml">The Second Chapter</a></li>
    </ol></nav>
  </body>
</html>
"""

CHAPTER_1 = """<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml">
  <head><title>The First Chapter</title></head>
  <body>
    <h1>The First Chapter</h1>
    <p>Hello from the first chapter.</p>
    <p><img src="images/dot.png" alt="a dot"/></p>
  </body>
</html>
"""

CHAPTER_2 = """<html xmlns="http://www.w3.org/1999/xhtml">
  <head><title>The Second Chapter</title></head>
  <body>
    <h1>The Second Chapter</h1>
    <p>The second chapter's body.</p>
  </body>
</html>
"""


def main() -> None:
    with zipfile.ZipFile("test-data/book.epub", "w") as book:
        # An EPUB's mimetype is the one entry that must be stored uncompressed
        # and first; readers that sniff the container do not need to unwind it.
        book.writestr(
            zipfile.ZipInfo("mimetype", (1980, 1, 1, 0, 0, 0)),
            "application/epub+zip",
            compress_type=zipfile.ZIP_STORED,
        )
        parts = [
            ("META-INF/container.xml", CONTAINER.encode()),
            ("OEBPS/content.opf", OPF.encode()),
            ("OEBPS/nav.xhtml", NAV.encode()),
            ("OEBPS/chapter1.xhtml", CHAPTER_1.encode()),
            ("OEBPS/text/chapter2.xhtml", CHAPTER_2.encode()),
            ("OEBPS/images/dot.png", png(4, 4, (204, 32, 32))),
        ]
        for name, data in parts:
            book.writestr(name, data, compress_type=zipfile.ZIP_DEFLATED)


if __name__ == "__main__":
    main()
