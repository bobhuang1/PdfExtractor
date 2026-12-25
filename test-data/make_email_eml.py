#!/usr/bin/env python3
"""Write `test-data/message.eml`, the fixture the e-mail test reads.

The message is deliberately small and deterministic: a folded subject written
as an RFC 2047 encoded word, a `multipart/alternative` body whose HTML part is
quoted-printable and whose plain part must not be read, and two picture
attachments (a red chart and a blue logo) carried as base64. The pictures are
PNGs written by hand, so the fixture is exact.
"""

import base64
import struct
import zlib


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


def folded(data: bytes, width: int = 64) -> str:
    """Base64, wrapped the way a mail writer wraps it."""
    text = base64.b64encode(data).decode()
    return "\n".join(text[at : at + width] for at in range(0, len(text), width))


SUBJECT = "Quarterly update — Q4"

PLAIN = "The plain alternative, which must not be read.\n"

# The comma is written as `=2C` and the line ends in a soft break (`=`), so the
# body test reads the quoted-printable decoding twice: a hex escape and a break
# that is not a break.
HTML = """<html><body><p>Hello from the message.</p><p>The second paragraph=2C read =
once.</p></body></html>
"""

CHART = png(4, 4, (204, 32, 32))
LOGO = png(4, 4, (32, 64, 204))


def main() -> None:
    encoded_subject = base64.b64encode(SUBJECT.encode()).decode()
    message = f"""\
Date: Mon, 01 Dec 2025 09:00:00 +0000
From: Ana Example <ana@example.com>
To: Desk <desk@example.com>
Subject: =?UTF-8?B?{encoded_subject}?=
Message-ID: <0001@example.com>
MIME-Version: 1.0
Content-Type: multipart/mixed;
 boundary="mixed-1"

--mixed-1
Content-Type: multipart/alternative;
 boundary="alt-1"

--alt-1
Content-Type: text/plain; charset=utf-8
Content-Transfer-Encoding: quoted-printable

{PLAIN}
--alt-1
Content-Type: text/html; charset=utf-8
Content-Transfer-Encoding: quoted-printable

{HTML}
--alt-1--

--mixed-1
Content-Type: image/png; name="chart.png"
Content-Disposition: attachment; filename="chart.png"
Content-Transfer-Encoding: base64

{folded(CHART)}

--mixed-1
Content-Type: image/png; name="logo.png"
Content-Disposition: attachment; filename="logo.png"
Content-Transfer-Encoding: base64

{folded(LOGO)}

--mixed-1--
"""
    with open("test-data/message.eml", "w", encoding="utf-8", newline="\n") as fixture:
        fixture.write(message)


if __name__ == "__main__":
    main()
