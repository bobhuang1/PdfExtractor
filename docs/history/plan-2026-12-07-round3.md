# Plan: round 3 — the two debts round 2 left: A3's admission, and a scanned page's orientation

*Written 2026-12-07, the day round 2 closed. The plan this replaces — round 2, workstreams A
and B, cycles C89–C105, every measurement — is kept unchanged in
[docs/history/plan-2026-12-07.md](docs/history/plan-2026-12-07.md); round 1 is in
[docs/history/plan-2026-12-06.md](docs/history/plan-2026-12-06.md) and the finishing round
before it in [docs/history/plan-2026-11-19.md](docs/history/plan-2026-11-19.md). The monitor
for this plan is [progress.md](progress.md).*

**Where the round stands (2026-12-07).** Three cycles have run and each is in the cycles table below:
C106 closed A3 as **refused** (a reorder that keeps the itemisation buys 0.02 points; the loss
is inside merged items), C107 put a form's **widget count** in the ratchet (`irs_f1040` 66
against the reference's 51, both directions), and C108 re-took C95's thread-count finding under
C105's cap and **refused** it (one thread is 22–61% slower now; eight buys 3 s). The gate over
the tree they leave is green — **105 targets, 1,502 passed, 1 ignored, 0 failed, 698 s**. C110 closed the last of C98's
published cells (styled items: 515 in the reference, none ours, held exactly). What remains is
**C111**, B2 in the narrow form C109 admitted: a line-alignment measure separates upright from
upside-down by 3.0–7.1× on left-aligned scans, so those pages can skip two detection passes;
justified text and sideways pages keep Tesseract's readings.

## Where the project stands

A Rust workspace (27 crates) that converts PDF, DOCX, legacy `.doc`, ODT/ODS/ODP, EPUB,
e-mail (`.eml`), XLSX, PPTX, RTF, HTML, Markdown, text, CSV and images into
Docling-compatible JSON, and writes Markdown, HTML, text, YAML and RAG chunks beside it; a
Tauri window wraps the command line. OCR is Tesseract through `leptess`, on by default.

Round 2 closed at C105 with the gate green — **105 targets, 1,501 passed, 0 failed, 1
ignored, 11.1 minutes** — after C105 gave each OCR recognition one thread (2,323 → 664 s).
A kept build now costs eleven minutes to close, not thirty-nine, which is what makes this
round's gates affordable. The corpus costs **18.73 s and 250 MiB** for its 62 documents
(C93), and a run holding legacy `.doc`s pays **5.98 s** for the batch (C94).

What the tree reads, against Docling's 62 committed conversions of 61 documents (the C88
census; no kept change since has moved it — C93, C94 and C102 are byte-identical, C101 is
the baseline's arithmetic):

| Row | Ours | Of the reference's | Rate |
|---|---|---|---|
| `text` | 1,639 | 2,176 / 2,919 | 74.5% |
| `table` | 90 | 58 / 77 | 75.3% |
| `caption` | 59 | 30 / 56 | 53.6% |
| `formula` | 80 | 73 / 132 | 55.3% |
| `section_header` | 235 | 187 / 220 | 85.0% |
| `list_item` | 117 | 70 / 301 | 23.3% |

Headings: **227 of 234** against the heading baseline. Reading order on `tracemonkey`:
**85.2% of 183 matched blocks**. Census: **503** reference items on no row of ours (333 text,
172 of them bare; 59 formula, all bare).

## What this round is for

Round 2 priced two questions and could not answer either cheaply. Both are about a page's
geometry, one for the order it gives a reader and one for the orientation a scan does not
declare.

**A3's order.** The page's own whitespace is a column set that explains **97.4%** of the
reference's two-column order (C89, 1,126 pairs), and honouring it reaches **96.6%** on
`tracemonkey` (C90 build C) — by re-cutting itemisation into 655 rows with 260 only-ours,
because the merge that builds a paragraph *is* the boundary the build would keep. C91 tried
nine builds; all failed the admission test that C90 wrote for it, and the test is the whole
gate: before any ordering is counted, a build must hold `tracemonkey` at **449 rows, `differs`
144, only-ours 97, form items 52**. C99 then found the one rule the record knows the shape of —
Docling's own cross-gutter continuations, **11 paragraphs, 6 on `tracemonkey`, 2 hyphenated** —
and showed the join is necessary and not sufficient: at most 6 rows, and it touches none of
C91's three harmed documents.

**A scanned page's orientation.** C96 put a scanned page at about six engine runs; C103
showed the text and TSV getters share one recognition (so no saving there), and C104 showed no
stored-score threshold can skip the 180° reading (an upside-down page scores 3484 where an
upright one scores 5546 — a 1.59× margin from one photo). What remains is the orientation
detector's **three to five readings** a page, and cutting them needs a signal that does not
depend on Tesseract reading the page twice. The record has no candidate measured yet: EXIF
and a PDF `/Rotate` are honoured, so they skip detection rather than replace it, and the
corpus has no calibration set (C98: its only non-PDF document is one photo with a reference;
the four scan PDFs beside it have none).

## The rule

One measured cycle at a time, exactly as rounds 1 and 2 ran them: build behind a
measurement, convert the whole corpus with both trees, and keep the change **only if no
document reads worse** — corpus ratchet, heading baseline and the order score all unchanged or
better. Otherwise the tree goes back byte-identical and the cycle is the measurement. A
read-only cycle is a cycle too: it is recorded with its numbers and committed. No CI, no push,
no remote minutes: `scripts/test.sh --full` locally is the gate, and it now takes eleven
minutes.

## Workstream A — A3's admission test, run against a named design

**Why it is a workstream and not a footnote.** A3 is the one place where the reading is
measurably behind the reference by a mechanism that is understood, and it is held behind a
test, not refused. Nine builds failed it; none of them stated an invariant that could keep
the itemisation while changing the order. So the first phase is a *design* pass, and its whole
output is whether a named mechanism passes one 113-second run.

| Phase | What it establishes | Exit check |
|---|---|---|
| **A1** | A design that names its invariant before it builds: how per-column groups are formed while the paragraph builder still produces the accepted itemisation, using what the record already knows (C99's continuations, C90's two failure modes: 685 one-sided rows, or 655 fragments). | The admission test on `tracemonkey`: **449 rows, `differs` 144, only-ours 97, form items 52, headings 227 of 234**. A design that fails is recorded with its numbers; the workstream closes as refused when the routes the record supports are exhausted. |
| **A2** | The admitted design behind the corpus gate: every document converted by both trees, every row, `differs` and order score compared. | No document worse anywhere; `tracemonkey` order above the 85.18% baseline, with 96.6% the measured ceiling. Otherwise reverted byte-identical. |

**Order and stopping rule.** A1 first, because it is the round's only question with a written
test. A2 only for a design that passes A1. "The lane join plus something" is not a design
until the something is named: C99's join is necessary and not sufficient.

**Closed at C106 — A3 is refused, not held.** The design nobody had measured is the opposite
of C90's: leave every item where it is and only move it. `order_in_columns` re-read a page's
items into its columns — a band is the run of items between two that reach across the gutter,
and inside a band the left lane comes before the right, nothing split, joined or relabelled.
It passes the admission test exactly (the report's rows, `differs`, only-ours, placed items and
headings are unchanged; 227 of 234) and moves the order score by **+0.006 points on
`tracemonkey`** (85.180 → 85.186% over 183 pairs), +0.017 on `math_batchnorm` and −0.020 on
`irs_f1040`, which the ratchet refuses. The reason is measured: **200 of `tracemonkey`'s 319
items (63%) cross the page's corridor** (7 of 11 to 27 of 46 a page), so the text that reads
out of order is inside items a reorder may not split; the 119 movable items are all it can
reach. The only route into the merged items is regrouping, which is C90's build C — 96.6% at
655 rows and 260 only-ours, refused. Keeping the itemisation and gaining the order are the
same choice from opposite sides, so A3 closes as **refused**: its admission test is satisfiable
and worth nothing, and the route that pays is the one the ratchet refuses. Workstream A is
done; the round moves to B.

## Workstream B — a rotation-independent signal for a scanned page

**Why.** C104's refusal was of a *threshold on Tesseract's own scores*, measured on six
images. A different measure — one that reads the page's ink rather than its reading, such as a
text-line projection or a connected-component orientation — has never been put on the same
pages. The round measures it before it builds anything.

| Phase | What it establishes | Exit check |
|---|---|---|
| **B1** | The detector's cost page by page, and what a rotation-independent measure separates: over the four scan PDFs beside the corpus (`ccitt_scan`, `jbig2_scan`, `scanned`, `scanned_rotated`, no references), the photo (`invoice_scan.png`), the four orientation fixtures, and the two flipped copies C104 made from `01_flat.png` and `invoice_scan.png`. Read-only: passes per page, the measure's value at 0°/90°/180°/270°, and the margin between the right and wrong orientations. | A table with a margin measured on at least two independent page sets, and the number of recognition passes a page would save. If the margin is not well clear of C104's refused 1.59×, B closes as refused. |
| **B2** | The measure in the engine, only where C109 found it confident: on a page whose lines align to one edge by **at least 3×**, the stored and 180° detection passes are skipped and the measured turn is used; every other page — justified text, sideways candidates — keeps Tesseract's readings. | The four rotation tests and `ocr_quality_test` green; every corpus output byte-identical; the skipped passes counted on the five scanned pages. |

**Order and stopping rule.** B1 is read-only and can refuse cheaply, so it runs before any
build. B2 never runs without B1's margin, and a B2 that changes a correct page's orientation is
a refusal whatever it saves.

## Cycles planned

| Cycle | Workstream | What it is |
|---|---|---|
| C106 | A1 | **Refused (A3 closed):** a reorder that keeps itemisation passes the admission test and moves order by 0.02 points at most — the loss lives inside the 63% of items that cross the corridor. |
| C107 | — (owner-directed) | **Kept — the ratchet holds a form's widget count:** `irs_f1040`'s 66 checkbox rows against the reference's 51, held in both directions; the only cell of C98's five with data on both sides. |
| C108 | — (owner-directed; C95 re-taken) | **Refused — no thread count beats the cap:** under `OMP_THREAD_LIMIT=1` the quality suite costs 79.1 s at one test thread, 70.4 at two, 64.8 at four and 64.2 at eight, and the page-range suite 30.7, 19.1 and 16.4 — C95's one-thread advantage is gone, and eight buys ~3 s for a gate of per-target runs. |
| C109 | B1 | **Measured, read-only — lines align to one edge by 3.0–7.1× on left-aligned scans, so upright is separable from upside-down without Tesseract; justified text (1.1–1.5×) and sideways pages (1.7–2.3×) are not.** Admits B2 only in the narrow form: two detection passes saved on a confident scanned page. |
| C110 | — (owner-directed; C98's cells) | **Kept — the ratchet holds styled items:** Docling publishes `formatting` on 515 of the corpus's items (bold 119, italic 18, underline 6, strikethrough 2, script 4+4) and our reading publishes none; the pair is held exactly both ways. Fonts cannot be held at all: no field exists on either side. |
| C111 | B2 | The measure, in the narrow form C109 admitted, behind the rotation tests and the OCR suites. |

A1 ran first and closed A3 (C106); C107 was the owner's ratchet row, taken between them because
it was the cheapest cell C98 named with data on both sides; C108 re-took C95's thread-count
finding under the harness C105 left and refused it. Workstream B's read-only census is next
because it can refuse cheaply, B2 only on B1's margin. Each cycle's row lands in
[progress.md](progress.md) and its result in this plan's cycle table as the round runs.

## Suite facts (held by `documentation_test`)

The workspace's minimum Rust is 1.92 (`rust-version` in `Cargo.toml`); the toolchain it is
built with is pinned at 1.99.0 in `rust-toolchain.toml`, and README states both.

The workspace builds with zero warnings, and the suite holds 1,504 tests on Linux (`cargo test --workspace -- --list`; Windows lists fewer, `job_test` being Unix-only).
A full-suite run also needs the `docling-core` oracle. `docling_core_accepts_our_documents`
fails rather than passing silently when no interpreter loads it: point `DOCLING_PY` at a
Python with `docling-core` installed (`~/.venvs/pdfextractor-docling/bin/python` on the
machine this was developed on), or opt out in so many words with `DOCLING_SKIP_ORACLE=1`
for a run that checks the schema alone. `scripts/test.sh --full` uses that venv when the
interpreter exists, and otherwise stops before compiling with the same two options; it
never opts out on the caller's behalf, so a gate that stops here reads as setup and not
as a regression.

There are 155 end-to-end tests in `cli_test` that run the built binary as a child process.
The golden binary `docling_golden_test` has forty-four tests in the binary: the corpus-wide conformance check, nineteen fixture checks, a version check, twenty-one comparison units and two acceptance tests.
62 real Docling conversions are committed under `test-data/golden/docling/`.

## Blocked — needs a decision only the owner can make

- **Pushing the branch.** Everything recorded here and in `progress.md` is on `main` on top
  of `origin/main`, unpushed (142 commits at the close of round 2); nothing here pushes
  without the owner asking.
- **Code signing** of the installers: needs signing identities that are not in this
  repository.
- **macOS testing**: no Mac here; the release workflow's macOS job is the only check.
- **Releasing** (tag, push, publish): the owner pushes after review.

## Deferred — recorded, not in this plan

Carried whole from [docs/history/plan-2026-12-07.md](docs/history/plan-2026-12-07.md) and,
for the measurements behind each item, from
[docs/history/plan-2026-12-06.md](docs/history/plan-2026-12-06.md):

- **Model-based layout.** The three refusals of C86/C87 and the caption boundary of C17b are
  Docling's layout model reading the page. Workstream A builds the *geometric* half of that
  (columns, order); the learned half — a model that labels a bibliography's hanging indent a
  list item — is not in this plan, and C87's numbers say what it would be worth.
- **OCR**: the remaining non-English and fax coverage beyond the German scan and the fax
  fixture that landed.
- **Formats**: `.doc` pictures (still placeholders), a run's face (no field in the model),
  DOCX page geometry (decided 2026-12-04: not published — Docling's flow references carry
  `"pages": {}`), and a rotation angle on boxes (no field in Docling's `Provenance`).
- **GPU (Phase 9), a custom OCR engine, a service mode.**
