# The Chat Routes by Depth and Cites the Page

**Priority:** 00291
**Status:** POSTPONED — 2026-12-16, on the reader's instruction (*"put this task under postponed now or
re-number until the final ebook + final ebook summary is accomplished"*). Both are `00293`'s deliverables — its
step 3 (`book.md`) and step 4 (the aggregated summary edition) — so the task returns to `00_Pending/` when
`00293` closes. The measurement and the routing model recorded below stay valid; what gets built then is the
default mechanism: rank the relevant chunks, summarise as many of the higher ranks as the window allows, then
summarise the rest and aggregate both into a single summary.
**Stage:** retrieve
**Created:** 2026-12-15
**Owner:** Agent

## Goal

The chat is **written by the model, from ground it can name**: it chooses what to work from — the whole edition
or a summary — by the depth of the question and the context window it has, and cites a page the reader can open
in the original.

## Context

The reader's item 11: *"…the web app will know in which document to search and show the reference of the page
number accurately to the user connected to the original ebook so if the user decides to go to that page and
read it they will find the topic. But of course the LLM will usually only need to access the polished markdown
documents to give the user any answer and whether the web app will decide to inject the entire final ebook or
the summary will depend on the depth of the question and the available context window calculated."*

`crates/chat` retrieves, scores and cites (`00237`, `00247`); the **routing rule** and the **page jump** are
not built.

**The chat is not mechanical** (`Objectives.md` → *What "accurate" means here*, item 8). The model composes the
answer; it is accurate because it **knows where its assumptions come from** — every chunk carries its page
range, the edition carries the figures, and the citation is therefore a fact rather than a plausible string. The
reader's fear this answers: *"many people still DO NOT TRUST LLMs to summarize and chat with their ebooks for
fear of censored models OR even LLM glitches because of BADLY FORMATTED content."*

## The rule, written down before building it (2026-12-16)

**The budget, measured.** The endpoint carries **`n_ctx: 131 072`** tokens (`/props`, resident
`Gemma-4-E4B-Q6_K_P`) and reports `modalities.vision: false`. The fair share is
`DATA_CRUNCHER_LLM_MAX_CHAT_CHARS`, default **120 000** characters ≈ 30 000 tokens — **23 %** of the window.
Against it, every live entry was measured (`cat chunks/*.md | wc -c`):

| Entry | Chunks | Whole-book chars | Under the ceiling? |
| --- | --- | --- | --- |
| Encyclopedia Britannica V29 | 967 | 10 143 244 | no |
| Encyclopedia Britannica V20 | 1 000 | 8 836 569 | no |
| Encyclopedia Britannica V1 | 1 005 | 8 590 120 | no |
| Encyclopedia Britannica V10 | 949 | 8 253 689 | no |
| David Icke, The Biggest Secret | 33 | 1 647 889 | no |
| Science of Everyday Things V2 | 357 | 1 225 780 | no |
| David Icke, Bloodlines | 23 | 1 221 140 | no |
| David Icke, The Robots' Rebellion | 32 | 870 122 | no |
| David Icke, Exposing the Dream World | 13 | 574 790 | no |
| David Icke, The Secret Rituals | 89 | 315 887 | no |
| David Icke, Protocol of the Learned Elders | 24 | 252 575 | no |
| David Icke, Who Really Rules the World | 24 | 133 273 | no |
| David Icke, Alice in Wonderland | 4 | **58 012** | **yes** |
| David Icke, The Biggest Secret Companion | 3 | **11 827** | **yes** |

**Two of fourteen** fit the ceiling, and both are short books. **Summaries**: 4 of 18 entries carry
`summaries/summary.json` (9 213–55 931 bytes); *Science of Everyday Things* carries **none** — `00215`'s
record is why (the run costs days, 300 s per section, no resume).

**The routing model (the reader, 2026-12-16):**

> *"Inject the entire final ebook is only an option that the user can choose when the context window allows
> it based on the calculations that cruncher will do, they will make this option possible or not. Otherwise
> the other option will be available to inject the whole ebook aggregated summaries (that are made into a
> single summarized ebook) and even that will be calculated to see if there is enough ctx for that to allow
> that option to the user. The default will be a mechanism of the llm to lookup words in the final document
> ebook output (the aggregated chunks we are currently working on) and then cruncher will decide to ingest the
> relevant chunks to give an educated response after resolving the content. For example if there are 7 chunks
> are found to be relevant for the user inquiry, they are sorted by relevance with heuristics like word
> frequency etc. then summarize as many of the higher ranks as ctx allows and then consider summarizing the
> rest and aggregating them both into a single summary to feedback the user informatively."*

**Three options, each gated by cruncher's own calculation of the window:**

1. **The whole final ebook** — a user-chosen option, made available only when the calculation says the window
   allows it. Material: `00293`'s `book.md`. Today **2 of 14 entries** qualify (the table above), so the option
   is offered on those and not on the rest, and the reason is stated rather than hidden.
2. **The whole ebook's aggregated summaries** — one summarised ebook, again calculated against the same
   ceiling. Material: `00293`'s summary edition (its step 4). The figure per entry is measured once that task
   lands; on *Science of Everyday Things* it is not yet measurable because the entry carries no per-chapter
   summaries at all.
3. **The default mechanism** — look up words in the final ebook output (the aggregated chunks), rank the
   relevant chunks by relevance heuristics (word frequency, and the scores `00247` already computes),
   **summarise as many of the higher ranks as the context allows**, then **summarise the rest and aggregate
   both into a single summary** to feed the user informatively.

**What is new against today's build.** The evidence ladder (`00237`) chooses **per hit** — the whole chapter
when it fits the fair share, else that chapter's generated summary, else the best-matching paragraphs trimmed
to `DEFAULT_TRIM_CHARS`. Nothing in it **summarises a ranked set** or **aggregates two tiers into one summary**,
so option 3 is a mechanism, not a setting: a per-hit summarisation pass on the endpoint, which is a **single
slot at 300 s per request with no resume** (`00215`), so a seven-chunk inquiry costs minutes and the budget is
stated before the run rather than discovered during it.

**Citations and the document's name already exist**: `Source` carries both page numbers
(`start_pdf_page`/`end_pdf_page`, `start_printed_page`/`end_printed_page`, `page_range`) and
`Source.document`/`document_title`, with `CLARIFICATION` when several documents are selected and none is
named. The link the reader opens at that page is `00292`'s, recorded in `UI_Preferences.md`.

**The vision route** (the reader, 2026-12-16: *"bonsai 2 9b … has vision and is fast enough"*): the model is
**local, no download** — `/Users/r2/Desktop/Local_AI/models/Bonsai-2-9b/` holds
`Ternary-Bonsai-2-9B-PQ2_0-MTP-Q8_0.gguf` and `Ternary-Bonsai-2-9B-mmproj-BF16.gguf`. The resident server runs
Gemma with no `--mmproj` (`modalities.vision: false`), so the vision leg is a **swap**, one model at a time on
the single slot.

## Steps

1. **Measure the budget**: what the endpoint carries, and what a whole book costs against a summary
   (`00215`, `00237`). — **done above, 2026-12-16.**
2. **Decide the routing rule** — shallow question to the summary, deep question to the chapters — and write it
   down before building it.
3. **Cite the page range** in the answer, and make it a link the reader can open at that page.
4. **Name the document searched** when the library holds several.

## Verification

- Three questions of different depth, each answered from the source the rule says, each citing a page that
  resolves in the original.

## Notes

- `UI_Preferences.md` §1–§2 bind the app: a centred dialog over a blurred background, and one motion signature
  by family. The page link is a UI decision and is recorded there.
