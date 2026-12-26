# Zombie file cleanup

- **When:** 2026-12-23 01:46 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `08e02cd6a`; this note is committed with the work.
- **Goal of the session:** sweep for zombie files and move the reader-approved set out of sight without deleting anything.

## Summary of progress

The approved cleanup is complete. The large scratch sets, chunk triage copies, retired app tests and driver, old logs, cache and desktop metadata are now under `.tmp/cleanup-2026-12-23/`. The models folder was preserved.

## What was done

- Moved the four approved output scratch folders and both chunk triage folders.
- Moved `legacy/web_app/tests/` and `legacy/web_app/test_web.sh`.
- Updated `AGENTS.md`, `README.md` and `legacy/web_app/README.md` to remove stale references.
- Filed and completed `tasks/02_Done/00393_project_zombie_file_cleanup.md`.

## Decisions

- Use the existing ignored `.tmp/` folder; root `tmp/` is not ignored.
- Keep the models folder, as the reader requested.
- Move rather than delete; no content was removed.

## Verification

- Every approved source path is absent and its destination exists.
- The models folder is preserved.
- `python3 -I tests/test_docs_consistency.py DocsTests.test_referenced_local_files_exist DocsTests.test_no_absolute_user_path`: **2 passed**.

## Open items / blocked on

- None. The grilling frontier has **0** open decisions.

## Next steps, in order

1. No queued steps.
