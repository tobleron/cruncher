# The figure is printed inside the sentence, and the sentence is whole

- **When:** 2026-12-24 04:42 (local), written at 10:44, extended through 13:05, 13:40, 15:20 and again at 16:10
- **Branch / HEAD at close:** `main` at `dc5782889`; this note is committed after it
- **Goal of the session:** land the assembly and the stages behind it, under the reader's goal of *complete as many tasks as you can, unattended*.

## Summary of progress

**The picture leg ran over the other books as well**, on the reader's answer to be prompted: all five in **10 s**. Two
carry pictures — Rumi **1** and Icke **57** — and the three Britannica books carry **none**, so there was nothing to do
and no mark was written. **154** pictures across the whole project.

**The reader read the finished edition and sent two reports**, and both are the book's own printing. Page 51 ends
*"…your body tends to move backward against"* with the picture and its caption under it, and page 52 opens *"the seat.
Likewise…"* — one sentence printed across the page with the picture inside it. Page 57 prints *"…so low as to be neg"*
with the caption **glued onto the same line and no space between**. **138 of the 364 page breaks** carry a sentence cut
this way, over **365** pages, and page 51 is one of them.

**The cause was found by a probe, not argued.** The page seam aims at the page's *last block*, and on page 51 that is
the caption — which ends on the credit's italic mark, refused by `ends_on_a_mark`. So the join ran against the caption
and nowhere, and the next page's opening line arrived as a paragraph of its own.

**Three changes landed.** One question with one home (`prose::is_furniture`, asked by both legs); the join carrying the
prose across the furniture inside a page; and the page seam aiming at the prose rather than at the furniture **or a
display line** — the first attempt left the join aiming at a section title and carrying the next page's prose into it,
which the reader's second report caught. A credit wrapped in the edition's own italic mark is now taken off before the
case is read, which is why the caption had been reading as prose.

**The reader's two rulings, asked and taken.** The model run is approved **without the vision pass** — every pass except
the vision one, over one book, no download, and the text model evicted for the run. And **the first layout classifier
stays**, confirmed with the second's name behind it: `yolo26-doc-layout`, Ultralytics YOLO26 on DocLayNet, **56 MB**,
whose eleven labels include `List-item`. Both are recorded in the standard and in `00396`.

## What was done

- `crates/chunk/src/prose.rs`, `captions.rs`, `chunk.rs` — the join and the seam, `dc5782889`
- `tasks/02_Done/00402_the_figure_is_printed_inside_the_sentence_and_the_sentence_is_whole.md` — the record
- `tasks/02_Done/00396_…`, `docs/base_book_rules.md` — the reader's confirmation of the first classifier

## Decisions taken unattended, and accounted for

**A display line is not the prose the seam aims at**, and the reason is the reader's own 9.3: the caption closes on
`TURN THE CAR AND TO STOP`, which `headings::promote` writes as a section title, so skipping the furniture alone left
the join aiming at a title. Measured: the first attempt glued the title to the next page's prose and was reverted.

**The mark is written after the run**, so an entry whose leg failed carries no claim that it ran, and it is not tracked —
derived, like `book.adoc`.

**`book.adoc` is written by `--assemble-entry`, and not by `--publish-entry`.** Measured: after a re-cut and a publish
the canonical copy still carried the 14:23 edition while `book.epub` and `book.pdf` were current — a stale canonical
copy in front of a verified entry.

## Verification

- `cargo test -p chunk` **722 passed, 0 failed**; clippy clean at both roots, exit **0**. Four `extend_with_drain`
  findings were cleared by `Vec::append`, which leaves the source empty and is the same move.
- **The re-cut: 31 chapters, 675 derived files, 365 pages, 102 s.** 8.2.2 now reads *"…move backward against the seat.
  Likewise…"* with the caption and the picture on their own lines after it.
- **Published: 31 chapters, 96 pictures, `book.epub` 64 658 203 and `book.pdf` 84 412 841**, in **3 s**;
  `--verify-archive` exit **0**.
- **Fragment-openings fell 133 → 109** over **1 656** prose paragraphs. Mark-openings went **9 → 19**, and the ten are
  furniture now standing on its own line — credits and running heads — which is the shape the rule asks for.
- **The words: 202 981 in the canonical chapters against the source's 205 292, 2 311 apart.** No baseline was taken for
  this figure, so it is reported as measured and not as an improvement.
- Telegram notices **301**, **302**, **303** and **304**, the last on try 2 of 3.

## Open items / blocked on

- **One failure, with its output.** Britannica's first 100 pages does not build its printed edition:
  `✗ building the printed edition: typst: unclosed delimiter @line 490`. The ebook and the AsciiDoc both built, and its
  PDF on disk is from **10:19**, so the break is newer than that build. No instrument dumps the generated Typst, so the
  cause is not yet read.
- **The model run is approved and not yet run** — every pass except the vision one, over one book.
- **The other five books carry the pre-fix chapters.** The fix changes the cut, so they need re-cutting and republishing.
- **`00378`** and **`00386`** — the page-side reading, and step 2's **58** bare pictures.
- **`00304`** steps 1 and 4; **`00336`** the run-in test and the `.git` gate **308 MB** against **300 MB**; **`00373`**,
  **`00381`**, **`00382`**, **`00360`**, **`00389`**.
- **The reference book's Pass 1** — **678** derived chapters, priced in hours, not launched. `title_generated` is **0 of 31**.

## Next steps, in order

1. Read the Typst break on Britannica's first 100 pages — the one failure the run reported.
2. The model run over one book, every pass except the vision one.
3. Re-cut and republish the other five books on the fix.
4. `crunch --assemble-entry <entry> && crunch --publish-entry <entry> && crunch --verify-archive <entry>` after each.