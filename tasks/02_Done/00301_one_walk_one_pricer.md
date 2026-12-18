# One Walk, One Pricer — the Estimate and the Schedule Are One Module

**Priority:** 00301
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

`--estimate` and `--phases` price one book through **one walk**, so the two commands cannot give two figures for
the same book, and the availability probe behind them exists once.

## Context

The architecture sweep's strongest candidate (`docs/plan-2026-12-15.md` §6), taken on the reader's choice of
2026-12-15: *"1 — One walk, one pricer."*

Two pricers over one walk, and they already disagreed. `crates/cli/src/estimate.rs` kept the **first** reader
that is not the text layer; `crates/phases/src/plan.rs` kept **all** of them and added `Verify` over the union.
Run over a 70-page, 70-chapter scan the pair returned **21 138.81 s (5 h 52 m)** and **22 538.81 s (6 h 15 m)** —
a **6.6 %** gap between two shipped commands. `Rates::blurred` in `crates/phases/src/rates.rs` was read by
**neither**: zero uses of `rates.blurred` in `crates/`.

Both commands also built the availability probe themselves and each parsed `DATA_CRUNCHER_VISION` with the same
truthy-string test, written twice and untested.

## Steps

1. **Take the shared fact out into its own module** — `crates/phases/src/walk.rs`: classify every page once,
   route it once, and carry `by_class`, `by_shape`, `unrouted` and `worked`. `Page { n, class }` so a pricer can
   read the class when the OCR-rate choice lands.
2. **Make both commands read it.** `plan()` consumes the walk; `crates/cli/src/estimate.rs` is **deleted**, and
   `commands/estimate.rs` reports `phases::plan` directly.
3. **Make the probe one module** — `crates/cli/src/availability.rs`, with `present()` tested in every spelling.
4. **Hold the open gap in a test** rather than hiding it.

## Verification

- **The two commands agree on every book measured**, with `DATA_CRUNCHER_VISION=1`:

  | Book | `--estimate` | `--phases` | `00274`'s record |
  |---|---|---|---|
  | *Sacred Geometry* | **11 m 13 s** | **11 m 13 s** | 11 m 13 s |
  | *The Deep Self* | **1 h 6 m** | **1 h 6 m** | 1 h 6 m |
  | *The Modern Theologians* | **5 h 40 m** | **5 h 40 m** | 5 h 40 m |

- `cargo test -p phases -p cli` — **31 passed, 0 failed** in `crates/phases` (was 24), clippy clean at
  `-D warnings` across the workspace.
- With **no** vision leg, *The Deep Self* prices at **10 m 35 s** rather than 1 h 6 m, because `Verify` is no
  longer priced on an install that cannot run it.

## Completed, 2026-12-15

**What landed.** `crates/phases/src/walk.rs` (new, 5 tests) — the walk. `crates/phases/src/plan.rs` — `plan()`
reads the walk, `complex_pages()` is the walk's own union, and `step_for` takes the walk.
`crates/cli/src/availability.rs` (new, 3 tests) — the probe, once. `crates/cli/src/estimate.rs` — **deleted**, 176
lines and 7 tests, every one of them covered by `crates/phases` already; `main.rs`'s `mod estimate` went with it.

**Two findings the measurement made, and both are in the code.**

1. **`Verify` was priced on an install with no vision leg.** *The Deep Self* priced **28 m 10 s** of a leg the same
   report was saying was absent, because `Verify` runs over the *union* of the legs rather than one bucket, so the
   availability guard the other phases get for free never reached it. `step_for` now guards it on
   `walk.available.vision`, and `a_machine_with_no_vision_leg_does_not_price_the_verification_phase` holds it.
   This is the same class of bug as the one being fixed — the plan pricing a phase the machine cannot run.
2. **The blur classifies as `ImageOnly`, not `Garbled.** *The Deep Self*'s 169 pages are `ImageOnly × 169` on the
   tree, so the earlier guess that `Garbled` is the blurred case was wrong, and `Rates::blurred` still has no
   reader. `a_blurred_book_is_priced_at_the_clean_scan_rate_until_the_geometry_reaches_the_page` holds the gap
   open: it asserts the plan prices at **1.97** and that the measured book ran at **8.97**, and it fails the day
   the choice lands. The distinguishing fact is the **render DPI**, which `PageFacts` does not carry
   (`00274`'s finding 2), so the fix is a change to the extraction contract.

**Aggregation.** Done inline in the main session — no sub-agent — because the file set is one module and two
commands and the measurement is a run of the binary.

## Notes

- **The number is not the same as before; the agreement is.** Before, the two commands gave two figures. Now they
  give one, and it is the one `00274`'s table already recorded, which is the check that the walk did not change
  the arithmetic.
- Related: `00261` (the estimate), `00274` (the schedule and the four books), `00264` (a missing leg is reported),
  `00290` (the verification leg `Verify` prices).
- Filed after the queue rather than inside it: `00300` is the next free number and the queue runs to `00299`.