# CI checks the Python side and the legacy page — never the live UI

**Priority:** 00235
**Status:** DONE
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Give the shipped UI a job in CI: the Rust relay's tests and the Svelte build. Today a broken `main.rs`
or a Svelte syntax error passes CI.

## Context

`.github/workflows/ci.yml` has exactly two jobs, measured 2026-12-13:

| job | steps | what it covers |
|---|---|---|
| `unit` | Python 3.12 and 3.14; `unittest discover -s tests -t .`; `chunk_format.py archive --sample 50` | the Python pipeline and the suite in `tests/` (36 `.py` files, one of them `__init__.py`) |
| `frontend` | `python scripts/check_frontend.py` | the **legacy** inline page (`scripts/templates/page.html`) plus a brace pass over every stylesheet under `ui/frontend/src` |

What no job touches:

- **`cargo test`.** `ui/src/main.rs` carries **11** tests — measured, `cd ui && cargo test --offline` →
  `test result: ok. 11 passed; 0 failed` — including the provider-base normalisation cases and the four
  `strip_page_markers` cases. `UI_Preferences.md` §15 now records that the count is local because
  *"CI runs no cargo job"*.
- **The Svelte build.** `check_frontend.py` never runs `svelte` or `vite`, so a compile error in a
  component, a missing import, or a broken `ui/static/` bundle passes. `ui/static/` is **tracked**
  (the project ships the pre-built frontend by decision), so the artefact CI never rebuilds is the one
  the server serves.
- **Any browser test.** `playwright` is a devDependency (`ui/frontend/package.json`) and **no committed
  spec exists** — `find . -name '*.spec.*'` over the tree returns nothing. Every browser check this
  project has run was a probe under `/tmp`, so none of it survives a clone.

## Steps

1. Add a `rust` job: `cargo test --locked`, and decide whether `cargo fmt --check` joins it.
2. Add a `web` job: `npm ci`, `npm run build`, and fail if the build is dirty against the tracked
   `ui/static/` — or record that the bundle is built by hand and CI only proves it compiles.
3. Decide whether a committed Playwright smoke test joins CI (the :8090 probe already proves
   `title: "CRUNCHER"` and `errors: []`), or stays a local probe with its figures in the commit.
4. Report the added CI runtime, since the two jobs today are the cheap kind.

## Verification

- A pushed branch runs the new jobs and they pass: `cargo test` **11 passed**, `npm run build` clean.
- A deliberate break fails the job — one bad line in `main.rs`, one bad expression in a component — and
  the failure names the file.
- `README.md:233` (the CI paragraph) still describes what CI runs, after the change.

## Notes

- `README.md:233` is accurate today: it names the unit suite, the chunk-format check and the frontend
  check, and none of those steps is wrapped in `|| true`. The gap is what CI does **not** run, so the
  paragraph changes with step 1-3.
- The Rust job needs crates.io access on the runner (`Cargo.lock` exists, so `--locked` is the honest
  flag). If the runner cannot reach the network, say so in the task rather than leaving a job that
  passes vacuously — `00109` is the precedent for a CI step that could never fail.
- `00091` (browser smoke tests and CI) predates the Vue → Svelte switch (`0120`), so whatever it added
  for the old frontend is not running now.

## Completion note — 2026-12-13

Two jobs added to `.github/workflows/ci.yml`, which now has four (`unit` :5, `frontend` :32, `rust` :50,
`web` :75). The two current jobs are Python-only, so before this neither the Rust relay nor the Svelte
build was covered by anything.

### Step 1 — the `rust` job (`ci.yml:50-73`)

`cargo test --locked` from `ui/` (`working-directory: ui`), on `dtolnay/rust-toolchain@stable` because
ubuntu-latest ships no cargo.

- **`--locked` is the honest flag.** `ui/Cargo.lock` is tracked, so the job asserts the lock and
  `Cargo.toml` agree — not a hypothetical, since `00230` is renaming the crate right now
  (`ui/Cargo.toml` → `cruncher`, lock rewritten in the same tree). The job is name-agnostic, so the
  rename does not touch it.
- **The runner needs crates.io access.** `ui/target/` is gitignored, so a fresh checkout has no compiled
  dependencies and the first run downloads the locked crates; the job needs egress and cannot pass
  vacuously. That is the difference from `00109`'s `|| true` step, which could never fail.
- **`cargo fmt --check` does not join it.** Measured `cd ui && cargo fmt --check` → **exit 1, 41 diffs,
  every one in `ui/src/main.rs`**. Joining it would ship a red job on day one, and clearing it means
  rewriting `main.rs`, which is outside this task's file set (`00230` is editing that file in parallel).
  Recorded in a YAML comment at `ci.yml:64-67` and in `README.md`; it wants its own task.

### Step 2 — the `web` job (`ci.yml:75-115`)

`npm ci` + `npm run build` from `ui/frontend`, then a step that **fails when the build is dirty** against
the tracked `ui/static/`. Chosen over "the bundle is built by hand" because the rebuild is not merely
equivalent in intent — measured, `diff -r` of a fresh build against `ui/static/` reports **no differences
at all**, 21 files, byte-identical, hashed asset names included. So a non-empty diff means a component
changed and the bundle was not rebuilt, which is exactly the drift the tracked bundle invites.

- The check is `git status --porcelain -- ui/static` (not `git diff`), so a *deleted* or extra file fails
  too, not just a modified one.
- `actions/setup-node@v4` with `node-version: "22"` — the floor `vite@8.4.2` declares (`^20.19.0 ||
  >=22.12.0`) — and `cache: npm` keyed on `package-lock.json`. A dev machine runs Node 25; the pin is the
  LTS the build's own engine field asks for, and the drift check is what catches a divergence if there is one.

### Step 3 — no Playwright job

Stays a local probe. `playwright` is a devDependency and **no `*.spec.*` exists anywhere in the tree**
(`find` returns nothing, re-measured), so `npx playwright install chromium` (~150 MB on the runner) would
buy a step with nothing to run — the same vacuity class as `00109`. Recorded in a YAML comment at
`ci.yml:105-110`. A committed spec would join the `web` job; `00091` predates the Svelte switch, so
nothing it added is running.

### Step 4 — added runtime

| job | local cost (dev machine) | runner cost |
|---|---|---|
| `rust` | warm `cargo test --offline` **0.03 s**; cold compile in a scratch tree **9.6 s wall** (38.7 s user, 458 % cpu, warm registry) | **estimate** — toolchain step, crates.io download and a compile on 2 vCPU; a cold run is minutes, not seconds |
| `web` | `vite build` **0.77 s wall** (vite reports 234 ms after 377 modules) | **estimate** — `npm ci` dominates; `cache: npm` amortises it after the first run |

The two jobs added are the expensive kind, unlike the Python jobs — the runner figures are estimates, not
measurements, because no run has happened yet; the first push on a branch measures them.

### How to verify

- `cd ui && cargo test --offline` → `test result: ok. 11 passed; 0 failed` (same 11 tests, exit 0).
  `cargo test --locked --offline` → exit 0, so the lock is in step with `Cargo.toml`.
- `cd ui/frontend && npx vite build --outDir /tmp/dc_235/static` → exit 0, `✓ built in 234ms`, 377 modules.
  The `--outDir` flag overrides `vite.config.js`'s `outDir`, so `ui/static/` stayed untouched (the
  tree-wide `git status` shows no change under it). Two warnings print and do not fail the build:
  `TabBar.svelte:132` a11y click-without-keydown, `Dialog.svelte:87` deprecated `<slot>` — the second is
  `00231`'s subject, not this one's.
- A deliberate break fails and names the file: `-> u32 { "not a number" }` appended to a scratch `main.rs`
  → `error[E0308] --> src/main.rs:1203:38`; an unclosed `<span>` appended to a scratch `TabBar.svelte` →
  `Build failed with 3 errors: … src/components/TabBar.svelte:179:42`.
- The drift step exercised both ways: clean → exit 0; `index.html` rewritten → exit 1 with
  `M ui/static/index.html` and the `::error` line.
- `yaml.safe_load` on the workflow parses; four jobs, `rust` 3 steps, `web` 5 steps, working directories
  `ui` and `ui/frontend` as intended.

### What ran alongside

`00229` (menu-bar squares and idle tabs → `ui/frontend/src/`) and `00230` (crate and binary naming →
`ui/Cargo.toml`, `ui/Cargo.lock`, `ui/src/main.rs`, `ui/frontend/package*.json`) were in flight on disjoint
files; this task owns `.github/workflows/ci.yml`, `README.md`'s CI paragraph and the task file, and touched
nothing under `ui/`. `ui/static/` was **not** rebuilt and `UI_Preferences.md` was not written — its §15
still says the 11-test count is local because *"CI runs no cargo job"*, which this task makes false; that
wording belongs to whichever task writes `UI_Preferences.md` last.

### Left for the reader

1. `UI_Preferences.md` §15 wording (see above) — reported, not edited.
2. `cargo fmt --check`: 41 diffs in `ui/src/main.rs`. It wants its own task; until then it stays out of CI.
3. The Node pin (22 vs the 25 on a dev machine) — the drift check will settle it on the first run.
4. Whether `playwright` stays an unused devDependency or a committed spec replaces the `/tmp` probes.
