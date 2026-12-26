# The heuristics leg is queued, and the page's own type is the answer

- **When:** 2026-12-26 00:15 (local)
- **Branch / HEAD at close:** `main` at `333d11483`
- **Goal of the session:** *Complete all tasks* and *Fix them all* — the reader's queue worked
  unattended — plus the reader's method question: are the heuristics primitive, and is a rule
  per defect the wrong shape?

## Summary of progress

The method question is answered by the tree's own numbers, and the work is filed as
`00410_Stage3_structure_the_page_s_own_layout_and_type_decide_what_an_element_is.md`. Along the
way the title leg came back out of prose, the picture leg's seal was found to be a missing
read rather than a missing module, and the check leg's `all` reading was fixed. Every suite is
green and both roots lint clean.

## What was done

- **`00410` filed** (stage 3 — structure, `00_Pending/`): one algorithm reading layout, text and
  geometry together to assign every line its element. Detail in the task file.
- **Titles come back as headings** (`00362`): the promotion is a second arm beside the cap, run at
  `classify`'s one return point with the write pass widened to match. Measured: **401** title-shaped
  lines were held as prose, **90** in the band; with the opening-capitals guard **37** promoted and
  **90** held.
- **The picture leg's seal opened** (`00404`): the modules are wired — the defect was that the mark
  was read for its presence and never its content. The mark now carries the route's revision and the
  gate reads it, so the three marks on disk, naming no route, all re-open.
- **`--check-entry all` and the re-cut's language** (`00361`): the flag resolved `all` as an entry
  name; the re-cut now writes `analysis.json` itself. All six live entries read `en keys 5`.

## Decisions

- **The heading rule is rebuilt on the page's typography and case is demoted to a fallback** — the
  reader's own choice, recorded in `00410`'s Context. The measured fact behind it: the reader's title
  prints at **12.0** against a **10.0** body and both captions at **8.0**, so the page already prints
  the distinction the case bars stand in for.
- **The ordering is the defect, not the signal.** `classify` decides what a line is from letters and
  only afterwards do the size legs read the page — for a level, never for the element.
- **The revision is a number in the record and not a second file** — the entry keeps one artefact and
  the reader can read what route sealed it.
- **A mark naming no route re-opens the leg**, on the `00282` rule applied to the reader: a stale claim
  is reported rather than trusted.

## Verification

- `cargo test -p chunk --lib` **765 passed / 0 failed**; `cargo test -p editorial --lib` **181 / 0**;
  `cargo test -p cli --bins` **201 passed / 0 failed** in **6.90 s**.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at the pipeline root and at
  `ui/`, **0** lines. Three defects came out of it, one per run: a `chain` suggestion, two slice
  mismatches at `edition_shape.rs`'s `content_after` call sites, and an unused constant that the new
  read closed.
- `--check-entry` on the no-text-layer Britannica: **9** chapters checked, **7** named defects, **59**
  held open for want of a page mark, in **2 m 41 s**.

## Open items / blocked on

- **The endpoint holds a text-only model**, so `--confirm-entry` stops before spending a pass; the two
  Britannica pages stay `unresolved`.
- **The picture leg cannot re-run yet**: the masters are gone (**96** and **57** webp, no PNG), so a
  re-plate from `original.pdf` is a precondition. `book.pdf` is older than `book.adoc`.
- **`00361` step 1** — the repaired scan — has no artefact beside `original.pdf`.
- The typography rewrite itself has not started; the measurements exist on both sides and no Rust rule
  reads them yet.

## Next steps, in order

1. `cargo test --workspace` and `cargo clippy --locked --workspace --all-targets -- -D warnings` at both
   roots, to confirm the four commits are green together.
2. Start `00410` step 2: read a page's body size, every line's size and its neighbours once, in
   `crates/chunk`, before `headings::classify` runs — `.tmp/page_facts.py` is the reference for the
   facts and `.tmp/probe_sizes.py` for the join.
3. Re-run the picture leg on one entry after re-plating its masters from `original.pdf`, and count the
   green pixels again with `.tmp/green_edge.py`.
4. Then `00362`, whose two case guards `00410` retires.