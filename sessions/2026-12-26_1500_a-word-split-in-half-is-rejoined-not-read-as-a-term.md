# A Word Split in Half Is Rejoined, Not Read as a Term

- **When:** 2026-12-26 15:00 (local)
- **Branch / HEAD at close:** `main` at `7b2cdaf0a`
- **Goal of the session:** answer the reader's question about one section of the assembled edition, then fix what the
  answer exposed.

## Summary of progress

**One defect answered and landed.** The reader asked whether a section reading `d` over `B a rock band..` was proper. It
is not: the page prints `120 dB:` on **one line** and the edition cut it inside the word, so the fragment `B` arrived at
the head of a colon-closed line and was read as a defined term — which is where the `::` came from. The join now takes
the page's own fact instead of the shape, and it fires on **1** line of the whole library. The description list loses
nothing: **171** of the book's **172** short entries stay, the one that went is the reader's.

## What was done

- `crates/chunk/src/seam.rs` — **`completes_a_split_word`**, the new test: the line above ends on a lowercase letter,
  the continuation opens on a capital, the tail is under the fragment bound, and the book prints the joined token.
- `crates/chunk/src/headings.rs` — the description arm refuses a term that completes a split word, so `B:` stays prose.
- `crates/chunk/src/prose.rs` — `join_lines` takes the two halves back together with **no space**.
- Commit `7b2cdaf0a`; the finding, the regression and every figure are in
  `tasks/01_In_Progress/00405_Stage4_the_paragraph_is_joined_across_a_break_and_the_picture_is_measured.md`.

## Decisions

- **The tie-break, not a question.** The reader's standing instruction, 2026-12-26: *"take the decision that makes the
  most sense to be faithful to the original PDF intention and also does not regress old rules"* — so the page's own line
  decided the route and nothing was prompted.
- **The book's own printing, not a word list.** `seam::Words` is already threaded into `classify`, so the joined form is
  read off the pages the entry came from and `data/dictionary` (125.7 MiB) is not loaded for it.
- **The fragment bound wins the conflict.** Run without it the rule reached a second place and turned a key-terms entry
  into a heading; `MIN_FRACTURED_CHARS` is the older, measured rule, so it stands and the new one bends.

## Verification

- `cargo test -q -p chunk --lib` — **780 passed, 0 failed** (was **775**; four new tests, green on the first run).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean.
- Re-cut, assembled, published: derived files **608** (back to where they were), `--verify-archive` passes,
  `book.epub` **40 108 437** bytes against **40 108 452**.
- On the artefact: the page's own line `…much louder than 120 dB: a rock band, for instance, can generate` — **1**
  occurrence; `B::` **0**; `PERIOD::` restored; the stray `[[chapter-00025-period]]` anchor **0**.
- `paragraph_breaks.py` — **42** on the reference book (unchanged) and **35** over **608** derived files. `--edition-entry`
  — orphan headings **27** unchanged, library total **747 → 745**.

## Open items / blocked on

- **Criterion 2 of `00405` is not moved by this fix**, and the reason is written down: the pair was never a break in
  either reading, so **42** against **31** stands. The rest of the join, the stray word and the regression are still open
  in the same task file.
- `edition.tsv` still flags that line `glued-word`, and the token is `dB` — the instrument's own false positive, not a
  defect in the book.
- The page range (`page-range-absent` **608 of 608**, `00325`) and the composite page on 323 (`03_Postponed/00344`).

## Next steps, in order

1. `ls tasks/00_Pending/ | head -5` — the next task with the reader.
2. `pgrep -f watch_telegram.sh` — restart the watcher if it is not running.
3. `python3 -I _python_scripts/quality/paragraph_breaks.py data/archive/*/book.adoc` — **135** over six files, the figure
   criterion 2 has to come back under.
4. `target/release/crunch --assess-entry <entry>` with `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium` and
   `DATA_CRUNCHER_WORDLIST=data/dictionary` — re-measure rather than assume.