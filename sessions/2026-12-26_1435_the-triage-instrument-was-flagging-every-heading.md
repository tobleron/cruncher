# The Triage Instrument Was Flagging Every Heading

- **When:** 2026-12-26 14:35 (local)
- **Branch / HEAD at close:** `main` at `8ee0011d2`
- **Goal of the session:** Fix the green border on the published pictures at the step that produces them, then take the
  next task in the queue — the triage of the reader's book.

## Summary of progress

**Two tasks closed.** The pictures are now encoded **losslessly**, so the green border the reader reported is gone:
**0** of **163** plates carry green at the edge, down from **104**. Then `00326` ran, and its first measurement was of
the instrument: **84 %** of the flags it wrote were two rules reading the heading itself instead of the line under it.
Corrected, the reader's book went **1 717 → 349** flagged places. The remaining orphan headings were read, three of
them turned out to be one essay title split in two, and the close re-measured the reader's defect classes: **seven
classes to zero**.

## What was done

- **`00411`** — `crates/publish/src/webp.rs` encodes losslessly with no quality setting; `crates/cli/src/commands/
  assemble.rs` follows the route and takes each reproduction's master off disk; `crates/cli/src/commands/replate.rs`
  is **new** (`--replate-entry`) because `00404` had taken the masters out. Commits `d4f4194b9` and `6082bc73e`.
- **`00326`** — `crates/editorial/src/edition_shape.rs`: the look-ahead starts after the heading, and a heading whose
  subsections carry the prose is a **parent**. `crates/chunk/src/headings.rs`: a name in mixed case is one name when
  neither side is set in capitals. Commits `0a88209bb`, `c2e51d9b4`, `9787536d1`.
- Both task files moved to `tasks/02_Done/` by filename, each carrying its measurements.

## Decisions

- **Lossless over libwebp**, on the reader's choice; the cost is the published ebook's size and is written down.
- **The remaining green is the book's own artwork** — a green title, a lizard's eye, a dollar bill printed in green —
  and a lossless route is what carries it faithfully.
- **The 27 orphan headings stand.** The reader's tie-break, 2026-12-26: *"take the decision that makes the most sense
  to be faithful to the original PDF intention and also does not regress old rules"* — the page sets those headings, so
  inventing structure the page does not carry is less faithful than keeping it. The resolution order for a rule
  conflict is now fixed: **vision, then heuristics, then the reader** — last, not first. Recorded in
  `tasks/02_Done/00326_…md` and in memory.

## Verification

- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean. `cargo test -q -p chunk --lib` — **775
  passed**. `-p editorial --lib` — **185**. `-p cli --bins` — **202**. `-p publish --lib` — **49**.
- `.tmp/lossless_chain.sh` — replate **1 / 64 / 147** plates, leg **1 / 60 / 96** pictures, **0** PNG left;
  `--verify-archive` passes on all three.
- `.tmp/green_all.py`, `.tmp/green_frame.py` — **0** of **163** carry green only in the frame, against **104**.
- `--recut-entry` **31** chapters, **608** derived files, **365** pages in **101 s**; published and verified; the three
  titles arrive as one heading each at `book.adoc:2357`, **:2769**, **:5083**.
- `--edition-entry all` — `orphan-heading` **71 → 31 → 27**, library total **791 → 751 → 747**.
- `--assess-entry` — **608** files, **264** in shape, **9** classes, **1 342** rows; seven classes to zero.

## Open items / blocked on

- **The page range** — `page-range-absent` reads **608 of 608**, every file, as it did before. Owned by `00325`; the
  range is in `map.yaml` on both sides and read back off the chunk's own text by a regex that matches nothing.
- **The composite page** — page 323's display title over four essays, and the duplicate anchor
  `[[chapter-00028-magnetism]]` at two lines. Owned by `03_Postponed/00344`.
- **`_Polished.md` is not in the entry**, so the close re-measured the chunks and the edition and not the polished copy.

## Next steps, in order

1. `ls tasks/00_Pending/ | head -5` — the next task with the reader; `00326` and `00411` are out of the queue.
2. `pgrep -f watch_telegram.sh` — restart the watcher if it is not running.
3. Take the reader's tie-break before any route question: the faithful reading of the page wins, then no regression of
   a landed rule, then vision, then heuristics, then the reader.
4. Re-measure rather than assume: `target/release/crunch --edition-entry all` and `--assess-entry`, with
   `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium` and `DATA_CRUNCHER_WORDLIST=data/dictionary`.