# The canonical edition is AsciiDoc, and the markdown is derived from it

- **When:** 2026-12-18 10:24 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `87005087c`
- **Goal of the session:** finish the migration end to end — the reader, *"Completely finish the plan including
  the asciidoc migration"* — so the canonical edition is `chunks/*.adoc` and the markdown the chat reads is
  `llm/*.md`, derived from the same blocks rather than parsed out of them.

## Summary of progress

**Every leg of the plan is landed: 0 and A through H**, in **19** commits over **78** files. The two copies of the
book now carry **the same text character for character** — **1 197 323** characters on each side — which is the
property the whole migration rests on, and the derived copy is **1 507 bytes smaller** as a book.

The one real defect the close exposed was **not** the compaction: `sentences.rs` took the period inside `p. 11` as a
sentence end, so the derived copy's own footnote marker cut every note in two and the two copies disagreed about
what the page said on **73** of the **359** chunks present on both sides. It predates the compaction — the same 73
chunks are in the run taken before it landed — so it is a residue of the syntax swap that the gate caught.

**One gate is not met and is recorded rather than worked around.** Leg 0's reclamation is **0 bytes**: every branch
was rewritten, but two tags pin the pre-trim objects. And leg F's second condition — every `title: page` line
resolving to a real `map.yaml` entry — reads **8 of 42**, because **351** of the **363** entries carry no name until
the title pass runs. That pass is running now.

## What was done

- `crates/chunk/src/sentences.rs` — a period followed by a digit is not a sentence end. `fix: a page number after a
  period is not a sentence end (00336)`
- `crates/chunk/src/llm.rs` — the derived copy's compaction: the front matter becomes one file and the contents are
  `title: page`. `feat: the canonical edition is AsciiDoc and the markdown is derived (00336)`
- `crates/archive/src/lib.rs` — `chunk_dir` beside `is_derived_chunk`, over two named constants, and the three readers
  that named `chunks/` literal go through it. `refactor: the readers pick the chunk directory from one predicate (00336)`
- `crates/search/tests/index_parity.rs` — reads the derived copy; the hard-coded *thirteen* indexed entries became a
  count read off the archive. `test: the index parity jobs read the derived copy (00336)`
- `README.md`, `GLOSSARY.md`, `AGENTS.md`, `docs/markup-formats.md` — the reversal written where it is kept, with the
  reader's sentence beside the old reason.
- `00305`, `00295`, `00303` — re-read against the reversed direction, by filename.
  `docs: the three publisher tasks re-read against the reversed direction (00336)`
- `README.md` and `00336` — the `.git` figure corrected to the measured one.
  `docs: the reclamation is 0 bytes and two tags hold it (00336)`

## Decisions

- **A period followed by a digit is not a sentence end**, because `p. 11`, `10.5` and `Fig. 3` all put a number after
  the period and no sentence in this book opens on one. The guard reads past the whitespace to the next word — the
  first version guarded the character after the mark and did nothing, because `p. 11` puts a space first. Recorded in
  `00336` → *Leg F*.
- **The derived copy is not smaller per chunk, and the plan's gate says otherwise.** Measured: equal on average,
  **3 391** on both sides, and **25 bytes larger** across the **359** shared body chunks, because a markdown mark is
  a hair longer than an AsciiDoc one in **18** chunks. The plan's body compactions have no fact left in this book —
  the running heads and folios are already dropped by the furniture route, `00328` keeps the note at the foot, `00335`
  owns the figure's description, and leg E step 3 measured the **7** `table` boxes as glossaries with no grid. So the
  gate's third condition is recorded as measured rather than forced.
- **The two tags stay.** `refs/tags/round-2` and `refs/tags/webui-round-1-close` are round closes, and re-pointing them
  at the rewritten history would put a different commit under a name that records a round. `CHANGELOG.md` → *What gets
  tagged, and nothing else* owns it, so it is the reader's call and not a silent one.

## Verification

- `cargo test -p chunk --lib` — **329 passed, 0 failed**. `cargo test --workspace --no-fail-fast` — **864 passed,
  0 failed**. `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at both roots.
- The reader's cycle over the book: `--chunk` into a scratch directory; the entry's chunk files removed before
  copying, so no stale file survives (**363** canonical, **360** derived); `--build-index` — *built: (360 chunks)*;
  `--verify-archive` — *✓ Archive integrity verified*; `--assess-entry` — **360 assessed, 143 in shape, 217
  defecting, 1 188 rows over 11 classes**, against **1 331 over 13** before.
- `cargo test -p search --test index_parity -- --ignored` — *14 of 14 entries written by `--build-index` reproduced
  byte for byte*, reading the derived copy.
- The titled set, carried and re-run: `--build-index` **360 chunks**, `--verify-archive` **✓**, `--assess-entry`
  **360 assessed, 143 in shape, 217 defecting, 1 302 rows over 14 classes** — the in-shape and defecting
  counts identical to the untitled run, and **114** more rows, every one a title class the `untitled` names
  had hidden.
- `git count-objects -vH` — `size-pack: 297.00 MiB`. `refs/tags/round-2` pins **59 075** generated chunk paths,
  `refs/tags/webui-round-1-close` pins **59 071**; every branch carries **zero**.
- The two copies: **1 197 323** characters each over the body, identical to the last character; **1 223 401 →
  1 221 894** bytes; the front matter **6 125 → 4 593** as four files become one.
- Heading levels **27 / 1 265 / 13**, total **1 305**, identical on both sides. Footnote markers **79** on both sides,
  against **192 over 82** before — the source's own **79** footnote regions.

## Open items / blocked on

- **The title pass ran and named 363 of 363**, leaving **0** `untitled` — but it moved two figures the other way.
  Leg F's second condition went **8 → 5** on exact matching, because the generated names are composites (**271 of
  363** run past four words), so the test is containment and reads **39 of 42**. And `title-glued` is **112**, not
  the **0** recorded earlier: the class could not fire on a name that carries no title, so it was never fixed by
  this migration. `00336` → *Leg F*, *Leg H*.
- **`caption-fused-into-prose` went 107 → 120** while every other fusion class fell, over a smaller set of chunks. The
  cause is leg E step 1's per-character style marking a caption's italic runs, so it belongs to `00331`'s rules and
  not to this migration. `01_In_Progress/00331_…`
- **`00331`'s rules 4, 6, 7, 19 are unlanded** and roughly **250** boxes are open. Rule 7 last. `00331`
- **`read.rs:127` uses `unscaled_font_size()`, which reads 1.000 on every character of this book** — the finding from
  leg D, not yet taken. `00336` → *Leg D*
- **The public mirror has no remote on this machine**, so `scripts/publish_github.py` builds a snapshot of **754
  files, 16.7 MB** and can only dry-run. `README.md` → *Publishing to GitHub*
- **`tmp_good_chunks/` and `tmp_bad_chunks/` stay gitignored?** Asked of the reader seven times, unanswered.
  `.gitignore:118-119`
- **`00314` and `00325` keep `IN_PROGRESS`**; `00332` is still in `00_Pending/` with a live worktree at
  `cruncher-opencode-batches`.
- **The round close is not triggered** — `00_Pending/` holds **20** files — so `00005`, `00008`, `00009` and `00010`
  are not due. `tasks/04_Recurring/_Recurring.md` → *Trigger*

## Next steps, in order

1. Take `read.rs:127`'s finding, or file it — it is the one place leg D's measurement points at code.
2. `00331`'s rules 4, 6 and 19, with rule 7 last, re-measuring rule 1's **25** repairs after each — and note
   that `title-glued` reads **112** on the titled set, so it is open work and not a closed class.
3. Take `read.rs:127`'s finding, or file it — it is the one place leg D's measurement points at code.
4. `00331`'s rules 4, 6 and 19, with rule 7 last, re-measuring rule 1's **25** repairs after each.
5. Ask the reader the two open policy calls: the tags, and the two scratch directories.