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

## What Cruncher is, in four lines

1. **It restores PDF ebooks to a perfect format** — for internal processing and for the user.
2. **It absorbs all the information in an organised way**, retrievable and referenceable to the exact page.
3. **It gives answers the user can trust**, each cited back to the original ebook.
4. **It is local AI.** The main advice today is **Qwen 4 35B A3B**; other models for the processing legs are a work
   in progress.

## Needle in a haystack

The bar is **needle-in-haystack accuracy**: any single fact in any one book, asked for directly, answered
correctly, with its source. An answer that cannot name the page it came from is not evidence.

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
   every chunk maps to its source page range.
3. **The ranges are the document's.** A chapter's range ends where the chapter ends — not overflowing into the
   next, not stopping short. Measured per entry, over the library.
4. **The pictures travel with the text and are read.** A page carrying images, graphs, diagrams or icons yields a
   chunk that carries them — photographed, read as text, redrawn as vector graphics, or read by the endpoint's
   vision, whichever the picture class calls for. A diagram stays near the passage it belongs to, because a figure
   between two paragraphs is part of the argument and not an attachment.
5. **Every hard page is read back.** A page the pipeline worked hard on is checked against what was written, so
   "polished" is a measured state and not an intention. Each complex page carries a computed confidence level, and
   the user chooses the handling at the start of the job — **review**, pointing at what is wrong and having the
   model repair it, or **automatic**, publishing the approximation with its confidence. Either way the review stays
   available afterwards; it improves the edition and never gates it.
6. **The language is the document's.** A book in another script stays in it; a foreign word the document intends is
   kept as written. Detection runs over the whole document, not over its first pages.
7. **The summary is grounded, not written.** Produced by the local model from the document's own text; nothing
   substitutes a programmatic stand-in for a summary or an answer.
8. **The book is assembled, not accumulated.** Cover, index, preface, chapters in the document's own order, and the
   components the original had.
9. **The archive survives.** Each document is archived under its SHA-256 with its original, map, chunks, figures
   and index, so an identical file is never re-processed and a second question is answered from the cached edition.

## The user is the reader, not the coder

They load books, ask questions, take notes and highlight. They do not read the pipeline, so **a defect they cannot
see is still a defect** — and the reader is told what is happening: which leg is reading which page, how long the
job will take, and which of the queued jobs are running. A multi-day job they cannot see is a job they cannot trust.

## Free and local

No hosted service, no subscription, no telemetry. The model is the user's own endpoint and the documents never
leave the machine. One model is resident at a time, so a job is a queue of phases, each holding one model and
draining the pages that need it. **A download is the user's call** — no model or large asset is fetched without
their yes, and a long session with no answer continues around it rather than stalling.