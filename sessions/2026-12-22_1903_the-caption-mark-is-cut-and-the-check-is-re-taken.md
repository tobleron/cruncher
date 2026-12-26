# The caption mark is cut, and the check is re-taken

- **When:** 2026-12-22 19:03 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `59d66b165`; this note and the closing figures are
  committed with the work, not before it.
- **Goal of the session:** the reader's cycle — restore the PDF ebooks so the assembled AsciiDoc reads like the base
  model under `docs/`. This window settled the base model, cut every book against it, and re-took the check.

## Summary of progress

Three things landed and one question was answered with a number.

**The base model became a book and it can be looked at.** The reader ruled four things through `/grilling`: render it
with the Rust renderer rather than judge it as source, add indentation and not question marks, make it a book rather
than a catalogue, and fix its own dangling references. It went from **411** lines listing elements under numbered
headings to **532** lines carrying **19** of the **20** elements in the chapters a printed edition would put them in,
with **0** parser warnings and every internal link resolving. It is rendered to a page, so *"looks like an ebook"* is
now a thing someone can see rather than assert.

**Every book was re-cut against it, and the check re-taken.** All six live entries were cut again and the check run
over them: **159** named defects against **193** before, held unchanged at **458** from **461**. The caption rows fell
**31 → 9**, which is what the earlier table predicted — the mark exists in the chunker now and the chapters on disk
were cut before it.

**Two defects were found while producing the work, and both are fixed rather than filed.** The check read a captioned
picture as two lines of prose with nothing holding them apart, which opened **24** rows of a second defect on the same
book the caption fix closed **21** of; and the re-cut rewrote an entry's chapters without refreshing the manifest that
names them, so the entry reported eleven mismatches on chapters that were correct.

**The order share does not move, and that is the finding.** The reader's rule is that a caption moved above its
picture is a mis-representation, and the order figure was built to catch it. Measured on the same book twice — caption
above, then back under — the figure came back **identical**: **0.7101** on both sides, **27 415** pairs. The figure
takes the *page's* word pairs, and the only token between a caption and the prose around it is the picture line, which
the page does not carry. So the figure cannot be the proof of the caption's position, and the module now says so.

## What was done

- `docs/base_book.adoc` rebuilt as a book; `crates/chunk/examples/render_book.rs` and
  `crates/editorial/examples/model_elements.rs` new — *feat: the base model is a book and it is rendered (`00392`)*.
- `crates/chunk/examples/asciidoc_check.rs` heading reading fixed; the anchors moved under the style line —
  *fix: the anchors sit under the style line and not above it (`00392`)*.
- `crates/editorial/src/check.rs` — `is_prose` excludes the chunker's own figure predicate —
  *fix: the captioned picture is figure furniture and not an unheld run (`00390`)*.
- `crates/cli/src/commands/recut.rs` — the manifest is refreshed in the same leg, once, after both writes — same commit.
- `crates/editorial/src/order.rs` — the caption finding written beside the module's own claim — carried with this note.
- Task files: `00390_Stage4_the_caption_is_written_in_the_mark_the_base_model_uses.md` and
  `00392_Stage9_the_base_model_is_a_book_and_it_is_rendered.md` closed with their measurements;
  `00380_Stage9_the_chapter_is_checked_against_the_base_model_after_every_write.md` carries the third run's table.

## Decisions

- **The four `/grilling` rulings** — render, indent, make it a book, fix the references. Each carries its measurement
  and its cost in `00392`. The cost of widening the standard is stated rather than left to be discovered: `indentation`
  added **67** rows of absence across the six books.
- **A defect found while producing the work is fixed and reported, not filed** — the two above. The reason is in
  `00392`'s notes and repeated in `00390`, so a fresh session does not re-open them as tasks.
- **The order figure's claim is narrowed, not the rule.** The caption stays where the reader put it; what changed is
  that the figure is recorded as unable to prove it. Rejected: reverting the caption mark to satisfy the figure, which
  would trade the reader's mark for a number the number cannot support.

## Verification

- `cargo test -p editorial --lib` — **114 passed, 0 failed** (from **113**). `cargo test -p cli --bins` — **143 passed,
  0 failed**. `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at the workspace root.
- The check re-taken on all six, **rows counted off `check.tsv` on disk** and not from the run's own line: Rumi 48,
  Icke 38, physics 50, Britannica 100 pages 10, no text layer 11, pages 46-65 2 — **159** named, **458** held, **617**
  rows. Three books moved and three did not, and the three that did not carry no caption row that could move.
- Re-cut and verified on the same entry with no other leg in between: **✓ Archive integrity verified** at **39 s**, with
  no `--build-index` run first — the proof that the manifest gap was the manifest and not the cut.
- `--agreement-entry` on *Science of Everyday Things*, twice: **kept 19 468, displaced 7 947, paired 27 415, share
  0.7101** both sides, **98.5 s** and **99 s**.
- Re-cut cost per book: Rumi **13 s**, Britannica 100 pages **39 s**, no text layer **50 s**, pages 46-65 **8 s**, Icke
  **30 s**, physics **104 s**.

## Open items / blocked on

- **`images` went 4 → 3** and the hypothesis recorded in `00380` does not explain it either way — it stays a hypothesis.
- **The no-text-layer entry reads 9 pages against 39 `map.yaml` entries** — the re-cut read **9** pages, so the book is
  cut a ninth of the way. Tracked in `00380`.
- **`00389` step 5** — a second poetry book, blocked on the reader supplying one.
- **`00304` step 1** — blocked on the reader's yes for a ~0.9 B model; **`00382`** owes a page crop to the reader's eyes.
- **The queue's own break** — `00_Pending/` holds **28+** files against `tasks/_Tasks.md` → *The Queue Is One File Per
  Stage*.
- Four scratch directories under `output/` and `portable_tools/` are untracked and left as they are.

## Next steps, in order

1. `cargo test --workspace --all-targets` — the two changed modules have their own suites green; the workspace has not
   been run since the `is_prose` change.
2. `./target/release/crunch --check-entry Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109`
   then count `archive/*/check.tsv` off disk — the caption figure **9** is from the run before the writer was restored,
   so it is owed once more on the restored tree.
3. `./target/release/crunch --verify-archive <entry>` on all six, now that the re-cut refreshes the manifest itself —
   the six were verified before the fix landed and only two have been re-verified since.
4. `00386` — **150** pictures carrying no caption or size, **57** references resolving to no file.
5. The reader's own vision on `output/base_book.html`, which is committed so the mirror carries the page.