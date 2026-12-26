# The two columns come back read down, not across

- **When:** 2026-12-22 06:30 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `08403e1a2`
- **Goal of the session:** finish `00384` — the page that prints two columns side by side comes back as two blocks, each reading its own column, and the prose books do not move.

## Summary of progress

**Done and measured.** Page 14 of *A Selection of Poetry by Rumi* prints two columns on one baseline, and the text layer handed both back as one line, so the edition carried two blocks as one sentence. The cut now reads the page's own columns and orders the page down them: the two columns come back as two blocks, the footnote stays on the column it marks, and **the poetry book and *Who Really Rules the World* are identical word for word**.

The gate's second half is **not exact**: the two prose books move by **+2** and **+3** tokens rather than **0**, and all five are heading marks or chapter anchors — none of them prose. The reader's own page is fixed and the books' line structure does not move.

Four readings were tried and measured before the shipped one; the detail is in `tasks/00_Pending/00384_Stage4_two_columns_printed_side_by_side_are_read_down_not_across.md`.

## What was done

- `crates/chunk/src/columns.rs` — new module, one concern: where a page's printed lines divide. Holds the three readings plus the down-the-column ordering and the seam reader. Commit `bafab35cf`.
- `crates/chunk/src/prose.rs` — the two column readings and three tests lifted out; the file had reached **2005 lines** carrying more than one concern. Same commit.
- `crates/chunk/src/chunk.rs` — `column_crossings` deleted and replaced by one seam shift, because it recomputed the breaks per stretch. Same commit.
- `crates/extract/src/engine/columns.rs` — `columns_on_one_baseline`, carried onto `PageFacts` and `PageText` as `baseline_columns`, so the cut runs on **54 of 605** pages and no other page. Same commit.
- `tasks/00_Pending/00384_…md` — the readings tried, the guards and the measurements. Same commit.
- `archive/` — the four books' records refreshed, and the reader's twenty-page and no-text-layer samples archived for the first time. Commit `08403e1a2`.

## Decisions

- **The reading runs only where the page's own columns carry every line it prints.** A line a column does not carry is placed by guessing which column is open, and guessing moved the prose books by **+87 words** across **21** chapters. The alternative — keep the unplaced line ahead of the columns — was measured and left the page's own lines guessed. Recorded in the task file.
- **The split lands where the page printed a space between the two lines, and what it prints between them carries no letter.** Without the space test a split landed inside a superscript and inside a date range. The reader chose *"Carry where the line splits"* — the page marks the point where its own two columns begin, beside the text rather than inside it.
- **The reader's page decides the narrowing.** Holding the reading off entirely gives the same **+5** but leaves page 14 joined into one sentence, so the reading is what produces the two blocks and cannot be dropped to make the count hold.

## Verification

Every comparison is **the same binary with the rule on against the same binary with it off**, because the archive's stored chapters are stale — the physics entry holds **186 511** words and **1 304** chunks against a fresh re-cut's **199 279**.

| Book | rule off | rule on | movement |
|---|---|---|---|
| *A Selection of Poetry by Rumi* | 5 128 | 5 128 | **0** |
| *Science of Everyday Things*, vol. 2 | 199 282 | 199 284 | **+2** |
| *Who Really Rules the World* | 19 617 | 19 617 | **0** |
| *Encyclopedia Britannica*, vol. 7, first 100 | 126 955 | 126 958 | **+3** |

- **The word multisets differ by exactly that**: physics `[[chapter-00019-vt1p]]` and one `===`; the encyclopedia two `[[chapter-00005-…]]` anchors, two `===`, one `.` glyph repositioned.
- **Line structure does not move**: lines over 2000 characters **116** and **148** on both sides, longest **22 437** and **8 910**.
- `cargo test -p chunk --lib` — **664 passed, 0 failed**. `cargo clippy --workspace --all-targets -- -D warnings` — clean. `cargo build --release` — clean.
- `kg/m^3^` reads the same on both sides; `(1857-1894)` intact; no chapter re-titled (the chapter listings are identical on both sides).

## Open items / blocked on

- `00384` is measured but the gate's second half is not exact — **+5 tokens**, none of them prose. Whether that is the line is the reader's; the task file carries both routes.
- `archive/Britannica_Volume_7_no_text_layer_dfa886566e3015a2` fails `entry_valid` — **9 chunks against 39 `map.yaml` entries**. Pre-existing, dated 2026-12-21, untouched today.
- `00383` (words the page printed apart stay apart): **23** spelled apart, **26** hyphenated compounds, **0** with no nearest form.
- `00381` step 6, the blind-spot pass — **555** distinct words on the physics book, shaped and **not run**; a model pass, gated on a bottleneck by `CRUNCHER_REQUIREMENTS.txt` §7.
- `00304` step 1 blocked on the reader's yes (PaddleOCR-VL, ~0.9 B); step 4 needs the endpoint slot.
- The mirror is stale — recurring `00009`; more commits have landed since the last push.
- `output/` and `portable_tools/` remain untracked, by design.

## Next steps, in order

1. `export DATA_CRUNCHER_PDFIUM=$PWD/portable_tools/pdfium DATA_CRUNCHER_WORDLIST=$PWD/dictionary/wordlist-current.txt`
2. Re-cut a book against the control: `target/release/crunch --chunk input/<book>.pdf --output /tmp/<book>-final --no-summarize`
3. Word counts, control against new: `for d in /tmp/*-ctl /tmp/*-final; do cat $d/chunks/*.adoc | wc -w; done`
4. The next defect, `00383`: `target/release/crunch --spelling-entry <entry>`
5. Close the round: `python3 -I scripts/maintenance/repack_done.py`, then `python3 -I scripts/publish_github.py`
6. Read the newest session note before any work: `ls sessions/ | tail -1`