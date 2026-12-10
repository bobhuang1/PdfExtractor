# A4 — the release rehearsal, as a checklist

*For the owner to run; this document only states the commands and what to look at. Written
2026-12-02 and refreshed 2026-12-10 — workspace version **0.3.0**, toolchain **1.99.0**
(`rust-toolchain.toml`), release targets `x86_64-pc-windows-msvc` and `aarch64-apple-darwin`.*

## What each leg actually proves

| Leg | Proves | Cannot prove |
|---|---|---|
| The suite on a Windows host, `--no-default-features` | every test that does not need Tesseract runs on Windows, plus clippy and rustfmt — the platform `test.yml` never runs (both its jobs are `ubuntu-24.04`) | anything about OCR, and nothing about the *release* build (that one links Tesseract) |
| The vcpkg build on Windows | the released Windows zip's path: vcpkg Tesseract, DLLs beside the exe, OCR on | the suite under OCR (the Windows suite is deliberately the no-OCR one) |
| The macOS leg from a `v*` tag | the release builds, bundles and publishes on macOS with Homebrew's Tesseract | that any test passes on macOS — the release workflow runs **no tests at all**, and no workflow runs a macOS suite |

Signing is in neither leg: the identities are not in this repository, the artifacts stay
unsigned, and the release notes say Gatekeeper and SmartScreen will ask. That is the
documented state, not a failure to investigate.

## The rehearsal of 2026-12-10 (`workflow_dispatch` at `3cee20b`)

One dispatch of `release.yml` ran at `3cee20b`
([run 48452900170](https://github.com/bobhuang1/PdfExtractor/actions/runs/48452900170)).
It published nothing, as expected: a dispatch skips `draft` and `finalize`, and the upload
steps run only for a tag. The packages were built and discarded.

| Job | Result | Time |
|---|---|---|
| `the draft release` | skipped (dispatch, not a tag) | — |
| `the suite at the tag` | **failed** | 4m31s |
| `the command line · x86_64-unknown-linux-gnu` | passed | 4m13s |
| `the command line · aarch64-apple-darwin` | passed | 6m53s |
| `the command line · x86_64-pc-windows-msvc` | passed | 20m17s |
| `the window · x86_64-unknown-linux-gnu` | passed | 7m44s |
| `the window · aarch64-apple-darwin` | passed | 15m23s |
| `the window · x86_64-pc-windows-msvc` | passed | 37m24s |
| `the release` | skipped (it needs `draft`) | — |

Every build leg passed on all three systems. One job failed: the suite. Total wall time
was 37m29s.

### Why the gate failed

`the suite at the tag` ran the workspace suite and reported two failures, both in
`crates/cli/tests/docling_golden_test.rs`:

- `every_corpus_document_conforms_to_the_docling_schema`: 22 pictures had no `dpi` — 15 in
  `FloatingPictures`, 5 in `testPictures`, 2 in `two_images`. Docling needs `dpi` on every
  image.
- `our_output_agrees_with_real_docling_conversions`: on `FloatingPictures`, our reading gave
  `paragraph` to `Heading 1`, `Heading 2` and `Heading 3`, where Docling gives
  `section_header` at level 1, 2 and 3.

Both were defects in the built-in `.doc` reader, not in the workflow:

- Commit `b474396` made a `.doc` picture carry the OfficeArt blip. The `.doc` pipeline passes
  no size in points, so `describe_image` left `dpi` empty. The DOCX path always has a size,
  so only `.doc` files were affected.
- Commits `86401c1` and `9a435ee` read a paragraph's style. The lookup put the `CHPX` and
  `PAPX` file offsets in the piece table's space, where 8-bit text is counted twice. An FKP
  stores byte offsets. `FloatingPictures` is written in 8-bit text, so every paragraph
  matched the wrong run and read style 0 (`Normal`).

### Why the local gate did not see it

This machine has LibreOffice at `/usr/bin/soffice`. The pipeline bridges a legacy `.doc`
through LibreOffice to DOCX when it can, so the local gate read `FloatingPictures` as DOCX,
with headings and picture sizes, and was green. CI has no LibreOffice and takes the
built-in reader. The same two failures had already shown at `e3dac77` in run 48389587552,
before this round's workflow changes.

Reproduce without the bridge, and without CI minutes:

```bash
PDFE_SOFFICE=/nonexistent PDFE_CACHE_DIR=$(mktemp -d) DOCLING_SKIP_ORACLE=1 \
  cargo test -p pdfextractor-cli --locked --test docling_golden_test -- --nocapture
```

### The fix and the guard

Both defects are fixed in the working tree. A picture with no stated size gets 72 dpi, the
value Docling gives these documents. The style lookup now compares the FKP's byte offset
with the piece's byte offset. Both tests pass with the bridge off, and the corpus ratchet
still passes, so no held number fell.

The golden test's own conversions now name a bridge that is not there
(`PDFE_SOFFICE=/nonexistent/soffice`), so the schema and comparison tests hold the built-in
reader on every machine: in `--full`, in the CI gate and on a developer's laptop alike.
`scripts/test.sh --full` also runs `cargo fmt --all --check` before the workspace suite. That
step is there because the same push failed `fmt.yml` on one line of `crates/ui/src/diff.rs`,
which no local gate had checked.

The fix is pushed: `c8f88a7..c3467bc` on `origin/main`, at the owner's request. The push ran the
formatting, clippy, compare and test gates, and all passed. The test gate runs the same suite the
tag's `gate` job runs (`DOCLING_SKIP_ORACLE=1`, `OMP_THREAD_LIMIT=1`), so the bridge-off reader held
there too. No workflow was dispatched to prove it.

`v0.3.0` is tagged on `e3aaad4` and published at
https://github.com/bobhuang1/PdfExtractor/releases/tag/v0.3.0. The run's nine jobs passed, including
the `gate` job that failed in the rehearsal this document records.

## Decide first which macOS check you are doing

| Way | What runs | Publishes | Cost |
|---|---|---|---|
| A Mac you can log into | `cargo test --workspace --locked` (OCR on), the release build, `otool`, an OCR smoke run | nothing | your time |
| `gh workflow run release.yml --ref <branch>` | all three CLI legs and all three window legs, no draft, no uploads, no finalize | nothing | the same minutes as a release |
| `git push` a `v*` tag | everything, then `finalize` publishes | yes | the same minutes |

Do them in that order when you can; each one catches a different class of failure. The local
Mac run is the only one that tests the suite on macOS, and it is the one that costs no CI
minutes.

## Before either leg, on the commit you intend to release

```bash
git status --short                      # empty
git rev-parse HEAD                      # write this down: it is the rehearsal's subject
rustc -V && cargo -V                    # expect 1.99.0: rust-toolchain.toml pins it
version=$(awk -F'"' '/^\[workspace.package\]/{p=1} p && /^version/{print $2; exit}' Cargo.toml)
grep -q "\"version\": \"$version\"" crates/ui/tauri.conf.json && echo "both say $version"
git ls-files --eol | grep -c 'w/crlf'   # expect 0: text checks out as LF
```

The last line is the Windows history, not paranoia: the golden suites once failed on Windows
only because `core.autocrlf=true` turned byte-exact goldens into CRLF. `.gitattributes` now
checks text out as LF everywhere; if that count is non-zero, fix the checkout before reading
any failure as a defect.

## Windows

### W0a — the compile-only pre-flight, before a host is booked

The Windows configuration is compiled here, on any Linux or macOS host, against the
MSVC target. It links nothing, so no Visual Studio is needed; it compiles every
target and every `cfg(windows)` block, which is where a Windows-only compile break
shows up:

```bash
rustup target add x86_64-pc-windows-msvc
cargo check --workspace --all-targets --no-default-features \
  --target x86_64-pc-windows-msvc --locked
```

Exit 0 means W1 starts from code that compiles. It says nothing about behaviour: a
test can still fail on Windows, and W1 remains the run that decides.

### W0 — what the host needs

Windows 10/11 x64, Git for Windows (run **Git Bash** — the suite and the scripts assume bash
and LF), the **Visual Studio Build Tools** C++ workload (`*-msvc` cannot link without it), and
rustup (the pinned toolchain installs itself on first `cargo`). Nothing else for the suite: no
Tesseract, no Leptonica, no libclang, no LibreOffice, no vcpkg. Python 3 is needed only if you
want the Docling oracle (W1b); LLVM and vcpkg only for the release build (W2).

### W1 — the suite (the ask)

```bash
cd /c/path/to/PdfExtractor
cargo test --workspace --locked --no-default-features --no-fail-fast 2>&1 | tee windows-suite.log
echo "EXIT=${PIPESTATUS[0]}"
```

Why this exact command:

- `--no-default-features` because OCR is the default feature and needs libtesseract, Leptonica
  and libclang, which a plain Windows host has not got. The last Windows run used this command;
  OCR-dependent tests are compiled out or report `ignored`, and that is the correct outcome, not
  a skip to hide.
- `--no-fail-fast` so one failure does not hide the rest — the whole point of the run is the
  complete list.
- **Not** `scripts/test.sh`: it always passes `--locked` and no feature flags, so on Windows it
  would try to build OCR. Use it on Linux; use cargo here.

**Pass is exit 0 with `0 failed`.** Do not compare the passed total with the Linux 1,517 (of
1,518): OCR is off, so the number is lower by construction. Record it instead.

Capture: `rustc -V`, the commit, the exit status, every `test result:` line, and the names of
tests that report `ignored` or print a `SKIPPED` line (the Works bridge prints one when
`PDFE_WORKS_SAMPLES` is unset, and the German scan one when `deu.traineddata` is missing).

### W1b — the Docling oracle, chosen in so many words

`docling_core_accepts_our_documents` **fails rather than passing silently** when no oracle can
load `docling-core`. That is deliberate, so the run must say which of the two it is:

```bash
# full: the pinned oracle, exactly the version the references were made with
python -m venv "$HOME/.venvs/pdfextractor-docling"
"$HOME/.venvs/pdfextractor-docling/Scripts/pip" install 'docling-core==2.101.1'
DOCLING_PY="$HOME/.venvs/pdfextractor-docling/Scripts/python.exe" \
  cargo test --workspace --locked --no-default-features --no-fail-fast

# or schema-only, said out loud
DOCLING_SKIP_ORACLE=1 cargo test --workspace --locked --no-default-features --no-fail-fast
```

Record which one ran. With the full oracle, the corpus comparison is inside the suite; without
it, W1c is the only ratchet.

### W1c — the corpus ratchet, as its own run

```bash
cargo run --locked --release -p pdfextractor-cli -- \
  --input test-data/real --output "$TEMP/gate" --ocr never --parallel 4 \
  --compare test-data/golden/docling
```

Expect exit 0, a per-document table with every held document at or above its ratchet, and the
four `.doc` documents reported as not held (no LibreOffice). Capture the table; a drop names
the document and the percentage, and is the one thing in this checklist that is a real
regression rather than an environment problem.

### W1d — lints, as the gates run them

```bash
cargo clippy --workspace --all-targets --locked --no-default-features -- -D warnings
cargo fmt --all --check
```

Both exit 0. These are the same two commands `clippy.yml` and `fmt.yml` run, so a green pair
here is the local equivalent of those gates.

### W2 — the release build the suite cannot cover (recommended)

`--no-default-features` never links Tesseract; the released Windows zip does. This is the only
check of that path short of the tag. One-time setup, in PowerShell as administrator:

```powershell
winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools"
winget install LLVM.LLVM
git clone https://github.com/microsoft/vcpkg C:\vcpkg
C:\vcpkg\bootstrap-vcpkg.bat
C:\vcpkg\vcpkg.exe install tesseract:x64-windows
```

Then, in Git Bash:

```bash
export VCPKG_ROOT=/c/vcpkg
export LIBCLANG_PATH="/c/Program Files/LLVM/bin"
export VCPKGRS_DYNAMIC=1     # vcpkg-rs otherwise wants x64-windows-static-md and fails
cargo build --locked --release -p pdfextractor-cli
```

Assemble what the archive carries and run it (the tessdata download is the workflow's pinned
commit and hash):

```bash
mkdir -p target/package-tessdata package/tessdata
curl -fsSL "https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/923915d4ced2a7235221788285785a29c4a42d4a/eng.traineddata" \
  -o target/package-tessdata/eng.traineddata
echo "7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2  target/package-tessdata/eng.traineddata" | sha256sum -c -
cp target/release/pdfextractor-cli.exe package/
cp /c/vcpkg/installed/x64-windows/bin/*.dll package/
cp target/package-tessdata/eng.traineddata package/tessdata/

cd package
./pdfextractor-cli.exe --version            # "pdfextractor-cli 0.3.0"
./pdfextractor-cli.exe -i ../test-data/photos/01_flat.png -o ../out --ocr always --to md
grep -E "ACME SUPPLIES|Invoice 12345" ../out/01_flat.md
```

The grep is the point: the archive's OCR works from the tessdata beside the binary, with no
Tesseract install and no `TESSDATA_PREFIX`. Record the DLL list (`ls *.dll`); the workflow
copies `installed/x64-windows/bin/*.dll`, so a static-looking install that produced no DLLs is
exactly the release bug this step exists to catch.

### W3 — reading a Windows failure

| What you see | What it means | What to do |
|---|---|---|
| `link.exe not found`, `MSVC toolchain not found` | Build Tools C++ workload missing | install it; re-run |
| `Unable to find libclang` / `libclang.dll` | only the OCR build needs LLVM | W2 only; the suite does not |
| `package leptonica is not installed for vcpkg triplet x64-windows-static-md` | `VCPKGRS_DYNAMIC=1` not exported | export it for the build |
| `--version` fails at once with a DLL-not-found error (0xC0000135) | a DLL is not beside the exe | copy `installed/x64-windows/bin/*.dll`; list them |
| byte-exact golden mismatch, diff shows `\r\n` | CRLF checkout, not a code defect | check `core.autocrlf`, re-checkout; `.gitattributes` should have prevented it |
| `docling_core_accepts_our_documents` fails with no oracle | expected without `DOCLING_PY` | W1b: install the oracle or set `DOCLING_SKIP_ORACLE=1` |
| `documentation_test` fails | it prints the documented count and the listed one | update the documented number to the run's own features, then re-run |
| a path/space error on a temp path | Windows temp paths can carry a space; this class appeared once before | read the assertion: it names the path |
| an OCR test reports `ignored` | correct without the feature | record the number, move on |
| anything else | a defect | keep the `--no-fail-fast` list, the target name and the assertion text |

## macOS

### M0 — if a Mac is at hand, run the suite there first

No workflow has ever run a test on macOS, so this is the only place it happens. It needs
Homebrew, the Xcode command-line tools, and the pinned toolchain (rustup installs that itself):

```bash
brew install tesseract pkg-config
cargo test --workspace --locked --no-fail-fast 2>&1 | tee macos-suite.log
echo "EXIT=${PIPESTATUS[0]}"
```

OCR is on here, so this is a directly comparable run to Linux's 1,517 passed of 1,518 — same
targets, same tests, one platform apart. Set `DOCLING_PY` the way `test-data/golden/README.md` describes
(`pip install 'docling-core==2.101.1'`) or pass `DOCLING_SKIP_ORACLE=1`, and record which.
Then the lints:

```bash
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check
```

Any failure here is the most valuable finding in this checklist: it is a platform defect that
no CI leg would ever report.

### M1 — what the tag runs, in order

`draft` (creates the draft release from `docs/release-notes-v<tag>.md`, `--verify-tag`) →
`gate` (the workspace suite at the tag, in parallel with the builds) → `cli` matrix
(`ubuntu-24.04`, `windows-latest`, `macos-latest`) → `window` matrix (deb+AppImage, msi, dmg)
→ `finalize` (tag/version agreement, `VERSION` inside every archive, the Linux archive
extracted in a clean directory and its OCR run on the invoice photo, `SHA256SUMS.txt`,
publish). `finalize` needs all four earlier jobs, so a failed leg or a package that cannot run
leaves the release a draft.
The toolchain is read from `rust-toolchain.toml` on every leg, and every build is `--locked`.
Tesseract comes from apt on Linux, vcpkg on Windows and `brew install tesseract pkg-config` on
macOS. The macOS target is **aarch64 only**; an Intel Mac cannot run the artifact.

### M2 — pre-flight, before spending a single minute

```bash
version=$(awk -F'"' '/^\[workspace.package\]/{p=1} p && /^version/{print $2; exit}' Cargo.toml)
tag="v$version"
grep -q "\"version\": \"$version\"" crates/ui/tauri.conf.json && echo "config says $version"
git status --short        # empty
git log -1 --oneline      # is this the commit you mean to publish?
git tag -l "$tag"         # must print nothing: a re-used tag is a different release
```

The workflow refuses to publish when the tag, `Cargo.toml` and `tauri.conf.json` disagree, and
`gh release create --verify-tag` refuses a tag that is not on the remote. Both refusals are
cheap here and expensive after the builds have run.

### M3 — the tag

```bash
git tag -a "$tag" -m "PDF Extractor $tag"
git push origin "$tag"
```

Pushing the tag is the publish authorization: `finalize` sets the release non-draft when it
passes. Use `gh workflow run release.yml --ref <branch>` instead if you want the builds without
the publish; that path skips `draft`, both upload steps and `finalize`.

### M4 — what to capture, job by job

| Job | Green means | Capture |
|---|---|---|
| `draft` | a draft release exists for the tag, with the notes from `docs/release-notes-v<tag>.md` | release URL |
| `the command line · aarch64-apple-darwin` | the tar.gz uploaded | asset name and size; `tar -tzf` lists the binary, `README.md`, `VERSION`, `tessdata/eng.traineddata` |
| `the window · aarch64-apple-darwin` | the dmg built and uploaded; the bundler resolved `bundle.resources` (a missing release binary fails here, by design) | asset name and size |
| `gate` | the suite passes at the tag (`DOCLING_SKIP_ORACLE=1`) | passed / failed / ignored counts |
| `finalize` | version agreement, `VERSION` inside every archive, the Linux archive's OCR reads `ACME SUPPLIES` and `Invoice 12345`, checksums, release published | `SHA256SUMS.txt`, the smoke run's output |
| every job | — | its duration and the total wall time, for the next rehearsal |

### M5 — verify the artifacts on a Mac

```bash
tag=v0.3.0
mkdir -p dist-rehearsal && cd dist-rehearsal
gh release download "$tag"          # from inside the clone: gh infers the repository
shasum -a 256 -c SHA256SUMS.txt

tar -xzf pdfextractor-cli-$tag-aarch64-apple-darwin.tar.gz
cd pdfextractor-cli-$tag-aarch64-apple-darwin
./pdfextractor-cli --version                      # pdfextractor-cli 0.3.0

# The link that the release notes depend on: Homebrew's Tesseract, not a Cellar build path.
otool -L ./pdfextractor-cli | grep -Ei 'tesseract|lept'

./pdfextractor-cli -i /path/to/scan.pdf -o "$PWD/out" --ocr always --to md
head -20 out/scan.md                              # text, not empty pages
```

`otool` is the check that matters most on macOS: `/opt/homebrew/opt/tesseract/lib/libtesseract.5.dylib`
is the stable spelling, while a `/opt/homebrew/Cellar/tesseract/<version>/...` path breaks the
moment `brew upgrade tesseract` moves the Cellar. Either way, a machine without Homebrew's
Tesseract cannot run this binary — that is stated in the release notes and is the reason the
macOS artifact is the one needing an install.

For the dmg: open it, drag the app out, launch it, convert one file. The Gatekeeper prompt is
expected; `codesign -dv` on the app naming no authority and `spctl -a -vv` refusing are both the
documented state. Drive that one by hand — a headless check cannot see a launch prompt.

### M6 — reading a macOS failure

| What you see | What it means | What to do |
|---|---|---|
| `leptonica-sys` fails: `environ.h: unknown type name 'atomic_int'` | a Leptonica newer than the bindings can express (this is why Linux is pinned to `ubuntu-24.04`) | build against the 1.82 the OCR floors were measured with, or regenerate the bindings deliberately in a separate change |
| `dyld: Library not loaded: /opt/homebrew/opt/tesseract/...` | Tesseract not installed on that Mac | `brew install tesseract`; the notes say so |
| `tauri build` fails: resource `../../target/release/pdfextractor-cli` not found | the CLI was not built before bundling | build the CLI first; the workflow does |
| `tauri build` fails on signing/notarization | signing must stay off while keys are absent | check `tauri.conf.json` claims no identity |
| `finalize`: "tag vX does not name the workspace version" | tag and version disagree | bump the version and tag again; do not edit a tag that already has a release |
| `finalize`: a `VERSION` inside a tar.gz names another version | a stale artifact in the draft | delete that asset and re-run the leg |
| `brew install tesseract` fails (network, rate limit) | runner problem, not code | re-run that job only |
| the dmg leg is green but the app will not launch | bundling succeeded, runtime did not | that is a real finding: capture the console message and the `otool` output |

## The record to leave

Append one section to `progress.md` under A4 with: the commit, host (Windows version and arch,
macOS version and arch), `rustc -V`, the exact command, exit status, and the three counts
(passed / failed / ignored) plus the names of skipped tests; then for the tag: tag name, run
URL, per-job durations, asset names and sizes, the `otool -L` line, the smoke-run output, and
anything that failed with what it meant. Set A4's status in `plan.md` from *owner* to whatever
the runs showed — and if a failure is a real defect, it becomes a cycle, not a note.

What no rehearsal here can cover: signing (keys absent), Intel Macs (no artifact), and a
Windows host without the Build Tools (the suite needs MSVC to link at all).

## The order that costs least

1. W1 + W1d on Windows, with W1b's oracle choice recorded — and W1c for the ratchet.
2. W2 if vcpkg and LLVM are available; it is the only local check of the shipped Windows path.
3. The macOS suite and build on a Mac, if one is at hand (M5's commands, without the tag).
4. The tag last, after 1–3 are green. A tag that fails after `draft` has a release entry; fix
   the cause, bump the patch version and tag again rather than moving a published tag.
