# 00002 — Module and interface design (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-11
- **Owner:** Claude Code
- **Skill:** `mattpocock/skills@codebase-design`

## Goal

Audit the seams between modules — where a module's interface is too shallow, too wide, or leaks its
internals — and propose deep-module refactors.

## Why it recurs

Runs after every round of completed tasks (when `00_Pending/` is empty) and never completes.

## Short form — what actually runs every round

**Gate:** runs only if the round's diff touched `scripts/`, `ui/src/` or `ui/frontend/src/` (`_Recurring.md` table).


**Measured cost of the full pass** (2026-12-13, one `codebase-design` sweep): **6 624 s** (110 min) and
**99.5k** subagent tokens. The short form:

1. Audit **at most three seams** — the ones the round touched, in this order of weight: `App.svelte` ↔ its
   components, the components ↔ the `/v1/*` relay contract, `webserver.py` ↔ `scripts/chat/`.
2. For each: name the seam, say what leaks through it, sketch the narrower interface. No sub-agents.
3. Apply what the next task needs; file the rest as decisions in `00_Pending/`.

**Stop rule:** three seams, one pass. The full pass — every boundary in both halves — is parked in
[`03_Postponed/00239_module_interface_audit_full_pass.md`](../03_Postponed/00239_module_interface_audit_full_pass.md)
and runs when the project is complete.

## Steps

1. Run the `codebase-design` skill over the repo, using its deep-module vocabulary.
2. Focus on the boundaries that carry the most state: `App.svelte` ↔ its components, the Svelte
   components ↔ `/v1/*` relay contract, and `webserver.py` ↔ `scripts/chat/`.
3. For each candidate: name the seam, say what leaks through it, and sketch the narrower interface.
4. Report; apply only what the next task needs.

---

## Run of 2026-12-13 — the round that closed on `round-2` (short form)

**Scope:** the three seams the short form names. One of them no longer exists: `webserver.py` was retired by
task `00234` (`legacy/web_app/` holds it and no command starts it), so the boundary that carries the state
today is **`ui/src/` (Rust) ↔ `scripts/` (Python)**. The third seam below is that one, in place of the named
pair — recorded rather than silently swapped.

### Seam 1 — `App.svelte` ↔ its components

`App.svelte` is **761 lines** (down from 992 by `00233`) and hands its components props and callbacks:
`TabBar`, `ChatPane`, `StudyNotes`, `ToolRail`, `JobsPanel`, `Sidebar`, `MenuBar`, `BrandMark`, `PanelToggle`.
What leaks is not the interface but the mutation: `conversations.push`, `conv.messages.push` and
`active.messages.splice` write into the `$state` arrays in place, where `lib/conversation.js` is written to a
purity rule. **Not applied** — `00006` and `00007` both recorded it this round and it needs the reader's call
(the Svelte-idiomatic path is in-place mutation of the reactive array; the alternative is every write becoming
a copy plus a reassignment). `00239` carries the full pass.

### Seam 2 — the components ↔ the `/v1/*` relay contract — **applied**

`lib/relay.js` was supposed to own the routes (task `00233`: "One module owns the routes"), and it held the
conversations, the library, the config and the probes — but **six `fetch` calls were written inside four
components**, so the rule held for half the surface:

| component | what it called directly |
|---|---|
| `MenuBar.svelte:47` | `POST /api/search` |
| `JobsPanel.svelte:62` | `GET /api/jobs` |
| `Uploader.svelte:40` | `POST /api/library` with the `x-filename` header |
| `StudyNotes.svelte:57, 103, 139` | `GET /api/study-notes`, `POST /api/study-notes`, `DELETE /api/study-notes/<id>` |

Only two components imported the module. **The narrower interface:** six functions in `lib/relay.js` —
`searchDocuments`, `listJobs`, `uploadDocument`, `listStudyNotes`, `saveStudyNote`, `deleteStudyNote` — each
answering the shape its caller needs (the search card wants the parsed body, the job board tests `.ok`, the
uploader hands over a `File`), so the URL is written once and the component keeps its own state and its own
meaning of a failure. `grep -rn 'fetch(' ui/frontend/src/components ui/frontend/src/App.svelte` now returns
**nothing**.

Verified on the built bundle through the UI (`:8090`, Playwright): search through the magnifier returns
**8 hits**, the note save answers **201**, the delete answers **204**, and the run reports **no console error
and no HTTP status ≥ 400**. `check_frontend.py checked=18 issues=0`; the build is clean. Two probe artefacts
were the probe's own fault, not the code's: an unscoped `/api/study-notes` read shows only the unattached
group, so a note saved against the open conversation does not raise that count, and the search card's backdrop
intercepts pointer events over the right pair — which is why the notes are probed before the dialog opens.

### Seam 3 — `ui/src/` (Rust) ↔ `scripts/` (Python)

Two readers of one archive, with the layout documented on both sides:

- **`ui/src/library.rs`** reads `archive/<entry>/{chunks,summaries,cksum}` straight off disk and answers
  `has_summary`, the contents list and the opened text. **`scripts/archive/archive_store.py`** owns the same
  layout — `parse_cksum`, `integrity_manifest_errors`, `collect_archive_members`, `archive_entry_valid`.
  Neither reads the other's answer, and `integrity.json` / `search_index.json` are read by only one side
  (`grep -n 'integrity.json\|search_index.json' ui/src/*.rs` returns nothing: the Rust half never checks the
  manifest, so a corrupted entry answers normally there and fails on the Python side).
- **`ui/src/jobs.rs`** crosses the boundary as a **subprocess contract**: it spawns `crunch.py` /
  `summarize.py` and carries the settings as environment variables (`DATA_CRUNCHER_LLM_BASE_URL`,
  `_API_KEY`, `_MODEL`, `DATA_CRUNCHER_PROGRESS_FILE`, `ui/src/jobs.rs:79-99`). That is a wide interface —
  four env vars plus a file path — and it is the one the migration has to narrow.

**Not applied.** The narrower interface is the extraction contract `00244` Phase 1 defines (one schema-versioned
JSON document per invocation), so the seam is being redesigned right now by the migration rather than by this
audit. The one finding worth carrying out of it: **the Rust half never reads `integrity.json`**, so an entry
that fails `--verify-archive` still lists and opens. Recorded here rather than applied: making the list check the manifest
means `library.rs` depends on the Python side's manifest format, which is a coupling the migration would
rather break than add.

## Verification

- Every finding names a seam and a concrete interface change.
- The file stays in `04_Recurring/`.

## Notes

Paired with `00001_architecture_audit.md`; both skills were installed 2026-12-11.