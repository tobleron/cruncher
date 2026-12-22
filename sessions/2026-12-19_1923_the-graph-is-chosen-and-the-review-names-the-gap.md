# The Graph Is Chosen, and the Review Names the Gap It Would Close

- **When:** 2026-12-19 19:23 (local)
- **Branch / HEAD at close:** `worktree-resume-pending-queue` at `f0e4cbe7b`
- **Goal of the session:** finish the reader's questioning of the project — the rounds left open after
  [`2026-12-19_1718_the-seventeen-answers-and-the-graph-task.md`](2026-12-19_1718_the-seventeen-answers-and-the-graph-task.md)
  — and run the AsciiDoc review the reader asked for.

## Summary of progress

**Done.** The retrieval question is settled: the reader chose the concept graph **with the word-frequency ranking
inside it** as one measured edge weight, so one artefact stands and the two retrievals are not both kept. Rounds four
and five answered 20 questions across five task files, and four tasks were filed from the answers. The AsciiDoc review
ran over the whole archive and found the gap the graph would close: **91 of 133** canonical chapters carry no heading,
because the naming pass has never run over three books — and those books' entries carry a generated-title flag over an
empty title. The reader then decided the policy (the model generates chapter **and subtitle** names) and deferred the
stage, because other model passes are undecided.

## What was done

- `00343` extended with rounds four and five; `00346`, `00349`, `00350`, `00351` carry the answers in their own files.
- **Filed:** `00348_a_chapter_carries_no_heading_where_the_outline_has_no_title.md`,
  `00349_the_chunks_are_compacted_to_fit_the_context_window_available.md`,
  `00350_the_mindmap_is_drawn_from_the_graphs_tags_and_frequencies.md`,
  `00351_the_depth_of_a_question_sets_the_traversal_and_the_output_length.md`.
- `crates/chunk/tests/parse_back.rs` — the assertion now covers the files that carry a heading and reports the
  headingless count, because a file with no heading has no doctitle to read back.
- `AGENTS.md` — `asciidoc-parser` adopted **for review only**, a dev-dependency, so *"no parser is in the pipeline"*
  stands. `Objectives.md` item 2 — a chapter the outline leaves unnamed still carries a heading.
- Commits: `6359c1cbe`, `6845e6883`, `9db376fff`, `37c776ef6`, `5335290c0`, `a4db714d2`, `f0e4cbe7b`.

## Decisions

All of them land in their task files with the reader's words quoted; this list points.

- **The graph, with the ranking inside it** — one artefact, and the exact-term strength is not lost.
- **Embeddings** for semantic proximity, over co-occurrence and over the model scoring each pair.
- **No path found is answered from summaries plus the model's own knowledge, and the improvisation is marked.**
- **The keypoint set is upgraded, not retired** — 50 to 100 keys does not hold for a short document or for the Bible;
  the list stays as something the reader explores and goes deeper into.
- **The graph pre-calculates which chunks a concept point needs; the fitting is per question**, verbatim before lossy,
  in relevance order (`00349`).
- **The graph replaces the two retrieval bounds**, and the depth of a question — a **count** of what its answer needs,
  decided by the model through that measurable technique — sets both the traversal and the output length (`00351`).
- **The budget is the connected window when known and at least the floor**, so neither standing rule breaks.
- **The naming pass is not run and not costed**; the policy covers subtitles as well as chapters, and the stage waits
  on `00304` and `00335`.
- **The canonical edition carries a generated name marked as an addition.**
- **The mindmap returns** — chapters outside, topics inside, per book with a chapter slice.
- **The reader's working rule changed**: tests and costed runs happen when asked, not as standing verification. Saved
  to memory as `tests-only-when-asked`.

## Verification

- `cargo test --offline -p chunk --test parse_back -- --ignored --nocapture` — **first run FAILED** on
  `titles_read == chunks`, printing *"133 of 133 canonical chunks parse; 42 carry their title, 133 keep every
  footnote; 133 keep every picture … 3 carry a warning"*. After the assertion was scoped: **ok**, printing *"133 of
  133 … 42 carry their title, 91 carry no heading at all … 3 carry a warning"*.
- `awk` over the first line of every canonical file: **42** open with a level-1 heading, **0** with any other `=`,
  **91** not a heading, of **133**. Per entry: Rumi **0/19**, Spinoza **1/60**, Sacred Geometry **1/14**, The Deep Self
  **9/9**, *Science of Everyday Things* **31/31**.
- `map.yaml`: Rumi's **19** entries all hold `title: ''` under `title_generated: true`; the book with real titles
  carries `title: Front matter` and `title: GENERAL CONCEPTS` with no generated flag.
- `cargo test --offline --workspace --no-fail-fast` → **1 112 passed, 0 failed, 51 ignored**.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at **both** roots.
- **Not run** for the document-only commits, on the reader's rule of 2026-12-19.

## Open items / blocked on

- **10 questions still open** — `00348` four, `00350` two, `00351` two, `00346` one, `00349` one. The blocking one is
  the naming pass's place in the sequence of model passes, which the reader deferred knowingly.
- **The reader's own defect remarks** are coming — *"a task per defect"* — over the latest AsciiDoc and markdown.
- Carried, not started: `00293` step 4 (the summary edition has no command, so `00316` waits); the derived copy losing
  **2 085** words at the subdivision (`00339`); `scripts/maintenance/repack_done.py` overdue; the Telegram notice
  timing out (`curl: (28)`); the public mirror publishes at a round close.

## Next steps, in order

1. Take the reader's defect remarks as one task each, into `tasks/00_Pending/`.
2. Put the naming pass's stage to the reader once `00304`'s sequence has a shape, since `00335` is one of its passes.
3. Build the graph (`00343`) — it is upstream of nothing else in the queue except `00348`, whose names it needs.
4. Re-run the review after any chapter change and report the headingless figure as measured.