# Objectives

**Cruncher restores trust between the user and the AI in document processing.**

## The problem

Most of the world's documents arrive as PDF, and most PDFs are bad: no text layer, damaged scans, broken layout,
two columns interleaved by the text layer, ligatures and hyphenation across a line break. The old ones are the
worst. Every chat-with-a-PDF tool today does the same thing — it reads and interprets *what remains* of the PDF —
and returns inaccurate results, because **a PDF is not a format an AI can process reliably**. The format an AI
processes reliably is **markdown**.

So the trust is missing at the front of the pipeline, not at the end. Nothing restores the document before asking
the user to chat with it.

## The objective

**Restore the document to a perfect form first, and only then let the user chat with it.** Cruncher runs every
restoration tool the material needs — text layer, OCR, layout, structure, figures, upscaling — and produces a clean
edition the user can open and a model can work through. Chatting is what the edition is *for*; the edition is what
the user is *given*.

The reader, 2026-12-15: *"I want the produced markdown to be a PERFECT version of the PDF, not only for chatting
with it and summarization but because I want this feature to be PART of the offered package of what cruncher can
offer, to polish bad PDFs into neat and clean ones."*

**The current goal, and the factor it runs under.** *Science of Everyday Things*, Volume 2, first — the reader,
2026-12-24: *"Let us polish perfectly science of everyday ebook first and then we think of going to another ebook"* —
and the handover of the same day: *"I will hand over the entire cruncher project to you right now for fully
autonomous agentic development … since you will run unattended."*

**The factor, in the reader's own words, 2026-12-24:** *"Complete as many tasks as you can autonomously, unattended
without asking user any prompts. But if you have to, then accept the recommended action and save the decision inside
the session and account for it."*

So **this goal runs unattended**, and `AGENTS.md` → *Asking, and working unattended* is what binds: a conflict is
settled by taking the best recommended choice, and **the choice and its reason are recorded in the session file** so
the reader reads what was decided instead of being asked. The earlier answer for the base standard was **prompted**
(`tasks/03_Postponed/00394_ebook_base_standard.md`), and the two are not in conflict — the factor belongs to the
goal it was answered for, and this is a different one.

The reader answers when they happen to be present, and those answers land where the rule lives. Measured this day:
three decisions put and three answered — the check's pair, the chapter prefix and the definitions — and each is
quoted in `tasks/00_Pending/00399_…md` with the figure behind it.

## What Cruncher is, in four lines

1. **It restores PDF ebooks to a perfect format** — for internal processing and for the user. The restoration comes
   back **in text form and in pdf form** (reader, 2026-12-19): the text is the AsciiDoc, and the pdf is **a repaired
   PDF** — the original pages with a clean text layer laid over them, not a book re-laid out from them (`00347`).
   **The stored form is AsciiDoc and it is canonical** — every other format is converted *from* it: pdf, epub,
   markdown, any. The reader: *"it will be used as the cannonical format from which all formats will be converted, to
   pdf, to epub, to markdown, to any format. So this has to be clear now."*
   **AsciiDoc production is perfected first and the markdown follows from it** — the reader: *"focus on the asciidoc
   perfection … Fix asciidoc production first to its best form and shape then markdown as a product becomes perfected
   naturally."* The revision is **development-phase feedback on the pipeline's own output**, not a hand-edited file:
   *"cruncher is not designed so that I edit by hand every time, this is development phase intended to perfect the adoc
   output."* A title duplicated in one rendering is duplicated in the other **by design**, so one is fixed and the
   other follows.
2. **It absorbs all the information in an organised way**, retrievable and referenceable to the exact page.
3. **It gives answers the user can trust**, each cited back to the original ebook.
4. **It is local AI.** The model is **Gemma-4-E4B-Q6_K_P**, unified as of 2026-12-19, and it is the one every user
   gets. The reader: *"The Gemma4 will be the main model from now on and with its new vision capability recently
   added it will be used for all sort of tasks as the default that any user of cruncher will use in the future to
   chat with their documents and generate all sort of tasks, it is small, it is fast, and it is accurate and it has
   vision and the ctx is not bad up to 128k. So unify please."* It is **resolved from the endpoint rather than
   named**, so a processing run and a chat turn cannot name different models.

## Needle in a haystack

The bar is **needle-in-haystack accuracy**: any single fact in any one book, asked for directly, answered
correctly, with its source. An answer that cannot name the page it came from is not evidence.

**The measurement is postponed in favour of the graph** (reader, 2026-12-19: *"Postponed this question for now because
there is a new plan to generate a complete graph that is the consolidated index"*), so the wording stands and the test
moves: the graph's own traversal is what the bar is measured against (`00343`), and the supporting material names the
page each item came from (`00346`, question 3).

## The formats

**PDF is the focus**, because it is the most difficult to process and restore. EPUB, markdown and plain text are
supported and arrive already structured, so the effort is spent where the material is a scan.

## The one drawback, and it is known

**The processing time before the user can chat.** The reader: *"TIME IS NOT AN ISSUE here because the first
priority is ACCURACY … QUALITY is ABOVE speed."* So accuracy stands above speed, a job may take days, and the app
calculates how long a given PDF will take from what the scan shows it — pages, image geometry, blurred or missing
text, scripts, whether an outline exists — and tells the user before the run starts. The estimate is why "days" is
acceptable: it is known, not discovered.

Measured: blur runs at roughly **9 seconds a page** (1 569 s over 169 pages of a 72 ppi scan) where a 39 883-page
book with a text layer runs in **105 s**.

## What "restored" means

1. **The text is right before anything is done with it.** OCR runs where a page has images and little extractable
   text, and a derived page is marked as derived rather than passed off as clean.
2. **The structure is the document's own.** Chapters and sections come from the PDF's outline and its own headings;
   every chunk maps to its source page range. **A chapter the outline leaves unnamed still carries a heading**
   (reader, 2026-12-19; `00348`) — measured 2026-12-27 by recurring `00006` step 6 over the six live entries,
   **31 of 90** canonical chapters carry none, down from the **91 of 133** this used to name. The figure moved because
   the re-cut named the chapters: *Science of Everyday Things* went from all-unheading to **0 of 31**. The residue sits
   in two books — Rumi **18 of 19** and `Britannica … no_text_layer` **9 of 9** — and **27 of the 31** are files named
   `untitled`, under an empty title and a generated flag. **The flag explains those and not the rest:** **4** of the 31
   sit in *titled* chapters (`David Icke` **3**, `Britannica first 100 pages` **1**), so the claim that every one
   carries a flag holds for 27 and fails for 4.
3. **The ranges are the document's.** A chapter's range ends where the chapter ends — not overflowing into the
   next, not stopping short. **The library-wide measurement is dropped** (reader, 2026-12-19: *"Drop the promise"*):
   a script measures it (`_python_scripts/quality/diff_ranges.py`, `00276`) and no command does, so the promise is not
   restated as a standing measurement.
4. **The pictures travel with the text and are read.** A page carrying images, graphs, diagrams or icons yields a
   chunk that carries them — photographed, read as text, redrawn as vector graphics, or read by the endpoint's
   vision, whichever the picture class calls for. A diagram stays near the passage it belongs to, because a figure
   between two paragraphs is part of the argument and not an attachment.
5. **Every hard page is read back.** A page the pipeline worked hard on is checked against what was written, so
   "polished" is a measured state and not an intention. Each complex page carries a computed confidence level.
   **The choice offered at the start of the job is dropped** (reader, 2026-12-19: *"Drop the promise"*), so review
   and automatic are no longer two handlings the user picks between. The read-back stays available afterwards; it
   improves the edition and never gates it.
6. **The language is the document's.** Every document's language is detected, over the whole document and not over
   its first pages. The reader, 2026-12-19: *"the singled out few words that are not english would not determine the
   main language of the document but they are preserved for original author intended meaning accuracy."* So a few
   foreign words never decide the language, and each is kept as written. **Cruncher is specialised in English for
   now** — other languages are detected and preserved, and not supported. The two Arabic books are **excluded from the
   library** (reader, 2026-12-19), so the wording matches what is processed.
7. **The summary is grounded, not written.** Produced by the local model from the document's own text; nothing
   substitutes a programmatic stand-in for a summary or an answer. **Where the book carries no path, the answer says
   so** (reader, 2026-12-19): a question the graph finds no route for is answered from the book summary or the relevant
   chunk summaries plus the model's own knowledge, and **the improvisation is marked** — the model's part is named as
   the model's and not passed off as the book's (`00346`).
8. **The book is assembled, not accumulated.** Cover, index, preface, chapters in the document's own order, and the
   components the original had.
9. **The archive survives.** Each document is archived under its SHA-256 with its original, map, chunks, figures
   and index, so an identical file is never re-processed and a second question is answered from the cached edition.
10. **The support is stored, not only the argument.** A classified second kind of information — the evidence and the
    notions an author uses to support a claim — is kept beside the prose and searched when a question asks for support
    rather than for a statement (reader, 2026-12-19; `00346`). The reader's case: the year matters, the question asks
    for evidence from that year, and the answer comes from the supporting material and not from the argument.

## The user is the reader, not the coder

They load books, ask questions, take notes and highlight. They do not read the pipeline, so **a defect they cannot
see is still a defect** — and the reader is told what is happening: which leg is reading which page, how long the
job will take, and which of the queued jobs are running. A multi-day job they cannot see is a job they cannot trust.

## Free and local

No hosted service, no subscription, no telemetry. The model is the user's own endpoint and the documents never
leave the machine. One model is resident at a time, so a job is a queue of phases, each holding one model and
draining the pages that need it. **A download is the user's call** — no model or large asset is fetched without
their yes, and a long session with no answer continues around it rather than stalling.