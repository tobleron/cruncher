# 00006 — Proactive inconsistency analysis (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-12
- **Owner:** Claude Code
- **Skills:** `mattpocock/skills@code-review` (1M installs) and `github/awesome-copilot@docs-sync-audit`
  (123 installs), installed globally 2026-12-12 — see *Steps* 1

## Goal

Find the logical errors that have surfaced against the project's main objective or against what the end
user actually does, and **remove** them: fix the ones that are quick and high-confidence, file the ones
that need the developer's decision.

## Why it recurs

Runs after every round of completed tasks (when `00_Pending/` is empty). It never completes — the
inconsistencies are re-found each round, so the file stays here. The point is that the developer is the
**user, not the coder**: the errors that matter are the ones they cannot see because they are not reading
the code.

## The rule for acting

| what is found | what happens |
|---|---|
| A quick, high-confidence fix — or something that just makes sense | **applied in the same run**, with the commit naming it |
| A big change, or one that needs the developer's decision | **a task file in `00_Pending/`** with the decision stated |
| Neither | reported, and left where it is |

## Short form — what actually runs every round

**Gate:** every round (`_Recurring.md` table) — but still one `code-review` axis per round, per the short form below.


**Measured cost** (2026-12-13): the two `code-review` axes ran **10 690 s** (178 min) and **11 218 s**
(187 min) with **87.1k** and **82.2k** subagent tokens — the most expensive part of a round, and the part
whose two axes overlap most (both read the same diff). Steps 2-7 are the cheap half and are the half that
produced this round's fixes, so the short form keeps them whole and bounds **step 1**:

1. Run **one** `code-review` axis per round over the diff since the previous round close:
   ***Standards*** every round, and ***Spec*** in any round whose commits are `feat` or `fix` (readable
   from `git log --oneline`). Over two rounds both axes are covered.
2. Steps 2-7 run in full.
3. Apply, file, commit as *Steps* 7 says.

**The axes run inline, in sequence** (reader, 2026-12-26: *"no background task using the model. All foreground"*).
`code-review` as installed walks its two axes through **parallel sub-agents**, so on a custom/local model the skill
is invoked for its standards and not for its shape: the one axis the round owes is read against the code in the
main session, and the second waits for a later round. Two axes side by side is what the parked full pass carries.

**Stop rule:** one axis a round. The full two-axis pass is parked in
[`03_Postponed/00242_two_axis_code_review_full_pass.md`](../03_Postponed/00242_two_axis_code_review_full_pass.md)
and runs when the project is complete.

## Steps

1. **Run the two installed skills.** `code-review` walks the changes since a fixed point along two axes —
   *Standards* (does the code follow this repo's documented standards?) and *Spec* (does it match what the
   originating request asked for?) — which is exactly the split this task needs: the standards axis is the
   document-against-code check in step 5, and the spec axis is the objective check in step 2.
   `docs-sync-audit` covers step 5's document drift on its own. Both are installed globally
   (`~/.agents/skills/`, symlinked into `~/.claude/skills/`), so every future session has them.
   If a better-matching skill is found in a later round, install it and name it here.
2. **Read against the objective, not against the code.** The objective is `AGENTS.md` → *Purpose*: extract,
   chunk, archive, summarize, chat. Any place where the code does something the objective does not ask for
   is an inconsistency, whichever layer it sits in.
3. **Walk the user's own path.** The end user's route is `data/input/` → `_python_scripts/crunche.sh` wrapping the `crunch`
   binary → `data/archive/` → the UI on :8090. *(The route was written against `_python_scripts/processing/crunch.py`, which
   the Rust migration took out; measured 2026-12-23, the file does not exist and the wrapper is what runs.)* Every hop is a place a contradiction can hide: a checksum that is checked
   one way and written another, a route that answers a shape the frontend does not read, a placeholder that
   outlives the thing it stands for.
4. **Look for the invisible kinds.** Syntax errors, dead code, unreachable branches, a constant no longer
   read, a token declared and never used, a route registered after a static segment so the static one wins,
   a file whose name no longer matches what it holds. None of these are visible to a reader of the UI.
5. **Check the documents against the code.** `AGENTS.md`, `docs/UI_Preferences.md`, `tasks/_Tasks.md` and
   `README.md` each state a rule; any rule the code no longer satisfies is a finding, and the fix is either
   the code or the document — say which.
6. **Check the counts.** Every number the documents assert (the palette catalogue's size, the archive's
   entry count, the task numbering's width) is re-measured rather than trusted, because 00182 and 00194
   both found a stated count that had moved.
7. **Check the session notes against the session rule** — the reader, 2026-12-22: *"Fold it into the
   inconsistency pass, which already runs every round."* The rule lives in `AGENTS.md` → *Sessions* and
   `sessions/_Sessions.md`, and a rule nothing measures is a claim. Two counts, both arithmetic over the tree
   and neither a review pass, so the round's cost does not move:
   - **Sessions that changed the tree against the notes they carry.** `git log --pretty='%ad' --date=short`
     against `ls sessions/[0-9]*.md`, per day. Measured 2026-12-22 over ten days: **174** commits on two days
     with **no** note at all — **42** and **132** — while the days that do carry notes ran **110**, **84**,
     **73** and **56**. The busiest day in the window is one of the empty ones.
     **Re-measured 2026-12-23 over the same window, and the earlier figure was narrower than the measurement.**
     Five days carried commits with no note at all — **2**, **58**, **64**, **42** and **132**, which is **298**
     commits, against the **174** the file carried: the three earliest days of the window were not counted in it.
     The days that do carry notes ran **119**, **56**, **73**, **110**, **47**, **29**, **84**, **51** and **9**.
     Today is one of those: **9** commits against **2** notes, and the session that ran from 12:51 to 17:22 is
     covered by neither, because it was cut off by the reader's own instruction to conclude it.
   - **The four rules against the notes.** The newest note is read before any work; a note is written at the
     close of every session that changed the tree; the note is capped at one screen; the next steps are
     mandatory and written as commands. Measured against the twenty notes that existed when the rules were
     written: **20 of 20** committed the day they were written, **20 of 20** correctly named, **0** carrying
     an absolute path, **18 of 20** carrying next steps and **10 of 20** over **100** lines.
   A day that changed the tree and carries no note is a finding, and the finding names the day and the commit
   count rather than back-filling it — the reader, the same day: *"Leave them."*

   **The four rules, measured 2026-12-23 over all 26 notes that exist:** **26 of 26** correctly named, **0**
   carrying an absolute path, **24 of 26** carrying a next-steps section and **10 of 26** over 100 lines. The
   first two hold; the last two are the ones a note breaks, and the count that broke them is 10 of 26, not the
   18-of-20 and 10-of-20 the file carried when the rules were written.
8. **Apply, file, commit.** Quick fixes go in with a `Post-task`-shaped commit naming them; decisions go
   into `tasks/00_Pending/` as `001xx` files; the run's report names files and lines, not impressions.

---

## Run of 2026-12-27 — the first round under the count trigger

**The trigger that produced this round** is `round-2` → **every 20 commits**, on the reader's own correction: *"20 tasks
or 60 commits is too far. I would say every 20 commits and start one round now because some files are TOOO huge to
wait."* The old trigger — *pending queue empty and the tag cut* — had **not fired once in fourteen days across 243
commits**, so none of the ten rows ran. `git log --oneline round-2..HEAD` is **252** commits, of which **68** are `feat`
and **47** are `fix`.

### Step 1 — one axis, inline

**The Spec axis**, read in the main session rather than through `code-review`'s parallel sub-agents, because the
round's commits are `feat`/`fix` and the reader's rule binds: *"no background task using the model. All
foreground"* (2026-12-26), with at most one sub-agent. *Standards* is steps 5 and 6 below and ran in full. Over the
two-round window both axes are now covered.

### Steps 2-4 — the objective, the route, the invisible kinds

**The route holds end to end.** `data/input/` carries **9** documents and **2** Arabic books under
`_non_english/`, outside the English rule; `_python_scripts/crunche.sh` wraps the binary and `resolve_crunch()` in
`tests/e2e/e2e_helpers.py` and `ui/src/pipeline.rs` honour the same override, so a missing build fails loudly;
`ui/src/main.rs:45` defaults to **8090** with `PORT` over it. One hop was measured stale rather than broken:
`target/release/crunch` was **one source file** older than the tree, so the reader's own route ran code a commit
behind — rebuilt in this run. *A route that works is not a route that runs current code*, and the two are only
separable by comparing timestamps.

**The objective's own figure is the finding, and step 6 is what caught it** (below).

### Step 5 — documents against code

`AGENTS.md` and `docs/Objectives.md` each assert a count; both were stale, and in both cases the fix is the
**document**, not the code — which is what this step asks for explicitly.

### Step 6 — the counts, re-measured

| figure | what the document said | what the tree carries | which side moved |
|---|---|---|---|
| Operational scripts in `_python_scripts/` | **12** (`AGENTS.md`) | **27** — **12** at the root, **12** under `quality/`, **2** under `maintenance/`, **1** under `sounds/` | the document |
| Code graph size | **22 MB** (`AGENTS.md`) | **49 MB** at **9 097** nodes | the document — corrected in `00010`'s run |
| Canonical chapters with no heading | **91 of 133** (`docs/Objectives.md`) | **31 of 90** over the six live entries | the document |

**The operational-script figure was wrong in two ways at once**, which is why re-measuring was worth the step: the
**12** counted the root only, while the sentence it heads names three files that live in folders — `quality/`,
`sounds/`, `maintenance/`. So the number and the list disagreed with each other as well as with the tree. The
reference count beside it, **25**, re-measured **correct** (`processing/`, `chunking/`, `summarizing/`, `chat/`,
`archive/` plus `utils.py`, `web_docs.py`, `extract_service.py`), as do `crates: 12`, `lib modules: 33` and
`font bytes: 19436`.

**The heading figure, and what moved since it was taken.** Measured over the six live entries: Rumi **18 of 19**,
`Britannica … no_text_layer` **9 of 9**, `David Icke` **3 of 24**, `Britannica first 100 pages` **1 of 6**,
`Britannica pages 46-65` **0 of 1**, `Science of Everyday Things` **0 of 31**. Two readings out of it:

- **`Science of Everyday Things` went from all-unheading to 0 of 31.** The re-cut named them (`00362`, `00369`), and
  this session's depth fix put the book title at `=` and each chapter at `==` over **15** chapters. So the objective's
  residue is one book, not the library.
- **The second half of the sentence is stale too.** It says *"every one of them sits in a book whose entry holds an
  empty title under a generated flag"*, and the file names confirm it for two books — Rumi's are `00001_untitled.adoc`
  and the no-text-layer entry's likewise. But **4 of the 31** sit in *titled* chapters: `David Icke`'s three and
  `Britannica first 100 pages`' one, e.g. `00002_David Icke - Children of the Matrix … .adoc` and
  `00002_Articles in This Volume So Signed.adoc`. **The flag explains the untitled residue and not the titled one**, so
  the claim holds for 27 and fails for 4.

**Filed, not applied** — the objective's own line is edited in place below rather than back-filled, because the
figure is a measurement of the tree and the tree moved under it.

### Step 7 — the session notes against the session rule

Measured over `sessions/[0-9]*.md` and `git log --pretty='%ad' --date=short`, per day:

- **One** day carries commits with **no** note at all: **2026-12-27**, **9** commits. The 2026-12-23 measurement
  found **five** such days carrying **298** commits, so the rule is doing work now rather than being asserted — and
  this day is resolved by writing its own note at the close, which is the finding naming it and not back-filling it.
- **Over 50 notes**: **50 of 50** correctly named, **0** carrying an absolute path, **45 of 50** carrying next steps,
  **12 of 50** over **100** lines. The first two rules hold across every note; the last two are the ones a note
  breaks, at 12 of 50 where the 2026-12-23 measurement read 10 of 26.

### Step 8 — applied, filed, reported

**Applied in this run:** the depth fix (`00369`), `parse_cksum_bytes` (`00002` seam 3), `lookupWord` (`00002` seam 2),
`markdownBlocks.js` (`00007`), `agreement.rs`'s two `unwrap()` sites (`00008`), and the three document corrections
above. **Filed:** `00412` — the four oversized modules' splits, which the reader's own complaint opened. **Recorded,
not applied:** the `App.svelte` accumulator, now in its **third** round of being recorded, because it needs the
reader's call and belongs to `00002`.

## Verification

- Every finding has a path and a line, and says which of the three outcomes it took.
- Every applied fix is in a commit, and every filed decision is a file in `00_Pending/`.
- The counts asserted in step 6 are measured, not copied.
- The two session counts in step 7 are measured over the tree, and a day that changed the tree with no note is
  named by day and commit count rather than back-filled.
- No file in this folder moved to `02_Done/`.

## Notes

- Filed 2026-12-12 by the reader, mid-turn, while `00183` was in progress.
- Related to `00001` (architecture audit) and `00002` (module/interface design): those audit the
  *structure*; this one audits the *contradictions*, including the ones no reader of the code would see.
- Related to `00191` (revisit and review the pipeline): that task reviews the pipeline end to end as a
  deliverable; this one is the standing version of the same walk.