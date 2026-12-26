# The heading that ends on the chapter's name

- **When:** 2026-12-24 02:10 (local)
- **Branch / HEAD at close:** `main` at `da1227df1`, with the work below uncommitted at the time of writing
- **Goal of the session:** produce the polished ebook in AsciiDoc, EPUB and PDF for *Science of Everyday Things*,
  Volume 2 — and find the cause of the title gap deterministically, without the vision pass.

## Summary of progress

The reader's instruction was *"Then fix it first"* — fix the heading leg before deciding anything else about the
promoted titles. The cause is **one rule read on the letters alone**: a heading whose letters ended on the chapter's
own name was taken off, and on this book that fired on **57** headings of which **56** are sub-headings the book
prints. The reader's copy lost them and the model's copy kept them, which is the whole title gap. The fact that
separates the one genuine case is the **join** — the page's display type meeting its own words with no space between
them — so the boundary at the join replaced the letters.

Both copies now carry **1 348** headings and the title check reports **0** differing. The ebook and the print edition
were rebuilt from the restored canonical copy and still hold the pictures and the author's captions with no model
readings.

**A correction to what the session had reported earlier.** `no_heading` on **1 302 of 1 307** chunks is *not* a
heading-detection failure: the check fires when the first line is not a level-1 heading, and the model's copy is cut
at level 2 and below. The earlier reading — *"the detection returns nothing on this book at all"* — was wrong.

## What was done

- `crates/chunk/src/chunk.rs` → `repeats_the_chapter`: the boundary at the join replaces the letters; four tests.
- `crates/chunk/src/topics.rs` → `split_at_headings`: the same reading taken on the model's copy, because the pass
  that held the rule ran on the AsciiDoc form only.
- `crates/chunk/examples/two_copies.rs` (new): one page range, both copies, one run — the instrument that found it.
- `tasks/00_Pending/00399_Stage9_editorial_the_word_gap_is_read_from_the_original_pages_and_the_reader_is_prompted.md`
  carries the cause, the figures and the two headings still apart.
- Re-cut, re-published, verified. Commit subject: `fix: the heading that ends on the chapter's name stays a heading (00399)`.

## Decisions

- **The join is the fact, and the letters are not.** The alternative — keep the letters and drop only the duplicate —
  was measured and is the same rule firing on 56 sub-headings. Rejected.
- **The rule is read on both copies.** The alternative was to leave it in the AsciiDoc pass and accept that the two
  copies disagree by one heading; measured at **1**, and the whole point of the two-copy rule is that they cannot.

## Verification

- `cargo test --workspace` — **1 498 passed, 0 failed**.
- `cargo test -p chunk` — **694 passed, 0 failed**, four new.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean at both roots.
- `crunch --recut-entry` — **31** chapters, **31** canonical, **1 305** derived, **365** pages.
- `crunch --title-gap` — canonical **1 348**, derived **1 348**, **0** differing (was 1 292 / 1 349 / 51 lines / 45 titles).
- `crunch --verify-archive` — passes on the re-cut entry.
- `crunch --publish-entry` — `book.epub` **37 507 210** bytes, `book.pdf` **40 080 548** bytes; **92** image tags,
  **50** caption paragraphs, **93** of **96** media cited, **0** model readings, **0** figure-number lines.
- `two_copies --pages 275-282 --title Resonance` — **31** against **33** before the fix, **33** against **33** after.

## Open items / blocked on

- **Two headings still apart, one line each.** `LIGHT` is a page title set at the chapter's own size and the topic cut
  opens only at level 2 and up; `KINEMATICS AND PARTICLE DYNAMICS` is one contents entry written as a line block in one
  copy and a heading in the other. Both are named in `00399`.
- **The check's grain.** `--title-gap` compares against every heading the other copy carries, not the chapter's own,
  so a title can read as explained by a heading in another chapter. Per chapter it reports **2**, whole copy **0**.
- **The promoted titles question** the reader paused on — re-decide it now that the counts have moved.
- **`title_generated`** appears **once** in `map.yaml` against the composed titles carrying none.

## Next steps, in order

1. `cargo run -p chunk --example two_copies -- --pages 323-332 --title "Light and Electromagnetism"` — the
   `LIGHT` case, with both copies in one run.
2. `crunch --title-gap Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109` — re-measure after
   any change to either copy.
3. Put the two remaining headings and the check's grain to the reader as a choice; the promoted-titles decision waits
   on them.