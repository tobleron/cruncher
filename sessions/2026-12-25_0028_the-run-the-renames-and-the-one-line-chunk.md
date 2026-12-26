# The run, the two folder renames, and the one-line chunk

- **When:** 2026-12-25 00:28 (local)
- **Branch / HEAD at close:** `main` at `b49df054a`
- **Goal of the session:** carry the reader's three requests of 2026-12-24 — run the picture route over the whole book, rename the two chunk folders, and investigate the one-line chunk — unattended, taking the recommended action and recording it.

## Summary of progress

**All three are done and measured.** The picture leg has now run over **every plate** of *Science of Everyday Things*, Volume 2 — **147** plates, **96** comparable against the entry's own pictures — and the green edge the reader complained about is **gone on every one**: **37** in the entry, **0** in the route. The one-line chunk is a book-structure fact, not a defect in the cut, and the fix takes **65** useless files out of the derived copy: **675 → 610**, with the files carrying no prose down from **66** to **2**. The two folders are renamed to the reader's compact pair, **`chunks_adoc/`** and **`chunks_md/`**, across **124** files, **12** folders on disk and **7** manifests, and the entry verifies.

Mid-turn the reader narrowed the folder names, and the second pair is the one that landed.

## What was done

- The picture leg over **147** plates into `.tmp/route-all`, measured against the entry's pictures — `feat: the picture leg runs the approved route (00405)` carries the leg; the figures land in `tasks/01_In_Progress/00405_Stage4_the_paragraph_is_joined_across_a_break_and_the_picture_is_measured.md`.
- `crates/chunk/src/topics.rs` — `opened_topics`, `Block::carries_prose`, `joined`; four tests added — `fix: a heading with no text under it takes no file of its own (00367)`.
- `_python_scripts/rename_chunk_folders.py`, kept because the rename is repeatable — `refactor: the two chunk folders are named for what they carry (00406)`.
- `crates/archive/src/lib.rs` — `CANONICAL_CHUNKS_DIR`, `DERIVED_CHUNKS_DIR`, and the two entries of `REBUILDABLE_ARCHIVE_FILES`. Same commit.
- `tasks/01_In_Progress/00406_Stage6_archive_the_two_chunk_folders_are_named_for_what_they_carry.md` — filed and worked in the same turn.

## Decisions

- **The reader's second pair of names is the one that landed** — `chunks_adoc/` and `chunks_md/`, not `asciidoc_chunks_ebook/` and `markdown_chunks_llm/`. The reader narrowed it mid-turn: *"sorry make it chunks_adoc chunks_md more compact this way"*. Lands in `crates/archive/src/lib.rs` and the task file.
- **`_python_scripts/` keeps the rename script.** The two names are written in the Rust crates, `ui/`, the reference implementation, the ignore rules and the documents, so a second rename would run over all of them the same way. Precedent: `recut_paths.py`.
- **`tasks/` and `sessions/` were not renamed inside.** The task files in `02_Done/` are records and a session file is a dated snapshot, so a citation to `chunks/` there cites the folders as they were.
- **The one-line chunk was recorded in `00367`, not filed as a new pending task.** `tasks/_Tasks.md` → *New Request During a Task in Progress* says a mid-task request becomes a file in `00_Pending/`; the work was finished inside the turn that found it and `00367` owns the cut, so a pending file would be a second copy of the same fact. Recorded here as the decision.
- **`_Picture_leg.md` is a count and a pointer, and the glossary carries the route.** From the previous stretch, carried here because the entry's mark was rewritten.

## Verification

- `cargo test --workspace` — **exit 0**, every suite ok. `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at the workspace root and at `ui/` (`--manifest-path ui/Cargo.toml`).
- `pytest tests/ -q --ignore=tests/e2e` — **268 passed, 2 skipped**. `pytest tests/e2e -q` — **12 passed, 23 skipped** in **984.96 s**, with `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium`; the first run's **8** failures were Pdfium unbound and not the rename.
- `crunch --verify-archive Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109` — *"Archive integrity verified … Source, map, and chunk SHA-256 checksums match integrity.json."*
- The picture route over the whole book, `_python_scripts/quality/compare_pictures.py <plates> <carried> <corrected>`: **green edge 37 in the entry and 0 in the route**; **detail** — the entry **5.02** below the plates on average with **82** of **96** below, the route **2.70 above** with **5** below; **exposure** — the route's largest gap **3.4** against the entry's **4.4**, average **0.40**.
- The one-line fix on a fresh cut, `crunch --chunk <the book> --output .tmp/recut`: **675 → 610** derived files and **66 → 2** with no prose. The two that remain are chapter heads the book prints with no prose at all, and the archived entry carries the same file at the same **20** bytes.
- The stray word read off the page, `cargo run -p extract --release --example lines -- <the book> --show 276`: `CYCLES AND FREQUENCY. A` at x **84.6**, `Resonance` at x **504.9** on a baseline **3 points** below, the body continuing at x **66.6**.

## Open items / blocked on

- **Criterion 3 of `00405` is diagnosed at the page and not fixed** — the running head is spliced into the sentence because the join runs before `running_head::strip`, and both of `strip`'s bars refuse the case.
- **The other two books that carry pictures** — **1** Rumi, **57** Icke — have not been run through the route.
- **The archive entry has not been re-cut** with the one-line fix; the measurement is on a fresh cut in `.tmp/recut`, not on the entry.
- Carried and untouched: the paragraph join (criterion 1), the `paragraph_breaks` regression (criterion 2 — **42** against **31**), the finishing pass against a three-step run, `[ai]#word#` with no caller, and the seven conflicts from the audit.

## Next steps, in order

1. `cargo run -p extract --release --example picture_route --release -- <Rumi's plates> .tmp/route-rumi`, then `portable_tools/venv_data_cruncher/bin/python -I _python_scripts/quality/compare_pictures.py <plates> <carried> .tmp/route-rumi` — the route over the second book that carries pictures.
2. Fix the stray word at the page: take the running head off a line whose left edge differs by more than the column's own gap, before the lines are joined — `crates/extract`'s line reading, with `crates/chunk/src/running_head.rs` → `strip` as the second gate.
3. `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium cargo run -p cli --release -- --chunk "data/input/Science of Everyday Things - Volume 2 - Real-Life Physics.pdf" --output .tmp/recut` and re-measure `paragraph_breaks.py` on it, to see whether the one-line fix moved criterion 2's **42**.
4. Measure the finishing pass against a three-step run on the two photographs before keeping or dropping step five — `crates/extract/examples/picture_steps.rs` writes both.