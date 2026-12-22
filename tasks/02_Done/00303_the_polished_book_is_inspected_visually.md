# The Polished Book Is Inspected Visually, and the Cycle Runs Until It Is Right

**Priority:** 00303
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00366`.
**Stage:** editorial
**Created:** 2026-12-15
**Owner:** Agent

**Swept into:** `00366_Stage2_extract_the_nine_page_readings_are_swept_as_one_troubleshooting_pass.md` (`00366`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate into one troubleshooting task so as not to be lost."*

> **Re-read against the reversed direction, 2026-12-18 (task `00336`).** The four artefacts this task inspects —
> *"markdown, AsciiDoc, EPUB and PDF"* — are still four, but the first two are **one assembly read two ways**: the
> canonical edition under `chunks/*.adoc` and the derived copy under `llm/*.md`, written by the same blocks and by
> `crates/chunk/src/syntax.rs`. The inspection therefore has **one** text to check and two renderings of it, and the
> two carry **the same 1 197 323 characters** over the book — so a defect found in one is a defect in the other and
> is fixed once, in the blocks, not twice, in the marks.

## Goal

The finished book is **looked at**, not asserted. One book goes through the polishing pipeline and comes out as
**markdown, AsciiDoc, EPUB and PDF**; the reader revises it by hand, the agent inspects the same artefacts with the
endpoint's **vision**, and each round of what the two find becomes a task until the version presented is the one
the reader accepts.

## Context

The reader, 2026-12-15:

> *"Complete all the pending tasks amd then only what is necessary from the recurring tasks that does not consume a
> lot of time, THEN show me an output of the polishing PDF pipeline in its final form as markdown, epub, and PDF to
> see the difference between the original and the final polished ones to guarantee that all the work is done
> visually by my manual revision. However, feel free to use the vision capabilities of your model inspect the final
> output and create the necessary tasks to fix any problems and loop over that cycle until you can finally present
> to me the perfect version of the files that ensure to me we are ready to move on to the next phases of testing
> the app on the UI instead."*

`00295` is the publisher and produces three of the four artefacts — `book.epub`, `book.pdf` and `book.adoc` from the
same markdown, by Rust code, no external engine (`00305` widened the set on 2026-12-15, on the reader's request for
AsciiDoc as a presented form). The fourth is the markdown itself, which the pipeline already writes. What it does not do is **show them side by side with the original**, and
what nothing in the queue does is **read the result back with vision**. `00290` (vision verifies every complex page)
and `00296` (how close the edition is to the original) are the two existing legs this task leans on; neither is
shaped as a loop with a human in it.

The books that decide it are the ones now in `input/`: **Encyclopedia Britannica volumes 7 and 21**, added by the
reader as *"the kind of ebooks that will be VERY hard and tough on the cruncher to perfect, many small fonts and many
diagrams and pages with different sizes"*. The archive already holds volumes 1, 10, 20 and 29, so the hard-case set
is six books.

## Steps

1. **Publish one book to all four artefacts** — `00295`'s markdown, `book.adoc`, `book.epub` and `book.pdf`, from the
   same assembled source, no Pandoc, no TeX, no Python, no Ruby. Record the byte counts and the figure placement.
   **`book.adoc` is inspected through its rendering**, not through its source: `asciidocr` 0.4.0's
   `-b asciidoctor` backend produces the HTML an Asciidoctor user expects, and that is what gets looked at. A
   footnote is checked in the rendered form and in the markdown — present as a footnote in one, absent as syntax in
   the other, which is the whole reason the artefact exists (`00305`).
2. **Put the original beside it** — a page-range comparison, so the reader can see what the polished artefact did
   to a page they know: `map.yaml`'s ranges against the artefact's own pagination.
3. **Inspect the artefacts with vision** — render pages of the PDF and read them back through the endpoint, and
   compare against the original's pages. This is `00290`'s leg pointed at the **product's own output** rather than
   at a source page.
4. **File what each round finds** — every defect becomes a task in `00_Pending/` with the page it was seen on, and
   the cycle repeats until a round finds nothing.
5. **Present the version the reader accepts**, and stop the loop there rather than at a count of rounds.

## Verification

- One book publishes to **markdown, `book.epub` and `book.pdf`** from the same source with no external engine.
- A figure lands beside its passage in all three, and the page range is traceable to the original.
- **A vision pass over the published artefacts** reports what it found, and every finding is either a task or a
  recorded non-defect.
- The reader's manual revision and the agent's visual pass **agree or disagree on the record**, not silently.

## Notes

- **The loop is bounded by the reader, not by a count.** *"until you can finally present to me the perfect version"*
  — so the stop condition is the reader's acceptance, and a round that finds nothing is reported as such rather than
  used to end it early.
- **Vision is the reader's own model's capability**, and the resident endpoint carries
  `capabilities: ["completion"]` with **no vision** (`crates/llm`) — so this step needs the vision leg on **rubox**,
  which `00274`'s context and `00281`'s floor both name. A machine with no vision leg is told which variable would
  have prevented it, the `00282` rule, rather than skipping the inspection quietly.
- Related: `00295` (the publisher — the artefacts), `00293` (the book is assembled — the publisher's input),
  `00296` (how close the edition is), `00290` (vision verifies every complex page), `00288` (figures stay where the
  original put them), `00299` (the same mathematics in the chat UI).
