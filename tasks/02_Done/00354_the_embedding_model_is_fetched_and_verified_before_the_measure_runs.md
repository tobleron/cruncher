# The Embedding Model Is Fetched And Verified Before The Measure Runs

**Priority:** 00354
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00364`. 2026-12-19, filed by the audit `00352`: the decision named a measure and no task fetched it.
**Stage:** model
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00364_Stage11_model_the_model_is_configured_outside_the_source_and_the_proximity_model_is_fetched.md` (`00364`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**The semantic proximity measure has a model that is fetched, checksum-verified and measured**, so the graph's
confidence scores are computed rather than asserted — and a warm machine reads them with no network.

## Context

**The reader, 2026-12-19**, choosing the proximity measure: *"It is a measured frequency but I wonder if we can include
also meaning approximity with a scientific means."* They chose **embeddings** over co-occurrence and over the model
scoring each pair (`00343`, round 4, question 2).

**What exists.** The semantic lane is an injected per-chunk score map and is **keyword-only today**, because
`SentenceTransformer` has no Rust equivalent, and `fastembed` is the planned stand-in named at
`crates/chat/src/lib.rs:13-16`.

**The standing rules this runs under.** Nothing is fetched without the reader's yes — and this choice is that yes, with
the model and its size **named before the fetch**. The precedent is the reading engine (`00284`): `oar-ocr` 0.11 with
**41.93 MiB** of registered weights, SHA-256 verified into `$OAR_HOME`, against the **180 MB** measured free beside the
resident model, so a warm cache reads with no network.

## Steps

1. **Name the model and its size to the reader** before anything is fetched, with the free space measured beside the
   resident model the way `00281` and `00284` did.
2. **Fetch it under a variable the project already uses**, checksum-verified into a home directory, so a warm cache
   reads with no network and a cold one says which variable would have prevented a failure (`00282`'s rule).
3. **Wire it as the lane's score map**, replacing the keyword-only state, with the scores per chunk stored in the entry.
4. **Measure the proximity figures** on a book and report them, so the confidence scores are numbers with a source.

## Verification

- **A cold fetch verifies the checksum and a warm one reads from cache**, both measured, and the offline case says
  which variable would have prevented it rather than failing quietly.
- **The lane's scores are computed**, measured: the keyword-only state is gone from the path it replaces.
- **The proximity figures are reported per book**, not asserted, and the size on disk is measured beside the resident
  model.

## Open questions for the reader

1. **Which model, and what size** — named before the fetch, since the download is the reader's call.
2. **Are the embeddings stored per chunk in the entry, or computed per query?** Storing is derived and rebuildable;
   computing per query is slower and never stale.
3. **Does a second model hold the endpoint's slot?** One model is resident at a time, so the embeddings either run
   beside the chat model or in a phase of its own.

## Notes

- **The graph's confidence score is the consumer** (`00343`, round 3, question 2: a measured frequency with semantic
   proximity added), so this lands before the graph's traversal is measured.
- **The reference implementation is frozen**, so no parity job constrains the measure.
