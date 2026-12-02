#!/usr/bin/env python3
"""Write the CJK and right-to-left PDF fixtures.

Four one-page documents, each set in a font this machine has and converted to
PDF by LibreOffice, so the text layer is what a real producer writes — an
embedded subset with a `/ToUnicode` CMap — rather than a hand-built page that
would decide the answer itself:

* `cjk_chinese.pdf` — Chinese, no spaces between characters, full-width
  punctuation, Western digits and a Latin abbreviation;
* `cjk_japanese.pdf` — Japanese, hiragana, katakana and kanji in one paragraph,
  the Japanese comma and full stop, and a Latin acronym;
* `rtl_hebrew.pdf` — Hebrew in a right-to-left paragraph, with digits and a
  Latin acronym inside it;
* `rtl_arabic.pdf` — Arabic in a right-to-left paragraph, with a diacritic, a
  Latin acronym, and the joining forms a font has to shape.

Each has a heading and two paragraphs and nothing else: what is measured is the
text, not a layout question. The fixtures exist to *measure* the reading before
any reading code changes — what the extractor reads today is pinned by
`crates/cli/tests/multiscript_test.rs` and printed by the Compare mode.

Regenerate with:

    python3 test-data/make_multiscript_pdfs.py

LibreOffice writes a creation date and document identifiers into the PDF; the
dates are pinned to the same width here so a regenerated file keeps its
cross-reference offsets, but the identifiers may differ from the committed
bytes. The text, the fonts and the page do not.
"""

import re
import shutil
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent

#: (stem, font, right-to-left, heading, paragraphs)
DOCUMENTS = [
    (
        "cjk_chinese",
        "Noto Sans CJK SC",
        False,
        "中文排版与文本抽取",
        [
            "这是一个用于测试中文文本抽取的示例文档，包含标点符号、数字 2026 和英文缩写 PDF。",
            "中文通常不在字与字之间加空格，这是它与拉丁文本最明显的区别。《测试报告》（第二版）说明了这一点。",
        ],
    ),
    (
        "cjk_japanese",
        "Noto Sans CJK JP",
        False,
        "日本語の組版と抽出",
        [
            "これは日本語のテキスト抽出を確認するための文書です。ひらがな、カタカナ、漢字が混在しています。",
            "句読点には「、」と「。」を使い、数字は 2026 年、英字は PDF と書きます。",
        ],
    ),
    (
        "rtl_hebrew",
        "Noto Sans Hebrew",
        True,
        "בדיקת חילוץ טקסט",
        [
            "זהו מסמך לבדיקת חילוץ טקסט בעברית. הוא כולל מספרים 2026 וראשי תיבות PDF.",
            "סדר הקריאה הוא מימין לשמאל, והפיסוק נכתב במקום המתאים.",
        ],
    ),
    (
        "rtl_arabic",
        "Noto Sans Arabic",
        True,
        "اختبار استخراج النص",
        [
            "هذا مستند لاختبار استخراج النص العربي. يحتوي على أرقام 2026 واختصار PDF.",
            "تُكتب العربية من اليمين إلى اليسار، ويتصل الحرف بما بعده.",
        ],
    ),
]

FLAT = """<?xml version="1.0" encoding="UTF-8"?>
<office:document
    xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
    xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
    xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
    xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
    xmlns:dc="http://purl.org/dc/elements/1.1/"
    office:version="1.3"
    office:mimetype="application/vnd.oasis.opendocument.text">
  <office:meta>
    <dc:title>{title}</dc:title>
  </office:meta>
  <office:styles/>
  <office:automatic-styles>
    <style:style style:name="Heading" style:family="paragraph">
      <style:paragraph-properties fo:text-align="{align}" style:writing-mode="{writing_mode}"/>
      <style:text-properties style:font-name="{font}" fo:font-family="'{font}'"
          fo:font-size="18pt" fo:font-weight="bold"/>
    </style:style>
    <style:style style:name="Body" style:family="paragraph">
      <style:paragraph-properties fo:text-align="{align}" style:writing-mode="{writing_mode}"
          fo:margin-bottom="0.18in"/>
      <style:text-properties style:font-name="{font}" fo:font-family="'{font}'"
          fo:font-size="11pt"/>
    </style:style>
  </office:automatic-styles>
  <office:body>
    <office:text>
      <text:h text:style-name="Heading" text:outline-level="1">{heading}</text:h>
{paragraphs}
    </office:text>
  </office:body>
</office:document>
"""


def flat_document(font: str, rtl: bool, heading: str, paragraphs: list[str]) -> str:
    align = "right" if rtl else "left"
    writing_mode = "rl-tb" if rtl else "lr-tb"
    body = "\n".join(
        f'      <text:p text:style-name="Body">{paragraph}</text:p>'
        for paragraph in paragraphs
    )
    # The heading is the document's title in the metadata too, so a reader that
    # starts from the title has the same words.
    return FLAT.format(
        title=heading,
        align=align,
        writing_mode=writing_mode,
        font=font,
        heading=heading,
        paragraphs=body,
    )


def normalise(data: bytes) -> bytes:
    """Pin the creation and modification dates without moving an xref offset."""
    data = re.sub(rb"/CreationDate \(D:\d{14}(?:Z|[+-]\d{2}'\d{2}')?\)",
                  b"/CreationDate (D:20260101000000Z)", data)
    data = re.sub(rb"/ModDate \(D:\d{14}(?:Z|[+-]\d{2}'\d{2}')?\)",
                  b"/ModDate (D:20260101000000Z)", data)
    return data


def main() -> None:
    if shutil.which("soffice") is None and shutil.which("libreoffice") is None:
        raise SystemExit("LibreOffice (soffice) is needed to write the fixtures")
    for stem, font, rtl, heading, paragraphs in DOCUMENTS:
        with tempfile.TemporaryDirectory() as scratch:
            scratch = Path(scratch)
            source = scratch / f"{stem}.fodt"
            source.write_text(flat_document(font, rtl, heading, paragraphs), encoding="utf-8")
            subprocess.run(
                [
                    "soffice",
                    "--headless",
                    "--convert-to",
                    "pdf",
                    "--outdir",
                    scratch,
                    str(source),
                ],
                check=True,
                stdout=subprocess.DEVNULL,
            )
            produced = scratch / f"{stem}.pdf"
            if not produced.is_file():
                raise SystemExit(f"LibreOffice wrote no {stem}.pdf")
            target = HERE / f"{stem}.pdf"
            target.write_bytes(normalise(produced.read_bytes()))
        print(f"wrote {target} ({target.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
