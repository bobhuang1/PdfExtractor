"""Write the shape definition tables `crates/drawingml` draws presets from.

    python scripts/make_shape_presets.py presetShapeDefinitions.xml vml.docx wordart.docx

The first file is ECMA-376's own (Apache POI ships it, under Apache-2.0). The
second is any DOCX that Word saved in Word 97-2003 compatibility mode with one
of every autoshape in it: it states each VML `v:shapetype` whole. The third is one
with a WordArt of each type from 136 to 175.
"""
import re
import sys
import xml.etree.ElementTree as ET
import zipfile

OUT = "crates/drawingml/src/"


def tag(node):
    return node.tag.rsplit("}", 1)[-1]


def drawingml(source):
    shapes = {}
    for shape in ET.parse(source).getroot():
        handles, guides, paths, words = [], [], [], ["l", "t", "r", "b"]
        for part in shape:
            if tag(part) in ("avLst", "gdLst"):
                to = handles if tag(part) == "avLst" else guides
                to += [(g.get("name"), " ".join(g.get("fmla").split())) for g in part]
            if tag(part) == "rect":
                words = [part.get(side) for side in "ltrb"]
            if tag(part) == "pathLst":
                for path in part:
                    steps = []
                    for step in path:
                        kind = tag(step)
                        if kind == "arcTo":
                            numbers = [step.get(k) for k in ("wR", "hR", "stAng", "swAng")]
                        else:
                            numbers = [p.get(k) for p in step for k in ("x", "y")]
                        letter = {"moveTo": "M", "lnTo": "L", "arcTo": "A", "close": "Z",
                                  "cubicBezTo": "C", "quadBezTo": "Q"}[kind]
                        steps.append(" ".join([letter, *numbers]))
                    head = [path.get("w", "0"), path.get("h", "0"), path.get("fill", "norm"),
                            "0" if path.get("stroke") in ("false", "0") else "1"]
                    paths.append((" ".join(head), steps))
        # A guide only a connection site reads is not drawn with.
        used = {w for _, steps in paths for s in steps for w in s.split()} | set(words)
        kept = []
        for name, formula in reversed(guides):
            if name in used:
                kept.append((name, formula))
                used |= set(formula.split())
        fields = [
            tag(shape),
            ";".join(f"{n} {f.removeprefix('val ')}" for n, f in handles),
            ";".join(f"{n} {f}" for n, f in reversed(kept)),
            "!".join(head + ":" + ",".join(steps) for head, steps in paths),
            " ".join(words),
        ]

        shapes[tag(shape)] = "|".join(fields)
    return [shapes[name] for name in sorted(shapes)]


def vml(*sources):
    markup = "".join(zipfile.ZipFile(source).read("word/document.xml").decode() for source in sources)
    shapes = {}
    for shape in re.findall(r"<v:shapetype.*?</v:shapetype>", markup, re.S):
        head = shape[: shape.index(">")]
        def attribute(name):
            found = re.search(rf' {name}="([^"]*)"', head)
            return found[1] if found else ""
        kind = int(re.search(r'o:spt="(\d+)"', head)[1])
        formulas = re.findall(r'eqn="([^"]*)"', shape)
        paint = attribute("filled") + "," + attribute("stroked")
        shapes[kind] = "|".join([str(kind), paint, attribute("adj"), ";".join(formulas), attribute("path"), "",
                                re.sub(";.*", "", (re.findall(r'textboxrect="([^"]*)"', shape) or [""])[0]),
                                "textpath" if 'textpathok="t"' in shape else
                                (re.findall(r'limo="([^"]*)"', shape) or [""])[0]]).rstrip("|")
    # Word gives these an element or a connector of their own, and the last (offline
    # storage) it no longer offers for this format.
    shapes[1] = "1|,|||m,l,21600r21600,l21600,xe"
    shapes[3] = "3|,|||m10800,qx,10800,10800,21600,21600,10800,10800,xe"
    shapes[33] = "33|f,|||m,l21600,r,21600e"
    shapes[34] = "34|f,|10800|val #0|m,l@0,0@0,21600,21600,21600e"
    shapes[35] = "35|f,|10800,10800|val #0;val #1|m,l@0,0@0@1,21600@1,21600,21600e"
    shapes[36] = "36|f,|10800,10800,10800|val #0;val #1;val #2|m,l@0,0@0@1@2@1@2,21600,21600,21600e"
    shapes[37] = "37|f,|||m,c10800,,21600,10800,21600,21600e"
    shapes[38] = "38|f,|10800|mid #0 0;val #0;mid #0 21600|m,c@0,0@1,5400@1,10800@1,16200@2,21600,21600,21600e"
    shapes[39] = ("39|f,|10800,10800|val #0;mid #0 0;mid #0 21600;val #1;mid #1 0;mid #1 21600;mid #1 @4;mid #0 @2;mid 21600 @2|"
                  "m,c@1,0@0@4@0@6@0@3@7@3@2@3@8@3,21600@5,21600,21600e")
    shapes[40] = ("40|f,|10800,10800,10800|val #0;val #1;val #2;mid #0 0;mid #1 0;mid #0 #2;mid #1 21600;mid #2 21600|"
                  "m,c@3,0@0@4@0@4@0@1@5@1@5@1@2@1@2@6@2@6@2,21600@7,21600,21600,21600e")
    shapes[129] = "129|,|||m,l21600,,10800,21600xem8640,17280nfl12960,17280e"
    return [shapes[kind] for kind in sorted(shapes)]


# The parts Word paints lighter (above zero) or darker than the shape. VML leaves them
# to the application: which part and how much are the same as the DrawingML preset's.
RIM = [(0.2, "m0,0l21600,0@1@0@0@0x"), (-0.2, "m0,21600l@0@2@1@2,21600,21600x"),
       (0.4, "m0,0l@0@0@0@2,0,21600x"), (-0.4, "m21600,0l@1@0@1@2,21600,21600x")]

# The picture on each action button, as (shade, part): the paths Word draws as lines.
ICONS = {
    190: [(-0.2, "m@28@4l@33@4@33@10@28@10xm@31@25l@31@24@32@24@32@26x"), (-0.4, "m@3@9l@11@4@12@4xm@29@27l@30@27@30@10@29@10x")],
    191: [(-0.4, "m@33@27qy@3@9@40@27@39@4@37@29l@37@30@36@30@36@29qy@37@28@39@27@3@26@34@27xm@3@31qx@35@32@3@10@38@32@3@31x")],
    192: [(-0.4, "m@3@9qx@11@4@3@10@12@4@3@9x"),
          (0.4, "m@3@25qx@33@26@3@27@36@26@3@25xm@32@28l@32@29@34@29@34@30@32@30@32@31@37@31@37@30@35@30@35@28x")],
    193: [(-0.4, "m@11@9l@12@4@11@10x")],
    194: [(-0.4, "m@12@9l@11@4@12@10x")],
    195: [(-0.4, "m@11@9l@16@4@11@10xm@17@9l@12@9@12@10@17@10x")],
    196: [(-0.4, "m@12@9l@17@4@12@10xm@11@9l@16@9@16@10@11@10x")],
    197: [(-0.4, "m@12@21l@23@9@3@21@24@21@24@20qy@3@19l@25@19qx@26@20l@26@21@11@21@11@20qy@25@10l@3@10qx@22@20l@22@21x")],
    198: [(-0.2, "m@12@9l@12@10@13@10@13@14@15@9x"), (-0.4, "m@15@9l@15@14@13@14x")],
    199: [(-0.4, "m@11@21l@11@22@24@22@25@10@25@9@24@21x")],
    200: [(-0.4, "m@11@39l@11@44@31@44@32@43@33@43@33@47@35@47@35@45@36@45@38@46@12@46@12@41@38@41@37@42@35@42@35@41@34@40@32@40@31@39x")],
}

SHADES = {
    16: [(0.2, "m0@0l@0,0,21600,0@1@0x"), (-0.2, "m@1@0l21600,0,21600@2@1,21600x")],
    22: [(0.4, "m10800,qx0@1,10800@0,21600@1,10800,x")],
    53: [(-0.2, "m@4@11qy@3@12l@1@12qx@0@13@1@10l@4@10x"),
         (-0.2, "m@5@11qy@6@12l@8@12qx@9@13@8@10l@5@10x")],
    54: [(-0.2, "m@4@19qy@3@20l@1@20qx@0@21@1@10l@4@10x"),
         (-0.2, "m@5@19qy@6@20l@8@20qx@9@21@8@10l@5@10x")],
    65: [(-0.2, "m@0,21600l@3@5c@7@9@11@13,21600@0x")],
    84: RIM,
    96: [(-0.2, "m7340,6445qx6215,7570,7340,8695,8465,7570,7340,6445x"
                "m14260,6445qx13135,7570,14260,8695,15385,7570,14260,6445x")],
    97: [(-0.2, "m@5,qx@6@2@5@1@4@3@5@2l@6@2x"), (-0.2, "m@1@7qy@2,21600,0@7@2@0qx@3@8@2@7x")],
    102: [(-0.2, "ar0,0@23@3@22,0@26@17wa0@15@23@1@26@17@22@15x")],
    103: [(-0.2, "wr@22,0@21@3,0,0@24@16at@22@14@21@1@24@16,0@14x")],
    104: [(-0.2, "ar0@22@3@21,0,0@16@24wa@14@22@1@21@16@24@14,0x")],
    105: [(-0.2, "wr0,0@3@23,0@22@17@26at@15,0@1@23@17@26@15@22x")],
    189: RIM,
    **{kind: RIM + parts for kind, parts in ICONS.items()},
    98: [(-0.2, "m0@5qy@2@6@1@5@3@4@2@5l@2@6x"), (-0.2, "m@7@1qx21600@2@7,0@0@2qy@8@3@7@2x")],
}


# The text area of a type Word has an element for, and so writes no definition of.
AREAS = {3: "3163,3163,18437,18437"}


def shaded(line):
    """The same type with its shape filled a part at a time, and drawn after."""
    kind, paint, handles, formulas, path, *rest = line.split("|")
    parts = SHADES.get(int(kind))
    if int(kind) in AREAS:
        return "|".join([kind, paint, handles, formulas, path, "", AREAS[int(kind)]])
    if not parts:
        return line
    whole, lines = path.split("e", 1)
    # What is left is drawn over the parts, so none of it may be filled.
    lines = "e".join(line if "nf" in line or not line else line + "nf" for line in lines.split("e"))
    fills = "".join(f"{part}nse" for _, part in parts)
    path = f"{whole}nse{fills}{whole}nfe{lines}"
    shades = ",".join(["0", *(str(shade) for shade, _ in parts)])
    return "|".join([kind, paint, handles, formulas, path, shades, *rest[1:]])


if __name__ == "__main__":
    note = "# Generated by scripts/make_shape_presets.py. "
    with open(OUT + "presets.txt", "w", encoding="utf-8", newline="\n") as out:
        print(note + "ECMA-376 presetShapeDefinitions.xml.", *drawingml(sys.argv[1]), sep="\n", file=out)
    with open(OUT + "vml_presets.txt", "w", encoding="utf-8", newline="\n") as out:
        print(note + "The VML shape types, as Word states them.", *map(shaded, vml(*sys.argv[2:])), sep="\n", file=out)
