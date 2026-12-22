# Meaningful Chunks, Titled, and Page-Numbered

**Priority:** 00288
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A chunk reads like an article with a topic: titled, bounded by meaningful context rather than by character
count, named `00001_Title_of_Chunk_1`, and carrying both page numbers — the printed folio and the TOC-based one —
with the AI-generated titles disclosed **once**, in the aggregated metadata and not in every chunk.

## Context

The reader, 2026-12-15, on *Science of Everyday Things*: *"These chunks are not friendly to LLM processing they
inclue a lot of garbage like 'unstructured' pages 37 to 37 etc.. This is NOT what is intended. … this is the job
of cruncher to actually structure the data into MEANINGFUL chunks. A chunk does not have to be limited by
character count, it is limited by meaningful CONTEXT."*

Measured on that book, which is the case the work exists for:

- **0 outline entries**, so the fallback leg ran: **361 one-page groups** named
  `chunk_NNN_Unstructured pages N-N.md`, each carrying `title: Unstructured pages N-N`,
  `title_generated: true`, and its own line `*Title added by the pipeline — not in the original ebook.*`
- `--- PAGE BREAK ---` between every pair of pages.
- `start_printed_page` / `end_printed_page` are **null on all 361 entries**, and `label:` appears **0** times in
  `map.yaml`.

The reader's chosen route, 2026-12-15: **a whole-book outline pass.** Two measurements decide its shape:

- The whole book is **~328 500 tokens** of text against a **128 000** window, so the pass reads a **digest**, not
  the text: the largest-font and opening lines of each page, from `LineFacts` (`size`, `bold`, `y`) in process at
  no LLM cost. 365 pages × ~40 tokens ≈ **15 000**, inside the window — **one call for the whole book**.
- The windowed alternative measures **13 windows × 188.9 s ≈ 41 minutes**. It also returns `{title, from, to}`, so
  titling is not a separate pass under either route — the reader's *"price it then run"* resolves to *free*.

## Settled 2026-12-15, after the reader's chapter question

The reader asked what happens when a book *does* have chapters, and wanted the path a given book
takes to be decided **programmatically**. Two answers were chosen from the findings below.

**The routing is a count the scan makes, with no model in it.**

| Path | What the scan measures | Where chunks come from |
| --- | --- | --- |
| **A** — the book's outline | ≥1 outline entry, titles supported on their pages | one chunk per entry; a sub-title inside it becomes its own chunk |
| **B** — the book's titles, no outline | outline 0, titles recover on most pages | boundaries at the recovered titles |
| **C** — nothing recoverable | no titles at all | context-depth grouping, titles generated |

*Science of Everyday Things* measures **outline 0, typography candidates 0, run-in titles 1 368
(1 001 distinct)** over 365 pages, and — found while building the sample — **a table of contents on
page 4, in the text and not in the PDF bookmarks**, naming 9 parts and ~35 entries with printed
folios. Three of five entries verify against the pages exactly (`FRAME OF REFERENCE` on pdf 9,
`DENSITY AND VOLUME` on 27, `CONSERVATION LAWS` on 33); the other two drift, which agrees with the
folio measurements already taken (−6 here, +7 at pdf 300). **So the mapping is per entry, not an
offset**, and the printed folio is read off the page rather than computed.

**The depth ceiling is derived, not chosen.** `DATA_CRUNCHER_CHUNK_TRIM_CHARS ÷ the book's own
chars-per-page` = **8000 ÷ 3353 = 2.4 pages** on this book; the floor is `MIN_FALLBACK_CHARS`,
1000 → 0.3 pages. A chunk may not run past what retrieval can carry, and the bound is the book's.

**Who decides the depth: the ceiling, and the model picks the split inside it** (reader,
2026-12-15). Where a context exceeds the ceiling the model chooses an index into a bounded list of
candidate split points — *this carries three topics, the ceiling admits two: split at one and two,
or hold as one* — so the answer is an index at temp 0, not free generation. The measured case: pages
36–37 came back as **one chunk**, held, because two pages sit inside the 2.4-page ceiling.

**The chapter number is metadata, not a boundary** (reader, 2026-12-15: *"we will not be bound by
chapters because chapters might get too long, but we can include the chapter number inside the
metadata of each chunk in ultra concise manner"*). This book prints **no numbered chapter at all** —
0 hits for `chapter [0-9ivx]+` — so the part name is the equivalent and travels as `part:`.

**The whole-book outline pass is dropped** (reader, 2026-12-15: name only). It measured **empty at a
4096-token budget** — `finish_reason: length`, `content: ""`, the whole budget spent on
`reasoning_content` working page by page — and under this routing the boundaries come from the scan,
so the model only names, at the 0.35–0.86 s already measured.

**Why the book produced 361 one-page groups.** Only **34 of 365** pages fall under the 2000-char
fallback target, and a page larger than the target is never split — so 331 pages each became a chunk
of their own. `Unstructured pages 37-37` is that arithmetic, not a defect in it.

## The reader's two remarks, 2026-12-15

The reader inspected `sample-chunks/00001_Conservation_Laws_of_Mass.md` and raised two points.

**1. *"Can it be reproduced programmatically or is this just a one shot LLM output?"*** — measured part by
part, the sample is **~90 % programmatic** and the model made **three** decisions in it:

| Part of the chunk | Source | Model |
| --- | --- | --- |
| The 12 paragraphs (~90 % of the bytes) | `assemble.py` rules over the pipeline's own page text | **No** |
| The four `##` headings | the `RUN_IN` regex over the same text | **No** |
| The text layer | `crates/extract`, Pdfium, in process | **No** |
| **The title** | `split.json`, one request, temp 0, `generated: false` | **Yes** |
| **The page range** `[36, 37]` | the same request | **Yes** |
| **The printed folio** 30 | the same request | **Yes** |
| `General Concepts` | the book's own contents page, `p4` | **No** |

The request cost, measured from `split.json`: **1 185 completion tokens, 55 s** at 21.6 tok/s decode;
prefill **90 ms** with 2 435 of 2 440 tokens cached. So it is not a generation of the text — it is a
programmatic assembly in which the model chose where the chunk starts, where it ends and what it is called.

Two findings from the same artefacts:

- **`assemble.py` ignored the model's `subheadings` list, and that list contains exactly the two titles the
  regex missed** — `Other Conservation Laws` and `Conservation of Linear Momentum: Rifles and Rockets`.
- The whole-book outline pass, dropped earlier as empty, **was not wrong — it was out of budget.**
  `content: ""` at 4 096 tokens, but its `reasoning_content` worked **pages 1–104 correctly**, naming each
  page's section (`p36: | CONSERVATION OF MASS | ELECTRIC CHARGE`). It ran out at p104 of 365, so a
  whole-book pass needs ≈4× the budget: **~16 000 tokens at 19 tok/s ≈ 14 min**.

**2. *"A chunk SHOULD NEVER be an incomplete idea."*** — the cause is structural, not editorial: **the
split was made per page**, so the cut landed on a page seam and page 37's last sentence runs onto 38
(*"…irrelevant to the operation of"*). The fix is to **cut the joined prose, not the pages** — the page
range becomes metadata and the cutting unit is the contiguous text of the stretch. Where the ceiling still
forces a cut inside a context: cut at the book's own title first, else **snap to the nearest sentence end**
and carry the remainder as the head of the next chunk.

## The native route, settled 2026-12-15

The reader: *"we need this pipeline to be native to our rust app as well."* Three decisions were taken:
**replace the paged route outright**, **update the parity tests to the new name**, and **the scan finds
titles first, the model names the rest**.

`crates/extract` stops dropping the geometry — `page_texts()` (`engine/mod.rs:320`) keeps only `n`,
`text`, `ocr`, `images`, so both `PageFacts.label` and `LineFacts.x` are read and thrown away. Two new
derivations join `dropcaps::apply` / `ocr::apply_to`:

- **`engine/folios.rs`** — the printed folio off the page's footer. `PageFacts.label` is
  `FPDF_GetPageLabel`, measured **empty on this book**, and `engine/map/mod.rs:160` records the standing
  decision *"printed numbering is not inferred"* — so the inference is new. **The rule, measured:** a page's
  folio is the folio token on a line the whole book repeats, on exactly one such line; a line's *shape* is
  the line with its **edge** folio tokens removed from both ends, so `…PHYSICS 9`, `30 VOLUME 2: …` and
  `…PHYSICS iii` are one family. Furniture is a shape on more than a quarter of the pages, counted **per
  page**. Measured: **2 furniture shapes at 164 and 166** against a bar of **91**, giving **330 of 365**
  pages one folio, **4 roman**. Two readings were measured wrong on the way and are kept as tests: stripping
  **digits only** left the romans in the shape, so `…PHYSICS iii` became a shape of its own and **0 of 326**
  pages read as roman; and *"the last line ending in a number"* catches a citation (`Tribune, July 14, 1995,
  p. 3.`, p200). **`opening()`** takes the nine part openers where the folio sits **alone on a line** (p8 `1`,
  p40 `35`, p155 `155`, p323 `329`) — first line only, because all nine carry it at the top and none at the
  bottom — giving **339 of 365**. The cover, the title page and the copyright page (p1–p3) carry none, which
  is why the sequence starts at `00000` on a cover rather than on a numbered page.
- **`engine/indents.rs`** — the paragraph signal from `LineFacts.x`, the **modal** margin per page
  (median marks **57** lines, page minimum **114**, modal **6** on page 36). It returns **fragments, not
  offsets**, because a fragment splits a justified line mid-word (`the clos` / `er`) and must be located in
  the prose rather than used as text.

`PageText` gains `folio: Option<String>` and `indents: Vec<String>` on the precedent `ocr` and `images`
set — `#[serde(default)]`, so a version-2 document still reads and the reference supplies none.
`SCHEMA_VERSION` stays at **3**: those two fields were added inside version 3 the same way.

**Both run through one helper, `derive_pages`,** called in `read_source` after `ocr::apply` and in
`ocr_pages` after `ocr::apply_to` — after OCR, because a page whose text arrives from OCR has no
text-layer geometry, so the order decides whether a page reports fragments at all. `page_texts()` carries
both onto the wire. Eleven test fixtures across three crates were filled (`extract`, `chunk`, `phases`), and
`tests/geometry_over_a_real_book.rs` holds the figures against the real book: **8 passed, 0 failed** —
330 of 365 with 4 roman, the 9 recovered to 339, p4 `iii` / p5 `v` / p7 `vii`, p8 `1`, p31 → 25, and
**91 lines with 0 blank lines** on page 36, which is the measurement that makes the fragments necessary.

Four new modules in `crates/chunk`, one concern each: **`route.rs`** (the A/B/C count, no model in it),
**`prose.rs`** (hyphen closing, the margin head by position, furniture by count, paragraph breaks located
from `indents`), **`headings.rs`** and **`sentences.rs`**.

**`headings.rs` reverses the order `assemble.py` had.** The sample's missing title
`Conservation of Linear Momentum: Rifles and Rockets` **wraps across three lines** in the page text
(`pages/0037.txt:14-16`), and `assemble.py` joined the page into prose first and looked for headings
second — which reflowed the title into body text. **Split first, join second.** The scan supplies the
position and the model supplies the title text.

**The mixed-case title rule is measured and open.** Two readings fail over all 365 pages: *short + no
terminal punctuation* gives **15 924** candidates, because a wrapped body line ends mid-sentence; *30–45
chars* gives **5 438**, and the samples are body (`is to explain how scientific phenomena can be`, 45
chars, p5). Length does not separate them — the page mixes a **40–59** column with **87–145** full-width
lines. So the spaced-capital leg (`runin`, 4 of 4 headings on the sample) is the deterministic floor and
the model names the rest, which it did correctly in `split.json`.

**The new chunk keeps the `*Source:*` header**, because four modules parse the body: `shape.rs`
(`NoHeading` requires line 1 to start with `"# "`, `NoSourceLine`, `PageRangeMismatch` at `:194`,
`EmptyBody` at `:236` — the `STRUCTURAL` kinds `gate` fails on), `editorial/src/body.rs:13-22`,
`cli/src/commands/polished.rs:14,138` and `summarize/src/polished.rs:177,266`. The part and the printed
folio are added as further lines beside it.

**`PAGE_BREAK` stays defined** (`chunk.rs:19`, re-exported at `lib.rs:26`) because `ui/src/library.rs:131`
and `legacy/scripts/web_docs.py:185` carry independent copies pinned by `tests/test_page_marker.py:29-58`,
which reads every file in `ui/src/*.rs`. The new route stops emitting it, which makes both strippers
no-ops rather than breakages.

**The five-digit name fixes an ordering bug**, not only a rename: `summarise.rs:170` pairs `chunks/` against
`map.yaml` **positionally** and `ingest.rs:325`/`:580` zip them, and `chunk_0NN_` sorts wrong past 999.

**Acceptance: the Rust route reproduces `sample-chunks/00001_Conservation_Laws_of_Mass.md`** — the same
four headings, twelve paragraphs, and 0 of each forbidden string. The sample is a committed artefact and
nothing reads it today, so it is a fixture, not a consumer.

## The reader's three title rules, 2026-12-15

1. **The book's chapter title goes in the metadata; the book's sub-titles go in the chunk.** A chunk may
   carry several paragraphs, each under a sub-title the original book printed. So the chunk's heading level
   is the **sub-title** level, and the chapter/part is a line above it — which is what the sample does:
   `*General Concepts · Conservation Laws*` over `## CONSERVATION OF MASS`, `## ELECTRIC CHARGE`,
   `## FIRING A RIFLE`, `## ROCKETING THROUGH SPACE`.
2. **Where the book has neither, the LLM names every topic-bearing paragraph**, and the aggregated
   metadata carries one remark that those sub-titles are AI-generated.
3. **A generated title is ultra concise, short and neutral** — a representation of the topic and nothing
   else. The reader's reason, verbatim: *"once an LLM gets biased topic titles that are long, this could
   direct the later user chatting with the ebook the LLM will draw from its own conclusions in the titles
   as opposed to the author's original ideas in the paragraphs and we do not want this to happen."*

**The two rules unify on one level.** Rule 1 puts the original sub-titles at the heading level and rule 2
puts the generated ones at the same level, so **one sub-heading per located paragraph, taken from the book
where the book has one**. The scan locates the paragraphs — `indents`, **8 407** across the book, **6** on
page 36 — and the book's own heading, where one is printed there, is the title for it.

**Three consequences, and one of them is open.**

- **Rule 3 binds the generated titles only.** The book's own title is the author's: *Conservation of Linear
  Momentum: Rifles and Rockets* is 50 characters and stays as printed. Shortening it would be an edit, not a
  title, so the concision clause is not applied to a title the book supplied.
- **The request shape changes.** `split.json` asks for **one title per chunk** plus a `subheadings` list, and
  that list came back with four entries for a two-page stretch of which two were real headings. Rule 2 wants
  a title per topic-bearing paragraph, so the naming request answers a **list keyed to the scan's
  positions**, not one title per chunk.
- **The disclosure is document-level, not entry-level.** `chunk/src/map.rs:64` carries `title_generated`
  **per entry** today; the reader puts the remark *"in the metadata of the global final aggregated file"*. So
  the document block carries the remark once, and the per-entry flag stays as the fact saying **which**
  entries are additions.
- **Resolved, 2026-12-15: topic-only, with the granularity taken from the route.** A paragraph start is not
  always a topic, and naming every one is rule 3 turned against itself — every generated title is one more
  place that can steer the later chat, and the book carries **8 407** located paragraph starts against 365
  pages of the author's prose. The chat retrieves **per chunk**, so a paragraph title buys nothing at
  retrieval time: what the chat sees is the chunk's title and the headings inside it. **Route A or B** — the
  book marks its own topics — uses the book's headings and generates only for a topic it leaves unnamed;
  *Science of Everyday Things* is route B (**0 outline / 0 typography candidates / 1 368 run-in titles**), so
  page 36 yields **3** headings, not **6**. **Route C** — the book marks nothing — names **every** located
  paragraph, which is the case rule 2 was written for and the only place the 8 407 figure is a target rather
  than a ceiling; there the count is **capped per stretch** so a runaway cannot produce thousands. The cost
  side agrees and is not the argument: one request per stretch measured **1 185 completion tokens and 55 s**.
- **Open until the route is wired: a paragraph start is not always a topic.** Page 36 has **6** located
  real sub-titles (`CONSERVATION OF MASS.`, `ELECTRIC CHARGE.`) plus `Other Conservation Laws` — so naming
  *every* paragraph would generate titles for continuations and demote the book's own headings. The
  resolution taken is the reader's earlier decision, **scan first, model names the rest**: the scan supplies
  the positions and the model decides which of them hold a topic and what to call it. `split.json` already
  answered that way. The prompt is the floor, not the rule — `crates/cli/src/titles.rs` asks for *"at most
  eight words"*, no explanation, temp 0, one attempt, **48** tokens, and carries **no neutrality clause**;
  the measured risk is that the same model returned `E L E C T R I C C H A R G E . The conser-` as a
  sub-heading, which is spaced capitals and a fragment and is the scan's job to normalise before it becomes
  a title. So the neutrality clause goes into the new per-position prompt, and the scan's normalisation is a
  precondition on it.

## Steps

1. Build the digest from `LineFacts` and **measure** it on *Science of Everyday Things* — the token count, not an
   estimate.
2. One outline request over the digest returns the chapter skeleton with page ranges; every page maps onto it.
3. Every chunk carries a title and a body. A context too long for one chunk is subdivided, and **each part is still
   titled** — the word "unstructured" appears nowhere.
4. Name the files `00001_Title_of_Chunk_1`, `00002_Title_of_Chunk_2`, … — the title in the name, behind the
   numeric prefix.
5. Carry both page numbers per chunk: the **printed folio** where the book prints one, and the **TOC-based**
   number counting from chapter 1. Where no folio is printed, carry the PDF number alone and say why.
6. The AI-generated disclosure appears **once**, in the aggregated metadata, and zero times inside the chunks.
7. `PAGE BREAK` leaves the chunks, and the editorial pass stays as close to the original as the structure allows.

## Verification

- *Science of Everyday Things* produces titled chunks with **no `Unstructured` in any name or title**, and
  `PAGE BREAK` nowhere in `chunks/`.
- Every chunk name matches `^\d{5}_`, and the title is in the name.
- `map.yaml` carries both numbers, and the folio is **read off the page** where the book prints one — measured
  against the page rather than assumed from a counter.
- The disclosure line appears **once** in the aggregated metadata and **zero** times in the chunks.

## Notes

- **Parity stops gating** (reader, 2026-12-15): *"Parity was only useful when we doubted that rust equivalents
  were not as good, once we verified they are as good we only update the python scripts for parity test if we
  doubt that the rust equivalent is not doing a good job, which does not seem to be the case now."* So
  `legacy/scripts/` is **not** updated for this, and `oracle_parity` will fail by design — recorded, not chased.
- `00288_figures_stay_where_the_original_put_them.md` is **postponed behind this one**: it places figures inside a
  chunk's body, and the body's shape is what is being rewritten. Doing it first would place them into a shape that
  is about to change.
- The model split the measurements give: **LFM2.5-8B-A1B** for decode-bound legs (**~80.6 tok/s** generation,
  `run_lfm8b_gtap.sh`), **Gemma-4-E4B** for prefill-bound ones (**~267 tok/s**, solved from two requests). The
  outline pass is prefill-bound, so it is the resident model's leg.
- `00306` (the LLM stress test) is where the per-leg verdict gets settled properly; this task uses the two
  figures above rather than waiting for it.

## Completion (2026-12-16)

The route this task describes is the one `00312` built and the final set measures: titled chunks named
`00001_Title_of_Chunk`, bounded by meaningful context, **both page numbers carried** — the front matter's
`start_printed_page: iii` / `end_printed_page: vii` among 358 `start_printed_page` lines, folios read off
the page (330 of 365, plus the nine part openers' alone-on-a-line case) — `PAGE BREAK` and `Unstructured`
**0** each, every name `^\d{5}_` with a title **357 of 357**, and the per-chunk disclosure **0** in
`chunks/`.

**The one line still open is carried now: the disclosure once, in the aggregated metadata.** `map.rs` emits
`title_note` — the sample's `metadata.json` rule in YAML — when any entry's title is an addition, inserted
among the sorted fact keys so the file's top-level order holds (`title_note` after `target_characters`,
before `total_pages`); a book whose titles are all the book's own carries no note. All **357 of 357**
entries of this book are generated, so the note is in force; the archive entry carries it at `:6829`, the
index was rebuilt from scratch so `integrity.json` records it, and `crunch --verify-archive` passes. Chunk
library **125 passed**, clippy clean.

The supersessions are recorded, not chased: the whole-book outline pass (step 2) was dropped by the
reader's own decision — *"name only"* — and superseded by the routing this file records (scan finds titles
first, the model names the rest); `oracle_parity` fails by design against the Phase 0 capture, per the
Notes above. The figures task behind this one — `00288_figures_stay_where_the_original_put_them.md` —
returns to `00_Pending/`: the body's shape is settled and its signal is already recorded.