# Recurring tasks

Project-reinforcing work. These files are **not** deliverables and never move to `02_Done/`.

## The trigger: a count, and not an empty queue

**One round every 20 commits** (reader, 2026-12-27: *"20 tasks or 60 commits is too far. I would say every 20
commits and start one round now because some files are TOOO huge to wait"*).

**The earlier trigger never fired, and the figure is why.** It was *pending queue empty **and** the round's
`round-<n>` tag cut*. Measured 2026-12-27: the newest round tag is **`round-2`, 2026-12-13**, and
**243 commits** have landed since — fourteen days, **twelve** rounds owed by the new step, and **none** of the ten
tasks run. A trigger built on an empty queue is a trigger a standing queue never reaches: this project carries
**11** pending files and **30** postponed ones, and mid-turn requests refill the queue between any two tasks.

**The round's scope is `git diff --name-only <previous round tag>..HEAD`**, computed **once** and handed to every
gated task below, so no audit re-derives it. `round-3` is a **catch-up round** — its scope is the whole
`round-2..HEAD` stretch, and the 20-commit step binds from it forward.

## What tells a session what is owed

**`python3 -I _python_scripts/maintenance/recurring_check.py`** reads the tree and prints, in run order, every row
with its state and the figure behind it: the round and its commit count, which gates are open and which are gated
out, the size census, and the code graph's age. **Offline by default**; `--network` adds the mirror check, which is
the only row that needs `gh`. `--json` gives the same figures to parse.

**A session-start hook runs it** (`~/.claude/hooks/recurring-check.sh`, wired in `.claude/settings.local.json`),
so the list arrives before any work rather than at the point a session remembers to look. `.claude/` is
gitignored, so the wiring is machine-local and **this file is the durable record** of what the hook prints.

**Its suite is `tests/test_recurring_check.py` — 25 tests**, which assert the order's dependency claims rather than
trusting them, including that **every file in this folder appears in the table**: a row missing from the table is a
row no session sees, which is the failure the whole check exists to remove.

## The run order, and why it is not the folder's numbering

`00001` … `00010` is the numbering, not a sequence anything depends on. The order below is the dependency order:

| # | file | what it runs | when | gate — runs only if the round's diff touched | why it sits there |
|---|---|---|---|---|---|
| 1 | `00010` rebuild the code graph | `graphify update . --force --no-cluster` then `graphify cluster-only . --no-label --no-viz`; read `god-nodes --top 12` against the round | every round | `crates/`, `ui/src/`, `ui/frontend/src/`, `_python_scripts/` | **first**, because `00001`, `00002` and `00006` read the graph it rebuilds |
| 2 | `00001` architecture audit | the files the round touched, plus any file over 600 lines; one pass, no sub-agents | every round | **`crates/`**, `_python_scripts/`, `ui/src/`, `ui/frontend/src/` | the size census and the one-concern rule; **it feeds `00002`** |
| 3 | `00002` module/interface audit | at most three seams, the ones the round touched | every round | **`crates/`**, `_python_scripts/`, `ui/src/`, `ui/frontend/src/` | the seams are the splits `00001` proposes |
| 4 | `00008` Rust patterns review | the round's Rust diff, one pass, no sub-agents | every round | `crates/`, `ui/src/` | bounded to one language, and feeds nothing |
| 5 | `00007` functional-JavaScript review | the round's own diff, one pass, no sub-agents | every round | `ui/frontend/src/` (`.js`/`.svelte`) | the market search runs **every fourth round** |
| 6 | `00003` web-interface review | the touched components and sheets; no palette or viewport sweep | every round | `ui/frontend/` | a look-and-feel pass over the same diff |
| 7 | `00006` inconsistency analysis | steps 2-8 in full; **one** `code-review` axis a round | every round | always | **the synthesis**, so it runs after the passes whose findings it would re-derive |
| 8 | `00004` git workflow review | this round's own commits; settled questions not re-measured | every round | always | once the fixes those passes produced are committed |
| 9 | `00005` `02_Done/` compression | scripted (`_python_scripts/maintenance/repack_done.py`); verify counts, commit | every round | loose `02_Done/` count > 20, else verify-only | **it changes the tree**, so it precedes the publish |
| 10 | `00009` publish the slim snapshot | `_python_scripts/publish_github.py`; verify the mirror's newest commit and a fresh clone | every round | always | **last** — the snapshot is built from committed HEAD |

**The session note lands between 9 and 10.** It is written when the tree stops changing, and `00006` step 7 measures
notes against commits — so a note written last is the one that measurement can see. `00006`'s own finding is filed
for the next round rather than fixed in place, because fixing it would move the tree the note describes.

**`crates/` is in the two structural gates, and the measurement is the reason.** Measured 2026-12-27: **45** source
files over 600 lines, of which **37** are in `crates/`, **3** in `ui/` and **5** in `_python_scripts/` — and the four
over 2 000 are `crates/chunk/src/chunk.rs` **2 742**, `crates/chunk/src/prose.rs` **2 264**,
`crates/chunk/src/headings.rs` **2 194** and `_python_scripts/processing/crunch.py` **2 232**. The gate as written
named the Python half and the UI half only, so **37 of the 45** sat outside the pass meant to catch them. The reader
raised it directly: *"some modules are oversized it seems 2500+ lines."*

A gated-out task is **skipped this round, not failed** — the check prints which, and the skip is recorded in the
round's session note, one line. The market searches in `00007`/`00008` step 3 run **every fourth round** (count
rounds since the last search, recorded in that file's run log), not every round: the skill market moves far more
slowly than the code, and each search costs more than the diff check it sits beside. `00004` and `00006` stay
every-round because their input (commits) and their cheap half (steps 2-7) exist every round; `00005` is gated on
its own precondition.

**Every recurring pass runs in the foreground** (reader, 2026-12-26: *"no background task using the model. All
foreground"*) — inline in the session, no sub-agent, no background fan-out, which is what the *what it runs* column
already says for `00001`, `00007` and `00008` and now binds all ten. The three scripted rows (`00005`, `00009`,
`00010`) run scripts and take no inference, so the rule does not bind them and a long run may be moved aside.

**After a run:** leave every file where it is. No status change, no completion note, no move. The record of a run
lives in the work itself (the commit, the audit output), not in this folder.

**Numbering:** `00001`, `00002`, … — a sequence of its own, separate from the deliverable queue's `001xx` numbers.
Full rules in [`../_Tasks.md`](../_Tasks.md) → *Recurring tasks*.

**Adding one:** when a new skill lands in the repo because it reinforces project structure or code quality, give it
a file here with the next number, naming the skill and what it should audit — **and add it to
`RUN_ORDER` in `_python_scripts/maintenance/recurring_check.py`**, or no session will ever see it. The suite fails
on the omission.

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
form is parked** in `03_Postponed/` for when the project is complete — the one exception is `00007`, which has
never run a full pass, so there is no measurement to park and no parked file (its *Notes* carry the rule for when
one appears):

| short form | full form — parked |
|---|---|
| `00001` architecture audit | `00238` |
| `00002` module/interface audit | `00239` |
| `00003` web-interface review | `00240` |
| `00004` git workflow review | `00241` |
| `00006` inconsistency analysis | `00242` |
| `00005`, `00009`, `00010` | — scripted, no full form |
| `00007`, `00008` | — no full pass has been run to park |

The parked files carry the same procedure, the measured cost and the precondition — *the project is complete and
the reader asks for a full pass* — and return to `00_Pending/` when it is met (`../_Tasks.md` → *Postponing a
Task*). The short forms are not a cheaper version of the same audit: they cover what **changed**, which is why the
full forms are kept rather than dropped.

Currently represented: architecture (`00001`), module/interface design (`00002`), web UI guidelines (`00003`), git
workflow and versioning (`00004`), `02_Done/` archive compression (`00005`), proactive inconsistency analysis
(`00006`), functional JavaScript (`00007`), Rust patterns (`00008`), publishing the public mirror (`00009`), and the
code graph (`00010`) — the last three of those are *projections of the repository* rather than audits of it: `00005`
compresses a folder, `00009` publishes a snapshot, `00010` rebuilds a derived graph, and all three go stale exactly
like a build output when nothing runs them.

`00010` is the only entry whose tool is **Python and not the pipeline's**: `graphifyy` is a developer tool, nothing
in `crates/`, `ui/` or the `crunch` binary reaches it at run time, and its code mapping runs local, deterministic
and offline — so it does not contend with the resident model on `:8080`. `AGENTS.md` → *Rust* names it as the fourth
non-Rust dependency, beside Pandoc, Tesseract and `_python_scripts/`.