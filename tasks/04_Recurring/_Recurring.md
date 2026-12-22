# Recurring tasks

Project-reinforcing work. These files are **not** deliverables and never move to `02_Done/`.

- **Trigger:** a **round close** — `tasks/00_Pending/` empty *and* the round's `round-<n>` tag cut
  (`tasks/_Tasks.md` → *Recurring tasks*). Pending-empty alone is not the trigger: mid-turn requests
  and returning postponed tasks refill the queue, so the tag is the marker. At the close, compute the
  round's diff **once** — `git diff --name-only <previous round tag>..HEAD` — and hand that same scope
  to every gated task below, instead of each audit re-deriving it.
- **After a run:** leave every file where it is. No status change, no completion note, no move. The
  record of a run lives in the work itself (the commit, the audit output), not in this folder.
- **Numbering:** `00001`, `00002`, … — a sequence of its own, separate from the deliverable queue's
  `001xx` numbers. Full rules in [`../_Tasks.md`](../_Tasks.md) → *Recurring tasks*.
- **Adding one:** when a new skill lands in the repo because it reinforces project structure or code
  quality, give it a file here with the next number, naming the skill and what it should audit.

## What a round costs, and the short form

Measured 2026-12-13 — one round of this folder, as wall-clock per sub-agent run and its tokens:

| file | what it ran | wall-clock | subagent tokens |
|---|---|---|---|
| `00001` | architecture audit, full sweep | **5 747 s** (96 min) | 83.9k |
| `00002` | module/interface audit, full sweep | **6 624 s** (110 min) | 99.5k |
| `00003` | web-interface review, full sweep | **6 881 s** (115 min) | 112.5k |
| `00004` | git workflow review, full pass | **7 487 s** (125 min) | 83.9k |
| `00006` step 1 | the two `code-review` axes, both | **10 690 s + 11 218 s** (178 + 187 min) | 87.1k + 82.2k |
| `00005` | the `02_Done/` compression | scripted work, not timed | — |
| `00007` | the JS/FP skills vs the round's diff | **run inline, no sub-agent** — first run 2026-12-13, so no sub-agent clock and no token figure | — |
| `00008` | the Rust skills vs the Rust that exists | **not measured** — new file 2026-12-13; its first round with Rust to audit is Phase 1 of `00244_rust_migration.md` | — |
| `00010` | the code graph rebuilt, no LLM | **run inline, no sub-agent** — setup 2026-12-15: three extractions, the last at 4 666 nodes / 10 284 edges / 231 communities; no sub-agent clock | — |

A full round is therefore **over 13 hours of sub-agent wall-clock** and roughly **550k tokens**, before any
deliverable work starts. So every file above carries a **short form** that runs each round, and its **full
form is parked** in `03_Postponed/` for when the project is complete — the one exception is `00007`, which
has never run a full pass, so there is no measurement to park and no parked file (its *Notes* carry the
rule for when one appears):

| short form — runs every round | bounded by | gate — runs only if the round's diff touched | full form — parked |
|---|---|---|---|
| `00001` architecture audit | the files the round touched, plus any file over ~600 lines; one pass, no sub-agents | `scripts/`, `ui/src/` or `ui/frontend/src/` | `00238` |
| `00002` module/interface audit | at most three seams, the ones the round touched | `scripts/`, `ui/src/` or `ui/frontend/src/` | `00239` |
| `00003` web-interface review | the touched components and sheets; no palette or viewport sweep | `ui/frontend/` | `00240` |
| `00004` git workflow review | this round's own commits; settled questions not re-measured | every round (commits always exist) | `00241` |
| `00005` `02_Done/` compression | scripted (`scripts/maintenance/repack_done.py`); verify counts, commit | loose `02_Done/` count > 20 (else verify-only) | — (scripted, no full form) |
| `00006` inconsistency analysis | steps 2-8 in full; **one** `code-review` axis a round | every round | `00242` |
| `00007` functional-JavaScript review | the round's own diff, one pass, no sub-agents | `ui/frontend/src/` (`.js`/`.svelte`) | *(none — no full pass has been run to park)* |
| `00008` Rust patterns review | the round's Rust diff, one pass, no sub-agents | `ui/src/` or `crates/` | *(none — no full pass has been run to park)* |
| `00009` publish the slim snapshot | `scripts/publish_github.py` (scripted); verify the mirror's newest commit and a fresh clone | every round (the mirror goes stale silently) | — (scripted, no full form) |
| `00010` rebuild the code graph | `graphify update . --force --no-cluster` then `graphify cluster-only . --no-label --no-viz`; read `god-nodes --top 12` against the round | `crates/`, `ui/src/`, `ui/frontend/src/` or `scripts/` — the scope `00001`/`00002` read | — (no full form: the semantic pass over the books waits for `00286`–`00299`) |

A gated-out task is **skipped this round, not failed** — record the skip in the round's session
note (`sessions/`), one line. The market searches in `00007`/`00008` step 3 run **every fourth
round** (count rounds since the last search, recorded in that file's run log), not every round:
the skill market moves far more slowly than the code, and each search costs more than the diff
check it sits beside. `00004` and `00006` stay every-round because their input (commits) and
their cheap half (steps 2–7) exist every round; `00005` is gated on its own precondition.

The parked files carry the same procedure, the measured cost and the precondition — *the project is
complete and the reader asks for a full pass* — and return to `00_Pending/` when it is met
(`../_Tasks.md` → *Postponing a Task*). The short forms are not a cheaper version of the same audit: they
cover what **changed**, which is why the full forms are kept rather than dropped.

Currently represented: architecture (`00001`), module/interface design (`00002`), web UI guidelines
(`00003`), git workflow and versioning (`00004`), `02_Done/` archive compression (`00005`), proactive
inconsistency analysis (`00006`), functional JavaScript (`00007`), Rust patterns (`00008`), publishing the
public mirror (`00009`), and the code graph (`00010`) — the last three of those are *projections of the
repository* rather than audits of it: `00005` compresses a folder, `00009` publishes a snapshot, `00010`
rebuilds a derived graph, and all three go stale exactly like a build output when nothing runs them.

`00010` is the only entry whose tool is **Python and not the pipeline's**: `graphifyy` is a developer tool, nothing
in `crates/`, `ui/` or the `crunch` binary reaches it at run time, and its code mapping runs local, deterministic
and offline — so it does not contend with the resident model on `:8080`. `AGENTS.md` → *Rust* names it as the
fourth non-Rust dependency, beside Pandoc, Tesseract and `legacy/scripts/`.