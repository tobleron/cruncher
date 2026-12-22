# The Complementary Material Is Stored as Evidence Beside the Prose

**Priority:** 00346
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00362`. 2026-12-19, filed from the reader's answer on what "90 % comprehension" is measured against.
**Stage:** chunk
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00362_Stage3_structure_every_chapter_carries_a_name_and_the_evidence_beside_the_prose.md` (`00362`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**A classified second kind of stored information — evidence and notions that support the author's claim** — kept
beside the prose and searched when a question asks for support rather than for a statement.

## Context

**The reader, 2026-12-19**, answering what the concept set's coverage is measured against:

> *"We also need to store complementary material evidence that any author uses as a classified type of information that
> can be stored as evidences or notions that support the author's claim, for example 'Einstein's theory of relativity
> appeared in 19xx after he was divorced from his wife.' Let's say that what matters is the year, but the user asked if
> there are any evidences that it was done in that year? Then cruncher will try to search in the complementary
> material and find that it was the same year he was divorced and in wikipedia the year of divorce matches the same
> year of the publication for the theory."*

And, on the measurement itself: *"it should not be measured to be 90% exactly as a score, but a model will be able to
judge significance of key concepts on its own and to disregard side topics that might be complimentary rather than
essential."*

**So the material is of two kinds and the second is not prose.** The author's argument is the prose; the evidence and
the notions supporting it are a classified type — a date, a name, a figure, a claim offered in support — and the
question above is answered by searching **that** type, not the argument.

**What exists today, measured.** The edition carries one kind of text: the chunks, which are the book's own words in
the book's own order (`CRUNCHER_REQUIREMENTS.txt` §4). Retrieval is a word-frequency ranking over those chunks
(`crates/search`), and the evidence a hit carries is the chunk itself trimmed to the retrieval bounds — the whole
chapter when it fits the request's fair share, else the chapter's generated summary, else the best-matching paragraphs
(`00237`). **Nothing in the entry is a classified type**, and no command writes one.

**The reader's example reaches outside the book.** *"in wikipedia the year of divorce matches the same year of the
publication"* — so the corroborating fact is not in the document. That collides with a standing rule: **free and
local, no hosted service** (`Objectives.md` → *Free and local*), and a download is the reader's call. Whether the
complementary material is internal only, or may reach outside, is an open question below and not an assumption.

## Steps

1. **Classify what the material is** — the types the author uses as support: dates, names, figures, quotations offered
   in support, and the claims they support. The classification is the artefact's shape, so it is decided before any
   code.
2. **Put the internal/external question to the reader** — the example needs a fact from outside the book, and the
   project is local-only.
3. **Store it beside the prose** in the entry, as its own artefact, with the page it came from — the objective's rule
   is that an answer that cannot name its page is not evidence.
4. **Search it by question** — the lookup returns the supporting material and the page, and the answer cites it.
5. **Connect it to the graph** (`00343`) — the reader's example is a **join** of two facts from different pages, which
   is the case neither retrieval does today.

## Verification

- **A question asking for support is answered from the material**, measured on the reader's own case shape: a year,
  and a question about evidence from that year.
- **Every item names its page**, and the count of classified items per book is reported rather than asserted.
- **The prose is untouched** — the material is stored beside it, not folded into it, so the two renderings of the book
  keep carrying the same words (`CRUNCHER_REQUIREMENTS.txt` §4).

## Open questions for the reader

1. **Internal only — answered 2026-12-19.** The reader: *"Internal only but for questions that do not find a path to
   traverse on the graph cruncher will be fed with the book summary OR the intendet part summaries of the chunks
   involved PLUS an improvised answer from internal model knowledge but then it should be very clear by cruncher where
   the improvisation happened."* So the material stays inside the book, and a question the graph finds no path for is
   answered from the summaries plus the model's own knowledge, **with the improvisation marked** — the same discipline
   the objective applies to a derived page, *"marked as derived rather than passed off as clean."* The three sources,
   in order: the book summary, the relevant chunk summaries, then the model's knowledge, and the third is the one that
   has to say it is the model's.
2. **Answered 2026-12-19 — the model, with the type named in the entry.** The reader chose it over a rule finding
   candidates and over a rule over the text alone, so the classification is one model pass per book and the type of
   each item is stored with it. A pattern-based route was available and would have been reproducible, and the reader
   took the judgement instead — the case the reader gave (a year beside a claim) needs a claim read as a claim.
3. **Answered 2026-12-19 — every item names its page.** The objective's own bar applies to it: *"an answer that cannot
   name the page it came from is not evidence"* (`Objectives.md` → *Needle in a haystack*), so a chapter's range alone
   would not carry it. The page is stored with the item, beside the type the classification names.
4. **What happens to it on a reprocess** — it is derived like the other artefacts, so it is rebuildable and
   gitignored, or it is the reader's own record and ships?

## Notes

- **Derived, like the other entry artefacts** — `keypoints.json`, `confidence.tsv`, `search_index.json` — so a clone
  without it still verifies once the name is in `REBUILDABLE_ARCHIVE_FILES`.
- **The reference implementation is frozen** (reader, 2026-12-19), so parity jobs do not constrain its shape.
- **The model is Gemma-4-E4B-Q6_K_P**, unified 2026-12-19, resolved from the endpoint rather than named.
