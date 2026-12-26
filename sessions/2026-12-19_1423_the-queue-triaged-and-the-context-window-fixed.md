# The queue is triaged, the context window is fixed, and the book aggregation is opened

- **When:** 2026-12-19 14:23 (local)
- **Branch / HEAD at close:** `worktree-resume-pending-queue` at `cb6252a5d`, plus uncommitted work listed below — nine task renames, one new task file, this file.
- **Goal of the session:** pick the queue back up against what the reader wants to work on, fix the session's context window, and open the aggregation of *Science of Everyday Things* into one book.

## Summary of progress

Three requests landed. **The folder triage is done**: of thirteen in-progress tasks, **four** touch the book the reader is working on and keep their place; **nine** moved back to pending untouched. **The context window is fixed and verified on disk** — the resident model was pinned at half its real context, and both scripts that write the pin used `setdefault`, so a stale value was never corrected; it now fires at 235 930 tokens instead of 117 965, and takes effect on relaunch. **The aggregation is opened** as `00341` with the entry measured — 31 chapters, 365 pages — but no code has landed for it yet; the assembly module exists with its tests and the entry-reading glue is the next step.

## Where the project stands

```
completion   11-29 ██████████████░░░░░░░░░░░░░░░░ 12-19   47 of 99 tasks   47.5%
in progress                ██░░░░░░░░░░░░░░░░░░░          5 tasks          5.1%
pending                 █████████░░░░░░░░░░░░░░░         28 tasks         28.3%
postponed               ██████░░░░░░░░░░░░░░░░░░         19 tasks         19.2%

pipeline      11-29 ████ 00244 Rust end to end
two editions   12-18 ████████ 00336 AsciiDoc canonical, markdown derived
drift measured 12-19 ██████ 00296 word, number, order
aggregation        12-19 ███ 00293 / 00341 one book, two renderings

21 days · 715 commits · 18 live archive entries · tags v0.1.0-alpha.1, round-2, snapshot-2026-11-29
```

## What was done

- **Nine tasks moved back to `00_Pending/`, as they stood** — `00290_vision_verifies_every_complex_page.md`, `00292_open_the_original_at_the_cited_page.md`, `00295_the_publisher_epub_and_pdf_from_the_canonical_asciidoc.md`, `00304_the_model_passes_are_a_sequence_with_evictions.md`, `00314_the_grouping_does_not_swallow_a_whole_book.md`, `00319_a_column_is_not_a_split_word.md`, `00320_a_fused_word_has_two_roots.md`, `00321_the_page_head_is_the_leading_run_of_display_lines.md`, `00331_the_visual_sweep_records_every_defect_with_a_checkbox.md`. One `git mv`, one destination directory, no content edit.
- **Four keep their place** in `01_In_Progress/`: `00293_the_book_is_assembled.md`, `00325_the_polished_chapter_loses_its_page_range.md`, `00326_the_chunks_are_triaged_and_perfected_before_a_second_editorial_pass.md`, `00336_the_canonical_edition_is_asciidoc_and_the_markdown_is_derived.md`.
- **`00341_the_book_is_one_adoc_and_one_markdown_for_the_model.md` opened** — the reader's own request, in progress, with the entry measured.
- **The context window fixed** in four places, backups `*.bak-20261219-ctx256k` on both scripts: the resident model's compaction pin `131 072 → 262 144` in the Claude Code user settings; the model picker's label text; and the pin-seeding rule in `$HOME/.claude/sync_claude_models.py` (two sites) and `$HOME/.config/litellm/sync-models.py` (one site), each changing `setdefault` into a refresh that corrects a too-small stored pin and keeps a larger one.
- **A question skill installed** — `grill-me` from `mattpocock/skills`, **1.7 M** installs, the highest of every candidate found; every other candidate sat under 600.
- Earlier in the session, committed as `cb6252a5d`: two tasks closed and every in-progress file dated.

## Decisions

- **The triage test is the file set, not the topic.** A task stays when it touches the same book or the same artefacts the reader named — the two editions of *Science of Everyday Things*, and the page ranges those editions must keep so the assembled book stays citable. Everything else moves back as it stood rather than being rewritten, because the reader asked for them "as is".
- **The aggregated markdown is a second rendering of the 31 chapters, and not a concatenation of the 1 236 derived files.** Those files are per *section*, so concatenating them in name order would break each chapter into dozens of top-level pieces. `00336` already established the two copies are renderings of one assembly, measured identical to the last character over the carried pairs. Recorded in `00341`.
- **`00293`'s measured figure is corrected rather than re-litigated.** It records *"357 of 357 entries carry `title_generated: true`"*; this entry carries **0** occurrences and has **31** entries. The key is emitted only when true, so this book's titles are the author's and every chapter takes the author tier. 357 is the paragraph-level count. Recorded in `00341` rather than edited into `00293`, which is a record.
- **The pin is kept, and the effective model is pinned.** Removing the pin would let Claude fall back to a larger default; the fix is the per-model value. Same decision as `2026-12-14_1854_claude-ctx-pin.md`, re-measured here.
- **A question skill was installed instead of a bespoke one.** `grill-me` is the only candidate above 1 K installs, and its own caveat is that it resolves unclear *requirements*, not clashes between two standing instructions — which is what was asked for. The built-in question tool already asks the reader directly, so the gap is smaller than the search suggested.

## Verification

- Folder counts, `ls tasks/<folder>/*.md | wc -l`: pending **28**, in progress **4**, done **47** loose, postponed **19**, recurring **11**. The in-progress count was taken *before* `00341` was opened; the folder now holds **5**, so the totals above are **99** non-recurring tasks and 47 of them done. `git log --oneline | wc -l` → **715**; first commit `git log --reverse` → **2026-11-29**.
- Archive, `ls -d archive/*/ | wc -l` → **21** directories, three `_`-prefixed (`_superseded`, `_templates`, `_ui_legacy`) → **18 live entries**.
- The entry, on `archive/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/`: `ls chunks/*.adoc | wc -l` → **31**; `ls llm/*.md | wc -l` → **1 236**; `grep -c "^  title: " map.yaml` → **31**; `grep -c "title_generated" map.yaml` → **0**; `wc -m chunks/*.adoc` → **1 212 067** characters; `wc -m llm/*.md` → **1 209 019**; `total_pages` and `total_pdf_pages` → **365**.
- The context window: `python3 -m py_compile` on both scripts → clean; `$HOME/.config/litellm/sync-models.py` → `SYNC lan-desktop … context=262144 output=32768`; read-back of the settings → pin **262 144**, `CLAUDE_CODE_MAX_CONTEXT_TOKENS` **262144**, `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE` **90**. Compaction moves from 90 % of 131 072 = **117 965** to 90 % of 262 144 = **235 930**.
- The model side, `curl …/v1/models` and `…/props`: `n_ctx` **262144**, `max_model_len` **262144**, `total_slots` **1**. The local `127.0.0.1:8080` server runs `-c 131072` for the *other* model, which is correct for it and is not this session's server.
- No second writer of the pin exists: no project `.claude/`, no `settings.local.json`, and no `autoCompactWindow` key anywhere in the global state file.

## Open items / blocked on

- **The aggregation itself** — `00341`, blocked on nothing. The ladder is generalised over the two heading marks, then the entry-reading glue and `--assemble-entry`, then the run over this book.
- **The running session keeps its launch window.** Compaction fires at the old limit until Claude is relaunched; `/context` after relaunch is the check. This is why the session note exists.
- **`02_Done/` holds 47 loose files against the "newest 20" rule**, so `scripts/maintenance/repack_done.py` (recurring `00005`) is overdue.
- **The reader's phone notices are not reaching it** — `scripts/notify_telegram.py` timed out (`curl: (28)`) earlier in the session. Unresolved, and not blocking anything.
- Three `agreement.tsv` files and `ui/frontend/node_modules` are untracked and deliberately left out of the commits.

## Next steps, in order

1. **Relaunch Claude** so the 262 144 window is read at launch, then check `/context`.
2. **Generalise the ladder** in `crates/summarize/src/assemble.rs` over `=` and `#`, with the dependency reason written beside it; keep the six tests passing and add the cross-rendering one.
3. **Write the glue and the command** — `archive::resolve`, `map.yaml` positionally, `book.adoc` and `book.md` at the entry root, both names into `REBUILDABLE_ARCHIVE_FILES`.
4. **Run it on this book** and check both verification claims: 31 chapters in the map's order, and the two renderings equal once the heading marks are stripped.
5. **Commit the session's work by explicit path**, then take the next pending task — `00293` closes on the same landing.