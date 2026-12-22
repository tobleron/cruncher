# The Model Configuration Is An External File And The Model Is Resolved From The Endpoint

**Priority:** 00357
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00364`. 2026-12-19, filed by the audit `00352`, and extended by the reader's own question the same day.
**Stage:** model
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00364_Stage11_model_the_model_is_configured_outside_the_source_and_the_proximity_model_is_fetched.md` (`00364`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**The model and the endpoint are configured outside the source**, and a run asks the endpoint which model it holds
rather than carrying a name — so one machine's settings need no rebuild, and a processing run and a chat turn cannot
name different models.

## Context

**The reader unified the model** (2026-12-19): *"The Gemma4 will be the main model from now on and with its new vision
capability recently added it will be used for all sort of tasks as the default that any user of cruncher will use … it
is small, it is fast, and it is accurate and it has vision and the ctx is not bad up to 128k. So unify please."*

**And, the same day:** *"The model configuration for cruncher should actually be an external configuration file not
based on a source file like it is now. Don't you agree in a typical app?"*

**Yes, for the settings and no for the contract** — and the distinction is what the task turns on:

| Moves out of the source | Stays in the source |
| --- | --- |
| The base URL, the model override, the timeouts, the paths | The ranking constants (`k1 = 1.5`, `b = 0.75`, `crates/search`) |
| Anything a machine or a user sets differently | The artefact formats — `INDEX_FORMAT`, the schema version |
| The retrieval bounds, if the reader wants them file-held (`00343` round 5) | The marks the writer emits (`crates/chunk/src/syntax.rs`) |

The right column is the contract: a user changing it breaks reproducibility, and the parity jobs compare against it.

**Measured, and the reason this task exists.** `crates/llm/src/lib.rs:118` still defaults to **`"granite"`** when
`DATA_CRUNCHER_LLM_MODEL` is unset — a name in the source, answered by whatever the server holds. The web relay
already does the other thing (`ui/src/provider.rs`, `first_model_id`), so the two surfaces resolve differently. The
project's own precedent for a name in source is `Objectives.md` item 4: the model is **resolved from the endpoint, not
named**.

**The precedence, which keeps every documented variable working.** An explicit flag, then the environment variable,
then the configuration file, then **resolution from the endpoint**, then the floor default. So the file holds an
**override** and the machine's settings, and the model's identity is what the endpoint answers — which is why the file
does not contradict the unification.

**The precedent for where a file lives.** `config_preserve_terms.example.txt` sits at the repository root beside
`README.md`, and `scripts/setup.sh` exports the variables it finds — so a configuration file with the same keys, an
example beside it, and the setup script writing it, is the shape already in use.

## Steps

1. **Name the file and its keys**, and where it lives: a per-machine file outside the repository, with an example
   beside it in the repository — the precedent above.
2. **Read it in the precedence order**, with `DATA_CRUNCHER_*` keeping precedence, so nothing documented stops working.
3. **Resolve the model from the endpoint** when nothing names one, the way the relay does, in the pipeline as well.
4. **Test the resolution and not the name** — a run with nothing set reports the endpoint's own model.
5. **Move the machine settings out of the source** and leave the contract constants where they are, per the table.

## Verification

- **A run with nothing set names the resident model**, measured, and the source carries no model name to answer with.
- **A configuration file changes the endpoint without a rebuild**, measured on the pipeline and the app both.
- **The contract constants stay in the source** and the parity jobs still reproduce — the ranking, the formats and the
  marks are unchanged, measured.
- **A wrong name is told apart**: the machine that cannot answer is told what would have prevented it and **stops**,
  the rule `00282` took for Pdfium, rather than falling into something else.

## Open questions for the reader

1. **Where the file lives** — a per-machine file outside the repository, or one inside it and gitignored.
2. **Does a wrong name fail loudly or be replaced?** `00282`'s precedent is to stop and name the variable.
3. **Do the retrieval bounds move into the file too**, or stay as variables (`00351` replaced them on the graph's path).
4. **Which settings move** — the model and the endpoint only, or the timeouts and the paths as well.
5. **Is the file read by both surfaces** — the pipeline and the app — or does one keep its own?

## Notes

- **The unification is already in the living documents** (`CRUNCHER_REQUIREMENTS.txt` §1, `Objectives.md` item 4) and
  the code had not caught up, which is the drift `00006` exists to catch.
- **One model is resident at a time**, so the configuration is also the statement of which model holds the slot
  (`00304` sequences the passes that contend for it).
