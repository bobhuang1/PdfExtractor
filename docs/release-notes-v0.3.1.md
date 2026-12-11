# Release notes — v0.3.1

*Published 2026-12-10 as `v0.3.1`. This is a patch release: no new format, no
new flag.*

<!-- release-body:start -->

## The version

The last release is **v0.3.0**, published on 2026-12-10. `Cargo.toml`,
`Cargo.lock` and `crates/ui/tauri.conf.json` now say **0.3.1**, and the release
workflow compares the tag with those files and with the `VERSION` inside every
archive. It refuses a tag that disagrees, so the tag must be **v0.3.1**.

## What changed for users

### A fax page is read the right way up

A bilevel scan can store its runs inverted and say so with `/Decode [1 0]`. The
reader ignored that entry, so such a page arrived as **white ink on a black
sheet**. OCR inverted it again and read the words, which hid the defect, but
every other pass saw the wrong pixels: the page rendered black, and the pass
that cleans a fax could not clean it.

The reader now honours the entry, and the fax fixtures declare their inversion.
A 200 dpi Group 3 page renders at a **0.5% dark share**, as paper with ink on
it.

### A noisy fax page is cleaned

A fax line drops pixels. At **0.15%** of a page's pixels flipped, the reading
lost two lines: `From: ACME Supplies ;` and `Invoice 12345 .`. The despeckle
pass kept them, because its rule replaces a pixel only when all eight
neighbours are light, and a drop beside a glyph touches ink.

The pass now removes a dark blob of one or two pixels that is two-tone around
itself — the size a drop has, and no size a full stop or the dot on an `i` can
have.

| page (200 dpi, Group 3) | as stored | `--ocr-despeckle` |
|---|---|---|
| clean | 8/8, 100.0% / 100.0% | 8/8, 100.0% / 100.0% |
| noisy, 0.15% flipped | 6/8, 96.9% / 91.3% | **8/8, 100.0% / 100.0%** |

### A missing language is a refusal

`--ocr-lang deu` with no `deu.traineddata` used to write a document with no
text. It now exits **1**, writes no document, and names the file and the install
route (`tesseract-ocr-deu`, `tesseract-lang`, `TESSDATA_PREFIX`). The German
reading itself is 5 of 5 lines at 100%.

### A metafile no longer takes the next picture's place

A `.doc` picture table can hold a metafile among its blips. The metafile
consumed the next blip's pixels, so one picture was drawn where another
belonged. Each picture item now takes one blip, and a metafile takes none:
`testPictures` reads 800×600, 800×600, 286×246, 140×135, **none (the WMF)**,
800×600 — the reference's pictures 1, 2, 4, 5 and 7 on their own items.

A blip may fill more than one place. `FloatingPictures` has 17 places and 16
blips, all 17 the same 100×75 PNG (16,633 bytes).

## The numbers

- Suite: **1,531** tests; the local full gate is the release check.
- German scan: 5/5 lines, 100.0%, read with the CI-installed model.
- Clean fax: 8/8, 100.0% / 100.0%, stored and despeckled.
- Noisy fax: 6/8, 96.9% / 91.3% stored; 8/8, 100.0% / 100.0% despeckled.
- `.doc` pictures: 17 places, 16 blips, one 100×75 PNG.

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

<!-- release-body:end -->
