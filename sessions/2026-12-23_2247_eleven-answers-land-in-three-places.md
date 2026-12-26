# Eleven answers land in three places

- **When:** 2026-12-23 22:47 (local)
- **Branch / HEAD at close:** `main` at `6cc525cba`
- **Goal of the session:** answer the reader's questions about the restoration pipeline from measured evidence, take
  the eleven decisions that resolved the conflicts those answers exposed, and land them.

## Summary of progress

**Done.** A Q&A session ran first — the reader asked, the agent answered from the measured record, and no work began
until the reader said to start. Three conflicts were named: where the reader's own eyes sit, which gate opens a model
pass, and how the word gap gets explained. A grilling round took **eleven** decisions and left the frontier at **0**.
All eleven landed in **three places** each — the standard, the task, and the superseded statement naming its successor
— on the reader's own choice. Four tasks were filed for the work the answers opened.

## What was done

- `31863d85c` — the landing. `docs/base_book_rules.md` gained *When a model pass runs* and *Who reads the page*, the
  per-element bar, the crop's fallback, and the gap reading. `docs/base_book_rules.json` moved to schema **3** with
  **27** rules, all unique and parsing. `AGENTS.md` → *Vision double-check* states where the eyes sit. `00371` names
  the standard as the successor for both of its reversed lines.
- `6cc525cba` — the filing. `00396` (the classifiers tested against the page), `00397` (the per-element confidence),
  `00398` (the crop and the automatic pass), `00399` (the gap read from the original pages).
- `tasks/01_In_Progress/00394_ebook_base_standard.md` carries all eleven in a table, with what each closes.

## Decisions

- **The reader's eyes move after publication**, to the finished editions, with a sample of **5** of **365** kept
  **before**. The sample survives on a measurement: the model's read-back returned **0 agreeing** pages out of **19**
  and out of **70**, and the reader's own vision read **1779–1831** where the model read **1772–1851**.
- **The suspicion count stops deciding what runs.** Two gates open a pass — the classification not applying to an
  element, or that element's confidence under **0.90** — and when one opens the pass **runs**, on a crop of the exact
  place. The highlighter stays as a review aid.
- **The gate's combination is a measurement, not a choice.** The reader answered a three-way pick with a test, so
  Gate A cannot be built until `00396` names one.
- **The confidence figure is per element and takes the lower of two numbers**, both reported on disagreement.
- **Two picks were stated rather than asked**, as conventional defaults: the test runs on the **4** live books carrying
  measured figures, and the lower figure binds. Both are recorded in `00394`, not argued.
- **The closeness measurement reopens, narrowed to the cause.** The five layout classes and the library-wide
  re-measure stay stopped, as the reader stopped them on 2026-12-19.

## Verification

- `docs/base_book_rules.json` parses at schema **3**, **27** rules all unique, **7** pending entries.
- No code reads the table — measured by grepping `.rs`, `.py`, `.sh` and `.toml` for it, **0** hits — so the schema
  bump is a document change and not a contract change.
- `docs/base_book_rules.md` is **126** lines with its heading structure intact.
- `git status --porcelain` clean apart from untracked `portable_tools/`.
- No Rust or Python suite was run: the session changed documents only, and nothing in `crates/` or `_python_scripts/`.

## Open items / blocked on

- `00398` is blocked twice — on a named combination (`00396`) and on an element figure that does not exist (`00397`).
- `00396` needs the second layout classifier, which has never run and is **56 MB** read by no leg.
- `00399` needs the model on the local endpoint, and the reader's rule is one model at a time.
- The four restoration rules of `00394` stay paused at the reader's direction.
- Defect 1's **58** captions; the **398** held-open rows; the **31** absent page ranges.
- `feature/ui-chrome-and-figures` still points at the old tip; a branch delete is hook-blocked.

## Next steps, in order

1. `ls tasks/00_Pending/ | head -3` — the queue now carries **00293** at the lowest prefix and **00396**–**00399**
   above it; the reader names which one is worked, since the prefixes and the blockers disagree.
2. `crates/ocr/src/layout.rs` and `crates/extract/src/engine/structure/layout.rs` — read both before `00396`, because
   the test runs the two combinations through them.
3. `crunch --agreement-entry <entry>` — reproduce the four figures for `00399` before reading the pages.
4. `graphify update . --force --no-cluster` then `graphify cluster-only . --no-label --no-viz` — recurring `00010`,
   after the next code change rather than after a document one.