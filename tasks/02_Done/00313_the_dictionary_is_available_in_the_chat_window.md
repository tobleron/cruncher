# The dictionary is available in the chat window

**Priority:** 00313
**Status:** DONE — 2026-12-19. All five steps landed, and the two items this file held open at landing are now
closed: the frontend bundle in `ui/static/` carries the dictionary, and `UI_Preferences.md` carries the entry —
**§22, *A definition opens on a double-click, and it is a popover and not a dialog***. Measured: **29** Rust tests
and **14** Node harness tests passed, clippy clean, and a live double-click on *Running* opened the entry.
**Created:** 2026-12-16
**Owner:** Agent

## Goal

The reader, 2026-12-16, verbatim:

> *"I added a new folder called dictionary, it has a json file with all the word definitions of Oxford
> Advanced Learner's Dictionary I want you to add a feature to make the dictionary available for use in the
> chat window, if the user double clicks on a word in the chat, the definition poss up."*

A word in the chat carries its dictionary: **double-click** the word and its definition pops up, in the
window the chat already runs in.

## Context

**The data, measured on disk** (`dictionary/Oxford Advanced Learners Dictionary.json`, added 2026-12-16
02:48):

| Fact | Measured |
| --- | --- |
| Size | **131 811 055 bytes** (125.7 MiB), one file |
| Source | `Oxford Advanced Learners Dictionary (A. S. Hornby) .mobi`, `Dsl2Mobi-0.4` |
| Edition | `8th Ed.` |
| Entries | **78 071** (`entry_count`) |
| Shape | `{ dictionary, edition, source_file, format_notes, entries[] }` |

Each entry: `headword`, `pronunciation` (BrE/NAmE IPA, may be `null`), `pos[]`, `inflections`,
`etymology`, `images[]` (MOBI record indexes), and `blocks[]` — the entry body in source order, each block
`{ kind: header/sense/example/heading/pos/note/extra, indent, text }`. Headwords carry the dictionary's own
forms — `'15 Rebellion`, `the ’15 Rebellion` — so the lookup has to meet the chat's words where they are
written, not where the source files them.

**The surface** is the chat window in `ui/` (Svelte 5 frontend, Axum relay). The popup is a UI decision and
`UI_Preferences.md` governs it: the motion signature applies **by family** — a definition popover over a word
is a conversation-family pop-in (slide), not a menu-bar dialog (`appear` over a blurred background) — and the
entry to add there is written when the design is fixed.

**The open decisions**, to be measured before they are chosen:

- **How 125.7 MiB of JSON is served.** **The file is bound, not carried** (2026-12-16, on the reader's
  question): `dictionary/` is in `.gitignore`, the same category as `input/*.pdf` and
  `portable_tools/models/` — a fresh clone carries no copy, and the app binds the file at run time by
  `DATA_CRUNCHER_DICTIONARY`, saying so when none is bound (task `00282`'s rule for Pdfium). Committing it
  would put 125.7 MiB in every clone and every mirror push, permanently. What stays open is the load path
  **inside** a bound file: parse-once at startup and hold the index, lazy-load per request, or a prebuilt
  lookup beside the file. The reader's no-download rule is not in play — the file is already on disk.
- **How a chat word locates an entry.** Double-click gives the word as written; the dictionary's headwords
  carry inflected and marked forms (`'15 Rebellion`, `the ’15 Rebellion`), so the lookup is case- and
  mark-folded, and a word the dictionary does not carry has an honest answer rather than a blank.
- **Where the lookup lives.** `ui/src/` (the relay that already serves `/v1/*`) or the pipeline — the
  dictionary is a reference, not a document, and `crates/` carries every stage.

## Steps

1. **Pre-task commit** — the baseline the task starts from.
2. **The load path, measured** — how the backend holds 78 071 entries and answers one lookup in one request.
3. **The lookup rule** — the chat's word against the dictionary's headwords, folded, with the miss stated.
4. **The popup** — double-click on a word in the chat window, the definition over it, in the family the
   `UI_Preferences.md` motion signature assigns to it.
5. **Re-run and inspect** — the dictionary available in a live chat, a word double-clicked, the definition
   read against the source file.

## Verification

- `cargo test --workspace` and `cd ui && cargo test`, clippy clean on both roots.
- A lookup served for a word the dictionary carries and for one it does not, both stated.
- The popup opens on a double-click in the chat window and closes without losing the conversation.
- `UI_Preferences.md` carries the entry the design fixed.

## Progress tracking — parallel lane, 2026-12-17 (OpenCode session, worktree `../Cruncher-00313`)

Status stays **IN_PROGRESS**. Steps 2–4 are implemented and measured; step 5's live double-click inspection
and the `UI_Preferences.md` entry remain, at landing (below). Branch `task/00313-dictionary-chat`, based on the
main tree's `4a1b36a5f` — the same base as the `00299` and `00304` lanes, so all three merge independently.
This lane touches `ui/` only (backend `ui/src/dictionary.rs` + wiring, frontend `lib/dictionary.js`,
`ChatPane.svelte`, `styles/chat.css`); the `00299` branch touches different frontend files, so neither
contains a merge conflict for the other. The neighbouring Claude session's `00326` footprint
(`crates/chunk` + `crates/cli`) is disjoint from all of it, and the main tree at last check still showed
only those 5 paths — nothing here was written there.

**Step 2 — the load path, measured and chosen: parse-once at startup.** Python on the real file: parse
0.76 s, index 0.06 s. The Rust server (debug build, live run below): **78 071 entries, 114 051 folded keys,
loaded in 4.29 s**, printed at startup. Lazy per-request scanning of 125.7 MiB was rejected on that number.
The dictionary is bound by `DATA_CRUNCHER_DICTIONARY` and never carried: unbound or unloadable, the server
still starts, prints why, and the route answers **503** naming the variable (`00282`'s rule).

**Step 3 — the lookup rule.** Folded (lowercase, curly apostrophes straightened, edge punctuation trimmed),
indexed in **two passes**: every headword first, then each entry's `inflections` forms filling the gaps — a
real headword always beats another entry's inflection, and `runs`/`ran`/`running` find *run* where the
dictionary carries no headword of their own. A miss answers 404 with the word named ("\"zzqxword\" is not in
the Oxford Advanced Learner's Dictionary"); only `headword`, `pronunciation`, `pos` and `blocks` are kept.

**Step 4 — the popup.** Double-click a word in an assistant block or a user bubble (`ChatPane`, both surfaces
carry the handler) and the definition opens over the word: conversation-family pop-in, signature `appear`
entrance, no blurred backdrop (§1's dialog family is not invoked), close by ×, Escape, or double-clicking the
same word again. Word extraction and lookup phrasing are pure functions in `lib/dictionary.js`.

**Verification, measured 2026-12-17:** `cargo test` in `ui/` — **29 passed, 0 failed** (fold table,
headword-beats-inflection, hit/folded-hit/miss over a fixture in the source's shape); clippy `--locked
--all-targets -D warnings` clean. Node harness over `lib/dictionary.js` — **14 passed, 0 failed**.
`vite build` to a temporary outDir succeeds (popover CSS in the bundle; worktree `ui/static/` deliberately
not rebuilt — single-writer, rebuilt at landing). `scripts/check_frontend.py`: 19 stylesheets, 0 issues.
**Live endpoint**, worktree server on :8091 bound to the main tree's file read-only: `q=run` 200 with the
entry; `q=RUNNING` 200 folded to *running*; `q=zzqxword` 404 stated; `q=` 400; unbound server on :8092
answers 503 naming `DATA_CRUNCHER_DICTIONARY`.

**Step 5's visual check — done 2026-12-17, ahead of landing.** Playwright (headless Chromium) against the
worktree backend (bound to the real dictionary file) and the temporary static build, over a conversation
seeded through the normal `POST /api/conversations`: the seeded assistant block rendered ("Running is
moving quickly on foot, faster than walking."), a double-click on **Running** opened the popover showing
the dictionary's own *running* entry — headword folded from the capitalised word, `BrE /ˈrʌnɪŋ/ · NAmE
/ˈrʌnɪŋ/`, `noun, adjective`, senses and examples matching the `q=RUNNING` live-endpoint record above.
Screenshot kept with the bench artefacts (`00313-popup.png` in the session temp dir); servers stopped and
the seeded store file removed afterwards.

**Remaining at landing:** rebuild `ui/static/` (single-writer), add the `UI_Preferences.md` entry (§21 is next
after `00299`'s, or §21 if this lands first). Nothing else in the steps is open.

## Closing — 2026-12-19

**Moved to `02_Done/`.** Both items above landed: the entry is written as **`UI_Preferences.md` §22** — a definition
is a popover attached to the word it explains, and §1's dialog family is **not** invoked for it, because that would
have made every word a modal — and the shipped bundle under `ui/static/` carries the dictionary's lookup and the
popover's styles. The design decision and its measurement are in that entry, so nothing here restates them.