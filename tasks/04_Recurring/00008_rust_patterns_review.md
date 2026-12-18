# 00008 — The Rust skills, re-checked against the code they govern (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-13
- **Owner:** Claude Code
- **Skills:** `apollographql/skills@rust-best-practices` — the rulebook — installed globally 2026-12-13
  (26.1K installs, 142 stars, MIT, pushed 2026-12-08; 94-line `SKILL.md` + 2 813 lines across nine chapters),
  and `wshobson/agents@rust-async-patterns` beside it for the async half (23.5K installs, **43 549 stars**,
  MIT, pushed 2026-12-12; 95 + 423 lines).

## Goal

Keep the two Rust skills matched to the code they govern: the rulebook's chapters against the Rust that exists
now — **nine crates at the repository root plus `ui/` as a second workspace**, the shape task `00244_rust_migration.md`
landed in — and the installed pair against what is now available in the market.

## Why it recurs

Runs after every round of completed tasks (when `00_Pending/` is empty) and never completes — no status
change, no move (`../_Recurring.md`). The Rust half is the one part of this project that is about to change
shape rather than grow, so a rule that was true of a single binary is a drift candidate the round the
migration lands.

## The choice, recorded — do not re-litigate without new evidence

Measured 2026-12-13 (`npx --yes skills find rust`, `gh api repos/…` for stars and pushes):

| skill | installs | source repo | stars | what it is written for |
|---|---|---|---|---|
| **`rust-best-practices`** ← `apollographql/skills` | **26.1K** | apollographql/skills | 142 | **plain Rust + Cargo**, Rust 1.70+ |
| `rust-best-practices` ← `rust-axum-kit.surge.sh` | 18.3K | a `surge.sh` domain, no repo | — | same name, no provenance to check |
| **`rust-async-patterns`** ← `wshobson/agents` | **23.5K** | wshobson/agents | **43 549** | Tokio: tasks, channels, streams, async errors |
| `rust-testing` ← `affaan-m/ecc` | 16.4K | affaan-m/ecc | 322 358 | testing only |
| `rust-patterns` ← `affaan-m/ecc` | 14.3K | affaan-m/ecc | 322 358 | patterns, no framework |
| `rust-skills` ← `leonardomso/rust-skills` | 8.6K | leonardomso/rust-skills | 836 | a bundle |

Two grounds, the same two `00007` uses for JavaScript:

1. **Fit.** The rulebook is written for plain Rust and Cargo with no framework, and its chapters are the ones
   this codebase would hit first: borrowing versus cloning and `Copy` (ch. 1), **workspace Clippy configuration**
   (ch. 2 — eleven crates need one lint set at the root, not eleven), profiling before optimising (ch. 3), and
   `Result` with `thiserror` / `anyhow` and an error hierarchy (ch. 4 — which is what Phase 1's extraction
   contract needs, because a failed stage has to name itself). `rust-async-patterns` covers the half that *is*
   async: the Axum relay and the `tokio` job runner.
2. **Provenance.** Both clear the `find-skills` bar — ≥1K installs and a repo with real stars — and both are
   MIT. The `wshobson/agents` install is the same source the project already trusts for `modern-javascript-patterns`.

The runner-up by installs is the same skill name from `rust-axum-kit.surge.sh`, which resolves to no repository,
so its stars cannot be checked; it is recorded rather than installed.

## Short form — what actually runs every round

**Gate:** runs only if the round's diff touched `ui/src/` or `crates/` (`_Recurring.md` table). The market search (step 3) runs **every fourth round**, not every round.


1. Read `AGENTS.md` → *Rust*, then the rulebook: `SKILL.md` and the chapters the round's code touches —
   ch. 1 (borrowing, `Copy`, iterators), ch. 2 (Clippy), ch. 4 (errors). Ch. 3 and 5–9 only when the round
   measured performance or wrote tests.
2. Take **the round's own Rust diff** (`git diff --name-only <previous round close>..HEAD -- ui/src crates`)
   and check it against those chapters. No whole-tree sweep, no sub-agents.
3. Apply the quick, high-confidence findings; file the ones that need a decision (`00006` → *The rule for
   acting*).
4. Re-run `npx --yes skills find rust` and report anything that now clears the bar.

**Stop rule:** one pass over the round's Rust diff. **Measured cost:** none yet — this file is new, and its
wall-clock and tokens go into `_Recurring.md`'s cost table on the first run that has any.

## Steps

1. **Rules against the code.** Read the rulebook. Then read the round's Rust diff and look for, in `ui/src/`
   and the crates: a `clone()` where a borrow would do; an `unwrap()` on a value that can fail; a `panic!`
   where a `Result` belongs; an error type that is a `String`; an indexed loop where an iterator belongs; a
   lint the workspace would reject.
2. **Act on what is found.** Quick and high-confidence → applied in the same run, named in the commit. Needs
   the developer's decision → a task file in `00_Pending/`. Neither → reported and left where it is.
3. **The set against the market — every fourth round only** (count rounds since the last search in the run log; other rounds skip this step). `npx --yes skills find rust`. A candidate that clears the bar *and* is
   written for plain Rust reopens *The choice, recorded*; anything else is filed as a reference at most. Record
   the result either way, so the question is not asked again next round.
4. **Record the run.** Costs and any new short form into `_Recurring.md`; any settled decision into
   `AGENTS.md` → *Rust*.

## Verification

- `AGENTS.md` → *Rust* names skills that exist: `ls ~/.claude/skills/rust-best-practices ~/.claude/skills/rust-async-patterns`.
- The install counts, star counts and line counts in *The choice, recorded* are re-measured with the commands
  named there before any of them is reused in another file.
- The task file is in `04_Recurring/` with status RECURRING, and `_Recurring.md`'s *Currently represented*
  line lists it.
- Nothing else runs: this is a review, so its evidence is the diff and the citations.

## Notes

- Installed 2026-12-13 at the reader's request — *"Add a new skill for best rust development patterns and tell
  me when we will continue migration"* — with the minimal instructions in `AGENTS.md` → *Rust*.
- Distinct from `00001` (architecture: where a module's concerns are) and `00002` (seams: where a module's
  interface leaks). This file covers how the Rust is written. Overlap is only in the error types.
- **The baseline moved, so the first real audit is the next round.** This file was written before Phase 1 of
  `00244_rust_migration.md` landed, when the Rust was one Axum binary (`ui/src/`, ten files, `cargo test` 14
  passing) and the workspace had no source in it. The migration is done (`tasks/02_Done/00244_rust_migration.md`):
  **nine crates** at the repository root (`extract`, `archive`, `chunk`, `search`, `chat`, `summarize`,
  `editorial`, `cli`, `llm` — the manifest carries nine `members`, not the eleven planned, because two never
  arrived: `crates/web` became `ui/` and `crates/quality` stayed an empty directory), `ui/` a second workspace of
  its own with twelve source files, **177 tests passing and 0 failing** across the workspace plus **26** in `ui/`,
  and 17 `#[ignore]`d parity jobs that need the library on disk. A run now has real code to bite on, so it
  reports drift rather than the market and the chapters.
- The one-lint-set rule is load-bearing and worth checking each round: `Cargo.toml` sets `[workspace.lints.clippy]`
  once at the repository root (`all`, `redundant_clone`, `clone_on_copy`, …) and every crate opts in with
  `[lints] workspace = true`; `ui/` is a second root and sets its own. `ci.yml` runs
  `cargo clippy --locked --workspace --all-targets -- -D warnings` at each root, so a per-crate lint set that
  drifts from the workspace's fails CI rather than passing quietly.
- No full form is parked for it. `00001` and `00002` carry one because a full pass was measured; this one has
  never run a whole-tree pass, so there is no cost to park and no `03_Postponed/` file.