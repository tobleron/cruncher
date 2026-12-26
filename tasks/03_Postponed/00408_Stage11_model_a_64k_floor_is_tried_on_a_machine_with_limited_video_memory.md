# A 64k floor is tried on a machine with limited video memory

**Priority:** 00408
**Status:** POSTPONED
**Stage:** model
**Created:** 2026-12-25
**Owner:** Agent

## Goal

Take the minimum model context down to a **64k** floor in practice and find out whether a machine with
limited video memory can run the app at all, and how much of the run it can carry at that size.

## Context

The reader, 2026-12-25: *"Make this a postponed task in the future to try to set an imaginary 64k floor
and see if the user with limited VRAM can use cruncher."*

The floor is already the arithmetic's floor — `docs/CRUNCHER_REQUIREMENTS.txt` §1 states a **64k**
minimum and **128k** preferable, and the math is made on the floor number for the inner context. What
has never been measured is the machine: the hardware floor in the reader's own words is **16 GB RAM /
6 GB VRAM** (*"most of the users of this app can handle the small models with this minimum specs"*), and
the model the app runs on is **6.2 GB** resident (`Gemma-4-E4B-Q6_K_P`), which leaves almost nothing for
a 64k window's key-value cache.

The second machine recorded in `docs/feasibility-2026-12-15-model-phases.md` — 16 cores, **62 GB RAM**,
**12 GB VRAM** — is named in six documents and has **no address anywhere in the tree**, so it cannot be
the test machine without an address. The probe settled on 2026-12-25 is the way to find out: whichever
endpoint answers with an image is used, and which one answered is recorded in the run.

Postponed rather than dropped because the run it gates is the whole library, and measuring it before the
smallest book is proved would spend the run's time on the question instead of the work.

## Steps

1. Probe the endpoints at the start of the run and record which one takes an image.
2. Set the inner context arithmetic to a **64k** floor and run the smallest book in `data/input/` —
   **9 pages / 4 MB** — end to end at that size.
3. Record the peak resident memory, the tokens per second, and whether the run completes.
4. Raise the size until the machine fails, and write the largest window that completes as the measured
   floor for that hardware.
5. Write the result beside §1 of `docs/CRUNCHER_REQUIREMENTS.txt`, so the stated minimum is measured
   rather than asserted.

## Verification

The smallest book publishes end to end at a **64k** floor, and the run's own report carries the measured
peak memory and the largest window that completed.

## Notes

- The precondition that blocks it: a machine with limited video memory, and no address for the second one
  recorded in the tree.
- The cost as stated to the reader: a long run is accepted rather than traded (§7), so the measurement is
  of the whole book and not of a sample.
- Related: `00364` (the model is configured outside the source), `00306` (the LLM stress test and the
  capability report).