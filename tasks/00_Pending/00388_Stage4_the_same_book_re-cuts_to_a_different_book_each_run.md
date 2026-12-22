# The same book re-cuts to a different book each run

**Priority:** 388
**Status:** IN_PROGRESS — 2026-12-22, **both orderings fixed and measured**; the remaining step is the sweep
**Stage:** chunk
**Created:** 2026-12-22
**Owner:** Agent

## Goal

Make a re-cut repeatable: the same book on the same binary must produce the same chapters every run, so a
before-and-after comparison between two rules is a comparison and not a spread.

## Context

Found while working `00387_Stage4_a_sentence_does_not_end_at_a_paragraph_break.md`, which needed a
before/after figure on one book. The figure did not hold.

*Who Really Rules the World*, re-cut and assembled on one binary, over nine runs:

| Run | Blocks | Anchors | Tokens |
|---|---|---|---|
| A, B | 507 | 91 | 19 738 |
| C–H | 522 | 92 | 19 740 |
| I–N | 504 – 518 | 91 – 92 | 19 738 – 19 740 |

The **defect count held at 49 on every run** and the block count moved between **504** and **525**, so the
paragrapher's output moves while the thing being measured does not. One chapter carried all of it:
`00012_Welcome`, which on the runs that moved fuses the page's display lines into the prose and loses a
heading and its anchor — `[[chapter-00012-thebioniccow]]` / `== THE BIONIC COW` comes back as one prose
line, `THE BIONIC COW Jury Rules Against MTBE and Oil Liars …`.

**The cause is two hash tables read in their own order.** `std::collections::HashMap` is seeded per
process, so iteration order differs on every run:

- `crates/chunk/src/columns.rs` took the page's modal edge — the margin the body is set at — with
  `max_by_key` over the counts, and `max_by_key` returns the **first** maximum it meets, so a page with two
  edges on the same count picks a different margin every run. The margin decides the column breaks, and the
  breaks decide the paragraphing.
- `crates/chunk/src/running_head.rs` collected the head-region shapes out of a `HashMap` into a `Vec`, so
  `strip` meets them in a different order each run.

**The tie-break is the page's own and not the table's.** The column margin now takes the **leftmost** edge
among ties (`Reverse` on the x, so the smaller one wins) — the body's opening margin is the one the page sets
its columns against — and the shapes are sorted, which changes no reading because `strip` matches by length.

**The sort alone did not settle it**, and that is measured rather than assumed: with the running heads
sorted and the column margin still random, six re-cuts came back **518, 507, 516, 507, 507, 509** blocks.
With both fixed the same book gives **525** blocks, **92** anchors and **19 740** tokens on every run.

## Steps

1. **Land the two orderings.** `columns.rs` — the modal edge taken with the leftmost tie-break; `running_head.rs`
   — the shapes sorted. *(Done, 2026-12-22.)*
2. **Measure the re-cut on all four books, twice each.** The chapter trees hash identically on every book:
   Rumi `1919154d3918`, Britannica `9f6b66916d4f`, Icke `525` blocks over six runs, physics `3ec3b3a6acb4`.
   *(Done, 2026-12-22.)*
3. **Sweep the rest of the crate for an unordered ordering.** Every other map in `crates/chunk/src/` is a
   `BTreeMap`, or a `HashMap` read by key rather than iterated (`roots.rs`, `display.rs`, `furniture.rs`), but
   the sweep has not been run over `crates/editorial` and `crates/summarize`, which the assemble leg also
   reaches.

## Verification

```bash
DATA_CRUNCHER_PDFIUM=<pdfium> ./target/release/crunch --recut-entry "David_Icke_-_Who_Really_Rules_The_World_6d840a3f283335f6"
shasum archive/David_Icke_-_Who_Really_Rules_The_World_6d840a3f283335f6/chunks/*.adoc
```

Run it twice and the two hashes must be equal. Measured: **669 passed, 0 failed** in `crates/chunk`, clippy
clean at the workspace root.

## Notes

**This is what the reader's gate rests on.** `/goal` asks for the defects resolved *"without regressing any of
the ebooks"*, and a measurement that moves on its own cannot say whether a rule regressed anything — the
spread on this book is **21** blocks and **1** anchor, which is wider than several of the rules in the queue.

**`00387`'s own figures were taken on a count that does not reproduce**, and the file says so beside its
table; the re-taken measure is in that file's *The measure, re-taken* section.