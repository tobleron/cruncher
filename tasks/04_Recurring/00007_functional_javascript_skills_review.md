# 00007 — The functional-JavaScript skills, re-checked against the current pattern set (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-13
- **Owner:** Claude Code
- **Skills:** `wshobson/agents@modern-javascript-patterns` — the rulebook — installed globally
  2026-12-13 (lock commit `36715e2b`), plus four installed the same day as concept references:
  `whatiskadudoing/fp-ts-skills@functional-programming-fundamentals`,
  `whatiskadudoing/fp-ts-skills@pragmatic-functional-programming`,
  `whatiskadudoing/fp-ts-skills@functional-programming-in-react`,
  `mickadesign/fluid-functionalism@fluid-functionalism`

## Goal

Keep the installed skills matched to the code they govern, in both directions: **the rulebook's rules
against the pattern set the project now has**, and **the installed set against what is now available**.

## Why it recurs

Runs after every round of completed tasks (when `00_Pending/` is empty) and never completes — no status
change, no move (`../_Recurring.md`). The pattern set moves every round: new components, new `lib/`
modules, new state shapes. So a style rule that was true of the code last round is a drift candidate this
round, and the best skill of the moment is not automatically the best one later.

## The choice, recorded — do not re-litigate without new evidence

**`modern-javascript-patterns` is the rulebook** (`AGENTS.md` → *Functional JavaScript*). The other four are
concept references, not the rule. Measured 2026-12-13 (`npx --yes skills find …` for installs, `gh api repos/…`
for stars, `wc -l` for the files):

| skill | installs | source repo | what it is written for | lines |
|---|---|---|---|---|
| **`modern-javascript-patterns`** ← `wshobson/agents` | **24.5K** | **43 534 stars** | **plain JavaScript**, no framework | 43 + 457 + 487 |
| `fluid-functionalism` ← `mickadesign/fluid-functionalism` | 1.5K | 1 234 | React/shadcn motion system | 396 + 4 refs + 3 scripts |
| `functional-programming-fundamentals` ← `whatiskadudoing/fp-ts-skills` | 124 | 14 | TypeScript-typed FP | 1 179 |
| `pragmatic-functional-programming` ← same repo | 66 | 14 | `fp-ts` + TypeScript | 598 |
| `functional-programming-in-react` ← same repo | 63 | 14 | `fp-ts` + React | 790 |

Two grounds:

1. **Language fit.** `ui/frontend/src` is plain JavaScript with Svelte 5 runes — no TypeScript, no React, no
   `fp-ts`. The rulebook is the only candidate written for that language, and its functional material is
   real: `references/advanced-patterns.md` §1 *Array Methods*, §2 *Higher-Order Functions* (currying,
   partial application, memoization), §3 *Composition and Piping*, §4 *Pure Functions and Immutability*, and
   `## Common Pitfalls` (`this` binding, promise anti-patterns, memory leaks). The other four need tools this
   project has not adopted. `functional-programming-fundamentals` is the deepest text of the five and the
   one to read for ideas — it is a 1 179-line TypeScript treatise from a 14-star repo, which is why it is a
   reference and not the rule.
2. **Provenance.** The `find-skills` bar is ≥1K installs, a reputable source, and stars on the repo. Only the
   top two rows clear the install bar; the second is a React motion system, so the rulebook is the only
   candidate that clears all three and fits the language.

What the rulebook caught in the round it was chosen in: the code was already shaped the way §4 asks —
19 `lib/` modules that turn data into data (`ls ui/frontend/src/lib | wc -l` → 19), with the state held by
the 15 components (`ls ui/frontend/src/components | wc -l` → 15). The rule formalised a shape the code had
rather than inventing one.

## Short form — what actually runs every round

**Gate:** runs only if the round's diff touched `ui/frontend/src/` (`.js`/`.svelte`) (`_Recurring.md` table). The market search (step 3) runs **every fourth round**, not every round.


1. Read `AGENTS.md` → *Functional JavaScript*, then the rulebook: `SKILL.md`'s best-practices list and
   `references/advanced-patterns.md` §1-§4 plus *Common Pitfalls*.
2. Take **the round's own diff** (`git log --oneline` since the previous round close) and check it against
   those rules — no whole-frontend sweep, no sub-agents.
3. Apply the quick, high-confidence findings; file the ones that need a decision (the table in `00006` →
   *The rule for acting*).
4. Re-run the two searches in *Steps* 3 and report anything that now clears the bar.

**Stop rule:** one pass over the round's diff. **Measured cost:** none yet — this file is new, the first run
is the next round's, and its wall-clock and tokens go into `_Recurring.md`'s cost table then.

## Steps

1. **Rules against the code.** Read the rulebook (paths above). Then read the round's diff and look for, in
   `ui/frontend/src` only: a mutation where spread or an array method belongs; a loop where `map` /
   `filter` / `reduce` belongs; data-to-data logic living in a component instead of `lib/`; a `let` where a
   `const` holds; a callback that binds `this` by accident; a promise chain that can swallow a rejection.
   Svelte 5 runes are the exception — `$state` / `$derived` keep their own shape, and the rule binds the
   logic, not the reactivity syntax.
2. **Act on what is found.** Quick and high-confidence → applied in the same run, named in the commit.
   Needs the developer's decision → a task file in `00_Pending/`. Neither → reported and left where it is.
3. **The set against the market — every fourth round only** (count rounds since the last search in the run log below; other rounds skip this step). `npx --yes skills find javascript functional patterns` and
   `npx --yes skills find functional programming`. A candidate that clears the `find-skills` bar *and* is
   written for plain JavaScript reopens the choice in *The choice, recorded*; anything else is filed as a
   reference at most. Record the result either way, so the question is not asked again next round.
4. **Record the run.** Costs and any new short form into `_Recurring.md`; any settled decision into
   `AGENTS.md` → *Functional JavaScript*; a new skill that reinforces project structure gets a file here
   (`../_Recurring.md` → *Adding one*).

---

## Run of 2026-12-13 — the round that closed on `round-2`

**Scope:** the round's own diff, `webui-round-1-close..HEAD` — **65 files** under `ui/frontend/src`,
`5 586 +/2 167 -`, of which 28 are `lib/` modules, 19 components and `App.svelte`. No sub-agents, no
whole-frontend sweep, per the stop rule.

### Rules against the code — measured, then one fix

The six classes were scanned mechanically over the changed files rather than read by eye
(`grep`-class counts, then each hit opened):

| class | hits | reading |
|---|---|---|
| mutation where spread / an array method belongs | 13 `for` loops, 21 `push`/`splice`/`sort` | **one real finding**, below |
| a loop where `map` / `filter` / `reduce` belongs | the same 13 | the rest are `darkness.js`'s token loops, `stream.js`'s reader loop and `labelling.js`'s retry loop — iteration over a live handle or a bounded attempt, not a data map |
| data-to-data logic in a component instead of `lib/` | — | none: every route and every derivation the round added went to `lib/` (`jobPoll.js`, `jobStages.js`) |
| a `let` where a `const` holds | 118 | all of them `$state` / `$derived` declarations or a watcher handle — the runes exception |
| a callback binding `this` by accident | 2 | both are prose (`bind:this` excluded); `this.` appears nowhere in the tree |
| a promise chain that can swallow a rejection | 10 | all false positives: `relay.js`'s one-liners return the promise to a caller that awaits it, and `openThoughtBubble`'s `.then` has its `.catch` on the next line |

**Applied — `lib/transcript.js` `blocksOf`.** It declared `const blocks = []` and pushed into it from two
loops: mutation inside a pure data-to-data function, against §4, and a loop where `flatMap` belongs, against
§1. Rebuilt as one array expression — the heading and the metadata line as literals, each message as a
`flatMap` of the three blocks it produces, and the reasoning section as a conditional spread. Verified by
running the module in node over a conversation with a filtered `system` message, a blank assistant reply
and two thought bubbles (one untitled, one null-texted): the Markdown, the counts and the empty-conversation
path all read correctly. `check_frontend.py checked=18 issues=0`, `npm run build` clean.

**Recorded, not applied — the in-place array mutations in `App.svelte`.** `conversations.push`,
`conv.messages.push`, `active.messages.splice` mutate the `$state` arrays in place, where
`lib/conversation.js` is written to a purity rule. This is the same finding recurring `00006` already recorded
(its *Judgement calls*), so it is not re-derived here: the Svelte-idiomatic path is mutation of the reactive
array, and the alternative is every write becoming a copy plus a reassignment. It needs the reader's call, and
it belongs to `00002` (module/interface design) rather than to this file.

### The set against the market — nothing clears the bar

Both searches re-run (`npx --yes skills find javascript functional patterns`,
`npx --yes skills find functional programming`; 541 lines of output):

- The first returns **the installed rulebook itself** at the top — `wshobson/agents@modern-javascript-patterns`,
  **24.5K installs** — and below it eight copies of the same skill at **24 – 220 installs**, plus
  `javascript-mastery` at 5 – 10. Nothing above the `find-skills` bar that is not already installed.
- The second returns **Java** (422), the three `fp-ts` skills already installed as references (124 / 67 / 63),
  BoxLang (52), Swift (8) and Pipelean (10). No plain-JavaScript candidate.

So *The choice, recorded* stands unchanged and is not reopened: the rulebook is still the only candidate that
clears the install bar, the provenance bar and the language fit at once.

### Cost

Run **inline in the parent turn** — no sub-agent, so there is no sub-agent wall-clock and no separate token
figure to record; `_Recurring.md`'s row for `00007` says so rather than carrying a number. What the run
produced is the two measurements above and one applied fix.

## Run of 2026-12-27 — the first round under the count trigger (short form)

**Scope:** the round's own diff — `git diff --name-only round-2..HEAD -- ui/frontend/src`, **27** files under
`.js`/`.svelte` — checked against the rulebook, no whole-frontend sweep, no sub-agents.

**The six classes, scanned mechanically and then each hit opened**, the same method the 2026-12-13 run used:

| class | hits | reading |
|---|---|---|
| mutation where spread / an array method belongs | 4 `for (`, 7 `.push(`, 2 `.splice(`, 0 `.sort(` | **one real finding**, below |
| a loop where `map` / `filter` / `reduce` belongs | the same 4 | one is the finding; the others are a bounded take-one and a stream callback |
| data-to-data logic in a component instead of `lib/` | — | none: the round's derivations went to `lib/` |
| a `let` where a `const` holds | 87 | the `$state` / `$derived` declarations and the stream's own accumulators — the runes exception |
| a callback binding `this` by accident | 2 | both prose; `this.` appears nowhere else in the tree |
| a promise chain that can swallow a rejection | 17 `.then(`, 8 `.catch(` | the stream's reader loop and `openThoughtBubble`'s `.then` with its `.catch` beside it |

### Applied — `lib/markdownBlocks.js`, the same pair of classes fixed once before

`blockify` built its result with `const blocks = []` and a `for` loop pushing into it, which is the pair `00007`
fixed in `lib/transcript.js` on 2026-12-13: **mutation inside a pure data-to-data function against §4, and a loop
where an array method belongs against §1**. It is now one array expression — `filter` for the space tokens and a
falsy guard, `map` for the rest — and `blocks.length`, which was the loop's own bookkeeping for the running index,
is `map`'s second argument and cannot drift.

**Verified by running the module in node**, as the last run did: over `# Title`, a paragraph and a two-item list it
returns `[[0,"heading","Title"],[1,"paragraph","a paragraph."],[2,"list","one two"]]`, and an **empty** input and a
**whitespace-only** input both return `[]` — the same three readings the loop produced. `npm run build` clean in
**301 ms**; `check_frontend.py` **19 checked, 0 issues**.

### Recorded, not applied — the accumulator in `App.svelte`

`App.svelte:502` declares `const labelPromises = []` and `:509` pushes into it from inside the stream's closure, and
`:174`, `:252`, `:314`, `:430`, `:432`, `:440`, `:489` mutate the `$state` arrays in place. This is the **third**
round carrying it — `00006`, `00007` and `00002` all recorded it on 2026-12-13 — and it is not re-derived here: the
Svelte-idiomatic path is mutation of the reactive array and the alternative is every write becoming a copy plus a
reassignment, which needs the reader's call and belongs to `00002` (module/interface design).

**The distinction the finding turns on:** `labelPromises` is a **live accumulator across stream callbacks**, not a
pure function's local, so it is not the class just fixed — `blockify` turns data into data and has no state to
carry. That is why one was applied and the other was not.

### The market search — not due

Step 3 runs **every fourth round**. The last search was **2026-12-13**, at `round-2`; this round is **round 3**, so
it is skipped and the next is due at **round 6**. Recorded so the question is not asked again.

## Verification

- `AGENTS.md` → *Functional JavaScript* names a skill that exists: `ls ~/.claude/skills/modern-javascript-patterns`.
- The install counts, star counts and line counts in *The choice, recorded* are re-measured with the commands
  named there before any of them is reused in another file.
- The task file is in `04_Recurring/` with status RECURRING, and `_Recurring.md`'s *Currently represented*
  line lists it.
- Nothing else runs: this is a review, so its evidence is the diff and the citations.

## Notes

- Installed 2026-12-13 at the reader's request — *"install all of them, decide what is going to give me the
  BEST result for accuracy and 0 bugs or error proning, and use that one, then set a recurring task to revise
  these skills are in check for the current new patterns set"* — with the minimal instructions in
  `AGENTS.md` → *Functional JavaScript* pointing development at the chosen one.
- Distinct from `00003`, which reviews the interface's look and feel; this file covers how the JavaScript is
  written. Overlap is only in the components' event handlers.
- No full form is parked for it. The other five files have one because a full pass was measured; this one has
  never run a whole-frontend sweep, so there is no cost to park and no `03_Postponed/` file. If the reader
  asks for one, the sweep is 15 components and 19 lib modules, and its measurement goes into `_Recurring.md`
  first.
- The four references stay installed: they cost nothing per round unless read, and `00002` (module/interface
  audit) is the place where their ideas about interfaces would land.