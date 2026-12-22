# Vision judges what the rules cannot

- **When:** 2026-12-20 18:35 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `6fcf584cf`,
  plus the untracked files listed below
- **Goal of the session:** find the `book.adoc` formatting defects by a vision
  pass — test the chunking rules on a second book (a 19th-century scan) and let
  vision judge what no deterministic rule can see (task `00371`).

## Summary of progress

Done for the experiment itself. The rules were measured on both books with a
suspicion highlighter, and every deterministic defect class holds on both —
the rules are universal, not fitted to one book. What no rule sees is chunk
ordering and the join at line breaks; those belong to the vision pass. The
reader answered the seven questions that define "best form": zero compile
errors and every defect class counted to zero on both books before the chunks
go to the LLM editorial pass. One rule landed in `AGENTS.md`: double-checking
uses the reader's own vision, not Gemma's.

## What was done

Six commits, all after the review-loop note of the same day
(`2026-12-20_0620_the-review-loop-closed-on-the-edition.md`):

- `fc0ecbe34` — filed that note (`00367`).
- `fix: both books convert to PDF cleanly (00367)` — `eaefdf6e5`. A new
  `crates/publish/src/pdf.rs` builds the edition to PDF through typst; fixes in
  `crates/chunk/src/contents.rs` and `headings.rs` so the build runs on both
  books.
- `chore: delete outdated-format archive entries (00367)` — `ae176795f`.
- `fix: suspicion highlighter proves the rules are universal, ordering is
  vision (00371)` — `9e6b59406`. The highlighter
  (`crates/publish/examples/suspicion.rs`) scans both books deterministically;
  the most-suspicious pages are named (Science 104–132, Britannica 14–44 and
  46–100) and Gemma transcribed the first page of each suspect chunk.
- `docs: double-checking uses the reader's own vision, not Gemma's (00371)` —
  `385a4a78c`. The rule landed in `AGENTS.md` → *Vision double-check*.
- `docs: the seven answers — best form is zero defects on two books (00371)` —
  `6fcf584cf`. The reader's answers landed in
  `tasks/01_In_Progress/00371_the_rules_are_tested_on_two_books_and_vision_judges_the_rest.md`.

No task moved between folders; `00371` stays in `01_In_Progress/`.

This note's session also made two corrections, measured against the book:

- The page-side dates figure was wrong in `AGENTS.md` and in `00371`'s
  double-check section (**1779–1812**); the book prints **1779-1831**
  (`archive/Britannica_Volume_7_first_100_pages_7fd0f5e7b5af986a/book.adoc`,
  the Constantine article). Both files corrected.
- `00371`'s `## The verdict` heading was stranded above the reader's answers;
  it now sits over the verdict itself.

## Decisions

- **The reader's vision double-checks; Gemma is the check against the book,
  never the other way round.** Measured: on the Constantine page Gemma read
  1772–1851 where the page prints 1779–1831, and garbled the sentence; the
  reader's own vision read both dates right. Landed in `AGENTS.md`.
- **The rules are universal; ordering and the join are vision's.** The
  suspicion highlighter shows every deterministic class (rule-mark pairing,
  split words, article slips, glued digits) holds on both books. The visible
  Britannica defects are ordering — which article goes where — and the join at
  line breaks (`27 th`, `Wtirttemberg`, `~in~`): the words are there, only the
  join is wrong. Landed in `00371`.
- **Best form is zero defects on both books.** Defect = the fixed list *plus*
  whatever mismatches the author's original PDF, measured by three evidences
  (padlock output, formatted `book.adoc`, vision pass); judged by the reader's
  vision on the most-suspicious pages only (5 of 365, `00326`); re-measured
  only when a rule changes; a defect found is fixed in the rule or, if
  vision-only, left to vision. The handoff gate: the count is zero on both
  books before the chunks go to the LLM editorial pass. The seven answers are
  in `00371`.

## Verification

- `cargo test -q -p publish` — 5 passed; `cargo clippy -q -p publish
  --all-targets` — clean (recorded in `00371`).
- Both books build to PDF: Science 37 957 731 bytes; Britannica first 100
  pages 59 347 bytes (`build_pdf`, recorded in `00371`).
- The suspicion highlighter is deterministic: same input, same counts.
- The page-side dates figure re-measured for this note: the Britannica
  `book.adoc` prints `CONSTANTINE PAVLOVICH (1779-1831)`.
- The 946-test suite figure is from the 06:20 session note — cited, not
  re-measured here.

## Open items / blocked on

- **The two vision-leg classes in `00367`** — the 4 entries whose words no
  heading in the book carries, and the 64 lines beside a picture (caption or
  printed title, decided by the page's layout). The vision pass owns both.
- **Untracked, awaiting a decision:**
  - `archive/Britannica_Volume_7_first_100_pages_7fd0f5e7b5af986a/` — the
    entry derived during this session's experiment; commit it as `00371`'s
    evidence or leave it.
  - `crates/publish/examples/min.rs` — a scratch one-liner with hard-coded
    absolute paths; make it proper or delete it.
  - One `agreement.tsv` left in the David Icke entry (the other eight from the
    06:20 note are gone — committed by their own session or removed).
  - `portable_tools/` — untracked by design.
- Carried and not started: the `00_Pending` collapse (11 → 6), the repack of
  `02_Done` (`scripts/maintenance/repack_done.py`), `AGENTS.md` cut to
  pointers, `00293` step 4, the public mirror with no remote, and `00341`'s
  narrowing so the markdown stays per-section.

## Next steps, in order

1. Run the vision pass over the two remaining classes in `00367`, and record
   what it finds against the **64** and the **4**.
2. Decide the untracked files above — commit the Britannica entry, resolve
   `min.rs`.
3. Take the `00_Pending` collapse and the repack of `02_Done`, both already
   costed.