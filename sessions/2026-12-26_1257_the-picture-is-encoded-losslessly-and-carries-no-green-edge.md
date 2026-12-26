# The Picture Is Encoded Losslessly and Carries No Green Edge

- **When:** 2026-12-26 12:57 (local)
- **Branch / HEAD at close:** `main` at `d4f4194b9`
- **Goal of the session:** Fix the green border around the published pictures at the step that produced it — the
  encoder's route — rather than patching the files on disk.

## Summary of progress

**Done.** The reader picked *fix the green in pictures* from the pending queue, then ruled the route **lossless**
(*"Then make it lossless"*) once the green was measured to be the encoder's and not the format's. The picture leg's
own output carries **0** green and libwebp is clean on the same plate, so the frame is made after the leg, by
`image-webp`'s pure-Rust VP8 writer. The product now encodes losslessly, the three entries that carry pictures were
re-cut, re-assembled and re-published, and the green was re-measured over the whole library: **104** plates carrying
green only in the frame became **0 of 163**. `00404`'s ruling that no master is stored is met — **0** PNG left. The
cost the reader's choice carries is the published ebook's size, and it is written down: *Science of Everyday Things*
ships at **40 108 452** bytes against the **5 126 324** it carried before.

## What was done

- `crates/publish/src/webp.rs` — `encode` takes no quality and reaches the lossless writer; the container is asserted
  as `VP8L` on a plain encode and on an alpha picture; a regression test decodes what the encoder wrote and counts
  green on the artefact. Commit `d4f4194b9`.
- `crates/cli/src/commands/assemble.rs` — `small_copy` follows the route; the route revision moves to **3**; and
  `pictures()` returns the **reproduction keys** so `write_pictures` takes each one's master off disk.
- `crates/cli/src/commands/replate.rs` — **new**, `--replate-entry`, re-cuts the plates from the archived original so
  the leg can run again (`00404` had taken the masters out, so assembly had nothing to encode).
- `crates/publish/examples/webp_green.rs` — **new**, the three-route measurement; `webp_quality.rs` **deleted**, its
  own doc said it stayed only "until a route is picked".
- `crates/chunk/src/figures.rs`, `docs/GLOSSARY.md`, `docs/base_book_rules.md` — the picture leg's row and the
  *Pictures* rule carry the lossless encode and the re-plate command.
- `tasks/02_Done/00411_Stage10_publish_the_picture_is_encoded_losslessly_and_carries_no_green_edge.md` — completed
  and moved from `01_In_Progress/`, carrying every measurement table.

## Decisions

- **Lossless over libwebp**, on the reader's choice. libwebp is the smallest of the three routes and clean, but it is
  the C library and a Rust equivalent exists, which is the project's own rule. The cost is the reader's to see and it
  is recorded in the task file: **3.4×** the bytes over the 96 reference plates, and the two published ebooks grow.
- **The remaining green is kept, not fixed.** 32 plates carry green after the route, and two were looked at — a green
  title and a green lizard's eye in *Children of the Matrix*, and a dollar bill printed in green intaglio — so it is
  the book's own artwork and a lossless route is what carries it faithfully.
- **The two stale figures in the module doc are re-taken, not left.** The library's *"7.1 % of the PNG"* was `cwebp`,
  which the product never ran; the route it ran was `image-webp` at **9.3 %**. And *"a lossless webp of a photographic
  plate is larger than the PNG"* is false over these **96** — lossless is smaller on **96 of 96**, at **31.8 %**.

## Verification

- `cargo clippy --locked -p publish -p cli --all-targets -- -D warnings` — clean.
- `cargo test -q -p cli --bins` — **202 passed, 0 failed**. `cargo test -q -p publish --lib` — **49 passed, 0 failed**.
- `.tmp/lossless_chain.sh` (log in `.tmp/lossless_chain.log`) — replate 1 / 64 / 147 plates; leg 1 / 60 / 96 pictures,
  **38.4 %**, **83.2 %** and **66.1 %** of the PNG; re-assemble after the `pictures()` re-cut wrote **3** more renditions
  per entry and left **0** PNG.
- `crunch --verify-archive <entry>` — passes on all three. `unzip -l book.epub` counts **1 / 63 / 99** media against the
  **1 / 63 / 99** renditions; every `image::` citation in `book.adoc` is a `.webp` that resolves — **57** and **92**.
- `.tmp/green_all.py` and `.tmp/green_frame.py` — library **163** plates, **32** carrying green, **0** carrying green
  only in the 2 px frame (was **104**); *Science of Everyday Things* **0 of 99** (was **75 of 96**).

## Open items / blocked on

- Nothing in this task. The next task in the queue is the reader's to pick — `tasks/00_Pending/` holds **19** files and
  the lowest prefix is `00326_the_chunks_are_triaged_and_perfected_before_a_second_editorial_pass.md`.
- The size of the published ebook after the route is a figure the reader has not yet seen; it is in the task file's
  Notes and is reported here rather than assumed away.

## Next steps, in order

1. `ls tasks/00_Pending/ | head -5` — pick the next task with the reader, lowest prefix first.
2. `bash _python_scripts/watch_telegram.sh &` — restart the watcher if it is not running (`pgrep -f watch_telegram.sh`).
3. If a picture task is taken next, run it against `target/release/crunch` with `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium`
   and `DATA_CRUNCHER_WORDLIST=data/dictionary`, and re-measure with `.tmp/green_all.py` rather than assuming.
4. `bash _python_scripts/maintenance/repack_done.py` is not needed — `tasks/02_Done/` is not at a round close.