# The standard is settled before the run measures

- **When:** 2026-12-22 13:37 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `5dde465ce`
- **Goal of the session:** Close the reader's `/goal-writing` pass on the restored-book cleanup cycle, and
  answer the reader's three defects on the science edition.

## Summary of progress

The goal pass ran to a verdict of **`Ready with notes`** and is now closed: the review's two open findings
were put to the reader as prompts and ruled, and the two figures the review asked for were measured rather
than argued. The reader's three science-book defects are measured and filed. The document header on the
assembled edition is built and measured, and the poetry line mark turned out to be the wider defect the
reader suspected.

## What was done

- **`00386_Stage9_the_assembled_edition_carries_the_base_models_elements.md`** — step 1, the document
  header, built in `crates/summarize/src/assemble.rs` and measured: **10** attributes on all four editions,
  **150** picture lines all bare, **0** on the derived copies. Committed `f6ca96293`.
- **`00387_Stage4_a_sentence_does_not_end_at_a_paragraph_break.md`** — filed with the reader's three defects
  measured on the science edition, then extended with the line-mark measurement below.
- **`CRUNCHER_REQUIREMENTS.txt` §7** — the one-sentence cycle (`91e6789a2`), the problem, scope, ranking and
  gate (`0987e3913`), the measured gate and the bottleneck (`1feb83b8c`), and the four rulings
  (`5dde465ce`).
- **`docs/goal-restored-book-decisions.md`** — the goal pass's decision record, opened by the skill and
  carried to sixteen settled rows.
- **`goal-writing`** installed globally from `liza-mas/liza` on the reader's instruction, after
  `/find-skills` found nothing else above the bar.

## Decisions

All four are the reader's, ruled through terminal prompts. Each lands in `CRUNCHER_REQUIREMENTS.txt` §7 and
in the decision record; the reasoning is there and not restated here.

- **The base model is improved before the run measures**, so every count is taken against one finished
  standard. Rejected: improving it after the run stops, which would judge the finish against a standard that
  had moved.
- **The line mark stays**, because it is AsciiDoc's own and the reader's list counts line breaks written
  deliberately. Rejected: dropping it to match the reference file, which would cost **623** verse rows.
- **A defect is finished when nothing new can be tried on it** — against the recommendation. Rejected:
  stopping at the first rejection.
- **The run's own readings**, carried from earlier in the session: the gate reads the assembled book through
  its chapters, and the count is re-taken on all four books after every rule.

## Verification

- `--check-entry` on the physics book: **235** named defects, **233** absences, over **31** chapters. The
  same check read **208** before a re-cut, so the figure moves **+27** under one re-cut, and the check reads
  only what the re-cut writes. Excluding `underline` **31** and `line_through` **31**: **173** named defects,
  **171** absences.
- `--recut-entry` / `--assemble-entry`: **0 s / 0 s** on the 33-page poetry book, **0 s / 0 s** on the
  100-page encyclopedia, **0 s / 2 s** on the physics book — three of the four.
- Line marks over the four assembled books: **1 077** marked rows in **111** runs. On the OCR'd encyclopedia
  every two-line run is noise or a maths line; on the physics book the only run is a chapter title.
- `cargo test -p summarize --lib`: **49 passed, 0 failed**; clippy clean; release build clean.
- The Telegram watcher was alive and polling with no update pending, so the reader's message never reached
  the bot. A voice note is acknowledged and lost — reported, not fixed.

## Open items / blocked on

- `00387` — **712** paragraph breaks landing inside a sentence, the largest of the reader's three.
- `00386` steps 2-4 — captions on the **150** pictures, the **80**+ internal-name lines, and the four header
  attributes the pipeline has no fact for.
- The `table` label — **9** regions over 30 pages, routed by no leg.
- Improving the base model from `Complete_AsciiDoc.adoc`, now scheduled before the run measures.
- The Telegram watcher loses a voice note. Tracked nowhere yet.

## Next steps, in order

1. `cargo run -p extract --release --example layout -- --book "Britannica Volume 7 first 100 pages.pdf" --pages 1-30 --tally` — re-read the label tally before routing `table`.
2. `./target/release/crunch --check-entry "Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109"` — the post-exclusion figure is **173 / 171**; re-take it after the next rule.
3. Open `tasks/00_Pending/00387_Stage4_a_sentence_does_not_end_at_a_paragraph_break.md` and fix the **712** paragraph breaks.
4. Read `docs/goal-restored-book-decisions.md` before any further work on the cycle — it carries every ruling.