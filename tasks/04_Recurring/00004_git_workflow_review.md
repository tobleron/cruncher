# 00004 — Git workflow and versioning review (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-12
- **Owner:** Claude Code
- **Skill:** `git-workflow-and-versioning` (`addyosmani/agent-skills`, installed globally 2026-12-12)

## Goal

Re-check how this repository uses git — commit granularity, message discipline, branches, tags and the
checkpoint pattern the tasks system depends on — so the history stays a readable safety net while the UI
work moves fast.

## Why it recurs

Runs after every round of completed tasks (when `00_Pending/` is empty) and never completes. This project's
whole rollback story is git: `AGENTS.md` → *Git Checkpoints* commits before and after every task, and the
archive's checksums assume a clean tree.

## Short form — what actually runs every round

**Gate:** every round — its input is this round's commits, which always exist (`_Recurring.md` table).


**Measured cost of the full pass** (2026-12-13, `git-workflow-and-versioning` over the round): **7 487 s**
(125 min) and **83.9k** subagent tokens — the most expensive of the four standing audits. The short form:

1. Audit **this round's own commits** on the four checks below: atomicity, message discipline, size,
   pre-commit hygiene. `git log --oneline` and `git diff --stat` are enough.
2. Read the branch and tag state once (`git branch`, `git worktree list`, `git tag -l`) and report it.
3. **Do not re-measure a settled question.** The merge-versus-rebase geometry is answered and recorded
   under *Steps* 3, and the checkpoint ratio — **13** `Pre-task` against **61** `Post-task` commits of
   **221** on this branch — is the checkpoint rule working as written, since `AGENTS.md` says to skip the
   pre-commit when a checkpoint already exists. Both are recorded here, not re-derived.

**Stop rule:** this round's commits, one pass. The full pass — every commit in history, the branch story
end to end, the skill's whole surface — is parked in
[`03_Postponed/00241_git_workflow_full_review.md`](../03_Postponed/00241_git_workflow_full_review.md)
and runs when the project is complete.

## Steps

1. Invoke `git-workflow-and-versioning` and apply its rules to the last round's commits.
2. Audit the round against its four checks:
   - **Atomic commits** — does any commit mix a refactor with a feature, or formatting with behaviour?
   - **Message discipline** — `<type>: <short description>` with a body that says *why*, not *what*; the
     `Pre-task` / `Post-task` lines stay the project's own convention and are kept.
   - **Size** — anything over ~1000 lines is split, and the built bundle (`ui/static/assets/*`) is treated
     as generated output rather than as reviewable code.
   - **Pre-commit hygiene** — `git diff --staged`, no secrets, tests/lint/typecheck where they exist.
3. Check the branch story: ~~record whether `fix/chat-retrieval-fallback` should be merged into `main` or
   rebased~~ — **measured 2026-12-12, answer: merge, and it is a fast-forward; there is nothing to rebase.**

   | measurement | value |
   |---|---|
   | `git rev-list --left-right --count main...fix/chat-retrieval-fallback` | `0  112` — **zero** commits unique to `main` |
   | merge-base | `df6be7f1`, which **is** `main`'s tip (2026-11-29, "Snapshot current project state") |
   | branch tip | `f77369b5` (2026-12-12) |
   | remotes | **none** — `git remote -v` is empty, so no PR and no upstream to reconcile |

   So the branch is not *diverged*, it is simply **ahead of a `main` that never moved**. The skill's
   "long-lived branch" concern — that a branch drifting for weeks accumulates conflicts — does not apply:
   `main` has no commits to collide with. **Merge into `main` (`git merge --ff-only`), do not rebase:**
   a rebase would rewrite 112 commits to replay them onto the commit they already sit on, changing every
   hash for nothing and invalidating every checkpoint reference in `tasks/02_Done/` and the
   `webui-design-2026-12-12` tag. **Merge is a pure pointer move.**

   The residual finding is about the *name*, not the geometry: `fix/chat-retrieval-fallback` names a chat
   retrieval fix while carrying 112 commits of UI work, so the name no longer describes the branch. Record
   it, do not silently rename — a rename would touch every `Pre-task`/`Post-task` reference and the tag.
   The next round of work is better started on a branch whose name matches it.

   **Status of the decision:** made 2026-12-12 and **performed the same day, at the round close** —
   `git merge --ff-only fix/chat-retrieval-fallback` moved `main` from `df6be7f1` to the round's tip, and
   `main…fix/chat-retrieval-fallback` now measures `0  0`. The next round opened on
   **`feature/ui-chrome-and-figures`**, which is the fix for the residual finding below: the branch name now
   describes the work on it. The measurement in the table above was taken before the round closed, when the
   count was `0  112`.
4. Check the tag story: design checkpoints (e.g. `webui-design-2026-12-12`) are tagged so a design can be
   returned to; report whether any round left one untagged.
5. Apply what belongs to the round; record the rest rather than silently fixing it.

---

## Run of 2026-12-13 — the round that closed on `round-2` (short form)

**Scope:** `webui-round-1-close..round-2`, **146 commits**, `34 291` files, `248 546 +/560 509 -` — of which the
generated part dominates (`ui/static/`, `data/output/`, `data/archive/`). The four checks, run against
`git-workflow-and-versioning` and the history itself.

### 1. Atomic commits — clean, with one named exception

The 00233 decomposition is the strongest evidence in the history: **29 `refactor:` commits**, each one module
leaving `App.svelte` ("the send cycle leaves App", "the search route is its own module", …), no feature and no
formatting mixed in. No commit in the round pairs a refactor with a feature.

The exception is the closing commit of this very round (`a03e0b2c`): two accessibility fixes **plus** the rebuilt
`ui/static/` bundle. That is not a mix — the bundle is derived from those sources, and the project ships it — but
it is the kind of commit the skill would flag, so it is named: the message says what the bundle is.

### 2. Message discipline — one real drift, fixed

| measurement | value |
|---|---|
| subjects carrying a conventional type | **134 of 148** (`feat` 40, `refactor` 29, `chore` 25, `docs` 19, `fix` 18, `test` 2, `build` 1) |
| untyped | **14** — 13 `Merge branch 'worktree-agent-<uuid>'` and one `ci:` |
| commits with no body | **4** |
| duplicated subjects | **2 pairs** (`the two LLM labels leave App (00233)` at `a1300d06` 31+/12- and `6f8806ec` 71+/42-; `the crate and binary are cruncher (00230)`) |

**Applied:** `AGENTS.md` → *Git Checkpoints* still prescribed `Pre-task <id>:` / `Post-task <id>:` while the
history had moved to `<type>: <what> (<task-id>)` — **4** `Pre-task` and **0** `Post-task` in this round against
**13 / 61** on the whole branch. The document was the stale side; what the rule binds is a named commit on each
side of a task, and every subject already carries its task id. The section now states the subject convention, and
adds the two rules the round learned the hard way: stage **explicit paths, never `git add -A`** (a second session
shares the tree, and `.gitignore` already records that a blanket add would stage `.claude/worktrees/` whole), and
write the message to a file for `git commit -F` (the guardrails hook greps the whole command string).

**Recorded, not fixed:** the 13 merge subjects carry the harness's worktree names (`worktree-agent-a5ded68eda…`),
which read as noise in `git log`. Rewriting them means rewriting the round, so they stay. The duplicated pairs are
re-applications of the same refactor, not duplicates of a change — the second one is larger.

### 3. Size — the measurement is the finding

Median commit is **162** code lines; **44 of 146** exceed 300; **9** exceed 1 000, and every one is a split, a
compression or a snapshot (`d2e180a4` compresses 56 older tasks, `a9f613cc` splits `styles.css` into thirteen
files, `e13d3077` publishes the GitHub snapshot) — bulk movement, not mixed concerns.

**The trap, worth writing down:** the same commits measured with `--no-renames` read **7 – 8× larger**, because a
moved file counts as a whole delete plus a whole add. `f165e1b1` ("the Python web app retires") is `11 246` lines
that way and `327 +/435 -` across 33 files with `-M50%`; `f541cb6f` is `1 323` code lines over `30 073` files. Any
size claim in this file is measured **with rename detection on**, and the `ui/static/assets/*` bundle is
generated output, not reviewable code — CI has a job that fails when the shipped bundle drifts from the sources.

### 4. Pre-commit hygiene — clean

No credential-shaped tracked file (`git ls-files | grep -Ei '\.(env|pem|key|p12|pfx)$|credentials|secret'`
returns only book text and archive manifests). `.gitignore` covers `node_modules/`, `ui/target/`, the virtual
environment, the derived BM25 indexes and the runtime `ui/data/*.json`; `ui/static/` is tracked by decision. The
checks run in CI rather than per commit: `unittest discover`, the chunk-format sample check, `check_frontend.py`,
`cargo test --locked`, and the Svelte build with a drift assertion.

### 5. Branch and tag story — both consistent

`main` sits at `578701e5` (2026-12-12) and is **149 commits behind**; `HEAD..main` is **0**, so the next merge is
a fast-forward and there is nothing to rebase (the settled question under *Steps* 3, not re-derived). The branch
name matches the work on it — `feature/ui-chrome-and-figures` — which is the residual finding the previous round
filed. `.claude/worktrees/` is **4.0 KB**, empty: both trees were removed at the close of `00236`.

Tags: `round-2` is annotated and names the five tasks it closes plus what the round measured;
`v0.1.0-alpha.1` is annotated and records that it was cut on `3ab803b8` and **moved** three commits later on the
recurring `00006` run. Nothing in the round left a round or a release untagged. The two pre-policy tags
(`snapshot-2026-11-29`, `webui-design-2026-12-12`) predate task `00236` and are the ones `docs/CHANGELOG.md` says are
not made again. **One inconsistency worth naming:** the `round-<n>` sequence starts at **2** with no `round-1`,
because `webui-round-1-close` was the round-shaped tag before the policy existed — the numbering continues from
it, as `docs/CHANGELOG.md` states, so the gap is intended rather than missing.

---

## Run of 2026-12-27 — the first round under the count trigger (short form)

**Scope:** `round-2..HEAD` — **253** commits, measured with rename detection on throughout, per the trap the
previous round recorded. Two readings below are not what this file's earlier figures describe, and both are named
rather than quietly replaced.

### 1. Atomic commits — clean

**8** `refactor:` commits, each naming one module or one seam: *"the block list is one array expression"*, *"the
classifier's regions are held and not looked up"*, *"two seams narrow — the dictionary route and the checksum
reading"*, *"the two chunk folders are named for what they carry"*. **No commit in the round pairs a refactor with a
feature**, which is the check the 2026-12-13 run made against the 00233 decomposition and it holds again on a larger
diff.

### 2. Message discipline — the previous round's fix is holding

| measurement | 2026-12-13 | this round |
|---|---|---|
| subjects carrying a conventional type | **134 of 148** | **253 of 253** |
| untyped | **14** | **0** |
| no body | 4 | **9** |
| duplicated subjects | 2 pairs | **2 pairs** |

`docs` **111**, `feat` **68**, `fix` **47**, `chore` **13**, `refactor` **8**, `test` **4**, `build` **2** — the whole
line, with nothing untyped. That is the 2026-12-13 fix working: the previous run found `AGENTS.md` still prescribing
`Pre-task` / `Post-task` while the history had moved, and rewrote the section to state `<type>: <what> (<task-id>)`.

**The **9** body-less commits are all `docs` and `chore`** — session notes and task moves (*"the session note carries
the corrected instrument and the two closures"*, *"the task's move is committed and the integrity manifest is
refreshed"*). The rule asks the body to say *why*, and for a note the subject already carries it, so this is a drift
of shape and not of content. **Recorded, not fixed** — rewriting 9 subjects means rewriting the round.

**The two duplicate pairs are not the same kind of thing, and telling them apart is the finding:**

- `d36b86e3d` is **672 +/399 -** over 5 files; its twin `58134c668` is **0 +/0 -** over **one** file. Same subject,
  same day, and the second **changes nothing** — it carries a subject and an empty diff. That is a commit the history
  does not need, and it is the kind of thing a size check catches only because the size was measured per commit.
- `ad8ebfe6f` (**37 +**) and `358ff6d15` (**31 +/1 -**) are two real re-applications of different sizes, which is what
  the 2026-12-13 run's pairs turned out to be. Recorded the same way then.

### 3. Size — the median came down

Median commit is **96** code lines, against **162** the previous round measured; **56 of 253** exceed 300 and **18**
exceed 1 000. Every one of the 18 is named below the line and every one is bulk movement rather than mixed concerns:
the largest is `00005`'s repack at **20 706**, moving **104** task files into the archive, and the rest are splits,
measurement passes and re-cuts (`00409` **3 172**, `00406` **3 168**, `00383` **2 470**, `00410` **2 353**). So the
rule — anything over ~1 000 lines is split — is satisfied by their being *splits*, which is the reading the previous
round settled on and it is not re-derived here.

### 4. Pre-commit hygiene — clean

The credential-shaped grep returns book text and archive manifests, matched on the word *secret* inside
*The Biggest Secret* — the same false positive the previous round recorded. **`.telegram_token`** is on disk, is
**gitignored** at `.gitignore:192` with the reason written beside it, and is **not tracked**: the three Telegram files
in the index are the scripts, and the token is read from the file and never printed.

### 5. The tag story — the finding, and it is not about a tag being missing

**Every tag sits off `main`.** Measured:

| tag | on `main`? |
|---|---|
| `round-2` | **no** |
| `snapshot-2026-11-29` | **no** |
| `v0.1.0-alpha.1` | **no** |
| `webui-design-2026-12-12` | **no** |
| `webui-round-1-close` | **no** |

`round-2` is on **no branch at all** (`git branch --contains round-2` returns nothing) and shares **no merge base**
with `main` — `git merge-base main round-2` answers empty. The reason is the re-cut of 2026-12-23, `00395`, *"the
history is re-cut on a fresh line"*: `main`'s root is `53c24807b`, *"the project's fresh line, one home per kind"*,
and the older 274 commits are on `pre-recut-history`, which `main` never descended from.

**What that breaks, and what it does not.** It breaks the *range*: `round-2..HEAD` resolves to **all 253** commits,
because an unrelated tag excludes nothing, so this round's measurement window is the whole branch and the
"commits since the round" figure is not a window at all. It does **not** break the trigger, because
`recurring_check.py` counts commits rather than ancestry — it reports *`ROUND round-2 — 253 commits since it
(2026-12-13)` … `12 rounds are owed`*, which is the correct reading of a tag that predates the line it triggers on.

**The fix is the round this one cuts.** `round-3` goes on `main`, so `round-3..HEAD` is a real 20-commit window and
the next round measures a window. Recorded here rather than silently patched, because the anomaly is this round's and
not a defect in the check.

**A figure this file carries is now describing the other line.** The short form's checkpoint ratio — **13**
`Pre-task` against **61** `Post-task` of **221** — measures `pre-recut-history`. On `main` the count is **0** and
**0**, across all **253** commits. The rule it was evidence for still holds in substance: what `AGENTS.md` binds is
*a named commit on each side of a task*, and every subject on `main` carries its task id, which is the 2026-12-13
fix's own reading. So the ratio is kept as a record of the line it measured and not restated as a live figure.

**Branch and remote state:** `main` at `06f002268`, **one** worktree, **0** remotes — consistent, because
`publish_github.py` builds the snapshot in its own workdir and adds `origin` *there* (`:143`) before force-pushing, so
the local repository keeps no remote by design. The three side branches — `pre-recut-history`,
`feature/ui-chrome-and-figures`, `task/00332-opencode-batches` — are the rollback store and the re-cut's own
branches; nothing in this round needed merging into `main`.

## Verification

- The review ran against the installed skill, not a recollection of it.
- Findings name a commit (`git log --oneline`) and a concrete fix.
- The file stays in `04_Recurring/`.

## Notes

Chosen over the alternatives on the leaderboard: `mattpocock/skills@git-guardrails-claude-code` (621.6K
installs) blocks destructive git commands through a PreToolUse hook, and `github/awesome-copilot@git-commit`
(50.1K) only writes commit messages. `git-workflow-and-versioning` (86.2K installs, `addyosmani/agent-skills`,
124K stars, with evals for the skill) covers the whole surface — trunk-based development, atomic commits,
branch naming, worktrees, the save-point pattern, releases, tags and changelogs — which is what "git expert
management" asked for.

**Update 2026-12-12:** the guardrails skill **is now installed**, on the reader's decision — `git push`,
`reset --hard`, `clean -f`, `branch -D`, `checkout .`, `restore .` are blocked by a PreToolUse hook, scoped
to **all projects** (`~/.claude/settings.json` → `~/.claude/hooks/block-dangerous-git.sh`). The blocker is
worth having here precisely because the rollback story is git: the six commands it blocks are the six that
lose uncommitted work.