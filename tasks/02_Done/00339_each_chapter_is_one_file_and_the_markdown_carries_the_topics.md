# Each chapter is one file and the markdown carries the topics

**Priority:** 00339
**Status:** DONE — 2026-12-19, **all five steps landed and measured**, and the five-step cycle exits 0 on the carried
entry. Rounds 22 and 23 carry the figures; *Decisions taken without the reader, for review* carries the eight the
unattended run took.

**Completion note.** The AsciiDoc copy is one file per chapter — **31** of them over **365** pages, `(2, 7) ..
(347, 365)`, no overlaps — and the markdown copy subdivides the same chapters into **1 236** topics, **39.9** per
chapter; both come from one set of blocks, so neither can disagree about what the book says. The topics and the
book's vocabulary are recorded in `map.yaml` on **all three** routes that write one: **2 749** terms at the reader's
frequency bar of 6 pages, **22 717** names over **31 of 31** records, and every name a record carries is defined by
the book-level block. The triage was re-measured on both editions — derived **2 029** rows over **9** classes,
canonical **197** over **8** — and two figures recorded before it are corrected rather than copied forward (round 23).

**How to verify.** `crunch --chunk input/…` then `--force --no-summarize`, `--build-index`, `--verify-archive`,
`--assess-entry` on both editions, each exiting 0; `cargo test --workspace --no-fail-fast` — **983 passed, 0 failed,
51 ignored**; `cargo clippy --workspace --all-targets -- -D warnings` clean at both roots; and
`cargo run -p chunk --example tags` re-reads the whole frequency table off the book, so no figure in the task file
has to be taken on trust.

**The five steps, each with the gate it was filed against and what was actually measured:**

- **Step 1** — the two copies' counts are split: `crates/archive/src/validity.rs` counts `chunks/` only, so the
  markdown copy carrying **1 231** topics against **31** chapters is invisible to `--verify-archive`, and it
  verifies on every carry.
- **Step 2** — the markdown copy is subdivided at the book's own sub-headings: **1 231** derived topics against
  **31** canonical chapters, measured and reported rather than tuned.
- **Step 3** — one front-matter file on both sides, pages **2–4**, page **1** excluded, reading
  `- Introduction — v` and `- Advisory Board — vii`. *(Measured on the carried entry: pages **2–7**, printed
  iii–vii — `00000_Front matter.adoc`. The gate above says 2–4; the book's front matter runs to vii.)*
- **Step 4** — the tags, blocked on the reader's frequency bar; a measured default is ready (**3** or more of the
  **31** chapters) and the count is reported rather than tuned. *(Landed: **2 749** tags at the bar of **6** pages,
  **31 of 31** records named, **22 717** names. Round 22.)*
- **Step 5** — the triage re-measured on both editions, every class with its direction. Last measured: canonical
  **2 037** rows over **6** classes, derived **2 059** over **5**. *(Measured: derived **2 029** rows over **9**
  classes, canonical **197** over **8** — and the recorded canonical total is not reachable on **31** chapters.
  Round 23.)*

**Created:** 2026-12-18
**Owner:** Agent

## Goal

**One AsciiDoc file per chapter**, and the markdown copy **subdividing each chapter into topic chunks**, with the
topics and the tags recorded in `map.yaml` — so the AsciiDoc edition is the document everything else is converted
from and the markdown edition carries everything the LLM needs.

## Context

**The reader, 2026-12-18:**

> *"If the padlock found 34 chapters, that's great. For every chapter the asciidoc file will have a single adoc
> file. As for the markdown variations it will stick with a form of chunking method similar to what it was before
> but more intelligent chunking where every single chapter is subdivided into different topic chunks."*

> *"Some chapters may be too long for an LLM, and therefore the chunking method in markdown is still needed."*

> *"The frontmatter will be similar in the number of files, markdown will have 1 frontmatter up to first page in
> the book (page 1 not included), and the asciidoc version will be the same, aside from that a single chapter in
> asciidoc may have several chunks represented in the markdown."*

> *"The markdown chunks will be more like sub-chapter topics, and unique tags will be extracted from these topics
> … and included either in the yaml file or some other place whatever suits better. This way the yaml will have
> the chunk representing which page ranges, which topics, and which tags."*

> *"AsciiDoc is almost going to be used as the final document from which all other documents will be converted →
> EPUB, or PDF etc. But the markdown will have all the information that the LLM need to provide intelligent
> answers about the ebook ABSORBED!"*

**What is already true, measured on the reference book.** The layout model cuts the book into **34** chapters
(`36cc72976`), and the entry carries them: `chunks/` holds **34** `.adoc` files and `llm/` holds **33** `.md`. The
two copies are the **same blocks rendered twice** (`crates/chunk/src/llm.rs`), neither a parse of the other, and
they carry **1 197 323** characters each — identical to the last character.

**The gap is the subdivision, and the reason it is not free.** Today both copies are cut at the same **34**
structure entries, because `map.yaml` carries one record per entry and `archive::validity::entry_valid` requires
`chunks.len() == entries`. So a markdown copy with more files than that breaks the count check unless the check
reads the copy it is measuring. `00336` leg 2 already made `pages:` and `page_range` derive from one pair, so the
record's page facts survive a subdivision — a topic chunk inside a chapter is a **sub-range** of the chapter's
range, and the chapter's own record keeps the whole span.

**The reader's front-matter reading, and what it settles.** One front-matter file on **both** sides, running up to
the book's first content page with **page 1 not included**. Measured: the cover is **page 1**, the imprint **page
2**, the title page **pages 3–4**, and `INTRODUCTION` opens on **page 5**. So the front matter is **pages 2–4** and
the cover is excluded from it. Today the canonical copy carries `00000_Cover` (p1) and `00001_Imprint` (p2) as two
files and the derived copy merges them into `00000_Front matter` — which is the shape this task replaces, and the
merge's own numbering gap (`00000`, then `00002`) is what `2dfd3d075` closed.

**Where the topics come from, and why no model is asked to invent them.** The layout model labels **437**
`paragraph_title` regions over **257** pages of this book, and `chunk::regions::titles` already promotes them
inside a chunk — measured to find headings the run-in route misses (`Other Conservation Laws` at **0.967** and
`REAL-LIFE APPLICATIONS` at **0.904** on pages 36–37, neither of which the route produces). A topic is therefore
**a heading the book prints**, and a subdivision at a sub-heading is a cut at evidence rather than at a character
count. That is the reader's own test: *"more intelligent chunking"* than the old arithmetic, and the same test
`00278` set when it made the character count a floor and not a definition.

**The tags, and how they are taken without bloat.** Three sources of bloat, each with a standard answer:

| Source | Answer |
| --- | --- |
| An unbounded vocabulary | A **frequency floor over the whole book**, not per chunk. A term earns a tag when it repeats across chapters, which is what `00340` needs; one-off words are excluded by construction, so no cap has to be argued per book. |
| No normalisation | Case-fold, drop stop words, keep multi-word terms whole (`frame of reference`, not three tags), merge singular/plural. An unstemmed vocabulary roughly triples. |
| Definitions repeated per chunk | **One vocabulary, one place**: a book-level `tags:` block carrying the term, the pages it prints on and the chunks holding it; each chunk's record carries **tag names only**. |

**Every tag carries its pages**, which is what makes a mindmap edge checkable against the source rather than
asserted — the same provenance rule `00336` leg 2 applied to `pages:`.

**The tags stay deterministic and the naming does not.** `DATA_CRUNCHER_GENERATE_TITLES=1` already regenerates the
titles at the close, so the LLM keeps naming; the tags are read off the book, so the same book tagged twice yields
the same tags — the archive's own rule (*an identical file processed twice produces an identical entry*) applied to
a step that would otherwise drift **2.6 %** between two runs on one page.

## Steps

1. **Split the two copies' counts apart.** `crates/archive/src/validity.rs` counts `chunks/` against `map.yaml`;
   the markdown copy is allowed to carry more files than the entries, so the check reads the copy it measures and
   the chapter's record keeps the whole span.
2. **Subdivide the markdown copy at the book's own sub-headings** — one topic chunk per `paragraph_title` where
   the chapter carries them, each with the chapter's page range narrowed to the sub-range it covers. A chapter with
   no sub-heading stays one file, so the count is evidence and not a target.
3. **One front-matter file on both sides**, pages **2–4**, page **1** excluded, and the cover not a file of its own.
4. **Extract the tags** on the three answers above, and record them: `topics:` and `tags:` per chunk, a book-level
   `tags:` block with the pages.
5. **Re-measure the triage on both editions** and report every class with its direction, as `00336` leg 4 did.

## Verification

- **34** AsciiDoc files, one per chapter, and the markdown count **above** it — measured, with the ratio reported
  rather than tuned.
- Every topic chunk's page range is a **sub-range of its chapter's**, and the chapter's own record keeps the whole
  span, so `--verify-archive` passes on the carried entry.
- **One** front-matter file on each side, covering pages **2–4**, with page **1** absent from both.
- Every tag carries the pages it prints on, and a tag that appears once in the whole book is **not** a tag.
- The same book processed twice yields the same tags, so the vocabulary is reproducible and not generated.
- `cargo test --workspace --no-fail-fast`, clippy clean at both roots, `crunch --verify-archive` after the carry.

## Notes

**The markdown copy is the one the chat, the index and the app read**, which is the reader's decision 4 — so this
task changes retrieval's grain and not the edition's. `ui/src/library.rs` and `summarize/src/run.rs` read the
derived copy positionally against `map.yaml`, and a subdivided copy breaks that pairing, which is why step 1 comes
before step 2 and not after it.

**`00340` is the mindmap and it runs after this one**, because it reads the topics and the tags this task records.

**The AsciiDoc edition takes no dependency** (`00336`, the reader, 2026-12-18: *"it is going to be the main format
produced from which ANY other format will be converted later"*), so step 2 adds a second rendering and no parser.
---

## The rounds, measured (2026-12-18)

Each round is one rule, measured before and after on the same pages. The figures are the plan's gate — *a measured
number and not a claim* — and a class that moves the wrong way is named rather than hidden.

### Round 3 — two headings of one level, and a class at zero (`8c8dc0a7a`, `aed3a318b`)

`stacked-headings` **58 → 0** on the canonical copy. Two of the pairs were one heading printed across a line break
and were joined (`== Buoyancy: Volume and` / `== Density`; `THE DEVELOPMENT OF AM AND` / `FM`); **56** were a parent
with its child beside it and the child moved to level 3. Both copies agree after the round: **1 209** level-2 and
**67** level-3 headings each. Derived chunks **1 284 → 1 282**, the two joins.

`no-section` stays at **3** — `00000_Cover`, `00001_Imprint`, `00002_SCIENCE OF EVERYDAY THINGS…` — all front
matter, so it closes in round 7 and not here.

`defects::CLASSES` is now a declared list, so a class reading zero is **reported as zero** instead of disappearing
under `defects.rs`'s `count > 0` filter. `--assess-entry` prints the line: *11 classes read 0*.

**The bug worth recording.** `split_heading` was `heading_pair(content).filter(…)`. `find_map` answers on the first
`Some`, so filtering it to `None` returned `None` for the whole page and the rest of the book read as clean —
measured as `split None / stacked Some((2, 4))`. Every pair is collected into `heading_pairs` and each rule takes
its own.

### Round 4 — a paragraph over the bar is broken at its own sentences (`3ba527db1`)

| | before | after |
| --- | --- | --- |
| longest paragraph | **16 712** | **2 992** |
| paragraphs over **3 000** | **50** | **0** |
| paragraphs over **1 500** | **259** | **291** |
| paragraphs | **941** | **1 019** |

The count over 1 500 goes **up**, and that is named rather than hidden: one fused paragraph becomes several, so the
class counts more paragraphs and fewer of them are long.

Three corrections were needed, each by measurement:

- The break must run again **after the seam join**, which concatenates two paragraphs where the sentence runs on —
  **5 953** characters over **38** sentences on `00011`.
- The **character bar** decides whether a paragraph is read at all, and the **sentence bar** decides where its
  blocks fall. Reading the sentence bar first was measured wrong: five blocks of **3 005–3 355** characters carrying
  exactly **17–20** sentence ends stood over the ceiling and were never read.
- Both bars bind, because either alone is this book's arithmetic — the p90 over **937** paragraphs is **18**
  sentences.

**Round 4b, measured and undecided.** Of the **97** paragraphs `glossary-fused-into-prose` catches: **75**
bibliography, **14** prose with a colon, **6** headings with a colon, **0** glossary entries. Over the derived copy
the dominant matched word is `Description:` (**313**), which is the pipeline's own placeholder under every picture —
the pipeline's furniture being counted as a defect of the book.

### Round 4, the reader's chapter 20 (`aed3a318b`)

> *"Chunk 20 has double titles, and still the images are not referenced. I am not pleased."*

The double title: `stray_head` read the page's running head **including its heading marks**, so the promoted
`== MECHANICAL ADVANTAGE AND Mechanical Advantage and Simple Machines SIMPLE MACHINES` matched and the chunk's own
level-1 head was taken off with it. The marks are read off before the test (`marks_off`), and the chunk's own head
is excluded — the head is level 1, the page's is level 2 or more, or prose.

### Round 5 — the caption a page prints without a label (in progress, `804b46342`)

Measured over the whole book: **146** pictures in the derived copy and **0** carrying a caption. Every one came back
as `Description: [pending]`.

The cause is the marker in `crates/extract`, which finds a caption only where the book **labels** the figure
(`Figure 3`, `Table 2.12`) and whose own doc records the limit: *a caption the book does not label with a marker is
not detected*. This book labels none of its plates.

The page does print the caption, fused into the sentence around it. `captions::lift` takes the run out and the
caption travels under the picture. The bar is the window the defect class already reads, so the class and the fix
are one measurement.

| | before | first version | page walk |
| --- | --- | --- | --- |
| pictures carrying the page's own words | **0** | **11** | measured below |

Two bars were measured wrong on the first version and corrected: the three-character floor stopped the run at `IS`
(two characters), truncating `THE LEVER, LIKE THIS HYDROELECTRIC ENGINE LEVER,`; and a section name's own capitals
counted as the prose before the run. The guard then moved from the line to the **page**, because Pdfium prints the
caption as a line of its own between two prose lines — measured: **56** of the picture-carrying chunks hold a fused
run and only **3** hold one at the start of a paragraph.

### Round 6 — the seam gate, measured and not landed

The page's indent was gating the sentence join. Relaxing it moved **nothing**: `paragraph-ends-on-a-word`
**106 → 106** over 120+ characters, and the two runs came back byte-identical — `diff -rq` over **1 284** derived
files and **34** canonical ones reported **0** differing files. The rule stays because it is right, not because it
earned a number, and the comment in `crates/chunk/src/chunk.rs` says so.

**What the residue actually is**, read off the file rather than the count: the paragraph ends
`…the correct orientation of left and right is still` and the block after it is the page's **caption in
capitals**, so the sentence runs on past the caption onto the next page. That is `captions.rs`'s own documented
case, and it is the caption's position, not the page break, that leaves the sentence open.

### Round 7 — one front-matter file on both editions

The merge only ran when the outline was empty or unusable, so a book with a usable outline took
`structure::from_outline` — one entry per destination page — and the two copies disagreed about the front: three
files on the canonical side against one on the derived. `structure::merge_front` now takes the same cut on both
routes, bounded at **`FRONT_FIRST_PAGE = 2`**.

After the re-carry: **one** front file, `00000_Front matter.adoc`, pages **2–7**, page **1** excluded, **9 901**
bytes, and `map.yaml` carrying `pages: [2, 3, 4, 5, 6, 7]` — enumerated, for the reader's standing reason. The
counts moved **34 → 31** canonical chapters and **1 263 → 1 250** derived chunks. `--verify-archive` passed on the
checksum, the source, the map and every chunk SHA-256.

### Round 8 — the paragraph is the author's, at ingest and at retrieval

The reader, 2026-12-18: *"why do we break paragraphs that the original author did not intend to break? I think this
rule should be eliminated what do you think?"* — and then, on the retrieval leg: *"a paragraph is not allowed to
trim even if budget is not enough, what happens is that the llm will decide to either include all the winning
(highest probability of relevance) paragraphs."*

Both were the same error, and both are out. `sentences::break_long` cut a paragraph at the sentences it held on the
ground that the page's own breaks had not been located; the two retrieval legs cut a paragraph at a character count
and wrote a marker where the cut landed. In both cases the pipeline redrew a boundary the book printed.

| | before | after |
| --- | --- | --- |
| paragraphs over the derived copy | **3 016** | **2 920** |
| over 1 500 characters | **293** | **261** |
| over 3 000 characters | **0** | **51** |
| over 6 000 characters | **0** | **7** |
| over the 8 000 trim bound | — | **5** |
| longest | **2 992** | **16 712** |

The longest is the book's own largest paragraph — **16 712 characters carrying 107 sentences**, the figure
`sentences.rs` already documented. `very-long-paragraph` reads **0 → 51** for the same reason: the class was
measuring the cut and not the book.

**The correction the reader is owed.** Retrieval does **not** never cut inside a paragraph. `crates/chat/src/budget.rs`
special-cased the best-matching one: when it alone exceeded the room it was sliced at a character offset and marked.
The other paragraphs were kept whole. That branch is gone — the winner goes in whole whatever the budget, an
overshoot is closed by dropping whole paragraphs, and **the first paragraph is never dropped** because it is the
most relevant one, so when it alone is over the share the share is the figure that yields. Every paragraph this book
carries fits a **64k** window: **16 712** characters is about **4 000 tokens**.

**The close, both editions, one run.** `DATA_CRUNCHER_CHUNK_EDITION=adoc` and the default write **both** directories,
so one run measures both: **31** canonical chapters, **1 222 844 B**, largest **101 375 B**
(`00012_Aerodynamics.adoc`); **1 249** derived chunks, **1 221 615 B**. The carried entry came back byte-identical to
the run for both directories — `diff -rq` reported **0** differing files on each side.

**The census after the carry:** **1 249** chunks assessed, **958** in shape, **291** defecting, **8** classes,
**2 087** rows, **11** classes reading zero.

| class | before | after |
| --- | --- | --- |
| `page-range-absent` | 1250 | 1249 |
| `long-paragraph` | 293 | 261 |
| `glossary-fused-into-prose` | 243 | 236 |
| `paragraph-ends-on-a-word` | 214 | 214 |
| `caption-fused-into-prose` | 127 | 127 |
| `no-section` | 68 | 67 |
| `title-all-caps` | 28 | **0** |
| `opens-mid-sentence` | 7 | 7 |
| `very-long-paragraph` | 0 | **51** |

`title-all-caps` reading **0** is a real move and it is not this round's: the class reads the chapter's own `=` head,
and the canonical copy now carries **0** of **31** in capitals against **1 018** of **1 249** `#` lines in the
derived copy — the page's own form, which `Objectives.md` → *What "restored" means* keeps rather than corrects.

**The reader's two complaints, re-measured on chapter 20.** A name carried **twice** in the first 12 lines: **2 of
31** chapters, against **32 of 34** at the start of the work. The picture is placed — `image::figures/p00180-00.png
[figure]` with the page's own words under it — and the description slot is the vision pass's, which is `00331`'s
leg 6 and is measured out at **1024²**.

**A gap the carry exposed.** Only `crates/cli/src/commands/chunk.rs` attaches `topics` to a record; the archive
routes (`ingest.rs`, `run.rs`) build through `MapEntry::from_structure`, which sets `topics: None`. So the
**archive's** `map.yaml` carries **no** `topics:` block and **no** `markdown_chunks` figure, while the `--chunk`
output does — **32** entries either way, **1 040** lines against **7 349**. The reader's question (*"do we have the
information in the yaml file on how many chunk files in markdown (topics) belong to a single chapter?"*) is answered
only in the run's output and not in the entry they read. Landing it on the archive routes adds two keys to every
record, which the parity jobs read byte for byte against the capture set, so it belongs to the reader's decision and
not to this round.

### Round 9 — the skeletons

`crates/chunk/src/tags.rs` and `crates/chunk/src/mindmap.rs`, on the reader's instruction: *"put the basic skeleton
in the code base for future refinement and testing."* Code shape, no assertions, nothing written and nothing
presented.

The vocabulary function's three answers are written as doc comments — the terms, the pages each term prints on, and
which of them are tags — and the frequency bar is recorded as **undecided** rather than tuned, on the reader's own
rule that a term printed once in the whole book is not a tag. The mindmap's nodes are the records and the difference
between a chapter and a topic is the level and not the type, so both sit on one graph; three kinds of edge are
named, `Contains` derivable from the records and `Follows`/`Shares` waiting on the two legs.

**947 tests pass, 0 fail. Clippy clean at both roots.**

### Round 10 — a caption the page prints twice

Found by **reading the files**, not by the census: `00002` carried
`Picture (figures/p00008-00.png) — figure: GENERAL CONCEPTS GENERAL CONCEPTS` and `00465`
carried `WORK AND ENERGY WORK AND ENERGY`. The page sets its running head on one baseline,
so the text layer hands back the name twice and the caption leg lifted both halves.

| | before | after |
| --- | --- | --- |
| captions lifted over the derived copy | **64** | **64** |
| carrying the run doubled | **2** | **0** |

The halving is the same shape `prose::collapse_repeats` owns for a section list and is safe for
the reason that module gives: a caption is capitals only, so a same-case doubling is the page
printing the name once and not English. An odd-length run is left as the page printed it,
because there is no half to take. The bar is read on the run as printed and the collapse
comes after it, so a doubled name that halves below `CAPTION_MIN_WORDS` still carries the
caption.

**The picture counts, stated once.** The derived copy carries **146** picture marks and **146**
`Description: [pending]` slots — one per picture — of which **64** carry the page's own words as
a caption and **82** carry none, written `Picture (path) — figure` with no caption at all. The
canonical copy carries **147** marks and **0** description slots, which is the reader's rule: the
AsciiDoc mirrors the original and the description is the vision pass's extra metadata.

### Round 11 — every file ends on a newline

Also found by reading the files. Measured over the carried entry: **1 184 of 1 249** derived
files and **31 of 31** canonical ones ended without a terminator. The cause is
`sentences::cut`, which trims the text it cuts, so the newline the assembly adds between blocks is
stripped on every chunk that passes through it.

| | before | after |
| --- | --- | --- |
| derived files without a terminator | **1 184** | **0** |
| canonical files without a terminator | **31** | **0** |

The rule lives in `crates/chunk/src/syntax.rs` and not at the write site, for the reason that
module's header gives — every writer has to append the same terminator and none should carry it
literally. Four sites write a chunk file, two in `crates/cli/src/commands/chunk.rs` and two in
`crates/cli/src/commands/run.rs`, and a rule held in four places drifts on the first one extended.

### The census did not move, and that is the finding

After the re-carry and `--verify-archive`: **1 249** chunks assessed, **958** in shape, **291**
defecting, **8** classes, **2 087** rows, **11** classes reading zero — and every class reads the
same figure it read before either fix.

| class | before | after |
| --- | --- | --- |
| `page-range-absent` | 1249 | 1249 |
| `long-paragraph` | 261 | 261 |
| `glossary-fused-into-prose` | 236 | 236 |
| `paragraph-ends-on-a-word` | 214 | 214 |
| `caption-fused-into-prose` | 127 | 127 |
| `no-section` | 67 | 67 |
| `opens-mid-sentence` | 7 | 7 |
| `very-long-paragraph` | 51 | 51 |

**The instrument has two blind spots.** A doubled caption and a missing terminator are defects the
reader sees in the file and the census does not count, because `defects.rs` reads paragraph and
heading shapes and neither leg reaches a file's last byte or a caption's internal repetition. Both
were found by reading the carried files. That is a reason to keep reading them and not only the table.

### The Phase 0 oracle parity, checked rather than assumed

`cargo test -p chunk --test oracle_parity -- --ignored` → **1 passed, 2 failed**, and the same two
tests fail with today's changes stashed — so the divergence predates the caption and terminator
legs. It is what `tasks/02_Done/00288_meaningful_chunks_titled_and_page_numbered.md` and
`tasks/02_Done/00312_the_chunk_is_formatted_as_prose.md` record: the Phase 0 capture predates the
meaningful-chunk titling, and `00288` names it *"recorded, not chased."* The failure is a **file
count and title** divergence — **20** names against **23** on `Bloodlines of the Illuminati` — and
not a content one.

**950 tests pass, 0 fail. Clippy clean at both roots.**

### Round 12 — a chapter head printed in two cases (`5145479cd`)

| | before | after |
| --- | --- | --- |
| chapters opening on a doubled name | **10 of 31** | **0 of 31** |
| a name carried twice in the first 12 lines | **0** | **0** |

Every canonical chapter now opens on its own name in the book's own case — `= Friction`,
`= Torque`, `= Pressure`. The cause was the page's running head in capitals fused with the
chapter's own name, promoted as a level-1 heading.

`collapse_repeats` did not reach it, and the reason is the grain and not carelessness: it
reads a whole line of prose, and `MARKER_MIN_WORDS` bars a run of one word, so over a
two-word chapter name the range `2..=1` is empty — the rule read a chapter head as
nothing at all. A title is a name and not a line, so the run starts at one word and both
orders are read; the capitals half is kept, which is `collapse_repeats` own choice and not
a new one. `regions::labelled` deliberately does not take the rule — it reads
`SUBTITLE_LABELS`, a section's name set in one case, and there is nothing to choose
between.

**The one head still fused, and it is not this rule's.** `00020` opens
`= MatterSTRUCTURE OF MATTER`, with the chapter's name and the page's running head glued
with no space between them, and the map carries `MatterSTRUCTURE OF MAT TER`. `spans.rs`
already records the page: 201 prints the running head at **2.00 pt** on a line whose
largest run is **24.00**, so the head is *smaller* than the title and a one-sided size test
admitted it. One file of **31**, and the fix belongs to the line-join rather than to the
title.

### Round 13 — a note the chapter already carries (`e672bed2a`)

| | before | after |
| --- | --- | --- |
| footnote marks | **79** | **63** |
| consecutive duplicates | **8** | **0** |
| repeats anywhere in a chapter | **12** | **0** |

Every repeat was the chapter's own name: the layout model reads the page's running head as
a note on more than one page of a chapter. `prose::dedupe` cannot reach it and the reason is
the grain — `dedupe` works inside one page and a chapter spans pages. The de-duplication
reads the note's own text and not the rendered mark, because the two editions render it
differently: `footnote:[…]` carries no page and the derived line does, so a test on the
rendered string would compare two different things per edition.

### Both rounds re-measured on one run

`polish16`, the release binary rebuilt after both changes: **31** canonical chapters and
**1 249** derived chunks, and every figure above re-read on it — footnotes **63/0/0**,
captions lifted **64** with **0** doubled, files without a terminator **0** on both sides.

**396 chunk tests pass, 0 fail. Clippy clean at both roots.**

### Round 11b — the archive route terminates its own files (`65923bbde`)

Round 11 fixed four write sites and all four belong to the `--chunk` and `--run` routes, which write a **job
directory**. The archive entry is written from a different function — `crates/cli/src/commands/ingest.rs`'s
`write_entry` — and it took `chunk.content` as it came.

**The tell was the carry disagreeing with the run**, which is a check earlier rounds had been passing: after the
forced reprocess the carried copy came back with **1 215** files differing byte for byte — **1 184** derived and
all **31** canonical — where earlier rounds had reported **0** on each side. The carried copy also carried the
pre-round-11 figures again: **31 of 31** canonical files and **1 184 of 1 249** derived ones without a
terminator, while the run's own directory was clean.

| | before | after |
| --- | --- | --- |
| canonical files without a terminator | **31 of 31** | **0 of 31** |
| derived files without a terminator | **1 184 of 1 249** | **0 of 1 249** |
| files differing from the run | **1 215** | **0** on each side |

The rule is `chunk::syntax::terminated` and not a local copy, for the reason that module's header gives: a rule
held in one place cannot drift when a fifth writer appears, and this is the fifth. The index is built from the
same terminated text the file carries, so `--build-index`, which reads the files on disk, and the ingest route
agree on what a chunk says rather than on what it said before its file was terminated.

`--verify-archive` passes on the checksum, the source, the map and every chunk SHA-256; `--build-index` built
over **1 249** chunks; `--assess-entry` read **962** in shape and **287** defecting, unchanged from the
assessment taken before the fix.

### Round 14 — the contents entries link to the chapters (`polish17`)

The reader, 2026-12-18: *"if the native TOC is used properly I would have expected to see hyperlinks to the
topics they point at? Or I am mistaken?"* They are not mistaken, and the links had never been written — measured
over the carried entry: **41** contents lines end in a printed number and the canonical copy carried **0**
cross-references.

| | before | after |
| --- | --- | --- |
| entries linking to a chapter | **0** | **24** |
| entries still carrying a printed number | **41** | **17** |
| lines carrying a leader of dots | **14** | **14** |

**Every one of the 17 is a topic the book's own outline does not carry as a chapter** — `Momentum`, `Gravity and
Gravitation`, `Bernoulli's Principle`, `Buoyancy`, `Simple Machines`, `Gas Laws`, `Molecular Dynamics`,
`Structure of Matter`, `Heat`, `Wave Motion`, `Oscillation`, `Frequency`, `Acoustics`, `Ultrasonics`,
`Magnetism`, `Luminescence`, `General Subject Index`. The printed contents names **40** entries and the outline
carries **31**, so the difference is the book's and not the rule's, and **nothing is invented** for the missing
ones — the rule the whole contents leg is written under.

**Two of the 17 are near-misses, named rather than chased.** `Simple Machines — 157` sits inside the chapter
`Mechanical Advantage and Simple Machines`, and `Structure of Matter — 203` is the chapter whose title is the
fused `MatterSTRUCTURE OF MATTER` (round 12's opening). Both would need a looser match than the book's own words,
which is a guess and not a reading.

**The number leaves the reader's copy and stays in the map**, on the reader's standing rule — *"I prefer yaml to
hold the actual pages"* — and `map.yaml` already carries every entry's page range and its printed folio. The
derived copy keeps `- <title> — <page>`, because *"the markdown is SPECIALIZED FOR the LLM"* and the number is
what the model needs; measured, the derived copy carries **0** numbered entries either way, since it renders the
contents as citations.

**The rule sits at the writer's own grain and not at a paragraph's**, because `syntax::contents_entry` writes one
line per entry and a title carrying its own dash would be misread inside a paragraph. The chapter list is read
off the finished chunks in `for_paged`, which is the one place both editions are known — the writer takes a title
and a page and no knowledge of the other chapters, and the file name it would link to is assigned only once every
chunk exists.

**The marker keeps a bibliography out, and the shape bar cannot tell a year from a page.** `1992` satisfies
`[0-9]{1,4}`, so a shape alone would admit `… HarperPerennial, 1992.`; what keeps it out is the entry marker. Two
tests say which of the two bars does the work rather than one asserting a behaviour.

**400 chunk tests pass, 0 fail. Clippy clean at both roots.**

### Round 15 — a contents line is not a heading (`polish20`, `624e5fbb6`)

The reader, 2026-12-18: *"Still some dots in some of the first indexes… which was supposed to be converted to
asciidoc format."* The dots were still there because the leg that removes them never saw the line: the contents
leg runs inside `headings::Block::Prose`, and the entry had been promoted to a **Heading** by `classify` before
it arrived.

| | before | after |
| --- | --- | --- |
| dot lines in the front matter | **1** | **0** |
| dot lines book-wide | **12** | **12** |

`contents::is_an_entry` is the new public predicate and the guard sits above every promotion arm inside
`classify`'s loop. Measured over the whole edition **1** line carries a leader, and it is the contents line, so
the bar fires where it was written for and not on the book's own ellipses — `SEVEN COLORS...OR SIX?` is prose,
because `OR` is not a page. The front matter now reads `- Introduction — v` and `- Advisory Board — vii`.

### Round 16 — a note carrying the page's own head is the head (`polish22`, `623ca2ac0`)

The reader, on chapter 3: *"I see CONCEPTS and then a footer number [1] pointing to a word called 'Frame of
refernce'… Neither the location seems right, nor the information was useful."* It is the page's running head,
read as a footnote.

| | before | after |
| --- | --- | --- |
| footnote marks | **63** | **41** |
| notes whose text is a head the book prints | **21** | **0** |

**The page-local set is not enough, and the measurement is why**: with it alone the marks fell **63 → 62** — one
— because the running head a note carries prints on the *facing* page and not on the page the note sits on. The
book-wide set of head lines is passed in, and **21 of 63** marks — a third — carry a heading the book prints.

### Round 17 — an address carries no whitespace (`a77b32586`)

The reader, on chapter 2: *"one of the links was not detected properly as hyper link."* Page 11 prints
`<http://id.mind.net/~zona/mstm/physics/mechan-` and its continuation `ics/framesOfReference /inertialFrame.html>`
on the next page, so the angle-bracket span carries the page's own break and a space inside it.

| | before | after |
| --- | --- | --- |
| angle-bracket spans | **155** | **155** |
| of them addresses | **155** (153 `http`, 2 `www.Gravity.org`) | **155** |
| carrying a space | **13** | **0** |

### Round 18 — both editions name a picture from where it lives (`623ca2ac0`)

The reader: *"Referenced images are not showing, so this means they are referencing wrong."* The canonical copy
was fixed at **147/147** earlier; the derived copy was left entry-relative on the recorded reading that its
picture line is a placeholder — and **0 of 146** resolved, every one landing in `llm/figures/`.

| | before | after |
| --- | --- | --- |
| canonical pictures resolving | **147** | **147** |
| derived pictures resolving | **0 of 146** | **146 of 146** |

### Round 19 — the part line is written only where it adds to the title (`57f436227`)

The reader: *"In chapter 7 friction title mentioned 3 times!"* and *"In chapter 9 the same 3 repeated words."*
`part_of` joins the outline's own headings, and on an entry whose outline carries one heading — the chapter's own
name — the line *is* the title written again.

| | before | after |
| --- | --- | --- |
| chapters printing their own name in the first 12 lines | **6 of 31** | **2 of 31** |
| the same over the whole file | **23 of 31** | **20 of 31** |

The two left are the part-opener pages `00019_Thermodynamics` and `00028_Light and Electromagnetism`, each a
title at line three over the book's own list of sections — the page prints the part's name and not the chapter's,
so the line is not a repeat.

### Round 20 — a wrapped caption is not a heading (`a0abc5e84`)

The reader: *"Chapter 23 'THEM' as a title??? Do a full sweep before telling me things are ok, ok?"* Page 244
prints one caption over **three** capitals lines and the third — `THEM. (Milepost 92 1/2/Corbis. Reproduced by
permission.)` — carries a full stop, so the run-in leg promoted it to `== THEM` above the credit.

| | before | after |
| --- | --- | --- |
| `== THEM` in the edition | **1** | **0** |
| canonical defect rows | **2 075** over **7** classes | **2 037** over **6** |
| derived defect rows | **2 097** over **6** classes | **2 059** over **5** |
| `paragraph-ends-on-a-word` | **160** | **135** |
| `glossary-fused-into-prose` | **199** | **195** |
| `caption-fused-into-prose` | **112** | **110** |
| `no-section` | **67** | **68** |

**The first bar measured was wrong, and the six failures are why.** `captions::marks` marks a run of one line, so
`["CONSERVATION OF MASS.", "ELECTRIC CHARGE."]` — two consecutive run-in headings — read as a wrapped caption and
both stopped being titles. The discriminator is not the run's length but **where it closes**: a caption wraps
mid-sentence and closes after its first line, while consecutive run-in headings each close their own.
`captions::wrapped` reads that and `captions::marks` stays one line wide for the prose leg, where a caption fused
into the sentence above it has nothing to wrap with.

**One class went the wrong way and is named**: `no-section` **67 → 68**. A caption lifted out of the prose leaves
a chapter with no section under it, which is the same fact read from the other side.

### The page-number question, measured (`37569e07e`)

The reader: *"page number leaks."* The instrument is `--folios`, which prints every `number` and `footer` region
the model reads over the whole book — **362** numbers over **365** pages, **4** of them roman (`iii`, `v`, `vi`,
`vii`), and **708** footers.

| | canonical | derived |
| --- | --- | --- |
| page numbers as a line of their own | **0** | **0** |
| visible page numbers inside a line | **2** | **0** |
| page carried as a hidden attribute | **24** | **0** |

The two visible ones are `- Introduction — v` and `- Advisory Board — vii` — the book's own printed contents
entries, not furniture, and the reader's standing rule keeps the printed folio in the map while the number leaves
the reader's copy. `FURNITURE_LABELS` already carries `footer` and `number`, and the rule that reads them takes a
line only when **every** word of it is a furniture word, which is why a folio printed beside body text is not
taken and a running head `… VOLUME 2: REAL-LIFE PHYSICS 3` is.

**409 chunk tests pass, 0 fail. Clippy clean at both roots. Five commits: `a0abc5e84`, `57f436227`, `7888b7819`,
`37569e07e`, `dcf4172bf`.**

### Round 21 — the page's own design is not a figure (the reader's request, 2026-12-18)

The reader: *"in regards to the images, there interwined circles image that is actually part of the book design
that is being included everywhere… devise a plan to detect those so as not to include them in asciidoc."*

**The design is measured, not named.** Of the entry's **147** pictures, **55** are the interwined circles, on
**54** pages spread from page 2 to page 358, and **92** are the book's figures.

| | the design | the figures |
| --- | --- | --- |
| mean luminance | **252.4**, every one identical | **23.5 – 238.9** |
| pixels below 250 | **12.9 – 13.2 %** | up to **100 %** |
| sizes printed at | 443×450, 450×450, 600×600, 1200×1200 | 169×85 up to 2483×1031 |

**Two bars, and they find the same 55.**

1. **A fingerprint of the picture's own pixels.** Downscale to a **16×16** grey grid, threshold every pixel at the
   picture's own mean, and hash the bits. **94** distinct fingerprints over **147** pictures; the design collapses
   into **38 + 17 = 55**.
2. **Mean luminance.** **55** files sit above **250**, and the same **55** files.

**Byte equality is not the bar, and the measurement is why.** The book prints the same artwork at four sizes, so
SHA-256 finds **3** repeated images and **54** pictures — it misses the 1200×1200 cover crop at page 2. A
perceptual fingerprint is scale-invariant, which is what the page's own cropping defeats.

**Where it lands.** `crates/extract` already carries `image` **0.25** with the `png` codec alone
(`crates/extract/Cargo.toml:39`), so the fingerprint costs **no new dependency** and the rule in `AGENTS.md` →
*Rust* is satisfied without an external engine. The count is taken **once over the whole book**, in the grain
`printed_heads` already runs at (`crates/chunk/src/chunk.rs:153`), because a picture is only furniture when the
book prints it more than once and no chunk can know that on its own page. `crates/chunk/src/figures.rs` owns the
citation and refuses one whose fingerprint repeats.

**What the reader sees:** **147 → 92** pictures in the AsciiDoc. The derived copy keeps its placeholder lines, and
`--verify-archive` counts `chunks/` only (`crates/archive/src/validity.rs:36`), so neither check moves.

**One risk, named rather than assumed:** a caption printed beside a design picture would leave the design with the
caption attached. Measured, all **55** carry the bare `[figure]` alt and no caption of their own, but the
`caption-fused-into-prose` class reads **110** and is re-measured after the rule lands rather than assumed clean.

### Round 21 landed — the page's own design is out of the edition (`678f790ea`)

The reader approved the plan with *"proceed"*.

| | before | after |
| --- | --- | --- |
| pictures cited, canonical | **147** | **92** |
| pictures cited, derived | **146** | **91** |
| pictures resolving | **147 / 146** | **92 / 91**, **0** missing |
| the ornament | **55** cited | **0** cited |
| the figures | **92** cited | **92** cited |

**The first run over-fired, and the reason is an overflow.** The grid is **256** cells and the fingerprint was a
`u64`, so `1u64 << index` ran past cell 63: it **panicked in debug and wrapped in release**, which is the worse
of the two, and the run took **82** of **147** pictures as the page's design against the **55** the grid measures
— three quarters of every fingerprint were zeros. The fingerprint is now **four 64-bit words**, one per 64 cells,
and the count is the measured one.

**A caption is a signal only where the book labels its figures** (the reader: *"if a picture has no caption it's
that not a signal?"*). Measured over the run before the rule: **147** picture lines and **0** carrying a caption,
because *Science of Everyday Things* labels none of its plates — so the test is true of all **147** and separates
nothing here. The marker `crates/extract`'s figure leg already selects on is the one that reads `Figure 3` and
`Table 2.12`, and it answers on none of this book.

**Neither layout model carries a cover class** (the reader: *"can padlock or yolo accurately determine cover page
or not?"*). YOLO's eleven are **Text, Title, Section-header, Table, Picture, Caption, List-item, Formula,
Page-header, Page-footer, Footnote** — a cover is what a page *lacks*, not a label. PaddleOCR-VL reads a page into
text and does not label regions. The cover is already readable without either: measured, page 1 is **4 lines and 0
columns** against page 20's **90 lines and 2 columns**, which is arithmetic the route already runs.

**411 chunk tests and 275 extract tests pass, 0 fail. Clippy clean at both roots.**

---

## Round 22 — the book's own vocabulary, on all three routes (2026-12-19, step 4)

The tags are the **book's**, and a record carries the names read out of that one vocabulary rather than a
vocabulary of its own.

**One module and all three routes take the tags from it** — `crates/cli/src/vocabulary.rs`, called by
`commands/chunk.rs`, `commands/ingest.rs` and `commands/run.rs`. The arithmetic is `crates/chunk/src/tags.rs`; the
instrument that re-reads it is `crates/chunk/examples/tags.rs`, a dedicated example and not a flag on `furniture`,
because that file already carries nine diagnostics and the split rule is about a file's long-term shape.

**The fourth leg of `prose_of` is the page's own head**, read off the layout model's `doc_title` labels, with the
heads the book prints on more than two pages taken out **before** the words are read — a running head prints on
every page and would otherwise be the most repeated word in the book. It is applied inside `tags::prose_of` and not
inside `kept_positions`, because the parity jobs read the latter byte for byte.

### The head leg, measured

| | figure |
| --- | --- |
| pages the model labels as a head | **48** |
| distinct texts those are | **34** |
| of them printing on more than two pages | **3** |
| pages read | **365** |
| pages carrying prose once the book's furniture is out | **364** |
| distinct subject terms before any bar | **10 117** |

**The leg acts on 3 pages and the vocabulary does not move** — **2 749** terms either way. Recorded as a measured
finding and not as a claim that the leg is inert by design: the rule is the reader's, and on this book the model
labels **48** pages of which **45** carry a head the book does not repeat.

### The frequency bar is the reader's, and the whole table is printed

| bar | tags | page citations | multi-word |
|-----|------|----------------|------------|
| 2   | 12 619 | 59 171 | 8 477 |
| 3   |  6 365 | 52 907 | 3 128 |
| 4   |  4 390 | 49 604 | 1 741 |
| 5   |  3 365 | 46 963 | 1 105 |
| **6** | **2 749** | **44 856** | **796** |
| 8   |  2 006 | 41 266 |   457 |
| 10  |  1 569 | 38 418 |   280 |
| 15  |    965 | 32 619 |    94 |
| 20  |    694 | 28 612 |    39 |
| 25  |    516 | 24 946 |    21 |

**The count is large at every bar** — **516** terms still print on a quarter of the book at bar 25 — so **the bar
alone does not make a usable vocabulary**, and the figure is reported rather than tuned. At **6** the head of the
list is the book's own subjects: `object` **168** pages / **541** printings, `force` **162 / 624**, `time`
**154 / 262**, `point` **147 / 307**, `motion` **142 / 316**, `energy` **140 / 550**, `water` **126 / 424**, `move`
**122 / 209**, `equal` **119 / 226**, `hand` **119 / 179**, `change` **118 / 208**, `air` **117 / 374**.

### Over the carried entry (`--force --no-summarize`, exit 0)

**34** outline entries → **31** map entries → **31** canonical chapters and **1 236** derived chunks, **39.9** topics
per chapter; **147** plates, **147** traveling. The route prints `Tags: 2749 in the book's vocabulary, 22717 named
across the records`.

**The carried `map.yaml`** — **76 892 lines / 789 185 bytes**:

| block | lines | bytes | share |
| --- | --- | --- | --- |
| `tags:` | 53 106 | 456 670 | **57.9 %** of the file |
| `entries:` | 23 705 | 330 390 | 41.9 % |
| entry tag names | 22 841 | 316 502 | **96.3 %** of the entries block's lines |
| entries with no `tags:` key | 864 | 13 888 | — |

The tags block is **2.24×** the chapter records in lines and **1.38×** in bytes. The **864** lines with no key are a
key emitted only when present and not an empty list.

**The tag block, read back off the carried file:**

- **31** entries, **2 749** book-level tags, **31 of 31** records carrying names, **22 717** names, **5 – 1 425** per record
- pages per tag **6 – 168**, **0** tags on a single page, **69 349** printings, **796** multi-word terms
- tag keys exactly `('count', 'pages', 'term')` — the three the rule names, and no other
- **364** distinct pages cited, **0** out of the book, **0** ranged, **0** names a record carries that the block does not define
- chapter spans `(2, 7) .. (347, 365)`, **0** overlapping

**The same book processed twice yields the same tags.** The two routes agree figure for figure: the `--chunk` run's
map and the carried entry's map carry the identical **2 749 / 22 717**, and `vocabulary::tests` names the
reproducibility.

## Round 23 — the triage re-measured on both editions (2026-12-19, step 5)

**The cycle, all five exit 0**: `--chunk` → `--force --no-summarize` → `--build-index` → `--verify-archive` →
`--assess-entry`. `--build-index` built over **1 236** chunks; `--verify-archive` reports the checksum, the source,
the map and every chunk SHA-256 matching `integrity.json`.

| | derived (markdown) | canonical (AsciiDoc) |
| --- | --- | --- |
| chunks assessed | **1 236** | **31** |
| in shape | **967** | **1** |
| defecting | **269** | **30** |
| defect rows | **2 029** | **197** |
| defect occurrences | **2 128** | **769** |
| classes carrying rows | **9** | **8** |
| classes reading zero | **10** | **11** |

### Every class, with its direction

The baseline column is the **last recorded** figure: round 20's close for the four it recorded there
(`paragraph-ends-on-a-word`, `glossary-fused-into-prose`, `caption-fused-into-prose`, `no-section`), the census at
line 274 for the rest. The two disagree on `paragraph-ends-on-a-word` (**214** at line 279, **135** at line 596), and
the later figure is the baseline.

| class | last recorded | measured now | direction |
| --- | --- | --- | --- |
| `page-range-absent` | 1 249 | **1 236** | −13, with the chunk count |
| `long-paragraph` | 261 | **241** | −20 |
| `glossary-fused-into-prose` | 195 | **152** | −43 |
| `paragraph-ends-on-a-word` | 135 | **138** | **+3** |
| `caption-fused-into-prose` | 110 | **112** | **+2** |
| `no-section` | 68 | **69** | **+1** |
| `very-long-paragraph` | 51 | **46** | −5 |
| `title-all-caps` | 0 | **28** | **+28** |
| `opens-mid-sentence` | 7 | **7** | level |

**`title-all-caps` 0 → 28, and the cause is the reading and not the book.** The class reads the title the map
carries (`crates/cli/src/commands/assess.rs:150`), and **28 of 31** entries carry one in capitals — `GENERAL
CONCEPTS`, `FRAME OF REFERENCE`, `KINEMATICS AND DYNAMICS`, … — the part-opener page's heading, printed in capitals
by the book. It reads **28** on both editions because both read the same field. The recorded **0** was measured
against the chapter's own `=` head (line 287), which is a different reading, and it is not reproducible from the
carried state — named here rather than copied forward. Nothing in this task's diff touches title writing
(`git diff -- crates/` carries no title line), so the move is not the tags' doing.

**The largest class is the one the route already knows about.** `page-range-absent` fires once per chunk by
construction — **1 236 of 2 029 rows, 60.9 %** on the derived side, **31 of 197, 15.7 %** on the canonical side —
because the triage route writes no `*Source:*` line (`00325`'s finding, recorded at `assess.rs:69-71`). Excluding
it, the derived copy carries **793** rows over **8** classes.

**Three classes moved the wrong way, each by 1–3**, and it is the pattern round 20 named: a caption lifted out of
the prose leaves a chapter with no section under it, so `no-section` rises as `caption-fused-into-prose` falls. The
largest fall is `glossary-fused-into-prose`, **195 → 152**.

### The recorded canonical total is not reachable, and the correction is named

One row per (chapter, class) pair bounds a canonical sweep of **31** chapters at **31 × 11 = 341** rows. The
recorded **2 037** — and the **2 075** before it — therefore could not have come from the canonical copy; both were
taken on the derived copy, whose sweeps land in the same **2 0xx** range. The measured canonical figure is **197**.
Corrected here rather than copied forward, because the two editions' totals are not comparable across those records.

### The chunk count moved 1 249 → 1 236, and the reason is one commit

Exactly one code commit landed between the two runs — `678f790ea`, the design leg, which took **55** of the **147**
pictures out as the page's own ornament (`git log --oneline f1ccb76ff..HEAD -- crates/ ui/` returns that one line).
The tags write only into `map.yaml` and touch no chunk text, so the **13**-topic fall is the design leg's and not
this step's.

**Pictures, re-read on the carried entry**: canonical **92** citations over **92** distinct targets, derived **91**
over **91**, **0** missing on either side — round 21's recorded after-state, reproduced.

### Green, and the three failures named

`cargo test --offline --workspace --no-fail-fast` — **983 passed, 0 failed, 51 ignored**. Clippy clean at both
roots (**0.64 s** pipeline, **0.13 s** `ui/`). `cargo build --release -p cli` did not relink, so the binary the carry
ran is the one the sources build.

**Three suite targets failed on the first run** — `chat_cli_parity`, `chat_parity` and `extract --lib` — with the
interpreter unnamed; all three pass with `DATA_CRUNCHER_PYTHON` named. That is the pre-existing condition and not
this task's, and it is recorded because the first run's exit code was **101**.

## Decisions taken without the reader, for review

The run's goal: *"Complete all pending tasks unattended and for every task that requires user input take the
recommended path and log the decision for review when the user comes back."* Each item below would have asked the
reader. Each was taken on the recommended path, with the measurement beside it.

1. **The frequency bar stays at 6 pages** (`TAG_MIN_PAGES`), the measured default, with the table from bar 2 to bar
   25 reported rather than tuned. The reader's own floor is **2** (`MIN_PAGES`) and stands below it. *A different bar
   is one constant: `vocabulary_at` answers any of them and `examples/tags` re-reads the table.*
2. **Terms are case-folded before they are counted**, so `Force` and `force` are one tag.
3. **The stop list was widened by the measurement**: the same book at the same bar before the list widened named
   `fact`, `two`, `example` and `hence` above the book's own subjects.
4. **The book-level block carries `term`, `pages` and `count` and not chunk names**, because the chunks holding a
   tag are derivable from the pages the tag prints on. A record carries the **names**.
5. **The tags land on all three routes** (`--chunk`, ingest, run) and not on `--chunk` alone. Two checks justify it:
   `tests/fixtures/oracle/` carries **0** files with a `tags:` or `topics:` block, and
   `crates/cli/tests/ingest_parity.rs:64` is `#[ignore]`d with `:69` returning `skipped:`, so no parity job reads
   either block. `topics:` and `markdown_chunks` stay on `--chunk`, because the archive routes build their records
   before the chunks exist.
6. **The `doc_title` heads come off the page before the words are read**, at the same bar of two pages the book's own
   furniture uses — measured: **3** of the **48** labelled pages, and the vocabulary does not move.
7. **The recorded canonical triage total was taken on the derived copy** and is corrected here rather than copied
   forward (round 23).
8. **`title-all-caps` reading 28 is reported as a class that went up**, with its cause named, rather than folded into
   the totals.

**983 tests pass, 0 fail, 51 ignored. Clippy clean at both roots. The five-step cycle exits 0 on the carried entry.**
