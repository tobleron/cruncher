# The Edge Carried on Every Page, and the Two Placements That Made It Read

- **When:** 2026-12-26 18:15 (local)
- **Branch / HEAD at close:** `main`, with the third rule's work uncommitted and listed below
- **Goal of the session:** close the definition arm's exposure by carrying the page's own left edge on every page,
  under the reader's condition. Continues [the page prints a line in an edge it repeats](2026-12-26_1700_the-page-prints-a-line-in-an-edge-it-repeats.md).

## Summary of progress

**Landed and measured.** The reader's condition was *"If we carry the edge on every page and that will solve the problem
universally on all PDFs, then approve it."* The carrying is in `crates/extract` — a page whose character baselines and
whose printed lines part company is now paired **by their words**, the way the type leg already pairs runs to lines. The
reading in `crates/chunk/src/panels.rs` then fires on the carried book and **moves nothing**: the artefact comes back
byte-identical to the run with the reading forced off.

**The reach of the carrying: 734 of 734 pages with a text layer** across the six live entries. The one exception is the
encyclopedia with no text layer, **0 of 9** — and the reader's correction of 2026-12-26 is that *"if there is no text
layer it is not processed until OCR is done. So no text layer is not a given"*, so the page's facts are there once OCR
has run. The two Arabic books are unprocessed, so the claim holds on a page with a text layer and **not on every PDF**.

**The second exposed rule landed too.** The case and length bounds now read the page's own line, and **all six entries
come back byte-identical** between the two readings. The measurement put the case tests out of work: **754** of the
**881** places that end mid-word open on a capital and the rule still reaches **1** line, because the book's own
printing refuses the other **753**.

**The third rule is in flight and not landed.** The closing bracket moved off the character and onto the page, and the
page's answer had to become **three-state** because one `bool` was carrying two facts. *Science of Everyday Things*,
Rumi, the encyclopedia's pages **46-65**, the no-text-layer entry and Icke all come back with **0** differing lines;
the encyclopedia's first hundred moves **7**, splitting one sentence at `…by The Sea Lions (1849)` over `and finally by
The Ways of the Hour (1850)`. The route is not located: the instrument printed **279** prose joins and **40** page-seam
joins and neither carries the pair.

## What was done

- `crates/extract/src/engine/read.rs` — `printed_edges`, the edge of every printed line, paired by the words. Commit
  subject below.
- `crates/chunk/src/panels.rs` — the placement: a line is placed **by its own text**, an exact match first and a
  fragment of a printed line second, the cursor moving only on an exact one. Five tests, the two newest from page 31.
- `crates/chunk/src/chunk.rs` — the call site passes the block's lines, the page's printed lines and the edges.
- `crates/chunk/src/halves.rs` — **new leg**, one concern: whether one line of the page carries both halves. Three
  tests, written from page 309's `120 dB` line. `seam::split_word` keeps the page's indent and loses both bounds;
  `seam::completes_a_split_word` takes the page's line and keeps the length bound. Commit `0c32db617`.
- `crates/chunk/src/seam.rs` — the third rule, uncommitted: `closes_a_parenthetical`, the bracket out of
  `ends_on_a_mark`, and `continues` on `Option<bool>`. `CRUNCHER_SEAM_DEBUG` on both join sites.
- `tasks/01_In_Progress/00410_…md` — all three rules recorded, the third with its blocker. **263** lines. The six
  entries' manifests refreshed, `2007987e3`.

## Decisions

- **The page's words and not its position.** `bounded_edges` cannot reconcile a band count with a printed line count on
  most pages, and that is why the edge reached **19 of 365** pages before. The pairing the tree already runs on is the
  words, and an unplaceable line returns no edges rather than a wrong edge.
- **A fragment takes its printed line's edge and does not spend it.** Two columns print on one baseline, so the block's
  line is a fragment of a printed line. Exact-text placement refused **six** entries and grew the book from **608** to
  **614** files; the fragment rule is the same one the extract side already runs.
- **No prompt.** The reader's standing tie-break — the faithful reading of the page wins, no regression of a landed rule.

## Verification

- `cargo test -q -p chunk --lib` — **790 passed, 0 failed** (was **784** at the open of this session). `cargo test -q
  -p extract --lib` — **339 passed, 0 failed, 7 ignored**. `cargo clippy --locked --workspace --all-targets
  -- -D warnings` — **0** lines. `--verify-archive` passes on Rumi and on Icke.
- **Byte-identical** across both readings: **634** marks, **680** headings, **608** derived files, and
  `CENTRIFUGAL`, `ATMOSPHERE`, `CONSERVATION LAWS`, `CALIBRATION` all carry their marks.
- The placement reaches **45 966** of **45 974** block lines; the **8** that do not place are **4** distinct all-caps
  chapter titles, which are headings and not entries.
- The reach, unchanged: *Science of Everyday Things* **593** on a repeated edge and **35** off one, every one of the 35 a
  heading; Icke **1** and **8**, all cover titles; Rumi **0** and **0**.
- **All six entries byte-identical** between the two readings of the seam, and the reader's own place is whole in the
  edition — *much louder than 120 dB: a rock band*. The new reading reaches **1 428** places carried and **4 686**
  refused on the carried book, **22** and **126** on Icke, **0** on Rumi, and the two readings agree on every one.

## Open items / blocked on

- **The third exposed rule — which leg inserts the paragraph break.** The bracket's mark has no other reader in the
  workspace and neither join site sees the pair, so the **7** lines come from somewhere not yet named. Tracked in
  `00410` → *The third exposed rule: the closing bracket, in flight*.
- `00410` steps 5-6: retire the replaced case rules and re-measure the shape census over the six entries.
- The wrapped display line (`00405`), the page range **608 of 608** (`00325`), the composite page on 323 (`03_Postponed/00344`).
- The other five books have not been re-cut with today's fixes.

## Next steps, in order

1. `ls sessions/ | tail -1` — read the newest note before any work.
2. `pgrep -f watch_telegram.sh` — restart the watcher if it is not running.
3. `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium DATA_CRUNCHER_WORDLIST=data/dictionary CRUNCHER_SEAM_DEBUG=1 target/release/crunch --recut-entry Britannica_Volume_7_first_100_pages_7fd0f5e7b5af986a 2>debug.txt` — the **7** lines, and the leg that inserts the break at `…by The Sea Lions (1849)`.
4. `grep -rn 'paragraph_start\|insert_breaks' crates/chunk/src/` — the legs that can put a blank line between the two halves.