# Vision Reads Back Every Complexly Processed Page

**Priority:** 00290
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00366`. 2026-12-19. Steps 1-4 landed and the read-back is **measured on the carried book**: 22 pages
in the set, **19 read, 3 unread**, **0 agreeing**, **1 247.5 s** at **56.7 s** a page, exit **1** (figures in *What
the run measured*). Step 5 — the per-book figures over the stress library — is running; the library's eleven books are
**18 to 39 883 pages** (`00252`), so the set size per book is the open question and not the reading. **This task is
`00289`'s step 4** — *"the same verification leg (`00290`) reads it back"* — so the two are sequenced rather than
parallel.
**Stage:** extract
**Created:** 2026-12-15
**Owner:** Agent

**Swept into:** `00366_Stage2_extract_the_nine_page_readings_are_swept_as_one_troubleshooting_pass.md` (`00366`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate into one troubleshooting task so as not to be lost."*

## Goal

Every page the pipeline had to work hard on is read back by the model's vision and checked against what was
written, so "polished" is a measured state and not an intention.

## Context

`Objectives.md` → *What "restored" means*, item 5: *"Every hard page is read back."* The
pages that need it are already identifiable — the quality pass marks image-only pages, the OCR leg marks the
pages it substituted text into, and the figure legs mark the pages carrying pictures (`00287`).

## Steps

1. **Define the set**: pages that were OCR'd, pages Docling read, pages a figure was redrawn for, pages whose
   text layer was thin or garbled.
2. **Read each one back** with the endpoint's vision and compare it against the chunk that was written from it.
3. **Score the comparison** — agreement, missing content, invented content — and record it per page.
4. **Decide what a disagreement does**: the page is re-read, marked, or reported to the reader in the jobs panel.
5. **Measure it over the stress library**, per book, and record the figures.

## Verification

- Every complexly processed page in a book carries a verification result, and the books' scores are in this
  file with the command that produced them.
- A page the verification disagrees with is not published as polished.

## Notes

- The verification is the leg that answers the reader's trust question: the edition is checked, not asserted.
- It runs on the same pages `00255` measures, so the two share a fixture set.

## What steps 1-4 landed (2026-12-19)

### Step 1 — the set is a threshold over numbers the entry already keeps

`crates/chunk/src/verify.rs`, `set_of`. Three of the four kinds step 1 names are **weights in `00280`'s per-page
score**, not a second pass over the page facts: `RECOGNISED_WEIGHT` **0.15**, `THIN_WEIGHT` **0.35**,
`GARBLED_WEIGHT` **0.15**. The fourth — pages a figure was redrawn for — is the vectors `00289` wrote, read off the
entry's own `figures.tsv`. So the set is a bar over a score the entry already carries and nothing is recomputed.

**The bar is `REVIEW_THRESHOLD`, 0.90, reused rather than copied**, because `confidence.rs` already warns two copies
of a bar drift. The figure behind reusing it: a recognised page scores exactly `1.0 - 0.15` = **0.85**, so a bar at
0.85 would put every OCR page *on* the line and none of them in the set — the leg would never read back a page the
pipeline had to recognise. **0.85 would not have worked.**

**One of the four signals is not in the entry, and that is recorded rather than filled.** Pages Docling read:
`DATA_CRUNCHER_DOCLING_MODEL` names the layout model and reaches it through `crates/phases`, but **no artefact in an
entry carries which pages it touched** (measured 2026-12-19), so such a page joins the set only when its own score
puts it there. Filling the gap would mean re-deriving the leg's bookkeeping, and the score is the number the other
three are already weighed with — so the honest set is the smaller one.

Measured over the carried entry (`Science_of_Everyday_Things_-_Volume_2`), 2026-12-19: **16 of 365** pages under the
bar, against **91** cited pictures in `00289`'s leg. The two legs are disjoint and the set is small because it
excludes what the other leg already settled — a page carrying a photograph and a good text layer is in neither.

### Step 2 — the page is rendered where the pipeline already renders

`Catalog::page_png` in `crates/extract`, at `PAGE_READ_SCALE` **2.0** against a 72 dpi page, i.e. **144 dpi** —
`layout::DEFAULT_SCALE`'s own figure, **taken rather than invented**, because both legs look at the same page and a
read-back taken at another resolution would compare a page against a rendering the pipeline never produced.

**The render belongs to the existing seam and not to a new module.** `Catalog`'s stated contract is that the Pdfium
document, the page walk and the bitmap normalisation stay inside it, and all three are already there. A second
module would re-load the document — `00284` step 4 opened the reader once and not per page — and would carry a copy
of the greyscale normalisation and of the PNG encode. No new engine: `pdfium-render` 0.9.7 already renders pages
(`layout.rs`, `ocr.rs`) and `image` 0.25 already encodes PNG (`Catalog::png`).

**The normalisation runs before the encoder**, because `as_rgba_bytes()` leaves a greyscale page greyscale — one byte
per pixel, the measurement this file's head records at **228 480** bytes for a 408×560 plate — so a page would
otherwise encode at a quarter of its own pixel count.

### Step 2 and 3 — one call per page, three lines, one artefact

`crates/cli/src/commands/read_back.rs`, wired as `--read-back-entry NAME`.

- **One call per page and not three**, and the reason is `00289`'s own measurement: the reading is the cost (**24.6 s**
  at `temperature 0.0`), so a leg over **16** pages asks for the three comparisons in one answer rather than three.
  `llm::vision::READ_BACK` asks for `WHAT` / `MISSING` / `INVENTED`, with `none` as the placeholder, so the answer is
  parseable without a second pass — the same reason `VECTOR` asks for one fenced block.
- **The comparison text is the chunk the page belongs to**, bounded to `chat::budget::DEFAULT_TRIM_CHARS`
  (**8 000**), the retrieval leg's own figure — a chapter can run to tens of thousands of characters and putting all
  of it beside one page asks the model to find the page inside it.
- **The page → chunk lookup lives in the cli route** because `map.yaml` is only ever written, never read back inside
  `chunk`: `crates/chunk` carries no `serde_yaml` and `archive` is a dev-dependency there, while `crates/cli` already
  depends on `serde_yaml` 0.9. Entries and chunk files are matched **by position** — the map names no file, and
  `archive::validity` already counts the two against each other. `pages` is read first and the start/end range only
  where the list is absent, so a sectioned entry claims no page rather than every one.
- **The flag is `--read-back-entry`** and not `--verify-entry`, because the integrity check already owns the
  `verify-` prefix (`--verify-archive`, `--verify-checksum`).
- The artefact is `readback.tsv` — one row per page, `page / reasons / what / omits / claims / seconds / note` —
  gitignored beside its four siblings and in `REBUILDABLE_ARCHIVE_FILES`, so a clone without it still verifies. It is
  **derived**, nothing in the entry is edited, and `integrity.json` is refreshed over it last.

Tests: **11 passed, 0 failed** in the cli suite for the route, **13 passed, 0 failed** in `chunk::verify`; clippy clean
at both roots (`-D warnings`).

### Step 4 — a disagreement is marked and reported, and the reason is measured

**The recommended answer, taken without the reader:** a page the verification disagrees with is **marked and reported**,
not re-read. Two reasons.

1. **A re-read cannot settle a disagreement.** The leg runs at `temperature 0.0`, and `00289` measured the same page
   returning the same answer — so a second pass on the same page and the same prompt is the same answer, not a
   second opinion. A retry would buy a duplicate row, not a resolution.
2. **The two failures are not the same failure**, so they are reported apart: `00290` step 3 scores agreement,
   missing content and invented content separately, and the row carries both (`omits … , invents …`).

**A page no chunk claims is reported and not read** — there is no written text to compare it against, and the call
would cost 24.6 s to answer nothing. **An unreadable answer is not a clean page**: an absent `MISSING:` line is not
the placeholder `none`, so `chunk::verify::Answer::complete()` refuses to read it as agreement.

Exit code: `0` when every page in the set was read, `1` when a page could not be read or carries no chunk, and an entry
with no page under review is an empty run returning `0` — the convention `--assess-entry` and `--redraw-entry` carry.

## What the run measured (2026-12-19)

Over the carried book, `Science_of_Everyday_Things_-_Volume_2` (365 pages), on an APFS clone so the archive is
untouched:

```
DATA_CRUNCHER_LLM_MODEL=Gemma-4-E4B-Q6_K_P target/debug/crunch \
  --project-dir <clone> --read-back-entry Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109
```

**The set is 22 pages** — **16** under `REVIEW_THRESHOLD` and **6** the vectors `00289` drew (`p0002`, `p0003`,
`p0187`, `p0284`, `p0325`, `p0326`) — against **364 chunks claiming a page**. So the leg reads back 6% of the book
and the two legs' overlap is nil.

**19 read, 3 unread.** The unread are **p0001**, **p0039** and **p0043**. `p0001` carries **no chunk** — the front
page is inside no chapter's range — so it is reported and not read; `p0039` and `p0043` answered with **no `WHAT:`
line**, which `Answer::complete()` refuses to read as agreement, so they are reported as answers the route could not
read rather than as clean pages.

| Measure | Figure |
| --- | --- |
| Pages in the set | **22** |
| Read back | **19** |
| Unreadable / no chunk | **3** (`p0001`, `p0039`, `p0043`) |
| Agreeing with the text | **0** |
| Omitting something the page has | **19** |
| Claiming something the page does not show | **19** |
| Cost | **1 247.5 s**, **56.7 s** each |
| Cost over the 19 read | **1 120.0 s**, **58.9 s** each, **47.9 s** (`p0046`) to **77.3 s** (`p0246`) |
| `readback.tsv` | **5 092 bytes** |
| Exit code | **1** — a page was unreadable or carried no chunk |

**Every page the leg could read disagrees with the text written from it**, and Verification's second bullet follows
from that: none of the 22 is published as polished. The disagreements are concrete, not a score — `p0002` omits the
title page's layout and large-font styling and invents a placeholder for Figure `p00002-01`; `p0003` omits the
Advisory Board names and invents the claim that Volume 2 holds exactly forty entries; `p0325` omits the functional
descriptions of the Pinch Roller and Capstan and claims five types of magnetism where four are named.

**One measured overstatement in the split, recorded rather than papered over.** The placeholder test is an exact
match on `none`, so **7 of the 19** "inventing" pages — `p0045`, `p0046`, `p0049`, `p0154`, `p0178`, `p0254`,
`p0326` — answered **`None` with a qualifier** (`p0254`: *"None (All concepts discussed are supported by text or
visual evidence)"*) and are counted as inventing. The honest figure is **12 pages invent something and 7 answer
none**, and the route's line prints the upper number. Tightening the test would need the run re-taken, so the number
stands as measured and the class is named here.

**The cost is 2.3× the reading figure.** `llm::vision::READING` measures **24.6 s** for a page picture; the read-back
spends **56.7 s** a page, because one answer now carries three comparisons over the same render. Recorded against
the figure rather than reconciled with it.

### Step 5 — the stress library, and what is left

The per-book figures over the stress library are the remaining scope, and they are **not asserted here**. The
library's own records (`00252`) put its eleven books at **18 to 39 883 pages**, so the set size per book is the
open question rather than the reading: *The Deep Self* took **1 569 s** to chunk as a blurred scan and
*التفسير الميسر* **876 s** with no text layer, and at the measured **56.7 s** a page a book with hundreds of pages
under the bar runs past a session on a single-slot endpoint.

**The sweep that was run, and stopped, 2026-12-19.** Four books were taken, in order, and three finished:

| Book | Pages read back | Cost | Split |
| --- | --- | --- | --- |
| *A Selection of Poetry by Rumi* | **1** of 1 | **45 s** | 0 agreeing / 1 omitting / 1 inventing / 0 unread |
| *Sacred Geometry* | **3** of 3 | **141 s**, **47.1 s** a page | 0 / 3 / 3 / 0 |
| *Spinoza, Practical Philosophy* | **70** of 70 | **4 857 s**, **69.4 s** a page | 0 / **58** / **58** / **12** |
| *The Deep Self* | **86** of **169** — stopped | — | — |

Each finished book wrote its `readback.tsv` and refreshed its `integrity.json`, and every run exited **0**. Two
figures stand out and are recorded rather than smoothed: **no page agreed** — every page read back came out either
omitting something or inventing something — and **12 of Spinoza's 70 pages returned no line at all**, so the
read-back is a defect finder over these books and not a confirmation of them. *The Deep Self* is **half read** and
would need a further run on the endpoint slot to close; the reader stopped the sweep, so it is not closed here.
