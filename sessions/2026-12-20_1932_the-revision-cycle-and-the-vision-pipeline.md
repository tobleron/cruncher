# The revision cycle starts, and the vision pipeline is the guide

- **When:** 2026-12-20 19:32 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `372ca2674`,
  plus the task moves and this note (committed with it)
- **Goal of the session:** restart the revision cycle on the Science book,
  guided by the vision-pipeline flow chart, and tidy the task folders so one
  task is active.

## Summary of progress

The flow chart was found — in the last session's transcript, not in a file —
and it is the per-chunk pipeline the cycle follows. The plan is written down
here: run the pipeline over the book's **31 chunks** from chunk 1, time each
chunk's image step against a **45-second stop**, and open `book.adoc` at the
end. The task folders are tidy: the revision task is the one in-progress task
and the rest are back in pending. The cycle itself has **not** started — it is
planned and waiting for the go-ahead.

## The plan

The book is already cut into **31 chunks** (measured). The cycle revises each
one through the pipeline below, in order, saving each before the next. The
front estimate from the last session is **~20 s per chunk, ~10 minutes** for
all 31.

**The guard:** if one chunk's image step — rendering its page and reading it —
runs past **45 seconds**, the cycle stops there and reports.

At the end the 31 saved chunks are assembled into a new `book.adoc`, and it is
opened for the reader.

## The pipeline flow (per chunk)

```
the chunk's PDF page
        │
        ▼
layout model — what is a title, what is body
        │
        ▼
the chunk's text as extracted
        │
        ▼
suspicion pass — flag split words, cut-off dates,
lowercase starts
        │
        ▼
vision — read the page, keep every sentence whole
        │
        ▼
reformat — join split words, repair dates, treat a
capitalised name as the sentence's opening, not a heading
        │
        ▼
double-check — dates, names, order against the page
        │
        ▼
save the chunk, final form
```

This is the flow chart the reader asked for, drawn in the last session in
answer to *"give me the suggestion of the new pipeline of re-formatting … In
ascii graphics flow chart"* (found in that session's transcript).

## What was done

- **Found the flow chart.** It is not in a file; it is in the last session's
  transcript (`cad838bc…`), the ASCII pipeline the reader requested. It carries
  the vision pass and the double-check, which is what distinguished it from the
  other diagram.
- **Wrote the plan** (above): the cycle over 31 chunks, the 45-second guard,
  and the `book.adoc` opened at the end.
- **Tidied the task folders:**
  - `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` moved
    `00_Pending/` → `01_In_Progress/`. It is the task the revision cycle runs
    under — it owns the review loop the last session cycled, and the two
    vision-only classes (the 4 orphan entries and the 64 caption lines) the
    vision pass addresses.
  - `00336_the_canonical_edition_is_asciidoc_and_the_markdown_is_derived.md`
    and `00371_the_rules_are_tested_on_two_books_and_vision_judges_the_rest.md`
    moved `01_In_Progress/` → `00_Pending/`, so one task is active.

## Decisions

- **The revision cycle's task is `00367`.** It is the task the cycle and the
  vision pass run over (the last session's note names the vision pass over
  00367's two remaining classes). Alternatives considered and not taken:
  `00326` perfects the chunks and carries the vision routing, and `00371` is
  the vision-judges experiment — both stay in pending. If the reader meant one
  of those as the active task, it is a one-move correction.
- **One task active at a time.** `01_In_Progress/` holds `00367` alone; the
  rest are in `00_Pending/` (17 files).

## Verification

- **31 chunks** measured: `ls archive/Science_of_Everyday_Things_…/chunks/`.
- **Folders after the moves:** `01_In_Progress/` = 1 file (`00367`);
  `00_Pending/` = 17 files.
- The flow chart was located in the last session's transcript, in the assistant
  reply to the reader's request for an ASCII flow chart of the re-formatting
  pipeline.

## Open items / blocked on

- **The cycle has not started.** It waits on the go-ahead; the first move is
  chunk 1.
- **Who reads the page is not settled.** The flow chart says "my eyes"; the
  last session used Gemma on `:8080` (it is up). The reader can pick which
  vision runs the read and the double-check.
- **The reader's untracked files** — the Britannica first-100-pages archive
  entry, `crates/publish/examples/min.rs`, one `agreement.tsv` — still await a
  decision (commit or delete).
- Carried and not started: the `00_Pending` collapse, the repack of `02_Done`,
  `AGENTS.md` cut to pointers, `00293` step 4, the public mirror with no
  remote, and `00341`'s narrowing.

## Next steps, in order

1. On the go-ahead, start the cycle at **chunk 1** of the Science book; run the
   pipeline above over each of the 31 chunks; time each chunk's image step
   against **45 s** and stop if any runs past it.
2. When all 31 are saved, assemble `book.adoc` and **open it** for the reader.
3. Resolve the untracked files above.