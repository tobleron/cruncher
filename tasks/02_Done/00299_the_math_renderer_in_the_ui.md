# The Math Renderer in the UI

**Priority:** 00299
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A math-heavy book's **chat answers and chunk previews render their mathematics** — `$ax^2 + bx + c = 0$` and
`$$x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$$` come out as typeset equations rather than as TeX source.

## Context

Measured 2026-12-15 (`docs/markup-formats.md` → *The worst case*): `ui/frontend/package.json` carries **no math
renderer** — `marked`, `@iconify/svelte` and `jspdf`, nothing else. So `$…$` arrives as literal text and the answer
shows `$$x = \frac{-b \pm \sqrt{b^2-4ac}}{2a}$$` as characters.

The reader's decision, 2026-12-15: **add a renderer**, rather than prompt the model to emit MathML — deterministic,
and independent of what the model does on any one answer.

Two facts that shape the work:

- **`marked` passes raw HTML through** at the Visual HTML level (`ui/frontend/src/styles/chat.css`, task `00163`),
  so a renderer can be wired at the same seam without fighting the parser.
- **The stored form does not change.** CommonMark holds the TeX source, which is what a math engine reads, so
  nothing upstream moves — this is a rendering concern and not a storage one.

## Steps

1. **Pick the renderer on measurement**, not on reputation — KaTeX and MathJax measured over the four equations the
   format study used, and over a non-Latin case, since `00255` measured 639 Arabic characters.
2. **Wire it at the `marked` seam** as a pure module in `ui/frontend/src/lib/`, per `AGENTS.md` → *Functional
   JavaScript*: the substitution is data in, data out, and the component stays free of the logic.
3. **Decide the escape rule.** A fenced code block must keep its `$` literal, or a code sample stops rendering.
4. **Cover both surfaces** — the assistant's answer and the chunk preview, which render the same markdown.

## Verification

- The four equations from the format study render in an answer, and a fenced code block still shows its `$`.
- The chunk preview of a math-heavy chapter renders the same way.

## Notes

- **One new frontend dependency**, and `modern-javascript-patterns` binds how it is wired: no mutation, the
  substitution in `ui/frontend/src/lib/` rather than in a component.
- Related: `00295` (the same mathematics in the EPUB and the PDF), `00283` (the markdown check, which is the same
  problem on the storage side).

## Completion note, 2026-12-17 — KaTeX, wired, verified in a worktree

Done in the worktree `../Cruncher-00299` on branch `task/00299-math-renderer` (base `4a1b36a5f`), off the main
tree while task `00326`'s router was uncommitted there. **Not landed**: `ui/static/` rebuild and the
`UI_Preferences.md` entry are single-writer and happen serially at landing (below).

**The renderer, picked on measurement** (step 1), over the format study's equations (`docs/markup-formats.md:177,188`)
and two non-Latin cases, node bench 2026-12-17:

| | KaTeX 0.19.1 | MathJax (`mathjax-full` 3.2.1) |
| --- | --- | --- |
| inline quadratic | 0.092 ms/render | 0.479 ms/render |
| quadratic formula | 0.089 ms/render | 0.536 ms/render |
| completing the square | 0.091 ms/render | 0.704 ms/render |
| infinite sum | 0.096 ms/render | 0.584 ms/render |
| bundle | `katex.min.js` 273 081 B, gzip 76 622 B | multi-MB components (`mathjax` pkg 19 MB on disk) |
| shape | synchronous `renderToString(tex, {displayMode})` | asynchronous DOM typesetting pass in the browser |

KaTeX's synchronous string-in/string-out is the shape `markdownBlocks.js` already is (per-token `{@html}` while
streaming); MathJax would have needed a post-mount pass under every streamed block. Non-Latin: Arabic inside
`\text{}` and Arabic-Indic digits survive in KaTeX's output (the characters are in the visual spans; the browser
falls back past the KaTeX faces, which carry no Arabic glyphs) — measured, not assumed.

**The seam** (steps 2–3): a new pure module `ui/frontend/src/lib/math.js` — `renderMath(html)`, HTML in, HTML out —
called from `markdownBlocks.js`'s `renderOne` on `marked`'s already-rendered HTML, so TeX never passes through the
prose parser. The escape rule is structural: `<pre>`/`<code>` segments and tags are split out and passed through
untouched, so a fenced sample keeps its `$` literal and a `$` in an attribute is never substituted. Inline follows
the `tex_math_dollars` shape (no leading/trailing space, closing not followed by a word character), which is also
what keeps "$5 and $10" from becoming an equation. Unparsable TeX renders as its own source; `trust: false`.

**Both surfaces** (step 4): measured by grep, there is exactly **one** markdown-rendering surface in the frontend —
`ChatPane`'s assistant blocks through `blockify()` (the only `{@html}` markdown sink; `BrandMark` is icon markup).
No separate chunk-preview renderer exists to cover; chunk evidence reaches the reader inside assistant answers, and
the user bubble is plain text by design. Wiring the one seam covers every surface there is.

**Verification, measured:** a one-off node harness (no frontend test harness exists to add to) driving the real
`blockify()` — **12 passed, 0 failed**: the four equations render (`katex` / `katex-display` present, no raw TeX
shown), fenced and inline code keep `$` literal, currency pair and unclosed `$` untouched, invalid TeX falls back
to source, Arabic kept, attribute `$` untouched, `\$` literal with real math still rendering. `vite build` to a
temporary outDir succeeds (19 KaTeX `.woff2` emitted; the worktree's `ui/static/` was deliberately not rebuilt);
`scripts/check_frontend.py`: 19 stylesheets, 0 issues.

**Landing (serial, in the main tree, after `00326`'s router commits):** merge `task/00299-math-renderer`, then
`cd ui/frontend && npm install && npm run build` to rebuild the single-writer `ui/static/`, and add the
`UI_Preferences.md` entry recording the renderer choice. The licence entry is already in `ui/frontend/LICENCES.md`.

---

## Progress tracking — handoff to the Claude session in the main tree (2026-12-17)

Written at the reader's request so the session that owns the main tree can land this without re-deriving anything.
This section is the git record; the completion note above is the engineering record.

### Where things are

- **Worktree:** `../Cruncher-00299` (i.e. `/Users/r2/Desktop/Cruncher-00299`), created with
  `git worktree add -b task/00299-math-renderer ../Cruncher-00299 HEAD`.
- **Branch:** `task/00299-math-renderer`, based on `4a1b36a5f` (the main tree's HEAD when the worktree was cut;
  that commit is the pre-task checkpoint — no separate pre-task commit was made, per the AGENTS.md skip rule).
- **Done commit:** `72de0a7` — `feat: chat answers render their mathematics as equations (00299)`. This handoff
  section is a follow-up `docs:` commit on the same branch; `git log --oneline task/00299-math-renderer` shows both.
- **The OpenCode session** that did this work moved its working directory into the worktree
  (`tools.opencode.session.move`). It is not the Claude session and holds no locks on the main tree.

### State of the main tree at handoff (verify before landing — it will have moved)

At the last check (2026-12-17, after the commit above): branch `feature/ui-chrome-and-figures` still at
`4a1b36a5f`, with exactly Claude's own uncommitted `00326` router work and nothing from this task:

```
 M crates/chunk/src/lib.rs
 M crates/cli/src/args.rs
 M crates/cli/src/commands/mod.rs
?? crates/chunk/src/page_class.rs
?? crates/cli/src/commands/route.rs
```

This task never wrote to the main tree, never staged there, and never reset or stashed anything. If the main tree
now shows files under `ui/frontend/`, they are not from this branch until you merge it.

### What the branch changes (8 files, all committed in `72de0a7`)

| File | Change |
| --- | --- |
| `ui/frontend/src/lib/math.js` | **new** — pure `renderMath(html)`: KaTeX substitution on rendered HTML, `<pre>`/`<code>` and tags protected |
| `ui/frontend/src/lib/markdownBlocks.js` | `renderOne` now returns `renderMath(marked.parser([token]))` |
| `ui/frontend/src/main.js` | imports `katex/dist/katex.min.css` first in the cascade |
| `ui/frontend/package.json`, `package-lock.json` | adds `katex` 0.19.1 (the only new dependency) |
| `ui/frontend/LICENCES.md` | KaTeX MIT entry |
| `tasks/00_Pending/00299_…md` → `tasks/02_Done/00299_…md` | this file, moved by the lifecycle (`git mv`, then status edits) |

Deliberately **not** in the branch: `ui/static/` (single-writer; rebuilt at landing) and `UI_Preferences.md`
(single-writer; entry added at landing). `frontend/node_modules/` is gitignored in both trees.

### What was done, in order (for audit, not to repeat)

1. Read the live Claude session (`~/.claude/projects/-Users-r2-Desktop-Cruncher/cbc3fd75-….jsonl`, tail only) and
   `git status`; identified Claude's footprint as `crates/chunk` + `crates/cli` on `00326` round 3½.
2. Cut the worktree above; moved this task `00_Pending → 01_In_Progress` **inside the worktree only**.
3. Measured KaTeX vs MathJax in a throwaway bench (not committed; numbers in the completion note above).
4. Implemented `lib/math.js` per `modern-javascript-patterns` (const, pure functions, no mutation) and wired
   `markdownBlocks.js` + `main.js`; `npm install katex` in the worktree's `ui/frontend/`.
5. Verified: one-off node harness over the real `blockify()` (**12 passed, 0 failed**), `vite build` to a
   temporary outDir (19 KaTeX `.woff2` emitted), `scripts/check_frontend.py` (19 stylesheets, 0 issues).
6. Moved this task to `02_Done/`, status `DONE`, and committed `72de0a7` with explicit paths (never `git add -A`),
   message via `git commit -F <file>` per AGENTS.md.

### Landing checklist for the Claude session (in this order, in the main tree)

- [ ] **Commit your own `00326` work first**, explicit paths only (the 5 paths above, as they then stand), so the
      merge lands on a clean tree. Do not merge while a `crunch` run you started is still in flight.
- [ ] **Merge:** `git merge task/00299-math-renderer`. Expected clean — the branch touches `ui/frontend/*` and this
      task file only, disjoint from `crates/chunk` + `crates/cli`. If `tasks/02_Done/00299_…md` conflicts because
      you also moved it, take the branch version (it carries the completion note) and re-check `git status`.
- [ ] **Rebuild the single-writer bundle:** `cd ui/frontend && npm install && npm run build` — this rewrites
      `ui/static/` (now including the KaTeX CSS/JS and 19 font files) in the main tree.
- [ ] **Add the `UI_Preferences.md` entry** (next numbered section, §21 at handoff): the renderer choice is a
      design decision; record KaTeX, the measured figures, and the code-protection escape rule at the file's own
      grain (global rule, not component detail).
- [ ] **Commit the landing**, explicit paths, message file + `git commit -F`: e.g.
      `build: rebuild ui/static with the KaTeX math renderer (00299)` for `ui/static/**`, and a `docs:` commit for
      `UI_Preferences.md`. Skip the post-commit only if nothing changed.
- [ ] **Verify in the built app:** ask a math question whose answer contains `$ax^2 + bx + c = 0$` and a display
      equation; confirm typeset equations, and that a fenced code block containing `$` still shows it literally.
      Re-run `python3 scripts/check_frontend.py` (expect 19 stylesheets, 0 issues).
- [ ] **Clean up the worktree** (only after the merge and rebuild are verified):
      `git worktree remove ../Cruncher-00299` from the main tree, then optionally
      `git branch -d task/00299-math-renderer` (plain `-d` refuses if unmerged — that refusal is the safeguard).

### If anything above looks wrong

- **Nothing to salvage?** Before merging, the branch is disposable: remove the worktree and
  `git branch -D task/00299-math-renderer`. The main tree was never modified by this work, so no rollback there.
- **After merging:** ordinary `git revert` of the merge/build commits; `ui/static/` rebuilds deterministically
  from `ui/frontend/` at any commit.
- **One judgment call to re-check at landing:** `INLINE` in `lib/math.js` uses lookbehinds
  (`(?<![\w$\\])`, `(?![\w$])`) — fine on current browsers; if a target browser ever lacks them, the failure is a
  thrown `SyntaxError` at import, i.e. loud, not silent.

---

## Integration record, 2026-12-17 17:2x — the seven lanes, merged and verified off Claude's commit

Written by the OpenCode session that cut the lanes, in the integration worktree `../Cruncher-integrate`
(branch `integrate/lanes-2026-12-17`, based on `4e4edb62f`). This supersedes the per-lane "merge later" steps
for the reader who lands it all at once.

**State.** All seven lane branches are merged here with no conflict: `task/00302-per-page-confidence`,
`task/00293-book-assembly`, `task/00295-publisher-epub`, `task/00304-model-pass-evictions`,
`task/00299-math-renderer`, `task/00313-dictionary-chat`, `task/00297-jobs-queue`. On top of the merges:
`b78a09a` wires `00302`'s **emission** (`chunk::map::confidence_tsv`, written by ingest into the staging
entry on paged sources) and `8851e3a` fixes a parallel-test flake in the dictionary fixture
(pid-only temp file, now per-call random).

**Verification on this branch (2026-12-17):** root `cargo test -p archive -p chunk -p summarize -p phases
-p publish -p cli` passed (archive 11, chunk 249, cli 62, phases/publish/summarize green); the one CLI
failure was `chat_cli_parity`'s Python interpreter not resolving inside a worktree, and it passes with
`DATA_CRUNCHER_PYTHON` named. `ui/` `cargo test` **32 passed** three runs in a row; `cargo clippy --locked
--workspace --all-targets -- -D warnings` clean at the root and in `ui/`.

**Landing.** The main tree is the Claude session's working tree and it is active (it committed
`4e4edb62f`, then `1de09fa7b`, with `crates/chunk/src/seam.rs` dirty at the last check), so landing is
one fast-forward `git merge integrate/lanes-2026-12-17` in the main tree **when that session's tree is
clean and it is not mid-round** — then the single-writer pair: rebuild `ui/static/`
(`cd ui/frontend && npm install && npm run build`) and write the `UI_Preferences.md` entries for
`00299` (math renderer), `00313` (dictionary popover) and `00297` (per-job rows) in one pass.
`00292`/`00311`/`00321`/`00322` remain the Claude session's in-progress files and are not part of this
branch.