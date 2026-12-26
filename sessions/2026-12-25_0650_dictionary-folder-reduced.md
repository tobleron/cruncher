# Dictionary folder reduced to the live Oxford set

- **When:** 2026-12-25 06:50 (local)
- **Branch / HEAD at close:** `main` at `f81e2da0a`; this note is committed with the work.
- **Goal of the session:** Reduce the dictionary folder to the chat-compatible Oxford set, its US/UK audio, and the derived spelling lists, with every other source preserved in one archive.

## Summary of progress

Done. The live folder is 4,239,377,892 bytes including the archive, down 1,727,556,363 bytes. The archive passed complete member, size, gzip, and representative-content verification before source removal. The chat dictionary, audio, and spelling lists retained their hashes. An empty word-list rebuild now refuses to overwrite existing lists.

## What was done

- Measured and archived the remaining dictionary sources in `data/dictionary/dictionary_sources.tar.gz`; removed only verified redundant live sources.
- Added the empty-rebuild guard and regression test in `crates/cli/src/commands/wordlist.rs`.
- Recorded decisions and measurements in `docs/dictionary-cleanup-decisions.md`.
- Completed and moved `tasks/02_Done/00407_dictionary_folder_reduced_to_one_oxford_dictionary.md`.
- Commit subject: `fix: protect spelling lists after dictionary cleanup (00407)`.

## Decisions

- Kept the existing MOBI Oxford extraction because the chat loader already reads its schema. The compact OALD8 schema would leave popup fields empty without a loader change.
- Preserved encyclopedias in the archive because exact separate local copies were not verified. Full reasons and alternatives are in `docs/dictionary-cleanup-decisions.md`.

## Verification

- `cargo test -p cli an_empty_rebuild_leaves_an_existing_list_untouched`: 1 passed, 0 failed; 191 filtered out.
- `crunch --wordlist`: exited 1 with the archived-source restoration message; both list hashes stayed unchanged.
- Archive: 237,964 files; 0 missing, 0 extra, 0 size mismatches; gzip and representative hashes passed.
- Live Oxford JSON, audio metadata, both word lists, and all 97,040 referenced MP3s: 0 hash mismatches.
- No full suite, live-app test, or model-costed run was performed.

## Open items / blocked on

- `tasks/01_In_Progress/00405_Stage4_the_paragraph_is_joined_across_a_break_and_the_picture_is_measured.md` remains untouched.
- The separate git-history space cleanup was measured earlier but not performed.

## Next steps, in order

1. No dictionary cleanup work remains. If the reader resumes the book work, open `tasks/01_In_Progress/00405_Stage4_the_paragraph_is_joined_across_a_break_and_the_picture_is_measured.md` with:
   `open tasks/01_In_Progress/00405_Stage4_the_paragraph_is_joined_across_a_break_and_the_picture_is_measured.md`
