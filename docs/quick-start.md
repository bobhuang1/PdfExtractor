# Quick start

The shortest path from an install to a converted file.

## Install

**From a release archive.** Download the archive for your platform from the
[releases page](https://github.com/bobhuang1/PdfExtractor/releases), extract it,
and run `pdfextractor-cli` from that folder. Keep `tessdata/` beside the
binary: it holds the OCR data, and the binary looks there first.

The Linux and macOS archives need the Tesseract runtime:

```bash
sudo apt install libtesseract5        # Debian/Ubuntu
brew install tesseract                # macOS
```

The Windows archive carries the Tesseract DLLs and needs nothing else.

**From source.** You need Rust 1.92 or newer, plus Tesseract, Leptonica and
libclang:

```bash
sudo apt install libtesseract-dev libleptonica-dev tesseract-ocr tesseract-ocr-eng libclang-dev
cargo build --release -p pdfextractor-cli
```

Without those libraries, build with `--no-default-features`. OCR then reports a
clear error.

Before you take a reading from that binary, check it is newer than the sources:
`scripts/check-binary-fresh.sh` exits 1 and names the file when it is not. A
reading from a stale build has been wrong three times (C284, C294, C295).

## Convert a PDF

```bash
mkdir out
pdfextractor-cli -i report.pdf -o out/
```

`out/report.json` holds the Docling-shaped document: pages, text items, tables,
pictures and provenance boxes.

## Write Markdown

```bash
pdfextractor-cli -i report.pdf -o out/ --to md
```

The same document, rendered as Markdown, with its pictures written beside it.

## Read a scan

A scanned page, or a plain image, needs OCR:

```bash
pdfextractor-cli -i invoice.png -o out/ --ocr always --to md
```

`--ocr-lang deu` reads German. `--psm` changes Tesseract's page segmentation.

## Then what

- **A folder:** `-i documents/ -o out/ --to md` converts every readable file.
- **Other outputs:** `--to html`, `--to text`, `--to yaml` and `--to chunks`.
- **See what OCR saw:** add `--preview` to write an HTML page with every text,
  OCR and figure box drawn on it.
- **Compare:** `-i doc.pdf -o out/ --compare <reference folder>` puts a
  conversion beside Docling's reading of the same file. Use `-i new.pdf -o
  redline.html --redline old.pdf` for an HTML report of two versions.
- **The window:** build both sides, then run it: `cargo build -p
  pdfextractor-cli && cargo run -p pdfextractor-ui`. The window looks for the
  command line beside its own binary, or at the path in `PDFEXTRACTOR_CLI`. A
  packaged install carries its own copy of the command line and the OCR data; a
  source build uses the one you built.
