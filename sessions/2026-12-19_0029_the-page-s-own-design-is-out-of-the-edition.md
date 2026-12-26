# The page's own design is out of the edition, and the session closes for a handoff

- **When:** 2026-12-19 00:29 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `3659d573b`, working tree clean
- **Goal of the session:** take the reader's findings on the two editions — the AsciiDoc chapters and the
  markdown topics — one round at a time, each measured before and after, until the classes the reader can see are
  at zero or explained.

## Summary of progress

**Six rounds landed and measured, and a seventh — the reader's own request — was coded, measured wrong, and
measured right.** The reader inspected the edition and named defects; every one was answered from the original
pages rather than from the code, and each fix carries a before-and-after number in
`tasks/01_In_Progress/00339_each_chapter_is_one_file_and_the_markdown_carries_the_topics.md`.

The defect counts moved: canonical **2 252 rows over 9 classes → 2 037 over 6**, derived **2 110 over 7 → 2 059
over 5**. The one class that went the wrong way is named beside the round rather than dropped — `no-section`
**67 → 68**, because a caption lifted out of the prose leaves a chapter with no section under it.

The session ends **gated on one reader decision**: the frequency bar for a tag, which is step 4 of `00339` and the
last of its five steps before the re-measure.

## What was done

| Commit | Subject | What it answers |
| --- | --- | --- |
| `624e5fbb6` | a contents line is not a heading | *"Still some dots in some of the first indexes"* — the dots were still there because the leg that removes them ran inside `Block::Prose` and the entry had been promoted to a heading first |
| `623ca2ac0` | a note carrying the page's own head is the head, and both editions name a picture from where it lives | *"a footer number [1] pointing to 'Frame of refernce'"* and *"Referenced images are not showing"* |
| `a77b32586` | an address carries no whitespace | *"one of the links was not detected properly as hyper link"* — page 11 breaks the URL across two pages |
| `59dc495f5` | the model's own label census is printed rather than assumed | the instrument for asking whether a label set carries onto another book |
| `a0abc5e84` | a wrapped caption is not a heading | *"Chapter 23 'THEM' as a title???"* — page 244 prints one caption over three capitals lines |
| `57f436227` | the part line is written only where it adds to the title | *"In chapter 7 friction title mentioned 3 times!"* |
| `7888b7819` | the progress script sends a file as a file | *"you can't send the whole file as attachment?"* |
| `37569e07e` | the page's own numbers are printed rather than assumed | *"page number leaks"* — `--folios`, **362** numbers over **365** pages |
| `31137f0d7` | a picture the reader sends arrives as a file | the screenshot was lost because the watch read the message's text and a photo carries none |
| `678f790ea` | a picture the book prints more than once is the page's design | *"interwined circles… part of the book design"* — **147** pictures cited become **92** |
| `dcf4172bf`, `f1ccb76ff`, `a53fc99aa`, `6c64edda3`, `3659d573b` | the carried entry's integrity, and the records | the rounds written down where they are kept |

**Task files updated, by filename:** `00319_a_column_is_not_a_split_word.md`,
`00320_a_fused_word_has_two_roots.md` and `00321_the_page_head_is_the_leading_run_of_display_lines.md` carry a
stale status label and were relabelled to match the folder they sit in — the folder is the lifecycle
(`tasks/_Tasks.md` → *Lifecycle*). `00339_each_chapter_is_one_file_and_the_markdown_carries_the_topics.md` now
states which of its five steps are done and which two are left. **No task moved folders**: all sixteen in
`01_In_Progress/` have an open verification gate, so none is finished.

**The Desktop folder.** `~/Desktop/Cruncher-opencode-batches` was a **git worktree** of this repository, **8.7 GB**,
of which **7.6 GB was its own `target/`**. The build directory was deleted first (regenerable), then the folder was
moved to the Trash and `git worktree prune` run. **The branch `task/00332-opencode-batches` at `ae806b225` was
kept**, so its 72-line change — `split_fused_tokens`, task `00320` — is still reachable from the repository even
though the main tree does not carry it. Its **37 untracked files** are archive entries whose counterparts already
exist in the main tree's `archive/`.

## Decisions

- **A picture the book prints more than once is the page's design and not the book's figure.** The bar is the
  picture's own fingerprint, not its bytes: the same artwork printed at four sizes is four byte strings, so SHA-256
  reaches **54** pictures and misses the cover crop, while the fingerprint reaches **55**. Two independent bars pick
  the same **55** files — the fingerprint, and the mean luminance of every pixel (the ornament at **252.4** on
  every one, the darkest figure at **238.9**). The recorded alternative, **repetition of the byte string**, was
  measured and refused for exactly that reason.
- **A caption is a signal only where the book labels its figures.** *Science of Everyday Things* labels none of its
  plates, so *"no caption"* is true of all **147** picture lines and separates nothing here; the marker
  `crates/extract`'s figure leg already selects on is the one that reads `Figure 3` and `Table 2.12`.
- **Neither layout model carries a cover class.** YOLO's eleven are Text, Title, Section-header, Table, Picture,
  Caption, List-item, Formula, Page-header, Page-footer, Footnote, and PaddleOCR-VL reads a page into text rather
  than labelling regions. The cover is readable without either: page 1 is **4 lines and 0 columns** against page
  20's **90 lines and 2 columns**, which is arithmetic the route already runs.
- **The reader's three earlier answers still bind.** Length is not a defect (*"asciidoc will keep a chapter intact
  no matter the length"*); the two copies are read as separate files and not aggregated (*"we are not still in the
  aggregation phase"*); and the rounds repeat until the classes are at zero or explained.
- **The rules are general and the constants are book-derived.** Named rather than smoothed: several thresholds were
  measured on this book, and `--labels` is the instrument that would show whether a label set carries onto another.

## Verification

Every round ran the same cycle — `cargo test`, clippy at **both** roots, `cargo build --release`, then
`--chunk` → `--force --no-summarize` → `--build-index` → `--verify-archive` → `--assess-entry`, all five exiting
**0**.

At the close: **411 chunk tests and 275 extract tests pass, 0 fail. Clippy clean at both roots (0 + 0).**

| | before | after |
| --- | --- | --- |
| pictures cited, canonical | **147** | **92**, **0** missing |
| pictures cited, derived | **146** | **91**, **0** missing |
| the ornament | **55** cited | **0** cited |
| the figures | **92** cited | **92** cited |
| footnote marks | **63** | **41** |
| chapters printing their own name in the first 12 lines | **6 of 31** | **2 of 31** |
| angle-bracket spans carrying a space | **13** | **0** |
| dot lines in the front matter | **1** | **0** |
| canonical defect rows | **2 252 over 9** | **2 037 over 6** |
| derived defect rows | **2 110 over 7** | **2 059 over 5** |

**The first run of the design rule over-fired, and the cause is recorded rather than smoothed.** The grid is
**256** cells and the fingerprint was a `u64`, so `1u64 << index` ran past cell 63: it panicked in debug and
**wrapped in release**, which is the worse of the two, and the run took **82** of **147** pictures as the page's
design against the **55** the grid measures. The fingerprint is now **four 64-bit words**.

**Page numbers do not leak.** **0** in either edition arrive as a line of their own; the front matter's contents
list carries **2** visible ones, which are the book's own printed entries; **24** chapters carry their page as a
hidden attribute; the markdown copy carries **0** of either.

## Open items / blocked on

- **The tags — `00339` step 4, blocked on the reader's frequency bar.** A measured default is ready (**3** or more
  of the **31** chapters), reported rather than tuned. Tracked in
  `00339_each_chapter_is_one_file_and_the_markdown_carries_the_topics.md`.
- **The triage re-measure — `00339` step 5**, after step 4.
- **`glossary-fused-into-prose` is the largest live class at 195**, and round 4b is undecided: whether the class
  should name what it finds — **75** bibliography runs, **14** prose with a colon, **6** headings with a colon and
  **0** glossary entries.
- **The label census is the next leg's instrument.** The model already labels the two families the rules guess at —
  `figure_title: 64` for captions and `aside_text: 42` for glossary boxes — so a round can read the model's own
  label instead of a text-layer guess.
- **The retrieval design is answered and not coded.** The coverage ladder and the effort rule exist as a ranked
  ladder with a measurable stop condition; `crates/chat/src/budget.rs` still holds the old one.
- **The archive's `map.yaml` carries no topics.** Only `--chunk` attaches them, and landing it on the archive routes
  adds two keys to every record, which the parity jobs read byte for byte. A reader decision.
- **`tmp_good_chunks/` and `tmp_bad_chunks/`** are still gitignored (`.gitignore:118-119`); the question put to the
  reader is unanswered.
- **The public mirror** — `git push` is the reader's side task and the repository keeps no remote, so
  `scripts/publish_github.py` publishes the snapshot at a round close.
- **The later stage**, ordered by the reader: the mindmap (`00340`), the bullet rule measured out (`List-item` peaks
  at **0.170**), the YOLO runtime at **1280×1280**, `00331`'s remaining rules, the trial over eight books via
  `scripts/run_book.py`, `00337` scanned-page conditioning, `00338` reading an EPUB.

## Next steps, in order

1. **Ask the reader for the tag frequency bar**, or take the measured default of **3** of **31** chapters and say
   so — `00339` step 4 is the gate and nothing else is blocked on it.
2. **Land the tags**: `topics:` and `tags:` per chunk and a book-level `tags:` block with the pages, with tests.
3. **Re-measure the triage on both editions** — `00339` step 5 — reporting every class with its direction.
4. **Then the label census leg**: read `figure_title` and `aside_text` instead of guessing at captions and glossary
   boxes from the text layer, which is where `glossary-fused-into-prose` (**195**) and `caption-fused-into-prose`
   (**110**) live.
5. **A round close** — `scripts/publish_github.py` for the mirror, and `scripts/maintenance/repack_done.py` if the
   round closes, per `tasks/04_Recurring/_Recurring.md`.