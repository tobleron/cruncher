# Project Zombie File Cleanup

**Priority:** 00393
**Status:** DONE
**Stage:** project
**Created:** 2026-12-23
**Owner:** Agent

## Goal
Move the reader-approved zombie files out of the project’s visible folders and into ignored scratch storage, without deleting anything and without touching the models folder.

## Context
The sweep found four approved groups. The existing `.tmp/` folder is ignored; root `tmp/` is not. The approved destination is `.tmp/cleanup-2026-12-23/`, preserving each file’s relative path. The models folder stays in place.

Approved moves:
1. `output/netter_cut/`, `output/netter_cut_front/`, `output/netter_cut_repaired/`, and `output/probe/` — about 2.1 GB total, untracked.
2. `tmp_good_chunks/` and `tmp_bad_chunks/` — about 47 MB total, ignored copies; the archive holds the chunks.
3. `legacy/web_app/tests/` and `legacy/web_app/test_web.sh` — retired app tests and driver; the app itself stays for study.
4. Old web-server logs, Python cache, and desktop metadata outside the models and build folders.

## Steps
1. Move only the approved paths into `.tmp/cleanup-2026-12-23/`.
2. Update living documentation that still names the moved app tests and driver as present.
3. Verify every approved source path is absent and its destination exists.
4. Check that no source, model, or archive content was changed.

## Verification
- The four large output folders and both triage folders exist at their destinations.
- The retired app tests and driver exist at their destination.
- `git status` shows only the intended tracked app moves and documentation updates.
- No files were deleted; all moved content remains under `.tmp/cleanup-2026-12-23/`.

## Notes
- The reader approved all four recommended choices through `/grilling`.
- The frontier has no remaining open choices after these answers.

## Completion
- Moved all approved paths to `.tmp/cleanup-2026-12-23/`, preserving relative paths.
- Kept the models folder and all source and archive content in place.
- Updated the living documentation that named the moved app tests and driver.
- Verified every approved source path is absent and its destination exists.
- `python3 -I tests/test_docs_consistency.py DocsTests.test_referenced_local_files_exist DocsTests.test_no_absolute_user_path`: **2 passed**.
