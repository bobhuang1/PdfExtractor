#!/usr/bin/env python3
"""Write `test-data/lzw/libtiff_lzw.bin` and `libtiff_plain.bin`.

A 256 x 256 grayscale pattern that barely compresses, saved by Pillow as an
LZW TIFF in one strip: libtiff's LZW is PDF's `/LZWDecode` with
`/EarlyChange 1`, so the strip is a stream a real encoder wrote, crossing every
code width (9 to 12 bits) and the clear codes a full dictionary forces. The
plain file is the pixels it encodes. `crates/pdf-parser/src/filters.rs` holds
the decoder (and its own reference encoder) to the pair.
"""

import io
from pathlib import Path

from PIL import Image

W = H = 256
data = bytes(((x * 7 + y * 13) ^ (x * y)) % 251 for y in range(H) for x in range(W))
buf = io.BytesIO()
Image.frombytes("L", (W, H), data).save(buf, format="TIFF", compression="tiff_lzw", tiffinfo={278: H})
tiff = Image.open(io.BytesIO(buf.getvalue()))
offset, count = tiff.tag_v2[273][0], tiff.tag_v2[279][0]
out = Path(__file__).with_name("lzw")
out.mkdir(exist_ok=True)
(out / "libtiff_lzw.bin").write_bytes(buf.getvalue()[offset : offset + count])
(out / "libtiff_plain.bin").write_bytes(data)
print(f"wrote {count} encoded bytes for {len(data)} plain bytes")
