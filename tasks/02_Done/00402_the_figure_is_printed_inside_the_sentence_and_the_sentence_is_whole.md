# 00402 — The Figure Is Printed Inside the Sentence, and the Sentence Is Whole

**Priority:** 00402
**Status:** DONE — 2026-12-24, filed from the reader's own read of the finished edition, taken up and closed the same day.
**Stage:** 9 — editorial (`crates/chunk`, carried by `crates/cli`), the same carrier `00401`, `00378` and `00400` file it at.
**Created:** 2026-12-24
**Owner:** Agent

## Goal

A picture printed **inside** a sentence does not break it. The words on either side of the figure are one paragraph,
the figure stands on its own line, and no paragraph opens with the tail of a sentence.

## Context

The reader read the published edition and sent two reports the same day:

> *"the seat. in 8.2.2 starts a paragraph in adoc"*

> *"SUFFICIENT FRICTION FOR THE DRIVER TO BE ABLE TO / Friction, in fact, always / 9.3 weird beginning"*

Both are the book's own printing, read off the source rather than argued. `crates/extract/examples/text_dump.rs`
writes what the Pdfium library returns, page by page — **365** pages, **1 236 402** bytes — and the two pages say:

- **Page 51** ends *"When you are riding in a car and the car accelerates, your body tends to move backward against"*
  with the picture and its caption under it, and **page 52** opens *"the seat. Likewise, if the car stops suddenly…"*.
  One sentence is printed across the page with the picture inside it.
- **Page 57** prints *"…one in which coefficients are so low as to be neg"* with the caption **glued onto the same
  line and no space between** — `negTHE RAISED TREAD ON AN AUTOMOBILE'S TIRES…` — and the sentence's tail on the next
  page.

**The measure of the class, over the whole book: 138 of the 364 page breaks** carry the page's last prose line with no
full stop while the next page opens lower-case, captions and running heads taken out. Page 51 is one of them.

## The cause, and the probe that found it

`crates/chunk/src/chunk.rs` runs the page seam per page, and the join aims at `last_prose` — the page's **last block**,
whatever it is. A probe over pages 49–54 read it directly:

```
PROBE page 52 continuation=true last_prose=Some(18)
             head="Team/Corbis. Reproduced by permission.)_"  first="the seat. Likewise, if the car stops sud"
```

**The last block of page 51 is the caption**, and a caption ends on the credit's italic mark, which
`seam::ends_on_a_mark` refuses — `_` is neither alphanumeric nor a comma, semicolon or colon. So the join ran against
the caption and nowhere, and page 52's opening line arrived as a paragraph of its own.

The same question inside a page was asked by `prose::join_across_breaks`, which compared each paragraph against the one
above it, so a caption stood between the two halves and stopped the join there too.

## Steps

1. **One question, one home.** `prose::is_furniture` — the picture's own mark, or the caption written over it — asked
   by both legs that meet a picture, instead of two copies of the test drifting apart.
2. **`join_across_breaks` carries the prose across the furniture.** The furniture is held and stands on its own line;
   the prose above it stays the sentence's head and the prose below it is carried into it. A block carrying the page's
   own mark is still a boundary, so `00387`'s guarantee is unchanged.
3. **The page seam aims at the prose and not at the furniture.** `last_prose` skips the figure's blocks, and skips a
   **display line** as well — measured: 9.3's caption closes on `TURN THE CAR AND TO STOP`, which `headings::promote`
   writes as a section title, so skipping the furniture alone left the join aiming at a title and carrying the next
   page's prose into it. The first attempt did exactly that and was caught by the reader's second report.
4. **A credit wrapped in the edition's own italic mark is taken off before the case is read.** `captions::strip_emphasis`
   — the line ends on `_`, not on `)`, so `without_credit` found no parenthetical to balance and the credit's lower
   case stayed in the line and defeated the case test, which is why the caption read as prose.

## Verification

- **`cargo test -p chunk`: 722 passed, 0 failed.** Two tests carry the reader's own pair:
  `a_figure_does_not_break_the_sentence_printed_across_it` and `a_heading_between_two_halves_still_stops_the_carry`.
- **Clippy clean at both roots, exit 0.** Four `extend_with_drain` findings were cleared by `Vec::append`, which leaves
  the source empty and so is the same move.
- **The re-cut: 31 chapters, 675 derived files, 365 pages read, 102 s.** The reader's 8.2.2 reads
  *"…your body tends to move backward against the seat. Likewise, if the car stops suddenly…"* and the caption and the
  picture stand on their own lines after it.
- **The published edition: 31 chapters, 96 pictures, `book.epub` 64 658 203 and `book.pdf` 84 412 841 bytes, in 3 s**,
  and `--verify-archive` exit **0**.
- **Fragment-openings fell: 133 → 109** over **1 656** prose paragraphs, measured the same way before and after. The
  paragraphs opening with a mark went **9 → 19**, and the ten are furniture now standing on its own line — credits
  (`_…Reproduced by permission.)_`) and running heads — which is the shape the rule asks for, not a residue.
- **The words: 202 981 in the canonical chapters against the source's 205 292, 2 311 apart**, over **14 835** and
  **14 318** unique words sharing **13 860**. No baseline was taken for this figure, so it is reported as measured and
  not as an improvement.

## Notes

- **The residue is the source's own glue.** Page 57's `negTHE` is what the text layer returns, and the edition carries
  it as the page prints it; the sentence's tail on page 59 opens `petual motion`, the second half of a word the page
  cut at its column edge. `seam::split_word` is the leg for that and its gate is the page's own indent.
- **`book.adoc` is written by `--assemble-entry`, and not by `--publish-entry`.** Measured: after a re-cut and a
  publish, `book.adoc` still carried the 14:23 edition while `book.epub` and `book.pdf` were current — so the canonical
  copy was stale in front of a verified entry, and the assemble step is what regenerates it.
- **The reader's eyes found this**, which is the standing rule's whole reason: the model's own read-back returned
  **0 agreeing** pages out of **19**, and the pipeline's own scans reported neither place.