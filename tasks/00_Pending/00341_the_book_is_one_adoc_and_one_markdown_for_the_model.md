# The Book Is One AsciiDoc File and One Markdown File for the Model

**Priority:** 341 (lower = more urgent)
**Back in the queue:** 2026-12-19 — moved out of `01_In_Progress/` on the reader's instruction, because the file carries no stage marker. The status line below is left as it was: the work this file records is not lost, and only the folder changed.

**Status:** IN_PROGRESS — 2026-12-19, **steps 1–4 landed and measured**; both books are written and on the
reader's Desktop. Step 5 is the record below, and one verification claim does **not** hold — measured, with its
figures, rather than restated: the two books are **540 words apart**, in the two renderings' own picture and
reference lines. What is left is the reader's own revision of the two books.
**Stage:** chunk
**Created:** 2026-12-19
**Owner:** Agent

## Goal

Turn *Science of Everyday Things — Volume 2 — Real-Life Physics* into **two whole books** instead of
per-chapter files: one aggregated **AsciiDoc** file the reader reads, and one aggregated **markdown** file
the model reads, both in the document's own order.

## Context

The reader, 2026-12-19: *"I want to revise the generated asciidoc files aggregated into one adoc file for
the Science of Everyday.. ebook, and also an aggregated since markdown file for the llm."*

**The entry, measured 2026-12-19** (`archive/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/`,
uncompressed — no `payload.lzma`, no `manifest.json`):

| What | Figure | How measured |
| --- | --- | --- |
| Chapter files, canonical edition | **31** `.adoc` | `ls chunks/*.adoc \| wc -l` |
| Chapter files, derived edition | **1 236** `.md` | `ls llm/*.md \| wc -l` |
| Map entries | **31** | `grep -c "^  title: " map.yaml` |
| Pages | **365** | `total_pages` / `total_pdf_pages` in `map.yaml` |
| Characters, canonical | **1 212 067** | `wc -m chunks/*.adoc` |
| Characters, derived | **1 209 019** | `wc -m llm/*.md` |

The 31 chapter files run `00000_Front matter.adoc` … `00030_Light.adoc` and their sorted order **is** the
map's order, which is what `commands/summarise.rs` already pairs positionally. The 1 236 derived files are
per *section* (`NNNNN_<Chapter> _ <Section>.md`), one per section inside a chapter — so the aggregated
markdown is **not** a concatenation of those files in name order: that would break a chapter into 1 236
top-level pieces. It is the same 31 chapters rendered in the derived form, which is the second rendering
`00336_the_canonical_edition_is_asciidoc_and_the_markdown_is_derived.md` established and measured
identical to the last character over the carried pairs.

**Two tasks already hold part of this.** `00293_the_book_is_assembled.md` owns the assembly module
(`crates/summarize/src/assemble.rs`, landed with **6** passing tests) and its remaining work is exactly the
entry-reading glue and its command. `00336` owns the two renderings. This file is the reader's own request
against one book, and it is the one that says what the two artefacts are.

**A measured correction to `00293`'s record.** That file states *"357 of 357 entries carry
`title_generated: true`"*. This entry does not: **0** occurrences of `title_generated` in `map.yaml`
(`grep -c`, 2026-12-19) and **31** entries, not 357. `crates/chunk/src/map.rs` emits the key **only when it
is true**, so this book's chapter titles are the document's own and every chapter takes the author tier of
the heading ladder. 357 is the paragraph-level count, not the entry count.

## Steps

1. **Generalise the ladder over the two heading marks** in `crates/summarize/src/assemble.rs` — `=` for the
   canonical edition and `#` for the derived one, the page-range comment in each form's own comment syntax
   (`//` and `<!-- -->`). The reason it does not import `crates/chunk`'s `syntax::Form` is a dependency
   edge and gets written down: `crates/summarize` does not depend on `crates/chunk`, and adding the edge for
   one enum would invert a layer that runs chunking before summarising.
2. **Read an entry into chapters** — resolve through `archive::resolve` (which returns the members of a
   compressed entry too, already in sorted order), take the title and its provenance from `map.yaml`
   positionally, the physical pages from `start_pdf_page` / `end_pdf_page`, and the chapter text from the
   entry's own chunk files.
3. **Expose it as a command** — `--assemble-entry NAME`, writing `book.adoc` and `book.md` at the entry root,
   and add both names to `archive::REBUILDABLE_ARCHIVE_FILES` so an entry without them still verifies.
4. **Run it on this book** and measure both artefacts.
5. **Record the outcome** in this file and in `00293`, and close whichever the verification lands on.

## Verification

- **One book produces an edition whose chapters match `map.yaml` in order and in count** (`00293`'s own
  test): 31 chapters in, 31 headings in the edition, first chapter *Front matter*, last *Light*.
- **The two renderings carry the same words.** Strip the heading marks from each file and the two must be
  equal — the same claim `00336` measured over the carried pairs, now over the two aggregated books.
- **Both files exist at the entry root** and `crunch --verify-archive` on the entry still passes.

## Notes

- The edition is **derived**, so it is not shipped in git (the same standing as `search_index.json`) and it
  lands outside the integrity core.
- Figures travel as their chapters cite them — `figures/…` is relative to the entry root, so a file written
  at the root keeps every path valid with no rewriting.
- A **compressed** entry needs more than a write to the entry root: its members live inside
  `payload.lzma`, so a file beside it is not part of the entry. This book is uncompressed, so the write is
  the whole job here; the compressed case is left named rather than solved.
- The other half of the reader's message — the **context window** — is landed and is not part of this task:
  the resident model's compaction pin was **131 072** against a model the endpoint reports at **262 144**, in
  `~/.claude/settings.json`, and both writers that seed it (`sync_claude_models.py`, `sync-models.py`) used
  `setdefault`, which never corrects a value already present. Both now refresh a too-small pin and keep a
  larger one. Recorded in `sessions/2026-12-19_1423_the-queue-triaged-and-the-context-window-fixed.md`.
## Landed — both books, measured (2026-12-19)

**Steps 1–4 are done.** `--assemble-entry NAME` writes `book.adoc` and `book.md` at the entry root, and both
names are in `archive::REBUILDABLE_ARCHIVE_FILES` (**17 → 19**), so an entry written before the route ran still
verifies — measured, `--verify-archive` on this entry passes with both books present.

| | figure | how measured |
| --- | --- | --- |
| Chapters in the map | **31** | `map.yaml` records |
| Canonical chapters read | **31** | `chunks/*.adoc`, one per record |
| Derived chapters grouped | **31** | runs of consecutive files under one chapter |
| Derived files folded in | **1 236** | `llm/*.md` |
| `book.adoc` | **1 214 891** characters | the run's own count |
| `book.md` | **1 237 006** characters | the run's own count |
| Source markers, canonical | **31** | `// 00013_Statics and Equilibrium.adoc`, before each chapter |
| Chunk markers, derived | **1 236** | `<!-- chunk 00374 -->`, before each chunk |
| Page-range comments | **31** and **31** | each in its own edition's comment syntax |

**The two books are 540 words apart, and the claim that they are equal does not hold.** Measured over the two
assembled artefacts with the heading marks and the comments taken out: **203 494** words canonical against
**202 954** derived, over **271** differing blocks (**91** replaced, **131** inserted, **49** deleted). The
difference is the **two renderings' own lines**, not the aggregation: pictures **92** against **91** (`image::…`
against `Picture (…) — …` plus `Description: [pending]`), cross-references **24** on the canonical side and none
on the derived, footnotes **41** and **41** in two shapes. **The same 540 words were measured before the
aggregation**, over the two directories pasted together — so the assembly carries what the entry carries and the
gap is the entry's.

**Which chapters differ, and where.** **4 of 31** chapters are word-identical once the marks and the forms' own
lines are taken out; **27** differ, by **2 085** words in total, the largest *Statics and Equilibrium* at
**+550**. The text is missing from the **derived** copy and nowhere else: *CALCULATING CENTER OF GRAVITY* and the
paragraph under it are in `chunks/00013_Statics and Equilibrium.adoc` and in **0** files of `llm/`. That is the
derived copy losing text at the subdivision (`00339` step 2), not this route dropping it, and it is a figure for
that leg rather than for the assembly.

**One heading in the canonical book is an equation, not a heading.** `book.adoc` carries **34** level-2 headings
against **31** chapters: **3** in-body level-1 lines shift up to the chapter's own level, **2** of them the front
matter's printed heads and **1** an equation — `= (100 lb/1.36) = 73.53 lb. …`, which the `=` mark reads as a
heading because a line opening with `=` is one. The derived copy carries **33** against **31**, the same **2** and
no equation, because `#` is not an equation's first character.

**Verification, measured.** `cargo test --workspace --no-fail-fast` — **1 112 passed, 0 failed, 51 ignored** over
**40** suites; clippy clean at **both** roots (`-D warnings`); `cargo build --release`; `--assemble-entry` and
`--verify-archive` both exit **0**. Nine new tests in `crates/cli` (the grouping, the two markers, a chapter's
sections staying inside it, a longer copy losing nothing) and four in `crates/summarize` (the canonical marks, the
marker not keeping a chapter's title, the cross-rendering claim, the generated tier in both renderings).

**What the markers look like in the book, measured.** **1 232** of the **1 236** derived markers sit above the
section's own heading, and **4** sit above nothing — chunks `00001`, `00459`, `00530` and `01096`, the four chapter
openers whose only line is the chapter's title, which the assembly heading already writes. They are kept rather
than suppressed, so a remark naming one of them lands on a file that exists and says why it is empty.

**Both books are on the reader's Desktop** — `~/Desktop/book.adoc` (**1 223 050** bytes) and `~/Desktop/book.md`
(**1 245 283** bytes) — for the revision the request was for. The entry keeps its own copies at the entry root,
which is where the `figures/…` paths the chapters cite stay valid.
