# The Page Prints a Line in an Edge It Repeats

- **When:** 2026-12-26 17:00 (local)
- **Branch / HEAD at close:** `main` at `1c0f24333`
- **Goal of the session:** answer whether the pipeline's rules are universal, then take the exposed ones in order.
  Continues [the two further fragments](2026-12-26_1547_two-further-fragments-one-fixed-and-one-caused.md).

## Summary of progress

**The question answered with a measurement, and the first of the three rules built.** The rules divide into three
kinds: ones that ask the book and the page (safe on any book, because the book has to say yes), and ones that read a
mark on a line (safe only where the shape is universal). The three exposed ones are the all-caps definition arm, the
case and length bounds, and the closing bracket. **The reader took all three, in that order.**

The definition arm is now read off the page's own left edge — an edge the page repeats is a column, and a line on it
is an entry. **On the carried book it moves nothing**: the artefact comes back byte-identical, **634** marks, **171**
short entries, **712** headings, **608** derived files. The reason is measured: the extraction leg returns an edge only
where the character baselines produce exactly the text's line count, which holds on **19 of 365** pages.

## What was done

- `crates/chunk/src/panels.rs` — **new leg**, one concern: whether the page prints a line in an edge it repeats.
  Three tests, written from pages 38 and 17 of the carried book.
- `crates/chunk/src/headings.rs` — the definition arm asks the leg, and a page with no edges answers nothing.
- `crates/chunk/src/chunk.rs` — the leg is built at the write pass, on the same edge-and-block pairing `prose_blocks`
  runs, behind `CRUNCHER_PANELS_FORCE` so the two readings can be diffed.
- `tasks/01_In_Progress/00410_…md` — moved out of `00_Pending/`, the reader's order recorded, and both versions of the
  leg measured. Commit `1c0f24333`.

## Decisions

- **The page's edge and not the page's columns.** The columns take an edge only above a quarter of the page, so a
  panel of **12** lines on a **67**-line page is not one; run that way the leg turned **155** real entries into
  headings. The threshold is the leg's own and the edge is the page's, so the edge is read.
- **The tree's own bound, not a new one.** An edge carrying two or more lines is a run on `lines::MINIMUM`, and two
  edges are the same edge within `lines::MARGIN_POINTS` — nothing is invented for the rule.
- **A page with nothing to read changes nothing.** The same shape of gate `00410` step 3 runs on the page's type, so
  every reading measured before today stands.
- **No prompt.** The reader's standing tie-break — the faithful reading of the page wins, no regression of a landed
  rule.

## Verification

- `cargo test -q -p chunk --lib` — **784 passed, 0 failed** (was **781**). `cargo clippy --locked --workspace
  --all-targets -- -D warnings` — **0** lines. `--verify-archive` passes on the entry.
- The artefact is **byte-identical** to the run with the reading forced off, which is the no regression this leg was
  measured for: **634** marks, **171** short all-caps entries, **712** headings, **608** derived files.
- The reach, measured as the pair over three books (`.tmp/panel_facts.py`): *Science of Everyday Things* **593**
  entries on a repeated edge and **35** off one, every one of the **35** a heading or a wrapped title; *Who Really
  Rules the World* **1** and **8**, every one a cover title; *Rumi* **0** and **0**.
- The regression, measured before it was closed: **155** entries became headings, **55** short entries went, derived
  files **608 → 757**, and a prefix match moved **nothing** (**479** marks both ways).

## Open items / blocked on

- **The definition arm's exposure is still open.** What closes it is carrying the page's left edge on **every** page
  with a text layer, in `crates/extract`, paired by the words the way `crates/chunk/src/spans.rs` already pairs runs to
  lines — stage **2** work, and the arm keeps reading capitals until it lands.
- **The second and third rules are not started** — the case and length bounds, then the closing bracket.
- The wrapped display line (`00405`), the page range (`00325`) and the composite page on 323 (`03_Postponed/00344`).

## Next steps, in order

1. `ls tasks/00_Pending/ | head -5` — the next task with the reader, and whether the extraction leg is taken now.
2. `pgrep -f watch_telegram.sh` — restart the watcher if it is not running.
3. `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium cargo run -q -p extract --release --example geometry -- --edges --pages 13-18` — the page's own edges on the pages carrying the terms.
4. `target/release/crunch --recut-entry <entry>` with `CRUNCHER_PANELS_FORCE=1` beside it — the two readings, diffed.