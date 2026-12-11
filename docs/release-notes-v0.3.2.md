# Release notes — v0.3.2

*Prepared 2026-12-11 for `v0.3.2`. This is a patch release: no new format, no
new flag.*

<!-- release-body:start -->

## The version

The last release is **v0.3.1**, published on 2026-12-10. `Cargo.toml`,
`Cargo.lock` and `crates/ui/tauri.conf.json` now say **0.3.2**, and the release
workflow compares the tag with those files and with the `VERSION` inside every
archive. It refuses a tag that disagrees, so the tag must be **v0.3.2**.

## What changed for users

### A small tilt on a fax page is read correctly

`--ocr-deskew` estimates a page's tilt from the direction its text lines run.
On a 200 dpi bilevel fax page that estimate was wrong at small angles: a page
turned **1.0 degree** was measured as **8.75 degrees**, so the pass turned the
page past flat and its header lines merged.

The cause was the estimate's point budget. A large page is scored from a sample
of its pixels, and the sample stepped across the pixel grid at a fixed period.
That period beat against the shear of the page and made a false peak. The
estimate now steps through the page's **ink** instead, so no period is left to
beat with.

| page (200 dpi, Group 3) | as stored | `--ocr-deskew` |
|---|---|---|
| turned 1.0 degree | 8/8, 100.0% / 100.0% | 8/8, 100.0% / 100.0%, log says 1.00 degree |
| turned 2.0 degrees | 6/8 | **8/8**, 100.0% / 100.0% |

The 1.0 degree page is the case the defect was measured on. The 2.0 degree page
is the neighbouring turn where the pass gains two lines back, and it is now a
fixture of its own.

At 0.8, 1.2 and 1.5 degrees the pass still reads no better than the stored
page. It loses no word there: two lines come back joined in one item. The
cause is now measured: the recogniser's size estimate for those two lines moves
with the box the deskew changes, and the reader starts a paragraph at a
half-point size change. A rule that removes the merge was built and refused —
it costs seven documents in the corpus, and the 2.0 degree gain above is the
same instability. What the pass earns reliably on that page is characters:
97.7% → **100.0%**.

## The numbers

- Suite: **1,538** tests; the local full gate is the release check.
- The deskew estimate scores 34 candidate angles instead of 97: 45.6 → 29.5 ms
  on the 1654 × 2339 fax page, with every angle it reads unchanged.
- Turned fax page at 1.0 degree: 8/8 lines, 100.0% / 100.0%, stored and
  deskewed.
- Turned fax page at 2.0 degrees: 6/8 stored, **8/8** deskewed, 100.0% / 100.0%.
- The estimator reads the 1.0 degree page as 1.00 degree with no Tesseract in
  the build.

## What each package needs

- **Windows (`.zip`, `.msi`)**: nothing else — the command line and the
  window carry Tesseract and its English data.
- **Linux command line (`.tar.gz`)**: `libtesseract5`
  (`sudo apt install libtesseract5` on Debian/Ubuntu); the OCR data is
  in the archive.
- **Linux window (`.deb`, `.AppImage`)**: the deb declares its own
  dependencies; for the AppImage, `libtesseract5` on the host.
- **macOS (`.tar.gz`, `.dmg`)**: `brew install tesseract` — the binaries
  link Homebrew's Tesseract.

None of the binaries are code-signed, so Gatekeeper and SmartScreen will ask
for confirmation at the first launch.

## What is not in this release

- The seven `.doc` pictures that are metafiles or drawn shapes: no renderer is
  in the build, so they are still empty.
- The Windows desktop leg and code signing: they need a Windows host and signing
  identities.
- Model-based layout: it needs a model dependency, which the plan keeps out.
- Non-English OCR data in the archives: every package still carries English
  only. That is the measured decision: `eng` is 4.1 MB, `deu` 1.5 MB and `fra`
  1.1 MB, so both extra models would add 2.6 MB to each artifact, and no
  package's test reads them from an archive. `--ocr-lang deu` on a machine
  without that model exits 1 and names the install routes.

<!-- release-body:end -->
