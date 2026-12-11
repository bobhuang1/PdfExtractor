# Release notes — v0.3.3

*Prepared 2026-12-11 for `v0.3.3`. This is a patch release: no new format, no
new flag.*

<!-- release-body:start -->

## The version

The last release is **v0.3.2**, published on 2026-12-11. `Cargo.toml`,
`Cargo.lock` and `crates/ui/tauri.conf.json` now say **0.3.3**, and the release
workflow compares the tag with those files and with the `VERSION` inside every
archive. It refuses a tag that disagrees, so the tag must be **v0.3.3**.

## What changed for users

### A turned fax page reads its short labels as separate items

The reader starts a new item when two short OCR labels stand 0.4 em or more
apart at one left edge. Before, it started one where the recogniser's size
estimate changed by half a point — and that estimate is read from each line's
box, which the deskew moves by a fraction of a point. So the same page could
read as one item or two depending on the turn.

The rule now reads only lines the recogniser produced, because a form's caption
rows have the same shape as a column of labels. Every other page keeps the old
reading.

| page (200 dpi, Group 3) | as stored | `--ocr-deskew` |
|---|---|---|
| turned 0.8 degree | 8/8, 100.0% / 100.0% | **8/8**, 100.0% / 100.0% |
| turned 1.2 degrees | **8/8**, 96.9% / 95.7% | 6/8, 100.0% / 100.0% |
| turned 1.5 degrees | **8/8**, 97.7% / 95.7% | 6/8, 100.0% / 100.0% |
| turned 2.0 degrees | **8/8**, 97.7% / 95.7% | 8/8, 100.0% / 100.0% |

The 1.2 and 1.5 degree pages keep one joined pair when deskewed: `Date` and
`Pages` stand under 0.4 em apart there. That is the page's own setting, not the
estimate.

### The deskew turn is faster

The turn reads the page's own pixels directly, with the slower path left to the
page's edge. On the 1654 × 2339 fax page the turn fell **285.2 → 233.9 ms** and
**391.5 → 261.1 ms** in two interleaved comparisons. The turned page's pixels
are unchanged: the same page hashes to the same value both ways.

## The numbers

- Suite: **1,540** tests; the local full gate is the release check.
- Turn: 285.2 → **233.9 ms** and 391.5 → **261.1 ms** (interleaved pairs).
- Whole deskew pass: decode 15.0 ms, estimate 50.6 ms, turn 233.4 ms, encode
  5.3 ms, pass 331.5–371.7 ms (nine runs, median, release build).
- Turned 2.0 degree page: 8/8 stored at 97.7%, **8/8** deskewed at 100.0%.
- The scanned page stays in the OCR corpus at 100.0% / 100.0%, and the corpus
  aggregate is 99.5% / 98.5% over 9 pages.
- The 62-document ratchet is unchanged: 16 tests green, baseline untouched.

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
  only (eng 4.1 MB, deu 1.5 MB, fra 1.1 MB; no package's test reads them from an
  archive). `--ocr-lang deu` on a machine without that model exits 1 and names
  the install routes.
- A scan in the Docling ratchet: the fax page has no Docling reference, so that
  row would hold our own reading and it regenerates the baseline. That is the
  owner's decision and it is still open.

<!-- release-body:end -->
