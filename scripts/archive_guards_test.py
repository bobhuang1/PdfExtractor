#!/usr/bin/env python3
"""Check the three guards in the release workflow's archive step.

The `finalize` job extracts the Linux archive, runs `--version` and OCRs the
invoice photo. This script runs that step's own script against three fake
release asset sets, with only the `apt-get` lines removed. Each set holds both
the Linux and the macOS `tar.gz`, as a release does, so an extraction that
reaches for `dist/*.tar.gz` fails here instead of on the tag:

* no `tessdata/eng.traineddata` — the step must refuse the archive;
* `--version` naming another version than the tag — the step must refuse it;
* the right version and tessdata — the step must pass, and the OCR must see
  `TESSDATA_PREFIX` unset.

Needs PyYAML (`python3 -m pip install pyyaml`). Run it from anywhere:

    python3 scripts/archive_guards_test.py
"""

import os
import pathlib
import re
import subprocess
import sys
import tarfile
import tempfile

import yaml

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORKFLOW = ROOT / ".github" / "workflows" / "release.yml"
STEP = "The archive runs outside the tree"
TAG = "v0.9.9"

BINARY = """#!/bin/sh
if [ "$1" = "--version" ]; then echo "pdfextractor-cli {version}"; exit 0; fi
out=""; prev=""
for a in "$@"; do [ "$prev" = "-o" ] && out="$a"; prev="$a"; done
mkdir -p "$out"
printf 'ACME SUPPLIES\\nInvoice 12345\\n' > "$out/01_flat.md"
printf 'TESSDATA_PREFIX=%s\\n' "${{TESSDATA_PREFIX-<unset>}}" > "$MARKER_FILE"
"""


def step_script() -> str:
    spec = yaml.safe_load(WORKFLOW.read_text())
    steps = [s for s in spec["jobs"]["finalize"]["steps"] if s.get("name") == STEP]
    if len(steps) != 1:
        raise SystemExit(f"{WORKFLOW} has {len(steps)} '{STEP}' steps, not one")
    # The workflow installs the Tesseract runtime; the fake archives need none.
    return "\n".join(l for l in steps[0]["run"].splitlines() if "apt-get" not in l) + "\n"


def check_actions() -> list[str]:
    """Every local action the workflow calls must resolve and be well formed."""
    problems = []
    spec = yaml.safe_load(WORKFLOW.read_text())
    refs = sorted(
        {
            step["uses"]
            for job in spec["jobs"].values()
            for step in job["steps"]
            if str(step.get("uses", "")).startswith("./.github/actions/")
        }
    )
    for ref in refs:
        path = ROOT / ref / "action.yml"
        if not path.is_file():
            problems.append(f"{ref} has no action.yml")
            continue
        try:
            action = yaml.safe_load(path.read_text())
        except yaml.YAMLError as error:
            problems.append(f"{path} is not YAML: {error}")
            continue
        if action.get("runs", {}).get("using") != "composite":
            problems.append(f"{path} is not a composite action")
            continue
        steps = action["runs"].get("steps", [])
        ids = {step["id"] for step in steps if step.get("id")}
        for index, step in enumerate(steps):
            if "run" not in step:
                continue
            if not step.get("shell"):
                problems.append(f"{path} step {index} has no shell")
            else:
                script = pathlib.Path(tempfile.mkstemp(suffix=".sh")[1])
                script.write_text(step["run"] + "\n")
                checked = subprocess.run(["bash", "-n", str(script)], capture_output=True, text=True)
                script.unlink()
                if checked.returncode != 0:
                    problems.append(f"{path} step {index} is not valid shell: {checked.stderr.strip()}")
        for name, output in (action.get("outputs") or {}).items():
            for used in re.findall(r"steps\.([A-Za-z0-9_-]+)\.outputs", str(output.get("value", ""))):
                if used not in ids:
                    problems.append(f"{path} output {name} names step '{used}', which has no id")
    return problems


def run_case(work: pathlib.Path, name: str, version: str, tessdata: bool):
    case = work / name
    package = case / "tree" / "pkg"
    (package / "tessdata").mkdir(parents=True)
    (case / "dist").mkdir()
    (case / "ws" / "test-data" / "photos").mkdir(parents=True)
    (case / "marker").mkdir()

    binary = package / "pdfextractor-cli"
    binary.write_text(BINARY.format(version=version))
    binary.chmod(0o755)
    if tessdata:
        (package / "tessdata" / "eng.traineddata").write_bytes(b"x")
    (case / "ws" / "test-data" / "photos" / "01_flat.png").write_bytes(b"")

    for target, top in (("x86_64-unknown-linux-gnu", "pkg"), ("aarch64-apple-darwin", "pkg-mac")):
        archive = case / "dist" / f"pdfextractor-cli-{TAG}-{target}.tar.gz"
        with tarfile.open(archive, "w:gz") as tar:
            tar.add(package, arcname=top)

    env = dict(
        os.environ,
        GITHUB_REF_NAME=TAG,
        GITHUB_WORKSPACE=str(case / "ws"),
        TESSDATA_PREFIX="/nonexistent",
        MARKER_FILE=str(case / "marker" / "prefix.txt"),
    )
    done = subprocess.run(
        ["bash", str(work / "step.sh")], cwd=case, env=env, capture_output=True, text=True
    )
    marker = case / "marker" / "prefix.txt"
    return done.returncode, done.stdout + done.stderr, marker.read_text() if marker.exists() else ""


def main() -> int:
    script = step_script()
    print("--- actions")
    problems = check_actions()
    if problems:
        print(f"    {len(problems)} problem(s) with the local actions; see the verdict")
    else:
        print("    every local action the workflow calls resolves and is well formed")
    with tempfile.TemporaryDirectory(prefix="archive-guards-") as raw:
        work = pathlib.Path(raw)
        (work / "step.sh").write_text(script)
        cases = {
            "no tessdata": ("0.9.9", False),
            "wrong version": ("0.8.0", True),
            "passes": ("0.9.9", True),
        }
        results = {}
        for label, (version, tessdata) in cases.items():
            code, output, marker = run_case(work, label.replace(" ", "-"), version, tessdata)
            results[label] = (code, output, marker)
            print(f"--- {label}: exit {code}")
            for line in output.strip().splitlines():
                print(f"    {line}")
            if marker:
                print(f"    marker: {marker.strip()}")

    if results["no tessdata"][0] == 0 or "no tessdata" not in results["no tessdata"][1]:
        problems.append("an archive without tessdata was not refused")
    refused = f"not pdfextractor-cli {TAG[1:]}"
    if results["wrong version"][0] == 0 or refused not in results["wrong version"][1]:
        problems.append("an archive naming another version was not refused")
    if results["passes"][0] != 0:
        problems.append("the correct archive did not pass")
    if results["passes"][2].strip() != "TESSDATA_PREFIX=<unset>":
        problems.append("the OCR process still saw TESSDATA_PREFIX")

    print("--- verdict")
    if problems:
        print("\n".join(problems))
        return 1
    print("all three guards behave as the step states")
    return 0


if __name__ == "__main__":
    sys.exit(main())
