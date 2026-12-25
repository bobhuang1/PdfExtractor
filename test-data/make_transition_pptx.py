#!/usr/bin/env python3
"""Author `transition_deck.pptx`, the PPTX parser's transition fixture.

`q3_review.pptx` with a transition on its first slide:
`<p:transition spd="slow" advTm="2000"><p:fade/></p:transition>` is added
before the slide's `</p:sld>`, and every other part is copied unchanged.
python-pptx cannot write a transition, so the slide part is rewritten in place;
the deck is otherwise the one the PPTX suite already knows.
"""

import pathlib
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
SOURCE = HERE / "q3_review.pptx"
TARGET = HERE / "transition_deck.pptx"
SLIDE = "ppt/slides/slide1.xml"
TRANSITION = '<p:transition spd="slow" advTm="2000"><p:fade/></p:transition>'

with zipfile.ZipFile(SOURCE) as source, zipfile.ZipFile(
    TARGET, "w", compression=zipfile.ZIP_DEFLATED
) as target:
    for entry in source.infolist():
        data = source.read(entry.filename)
        if entry.filename == SLIDE:
            text = data.decode("utf-8")
            assert TRANSITION not in text
            text = text.replace("</p:sld>", TRANSITION + "</p:sld>", 1)
            data = text.encode("utf-8")
        target.writestr(entry, data)

print(f"wrote {TARGET.relative_to(HERE.parent)} with a transition on slide 1")
