# The picture leg over the other two books

- **When:** 2026-12-25 00:34 (local)
- **Branch / HEAD at close:** `main` at `37148ae83`
- **Goal of the session:** carry the reader's three requests of 2026-12-24 unattended — the whole-book picture run, the two folder renames, and the one-line chunk — then close on the reader's *"Conclude session right now."*

## Summary of progress

**The picture leg has now run over every book that carries pictures**, and criterion 4 of `00405` is met: **212 of 212** plates reconstructed across three books. The first book's figures reproduce exactly under the new measurement, so the earlier reading stands. Two figures argue against the route and are recorded rather than smoothed over — Icke keeps half its green edge after the route, and Rumi's single plate goes darker.

The three requests of 2026-12-24 were finished before this note: the whole-book run, the rename to `chunks_adoc/` and `chunks_md/`, and the one-line chunk (`675 → 610` derived files, **66 → 2** with no prose).

## What was done

- `_python_scripts/quality/compare_pictures.py` — a `report` block carrying the four aggregate figures. Same commit as the figures.
- `tasks/01_In_Progress/00405_Stage4_the_paragraph_is_joined_across_a_break_and_the_picture_is_measured.md` — criterion 4 met, with the three-book table and what is left on the task.
- The plates for the two books recovered from their PDFs with `recover_plates`, into `.tmp/recovered_icke` (**64**) and `.tmp/recovered_rumi` (**1**).

## Decisions

- **The comparison script grew a block, and no second script was written.** The per-plate counts already in it say nothing about how far a defect runs, so the aggregates belong beside them and not in a parallel file that drifts.
- **The plates come from the recovery tool and not from the entry's own folder.** The first Icke run read `data/archive/<entry>/figures` and returned **0 of 0**: that folder holds the already-encoded webp and the route reads the recovered PNG plates. The first book's plates were recovered the same way, so the two books are now measured from the same source.
- **Icke's surviving green edge is a finding against the route, not a rounding error.** **42** plates carry it in the entry and **21** after the route, where the first book goes to **0**. Recorded in the task file so a later session can decide whether the route is the standing one.
- **Rumi is recorded as one plate and not as a class.** Its figures are a single reading; naming them a result would overstate them.

## Verification

- `_python_scripts/quality/compare_pictures.py <plates> <carried> <corrected>` over all three books. *Science of Everyday Things*, **96** comparable of **147** plates: green **37 → 0**, detail **−5.02 → +2.70**, exposure largest **4.40 → 3.43** — the same figures the task file already carries, so the new block reads what the earlier run read.
- Icke, **57** comparable of **64** plates: green **42** of **57** → **21**, detail **−16.19 → +1.36** with **56** and **19** below the plate, exposure largest **11.16 → 5.72**.
- Rumi, **1** plate: no green on either side, detail **−18.70 → −13.43**, exposure **0.36 → 3.63**.
- `git commit` — **2 files changed, 65 insertions, 15 deletions**; the two paths staged explicitly.

## Open items / blocked on

- **Criterion 3 of `00405`, the stray word** — diagnosed at the page and not fixed. The running head is spliced into the sentence because the join runs before `running_head::strip`, and both of `strip`'s bars refuse the case.
- **Criterion 1, the paragraph join** — not started.
- **Criterion 2, the regression** — **42** against **31** on the reference book, **108** against **109** over the six live entries.
- **The archive entry has not been re-cut** with the one-line fix; the measurement is on a fresh cut in `.tmp/recut`.
- **Whether the route is the standing one** — Icke's surviving green and Rumi's exposure are measured and waiting on a decision, not on more running.
- Carried and untouched: `[ai]#word#` with no caller, the finishing pass against a three-step run, and the seven conflicts from the audit.

## Next steps, in order

1. Fix the stray word at the page — take the running head off a line whose left edge differs by more than the column's own gap, before the lines are joined. `crates/extract`'s line reading, with `crates/chunk/src/running_head.rs` → `strip` as the second gate; measure over every chapter.
2. `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium cargo run -p cli --release -- --chunk "data/input/Science of Everyday Things - Volume 2 - Real-Life Physics.pdf" --output .tmp/recut`, then re-measure `paragraph_breaks.py` on it to see whether the one-line fix moved criterion 2's **42**.
3. `cargo run -p extract --example picture_steps --release -- <the two photographs> <out>` and measure the finishing pass against a three-step run before keeping or dropping step five.
4. Decide, on Icke's **21** surviving green plates and Rumi's **3.63** of exposure, whether the route is the standing one or a measurement only.