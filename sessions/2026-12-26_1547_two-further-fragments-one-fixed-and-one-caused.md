# Two Further Fragments: One Fixed, One Caused

- **When:** 2026-12-26 15:47 (local)
- **Branch / HEAD at close:** `main` at `7640798f0`
- **Goal of the session:** the reader pasted two fragments from the edition and asked whether they can be prevented.
  Continues [the join session](2026-12-26_1500_a-word-split-in-half-is-rejoined-not-read-as-a-term.md), which is the
  same day's earlier work.

## Summary of progress

**One of the two is fixed and the other is caused.** The first — `A period (represented by the symbol T)` over `is the
amount` — is one sentence printed as two paragraphs, and a closing bracket was holding them apart. It now reads as the
page prints it, and **the break count moved for the first time**: 42 → 40 on the reference book, 135 → 133 over the six.
The second — `FREQUENCY RANGE OF` — is **inherited from the entry's own map**: the page route reads the place correctly
and the re-cut takes the map as the structure it cuts over, so the head was left in the body and the tail became a
heading. Nothing is landed for it, and the prevention is named.

## What was done

- `crates/chunk/src/seam.rs` — `ends_on_a_mark` accepts `)` and `]`, so a parenthetical carries the sentence on; the
  full stop still ends. Commit `7640798f0`.
- `tasks/01_In_Progress/00405_…md` — both places written up with the measurements, the route-against-entry table and the
  named owner for the second.

## Decisions

- **The bracket, not the full stop.** `00015` landed that a full stop ends a thought, so the widening stops at brackets
  and does not touch that reading.
- **The second fragment is recorded, not patched.** The fragment is in `map.yaml`, and `--recut-entry` takes the map as
  the fact (task `00360`), so a change in the page reading cannot reach it. Landing something in the page leg would have
  been a patch on the wrong layer.
- **No prompt.** The reader's standing tie-break — the faithful reading of the page wins, no regression of a landed rule.

## Verification

- `cargo test -q -p chunk --lib` — **781 passed, 0 failed**. `cargo clippy --locked --workspace --all-targets -- -D
  warnings` — clean.
- On the artefact: the page's own sentence **1** occurrence, `A period (represented by the symbol T)` alone on a line
  **0**. `_python_scripts/quality/paragraph_breaks.py` — **40** on the reference book, **133** over six.
- No regression: short all-caps entries **171**, orphan headings **27**, edition shapes **745** library-wide, derived
  files **608**. `--verify-archive` passes; `book.epub` **40 108 398** bytes.
- `crates/chunk/examples/route.rs -- --pages 333-346` — both places correct on the route, which is what localised the
  second defect to the map rather than the page.

## Open items / blocked on

- **The wrapped display line** — the prevention is that a display line is taken whole or not at all, in the structure
  leg (`structure_for` and the `outline_headings` it writes). Tracked in `00405`; the family is `paragraph-ends-on-a-word`
  **123** with **3** wrapped heads.
- **Criterion 2's bars** — **40** against **31** and **133** against **109**, so neither end is met.
- The page range (`page-range-absent`, `00325`) and the composite page on 323 (`03_Postponed/00344`).

## Next steps, in order

1. `ls tasks/00_Pending/ | head -5` — the next task with the reader.
2. `pgrep -f watch_telegram.sh` — restart the watcher if it is not running.
3. `cargo run -q -p chunk --release --example route -- --pages 333-346` — the instrument that localised the second
   defect, with `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium` and `DATA_CRUNCHER_WORDLIST=data/dictionary`.
4. `target/release/crunch --assess-entry <entry>` — re-measure the defect classes after any further cut.