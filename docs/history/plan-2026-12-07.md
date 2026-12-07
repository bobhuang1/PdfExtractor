# Plan: the next round — page-level reading order, measured

*Written 2026-12-06. The plan this replaces — the finishing round, workstreams WS1–WS8,
gaps A1–A6/R1–R9, cycles C0–C88, every measurement — is kept unchanged in
[docs/history/plan-2026-12-06.md](docs/history/plan-2026-12-06.md); the round before it is in
[docs/history/plan-2026-11-19.md](docs/history/plan-2026-11-19.md). The monitor for this plan
is [progress.md](progress.md).*

**Round 2 closed on 2026-12-07 at C105.** Every phase in this plan has an outcome in the
results table: A1 measured, A2 refused in three builds, A3 held behind its admission test,
A4 dropped, B1 measured, B2 kept — plus the follow-ups those outcomes opened (C94–C105). The
gate over the tree the round leaves is green: 105 targets, 1,501 passed, 0 failed, 1 ignored,
11.1 minutes. *How round 2 ended* below says what the round changed, what it refused and
where a third round would start.

## Where the project stands

A Rust workspace (27 crates) that converts PDF, DOCX, legacy `.doc`, ODT/ODS/ODP, EPUB,
e-mail (`.eml`), XLSX, PPTX, RTF, HTML, Markdown, text, CSV and images into
Docling-compatible JSON, and writes Markdown, HTML, text, YAML and RAG chunks beside it; a
Tauri window wraps the command line. OCR is Tesseract through `leptess`, on by default.

The finishing round closed at C88 with the gate green over the finished tree: fmt clean,
clippy clean, the runner self-test green, and `scripts/test.sh --full` exit 0 — 104 targets,
**1,495 passed, 0 failed, 1 ignored**. It closed by measurement, not by exhaustion: C85–C87
took the three questions that were still open and decided each on its numbers, refusing all
three, and C88 re-ran the whole gate over the tree they left.

What that tree reads, against Docling's 62 committed conversions of 61 documents:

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

Round 1 ended with every gap either landed or measured into *Deferred*, and the three
refusals share one cause: what was left to win was **Docling's layout model reading the page
as a page**, not a mark we fail to read. `list_item` is a bibliography's hanging indent;
the census's headers are texts Docling never linked into its own reading; the captions are
full-width short lines that no boundary separates. That is one missing thing, seen from three
sides, and it is the only reading work with a measured reach left:

- **25 two-column pages in 7 documents** by the corridor definition the census measures (C89,
  corrected in C89b: 20 of the 25 carry reference blocks in both lanes, which is the set the
  lane figures are measured on), and by C85's own looser gutter rule — reference boxes, ≥ 8 pt,
  ≤ 5% crossing — **22 pages in 6 documents, 317 crossings, 123 spliced lanes** (`tracemonkey`
  54, `math_seq2seq` 18, `math_batchnorm` 16, `math_layernorm` 13, `irs_f1040` 12,
  `arxiv_attention` 10), of which 6 are captions, 32 are legitimately wide lines and 162 are
  label-only. The two counts are different rules on different sources and are not comparable;
  the corridor count A2 is sized against is the 25.

So this round has two workstreams and one rule.

**The rule.** One measured cycle at a time, exactly as round 1 ran them: build behind a
measurement, convert the whole corpus with both trees, and keep the change **only if no
document reads worse** — corpus ratchet, heading baseline and the order score all
unchanged or better. Otherwise the tree goes back byte-identical and the cycle is the
measurement. No CI, no push, no remote minutes: `scripts/test.sh --full` locally is the gate.

## Workstream A — the page's columns, and the reading order they give

**Why the row rules cannot reach it.** Four builds in round 1 measured the same wall and
each is recorded: C58's page-wide gutter cut over-split (`math_batchnorm` 196 → 312 items);
C59's two-column table rule recovered `tracemonkey`'s grids and took the headings from 221 to
226 of 234 but recovered no paragraph order; C62 traced the remaining loss to the
**paragraph builder** rejoining a cut row (`t` 562.8..604.0 across both columns) because a
page with no band gives it no columns to keep apart; C67's x-group rule read `tracemonkey`
page 8 correctly for the first time and cost four documents, because with no page column set
the *rows* are already merged and the rule fires at every baseline where only one column has
a line.

Nobody has built the thing all four point at: a **column set per page**, derived from the
page rather than from a band, carried into the paragraph builder and the run cutter.

| Phase | What it establishes | Exit check |
|---|---|---|
| **A1** | The page's own columns, measured corpus-wide: for every page, the vertical corridors of whitespace that span its text band, the column set they imply, and what fraction of the reference's blocks on that page the set would order correctly. Read-only. | The numbers, per document and per page; no source change. This is the cycle that decides whether A2 is worth building at all. |
| **A2** | The column set applied to ordering: blocks placed by column, left then right, with the page's full-width blocks (headings, rules, figures) as separators. | The corpus converted by both trees; every document's rows, `differs` and order score compared; keep only if none reads worse. |
| **A3** | The paragraph builder and the run cutter honouring the set: a row cut at a corridor stays cut, and a run that starts in the other column starts a new item (C62's loss). | Same gate; `tracemonkey`'s page 8 is the case that must come out right without the 743-row explosion C67 measured. |
| **A4** | Captions, judged now that the page has columns: the 18 unanswered captions and the 6 spliced ones (B2 is 30/56). | Same gate; if the column set does not move them, the caption boundary stays refused as C17b recorded. |

**Order and stopping rule.** A1 first, because if the corridor count does not cover the
reference's own block grouping there is nothing to build. A2 before A3: ordering needs the
set before the builder can honour it. A4 last, and only if A2 or A3 leaves a caption inside a
column page.

**Rejudged at C90.** A2 was built three ways and refused in all three: honouring the band buys
the order the census promised — build C reached `tracemonkey` **85.18% → 96.6%**, the census's
97.4% essentially delivered — and pays for it in itemisation (449 rows → 655, `differs`
144 → 170, only-ours 97 → 260), because a paragraph *is* the merge of a row's two column
lines. So build C is not a near miss to be finished off: it is the ceiling, measured. A3 as
written — "a rebuild of item construction" — is **held, not scheduled**. Its whole prize is
one metric on essentially one document — 76 of the census's 78 order inversions are
`tracemonkey`'s, and order is not one of the six headline rows — while its cost is a rewrite
of the one function that makes every item in the corpus,
with no invariant it can hold (the merge that must go *is* the boundary being kept) and no
intermediate gate. No build has come close to paying that price.

**Admission test for A3**, written so a later cycle can be admitted or refused in one
113-second run: a build that produces per-column groups *and* reproduces `tracemonkey`'s
accepted itemisation exactly — **449 rows, `differs` 144, only-ours 97, form items 52** —
before the ordering change is counted at all. C90's three builds each fail it on their own
numbers (A: headings 225; B: 316 paired rows and only-ours 685; C: 655 rows, only-ours 260).
Until a design passes that test the census stands as a finding — the page's own whitespace
explains 97.4% of the reference's two-column order — and not as a plan.

**A4 is dropped with A3.** It was to judge captions "now that the page has columns", and no
column set survives C90 on a page that holds a caption. The 18 unanswered captions and the 6
spliced ones stay recorded where C17b refused them.

**Why the round moves on rather than stopping.** The rule says a refused build is the
measurement; this one leaves a complete one, so the round takes workstream B next. B1 is
read-only, cannot be refused, and prices a resource every later cycle spends.

**The check every phase runs.** `cargo test -q -p pdfextractor-ui --test corpus_report_test`
against the written baseline (16 tests, ~113 s), the heading baseline with `HEADING_BASELINE`
comparison, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
and — only for a build that is being kept — `scripts/test.sh --full`.

## Workstream B — what a document costs

**Why now.** The gate takes 52 minutes and the corpus report 113 seconds, and nobody has
measured where either goes. Round 1 optimised readings and never once measured a conversion's
time or memory, so every statement about cost in this repository is a wall-clock observation
of a test run.

| Phase | What it establishes | Exit check |
|---|---|---|
| **B1** | The cost measured, read-only: seconds and peak RSS per corpus document through the built binary, single-threaded and at the default thread count, split by reader (PDF text, PDF OCR, the flow formats) and by phase. | A table of per-document costs and the named hot spot; no source change. |
| **B2** | Only what B1 names, changed behind the same gate: identical output (corpus ratchet byte-identical), and a measured improvement on the same measurement B1 recorded. | Same measurement, re-run: identical bytes, lower cost. Gains that move any reading are refusals. |

## Cycles planned

| Cycle | Workstream | What it is |
|---|---|---|
| C89 | A1 | The page's columns measured corpus-wide — corridors, column sets, and how much of the reference's order they explain. |
| C90 | A2 | The column set applied to ordering, behind the gate. Refused in three builds; the round reordered (C90b). |
| C91 | A3 | **Taken first at the owner's request** and refused: item construction rebuilt behind the gate, nine builds, no build corpus-wide better (C91a). |
| C92 | B1 | Per-document cost measured — seconds and peak RSS through the built binary, single-threaded and at the default thread count, split by reader and phase. Read-only; the hot spot named. |
| C93 | B2 | Only what B1 names, behind the gate: corpus ratchet byte-identical, and a lower cost on the same measurement. |

Each cycle's row lands in the table above with its numbers, or into a *Measured, no build* row
if the measurement refuses it, exactly as C86 and C87 were recorded. The order changed at C90:
A3 was the next cycle by A2's outcome, and A2's outcome is that the rebuild cannot be attempted
blind, so the read-only measurement goes first. C94–C105 are the follow-ups those outcomes
opened — a shared bridge for a run's legacy documents, the cost and gate censuses, the word
counts the corpus's features have no row for, two OCR refusals, the page ratchet and the
gate's OCR cap — and they are in the results table with their measurements.

## Cycle results — round 2

| Cycle | Workstream | Result |
|---|---|---|
| C89 | A1 | **Measured, read-only — the page's columns are there, and they order the reference's blocks.** A *corridor* is ≥ 12 pt of x over which no word of the page stands for at least 55% of its text band. Of the **80 PDF pages** of the corpus's referenced documents, **25 carry one** — 12 of `tracemonkey`'s 14, 3 of `math_layernorm`'s, `math_seq2seq`'s and `math_batchnorm`'s, 2 of `arxiv_attention`'s, 1 each of `irs_f1040` and `math_gan`; C89b corrected this row, whose **20** is that count restricted to pages whose corridor separates at least four reference blocks. On those **20** pages the reference holds **1,154 text blocks wholly inside a lane** and **39 crossing the corridor** (10 in `tracemonkey` — C85's spliced captions; 20 in `irs_f1040`, a form whose fields span the page). Ordering the lane blocks by **(lane, top)** reproduces the reference's own body order on **97.42% of 1,126 pairs**: `tracemonkey` **100.0% of 632**, `math_seq2seq` 100% of 91, `math_layernorm` 100% of 91, `math_gan` 100% of 105, `arxiv_attention` 100% of 36, `math_batchnorm` 83.0% of 171. **Our reading on the same pages agrees on 87.66% of 632 matched pairs**, every inversion in `tracemonkey` (76) and `math_layernorm` (2). A stricter corridor — one that spans the whole band with no full-width block anywhere, so the page is columns top to bottom — finds 17 pages and agrees on 97.92% of 2,162 pairs with nothing crossing it. |
| C89a | A1 | **The decision A2 needed.** The geometric column set explains the reference's own block order on two-column pages to 97.4%, and our reading is ~10 points behind it on the same pages, so the gap A2 would close is real and bounded (632 pairs, essentially `tracemonkey`). The model also has to treat the 39 corridor-crossing blocks as the page's separators rather than as lanes — `tracemonkey`'s 10 are the captions. Read-only: `pdftotext -bbox` per page against the corpus and the reference JSONs; no source change, no test. |
| C89b | A1 | **Measured, read-only — one corridor count: 25 pages, and C89's 20 was its own filter.** Both cycles' scripts re-run rather than re-read. C89's definition (≥ 12 pt of x over which no word stands for ≥ 55% of the text band, `pdftotext` words) finds **25** corridor pages in the 80, not the 20 the row recorded — that 20 is the same rule plus its script's unstated `lanes >= 4` condition, i.e. pages whose corridor separates at least four reference blocks, and it is the set the **1,154 lane blocks**, 39 crossings and **1,126 order pairs** were measured on. Per document: `tracemonkey` 12 of 14, `math_layernorm` 3, `math_seq2seq` 3, `math_batchnorm` 3, `arxiv_attention` 2, `irs_f1040` 1, `math_gan` 1. C85's **22** is its own rule (≥ 8 pt, ≤ 5% crossing, ≥ 5 blocks a side over ≥ 45% of the page height, on the reference's boxes) and reproduces exactly — 9 `tracemonkey`, 7 `math_batchnorm`, 2 `arxiv_attention`, 2 `irs_f1040`, 1 `math_layernorm`, 1 `math_seq2seq` — with a page set that is not C89's (7 `math_batchnorm` pages against C89's 3); its total matches C89's reference-box count only by accident. The floor is the real variable: on words the count is **37 at 5 pt, 34 at 8, 25 at 10 and 12, 24 at 15**, and `math_batchnorm`'s 9.8–10 pt columns (C34, C38) sit under C89's 12 pt floor while the engine's own `page_gutter` takes 5 pt (C47). A2 is sized against **25 pages**, 24 of them in C85's six documents and 20 of them where its ordering gain is measurable; both records corrected, no source change. |
| C90 | A2 | **Measured, refused — the order is reachable, but only by rebuilding itemisation.** Three builds, each converted over the whole corpus and run through the ratchet. **A — the page's groups taken from the gutter (a block that reaches across the band opens a band, the left column one group, the right column another) plus cutting every prose row at the band:** headings fell **227 → 225 of 234** (`irs_f1040` 6 → 5, `tracemonkey` 28 → 27) and the heading ratchet refused before the row check ran. **B — the row cut alone:** headings held at 227, and **five documents read worse**: `tracemonkey` `differs` 144 → 218 and only-ours 97 → **685** (377 of them a piece of one reference item, its form items placed 52 → 31), `math_batchnorm` 97 → 115 `differs` and 69 → 396 only-ours, `math_layernorm` order **85.134% → 79.757%**, `math_seq2seq` **94.354% → 73.045%**, `irs_f1040` `differs` 78 → 84. **C — the grouping alone, no row cut:** headings still 225, and `tracemonkey` 449 rows → **655** with `differs` 144 → 170 and only-ours 97 → 260, while its order score rose **85.18% → 96.6%**. |
| C90a | A2 | **What the three builds say.** The C89 model is right about order — build C reaches 96.6% on `tracemonkey`, and the lane model C89 predicted 97.4% — but every route to it re-cuts the itemisation: the readers build paragraphs *by* merging a row's two column lines, which is the splice, and honouring the band either splits them (685 one-sided rows) or fragments the groups enough to inflate the row count (655). The ratchet refuses both, correctly. The wall is not the column set: it is that item boundaries are built from merged rows, so A3 is a rebuild of that construction rather than a rule on top of it. Reverted byte-identical; the corpus report is green over this tree from C88. |
| C90b | decision | **The round reordered: workstream B first, workstream A held.** Judged on C89+C90 together, the rebuild's ceiling is what build C already delivered — 85.18% → 96.6% order on `tracemonkey`, and 206 more rows on that document alone to get it — so its best case is one non-headline metric, essentially on that one document, and its worst case is the item constructor of all 61. B1 is read-only, cannot be refused, and prices the 52-minute gate and the 113-second report that every later cycle pays. A3 is therefore held behind a written admission test (per-column groups that reproduce `tracemonkey`'s 449 rows / `differs` 144 / only-ours 97 / form items 52 *before* the ordering change), and A4 dropped with it, since no column set survives on a page that holds a caption. The census stays as a recorded finding. Recorded in `progress.md`; no source change. |
| C90c | A2 | **Measured, refused — the corridor orders the page and fragments it.** The column set built from the corridor itself (C89's definition on our blocks: a ≥ 12 pt band where the blocks standing at no x cover more than 45% of the text band's height, ≥ 2 blocks a side) applied to ordering: each band read left lane top to bottom then right, every block that crosses the corridor a **separator** between the bands it divides, `xy_cut` kept for pages with none. **Order improves everywhere it moves** — `tracemonkey` 85.18% → **96.50%**, `math_batchnorm` 94.38 → 96.70, `math_layernorm` 85.13 → 86.80, `arxiv_attention` 95.84 → 96.30 — and reference-only rows fall hard (`tracemonkey` 79 → 12, `math_batchnorm` 45 → 18). **All three gates refuse it:** rows 449 → **600** on `tracemonkey` (`differs` 144 → 158, only-ours 97 → **211**) and 259 → 483 on `math_batchnorm` (97 → 115, 69 → 292), with smaller rises on `math_layernorm` (353 → 375), `math_seq2seq` (327 → 350), `math_gan` (218 → 223) and `arxiv_attention` (279 → 298); headings **227 → 225** of 234 (`math_batchnorm` 19 → 18, `tracemonkey` 28 → 27); and order falls on `math_seq2seq` 94.35 → 93.70, `math_gan` 93.66 → 93.60 and `irs_f1040` 96.83 → 96.80. Reverted byte-identical, `git status` clean at `dddc101`, `pdfextractor-layout` 80 unit + 6 corpus passed on the build, and the report re-run green over the reverted tree (**16 passed**, 227 of 234). The finding is C90a's from the ordering side: the census's 97.4% is reachable and its price is itemisation — a corridor cut ends every paragraph that crosses it, 151 rows on `tracemonkey` alone — so A3 stays held behind C90b's admission test. |
| C91 | A3 | **Measured, refused — the lanes read the page as columns, and still lose more than they win.** Item construction rebuilt behind the gate: a row whose band is clear is cut at it, a page is read as lanes only when both sides of its band are columns of prose, each lane is split on the XY-cut's vertical gaps, and a lane's lines are measured against the column's own edges rather than the leaf's outermost. The best of nine builds: `tracemonkey` **differs 144 → 106**, only-ours **97 → 89**, only-reference **79 → 13**, order **85.18% → 94.40%** (rows 449 → 452); `math_batchnorm` 97 → 93 differs, 69 → 68 only-ours, 45 → 28 theirs, order 94.38 → 96.80; `math_layernorm` 76 → 65, 72 → 59, order 85.13 → 89.50; `math_gan` 70 → 58, 88 → 56, order 93.66 → 93.90. **Three documents read worse**: `math_seq2seq` differs **89 → 104** and order **94.35% → 92.90%**, `irs_f1040` only-reference 23 → 24 and order 96.83 → 96.60, `arxiv_attention` order 95.84 → 95.80 (one pair). Headings **223 of 234**: `cjk_japanese` 1 → 0 and `math_batchnorm` 19 → 16. Reverted byte-identical; the corpus report is green over the C88 tree. |
| C91a | A3 | **What the rebuild taught, and why it is refused rather than finished.** (1) A paragraph that flows *across* the column break — `tracemonkey`'s abstract ends `…type informa-` at the foot of the left column and continues `tion to generate…` at the head of the right — is one item when rows are spliced and two when they are not, and the reference holds it as one: lanes move the loss from order to itemisation instead of removing it. (2) A full-width block set in word-sized cells (`tracemonkey`'s author block) looks exactly like a row with two cells; keeping it whole when the band is clear fixed that case and read worse overall. (3) A leaf's edge has to be the column's, not its outermost: one superscript `∗` beside the abstract made every line "indented" and every paragraph a line; the densest-edge fix repaired that and moved two headings, so it could only be scoped to lanes. (4) Page selection is the crux and has no clean rule yet: the strict "both sides are columns of prose" test gives the best build, keeping the gutter without the lanes reads worse than either (the heading rules still cut rows on a page with no lanes), and the loose test admits pages whose right side is an algorithm box or a strip of display equations (`math_seq2seq` page 14). (5) The C90b admission test was met on `tracemonkey` alone (452 rows / 106 differs / 89 only-ours against 449 / 144 / 97) and never corpus-wide, which is exactly what it was written to ask. Reverted byte-identical: `git status` clean, `pdfextractor-layout` 80 passed, corpus report green. |
| C92 | B1 | **Measured, read-only — one document is half the corpus's cost.** Release binary, the report's 62 documents, `--ocr never` (the report's condition), `--parallel 1` (the CLI default; no rayon inside `crates/pipeline` or `crates/pdf-parser`), one warm run then three timed, median wall and max peak RSS. Corpus total **44.83 s**, peak **601 MiB**. `math_gan` alone is **25.40 s / 601 MiB — 56.7%** of it, paid once per document whatever the page count (`--page-range 1` 25.33 s against all nine pages 25.40 s), and `gdb` samples 15 s apart both land in **`PdfDocument::forms_of`** (`crates/pdf-parser/src/parser.rs:1706`): `forms_of` six frames deep into itself, into `fonts_of` → `build_font_decoder`, rehashing `HashMap<String, FontDecoder>` — a depth-8 walk that rebuilds every form's font map at every level and revisits shared `/XObject` resources, because `path` only refuses a form that is its own ancestor. `math_gan` is nothing large: 530 KB, 9 pages, 189 objects, 20 forms, 113 font objects. CPU, not I/O: `strace -c` shows 1.7 s of syscalls in 25 s with **35,002 `mprotect`** calls. Second: the **`.doc` bridge**, four documents at **3.2–4.0 s / 217–251 MiB** each (14.03 s) — a fresh `oosplash`/`soffice.bin` per document, seen in `ps`. The other **44 flow documents cost 2.56 s in total** (median 57 ms, 24 MiB) and the **12 other PDFs 2.79 s** (median 195 ms). Phases: process floor **32 ms / 19 MiB** (`--list-input-formats`); recognition only on photographed pages (`invoice_scan` **21.4 s**, `arxiv_attention` +69.9 s, `math_gan` +63.7 s) and zero on born-digital ones; five extra writers within noise (median +1 ms, −61…+37 ms over 12 documents); batch `--parallel 1` **41.33 s** → `--parallel 4` **29.86 s**, a **1.38×** on four cores because `math_gan` sets the floor (604 → 653 MiB). Re-taken 2026-12-07 on the unchanged tree and reproduced within 1.5%: **45.52 s**, the same **601 MiB** peak, `math_gan` 25.59 s, batch 41.58 → **31.39 s**. No source change. |
| C93 | B2 | **Kept — the form walk's fonts built once: output byte-identical, 59% of the corpus's time and 601 → 250 MiB.** B1 named `forms_of` rebuilding every form's font decoders at every node; the fix is exactly that and nothing else. A decoder depends on its font dictionary alone, so `PdfDocument::font_decoders` caches it by the dictionary's object id, `fonts_of` hands out `Arc<FontDecoder>`s, and the page's font map is shared as `FontMap` by `ContentParser` and every `FormXObject` instead of being deep-copied on each placement. **Byte-identical**: all 62 documents converted with the released binary before and after, `diff -r` over the JSON and image output is **empty**, and the corpus report is green over the new tree (**16 passed, 227 of 234**, no document worse). **The same measurement B1 took**: corpus **45.52 → 18.73 s** (−59%), peak **601 → 250 MiB**; PDF documents **28.43 → 2.33 s** and **601 → 94 MiB**; `math_gan` **25.59 → 0.41 s** (63×) and **601 → 94 MiB**; the flow documents 2.50 → 2.44 s and the image 0.05 → 0.04 s; the `.doc` bridge unchanged at 13.92 s, which is now **74% of the corpus**. Batch `--parallel 1` **41.58 → 15.23 s** and `--parallel 4` **31.39 → 7.86 s** (1.94×), peak 605 → 251 MiB, so the one-document floor B1 measured is gone. A first build that shared the maps without caching decoders moved nothing (25.73 s), which is why the walk was sampled again and `parse_type1_encoding` named. Checks: `pdfextractor-pdf-parser` tests passed, `pdfextractor-layout` 80 unit + 6 corpus, corpus report 16 passed/227 of 234, `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean. |
| C94 | B3 | **Kept — one LibreOffice start for a run's legacy documents: the batch costs 61% less, byte-identical.** C93 left the bridge at 13.92 s of the 18.73 s corpus, four documents at 3.2–4.1 s each. The floor is start-up: a one-line `.doc` converts in **2.46 s with a warm profile and 3.16 s with a new one**, so almost nothing of a conversion is the document, and four real documents cost **4.20 s in one invocation against 13.92 s one at a time**. So a run now hands its legacy documents over together (`formats::preconvert`, a process-wide cache of conversions), `bridge_command` carries every input, `wait_for_bridge` watches every output, and `Bridged` shares its scratch through an `Arc`; the CLI asks [`bridge_target`] of each input before its pool starts and runs the pre-pass when a run holds more than one. **Byte-identical**: the batch run's 112 output files match the per-document C93 outputs one for one, the four legacy documents included (the `.docx` containers differ in zip metadata, their unzipped contents and the JSON do not), and the 62-document per-document sweep differs in 0 files. **Cost**: batch `--parallel 1` **15.23 → 5.98 s** and `--parallel 4` **7.86 → 5.41 s** (median of three), peak 250 → 271 MiB (one office process converting four documents is heavier than one converting one); the four legacy documents go **13.92 → 4.20 s**; the per-document sweep is unchanged (18.73 → 18.50 s) because one CLI run per document cannot amortise across runs. A first `bridge_target` that judged from the head alone found none of the four — a `.doc`'s Word stream is named in a directory sector — so the head only rules out PDF, package and image, and anything else is read in full. Checks: `pdfextractor-formats` 28 tests, `legacy_batch_test` (both a shared and a single legacy run, under a fake `soffice`), corpus report **16 passed/227 of 234**, `pdfextractor-layout` 80 unit + 6 corpus, `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean. |
| C92b | B1 (re-take) | **Measured on the C93+C94 tree, read-only — the corpus costs 18.55 s and the hot spot is now entirely the LibreOffice bridge.** The report's 62 documents, `--ocr never`, `--parallel 1` and the CLI's default (which is 1, so the same setting: **18.55 s** against **18.70 s**, largest per-document gap 287 ms, median 20 ms); warm plus three timed, median wall and max peak RSS. By reader: **legacy Word through the bridge — 4 documents, 13.65 s, 73.6%, median 3.35 s, 251 MiB**; PDF — 13, 2.37 s (12.8%, median 157 ms, 94 MiB, slowest `math_gan` 0.52 s where C92 had 25.59 s); Office packages — 40, 2.29 s (median 47 ms, 25 MiB); flow text — 4, 0.21 s; image — 1, 34 ms. One process over `test-data/real` (49 documents) **5.79 s at the default one thread and 5.08 s at four — 1.14×, 272 MiB**, the four `.doc` being 4.2 s of it since C94 lets them share a start. Phases: process floor **44 ms / 19 MiB**; recognition `--ocr always` costs `math_gan` **+69.0 s** and `arxiv_attention` **+74.2 s**, `tracemonkey` +0.2 s, a `.doc` nothing; six writers instead of one **+16.7 ms** median (+3.9…+58.8) over 12 documents; and **96.7–98.8%** of a `.doc`'s 3.24–3.71 s is LibreOffice — the converted package reads in 39–111 ms. So the bridge's start-up, not any reader in this tree, is what the corpus's time is spent on. No source change; `documentation_test` green. |
| C95 | B1 (follow-up) | **Measured, read-only — two thirds of the gate is OCR, and five tests are 38% of it.** Every one of the workspace's **79 test executables** run once at the gate's own settings (the harness's default threads) with `/usr/bin/time`: **2,275.6 s**; the 26 doctest targets compile in **71.2 s** and hold **no doctests** (0 tests in all 26), so the gate is **2,346.7 s / 39.1 min** on this tree, against the 52 minutes C83 and C88 recorded. The three OCR suites are **1,575.3 s — 67.1%**: `ocr_quality_test` **1,051.6 s (44.8%)**, `page_range_test` **443.6 s (18.9%)**, `ocr_integration` **80.1 s (3.4%)**; then `docling_golden_test` **204.8 s (8.7%)**, `cli_test` **149.1 s (6.4%)**, `real_corpus_test` 48.3, `ui_process_test` 41.1, `determinism_test` 30.6 and the corpus report 29.4 — **the five largest suites are 82.2%** of the gate, and **62 suites under 10 s together are 67.2 s (2.9%)**. By test, `the_photographed_corpus_is_read_to_its_recorded_quality` alone is **458.1 s** (19.5% of the gate), then the rotation scans (`a_sideways_scan_with_no_exif_tag_is_read_upright` 143.0 s, `a_sideways_page_is_found_without_a_tag` 121.5 s, `an_upright_page_is_left_as_stored` 100.3 s) and `page_range_test`'s three animation-frame tests (69.8–76.4 s each): **five tests are 899.3 s, 38.3% of the gate**. One test at a time the two big OCR suites are cheaper — `ocr_quality_test` **670.4 s** against 1,051.6 and `page_range_test` **240.6 s** against 443.6 — while `ocr_integration` is 316.6 s against 80.1 and `cli_test` 295.0 s against 149.1, so the default four threads pay where a test is one CLI process and cost where Tesseract's own threads compete. Peak RSS **302 MiB** (`real_corpus_test`); **1,500 passed, 1 ignored** (`preview_cost`), 0 failed. Read-only: no source change; the harness is `/tmp/gate-census/run.py`, its numbers in `results.json` and `per_test.json`. |
| C96 | B1 (follow-up) | **Measured, read-only — on the corpus `--ocr auto` recognises no page, and pays ~0.28 s a document for building the engine.** Every one of the **13 PDFs** the golden references name (**88 pages**), one warm run then three timed, at `--ocr auto` and `--ocr never`: the outputs are **byte-identical in all 13**, **0 pages were recognised**, and auto costs **5.84 s against 2.25 s** — a constant **+0.24 to +0.34 s a document** whatever the page count, with **6 Tesseract `ObjectCache` warnings in every auto run and none in never** and peak RSS **+17–18 MiB**: that is Tesseract being built at the start of the conversion, not recognition. The rule is `needs_ocr = page.spans.is_empty()` (`crates/pipeline/src/lib.rs:969`), and every corpus page has a text span — even `basicapi.pdf` page 2, whose whole text layer is `page 2 / 3` (15 characters), is not re-read; `dummy.pdf` (12 characters, one span) is not either. The corpus's one **recognised page** is `invoice_scan.png`, its only non-PDF document: no text layer, **25.86 s** at auto against **0.02 s** at never, 4 items, and the correct `Invoice 12345`. **The per-page breakdown of a scanned document**: `test-data/ccitt_scan.pdf`, the only multi-page image-only PDF in the tree — 2 pages, one 1-bit CCITT image each (620×350 at 72 dpi), no text layer. `never`: 0.03 s and two empty pages. `auto`: **88.4 s for the document, page 1 42.5 s and page 2 46.7 s** (medians of three), each reading the same four lines (69 characters, `Inveice 12345` misread where the photo reads `Invoice`). The cost is Tesseract: with no `/Rotate` and no text layer each page goes through orientation detection — stored **5325** against 180° **786**, so two readings, the 90°/270° pair being read only when the stored score is under 1500 — plus the final reading, and each `recognize` asks Tesseract for text *and* TSV, recognising twice more: about **six engine runs per page**, and `tesseract` alone takes **13.65 s** on page 1's own pixels (4.76 s on the invoice photo). Read-only: no source change; the harness is `/tmp/ocr-census/measure.py`, its numbers in `results.json` and `summary.json`. |
| C97 | B1 (follow-up) | **Measured, read-only — the bridge is not replaceable: the built-in reader loses structure, not only speed.** The four legacy `.doc` read both ways and held against their Docling references at `--ocr never`: through LibreOffice the report passes **16 tests in 30.5 s**; with the bridge forced to fail (`PDFE_SOFFICE=/tmp/fake-soffice`, which keeps the gate holding the documents while the pipeline falls back to the built-in reader) **two of the four fail the whole ratchet** — `FloatingPictures` rows that differ **23 → 35**, only-reference rows **70 → 76**, character agreement **99.4% → 97.1%**, order 96.9% → 96.8% (130 → 123 pairs) and **headings 3 → 0**; `testPictures` only-reference **27 → 28** and agreement **100.0% → 94.1%** (order 100% either way, differs 8 → 7); while `equation` and `two_images` read the same on every metric (`two_images` agreement and order 100%, 3 pairs; `equation` one row, one differing row both ways). The built-in reader is also **51× cheaper — 0.26 s against 13.37 s** for the four documents (medians of three: 0.06–0.07 s against 3.07–3.85 s), so what the bridge buys is the reading: the fallback loses `FloatingPictures`' table (1 → 0), its list-item recall (**16/16 → 0/16**) and its headings (3 → 0), and its pictures lose their bytes (`equation` 1 → 0 payloads, `testPictures` 8 → 5, `FloatingPictures` 20 → 15); `two_images` keeps both payloads, `equation` keeps the row but not the image. Read-only: no source change; logs `/tmp/doc-bridge.log` and `/tmp/doc-builtin.log`, outputs `/tmp/doc-cmp/`. |
| C98 | B1 (follow-up) | **Census, read-only — five of the corpus's features have no ratchet row at all.** Over the 62 references: **forms** only in `irs_f1040` (AcroForm, 2 pages, 51 checkbox rows against our 66, 47/51 recall and 39/54 precision); **tables** in 29 documents, 78 reference tables (77 body, 1 invisible in `inventory`), our reading 90 (`basicapi`'s one unread, `irs_f1040`'s 8 tables absent from the reference, `arxiv_attention` 4 → 12 and `drawing` 7 → 12 split differently, `worksheet_pictures_calc` 10 → 3); **multi-column** only `tracemonkey` (12 of 14 pages) and `math_batchnorm` (6 of 11), both 25+ line columns at 54/317 and 72/303 of 612; **rotated text** in 5 arXiv PDFs as 17 pt-wide margin stamps (341–356 pt tall), with figure labels in `arxiv_attention` (18), `math_layernorm` (16) and `math_seq2seq` (9); **embedded fonts** in all 13 text PDFs — 192 faces, all embedded, 21 Type 3 in 3 documents — and no font is recorded in the reading at all; **scans** nowhere: `invoice_scan` is an image the report skips, and the four scan PDFs beside the corpus (`ccitt_scan`, `jbig2_scan`, `scanned`, `scanned_rotated`) have no reference; **page counts** in 24 documents (109 pages: 88 PDF, 1 image, 20 sheet/presentation), matching our reading in all 24, with 38 flow documents carrying no page model on either side. Empty cells: fonts, rotation angle and page rotation (0 pages), AcroForm widgets, scans and page count are not compared by the gate at all, and multi-column is only the reading-order metric — a regression there has no row to fall into. Read-only: no source change; data in `/tmp/census-*.json`, outputs `/tmp/census-out/`, inputs `/tmp/census-in/`. |
| C99 | B1 (follow-up) | **Re-printed, read-only — the build cannot be re-run (C91 reverted it byte-identical and kept no copy: no branch, stash, patch or lost blob holds it), so its ratchet is re-printed from the preserved run against the baseline, and the corpus's cross-gutter continuations counted: 11 paragraphs, 6 on `tracemonkey` and 5 on `math_batchnorm`, 2 hyphenated.** Per document the best build improved `tracemonkey` (rows 449 → 452, differs 144 → 106, only-ours 97 → 89, only-reference 79 → 13, order 85.18 → 94.40), `math_layernorm` (differs 76 → 65, order 85.13 → 89.50), `math_batchnorm` (only-reference 45 → 28, order 94.38 → 96.80), `math_gan` (only-ours 88 → 56) — and harmed three: `math_seq2seq` (differs 89 → 104, order 94.35 → 92.90), `irs_f1040` (only-reference 23 → 24, order 96.83 → 96.60) and `arxiv_attention` (order 95.84 → 95.80), with headings 227 → 223 of 234 (`cjk_japanese` 1 → 0, `math_batchnorm` 19 → 16). The continuations are the items Docling itself holds across the gutter (two `prov` spans, the left one below the right): `tracemonkey` pages 3, 7, 8, 10, 12, 13 and `math_batchnorm` pages 3, 5, 6, 7, 8; Docling dehyphenates them, and the PDF breaks two with a hyphen (`tracemonkey` p13 `gen-` + `erate`, `math_batchnorm` p8 `differe-` + `ntiating`). A join rule at the lane boundary costs 11 joins (6 on `tracemonkey`), removes at most 6 rows there (452 → 446 against the 449 baseline) and cannot lower the 94.40% order — the fragments are already adjacent in lane order — but it touches none of the three refusals or the two heading falls, so it is necessary for A3 and not sufficient. No source change. |
| C100 | closing | **The round closed by the gate over the tree C93/C94 left: fmt and clippy clean, the runner self-test green after fixing the corpus report's stale owner, and `scripts/test.sh --full` exit 0 — 105 targets, 1,500 passed, 0 failed, 1 ignored, 2,323 s.** The self-test failed on its first run because the corpus report moved to `crates/cli/tests` after C88 (3bff476), and nine rows of `scripts/fixture-owners.tsv` plus three expectations in `scripts/test_runner_test.sh` still named `crates/ui/tests/corpus_report_test.rs` / `pdfextractor-ui`; all twelve now name the CLI target, and the self-test's direct and clean-archive checks pass, so a clean checkout selects the report for the golden, real-PDF and baseline fixtures again. The fix changes no test and no reading. Round 2's balance: B1 measured the corpus (C92: 45.52 s, 601 MiB, `math_gan` 56.7%), B2 cut it byte-identically (C93: 18.73 s, 250 MiB; C94: a legacy batch 15.23 → 5.98 s), and C95–C99 priced what remains — 67.1% of the gate is OCR, `auto` recognises no corpus PDF page, the `.doc` bridge is the reading and not the speed, five feature classes have no ratchet row, and A3's join rule costs 11 continuations and does not rescue the build. A3 stays held behind its admission test; A4 stays dropped. |
| C101 | C (follow-up) | **Kept — the ratchet sees the corpus's page counts, and every document that publishes one is now held.** `diff::Numbers` gained `pagesOurs`/`pagesTheirs` (serde-defaulted), `Numbers::of` reads the comparison's own summary, and `worse_than` holds the pair exactly in both directions: a page lost is text that left the reading and a page gained is one it invented, so neither passes silently; a memory that recorded no page — a flow document, or a file written before the row existed — holds none, so old memories are not refused wholesale. C98's census confirms the coverage: **26 documents publish a page count**, the 23 whose pair matches the reference's (108 pages either side) plus the 3 presentations Docling publishes no pages for (`chart_types_impress` 1/0, `master_animations_impress` 2/0, `q3_review_impress` 3/0); `invoice_scan` is skipped by the report (OCR never) and stays unheld. Regenerating both memories also caught their stale `measured.by` (`crates/ui/tests/…` → `crates/cli/tests/…`, the move C100 fixed in the fixture ledger — the heading memory refused every run until it was rewritten), and tightened five documents whose numbers had improved since the last regeneration: `calibre_demo` rows 122 → 117, same 79 → 84, only-ours 12 → 7, only-reference 24 → 19; `drawing` 251 → 248, 23 → 21, 51 → 48, same 132 → 134; `merged_table` 10 → 9 and 3 → 2; `chart_sheet_calc` and `worksheet_pictures_calc` joined 1 → 0 (not a held field). Every moved held field is an improvement, no document is worse, and the clean report passes 16 tests. |
| C102 | C (follow-up) | **Kept — the OCR engine is built when a page needs it, not before the document is parsed: 13 one-document runs at `--ocr auto` fall 5.84 → 2.38 s (−59%), peak RSS 40,420 → 21,560 KiB on `dummy`, and every output is byte-identical.** C96 measured the eager build: every born-digital PDF paid ~0.28 s and 17–18 MiB for an engine no page used, because `with_worker_ocr_engine` built the worker's engine before the file was read. A `LazyOcr` holder now borrows that cache and builds on the first `get()`, which only a page with no text layer (or `--ocr always`) reaches; `build_with_engine`, `convert_pdf` and `convert_image` take the holder instead of `Option<&mut OcrEngine>`. The 13 PDFs' `auto` outputs are byte-identical to the old binary's and to `--ocr never` (`diff -r` empty over all 15 outputs); the image still recognises on demand (`Invoice 12345`, 18.4 s) and the one-page skewed scan reads in 17.2 s. The batch over `test-data/real` moves 6.07 → 5.83 s, because a batch builds the engine once per worker and reuses it — C96's figure was measured per separate process, so the saving is per invocation, which is the common case. Checks: pipeline 29, `cli_test` 155, `ocr_integration` 5, corpus report 16, fmt and clippy clean; the long OCR suites and the full suite were not run (recognition is unchanged). |
| C103 | C (follow-up) | **Measured, refused — the text and TSV getters share one recognition, so a scanned page's cost is its orientation readings plus the final one, not a doubled text pass.** C96 read the pair as two recognitions and put a page at "about six engine runs"; both tests of that reading refuse it. Asking Tesseract to recognise explicitly between the getters made the invoice slower (**18.4 → 20.6 s**), which is what an extra run costs rather than what one saves. Removing the UTF8 getter and building the full text from the TSV's lines — the reading uses only `lines`, orientation scores `words` — leaves every output **byte-identical** (invoice and skewed scan) and moves CPU time not at all (**29.40 → 29.33 s**, min of two; wall 21.1–21.8 s under a load average of 8.5), so the getters reuse the page's one recognition. Reverted byte-identical; `pdfextractor-ocr-engine` 19 unit + 5 integration green over the reverted tree. The cost a later cycle can attack is the orientation detector's **three to five readings a page** — a strong stored score is evidence the page is upright, so the 180° reading could be skipped — and that needs a measured threshold with the four rotation tests as its gate. |
| C104 | C (follow-up) | **Measured, refused — the orientation readings cannot be trimmed by a stored-score threshold: an upside-down page scores 3484 where an upright one scores 5546.** The engine's own scores (`RUST_LOG=debug`): `01_flat.png` stored **9421** / 180° 656; `invoice_scan.png` **5546** / 464; `07_sideways.jpg` 482 / 384 / 90° **9419** / 270° 801; `08_upside_down.png` stored **3484** / 180° **10513**; `01_flat` and `invoice` rotated 180° by hand stored **593** and **464** / 180° 9435 and 5546. A threshold that skips the 180° reading on a strong stored score would have to sit above 3484 and below 5546 — a **1.59× margin from a single photo**, and the synthetic flips show inverted text can score low or (as in `08`) several thousand, so nothing here proves a threshold safe. The saving would be the 180° recognition, the cheapest of a page's three; the cost of being wrong is a page read upside down, the case the four rotation tests exist to catch. Refused; no source change. What would make it sound is a signal independent of Tesseract's own reading — a `/Rotate` or EXIF orientation (EXIF is already honoured) or a second signal measured on a corpus of inverted pages. |
| C105 | B1 (follow-up) | **Kept — one recognition at a time: the whole gate falls 2,323 → 664 s (11.1 min) with every test green.** C95 saw the three OCR suites take 67.1% of the gate and get *cheaper* one test at a time; the cause is Tesseract's OpenMP pool multiplied by the harness's four tests, four cores thrashing instead of working. `scripts/test.sh` now exports `OMP_THREAD_LIMIT=1` (caller-overridable), and the two full-suite CI jobs carry the same variable. Measured pairs on this tree: `ocr_quality_test` **1,051.6 → 61.9 s** (5 passed), `page_range_test` **448.6 → 15.0 s** (16 passed, run back to back), `ocr_integration` **80.1 → 22.4 s**, `cli_test` unchanged (**149.1 → 154.0 s**). The full suite under the harness: **exit 0, 105 targets, 1,501 passed, 1 ignored, 0 failed, 664 s** (target times 656 s), the same target set and the same single ignored test (`preview_cost`). No product code changed: a single conversion keeps Tesseract's threads, where they help (invoice 29.40 s CPU against 21 s wall, C103), and a bare `cargo test` is unchanged. |

## How round 2 ended

**The plan is finished: every phase in it has an outcome, and no phase is unstarted.** The
workstreams stopped where their own measurements said they should, and what those
measurements opened is in the table above, not left as a promise.

**Kept: four changes to what the corpus costs, and one to what the gate holds.** B2's decoder
cache (C93) builds each font decoder once — byte-identical output, the corpus **45.52 →
18.73 s** and **601 → 250 MiB**. The legacy batch (C94) gives a run's `.doc` documents one
LibreOffice start — byte-identical, **15.23 → 5.98 s** for the batch, the four documents
**13.92 → 4.20 s**. The ratchet learned the page count (C101): **26 documents** hold one in
both directions, and the regeneration tightened five documents and worsened none. Lazy OCR
(C102) builds the engine on the first page that needs it — **5.84 → 2.38 s** over the 13
documents, byte-identical. The gate's OCR cap (C105) puts one recognition on a thread —
**2,323 → 664 s** for the same 105 targets and the same assertions.

**Refused, each by the number that refused it.** A2 was built three ways (C90) and the column
set does reach the order the census promised — `tracemonkey` **85.18 → 96.6%** — only by
re-cutting itemisation into **655 rows with 260 only-ours**, because the merge that builds a
paragraph *is* the boundary the build would keep. A3 was taken first at the owner's request
and refused over nine builds (C91); it is **held**, not scheduled, behind one run of its
admission test (on `tracemonkey` before any ordering counts: **449 rows, `differs` 144,
only-ours 97, form items 52**). A4 is **dropped** — no column set survives C90 on a page that
holds a caption. The two OCR questions C96 opened are measured and refused: the text and TSV
getters share one recognition (C103, byte-identical, **29.40 → 29.33 s** CPU), and no
stored-score threshold can skip the 180° reading (C104, **3484 against 5546**, a 1.59×
margin from one photo).

**Where the round leaves the tree.** No kept change moves a reading: C93, C94 and C102 are
byte-identical, C101 is the baseline's own arithmetic, and C105 touches the harness and two
CI jobs. The gate is **105 targets, 1,501 passed, 0 failed, 1 ignored, 11.1 minutes**; the
corpus costs **18.73 s and 250 MiB** for its 62 documents, a four-document legacy batch
**5.98 s**; the workspace suite lists **1,502 tests**; and C89's finding stands — the page's
own whitespace explains **97.4%** of the reference's two-column order, and the splice is why
the reading cannot use it yet.

**What a third round starts from**, in the order the round's numbers argue for:

1. **A3, if a design passes its admission test.** C99 counted what a lane join would have to
   do — **11 continuations, 6 on `tracemonkey`, 2 hyphenated** — and showed the join is
   necessary and not sufficient: it removes at most 6 rows and touches none of C91's three
   harmed documents, and C91's nine builds each failed the admission test on their own numbers.
2. **A scanned page's cost.** C96's census put a page's cost in recognition, and C103 and C104
   then closed the two easy cuts: the text and TSV getters never recognised twice, and no
   stored-score threshold can skip the 180° reading. What is left is the orientation
   detector's three to five readings, and it needs a signal independent of Tesseract's own
   reading — a PDF `/Rotate`
   (read when declared), EXIF orientation (honoured) or a second measure calibrated on a
   corpus of inverted pages.
3. **The bridge's start-up**, which C93 left at **74%** of the corpus's per-document cost and
   C94 brought to **4.20 s** for four documents even shared; C97 shows the built-in reader is
   **51× cheaper** and loses the structure (`FloatingPictures` headings 3 → 0, list-item
   recall 16/16 → 0/16), so this is a cost to accept, not a swap to make.

What is *not* a candidate: anything on the Deferred list below. Those items were priced in
round 1 and are carried whole, not re-opened by this round's numbers.

## Suite facts (held by `documentation_test`)

The workspace's minimum Rust is 1.92 (`rust-version` in `Cargo.toml`); the toolchain it is
built with is pinned at 1.99.0 in `rust-toolchain.toml`, and README states both.

The workspace builds with zero warnings, and the suite holds 1,502 tests on Linux (`cargo test --workspace -- --list`; Windows lists fewer, `job_test` being Unix-only).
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
  of `origin/main`, unpushed (117 commits at the close of round 1); nothing here pushes
  without the owner asking.
- **Code signing** of the installers: needs signing identities that are not in this
  repository.
- **macOS testing**: no Mac here; the release workflow's macOS job is the only check.
- **Releasing** (tag, push, publish): the owner pushes after review.

## Deferred — recorded, not in this plan

Carried whole from [docs/history/plan-2026-12-06.md](docs/history/plan-2026-12-06.md), whose
*Deferred* section holds each item's measurements:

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
