# The queue was worked from the top, and the largest rule was removed

**Started:** 2026-12-25 19:23 (EET) — **Ended:** 20:06
**Goal:** *Complete all tasks* — the reader's queue, worked unattended, no prompting.
**Commits:** `b3ab62fda`, `de3299180`, `b0a699ddf`, `9563e63ef`, `ea5080593`, `5bf08aada`, `dce7e261e`, `b6ae9d53d`, `3b0ef78ea`, `2431e17c5`

## What the reader asked for

*Complete all tasks*, over the standing goal in `docs/plan-2026-12-25-autonomous.md`. The reader is on Telegram, the
goal was set unattended, so every choice was taken and written down here rather than asked.

## What landed

**`00406` closed.** The two chunk folders are named for what they carry — `chunks_adoc/` canonical, `chunks_md/`
derived — verified over **115** files rewritten, **12** folders in **6** live entries moved, **13** oracle captures,
**39** superseded entries and **7** manifests rewritten.

**`00373` closed and measured.** A run whose lines but the last carry no terminal mark is one thing the page wrapped;
one whose non-final lines close is a list. That is the page's own answer and it needed no dictionary. On *Who Really
Rules the World*: printed rows **412 → 142**, and the reader's own caption now reads whole on one line — *COEFFICIENT
OF FRICTION:: A figure, constant for a particular pair of surfaces in contact…* The flag count rose **156 → 163**,
because a joined line is longer and the cut rule sees more of its own.

**`00304` step 4 measured.** The whole model sequence ran end to end on the smallest book, **9** pages, all image-only:
classify **0 s**, the reading leg **1 m 20 s**, the text model loaded **once** and priced **5 m** over **0** chapters —
a book with no text layer has nothing for the chapter leg to cut. Measured **473 s** against **5 m 17 s** priced, and
**0** pages left in the queue. The gap is a summing defect on this shape and is recorded, not chased.

**`00409` — the vision leg and the rule that fell out.** Three defects were in the leg itself, all measured: the
confirmations ran at **page 0** because the map carries one entry with no title and the chapters are
`00000_untitled.adoc`; four passes came back **HTTP 500** because the endpoint holds a text-only model; and the
model's own name never resolved because the endpoint lists it under `name` with no `id`. All three are fixed — the
position carries a book whose entries carry no titles, the capability is read **before** a pass is spent, and both
answer shapes are read. The report now carries the line's own end beside its head, and reports three states — answered,
spent and failed, never cut — where **4 × HTTP 500** had read as four answers.

**The largest shape was a false positive.** `run-on` was a length bar: **503** lines past **1 200** characters, and
**480** of them ordinary paragraphs, because the assembled edition writes one paragraph per line. The base model's own
longest line is **91** characters — it wraps. The rule now reads the semicolon-separated run a printed page sets as a
list, the reader's own index: **500 → 23**, and the six books **1 360 → 879**.

## Decisions taken unattended

- **A rule was removed rather than refined.** The reader asked for trial and error until the output is perfect; the
  first refinement of the largest family was to find it measured the edition's own form. Recorded in `00409`.
- **The vision leg stops before spending a pass on a model that cannot read one**, the `00282` rule applied to the
  reader: an unbound clone is told which variable would have prevented it rather than quietly running something else.
- **The caption's page is searched inside the chapter's own range** and not taken from its head, because the caption
  sat four pages into its chapter.
- **The run's work directory is ignored** (`data/output/*.phases/`) — regenerable by one command, like the derived
  reports above it.

## Verified

**197 + 178 + 756 + 24** Rust tests pass, **270** Python tests pass with **2** skipped, clippy clean at both roots with
`-D warnings`. `--edition-entry all` re-measured after the change: **879** over six entries.

## Left

- **The endpoint holds a text-only model**, so no vision pass can answer until the reader loads one on `:8080`. The
  leg, the seven questions and the capability read are built and tested; nothing else is missing.
- **`00326` is the next in the queue** — 18 pending, 5 in progress. Its Round 5 has three owners: the display title on
  the composite page, the wrapped pair to `00324`'s join (**4** of **6**), and the running head to the page's own
  readings.
- **`sentence-cut` at 376** still carries verse and quoted lines the verse flag does not catch, and **`glued-word` at
  180** is genuine. Those two are the remaining work on the shape rule.