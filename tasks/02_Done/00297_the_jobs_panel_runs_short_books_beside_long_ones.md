# The Jobs Panel Runs the Short Books Beside the Long Ones

**Priority:** 00297
**Status:** DONE (in branch; landing below)
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Several jobs run at once in the jobs panel, so a clean book is ready today while a badly formatted one takes its
time — with each job's estimate and progress visible.

## Context

The reader: *"there will be batch processing anyway so the jobs side bar can process some ebooks in parallel for
the shorter ebooks to be ready while the longer badly formatted ones take their time to finish."* The CLI already
carries a parallel batch (`crates/cli/src/commands/batch.rs`, `--jobs N` / `DATA_CRUNCHER_JOBS`, floored at one);
`ui/src/jobs.rs` spawns one job per request with no queue, no ordering and no estimate.

## Steps

1. **Order the queue by the estimate** (`00261`), shortest first, so the reader gets usable books early.
2. **Bound the concurrency** — the CPU-bound stages and the single-slot model server are different constraints,
   and the rule has to say which bound applies when.
3. **Show each job's state**: estimate, elapsed, the leg running (`00264`), and what is queued behind it.
4. **Cache the finished edition** so a second chat with the same book never re-scans it
   (`Objectives.md` → *The one drawback, and it is known*).

## Verification

- Two jobs submitted together — one clean, one blurred — finish in the order the queue says, and the panel shows
  both throughout.
- A book already in the library is answered from the cached edition, with no scan.

## Notes

- `UI_Preferences.md` is single-writer: whichever task lands last writes it, and the panel's motion follows the
  one signature by family.

## Progress tracking — queue, bound, panel, 2026-12-17 (parallel lane, worktree `../Cruncher-00297`)

All four steps are implemented; step 4's cache behaviour is pre-existing and was verified live against
the real binary (below). Remaining is landing only: rebuild `ui/static/` and add the
`UI_Preferences.md` entry (single-writer, serial at merge — §21 or later, after `00299`/`00313`).
Branch `task/00297-jobs-queue` from the main tree's
`4a1b36a5f` (same base as the other lanes). Footprint is `ui/` only — `ui/src/jobs.rs`, `ui/src/pipeline.rs`
(one `Clone` derive), `JobsPanel.svelte`, `lib/jobStages.js`, `styles/jobs.css` — disjoint from Claude's
`crates/chunk`+`crates/cli` footprint and from the other lanes' files (note: `ui/src/state.rs`/`main.rs`
deliberately untouched, so this lane and `00313` merge without a shared-file conflict).

**The queue (steps 1–2).** One dispatcher loop owns the waiting list; runners signal completion back
over a channel (which also keeps the future types finite — dispatch→launch→dispatch by await was a
recursive type, measured by the compiler, not anticipated). Bound: `DATA_CRUNCHER_JOBS`, else
`min(4, CPUs)`, floored at one — the CLI batch's precedence, reimplemented in `ui/` because `ui/` does
not depend on the `cli` crate. The bound is on pipeline *processes*; model calls inside a run already
serialise at the endpoint's one slot. Dispatch is shortest-estimate-first with submission order as the
tie-break. An upload's estimate is `crunch --estimate`'s own total (`00261`), parsed back from its
printed duration; a summarising run's is its chunk count × 300 s (the measured chapter rate). No
estimate → queued last, never dropped.

**The board (step 3).** Every job now carries `status` (`queued`/`running`/`done`), `estimate_secs`,
and — in the `/api/jobs` payload — `elapsed_secs` and `queued_ahead` (jobs ahead of it in dispatch
order). The panel lists every job's row (file, status, estimate, elapsed, queue position), counts
running and queued side by side, and polls briskly while either is non-empty.

**Verification, measured 2026-12-17:** `cargo test` in `ui/` — **29 passed, 0 failed** (duration inverse,
bound precedence, shortest-first/FIFO/unestimated-last ordering as pure tests); clippy clean.
`durationText` node check 9/9. `vite build` to a temporary outDir succeeds (worktree `ui/static/`
deliberately not rebuilt — single-writer at landing). **Live, with a fake pipeline binary** (estimate
and sleep by filename kind) against the worktree server at bound 1: submitting blur (est 5 h) → clean
(5 s) → mid (5 m) showed blur `running` (est 18000, elapsed ticking), clean `queued — ahead 0`, mid
`queued — ahead 1`; completion order was blur, **clean**, mid — the clean book jumped the earlier
waiting mid exactly as ordered. **Playwright panel check**: rows rendered `blur.txt · running · est 5h`
and `clean.txt · queued — next · est 5s`, queue line "1 job running, 1 queued — summarising books".

**Step 4 — verified live 2026-12-17 against the real binary (this worktree's build).** A tiny text
book processed once directly (`crunch input/tiny.txt --no-summarize`, exit 0, one archive entry, one
chunk); the same bytes re-uploaded through the UI job path finished **done, exit 0, in 0.5 s** with
`Status: cached` in the job log and the chunk's SHA-256 **unchanged** — no re-scan, no rewrite.
`POST /api/search {"query":"quokka"}` against the running worktree server then answered from that
cached entry (the distinctive word returned in results). Full chat *generation* from the cache was
not exercised (it needs the LLM endpoint); the retrieval-and-skip halves the verification bullet
names are the measured ones. Test entry and input were removed afterwards.
