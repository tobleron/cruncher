# An Entry's Own Chapters Are Cut Again In Place

**Priority:** 00360
**Back in the queue:** 2026-12-19 — moved out of `01_In_Progress/` on the reader's instruction, because the file carries no stage marker. The status line below is left as it was: the work this file records is not lost, and only the folder changed.

**Status:** IN_PROGRESS — 2026-12-19. The reader chose this route over two others when a straight re-run did not
return the book under review: *"Re-cut the 31 chapters in place."*
**Stage:** chunk
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**A fix in the writer reaches the edition without re-deriving where the book's chapters begin** — so a defect the
reader names in the AsciiDoc can be closed on the book they are reviewing, and not on a different book.

## Context

**The reader's four defects** (`00341`, 2026-12-19) were fixed in the writer, and the fourth — a title the column
wrapped across two lines — is landed and measured. But the fix cannot reach the edition without cutting the
chapters it acts on, and re-deriving the structure does not return the same chapters.

**Three answers to one question, measured 2026-12-19** on *Science of Everyday Things, Volume 2*:

| Route | Chapters |
| --- | --- |
| The entry under review | **31** |
| The outline route on today's tree | **1** |
| The reference implementation | **350** |

**Why the outline route returns one.** The book's own table of contents carries two destinations — `Front matter`
at page 1 and `INTRODUCTION` at page 5 — and both fall inside the front matter, so the front merge takes them and
nothing is left for the body. `outline_is_usable` accepts a two-entry outline whose opening entry is short, which
is the reading `00314` measured at *"2 -> 1001 entries"* for a different book: that one's opening entry ran 612
pages and 61 % of the book, and this one's runs three.

**The chapters are not in git**, so the run that produced the 31 cannot be recovered from history —
`archive/*/chunks/` is gitignored and the entry carries `cksum` and `integrity.json` only.

**The capability, as landed** (`66796d3a0`): `crunch --recut-entry NAME` reads the entry's `map.yaml` through the
same reading `--assemble-entry` and `--summarize-entry` take, and rewrites `chunks/` and `llm/` in the entry. Both
renderings come from `chunk::recut`, which takes the entries the map already records and runs the carried-tail
merge on both legs, so the two copies keep merging the same seams.

## Steps

1. **Take the entry's own page ranges as the structure** and cut both renderings over them — landed.
2. **Re-cut the entry the reader is reviewing** and assemble the book — landed, and both copies are on the reader's
   desktop with their own markers.
3. **Account for the chapter loss** — 30 canonical against 31 in the map. One carried-tail merge folds a chapter
   into the passage before it, and the merged file carries the passage's name.
4. **Account for the heading loss** — 987 against 1 279 — measured 2026-12-19: one class is repaired (**25 → 0**
   running-head duplicates), glued titles survive (**20** heading lines carry a body), and the rest is unexplained
   because the older chapters are gone.
5. **Re-measure the defect class after the re-cut** and report the figure — done for the split title, **34 → 0**.

## Verification

- **The reader's defect class is closed**, measured over the whole archive rather than on one book: **34 → 0** split
  titles over **132** canonical files, and the reader's own title reads `= AMERICA AND CHINA: FRAME OF REFERENCE IN
  PRACTICE` whole, on its own line, with the body under it.
- **The chapter count agrees with the map**, or the difference is named. Today it does not: **30** against **31**.
- **The heading count is accounted for.** Today it is **partly**: **987** against **1 279**, and the measured shape
  above repairs one class — the running-head duplicates, **25 → 0** — while **20** heading lines still carry a body
  and the longest runs **2 404** characters. The remaining difference needs the older book, which no longer exists.
- **The re-cut is reproducible** — a second run over the same entry returns the same files, which is what keeps the
  reader's remarks pointing at the same place across cycles.

## The heading figure, measured 2026-12-19

**The reader took *measure first* over filing a claim**, so the two figures were taken apart rather than smoothed.
The measurements are on the assembled book in the reader's hands, and each has its rule beside it.

| Measurement | Figure | The rule it was taken by |
| --- | --- | --- |
| Heading lines in the re-cut book | **987** | Every line opening with `=` and a space |
| Distinct heading texts | **586** | |
| Exact duplicate copies | **401** | A text printed more than once, counted as the extra copies |
| Stacked pairs — a title as running head and as its own heading | **0** | The same text on consecutive headings, any level |
| Heading lines carrying a body | **20** | The text ends a sentence and continues |
| Longest heading line | **2 404** characters | |

**What this says, and what it does not.**

- **The running-head duplicates are repaired**: `00326` measured **25** of that shape over **363** chunks and the
  re-cut book carries **0**. That is a measured difference between two measurements of the same class.
- **The 401 duplicate copies are the book's own form, not a defect.** The repeated texts are glossary terms —
  `FREQUENCY` ×13, `KINETIC ENERGY` ×11, `HERTZ` ×11, `INERTIA` ×10, `MASS` ×10 — printed once per chapter's own
  glossary. `00326` makes the same point about capitals: *the book prints 1 125 of 1 346 section headings in
  capitals, which is the page's own form and not a defect of a name*.
- **Glued titles survive the re-cut**: **20** heading lines carry a body and the longest runs **2 404** characters, so
  a title with a paragraph fused to it is still in the edition. `00326`'s `title-glued` class read **124** over 363
  chunks and has not been re-measured on this book.
- **The 292 is not decomposable from this tree.** The chapters the older figure was taken on are gitignored and the
  re-cut overwrote them, and the superseded copy of the entry carries `cksum`, `integrity.json` and
  `supersession.json` — no chapters. So *"the smaller count is a repair of duplicated headings"* is **partly true and
  partly unexplained**, and finishing it needs the older book, which no longer exists.

**What would finish it.** Re-cutting the same entry before the writer changes and counting the same way, so the two
figures come from two runs of one route rather than from a book and a book. That is a capability the re-cut already
has, and it costs one run.

## Open questions for the reader

1. **Is a merged chapter acceptable, or must one chapter stay one file?** The merge is the reader's own rule from
   `00336` — two chunks over one passage are one chunk — and it is what takes the count to 30.
2. **Does the heading loss matter to the reader's review**, or is the smaller count a repair of duplicated headings
   the older book carried? **Measured 2026-12-19, above**: partly a repair — the running-head duplicates went **25 →
   0** — and partly unexplained, because the older chapters are gone and the 292 cannot be taken apart. Glued titles
   survive it (**20** heading lines carry a body, the longest **2 404** characters), so `00326`'s **124** has not been
   repaired on this book either.
3. **Should the structure question be settled separately?** The outline route returns one chapter for this book,
   which is a standing rule with a measured counter-example, and `00314` owns the two-bookmark case.

## Notes

- **A defect is troubleshooting and not a task** (`tasks/_Tasks.md` → *Creating a Task*, step 4) — this is a task
  because the re-cut is a capability the reader asked for, and the four defects are not.
- **`00341` is the task the four defects belong to**; this one is the route that lets them reach the edition.
- **Topics are not carried by the re-cut**, and no live entry has any to lose — measured over the five entries that
  hold chapters, none carries a `topics` key. `00339` step 2's subdivision is written by `--chunk`.
