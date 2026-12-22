# The Concept–Topic Graph Is Built Once and Traversed at Query Time

**Priority:** 00343
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00363`. 2026-12-19, filed by the reader in place of the retrieval question it supersedes.
**Stage:** retrieve
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00363_Stage8_retrieve_the_graph_is_built_once_traversed_by_depth_fitted_answered_and_listed.md` (`00363`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**One graph per book, built during processing before the first chat, and traversed with confidence scores when a
question arrives** — the consolidated index every answer is looked up through, and the source of the page citations
the answer carries.

## Context

**The reader, 2026-12-19**, answering the question of what retrieval is measured against. The needle-in-haystack bar
is **postponed** in favour of this technique: *"there is a new plan to generate a complete graph that is the
consolidated index by which cruncher will use to find out any answer questioned by the user using cruncher."*

The reader's own three steps, as given:

> 1. *"Find all key concepts that satisfy to the user 90% comprehension of the ideas presented in the chapters,
>    chunks etc. unbounded by a specific number."*
> 2. *"Find all the topic tags for every chunk of information and chapter and calculate the frequencies of these
>    topic tags across all the ebook which will be used for the final mindmap as well."*
> 3. *"Draw a graph that connects everything together (this is not a mindmap intended for the user but it is
>    intended for llm consumption), so what is everything? The key concept titles that are generated for the chunks
>    and chapters will be connected with a one to many relationship for other topics and other key concepts
>    calculated once during the processing of cruncher to the ebook in the very first phase before the user
>    actually starts chatting with cruncher. This graph will be traversed with confidence scores for every
>    relationship so that when a user asks a question it will be looked-up and tied to a group of concepts and topics
>    and all the winning concepts and topics that win their relevant chunks will be decided to be absorbed by the
>    LLM to provide an accurate answer that is referenced to specific page numbers to inform the user in which pages
>    of the ebook they refer to."*

And the instruction that came with it: *"Create a task for this technique and other tasks that conflict with it you
should remove them and adopt this one instead."*

**What it replaces, measured.**

| What stands today | Where | What this task does to it |
| --- | --- | --- |
| `00294_fifty_to_one_hundred_keypoint_topics.md` — **70** subjects on the carried book, 9 requests over 365 pages, 67 traceable to a page | `02_Done/`, DONE 2026-12-19 | Step 1's bound is retired: the concept set is **unbounded** and set by comprehension, not by a count. The task stays in `02_Done/` for reference (`_Tasks.md` → *Completing a Task*, step 4) |
| `00340_a_mindmap_looks_up_the_whole_book_by_relationship.md` — a mindmap over the whole ebook from chapter/topic/tag relationships | `00_Pending/`, TO_DO | **Cancelled** — adopted by this task. Step 2's tags and frequencies are the mindmap's data, and step 3 states the graph is *"not a mindmap intended for the user"* |
| `crates/search` BM25, `search_index.json`, `--build-index` | live, gitignored as derived | **Open**: whether the graph sits above the index or replaces it is a question for the reader, not an assumption |
| `crates/chat/src/lib.rs:12-16` — the semantic lane is an injected score map, keyword-only today | live | This task is the lane's replacement; the keyword-only state is what it supersedes |
| `00302_a_per_page_confidence_line_in_the_entry.md` — a per-**page** confidence line | `02_Done/`, DONE | **Not a conflict**: this task's confidence scores are per **relationship**, and the two are named apart so they are not confused |

**The measured starting points.** `00339` records the topics and the tags per chunk, with a frequency floor over the
whole book rather than per chunk — one-off words excluded before the graph is built, so every edge is a term the book
prints more than once (`00340`'s own context, `:25-27`). On the reference book the layout model labels **437**
`paragraph_title` regions over **257** of **365** pages and **48** `doc_title` boxes over **48** pages, so the
chapter layer is **34** nodes and the topic layer is in the hundreds (`00340`:28-30) — wide at the topic level, narrow
at the chapter level. The book's own repeated vocabulary is already counted with the furniture taken out first:
**365** pages read, **364** carrying prose, **10 117** distinct subject terms, and a floor table from **4 698** terms
down to **1 583** (`00342`).

## Steps

1. **Put the open questions to the reader before any code** — the eight below. Each changes the artefact, so none is
   answered by assumption.
2. **Step 1's concept set** — unbounded, at 90 % comprehension, over chapters and chunks. Decide what "90 %
   comprehension" is measured against and how the set is bounded in practice.
3. **Step 2's topic tags and frequencies** — per chunk and per chapter, counted across the whole book, and carried
   so the mindmap can be drawn from them.
4. **Step 3's graph** — the one-to-many relationships between key concepts, topics and tags, built **once during
   processing, in the first phase, before the first chat**, and stored in the entry.
5. **The traversal** — a question looked up against the graph, tied to a group of concepts and topics, the winning
   ones taking their relevant chunks, and the answer cited to **specific page numbers**.
6. **Retire what the graph absorbs** — `00340` cancelled, `00294`'s count bound recorded as superseded, and the
   keyword-only semantic lane named as what this replaces.

## Verification

- **Every answer names its pages.** The bar the objective already states — *"An answer that cannot name the page it
  came from is not evidence"* — is measured on the graph's own traversal, not on the keyword lane.
- **The graph is built before the first chat**, measured: a book whose first question arrives on a fresh entry
  answers from the graph and not from a build-on-first-query path.
- **The concept set is unbounded and justified**, not a count chosen for convenience: the number it lands on is
  reported with what "90 % comprehension" measured against.

## Open questions for the reader

1. **Does the graph sit above the BM25 index or replace it?** `search_index.json` is what chat reads today and is
   rebuildable byte-identically; the two could coexist, with the graph deciding which chunks the index ranks.
2. **What is a confidence score on a relationship, and how is it measured?** A frequency, a model judgement, or a
   measured agreement between the two ends?
3. **What is "90 % comprehension" measured against?** The book's own terms, a model's coverage judgement, or a
   figure over the pages?
4. **Who is the one-to-many parent** — a chapter over its concepts, a concept over its topics, or both?
5. **What does the graph cost?** It is built once per book in the first phase, and the objective's own rule is that
   a multi-day job the reader cannot see is a job they cannot trust, so the estimate has to cover it.
6. **Does the user-facing mindmap survive?** Step 2 supplies its data and step 3 says the graph is not it, so
   `00340` is cancelled here — whether the mindmap comes back as its own task is the reader's call.
7. **What happens to `keypoints.json` and `--keypoints-entry`?** They carry the bounded set step 1 retires.
8. **Do the retrieval bounds still apply?** `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS` (120 000) and
   `DATA_CRUNCHER_CHUNK_TRIM_CHARS` (8 000) bound what an answer may carry; the graph decides *which* chunks, and
   the bounds are not restated here.

## Notes

- **The artefact is derived**, so it lands in the same category as `keypoints.json` and `search_index.json` —
  gitignored, and named in `REBUILDABLE_ARCHIVE_FILES` so an entry without it still verifies.
- **The reference implementation is frozen** (reader, 2026-12-19), so parity jobs do not constrain this leg's shape.
- **The model is Gemma-4-E4B-Q6_K_P**, unified 2026-12-19, with vision — the same endpoint every leg uses, so the
  graph's build is one model holding the slot at a time (`CRUNCHER_REQUIREMENTS.txt` §1).

## Round 3 — the reader's answers, 2026-12-19

**Questions 1–3 are answered below; 4–8 are still open.**

1. **Graph or index — a comparison table first, then one choice, and not both.** The reader: *"create a table of
   comparison between BM25 and my suggested idea, and whichever one is better we wil choose, but it will not be both.
   Since I have no idea how BM25 works I can't respond now, I need to see a detailed table of comparison of specs and
   features."* The table is the next section, and the choice is the reader's once it is read.
2. **A confidence score is a measured frequency, with semantic proximity added if it can be measured scientifically.**
   The reader: *"It is a measured frequency but I wonder if we can include also meaning approximity with a scientific
   means."* So the frequency is the base and the proximity is a second, **named** measure — not a judgement.
3. **"90 % comprehension" is coverage of the core ideas, judged by the model, and not a score.** The reader: *"the key
   concepts should cover at least 90% of the core ideas of a given chunk/chapter/paragraph of information, it should
   not be measured to be 90% exactly as a score, but a model will be able to judge significance of key concepts on its
   own and to disregard side topics that might be complimentary rather than essential."*
   **A second artefact comes with it.** The reader's own example: *"we also need to store complementary material
   evidence that any author uses as a classified type of information that can be stored as evidences or notions that
   support the author's claim"* — the case where the year matters, the question asks for evidence from that year, and
   the answer comes from the complementary material rather than from the prose. Filed as
   `00346_the_complementary_material_is_stored_as_evidence_beside_the_prose.md`.

## The comparison, measured 2026-12-19

| | **BM25 — what answers today** | **The graph — this task** |
| --- | --- | --- |
| What it is | A word-frequency ranking. Each chunk is stored as its words; a question is scored by how often its words occur in each chunk, with words that occur everywhere discounted and long chunks normalised — `k1 = 1.5`, `b = 0.75` (`crates/search/src/lib.rs:23-24`). | A map of the book's ideas: key concepts and topic tags, connected one-to-many, each connection carrying a score. |
| How a question is answered | The question's words are matched against the chunks' words; the best-matching chunks are ranked and the top ones go to the model with their page ranges. | The question is looked up against the graph, tied to a group of concepts and topics, and the winning concepts take their chunks. |
| A word the book prints | **Its strength.** Exact terms are found, and a rare term outranks a common one by the inverse-document-frequency term. | Only where the term became a concept or a tag. A word nobody tagged is invisible. |
| An idea stated in other words | **No.** "How does heat move through metal?" reaches only the chunks containing those words. | **Yes.** The concept carries the idea, so the chunk need not repeat the question's words. |
| Joining two facts from different pages | **No.** One ranking per query; the answer comes from the chunks that match. | **Yes** — and this is the reader's own Einstein case: the year of the theory and the year of the divorce are two facts and the question asks for the join. |
| Page citations | **Yes** — every hit carries the chunk's page range, which is the objective's bar. | **Yes**, by design: *"referenced to specific page numbers."* |
| Across the whole library | **Yes** — `crates/chat/src/cross.rs` ranks one query over every entry, which is what the app's search route answers with. | **Not described.** The graph is per book, so a library-wide question has no route yet. |
| What building it costs | **Seconds, and no model.** The index is a file: **184 KB, 168 KB, 920 KB, 1.1 MB and 5.8 MB** on the five live entries (`du -sh`). | **A model pass over the whole book**, in the first phase, before the first chat — requests, not seconds, and the objective's own rule is that a multi-day job the reader cannot see is a job they cannot trust. |
| Reproducibility | **Byte-identical rebuild** from the same chunks; a clone without one still verifies, and the parity jobs compare the Rust top-k against the Python one. | **Not stated.** A model-generated graph moves with the model, so two runs are not comparable unless every score is measured. |
| What it depends on | Nothing but the chunks — no model, no weights, no network. | The endpoint, twice: to build, and to traverse. One model resident at a time. |
| How it fails | A question whose words the book never prints returns nothing useful, and says so. | A concept set that misses an idea returns the wrong chunks, and nothing says so. |
| State today | **Live and measured** — five indexes on disk, the app's search route, the parity jobs. | **Nothing built** — filed 2026-12-19, no code, no measurement. |
| The semantic half | **Keyword-only today**: the lane is an injected per-chunk score map because `SentenceTransformer` has no Rust equivalent, and `fastembed` is the planned stand-in (`crates/chat/src/lib.rs:13-16`). | Is that lane's replacement, and the reader adds **semantic proximity** to the confidence score, measured scientifically. |

**What the table says.** The two do not solve the same problem, and the objective's bar is split between them. *"Any
single fact in any one book, asked for directly, answered correctly, with its source"* is BM25's strength and is
measured today. The reader's own case — a question whose answer is a **join** of two facts from different pages — is
what neither does today, and the graph is the only one of the two shaped for it. So the choice is not which is better
in the abstract but **which bar the choice is read against**: the fact-lookup bar, or the join-and-evidence bar the
complementary material needs.

**Recommended:** choose the graph, and keep BM25's word-frequency scoring **inside** it as one measured edge weight —
one artefact, as the reader required, and the exact-term strength is not lost. The head-to-head is then measured on the
same questions rather than argued.

## Round 4 — the reader's answers, 2026-12-19

1. **The choice is made: the graph, with the ranking inside it.** The reader chose the recommendation over the other
   two, so **one artefact** and the word-frequency scoring becomes one measured edge weight rather than a second
   retrieval. Questions 1 and 3 of the open list are closed by this and by Round 3.
2. **The proximity measure is embeddings.** The reader chose it over co-occurrence and over the model scoring each
   pair: *"It is a measured frequency but I wonder if we can include also meaning approximity with a scientific
   means."* The planned stand-in is already named in `crates/chat/src/lib.rs:14` (`fastembed`), and it needs a small
   model download — **named before it runs**, under the standing rule that nothing is fetched without the reader's
   yes, which this choice is.
3. **A question the graph finds no path for is answered from summaries, and the improvisation is marked.** The reader:
   *"for questions that do not find a path to traverse on the graph cruncher will be fed with the book summary OR the
   intended part summaries of the chunks involved PLUS an improvised answer from internal model knowledge but then it
   should be very clear by cruncher where the improvisation happened."* So the fallback has three sources — the book
   summary, the relevant chunk summaries, and the model's own knowledge — and **the third is marked**, the same
   discipline the objective applies to a derived page: *"marked as derived rather than passed off as clean."*
   Recorded in `00346`, which is where the evidence lives.
4. **The AsciiDoc parser is adopted for review** — `asciidoc-parser` 0.31.3, a dev-dependency and never in the
   pipeline, so the rule that no parser is in the pipeline stands. The reader: *"maybe you need a rust asciidoc parser
   to install so that you can review your own produced asciidoc, if so then do it."*

## Round 5 — the reader's answers, 2026-12-19

**Questions 4–8 are answered below, so the frontier for this task is empty.**

4. **Both levels.** A chapter is the parent of its concepts and a concept is the parent of its topics, so the graph
   carries a chapter layer and a topic layer — which is the shape the measurements already show: **34** chapter nodes
   and topic tags in the hundreds.
5. **The cost is estimated before the run, and the app shows progress while it builds.** Both were chosen, so the
   estimate names the graph's share inside the job's own estimate and the phase is visible as it runs — the
   objective's rule that a multi-day job the reader cannot see is a job they cannot trust.
6. **The mindmap returns, as its own task.** Step 2's tags and frequencies across the book are its data and the graph
   stays internal. Filed as `00350_the_mindmap_is_drawn_from_the_graphs_tags_and_frequencies.md`; the cancelled
   `00340` is its predecessor.
7. **The keypoint set is upgraded, not retired.** The reader, in full:

   > *"The keypoints will not be retired, they will be upgraded. In the beginning it was defined as 50 to 100
   > keypoints for any book, but that does not hold true for short documents OR big books like the holy bible in which
   > 100 keypoints will be too few. So the number of key concept points generated as concise titles for more in-depth
   > delving later will still exist as a separate list for the user to demonstrate inside cruncher upon request from
   > the user, it will be shown to the user in a way that they can explore and decide if they want to delve deeper into
   > any of them. But here is the nice part about cruncher, the graph will have already pre-calculated which of the
   > chunks that each key point needs to satisfy full comprehension of that specific key concept point, so that when
   > the user decides to go in depth to any of them the model will be injected with all the relevant chunks. So the key
   > concept points will have references to the graph that pre-calculates how many chunks will be injected into the
   > model to fully gratify the user's hunger for more information on that specific topic. BUT HOW the chunks are
   > injected into the model WILL be calculated on the fly (not pre-calculated) why? Because it will depend on the
   > existing context window that may change from time to time if the user connected to a model with lower or higher
   > context window. So this means that the chunks injected into the model will be algorithmically compacted to fit
   > into the budget of the available context window."*

   **So the split is between what is pre-calculated and what is not**, and the line is the context window:

   | Pre-calculated, once per book | Calculated on the fly, per question |
   | --- | --- |
   | Which chunks a key concept point needs for full comprehension of it | How those chunks are fitted into the window |
   | How many of them there are | How many go verbatim and how many are compacted |
   | The key concept points themselves, as an explorable list shown on request | The compaction, which depends on the connected model's window |

   **The compaction rule the reader gave**, in their own worked case: a key concept point connected to **7** chunks —
   **3** of the highest relevance, **2** less relevant, **2** complimentary stories or the author's supporting
   evidence — where the window cannot hold all seven. *"It will do the math to prioritize the higher relevance chunks
   without summarization and compact (lossy) only the less relevant. So the first 3 chunks will go to the model as they
   are, and 1 of the less relevant will also go to the model as they are, and the remaining 3 will be compacted
   (summarized) to fit with the rest of the chunks."* So **verbatim before lossy, in order of relevance**, and the
   whole is *"crunched"* — which is the name of the operation and of the tool.
   Filed as `00349_the_chunks_are_compacted_to_fit_the_context_window_available.md`.

8. **The graph replaces the two retrieval bounds, and one measure drives the two that replace them.** The reader:
   *"The graph replaces them but there is an important notion, that the depth of the question must be measured and to
   the degree of depth the graph will be traversed to the same measure, and the legnth of the output will also be
   dynamically decided based on that, so for example, for a yes and no answer why would the model be probed with
   n_predict higher than 1024 if the expected output is expected to be much less?"* So the whole-chapter allowance
   (**120 000**) and the trim (**8 000**) stop governing the graph's path, and **the depth of a question sets both the
   traversal and the output length**. The reasoning the reader asked for, and the ladder it produces, are in
   `00351_the_depth_of_a_question_sets_the_traversal_and_the_output_length.md`; the three conditions it lands on are a
   floor above the shortest complete answer **and above the model's own reasoning**, a detected and marked cut, and a
   depth measured by a rule rather than by a model call on every question.
