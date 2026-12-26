# The model probe ships, the reasoning channel is read correctly, and every instruction has one home

- **When:** 2026-12-14 15:40 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `feca88b7`; this session note is committed with it, so the hash it names is the commit before this one (the session's commits are listed below)
- **Goal of the session:** close task `00250_the_app_probes_the_model_it_is_given.md` (the built-in LLM probe), land the Pass 1 editorial fix its e2e failures exposed, answer the reader's question about the Rust skill and the recurring task that audits it, and deduplicate the project's instruction documents — *"no 2 documents speak the same instruction OR no 2 instructions in the same document … lean and concise without bloat."*

## Summary of progress

**The probe is built, measured live and committed.** `ui/src/probe.rs` answers four routes, each a structured
verdict `{ check, ok, measured, limit, detail }`, and a tool-rail card runs them on open. Against the resident
model: context **ok** (128000 ≥ 128000), summary **ok** (17 shared terms against a limit of 2), needle
**not ok**, citation **not ok**. The two failures are the model's and are reported as rows rather than hidden,
which is what the card exists for. Task `00250` is in `tasks/02_Done/`.

**Pass 1's failures were the model's, not the pipeline's.** The e2e suite's 13 failures on a live run traced to
`crates/llm` reading only `choices[0].message.content`: the resident server runs `reasoning_format: "none"`, so
`LFM2.5-8B-A1B-Hermes-GTAPv3` emits `<think>` reasoning *inside* the answer channel and the editorial pass wrote
it into the archive, burning the 300 s budget on chapters whose answer was thinking. The answer channel now falls
back to `reasoning_content`, matching what the UI already did in two places.

**The instruction set is deduplicated and the checks that prove it were widened.** An audit of the thirteen
instruction documents found **fourteen quantities stated twice with different values** — the class that matters,
because a copied rule drifts the first time either copy is extended. Four were outright wrong (a banner on
`:8099` against a code default of `8090`; **36** pair figures against **35**; `VERSION` asserted against *both*
manifests when three carry it; `web_docs.py` "remain live" when nothing runs it). Each now has one owner and the
others point at it. `tests/test_docs_consistency.py` caught a real drift on its first run — `AGENTS.md` claimed
**28** `ui/frontend/src/lib/` modules and the tree holds **29** — and three of its checks now cover every
instruction document instead of four.

**The Rust skill question is answered.** `rust-best-practices` is installed and is the standing rulebook for
`crates/` and `ui/src/`; `rust-async-patterns` sits beside it for the async half; `04_Recurring/00008` re-checks
both every round. The file was re-based in this pass: it still described the Rust as one Axum binary of ten files
with 14 tests passing and an empty eleven-crate workspace, which was true when it was filed.

The session before this one is
[`2026-12-14_1130_rust-migration-closes.md`](2026-12-14_1130_rust-migration-closes.md) — the migration's own
close, its measurements and its open items. Nothing in it is restated here; this file carries what happened
after it, and the two are linked rather than duplicated.

## What was done

Commits, in order:

- `40d1b157 feat (00250)` — the probe: `ui/src/probe.rs`, the four routes, `ui/frontend/src/lib/probe.js`,
  `ProbeDialog.svelte`, `styles/model-checks.css`, the ToolRail beaker icon, `UI_Preferences.md` §20, the
  rebuilt `ui/static/`, and the task file moved from `00_Pending/` to `02_Done/` with its measured verdicts.
- `66f10972 fix (00244)` — the reasoning channel: `crates/llm/src/lib.rs` falls back to
  `reasoning_content` when the answer channel is empty, both empty is `LlmError::Malformed`; `crates/editorial/src/document.rs`
  carries the per-character `safe_name` assertions (a mis-keyed checkpoint silently re-polishes finished
  chapters); `tests/e2e/e2e_helpers.py` exports `RUST_BACKTRACE=1` so a failing child names its stage.
- `4415ffc1 docs (00006)` — the deduplication: `AGENTS.md`, `README.md`, `UI_Preferences.md`,
  `legacy/web_app/README.md`, `sessions/_Sessions.md`, `tasks/_Tasks.md`, `04_Recurring/00008` and the
  consistency suite.
- `feca88b7 docs (00006)` — the two leftovers: `README.md`'s archive counts are derived, and `00249` carries
  `00246`'s own conclusion about itself.

Task files: `00250` completed and moved to `tasks/02_Done/`. `00246` and `00249` stay in `00_Pending/`; `00249`
now states that `00246` folds into it or is postponed, the reader's call.

## Decisions

- **A failed probe row is a result, not a defect.** The needle miss and the citation miss are kept in the record
  with their numbers. The citation half is a true statement about the *raw completion* — `crates/chat` appends
  `Source:` lines itself — and `grounded_in_evidence: true` is the part that matters, so the row says both.
- **The probe's tests live beside the module, not in a `ui/tests/` directory.** `ui/` has no `tests/` directory
  and every other `ui/src/` module carries its tests beside it, so a separate directory would have been the only
  place in the workspace without that shape. Recorded in the task file's step 7.
- **The cost figure the task was filed with was wrong, and the file says so.** It claimed a check costs
  seconds; a needle check against a 105 229-token prompt costs minutes. The card runs the checks on open, which
  is why the verdicts are rows that fill in rather than a blocking screen, and why `/api/probe/all` answers one
  set of verdicts instead of three round trips.
- **One owner per rule, and the owner is the document that already owns it.** `CHANGELOG.md` owns the tag
  policy, `README.md` → *Archive Entry Format* owns the archive tree, `README.md` → *Publishing to GitHub* owns
  the mirror, `tasks/_Tasks.md` owns the lifecycle and `04_Recurring/_Recurring.md` owns recurring work. The
  other documents name which file to open and state nothing it says.
- **Measurements are not instructions.** The summariser parenthetical (67–77 s/chunk, 245 chunks ≈ 4.6–5.2 h),
  the commit-subject measurement (134 of 148) and the publish file/byte figures are records; they are cited to
  the task that measured them rather than restated in a living document.
- **`cargo test` counts stay out of the instruction documents.** CI owns them. Three documents carried three
  different figures for one command; the documents now cite the command.
- **The agent-cap measurement stays in `_Tasks.md`.** `AGENTS.md` repeated the whole narrative (23 sub-agent
  spans, median 96 min, up to 6 concurrent) beside the rule; the rule is what a session needs before opening
  the file, and the measurement is what a task record is for.

## Verification

Every figure below was measured in this session by the command named.

- `cargo test --offline --workspace` → **177 passed, 0 failed, 17 ignored** across **35 suites**.
- `cargo clippy --offline --workspace --all-targets` → **zero warnings**.
- `cd ui && cargo test --offline` → **26 passed, 0 failed** (17 before the probe, +9 probe tests).
- `cargo test -p cli --test polished_parity` → **1 passed**, byte-for-byte against `legacy/scripts/`'s
  `editorial.py`, so the checkpoint-reuse claim is intact after the `safe_name` corrections.
- `cargo test -p llm` → **6 passed**, including the two new reasoning-channel tests.
- Python unit suite (`unittest discover -s tests -t . -k "tests.test_*"`) → **270 tests, OK, 3.3 s**.
- `tests.test_docs_consistency` → **14 tests, OK**, after the widened document lists.
- `scripts/check_frontend.py` → **checked=19 issues=0**; `cd ui/frontend && npm run build` → clean, with no
  drift against the tracked `ui/static/`.
- `crunch --quality-report` → **13 archives, 13 valid, 0 incomplete, 13/13 with `integrity.json`, 4 166 chunks,
  12 with structure/OCR warnings**.
- The probe, through the running UI on `:8124` against the resident llama-server
  (`LFM2.5-8B-A1B-Hermes-GTAPv3`, `total_slots = 1`), one check at a time:
  `/api/probe/context` → `ok`, `n_ctx` **128000** against the 128 000 floor; `/api/probe/quality` → `summary`
  **ok** (17 shared terms, limit 2), `citation` **not ok** (37 retrieved, `grounded_in_evidence: true`, none
  cited); `/api/probe/needle` → **not ok** (planted at 50% of a **105 229-token** document, `prompt_tokens`
  105229).
- The endpoint measurement behind the Pass 1 fix, six identical editorial requests:
  `1: FAILED after 900.0 s`, `2: 17.1 s / 982 tokens`, `3: 13.2 s / 768`, `4: 15.1 s / 924`, `5: 33.9 s / 1188`,
  `6: FAILED after 900.0 s` — the same request succeeds or burns the whole budget, which is a model property.
- `/props` on the resident server → `n_ctx` **128000**, `reasoning_format` **None**, `total_slots` **1**.
- `02_Done/` holds **25** loose task files against an archive of **218** members, and `_index.md` carries
  **218** rows — over the 20 the compression rule keeps loose, so `04_Recurring/00005` is owed at the next
  round close.

## Open items / blocked on

- **`00_Pending/` holds two files** — `00246` and `00249`. Their file sets overlap, so they serialise, and
  `00249` now carries the conclusion `00246` reached about itself: fold it in, or postpone it, the reader's call.
- **Reader verdicts** carried from the previous round: `00227`'s glyph sheet, `00226` §5's naming answer,
  `00224`'s bleed bands.
- **The round close is further off than it was.** `00_Pending/` is not empty, so `round-2` cannot be cut and
  the recurring short forms (`00001`–`00009`, including `00005`'s compression) wait. `00008` is gated on rounds
  touching `crates/` or `ui/src/`, both of which this round touched.
- **The mirror is a commit behind.** `scripts/publish_github.py` last ran from `5bbde896`; the five commits
  since are unpublished, and the script prints what it is leaving out rather than hiding it.

## Next steps, in order

1. Take up `00249`, the Rust PDF engine — the brief's crate order (`pdfium-render` first), the Python engines
   kept as the parity reference with their differences named. Decide on the way whether `00246` folds into it
   or is postponed.
2. Publish the mirror (`python3 scripts/publish_github.py --dry-run` first), since the reader asked for the
   push instructions to be followed rather than left to memory.
3. When `00_Pending/` empties, cut `round-2` and run the recurring short forms on that round's diff, including
   `00005`'s `02_Done/` compression and `00008`'s first real Rust audit — which now reads **nine crates and two
   workspaces, 177 + 26 passing tests**, rather than the ten-file, 14-test baseline the file was filed against.
4. The reader's three verdicts, whenever they are given.