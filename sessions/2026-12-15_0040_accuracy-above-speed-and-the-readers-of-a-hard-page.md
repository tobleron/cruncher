# Accuracy Above Speed, and the Readers of a Hard Page

- **When:** 2026-12-15 00:40 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `24a9c643`
- **Goal of the session:** take the reader's three corrections to the finished-book plan — the chat is not
  mechanical, time is not the constraint, and a figure is read by more than one model — and put them into
  `Objectives.md` and the queue. Continues `sessions/2026-12-15_0015_the-tree-audit-lands-and-the-finished-book-is-filed.md`.

## Summary of progress

`Objectives.md` gained a section, *Accuracy above speed — time is not the issue*, and the finished-book list now
carries the verification leg and the three readers of a figure. The chat's principle was rewritten: the model
writes the answer and it is accurate because it knows where its assumptions come from. Thirteen tasks were filed
(`00261`–`00268`, plus revisions to `00253`, `00254`, `00255`, `00258`) and `00064` — Granite Docling, the model
that reads a page's structure and every picture's caption — returned from `03_Postponed/` to `00_Pending/`, its
precondition (`00063`) having landed. The queue now holds **17 tasks**.

## What was done

- `docs: accuracy is above speed, and the readers of a hard page are routed by the pipeline (00253-00268)` —
  `24a9c643`. `Objectives.md`; `00253`, `00254`, `00255`, `00258` revised; `00261`–`00268` filed; `00064` moved.
- The estimate is grounded in the stress measurement rather than in file size: **9 s a page for a 72 ppi blur**
  (`00252`: 1 569 s over 169 pages) against **105 s for 39 883 pages** with a text layer.

## Decisions

- **Time is a feature, not a tolerance.** The app calculates a job's duration before it starts (`00261`) and the
  jobs panel keeps saying it; the short books run beside the long ones (`00265`); the finished edition is cached
  so a second question never re-scans.
- **A figure has three readers** — Granite Docling for structure and captions, the endpoint's vision for what it
  cannot resolve, and the vector redraw for a graph better redrawn than photographed (`00263`) — and the choice
  is programmatic, per page class, with no reader input at runtime (`00264`).
- **Every hard page is read back by vision** (`00262`), and the edition is scored against the original with a
  written bar (`00268`), so "perfect" is a number.
- **The model is the one the finished pipeline runs on**: the small local model for development, **qwen4 35B A3B
  with vision on rubox** eventually; a laptop-class vision model of comparable capability is a later stage.
- **`00064` returned to the queue** on its own rule — the precondition is met, and `_Tasks.md` → *Postponing* says
  it moves back. Its `00064` prefix sorts it ahead of the `00253`–`00268` range, so the reader's ordering choice
  is whether Docling runs first or after the scripted pipeline.

## Verification

- `tasks/00_Pending/` holds **17** files; `tasks/01_In_Progress/` is empty; `tasks/03_Postponed/` holds 9.
- `git status --porcelain` clean at `24a9c643`.

## Open items / blocked on

- **`00253`** — the scripted run over a hard book; nothing blocks it and it is the next move.
- **`00255`** — the reader's decision on which model reads which page class comes out of its measurement.
- **`02_Done/` holds 26 loose files** against the newest-20 rule — recurring `00005` at the round close.

## Next steps, in order

1. `00253_a_scripted_pipeline_over_a_hard_book.md` — open it, take the blurred scan first, and report what each
   stage loses.
2. `00264_the_pipeline_routes_which_model_reads_a_page.md` — the routing rule, once `00255` has measured the legs.
3. `00261_how_long_will_this_book_take.md` — the estimate, calibrated against `00252`'s measured seconds.
4. The round close: recurring `00005` repacks `02_Done/`, and the mirror script publishes it.