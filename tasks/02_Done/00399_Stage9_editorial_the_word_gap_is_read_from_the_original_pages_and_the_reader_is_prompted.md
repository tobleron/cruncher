# The word gap is read from the original pages, and the reader is then prompted

**Priority:** 00399
**Status:** DONE — 2026-12-24, **the cause is found without vision, the reader's three answers landed, and the rule is measured on the book: 596 marked headings the pages do not print fell to 232**
**Stage:** 9 — editorial (`crates/editorial`)
**Created:** 2026-12-23
**Owner:** Agent

## Goal

Find what causes the two copies of a book to differ, by reading the original pages, and put the choices to the reader before anything is repaired.

## Context

The reader, 2026-12-23 (question 4): *"Read the original PDF with vision capability to determine the gap difference then prompt the user (me, as the developer) to tell you what to do, and give me suggestions and recommendations then."*

The gap is measured and its cause is not: **540** words apart, **3 048** characters apart, in **27** of **31** chapters, and **no vision pass has ever run over the disagreeing pages**.

**Both figures in that paragraph are superseded by the measurements below.** The word counts are not compared at all on the reader's answer 12, and the agreement instrument was **not** stable — it reproduced **0.1317** against the **0.9827** recorded on 2026-12-19 until its own page-to-chapter pairing was fixed. What the task is for is unchanged: find the cause, then prompt the reader.

This reopens the closeness measurement the reader stopped on 2026-12-19 — *"ok, now I want you to completely stop the agreement task"* — **narrowed to the cause**. The five layout classes and the library-wide re-measure stay stopped.

## Steps

1. Name the disagreeing pages from the agreement table, by chapter and page range.
2. Read those pages with vision against the original PDF.
3. Sort the difference into causes — a cut, a fusion, an ordering loss, a mis-read mark, an invented word — with a count per cause.
4. Put the choices to the reader in the terminal, numbered, each carrying its measurement and its cost.
5. Repair only what the reader picks, and re-measure the gap afterwards.

## Verification

- **A cause per difference**, counted, over the **45** divergent titles — **25** marked and not lost, **18** unexplained.
- **The reader is prompted before a repair**, not after — the answer is the reader's and not the agent's.
- **The gap is re-measured after the repair**, on **titles**, the reader's answer 12 having retired the word counts.

## Notes

- The reading is by the model's vision, so its own errors are checked against the edition and not the other way round: the model read **1772–1851** where the page prints **1779–1831**, and the reader's vision read both right.
- The reader's eyes come in **after** the finished editions are published (`00394`, question 2), so this step runs on the model and is confirmed later, not now.

## The cause, found 2026-12-23 — before any reading

**The gap is not lost words.** Three measured parts, all deterministic:

1. **Insertions, not reordering.** **1 292** of **1 293** titles are shared, and their **relative order is preserved** — **779** of **782** unique titles form a common subsequence. The markdown carries **44** more unique titles, and those insertions shift everything downstream: only **6** titles sit at the same index and the shift runs to **+466**, averaging **+33.5**. So a position-by-position comparison pairs unrelated sections, which is what the earlier figures did.
2. **Extra sections.** The markdown carries **57** more sections and **51** titles the canonical copy lacks; the canonical copy carries **1** (`LIGHT`) the markdown lacks.
3. **Markup accounting.** The markdown carries **1 338** metadata comment lines the canonical copy does not. By count the books are **3 949** words apart; on the body, with markup set aside, the canonical copy carries **1 651 more** words, not fewer.

**The reader's side note, 2026-12-23: the two word counts are not compared at all.** The markdown is made for the model and differs legitimately — a link carrying only its domain, an image description in place of the image — so words the AsciiDoc does not carry are expected there and are not defects. The comparison moves to **titles** (question 12).

**A second defect found in the same pass, and fixed.** The agreement measurement's own page-to-chapter pairing indexed **31** map entries into **1 307** derived files, so a page was compared against an unrelated section: page 9 prints *Frame of Reference* and its CONCEPT paragraph and was paired with the contributors page, sharing **3** of its **169** long words. With the pairing broken the four figures read **0.1317 / 0.1240 / 0.0436 / 0.7096**; **after the fix they read 0.9824 / 0.9933 / 0.8949 / 0.9957**, within **0.0003 / 0.0003 / 0.0122 / 0.0008** of the figures recorded on 2026-12-19, the residue being the entry's own re-cut since then. The pairing now takes the copy whose count matches the map (`crates/cli/src/commands/read_back.rs`); clippy is clean on the crate.

**What is left for the reading** — the unexplained part, on the reader's answer 13: the **1 651** body words and the **51** titles the two copies disagree on. The accounting is settled, so the model is not spent on what the table already explains.

## The divergence named, 2026-12-23 — and the split that needs no model

**The figures above are corrected.** Measured over the two copies directly, the divergence is **45** titles, not **51**, and **none** is in the canonical copy alone: the canonical copy carries **1 292** headings over **739** unique titles, the derived copy **1 349** over **784**, and **739** are shared. Every divergent title runs one way — the derived copy carries it and the canonical copy does not.

**The split, and it is most of the answer.**

| | titles | what it means |
| --- | --- | --- |
| **Present as body text in the canonical copy** | **25** | The words are there; the **heading mark** is not. A marking difference, not a loss. |
| **Absent from the canonical copy entirely** | **20** | The real candidates for a reading. |

**Two of the 20 are visible without a model**, and they are defects in the *derived* copy rather than losses in the canonical one:

- **`(3.6 • 106) J. KINETIC ENERGY`** — a mangled equation heading, carried as `(3.6 • 106) j. kinetic energy`.
- **`MatterSTRUCTURE OF MATTER`** — two titles fused with no space between them, the page-break word join the reader paused.

So the unexplained part is **18** titles, not 20.

**Why the 25 are the reader's paused rules.** *Heading role separated from appearance* and *run-in headings kept inline* are both in `00394`'s four restoration rules, **paused at the reader's direction**. A title the canonical copy carries as body text is exactly what those two rules would mark. The 25 are therefore not unexplained — they are the residue of a decision the reader has not yet taken.

**The page ranges.** `map.yaml` carries page ranges at **chapter** grain only and no per-section line exists, and `assessment.tsv` gives a range to **31** of **1 304** rows. So a section's page is estimated from its position inside its chapter and is reported as an estimate — coarse where a chapter runs many sections over few pages (*Light*, **77** sections over **19** pages).

**The instrument, built for this.** `--read-pages 9,143` (`crates/cli/src/args.rs`) narrows `--read-back-entry` to **named pages**, so the reading leg covers only what was named and the entry's own score is not consulted — the reader's answer 13 made the pass cover the unexplained part and nothing else. `verify::set_of_named` builds the set and `Reason::Named` marks why a page is there. Clippy clean on the workspace; **689 passed, 0 failed** in `chunk`, **145 passed, 0 failed** in `cli`.

## The first vision pass ran — 2026-12-23, and it is not the pass this task needs

The entry's own confidence set was read first, because it already existed: **16** pages, **1 038.0 s**, **64.9 s** each.

**0 agreeing out of 16.** 14 omitting, 14 inventing, 2 unread. That is the third measurement of the same fact — **0** of **19**, **0** of **70**, and now **0** of **16** — and it is why the reader's own eyes read the finished editions and not the model.

**What the readings describe is not on the pages.** Every reading names a photograph and its caption — *"A WOMAN WITH A SUNBURNED NOSE."*, *"Transverse waves produced by a water droplet."*, *"A MAN ICE FISHING IN MONTANA."* — and **all 16 pages carry 0 picture files** in the entry's `figures/`. So either the picture leg missed photographs the page carries, which is the measured **88.6%** of **9 688** image objects classified as not pictures, or the model invented the descriptions. Neither is settled by the pass, and the standing rule says the model's reading is the check against the edition and not the other way round.

**This set is not this task's set.** It was built from the entry's per-page confidence and **2** of its **16** pages overlap the **28** the agreement table names, so it answers *how sure the pipeline was* and not *why the two copies differ*. The **17** pages carrying the **18** unexplained titles are read next, and they are the pass the reader's question 4 asked for.

## The 17 named pages were read — 2026-12-23, and the fourth zero

`--read-back-entry … --read-pages 9,51,57,58,141,143,147,149,235,284,291,292,299,335,336,347,348`, over **Gemma-4-E4B-Q6_K_P**:

**17 pages, 1 231.3 s, 72.4 s each. 0 agreeing / 15 omitting / 15 inventing / 2 unread.**

**0 agreeing, for the fourth time** — after **0** of **19**, **0** of **70** and **0** of **16**. The set is different each time and the answer is the same, which is what makes it a measurement of the instrument and not of the pages.

**Every reading names a picture the page does not carry.** Fourteen of the fifteen readings omit something the edition prints and invent something the edition does not, and the inventions are pictures and diagrams — *"a specific diagram showing two circles (radii 2 and 4)"*, *"the cheerleader overlooking a massive stadium crowd"*, *"a Universal Product Code being read by the scanner"* — on pages whose `figures/` holds **0** files. Two pages returned no line at all (**147**, **235**).

**And the second classifier puts a number on the other side of it.** Run over the same book on the same day, `yolo26s_doc_layout` returns **130** `Picture` regions and **92** `Caption` regions (`00396`), against **96** picture files in the entry and **92** cited pictures. So the photographs the model reads may be real and dropped by the picture leg — the measured **88.6%** of **9 688** image objects classified as not pictures — rather than invented. That is the first evidence pointing at the picture leg instead of at the model, and it is why the reader's question 4 now has a route rather than only a zero.

## The cause, found 2026-12-24 — and the check now runs without a model

**The reader's rule:** *"Find the cause of the problem and fix that, do not make workarounds just because you cheated
with vision capability to know what it was, the final objective is to deterministically determine what errors without
needing the vision capability to identify the problem."*

**The cause is a composed title, and it is one function.** `crates/editorial/src/topics.rs`, `topic_title`:

```rust
format!("{chapter} — {heading}")
```

The chain is `llm::derive` → `divide` → `topics::subdivide` → `topic_title`, so a topic's title is the chapter's name
and the block's heading joined, while the canonical copy carries the block's heading alone. `topics.rs`'s own header
names where the sub-headings come from: *"`regions::subtitles` reads **437** `paragraph_title` regions over **257** of
**365** pages."* So the second copy's titles are built from the page's own sub-title marks and not invented.

**The earlier split of 25 / 20 is corrected.** It came from exact-string set difference, one direction only. Run in
**both** directions — and the direction is the whole finding, because a short heading is a substring of a long one —
every divergent title has a counterpart and **nothing is unexplained**. `--title-gap NAME`
(`crates/cli/src/commands/titles.rs`, comparison in `crates/editorial/src/titles.rs`) prints the count as one number
per kind:

| | heading lines | distinct titles |
|---|---|---|
| Titles differing | **51** | **45** |
| **Shortened** — a heading the other copy carries, truncated | **3** | **3** |
| **Composed** — a heading the other copy carries, with words added | **48** | **42** |
| **Unexplained** — no counterpart either way | **0** | **0** |

**Two counts and not one, because a title can be marked in more than one place** — the earlier figures of 45 and of 42
were taken over distinct titles, the 51 and 48 over lines. Both are printed side by side so neither figure alone states
the finding.

**The two defects the vision pass named are detected without it.** Under the both-directions rule:

- `MatterSTRUCTURE OF MATTER` → **composed**, counterpart *structure of matter* — the page-break word join.
- `(3.6 • 106) J. KINETIC ENERGY` → **composed**, counterpart *kinetic energy* — the mangled equation heading.

Both are in the **48**. So the pattern the reader asked for is caught on the next run with nothing running: the vision
pass opened the question at **1 231.3 s** over **17** pages returning **0 agreeing**, and this check reaches the same
titles in one pass over the two directories.

**The comparison folds case and spacing** and takes the longest host, because a short heading is a substring of many
and the counterpart is the one carrying the most of the title: *Artificial Light* ← *Artificial Light in Premodern
Times*, *The Electromagnetic Spectrum* ← *the electromagnetic spectrum*.

**What the check does not decide.** *Whether a composed title is a defect is the reader's*, and the mark that would
settle it exists and is not reaching these titles: `StructureEntry::generated` becomes `title_generated` in
`map.yaml`, and measured over the whole book it appears **once**, on *Front matter*, against **42** composed titles
carrying none. None of the four sampled composed titles appears in `map.yaml` at all.

**Measured:** `cargo test -p editorial` **128 passed, 0 failed** (7 new), `cargo test -p cli` **145 passed, 0 failed**;
clippy clean at the workspace root; **1 483 passed, 0 failed** across the twelve crates.


## The cause, found and fixed the same day — 2026-12-24

**The reader:** *"Then fix it first."* The check above names the gap; this is what closes it.

### One rule took every heading that ends on the chapter's name

`crates/chunk/src/chunk.rs` → `repeats_the_chapter`, read inside `anchored_headings`, which runs on
`Form::AsciiDoc` **only**. The test was *the heading's letters end with the chapter's letters, and the heading is
longer*. Measured over *Science of Everyday Things*, Volume 2: **57** headings end on their chapter's name and **56**
of them are sub-headings the book prints.

| chapter | headings the rule took off |
|---|---|
| *Thermodynamics* | 13 — *The Laws of Thermodynamics*, *The First Law of Thermodynamics*, … |
| *Energy* | 7 — *Mechanical Energy*, *Potential Energy*, *Rest Energy*, *Three Types of Energy*, … |
| *Pressure* | 6 — *Measuring Pressure*, *Blood Pressure*, *Air Pressure*, *Hydrostatic Pressure*, … |
| *Friction* | 5 — *Efficiency and Friction*, *Rolling Friction*, *Static Friction*, … |
| *Light* | 4 — *Artificial Light*, *Incandescent Light*, … |
| the other eleven | 22 |

**One of the 57 is the case the rule was written for.** Page 201 prints `Structure of` beside
`S T R U C T U R E O F M AT T E R`, so the second half arrives as `MatterSTRUCTURE OF MATTER` — the chapter's name in
the page's display setting with a piece of its own words glued in front, and **no space where the two settings met**.
Every one of the other 56 has a space at the join.

**The fix is the boundary at the join**, and it is one character: the chapter's name carried whole at the end of the
heading, and the character before it not a space. The case is folded and the spacing is kept, because the join is a
fact about the printed line and not about the letters. `crates/chunk/src/chunk.rs` → `repeats_the_chapter`, four tests
in the same file.

**The same reading is now taken on the derived leg.** `anchored_headings` runs on the AsciiDoc form only, so a test
private to it leaves the derived copy carrying a heading the reader's copy does not — measured, **1** of the **1 349**
derived headings was `MatterSTRUCTURE OF MATTER`. `crates/chunk/src/topics.rs` → `split_at_headings` reads the same
test, on the chapter's own name, and the line goes on both sides.

### A correction to what the check reported

**`no_heading` is not a heading-detection failure.** `crates/chunk/src/shape.rs` → `Kind::NoHeading` fires when *the
first line is not a level-1 heading*, and the derived copy is cut at level 2 and below (`crates/chunk/src/topics.rs`
→ `Block::is_topic`), so **1 302 of 1 307** derived files carry it while the copy carries **1 349** headings. The
earlier reading — *"the page-heading detection returns nothing on this book at all"* — was wrong and is corrected
here. `analysis.json`'s `page_headings: {}` is empty by design (`crates/cli/src/commands/chunk.rs:376`) and is not
the detector either.

**The instrument is `crates/chunk/examples/two_copies.rs`** — one page range, both forms, one run, because the
question is which leg drops a heading. `--pages 275-282 --title Resonance` returned **31** against **33** before the
fix and **33** against **33**, **0** differing, after it.

### Measured after both fixes, on the reference book

`crunch --recut-entry` over the entry's own **31** chapters, then `crunch --title-gap`:

| | before | after |
|---|---|---|
| Headings, canonical copy | **1 292** | **1 348** |
| Headings, derived copy | **1 349** | **1 348** |
| Titles differing, whole copy | **51** lines / **45** titles | **0** / **0** |
| Derived files | **1 307** | **1 305** |

`crunch --verify-archive` passes on the re-cut entry.

**The check's grain is a weakness and is named here.** `--title-gap` compares a title against **every** heading the
other copy carries, not against the headings of the chapter it sits in — so a title can be read as explained by a
heading in a different chapter. Measured per chapter instead, **2** rows survive:

| heading | which copy carries it | cause |
|---|---|---|
| `LIGHT` | canonical only | a level-1 heading inside a chapter body; the topic cut opens only at level 2 and up, and a block that is not a topic and sits after the first one is dropped (`crates/chunk/src/topics.rs` → `Block::is_topic`). **3** such lines in the whole book — *MAGNETISM*, *LIGHT* and the front matter's title page |
| `KINEMATICS AND PARTICLE DYNAMICS` | derived only | one contents entry on page 4, written as an AsciiDoc line block in the reader's copy (`\|KINEMATICS AND PARTICLE` / `\|DYNAMICS`) and as a heading in the model's (`crates/chunk/src/lines.rs` → `block`) |

**Measured:** `cargo test --workspace` **1 498 passed, 0 failed**; clippy clean at both roots
(`--locked --workspace --all-targets -- -D warnings`); `cargo test -p chunk` **694 passed, 0 failed** with four new
tests in `crates/chunk/src/chunk.rs`.


---

## The pair is re-cut by the reader, 2026-12-24 — the check no longer compares the two copies

**The reader's ruling:** *"Asciidoc notation is different than markdown notation. Asciidoc = for
heading while markdown # In all cases Asciidoc being the canonical format DO NOT compare it with
markdown AT ALL, compare asciidoc directly with the pdfium output, and if the pdfium output is not
clear, take a screenshot of the PDF page and run it with model vision pass (your own model's vision
pass because currently I am using another model in place of gemma and I am busy). So no comparison
should be done between markdown and asciidoc, only comparison is between asciidoc and pdfium …
Make this the default behaviour because the markdown should have many small chunks unlike the
asciidoc which whill have 1 file for each chapter and 1 file for all of the frontmatter etc. Verify
that no document conflicts this behaviour."*

**The reason is the grain, and the reader gave it.** The markdown is cut into **1 305** topic files
where the canonical copy carries **31** chapters and **1** file for all the front matter, so the two
are not the same shape and a comparison between them measures the cut and not the book.

### What the check reads now

| | before | after |
|---|---|---|
| Host set | the other copy's headings | **the source page's own regions**, read by Pdfium and the layout model |
| Source | the entry's `llm/*.md` | **the entry's own `original.pdf`**, named by `cksum` |
| Grain | the whole copy | **the chapter**, over the pages `map.yaml` gives it |
| Kinds | shortened / composed / unexplained | **missing / extra / altered** |
| Fallback | none | **a page the read answered nothing for**, named, and the vision pass runs on it |

**The label set is the model's own, measured and not guessed** — `crates/extract --example layout --
--pages 1-365 --tally` over all **365** pages and **5 956** regions: `doc_title` **48**,
`paragraph_title` **437**, `figure_title` **64**, and **no `table_title`** at all, the model labelling
a table `table` over **7** regions. Furniture, left out and named: `header` **218**, `footer` **708**.

### The documents that conflicted, and what each now says

| document | what it said | what it says |
|---|---|---|
| `docs/base_book_rules.md` → *Editions* | *"The two copies of a book must agree on the rules, and the words must match — compared by title, not by position"* | the canonical edition is measured against the source, never against the markdown; the earlier figures kept as history |
| `docs/CRUNCHER_REQUIREMENTS.txt` §4 | *"The rule the two copies are held to"* | the rule the **canonical copy** is held to, plus the ruling and the grain that set it |
| `docs/CRUNCHER_REQUIREMENTS.txt` §4 | *"a disagreement between the copies is resolved by vision against the original page"* | the resolution runs against the **source**, and the vision is the **fallback** and not the opener |
| `AGENTS.md` → *Rust* | the two directories *"cannot disagree about what the book says"* | they are not compared with each other; the canonical copy is measured against the source |
| `README.md` → *Archive Entry Format* | the same claim, with the character figures | the same correction, with the figures kept as history |
| `docs/markup-formats.md` | *"the two copies of the book carry the same text character for character"* | stale and superseded; the ruling is named beside it |
| `docs/base_book_rules.md` → *The claim* | *"The two copies of one book are 540 words apart"* | the two renderings, marked as the cut against the book and not the standing measure |

**No document now states the two-copy comparison as the measure.** The two-copy figures survive in
five places, each marked as history, because the reader's rule is that a superseded number is kept
and not deleted.

### The two questions the reader has not answered

Both were put and both came back *"read my first answer"* / *"will not answer now"*:

- **The check's grain.** Settled by the ruling above — the chapter is the grain, because the copy is
  one file per chapter and the map carries the pages each chapter was cut from. Recorded here rather
  than asked again.
- **The chapter prefix on the model's titles.** **1 208** of **1 213** topic titles are the chapter's
  name prefixed onto the author's heading by `topics::topic_title`. The words are the author's; the
  dash is ours. Still open.

### The heading class the ruling exposed

Run one chapter at a time through `chunk::for_paged`, the two copies differ by **one line each**, and
both are *extra* in the model's copy:

| chapter | canonical | model's | the extra line |
|---|---|---|---|
| Front matter, pages 2-7 | **19** | **20** | `KINEMATICS AND PARTICLE DYNAMICS` — one contents entry, a line block on one side and a heading on the other |
| Light, pages 347-365 | **77** | **78** | a sentence read as a heading — *"MUCH TO MARIE CURIE will emit light of a given frequency…"*, which becomes a **108-character** title |

**`LIGHT` and `MAGNETISM` are gone.** The chapter's own title is now carried at the same depth on both
sides, so the row this file recorded above is stale and is corrected here.

**The paragraph-as-title class, measured over the whole book:** **27** of **1 213** recorded topic
titles run past **60** characters. Most are genuine multi-part headings the book prints (*AMERICA AND
CHINA: FRAME OF REFERENCE IN PRACTICE*); about four are sentences or broken fragments — *GROUND ARE
UNDOUBTEDLY THE OLDEST PUMPS KNOWN*, *Machines and Classical*, *FOUNDATIONS OF ELECTROMAGNET IC
THEORY*. **6** of **1 305** model files carry a title past **60** characters.

### The measure, and the answer to the reader's question

**The reader's opening question was** *"where does the markdown chunks get the titles that do not
exist in the original PDF from?"* — and it is a question about **words**, not about labels. The layout
model labels **437** paragraph titles over the book where the copy marks **1 348** headings, so a
comparison of the two label sets measures the two readers and not the book. The page's **text** carries
every word either reader saw.

**Measured, over the reference book** (`crunch --title-gap`, the entry's own `original.pdf` read
through Pdfium and the layout model):

| | figure |
|---|---|
| Headings printed on the pages | **495** |
| Headings marked in the copy | **1 348** |
| **Marked headings whose words are on the page** | **1 343 of 1 348** |
| Marked headings whose words are **not** on the page | **5** |
| Pages the read answered nothing for | **0** of **365** |

**The five, and the cause of each** — every one checked against the source with `pdftotext`, not
asserted:

| heading | chapter | cause |
|---|---|---|
| `ACCELERATION CENTER OF GRAVITY` | Statics and Equilibrium, 133-139 | **a fusion.** The page prints `ACCELERATION` and `CENTER OF GRAVITY` separately — **133** and **23** occurrences in the source |
| `APERTURE DIFFRACTION` | Light, 347-365 | **a composition.** `APERTURE` appears **19** times and `DIFFRACTION` **61**, and never as the phrase |
| `Rashmi Venkateswaran` | General Concepts, 8-8 | **outside the chapter's range.** The name is on **page 7** and the chapter carries page **8** |
| `. f = 1 T = 1` | Thermal Expansion, 243-274 | **an equation read as a heading** |
| `Front matter` | Front matter, 2-7 | **a chapter name the title page does not print.** The title page carries `SCIENCE OF EVERYDAY THINGS VOLUME 2` |

**So the answer is: the words come from the page in 1 343 of 1 348 cases, and the five that do not are
two fusions, one composition, one page outside its chapter's range, one equation, and one chapter
name.** None of the five is an invented title.

### The bug the measure found in itself

**The first run reported 63 headings whose words were off the page, and 58 of them were in one
chapter** — *Thermodynamics*, pages 214-233. That was an artefact of the check and not of the book.

**Two chapters are both named *Thermodynamics*** — chapters **19** over pages 180-200 and **21** over
214-233 — and the file lookup was by name, so `.find()` returned the first file for both. Chapter 21's
pages were therefore read against chapter 19's headings. Checked against the source with `pdftotext`:
**43** of those 58 sit on pages **188, 189, 197, 198 and 204**, which belong to the first chapter.

**The pairing is by position now**, which is the numbering `chunk::chunk::paged_name` writes and the
same fact the copy carries. The figures moved with it:

| | by name | by position |
|---|---|---|
| Marked headings | **1 302** | **1 348** |
| Words on the page | **1 239** | **1 343** |
| Words off the page | **63** | **5** |
| Matching | **327** | **348** |
| Missing | **69** | **53** |
| Extra | **614** | **596** |

**`00396` is the next task and it is free.** The four free tasks named to the reader are `00383`,
`00384`/`00385`, `00387` and `00396`; `00397` and `00398` sit behind `00396`.

---

## The reader's three answers, and what each one landed (2026-12-24)

The reader answered the three open decisions in one turn. Each answer is quoted and the work it
produced is measured below.

**Q1 — the chapter prefix on the model's titles: *"Drop the prefix."***

`chunk::topics::topic_title` composed `"{chapter} — {heading}"`, and **1 208 of 1 213** topic titles
carried it. The composition is gone, so the title is the heading alone and the chapter's own name
stands where the book prints no heading.

**The boundary is not lost, and the reason is the nesting.** `chunk::map` writes the topics *inside*
the chapter's own record (`topics:` under `entries:`), so the chapter is the parent and the name does
not have to travel in the title to be recoverable. What the prefix bought was a second copy of a fact
the record already held.

**Q2 — the five headings whose words are off the page: *"these do not look like titles, they are
physics definitions such that Name of Term: Scientific explanation of physics term. So this needs to be
detected rather than fix. There is nothing to fix here, because it's not a title!!"* **

**The class was measured before the rule was written**, and the first measurement retired the obvious
reading: of the **1 348** headings the canonical edition marks, **1 064** are all capitals and **26**
carry a colon, and only **4** are both. So the mis-classification is **not** in the heading's own text
— the colon is gone by the time the copy writes it. The question is what the **page** prints.

| measured | figure |
|---|---|
| Pages carrying a *Key Terms* rubric | **61** of **366** |
| Definition-shaped lines over the book | **450**, over **70** pages |
| Pages carrying two or more of them | **59** |
| Run-in lines closed by a **colon** | **423** |
| Run-in lines closed by a **full stop** | **79** |
| Marked headings the page prints as `TERM: explanation` | **459** of **1 348** — **34.1 %** |
| Marked headings that stay headings | **889** |

The two heaviest chapters are *Thermodynamics* (**90**) and *Thermal Expansion* (**60**), which is where
the book's key-terms apparatus sits. **Page 17** is the shape in the open: a two-column *Key Terms* page
printing `ABSOLUTE: Fixed; not dependent on anything else.` and `CALIBRATION: The process of checking…`
side by side.

**Q3 — *"Let us polish perfectly science of everyday ebook first and then we think of going to another
ebook."*** Nothing to code; it scopes the rest of the work to this book.

### The rule, and it is a rule on the shape of the line and not a list of terms

`chunk::headings::is_a_definition` reads one line: **a capitalised term at the line's head, closed by a
colon, with the explanation after it.** No term of this book is named anywhere — the reader's standing
rule is deterministic rules and not special workarounds, and a lookup table would be the second.

**The colon is necessary and not sufficient**, and the suite proved it: run on its own the rule demoted
four **headings**, every one of them a line the book already had a name for.

| the line demoted | the task that named it | the guard that keeps it |
|---|---|---|
| `A COMMON EXAMPLE OF RESONANCE: A PARENT PUSHES HER CHILD ON A SWING.` | `00312` | `continues_a_title` — the rest is capitals closed by a full stop |
| `CONSERVATION OF ELECTRICAL` / `CHARGE:` | `00321` | `wrapped_first` — the line above is the title's first half |
| `CONSERVATION OF ANGULAR MO` / `MENTUM:` | `00321` | `wrapped_first` |
| `AMERICA AND CHINA: FRAME` / `OF REFERENCE IN PRACTICE.` | `00341`, the reader's own defect of 2026-12-19 | `continues_a_title`, then `wraps_ahead` |

**All three guards were already in the file**, which is why the rule cost no new machinery:
`continues_a_title` re-reads the uncapped continuation pattern `00312` built, `wrapped_first` is `00341`'s
own test, and `wraps_ahead` is the test the run-in arm below already reads.

**The mark is the book's standard's and not an invention.** `docs/base_book.adoc` → *A Description List*
states `Term:: The definition of the term, on the same line.`, and the book's own apparatus prints the
same shape under `.KEY TERMS` — *Momentum:: The product of mass and velocity.* So
`chunk::syntax::definition` writes it, and it takes **no `form`** because a description list is `term::`
in both renderings and the reader's ruling is that the two are not compared with each other. **22** terms
carry an internal run of spaces where two columns meet, the widest **22** on page 38 —
`CONSERVATION OF ELECTRICAL                      FRICTION` — so the term's spaces are folded and the
column bleed is not printed as part of the term.

### The reader's five, and how many the rule settles

| heading | cause | settled by the rule |
|---|---|---|
| `ACCELERATION CENTER OF GRAVITY` | the page prints `ACCELERATION:` and `CENTER OF GRAVITY:` apart (p133) | **yes** — the fusion was two definitions read as one title |
| `APERTURE DIFFRACTION` | `APERTURE:` and `DIFFRACTION:` in the Light chapter | **yes** — same |
| `Rashmi Venkateswaran` | on page **7**, outside the chapter's range | **no** — a name, not a definition |
| `. f = 1 T = 1` | an equation read as a heading | **no** — not a definition |
| `Front matter` | the chapter's own name | **no** — furniture |

**Three of the five** are this class and the rule reaches their cause rather than patching the symptom.
The other two are not definitions and stay as they are.

### The residual, measured and left

**4** lines over the whole book are a term closed by a colon with nothing after it on that line, and **1**
of those **4** is followed by prose rather than another term. Page 17's `CARTESIAN COORDINATE SYSTEM` is
one of them — its explanation runs onto the lines below it — and it came back as a heading. **One case in
366 pages is not a rule**, so the number is recorded and the line is left.

### Verification

- `cargo test -p chunk` — **700 passed, 0 failed**, up from **694**.
- `cargo test --workspace` — **1 506 passed, 0 failed**, up from **1 500**.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean at **both** roots.
- `crunch --example route -- --pages 17` — **12** headings before, **1** after; **11 of 12** terms on the
  page came back as `TERM:: explanation`.
- The five failures the first cut of the rule produced are named above with the guard that closes each,
  and the count went **5 → 2 → 0**.

---

## The reader's second question: is the module being customised to this book? (2026-12-24)

The reader asked twice, the second time in full: *"I am seeing a lot of the ebook terms inside the code. Are you
customizing this module to detect the specific words in the science of everyday.. ebook? I told you before we are
building deterministic program to detect generally in any PDF, so if you used some words here just to match this
ebook, how is the cruncher app going to generalize to process any PDF later on?"*

**The answer is measured, not asserted**, and the measurement separates code from comments and from test data —
whole-word matches over `crates/*/src/*.rs` with `mod tests` blocks and comment lines removed:

| where the words sit | count |
|---|---|
| The new detection — `is_a_definition`, `continues_a_title` | **0** of 39 terms |
| Production code, whole-word hits | **78** |
| … of which are the Rust word `Object` (`Value::Object`, `as_object()`) | **60** |
| … of which are the prompt word *subject* | **4** |
| The rest | sample lines inside test code |
| Files carrying a book term somewhere | **29** of 39 — comments and tests |

**The detection names no word.** The rule reads the shape of a line — capitals at the head, a colon, prose after it —
and it runs on any PDF.

### The one real gap, and it is closed

`front_matter::reference_markers()` returned `"A SCHLAGER INFORMATION GROUP BOOK"` as the imprint marker — **the one
book-specific literal in the production code** — and its own comment read *"The markers Science of Everyday Things
prints, measured on its own pages."* On another book that marker matched nothing.

The reader was offered three options — derive it, file it, or drop the label — and took the recommended one:
**derive it from the book**. The derivation turned out to be a **removal**, and the measurement is over **three**
books rather than one:

| book | old markers | new markers | pages changed |
|---|---|---|---|
| *Science of Everyday Things*, Vol. 2 | Cover, Imprint, Copyright, TOC, … | the same | **0** |
| *Encyclopedia Britannica*, Vol. 7 | FrontMatter, Copyright, … | the same | **0** |
| *A Selection of Poetry by Rumi* | Cover, FrontMatter, … | the same | **0** |

The publisher's name fired on **one** page of the reference book — p2 — and `EDITED BY`, already in the same list,
fired on the **same** page. So the name was dead weight on the very book it was measured for, and the list now
carries the attribution lines a book's apparatus prints: *edited by*, *written by*, *translated by*, *illustrated by*,
*published by*.

**A positional rule was measured and rejected.** The obvious derivation — the imprint is the page after the cover —
is **wrong on a second book**: *Encyclopedia Britannica* prints its **copyright page on p2** and its **title page on
p3**, the reverse order. So the imprint is marked by the book's own words and not by its position, which is the
reading `Markers` already stated.

**The bound is stated rather than hidden.** `EDITED BY` and `WRITTEN BY` fire on **one** page of **one** book;
`VOLUME` fires on Britannica's cover (**p1**) and `PRESS` on four of its pages, so both are too loose to take. On the
other two books **no** attribution line fires on any front page, and the imprint label never fires there — the page
is still kept, as `label` promises, and is labelled `FrontMatter` rather than mislabelled.

**Verification of this leg:** `cargo test --workspace` **1 508 passed, 0 failed**, up from **1 506**; clippy clean at
both roots. Two tests added — the imprint fires on the reference book's own p2 through `EDITED BY`, and a book with no
attribution line is kept and not mislabelled. One existing test's fixture moved from the publisher's name to the
marker that is still there (`page_class::the_front_matter_outranks_the_composite_shape`), and its own point is
unchanged.

## The rule is measured on the book, 2026-12-24 — the re-cut, and the figures before and after

The reader's standing rule: **a claim about the finished edition is measured on a book, not asserted.** So **459**
fewer headings was a claim until the book was re-cut and the check re-run.

**The re-cut.** `--recut-entry` on *Science of Everyday Things*, Volume 2 — the entry's own **31** records as the
structure, both renderings cut again, **365** pages read. It is the route `00360` measured rather than `--chunk`,
because the outline route returns **1** chapter on today's tree and the reference implementation returns **350**.

**The figures, `--title-gap` before and after the re-cut** (the same command, the same entry, the same original):

| | before | after |
| --- | --- | --- |
| Headings marked in the copy | **1 348** | **721** |
| Words on the page, of the marked | 1 343 | **718** |
| Matching | 348 | **347** |
| Missing — the page prints it, the copy drops it | 53 | **72** |
| Extra — the copy marks it, no page prints it | **596** | **232** |
| Altered — both carry it, not word for word | 221 | **110** |

**The mis-classification the reader named is the Extra class**, and it is the one that fell: **596 → 232**, a fall of
**364**, **61 %**. Those are lines the copy marked as headings and no page prints as headings — a term the page
*defines* is printed as body text, so the layout model returns no heading region for it, and the copy was marking it
anyway. **1 348 → 721** is **627** fewer marked headings, of which **628** now stand as `TERM:: explanation` in the
canonical copy — measured over `chunks/*.adoc`, **628** lines carrying the mark.

**The reader's own two fusions are closed.** `APERTURE DIFFRACTION` is gone from the report and from the copy — it
appears **0** times in `chunks/` and once in `map.yaml`, as a topic record and not a heading. `ACCELERATION CENTER OF
GRAVITY` does not appear in the report either.

**The Missing class rose, and the arithmetic is why.** **53 → 72**. The copy now marks **627** fewer things, so more of
what the pages print is not carried by the copy. Measured over the **71** printed lines of that class: **5** carry a
colon and **none** of the five is a `TERM: explanation` — they are ordinary titles (`light: waves or particles?`,
`gases vs. solids and liquids: a strikingly different response`), and the rest are chapter and rubric names
(`statics`, `real-life applications`). So the rise is not the definitions coming back; it is the copy marking less.

**A finding of the re-cut's own report, and it is fixed here.** `--recut-entry` printed
`Topics carried: none — no record on this entry carries any` **unconditionally**, while the line above it measured the
opposite: this entry's **31** records do carry topics, and the warning fired on the same run. The two lines disagreed
on the entry the run was reporting on. **The count is now measured once and reported twice**, so the two lines cannot
drift — measured: `none of the 31 records the map carries`.

**The map's own topic titles are stale, and the figure is recorded rather than fixed.** **1 208 of 1 213** topic
records in `map.yaml` still compose the chapter into the title (`Front matter — CONTENTS`), because `map.yaml` is
written by `--chunk` and the re-cut takes it as the structure. **The artefacts the reader reads are clean**: **0**
heading-marked lines in `chunks/` carry a composed title, **0** derived file names carry one (`00003_CONCEPT.md`,
`00303_ABSOLUTE.md`). Re-writing the map would mean the re-cut taking over a leg `--chunk` owns, and `--chunk` on this
book returns **1** chapter, so it is not the route for this entry. The number is written here and not left to be
found.

**Verified:** `cargo test --workspace --no-fail-fast` — **1 512 passed, 0 failed**. Clippy clean at both roots.
`--recut-entry` **31** chapters cut, **678** derived files, **365** pages read. `--assemble-entry` **31** in, **31**
out, `book.adoc` **1 240 045** characters.

---

## Closed 2026-12-24 — the five steps, and where each landed

**The task closes on its own steps**, none of them left running:

| step | how it closed |
| --- | --- |
| **1. Name the disagreeing pages** | `--read-pages`, `verify::set_of_named`, `Reason::Named` — the pages come from the report and not from a guess |
| **2. Read them with vision** | two passes over **16** and **17** pages, **0 agreeing** both times; the reader's rule then made the vision the **fallback and not the opener**, and the cause was found without it |
| **3. Sort the difference into causes** | `--title-gap` reads the source through Pdfium and the layout model, and prints one count per kind — **missing / extra / altered** — with **0 unexplained** |
| **4. Prompt the reader** | three questions, three answers: the prefix dropped, the mis-classification detected rather than fixed, the book scoped to this one |
| **5. Repair what the reader picked, and re-measure** | `is_a_definition` on the shape of a line, then the re-cut — **Extra 596 → 232**, **627** fewer marked headings, **628** now standing as `TERM:: explanation` |

**How to verify, in three commands.** `crunch --title-gap <entry>` — the counts, against the source and not against the
second rendering. `crunch --recut-entry <entry>` — the re-cut the figures rest on. `crunch --example route -- --pages 17`
— **12** headings before the rule and **1** after, **11 of 12** terms on that page coming back as `TERM:: explanation`.

**What the close leaves behind, recorded and not fixed.**

- **4** lines over the book are a term closed by a colon with nothing after it, **1** of them followed by prose. Page
  17's *CARTESIAN COORDINATE SYSTEM* is one. One case in **366** pages is not a rule.
- **1 208 of 1 213** topic records in `map.yaml` still compose the chapter into the title, because the re-cut takes the
  map as the structure and `--chunk` — which owns that leg — returns **1** chapter on this book. **0** artefacts the
  reader reads carry a composed title.
- **The reader's two fusions are closed**: `APERTURE DIFFRACTION` and `ACCELERATION CENTER OF GRAVITY` appear in neither
  the report nor the copy.
