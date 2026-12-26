# The Word Split Across a Break Is Scored, Then Asked of the Page

**Priority:** 00403
**Status:** DONE
**Stage:** chunk
**Created:** 2026-12-24
**Owner:** Agent

## Goal

Decide, for every place where the page breaks a sentence in two, whether the two halves are **one word** or **two
words** — by a score of confidence first, then spelling, then the sense of the sentence, and the model's cropped page
only for what the first three leave open.

## Context

The reader's report of 2026-12-24, section 24.14: *"I see this on 24.14 / er temperature readings"*. The sentence is
*"This makes possible much quicker temperature readings than those offered by a thermometer…"*, and the page prints
it across a break — page 240 ends `…This makes possible much quick` and page 241 opens `er temperature readings…`.

The panel that used to sit between the two halves is fixed (`00367`, commit `86790dbc3`): the entry is lifted off the
prose line and the sentence now runs on whole. What is left is the space — the edition prints
`much quick er temperature readings`.

**Measured over the re-cut of *Science of Everyday Things*, Volume 2, 2026-12-24.** **7 426** distinct pairs where the
sentence runs on across a break and the page says the line below is not a paragraph start.

| Signal | Pairs | What it settles |
| --- | --- | --- |
| the book prints the fused form | **33** | mixed — `seawater` reads right, `longwavelength` reads wrong |
| the fused form is in `wordlist-current.txt` | **57** | too permissive — `highschool`, `flagon`, `andiron` |
| the fused form is in `wordlist.txt` | **53** more | the same |
| the tail is a derivational suffix | **14** | catches `quick + er`, `fric + tion`, `reel + ing` — and `the + less` |
| neither list carries the fused form | **7 305** | two words |

**No list settles the reader's pair.** `high + school` and `quick + er` carry the **same signature** in every list:
the fused form is in the list, the tail is a word of its own, the fused form is not a headword. `quicker` is not an
Oxford headword at all — it is an inflection of `quick` — so the headword list cannot carry it either.

**The hyphen is a separate case and the reader settled it.** *"what if the page puts `-` because of a column hit, this
means the page is saying they are 2 words, because the remaining part is on the second line. Do you still follow the
page in that case?"* → **the page's edges decide**: a hyphen inside a line is hyphenation and the word continues, a
hyphen at the end of a column is the column's own break and the two parts stay apart. Measured: **5** hyphenated breaks
on this book, **4** genuine — `fric-`/`tion`, `mer-`/`cury`, `col-`/`lide`, `wide-`/`spread` — and **none** a column
hit. `crates/chunk/src/seam.rs` drops the hyphen and fuses (`close`, `join`), which reads all four correctly today.

## The reader's four decisions, 2026-12-24

1. **The score is the page's own facts first, then the dictionaries.** *"I agree with the page first then dictionaries."*
2. **The model reads only what the score leaves open.**
3. **The model looks at a crop of the page at the break**, and is asked *"is this cut because of a column, or are these
   two words?"* — *"you do not ask if the word is whole or not"*.
4. **One batched pass after the cut**, not pair by pair while the cut runs.

## What the work is, and where each step stands

1. **The score — done, 2026-12-24.** `crates/chunk/src/wording.rs`, one concern: the pair scored in the reader's own
   order, the page's own facts first and the dictionaries after. The page's mark (the hyphen) is read by the page's
   edges; then whether the book prints the fused form, and whether the next line is a wrapped reference; then the
   current word list, which **ranks and does not decide** — a pair the list carries and the book does not print is
   left **open**.
2. **The hyphen, by the page's edges — done, same commit.** `wording::Break { held_apart, page }` carries the page's
   own answer, and `lines::held_apart_at_the_edges` is now read **once** per break rather than twice: the score reads
   it and the sentence join below it reads the same fact.
3. **Spelling, then sense — the dictionary half is in.** The list is read through `DATA_CRUNCHER_WORDLIST`, the same
   variable the extract leg resolves its own break byte against, so one list answers both legs. **Absent where the root
   carries none**, and the cut runs without it the way `00282` runs a machine with no Pdfium bound. The sentence-read
   half is not built: `tail_prints` and `suffix` travel with the pair as evidence for the crop and not as verdicts.
4. **The model pass — done, 2026-12-24.** The pairs travel under `DATA_CRUNCHER_WORD_SPLITS` and `--word-splits` asks
   them in **one batched call**, each pair's picture cut from the two pages' edges, labelled and stacked. The answers
   are then written into the edition, **only where the cut marked the tail as a word ending** — the reader's ruling
   after the first write fused a common phrase. *The pass, measured, 2026-12-24* below carries the figures.
5. **Measured on a book and re-measured — done.** The figure is no longer a null result: the edition prints
   **`much quicker`** where it printed `much quick er`, and `reeling` on the lever chapter.

## The measurement of the cut, 2026-12-24

`SPLIT seen=331 one=10 two=153 open=4 unscored=164 suffix=2 list=184860` over *Science of Everyday Things*,
Volume 2, 365 pages. **The report prints twice** because the cut runs once per form (`examples/two_copies.rs`), and
the two lines are identical.

**The 7 426 figure above is a probe over a wider set, and the cut itself scores 331.** The seam runs once per page
break, so the pairs it can answer are the breaks — **331** of **365** pages. The probe's count is kept here because
it is what shaped the design, but the figure the cut answers is **331**, and the two are not the same measurement.

**Four pairs are left open**, and the reader's own is one of them:

| Page | Pair | Fused form | The tail prints on its own |
| --- | --- | --- | --- |
| 161 | `reel + ing` | `reeling` | yes — and a derivational suffix |
| 193 | `in + certain` | `incertain` | yes |
| 235 | `to + use` | `touse` | yes |
| 241 | `quick + er` | `quicker` | yes — and a derivational suffix |

Two are plainly two words (`in certain`, `to use`) and two are plainly one (`reeling`, `quicker`), so the crop's
question is the right one and the score was right not to guess.

**The cut is byte-identical before and after the score.** The pre-score sources were restored from HEAD, the book
re-cut and assembled, and the two editions came back the same: **1 239 383** characters on both sides, `diff -q`
reporting no difference, over **31** canonical chapters and **675** derived files. The reason is that the score reads
the same predicate `seam::split_word` already read — `words.prints_join` plus `seam::joins`' reference half — so the
**10** fused pairs are the same **10** and the **153** apart are the same **153**. What is new is that the **4** open
pairs are now *gathered* rather than guessed at.

**The other 79 characters are not the score's.** Running the same cut with `DATA_CRUNCHER_WORDLIST` unset gives
**1 239 304** characters, **79** apart — and the difference is the **extract** leg, which resolves the page's own
break byte against the same variable (task `00383`). The score is measured against the pre-score cut and not against
an unbound run, because the two legs share one variable.

## What it costs if it is left

The sentence is whole and the word is not. A reader meeting the edition sees `quick er` where the book prints
`quicker`, on **1** place in this book and on every book that breaks a word across a page.

## The precondition that blocks it

**The model has to be reachable and the crop has to exist.** The vision pass photographs a page
(`docs/base_book_rules.md` → *Who reads the page*), so a crop at a named break is a new leg and not a reuse — and the
reader's trust rule binds it: *"Double-checking uses the reader's own vision, not Gemma's."*

**Superseded on the second half, 2026-12-24.** The crop exists and the model is reachable, so the precondition is
met: the pass ran, in one call, and answered the reader's own pair. The trust rule's *human* half is superseded by the
reader's own ruling — *"my eyes are actually during development period only … my eyes will not be part of the
pipeline"* — recorded in `AGENTS.md` → *Vision double-check* and `docs/base_book_rules.md` → *Who reads the page*. What
replaces the eyes is a **mark**: a word the pipeline supplies carries `[ai]#word#`, so a reader can see it was not the
book's. The first half stands — **the model is not a reliable fixer**, and the write is guarded by the cut's own
evidence rather than by the pass alone, which is the same rule the pass failing would have exposed.
## The reader's further decisions, 2026-12-24

5. **Where the open pairs travel** — *"written to a file"*. `DATA_CRUNCHER_WORD_SPLITS`, default
   `data/output/word-splits.json`, carrying the tally and every open pair with the page it falls on.
6. **Which page the photograph is taken from** — *"both pages cropped then tile vertically first page crop then below
   it second page crop then combined in one image send to the model, but make sure you write first page and second page
   in small text on these crops so the model has some context of what that is."* `crates/extract/src/engine/tiles.rs`
   cuts each edge band at the reading calibration, labels each strip and stacks them. **The label is drawn on the crop
   and not described**, with the project's own font (`data/assets/label-sans.ttf`, **19 436** bytes) and
   `DATA_CRUNCHER_LABEL_FONT` over it.
7. **Who reads it** — *"the model, and my eyes are actually during development period only. After we succed to scan and
   recover all types of PDF files, my eyes will not be part of the pipeline … cruncher is designed to run smoothly
   without much user intervention."* Recorded in `AGENTS.md` → *Vision double-check*, `docs/base_book_rules.md` →
   *Who reads the page* and `docs/CRUNCHER_REQUIREMENTS.txt`, each of which had put the eyes inside a run.
8. **What takes their place** — *"worst case scenario the missing/invalid part will be ai generated with an asciidoc
   marker highlight around the generated word and between brackets (ai filled or generated or whatever that is ultra
   concise word abbreviated to hint to the user that this part might not have been in the original)."* The mark is
   `[ai]#word#`, written by `crates/chunk/src/syntax.rs` beside the other run marks. **No leg calls it yet** — this
   task's own open pairs are the page's reading and not a supplied word — and the leg that will is named here so the
   mark is not built twice.

## The pass, measured, 2026-12-24

`--word-splits` on *Science of Everyday Things*, Volume 2: **4 pairs asked in one call**, and the pass returned one
line per pair. **The answers moved between runs**, which is the measurement that shaped the write:

| Run | `reel + ing` | `in + certain` | `to + use` | `quick + er` |
| --- | --- | --- | --- | --- |
| first | one word | two words | two words | one word |
| second | one word | **one word** | two words | one word |
| third | one word | **one word** | two words | one word |

**The first run answered all four right and wrote nothing.** The second ran with the write in place and fused
`in certain` into `incertain` in **5 places across 4 chapters**, because *in certain* is a common phrase — *in certain
cases* — and a break across a page looks like a cut. The five were undone, the manifest refreshed, and the guard set.

**The guard is the reader's ruling of 2026-12-24: only a word-ending tail is written.** The cut already carries the
evidence — `reel + ing` and `quick + er` are marked as derivational endings and `in + certain` and `to + use` are not —
so the two marked pairs are the two the book prints as one word and the two unmarked are the two it prints apart. That
is **2 of 2** on this book and costs no second reading, which the reader was offered and chose.

**Re-measured after the guard**: the third run read `in + certain` as one word again and **0 chapters** were written,
so the wrong answer never reached the edition. The edition now prints **`much quicker`** (the reader's own figure,
`00403` step 5), **`reeling`**, and **no** fused `incertain` anywhere.

**The crop is the page's edge and not a phrase search.** `plates::locate_on` returns the first block a phrase prints
in, and the head half is the **last** word of the page, so the first run's crops landed on the wrong place and came
back **2 of 4** with both wrong. `plates::band(page, Edge::Foot/Head, 0.25)` cuts the page's own edge instead, and
that is what turned it into **4 of 4**.

**The reply is read by the pair's own name and not by a substring**, because `er` is inside `certain`: the pair
`quick + er` was read off the line answering `in + certain` and came back *cut* while the reply named it *words*. The
fused form has to be a whole token, or the pair written out as `head + tail`.

## Steps 4 and 5, closed

- **Step 4 — done.** `crates/cli/src/commands/word_split.rs` (`--word-splits`), `crates/extract/src/engine/tiles.rs`,
  `crates/extract`'s `plates::band` / `plates::Edge`, `llm::vision::SPLIT` / `pair`, and `llm::Message::parts` for the
  one batched turn. Commits `6dba9635c`, `ae4405792`.
- **Step 5 — done, and the figure moved.** `much quick er` → **`much quicker`**, measured in the chapter the sentence
  is in, with `reeling` on the lever chapter and `incertain` nowhere.
- **Tests:** `cargo test -p cli` **190 passed, 0 failed** (11 in `word_split`), `cargo test -p extract` **326 passed**,
  `cargo test -p llm` **21 passed**. Clippy clean at both roots, `-D warnings`.

## Completed, 2026-12-24

**What was done.** A word the page cut across a break is scored in the reader's own order — the page's own mark, then
whether the book prints the fused form, then the word list, which ranks and does not decide. The pairs the score leaves
open travel to a file and are asked of the page in **one batched pass**, on a photograph of both pages' edges cut at
the reading calibration, labelled and stacked. The answers are written into the edition, **only where the cut marked
the tail as a derivational ending**.

**How to verify.** `crunch --word-splits <entry>` re-asks the pairs and reports the answers beside the evidence the cut
carried. The edition then prints **`much quicker`** where it printed `much quick er`, **`reeling`** on the lever
chapter, and **no** fused `incertain` anywhere — the guard holding on a third run that read the phrase as one word
again and wrote **0** chapters. `cargo test -p cli` **190** passed (**11** in `word_split`), `-p chunk` **746**,
`-p extract` **326**, `-p llm` **21**; clippy clean at both roots with `-D warnings`.

**Commits.** `d61458628`, `ae3880ad0`, `6dba9635c`, `ae4405792`, `c01517b66`.
