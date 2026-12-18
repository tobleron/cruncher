# The app probes the model it is given before trusting it

**Priority:** 00250
**Status:** DONE
**Created:** 2026-12-14
**Completed:** 2026-12-14
**Owner:** Agent

## Goal

The app should carry a built-in self-test suite that probes whatever LLM the reader has configured — a
context-window floor of **128 k**, a **needle-in-haystack** check at that window and at anything higher the
model offers, and the **quality** probes the pipeline already runs — so the reader can pick their own model
and see, before a job starts, whether it meets what the app needs.

## Context

The reader's request (2026-12-14, mid-session): *"The app should have a bunch of tests to probe the LLM that
will be used for the app … so these self-tests make the app more flexible in that the user can choose their
own preferred llm given that it matches the quality of our tests."* The app already lets the reader choose
the endpoint (`ui/src/provider.rs`, task `00203`, persisted in `data/provider.json`, re-read per request) and
already relays the model list and health (`ui/src/relay.rs` → `/api/health`, `/api/models`), but nothing
asks whether the model can *do* the work.

Measured against the resident model on 2026-12-14, which is what the checks would run against:

- **The context window is readable, not guessed.** `GET /props` carries
  `default_generation_settings.n_ctx` = **128000** for the llama-server (`LFM2.5-8B-A1B-Hermes-GTAPv3`,
  Q4_K). `/v1/models` carries **names only** — no context field in either listing shape. A gateway that is
  not llama-server may answer neither, so the check needs a fallback: send a prompt sized to the floor and
  read whether the server accepts it.
- **The floor is the chat path's own number.** `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS` defaults to **120 000**
  characters of evidence (`AGENTS.md` → *Chunking Strategy*), and `crates/chat/src/answer.rs:691` sends
  temperature 0.1 with **no `max_tokens`**, so a model below the floor truncates rather than failing — a
  silent degradation, which is exactly what a probe should surface.
- **The quality probes exist as measurements.** This session ran two of them by hand: `crunch
  --summarize-entry` over a one-chunk fixture, and `crunch chat` on the Alice in Wonderland entry checking
  that the answer cites real chunks and page ranges. Three models were compared that way (Granite-4.0-H-350M
  10 s / 15 s but invented a date; Gemma-4-E4B-Q6_K_P 44 s / 148 s with verbatim quotes; LFM2.5-8B 3 s / 18 s
  grounded). Those commands are the shape the built-in version takes.
- **Needle-in-haystack has precedent in the suite,** not in the app: `tests/e2e/test_e2e_keypoints_nn.py`
  and the archived `00010_deepdive-full-polished-injection` ("needle-in-haystack; page citations"). The app
  has no equivalent.
- **`UI_Preferences.md` binds the surface.** A probe run from the menu bar opens a **centred dialog over a
  blurred background** (§1) and opens on the same `appear` motion as every other dialog (§2); results are a
  per-check list, not a transcript.

## Steps

1. Add the probe to the backend as its own module — one concern per file, per `AGENTS.md` → *Engineering
   Awareness*: `ui/src/probe.rs` holding the three checks, each returning a structured verdict
   (`{ check, ok, measured, limit, detail }`), routed as its own group (`/api/probe/*`) beside `relay.rs`.
2. **Context floor.** Read `default_generation_settings.n_ctx` from `/props` when the upstream answers it;
   when it does not (a non-llama-server gateway), fall back to a sized prompt and read the acceptance.
   Report the measured window against the 128 k floor rather than a bare pass/fail.
3. **Needle-in-haystack.** Plant a fact at a known offset in a long synthetic document, ask for it, and check
   the answer names it — at the floor and, when the model reports more, at the largest window it will take.
   Record tokens-per-second alongside, since the app's own costs are measured (`00215`, and the model table
   this session recorded).
4. **Quality.** Run the two probes the pipeline uses — a grounded summarisation and a cited answer — and
   assert what the hand-run versions asserted: the answer cites real chunks and page ranges, and nothing
   outside the evidence appears in it.
5. Surface it in the frontend as one dialog with a run button and a per-check result list, following
   `UI_Preferences.md` §1–§2; keep the logic in `ui/frontend/src/lib/` as pure functions per the
   `modern-javascript-patterns` rule, with `$state`/`$derived` only in the component.
6. Append the decision to `UI_Preferences.md` (one numbered section) and rebuild `ui/static/`.
7. Tests for the probe routes against a stub upstream (a fake `/props`, a fake completion), and a live run
   against the resident model recorded in the task file. **Taken as the module's own `#[cfg(test)]` suite** —
   `ui/` has no `tests/` directory and the other `ui/src/` modules carry their tests beside them, so a
   separate directory would have been the only place in the workspace without that shape.

## Verification

Run 2026-12-14 against the resident llama-server (`LFM2.5-8B-A1B-Hermes-GTAPv3`, Q4_K_M, `total_slots = 1`),
one check at a time, through the running UI on `:8124`:

| Check | Verdict | Measured |
|---|---|---|
| `/api/probe/context` | **ok** | `n_ctx` **128000** against the 128 000 floor — read from `/props` → `default_generation_settings.n_ctx`, not guessed |
| `/api/probe/needle` | **not ok** | fact planted at 50% of a **105 229-token** document; the answer names neither the planted phrase nor the ledger entry |
| `/api/probe/quality` → `summary` | **ok** | **17 terms** shared with the evidence, against a limit of 2 |
| `/api/probe/quality` → `citation` | **not ok** | **37 chunks** retrieved, `grounded_in_evidence: true`, and the answer cites **none** of them |

The two failures are the model's, reported as the app reports them:

- **The needle miss is a retrieval result, not a crash.** The check posts the whole planted document at
  temperature 0.0 with a 256-token cap and asks for the sentence that answers; a model that answers from
  the middle of a 100 k-token prompt without the fact is exactly what the check exists to surface. The
  verdict carries `prompt_tokens` and the depth, so the reader sees *where* it was planted before deciding.
- **The citation miss is the app's own shape.** `crates/chat` appends `Source:` lines itself rather than
  expecting the model to cite, so "cites none of the 37" is a true statement about the raw completion and a
  false one about the answer the reader sees. It is kept as a row because the probe measures the model, not
  the relay — and `grounded_in_evidence: true` is the half that matters.

Stub coverage: `ui/src/probe.rs`'s own tests carry the smaller-window and no-`/props` shapes
(`the_context_verdict_reports_the_measured_window_against_the_floor`,
`the_planted_document_clamps_a_depth_outside_the_window`, `the_planted_document_puts_the_fact_where_the_depth_says`).

- `cd ui && cargo test --offline` → **26 passed, 0 failed** (17 before this card, +9 probe tests);
  `cargo clippy --offline --workspace --all-targets` → **zero warnings**;
  `scripts/check_frontend.py` → **checked=19 issues=0**.
- `cd ui && cargo test --offline` is the suite that covers the routes; there is no `ui/tests/` directory —
  the probe's tests live beside the module they test, per `AGENTS.md` → *Engineering Awareness*.

## Notes

- The probe is a **pre-flight check, not a gate**: a model below the floor still works, degraded. The reader
  chooses; the app tells them what the choice costs.
- Cost is measurable and worth printing, and it is **not** what this session assumed when the task was filed:
  the hand-run figures were 3 s (summarise) and 18 s (chat), but a real check against a 100 k-token prompt is
  minutes, not seconds. The card runs the checks on open, so the reader waits behind them — which is why the
  verdicts are rows that fill in rather than a blocking screen, and why `/api/probe/all` answers one set of
  verdicts instead of three round trips.
- Kept apart from `00249_the_pdf_engine_moves_to_rust_with_the_python_parity_job.md` — that one is
  `crates/extract`; this one is `ui/`. The file sets are disjoint, so they could run in parallel, subject to
  the one-agent cap.