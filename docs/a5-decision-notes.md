# A5 — the three asks, and what each would cost

*Written 2026-12-02 for the owner's decision. Nothing here is implemented. The measurements
are this machine's (Tesseract 5.3.4, Leptonica 1.82, release benches); the effort figures are
estimates by one engineer and say so.*

## What is actually being decided

`requirements.md` asks for two things the plan does not do: **OCR written from the ground
up** ("learn from tasseract and write our own code") and **a GPU path if one is detected**
(question 2). A5 also named a **service mode**, and that third one is not in the brief at
all — it is the old plan's parity row against `docling-serve`, recorded as *deliberately out
of scope for v0.2.0*. So this is two decisions and one scope question, not three conflicts.

## What is borrowed today, and what is ours

| Layer | Where it lives | Whose |
|---|---|---|
| Recognition: binarise, find lines, decode glyphs, lexicons | Tesseract, via `leptess` 0.14.0 → `tesseract-sys` 0.5.15 / `leptonica-sys` 0.4.9 | borrowed |
| Trained data | `eng.traineddata` 4.0 MB, `osd.traineddata` 10.1 MB here; shipped beside the CLI | borrowed |
| Datapath resolution, language/PSM setup | `crates/ocr-engine/src/lib.rs` (~60 lines) | ours |
| Upright detection: 2–4 reduced-size recognitions per page, scored | same file, ~200 lines with its thresholds | ours |
| TSV → words and lines | same file, ~60 lines | ours |
| Despeckle, skew estimate, deskew | `crates/ocr-engine/src/preprocess.rs`, 469 lines | ours |
| Boxes into page space, layout, reading order, Docling export | `crates/pipeline` (5,004 lines) and `crates/layout` | ours |

The borrowed part is `recognize()`: set the image, supply a dpi, get text, get TSV — about
thirty lines. Everything else in the crate is ours, and the pipeline around it is ours. That
is the real shape of "from the ground up" here: a ground-up engine replaces **the model and
the line finder**, not the 1,200 lines written around them.

The boundary rule is already written down and was accepted: "commodity infrastructure is
reused (DEFLATE, ZIP, XML, image codecs, GPU API); the domain logic — PDF object model,
content-stream interpretation, layout analysis, Docling export — is implemented here", with
each reuse named in the crate's own manifest (`zip`, `quick-xml`, `flate2`, `image`,
`hayro-jpeg2000`, **`leptess`**, `imageproc`, `resvg`). That is why A1/A2 could close while
the recogniser stayed borrowed: the brief's "from the ground up" was bounded before this
plan, by the owner, and `leptess` is inside the boundary.

## 1. An OCR written from the ground up

**What it would take.** Five pieces, in the order that produces a readable page:

1. Binarisation (Sauvola or equivalent), connected components, line finding, baselines —
   enough segmentation to hand lines to a recogniser. Tesseract's own layout pass is decades
   of edge cases; ours only has to cover printed documents.
2. A recogniser: line crops into a CNN/LSTM or CTC model, a decoder, and a lexicon or
   character language model. This is the piece that decides whether the quality gate can be
   met at all.
3. Training: synthetic line rendering from fonts plus collected crops. The rendering side is
   the same trick `text2image` uses; the domain gap between rendered text and a photographed
   page is where projects of this kind spend their time.
4. Per-language models and data (today 123 languages come free with the install; German is
   already a test here).
5. Rust inference (tract, or ONNX Runtime) and the existing seam behind it.

**Estimates**, one experienced engineer:

| Phase | Estimate | What it buys |
|---|---|---|
| Recogniser for Latin print, synthetic training, Rust inference | 2–4 months | clean scans of the fixtures |
| Own line finder and page segmentation | 4–6 weeks | columns, furniture, the photographed corpus |
| Parity with today's floors | open-ended | see below |
| Each further language | 3–6 weeks | German is the first |

The floors it has to meet are Tesseract's readings: **99.4% characters / 98.3% words** over
the photographed corpus, seven of eight pages at **100%**, the softest at 95.6% / 87.0%, with
the German scan read by name. Those numbers are the hardest part of the project, and they are
the reason the estimate's third row is open-ended rather than a date.

**What it removes** — this is the genuine win, and it is a packaging win more than a
correctness one:

- no `libtesseract`/`libleptonica`/`libclang` at build time (the README's Requirements block,
  and the `--no-default-features` path that exists only for machines without them);
- no pinned `ubuntu-24.04` release image, which exists because Leptonica 1.86's bindings
  cannot be generated — a constraint the project inherited from someone else's headers;
- no Tesseract DLLs in the Windows archive, no `brew install tesseract` on macOS, no
  `libtesseract5`/`liblept5` declared by the deb;
- the ~4 MB shipped `tessdata` becomes an own model, almost certainly larger.

**What it risks.** The OCR floors are recorded against Tesseract's readings, so a new engine
re-records them. Re-record means re-reading every page and accepting what changed, page by
page — not lowering a number until the suite is green. A custom engine that passes by
lowering the floors is worse than the borrowed one, and the notes say so because that is the
predictable failure mode of this substitution.

**Options.**

- **A. Keep Tesseract (recommended).** The boundary rule already names `leptess`; the
  borrowed part is one function; the shipped data and the DLL handling are already done and
  gated by the release workflow.
- **B. A second engine behind the same seam.** `OcrEngine` is a four-method interface
  (`new`, `set_psm`, `detect_upright`, `recognize`), and only `recognize` needs a recogniser:
  the upright detector is ours and works on any engine that can read a reduced page. So a
  ground-up engine can land as `--ocr-engine own|tesseract` without the pipeline, the layout
  pass or the Docling export changing at all, and with its own floors until it earns the
  shared ones. This is the cheap path if the dependency has to go.
- **C. Replace now.** Not in this plan: months before the first parity run, and the 1,423-test
  gate would be measuring a moving engine while the release is pending.

**What would change the answer:** needing OCR on a class of machine where Tesseract cannot be
installed *and* the shipped DLLs/`tessdata` do not work. Then the engine becomes a packaging
requirement, and B is worth its cost.

## 2. A GPU path when one is detected

**The blocking fact: the current engine cannot use a GPU at all.** Tesseract 4.0's OpenCL
path works only for the legacy engine, "does not improve the performance", and was never
implemented for the LSTM engine
([release notes](https://tesseract-ocr.github.io/tessdoc/ReleaseNotes)). Tesseract 5.4.0
(June 2024) deleted the OpenCL code outright — +60/−3,900 lines
([PR #4220](https://github.com/tesseract-ocr/tesseract/pull/4220)). The CUDA request was
closed unplanned, with the maintainers noting GPU helps training rather than recognition and
that mass OCR is already efficient across CPU threads
([issue #4129](https://github.com/tesseract-ocr/tesseract/issues/4129)). This machine links
5.3.4, where OpenCL is off by default and experimental where it exists.

So "GPU if detected" is a **recogniser decision wearing a flag's clothes**. It needs a model
and an inference runtime (ORT with CUDA/DirectML/CoreML/ROCm, or candle/wgpu), a per-platform
driver matrix, a model to ship or download (tens to hundreds of MB), a fallback path, and a
second accuracy gate — GPU kernels are not always bit-identical to CPU ones, and this
project's gate is exact text agreement.

**What it would change:** the dependency graph (an inference runtime, its advisories and
licences now inside `deny.toml`'s all-features check), every release artifact and its
requirements row, the OCR floor test (per backend), and the measured-claims section of the
README.

**Cost:** 1–2 months to match today's readings with a pre-trained model, more if the model
must be trained (item 1). And **there is no way to measure the win from this tree** — no GPU
here, none in CI — so the project's own rule ("no speedup claim without a measurement") could
not be met.

**Does it buy what the ask wants?** Measured here: one page recognises in **458–476 ms** at
150 dpi, engine construction is 173–176 ms, and four threads give 1.76–2.18× on three
documents while `--parallel` already spans to 256 workers. A 1,000-page scan is about **eight
minutes on one thread and half a minute at sixteen**. The GPU improves single-page latency,
not batch throughput — and batch throughput is what the brief's parallelism setting is for.

**Options.**

- **A. Drop as stated (recommended).** It cannot be delivered on the current engine, there is
  no hardware here to verify a win, and its real content is item 1.
- **B. Narrow to the pixel passes.** Deskew, despeckle and rotation are ours and are plain
  pixel work; wgpu could take them in 2–4 weeks, per the old Phase 9. But they are a decode
  plus one pass, and the measured cost is recognition, so the win would be small — and still
  unmeasurable here.
- **C. Fold it into item 1.** A GPU-capable recogniser makes GPU a property of the new
  engine, not a feature of this one; then it is priced with the engine.

**What would change the answer:** a measured bottleneck in the pixel passes on a real corpus,
or a target class where single-page latency matters (interactive scanning). Neither exists
in the tree today.

## 3. A service mode

**Not in the brief.** `requirements.md` has no server line; the old plan's parity table put
`docling-serve` in the comparison and then put service mode in *deliberately out of scope for
v0.2.0*. A5's row called it a requirements ask; this note corrects that. It is a scope
question, not a conflict.

**What exists.** A one-shot CLI (`--input` file or directory, `--output`, `--parallel` clamped
at 256 against the brief's 1,000), per-run budgets in `crates/limits` (`--max-input-bytes`,
`--max-pages`, the parser clock, `--ocr-timeout` 600 s, checked between pages), a thread-local
OCR engine cached per Rayon worker (measured **−15% to −30%** per document against a fresh
engine), and a Tauri window that drives the CLI binary by `Command::new` — it is already a
client of the CLI's contract.

**What a service adds.** Process lifetime, a protocol, job lifecycle (submit / status / cancel
/ fetch), output storage and retention, concurrency limits, auth, logging and metrics, unit
files (systemd, launchd, a Windows service wrapper), and a network-facing input path where
today there is a file path. The conversion path itself needs no restructuring: `build_document`
takes options and a path, and the per-worker engine cache is a benefit in a long-lived process
rather than a hazard.

| Shape | Estimate | What it is |
|---|---|---|
| Loopback `serve` subcommand | 1–2 weeks | one request at a time, sync handlers, reuses the pipeline and budgets, token file, no persistence |
| Single-node service | 4–8 weeks | queue, cancel, concurrency caps, retention, health, logging, unit files, docs |
| Multi-tenant hosted | months | authn/z, quotas, isolation, object storage, deployment — a different product with its own security posture |

**A dependency note that matters.** The workspace has **no async runtime at all** — no tokio,
axum or hyper anywhere in `Cargo.toml`. Adding one is the largest dependency decision since
the round that deleted four crates, and `deny.toml` would then gate the whole async graph.
A loopback-only server on `std::net` with a hand-rolled request line keeps the graph as it is;
that is only defensible because the surface is loopback and one user, and it is the narrow
option worth naming.

**Options.**

- **A. Defer (recommended).** Nobody outside that parity row has asked; the window already has
  a working contract with the CLI; a server is a product, not a finishing step.
- **B. Narrow `serve`, loopback only, no async stack, after A4.** Exit check: a request
  converts a directory, and the bytes match what the CLI writes for the same input.
- **C. `docling-serve`-compatible REST.** Adds a second published contract to keep in step
  with Docling's — more than B, for a compatibility nobody has asked to match.

**What would change the answer:** a consumer that is not this window (a queue, a CI
integration, a web front end), or a host where conversions must be accepted while another
runs — one-shot lifetime is the only thing blocking either.

## What these notes do not decide

- Nothing here changes the finishing plan: A1 and A2 are closed, A4 is the owner's release
  rehearsal, and none of the three would move the 1,423-test gate before a release.
- The effort figures are estimates, not measurements. The measurements quoted are this
  machine's, from `engine_cost` and `document_cost`.
- The one factual correction: service mode is not in `requirements.md`, so it does not need a
  decision so much as a scope ruling.

## Recommendation, one line each

- **OCR from the ground up:** keep Tesseract through `leptess` — the boundary rule of reuse
  already names it and the borrowed part is one function; if it must go, it is a separate
  project behind the existing seam, not a cycle in this plan.
- **GPU when detected:** drop as stated — the current engine has no GPU path since 5.4.0 and
  the LSTM engine never had one, there is no hardware here to measure a win, and its real
  content is the recogniser project.
- **Service mode:** defer; if wanted, the loopback `serve` without an async runtime, after the
  release rehearsal.
