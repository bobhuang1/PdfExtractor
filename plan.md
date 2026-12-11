# Plan: rounds 4, 5 and 6 — the fields Docling publishes and we do not hold, A3's denominator, the costs still open, and the column model

*Written 2026-12-07, no cycle started. Round 5 (C128–C142) and round 6 (C143–C153) ran on this
plan and closed on 2026-12-08; every round is kept here as it was planned and run. Round 3 — the two debts round 2 left, cycles C106–C111 —
is kept unchanged in [docs/history/plan-2026-12-07-round3.md](docs/history/plan-2026-12-07-round3.md);
round 2 (C89–C105) in [docs/history/plan-2026-12-07.md](docs/history/plan-2026-12-07.md); round 1
in [docs/history/plan-2026-12-06.md](docs/history/plan-2026-12-06.md) and the finishing round
before it in [docs/history/plan-2026-11-19.md](docs/history/plan-2026-11-19.md). The monitor is
[progress.md](progress.md).*

## Where the record stands

A Rust workspace (27 crates) that converts PDF, DOCX, legacy `.doc`, ODT/ODS/ODP, EPUB, e-mail
(`.eml`), XLSX, PPTX, RTF, HTML, Markdown, text, CSV and images into Docling-compatible JSON, and
writes Markdown, HTML, text, YAML and RAG chunks beside it; a Tauri window wraps the command line.
OCR is Tesseract through `leptess`.

**The account starts at C102**, which made the OCR engine lazy: 13 one-document runs fell 5.84 →
2.38 s with byte-identical output, and with it the cost work moved from "what does a document
cost" (B2, C93/C94) to "what does a page still cost". What the record has settled since:

| Cycle | What it settled |
|---|---|
| C103 | The text and TSV getters share one recognition; an explicit `recognize` is slower (18.4 → 20.6 s). Refused, byte-identical. |
| C104 | No stored-score threshold can skip the 180° reading: an upside-down page scores 3484 where an upright one scores 5546, a 1.59× margin from one photo. Refused. |
| C105 | One recognition per thread: the gate fell **2,323 → 664 s** with every test green. |
| C106 | A3 **refused**: a reorder that keeps the itemisation passes the admission test and buys 0.006 points; **200 of `tracemonkey`'s 319 items (63%) cross the corridor**, so the loss is inside items a reorder may not split. |
| C107 | The ratchet holds a **form's widget count**, exactly, both ways (`irs_f1040` 66 ours against the reference's 51). |
| C108 | No test-thread count beats the cap (one thread is 22–61% slower; eight buys 3 s). Refused. Gate over that tree: **1,502 passed, 1 ignored, 698 s**. |
| C109 | A line-alignment measure separates upright from upside-down by **3.0–7.1×** on left-aligned scans; justified text (1.1–1.5×) and sideways pages (1.7–2.3×) are not separable. Admits a narrow B2. |
| C110 | The ratchet holds **styled items** exactly (`formatting`: 515 the reference's, 0 ours). Fonts cannot be held: no field exists on either side. |
| C101's gate | Run after the fact over `2d1a441`: **exit 0, 105 targets, 1,501 passed, 1 ignored**, 2,561 s of test time on a pre-cap tree. Nothing was skipped. |

What the tree reads, against Docling's 62 committed conversions of 61 documents (the C88 census;
C141's reference-list reading and C149's hanging split have moved `text` and `list_item` since):

| Row | Ours | Of the reference's | Rate |
|---|---|---|---|
| `text` | 1,567 | 2,155 / 2,919 | 73.8% |
| `table` | 90 | 58 / 77 | 75.3% |
| `caption` | 59 | 30 / 56 | 53.6% |
| `formula` | 101 | 86 / 132 | 65.2% |
| `section_header` | 235 | 187 / 220 | 85.0% |
| `list_item` | 184 | 136 / 301 | 45.2% |

Headings: **227 of 234**. Reading order on `tracemonkey`: **98.6% of 183 matched blocks**. Census:
**485** reference items on no row of ours (331 text, 172 bare; 46 formula, all bare); **3,133 rows**
(857 same, 86 notation, 723 differ, 341 contained, 556 only ours, 485 only the reference's, 85 placed),
the order score over **1,726 pairs with 49 inverted**. Corpus cost:
**18.73 s / 250 MiB** for 62 documents (C93); a four-document legacy batch **5.98 s** (C94).

## What round 4 was for

Three debts, each with a number already attached:

1. **The ratchet still cannot see every field Docling publishes.** C110's census of the 62
   references' keys: `captions` / `references` / `footnotes` on 277 items each, `annotations` on
   189, `hyperlink` on 33, `code_language` on 88, `image` on 69, `meta` on 12 — and, beside them,
   `content_layer` on all 4,430 items (how many `body` and how many `furniture` is the first
   measurement). Widgets, styled items, pages and headings are held; these are not, so a change
   that stops emitting a caption link or starts calling body text furniture passes silently.
2. **A3 has a refusal but no denominator.** C106 showed `tracemonkey`'s loss lives in 200
   cross-corridor items; the corpus-wide count of those items, for our reading and the
   reference's, has never been taken. Until it is, a future design has no way to say what it
   would have to move, and A3's admission test (`tracemonkey` 449 rows, `differs` 144, only-ours
   97, form items 52) stays a single-document gate.
3. **The cost work is half-done.** C105 priced the gate and C109 found the one sound orientation
   saving, which no build has taken. The gate's remaining 11 minutes have never been re-censused
   under the cap (C95's census is from before it), and the legacy bridge — 74% of a `.doc`'s
   per-document cost at C93, 4.20 s for four documents even shared at C94 — is accepted rather
   than measured again.

## The rule

One measured cycle at a time, exactly as rounds 1–3 ran them: build behind a measurement,
convert the whole corpus with both trees, and keep the change **only if no document reads
worse** — corpus ratchet, heading baseline and the order score all unchanged or better.
Otherwise the tree goes back byte-identical and the cycle is the measurement. A read-only cycle
is a cycle too: recorded with its numbers and committed. No CI, no push, no remote minutes:
`scripts/test.sh --full` locally is the gate, and it takes about eleven minutes.

**The rule the plan adds.** A cycle does not start until it names its **first measurement** — the
number the cycle opens with, cheap and read-only — and its **exit check**. A cycle that cannot
name both is not scheduled here.

## Workstream A — the published-but-unheld fields

**Why.** The ratchet holds what a document *says* (rows, verdicts, order, agreement, pages,
widgets, styling, headings) and nothing about how the document *is organised*: which layer an
item belongs to, what it links to, what annotation it carries. Those are fields Docling fills and
this reading mostly does not, and they are where a regression would be invisible today.

| Phase | First measurement (it opens with this) | Exit check |
|---|---|---|
| **A1** | The per-field, per-side census: for every document, how many items carry each of `content_layer` (and how many are `furniture`), `annotations`, `hyperlink`, `captions`, `references`, `footnotes`, `code_language`, `image`, `meta` — ours against the reference's. Read-only. | A table naming each field's coverage on both sides and **the cheapest pair to hold** — the one where both readings publish values, so the row is a comparison rather than a placeholder like C110's. |
| **A2** | The chosen pair's per-document values, measured over the corpus before the row exists. | The pair held exactly in both directions, in `diff::Numbers::worse_than`, on the page rule's argument; the baseline regenerated; a mutation of the baseline refused by name; `corpus_report_test` **16 green**; `documentation_test` green. |

**Order and stopping rule.** A1 first: it decides which field is holdable at all. A2 only for the
pair A1 names. If A1 finds no field with values on both sides — the C110 outcome for fonts — the
workstream closes as refused and says so with the counts.

## Workstream B — A3's denominator

**Why.** C106's count (200 of 319 items cross `tracemonkey`'s corridor) is a proof about one
document. The corpus has 25 corridor pages in 7 documents (C89), and our cross-corridor item
count per page is unmeasured. That count is the denominator of any future A3 design: a design
must *reduce* cross-corridor items (the merge is the splice) without raising rows — and C90/C91
showed every route that does it raises them. Measuring the denominator corpus-wide turns A3's
refusal into a statement with a scope.

| Phase | First measurement | Exit check |
|---|---|---|
| **B1** | `tracemonkey`'s 200/319 reproduced from the corpus, then the same count for every document with a corridor page: ours and the reference's items crossing each page's corridor. Read-only. | A per-document table, and A3's admission test restated in its corpus-wide form: **no design passes unless it lowers cross-corridor items without raising `rows`, `differs` or `only-ours` on any document** — with `tracemonkey`'s 449 / 144 / 97 / 52 still the single-document check. |

**Stopping rule.** B1 has no build. If the denominator shows the loss is confined to
`tracemonkey` and `math_batchnorm` (C99's 11 continuations), A3 stays refused and the round says
so; a later round may reopen it only with a design that passes the restated test.

## Workstream C — the costs still open

**Why.** C105's cap moved the gate from 39 to 11 minutes; what remains inside those 11 has not been
re-censused, the one sound OCR saving C109 found has no build, and the bridge is priced only by
C93/C94.

| Phase | First measurement | Exit check |
|---|---|---|
| **C1** | The passes per page today, re-read from the engine: scanned pages 2 (stored + 180°), `scanned_rotated` 0 (its `/Rotate` is honoured), sideways pages 4; the four rotation tests' cost at the cap. | B2 in C109's narrow form: detection skips the stored and 180° passes only where the line-alignment margin is **≥ 3×**; the four rotation tests and `ocr_quality_test` green; every corpus output **byte-identical**; the skipped passes counted per page. |
| **C2** | The per-target times of the whole gate at the cap — C95's census is pre-C105 and C108 measured only two suites. | A table of every target's time at the cap naming the top three, and **one priced candidate** for the next cost cycle (or a recorded accept). |
| **C3** | The legacy bridge re-taken: `.doc` documents per-run and per-document seconds, and its share of the corpus's cost, on the current tree. | Either a byte-identical build that lowers it (the C93/C94 shape: identical bytes, fewer seconds) or an explicit accept recorded in this plan with the number. |

**Order and stopping rule.** C2 is read-only and can refuse cheaply, so it runs before C1's build
if both are admitted in the same round; C1's build is small and its gate is the rotation tests;
C3 is last because C97 already showed the bridge cannot be replaced, only made cheaper.

## Cycles planned

| Cycle | Workstream | What it is | First measurement | Exit check |
|---|---|---|---|---|
| C111 | A1 | **Measured, read-only — one holdable pair among the published-but-unheld fields:** `content_layer` (both sides, furniture 95 against 104) and `hyperlink` (19 against 33) carry values on both sides; captions (3 items) and `code_language` (88) are the reference's alone; annotations, references, footnotes, image and meta are empty on both. | the per-field, per-side coverage counts (**done**). | The table and the pair — **`content_layer`'s furniture count**, exact on nine of the seventeen documents that have any. |
| C112 | A2 | **Kept — the ratchet holds the page's furniture:** `furniture_ours` / `furniture_theirs`, the items whose `content_layer` says `furniture`, exactly in both directions with the page count's argument. Baseline regenerated: **95 against 104**, only the two fields added; a baseline edited to 2 on `irs_f1040` is refused by name. | its per-document values (**done**: 95/104, exact on nine of seventeen documents). | `corpus_report_test` 16 green, the mutation refused (`furniture read: 2 → 1 (the reference has 5)`), baseline regenerated, documentation green at 1,505. |
| C113 | B1 | **Measured, read-only — A3's denominator:** 27 corridor pages hold **89 splices** — our items that cross the corridor while holding two or more of the reference's lane blocks (49 `tracemonkey`, 23 `math_seq2seq`, 16 `irs_f1040`) — against 284 crossing items of ours and 143 of the reference's. `tracemonkey`'s 200/319 does not re-derive: the share does (165 of 271, 60.9%), the absolute cannot, because C106 measured C90c's reverted itemisation. | `tracemonkey` 200/319 reproduced, then every corridor document (**done** — see above). | The table and A3's restated admission test: lower the 89 without raising rows, differs or only-ours on any document. |
| C114 | C2 | **Measured, read-only — the gate's minutes** at the cap: `cli_test` **147 s**, the Docling oracle 63 s, the OCR suites 62 s between them, out of **658.5 s** summed (666 s wall, 1,504 passed, 1 ignored). The candidate is the **debug binary the end-to-end tests spawn**: a debug conversion is 6.1× the release one (1.87 s against 0.31 s on `tracemonkey`), so an `opt-level` for the conversion crates is worth a priced build; an incremental rebuild costs 9.7 s. | Per-target times (**done**). | Top three named, one candidate priced (**done** — the debug binary). |
| C115 | C2 (skip the half turn) | **Kept — a page flush on its left does not read the half turn:** ink edges on a decoded sample, left ≥ 0.5 × right with a 2.0 margin and ≥ 4 ink lines drops the 180 candidate; `scanned.pdf` **57.8 → 37.8 s (−35%)**, `invoice_scan` **20.7 → 11.8 s (−43%)**; `08_upside_down` still turns. | the saving on a clearing page (**done**) and the gate's own fixtures (**done**: census table above). | 4 rotation tests, `ocr_quality` 5 passed, identity 166 files × 2 empty on the final measure. |
| C116 | C3 | **Measured, accepted — the bridge is 13.12 s of the 17.19 s corpus (76.3%) and 4.45 s a run.** Per document 3.16–3.89 s, and 3.0–3.6 s of each is LibreOffice arriving. Two builds refused by numbers: the server-start flags save **0.00 s**, and a reused profile saves **0.60 s a conversion (15.7%)** but loses one of two concurrent conversions (exit 1, no output) — the lock the fresh profile exists to avoid. The remaining lever is a cross-process conversion cache (the whole 13.12 s after the first run), which puts text at rest and is the owner's decision. | Per-document and per-run `.doc` seconds (**done**), and the corpus's share (**done**). | Accept recorded: 76.3% of the corpus, with both candidates priced. |
| C117 | A (the widget row) | **Measured, read-only — the form's widget row itemised:** 66 vs 51 is 39 agreed, 15 answered by the reference's *text* and 12 alone; 17 of the surplus is page 2, where the reference types no checkbox at all, and the 4 missing are C24's boxes. | the row-by-row pairing of `compare_documents`. | the classification, and one keepable candidate (C118). |
| C118 | A (the widget row) | **Measured, refused —** giving each box of the dependent table its own phrase (nearest owner) is more precise per item and reads worse per document: twice built, twice reverted. Nearest owner alone drops 9 boxes (66 → 57, recall 47 → 38); with the line walk as a fallback it holds 66 and lifts precision 39/54 → 44/59, but agreement 99.9 → 99.4%, order 96.832 → 95.109% and placed items 359 → 346, and the compare mode refuses it. | the five duplicated captions and the rows they sit on (**done**). | The corpus report green on the expanded rows — it is not: the duplicates are what the row's block alignment is made of. |
| C119 | C1 (C109 re-run) | **Measured, refused —** B2's one-pass form: the detector is 62–72% of a scanned page (one pass 9.6–18.5 s, five pages in the corpus), but the aligned-edge measure identifies the flush edge, not the top — every turned copy has the opposite edge at 1.00, so the symmetric margin is 1.0×, and only the left edge separates (3.0× on the photograph and `scanned`, 1.1–1.5× on justified text), not well clear of C104's 1.59×. `ccitt_scan` renders flat and carries no signal. | the measure over all eleven fixtures (**done**) and the detector's per-page cost (**done**). | Refused; no build. |
| C120 | A (C112 reviewed) | **Kept — one walk and one hold, no reading changed.** The three `texts` counts share `count_texts`; the four page-like holds share one `hold` closure, messages byte-identical. C112's tests were necessary but not sufficient: nothing exercised the counters, so a count reading the wrong key left all four rule tests passing. | the counters' own reading of `content_layer`, `label` and `formatting` (**done**: 2/0, 1/0, 1/0). | The suite green (ui **138**, +1; `compare_mode_test` 18), fmt clean, `compare-baseline.json` byte-identical. |
| C121 | A (the label rows) | **Kept — every label's answered and agreed count is held:** 206 per-label pairs over 61 documents, a fall in either refused (`list_item recall: agreed 12 → 0 of the reference's 34`), rises allowed and unknown labels holding nothing. The label table was the one reading C97 and C117 lost without moving a held number. | the per-label pair in `diff::Numbers` and the baseline (**done**: 206 rows, no previously held value moved). | Corpus report green after the regeneration (16), a mutated baseline refused by name, ui 139, compare_mode 18. |
| C122 | C2 (C114's candidate) | **Kept — the debug binary's conversion is optimized:** four `[profile.dev.package.*]` tables at `opt-level = 3`; `tracemonkey` in the debug binary **2.99 → 0.56 s**. The gate: **exit 0, 105 targets, 1,506 passed, 1 ignored, 619.04 s wall / 609.0 s summed** against C114's 666 / 658.5 — **−47 s**. The candidate's premise did not hold: `cli_test` is flat at 144.5 s (147.2), and the gain is `real_corpus_test` −23.2, `determinism_test` −11.6, `docling_golden_test` −12.4, against `documentation_test` +24.3 from its nested `cargo test -- --list`. | the gate's wall and per-target times (**done**) and the debug binary's cost (**done**: 5.3× on `tracemonkey`, unchanged on one page). | Gate green; the per-target deltas recorded; a same-tree A/B named as the way to attribute them. |
| C123 | A (the label rows) | **Measured, read-only — `irs_f1040`'s `list_item` row is a label, not a miss:** the reference's 34 `list_item` (page 1's income lines and the dependents headings, numbered from `1 a`/`b`/`c`) are **answered 34/34, agreed 0/34**; 22 are words our paragraphs carry and 12 sit inside one of our eight tables — none is missing. Closing the row needs Docling's marker heuristic on form lines, which C118 measured at agreement −0.5 points and order −1.7. | the both-sides label counts and the 34 items' whereabouts (**done**). | A census over both JSONs; no build, nothing changed. |
| C124 | A (the caption row) | **Measured, read-only — `tracemonkey`'s 12 captions: 6 agreed, 1 spurious, 5 spliced.** Five (`Figure 1`, `2`, `6`, `9`, `11`) sit **inside our paragraphs** — the left column's sentence, the caption's words and the right column's, with no boundary at either gutter — which is the splice `a_caption_beside_column_text_is_spliced_into_it` pins and `RUN_GAP_EM` (1.5 em) causes in `runs_of`. The spurious one is `Figure 7 shows…`, a sentence about a figure. Two priced builds: cut the run at the caption's lane (needs the ratchet regenerated and read); require a marker number on the caption rule (45 of the 56 committed captions start word+number, and the 11 that do not are Office chart titles on another path). | the per-caption whereabouts (**done**) and the recipe-label census (**done**: 45/56). | The census and both prices; nothing built. |
| C125 | A (the caption row) | **Refused, both builds measured.** The cut is not a threshold: the caption and the right column's first line are **one PDF span** (`[317.0→781.9]` holding `Figure 1. … primes is`), and the caption's continuation interleaves with the column's lines in reading order (ours `primes is records a trace tree…` against the reference's `primes is initialized…`), so recovering the item is C17a's column model. The marker number is refused on our own side: **16 of our 59 captions carry no number and 11 of those agree** with a reference caption, so the rule trades 11 agreements for 1 spurious caption. | both prices re-derived from measurement (**done**: the span dump and the 62-document caption census). | Refused with its scope — `tracemonkey`'s caption row stays as C121 froze it. |
| C126 | C2 (C122 re-run) | **Measured — the profile's own 49 s, and C122's `documentation_test` claim corrected.** One tree, two gates: **674.58 s / 665.9 s summed without the tables against 611.93 / 604.5 with them** (both exit 0, 1,507 passed, 1 ignored). The 61.3 s summed includes 12.2 s of `documentation_test` cold start, so the profile is worth **49.1 s** — `real_corpus_test` −22.9, `docling_golden_test` −12.8, `determinism_test` −12.0, `corpus_report_test` −3.4, `cli_test` −3.0. `documentation_test` is 8.67 s alone, 8.82 s in workspace context, 8.44 s in a warm gate, 20.66 s on the first gate after a rebuild and 33.0 s at C122: its nested `--list` calls cost ~8.5 s and the rest was the cold target directory. No cut: list mode prints no `Running` headers, so the calls cannot be merged. | like-for-like wall and per-target times (**done**), and the nested-call audit (**done**). | Both gates green; the 49 s recorded; C122's 33 s explanation superseded. |
| C127 | A (the footer row) | **Refused by the ratchet.** `irs_f1040`'s 5 `page_footer` items are answered 5/5, agreed 0/5 — all five read as paragraphs (the corpus states 70 footers in 7 documents). A bottom-band rule (words, ≤140 chars, bottom 5.5% of the page) caught them — furniture 1 → 6 against the reference's 5 — but took five of the reference's `text` items with it (recall 315 → 310) and regressed `basicapi` (rows that differ 1 → 2, furniture 3 → 4, recall 1 → 0). The band cannot separate a stamp from a column's last line; that needs the footer to **return** on the next page. | the row, the corpus footer count and the rule's exact cost (**done**). | Refused and reverted byte-identical; the ratchet's message recorded. |

C111 opens the round because it decides what the rest can hold; B1 follows because it is
read-only and turns A3's refusal into a scope; the cost cycles come last because the reading's
scope is decided before its speed. **C111–C114 and C117–C119 have run** (two censuses, the furniture row, the gate's census, the
widget census, C120's review and three refusals); **C115 and B2 are refused by measurement**, and
**C116 records the accept**. Every cycle in round 4 has now been measured, so the round is closed;
**C121** (the label rows) was opened by the owner afterwards and is the only cycle since.

## Suite facts (held by `documentation_test`)

The workspace's minimum Rust is 1.92 (`rust-version` in `Cargo.toml`); the toolchain it is built
with is pinned at 1.99.0 in `rust-toolchain.toml`, and README states both.

The workspace builds with zero warnings, and the suite holds 1,538 tests on Linux (`cargo test --workspace -- --list`; Windows lists fewer, `job_test` being Unix-only).
A full-suite run also needs the `docling-core` oracle. `docling_core_accepts_our_documents`
fails rather than passing silently when no interpreter loads it: point `DOCLING_PY` at a
Python with `docling-core` installed (`~/.venvs/pdfextractor-docling/bin/python` on the
machine this was developed on), or opt out in so many words with `DOCLING_SKIP_ORACLE=1`
for a run that checks the schema alone. `scripts/test.sh --full` uses that venv when the
interpreter exists, and otherwise stops before compiling with the same two options; it
never opts out on the caller's behalf, so a gate that stops here reads as setup and not
as a regression.

There are 157 end-to-end tests in `cli_test` that run the built binary as a child process.
The golden binary `docling_golden_test` has forty-four tests in the binary: the corpus-wide conformance check, nineteen fixture checks, a version check, twenty-one comparison units and two acceptance tests.
62 real Docling conversions are committed under `test-data/golden/docling/`.

## Cycles run in round 5 (C128–C142)

| Cycle | Workstream | What it measured or built | Its own check | Where it stopped |
|---|---|---|---|---|
| C128 | A | **Measured, read-only, and its build refused.** Scope: 7 of 56 captions mid-block in 2 documents. The build: `runs_of` cuts a row where a cell opens with a caption marker, and the line assembly keeps that run apart — which makes the caption an item with the right label (the pinned test rewritten to expect it). The ratchet refused it: `math_batchnorm` rows only ours 69 → 70 and recall 105 → 104, `math_layernorm` recall 280 → 278, `tracemonkey` differing rows 144 → 147. The caption's bbox is the whole cell, so the row still does not align with the reference's caption, and the extra item costs three documents. | the splice census (**done**: 7 in 2 documents, 48 citations excluded) and the cut's exact cost (**done**, the ratchet's three lines). | Refused and reverted byte-identical. What it leaves: the caption's **extent** — the item must end where its lane ends, not where the cell does — which is the column model proper. |
| C129 | A | **Measured, read-only — the caption's lane is exact.** The rows around `tracemonkey`'s `Figure 1` put the caption's words in a lane at **x = 317** across rows 7–9: `… Eratosthenes. primes is` / `initialized to an array of 100 false values on entry to this code` / `snippet.`, and their concatenation is **byte-identical to the reference's caption**. Our assembler leaves that lane after `primes is` and takes the next row's left column, which is the splice. Lane starts are stable (317 against 54/66), ends are not (a span's box runs past the page). | the row dump and the concatenation against the committed reference (**done**). | The design for C130: C128's cut plus a lane pass — a caption line collects the following lines at the same left edge until a row has none. |
| C130 | B | **Refused on the cycle's own criterion — one held number fell.** The pass already exists (`mark_furniture`: a margin line repeated on two or more pages, digits folded to `#`). The build relaxes it for the **foot band** between **neighbouring** pages: a shared run of whole words, eight characters and two words. It fires on **1 of 62 documents** — `irs_f1040` gains **2 `page_footer`** items (page 2's `Form 1040 (2025)` and page 1's merged foot, which carries three of the reference's five) — but the ratchet shows `furniture 1 → 3` against `text recall 315 → 314`. Two facts it had to learn: the form's foot is one merged paragraph (so the match must be a word run, not a prefix), and `furniture_key` folds `Form 1040` to `form#` (nine characters, two words). | the 62-document byte comparison (**done**: 1 changed) and the ratchet's exact line (**done**). | Reverted byte-identical; the deliberate accept would be the repo's `CORPUS_BASELINE=update` path, and is the owner's call. |
| C131 | C115 review | **Kept — the half-turn check's own weight cut, and no decision moved.** C115's rule was kept on its numbers, so the diff was reviewed for what it carried: `read_turn` widened to return `OcrResult` while all three call sites only re-scored it; `ink_span` walked the line bands a second time behind a 7.5% threshold nothing justified; `aligned_edges` held a bare `3.0` pixel floor; the `edges`/`cleared` pair logged the same fact twice; and the helpers sat outside `#[cfg(feature = "tesseract")]`, so a no-feature build had gained two `never used` warnings. All cut: one pixel pass, one `is_some_and`, `DETECT_EDGE_FLOOR_PX`, `INK` → `SAMPLE_INK` (the crate already has `preprocess::INK = 128`), helpers gated. | the four fixtures' edge shares re-read under the new code — 1.00/0.25, 1.00/0.17, 1.00/0.33, 0.14/1.00 — **identical to C115's record**, and the shares are the rule's whole input (**done**); `rustfmt --check`, `clippy --all-targets -D warnings`, 20 unit + 5 integration tests, no-feature check 0 warnings (**done**). | Kept. `DETECT_EDGE_MARGIN` 3.0 (calibrated to `scanned.pdf`'s 3.03, now saying so) and `DETECT_EDGE_LINES` 4 stay; MARGIN 2.0 for headroom is priced as a behaviour change and not taken here. |
| C132 | A | **Measured, and its build refused on a second document.** C128's cut plus C129's lane pass, built and run: a caption that stands beside text opens a lane at its left edge, `runs_of` breaks the row before and after the caption's cell, and the line assembly will not merge a cell at that lane with one off it. It hits its target exactly — `tracemonkey`'s `Figure 1` becomes `Figure 1. Sample program: sieve of Eratosthenes. primes is initialized to an array of 100 false values on entry to this code snippet.` at x = 317.01 over its three rows, character for character the reference's caption. | the caption against the committed reference (**done**: text, x and three rows) and the 62-document ratchet (**done**: `math_batchnorm` rows only ours 69 → 81, `math_seq2seq` 59 → 60). | Refused and reverted byte-identical. The lane is right about captions and too broad about x: `math_batchnorm` has no gutter cut, and its right column starts at the 311–319 its captions register lanes at, so every row below splits into two items that are not captions. The narrow form: register a lane only when the caption starts at or after a **known gutter**, with `tracemonkey`'s `Figure 2` as the second target. |
| C133 | A | **Measured, and its build refused again — the gate that would make the lane free cannot fire where it is needed.** C132's narrow form built: a lane only where the caption stands at or past a known gutter. `tracemonkey`'s `Figure 1` is exact again (x = 317.01, three rows, the reference's text character for character), but `math_batchnorm`'s captions are genuinely at its gutter (311.0, 319.3, 328.7) and its body rows are spliced across two columns, so every caption split also separates the two columns: rows only ours 69 → 79, recall 105 → 104; `tracemonkey` loses 4 items, 1.2 points of reading order, a picture and a form item. The stricter gate — a lane only where the column cut already ran (`cut`) — was measured too and makes the caption vanish. | the caption under both gates (**done**) and the ratchet under the gutter gate (**done**: the numbers above). | Refused and reverted byte-identical. The finding: the caption's box reaching past the page (`[317.0→781.9]`) is what makes `reads_as_columns` refuse its row, so the row that needs the lane is never cut — the gate is unsatisfiable where it is needed. Next form: let the column test ignore a **caption cell's** right edge, so the caption's row is cut like the rows around it; then the lane is a consequence of the cut and `math_batchnorm`'s spliced body stays put. |
| C134 | A | **Measured, and refused on one number — the caption's ordering, not its extent.** The lane moved to the run level: `runs_of` breaks before a caption cell whose box runs past the page (C129's `[317.0→781.9]` on 612 pt), remembers that x as a lane, and `caption_lanes` builds the caption's line from the runs at it. `tracemonkey`'s `Figure 1` is exact — x = 317.01, rows 140.7–170.2, the reference's text character for character — and `math_batchnorm` is **identical to baseline** (69 / 97 / 45), which is what the overrun gate buys over C132's and C133's. | the caption against the reference (**done**) and the ratchet (**done**: one line, `tracemonkey` reading order 85.180% → 84.462% over 184 matched block(s); every other number unchanged). | Refused and reverted byte-identical. The reference puts the caption at index 35, after the right column's code block; we put it at 23 by its first line's top. Extent right, ordering wrong — the ordering half of C17a: insert a caption after the group it sits under **in its own x range**, not by its top. |
| C135 | A | **Measured, and nothing moved — the caption's placement is not a paragraphing question.** C134's lane plus the rule its own record named: insert the caption after the group it sits under at its own x range. The caption stays at index 23 and the ratchet's one line is identical (`tracemonkey` reading order 85.180% → 84.462%): the block the reference puts before its caption is the right column's **code listing** (x = 317, rows 73–130), and our reading has no text element carrying it, so there is nothing in the leaf to place the caption after. | the caption's index in both readings and the code listing's absence (**done**); the ratchet (**done**, unchanged). | Refused and reverted byte-identical. **The caption lane is parked here**: five cycles (C128, C132–C135) have settled its rules and measured its one cost, and that cost is the **ordering half** of C17a — a column-by-column block order, plus the missing code listing — not a caption rule. Next cycle from another workstream (B or C) unless the ordering half is scoped on purpose. |
| C136 | A | **Measured, read-only — the caption lane is worth zero on every held number.** C134's exact build run against the corpus with both label panels compared: `caption` 60 / 56 answered 39 / 56, agreed 31 / 56 · 55.4%, 17 reference captions unanswered — **identical with and without the lane**, and every other label identical too. The six captions the lane makes exact were already credited while spliced into their paragraphs; the lane's only measured effect is its cost, `tracemonkey` reading order 85.180% → 84.462%. | both label panels side by side (**done**) and every moved line (**one: the order line**). | Refused and reverted byte-identical. **The caption half of A closes as priced at zero**: its gain is a quality one the panel cannot see, and the remaining work is the ordering half of C17a. Next cycle takes the panel's largest lever: `list_item` answered 275 of 301 and agreed 70 — 205 items read as another label. |
| C137 | panel | **Measured, and refused on the per-label holds — a net gain the ratchet cannot hold.** Census: 184 of the `list_item` gap sits in seven documents and every one is a bibliography (`arxiv_attention` 43 vs 3, `math_seq2seq` 29 vs 0, `math_layernorm` 32 vs 2 …), where Docling reads each entry as an item and we read each as a paragraph. The entries arrive as separate leaves, so the build is a page post-pass: runs of three or more `paragraph` items at one edge, each with an entry's comma inside 20 characters and a four-digit year, become `list_item` (comma-in-20 measured 70% precise against 45% for comma-anywhere). | the census (**done**) and the ratchet (**done**: `list_item` 117 → 153 ours, agreed 70 → 105, precision 73.7% → 80.8%; `text` agreed 2176 → 2169, the seven losses on `arxiv_attention` −5 and `math_seq2seq` −2). | Refused and reverted byte-identical, patch kept at `/tmp/c137-list_item.patch`. Net **+28 agreements** for one label's −7: the accept is the owner's call (`CORPUS_BASELINE=update` after re-applying), as C130's was. |
| C138 | panel | Price the seven `text` losses C137 was refused on: a sentence-opener test on the entry predicate (an entry opens with an author, a body paragraph with `In`/`The`/`We`), measured against the ratchet. | the ratchet (**done**: identical panel — 153 `list_item` rows, 105 agreed, `text` 2169) and the label diff against the baseline (**done**: the ten `arxiv` items are numbered entries `[7]…` the golden text does not carry, and the two `seq2seq` ones are `Merri ¨ enboer` against `Merrienboer` — the key cannot match either label). | Refused and reverted byte-identical; the openers test buys nothing, and the −7 is the answer key's reach rather than a mislabelling, which is the case to put to the owner for a baseline accept. |
| C139 | panel | Read a bibliography's `[7]` as the entry's marker rather than its text, in three placements: the generic marker split, the split guarded inside the reference-list pass, and the split inside the post-pass alone. | the panel for all three (**done**: 199 rows/142 agreed but the layout invariant red; 162/114 with the invariant red then green; 153/105 — identical to C137 — with the layout suite green) and the invariant's own lesson (**done**: a marker on a paragraph is dropped, so brackets leave the document unless the item is an entry). | All three refused. The third earns nothing and the family is exhausted: five predicates, three cycles, the same seven unmatchable rows. `list_item` is blocked on the owner's baseline decision, not on another predicate. |
| C140 | panel | Find where `formula`'s 59 unanswered reference items are and what holds them: the golden writes every display equation with empty `text`, so the report pairs by position, and the census flips its bottom-left boxes into our frame to ask which of our blocks stands there. | the census (**done**: 58 inside one of our paragraphs, 25 already formulas, 8 nothing, 2 list items, 1 caption) and the shape rule's three blockers (**done**: the bracket blacklist, the 90-character cap, the flattened-subscript word rule; a probe showed the reader sees the spans, so the loss is the cut). | One build — brackets no longer disqualify a formula — moved `formula` 80 → 86 rows, 73 → 75 agreed, `text` held, and cost a caption (60/31 → 59/30) and a `math_seq2seq` row only ours. Refused and reverted; `formula` sits above the caption test, so widening the shape reaches captions first. |
| C141 | panel | **Landed — C137's reference-list build, with the baseline accept taken deliberately.** The patch (unformatted since the cycle it was refused in) re-applies clean to `b39c162`; `looks_like_an_entry` (a comma inside the first 20 characters and a four-digit year) and `reference_list` (three or more `paragraph` items at one left edge, each an entry) label a page's bibliography `list_item` with no marker, in a post-pass, on **2 of 62** documents. | the ratchet's refusal by name (**done**: `list_item` 117 → 153 rows, 70 → 105 agreed, 73.7% / 23.3% → 80.8% / 34.9%; `arxiv_attention` text recall 373 → 368, `math_seq2seq` 248 → 246) and the baseline diff it was accepted with (**done**: 20 lines in 2 documents — `arxiv_attention` `differs` 95 → 87 and `contained` 19 → 27, `math_seq2seq` `same` 84 → 93 and `differs` 89 → 80; headings 227 of 234, census 503, every other label line identical), re-run plain over the written file (**16 passed**). | **Accepted: +35 `list_item` agreements for −7 `text`.** The seven are unmatchable key entries (C138), not misreadings: an item answered by our `list_item` no longer agrees at `text`, and the reference's own text for them is the `[7]` numbering the golden does not carry and `Merri ¨ enboer` against `Merrienboer`. What is left of the row: `math_layernorm`'s merged bibliography and `irs_f1040`'s form labels (the reference's reading of a grid). |
| C142 | panel | **Measured, and refused on the per-document holds — the cut is right and too wide.** C140's alternative route to its 58 merged equations: cut by position rather than by shape. A line carrying a relation, set in from the body's left edge and short of its right one, breaks the group and is `formula`; `formula_shaped` untouched, so the caption cascade is not reopened. | three builds (**done**): position alone `formula` 80 → 132 rows / 73 → 99 agreed but 5 documents worse (tracemonkey only ours 97 → 110); + a display ends no sentence 119 / 93; + `set_apart_equation_shaped` (brackets allowed, no cap, one unknown long word, mis-decoding marks still out, hanging indent out) **88 rows / 81 agreed, `text` 2169 → 2172**, cost 5 one-sided rows in 4 documents (`math_batchnorm` differs 97 → 98; `math_gan` 70 → 71 and only ours 88 → 90; `math_layernorm` 76 → 78 and 72 → 73; `math_seq2seq` only ours 59 → 60). | Reverted byte-identical, patch at `/tmp/c142-display_cut.patch`. The rows are structural: our line builder sets several displays on one baseline. Next: split a line where the page sets the gap between two displays — and C143 found what the key holds there (one item, not three). |

## Round 5 — closed (C128–C142)

**Why it opened.** Round 4 closed with its scope stated and named three things a fifth round would
take; C128 named the first with a number and the round ran fifteen cycles — seven on the column
model, one on the footer pass, one reviewing C115's OCR build, and the six that the label panel
became once C136 measured the lane at zero.

**Workstream A — the column model (C17a).** Five cycles settled the caption lane's rules and two
measured what it is worth. Where it fires it is exact: C132–C134 make `tracemonkey`'s `Figure 1`
the reference's caption character for character at x = 317.01 over its three rows. Where it is not
gated by an overrun it splits a two-column page that has no gutter cut — `math_batchnorm` rows only
ours 69 → 81 in C132, 69 → 79 in C133 — and where it is gated (C134) its one cost is
`tracemonkey`'s reading order, 85.180% → 84.462%. C136 then put both label panels side by side and
the lane moved **no held number at all**: the six captions it makes exact were already credited
inside their paragraphs. C135 found why the ordering half cannot be finished inside the
paragraphing — the block the reference puts before the caption is the right column's **code
listing**, which our reading has no text element for. **A closes priced at zero**: the caption lane
is a quality the panel cannot see, and what is left is a column-by-column block order plus that
listing.

**Workstream B — the footer repeat pass.** C130 built it: the foot band between neighbouring pages,
matched as a shared run of whole words. It fires on 1 of 62 documents, gains `irs_f1040`'s 2
footers, and the ratchet refused it — `furniture 1 → 3` against `text recall 315 → 314` — because
the form's foot is one merged paragraph and a footer is not the only thing a bottom band holds.
**B closes refused**, its trade recorded rather than taken.

**Workstream C — the `.doc` cache.** Not built. It puts extracted text at rest, which is the
owner's decision, and it stays under *Blocked*.

**The label panel (C137–C142).** The panel was the round's largest lever and the cycles took it in
two families. `list_item`: C137 measured where its 184-item gap sits (a bibliography in seven
documents, read entry by entry as a paragraph) and the ratchet refused the build; C138 traced the
seven `text` agreements it cost to the answer key — numbered `[7]…` entries the golden's text does
not carry, `Merri ¨ enboer` against `Merrienboer` — and C139 exhausted the marker family in three
placements. **C141 landed it with the accept**: a page's reference list is read as a list by rule
(three or more entries at one edge), `list_item` **117 → 153** rows and **70 → 105** agreed (80.8%
precise, 34.9% recall), `text` agreed 2176 → 2169, on a 20-line baseline diff in two documents.
`formula`: C140's census put **58 of the reference's 94 textless formulas inside one of our
paragraphs** and refused the shape route (it reaches the caption test first); C142 took the position
route in three measured builds, the last reading `formula` **80 → 88 rows / 73 → 81 agreed** and
`text` 2169 → 2172 for five one-sided rows in four documents — refused as a trade, with the cause
named: our line builder sets several displays on one baseline where the reference has one item each
(`math_layernorm` page 2 holds three equations on one line). C143 then found the key's side of that
line: it holds **one** formula carrying all three parts, so the two rows the split adds are the key's
merging, not our misreading.

**Where the suite stands at the close.** `list_item` 153 rows / 105 agreed, `text` 1,603 / 2,169 of
2,919 (74.3%), `formula` 80 / 73, `caption` 59 / 30, `table` 90 / 58, `section_header` 235 / 187,
headings **227 of 234**, `tracemonkey` order **85.2% of 183 matched blocks**, census **503**
reference items on no row. The baseline was rewritten once in the round (C141) and every other
cycle reverted byte-identical; the plan's own counts are the ones `documentation_test` holds.

**What a round 6 needs, in order.** (1) **The `formula` accept.** C143 built the split C142 named and
measured it: the position cut with the split reads **86 of 132** `formula` items against 73, and
three more `text` ones, for **12 one-sided rows and 4 differing rows** in four documents. The reading
is right — C143 showed the reference merges the same three parts we were merging — so what is left is
the owner's decision on the rows, exactly as `list_item` was at C140. (2) **The column-by-column block
order** — C17a's ordering half, and the code listing before the caption, because without it
the caption has nothing to follow. C144 priced that listing: **88** reference `code` items, **85 of
them without a box**, so three can ever be scored, and the lane that reads them costs C132/C133's
rows — a quality item, not a panel win. (3) **`list_item`'s remainder**: `math_layernorm`'s merged
bibliography and `irs_f1040`'s 34 form labels, which C123 showed are answered and unagreed and
which cost agreement and order to close. (4) **The `.doc` conversion cache**, on the owner's
decision. Each cycle still either lowers a held number or is refused and reverted byte-identical,
as C130, C132–C135, C137–C140 and C142 were.

## Round 6 — closed (C143–C153)

| Cycle | Workstream | What it measured or built | Its own check | Where it stopped |
|---|---|---|---|---|
| C143 | panel | **Measured, and refused — the split is right about the page and finer than the key.** C142's cut plus the line-assembly rule the round asked for: two equation-bearing runs are not joined across a ≥ 1.5 em gap, so the three parts of `math_layernorm` page 2's equation (x 155.05 / 250.87 / 341.73, gaps of 2.1 em) are three lines and three `formula` items. | the geometry first (**done**: one printed line at y ≈ 402, the number `(2)` at the margin) and the ratchet (**done**: `formula` 80 → **101** rows / 73 → **86** agreed, `text` 2169 → 2172, cost 12 one-sided rows and 4 differing rows in 4 documents — `math_batchnorm` only ours 69 → 73, `math_layernorm` 72 → 77, `math_gan` 88 → 90, `math_seq2seq` 59 → 60). | Reverted byte-identical, both patches together at `/tmp/c143-display_split.patch`. **The finding corrects C142:** the reference holds **one** `formula` at that line (t 394.1–420.5) carrying all three parts, so the split earns one agreement and adds two rows the key does not have. The `formula` family is now an accept decision, like `list_item`'s after C140. |
| C144 | panel | **Measured, read-only — the code listing is worth three items, not eighty-eight.** Round 6's second item is the block order, and C135's prerequisite for it is `tracemonkey`'s code listing. The census: the reference holds **88** `code` items — `README` 84, `tracemonkey` 3, `drawing` 1 — and **85 of them carry `prov: []`**, no page and no box, so no reading can pair them (the panel has no `code` row and the no-row census excludes them for the same reason); `drawing`'s one is a Russian digest the reference mislabels. | the three placeable items (**done**: `tracemonkey` pages 2 and 3, numbered listings x 317–505, page 2's lines 1–6 at y 72.8–130.0) and where we hold them (**done**: all three inside our paragraphs — page 2 splits lines 3/5/6 into paragraphs at x = 317 and splices lines 1/2/4 into the left column, `required4 for (v`). | No build. Reaching them needs the lane C132/C133 measured at **+10…12 one-sided rows** (and −4 items, 1.2 points of order), or C134's gated lane at −0.7 points of order; three agreements do not pay for either. `Run` also carries no face, so a monospaced rule needs new plumbing from the parser for the same three items. The ordering half of C17a stays a quality item. |
| C145 | panel | **Measured, and refused on one document — the bibliography's leaf is read as a run of entries.** `math_layernorm`'s 32 entries stand at x = 108 with continuations at 118, and the paragraphing broke on that indent, so each paragraph began with the previous entry's tail; `hanging_edge` only knew C57's one-entry leaf. The build reads a leaf whose lines return to its edge from one indent as a run, with repetition as the discriminator (one return is the first-line-indent paragraph). | three builds (**done**): no content test `list_item` 153 → 185 rows / 105 → 154 agreed but 5 documents worse; + a reference-list gate 171 / 133 and 2 worse; + continuations of any length **184 / 136** (84.5% precise) with `text` 2169 → 2152 and **one** document worse (`math_gan` 67 → 50). | Reverted byte-identical, patch at `/tmp/c145-hanging-list.patch`. The cost is C141's post-pass reaching runs it was never measured on — `math_gan`'s algorithm steps, a crop label and its advantages prose read as entries — so the next gate belongs on that pass, not on the edge. |
| C146 | panel | **Measured — the two rules isolated, and the trade belongs to the pair.** C145's hanging split run with C141's reference-list pass short-circuited: `text` agreed **2176** (baseline 2169) and **no document worse**, `list_item` back to 116 / 70 because the pass is off. | the isolation (**done**: the split is a pure gain on `text`; all of `math_gan`'s loss is the pass on the new paragraphing) and the pair (**done**: `list_item` 153 → 184 / 105 → 136 agreed, `text` 2169 → 2152, `math_gan` the only document worse at 67 → 50 with **character agreement 100.0%** and rows 192 → 206). | Refused, patch kept at `/tmp/c145-hanging-list.patch`. The split cannot land alone — with the pass off `list_item` returns to 116 / 70 and un-earns C141's accept — so `list_item`'s remainder is now a paired accept decision, not a gate. |
| C147 | panel | **Measured, read-only — the 17 rows are the alignment's, and no gate on the reading can
reach them.** The next thing round 6 named was a gate excluding the pass from pages that are not
reference lists, so the cycle first asked what a gate could change. A printed marker does not exist:
**0** of the reference's `list_item`s begin with `[n]` in six documents (43 / 29 / 32 / 41 / 39 / 34
items, Docling strips the enumeration), so a bracket test would keep `math_gan` and lose the other
three bibliographies. | the item counts page by page (**done**: `math_gan` pages 1–6 identical, page 7
30 → 27 `paragraph`s, page 8 **3 → 18 `list_item`s** / 27 → 7, page 9 **2 → 17** / 18 → 0, against the
reference's 18 + 2 and 16 + 0); and the words' places (**done**: re-pairing the reference's 70 `text`
items by place answers **58** in *both* readings, the same rows unmet). | Read-only, no build. The pair
reads the bibliography item for item, and `label_group` already folds `paragraph` into `text`, so the
−17 is the document-wide sequence alignment reacting to 40 new items on one page — not a labelling
mistake, and not something `reference_list` can give back. C148 then tested the alignment reading (C148's row
dump) and refuted it. |
| C148 | panel | **Measured — the pair's 17 lost `text` rows are the reference's own fragments, on the wrong pages.** C147 sent the next cycle after the alignment; the code refutes that before a measurement does (`align` is a full global DP over `MAX_BLOCKS` 2,000, so math_gan's 194 blocks never truncate and a prefix optimum cannot move for items added later). A temporary `PDFEXTRACTOR_ROW_DUMP` in `compare_document` printed every row with a reference `text` item, for math_gan, at HEAD and with C145's patch. | the two dumps (**done**: the *same* 48 rows in both readings; across **eleven** rows — six on page 8, three on page 9, one each on pages 4 and 7 — **26** reference `text` items carry `prov` pages **3 and 6** while standing on a row our reading places on another page), and the account of the −17 (**done, and it closes to the item**: the row's rule gives **23** fragment agreements at HEAD and **6** under the pair, 23 − 6 = 17; at HEAD our block there is `paragraph@8`/`9` — body group, agreed; under the pair `list_item@8`/`9` — answered and not agreed. The other nine are rows the pair never relabels: six still agree because their block stays body text (2 in page 4's paragraph, 4 in the `paragraph@8` row whose words are just `z`), and three were already `list_item` at HEAD so were never agreed (2 on page 7, 1 on page 9)). | Read-only, probe reverted, tree byte-identical at `d422891`. The pair's cost is now accounted item for item: +31 `list_item` agreements against −17 on fragments of those same entries that the key labels `text` on the wrong page — so C147's alignment reading is withdrawn, and the accept's argument is that the reference is wrong on those rows. The recut itself is free: page 8's six fragment rows become five and page 9's three become four, but each page carries the same fragment total in both readings, so no agreement is made or lost by the regrouping. |
| C149 | panel | **Landed — the `list_item` pair, the accept round 6 left open.** C145's patch re-applied clean to `65df38d`, and the baseline was rewritten from its run (`CORPUS_BASELINE=update`) — the owner's decision, taken with C148's item-for-item account in hand. | the panel (**done**: `list_item` 184 rows / 136 agreed of 301 — 84.5% precise / 45.2% recall, from 153 / 105; `text` 1,559 / 2,152 of 2,919 — 73.7%, from 1,603 / 2,169; the reference's answered count unchanged at 2,586 for `text` and up one for `list_item`) and the baseline diff (**done**: 29 lines in 2 documents — `math_gan` rows 218 → 206, `differs` 70 → 47, `contained` 14 → 36, characters 99.978%, order 93.71%, `list_item` 13/10 → 43/40 agreed, `text` 67 → 50; `math_seq2seq` rows 327 → 325, only ours 59 → 57, `list_item` 26/25 → 27/26; every other label and document identical, headings 227 of 234, census 503 → 502). | Landed: +31 `list_item` agreements for −17 `text`, the seventeen being C148's reference fragments mispaged to 3 and 6. The `formula` split is the only accept left, patch kept. |
| C151 | panel | **Landed — the `formula` split, the last measured accept.** C143's patch (`docs/history/patches/c143-display_split.patch`) re-applied to `f369fe5` with one rebase hunk — `hanging_edge` returns a `Hanging` since C149, so its `display_equation` reads `edge.edge` — and the baseline was rewritten from its run (`CORPUS_BASELINE=update`). | the refusals first (**done**: four documents — `math_batchnorm` `differs` 97 → 98 and only ours 69 → 73, `math_gan` 47 → 48 / 77 → 79, `math_layernorm` 76 → 78 / 72 → 77, `math_seq2seq` only ours 57 → 58, each one-sided row a piece of one reference item) and the accepted panel (**done**: `formula` 80 → **101** rows / 73 → **86** agreed of 132 — 65.2%, `math_layernorm` 22/20 → 32/25 and `math_batchnorm` 4/4 → 11/8; `text` 1,559 → 1,567 ours / 2,152 → 2,155 agreed; census 502 → **487**, the reference's unanswered `formula` 59 → 46). | Landed: +13 `formula` agreements and +3 `text` for 12 one-sided rows and 4 differing rows in 4 documents — the cost is the key merging one display's three parts (C143's measurement), not a misreading. The queue of measured builds is now empty. |
| C152 | panel | **Landed — the order score stops reading the comparator's append.** C150's insertion lifted order but cost rows; this changes only the score: a reference block the body tree never reached takes the place its own box names, and every compared sequence, alignment and row stays as it was. | the score (**done**: seven documents' order rose and one fell — `tracemonkey` 85.2% → **98.6%**, `math_layernorm` 85.1 → 99.0, `math_batchnorm` 94.4 → 98.5, `math_gan` 93.7 → 98.8, `math_seq2seq` 94.4 → 97.8, `arxiv_attention` 95.8 → 99.2, `q3_review` 91.6 → 100; `irs_f1040` 96.832% → 96.733%, five crossings, all on form cells the reference's tree never orders) and the baseline diff (**done**: one order line per changed document, no row or label line moved). | Landed as a measure correction with its one cost named: the reference stated no order for those items, so the score now uses the boxes it did state; no reading changed. |
| C154 | WS3 | **Landed — the `.doc` conversion cache.** The last priced item, and the owner's call: a bridged conversion is kept between runs, so a second run of the same legacy document reads the package instead of starting LibreOffice. It lives under the platform cache directory (`$PDFE_CACHE_DIR`, else `~/.cache/pdfextractor/bridge` on Linux, `~/Library/Caches/…` on macOS, `%LOCALAPPDATA%` on Windows; empty turns it off), keyed by SHA-256 of the document's own bytes plus the LibreOffice path, size and mtime, and persists for **30 days unused** or up to **512 MiB**, the oldest-used entries going first. | the cost (**done**: four `.doc` in one run, cold **7,589 ms** → warm **2,951 ms** — 61% off, the remaining 2.95 s being the DOCX parse; a run with no cache is 7,555 ms, so the cold path pays nothing for the feature), the ratchet (**done**: `corpus_report_test` **16 passed**, two runs with the cache in place differing only in the timing line; the harness now gives each run a cache of its own in its scratch, so nothing of the user's is filled and no earlier conversion is measured) and the reading (**done**: the four documents' JSON and Markdown `diff -r` identical cold, warm and cacheless) | Landed with three tests of its own: the reuse and the miss, the age and size pruning, and the directory's resolution. What it puts at rest is a converted copy of the document the user read, in the user's own cache directory, and the owner asked for it. |
| C153 | panel | **Refused — the figure order.** With C152 in place the residual order loss was mapped (2,955 crossings over 16 documents, 40% headings / 21% tables / 12% pictures) and the one cheap candidate built: a picture stands where its own top falls among the group's blocks instead of before every line of it. | the refusal (**done**: `tracemonkey` order 98.565% → 98.415%, rows that differ 144 → 148, `picture` answered and agreed 5 → 4 of 7; `math_layernorm` 99.000% → 98.995%, rows only ours 77 → 78) and the map (**done**: headings 1,183, tables 633, pictures 340, paragraph × paragraph 384 crossings; no document has one artifact left) | Reverted byte-identical. The reference's convention is the one we already had — a figure introduces the text after it — and the picture crossings are pairings, not placement. Item (2) now has no cheap half. |
| C150 | panel | **Measured, and its build refused — the order number's loss is the comparator's own append.** Round 7's second item is C17a's ordering half; before paying C144's lane price (three placeable `code` items for 10–12 one-sided rows) the cycle asked where the order score loses. A temporary `PDFEXTRACTOR_ORDER_DUMP` in `matched_order` printed every discordant pair for the corpus (9,531 over 61 documents), and by index against `blocks()`' walked list **96.3%** of `tracemonkey`'s, 97.9% of `math_layernorm`'s and 100% of `math_gan`'s, `drawing`'s and `calibre_demo`'s crossings have, on the early side, a reference item `blocks()` appended at the end — an item the body tree never reaches (209 of 471 texts in `tracemonkey`), which pairs by identical words and so crosses every page after it. The reference's body runs 1 → 14 in order, so the inversion is the comparator's, not the reference's. | the cause (**done**) and the build (**done**: insert an unreached item at `(page, top, left)` in the walked list, nothing else changed — order rose in **eight** documents and fell in none, `tracemonkey` **85.2% → 98.6%**, `math_layernorm` 85.1 → 99.5, `math_seq2seq` 94.4 → 99.3, `math_batchnorm` 94.4 → 99.7, `arxiv_attention` 95.8 → 99.2 over 1,713 matched blocks) | **Refused**: five documents' held rows fell — `irs_f1040` only-the-reference 23 → 25 with `text` answered 438 → 436; `math_batchnorm` only-ours 69 → 72 with `text` answered 110 → 109; `math_layernorm` `text` answered 354 → 353; `math_seq2seq` only-the-reference 26 → 27, `caption` agreed 3 → 2, placed 12 items → **2**; `tracemonkey` only-the-reference 79 → 82 with `text` answered 275 → 268 — because an item that stood at the end paired there by its words alone. Reverted byte-identical at `753646b` (probe with it), corpus 16 passed. The listing stays priced at three items and unbuilt; the two ways forward are recorded (order the *score's* pairs by box, the owner's; or an insertion the alignment never sees). |

**Why it ran.** Round 5 closed with four things named for a round 6, and this round took the three
that could be measured, leaving the two that need only the owner where they stood.

**`formula` (C143).** The split C142 named as the whole of its residual cost was built and measured:
86 of 132 formula items against 73, and three more `text` ones, for 12 one-sided rows and 4 differing
ones in four documents. It also found what stands on the key's side — the reference holds **one**
item at `math_layernorm` page 2's line, carrying all three parts — so the family is an accept
decision and its cost is the key's merging, not our line builder.

**The block order's prerequisite (C144).** The code listing is worth **three** placeable agreements,
not the 88 the label suggests: 85 of the 88 reference `code` items carry no provenance at all, and the
lane that reads the three costs C132/C133's rows. The ordering half of C17a stays a quality item.

**`list_item`'s remainder (C145–C146).** A bibliography's leaf is a run of entries and the
paragraphing now reads it so — `text` **2176** against the accepted 2169 with **no document worse** —
but the split cannot land alone, because C141's pass on the new structure un-earns its own accept
(`list_item` 116 / 70) unless the two go together, and together they read 184 rows / **136** agreed
for `text` 2152, `math_gan` the one document worse and its characters intact at 100.0%. C149 landed
the pair on the owner's accept, with that cost accounted item for item by C148.

**Where the suite stands at the close.** `list_item` 153 rows / 105 agreed, `text` 1,603 / 2,169 of
2,919 (74.3%), `formula` 80 / 73, `caption` 59 / 30, `table` 90 / 58, `section_header` 235 / 187,
headings **227 of 234**, `tracemonkey` order **85.2% of 183 matched blocks**, census **503**. No cycle
in the round lowered every held number, so nothing landed: the round's work is three measured
builds and the evidence for them.

**What the close's builds became.** The five cycles after the close (C149–C153) took the owner's two
accepts and one measure correction, and refused three builds. `list_item`'s pair landed at **C149**
(184 rows / 136 agreed of 301, `text` 1,559 / 2,152); the `formula` split at **C151** (101 / 86 of
132, `text` 1,567 / 2,155, census **487**); **C152** corrected what the order score reads — seven
documents rose, `tracemonkey` 85.2% → **98.6%**, one form fell five crossings on cells the reference
never ordered (`irs_f1040` 96.832% → 96.733%); and **C153** priced what order is left (2,955
crossings, 40% at headings) and refused the figure-order build. The panel above is that state; the
close just above it is how the round ended.

**What a round 7 needs, in order.** (1) **No measured build waits on a decision any more**: the
`list_item` pair landed at C149 and the `formula` split at C151, and C152 corrected the order score's
reading. What is left on the owner's plate is the `.doc` cache (4), not a trade. (2) **The
column-by-column block order** — C150 found the loss was the comparator's append, C152 corrected the
score's reading (seven documents' order rose), and C153 mapped what is left: **2,955 crossings over
16 documents**, 40% of them at headings and 21% at tables — the readings' own order, not a comparator
artifact — and the one figure-placement build measured (a picture at its own top) was refused,
`tracemonkey` 98.565% → 98.415%. Nothing in this item is cheap to take any more. (3) **`irs_f1040`'s 34 form labels**, which C123
priced at −0.5 agreement and −1.7 order to close. (4) **The `.doc` conversion cache** — landed at
C154, **7.59 → 2.95 s** over four documents, byte-identical output. Each cycle still either lowers a held number or is refused and reverted byte-identical, as
C143, C145 and C146 were.

**Disposition.** (1) Done — both accepts landed (C149, C151), and no traded build waits on a decision.
(2) Closed at C153: the comparator's artifact is gone (C152), and the residual is the readings' own
order — 2,955 crossings over 16 documents — with the one cheap candidate measured and refused.
(3) Closed without a build: C123 showed the 34 form items are **answered 34 of 34** (22 inside our
paragraphs, 12 inside one of our tables) and only the label differs, and C118 measured what adopting
the reference's marker heuristic costs that document — agreement 99.9 → **99.4%**, order 96.832 →
**95.109%**, placed items 359 → **346**. It is a naming difference this repository does not pay a
document for, and it is recorded rather than measured a third time. (4) **Landed at C154** on the owner's
word: the `.doc` conversion cache, keyed by the document's bytes and the LibreOffice that read them,
under the platform cache directory, 30 days unused or 512 MiB and the oldest goes. Four `.doc` in one
run fall **7.59 → 2.95 s** and the output is byte-identical. Nothing here waits on a cycle now.

**The cache reviewed (C159).** The owner asked for fresh eyes on C154 before a push. A cached
package is now checked against the run's `--max-bridge-output` before it is served — the cache
answered first, so a flag lowered after the entry was written could not refuse the reading; the
cache directory is made `0700` and each entry `0600`, because what is kept is a copy of a document
the user opened, where it was `0644` under a `0755` tree; and `store_entry`'s unused return value is
gone. The key, the atomic rename, the pruning and the seams the tests need are unchanged: the
input's bytes and the LibreOffice that read them are what make an edited document a different entry
and the same document in two folders one entry. A path-and-mtime key would save one read of each
legacy document (milliseconds against a 2.5 s start-up) and would serve a stale entry after a copy
that keeps its mtime, so it is not taken.

**Round 8's first cycle (C160) — the census tail taken apart.** The **487** are half bookkeeping:
**238** items carry no letter at all — **189** of them in documents with no geometry
(`FloatingPictures` 64, `drawing` 37, `README` 27, `testPictures` 26) and **49** on pages (**46**
empty formula placeholders and **3** table placeholders). Of the **249** that carry words, **10**
are a contiguous run of one block of ours left unpaired, **108** have all their words somewhere in
our reading but never as one block, and **131** are words we do not hold at all — **57** in flow
documents, **24** inside one of our pictures (14 of them `arxiv_attention`'s diagram labels), **25**
inside a text block of ours, **17** beside one and **8** on a page with nothing of ours there. One
build is priced: place a letterless item when a block of ours already answers its box, even though
that block is paired, which reads nothing new and takes the census **487 → 438** while lowering
`theirs_only` on six documents. Refused: joining several of our blocks onto one reference item
(**15 of 97** join exactly in our order and **1** has adjacent blocks), and relaxing the fold to
take the ten (`comparable` excludes tables and pictures, and `run_of_words` asks a strict subset).

**The eight headings (C161).** Five of C155's eight are already held by the anchor rule — the two
`tracemonkey` numbers, `math_layernorm`'s `6.4` and `math_batchnorm`'s `3.1` are the reference's own
spellings, and its `Batch Normalization: Accelerating…` is our `title`. The other three are
`drawing`'s, and they are one cause: its newspaper columns are tables in the DOCX, so
`Ведомости и МАЗАЙ`, `Вкратце` and the `Moody's` headline are a cell's text rather than items, and
the heading style on those paragraphs (`w:pStyle` = `heading 1`) is lost with it. One narrow build is
priced: a one-row, one-or-two-column table whose cells hold styled paragraphs is a layout table, and
its paragraphs are read as items — which takes those two headings (`drawing` **15 → 17 of 18**, the
corpus **227 → 229 of 234**) and unwraps at most six tables in four documents (`table` 90 → 84), with
the ratchet deciding. Refused: a short body-size line above a table or picture as a heading (**36**
such lines, and the reference calls none of them a heading), and reordering a heading in the match
(`arxiv_attention`'s two lines are in the page's own order and the reference reversed them).

**The `TJ` span cut, remeasured (C162).** The 1.5 em cut was built again on today's tree — a `TJ`
offset past `LANE_GAP_EM` ends the run, at the same 1.5 em the layout cuts a row — and the ratchet
refused it: **7 documents worse** (`arxiv_attention` rows only ours 67 → 72, `math_batchnorm`
73 → 83, `math_gan` 79 → 84, `math_seq2seq` order 97.821% → 97.666% and placed items 12 → 10,
`rtl_arabic` 2 → 6, `rtl_hebrew` 2 → 7, `tracemonkey` agreed text 238 → 229), headings **227 of
234** unchanged and the census **487 → 491**. A wide kern is the page's own spacing, not a lane
jump; reverted byte-identical. Round 7's heading item is closed for good: not a heading rule
(C156), not a lane jump (C157), not a `TJ` cut (C162).

**The census tail classified (C163).** Seven classes, of which **two can be reached**: **49**
letterless placeholders on a page (46 formula, 3 table) that lie inside a block of ours whose row is
already paired, and **27** items whose whole text is a block of ours, which the fold's strict-subset
rule will not take. The other **411** are **189** letterless items in documents with no geometry,
**123** items whose words we hold but split across blocks, and **99** words we do not hold (14 of
them diagram labels inside a picture of ours). The two builds together take the census
**487 → 411** with no new reading and no held number falling; anything lower needs the text in a
figure or the column model. C160's census also read our tables by `text` and missed their
`data.table_cells`, so its 10-item run class is **27** and its 57 flow-absent class is **26**.


## Round 4 — closed (C111–C127)

**Workstream A — the ratchet.** C112 holds the page's furniture (`furniture_ours` /
`furniture_theirs`, 95 against 104); C121 holds every label's answered and agreed counts (206
pairs over 61 documents); C120 makes the three `texts` counts and the four page-like holds share
one walk, with the counters' own reading tested. The three frozen gaps are now each stated with
its scope: `irs_f1040`'s `list_item` is a **naming** difference (C123 — all 34 are ours, 22 as
paragraphs and 12 in a table); `tracemonkey`'s captions are **refused** (C124, C125 — five sit
inside one PDF span and interleave with the column's lines, so they need the column model, and
the marker-number rule would trade eleven agreements for one caption); `irs_f1040`'s
`page_footer` is **refused by the ratchet** (C127 — a bottom band catches the five and loses five
of the reference's `text` items; it needs the footer to return on the next page).

**Workstream B — A3's denominator.** C113 measured it: 27 corridor pages hold **89 splices**
against 284 crossing items of ours. A3 stays refused: the restated admission test — lower the 89
without raising rows, differs or only-ours on any document — has no design that passes it, and
C106's reason (the loss is inside items a reorder may not split) still holds.

**Workstream C — the costs.** C114 censused the gate; C122 optimised the debug binary the
end-to-end tests spawn, and C126 attributed that at **49.1 s** on one tree (674.58 → 611.93 s
wall, 665.9 → 604.5 s summed); C115 skips the half turn on a page flush on its left (`scanned.pdf`
**57.8 → 37.8 s**, `invoice_scan` 20.7 → 11.8 s, 166 outputs byte-identical); C116 accepts the
legacy bridge at 76.3% of the corpus with both candidates priced. `documentation_test`'s apparent
growth was a cold target directory, not its nested listings (C126).

**Where the suite stands.** 1,515 tests (1 ignored), 105 targets. The gate is **red** on this tree
(C165): the full run of 2026-12-08 was **1,409 s** with **1,509 passed, 4 failed, 1 ignored**, and
three of those are real. `our_output_agrees_with_real_docling_conversions` carries `FORMULA_COUNTS`
from before C151's display split (2/22/4/10 held against 5/32/11/11 read).
`a_bridge_budget_refusal_fails_the_legacy_document` and
`a_legacy_doc_reads_its_headings_and_table_without_libreoffice` pass with an empty cache and fail
with a warm one: a cache hit returns before the bridge runs, so `--bridge-timeout 0` never refuses,
and the tests share the user's own cache directory. The fourth, `docling_core_accepts_our_documents`,
fails only when `DOCLING_PY` is unset, which the script's `--full` sets.

**What a round 5 needs, in order.** (1) The column model C17a — the only route to
`tracemonkey`'s five captions and its 84.1% block order, and the largest single item the plan has
ever deferred. (2) The document-level footer pass: label a bottom-band line when it returns on
the next page, which is the evidence a page analyser cannot hold. (3) The `.doc` cross-process
conversion cache — the whole 13.12 s after the first run, and a decision only the owner can make,
because it puts extracted text at rest.

## Blocked — needs a decision only the owner can make

- **Pushing the branch.** **Taken at C228 and C233:** the owner asked on 2026-12-10, and
  `origin/main` now stands at `e3aaad4`. Nothing here pushes on its own.
- **The deliberate accept.** `CORPUS_BASELINE=update` is the owner's, one per cycle at most, each
  argued by the diff of `test-data/golden/compare-baseline.json`: C149 took `list_item`'s pair, C151
  the `formula` split, C152 a measure-only correction to the order score. No measured build now waits
  on a decision; the `.doc` cache does, and is the last thing in this plan that does.
- **Code signing** of the installers: needs signing identities that are not in this repository.
- **The `.doc` metafiles.** Three EMF/WMF pictures and four drawn objects carry no image, and no
  renderer for either format is in the build or in CI. Adding one is a dependency decision, not a
  test to write (C230–C236).
- **macOS testing**: no Mac here; the release workflow's macOS job is the only check.
- **Releasing** (tag, push, publish): the owner pushes after review.

## Deferred — recorded, not in this plan

Carried whole from [docs/history/plan-2026-12-07-round3.md](docs/history/plan-2026-12-07-round3.md)
and, for the measurements behind each item, from
[docs/history/plan-2026-12-06.md](docs/history/plan-2026-12-06.md):

- **Model-based layout.** The refusals of C86/C87 and the caption boundary of C17b are Docling's
  layout model reading the page. This round measures A3's denominator (B1) but builds no model:
  the learned half — a model that labels a bibliography's hanging indent a list item — is not in
  this plan, and C87's numbers say what it would be worth. C141 reads a **reference list** by
  rule rather than by model (a run of entries at one edge), which is the one part of that label
  the page states; the rest waits on the model.
- **OCR**: the remaining non-English and fax coverage beyond the German scan and the fax fixture.
  *(Done by round 12: C237's census, C239's refusal and C240's fax page. Nothing here is open.)*
- **Fonts**: no field in either JSON (C110), and no plan to add one — a font row has no second
  reading to compare against.
- **Formats**: `.doc` pictures — taken up by round 11 (C230–) —, a run's face (no field in the
  model), DOCX page geometry (decided 2026-12-04: not published), and a rotation angle on boxes
  (no field in Docling's `Provenance`).
- **GPU (Phase 9), a custom OCR engine, a service mode.**

## Round 7 — opened (C155–)

**What the round inherits.** The panel as C154 left it: `text` 1,567 / 2,155 of 2,919 (73.8%),
`list_item` 184 / 136 of 301, `formula` 101 / 86 of 132, `table` 90 / 58, `caption` 59 / 30,
`section_header` 235 / 186 of 220, headings **227 of 234**, `tracemonkey` order 98.6% of 183,
census **487**, and the `.doc` bridge cached. Every traded build has landed and the only rows left
are those the round before this one priced and refused: the form's labels (notation, 34 items), the
five captions (the column model) and the order residual (the readings' own order, 2,955 crossings).

**C155 — where the 34 unagreed headings are (measured first, so the round has a target).**
Every reference heading not matched by one of ours, over the eleven documents that hold one:

| class | items | where |
| --- | ---: | --- |
| the paper's title, which the reference labels `section_header` and we label `title` | 6 | arxiv, basicapi, gan, layernorm, seq2seq, tracemonkey |
| **our heading that swallowed the line under it** | **12** | tracemonkey 8, batchnorm 3, arxiv 1 |
| a heading our reading does not have at all | 8 | drawing 3, batchnorm 2, tracemonkey 2, layernorm 1 (README's is an empty string) |
| a heading whose words are not the reference's | 8 | irs_f1040 3, drawing 1, batchnorm … |

The twelve read like `3.1 Traces Type specialization.`, `4.1 Nesting Algorithm the call, and side
exit if the prope…`, `5.1 Optimizations Tag JS Type Description…` — the heading is right and its
block carries the paragraph after it, which also makes the real paragraph a spurious heading
elsewhere (`acknowledgments` reads as a body sentence in our reading).

**Round 7 — closed (C155–C158).** Its first item, the twelve swallowed headings, was measured three
ways and closed: not a heading rule (C156, baseline byte-identical) and not a lane jump (C157, three
cuts refused). Its second, the eight "absent" headings, turned out to be six spellings where our text
is the better one, the title's label, and one word (`вкратце`) genuinely absent from `drawing`'s
reading (C158). Its third is carried below. No code change landed in the round.

**What round 7 takes, in order.** (1) **The heading that swallows what follows** — 12 of the 34, **closed by measurement, not by a
build.** Not a heading rule (C156: the baseline did not move by a byte) and not a lane jump (C157:
three cuts — `TJ` at 1.5 em, `TJ` at 8 em, `Td` at 8 em — each refused on the maths documents'
rows or on `irs_f1040`'s headings, with `tracemonkey` unmoved by the third). The heading and the
neighbouring column's line arrive in one shown string, so the gap is inside the string and no rule
the reader can justify will cut it. What remains of this class is the same splice that holds C125's
five captions, and it is not reachable from the reading side.
(2) **The eight headings our reading does not have**, read one at a time: `drawing`'s three are
Russian headings its DOCX sets in a table-like area, and README's is empty. (3) **The census tail**
(487 items no row answers) and **the order residual** (2,955 crossings, 40% headings) as carried
prices. The titles' naming (6 items) is not a build: the reference's label for a paper's title is its
own convention and ours is recorded.

**The layout-table rule refused (C164).** Built as C161 priced it — one row, one or two cells, a
styled paragraph inside — it fires on nothing until a picture may stand as an item and a nested
layout table is read with its parent, which is the shape `drawing.docx` actually has. It then
refuses: `drawing` loses two `section_header` answers (12 → 10 of 19), one `table` answer (7 → 6),
and the census rises 487 → 490. The cell was already holding those headings as one item through the
anchor rule; splitting it broke that. C161's price is corrected: the drawing's three headings are
held, not lost, and layout tables are not a reading gain.

**The placeholder placement refused (C165).** Placing a letterless item whose box one of our blocks
covers takes the census 487 → 438 exactly as C160 priced, but the placed rows are held as a rate:
`math_seq2seq` goes from 10 placed rows for 12 items to 26 for 28 and `arxiv_attention` from 1
picture for 1 box to 4 for 5, which is a form read dot by dot. C160's "no accept needed" was wrong.
A placeholder inside an equation is a fold onto that block's row, not a row of its own; that fold is
not the one `comparable` makes today.

## Round 8 — closed (C164–C168)

**Round 8 — closed (C164–C168).** The round inherited the census's two priced builds and the order
residual. Its first two cycles measured the builds and refused both: the layout-table rule (C164)
loses two of `drawing`'s headings because the table cell was already holding them as one item, and
the placeholder placement (C165) takes the census 487 → 438 but reads a form dot by dot on
`math_seq2seq` and `arxiv_attention`. Its third opened the residual properly (C166): **2,955
crossings over 1,726 matched blocks**, 1,188 on a heading, 1,627 in flow documents, 327 on the page's
furniture — and the furniture cut was refused, because their footers were mostly *in* order. Its
fourth landed the one build the round kept (C167): a note is read where its mark stands, and
`calibre_demo`'s order rose **87.6% → 89.0%** with every other number unchanged. Its fifth closed the
round's remaining candidates by measurement (C168): the residual is **2,895**, and what is left is
conventions (the form's cells, the page's furniture), columns (`tracemonkey`'s 112) and the two style
catalogues (1,019 of the 1,179 heading crossings). **One build landed; four were refused; the panel
is unchanged but for `calibre_demo`'s order.**

**What a round 9 needs, in order.** (1) **The gate** — its three real failures stand and no release
may pass them; they are small (a held count that must be derived rather than copied, and a cache
test that must not see the user's cache), and the branch is 213 commits unpushed. (2) **The
table-versus-list reading** in `calibre_demo` (449 crossings, 279 of them our table where the
reference has paragraphs or list items): the largest remaining class a build could fairly take, and
it needs a row-level census before a rule. (3) **The column model** — `tracemonkey`'s five captions,
its 112 column crossings and the 14 figure labels in `arxiv_attention` are one shape, and it is the
last large reading gap the plan has.

## Round 8 — opened on the order residual (C166)

**What the round inherits.** The panel as C165 left it: census **487**, headings **227 of 234**,
`tracemonkey` order 98.6% of 183, and the two cheap census builds refused (C164's layout tables,
C165's placeholders). Every traded build of round 7 landed or was refused, so the one open reading
number is the order residual: **2,955 crossings over 1,726 matched blocks**, re-measured on today's
tree.

**What C166 found in it.** **1,188 crossings involve a heading** (40.2%), but 1,019 of those are
`drawing` and `FloatingPictures`, two style catalogues whose order is a list; **1,627 are in flow
documents**; **327 are the page's furniture**. The real documents' heading crossings (`math_seq2seq`
72, `irs_f1040` 65) sit on grid items. The furniture candidate — leave `page_header`/`page_footer`
out of the order pairs — was measured and refused: `math_seq2seq` rose 97.8 → 99.1% but five
documents fell, because their footers were mostly in order.

**What the round needs next.** One candidate that changes the reading's own order, measured against
the ratchet: the form's checkbox grid in `irs_f1040` (53 crossings) or `calibre_demo`'s 509 are the
two named. Anything that only moves the score's denominator is closed: C166 measured that shape and
it loses.

**The note's place (C167).** `calibre_demo`'s 509 crossings are led by the notes: 174 pairs had a
footnote on both sides, because both readings put every note at the end of the document. Reading
each note where its `w:footnoteReference` stands takes that document's order **87.6% → 89.0%** with
every other number on every document unchanged and the ratchet green (16 passed). The same shape
reads `irs_f1040`'s checkbox grid as the next candidate.

**The order round closes (C168).** After C167 the residual is **2,895** crossings, and the three
biggest remaining clusters are not order bugs: the form's checkbox cells (54 `irs_f1040` crossings
where both readings' boxes agree and only the reference's tree differs), `tracemonkey`'s 112 (the
page's two columns, where boxes interleave and the tree is right), and the two style catalogues
(1,019 of the 1,179 heading crossings). What is left that a build could fairly take is
`calibre_demo`'s 174 `table × paragraph` and 105 `table × list_item`: our table where the reference
has paragraphs, which is a table-versus-list reading question and not a reordering. Round 8's order
work therefore stops here; the next reading work is either that boundary or the column model.

**The census pair re-measured and refused (C170).** C163's two builds were both refuted on the tree:
the 27-item equality fold takes the census 487 → 458 but raises rows only ours on `arxiv_attention`
(67 → 68) and `irs_f1040` (20 → 22) and drops `math_seq2seq`'s `text` recall by one, because an item
the fold takes is an item the joining by position no longer pairs; the 49-item placement takes the
census 487 → 438 and fails the placed rate exactly as C165 measured (`math_seq2seq` 10 rows for 12
items → 26 for 28). Neither was committed. The census stays **487**: the comparator is closed as a
route to it, and only reading moves it.

**C161's rule re-measured (C171).** Built again on the tree C167 left, it reproduces C164 to the
number: `drawing` rows only the reference 48 → 51, order 93.856 → 93.802%, `section_header` answered
12 → 10 of 19, `table` 7 → 6, census 487 → 490, and the heading panel unmoved at 15 of 18. The rule
does not gain headings; it loses the anchor that holds them. Refused and reverted byte-identical.

**C165's fold built and refused (C173).** Dropping `comparable` from `contained_in`'s letterless arm
and letting a table hold one reaches 11 of the 49: the census falls 487 → 476 and no row is placed,
but `math_gan` (48 → 50), `math_layernorm` (78 → 79) and `math_seq2seq` (80 → 84) count more rows
that differ, because a placeholder is not a run of the equation's words and a row that was only the
reference's becomes a disagreement. Refused and reverted byte-identical. The remaining 38 are refused
by the fold's own guard — the holder's row must already hold words of the reference — and the shape
that would take them is a comparison rule that lets a placeholder agree with the block covering it,
not a fold.

**The equal-text class closed (C174).** `same_words` in `contained_in`, with no `comparable` on the
fold — so an item equal to one of our **formula** blocks folds, not only a text block — takes 35 items
(C170's guarded build took 27) and the census falls 487 → 452. It is refused on four documents,
one more than C170 had: `arxiv_attention` (rows only ours 67 → 70, 21 of them a piece of one reference
item), `basicapi` (differs 1 → 2, the new one), `irs_f1040` (20 → 22) and `math_seq2seq` (recall
246 → 245, placed 10 for 12 → 11 for 13). Reverted byte-identical, and re-measured the same in C189. Both of
C163's reachable classes are now measured twice and refused; the census's remainder is a reading
question, not a folding one.

**The place on the covering row refused (C175).** Taking a letterless item onto the row of the block
that covers its box leaves the census at 487 (a placed row answers either way), collects 424 placed
items onto 486 across 20 fewer rows, and costs recall because `label_scores` skips `Placed` rows:
`irs_f1040` `list_item` 34 → 24 and `text` 438 → 389, `tracemonkey` `list_item` 35 → 33,
`arxiv_attention` pictures 6 → 5. The covering row was already answering better than the row it
replaced. Reverted byte-identical. All three ways to take the 49 by moving items between rows are now
measured and refused; the remaining shape is a comparison rule that lets a placeholder agree with the
block covering it, on the rows as they stand.

**Taking the item off its row refused (C176).** Splitting a letterless item out of its row into a
`Placed` row of its own leaves the census at 487 and costs heavily: placed items 424 → 309, and
`irs_f1040` `text` answered 438 → 204, agreed 315 → 102, because the split also pulls items out of
the placed rows `collapse_lines` groups a form's line into. `math_gan` rows only ours 79 → 80 with
`text` 70 → 69 and `arxiv_attention` form items 1 → 0. Reverted byte-identical. This was not C165's
438 — C165's record stands for that shape — and it shows a placed row is a group that must not be
taken apart.

**The gate is green (C177).** The three failures are fixed, not skipped: the docling test's formula
counts now derive from `compare-baseline.json` instead of a copied `FORMULA_COUNTS` (the copy said
4/2/22/10 where the baseline holds 11/5/32/11), and both legacy `.doc` tests run with a private, empty
`PDFE_CACHE_DIR` so no earlier conversion can answer for them — the refusal test also asserts the
refused run left the cache empty. A cold cache then showed two stale goldens: C167's note placement
moves a `calibre_demo` footnote to its mark, and the four goldens were regenerated for it. The full
gate with a cold cache is **rc=0 in 458 s: 105 targets, 1,514 passed, 0 failed, 1 ignored**.

**Notes paired by id (C178).** C167 paired a mark with a note by counting items; a note of two
paragraphs, the separator notes, or two marks in one paragraph each moved every later note. Marks now
carry the note's `w:id`, a note element's items are its span, and a mark answers the note of its own
id — the three cases are pinned by `a_mark_answers_the_note_with_its_own_id`, and `calibre_demo`'s
footnote and endnote (both marked in one paragraph) are both read at that paragraph now. The
`usize::MAX` sentinel went with the change. Docx suite 70, corpus 16 passed with no held number
moved; the cold gate failed only the documented suite count, now 1,516.

**Round 9 opened (C179).** The round was going to be the table-versus-list boundary in
`calibre_demo`; the census says that boundary does not exist there — the document has 117 rows (279
is `arxiv_attention`'s), its 6 tables are 6 table-to-table rows, its 19 list items are 19 list-to-list
rows, and no row holds a table against a paragraph or a list item. The crossings it does have are 13
unanswered `text` items (Docling splitting one of our sentences at its super- and subscripts), 4
pictures, and 2 notes. The first rule measured is the notes: `pair_notes` pairs a footnote by its
words wherever the two readings put it, so `calibre_demo` reads 115 rows, 86 same, 2 of 2 footnotes
recalled, order unchanged, and no held number falls. Round 9's next size, the super/subscript
fragments, is a comparison rule about pieces of words, not a table question.

**A note named twice (C180).** The id pairing C178 landed settles the out-of-order and reused cases;
what was left open is two marks naming one id, which Word allows. The note is read once, after the
first paragraph that names it, and the pairing skips an emptied span explicitly.
`a_note_referenced_twice_is_read_once_at_its_first_mark` pins it; the docx suite is 71 and the
documented count 1,518.

**The table boundary refused (C181).** C168's 174/105 crossings do not reproduce: on this tree
`calibre_demo` has no row with a table opposite a paragraph or list item, and at cell level only 4
`text` and 12 `list_item`s of the reference lie in our cells. The real case is `irs_f1040` (8 tables
against 0). Reading a form's two-column rows with dot leaders as their runs — the rule built and
measured — raises `irs_f1040`'s rows that differ 78 → 85 and takes its placed items from 359 to 124,
because the leaders are what the placed rows are grouped from. Reverted byte-identical. A rule here
must keep the leaders' places, or place what it converts.

**The checkbox grid refused twice (C182).** `irs_f1040` reads 66 checkboxes and the reference 51,
47 of them agreed; the 98 order crossings are placement and pairing, not noise. Merging a caption back
into its line loses the reference's own label (agreement 47 → 13); inserting the box before the block
it stands on lowers the order (96.733% → 95.925%) and agreement (47 → 43). Both reverted
byte-identical. The landing rule — the box before the first block that starts below it — is the best
of the three, so this boundary is closed as a placement question.

**The grid read row by row refused (C184).** Unrolling a grid into one text item per row — a row
being the line the reference reads — is refused harder than C181's version: seven documents worse,
`irs_f1040`'s placed items 359 → 19 and its differs 78 → 87, `arxiv_attention` table recall 3 → 0 and
rows only ours 67 → 86. The crossings are inside the eight contained rows, and the placed drawing
needs a grid to cover its leaders, so this residual is closed as a reading question the placement
rules forbid.

**A cell keeps its lines (C188, kept).** `calibre_demo`'s 6 tables match the reference's 6 cell for cell;
the one defect is a 2x2 cell whose two paragraphs we joined with a space. The cell now joins its
paragraphs with a newline: corpus 16 passed, every held number unchanged, one yaml golden moved.

**Where the work stands after C198.** The suite is green at **105 targets, 1,517 passed, 0 failed, 1
ignored** (C196), the corpus ratchet is **16 passed**, the census is **485** and the headings **227 of
234**. Two numbers in older entries are stale: the census was 487 and is 485 (it moved before C197),
and the suite count is 1,518 only because `preview_cost` is ignored.

**What is closed, and why.** The census's two "reachable" classes are refused three times each — the
place (C170, C175, C176, C197) and the fold (C170, C173, C198) — and no arrangement of the guards makes
the fold's 11 items free: the price is the equations, whose text the two producers write differently.
`irs_f1040`'s checkbox grid and its table boundary are refused at the layout, pipeline and comparison
stages (C181, C182, C184); the leaders are what the placed rows are grouped from, so nothing that
changes their rows can win. Round 9's `calibre_demo` boundary does not exist: its 6 tables are 6
table-to-table rows.

**The two lines that move a number, and their price.**
- *Captions*: `tracemonkey` has 12 captions in the reference and we label 7. Finding the caption at its
  `Figure N` prefix inside a joined block is ~80 lines and one cycle; the ceiling is 5 rows, `same`
  40 → 45, caption recall 7/12 → 12/12. Risk: splitting a block loses its placed cover (C182).
- *Column order*: the two-column papers already read at 98.5–99.2%, and the corpus's inversions are 51
  of 1,726 pairs. A column build's ceiling is **4 to 9 pairs**, all on papers that are nearly right; the
  documents that lose the most order have no columns at all. C193 measured one gutter rule and found it
  inert, so the next attempt must start from a page where a boundary is actually misread.

**Do next.** One cycle on the captions, measured against the ratchet like every other. Do not build a
column rule without a page and a pair that say where the reading goes wrong.

**What is blocked on the owner:** nothing left in the code. Pushes are local-only by agreement; the
last one is `c6b571a` (15 commits, skipped CI with an empty `[skip ci]` commit). The Windows desktop leg
(Tauri, vcpkg) and code signing still need a Windows host.

**The caption line closed at its price (C199).** Cutting a numbered caption out of the column line it
was spliced into prints 11 of `tracemonkey`'s 12 captions and answers 4 items (census 485 → 481), but
costs `tracemonkey` differs 144 → 149, only ours 97 → 101, recall 238 → 235 and order 98.565% → 98.527%,
and `math_batchnorm` 73 → 74 with recall 106 → 105. The cut alone is inert: the paragraphing takes the
run back unless it is marked `cut`. So the caption cannot be cut out of the line without cutting the
line, and both round 10's caption plan and the column model's caption half are closed.

**What is left.** No comparison or layout rule has moved a held number upward since round 8. The
remaining order residual (51 inverted pairs of 1,726) sits on documents that already read at 98.5–99.2%,
and every rule tried at the boundaries since has cost more rows than it bought. The next honest step is
a page and a pair that say where the reading goes wrong, not another rule at a boundary already measured
three times; until one is found, the work that moves numbers is reading, not comparing.

**The named target (C200).** `tracemonkey` page 8: our reading puts `6. Implementation` (right column,
317 pt down) before `5.2 Register Allocation` (left column, 601 pt down), and page 10 does the same with
`7. Evaluation` before `6.6 Correctness`. Both pages are read row by row across the gutter. That is the
page and the pair the plan asked for, and it is worth 3 of that document's 183 order pairs.
`arxiv_attention`'s single inversion is the reference's own mistake (a figure's label listed after its
caption) and must not be chased.

**The next cycle, if any.** Take the gutter split at the XY-cut stage on those pages — a full-width
block closes a band instead of deleting the gutter — and require the left column to be read before the
right only where both sides cover the page. The guards to hold: `math_seq2seq` (99 inversions today are
mostly duplicate-text matching, but its rows must not move), `irs_f1040` (placed 359), and the census at
485. Ceiling: 3 pairs on `tracemonkey`, 1 on `arxiv_attention` (the reference's), and the rest of the
corpus's 51.

**The band-closing candidate closed too (C201).** Cutting the page under the block that reaches across
its would-be gutter — the rule C200 named — is refused: eight documents read worse, `arxiv_attention`
differs 87 → 114 and only ours 67 → 153 with caption recall 5 → 2, `irs_f1040` differs 78 → 90 and
recall 315 → 279, and the census falls 485 → 396 while the rows get worse. The widest band is not a
gutter: a gutter is a band with both sides running the page, and dropping that guard is what costs the
eight. `tracemonkey`'s three pairs are cheaper than those eight documents.

**Standing decision.** Every boundary rule measured since round 8 has cost more rows than it bought, and
the guard that protects the corpus is the one each candidate removed. No further rule at these
boundaries will be built without a measurement that shows the guard itself is wrong on a named page —
that is, a page where `both_cover_the_height` refuses a split that the page's own columns call for.
Until such a page is shown, the honest state is: the reading is as good as these rules make it, and the
remaining numbers are the reference's conventions and our producers' choices, not a missed boundary.

**The guard tested and kept (C202).** Instrumenting `both_cover_the_height` over the seven two-column
documents gives 18 refusals, and every one has a side covering 0.21 of the page or less: caption lanes,
margin stamps, one figure label, a 23 pt fragment. There is no page where the guard is wrong, so the
column boundary is closed with evidence and no further gutter or band rule will be built.

**The next round's target is a label, not a boundary.** `list_item`: 301 in the reference, 276 met,
**136 agreed (45.2%)** — 140 items met and labelled `paragraph`. `caption` (30 of 56) and `formula` (86
of 132) are the next two. The first build: a paragraph the reference calls `list_item` and that begins
at a list gutter or with a marker our own reading dropped. Measure against the ratchet as always; the
held number to protect is `list_item` agreement, which may rise but must not fall.

**The list-item target refused at its biggest family (C203).** The 221 met-but-mislabelled list items
are mostly the bibliography: our block carries the marker (`[5]Kyunghyun Cho…`) and the reference's item
does not, and none of the reference's 301 items begins with a bracketed number. Taking `[5]` as a marker
answers 2 items and costs 30 rows (`arxiv_attention` 67 → 72 only ours, `math_gan` 48 → 64 differs,
`tracemonkey` 144 → 146). The marker is part of the words in one reading and not in the other, so this
is a convention, not a reading fault.

**What the label table actually says.** `list_item` recall 45.2% is not 140 missed readings: 62 of the
301 are already labelled right, 221 are met inside our blocks, and most of those differ by the
convention above. `caption` (30 of 56) and `formula` (86 of 132) are reading gaps of a similar size.
No further label rule will be built that moves a marker out of the text; the next reading work, if any,
is a family the panel names by document, not by label.

**The letterless class closed from a third direction (C206).** Answering a letterless item with the
block of ours that covers its box, with no row changing class, fires — and the census does not move
(still 485) because those items were already answered by their `Placed` rows. The rule takes the answer
away instead of adding one: `irs_f1040` placed items 359 → 351, `math_seq2seq` 12 → 0, `tracemonkey`
52 → 0. Three builds (C170, C197, C206) now agree: a letterless item is either placed or unanswerable,
and there is no covering-block rule left to make. No further comparison rule will be built on it.

## Closed question: moving reference items between rows

**Closed, all five shapes refused.** Four shapes that *move* an item between rows were measured and
refused, and the fifth — an item answered where it stands, by the block that covers its box — was built
(C214), measured, and **reverted (C217)**: the panel's arithmetic forbids it. A row that says only the
reference has an item must hold at least one item no row answers (`missing items >= rows only the
reference has`, asserted per document in `corpus_report_test`), so keeping the row's class and answering
its items cannot both be true. The numbers below are the ones that refused each shape.

**Shapes 1–2: the letterless item placed, and placed on the covering block's row (C170, C175, C176).**
C170 took the 49 letterless items whose box a block of ours covers and gave each a `Placed` row: census
487 → 438 exactly as priced, and the ratchet refused on `math_seq2seq` (10 placed rows for 12 items →
26 for 28, its drawings 2 pictures for 12 boxes → 6 for 28) and `arxiv_attention` (1 picture for 1 box →
4 for 5). C175 moved the place onto the covering block's row instead: the census did not move at all
(487), 424 placed items collected onto 486 across 20 fewer rows, and recall fell because `label_scores`
skips placed rows — `irs_f1040` `list_item` 34 → 24 and `text` 438 → 389, `tracemonkey` `list_item` **35 → 33**,
`arxiv_attention` pictures 6 → 5. C176 took the item off its row entirely and refused for the same
reason.

**Shape 3: the equal-text fold (C173, C198).** Dropping `comparable` from `contained_in`'s letterless
arm and letting a table hold one folds 11 of the 49: census **487 → 476** (C173), and **485 → 474** on
today's tree (C198), and the ratchet
refuses on three mathematics documents — `math_gan` differs 48 → 50, `math_layernorm` 78 → 79,
`math_seq2seq` 80 → 84. Re-measured in C198 with the same guard kept and the same numbers: the cost is
the equations' letters, which the two producers never write the same way.

**Shape 4: the equal text taken without the formula guard (C174).** The same fold on the equality arm
alone: 27 items become 35, census 487 → 452, and a fourth document is refused — `arxiv_attention` rows
only ours 67 → 70 with 21 of them a piece of one item, `basicapi` differs 1 → 2, `irs_f1040` 20 → 22,
`math_seq2seq` recall 246 → 245 and placed 10 for 12 → 11 for 13. C189 re-ran it on today's tree: same
four places, same 452.

**And the covering-block answer (C197, C206) — the placeholder half of the shape below.** C197 searched
blocks whose row held nothing of the reference's and found none (best share of the smaller box 0.000
over 2,510 pairs). C206 searched every block and fired: the census stayed at **485** — those items were
already answered by their `Placed` rows — while `irs_f1040`'s placed items fell 359 → 351,
`math_seq2seq` 12 → 0 and `tracemonkey` 52 → 0.

**The one shape left, and it is refused (C214 → C217).** A comparison rule in which a **placeholder or
equal-text item is answered by the block that covers its box, where the item stands**, with *both rows
keeping their class*. It was built twice and it moves the number: census **485 → 464** (−21), `formula`
answered 86 → 107 of 132 with agreed unchanged at 86, placed unchanged at 85 rows for 424 items, and every
other held number unchanged.

**It cannot keep the class.** With the row left `TheirsOnly`, the panel's own check fails on the first
document it reaches: *"arxiv_attention: 26 row(s) only the reference has, but only 0 missing item(s)
counted"*. The check is `missing items >= rows only the reference has`, taken per document, and it is
right: a row is in the missing tally precisely because one of its items answers nothing. Answering those
items while the row keeps its class would leave every count below reading two different things about the
same row. Changing the row to `Contained` — what C214 did — answers the item and breaks the promise the
shape was asked for. **Both cannot hold, so the rule is reverted (C217)**: census back to **485**,
`formula` answered 86, finer cuts 341, placed 85/424, UI library 142 passed, ratchet 16 passed.

**What would be needed to take the 21.** Either the panel drops the invariant (and then a `TheirsOnly`
row may hold answered items, which it does not today), or the item moves onto our block's row — measured
at C216 as costing `text` precision 90.0% → 88.5%. Neither is in this plan.

**The column model priced on its two candidate documents (C207).** `drawing` is a `.docx` with one page
and no columns — the column model changes nothing there, and its 9.7 inverted pairs are Word's body
order. `tracemonkey` is the only case: column order on pages 8 and 10 is **+3 pairs, 98.565% → 100%**,
and **headings +0** — a boundary changes where a block stands, not what it is called. Of the 10 of 28
`section_header`s we never meet, **9** sit inside a longer block of ours — three of them at the end of
one — and **1** is our own heading block spelled with a space where the reference sets none
(`8. RelatedWork` for our `8. Related Work`) (C212). With the guard right 18/18 (C202), the
band rule at 8 documents (C201) and the line split at 4 (C205), the column model's whole return is 3
pairs and no heading, and every route to it costs more. Do not build it.

## The ceiling of each held number (C211)

The corpus today: **3,133 rows** — 857 same, 86 notation, 723 differ, 341 contained, 556 only ours,
485 only the reference's, 85 placed; **1,726 order pairs** with **49 inverted** (the sum of
`(1 − order) × orderPairs` over the baseline, which C220's accept cut from 51); census **485**; label
recall `text` 2,155/2,919, `list_item` 136/301, `caption` 30/56, `formula` 86/132.

| number | realistic ceiling | on what evidence | what it costs |
|---|---|---|---|
| **order** | **+3 pairs**: `tracemonkey` 98.565% → 100%; corpus 1,726 pairs with 49 inverted → 46 | C200 named the three pairs; `arxiv_attention`'s one is the reference's own error | the only untested route is ordering the *narrow* blocks of a two-column page as columns and leaving the merged ones alone; it changes no text |
| **census** | **−11**, 485 → 474 — priced, measured three times, refused; the −21 route is refused at C217 | C173/C198 measured exactly 11; C222 re-measured it on today's tree with the accepted baseline and got the same 11 | 6 differing rows on three mathematics documents: `math_gan` 48 → 50, `math_layernorm` 78 → 79, `math_seq2seq` 80 → 84 (C222) |
| **recall** | **+11 agreed items**: `caption` 30 → 38, `list_item` 136 → 139 | 8 captions and 3 list items are met with the wrong label today | rows: C203 took 30 rows for 2 items of the same family |
| **rows** | **0** | every rule measured since round 8 raised `differs` or `only ours`; the split rule (C210) took 7 census items for 6 documents of worse rows | — |

Ranking by value over cost: **order** is the only number that can move without touching what we read
(no text changes, so recall and census do not move), and its target pairs are named. Census and recall
each have a number, but both pay in rows, which is the number that says the comparison is right.

## Priced: the 10 `tracemonkey` headings we never meet (C212)

Reference headings: **28**; we emit **18** exactly. Of the 10 misses, **9** sit inside one of our blocks
and **1** is our own block spelled with a space:

| reference heading | page | where it is in our reading | shape |
|---|---|---|---|
| `3.1 Traces` | 4 | `#62` `3.1 Traces Type specialization.` (w=350) | two headings side by side, joined |
| `Type specialization.` | 4 | same `#62`, second half | same join |
| `3.3 Blacklisting` | 6 | `#82` `3.3 Blacklisting Guard` (w=412) | heading + the word `Guard` beside it |
| `5. Trace Tree Optimization` | 7 | `#140`, at char 71 of 97: `… to a depth k , and each` **then the heading** | heading at the block's end |
| `Acknowledgments` | 13 | `#287`, at char 127 of 142, after `…gorithm for Python based ` | heading at the block's end |
| `4.1 Nesting Algorithm` | 7 | `#126`, **1,391** chars, at char 0, then `the call, and side exit if the property…` | heading swallowed by a paragraph |
| `5.1 Optimizations` | 8 | `#144`, 695 chars, at char 0, then the table's cells | heading + table cells |
| `6.2 Trace Stitching` | 9 | `#182`, 903 chars, at char 0, then `In some cases achieving this equivalence…` | heading swallowed by a paragraph |
| `10. FutureWork` | 13 | `#282`, at the **end** of a paragraph: `…worth optimizing 10. Future Work` (our block has the space) | heading at the block's end |
| `8. RelatedWork` | 12 | **we emit `8. Related Work`** (`#247`, w=84, labelled `section_header`) | not ours: the reference has no space |

So four shapes, not one, and **9 of the 10 sit inside a longer block of ours**: **a heading joined on one
line with what stands beside it** (3 — `3.1 Traces` and `Type specialization.` in one block, and
`3.3 Blacklisting` with `Guard`), **a heading at the end of a block** (3 — `5. Trace Tree Optimization`,
`Acknowledgments`, `10. FutureWork`), and **a heading at the start of a body block** (3 — `4.1 Nesting
Algorithm`, `5.1 Optimizations`, `6.2 Trace Stitching`). The tenth is `8. RelatedWork`, which is our own
heading block `8. Related Work`: the same words without the space. **18 + 9 + 1 = 28.**

**Price of a joining rule that cuts a heading out of the block it is in:**

- **headings 18/28 → 27/28** (+9). The one left is the spelling; normalising `RelatedWork` is a comparison
  change, not a reading one.
- **rows at most +9, `differs` → `same` by the same count.** The nine headings come out of **eight**
  blocks: `#62` holds two (`3.1 Traces`, `Type specialization.`), so one cut yields two rows; each other
  cut yields one. The remainder is a paragraph or a table the reference reads as one item, so `differs`
  falls by the rows that become exact rather than rows being invented.
- **order: +1 or +2 pairs.** `#62` and `#82` put a left-column heading beside a right-column word, so
  the block un-joins into two positions.
- **cost: unmeasured, and the class is the four refusals.** The cut must tell a heading from a bold
  lead-in: our list items read `Dead code elimination. This eliminates…` as one item, and the reference
  does too, so a rule that cuts at any bold run would split **every** bold entry. The distinguishing
  signal is that a heading's run ends its own line while a lead-in's run begins a sentence — C203
  measured that family at 30 rows for 2 items, and C205's line cut at 4 documents worse.

**Measured, and refused (C218).** The cut was built as priced — a bold run that ends its own line, with
the gap separating it from a lead-in — and narrowed to numbered headings. Both fail: `tracemonkey` rows
449 → **491** (only ours 97 → **129**) on the first and 449 → **454** (only ours 97 → **99**) on the
second, `section_header` agreed **27 → 26** in both, order 98.565% → 98.3/98.5%, and `math_batchnorm`
and `irs_f1040` one-sided rows rise too. The eight blocks are **two columns on one baseline**, not a
heading with a sentence stuck to it: the cut separates the heading but leaves a remainder the reference
does not have, so each gain is paid for by a one-sided row, and the gutter is cut where nothing declares
it. That is the class C201, C202 and C205 each lost. Reverted byte-identical; the heading count stays
**227 of 234** and census **485**.

## The ledger closed (C215, 2026-12-09)

**Every question this plan opened has an answer in `progress.md`.** The four shapes that move a
reference item between rows are refused; the fifth — answered in place, C214 — is refused too (C217),
because the panel's arithmetic and the row's class cannot both be kept.
The column model is priced and refused on its own documents (C207/C213: **+5 pairs of 1,726**, not 3).
The last reading candidate is built or refused to a number: the column boundary (8 refusals), the row
boundary (6), the caption cut, the line split, the list marker, the paragraph gap, the equal-text fold,
and the invariant row split.

**The tree.** Full workspace gate: **exit 0, 105 targets, 1,517 passed, 0 failed, 1 ignored**, no
warnings. Corpus ratchet **16 passed**, all 61 documents at or better. Census **485**, headings **227 of
234**, **3,133 rows** (857 same, 723 differ, 556 only ours), **49 inverted order pairs of 1,726**, placed
**85 rows for 424 items**. The three rounds this plan ended on — the heading cut (C218), the in-place
placeholder answer (C214/C217) and the column model (C201–C213) — are all closed, and what is left of the
census is reading, not comparison.

**What is left, and who owns it.**

| item | state |
|---|---|
| the baseline's deliberate accept | **taken (C220).** The stale numbers were the note work: reading a note at its mark (C167/C178/C180) is worth `calibre_demo`'s order 87.57% → 90.50%, and pairing a note by its words (C179) the rows 117 → 115, `same` 84 → 86, `oursOnly` 7 → 5, `theirsOnly` 19 → 17 and `footnote` answered 0 → 2. Seven fields changed, all on that document, all improvements. |
| pushing the branch | **done (C228, C233):** `origin/main` is at `e3aaad4`, and the four push workflows are green there |
| code signing, macOS run, release | owner-only, as listed under **Blocked** |
| the `.doc` cross-process cache | owner's decision: it puts extracted text at rest |
| the model-based layout, OCR coverage, fonts, `.doc` pictures, GPU | **Deferred** by this plan, unchanged |

**The honest close.** Seven rounds of measurement found no rule that raises a held number without
lowering another, and the one that raised the census for free (C214) could not keep the row's class, so
it is reverted. The remaining gap to the reference is item granularity (C210: 1,404 of our 2,344 blocks
hold two or more of its items) and labelling conventions on the reference's side (C209, C212). Neither
is a boundary this reading may draw. The plan is finished; what remains needs the owner, not a cycle.

## Round 10 — the release rehearsal, run on this machine (C223–)

**Why this round, and not another rule.** Round 9 closed every reading and comparison candidate in the
plan with a measured refusal, the last one re-measured at C222 on today's tree. What the plan still lists
as unfinished is the release, and its first half needs no owner: `docs/a4-release-rehearsal.md`'s
pre-flight and the release build can be run here, on the commit that would be released. The Windows and
macOS legs stay blocked; this round proves what a Linux host can prove and records what it cannot.

**C223 — the pre-flight, exactly as the rehearsal document states it.**

| check | result |
|---|---|
| `git status --short` | empty at `0de33f8` |
| `rustc -V` / `cargo -V` | **1.99.0** / **1.99.0**, as `rust-toolchain.toml` pins |
| workspace version against `crates/ui/tauri.conf.json` | **0.2.0** in both |
| `git ls-files --eol \| grep -c 'w/crlf'` | **0** |
| a Tesseract to link and run against | **5.3.4** at `/usr/bin/tesseract` |

**C223 — the release build and the binary run as an archive's user would run it.**

| step | result |
|---|---|
| `cargo build --release --locked -p pdfextractor-cli` | **exit 0**, no warnings; binary **35.7 MB** |
| `pdfextractor-cli --version` | **`pdfextractor-cli 0.2.0`** |
| `-i test-data/photos/01_flat.png --ocr always --to md` | **16.37 s**, and the Markdown carries `ACME SUPPLIES` and `Invoice 12345` — the rehearsal's own grep |
| `-i test-data/real/tracemonkey.pdf --to md` | **0.22 s**, **641** lines of Markdown |
| the tessdata beside the binary | used: Tesseract read `target/release/tessdata/eng.traineddata`, which is the layout the archive ships. This is the check W2 exists for, proved on Linux instead of Windows. |

**One observation, not a defect.** Tesseract prints `ObjectCache(): WARNING! LEAK!` as the process exits.
It is Tesseract's own cache at teardown, it appears while the output is already written, and no exit status
changes because of it.

**C225 — the packaging step, reproduced on this host.** The release job's *Package* step ran here exactly
as written, with the pinned tessdata: the download checks against the workflow's own sha256, the archive
carries the binary, `README.md`, `tessdata/eng.traineddata` and the `VERSION` file the binary writes, and
it is **14,108,097 bytes** of `tar.gz`. Extracted into a fresh directory with no `TESSDATA_PREFIX`, the
copy states `pdfextractor-cli 0.2.0` and its OCR reads `ACME SUPPLIES` and `Invoice 12345` — with Tesseract
loading the data from the archive's own `tessdata` directory, which the engine's log names. This is the
Linux half of what W2 checks on Windows, and it passes.

**What this round cannot do here, and who owns it.** W2 needs `vcpkg` and the MSVC linker; W1 and W1c need
a Windows host; M0–M6 need a Mac. Those are the **Blocked** rows, and this round adds their Linux half as
done rather than leaving the whole row open.

**C224 — the numbers above checked against a fresh report and the last gate.** The corpus report was
re-run at HEAD and the full gate from a cold cache (**exit 0, 105 targets, 1,517 passed, 0 failed, 1
ignored**). Five statements that said *today* were stale and are corrected: the census in *Where the
record stands* (487 → **485**), C211's corpus line (**3,133 rows** — 857 same, 86 notation, 723 differ,
341 contained, 556 only ours, 485 only the reference's, 85 placed), C211's inversion count and ceiling
(**49 inverted** of 1,726, so its +3 pair ceiling reads 49 → 46), C215's *The tree* (the same rows and
inversions), and the ledger's push row (**39 commits**). Everything else the two files state as current
matched the report line for line — see `progress.md`, C224, for the list. The 487s that remain are the
dated records of rounds 7 and 8, where that was the number.

## Round 10 — closed (C223–C226)

**What the round proved.** The release's local half now has numbers instead of a checklist. The
pre-flight runs as written (`docs/a4-release-rehearsal.md`): clean tree, `rustc`/`cargo` 1.99.0 as pinned,
version 0.2.0 in both manifests, no CRLF file, Tesseract 5.3.4 present. The release build is **exit 0** with
no warnings in **35.7 MB**. The binary run the way a user runs it reads the invoice photo with OCR in
**16.37 s** and prints `ACME SUPPLIES` and `Invoice 12345`; the PDF to Markdown path takes **0.22 s** for 641
lines. The release job's own *Package* step ran here with its pinned tessdata (sha256 **OK**) and made a
**14,108,097-byte** `tar.gz` holding the binary, `README.md`, `tessdata/eng.traineddata` and `VERSION`; that
archive, extracted outside the tree with no `TESSDATA_PREFIX`, states its version and reads the same two
strings while loading its own tessdata. C224 then checked every number this plan and `progress.md` state as
current against a fresh report and this gate, and corrected five that had gone stale.

**What it could not do.** W2 needs vcpkg and the MSVC linker; W1 and W1c need a Windows host; M0–M6 need a
Mac. Each stays under *Blocked*, now with the Linux half recorded as done.

**The gate at the close.** `PDFE_CACHE_DIR=$(mktemp -d) DOCLING_PY=… ./scripts/test.sh --full
--no-fail-fast` at this tree: **exit 0, 105 targets, 1,517 passed, 0 failed, 1 ignored** (`preview_cost`), no
warnings, and the corpus ratchet green inside it, so all 61 documents are at or better than the accepted
baseline.

**The plan is finished.** Seven measuring rounds (C102–C226) found no rule that raises a held number
without lowering another; the last priced item was re-measured and refused at C222; the one free census
route (C214) could not keep the row's class. What remains is not a cycle: it is a push of **42 commits**,
a tag, a Windows host and a Mac, and the owner's signature.

## C227 — the 0.3.0 release prep (2026-12-09)

The tag's tree is now **0.3.0** (`Cargo.toml`, `Cargo.lock` and `crates/ui/tauri.conf.json`), so the tag
must be `v0.3.0`. The release body is `docs/release-notes-v0.3.0.md`: the `draft` job reads the block
between its markers and passes it with `--notes-file`, not `--generate-notes`. A new `gate` job runs the
suite at the tag beside the builds, and `finalize` extracts the Linux archive, runs its `--version` and
OCRs the invoice photo from the archive's own tessdata before it publishes. Local commits only
(`9cc7c08`, `638993a`, `cd3f5aa`); no tag, no push. The first gate run stopped while compiling with
`No space left on device`; the rerun at HEAD `9b8b349` passed: **exit 0, 105 targets, 1,517 passed,
0 failed, 1 ignored**.

## C228 — the `.doc` fixes, and the branch pushed (2026-12-10)

The 0.3.0 tag gate was red at `3cee20b`: **22 pictures** with no `dpi` (15 `FloatingPictures`, 5
`testPictures`, 2 `two_images`), and `FloatingPictures` kept **0 of 3** reference headings. Both were
defects of the built-in `.doc` reader that local runs hid, because `/usr/bin/soffice` bridged `.doc` to
DOCX. `crates/doc-parser/src/word.rs` now compares the FKP `fcStart`/`fcEnd` offsets in byte space, with
the piece's width (1 for 8-bit text, 2 for UTF-16); `describe_image` gives a picture with no stated size
**72 dpi**, Docling's own value. Every CLI conversion in `docling_golden_test.rs` now names a missing
bridge, so the schema and comparison tests always read the built-in reader, and `--full` runs
`cargo fmt --all --check` before the suite.

**The gate at that tree:** **exit 0, 105 targets, 1,517 passed, 0 failed, 1 ignored**; doc-parser 13
passed, the golden suite 44 passed with no bridge, `corpus_report_test` 16 passed, clippy and rustfmt
clean. The fixes are `06cfd7b`; the JSON view of the full gate is `c3467bc`, whose records now follow
`--list`'s order: the formatting check, then the workspace suite whose golden tests name the bridge.

**Pushed.** The owner asked, and `c8f88a7..c3467bc` went to `origin/main`. The push ran four workflows —
formatting, clippy, compare (corpus and ratchet) and test — and all passed; the test gate's Docling oracle
job was skipped by design. No workflow was dispatched or re-run.

**What stays open.** The tag and release, the Windows and macOS legs, and code signing: the owner's, as
under **Blocked**.

## C229 — the release candidate's own gate (2026-12-10)

The last full gate ran at `06cfd7b`'s tree; two pushes followed, the second changing the runner itself.
The delta `06cfd7b..1a05c53` is six files and no Rust source (`README.md`, the two runner scripts, this
plan, the monitor and the rehearsal document). The tag's prerequisites hold: **0.3.0** in `Cargo.toml`,
`crates/ui/tauri.conf.json` and `Cargo.lock`'s 29 workspace entries; both `release-body` markers and the
four sections the `draft` job requires are in the notes.

**The gate at the tip.** `PDFE_CACHE_DIR=$(mktemp -d) ./scripts/test.sh --full --no-fail-fast` at
`1a05c53`: **exit 0, 105 targets, 1,517 passed, 0 failed, 1 ignored**, with the Docling oracle from the
machine's venv. It ran the changed `--full` path itself: the formatting check, then the workspace suite
with the bridge off.

**What is left.** `v0.3.0` on this commit is the one step left. It publishes and spends the release
workflow's minutes, so it stays the owner's.

## Round 11 — the `.doc` pictures the built-in reader drops (C230–)

**Why.** The Deferred list said "`.doc` pictures (still placeholders)", which C228's `dpi` fix did not
settle. The reader maps three blip kinds — JPEG `0x46A`/`0x46B`, PNG `0x6E0`/`0x6E1`, DIB
`0x7A8`/`0x7A9` — and the four corpus documents also carry EMF (`0x3D4`) and WMF (`0x216`) blips,
while four picture items carry no blip at all.

**C230 — the census, read-only.** Every picture item of the four `.doc` documents in `test-data/real`,
converted with `PDFE_SOFFICE=/nonexistent/soffice`, against its committed reference:

| document | picture items ours / reference | with an image ours / reference | ours carries | left empty |
|---|---|---|---|---|
| `equation` | 1 / 1 | 0 / 1 | — | one EMF blip |
| `FloatingPictures` | 18 / 20 | 15 / 20 | 15 PNG | one EMF blip, two items with no blip |
| `testPictures` | 8 / 8 | 5 / 8 | 3 JPEG, 2 PNG | one WMF blip, two items with no blip |
| `two_images` | 2 / 2 | 2 / 2 | 1 JPEG, 1 PNG | — |

The totals: **22 of our 29 picture items carry an image**, against the reference's 31 of 31, and
**4 of our 22 images are JPEG where the reference writes PNG**. Every image on both sides says
`dpi: 72` (C228).

**C231 — the metafiles, named and stepped over.** The three metafiles each hold a zlib stream after
the `rgbUid` and the 34-byte `OfficeArtMetafileHeader`; they inflate to **6356** and **4412** bytes of
EMF and **3004** of WMF. They are not carried: the model needs a pixel width and height, and the
metafile states its box in device units and millimetres — `equation`'s frame is **3035×526** in 0.01
mm against the reference's **157×21** point PNG, which is Docling's own rendering. The keepable change
is the scan: a metafile record is now stepped over whole, so the bytes inside it cannot be read as a
blip. The four documents' output is unchanged (22 images, the same mimes and positions); C230's "DIB
blip" was such a false hit inside the WMF payload.

**C232 — the media type the reference writes.** The reference writes PNG for all 31 pictures; ours
kept JPEG for 4 (3 in `testPictures`, 1 in `two_images`). The `.doc` path now re-encodes a picture
that is not PNG, so all **22** images we carry are PNG with the same pixel size and `dpi: 72`; a
picture that does not decode keeps its own bytes and type rather than disappearing. The three
metafiles stay without an image (C231), so 22 is the count that can match, not 31.

**The round's result.** C230 found the Deferred line stale and counted what is left; C231 named the
metafiles and stopped the scan from reading inside them; C232 wrote the pictures in the reference's
media type. The `.doc` table now reads: 22 of 29 picture items carry a PNG image, the three metafiles
and the four drawn objects carry none.

## C233 — the tag's tree gated, and `v0.3.0` tagged (2026-12-10)

The full gate at `7769304`: **exit 0, 105 targets, 1,521 passed, 0 failed, 1 ignored**, with the
Docling oracle. The release notes and the changelog now state that tree: the `.doc` fixes, **1,522**
tests, and the gate above. The owner asked to finish the project, so the three local commits went to
`origin/main`, the four push gates passed at `e3aaad4`, and the tag **`v0.3.0`** was created on that
commit and pushed.

**The release run** (https://github.com/bobhuang1/PdfExtractor/actions/runs/48484185109): all nine
jobs passed, including **the suite at the tag** — the job that failed in the rehearsal — and the
release published at https://github.com/bobhuang1/PdfExtractor/releases/tag/v0.3.0 with eight assets.
The project is released.

## C234 — the published Linux artifact, checked (2026-12-10)

The release page's own Linux `tar.gz` was downloaded, and its sha256 matched `SHA256SUMS.txt`. Its
`--version` says **`pdfextractor-cli 0.3.0`**, and its OCR, run outside the tree with no
`TESSDATA_PREFIX`, read `ACME SUPPLIES` and `Invoice 12345` from the invoice photo using the
`tessdata` the archive ships. Nothing changed.

## C235 — the published artifact's OCR time, re-measured (2026-12-10)

C234 measured 41.3 s against C225's 16.37 s. The same published archive ran three times more:
**30.86 s, 18.70 s, 30.08 s**, with the load average at **6.86–5.92** on four cores, and the same two
strings each time. The spread is the host's free cores, not the artifact: the fastest run is within
two and a half seconds of the idle-host figure. Nothing changed.

## C236 — the picture a metafile used to steal (2026-12-10)

**The measurement.** `testPictures` has eight reference pictures: 800×600, 800×600, 434×326,
286×246, 140×135, 430×469, 800×600, 593×123. Our five images sat on picture items 1–5, so the
800×600 after the WMF stood in the WMF's place: the filler paired carried images with items one by
one, and a metafile consumed no image.

**The fix.** `pictures_in` now returns one entry per blip, `None` for a metafile, and the filler takes
one entry per picture item. `testPictures` reads 800×600, 800×600, 286×246, 140×135, **NONE (the
WMF)**, 800×600 — the reference's pictures 1, 2, 4, 5 and 7 on their own items.

**What is left.** The empty items are the pictures with no pixels: `equation`'s EMF; `FloatingPictures`'
EMF and two drawn shapes; `testPictures`' WMF and two drawn shapes. The reference renders all of them.
`FloatingPictures` shows a second gap: **18** picture items against the reference's **20**, and 15
blips for 19 small pictures — a blip is reused or not reached. **Round 11's last cycle** is that question: pair each
picture with the blip its own character names (`sprmCPicLocation`), so a reused blip fills every place.
**It ran as C238** (below), between round 12's census and its builds.

**Checks.** doc-parser **32 passed** (19 lib, 13 integration); clippy `-D warnings` clean; rustfmt
clean; `docling_golden_test` **44 passed** with the bridge off; the suite holds **1,523** tests.

## Round 12 — OCR coverage: the second language and the fax (C237–C240, closed 2026-12-10)

**Why.** The Deferred list's last line: **the remaining non-English and fax coverage beyond the German
scan and the fax fixture**. Three facts say that line is still open. The German fixture's own script
states its reading **was never measured** where it was written. The fax fixture is a colour PNG with
salt-and-pepper noise — the despeckle pass's test page, not a fax. And a released archive ships
**`tessdata/eng.traineddata` only**.

**The rule.** The same as every round: one measured cycle at a time, no build until the cycle names
its **first measurement** — cheap and read-only — and its **exit check**; a change is kept only if no
fixture reads worse, otherwise the tree goes back byte-identical and the cycle is the measurement.

**C237 — the census, read-only (opened 2026-12-10, this cycle).**

*First measurement.* For each OCR fixture: the language data present on this machine and in the
published archive, then the lines read exactly and the character score against the fixture's own
text — with the language that exists, and with `deu` fetched into `/tmp` from the pinned
`tessdata_fast` commit the CI action uses. Method: the CLI at `f54be44` with `--ocr always`, lines
normalised (lower case, one space), a line **exact** when a text item equals it, characters as
`1 − edit distance / reference length` (the `ocr_quality_test` measure), per page.

*Exit check.* A table of exact lines and characters per fixture and language, and **one named defect
with its price**. No code changed.

**The census.**

| fixture | language | items | exact lines | characters |
|---|---|---|---|---|
| `invoice_scan.png` | `eng` | 4 | **4/4** | 100.0% |
| `german_scan.png` | `eng` | 5 | 3/5 | 97.3% |
| `german_scan.png` | `deu` | 5 | **5/5** | **100.0%** |
| `german_scan.png` | `eng+deu` | 5 | **5/5** | **100.0%** |
| `german_scan.png` | `deu`, data absent | **0** | 0/5 | 0.0% |
| `fax_scan.png` as stored | `eng` | 4 | 0/4 | 54.2% |
| `fax_scan.png` despeckled | `eng` | 4 | 0/4 | 75.0% |
| `jbig2_scan.pdf` | `eng` | 4 | **4/4** | 100.0% |
| `ccitt_scan.pdf` (2 pages) | `eng` | 4 a page | 3/4 a page | 98.6% a page |
| `ccitt_g3_2d_scan.pdf` | `eng` | 4 | 3/4 | 98.6% |

The language data: Tesseract **5.3.4**, `--list-langs` = **eng, osd**, `TESSDATA_PREFIX` unset. The
German model is `tessdata_fast`'s `deu.traineddata`, sha256
`19d219bb…b22d`, 1,525,436 bytes; with it the page reads **every line exactly**, umlaut and `ß`
included. With `eng` it loses two glyphs: `Musterstraße` → `musterstrabe`, `für` → `fiir`.

**The defect the census names.** A language that is not installed is **not an error**. `--ocr-lang
deu` on this machine exits **0**, writes a document with **no text item**, and leaves only Tesseract's
two stderr lines. C239 checked that on the **published binary**, not only in the source tree: the
v0.3.0 Linux archive (`pdfextractor-cli-v0.3.0-x86_64-unknown-linux-gnu.tar.gz`, sha256
`a1c871ad…c048`, checked against `SHA256SUMS.txt`, `VERSION` = `pdfextractor-cli 0.3.0`), extracted
into `/tmp` with
`TESSDATA_PREFIX` unset and the working directory outside the tree, read `german_scan.png` with
`--ocr always --ocr-lang deu` and **exited 0** with a **592-byte** document of **0 text items** on
**1 page**. Its stderr names `/usr/share/tesseract-ocr/5/tessdata/deu.traineddata`, so the empty page
is the missing language data in the directory Tesseract looked in. The archive's own `tessdata/`
holds `eng` alone and is not used for a `deu` request; a release machine with no Tesseract data of
its own fails in that same directory. The fix is small — refuse the engine build with the missing
`<lang>.traineddata` and the install route, and write nothing. **It ran as C239** (below).

**The second gap.** The fax fixture measures the despeckle pass, not fax coverage: 54.2% → 75.0%
with **no line exact** is a noisy page, and the pass leaves junk tokens (`.`, `~ : :`) in the items.
A fax is bilevel at 200 dpi from a G3 stream. The corpus has that codec only in `ccitt_scan.pdf`,
whose page was binarised from a 150 dpi, 620-pixel colour scan — a codec fixture, not a fax at a
fax's resolution. Its one lost glyph a page (`Invoice` → `inveice`) is where C239 starts.

| Cycle | Workstream | First measurement | Exit check |
|---|---|---|---|
| **C237** | census | the table above (**done**) | the table and the named defect |
| **C239** | the second language | C237's 0-item read: `--ocr-lang deu` with no `deu.traineddata` exits 0 and writes no text | the request fails with a non-zero exit naming the missing file and the install route, and writes no document; the German read with the data is still **5/5**; a test pins both directions; the suite count moves once |
| **C240** | the fax | a 200 dpi bilevel G3 page, read as stored and despeckled, scored per line against its own text | a floor on that page in the manner of `ocr_quality_test`, and the pass's gain stated per line; a page that reads worse than `fax_scan.png` refuses the fixture rather than the rule |

**C239 ran 2026-12-10** and **C240 ran the same day**; both are recorded at the end of this file,
and round 12's builds are done.

**Stopping rule.** Each cycle either lowers a held number (exact lines, characters) or is refused and
recorded with its numbers. The round has no build until C237's table names one, and C239's build is
only the refusal — it changes no reading. **C238** (round 11's last cycle) ran between them and is
recorded below; round 12's builds keep their numbers C239 and C240.

## C238 — the blip a picture's own character names (2026-12-10)

**The measurement.** C236 left the pairing in the stream's order: each picture item took the next blip
found in the Data stream. That cannot read a picture whose blip is not next, and it cannot read one
that two characters share. The four corpus documents, converted with the bridge off, before the
change: **22 of 29** picture items carried an image.

**The fix.** A picture character's `sprmCPicLocation` is the offset of its `PICF` in the Data stream.
The reader now takes that location from the CHPX (`0x6A03`), reads the blip inside the picture's own
`PICF` — whose first field is the length of its data — and gives each item its own picture. A
metafile is still named and not carried; a picture that names no location (a drawn shape) keeps its
place without bytes; a document where no picture names one falls back to the stream's order, exactly
as before.

| document | picture items | images before | images now | reference |
|---|---|---|---|---|
| `equation` | 1 | 0 | 0 | 1 |
| `FloatingPictures` | 18 | 15 | **17** | 20 |
| `testPictures` | 8 | 5 | 5 | 8 |
| `two_images` | 2 | 2 | 2 | 2 |
| **total** | **29** | **22** | **24** | **31** |

**What moved.** `FloatingPictures` reads **two more pictures** than the walk did, and its **17**
places carry one 100 × 75 PNG, byte for byte: the document puts the same logo in every place. The
file holds **16** copies of those bytes for the 17 places, so **one blip fills two** — the reuse the
cycle was opened for is in the corpus, and
`a_reused_blip_fills_every_picture_that_names_it` pins the rule. The cycle's first record said the 17
were distinct and that no corpus document reused a blip; a re-measurement at `8a3d203` counts one
16,633-byte blob in 16 places serving 17. The reference places the logo 19 times plus one 659 × 142
rendering; we place 17 logos. `testPictures` keeps
its five images and now puts each on its own item: 800×600, 800×600, **—**, 286×246, 140×135, **—**,
800×600, **—**, against the reference's 800×600, 800×600, 434×326, 286×246, 140×135, 430×469,
800×600, 593×123. The three empty items are the EMF, the WMF and the two drawn shapes, which the
reference renders.

**The first attempt was wrong by one picture.** Bounding the search at 64 KiB past the location gave
`testPictures` item 3 the *next* picture's 286×246 blip — a duplicate — because a drawn shape's data
holds no blip. The `PICF`'s own length is the bound, and
`a_shape_with_no_blip_does_not_read_the_next_picture` pins it.

**Checks.** doc-parser **35 passed** (22 lib, 13 integration, three of them new); clippy `-D warnings`
clean; rustfmt clean; `docling_golden_test` **44 passed** with the bridge off; `cli_test`'s picture
tests **40 passed**; the suite holds **1,526** tests.

**What is left.** The reference's 7 missing pictures are renderings or items we do not make:
`equation`'s EMF; `testPictures`' two drawn shapes and its WMF; and `FloatingPictures`' EMF plus the
two picture items our body walk never makes. Reading the metafiles and the drawings needs a renderer,
not a blip.

## C239 — a language that is not installed is a refusal (2026-12-10)

**The measurement.** C237's census: `--ocr-lang deu` with no `deu.traineddata` exits **0**, writes a
document with **0 text items**, and leaves two Tesseract lines on stderr. The **published v0.3.0
binary** does the same: exit **0**, a 592-byte document of 0 items on one page, with the file named
in the tessdata directory it looked in (the checks are in the round's defect paragraph above). The
German read with the data present was **5/5** lines at 100.0% characters.

**The fix.** The engine no longer fails quietly. `OcrEngine::new` maps Tesseract's refused build to
`MissingLanguageData`, whose sentence names `<lang>.traineddata` and the install routes
(`tesseract-ocr-<code>` on Debian/Ubuntu, `tesseract-lang` on Homebrew, or the tessdata directory
`TESSDATA_PREFIX` names). The pipeline turns it into the typed
`PipelineError::OcrLangMissing { lang }`, and `LazyOcr::get` returns the error instead of `None`, so
the conversion stops before it writes a document.

**What it does.** Measured with the pinned `deu.traineddata` (sha256 `19d219bb…b22d`, 1,525,436
bytes), the CLI at this cycle:

| request | exit | document | stderr |
|---|---|---|---|
| `--ocr always --ocr-lang deu`, data absent | **1** | none written | names `deu.traineddata`, `tesseract-ocr-deu`, `tesseract-lang` and `TESSDATA_PREFIX` |
| `--ocr always --ocr-lang deu`, data present | 0 | written | — |
| `--ocr-lang deu` on a PDF with a text layer | 0 | written | — (no page needed recognition) |
| `--ocr never --ocr-lang deu` | 0 | written | — |

The German page with the data still reads **5 of 5** lines exactly — `MUSTER GMBH`,
`Rechnung Nr. 4711`, `Gesamtbetrag 1.234,56 €`, `Musterstraße 7, 10115 Berlin`, `Vielen Dank für
Ihr Vertrauen.` — at **100.0%** characters.

**Checks.** `a_missing_language_is_refused_by_name_and_writes_no_document` (new) pins the refusal with
an empty `TESSDATA_PREFIX`, so it holds on a machine that has the data: non-zero exit, the file name,
the two install routes, and no output file. The German test still reads the five lines when `deu` is
installed, and skips with the routes when it is not. Pipeline and ocr-engine **57 passed** (20 + 5 +
32; 1 ignored); `cli_test` **156**; `docling_golden_test` **44 passed** with the oracle; clippy
`-D warnings` clean; rustfmt clean; the suite holds **1,527** tests.

**What moved.** No document reads worse: no fixture's output changed. The cycle moves the exit status
and the sentence only, which is the defect C237's census named.

## C240 — a fax page at 200 dpi, as stored and despeckled (2026-12-10)

**The measurement.** C237's census left the fax open: `fax_scan.png` is a colour page with
salt-and-pepper noise, so its 54.2% → 75.0% measures the despeckle pass, not a fax. A fax is
**bilevel at 200 dpi**, and its page is a **Group 3** stream. No fixture had both: `ccitt_scan.pdf`'s
Group 3 page was binarised from a 150 dpi colour scan, and `ccitt_g3_2d_scan.pdf` is 620 × 350
pixels.

**The fixture.** `test-data/make_fax_page.py` draws an A4 page at 200 dpi (1654 × 2339 pixels) — a
cover header and three invoice lines — thresholds it to one bit per pixel with no dithering, asks
Pillow's Group 3 encoder for one strip, and writes that strip as `/CCITTFaxDecode` with `/K 0` and
`/EndOfLine true` on a 595.44 × 842.04 point page. `fax_200dpi_g3.json` beside it holds the **eight**
lines the page was drawn from. A second run writes the same bytes: both files' sha256 were unchanged.

**What it reads.**

| reading | exact lines | characters | words |
|---|---|---|---|
| as stored | **8/8** | **100.0%** | **100.0%** |
| `--ocr-despeckle` | **8/8** | **100.0%** | **100.0%** |

**The gain is zero.** Both readings carry the same eight text items: on a page that needs no cleaning,
the pass changes no word. The noise the pass is for stays `fax_scan.png`, whose test names the lines
it recovers. So the fixture answers the census's second gap the other way round: the 54.2% was the
noise, not the resolution or the codec, and the reader handles a 200 dpi bilevel Group 3 fax page
exactly.

**The floor.** `a_200_dpi_g3_fax_page_reads_to_its_floor` in `ocr_quality_test.rs` pins both
readings at **0.98 / 0.98** — the margin a different Tesseract build has before a perfect page is
called a regression — and pins that the despeckled reading loses no line. It checks the fixture's own
claims too: `/CCITTFaxDecode`, `/K 0`, 200 dpi in the manifest, and a 595.44 × 842.04 point A4 page.

**Checks.** `ocr_quality_test` **6 passed** (the new test and the five it was added to); clippy
`-D warnings` clean; rustfmt clean; the suite holds **1,528** tests.

**What is left.** A fax line's damage: dropped rows and threshold loss after transmission. This page
is what the fax format holds, not what a line did to it. C242 measured a noisy 200 dpi Group 3 page
and refused the fixture: the despeckle pass gains **nothing** on bilevel noise, because the specks
that change a line touch ink and its rule leaves them.

**The number.** The request for this cycle called it C239, but C239 is the language refusal (above);
round 12's fax build keeps the plan's number, C240.

**The round is closed.** Its census (C237), its language refusal (C239) and its fax page (C240) are
done, and every item is written down with its numbers. A requested language that is not installed
now fails by name, with the install route, and writes no document; the German read stays 5 of 5 lines
when the data is present; a 200 dpi bilevel Group 3 fax page reads 8 of 8 lines, stored and
despeckled.

**What is left for the project.** Nothing in the code. The plan's own blocking list stands: the owner
pushes (which runs the four gates), a release after `v0.3.0` is the owner's decision, and the Windows
desktop leg and code signing need a Windows host and signing identities.

## C241 — the closing gate (2026-12-10)

**What it measured.** The whole workspace at the tip of rounds 11 and 12, after C236–C240:
`PDFE_CACHE_DIR=$(mktemp -d) ./scripts/test.sh --full --no-fail-fast`, with the Docling oracle from
the machine's venv.

**The result.** exit **0**, **105 targets**, **1,527 passed, 0 failed, 1 ignored** — the **1,528**
tests the plan states. The run covers the formatting check, the picture pairing, the OCR refusal and
the fax floor, and every target reported `ok`.

**What it closes.** Round 12 (C237–C240), round 11's last cycle (C238), and the Deferred list's OCR
line. Nothing in the code is open.

**What it leaves.** The owner's push, which runs the four gates, and a release after `v0.3.0`. The
CHANGELOG and `docs/release-notes-v0.3.0.md` now say the release was published, not drafted: no
tagged work is described as pending.

## C242 — the noisy fax page (2026-12-10)

**Why.** C240's page is the fax format on its own: clean bilevel at 200 dpi in a Group 3 stream. A
fax line is not clean; it drops pixels. `fax_scan.png` is noisy, but it is a colour page at 150 dpi,
so it cannot say what the pass recovers from a fax page.

**First measurement.** C240's page is the baseline: **8/8** lines at 100.0% stored and despeckled.
The new page is that page with isolated pixels flipped. The number the cycle opens with is the
density at which the stored reading first loses a line: below it the fixture measures nothing, above
it the noise lands on the glyphs and no pass over isolated pixels can undo it.

**Exit check.** A floor for both readings in the manner of `ocr_quality_test`, the pass's gain stated
per line and per character, and a page on which the pass loses no line. If no density between those
two failures gives the pass a measurable gain, the fixture is refused with the numbers.

**The first measurement, taken.** The stored reading first loses a line at **0.10%** of the pixels
flipped: at 0.05% both readings are 8/8, and at 0.20% the page still reads but with junk tokens.

**The measurement.** The clean page's eight lines are the reference; each reading is scored per line
and by characters and words, in the manner of `ocr_quality_test`.

| pixels flipped | as stored | `--ocr-despeckle` | the pass's gain |
|---|---|---|---|
| 0.05% | 8/8, 100.0% | 8/8, 100.0% | **0** |
| 0.10% | 7/8, 98.5% | 7/8, 98.5% | **0** |
| 0.15% | 6/8, 96.9% | 6/8, 96.9% | **0** |
| 0.20% | 6/8, 95.4% | 6/8, 95.4% | **0** |

The lost lines and the readings are **identical in both runs at every density**. The specks turn the
line `From: ACME Supplies` into `From: ACME Supplies ;`, and at 0.15% and above `Invoice 12345` into
`Invoice 12345 .`. The junk survives the pass in both.

**Why the gain is zero.** The pass replaces a dark speck only when all eight of its neighbours are
light, and a light one only when all eight are dark. A speck that changes a line touches ink — that
is what makes Tesseract read it as punctuation — so the rule leaves it. The specks the rule does
remove sit in whitespace, where recognition already ignores them. On a bilevel page the pass is
inert: its measured gain on `fax_scan.png` (54.2% → 75.0%) came from a **grey** page, where the noise
changed what binarisation saw.

**The refusal.** The exit check said that if no density gave the pass a measurable gain, the fixture
is refused with the numbers. It is: no floor is recorded, no fixture is committed, and the generator
was removed. The cycle is the measurement. The suite stays at **1,528** tests.

**What is left.** The pass's rule is the blocker, not the fixture. A rule that replaces a speck one or
two pixels from ink, or a hole inside a stroke, would have something to recover on this page (`;`,
`:`, `.`); it would need its own first measurement — the clean page's 8/8 and this page's 6/8 — and a
floor that no clean page falls below.

## C243 — the German read in CI (2026-12-10)

**Why.** The German test is the only one that reads with a model other than English. It skipped on
every machine that had no `deu.traineddata`, so no gate ever ran it. The plan's Deferred list named
this line, and v0.3.0 shipped with the skip.

**First measurement.** The test's own skip line, and the local run of the test with
`TESSDATA_PREFIX=/tmp/c243-tessdata` (the pinned `deu` copy and `eng`): it must print the five German
lines and pass, not skip.

**Exit check.** The workflow installs the pinned model before the suite, and the test reads the page
in CI. The pinned file is the one the plan names: `tessdata_fast` at commit
`923915d4ced2a7235221788285785a29c4a42d4a`, `deu` with sha256
`19d219bbb6672c869d20a9636c6816a81eb9a71796cb93ebe0cb1530e2cdb22d`, written into the directory that
holds `eng.traineddata`.

**The measurement, taken.** The first local run with the model passed in **1.04 s** — too fast for a
read, and the `--nocapture` run printed the skip line. The cause: Tesseract's exit warnings name the
loaded file (`…deu.traineddatastm-word-dawg`), and the skip check looked for the name alone. It fired
on success. **The German floor had never run on any machine that had the model**, this one included.

**The fix.** The skip now keys on the **failure**: a non-zero exit whose message names the file. A
success is read; any other failure fails the test. With the model, the read takes **23 s** at
`OMP_THREAD_LIMIT` unset and passes; without it, the test skips in 0.25 s.

**The workflow.** `.github/workflows/test.yml` gained **The pinned German OCR data** before the
suite: it downloads the commit, checks the sha256, and copies `deu.traineddata` beside
`eng.traineddata`. Nothing runs it yet; the gates run on the owner's push.

**Checks.** The test passes with the model and skips without it; `cargo fmt` clean. The suite count
moves to **1,531** with C244's tests.

## C244 — the fax polarity and the small-ink rule (2026-12-10)

**Why.** C242 refused the noisy page because the pass gained nothing at any density. Its record named
the rule as the blocker: a speck that touches ink survives the eight-neighbour rule. This cycle
reopens the fixture with a rule for that speck.

**First measurement.** The clean page's stored reading, on the **same page pixels** the noise is
added to: 8/8 at 100.0%. The noisy page at 0.15%: 6/8 at 96.9%. The pass must recover the two lines
and lose nothing on the clean page.

**The measurement, taken (first attempt).** The small-ink rule was added — a dark component of one or
two pixels, 4-connected, is a drop, not a mark — and the noisy page still read 6/8, identical to
stored. The PNG of the same page read **8/8** with the pass. The PDF did not. That difference is the
real defect.

**The cause.** The fax stream is written with one as the paper, and its image dictionary had no
`/Decode [1 0]`. PDF reads a zero sample as black, so the page reached OCR as **white ink on a black
sheet**: `pdftoppm` renders it with a **0.995** dark share, and `pdfimages` extracts the exact
inverse of the page. Tesseract inverts such a page again and reads it, so every fax reading since C240
passed — but the despeckle pass and the skew estimate saw the wrong pixels, which is why the pass
could not clean the page.

**The fixes.** `make_fax_page.fax_image` now writes `/Decode [1 0]`; the parser honours a `/Decode`
array whose first value is larger than the second and inverts the decoded samples. Both fax fixtures
are regenerated: the page renders with a **0.005** dark share.

**The rule.** `remove_small_ink` paints a 4-connected dark component of at most **2** pixels white.
It acts only where the page is two-tone around the blob (no sample between 55 and 200), so a
photograph's grain stays as it was. A full stop is five to six pixels and the dot on an `i` is a
dozen, so the rule cannot eat a glyph; a diagonal stroke at 200 dpi is four-connected.

**The result.**

| page | as stored | `--ocr-despeckle` |
|---|---|---|
| clean 200 dpi G3 | 8/8, 100.0% / 100.0% | 8/8, 100.0% / 100.0% |
| noisy 200 dpi G3, 0.15% | 6/8, 96.9% / 91.3% | **8/8, 100.0% / 100.0%** |

The gain is **two lines, +3.1 character points, +8.7 word points**. `From: ACME Supplies ;` and
`Invoice 12345 .` come back without the junk.

**The floor.** `a_noisy_200_dpi_g3_page_is_cleaned_by_the_pass` in `ocr_quality_test.rs` reads the
fixture both ways, pins the despeckled reading at **0.98 / 0.98**, requires a gain of at least one
line, and fails if the stored reading reaches 99.5% — that means the noise no longer tests the pass.
The unit tests pin the rule: a speck touching a bar's corner goes, a period-sized blob stays, a
grainy patch stays.

**Checks.** `ocr_quality_test`: the clean test **1 passed** (8/8 both ways, gain 0); the noisy test
**1 passed** (6/8 → 8/8). `pdf-parser`: **all targets passed**. `ocr-engine` unit tests: **22
passed**. `cargo fmt` clean. The suite holds **1,531** tests.

## C245 — the skewed fax page (2026-12-10)

**Why.** C240's fax page is straight. A fax is a sheet put on a platen by hand, and the pass that
turns a page flat (`--ocr-deskew`) was measured on a **grey** scan at 10° (`invoice_scan_skewed.png`),
not on the bilevel page a fax carries.

**First measurement.** The clean fax page reads 8/8 at 100.0%. The new page is that page turned,
resampled and thresholded to one bit, then encoded as Group 3 with the inversion declared. The turn
must cost the stored reading a line, and the pass must recover it.

**Exit check.** A floor for both readings and a gain per line, or a refusal with the numbers. The
same page, as stored and deskewed, is the measurement.

**The measurement.** The generator (`make_skewed_fax_page.py`) turned the page by 0.8°, 1.0° and
1.5° clockwise about its centre, on white paper.

| turn | as stored | `--ocr-deskew` |
|---|---|---|
| 0.8° | 8/8, 100.0% | **4 lines, merged**: `From: ACME suppliesDate: 10 December 2026Pages: 1` |
| 1.0° | 8/8, 100.0% | **4 lines, merged**: `pages: 1To: City LibraryDate: 10 December 2026From: ACME supplies` |
| 1.5° | 7/8, `FAX` lost, `ee` | **5 lines, merged**: `To: City LibraryFrom: ACME supplies` |

The stored reading holds the page at 1.0° or less; the pass does not. At **1.0°** the debug log says
`page 1 is 8.75 degrees askew; turned flat` — the estimator over-reads the turn nearly ninefold, and
the page is turned past flat until its lines run together.

**Why.** The estimator reports 8.75° on a page turned 1.0°. The grey scan's 10° is read correctly, so
the failure is in the small-angle end on a bilevel page, where every glyph edge is a hard vertical run
and the projection profile has one shallow peak. The turn is not a fixture's problem: it is the
estimator's.

**The refusal.** No fixture is committed, no floor is recorded, and the generator is removed, as
C242's was. The cycle is the measurement and the defect it names. `--ocr-deskew` is unchanged.

**What is left.** The estimator's small-angle reading on a bilevel page — 1.0° must come back as 1.0°
before a fax skew fixture can test the pass. The measurement is here: 8.75° for a 1.0° turn.

## C246 — the French scan (2026-12-11)

**Why.** The Deferred list named the remaining non-English coverage beyond the German scan. C243 moved
that read into CI and C245 refused the skewed fax page; the third language was still open. A language
model decides words an English model already reads, so the cycle has to say which words, by number.

**First measurement.** `fra.traineddata` from the pinned `tessdata_fast` commit the `eng` action names,
`923915d4ced2a7235221788285785a29c4a42d4a`, sha256
`ced037562e8c80c13122dece28dd477d399af80911a28791a66a63ac1e3445ca`, **1,130,365 bytes**. The page is
the German scan's 620 × 350, 150 dpi frame, drawn by `make_french_scan.py`, with five lines:
`SOCIÉTÉ DUPONT`, `Facture n° 2026-0142`, `Montant total 1 234,56 €`, `12 rue de la Paix, 75002
Paris`, `Merci pour votre confiance.`

**The census.** The same page read with each model, scored per exact line and by characters and words.

| reading | exact lines | characters | words |
|---|---|---|---|
| `--ocr-lang fra` | **4/5** | **99.2%** | **95.2%** |
| `--ocr-lang eng` | 3/5 | 97.5% | 90.5% |

The model decides the title: `fra` reads `SOCIÉTÉ DUPONT`, `eng` reads `SOCIETE DUPONT`. Both read
`Merci pour votre confiance` without the full stop; that is the one lost mark, and no line is lost.

**The floor.** `a_french_scan_is_read_with_the_french_model` in `cli_test.rs` needs at least **4 of 5**
lines exactly, the two decisive phrases (`société`, `merci pour votre confiance`), and the scan's own
297.6 × 168 point page. When the run fails naming `fra.traineddata`, the test names the install routes
(`tesseract-ocr-fra`, `tesseract-lang`, `TESSDATA_PREFIX`) and skips; any other failure fails the test.
That is the rule the German test uses, keyed on the failure rather than on the file name.

**CI.** One step now fetches `deu` and `fra` from the commit the `eng` action names, checks each
sha256, installs both beside `eng`, and requires `tesseract --list-langs` to list each. The proof step
runs both floors with `--nocapture` and fails on any `skipped the …` line.

**Checks.** The suite holds **1,532** tests, 157 of them end-to-end in `cli_test`. Locally, with the
three models in one directory: both floors read (`2 passed`, 1.6 s, no skip line); with an empty
directory the French test skips and names `fra.traineddata`.

## C247 — the estimator's small-angle reading (2026-12-11)

**Why.** C245 named the defect and refused its fixture: a 200 dpi bilevel fax page turned 1.0° was
read as **8.75°**, and `--ocr-deskew` turned it past flat until its header lines merged.

**The cause, measured.** The estimate keeps a 400,000-point budget by stepping over the pixel grid —
every ninth pixel of the fax page — and those points land on ink at a fixed period. That period
beats against the shear: at 8.75° the sampled ink lines up again and the score is highest, on the
straight page as well as the turned one. A score curve per candidate angle showed the false peak at
+8.75° (7.7–9.8e3) against 5.7e3 at the page's own 1.0° turn; the twin at −8.25° is the same pattern
mirrored.

**The fix.** The budget now steps through the **ink**, not the grid: the ink is collected in scan
order and every n-th point is kept (n = 1 under 400,000, so no small page changes). The points keep
the page's own columns, so no period is left to beat with. `MAX_POINTS` is the budget.

**The measurement.** The estimator, before and after, on the same page turned in the generator:

| turn | before | after |
|---|---|---|
| 0.0° | 0.00 | 0.00 |
| 0.8° | 8.75 | 0.75 |
| 1.0° | 8.75 | **1.00** |
| 1.5° | 8.75 | 1.50 |
| 2.0° | — | 2.00 |
| 4.0° | 8.75 | 4.00 |
| 10.0° | 8.75 | 10.00 |

The 620 × 350 grey scan at 10° read 10.00 before the change too: its grid step was 1, so its
sampling had no period. That is why only the 200 dpi page failed.

**The fixture.** `test-data/fax_200dpi_g3_skewed.pdf` from `make_skewed_fax_page.py`: the clean fax
page turned 1.0° clockwise about its centre, thresholded to one bit, and written as Group 3 with
`/Decode [1 0]`. `fax_200dpi_g3_skewed.json` carries `skew_degrees: 1.0` and the page's eight lines.

**The reading, through the CLI** (`OMP_THREAD_LIMIT=1`):

| reading | exact lines | characters | words |
|---|---|---|---|
| as stored | 8/8 | 100.0% | 100.0% |
| `--ocr-deskew` | **8/8** | **100.0%** | **100.0%** |

The log names **1.00 degrees askew**. C245's log named 8.75, and its deskewed read was 4 merged
lines.

**The floor.** `a_slightly_turned_fax_page_is_read_and_turned_flat` in `ocr_quality_test.rs`: the
manifest's turn is 1.0; the deskewed page holds the fax floor (0.98 / 0.98), loses no line against
the stored reading, keeps the A4 595.44 × 842.04 page, and the logged angle is within 0.5° of 1.0.
The logged angle is the direct guard: 8.75 fails it, and so does a pass that turns by a reading
that is not the page's turn.

**What the pass does at the neighbouring turns.** Exact lines of 8, both readings:

| turn | stored | deskewed |
|---|---|---|
| 0.5° | 8 | 8 |
| 0.8° | 8 | 6 |
| 1.0° | 8 | **8** |
| 1.2° | 6 | 6 |
| 1.5° | 6 | 6 |
| 2.0° | 6 | **8** |

At 2.0° the pass gains two lines. At 0.8°, 1.2° and 1.5° the merge that the turn costs stays merged:
resampling a 34 px line by a degree gives back about what it costs. That is the pass's limit on this
page, not the estimate's — every angle above is read to within 0.25°. The fixture is the 1.0° page
because that is the case C245 measured and the one where the pass holds all eight lines.

**Checks.** `ocr_quality_test`: **8 passed**, including the two fax floors and the new one. `cli_test`:
`a_skewed_scan_is_turned_flat_and_read` and `a_straight_page_is_left_alone_by_deskew` **1 passed**
each. `ocr-engine` unit tests: **22 passed**. `cargo clippy -- -D warnings` and `cargo fmt --check`
clean. The suite holds **1,533** tests.

## C248 — the deskew's neighbouring turns, the guard and the cost (2026-12-11)

**Why.** C247 fixed the estimator's small-angle reading and left one number open: at 0.8, 1.2 and
1.5 degrees the pass read no better than the stored page, and the gain appeared only at 2.0. The
ranked follow-up list made that gap the first item.

**First measurement.** The neighbouring turns re-read through the CLI at 0.8, 1.0, 1.2, 1.5 and
2.0 degrees, with the recognised **items** printed beside each count, not only the count.

**The measurement.** Exact lines of 8, and what the deskewed reading's items are:

| turn | stored | deskewed | the deskewed items |
|---|---|---|---|
| 0.8° | 8 | 6 | `To: City Library From: ACME Supplies` — two lines, one item |
| 1.0° | 8 | 8 | all eight separate |
| 1.2° | 6 | 6 | `Date: 10 December 2026 Pages: 1` — two lines, one item |
| 1.5° | 6 | 6 | `Date: 10 December 2026 Pages: 1` — two lines, one item |
| 2.0° | 6 | **8** | all eight separate, 100.0% / 100.0% |

**The cause, measured.** Three checks rule out the estimator and the resampler. (1) The logged
angles are the page's turns: 0.75, 1.00, 1.25, 1.50 and 2.00 degrees. (2) The deskewed PNG the
pipeline hands Tesseract, read by the `tesseract` command alone, is **8/8**; so is the same page
rotated in float arithmetic by the crate's own bilinear sampler, at every angle above. (3) The
engine hands back **eight separate line boxes** for that PNG. The merge is the layout's
paragraphing: `paragraphs_in` ends a paragraph where a short line is followed by a full one, and
`full_width` is measured against the leaf the page is cut into. The deskew moves every box by under
a point — `From: ACME Supplies` reads 182.88 pt wide as stored and 183.24 pt deskewed — and that is
enough to flip the test and join the two lines. No word is lost at any angle; the joined item
carries both lines' words.

**Correction, C249.** The cause named above is wrong. C249 rebuilt the same two lines with the
sizes the recogniser reported and the join is `size_changed`, not `full_width`: the 2-degree
page's `To:` and `From:` read **11.520 and 11.808 pt** as stored (0.288 apart, under the half
point that test breaks at) and **12.384 and 13.536 pt** deskewed (1.152 apart), for the same
12.24 pt type. The deskew does not move the type; it moves the box the height was measured in, and
the size read from that box follows. The box widths recorded above stay as they were measured
(182.88 → 183.24 pt) — they are not what decides the join. C249 (below) also measured the rule this
cycle names and refused it; C252 then built the same rule in its leading form (0.4 em) and refused
it too, on six documents.

**The decision.** No build. The fix is a paragraph rule (two OCR lines more than 0.6 em apart are
two paragraphs), which is a page-layout change, not a deskew change: it must be judged by the
62-document ratchet, and this cycle does not carry that run. The estimate and the rotation are
right; the merged item is a reading a corpus cycle has to accept or refuse. The next step is named,
not guessed. *C249 ran it, and C252 ran its leading form: both were refused, and the numbers are
in those cycles, not here.*

**The 2.0° fixture.** `fax_200dpi_g3_skewed_2.pdf` from `make_skewed_fax_page.py`, the same page
turned 2.0 degrees and written the same way (Group 3, `/Decode [1 0]`). The pass gains its two lost
lines: as stored 6/8 at 97.7% / 95.7%, deskewed **8/8 at 100.0% / 100.0%**, logged 2.00 degrees.
`a_two_degree_fax_page_gains_its_lines_back` pins the logged angle and the character gain; C253
re-pinned it from exact lines to characters, because the line gap is the instability C249 measured.

**The Tesseract-free guard.** The generator now writes the page's own bilevel PNG beside the PDF.
`a_bilevel_fax_turned_one_degree_is_read_as_one` in `preprocess.rs` reads it through `skew_angle`
and requires 1.0 ± 0.5 degrees — the C245 defect in a build with no recogniser, no CLI and no PDF.
Its comment also states why the page is large enough for a grid step to drop pixels, which is what
the defect needed; a smaller fixture would still catch a wrong angle but not the budget. With the
old grid stepping re-applied in place, that test, in a build
with no `ocr` feature, reads the page as **9.50 degrees** and fails; restored, it passes.
The 1.0 PDF regenerates byte-identical (md5 `cd018c70266e6157b6944ddb1ca79fdb`).

**The cost.** `the_estimator_costs_what_it_costs_on_a_fax_page` is ignored by default so the gate
does not carry a timing; run in release, it printed **303 ms** (1.00 degrees) for the 1654 × 2339
page. The turn itself was not timed here.

**The list's other items, answered.** The angle is **not** published in the JSON: Docling's page
object has `page_no` and `size` and no field for an OCR reading, so a new key would be a
non-standard field the oracle does not model. The debug line `page 1 is 1.00 degrees askew; turned
flat` stays the record. The archives keep **English only**: every package carries `eng`, the other
models stay the host's, and a missing one exits 1 naming the install routes (C244). The `.doc`
metafiles, the Windows leg and signing, and model-based layout stay where the plan already puts
them: blocked or deferred, with their reasons.

**Checks.** `ocr_quality_test`: **9 passed**, including the 1.0 and 2.0 degree floors.
`pdfextractor-ocr-engine --lib preprocess::`: **11 passed, 1 ignored**, with and without default
features. `cargo clippy --all-targets -D warnings` clean with and without the feature (the bench's
`drop` of a type with no `Drop` in the no-feature build is now `black_box(engine)`). `cargo build`
clean after the version bump. The suite holds **1,536** tests.

## C249 — the paragraph rule behind the sub-point merge (2026-12-11)

**Why.** C248 named the fix — a paragraph rule — and did not run it. The ranked follow-up list
made it the third item.

**First measurement.** The two merged lines rebuilt through the layout with the box sizes
Tesseract reported, so the rule could be named before it was measured.

**C248's cause corrected.** The merge is not `full_width`. It is `size_changed`, the half-point test
on the size the recogniser estimates from a box's height: on the 2-degree page `To:` and `From:`
read **11.520 and 11.808 pt** as stored (0.288 apart, one paragraph) and **12.384 and 13.536 pt**
deskewed (1.152 apart, two items), for the same 12.24 pt type. The deskew does not move the type;
it moves the box the height was measured in.

**Two rules built, both refused.**

- Split any two short lines at one edge: the stored page then reads 8/8 as well as the deskewed
  one, so `a_two_degree_fax_page_gains_its_lines_back` fails (`the turn gained no line: as stored
  8/8, deskewed 8/8`), and the ratchet has **7 documents worse** — `tracemonkey` rows only ours
  **97 → 536**, `math_gan` `list_item` agreed **40 → 9**.
- A 10% size tolerance: the deskewed page merges to 6/8 like the stored one, so the same test
  fails.

**What that means.** C248's line gain *is* this instability: at 2.0 degrees the two readings report
different size estimates, and only the deskewed one separates the lines. What the pass earns
reliably on the page is characters — 97.7% → **100.0%**, the spurious `ee` the stored reading
invents. Refused; the line gain stayed as C248 pinned it until **C253**, where the owner re-pinned
it on characters so that a stability rule can land later.

**What landed instead (item 6).** Two tests in `crates/layout/src/lib.rs`:
`a_sub_point_box_move_does_not_repartition_the_page` (the fax header's four lines each moved by
±0.4 pt read the same items, words and labels) and
`a_size_estimated_from_a_box_splits_two_short_lines`, which pins the defect with both size pairs
and fails by name when a rule lands.

**Checks.** layout **82 passed** (6 doc-tests), `cargo fmt --all --check` clean, `clippy -p
pdfextractor-layout --all-targets -D warnings` clean, corpus ratchet **16 passed**,
`ocr_quality_test` **9 passed**. Suite **1,538**.

## C250 — the deskew estimate's search (2026-12-11)

**Why.** C248 recorded the estimate at 303 ms and left the whole pass untimed; the follow-up list
made a coarse-then-fine search the seventh item.

**The build.** The same ±12° range, swept at one degree, then refined at the quarter degree the
answer is reported on, so the scoring loop is untouched and every coarse candidate is a fine one.
97 candidates become **34**.

**The measurement**, nine runs a stage, median, release, 1654 × 2339 fax page, the two searches
built from the same tree:

| stage | 97 candidates | 34 candidates |
|---|---|---|
| decode | 15.3 ms | 15.3 ms |
| estimate | **53.0 ms** | **23.7 ms** |
| turn and encode | 292.2 ms | 286.9 ms |
| whole pass | **365.7 ms** | **338.4 ms** |

The estimate falls **29.3 ms (−55%)** and the pass **27.3 ms (−7.5%)**. The turn and its encode are
about **85% of the pass**, which is why the search's share is small there. The earlier 244–295 ms
range was one run per variant and did not separate the turn; this supersedes it. *C254 cut the
search back to one sweep: see below.*

**The readings are unchanged, exactly:** both searches return **1.00 degree** on the page, and the
deskewed 2.0° PDF's eight items are byte-identical under the two builds (`diff` empty). The bars
read `0, 2, −4.25, 5.75, 10` on both; the OCR suite's fax tests stay 8/8 at 100.0%.

**Checks.** `pdfextractor-ocr-engine`: **23 passed, 1 ignored**, and **11 passed, 1 ignored**
without default features; `cargo fmt --all --check` and `clippy --all-targets -D warnings` clean;
`ocr_quality_test` **9 passed**.

## C251 — fixture manifests by rule, the deskewed page in the corpus, and `deu`/`fra` (2026-12-11)

**Why.** Items 4 and 5 of the list, and the decision item 8 named.

**Manifests by rule.** A fixture's ground truth now lives in `test-data/manifests/`, which the
ignore rules do not reach: the four fax manifests moved there, the three generators write there,
and `/test-data/*.json` no longer needs a `!` exception per file, so a new manifest needs no
`git add -f`. `tokenizer-mini.json` keeps its exception because it is a vocabulary, not a
document's manifest. `scripts/fixture-owners.tsv` names `crates/cli/tests/ocr_quality_test.rs` as
their owner.

**The deskewed page in the OCR ratchet.** The photographed corpus's ninth page is
`fax_200dpi_g3_skewed_2.pdf`, read with `--ocr always --ocr-deskew`; the manifest carries its
`path`, `args` and `mimetype`, and its eight lines are ground truth. The page prints **8/8 at
100.0% / 100.0%** and the aggregate is **99.5% / 98.5% over 9 pages** (floor 96 / 92), so a deskew
regression now moves a corpus number and not only the fax test. `make_photo_corpus.py` writes the
entry, so regeneration keeps it.

**`deu`/`fra` for the archives: decided, English only.** The archive's `eng.traineddata` is
**4.1 MB**; `deu` is **1.5 MB** and `fra` **1.1 MB**, so shipping both adds **2.6 MB to each
artifact**. No package's test reads either: the German scan is read in the gate from a pinned
model, and a missing model already exits 1 with the two install routes (C244, tested). The decision
is to keep the archives English-only rather than carry models a host install already proves. A
release that must read German or French out of the box reverses it by adding both files to the
pinned-tessdata action and to the bundle's `tessdata/`.

**Still blocked, unchanged.** The `.doc` metafiles need an EMF/WMF renderer that is in neither the
build nor CI; the Windows desktop test leg and code signing need a Windows host and signing
identities. Both stay under *Blocked*.

**Checks.** `ocr_quality_test` **9 passed** (79 s), `documentation_test` green at **1,538**,
`cargo fmt --all --check` and `clippy -p pdfextractor-cli --tests --features ocr -D warnings`
clean, and `git check-ignore` answers "not ignored" for all four manifests.

## C252 — the leading rule for two OCR labels (2026-12-11)

**Why.** C249 refused "split any two short lines" and named the rule C248 had proposed, a leading
between the two lines. The owner asked for that rule, gated on the 62-document ratchet.

**The rule built.** In `paragraphs_in`: two lines that both stop short of the leaf's right edge, with
a leading above **0.4 em**, are two items (`stacked_labels`). The constant sits between a
paragraph's 0.2 em leading and the fax page's 0.52 em label gap, so a sub-point box move keeps the
pair on the same side of it.

**What it read.** The CLI over the generated turns, stored and deskewed:

| turn | stored | deskewed | the deskewed join |
|---|---|---|---|
| 0.8° | 8/8 | **8/8** | — |
| 1.0° | 8/8 | 8/8 | — |
| 1.2° | 8/8 | **6/8** | `Date: 10 December 2026 Pages: 1` |
| 1.5° | 8/8 | **6/8** | `Date: 10 December 2026 Pages: 1` |
| 2.0° | 8/8 | 8/8 | — |

The rule reaches 0.8° and leaves 1.2° and 1.5° where they were: on those deskewed readings the
`Date`/`Pages` gap is under 0.4 em, and a lower threshold would move into ordinary leading.

**The gate refused it — 6 documents worse.** `arxiv_attention` rows that differ 87 → 91, only ours
67 → 72; `irs_f1040` differs 78 → 87, only ours 20 → 21, reading order 96.733% → 96.555%, `text`
agreed **315 → 295** of 457, form lines 29 rows / 359 items → 31 / 380; `math_batchnorm` 98 → 99 /
73 → 74; `math_gan` 48 → 52 / 79 → 91; `math_layernorm` 78 → 86 / 77 → 110; `math_seq2seq` 80 →
102 / 58 → 75, `formula` agreed 8 → 7. Headings held at 227 of 234.

**Refused and reverted byte-identical.** The layout cannot tell a column of OCR labels from a
form's rows: both are short lines on a wide leading, and the band that reads the fax page splits
`irs_f1040`'s form. C249's pin stays the record of the defect; the estimate's instability is not
reachable from the page geometry this reading has.

**Checks.** layout **82 passed**; `corpus_report_test` **16 passed** after the revert; the rule's own
build failed it by name, which is the gate working.

## C253 — the 2-degree gain re-pinned on characters (2026-12-11)

**Why.** C249 showed the 6/8 against 8/8 is the recogniser's size estimate moving with the box, so
the only part of that gain a stability rule leaves is the characters. C252's rule would have read
the stored page 8/8 and failed the old pin, which is why the pin had to change before any rule can
land.

**The change.** `a_two_degree_fax_page_gains_its_lines_back` asserts
`deskewed.characters > stored.characters + 0.01` instead of `deskewed.exact > stored.exact`. The
exact counts stay in the printed table — 6/8 stored, 8/8 deskewed — and the test's doc says why.
The deskewed reading keeps its `FAX_FLOOR` (98% characters and words).

**What it holds now.** Stored **97.7% / 95.7%** with the spurious `ee` beside `fax`, deskewed
**100.0% / 100.0%**: a margin of 2.3 character points. A paragraph rule that separates the pair on
the stored page no longer fails this test; losing the `ee` gain, or the clean deskewed reading,
does.

**Checks.** `ocr_quality_test` **9 passed** (112 s): the 1.0° page reads 8/8 both ways, the 2.0° page
6/8 at 97.7% stored and 8/8 at 100.0% deskewed, aggregate **99.5% / 98.5%** over 9 pages.

## C254 — the search cut back to one sweep (2026-12-11)

**Why.** C250's coarse-then-fine search saved the estimate, but the pass kept the turn's 290 ms; the
owner asked for one sweep again, with every angle unchanged.

**What changed.** `SKEW_COARSE_STEP` and the refinement loop are gone: one quarter-degree sweep over
±12 degrees, scored in place. The estimator's own doc says so.

**The measurement** (nine runs, median, release, the same 1654 × 2339 page):

| stage | one sweep | coarse then fine (C250) |
|---|---|---|
| decode | 15.2 ms | 15.3 ms |
| estimate | **50.6 ms** | **23.7 ms** |
| turn and encode | 289.7 ms | 286.9 ms |
| whole pass | **371.7 ms** | **338.4 ms** |

The coarse search was **33.3 ms of the pass (−9%)**, and all of it is the estimate's share: the turn
did not move. Cutting it buys one rule fewer and pays about 33 ms a page.

**Every angle is the same.** `skew_angle` reads **1.00°** on the page, the bars read
`0, 2, −4.25, 5.75, 10`, and `ocr_quality_test` is **9 passed**: the 1.0° page 8/8 both ways, the
2.0° page 6/8 at 97.7% stored and 8/8 at 100.0% deskewed, aggregate 99.5% / 98.5%.

**Checks.** `preprocess::` **11 passed, 1 ignored**; `cargo fmt --all --check` and
`clippy --all-targets -D warnings` clean.

**Review cuts (2026-12-11).** A fresh read of the whole deskew change cut what repetition had
added, with no behaviour change: the 2.0 degree page no longer writes a bilevel PNG that nothing
reads; the point budget is one `step_by` instead of a `retain` with a counter; the ink-budget
reason lives in the module note rather than in three places; and the guard no longer asserts on
`MAX_POINTS` — its own comment states the page size the defect needs. The fixtures and manifests
still regenerate byte-identical.
