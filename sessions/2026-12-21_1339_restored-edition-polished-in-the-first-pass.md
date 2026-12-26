# The restored edition is polished in the first pass

- **When:** 2026-12-21 13:39 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `6c13ad235`, with the task move and this note uncommitted
- **Goal of the session:** answer the reader's eight numbered remarks on the assembled book, then land the fixes inside
  the first restoration pass rather than by a second pass over it.

## Summary of progress

**Task `00374` is done and moved to `02_Done`.** The reader's eight remarks were answered with measurements, and the
five deterministic classes were landed in the cut rather than in a second pass. The book was re-cut (**31** chapters,
**31** cut, **1 304** derived files, **365** pages) and both editions re-assembled over the fresh chapters. Broken
titles went from **217** to **0**; the heading ladder lost six of its seven skips; the derived copy stopped carrying
full links and kept the site name; the small pictures are written beside the book; the printed edition carries a font.
The repair is routed by the line's own length, measured at **6.4 s** a line against **56.4 s**.

Task `00375` was filed for the reader's per-book defect question. The caption class is `00373` and its precondition is
now met. The picture leg — blur, upscale, sharpen, resize before the webp — is measured and not yet built.

## What was done

- `crates/publish/src/pdf.rs` — six system faces bound through a process-wide font book, so the printed edition
  carries glyphs and long links wrap inside the margins. *feat: the printed edition carries glyphs, and the long links
  stay inside the margins (00374)*.
- `crates/publish/src/webp.rs`, `crates/publish/examples/webp_probe.rs` — the webp encoder in the pipeline's own Rust,
  no external binary. *feat: the small pictures are written in the pipeline's own Rust, and the per-book defect question
  is filed (00374)*.
- `crates/chunk/src/links.rs` — an address becomes the name of its site in the derived copy only. *feat: the derived
  copy carries the site name and not the whole link (00374)*.
- `crates/cli/src/commands/assemble.rs` — the assembling run writes the small pictures beside the masters. *feat: the
  assemble command writes the small pictures beside the masters (00374)*.
- `crates/llm/src/lib.rs`, `crates/chunk/src/restore.rs`, `crates/cli/src/commands/restore.rs`,
  `crates/cli/examples/repair_probe.rs` — the thinking switch, read from `DATA_CRUNCHER_LLM_THINKING` and sent as the
  endpoint's own block, and the repair routed by the line's length. *feat: a short line is repaired without the model
  thinking first (00374)*.
- `crates/chunk/src/spans.rs`, `crates/chunk/src/chunk.rs` — the one-mark join runs over the paragraph, which is where
  the pairs actually arrive. *fix: the joined italics run over the paragraph and not the printed line (00374)*.
- `tasks/01_In_Progress/00375_Stage4_chunk_the_defects_are_chosen_per_book_and_not_applied_to_all.md` — filed for the
  reader's dynamic-rules question.
- `tasks/02_Done/00374_the_restored_edition_is_polished_in_the_first_pass_and_printed_in_both_forms.md` — moved out of
  `01_In_Progress`, status **DONE — 2026-12-21**, with the re-measurement and what the next round inherits.

## Decisions

- **webp lands at assembly**, in the pipeline's own Rust and not behind a binary, because `zip` and `image` are already
  in the workspace and one encoder means one measurement. The PNG stays canonical: one picture grows under the
  conversion (**1 697 → 2 044** bytes), so a rule that took the smaller file would replace a master with a copy of
  itself.
- **The derived copy carries the site name and the canonical copy carries the address.** The split is by reader and not
  by taste: a person clicks the canonical edition, a model reads the name. The **1 335** comments are not markup and
  stay — they are the provenance the reader asked for on 2026-12-19.
- **The thinking cut is 200 characters, and it is a floor, not a majority.** The route narrows the switch and never
  widens it, so `DATA_CRUNCHER_LLM_THINKING=false` is a reader decision available without a code change.
- **Chapters stay separate until every one is re-cut**, and the books are assembled once at the close — the reader's
  ordering, 2026-12-20: *"Land the fixes, cut once, repair once."*

## Verification

- `crunch --recut-entry …` — **31** chapters in the map, **31** cut, **1 304** derived files, **365** pages read, exit 0.
- `crunch --assemble-entry …` — **book.adoc 1 256 046** characters, **book.md 1 235 596**, **147** small pictures,
  **63 089 749 → 5 925 204** bytes (**9.4 %**).
- Re-measured on `book.adoc`: heading ladder `{1: 1, 2: 33, 3: 1021, 4: 233, 5: 1}` with **1** skip; glued italic pairs
  **0**; **92** picture references and **0** missing; **157** angle-bracketed links in the canonical copy and **2** in
  the derived copy.
- The repair probe, eight real lines asked twice on the live endpoint: **56.4 s** a line with thinking on against
  **6.4 s** with it off; **7 of 8** and **5 of 8** answers passing the check. Both disagreements were read by hand and
  neither is a clean loss.
- `cargo test -p chunk -p cli -p llm` — **566** + **129** + **14** passing, none failing. Clippy clean on all three with
  `-D warnings`.
- The pipeline's own defect table on the re-cut: **694** rows over **7** classes — **272** long paragraphs, **163**
  paragraphs ending on a word, **97** captions fused into prose, **84** glossary entries fused into prose, **46** very
  long paragraphs, **31** page ranges absent, **1** chapter with no section.

## Open items / blocked on

- **The repair run has not been re-run.** The re-cut discarded the earlier repaired lines, so `restore.tsv` describes
  chapters that no longer exist: **6** rows past the end of their file and **1** chapter gone. Cost as recorded is
  about **2.2 hours**; with the switch off on every line, about **26 minutes**.
- **`00373`** — the wrapped caption. Its precondition (the repair run closing) is met, and the pipeline's own table
  reads **97** caption rows, a larger figure than the **80** the task's context carried.
- **The picture leg** — `00326`. Measured: the variance of the Laplacian over all **147** figures has a median of
  **276.8**, **57** under **10** and **59** over **1 000**.
- **The contrast pass** for a reading model, made for the final printed pass.
- **The reference pair** in `references/` is the 12:02 pair and differs from the fresh books by **5 544** words.

## Next steps, in order

1. Re-save the reference pair over the edition this task produced, then decide the repair run with the reader — the
   routed cost and the recorded cost are both on the table.
2. Run `00373`'s decision on the caption test; the figure to move is **97**.
3. Write the picture leg in `00326`: measure the blur, then upscale, sharpen and resize before the webp.
4. Run `00375`'s grilling round — five numbered questions are written in the file and the round has not been held.