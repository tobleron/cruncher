# The chunk carries a title, and not a page range

**Priority:** 00311
**Status:** DONE — 2026-12-19. All eight steps landed and the verification was measured over the run: **584 tests
passed, 0 failed**, clippy clean at both roots, `crunch --chunk` over **365** pages producing **361** entries and
**361** generated titles, and the entry's chunks counted rather than sampled — `*Source:*` **0**, `*Printed pages*`
**0**, `untitled` names **0**, names off the naming pattern **0**, body blocks carrying a newline **0** of **8 193**.
**Created:** 2026-12-15
**Owner:** Agent

**Completed by, 2026-12-19 — the rule stands and is extended.** A group the scan could not name still carries no page
range as its title, and the reader's policy is that **the model generates names for the chapters and for the subtitles
where none exist**, with the name marked as an addition (`00348`). Subtitles had no leg under this task, and the stage
is open because the other model passes are undecided.

## Goal

Six remarks the reader made on the chunks of the complete book (*Science of Everyday Things*, **361**
archived chunks): the page range stops being the title, the provenance moves to metadata, image references
carry minimal syntax, the front matter is named for what it is, and every chunk name carries a title beside
its five-digit prefix.

## Context

Measured over `archive/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/chunks`
with `python3 -I`, before the work:

| Fact | Measured |
| --- | --- |
| Chunks named by a page range | **361 of 361** |
| `title_generated: true` in `map.yaml` | **every entry** |
| Body blocks ending without a terminal mark | **5 975 of 8 161** |
| Body blocks containing a newline | **0** |
| `*Source:*` lines / `*Printed pages …*` lines | **361 / 336** |
| Figure citations / provenance lines | **147 / 147**, over 143 chunks |
| Call sites of `front_matter::label` | **0** |

The book prints **no outline**, so every chunk came from the fallback leg and `structure::flush` had
nothing but the page range to name a group with.

The reader's remarks, verbatim:

1. *"Page ranges should not be a title, because when an LLM processes the chunk it gives more importance
   for the title than the content. The page ranges should be written as meta data in markdown."*
2. *"The formatting of the text is not optimal, there are many sentences that are cut off with new line.
   Is this because the next step is the editorial pass which will handle these problems?"*
3. *"The image references should be handled carefully with minimal syntax."*
4. *"The source, volume should be in the top footer … I believe they should be included as metadata as well
   but I would like your opinion in that."*
5. *"The chunk file names should be representative of what they include of content, especially the front
   matter chunks, like cover, preface, toc, etc."*
6. *"Every chunk file name should have a title aside from the 5 digit prefix."*

And on the proposals: *"Provide me your recommendations after every question in ultra concise remark."*
then *"Perform implementations and show me the new chunks after running and also delete the old chunks."*

## Steps

1. **Pre-task commit** — the baseline the task starts from.
2. **Remark 1** — `structure::flush` carries `title: ""` instead of `Pages {start}-{end}`; `for_paged`
   writes the `# ` heading only when a title exists. `page_range` stays on the entry, so the range is a
   fact in `map.yaml` and not a heading in the file.
3. **Remark 4** — `*Source: …*` and `*Printed pages …*` leave the chunk. Measured first: nothing in Rust
   parsed them (`crates/summarize/src/polished.rs` reads `PDF physical pp.`, and
   `crates/editorial/src/run.rs:38`'s `Chapter.pages` is supplied by its caller), so the only reader was
   `shape.rs`'s own gate. `NoSourceLine` and `PageRangeMismatch` are removed with it — there is no second
   copy left to disagree with the first — and `STRUCTURAL` is `NoHeading` + `EmptyBody`.
4. **Remark 3** — `figures::cite` writes **one** line, `![caption](figures/pNNNNN-NN.png)`. The page and the
   object survive in the path, which is the archived artefact's own name; the size and the resolution are
   what is given up, and that is recorded rather than hidden.
5. **Remark 5** — `front_matter::name_for` is wired into `structure_for`, on the **positive** marks only, so
   a cover, an imprint, a copyright page and a contents page are named and every other page keeps the name it
   has. Naming on `Kind::FrontMatter` would rename the whole book, which is why it yields no name.
6. **Remark 6** — one assertion over all **365** pages in
   `crates/chunk/tests/route_over_a_real_book.rs`: every name is `<5-digit index>_<title>`, both legs go
   through `paged_name`, and `safe_filename_component` answers `untitled` on an empty title.
7. **Remark 2** — measured, not changed: **0** body blocks carry a newline, so the paragraphs are joined and
   the editorial pass is not where the open endings come from. They are the page seams and the front matter.
8. **The run** — `crunch --chunk` over the whole book with `DATA_CRUNCHER_GENERATE_TITLES=1`, into a fresh
   directory, and the archive entry's old chunks replaced.

## Verification

Measured, not assumed — every figure below is from the run and from the entry it wrote.

- **`cargo test --workspace`: 584 passed, 0 failed**; `cargo clippy --locked --workspace --all-targets
  -- -D warnings` clean on **both** roots; `cargo test` in `ui/` **26 passed**; the Python suite **282
  passed, 0 failed** with `DATA_CRUNCHER_PDFIUM` bound (the 8 e2e failures before it were the unbound
  library, not the change).
- **All six** `#[ignore]` real-book tests pass over the real pages, the naming assertion over all **365**
  pages included.
- **The run**: `crunch --chunk` over 365 pages, **361** entries, **361** generated titles, **147** plates,
  **29 min 09 s** on the local endpoint.
- **Counted over the archive entry's 361 chunks**: `# ` headings **361**, `*Source:*` **0**,
  `*Printed pages*` **0**, figure citations **147** against **0** provenance lines, `untitled` names **0**,
  names off `<5 digits>_<title>.md` **0**, and body blocks carrying a newline **0** of 8 193.
- `crunch --verify-archive` on the entry: **✓ integrity verified**, the original checksum matching and the
  source, map and chunk SHA-256s matching `integrity.json`.
- The **361** old chunk files removed from `archive/…/chunks/` and replaced.

### The contents page, and what the run exposed

The first run left p4 — the contents — **unnamed**, and the reason is a second leader shape: the page prints
`Frame of Reference………… 3` contiguous and `Conservation Laws . . . . . . 27` spaced on the same page, so a
contiguous-only counter read it at **24**, under the bar of **40**. Counting spaced leaders reads it at
**42**, and the next-highest page in the whole book is **2** with a median of **0**. The second run names it
`00002_Table Of Contents.md`.

**The two runs differ in two names and nothing else.** Diffing all 361 chunks: `00002` (the correction, its
body byte-identical) and `00107`, where the model returned `Aerodynamics of Wheeled Transport on Earth's
Surface` in one run and `…on Earth's surface` in the other. So **temp 0 on this endpoint is not
byte-reproducible for a generated title** — a measured fact, recorded here rather than smoothed over.

### What the run did not fix

`00360_VOLUME 2_ REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS.md` is the last page named after its own
**footer**, and `00004` likewise. Those pages carry furniture rather than prose, so the model was asked to
name a page that prints no content and answered with the only words on it. That is a leg `00307` (a fast
scan stating what a book is about) and the furniture walk's own question, not a defect of this task.

## Notes

- **The reader's decision on remark 4 was asked for and given.** The recommendation was to move both lines
  into the entry metadata; the counterweight measured afterwards was that no Rust code parsed them, so the
  move costs nothing downstream.
- **Remark 1 makes `DATA_CRUNCHER_GENERATE_TITLES` load-bearing** on a book with no outline: without it every
  chunk is unnamed and `shape::stopped` reports `no_heading` on each. `shape.rs`'s gate is now the check that
  says a name is owed rather than one that reports a missing line.
- **`front_matter::label` stays unwired by design.** `name_for` is the wired half; `label` is the per-page
  ordering the publisher (`00293`, `00303`, `00305`) reads, and its `first_content` argument is the
  structure pass's fact, which a book with no outline does not supply.

## Closing — 2026-12-19

**Moved to `02_Done/`** with every step landed. The two things the file names as *not this task's* travel with it
and are owned elsewhere: the pages named after their own footer belong to `00307` (a fast scan stating what a book
is about) and to the furniture walk, and `front_matter::label` belongs to the publisher leg. **One measured fact is
carried forward rather than closed:** temp 0 on this endpoint is **not byte-reproducible for a generated title** —
two runs over the same book differ in **two** of **361** names — so any figure quoted from a generated name is a
figure of a run, not of the book.