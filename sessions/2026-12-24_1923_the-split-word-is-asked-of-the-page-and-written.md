# The Split Word Is Asked of the Page, Then Written Into the Edition

- **When:** 2026-12-24 19:23 (local)
- **Branch / HEAD at close:** `main` at `a63a47559`
- **Goal of the session:** finish the reader's cascade for a word a page cut across a break — score it, ask the page
  only what the score leaves open, and move the finished edition.

## Summary of progress

Done, and the reader's own figure moved: the edition now prints **`much quicker`** where it printed `much quick er`.
The batched pass asks the four pairs a cut left open in **one call**, on a photograph of both pages' edges cut at the
reading calibration, labelled and stacked. The first write damaged the book — `in certain` became `incertain` in **5**
places across **4** chapters — so the write is guarded by the cut's own evidence, and the reader chose that guard.
`00403` is closed and moved to `02_Done/`.

## What was done

- `crates/cli/src/commands/word_split.rs` — `--word-splits`: the batched pass, the reading of its reply, and the
  write-back into the canonical chapters with the manifest refreshed once afterwards.
  *feat: the page's answer for a split word is written into the edition (00403)*.
- `crates/extract/src/engine/tiles.rs` — two crops labelled and stacked vertically; `plates::band` / `plates::Edge` cut
  a page's own edge instead of a phrase search. *feat: the batched pass asks the page which half of a split word is
  which (00403)*.
- `crates/chunk/src/syntax.rs` — `supplied` / `SUPPLIED` / `is_supplied` / `supplied_word`, the `[ai]#word#` mark. No
  leg calls it yet and the leg that will is named in the task file.
  *docs: the reader's eyes leave the pipeline, and a supplied word carries a mark (00403)*.
- `AGENTS.md`, `docs/base_book_rules.md`, `docs/CRUNCHER_REQUIREMENTS.txt`, `docs/GLOSSARY.md` — the eyes ruling, the
  two new run variables, `--word-splits` in the bare-name list, and two glossary rows.
- `tasks/00_Pending/00403_…md` → `tasks/02_Done/00403_the_word_split_across_a_break_is_scored_then_asked_of_the_page.md`
  with its completion note. *docs: the split-word task is closed, with the guard and its measurement (00403)*.

## Decisions

- **Only a word-ending tail is written into the edition** (the reader, asked after the damage). The cut already marks
  which pairs look like one word split: `reel + ing` and `quick + er` are marked and `in + certain` and `to + use` are
  not, so the marked pair is the one the book prints as one word. Offered alternatives: ask twice and write only what
  both runs agree on (a second reading per pair, ~25 s each), and write only rare pairs (a count over every chapter).
  The figure behind the pick is in the task file's *The pass, measured, 2026-12-24*.
- **The reader's eyes are a development instrument and not a stage of the run**, and a supplied word carries
  `[ai]#word#` in their place. Recorded beside all three documents that had put the eyes inside a run.
- **The crop is the page's edge and not a phrase search** — `locate_on` returns the first block a phrase prints in and
  the head half is the last word of a page, which is what made the first run 2 of 4. Recorded in the task file.

## Verification

- `cargo test -p cli` **190 passed, 0 failed** (11 in `word_split`); `-p chunk` **746**; `-p extract` **326**;
  `-p llm` **21**. Clippy clean at both roots with `-D warnings`.
- `crunch --word-splits "Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109"` — **4 pairs asked
  in one pass**, three runs: **2 of 4**, then **3 of 4** with the wrong one written, then **3 of 4** with the guard
  holding and **0 chapters** written.
- The edition: `much quicker temperature readings`, `the rod just below the reeling upward`, and **0** fused
  `incertain` (`grep -roh "\bincertain\b" chunks/*.adoc`).

## Open items / blocked on

- **`[ai]#word#` has no caller** — the leg that supplies a word is not built, so the mark is written and untested in a
  run. Tracked in `tasks/02_Done/00403_…md` → *The reader's further decisions, 2026-12-24*, item 8.
- Still open from earlier rounds: `00378`, `00386` step 2's **58** bare pictures, `00304` steps 1 and 4, `00336`,
  `00373`, `00381`, `00382`, `00360`, `00389`. The reference book's Pass 1 (**678** derived chapters) is not launched.
- **The next unit of work is the reader's, and it came from reading the edition** — the sentence breaks, the stray
  title word and the pictures the leg made worse, filed as `00405` and opened below.
## The other five books, re-cut, 2026-12-24

The reader chose this over the queue's own order. **263 seconds** over the five and every entry verifies. **One open
pair across all five** — `is + a`, read as one word and held apart by the guard, which is right. The reference book's
edition moved from **1 239 383** to **1 239 381** characters, the two spaces the two fusions removed, and both fixes
are in `book.adoc`. The figures and the two-form asymmetry are in
`tasks/00_Pending/00360_an_entry_s_own_chapters_are_cut_again_in_place.md`.

## The picture keeps only the rendition, 2026-12-24

The reader's ruling: *"no more storing of images other than the webp that will be used for the asciidoc, epub and
pdf."* Their understanding was checked and is right — the webp is encoded after the restoration, so the rendition **is**
the recovery. `00404` is filed, done and moved to `02_Done/`.

**`figures/` holds one picture per plate** — **0** masters and **154** renditions — and the reference book's editions
went from **64 658 162 → 5 085 873** bytes and **84 409 022 → 30 786 671**, with **92** pictures still inside the
chapters. **Two readers had a hard-coded `.png`** and both broke; both read the extension from one constant now. The
whole measurement is in `tasks/02_Done/00404_Stage4_the_picture_keeps_only_the_rendition_the_editions_carry.md`.

## The five pages the reader reads, 2026-12-24

The reader chose their own eyes on the published edition. **The five are picked, not random**, and the reason is that
each carries something the pipeline either fixed or could not settle:

| Page | Why this page | Chapter |
| --- | --- | --- |
| 240 | the split word — the edition should read `much quicker` | Temperature |
| 160 | the other split word — `reeling` | Mechanical Advantage and Simple Machines |
| 244 | a recovered picture, one of the four largest | Thermal Expansion |
| 150 | scored **0.75**, under the 0.90 bar | Elasticity |
| 36 | scored **0.75**, under the bar | Conservation Laws |

**16 of 365 pages sit under the bar (4.4%)** and the review queue lists **12** of them; the two taken here are the two
the reader can check against a page without a measurement in front of them.

The three editions are at `data/archive/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/` —
`book.adoc` **1 247 595**, `book.epub` **5 085 873**, `book.pdf` **30 786 671** bytes.
