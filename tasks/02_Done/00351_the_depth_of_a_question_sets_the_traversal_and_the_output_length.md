# The Depth Of A Question Sets The Traversal And The Output Length

**Priority:** 00351
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00363`. 2026-12-19, filed from the reader's answer that the graph replaces the retrieval bounds.
**Stage:** retrieve
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00363_Stage8_retrieve_the_graph_is_built_once_traversed_by_depth_fitted_answered_and_listed.md` (`00363`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**A question's depth is measured, and the same measure sets how far the graph is traversed and how long the answer may
run** — so a yes-or-no question is not probed with an output budget sized for an essay, and the model is free to stop
when the answer is done.

## Context

**The reader, 2026-12-19**, on whether the two retrieval bounds still apply once the graph decides which chunks:

> *"The graph replaces them but there is an important notion, that the depth of the question must be measured and to
> the degree of depth the graph will be traversed to the same measure, and the legnth of the output will also be
> dynamically decided based on that, so for example, for a yes and no answer why would the model be probed with
> n_predict higher than 1024 if the expected output is expected to be much less? This helps to make the model be more
> responsive in general but I would love to know your own reasoning if this will even work."*

**So one measure drives two budgets.** The depth sets how far the graph is walked, and it sets how long the answer may
run. The graph replacing the character bounds is the reader's decision, recorded in `00343` round 5; this task is the
measure that replaces them.

**The reasoning, and where it holds.** Three parts, and they do not all buy the same thing:

1. **The traversal part is sound**, because the graph's edges already carry a measured score — a frequency and a
   semantic proximity (`00343`, rounds 3 and 4). Cutting a walk at a depth keeps the strongest edges, so a shallow
   question returns fewer chunks and that is exactly what a short answer needs. The failure mode is a question routed
   shallow that needed depth: it gets a thin answer. Two things hold that — the depth is a **floor**, and the reader
   can escalate, which is what the keypoint list is for (`00343`, round 5, question 7); and an answer the graph found
   no path for is **marked**, which is `00346`'s fallback.

   **The measure is a count and not a label** (reader, 2026-12-19): *"the depth of the question is measured by how many
   key concept points, how many chunks and topics it needs for its answer. And therefore it is the model that will
   decide but through this measureable technique algorithmically."* So the model decides *what the answer needs* and
   the depth is the size of that set — which removes the objection that a classification costs a round trip on every
   question, because **the selection is the graph's own traversal** and the count falls out of it.
2. **The output part buys wall-clock, and not responsiveness of the first token.** Generation stops at the budget, so
   an answer that would otherwise ramble ends after a few dozen tokens instead of a thousand — on a local model that
   is tens of seconds of tail. But **the prefill is the input**, and a fact lookup on a whole chapter is thousands of
   tokens of prompt, so a smaller output budget does not make the answer *start* sooner. It caps how long it may go.
   It also **frees no memory**: the key-value cache is sized by the context window, not by the output.
3. **The risk is a cut mid-sentence**, and the project already has a rule against it — *"a chunk SHOULD NEVER actually
   be an incpmplete idea"* (`00339`'s leg cuts at the sentence ends the page prints). So a budget below the shortest
   complete answer produces a worse result than a longer one, and the stop has to be **detected**: the endpoint says
   whether it stopped on length, and a cut answer is then marked rather than passed off as finished.

**One thing the cap has to cover that is easy to miss: the model's own reasoning.** Where the model thinks before it
answers, the reasoning tokens come out of the same budget, so a cap sized for the answer alone can cut the reasoning
before any answer is written. The floor therefore sits above the reasoning as well as above the shortest sentence.

**The two budgets pull in opposite directions, and that is coherent.** A deeper walk means more input, so a shallow
question's small output does not free much context; the **depth governs the input** and the **expected answer governs
the output**. The ladder the reader's own example implies:

| Depth | Traversal | Output |
| --- | --- | --- |
| A yes or no | The first level, the strongest edges | A sentence or two |
| A short answer | One level plus the named concepts | A paragraph |
| An explanation | The chapter's own concepts and their chunks | Several hundred to a couple of thousand tokens |
| A deep dive (`00349`) | As far as the concept point's chunks reach | Whatever the connected window allows |

**What exists today.** The bounds this replaces are the whole-chapter allowance (**120 000**) and the trim
(**8 000**), and the tiers under them (`00237`, `00218`); the sentence-end rule is `00339`'s; the arithmetic today is
on the 64k floor (`CRUNCHER_REQUIREMENTS.txt` §1), which the reader has now set against the connected window
(`00349`, question 1 — resolved: the connected window when known and at least the floor).

## Steps

1. **Measure the depth as a count, and let the model decide through it** (reader, 2026-12-19 — question 1 below): how
   many key concept points, chunks and topics the answer needs. The count **is** the measure, so the decision and the
   measurement are one act and no separate classification runs — and the selection is the graph's own walk.
2. **Set the traversal** from that measure, as a floor and not a ceiling, so a shallow answer can be escalated.
3. **Set the output budget** from the same measure, with a floor above the shortest complete sentence **and above the
   model's reasoning**, so neither is cut.
4. **Detect the cut** — the endpoint reports whether it stopped on length — and mark an answer that was cut rather
   than presenting it as finished.
5. **Measure it on a book**, which is the objective's rule for a claim about the finished edition: the same question
   set answered at a fixed depth and at a measured depth, with the wall-clock and the count of cut answers reported.

## Verification

- **A yes-or-no question runs in a smaller budget than an explanation**, measured, and the two answers are both
  complete.
- **No answer is cut mid-sentence**: every cut is detected and marked, and the count is reported rather than asserted
  to be zero.
- **The claim is stated as what it is** — the saving is in the tail, and the first token is not faster. Reported as
  measured, not rounded into "more responsive".

## Open questions for the reader

1. **Answered 2026-12-19 — the depth is a count, and the model decides through it.** The reader: *"The depth of the
   question is measured by how many key concept points, how many chunks and topics it needs for its answer. And
   therefore it is the model that will decide but through this measureable technique algorithmically."* So the depth is
   **not a label attached to a question** but the size of what the answer needs, and the model's decision *is* the
   measurement. That also answers the latency worry above: **the selection is the graph's own traversal**, so no extra
   call runs to classify a question — the count falls out of the walk.
2. **Answered 2026-12-19 — above both.** The floor sits above the model's reasoning as well as above the shortest
   complete sentence, so a small budget can never cut the thinking before an answer is written. The cost is tokens on
   short answers and the guarantee is a complete one.
3. **Does a shallow answer offer to go deeper?** The keypoint list is the escalation path, so the app may need to
   offer it after a short answer (`00345`).
4. **Does the depth measure sit beside an output budget or replace it entirely?** The reader's example asks why the
   model is probed with a high budget, which is a sizing question rather than a removal.

## Notes

- **This is the measure that replaces the two bounds** (`00343`, round 5, question 8), so `00237`'s tiers and
  `00218`'s trim bound are superseded on the graph's path and stay on the keyword path until that path is retired.
- **The deep-dive path is `00349`**, where the fitting is computed per question against the connected window.
- **A claim about the finished edition is measured on a book, not asserted** (`AGENTS.md` → *Engineering
  Awareness*), so the step-5 run is the verification and not a sample of it.
