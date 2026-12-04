#!/usr/bin/env python3
"""Re-run each C24 `checkbox_caption` variant through the compare gate.

The C24 note in `progress.md` records what every variant read. This script
reproduces all of those runs in one command:

    scripts/c24_variants.py               # baseline, then every variant
    scripts/c24_variants.py straddle owner # just the ones named

Each variant writes its rule over the block after `let chosen = if
inside.is_empty() || !wide_widgets {` in `crates/pipeline/src/lib.rs`, builds
the CLI, runs the compare gate on `irs_f1040`, prints the gate lines and then
puts `lib.rs` back exactly as it was (the `sha1` is checked, and the CLI is
rebuilt from the restored file). Compare outfiles go to a temporary directory,
so the gate never writes a sidecar next to the input.

`straddle`, `owners` and `narrower` are the rules the note measured, and they
reproduce its figures. **`midpoint` is a hand reconstruction, not the note's
rule**: the rule that measured C24's 46/51 is not in the tree, this one grows
the box to the gaps' midpoints, and it reads 30/51 (agreement 100.0%, order
93.1%, four rows for 46 items). Its figures are not C24's, and must not be
quoted as the recorded midpoint rule.
"""

import argparse
import hashlib
import pathlib
import re
import signal
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
LIB = ROOT / "crates/pipeline/src/lib.rs"
DOC = "test-data/real/irs_f1040.pdf"
GOLDEN = "test-data/golden/docling"
BINARY = ROOT / "target/debug/pdfextractor-cli"
HEADER = "    let chosen = if inside.is_empty() || !wide_widgets {\n"
TAIL = "    } else {\n        inside\n    };\n"

CAPTIONS = re.compile(r"checkbox_unselected (\d+)/(\d+), ")
AGREEMENT = re.compile(r"agreement ([\d.]+)%, order ([\d.]+)% of (\d+) pair\(s\)")
PLACED = re.compile(
    r"form line\(s\) placed: (\d+) row\(s\) for (\d+) item\(s\)"
    r" → (\d+) row\(s\) for (\d+) item\(s\)"
)


def indent(text):
    return "".join("    " + line if line.strip() else line for line in text.splitlines(True))


def straddle(header, walk):
    return (
        header
        + """        let height = rect[3] - rect[1];
        let straddle: Vec<usize> = (0..spans.len())
            .filter(|index| {
                let span = &spans[*index];
                let y = (span.bbox[1] + span.bbox[3]) / 2.0;
                y >= rect[1] - 2.5
                    && y <= rect[3] + 2.5
                    && span.font_size <= height * 1.15
                    && span.bbox[0] <= rect[0] + 0.5
                    && span.bbox[2] >= rect[2] - 0.5
            })
            .collect();
        if straddle.is_empty() {
"""
        + indent(walk)
        + """        } else {
            let mut straddle = straddle;
            straddle.sort_by(|a, b| spans[*a].bbox[0].total_cmp(&spans[*b].bbox[0]));
            straddle
        }
"""
        + TAIL
    )


def midpoint(header, walk):
    return (
        header
        + """        let height = rect[3] - rect[1];
        let mut top = rect[1];
        let mut bottom = rect[3];
        for other in checkboxes {
            if other.rect[3] <= rect[1] {
                top = top.min((rect[1] + other.rect[3]) / 2.0);
            } else if other.rect[1] >= rect[3] {
                bottom = bottom.max((rect[3] + other.rect[1]) / 2.0);
            }
        }
        let mut chosen: Vec<usize> = (0..spans.len())
            .filter(|index| {
                let span = &spans[*index];
                let y = (span.bbox[1] + span.bbox[3]) / 2.0;
                y >= top
                    && y <= bottom
                    && span.font_size <= height * 1.15
                    && span.bbox[0] < rect[2]
                    && span.bbox[2] > rect[0]
            })
            .collect();
        chosen.sort_by(|a, b| spans[*a].bbox[0].total_cmp(&spans[*b].bbox[0]));
        chosen
"""
        + TAIL
    )


def owners(header, walk):
    return (
        header
        + """        // Each run belongs to the nearest box only.
        let distance = |span: &LayoutSpan, other: &pdfextractor_pdf_parser::PageCheckbox| {
            if span.bbox[2] <= other.rect[0] {
                other.rect[0] - span.bbox[2]
            } else if span.bbox[0] >= other.rect[2] {
                span.bbox[0] - other.rect[2]
            } else {
                0.0
            }
        };
        let height = rect[3] - rect[1];
        let mut chosen: Vec<usize> = (0..spans.len())
            .filter(|index| {
                let span = &spans[*index];
                let y = (span.bbox[1] + span.bbox[3]) / 2.0;
                if y < rect[1] - 2.5 || y > rect[3] + 2.5 || span.font_size > height * 1.15 {
                    return false;
                }
                let nearest = checkboxes
                    .iter()
                    .filter(|other| other.rect[1] < span.bbox[3] && other.rect[3] > span.bbox[1])
                    .map(|other| distance(span, other))
                    .fold(f64::INFINITY, f64::min);
                distance(span, checkbox) <= nearest
            })
            .collect();
        chosen.sort_by(|a, b| spans[*a].bbox[0].total_cmp(&spans[*b].bbox[0]));
        chosen
"""
        + TAIL
    )


def narrower(header, walk):
    return (
        """    let wider_than_tall = rect[2] - rect[0] > rect[3] - rect[1];
    let chosen = if inside.is_empty() || !(wide_widgets && wider_than_tall) {
"""
        + walk
        + TAIL
    )


VARIANTS = {
    "straddle": straddle,
    "midpoint": midpoint,
    "owners": owners,
    "narrower": narrower,
}


def build():
    subprocess.run(["cargo", "build", "-p", "pdfextractor-cli"], cwd=ROOT, check=True)


def compare(outfile):
    return subprocess.run(
        [
            str(BINARY), "--compare", GOLDEN, "-i", DOC, "--ocr", "never",
            "-o", str(outfile),
        ],
        cwd=ROOT,
        check=False,
        capture_output=True,
        text=True,
    )


def record(name, run, outfile):
    print(f"== {name}")
    if name == "midpoint":
        # The run is the script's reconstruction, not the note's rule, and its
        # figures sit right below: say so where they are printed.
        print("    warning: a reconstruction, not C24's recorded rule — these figures are not the note's 46/51")
    for line in (run.stdout + "\n" + run.stderr).splitlines():
        if "irs_f1040.pdf:" in line and "compare:" in line:
            print("   ", line.strip())
    if run.returncode and not outfile.exists():
        print(f"    gate exited {run.returncode} without an outfile")
        return
    text = (run.stdout + "\n" + run.stderr).replace("\n", " ")
    recall = CAPTIONS.search(text)
    agreement = AGREEMENT.search(text)
    placed = PLACED.search(text)
    print(
        "    recall", recall.group(1) + "/" + recall.group(2) if recall else "?",
        "· agreement", agreement.group(1) if agreement else "?",
        "· order", agreement.group(2) if agreement else "?",
        "· pairs", agreement.group(3) if agreement else "?",
        "· placed", "/".join(placed.groups()) if placed else "?",
    )


def backup_path(original):
    """The backup's path: its name carries the `sha1` it must restore."""
    return LIB.with_name(f"{LIB.name}.c24-{hashlib.sha1(original).hexdigest()}.orig")


def recover():
    """Finish a restore that a killed run left behind, then drop the backup.

    A `SIGKILL` cannot be caught, so the backup is what says the tree may be
    patched: it is checked against the `sha1` in its own name before it is
    trusted, and a mismatch is left in place, named.
    """
    for stale in LIB.parent.glob(f"{LIB.name}.c24-*.orig"):
        data = stale.read_bytes()
        value = hashlib.sha1(data).hexdigest()
        named = stale.name.split(".c24-", 1)[1].removesuffix(".orig")
        if value != named:
            print(f"leaving {stale.name}: its sha1 does not match its name", file=sys.stderr)
            continue
        LIB.write_bytes(data)
        stale.unlink()
        print(f"recovered {LIB} from {stale.name}", file=sys.stderr)


def install_restorer(original):
    """Put `lib.rs` back when the run is interrupted, and verify the `sha1`.

    The original is saved beside the file before the first patch; a SIGINT,
    SIGTERM or SIGHUP renames it back, and `main`'s `finally` does the same for
    a run that ends normally. A `SIGKILL` cannot be caught, which is why the
    backup's name carries its `sha1`: the next run's [`recover`] finishes the
    job, and a backup that does not match its own name is refused.
    """
    state = {"restored": False, "signalled": False}
    saved = backup_path(original)

    def restore():
        if state["restored"]:
            return
        state["restored"] = True
        if saved.exists():
            LIB.write_bytes(saved.read_bytes())
            saved.unlink(missing_ok=True)
        else:
            LIB.write_bytes(original)
        expected = hashlib.sha1(original).hexdigest()
        value = hashlib.sha1(LIB.read_bytes()).hexdigest()
        if value == expected:
            print(f"lib.rs restored ({value[:12]})", file=sys.stderr)
        else:
            print(f"lib.rs NOT restored: {value} != {expected}", file=sys.stderr)

    def interrupted(signum, _frame):
        print(f"signal {signum}: stopping, the tree comes back first", file=sys.stderr)
        state["signalled"] = True
        restore()
        raise SystemExit(128 + signum)

    for name in ("SIGINT", "SIGTERM", "SIGHUP"):
        signal.signal(getattr(signal, name), interrupted)
    return restore, lambda: saved.write_bytes(original), state


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "variants", nargs="*", metavar="variant",
        help="baseline, or straddle, owners or narrower (the note's rules), or "
        "midpoint (a hand reconstruction, not the note's 46/51); "
        "default: all, after the unpatched baseline",
    )
    parser.epilog = (
        "midpoint is a reconstruction, not the rule C24 recorded: the rule that "
        "measured 46/51 is not in the tree, this script's reads 30/51, and its "
        "figures are not the note's."
    )
    args = parser.parse_args(argv)
    unknown = set(args.variants) - {"baseline", *VARIANTS}
    if unknown:
        parser.error(f"unknown variant(s): {', '.join(sorted(unknown))}")

    # A run that was killed outright (SIGKILL, a powered-off machine) leaves
    # its backup beside the file: restore it before measuring anything.
    recover()
    original = LIB.read_bytes()
    phase0 = hashlib.sha1(original).hexdigest()
    restore, save, state = install_restorer(original)
    header = HEADER.encode()
    tail = TAIL.encode()
    start = original.index(header)
    stop = original.index(tail, start) + len(tail)
    walk = original[start + len(header):stop - len(tail)].decode()

    chosen = args.variants or ["baseline"] + list(VARIANTS)
    try:
        with tempfile.TemporaryDirectory(prefix="c24-") as tmp:
            for name in chosen:
                rule = VARIANTS.get(name)
                if name == "baseline":
                    LIB.write_bytes(original)
                else:
                    save()
                    LIB.write_bytes(
                        original[:start]
                        + rule(HEADER, walk).encode()
                        + original[stop:]
                    )
                build()
                run = compare(pathlib.Path(tmp) / f"{name}.json")
                record(name, run, pathlib.Path(tmp) / f"{name}.json")
    finally:
        restore()
        # A cancelled run is not rebuilt: the tree is verified restored, and
        # the next run builds from it.
        if not state["signalled"]:
            build()
        restored = hashlib.sha1(LIB.read_bytes()).hexdigest()
        print("lib.rs restored:", "identical" if restored == phase0 else "CHANGED")
        if restored != phase0:
            sys.exit(1)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
