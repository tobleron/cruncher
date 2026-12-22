# Tuning the Local Model to Answer in One Line — the Laptop Case

**Priority:** 00368
**Status:** POSTPONED
**Stage:** chunk / restore
**Created:** 2026-12-21
**Owner:** Agent

## Goal

Make the **local model** good enough to repair a line on its own, so a reader with no high-end model still gets a
finished book. The repairs themselves now run on a high-end model; this task is about the machine on the desk.

## Context

The reader, 2026-12-21: *"If the gemma model locally is weak, depend on your own model for the repairs. However, it
is good to know how gemma performs as people with no access to high end models might use it on their laptop."* — and
then: *"Use the your own model now, and keep the gemma trials as a postponed task to fine tune it to work with
cruncher. But for now we want the absolute accuracy of a high end model output to progress faster in development."*

So the split is the reader's, and this task carries the half that is not on the critical path.

## The measured figure, and where it was taken

**Gemma-4-E4B-Q6_K_P**, on `localhost:8080`, over the Science entry's first **39** suspect lines, before the marked
ask existed:

- **10 repaired**, **22 refused for running past one line** — a **26%** yield.
- The repaired lines were real: the publisher's staff notes came back with their emphasis marks balanced, at **83** to
  **2 097** characters (median **453**), so the repairs are whole sentences and not fragments.
- **Every** refusal opened with the model's own thinking — *"Here's a thinking process to arrive at t"*,
  *"1. **Analyze the Request:**"*, *"The user wants me to correct a single li"* — and closed in the page's own prose.
  None of the four read had the repaired line anywhere in it.

**The high-end model on the same ask**, measured twice (`http://192.168.1.186:8080`, `qwen4-35b-a3b-gsq-rco-uncensored`):

- At a **200**-token cap the answer came back **empty** — the reasoning took the whole budget.
- At **2 000** the same question returned `⟦a planet was weighed on the balance⟧` with **274** characters of
  reasoning beside it, in its own `reasoning_content` field, and `finish: stop`.
- A picture question came back `"Red"` against a solid red square, so the vision leg works on it too.

**Both models reason.** The difference is that the high-end one puts the reasoning in a separate field and reaches the
answer inside a generous budget, while Gemma puts it in the answer and the answer never arrives.

## What has already been done for it

- **The marked ask** (`00367`, commit `2f7b7f271`): the corrected line is asked for between `⟦` and `⟧`, and the
  program reads it from wherever it lands (`chunk::answers::delimited`). The share test stays as the fallback. This
  helps Gemma whether or not it ever reaches the answer, because the marks are read out of a long reply.
- **The token budget** (`chunk::restore::TOKENS`, 2 000): a cap sized for the answer alone buys silence from a
  reasoning model.

## What this task would measure

1. **The marked ask on Gemma**, over the same **39** lines, against the **26%** figure above — the one number that
   says whether the fix retired the problem or only moved it.
2. **Whether the endpoint can suppress the reasoning** — a `chat_template_kwargs` flag or a `reasoning_format`
   setting on the llama-server side — which would put the answer in `content` and make the whole leg cheaper. Measured
   on this server, not assumed: the server is `llamacpp`, and the flag names are the server's, not the model's.
3. **Whether a smaller context or a shorter page crop** changes the yield, since a long crop is what invites the model
   to talk.

## The precondition that blocks it

**The high-end pass has to be finished and measured first**, so the comparison is against a figure taken with the
product working rather than against an expectation. The `restore.tsv` beside the entry is the record; the figure above
is a partial one taken mid-run and is kept at `/tmp/gemma-restore.log`.

## Why it is postponed and not dropped

The product's claim is that the work is **free and local**. A reader on a laptop has the local model and nothing else,
so the local model's yield is a claim about the product and not a detail of development. It is off the critical path
only because the reader asked for the high-end accuracy first.