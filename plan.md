# Plan: rounds 4, 5 and 6 — the fields Docling publishes and we do not hold, A3's denominator, the costs still open, and the column model

*Written 2026-12-07, no cycle started. Round 5 (C128–C142) and round 6 (C143–C153) ran on this
plan and closed on 2026-12-08. Rounds 5 to 11 (C128–C235) are kept as they were run in
[docs/history/plan-2026-12-11-rounds-5-11.md](docs/history/plan-2026-12-11-rounds-5-11.md); round
12 (C237–) and the cycles since it are below. Round 3 — the two debts round 2 left, cycles C106–C111 —
is kept unchanged in [docs/history/plan-2026-12-07-round3.md](docs/history/plan-2026-12-07-round3.md);
round 2 (C89–C105) in [docs/history/plan-2026-12-07.md](docs/history/plan-2026-12-07.md); round 1
in [docs/history/plan-2026-12-06.md](docs/history/plan-2026-12-06.md) and the finishing round
before it in [docs/history/plan-2026-11-19.md](docs/history/plan-2026-11-19.md). The monitor is
[progress.md](progress.md).*

## Where the record stands

A Rust workspace (28 crates) that converts PDF, DOCX, legacy `.doc`, ODT/ODS/ODP, EPUB, e-mail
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

## Suite facts (held by `documentation_test` and `suite_facts_test`)

The workspace's minimum Rust is 1.92 (`rust-version` in `Cargo.toml`); the toolchain it is built
with is pinned at 1.99.0 in `rust-toolchain.toml`, and README states both.

The workspace builds with zero warnings, and the suite holds 1,642 tests on Linux (`cargo test --workspace -- --list`; Windows lists fewer, `job_test` being Unix-only). The count is held by `suite_facts_test`, beside `documentation_test`: listing the tests builds every target they are in, so that check runs in the full gate where the build is already paid, and the documentation gate alone reads only the files.
A full-suite run also needs the `docling-core` oracle. `docling_core_accepts_our_documents`
fails rather than passing silently when no interpreter loads it: point `DOCLING_PY` at a
Python with `docling-core` installed (`~/.venvs/pdfextractor-docling/bin/python` on the
machine this was developed on), or opt out in so many words with `DOCLING_SKIP_ORACLE=1`
for a run that checks the schema alone. `scripts/test.sh --full` uses that venv when the
interpreter exists, and otherwise stops before compiling with the same two options; it
never opts out on the caller's behalf, so a gate that stops here reads as setup and not
as a regression.

There are 158 end-to-end tests in `cli_test` that run the built binary as a child process.
The golden binary `docling_golden_test` has forty-four tests in the binary: the corpus-wide conformance check, nineteen fixture checks, a version check, twenty-one comparison units and two acceptance tests.
62 real Docling conversions are committed under `test-data/golden/docling/`.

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
The test now named `a_two_degree_fax_page_is_clean_and_no_worse_when_deskewed` pins the logged
angle and the character gain; C253 re-pinned it from exact lines to characters, because the line
gap is the instability C249 measured.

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
  one, so the test then named `a_two_degree_fax_page_gains_its_lines_back` fails (`the turn gained
  no line: as stored 8/8, deskewed 8/8`), and the ratchet has **7 documents worse** — `tracemonkey` rows only ours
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

**The change.** The test asserts `deskewed.characters > stored.characters + 0.01` instead of
`deskewed.exact > stored.exact`. The
exact counts stay in the printed table — 6/8 stored, 8/8 deskewed — and the test's doc says why.
The deskewed reading keeps its `FAX_FLOOR` (98% characters and words).

**What it holds now.** Stored **97.7% / 95.7%** with the spurious `ee` beside `fax`, deskewed
**100.0% / 100.0%**: a margin of 2.3 character points. A paragraph rule that separates the pair on
the stored page no longer fails this test; losing the `ee` gain, or the clean deskewed reading,
does.

**Checks.** `ocr_quality_test` **9 passed** (112 s): the 1.0° page reads 8/8 both ways, the 2.0° page
6/8 at 97.7% stored and 8/8 at 100.0% deskewed, aggregate **99.5% / 98.5%** over 9 pages.

**Re-pinned again (C260).** The one-point gain is no longer held. The test asks the deskewed page
to be clean (it holds `FAX_FLOOR`) and no worse than the stored page in characters and words. A
later reading that removes the stored page's `ee` improves the stored reading and still passes;
losing a character or a word to the turn fails.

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

## C255 — the OCR source flag, and the leading rule scoped to it (2026-12-11)

**Why.** C252 built the leading rule and the ratchet refused it: a form's caption rows are short
lines on the same leading as a column of OCR labels, and the page's geometry cannot tell them
apart. C249 had already shown what the rule is for is OCR's: the recogniser measures each line's
size from the box it drew, and the deskew moves that box. C255 gives the layout the one fact the
rule was missing — which lines the recogniser read.

**What changed.** `Span` carries `ocr: bool`, threaded through `Cell`, `Run` and `LogicalLine`. The
pipeline sets it on every span OCR produced and clears it on a text layer's own spans.
`stacked_labels`: two short OCR lines at one left edge with at least `SHORT_LINE_GAP` (0.4 em) of
leading between them are two items, whatever their estimated sizes say. A line that runs to the
leaf's edge is a wrapped line, not a label, and the rule leaves it.

**Measured on the five turns** (`--ocr always`, stored against `--ocr-deskew`):

| turn | as stored | deskewed | before the rule |
|---|---|---|---|
| 0.8° | 8/8, 100.0% / 100.0% | **8/8**, 100.0% / 100.0% | deskewed 6/8, the two labels joined |
| 1.0° | 8/8, 100.0% / 100.0% | 8/8, 100.0% / 100.0% | unchanged |
| 1.2° | **8/8**, 96.9% / 95.7% (`———` beside `fax`) | 6/8, 100.0% / 100.0% | stored 6/8 |
| 1.5° | **8/8**, 97.7% / 95.7% (`ee` beside `fax`) | 6/8, 100.0% / 100.0% | stored 6/8 |
| 2.0° | **8/8**, 97.7% / 95.7% (`ee`) | 8/8, 100.0% / 100.0% | stored 6/8, deskewed 8/8 |

The 1.2 and 1.5 degree pages keep a joined pair when deskewed because `Date` and `Pages` stand
under 0.4 em apart there — C252's measurement, unchanged. The stored readings now separate the
labels, so the 2.0 degree gain is still the character gain C253 pins: 97.7% → 100.0%.

**The plumbing's price, measured with the rule off.** The flag alone is four fields (`Span`,
`Cell`, `Run`, `LogicalLine`), three setters in `crates/pipeline/src/lib.rs` — line 1230 and line
3355 mark the two OCR lanes, line 1025 clears a text layer's own spans — one line in a test's span
builder, and the one propagation line: **about 20 lines in four files**, no dependency, one byte
per span. With `stacked_labels` disabled and nothing else changed, `corpus_report_test` is **16
passed** in 26.9 s and prints the numbers it printed before the flag: **1,726 pairs, 341 contained,
485 only the reference's, 85 placed**, headings **227 of 234**. The flag costs the corpus nothing;
what it enables is the only thing that can.

**The corpus does not move.** `corpus_report_test` **16 passed** with the baseline unchanged: no
document the ratchet converts is read through OCR's layout, so the rule is only the scan's. Every
count the run prints is the one it printed before C255 (1,726 pairs, 341 contained, 485 only the
reference's, 85 placed, headings 227 of 234).

**Checks.** layout **83 passed**; `real_corpus_test` **6 passed**; `ocr_quality_test` **10 passed**
(121 s). The C249 pin keeps its non-OCR case and says so.

## C256 — the three neighbouring turns, pinned (2026-12-11)

**Why.** C248 measured 0.8, 1.2 and 1.5 degrees and C251 recorded them; no fixture held them, so a
later change could lose a word there silently.

**What changed.** `make_skewed_fax_page.py` writes `fax_200dpi_g3_skewed_08`, `_12` and `_15` with
their manifests; the 1.0 and 2.0 degree pages and the guard's PNG regenerate byte-identical.
`the_smaller_turns_read_their_recorded_lines` reads each as stored and deskewed and holds three
things: the logged angle is within half a degree of the page's turn; the exact-line counts are the
recorded ones — 8/8 and 8/8 at 0.8 degrees, 8/8 and **6/8** at 1.2 and 1.5, where `Date:` and
`Pages:` stand under 0.4 em apart; and the deskewed reading is not below the stored one by a
character or a word. A paragraph rule that separates that pair moves the 6, so the test fails by
name and the gain is recorded rather than passing silently.

**The readings.** 0.8°: 8/8 at 100.0% / 100.0% both ways. 1.2°: stored 8/8 at 96.9% / 95.7%,
deskewed 6/8 at 100.0% / 100.0%. 1.5°: stored 8/8 at 97.7% / 95.7%, deskewed 6/8 at 100.0% /
100.0%. The pass earns characters at both and no line; the test holds exactly that.

**Checks.** `ocr_quality_test` **10 passed**.

## C257 — the turn priced, and made cheaper (2026-12-11)

**Why.** C254 cut the estimate to one sweep and left the turn at 289.7 ms of a 371.7 ms pass: the
stage that dominates had never been split from the encode.

**The measurement.** Nine runs, median, release, the 1654 × 2339 page: decode **15.0 ms**,
estimate **50.6 ms**, turn **233.4 ms**, encode **5.3 ms**, whole pass **331.5–371.7 ms**. The turn
is 70–78% of the pass; the encode is 5 ms.

**The change.** `sample` takes the page's own pixels from the raw buffer — four reads and no
bounds test per neighbour — and only a pixel whose 2 × 2 cell leaves the page takes the old path.
The arithmetic is the loop's term for term.

**The gain.** Interleaved pairs on the same machine: turn **285.2 → 233.9 ms** and **391.5 →
261.1 ms** (−18% and −33% of the turn). The turned page's pixels hash
`dfd68dc377baabff` with both versions, so no reading changed.

**Checks.** `preprocess::` **23 passed, 1 ignored**; `ocr_quality_test` **10 passed** with every
reading unchanged; fmt and clippy clean.

## C258 — skipping the estimate on later pages, refused (2026-12-11, read-only)

**Why.** The estimate is 50.6 ms of the pass, paid on every page of a scan. A document whose first
page reads straight could skip it on the rest.

**What it would cost.** The pass cannot know a later page is straight, and a turned page loses the
gain it earns: after C255 the readings are 97.7% → 100.0% at 2.0 and 1.5 degrees and 96.9% →
100.0% at 1.2. The saving is 50.6 ms a page on the 331.5–371.7 ms pass — about 0.5 s on a ten-page
scan — and `--ocr-deskew` is off by default. Refused: a tenth of a second a page is not worth a
silently unturned page. No build.

## C259 — one scan in the Docling ratchet (2026-12-11, ran as C262)

**Why.** The Docling ratchet holds the 62 reference conversions; the scan is held by
`ocr_quality_test` and by the deskew guard, and no ratchet row covers a page with no text layer.

**What it needs.** A row the ratchet can compare: the fax page has no Docling reference, so the row
must hold our own reading (its eight items, labels and order) in the baseline. That regenerates
`compare-baseline.json`, which the repository's own rule leaves to the owner. **Ran as C262**
(below), with the owner's approval.

## C260 — the suite's pages read together, and the 2-degree pin made stable (2026-12-11)

**Why.** Two loose ends from C255 and C257: the photographed-corpus test ran its nine pages one
after another, and the 2-degree test still held a one-point gain, which a reading that improves the
stored page would fail.

**The suite.** The test reads up to four pages at a time and builds its report in manifest order.
Its own wall time fell **59.5 → 30.3 s** (two readers: 39.7 s) and the whole suite **111.4 →
104.5 s**, with every printed number identical.

**The pin.** `a_two_degree_fax_page_is_clean_and_no_worse_when_deskewed` now holds two things: the
deskewed page
is clean (`FAX_FLOOR`) and it is not below the stored page by a character or a word. The recorded
readings are unchanged — stored 97.7% / 95.7% with the `ee`, deskewed 100.0% / 100.0%, 8/8 both
ways — but the 1-point gain is no longer the test's subject. A stored reading that loses its `ee`
passes; a turn that loses a character or a word fails.

**Checks.** `ocr_quality_test` **10 passed** (111.8 s); fmt and clippy clean.

## C261 — the leading rule removed, the flag kept (2026-12-12)

**Why.** C255 landed `stacked_labels` together with the flag, but the request was the flag
only and the rule was not to be built yet. The rule is out of the tree; `Span.ocr` and its
threading stay as the plumbing a later rule needs.

**What changed.** `SHORT_LINE_GAP`, the `stacked_labels` term in the paragraph rule and its
unit test are removed. The flag is `Span.ocr` alone: set on the two OCR lanes and cleared on a
text layer's spans, four lines in two files. `Cell`, `Run` and `LogicalLine` no longer carry it;
threading it to a paragraph rule costs those three private fields and four propagation lines,
to add when a rule needs them.

**Measured without the rule** (`--ocr always`, stored against `--ocr-deskew`): 0.8° stored
8/8, deskewed 6/8; 1.0° 8/8 both ways; 1.2° and 1.5° 6/8 both ways; 2.0° stored 6/8 at
97.7% / 95.7%, deskewed 8/8 at 100.0% / 100.0%. The 2.0 degree test still holds its floor
and its no-worse pin.

**The review cuts.** The four unpushed commits were read again. `sample` builds its four weights
once and both paths use them; the corpus test no longer counts the reference words twice; the
split history points at C238 in `plan.md` rather than “below”.

**Checks.** layout **82 passed**; `ocr_quality_test` **10 passed** with the readings above;
`corpus_report_test` **16 passed** (27.2 s) with the baseline unchanged. The 0.3.3 notes and
changelog no longer describe the rule.

## C262 — the fax scan in the Docling ratchet (2026-12-12)

**Why.** C259 left the ratchet blind to a page with no text layer: the fax scan has no Docling
conversion, so no row could hold it. The owner approved the baseline change.

**What changed.** Our own reading of `fax_200dpi_g3_skewed_2.pdf`, made with `--ocr always
--ocr-deskew` (1 page of 595.44 × 842.04, 8 text items and 1 picture), is committed as
`test-data/golden/ours/fax_200dpi_g3_skewed_2.json`. The ratchet reads both reference folders, so
that file is the row's reference, and the test converts the fax apart from the corpus's `--ocr
never` run with the same two flags. Without English OCR data the row is left out and its baseline
entry kept, like a document only the missing bridge can read.

**The row.** 9 rows, **9 same**, 0 differ, 0 only ours, 0 only the reference's, agreement 1.000,
order 1.000 over 9 pairs, 1 page both sides. A reading that loses one of the eight lines or the
picture fails it.

**The baseline diff.** One new entry and the note that records the row's OCR exception; no other
document's numbers moved. The heading baseline gained the fax's own heading: **kept 1 of 1**.

**The run.** **62** document(s) compared (61 before), 160 rows paired by position, order over
**1,735** matched blocks (1,726 + the fax's 9), 341 contained, 485 only the reference's, 85 placed
standing for 424 items in 8 page pictures. Headings **228 of 235** across 62 documents (227 of
234 before, the extra one the fax's own). The ratchet is **16 passed**, 65.8 s.

**Without OCR data** (`TESSDATA_PREFIX` an empty directory): the fax row is skipped, its entry
kept, 61 documents held, **16 passed** in 28.1 s.

**Checks.** `corpus_report_test` **16 passed** in both runs; fmt clean. `CORPUS_BASELINE=update`
and `HEADING_BASELINE=update` were run on purpose, with the owner's approval.

**The row is live.** A mutation of the reference (`Pages: 1` → `Pages: 2`) fails by name:
`fax_200dpi_g3_skewed_2: rows that differ 0 → 1, character agreement 100.0% → 99.0%`, 15 passed
and 1 failed. The reference was restored byte-identical (sha256 `21207bfd…`), and the plain run is
**16 passed** again.

## C263 — the documentation gate made cheap (2026-12-12)

**Why.** A fresh clone's `documentation_test` cost about **488 s**, and the owner asked for it
to be shortened. Two things paid it. The test listed the workspace's tests, and `--list` builds
every test target it lists — the desktop shell (Tauri, GTK) among them. And the test target lived
in the CLI's package, whose dev-dependencies are every parser, so a fresh clone built **1.4 GB**
and **744** files into `target` before it read one count.

**What changed.** The counts only `cargo test -- --list` can state moved to `suite_facts_test`.
Both gates then moved to `crates/doc-gate`, a test-only workspace member whose only dependency is
`serde_json`; its empty library says why. `documentation_test` keeps every count the repository's
files decide, and `suite_facts_test` keeps the test lists. The new crate carries an `ocr` feature
that adds no code, so `cargo test --workspace --no-default-features` lists the workspace the way
that build lists it, as the CLI package's own feature did.

**The numbers.** A fresh target directory, `cargo test -p pdfextractor-doc-gate --test
documentation_test`: **12 s** total, **0.09 s** of it the test itself (was ~488 s). Warm, the
test is **0.10 s**. `suite_facts_test` on the built tree: **14.2 s** of test time, 16 s total; it
runs in the full gate, where the build is already paid. Its three list calls cannot be merged —
list mode prints no per-target headers (C126) — and no Cargo mode lists tests without building
them, so the list is the half that stays in the built gate.

**The counts it holds.** Suite **1,540** tests; **28** crates; **62** committed Docling
references, split into corpus documents and fixtures; **71** baseline entries. `documentation_test`
**4 passed**; `suite_facts_test` **1 passed**; clippy and fmt clean.

## C264 — two OCR labels at one edge read as two items (2026-12-12)

**Why.** The turn made the pages flat, but the fax's `Date:` and `Pages:` lines still read as one
item at 1.2 and 1.5 degrees, stored or deskewed. The lines are the page's own type and stand
**0.83 em** apart on the page's leading; the recogniser reported sizes **0.288 pt** apart, so
`size_changed` (half a point) kept them together. C249 showed that difference is the box the pass
measured, not the page.

**The rule.** Two lines read by OCR, at one left edge (6 pt), with at least **0.4 em** of leading
between them, are two items. It runs on OCR text only: C252 measured the same rule on every page
and the corpus refused it, seven documents worse (`tracemonkey` rows only ours 97 → 536), so the
PDF path keeps its size rule. The first form also asked both lines to be short, and that guard
kept the rule off the fax: the longest line of an OCR group is the group's own full width, and
there it is `Date:` itself. The flag is `Span.ocr` (C261), carried through `Cell`, `Run` and
`LogicalLine`; the new test reads the two real boxes.

**The five turns** (`--ocr always`, lines stored / deskewed, and the characters the reading holds):

| turn | before | after | characters |
| --- | --- | --- | --- |
| 0.8° | 8/8 / 6/8 | 8/8 / 8/8 | 100.0% both |
| 1.0° | 8/8 / 8/8 | 8/8 / 8/8 | 100.0% both |
| 1.2° | 6/8 / 6/8 | 8/8 / 8/8 | 96.9% / 100.0% |
| 1.5° | 6/8 / 6/8 | 8/8 / 8/8 | 97.7% / 100.0% |
| 2.0° | 6/8 / 8/8 | 8/8 / 8/8 | 97.7% / 100.0% |

The 1.2° stored page's 96.9% is the header rule read as `———`, which it also did before the
rule: every line is read. The 2.0° stored page keeps the `ee` beside `fax`, and its 95.7% of
words is what it read before.

**The ratchet.** The run reads no other page through OCR, so 61 documents cannot move. The fax
row reads the deskewed page, whose items were already the page's eight lines: the reference still
matches, **16 passed** (74.1 s), with no baseline change.

**The nine scans.** The photographed corpus, read as the quality test reads it, with the rule and
with the rule switched off in the same tree: **56 → 58 items**. Seven pages read the same. Two
split, each at a page break the rule is for: `02_skew`'s `Saturday 10:00 to 16:00` | `Closed on
public holidays`, and `04_shadow`'s `Date: 18 October 2026` | `Bill to: Northwind Traders`. No split
cut a sentence: both parts are whole lines of the page.

**The pin.** `the_photographed_corpus_is_read_to_its_recorded_quality` now holds each page's item
count by name — **6, 6, 6, 6, 8, 6, 6, 6**, and the fax's 8 — and prints it beside the characters.
Setting `02_skew`'s count to 7 fails by name: `02_skew.png (+2.5° · even): 6 item(s), recorded 7 —
the reading split or joined a line`. The count was restored byte-identical.

**Checks.** layout **83 passed**; `ocr_quality_test` **10 passed** (111.9 s); clippy `-D warnings`
and fmt clean. Suite **1,541**.

**Cost.** Four `ocr` fields on the layout types, one const, one expression in the paragraph loop,
and one test.

**Review.** The flag now rides on the row rather than on each cell, so it takes the three steps
`rotated` takes (span, row, run, line); the constant is `OCR_LABEL_GAP`, because the rule no longer
asks the lines to be short. The test docs now state 8/8 where they still said 6/8, name C264 rather
than C262, and the release notes count each page's gain as two lines. Re-ran after the change:
layout **83 passed**; `ocr_quality_test` **10 passed** (111.0 s); ratchet **16 passed** (70.5 s);
clippy and fmt clean.

## Round 13 — ten follow-ups for the OCR reading and the ratchet (C265–C274, 2026-12-12)

The owner asked for the ten follow-ups ranked after v0.3.3's label rule, all of
them. They are one round of measured cycles in the same manner as every round
before: each one names what it measures, and a cycle that finds nothing to fix is
recorded as a refusal with its numbers rather than built. Nothing was pushed.

**C265 — a dense scanned page, and the heading a page loses.** *First
measurement:* a page with a three-line paragraph at ordinary leading and a column
of amounts (`09_prose.png`), read with the label rule and without it. *Result:*
**4 items both ways** — the paragraph whole in one item, the three amounts
separate — and the same paragraph set on a 1.3 leading reads **5 items**, its
second line cut off at a gap of **3.84 pt on a 9.6 pt line (0.40 em)**. The rule's
threshold is therefore exactly at a 1.3 leading and clear of a 1.2 one; the page
holds the 1.2 case at **4 items and at its exact item texts**. *A second finding,
named and not built:* the page's heading, set apart above the paragraph, is not
read at all. Tesseract's API default is the single-block mode; with `--psm 3` the
same page reads **7 lines and 6 items** where the default reads **6 and 5**. The
record never mentioned the mode. A `--psm 3` default would change every OCR
reading in the tree, so it stays a defect with its number, priced for a later
cycle.

**C266 — the items' texts, not only their count.** *First measurement:* the ten
pages' item lists, joined per page. *Exit:* each page's list pinned by name, so a
boundary that moves between two items of equal count fails. `PINNED_TEXTS` holds
the ten lists; `PINNED_ITEMS` gained `09_prose.png` (4 items). A pin edited from
`invoice 12345` to `invoice 12346` fails by name on all four pages that carry
the line, printing the recorded and the read list: `01_flat.png (+0° · even):
the items' texts moved`. The file was restored byte-identical.

**C267 — the fax row's outside referee.** *First measurement:* the committed
reference against the fixture's manifest. *Result:* the reference's eight items
are exactly the page's eight lines, and a reference edited to `Pages: 2` fails by
name (`the fax's reference is not the page's own lines`), then is restored
byte-identical (sha256 `21207bfd…`). Every OCR row gained the weaker referee
`every_ocr_rows_reference_holds_its_pages_lines`: each manifest line's words must
be in its reference. The OCR corpus's manifest is a second copy of the fax's
eight lines, and it is what the quality test scores the page against, so it is
held to the fixture manifest too: a `Pages: 1` edited to `Pages: 2` there fails
by name (`the OCR corpus manifest and the fixture manifest disagree about the
page's lines`), and the file was restored byte-identical.

**C268 — a skip that must be asked for.** *First measurement:* the ratchet with
an empty `TESSDATA_PREFIX`. *Result:* the row used to be skipped silently and the
suite stayed green. It now **fails with the install routes and the opt-out
variable**; `PDFE_OCR_SKIP_SCAN=1` skips on purpose and keeps the entry, like
`DOCLING_SKIP_ORACLE`. Without English data: **16 passed, 1 failed** by the new
sentence; with the opt-out and with `--no-default-features`: **17 passed**.

**The skip is now said, and the run counts what it held.** Each row the opt-out
leaves out prints `skipping 01_flat: its page was left out on purpose
(PDFE_OCR_SKIP_SCAN=1) — the row is not held, and its baseline entry is kept`, and
the report ends `the ratchet held 61 of 72 row(s): 61 compared, 11 skipped`. The
count is the corpus's references, not the baseline's 71 entries: `invoice_scan`, a
plain image the report has never read, is the seventy-second. Measured both ways:
with English data **71 of 72, 1 skipped**; with an empty `TESSDATA_PREFIX` and the
opt-out **61 of 72, 11 skipped**. The compare gate runs the report with
`--nocapture`, so the CI log carries the number; a plain `cargo test` hides it with
the rest of the report.

**C269 — a page that is noisy and skewed.** *First measurement:* a fax page
turned 1.5 degrees and then given 0.15% flipped pixels, read four ways. *Result:*
as stored **7/8 at 96.2% / 91.3%** with a stray `ee` and a `.`; despeckled alone
**8/8 at 97.7% / 95.7%** with the `ee` left; deskewed alone **8/8 at 98.5% /
95.7%** with the `.` left; **both 8/8 at 100.0% / 100.0%**. The two passes are
each measured alone on other pages; this page is the one where they are needed
together. Kept, with the `FAX_FLOOR` and a required line of gain on the stored
reading.

**C270 — the label gap scaled by the line pitch, refused.** *First measurement:*
the four deskewed turns' item counts, and the label pair's measured gap on each.
*Result:* every turn reads **8 items** — 0.8, 1.2, 1.5 and 2.0 degrees, 8 of 8
lines — so there is no page a new scale would fix. The measured gaps are **0.83 em
at 1.2 degrees** and **0.67 em at 1.5 degrees**, a fifth of the measure moving with
a third of a degree of turn, while the dense page's prose sits at **0.30 em (1.2
leading)** and **0.40 em (1.3)**. A pitch-scaled threshold would have to sit
inside that band to change anything, with no page reading wrong to pay for it.
Refused; the constant is unchanged.

**C271 — a scanned two-column page, measured.** *First measurement:* a page of
two columns of four lines under a heading (`10_columns.png`), read through OCR.
*Result:* **5 items for nine lines** — the heading, two whole lines, and two items
that each splice a left-column line with the right column's line on its baseline
(`…closes at|room twelve, and attendance is recorded.`). This is C17a's column
model, measured on OCR for the first time. Pinned by name in
`a_scanned_two_column_page_splices_its_columns`, with the two spliced items
counted, so a column model changes it deliberately. No build.

**C272 — the rule's two constants at their edges.** *First measurement:* a line
pair at 0.395 and 0.405 em of leading, and at 5.9 and 6.1 pt of left-edge offset.
*Result:* one item, two items, two items, one item — each constant acts on its own
side and neither leaks. layout **84 passed** (+1).

**C273 — the ratchet holds the OCR corpus.** *First measurement:* the nine pages
the quality corpus reads (`test-data/photos/corpus.json`), converted apart with
their own flags and given our reading in `test-data/golden/ours` as their
reference. *Result:* **71 document rows** (62 + 9), every new row at **agreement
1.0, order 1.0, 1 page**; the baseline gained **9 entries and moved nothing
else** (414 inserted lines in `compare-baseline.json`, 36 in `heading-baseline.json`,
no deletions); the ratchet is **18 passed**. The rows are read from the quality
corpus's own manifest, so a page added there is a row here. Regenerating the
fax's reference changed one line and no number: its picture `uri` had been
written under the scratch name `fax-self_images`, and now names the document's
own `fax_200dpi_g3_skewed_2_images`.

**C274 — a lost scanline.** *First measurement:* the clean fax page with 24 pairs
of rows cut out (2.05%), read as stored and despeckled. *Result:* **7/8 at 99.2% /
95.7%** both ways — `Invoice 12345` reads `Invoice 123245` — and the pass changes
nothing, because a lost row is not a speck. Pinned as it is, so a rule that does
change this page says so.

**The round's checks.** layout **84 passed**; `ocr_quality_test` **13 passed**
(155 s) with the corpus at **99.6% / 98.7% over 10 pages**; `corpus_report_test`
**18 passed** (95 s); `documentation_test` **4 passed**; `suite_facts_test`
**1 passed**; clippy `-D warnings` and fmt clean. Suite **1,547**.

**The round is closed.** Ten items, eight built and two measured: the dense page,
the item texts, the refusals' referee, the explicit skip, the noisy-and-skewed
page, the rule's constant edges, the ratchet's nine rows and the lost scanline are
in the tree. The pitch-scaled gap is refused with its numbers, and the two-column
page is pinned as the defect it is. The full gate is the closing check, and the
round is committed when it is green.

## What is left

The push and the release are done: `main` is on GitHub, and **v0.3.3 was published on
2026-12-26** from `af2a41b`. The Windows leg has run too, with OCR and the window
(progress.md, 2026-12-25). What remains:

1. **Code signing.** It needs signing identities.
2. **Small differences in drawn shapes.** Outlines, shading and words are drawn without
   LibreOffice (progress.md, 2026-12-26). Four things still differ from Word: bent WordArt is
   drawn straight, the icon on an old action button is stretched when the button is wide, a
   filled slide placeholder is drawn without its words, and the words in a `.doc`'s header
   text boxes are not read.

The two-column splice is fixed (C290): a page with a column band is cut there
before recognition, and its nine lines read whole. A page of **three or more**
columns still joins across the gutters it crosses, because the cut finds one
band down the middle.

## C275 — the closing gate (2026-12-12)

`./scripts/test.sh --full --no-fail-fast` on the closed round: **exit 0, 108
targets, 1,545 passed, 0 failed, 2 ignored** — the 1,547 the suite facts state —
with the Docling oracle from the machine's venv, the pinned `deu` model in
`TESSDATA_PREFIX`, and the ratchet's 71 rows all read. Formatting and lints are
part of the script and were clean. Nothing failed on the way.

## C276 — a scanned paragraph of six lines, refused (2026-12-12)

**Why.** The label rule had only been measured on pages of short lines, so a
scanned paragraph was untested.

**First measurement.** A page drawn at 150 dpi: a six-line paragraph at 1.2
leading (box gaps 0.30 em, inside the rule's 0.40) and a right-aligned column of
three amounts. Read with the rule and with it switched off in the same tree.

**Result — the paragraph does not stay one item.** Both readings are **5 items
with identical texts**: the paragraph as **two** items, cut between its fifth and
sixth lines, and the three amounts. The cut is not the label rule's, because it
is there with the rule off. The geometry names the rule that made it: Tesseract's
box for the sixth line is **20 px (7.68 pt)** against its neighbours' **25 px
(9.60 pt)**, a **1.92 pt** difference that `size_changed`'s half-point tolerance
reads as two sizes. C249's finding — the size is the recogniser's reading of the
box — is true of a paragraph, not only of a label.

**Exit check failed, so the page is not kept.** No fixture, no test, no manifest
entry; the generator and the image were written to `/tmp` and removed. The
candidate this names is to skip `size_changed` between two OCR lines, as C264 did
for the label gap, and measure it on the corpus's OCR rows: those rows are what
would say whether it merges two lines that should stay apart.

## C277 — the size rule skipped between two OCR lines, refused (2026-12-12)

**Why.** C276 named this candidate: a scanned paragraph is cut by `size_changed`
on the recogniser's box heights, so the paragaph rule could skip the size test
between two OCR lines, as the label rule already does.

**The change measured.** `size_changed` answered "no" when both lines carry
`Span.ocr`, and the tree was rebuilt and read the same way as every other cycle.

**The page it was built for.** The six-line page reads **4 items instead of 5**:
the paragraph is whole and the three amounts stand apart. The goal was met there.

**The pages it broke.** The corpus's OCR rows say the size rule is doing real
work on two photographed pages:

- `03_backlit.png`: **6 items → 3**. The four body lines join into one item:
  `the warehouse closes at 17:30 today. safety briefing in room 12 at 14:00. wear
  your badge in the yard. sign in at the gate before entry.`
- `05_photo.jpg`: **8 items → 6**.

Both fall through their recorded item counts, and `ocr_quality_test` fails by
name on the first of them. Their lines sit under 0.4 em apart on the page's
leading, so the label rule does not separate them, and their box heights differ
by more than half a point, so the size rule was the only cut left. The corpus
ratchet stayed green over 71 of 72 rows: those two references are our own
reading, so a merge of this shape does not move a number the baseline keeps —
the quality floors are what caught it.

**Re-measured under page mode (C278), and refused again.** With page mode 3 as
the default the line boxes move, so the same change was measured a second time.
The six-line page reads **4 items** (whole), and the corpus merges as before and
further: `03_backlit.png` **6 → 3**, `05_photo.jpg` **6 → 4**. The ratchet
reports the merges as `contained` rows and **passes**, 71 of 72 rows, so it does
not see them; the pinned item counts are what would fail. Reverted again; the
page-mode work was kept.

**Exit check failed, so nothing is kept.** The constant and the rule are
unchanged; layout 84, `ocr_quality_test` 13 and the corpus report 18 pass on the
reverted tree. What this leaves: the size rule cannot be dropped for OCR text
alone. A rule that separates those pages' body lines by leading would have to
know their leading, which is under the 0.4 em the label rule uses — the next
measurement, if one is wanted, is that leading, not the size.

## C278 — the page's own segmentation, kept (2026-12-12)

**Why.** Tesseract's C API starts in one block (6), so a heading set apart from
its body is folded into the line below it (C265). C276 and C277 could not fix
the paragraph without breaking other pages; this fixes the page's reading
instead.

**The change.** `DEFAULT_PSM = 3` in the pipeline: the reader asks for page
segmentation unless `--psm` names another mode. The CLI's help and the README
say the new default.

**Measured over the whole OCR corpus and the ratchet's rows.** Nine of the ten
pages read exactly as before. `05_photo.jpg` reads **6 items instead of 8**: the
page's six lines are unchanged, the stray colon in `CITY LIBRARY :` goes, and
the two junk items (`|`, `!`) go. The page's reference was regenerated from that
reading, its pin moved 8 → 6, and the baseline's entry for it changed in one
field (**rows 8 → 6**, agreement and order unchanged at 1.0). No other document
moved: 71 of 72 rows held, no document worse.

**The fixture it made too easy.** With page mode the noisy fax page read
**8/8 at 100.0% as stored**, so the noise cost it nothing and
`a_noisy_200_dpi_g3_page_is_cleaned_by_the_pass` failed its own premise: the
fixture no longer proved the pass. The density was raised **0.15% → 0.30%**,
which the test's own measurement chose: stored **5/8 at 97.7% / 82.6%**,
despeckled **8/8 at 100.0% / 100.0%**. The noisy *and* skewed page at the same
density: stored **5/8 at 97.7% / 87.0%**, deskewed **5/8 at 97.7% / 91.3%**, both
**8/8 at 100.0% / 100.0%** — each pass alone leaves a lost line, so the two-pass
guard still stands. Both manifests and the generator docstrings state 0.30%.

**A second fixture made too easy, and its own page.** The 2% `fax_scan.png` read
`Invoice 12345` as stored too, so `despeckle_recovers_words_a_faxed_scan_loses`
failed its premise in `cli_test`. `fax_scan.png` stays as it is, because
`legacy.doc` embeds it; a 4% page, `fax_scan_heavy.png`, was added from the same
source, where the stored reading loses both phrases and the pass recovers both,
and the test reads that page. The generator writes both, and the fixture is
owned in `scripts/fixture-owners.tsv`.

**What was not measured.** No page in the corpus has a heading set apart from
its body, so the gain that motivated the change is C265's page, not a corpus
row. What the corpus says is the other half: no page reads worse.

**Checks.** `ocr_quality_test` **13 passed** (the noisy and noisy+skewed floors
re-recorded above), `corpus_report_test` **18 passed** (71 of 72 rows held),
`layout` **84 passed**, doc gates **4** and **1**, fmt clean. The OCR corpus
aggregate is **100.0% / 100.0% over 10 pages** (from 99.6% / 98.7%). Full gate:
**exit 0, 108 targets, 1,545 passed, 0 failed, 2 ignored**.

## C279 — a column model for a scanned page, measured and refused (2026-12-12)

**Why.** The two-column scanned page is pinned as a splice: nine lines read as
five items, two of them holding one column's line beside the other's (C271).

**The first model built, and what it did.** Two rules, both at the line stage:
two OCR runs on one baseline with a whole em between them are two lines, not
one; and a page whose lines fall on two sides of a blank band is read left
column then right. `10_columns.png` read **the same 5 items, the same texts**.

**The cause, measured.** The engine returns **one line per row**, the columns
already spliced: `The north gate opens at six and closes at room twelve, and
attendance is recorded.` is one box, `[120, 295, 1160, 318]`. Tesseract's page
mode joins the two columns' lines, so no rule below it can take them apart.

**The model that would work, measured on the page's pixels.** Cut the page at
the band (x = 648 of 1240 px) and recognise each half: the left half reads its
heading and four lines, the right half reads its four lines, every line whole:

- left, 5 items: `HARBOUR LOGISTICS`, `The north gate opens at six and closes
  at`, `ten. Drivers sign in at the gatehouse and`, `collect a badge before
  entering the yard.`, `A safety briefing runs every Monday in`
- right, 4 items: `room twelve, and attendance is recorded.`, `Loads over twenty
  tonnes use the west`, `entrance, where the weighbridge stands.`, `Report
  damage to the duty manager.`

Nine items, none spliced. But that split has to happen **before** recognition,
in the page's pixels, and every box must then be moved back by its half's
offset — a new stage in the page path, not a rule in the layout.

**Exit check failed, so nothing is kept.** The line-stage rules do not make the
spliced pairs whole, so the change does not reach the question the ratchet
asks; both rules were reverted and the page is pinned as it was. The next cycle
starts at the pixels: detect the band, decide which pages have one, and carry
the offset through the recogniser's boxes.

## Round 14 closed (C276–C279)

Two changes kept, two refused, and the corpus reads cleaner than it did.

- **C276, a six-line paragraph, refused.** The page reads 5 items with the label
  rule and 5 without: the cut is the size rule's, on a box 1.92 pt shorter than
  its neighbours at one type size.
- **C277, the size rule skipped between two OCR lines, refused.** The paragraph
  came out whole (4 items), but `03_backlit.png` fell 6 → 3 and `05_photo.jpg`
  8 → 6: those lines sit under 0.4 em apart, so the size rule was their only cut.
  Re-measured under page mode: 6 → 3 and 6 → 4. The ratchet stayed green both
  times, because a merge is a `contained` row; the pinned counts are what fail.
- **C278, page mode kept.** Nine of the ten pages read exactly as before;
  `05_photo.jpg` reads 6 items instead of 8, its lines whole and its junk gone.
  Its reference, pin and baseline entry were regenerated (rows 8 → 6). Page mode
  also made two noise fixtures too easy, and both were re-chosen by measurement:
  the fax density 0.15% → 0.30%, and a 4% `fax_scan_heavy.png` for the despeckle
  test. The corpus aggregate is **100.0% / 100.0 over 10 pages**.
- **C279, a column model, refused.** Line-stage rules leave the reading unchanged,
  because the recogniser returns one line per row with the columns already joined.
  Cropping the page at the band reads 5 + 4 whole items; that cut must happen in
  the pixels before recognition.

The suite holds **1,548** tests. The OCR corpus is thirteen pages, and the ratchet
holds **74 of 74** rows: every reference is now read and compared (C283 gave
`invoice_scan` a row, C286 the 300 dpi page, C291 the page with its heading set
apart). One defect is recorded and not
built: the two-column splice. The closing gate is C280, below.

## C280 — the closing gate (2026-12-12)

`./scripts/test.sh --full --no-fail-fast` on the closed round: **exit 0, 108
targets, 1,545 passed, 0 failed, 2 ignored** — the 1,547 the suite facts state —
with the Docling oracle from the machine's venv, the pinned `deu` model in
`TESSDATA_PREFIX`, and the ratchet's 71 of 72 rows held. Formatting and lints are
part of the script and were clean. The OCR corpus reads **100.0% / 100.0 over
ten pages**.

**What it closes.** Round 14 (C276–C279) and the requests behind it: the size
rule measured twice and refused, page mode kept with its fixtures re-chosen, and
the column model priced.

**What it leaves.** The owner's four items (*What is left*): the push, the
v0.3.3 tag, the Windows leg with signing, and the `.doc` metafiles. The
two-column splice is the one defect recorded and not built.

## C281 — the size rule replaced by the page's pitch, refused (2026-12-12)

**Why.** C276 and C277 measured the size rule cutting a scanned paragraph on a
box 1.92 pt shorter than its neighbours. The replacement named: the page's line
pitch, which does not move with a box.

**Measured, three ways.** In each, `size_changed` answers "no" between two OCR
lines and a pitch rule takes its place: a pair whose line tops stand further
apart than `OCR_PITCH_EM` times an em is two items.

- **The pair's box height as the em, line tops for the pitch.** The six-line
  page splits back into six items, and `03_backlit.png` reads **5**: `The
  warehouse closes at 17:30 today.` and `Safety briefing in room 12 at 14:00.`
  join. Their tops are 30.24 pt apart; their boxes are 34.08 and 29.76 pt tall,
  so the pair measures **0.95 em** and the rule calls it one paragraph.
- **`font_size` as the em (0.8 of the box height).** `03_backlit.png` reads
  **5** again, joining the same pair, and `09_prose.png` reads **6**: its
  three-line paragraph splits, because 14.88 pt of pitch over a 9.6 pt estimate
  is **1.55 em**.
- **The pair's box height with no pitch at all** — the rule on `font_size`
  alone was measured in C277 and merged `03_backlit` 6 → 3.

**Why no threshold works.** The two pages ask for opposite answers from one
number. `09_prose`'s paragraph is **1.19 em** of true type (14.88 pt on 12.48 pt)
and `03_backlit`'s body lines are **2.4 em** (30.24 pt on 12.48 pt). The only em
the layout has is the recogniser's box, and those boxes are 20–34 px tall for
the same 12.48 pt type: `03_backlit`'s tightest pair measures 0.95 em of its own
box. The box height *is* the noise the rule was meant to escape, so a ratio of it
cannot separate the two pages.

**Exit check failed, so nothing is kept.** The tree is back at `c30444c`;
`03_backlit` reads 6 items, `05_photo` 6, `09_prose` 4 and the fax 8. The ratchet
was not run: the pinned pages fail before it, and the question it would answer —
whether some other document reads worse — cannot be reached by a rule that
already reads two of them worse.

**What is left.** The paragraph that a box-height jitter cuts needs a size the
recogniser cannot supply, or a join that is safe for both pages. The second is
the cheaper candidate to measure: join a pair only when its boxes *overlap*
vertically, which `03_backlit`'s pair does not (30 pt apart) and the paragraph's
pair does (2.88 pt of gap between boxes 25 px tall).

## C282 — deskew and despeckle by default, refused (2026-12-12)

**Why.** A caller who does not pass `--ocr-deskew` gets the page as stored. The
damaged fax page reads 7 of 8 items that way and 8 of 8 with the pass, so the
two passes were measured as the reader's default.

**Measured on every corpus page, both passes.** Each page was read as stored and
with `--ocr-deskew --ocr-despeckle`:

- eight pages read **the same items and the same texts**: `01_flat`, `02_skew`,
  `03_backlit`, `04_shadow`, `06_rotated`, `07_sideways`, `08_upside_down` and
  `09_prose`. The straight page is left alone: `01_flat`'s reading is unchanged,
  so the estimator did not turn it.
- `05_photo.jpg` reads **5 items instead of 6**.

**Which pass did it.** Read apart:

- `--ocr-despeckle`: **6 items, the same texts**.
- `--ocr-deskew`: **5 items** — `Saturday 10:00 to 16:00 Closed on public
  holidays` becomes one item, two printed lines spliced.

So the despeckle pass is safe as a default and the deskew pass is not: it turns
a page that is already upright, its boxes move, and two lines join.

**Exit check failed, so nothing is kept.** The defaults are unchanged. With the
deskew on, `05_photo`'s 6-item pin and its ratchet row would both fail, so the
ratchet was not run: the reading is already worse on a page whose ground truth
has six lines.

**What this leaves.** `--ocr-despeckle` alone reads every page as before and
costs one decode per page; it is the half of this request that passes. The
deskew needs to ask a straight page for a turn it does not make, or to keep the
line boxes of the page it turned; that is a measurement of its own.

## C283 — `invoice_scan` gets a row: the ratchet holds 72 of 72 (2026-12-12)

**Why.** The report counted 72 references and held 71: `invoice_scan` is a plain
image, the run uses `--ocr never`, and a row read that way would record an empty
page. The 72nd number was the report's, not the project's.

**What changed.**
- `test-data/photos/corpus.json` gained the page: `"file": "../invoice_scan.png"`,
  four lines, written by `make_photo_corpus.py` so a regeneration keeps it.
  `DOCUMENTS["scan"]` holds the 620 × 350 scan's four lines, which are not the
  `invoice` page's six.
- `test-data/golden/ours/invoice_scan.json`: our reading of the page, four items,
  the same four texts.
- `PINNED_ITEMS` 10 → 11 and `PINNED_TEXTS` 10 → 11 gained the page at 4 items;
  `FLOORS` gained 0.98/0.98. The measured reading is **100.0% / 100.0%**, and the
  aggregate is **100.0% / 100.0% over 11 pages**.
- `references()` now keeps one reference per stem, `ours` over `docling`. The
  corpus held a Docling reading of the same page, so the report read it twice:
  once as 4 same against ours and once as 3 same, 1 differ against Docling. The
  Docling suite still compares that page with its own reference.
- `HEADING_BASELINE` and `CORPUS_BASELINE` gained one entry each
  (`invoice_scan`: 1 heading kept of 1; 4 rows, 4 same). No other entry moved
  (71 → 72 entries, nothing changed).

**Result.** `corpus_report_test` **18 passed**, `the ratchet held 72 of 72
row(s): 72 compared, 0 skipped`. `ocr_quality_test` **13 passed** over eleven
pages. `tracked_fixtures_test` 2 passed after the new reference was staged.

**Gate.** `./scripts/test.sh --full --no-fail-fast`: **108 targets, 1,545
passed, 0 failed, 2 ignored** — the 1,547 the suite facts state — with the
ratchet at 72 of 72 and the OCR corpus at 100.0% / 100.0% over eleven pages.

**Why not remove the reference.** `docling_golden_test` compares `invoice_scan`
against it (`assert_fixture_conforms`, and the fixture/reference pair list); the
image is the image parser's fixture. Deleting the reference would have cost that
comparison, and the page's four lines are read whole, so a row was the cheaper
answer.

## C284 — page segmentation as default: already the default, nothing to keep (2026-12-13)

**Why.** The request said a heading set apart from its body merges into the body
line today: the default reads 6 lines, `--psm 3` reads 7. `DEFAULT_PSM` is 3
since C278, and `--psm 3` sets the same mode, so the two readings must be one.

**How it was measured.** Every row of the OCR corpus (`test-data/photos/corpus.json`
plus `../invoice_scan.png`, eleven pages) read four ways: no flag, `--psm 3`,
`--psm 4`, `--psm 6`.

- **No flag and `--psm 3` are the same reading on all eleven rows**, item for item
  and text for text; on `05_photo.jpg` the two JSON files are byte-identical.
- `--psm 4` also reads every row the same as the default.
- `--psm 6` reads the same as the default on ten rows and **worse on
  `05_photo.jpg`**: 8 items, `CITY LIBRARY :` split, and the junk `|`, `|`, `!`.

**Where the 6-against-7 came from.** `target/release/pdfextractor-cli` is from
2026-12-11 14:19, before C278, so its default is Tesseract's own 6. On the fax
row that build reads **8 items by default** (`ee` junk, `To:` and `From:` joined)
and **7 with `--psm 3`**; the current build reads 8 with `To:` and `From:`
separate in both. On `05_photo.jpg` the same build reads **8 by default and 6
with `--psm 3`**. The difference is the two builds, not two modes.

**Exit check.** Nothing was changed, so the floors and the ratchet cannot move;
they were last measured at C283 (quality 13 over eleven pages, ratchet 72 of 72).

**A page outside the rows.** `test-data/invoice_scan_skewed.png` reads **0 items**
under page mode and **4 with `--ocr-deskew`** (4 with `--psm 6` alone): the turn
shrinks the block page mode needs. It is not an OCR row; recorded, not built.

## C285 — deskew and despeckle by default, or a skew test first: refused (2026-12-13)

**Why.** A reader who does not pass `--ocr-deskew` gets a worse reading with no
warning. The request: make both passes the default, or deskew only the pages the
estimator finds turned. Keep it only if no page reads worse.

**How it was measured.** Every OCR row (eleven pages) and all nine fax fixtures,
four ways: no flag, `--ocr-despeckle`, `--ocr-deskew`, both. The number is the
count of items.

| page | none | despeckle | deskew | both |
|---|---|---|---|---|
| the eight photographed pages, `09_prose`, `invoice_scan` | 6/6/6/4/4 | same | same | same |
| `05_photo.jpg` | **6** | 6 | **5** | **5** |
| `fax_200dpi_g3_noisy_skewed.pdf` | **8** | 8 | **7** | 8 |
| the other eight fax files | 8 | 8 | 8 | 8 |

- **Despeckle changed no page.** Items and texts are the same on all twenty pages.
- **Deskew loses an item on two pages**: `05_photo.jpg` 6 → 5 (C282's splice), and
  the noisy skewed fax 8 → 7 when it runs alone. The pair recovers the fax to 8
  and leaves `05_photo` at 5.
- **A skew test cannot separate them.** The estimator reads `05_photo.jpg` at
  **−4.00°** and the 2° fax at **+2.00°**; both are turned flat. The page that
  gains is the *less* turned one, so no threshold turns the fax and spares the
  photograph.

**The fax numbers.** All nine fax files read 8 items stored and 8 deskewed, so
none of them reads 7 items as stored. What the stored reading loses on the 2°
page is characters: **97.7% stored against 100.0% deskewed** (the plan's turn
figures). The item count does not move.

**Exit check.** "Make both default" fails on `05_photo.jpg` (6 → 5), and "deskew
only when turned" fails on the same page, because it is turned 4°. Nothing is
kept; the defaults are unchanged. Despeckle alone passes on every page and is
still not the default: it costs a decode per page and changes no reading. The
warning is not built either: it needs the estimator on every page, and the page it
would name (the 2° fax) reads the same items as stored.

## C286 — a drawn OCR page at 300 dpi (2026-12-13)

**Why.** Every drawn page was 150 dpi (1240 × 1754 pixels for A4). The layout
reads box heights and gaps in points, and the pixel-to-point rate is the only
thing a 300 dpi page changes, so no page could say whether a rule holds at
another rate.

**What was added.** `test-data/photos/11_flat_300dpi.png`: the `01_flat.png`
invoice page drawn at 2480 × 3508 pixels with every size, gap and offset
doubled, so it is the same page in points at twice the rate. `make_photo_corpus.py`
writes it (`page_300`) and its manifest entry, as for every other page.

**Reading.** **6 items, the same six texts as `01_flat.png`**, at **100.0% /
100.0%**; the page is A4 (595.2 × 841.92 pt), as the 150 dpi one is. The corpus
aggregate is **100.0% / 100.0% over 12 pages**.

| page | items | characters | words |
|---|---|---|---|
| `01_flat.png` (150 dpi) | 6 | 100.0% | 100.0% |
| `11_flat_300dpi.png` (300 dpi) | 6 | 100.0% | 100.0% |

**Gate.** `./scripts/test.sh --full --no-fail-fast`: **108 targets, 1,545
passed, 0 failed, 2 ignored**, the ratchet at 73 of 73 and the corpus at
100.0% / 100.0% over twelve pages. The first run of this gate hung in
`libreoffice_opens_and_resaves_the_header_picture_fixture`: `soffice.bin` was a
zombie and `oosplash` waited on it for 14 minutes. The run was stopped and the
gate re-run; that test passed and every other test did. The hang is in the
test's LibreOffice start, not in this change.

**Kept.** The exit check was "reads as well as the 150 dpi pages", and it does:
same items, same texts, same score. The pin (`6`), text pin, floor (0.98/0.98)
and both baselines gained the page; the baseline went 72 → 73 entries with no
other entry changed, and the ratchet reads **73 of 73**. The heading baseline
reads 2 headings kept of 2 on it.

## C287 — release rebuilt, the page-mode readings agree with the tree (2026-12-13)

`cargo build --release -p pdfextractor-cli` rebuilt the stale binary (14:19,
before C278) against the current tree. Reading the two pages C284 named:

| page | default | `--psm 3` | `--psm 6` |
|---|---|---|---|
| `05_photo.jpg` | **6** | **6** | 8 (junk `:`, `|`, `|`, `!`) |
| `fax_200dpi_g3_skewed_2.pdf` | **8** | **8** | 9 (junk `ee`) |

The release build now reads what the debug build reads: page mode is the
default, and `--psm 6` is the worse reading, not the other way round. C284's
6-against-7 came from the old binary, and this run closes it.

## C288 — despeckle by default for scanned pages, kept (2026-12-13)

**Why.** C282 measured every page reading the same items and texts with
`--ocr-despeckle`, and C285 confirmed it on twenty pages. Only the deskew pass
was worse. So the pass costs a decode on a page that is recognised and buys the
noisy fax's lines back; the default was the only thing left off.

**What changed.**
- `crates/cli/src/main.rs`: `despeckle: !args.ocr_no_despeckle`, so a page that is
  recognised is despeckled unless the new `--ocr-no-despeckle` says otherwise.
  `--ocr-despeckle` still names the pass, and now names the default.
- `crates/pipeline/src/lib.rs`: the option's doc says the pass is the command
  line's default and only a recognised page pays for it.
- Two comparisons that read a page "as stored" now ask for it:
  `fax_reading` and the stored half of `despeckle_recovers_words_a_faxed_scan_loses`.
  Without that, both halves of each comparison would despeckle and the tests
  would have nothing to compare.

**Measurement.** `ocr_quality_test` **13 passed** over twelve pages with the pass
on: every pin and every floor held, the aggregate stayed **100.0% / 100.0%**.
`corpus_report_test` **18 passed**, `the ratchet held 73 of 73 row(s): 73
compared, 0 skipped` — no document read worse.

**Kept.** The exit check was "no document reads worse", and none did.

## C289 — a badly turned page is straightened without the flag (2026-12-13)

**The measurement.** `test-data/invoice_scan_skewed.png` is the 620 × 350 invoice
scan shrunk into a margin and turned. The estimator reads it **10.00°** askew.

| reading | items | texts |
|---|---|---|
| page mode, as stored | **0** | — |
| page mode, despeckled (the C288 default) | 4 | `ACME SUPPLigg`, `IMvoice 12345`, `42 50`, `TPMK You` |
| 2× upscale at 300 dpi, as stored | 0 | — |
| page mode, turned flat | 4 | the four lines, clean |

So the block is not lost to resolution — the 2× upscale still reads nothing — and
not to the speckle: despeckle finds the block but misreads the slanted glyphs.
At ten degrees Tesseract's page mode finds no block at all, and its recognition
of a slanted line substitutes letters.

**The rule.** `AUTO_DESKEW = 5.0`: a page the estimator reads as turned by five
degrees or more is turned flat without `--ocr-deskew`; the flag keeps its own
threshold of half a degree for a page turned less than that. The threshold is
measured, not chosen: the most turned photographed page is **4.00°**
(`05_photo.jpg`) and the most turned fax **2.00°**, both of which read worse
straightened (C285), and this page is **10.00°**. Nothing measured sits between
4 and 5 degrees.

**Result.** The skewed page reads **4 items, the four clean lines, with no flag**.
Every OCR row read the same items and texts with the rule on, and no row was
turned: `ocr_quality_test` **13 passed** (aggregate 100.0% / 100.0% over twelve
pages), `corpus_report_test` **18 passed**, `the ratchet held 73 of 73 row(s): 73
compared, 0 skipped`. The cost is the estimator on every recognised page: a
reading it already takes for the deskew flag, now taken always, about 50 ms a
page.

**The off switch.** `--ocr-no-deskew` (`ConvertOptions::deskew = Deskew::Never`) leaves every
page as stored, so the reading the two skew measurements compare against is still
reachable: `a_skewed_scan_is_turned_flat_and_read` and
`a_skewed_scan_pdf_is_turned_flat_and_read` read their "as stored" half with it,
and keep the assertion that the turn is what recovers the footer.

**A test.** `a_page_turned_ten_degrees_is_straightened_without_the_flag` reads
`invoice_scan_skewed.png` with no deskew flag and holds it to the four clean
lines; it passes. The suite is **1,548** tests.

**Gate.** `./scripts/test.sh --full --no-fail-fast`: **108 targets, 1,546 passed,
0 failed, 2 ignored** — the 1,548 the suite facts state. The first run of this
gate failed the documentation check only: the plan's `cli_test` count was 157 and
the new test makes 158. That was corrected, and this run is clean.

**Kept.** The exit check was "no OCR row and no ratchet row reads worse", and none
did.

## C290 — the two-column cut, kept (2026-12-13)

**Why.** C279 measured the splice and priced the fix: the recogniser returns one
line per row with both columns joined, so the page must be cut in its pixels
before recognition. `10_columns.png` read five items for nine printed lines, two
of them holding a left line and the right line beside it.

**The measurement before the build.** The page's ink profile has a 25 px near-empty
band at x = 636–661, in the middle of the page, with ink on both sides. Cropping
there and reading each half gives **5 + 4 = 9 whole items** — the heading and the
left column in the left half, the four right lines in the right.

**The rule.** `column_band` in the OCR engine: a run of columns in the middle half
of the page with at most 1% ink, at least a fiftieth of the page wide, and at
least a twentieth of the ink on each side. `recognize_page` cuts there, reads each
half, moves the right half's boxes back by the cut, and joins the lines left then
right. Without a band the page is read as one, unchanged.

**Result.**
- `10_columns.png` reads **9 items, the nine printed lines whole, in column
  order**; no item holds a line of each column.
- The corpus's own pages are unchanged: the detector cuts only `09_prose.png` (a
  paragraph on the left, amounts on the right), and its reading is the same four
  items with the same texts.
- `ocr_quality_test` **13 passed** (aggregate 100.0% / 100.0% over twelve pages),
  `corpus_report_test` **18 passed**, `the ratchet held 73 of 73 row(s): 73
  compared, 0 skipped`.

**The test.** `a_scanned_two_column_page_splices_its_columns` pinned the old
splice; it is `a_scanned_two_column_page_is_read_as_whole_lines` now, holding the
nine whole lines and asserting zero spliced items.

**The cost.** One decode of the page to find the band, on every recognised page.

**Gate.** `./scripts/test.sh --full --no-fail-fast`: **108 targets, 1,546 passed,
0 failed, 2 ignored** — the 1,548 the suite facts state.

**Kept.** The exit check was "the spliced pairs come out whole and no document
reads worse", and both hold.

## C291 — a scanned page whose heading stands apart (2026-12-13)

**Why.** Page mode is the reader's default (C278), and the gain that motivated it
was measured on C265's scratch page: a heading set apart from its body that the
single-block mode folded into the line below. No corpus page had that shape, so
the gain was not held by a row.

**What was added.** `test-data/photos/12_heading.png`: a heading (`RIVER PORT
AUTHORITY`) followed by a gap wider than the body's leading (46 px heading, a
130 px gap, 61 px body leading), then five body lines. It is drawn at 150 dpi,
upright and evenly lit, and `make_photo_corpus.py` writes it and its manifest
entry.

**Reading.** **6 items, the heading its own**, with the default mode:

```
RIVER PORT AUTHORITY
Berth 4 is closed for dredging until 20 December.
Vessels may use berths 6 and 7 without a booking.
Waste oil must be left at the north compound.
Contact the harbour office for a gate key.
All movements are logged at the weighbridge.
```

It scores **100.0% / 100.0%**, and the corpus aggregate is **100.0% / 100.0% over
13 pages**.

**One fact this page does not show.** Read with `--psm 6`, this page also gives
six items — the heading apart. The merge C265 measured does not reproduce on a
clean drawn page at this gap, with the heading in bold and a size of its own (the
layout's size rule splits it whatever the block), nor with the heading in the
body's size at gaps from 0 to 90 px, nor above a wrapped paragraph at 1.2
leading. So the page pins the default's answer — the heading is its own item —
but it is not the reproduction of C265's loss; that needs a page where the
recogniser itself returns the heading inside the body line.

**Gate.** `./scripts/test.sh --full --no-fail-fast`: **108 targets, 1,546 passed,
0 failed, 2 ignored** — the 1,548 the suite facts state. `ocr_quality_test` 13
passed over thirteen pages.

**Wiring.** The `ours` reference (6 items), a pin of 6, a pin of the six texts, a
floor of 0.98/0.98, and one entry in each baseline: the rows went 73 → 74 with no
other entry changed, the heading baseline keeps 1 of 1, and the ratchet reads
**74 of 74**.

## C292 — join OCR lines only when their boxes overlap, refused (2026-12-13)

**Why.** C281 named this as the cheaper leftover: a join that is safe for
`03_backlit`'s labels and for a scanned paragraph. The rule measured: two OCR
lines join only when their boxes overlap vertically (`next.top < prev.bottom`);
otherwise they are two items.

**The geometry first.** The recogniser's boxes for consecutive lines, in pixels:

| page | gaps between the boxes | boxes that overlap |
|---|---|---|
| a six-line paragraph at 1.2 leading (drawn for this cycle, 150 dpi) | 6, 0, 6, −6, 6 | 1 of 5 |
| `03_backlit.png` | 26, 16, −8, 7, 12 | 1 of 5 |
| `05_photo.jpg`, as stored | 47, 0, 16, 12, 15 | 0 of 5 |
| `05_photo.jpg`, turned 4° flat | 60, 32, 32, 32, 32 | 0 of 5 |

A wrapped line's boxes normally sit 0–6 px apart, so "no overlap" is the usual
state of a paragraph's two lines, and a label's boxes can overlap.

**Measured with the rule in the layout, then reverted.**

| page | as it reads now | with the rule |
|---|---|---|
| six-line paragraph (drawn this cycle) | **2** | **6** |
| `03_backlit.png` | 6 | 6 |
| `05_photo.jpg`, as stored | 6 | 6 |
| `05_photo.jpg`, turned | 5 | **6** |
| `09_prose.png` | 4 | **6** |

**Exit check failed.** `03_backlit` and `05_photo` keep their lines apart ✓, and
the rule repairs the deskew splice (C285: turned 5 → 6) ✓, but the six-line
paragraph does not stay one item (2 → 6, every line its own) and `09_prose`
reads worse (4 → 6): its three-line paragraph splits three ways. The rule is not
kept; the tree is unchanged.

**Why the overlap test cannot decide.** `03_backlit`'s pair that must stay apart
overlaps by 8 px, and the paragraph's pair that must join sits 6 px apart. It is
the size cut (`size_changed`, half a point) that separates `03_backlit`'s pair
and cuts the drawn paragraph, not the boxes' overlap. The paragraph needs the
size cut gone between its lines; the labels need it kept. A test on the boxes'
overlap crosses both.

## Next steps, ranked (2026-12-13)

1. **Fix the deskew splice at its cause.** Measured and refused in C293. The unskew mapping inflates the
   boxes (45/48 px → 53/54 px), so `size_changed` stops cutting the pair on
   `05_photo` and the turn costs an item. Candidate: take `font_size` from the
   box as recognised, before the mapping.
2. **Keep the six-line paragraph as a page.** C276 and C292 drew it in `/tmp`
   and deleted it; the paragraph defect has no fixture and can regress unseen.
3. **A stale-binary guard.** Done: `scripts/check-binary-fresh.sh` (C293). An older `target/release` gave three wrong
   readings (C284, C294, C295). A check that refuses a reading from a binary
   older than the sources makes every number trustworthy.
4. **Test that the column cut stays off.** Measured in C293 on every corpus page. `column_band` runs on every page; a
   false band splits a one-column page. Assert `None` on the twelve
   single-column pages.
5. **A page where page mode and one-block mode disagree.** `12_heading` reads
   the same six under both, so the default is pinned by a page that does not
   discriminate.
6. **Provenance on every ratchet row.** Record the command and flags that made
   each row, so any number can be reproduced.
7. **An automatic before/after compare.** Diff every row on the previous commit
   against the working tree, so a low row that drops further is seen.
8. **Corpus pages the corpus lacks.** A real 8–12 line paragraph, three
   columns, a table in a scan, a checkbox form, a watermark, 100 dpi, colour,
   handwriting, a page turned 90° read with deskew.
9. **Owner decisions.** Push (four gates), the v0.3.3 tag and publish, the
   Windows leg. *Done 2026-12-26: v0.3.3 is published; code signing is still open.*

## C293 — the size of a turned line, refused; the column cut measured (2026-12-13)

**Why.** Plan item 1: on a turned page the unskew mapping inflates the line
boxes, so `size_changed` stops cutting two printed lines apart. The candidate:
take `font_size` from the box as the recogniser read it, before the mapping.

**Measured.** `05_photo` with `--ocr-deskew` still reads **5 items**. The splice
moves: `Monday to Friday 9:00 to 18:00` and `Saturday 10:00 to 16:00` join, and
`Saturday` with `Closed on public holidays` stay apart. On the turned page every
box is 29 px, so no pair differs by the half point the size cut needs, and the
pair that still joins is the one whose left edges agree within the column
tolerance.

Unchanged: `05_photo` as stored 6, `03_backlit` 6, `09_prose` 4, the fax 8.

**Refused; nothing kept.** `crates/pipeline/src/lib.rs` is back at `b774039`.

**The column cut, item 4, measured on all thirteen pages.** `column_band`
returns a cut for `09_prose.png` (x = 816) and `10_columns.png` (x = 648), and
`None` for the other eleven. So no single-column page is cut: the two pages it
cuts are the two set in two columns.

**Item 3, done.** `scripts/check-binary-fresh.sh` exits 1 when
`target/release/pdfextractor-cli` is older than any source file, and names the
newest one. Three readings were wrong for this reason (C284, C294, C295).

## C294 — the three deskew states as one enum (2026-12-13)

**Why.** C289 added `--ocr-no-deskew` beside `--ocr-deskew`, so `ConvertOptions`
held two booleans for three states, one of their four combinations meant
nothing, and each call site computed a threshold and then tested the second flag
to skip the estimate.

**Changed.** `ConvertOptions::deskew` is one `Deskew` value:
`Auto` (turn from `AUTO_DESKEW`), `Always` (`--ocr-deskew`, from `MIN_SKEW`) and
`Never` (`--ocr-no-deskew`, the page as stored). `Deskew::threshold()` returns
the angle or `None`, so both call sites read
`if let Some(threshold) = deskew.threshold() { … }` and no site looks at two
flags. `--ocr-deskew` now conflicts with `--ocr-no-deskew` in the parser.
Unused derives were dropped.

**Measured.** The readings do not move: `invoice_scan_skewed.png` 4 items with
no flag and 4 as stored, `05_photo` 6 with no flag and 5 with `--ocr-deskew`.
The two deskew tests pass.

**Gate.** `./scripts/test.sh --full --no-fail-fast`: 108 targets, **1,546
passed, 0 failed**.

## C295 — the page turned 6°, and the threshold set from it (2026-12-13)

**Why.** The automatic turn's threshold was 5.0, chosen as the middle of a gap:
4.00° was the most turned photograph, 10.00° the page page mode could not read,
and nothing sat between them.

**The page.** `13_skew6.png`: `CITY LIBRARY` and its five lines drawn at 150 dpi
and turned 6.0°, even light. It is the 14th page of the OCR corpus, with a
`ours` reference, a pin of 6 items and their six texts, a floor of 0.98/0.98 and
one row in each baseline (74 → 75).

**What the turn does at seven angles**, drawn the same way, read as stored
against turned (`--ocr-no-deskew` against `--ocr-deskew`); the score is the
share of the page's text matched to the known lines:

| angle | as stored | turned |
|---|---|---|
| 4.0° | 6 items, 100.0% | 6 items, 100.0% |
| 5.0° | 6, 100.0% | 6, 100.0% |
| 5.5° | 6, 100.0% | 6, 100.0% |
| **6.0°** | **6, 100.0%** | **6, 100.0%** |
| 6.5° | 6, 99.3% | 6, 100.0% |
| 7.0° | 6, 98.5% | 6, 100.0% |
| 8.0° | **7 items**, 81.0% | 6, 100.0% |
| 10.0° | **0 items**, 0.0% | 5, 99.6% |

**The threshold, set from the table.** Turning costs nothing at 6.0° and gains
from 6.5°; the photographed pages at 4.00° and the fax at 2.00° read worse when
turned (C285). `AUTO_DESKEW` is therefore **6.0**, the first angle where the
turn has no measured cost, one step under the first angle where it gains —
instead of the midpoint of the gap. The 6° page reads its six lines whole with
the turn and without it, so its pin holds either way.

**Checks.** `ocr_quality_test` 13 passed over **fourteen pages**; the corpus row
`13_skew6` reads 6 of 6, agreement 1.0; both baselines 74 → 75. Full gate:
**108 targets, 1,546 passed, 0 failed, 2 ignored**.

## C296 — what the skew estimate costs a batch, and the cap kept (2026-12-13)

**Why.** The automatic turn reads the angle on every recognised page, so a long
scan pays it once per page.

**The batch.** A 20-page scanned PDF built from the corpus pages at 150 dpi
(`/tmp/batch20.pdf`), read with `--ocr always`, twice each way:

| run | default | `--ocr-no-deskew` |
|---|---|---|
| 1 | 29,701 ms | 29,020 ms |
| 2 | 29,721 ms | 28,739 ms |

The estimate adds **0.7–1.0 s per 20 pages**, about **35–50 ms per page**, or
**2.4–3.3%** of the run. Both readings are 98 items: on a batch of upright pages
the turn changes nothing, so nothing it reads was turned.

The estimate alone — decode, ink scan, 97 candidates — is **61–96 ms per
150 dpi page** (277 ms at 300 dpi). In a batch its marginal cost is lower because
the page's own recognition overlaps it.

**Cheaper, kept: the point cap.** `MAX_POINTS` 400,000 → 40,000. The sweep
scores every ink point at each of the 97 candidate directions. The 150 dpi pages
do not move (86.8 → 88.7 ms, inside the noise); the 300 dpi page's estimate
falls **277 → 230 ms**; the batch falls about 0.2 s. Every drawn angle (4, 5, 6,
6.5, 7, 8, 10°) is still read exactly, and `05_photo` −4.00°, the fax 2.00° and
`invoice_scan_skewed` 10.00° are unchanged.

**Cheaper, refused: a downscaled page.** Measuring at a 1,000 px long edge made
the estimate **slower**: 160 ms per page against 88, and a batch of 31.4 s
against 29.6. The resize of a 2.2 MP page costs more than the smaller sweep
saves. Reverted.

**Skip: no other place.** The estimate is already skipped for `Deskew::Never`
and for pages read from a text layer. A page's turn cannot be known without
reading it, so there is no page where the estimate "cannot matter".

**Readings unchanged.** `invoice_scan_skewed` 4 items, `05_photo` 6, `13_skew6`
6, `09_prose` 4, the fax 8, `10_columns` 9. Floors 13 tests over fourteen pages;
ratchet 75 of 75. Full gate: **108 targets, 1,546 passed, 0 failed, 2 ignored**.

## C297 — the auto-turn reviewed: the test closures as one helper (2026-12-13)

**Why.** A fresh look at C289's pieces: the `no_deskew` field, the
`AUTO_DESKEW` constant and the test closures that ask for the turn.

**The field is already gone.** C294 replaced `deskew` + `no_deskew` with one
`Deskew { Auto, Always, Never }`. Only the two command-line flag names remain,
which is what a caller writes.

**The constant stays.** `AUTO_DESKEW` is read in exactly one place,
`Deskew::threshold`, and it carries the measurement that sets 6.0 (C295). Moving
6.0 into the match arm would put that reasoning inside an expression and lose a
name the code and the records cite. `MIN_SKEW` is the same case. Both are kept.

**The closures were three, not two.** `a_skewed_scan_is_turned_flat_and_read`,
`a_straight_page_is_left_alone_by_deskew` and
`a_skewed_scan_pdf_is_turned_flat_and_read` each opened with the same eighteen
lines: build the arguments, push `--ocr-deskew` or `--ocr-no-deskew`, run, parse.
They now call one helper, `read_ocr(ws, input, name, turned)`, and keep only
what each one measures. The flag's meaning is "turn the page", so the parameter
is `turned` rather than `deskew`, which named the pass and not the request.

**Checks.** The three tests pass. Full gate: **108 targets, 1,546 passed,
0 failed, 2 ignored**.

## C298 — the turn chosen from the reading, refused (2026-12-13)

**Why.** The turn was a fixed angle. Candidate: read a page as stored, and when
that reading has no words or a mean word confidence under 92, read it again
turned and keep the better reading (more words, then higher confidence). The
constant angle and `AUTO_DESKEW` would go.

**What the confidence says.** Stored reading against the turned one, per page:

| page | stored words / confidence | turned words / confidence |
|---|---|---|
| `05_photo` | 23 / 96.1 | 23 / 96.3 |
| `03_backlit` | 32 / 94.4 | 32 / 96.2 |
| `02_skew` | 23 / 96.5 | 23 / 96.3 |
| `09_prose` | 30 / 96.4 | blank |
| `13_skew6` | 26 / **90.5**, 9 lines | 23 / 96.0, 6 lines |
| drawn 6.5° | 23 / 94.1 | 23 / 96.2 |
| drawn 7.0° | 23 / **89.4** | 23 / 96.4 |
| drawn 8.0° | 27 / **89.1**, 9 lines | 23 / 96.2 |
| `invoice_scan_skewed` | **no words** | 12 / 94.1 |
| drawn 10.0° | **no words** | 23 / 96.4 |

92 sits between the pages that must turn (90.5 and below) and the pages that
must not (94.1 and above).

**The reading.** `13_skew6` was read twice in one engine: stored first, then
turned. The turned reading's boxes came out taller by about 6 pt, and the layout
labelled its first item **`title`** where the reference says **`paragraph`**.
Texts matched, six items either way, so the row lost its label, not its words.

**Exit check failed.** Floors held (13 tests over fourteen pages). The ratchet
read **75 of 75 rows** and reported one document worse:

```
13_skew6: rows that differ 0 → 1, text recall: agreed 6 → 5 of the reference's 6
```

**Refused; nothing kept.** `crates/pipeline/src/lib.rs` is back to `Deskew`
with `AUTO_DESKEW = 6.0`; `13_skew6` reads `paragraph` again and its six texts
match the reference. The likely cause of the taller boxes is the stored read
before the turned one in the same engine — a reading the candidate would have to
reset, and a reason the constant-angle rule is the simpler one for now.

## Follow-ups, ranked (2026-12-13)

1. **A canary that proves the ratchet fails.** Hand it a reading with one line
   cut and expect a complaint. Today every row passes, so nothing shows the
   ratchet can fail at all.
2. **Per-page floors and placement checks.** Done in C300 for the three-page
   scan and for every box. The rest of this item — a floor per page with its own
   margin — is C300's page checks, which assert the page's lines rather than a
   score.
3. **A cache key that includes the reading's version.** Measured: there is no
   OCR cache. `PDFE_CACHE_DIR` holds the bridge's LibreOffice packages, keyed by
   the input bytes, the target and the writer's version, so a stale reading
   cannot come from it. Nothing to change; recorded and closed.
4. **The paragraph page, then the paragraph fix.** Draw the six-line paragraph
   as a real page; keep it out of the pinned rows until the size rule stops
   cutting it.
5. **Row provenance in the baseline.** Record the command and flags beside each
   row's numbers, so any row can be reproduced.
6. **A page turned 7°, as a fixture.** `13_skew6` reads the same either way, so
   it pins neither side of the threshold; a 7° page pins the gain.
7. **A page turned 4° with close lines.** The deskew splice only appears where
   the mapping makes two boxes the same height; no row has that shape.
8. **Corpus shapes the corpus lacks.** Handwriting, a faded receipt, a stamp
   over text, a 90° page read with deskew, a perspective tilt, three columns, a
   table in a scan, a checkbox form, a blank sheet.
9. **A faster ratchet for iteration.** Measure what its 200 s spends time on,
   and allow a named subset for a change under review.
10. **A mixed-orientation multi-page scan.** One sheet of the three stored
    sideways with no EXIF tag: page splitting and the quarter turn together.

## C300 — the corpus measured page by page, and every box on its page (2026-12-13)

**Why.** The three-page scan (C299) is scored as one document, so a page that
loses a line can sit inside a document that still clears 0.98, and nothing
checked that a recognised box lands on the sheet it belongs to.

**Changed, in `crates/cli/tests/ocr_quality_test.rs`.** Two checks per document:

- **Each page holds its own lines.** The manifest's lines are split by the
  pinned page count, and every line must appear among the items whose
  `prov.page_no` is that page. A page that loses a line now fails by name.
- **Every box lies on its page.** Each item's box must sit within its page's
  size, 2 points of tolerance. A reading that places a line off the sheet fails.

**Measured.** `ocr_quality_test`: **13 passed** over fifteen pages, including
the three-page scan's twelve items on three pages.

**The cache, measured and closed.** `PDFE_CACHE_DIR` holds the bridge's
LibreOffice packages (`crates/formats/src/lib.rs`), keyed by the input's bytes,
the target format and the writer's version. No OCR reading is cached, so a
stale cache cannot serve an old reading.

**Remaining.** The canary (needs a doctored `Line`), the paragraph page and its
fix, row provenance, the 7° and 4° pages, the missing page shapes, a faster
ratchet for iteration, and the mixed-orientation scan.

## C301 — the size cut on the line's own height, and deskew as the default (2026-12-13)

**Why.** C292 and C293 both blamed the 05_photo join on the box the page turn
grows back. The turn makes 45 and 48 px into 53 and 54, so the 0.5 pt size
change cannot fire. If the cut read the line's own height instead, the join
would go, and turning a page could become the default.

**Built.** `Span`, `Cell`, `Row`, `Run` and `LogicalLine` carry `own_size`, the
font size the run's own box gives before the turn. `size_changed` compares it.
Every other rule keeps the grown box.

**Measured, and worse.**

| reading | before | after |
|---|---|---|
| `05_photo` stored | 6 items | 6 items |
| `05_photo` turned | 5 items | **4 items** — three lines joined |
| `13_skew6` stored (auto turn) | 6 items | **5 items** |
| `13_skew6` turned | 6 items | 5 items |
| fax turned | 8 items | 8 items |

The item floors test failed on `13_skew6.png (+6° · even): 5 item(s), recorded
6`. The cause is the opposite of the guess: on a turned page every line's own
box is the same height — 29 px each — so the own height has no difference at
all. The grown box's difference was the only cut firing there. Reverted.

**Deskew as the default: no.** With the code as it stands, every corpus document
was read twice, stored and with `--ocr-deskew` (a turn from half a degree):

| | stored | turned |
|---|---|---|
| 14 of 15 documents | — | identical text and item count |
| `05_photo.jpg` | 6 items | **5 items** — `Saturday 10:00 to 16:00` and `Closed on public holidays` join |

One document reads worse, so the default stays at 6 degrees (`AUTO_DESKEW`).

**What the join needs.** A cut that fires on the turned page without the grown
box's size step: the two lines' own boxes are 29 px each with a 32 px gap, and
the paragraph gap rule reads a 3.4 pt gap on the mapped boxes. The next attempt
should decide the gap on the own boxes too, not the size alone.

## C302 — the column cut reads a page that is already decoded (2026-12-13)

**Why.** Every recognised page was decoded up to three times: once for the
despeckle pass, once for the skew estimate, and once more inside the column cut
so that it could find the band between two columns. The third decode bought
nothing the first two had not already done.

**Changed.**

- `preprocess::prepare_page` decodes a page once and runs both passes on the
  grey pixels it gives: despeckle, then the turn. It returns the page to
  recognise (the caller's own bytes when neither pass changed it), the grey
  page, the tilt and whether the page was turned.
- `OcrEngine::recognize_page_with(bytes, Some(&gray))` hands the cut those
  pixels; `split_at_column_band` now takes a grey page instead of the encoded
  bytes. `recognize_page` keeps the old path and decodes once when given no page.
- The pipeline calls `prepare_page` and `recognize_page_with` once per page;
  a page the passes fail to prepare falls back to its own bytes and no grey.

**Readings unchanged.** `10_columns.png` reads the same nine lines, column by
column; `11_flat_300dpi.png` reads the same six items. The floors test: **13
passed**. The ratchet: **1 passed**, all 76 rows. `pdfextractor-ocr-engine`
tests: **23 passed, 1 ignored** and **5 passed**.

**Not faster, and measured.** `11_flat_300dpi.png`, three runs each:

| | runs |
|---|---|
| before | 2.92 s, 3.00 s, 3.05 s |
| after | 2.87 s, 2.96 s, 3.00 s |

The decode was not the bottleneck; Tesseract is. The change removes the work
rather than the time, so the gain is not visible here.

**Not done: skipping the cut.** The cut already returns at once for a page
narrower than 40 px or shorter than 20, and its scan is one ink count per fourth
row. With the decode gone there is nothing left for a "cannot be two columns"
test to save that a measurement would show.

## C303 — the title page, and the mode that loses it (2026-12-13)

**Why.** Page mode became the default in C278 because a single-block reading lost
a page's heading. That gain rested on C265's scratch page only; no document in
the corpus failed when the mode was changed.

**The search.** Seventy shapes were drawn and read twice, each with page mode and
with `--psm 6`: a heading 26–100 px, bold and regular, tight and apart, left and
centred, with and without a photograph's lighting, blur and a 2–4° turn. **No
page folded a heading into the body line.** Tesseract's line finder keeps a
heading on its own baseline; the single-block mode loses it or breaks it into a
stray item instead.

What every one of those pages does show is the loss. At a title 70 px and a
10 px gap, page mode reads four items with the title first and `--psm 6` reads
three, the title gone.

**Added.** `14_title.png`, drawn by `title_page()` in
`test-data/make_photo_corpus.py`: `RIVER PORT` at 70 px above a three-line
paragraph. Pins: four items, their texts, a floor of 0.98/0.98, and the reference
`test-data/golden/ours/14_title.json`.

**Measured.** Page mode: 4 items, the title first. `--psm 6`: 3 items, the title
gone. Both baselines gained the one row: **77 rows**, and the new one reads
4 rows, 4 the same, agreement 1.0, its labels `title` 1 and `text` 2.

**Note.** The user asked for a page where the heading is *folded into* the body
line. No such page was found; the recorded page is the one that shows what page
mode buys, which is the heading read at all.

## C304 — the splice read from the page's own leading, refused (2026-12-13)

**Why.** C301 tried the size cut on the line's own height and every turned box was
29 px, so the cut never fired. The next signal was spacing: the gap between two
lines' tops against the page's own leading, which the turn does not grow the way
it grows a box.

**Built.** `Span` carried `own_box`, the box the recogniser drew, through
`Cell`, `Row`, `Run` and `LogicalLine`; the paragraph loop read the page's own
leading as the middle top-to-top step, and a pair of OCR lines at one edge broke
when their own tops stood 1.5 leadings apart.

**Measured on the turned page, and refused.** A probe printed every pair of
`05_photo`'s reading:

```
--ocr-deskew
  Saturday -> Closed    own 190.08 -> 219.36 (gap 29.28)  grown gap 3.36  lefts 43.68 / 46.56
  Monday   -> Saturday  own 160.80 -> 190.08 (gap 29.28)  grown gap 3.36  lefts 42.24 / 43.68
  page leading 29.28
stored
  Monday   -> Saturday  own 164.16 -> 196.80 (gap 32.64)
  Saturday -> Closed    own 196.80 -> 224.16 (gap 27.36)
```

On the turned page **every pair is exactly one leading apart, 29.28 pt**: the
ratio the new rule tests is 1.00 for the spliced pair and for all the others.
The even spacing is the recogniser's, not the page's. The stored page is uneven
(22.08, 32.64, 27.36, 30.24) and that unevenness is what the C249 label gap
reads.

A second signal was tried in the same run — two OCR lines at one edge, neither
running across its column, are two entries — and the pair still joined: the
residual turn drifts the left edges by 1.44 to 2.88 pt a pair, so the spliced
pair is 2.88 pt apart, outside the 2.0 pt the same-edge test allows.

**Result.** `05_photo` turned **5 items**, not 6, both ways. Reverted; nothing
was kept, the readings are as C303 left them, and the default turn stays at 6
degrees.

## C305 — the six-line paragraph page, pinned as it reads (2026-12-13)

**Why.** C276, C281 and C292 all measured the paragraph defect on a page drawn to
`/tmp` and thrown away: at a 1.2 leading the reader cuts one line off a paragraph
and reads two items where the page sets one. Nothing in the corpus failed when a
change made that worse.

**Added.** `15_paragraph.png`, drawn by `wrapped_page()` in
`test-data/make_photo_corpus.py`: six lines of one paragraph at 1.2 leading,
body 26 px on the 150 dpi page. Its six lines are the manifest's ground truth, so
the characters still score 100% while the itemisation is wrong.

**The reading, pinned.**

```
1. The harbour office keeps the dredging record in two ledgers, one for the
   berths and one for the yard, and every entry is signed by the officer on duty
   when the vessel came in. A missing signature is held over to the next watch and
2. reported to the port authority in the morning.
```

**Pins.** `PINNED_ITEMS` 2, `PINNED_TEXTS` the two items, a floor of 0.98/0.98,
the reference `test-data/golden/ours/15_paragraph.json`, and the page count of
one. Both baselines gained the row: **78 rows**, the new one reading 2 rows, 2 the
same, agreement 1.0, its label `text` 2.

**What the pin does.** The pin is the reading as it stands, so a change that
splits the paragraph further, loses a line or reorders the two items fails by
name. A change that *fixes* it — one item for the six lines — also fails, which
is the point: the fix has to move this pin deliberately, with the measurement in
hand.

**Note.** At 1.3 leading the same page reads six items, one per line, which is
the other side of the same defect. That case is left to a cycle that has the
reading it should be; this page holds the 1.2 one.

## C306 — the image path's passes share one decode (2026-12-13)

**Why.** C302 gave a PDF page one decode for despeckle, the skew estimate, the
turn and the column cut. A page that arrives as a picture file — every page of
the photo corpus — still took its own path, and that path decoded the image for
the despeckle pass, again for the estimate and once more inside the column cut.

**Changed.** The image path in `crates/pipeline/src/lib.rs` now calls
`preprocess::prepare_page` once and `recognize_page_with(png, Some(&gray))`, the
same shape the PDF path has taken since C302. The pixels the passes see are the
same bytes in the same order, so the readings are the same: `05_photo` and
`13_skew6` read the six items they read before, item for item.

**Cost, measured on this machine (release, five runs, median).**

| page | one decode | despeckle + estimate + turn, before | after |
|---|---|---|---|
| `05_photo.jpg` | 18.7 ms | 358.4 ms | **343.4 ms** |
| `13_skew6.png` | 11.3 ms | 352.2 ms | 366.1 ms (noise) |

End to end through the binary, five runs each:

| page | before | after |
|---|---|---|
| `05_photo.jpg` | 1.63–1.86 s | **1.53–1.77 s** |
| `13_skew6.png` | 2.05–2.19 s | 2.04–2.16 s |

**The premise, measured.** The decode is 11–19 ms here, not 33–46 ms, and the
pass is about 350 ms rather than 60–88 ms: the turn is the cost (233 ms of the
pass, C285), the decode is not. One decode is saved per page, about 5% of the
pass, and the end-to-end saving is inside the run-to-run spread because
Tesseract's recognition is ~1.2 s of the 1.6 s. The change is kept for the work
it removes, not for a visible speed-up.

**Checks.** Item floors: **13 passed** over seventeen pages. Ratchet: **1
passed**, no row worse. Readings identical before and after.

## C308 — the column band, held to the two pages it belongs on (2026-12-13)

**Why.** The cut that splits a two-column scan at the band between the columns
fires from `column_band`, and nothing tested where it fires. A band found on a
single-column page cuts one of its lines in two; a band missed on the
two-column page leaves the columns spliced. Neither shows in a reading test: the
words survive either way, in the wrong items.

**Added.** `the_column_band_fires_on_the_two_column_pages_only` in
`crates/ocr-engine/src/lib.rs`, beside `column_band` so it reads the real
function. It walks every page image in `test-data/photos` and asserts:

- `09_prose.png` and `10_columns.png` have a band, and its cut lies between 0.3
  and 0.7 of the page's width — between the columns, not at an edge;
- every other page image in the folder has none.

**Measured.** The fifteen drawn pages: a band on `09_prose.png` at x = 816 of
1240 (0.66) and on `10_columns.png` at 648 (0.52), and on none of the other
thirteen — `01` to `08`, `11` to `15`. The test: **1 passed**, 27 s.

**Note.** The corpus's single-column drawn pages number thirteen today, not
eleven: `12_heading`, `13_skew6`, `14_title` and `15_paragraph` joined the
corpus after the count in the request was made. The test holds all of them.
**The suite's own count.** The new test moves the workspace suite from 1,548 to
**1,549**; `plan.md`'s suite-facts line and the release notes say so, and
`documented_test_counts_match_the_test_list` passed after the change.

## C309 — the paragraph page at 1.3 leading (2026-12-13)

**Why.** C305's page holds the 1.2 leading case: the reader cuts one line off the
paragraph and reads two items where the page sets one. The other side of the same
defect — the paragraph cut apart — had a page only in `/tmp`, measured once
(C276) and thrown away. Nothing in the corpus failed when a change split a
paragraph further.

**Added.** `16_paragraph_13.png`, drawn by the same `wrapped_page()` in
`test-data/make_photo_corpus.py` with `leading=1.3`: the six lines of C305's
paragraph at 1.3 leading, body 26 px, square to the frame, even light. The
drawer is chosen by the page's own name, so the two pages share one list of
lines. `corpus.json` gained the one entry; the other pages regenerate
byte-identical.

**The reading, pinned.**

```
1. The harbour office keeps the dredging record in two ledgers, one for the berths and one for the
2. yard, and every entry is signed by the officer on duty when the vessel came in. A missing
3. signature is held over to the next watch and
4. reported to the port authority in the morning.
```

**Pins.** `PINNED_ITEMS` 4, `PINNED_TEXTS` the four items, a floor of 0.98/0.98,
the reference `test-data/golden/ours/16_paragraph_13.json`, and the page count of
one. Both baselines gained the row: **79 rows**, the new one reading 4 rows, 4 the
same, agreement 1.0, its label `text` 4, and no heading kept or theirs.

**Note.** At 1.3 leading the page reads **four** items, not one per line: the cut
falls after the second line and after the fourth, and the pairs either side stay
joined. The note under C305 said 1.3 gives six items; this page says otherwise at
body 26 px, so the pin is the four-item reading and the older note stands as what
a differently drawn page showed.

**Checks.** Floors and pins: **13 passed**, 0 failed, 237 s. New page: 4 items,
100.0% / 100.0%; aggregate 100.0% / 100.0% over eighteen pages.

## Closed — the 05_photo deskew splice, and the two routes that cannot fix it (2026-12-13)

**The defect, as it stands.** `05_photo.jpg` reads **6 items as stored** and **5
turned by `--ocr-deskew`** (a turn from half a degree): `Saturday 10:00 to 16:00`
and `Closed on public holidays` join into one item. No word is lost; the join is
the paragraph rule's, and of the fifteen documents measured in C301 it is the
only one that a gentle turn makes worse. So `AUTO_DESKEW` stays at 6 degrees, and the corpus reads the
page as stored. The 6-item stored reading is pinned.

**What closes it.** Two rules were built to cut that pair on the turned page, and
both read pages worse. The pair is not distinguishable by its own size or its own
spacing, so neither route should be tried a third time.

### Refusal 1 — the size cut on the line's own height (C301)

The turn grows the box the size was read in (45 and 48 px → 53 and 54), so the
0.5 pt size step cannot fire. The fix carried `own_size` through `Span`, `Cell`,
`Row`, `Run` and `LogicalLine` and compared it.

| reading | before | after |
|---|---|---|
| `05_photo` stored | 6 | 6 |
| `05_photo` turned | 5 | **4** — three lines joined |
| `13_skew6` stored (auto turn) | 6 | **5** |
| `13_skew6` turned | 6 | 5 |
| fax turned | 8 | 8 |

The item floors failed on `13_skew6.png (+6° · even): 5 item(s), recorded 6`.
**Cause:** on a turned page every line's own box is the same height — **29 px
each** — so the own height carries no difference to cut on. The grown box's step
was the only cut firing there.

The same cycle measured deskew-as-the-default over the whole corpus: 14 of 15
documents identical, `05_photo` 6 → 5. Refused for the same reason.

### Refusal 2 — the splice read from the page's own leading (C304)

`Span` carried `own_box`; the paragraph loop read the page's own leading as the
middle top-to-top step, and a pair of OCR lines at one edge broke when their own
tops stood 1.5 leadings apart. A probe printed every pair of the turned reading:

```
--ocr-deskew
  Saturday -> Closed    own 190.08 -> 219.36 (gap 29.28)  grown gap 3.36  lefts 43.68 / 46.56
  Monday   -> Saturday  own 160.80 -> 190.08 (gap 29.28)  grown gap 3.36  lefts 42.24 / 43.68
  page leading 29.28
stored
  Monday   -> Saturday  own 164.16 -> 196.80 (gap 32.64)
  Saturday -> Closed    own 196.80 -> 224.16 (gap 27.36)
```

**Every pair on the turned page is exactly one leading apart, 29.28 pt**, so the
ratio the rule tests is **1.00** for the spliced pair and for all the others. The
even spacing is the recogniser's, not the page's: the stored page is uneven
(22.08, 32.64, 27.36, 30.24), and that unevenness is what the label-gap rule
reads. A real two-paragraph page would need a step the page does not show.

The second signal in the same run — two OCR lines at one edge, neither running
across its column, are two entries — also left the pair joined: the residual turn
drifts the left edges by **1.44 to 2.88 pt** a pair, so the spliced pair is
**2.88 pt** apart, outside the **2.0 pt** the same-edge test allows.

**Result.** `05_photo` turned still reads 5 items. Reverted; nothing kept.

### What would be needed

A signal from outside the line's own box and the page's own leading: a different
segmentation of the page (a block or column pass that sees the two lines as one
text column), or a size the recogniser cannot supply. The size route and the
leading route are closed on these numbers.

**State after closing.** The tree is as C309 leaves it. `05_photo` reads 6 items
stored and 5 turned; the corpus reads it stored, its floor and pin hold the 6, and
`AUTO_DESKEW` is 6 degrees. Nothing here is a pending task.


## C310 — the ten follow-ups, measured in one cycle (2026-12-13)

**Why.** The C309 close left a ranked list of ten follow-ups for the corpus and
the ratchet. This cycle does all ten: five pages and one image-only PDF join the
corpus, four tests are added, and the two baselines move once, with additions
only.

**Added pages**, drawn by `test-data/make_photo_corpus.py`; each is scored like
every other page and pinned as it reads:

| page | drawing | reading |
|---|---|---|
| `17_paragraph_pair.png` | two three-line paragraphs at 1.2 leading, a 0.6 em gap | 3 items: the cut before the first paragraph's last line |
| `18_skew65.png` | the library page at 6.5° | 6 items |
| `19_exif8.jpg` | the invoice stored a quarter turn clockwise, EXIF 8 | 6 items, upright |
| `20_small_print.png` | the library page at 8.2 points (17 px) | 6 items |
| `21_indent_bold.png` | an indented first line and a bold second line | 4 items |
| `photo_scan.pdf` | `05_photo`'s pixels as an image-only PDF | 6 items through the PDF path |

`test-data/make_image_only_pdf.py` writes the PDF: one `/DeviceRGB` image,
`/FlateDecode`d, no font and no text operator, page and picture the same size.
`19_exif8.jpg` is the other quarter turn from `06_rotated.jpg`'s orientation 6.

**The four tests.**

- `the_turned_photo_reads_five_items_with_the_deskew_flag`: `05_photo.jpg` read
  with `--ocr auto --ocr-deskew` reads **5** items and their texts are pinned.
  Nothing pinned the turned side of the closed C304 item before this.
- `every_page_written_beside_the_corpus_is_in_its_manifest`: every file in
  `test-data/photos/` is in `corpus.json` or is `10_columns.png`, the page held
  by its own test instead of a floor; and every manifest entry's file exists.
- `one_page_read_twice_writes_the_same_bytes`: `01_flat.png` at `--parallel 1`
  and at `--parallel 4` writes identical JSON.
- `PINNED_BOXES`: `01_flat.png` (six boxes) and `15_paragraph.png` (two) pin
  every item's box to half a point, so an item that keeps its words and moves on
  the page fails by name.

**Measured.** All 24 corpus pages at 100.0% characters and 100.0% words; the
aggregate is **100.0% / 100.0%** over 24 pages. Both baselines gained the six
new rows: **85 rows** each. The suite moves from 1,549 to **1,552** tests.

**Note — the EXIF 8 page, and a fixture that was wrong.** The first drawing of
`19_exif8.jpg` wrote no tag: the generator wrote an EXIF block for orientation 6
only. That page read as one item, sideways, with its six lines joined in reverse,
and the reading looked like a defect in the reader. With the tag written for
orientation 8 as well, the page comes back portrait and reads six items: the
reader honours both quarter turns. The fixture was corrected, and the page joined
the corpus instead of being written beside it.

**Note — the two-paragraph page.** The page is two paragraphs and reads three
items, not two: the same cut that takes the last line off the 1.2 leading
paragraph falls inside the first paragraph here, while the wider gap between the
paragraphs is cut where it should be. The page therefore holds the defect and the
gap in one reading, and a fix has to move this pin deliberately.

**Checks.** Floors and pins: **16 passed**, 0 failed, 284 s (the file now holds
24 scored pages). Baselines: 85 rows each, additions only.

## C311 — the paragraph rule reads a scanned paragraph whole (2026-12-14)

**Why.** C305, C309 and C310 pinned the same defect from three sides and each pin
was the reading as it stood: `15_paragraph` at two items, `16_paragraph_13` at
four, `17_paragraph_pair` at three. The three pages say one thing between them:
the paragraph rule was reading the recogniser's boxes where the page states its
leading.

**The measurements that named the cause.** Every line box was read through the
real pipeline first, so the fix was chosen from numbers and not from the drawing:

| page | box gap / estimated size | what cut the paragraph |
|---|---|---|
| `15_paragraph` (1.2) | 0.30 em on every pair | `ends_paragraph`: the ragged last line came within 1.5 em of the leaf's right edge |
| `16_paragraph_13` (1.3) | 0.40 em on every pair | the label rule's own knife edge: 3.84 pt against `0.4 × 9.6`, so rounding chose the cuts |
| `17_paragraph_pair` (1.2) | 0.30 em inside, 1.30 between | the last line's box is 20 px not 25, a 1.92 pt "size step" |

The same sweep measured the labels that must stay apart: `01_flat` 2.34 em,
`20_small_print` 0.44, `14_title` 0.50, `12_heading` 1.57, and the fax's
`Date:`/`Pages:` pair 0.52.

**What changed**, in `crates/layout/src/lib.rs`, OCR lines only:

- `stacked_labels` takes `OCR_WRAPPED_GAP` (0.45 em) when either line runs across
  `COLUMN_LINE_SHARE` (0.45) of the page's width, and `OCR_LABEL_GAP` (0.4)
  otherwise. A line of many words draws the tallest box its type can draw, so the
  page's leading reads narrower against it; the corpus's labels stop under 0.38 of
  the width and its wrapped lines run past 0.46.
- `ends_paragraph` does not cut two OCR lines at one left edge: a scanned page's
  right edge is ragged, so a line that "starts full" there proves nothing.
- `size_changed` does not cut a wrapped line from a short line under half its
  width (`wrapped_last_line`): that short line is the paragraph's own last line,
  and its smaller box is the shorter word run.

**What it reads.** `15` **two → one item**, `16` **four → one**, `17`
**three → two**, and `21_indent_bold` **four → three** (its last line joins the
bold line; the bold line still stands on its own, because it is heading-shaped).
Every other page of the corpus is unchanged, item for item, including the five
fax turns' 8 of 8 and the two-column page's 9 items.

**Pins moved on purpose.** `PINNED_ITEMS`, `PINNED_TEXTS` (one `PARAGRAPH_ITEMS`
const shared by the two six-line pages), `PINNED_BOXES` (`15` at one box), the
four references in `test-data/golden/ours`, and `compare-baseline.json`, whose
four rows lose items and no characters. A new layout test,
`a_wrapped_ocr_paragraph_stays_one_item`, holds the 0.40 em page at one item, the
short last line with its paragraph, and two column lines 0.50 em apart at two.

**Checks.** layout **85 passed** and `real_corpus_test` **6**; `ocr_quality_test`
**16 passed**, 284 s, all 24 pages at 100.0% / 100.0% and the aggregate at
100.0% / 100.0%; `corpus_report_test` **17 passed, 1 failed** on the four rows the
merge moves, then green after `CORPUS_BASELINE=update`; the full local gate
(`scripts/test.sh --full --no-fail-fast`) **exit 0, 108 targets, 1,551 passed, 0
failed, 2 ignored**; `cargo clippy --workspace --all-targets -- -D warnings` and
rustfmt clean. The suite holds **1,553** tests.

## C312 — the corpus holds a ruled table (2026-12-14)

**Why.** The corpus had no page with a rule on it: every page is lines of text on
white, so a reader that took a rule for a character — a bar, or a run of dashes —
had no page that would say so.

**The page.** `22_ruled_table.png` is a heading, `DEPOT STOCK REPORT`, over a
table of three columns (`Item`, `Count`, `Location`) and four rows: a header and
three body rows. The rules are 3 px of 60 grey along every row and column
boundary, and each cell's text sits 22 px inside them.

**What it reads.** Five items at 100.0% / 100.0%: the heading, the header row,
and each body row whole with its three cells in the order the page sets them
(`Item Count Location`, `Cable reel 12 West bay`, …). The rules reach the reading
as nothing: no item holds a bar or a run of dashes. The labels vary by shape —
`title`, `section_header`, `paragraph`, `section_header` — and that is pinned as
it reads.

**Floor, pins, baselines.** The floor is 0.98 / 0.98; `PINNED_ITEMS` says 5 and
`PINNED_TEXTS` says the five lines. The row's reference is our own reading,
`test-data/golden/ours/22_ruled_table.json`, read with the manifest's flags like
every other scan row. Both baselines gained the row: `compare-baseline.json` at
5 rows and agreement 1.0, and `heading-baseline.json` at the page's 3 heading
items kept of 3. The corpus now holds **25 scored pages**, and the generator
draws the table from its own cell list, so the manifest's lines and the drawing
cannot drift apart.

**Checks.** `ocr_quality_test` **16 passed** in 290 s, the new page at 100.0% /
100.0% and the aggregate at 100.0% / 100.0% over 25 pages; `corpus_report_test`
**18 passed** after both baselines were regenerated with
`CORPUS_BASELINE=update HEADING_BASELINE=update`; the full gate **exit 0, 108
targets, 1,551 passed, 0 failed, 2 ignored**; `cargo clippy --workspace
--all-targets -- -D warnings` and rustfmt clean. The suite stays at **1,553**
tests: the page adds no test, only a row.

## C313 — the corpus holds a page in perspective (2026-12-14)

**Why.** Every photographed page before this one is a turn about the centre: the
same page at an angle. A camera held above the sheet makes the page a trapezoid.
Its lines stay straight, but no two are parallel, and the type shrinks towards
one edge. No rotation can undo that, and no page held the case.

**The page.** `23_perspective.png` is the library page, photographed square and
evenly lit, then warped by `keystone()`: the top row keeps the page's whole width
and the bottom row takes a band 110 px in from each side. The warp is in the
geometry, not only the pixels: the heading's left edge is at 53.8 pt and its box
is 16.8 pt tall, while the last line's left edge is at 44.6 pt and its box is
11.0 — the page leans and its type shrinks down the sheet. The generator holds
the warp as one number per page in `WARP`, apart from the turns, because this is
the other kind of projection.

**What it reads.** Six items at 100.0% / 100.0%: every line of the library page,
one item each, its own words. The paragraph rules are not fooled by the lean —
the six lines are the page's six items, whatever their box heights say.

**Floor, pins, baselines.** The floor is 0.98 / 0.98; `PINNED_ITEMS` says 6 and
`PINNED_TEXTS` says the library's six lines. The row's reference is our own
reading, `test-data/golden/ours/23_perspective.json`, read with the manifest's
flags like every other scan row. Both baselines gained the row:
`compare-baseline.json` at 6 rows and agreement 1.0, and `heading-baseline.json`
at the page's 1 heading kept of 1. The corpus now holds **26 scored pages**.

**Checks.** `ocr_quality_test` **16 passed** in 296 s, the new page at 100.0% /
100.0% and the aggregate at 100.0% / 100.0% over 26 pages; `corpus_report_test`
**18 passed** after both baselines were regenerated with
`CORPUS_BASELINE=update HEADING_BASELINE=update`; the full gate **exit 0, 108
targets, 1,551 passed, 0 failed, 2 ignored**; `cargo clippy --workspace
--all-targets -- -D warnings` and rustfmt clean. The suite stays at **1,553**
tests: the page adds no test, only a row.

## C314 — the preprocess and PDF-writer changes, reviewed (2026-12-14)

**What was cut.** C302 left one decode and one entry point, `prepare_page`, but
two older entry points survived it: `skew_angle` and `deskew_page`. No caller
uses them — the pipeline calls `prepare_page` — and only their own tests did, so
both are gone with their docs. Their coverage is not:
`one_decode_measures_and_turns` now holds the turn, the unchanged grid, a
straight page returned as its own bytes, and a page under the caller's threshold
left untouched; the fax budget test reads `prepare_page` too. The module note and
the pipeline's `unskew_bbox` doc point at `prepare_page`. The suite is one test
shorter: **1,552**.

**What was simplified.** The two image-only PDF fixtures each carried the same
20-line xref writer; it is now `test-data/pdf_bytes.py`, which both import, and
the one-use `stream()` in `make_three_page_scan.py` is inline. Regenerating both
PDFs writes the committed bytes back, so `git status` stays clean: the refactor
changed nothing in the fixtures.

**Checks.** `cargo test -p pdfextractor-ocr-engine --lib` **23 passed**, 1 ignored
(the cost bench); `cargo clippy --workspace --all-targets -- -D warnings` and
rustfmt clean; both PDF fixtures regenerate byte for byte; the doc gate **4
passed** and the suite count **1 passed** at the new total; the full gate
**exit 0, 108 targets, 1,550 passed, 0 failed, 2 ignored**. The suite holds
**1,552** tests, one fewer than before the cut.
