# One measured accessibility and motion pass over the new UI

**Priority:** 00231
**Status:** POSTPONED
**Stage:** app
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Sweep the shipped UI (`ui/`) once, measured rather than by eye, for the four things a reader cannot
see from the page: contrast in every state, keyboard focus, announced state changes, and motion a
reader asked to remove. Fix what is measured wrong; record what is a decision.

## Context

Two items were fixed during recurring `00006` (commit `67170873`) and are **not** repeated here:

- `.book-hero` animated on `appear` but was missing from `styles/reduced-motion.css`, whose list is
  exhaustive by name (`UI_Preferences.md` §2). Added.
- `.note-input` had `outline: none` with no replacement, so keyboard focus was invisible;
  `.note-form:focus-within` now carries the ring, as `composer.css` does for the composer.

What is left, with its evidence:

- **The pending label's contrast, measured and left open by `00194`.** Its completion note ends: *"The
  pending state's contrast is the pre-existing `--fg-muted` on `--surface-muted` pair, carried as
  known rather than fixed"* — **3.44 – 7.06** across the 24 palettes, **below AA on 13 of 24**, none
  under 3:1. The same pair is what `00162`, `00172` and `00178`'s remedy records carry.
- **Muted metadata at small sizes.** `.jobs-count` is `--fg-muted` at **10.5 px** (`styles/jobs.css:28`,
  described at `styles/brand.css:86`), and the queue line is `--fg-muted` at 11.5 px
  (`styles/jobs.css:41`). Neither has a measured contrast figure on the record.
- **The sweep itself has never run.** `00088` (accessible on small screens) and `00040` (visible focus
  rings) predate the Svelte rewrite; no measurement of the current components exists.

## Steps

1. Measure, per state and per palette (the 24 in `THEMES`): the resting, pending and open label; the
   muted metadata; every `--fg-muted` text at its own size. Report the range and the count below AA,
   as `00194` did.
2. Walk every interactive control for a visible focus state — the `outline: none` sites and whatever
   replaces them — at both the compact width and the split width.
3. Check that every state change a reader cannot see is announced: `role="status"` / `aria-live` on the
   job board, the panel error, the note save, the theme switch.
4. Confirm the reduced-motion list is still exhaustive by name against every animated selector in
   `ui/frontend/src/styles/`, and that nothing animates outside it.
5. Fix what is measured wrong; for anything that needs a decision (a token change, a palette change),
   file it and say which.

## Verification

- `belowAA: []` per state, or a recorded exception per state with the reason.
- `scripts/check_frontend.py` → `checked=1 issues=0`; `npm run build` clean; the :8090 probe
  (`title: "CRUNCHER"`, `errors: []`) after a rebuild.
- The reduced-motion sweep lists every animated selector by name, with no name in the list that no
  selector uses (the `.pair-backdrop` case from this round is the failure mode to avoid).
- Every figure in the report is backed by the command that produced it.

## Notes

- The measurements belong in the report and the task record, not in `UI_Preferences.md` — §12's opening
  line puts "a label's word ceiling, one card's row height" in the component's comment and the task
  record, and this is the same kind of figure.
- Two writers: `UI_Preferences.md` and `ui/static/` are single-writer, so a rebuild lands last.
- Run the probes against :5173 (the dev server) or rebuild first — :8090 serves the built bundle.

---

## POSTPONED — 2026-12-13

**Status:** POSTPONED. Stopped at the reader's instruction with the other stopped sub-agent (00229), to clear
the round and start the Rust migration's Phase 0 oracle. Nothing was fixed and nothing was broken: the agent had
reached the measurement half only ("I'll start by reading the key files to understand the current state").

**The precondition.** Step 5's fix half cannot run without a reader decision, because the measured answer is not
a per-site fix — it is a token change across 24 palettes. The measurements are below, so the decision can be
made from this file without re-running anything. Step 3 (announced state changes) was never reached, so a resume
starts mid-sweep rather than at the end of it.

**Why it is not in `UI_Preferences.md`.** Per this file's own Notes, these are measurements, and §12's opening
line puts that kind of figure in the task record. They are recorded here for that reason and for the reason
`/tmp` is not durable.

### Contrast — 24 palettes, `contrast.json` with `errors: []`

| state | size | range | below AA | under the 3:1 floor |
|---|---|---|---|---|
| `label-resting` | 12.5 px | 5.17 – 17.21 | 0 | 0 |
| `label-pending` | 12.5 px | 3.44 – 7.06 | **13** | 0 |
| `label-open` | 12.5 px | 6.29 – 19.79 | 0 | 0 |
| `meta-jobs-count` | 10.5 px | 4.34 – 8.59 | **1** | 0 |
| `meta-queue` | 11.5 px | 4.34 – 8.59 | **1** | 0 |

By bucket (resting / hint): page 4.62 – 9.46, 0 below AA; muted 3.44 – 7.06, **13**; raised 4.34 – 8.59, **1**;
selected 2.67 – 5.70, **19** (hints 2.34 – 4.62, **23** below AA and **9** under the floor); glass 4.48 – 8.78, 1.
The reasoning bulb is 1.24 – 1.55, below AA on **all 24** — by design, at ~7 % visibility (the reader asked for
*barely visible*, then for +5 % on top of that).

**Totals: 51 measured sites, 47 with a below-AA palette, worst 2.67.** The dimmest palette is `espresso` almost
everywhere; `blackMetal` for the bulb. Two figures the record did not have are now measured: `.jobs-count`
(10.5 px) and the queue line (11.5 px) both sit at 4.34 – 8.59, below AA on one palette each.

### Focus — `focus.json` with `errors: []`

44 focusable sites at the split width, 27 with a resting focus state; 42 / 25 at the compact width.
`outlineNoneSites: []` — the `00194`-era `outline: none` sites are all replaced now. Seven cards inspected,
**0 leaks** in both viewports. **Two controls have no visible focus state and are not reachable by it**:
`button.send-btn` (32 × 32) and `button.note-add-btn` (30 × 30) — `noVisibleState` and `notFocusable` name the
same two. That is the smallest fixable item in the whole sweep.

### Motion — `/tmp/dc_231/data/motion-sweep.txt`, produced by `/tmp/dc_231/scripts/sweep.py`

A comment-stripped, nesting-aware parse of every stylesheet and every Svelte `<style>` block: **19 animated
selectors, 18 names in the reduced-motion list, 2 gaps, 2 dead names.**

- **Gaps** (animated, not in the list): `.cursor` — `styles/motion.css:26`, `animation: blink 1s steps(1)
  infinite`; `.right-pair` — `styles/reduced-motion.css:50`, `transition: transform var(--motion-enter) …` inside
  `@media (max-width: 760px)`, so the sweep read it as a plain block until the parser carried the media context.
- **Dead names**: `.pair-dialog` — live in the UI (`ModeDialog.svelte:72` as a `slotClass`, `styles/dialog.css:70`
  sets a width only) and never animated, so its list entry is dead; `.side-col` — live at `App.svelte:942`, never
  animated. Neither is the `.pair-backdrop` failure mode in *Verification* above, but both are the same shape.

### Resume path

The measurements live in `/tmp/dc_231/` — `data/contrast.json` (20 377 B), `data/focus.json` (39 701 B),
`data/colour-inventory.txt` (8 878 B), `data/motion-sweep.txt`, `data/pytest-full.txt`, and the three scripts
`sweep.py`, `colour_inventory.py`, `list_anim.py`. **`/tmp` is not durable**: a reboot clears them, and the
figures above are the copy of record. Re-run the scripts rather than trusting the summary if the files are gone.
