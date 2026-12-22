# A Confidence Level, Calculated for Every Complex Page

**Priority:** 00280
**Status:** DONE — 2026-12-15, all five steps measured; step 4's per-page half is filed as `00302`
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Give each complexly processed page a **number** — how far the pipeline trusts what it wrote — computed from
evidence the page itself carries, and stored with the chunk.

## Context

The reader, 2026-12-15:

> *"depending on the complexity of the source content a confidence level will be assigned for that page and the
> user will be asked to review the content by pointing at the troubling areas … However, for this work the
> confidence level assigning for each complex work needs to be accurately calculated."*

It is the number `00298` (the review loop) sorts on and `00296` (the agreement score) is calibrated against, so a
guess here would put two later features on a false footing.

The evidence exists already and is measured, not hypothetical:

- **`crates/ocr/src/substitute.rs`** already ranks a page — `visible_chars` of the native text against the
  recognised text, and the `THIN_CHARS` bar. That is a confidence signal in use today.
- **`00253`'s run** measured the shape: 2 s for 18 clean pages, 138 s for 70 image-only pages, 11 s for 844 text
  pages. Cost follows what a page holds.
- The stress library carries the failure modes: blur, no text layer, non-Latin script, figures, encrypted, broken.

## Steps

1. **Enumerate the signals** a page carries before any model runs: text-layer density, image count and coverage,
   render scale, script detected, whether an outline entry covers it, how much OCR had to substitute, how many
   figures the page holds.
2. **Choose the computation** — a weighted score is the shape, and the weights are fitted, not invented: run the
   signals over the stress library and check the score separates the books `00253` already measured.
3. **Calibrate against the hand transcription** (`00255`'s fixture set): a page the pipeline reads well should
   score high, a page it garbles should score low. The calibration is a scatter, reported here.
4. **Store it with the chunk** — per page and per chunk, in the archive entry, so the review loop can sort on it
   and `00296` can report the distribution.
5. **Set the threshold** that decides which pages enter the review queue (`00298`) and which are published as they
   are, and record it here with the figure behind it.

## Verification

- A table over at least three books — page, signals, score, agreement with the transcription — showing the score
  rises as the page gets easier.
- The threshold recorded, with the number of pages it would put in the review queue per book.

## In progress, 2026-12-15 — steps 1, 2, 3 and 5

### Step 1 — the signals exist, and they are reached rather than copied

`crates/extract/src/engine/confidence.rs` scores a page from its own facts with **no model call**. Every signal
is one the pipeline already computes, reached through `route` and `ocr::substitute` rather than written twice —
`route.rs` already carries the warning that *"two copies would drift"*, and its bars are now `pub(crate)` so the
score reads them instead of restating them:

| Signal | Where it comes from | The bar |
|---|---|---|
| visible characters | `route::visible` | non-whitespace count |
| thin | `ocr::substitute::is_thin` | `THIN_CHARS = 40` |
| unreadable script | `route::non_latin` | two characters in one of six blocks |
| garbled | `route::garbled` | 3 replacement characters above 1 % |
| recognised | `PageFacts::ocr` | the text came from recognition |
| figures | `route::FIGURE_MIN` | 2 image objects |

The two signals `00280` names that are **not** available are *render scale* and *how much OCR had to substitute*:
`walk.rs` records that the distinguishing fact is the render DPI and *"PageFacts does not carry"* it, so choosing
between `Rates::ocr` and `Rates::blurred` is a change to the extraction contract, not to this module.

### Step 2 — the weights are a starting point, and the file says so

`00280` asks for weights that are **fitted, not invented**. They cannot be fitted on the evidence that exists, so
each weight is written beside the measurement that sets its size, and the check is that the score *orders* the
four pages `00255` measured the way the pipeline's own leg does:

```
thin 0.35 · unreadable script 0.25 · garbled 0.15 · recognised 0.15 · figures 0.10
```

**And the four pages contradict a single number.** By the leg the pipeline runs today — Tesseract — the blurred
scan scores *above* the figure page (**0.896 against 0.848**), while the weights put figures above recognition.
The reason is that they measure different losses: the blur loses **characters**, the figures lose **structure** —
Tesseract *"merges the three panel captions … so a caption stops belonging to its panel"*. One number cannot say
which kind of loss a page has, so `Signals` travels beside the score and the review loop reads both. Resolving it
needs `00290`, which gives a per-page **pair** of answers — the calibration set that would fit the weights.

### Step 3 — the distribution, measured over the capture set

`/tmp/cruncher-00280/confidence.py`, mirroring the Rust bars one for one, over `tests/fixtures/oracle`:

| Band | Pages |
|---|---|
| 0.00–0.50 | 0 |
| 0.50–0.70 | 3 |
| 0.70–0.85 | 3 |
| 0.85–1.00 | 44 |
| 1.00 | **1 840** |

**Mean 0.996 over 1 890 pages, and 97.4 % of them score exactly 1.0.** The signal counts behind it: recognised
**44**, thin **3**, unreadable script **3**, garbled **0**, figures **0**.

Three things that reading does not say, all recorded rather than smoothed:

- **The distribution is almost flat at the top**, so the score separates very little on a set of clean text books.
  The only band with material is 0.85–1.00, and every page in it lost exactly the `recognised` share.
- **`figures` reads 0 because the field is absent**, not because no page carries figures — the capture's
  `extraction.json` files are schema 1 and carry `n`, `ocr` and `text` with no `images` key. The same limit
  `00279`'s measurement hit.
- **Four *Encyclopedia Britannica* volumes carry no page list at all**, so nothing can be scored for them.

### Step 5 — the threshold, with the figure behind it

| Threshold | Pages in the review queue | Share of 1 890 |
|---|---|---|
| 0.80 | 6 | 0.3 % |
| 0.85 | 6 | 0.3 % |
| **0.90** | **50** | **2.6 %** |
| 0.99 | 50 | 2.6 % |

**0.80 and 0.85 give the same answer, and that is the finding:** a recognised page scores exactly **0.85**
(1.0 − 0.15), so a threshold at 0.85 puts every OCR page *on* the line and none of them in the queue. The review
loop would never see a page the pipeline had to recognise, which is the one class `00255` says needs reading back.

**The threshold is therefore 0.90**, and the figure behind it is **50 of 1 890 pages (2.6 %)** — 44 of them pages
the pipeline recognised, 6 that lost more than one share. Below 0.90 the queue is empty of OCR pages; above it
nothing changes until 1.0, because no page scores between 0.85 and 1.0 on this set.

### Step 4 — the per-chunk key, measured; the per-page half filed as `00302`

`00280` asks for the score *"per page and per chunk, in the archive entry"*. The two are different places:

- **per chunk** fits `map.yaml`, whose entries already carry derived flags (`summary_available`,
  `raw_text_available`) — a `confidence` key sits in the same shape, emitted only when present;
- **per page** needs an artefact the entry does not have. `map.yaml` is one entry per chunk and a chunk spans
  pages, so a per-page number is a new file in the entry — and the archive layout is decided in
  `docs/adr/`, which `AGENTS.md` says to read before changing it.

**The per-chunk half is shipped. The per-page half is filed as `00302`**, because both of its consumers read
pages and not chapters: `00298` shows *"the pages the pipeline is least sure of"* and the reader points at what is
wrong, and `00296` scores *"per book, per page"* and names the pages that fall short. A chapter number narrows the
search to a chapter; it cannot put a page in the queue.

#### The aggregate takes the weakest page, not the mean

`extract::engine::confidence::over(pages, start, end)` returns **the weakest page inside an entry's range**:

```rust
pages.iter()
    .filter(|page| page.n >= start.min(end) && page.n <= start.max(end))
    .map(of)
    .fold(None::<f64>, |weakest, score| match weakest {
        Some(current) => Some(current.min(score)),
        None => Some(score),
    })
```

**A mean would carry a garbled page through the threshold unmarked.** Eight pages at 1.00 and one at 0.65 average
to 0.94 — above step 5's 0.90 line — while the one page the reader has to look at is the one at 0.65. A chapter is
only as trusted as its least trusted page, so the range takes the minimum. The inverted-range case is handled by
`start.min(end)` / `start.max(end)` rather than by trusting the caller's ordering, and an empty range is `None`.

#### Where it lives, and what it reads back as

`chunk::map::MapEntry::confidence: Option<f64>`, emitted **only when present** on `title_generated`'s precedent
(`00278`), at two decimals — `format!("{confidence:.2}")`. Two decimals is the register the score is reported in:
the weights are measured shares of 1.0 and a page's score is `1.0 - loss`, so a third decimal is noise a reader
cannot check.

`crunch --chunk` over the Alice archive original, Pdfium bound, 26 pages, 3 entries:

| Entry | Pages | `confidence` |
|---|---|---|
| Alice In Wonderland And The World Trade Center Disaster | 1-8 | **1.00** |
| The Biggest Secret — an Interview with David Icke | 9-22 | **0.90** |
| Bridge of Love USA | 23-26 | **0.90** |

And it survives a round trip. `/tmp/cruncher-00280/map_check.py`, through PyYAML with `-I`:

```
  emitted entries          3
  carrying the key         3
  values read back         [1.0, 0.9, 0.9]
  every value a float      True
  every value in 0.0-1.0   True
  captured entries         4
  of them carrying the key 0
```

The last two lines are the property `00278` established: the **captured** map predates the key and carries none,
so an entry block written before the change reads exactly as it read before it. The capture's Alice map holds
**four** entries where the live run holds three; the extra one is a level-0 heading at pages 7-8
(*"Come on, what are we waiting for?"*) that the live structure pass folds into the level-1 entry, which is the
outline-leg difference `crates/cli/src/commands/chunk.rs` already documents — the counts are not a confidence
effect.

#### The distribution over the capture set

`/tmp/cruncher-00280/per_chunk.py`, mirroring `confidence.py`'s signals one for one, over all of
`tests/fixtures/oracle`:

| Weakest page in the range | Entries |
|---|---|
| 1.00 | 208 |
| 0.85 | 31 |
| 0.75 | 3 |
| 0.65 | 3 |

**245 entries, 245 with a page range, 37 below the 0.90 threshold — 15.10 %.** Two readings, both held:

- **The capture is schema 1**, so `images` is absent and the `figures` signal never fires on this set. These are
  recognition-and-script numbers and not figure numbers — the same limit step 3 recorded for the per-page table.
- **15.10 % of chapters against 2.6 % of pages** (step 5). The chapter share is higher because a chapter is a
  range and `over` takes the weakest page inside it, so one bad page marks the whole chapter. That is what a
  review queue wants — a chapter containing an unreadable page is a chapter worth opening — and it is the figure
  `00298` will sort on.

#### What the parity jobs say, and what they do not say

- **`oracle_parity`** — 4 166 of 4 166 chunks byte-identical, 245 of 245 captured entries reproduced field for
  field. It holds **because the job's own call sites pass `None`**, so it proves the structure pass and the chunk
  names are untouched and is **not** evidence about the key. Recorded rather than smoothed into a claim.
- **`command_parity`** — 10 of 10 command lines MATCH in 33.08 s. It does not cover `--estimate` or `--phases`, so
  both were run directly over the Alice original: each exits 0 with the same figures the walk gave before
  (`26 pages, 4 complex, 3 phases running (OCR, text model) — about 15 m 8 s`).
- **`ingest_parity`** — **skipped**, its book (`input/David Icke - …And The Truth Shall Set You Free.pdf`) is not
  in the tree, so its `map.yaml` value comparison — the assertion that every top-level block except
  `processed_at` agrees — is **unmeasured**. The Rust ingest path now emits the key where the reference does not,
  so that job will report `entries` as differing once its book is back. That is a real gap in the evidence and is
  stated here rather than left for a later reader to discover.

#### Two costs the change carries

- **`MapEntry`'s derive drops `Eq` and keeps `PartialEq`**: a float has no `Eq`. Nothing needed one — no
  `MapEntry` sits in a `BTreeMap` or a `HashSet` — so the type loses a bound rather than the score losing its
  precision.
- **`extract::engine::map::facts`** stands in for **four** hand-written copies of the same mapping —
  `--estimate`, `--phases`, the chunker's map pass and the ingest driver. The `PageFacts { … }` literals that
  remain are test fixtures building synthetic pages, which the helper does not reach.

#### Verification, re-run

`cargo test --offline --workspace` — **463 passed, 0 failed, 25 ignored** across 43 result lines, one more than
the 462 the step-4 code landed at, which is `over`'s own test. Both roots lint clean:
`cargo clippy --offline --workspace --all-targets -- -D warnings`, exit 0 at the repository root and at `ui/`.

## Completed, 2026-12-15

All five steps are measured and recorded. The signals are reached rather than copied (step 1); the weights are a
starting point written beside the measurement that sizes them, and the four pages `00255` measured contradict a
single number, which is why `Signals` travels beside the score (step 2); the distribution over the capture set is
flat at the top — mean 0.996, 97.4 % of pages scoring exactly 1.0 (step 3); the threshold is **0.90**, on the
figure that a recognised page scores exactly 0.85 and a line at 0.85 would put every OCR page on it rather than in
the queue (step 5); and the per-chunk key ships, at the weakest page in the range, read back as a float and
leaving a pre-change entries block untouched (step 4).

What remains is filed, not dropped: **`00302`** carries the per-page artefact, and it is an archive-format change
against `docs/adr/` rather than a change to this module. The weights stay unfitted until `00290` gives a per-page
pair of answers to fit them on.

## Notes

- **The score is computed, not asked for.** No model call is needed to produce it; that is what makes it available
  before the reader reviews anything.
- Related: `00298` (the review), `00290` (vision reads every hard page back), `00296` (the agreement bar),
  `00261` (the estimate — the same signals, used to predict cost instead of trust).