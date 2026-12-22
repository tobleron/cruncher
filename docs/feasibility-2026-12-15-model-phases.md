# Feasibility: One Model Resident at a Time

**Written:** 2026-12-15, for the reader's question — *what happens when the tools that perfect the output cannot
all be loaded at once?*

The reader's framing:

> *"For those processing that needs LLM models to load before processing, the same types of processing may all be
> stacked and queued together because with limited VRAM resources not all types of models can load together, so an
> image upscaling model may be loaded at a different time for a specific purpose."*

That framing is right, and it is the strongest single constraint in the project. This file measures it against
the hardware and the pipeline that exists, then states what follows.

## 1. What the machines actually are

| | Laptop | rubox |
|---|---|---|
| Hardware | MacBook Air M4, 10 cores | 16 cores |
| Memory | **16 GB unified** | 62 GB RAM |
| GPU | none discrete | RTX 3060, **12 GB VRAM** |
| Model served | `Gemma-4-E4B-Q6_K_P`, 6.2 GB, `input_modalities: ["text"]` | `qwen4-35b-a3b-gsq-rco-uncensored`, 262 144 context, `["text", "image"]` |

Two facts fall out of that table and neither is a preference:

- **The laptop holds one 8B-class model and nothing else.** 6.2 GB resident of 16 GB leaves room for one more
  small model at a time — not for a vision projector *and* an upscaler *and* Docling.
- **The laptop's resident model has no vision at all.** An image request returns `500 image input is not
  supported - hint: … you may need to provide the mmproj`. The vision leg therefore runs **on rubox** today, and
  the app has to be able to say which endpoint a leg is on.

## 2. What each kind of work needs resident

| Work | Resident model | Can it share a slot? |
|---|---|---|
| Extraction, structure, `map.yaml`, chunking | none — deterministic Rust | yes, always |
| OCR | a C++ binary, or a small CRNN (`00284`) | yes — it is not an LLM |
| Summaries, editorial pass, chat | the text LLM | one at a time |
| Hard-page reading, figure reading, verification | the vision LLM | one at a time, and not the same slot as the text LLM |
| DocLang structure (`00279`, a candidate) | a 2B vision-language model | its own slot |
| Vector redraw | the text LLM emitting SVG | shares the text slot |
| Upscaling a blurred crop (`klein 3`) | an upscaler | its own slot, only in the repair pass |

So the work is **six resident shapes over one machine**, and the reader's instinct — stack and queue *by type* —
is the only arrangement the hardware allows. Per-page interleaving would load and unload a model hundreds of
times per book.

## 3. What the measurements say about the cost of each phase

From `00253`'s run (four books, Pdfium bound) and `00255`'s measurement:

- **844 text pages, no model:** 11 s.
- **70 image-only pages through OCR:** 138 s — about 2 s a page.
- **One vision page on rubox:** 10 s including the transfer.
- **A clean 18-page book end to end:** 2 s.

Read together: **the deterministic phases are free, OCR is cheap, and the vision leg is the expensive one.** A
169-page blurred scan is roughly half an hour of vision; a 39 883-page book with a text layer needs none. The
cost the reader already accepted — *"if it will take days SO BE IT"* — is not the vision pass. It is the
**summarising leg**: one request per chapter, 300 s, no resume (`00215`), so a 600-chapter book is up to 50 hours
on a single slot.

That is the number the strategy has to be built around, and it is a *scheduling* problem, not a compute problem.

## 4. What follows: phases over the book, not pages

**A. Classify first, cheaply, over the whole book.** `crates/extract/src/engine/route.rs` does this today: page
class from the page's own facts, no model call. The classification is the input to everything after it, and it is
free — so it runs before any model is loaded and produces the reader's estimate (`00261`) and the confidence
scores (`00280`).

**B. Then run one pass per resident shape, over exactly the pages that need it.** Not per page — per *phase*:

1. extraction and structure (no model);
2. OCR over the image-only and hard Latin pages (`crates/ocr`);
3. the structure model over the figure-heavy pages, if installed;
4. the vision leg over the hard and figure pages — **on whichever endpoint carries vision**;
5. assembly, the editorial pass and the summaries — the text LLM, one chapter at a time;
6. verification, re-reading the hard pages against what was written;
7. repair — the upscaler and the reader's corrections, only after a review.

Each phase loads its model once, drains its queue, unloads. The reader's "stacked and queued together" is exactly
this, and it has a property worth naming: **the phases can be run in any order the reader chooses, and each is
resumable on its own**, because the artefacts between them are files on disk, not model state.

**C. Two endpoints, not one.** The routing rule already names readers rather than models, so an endpoint carries
a capability (`vision`, `text`, `structure`) and a queue. The app schedules by capability, which is what makes
"the short books finish today" (`00297`) possible without pretending the laptop can do the vision work.

**D. The repair pass is separate, and last.** It is the only phase that runs after a human, and the only one that
needs the upscaler. Keeping it out of the build keeps the build unattended and makes the review a deferral
rather than a blocker (`00298`).

## 5. Pros and cons of this shape

**For**

- It matches the hardware instead of fighting it: no model is ever loaded twice for one book.
- Every phase is a file-to-file transform, so a job that dies at phase 4 loses phase 4 and nothing before it —
  which is the answer to `00215`'s "no resume".
- The estimate (`00261`) becomes arithmetic: a sum of measured per-page costs over the classes the classification
  produced, instead of a prediction.
- The confidence score (`00280`) and the routing rule (`00264`) are the same classification, so the review queue
  and the reader's estimate come from one computation rather than two that can disagree.
- A reader who wants speed can run phases 1–2 and skip 4; a reader who wants accuracy runs all of them. The
  choice is the reader's (`00298`), and neither choice loses the other later.

**Against**

- **Seven phases is a lot of machinery** for a pipeline that today has one command. It has to be built as a
  scheduler with a state per job, or it becomes the monolith `AGENTS.md` warns about.
- **The vision leg is on another machine**, so a book's build depends on the network. An offline install can run
  phases 1–3 and 5 only, and the app has to say so rather than fail.
- **Phase 5 dominates the wall clock.** Fifty hours for a large book on one slot is real, and it is the phase the
  reader's own objective depends on — a chat over a book whose summaries are not written is a chat over chunks.
- **The figure legs are unmeasured where they matter most.** `00255` measured *text* recall on a page with
  diagrams (0.975 against 0.848) but nothing about a chart's **values**. Redrawing a graph from numbers the model
  guessed is worse than keeping the photograph, and that is a measurement `00286` has to make before phase 3 and
  4 are trusted.
- **Docling's value is narrower than it looks.** The vision leg already read the small labels of *Sacred Geometry*
  better than Tesseract did, so what a structure model adds is **reading order and bounding boxes** — the input
  `00288` needs to place a figure — not a better reading. Worth testing; not worth assuming.

## 6. The recommendation

1. **Build the phase scheduler before the legs.** One job = a queue of phases, one resident model per phase,
   artefacts between them. Everything else — the estimate, the confidence, the review, the jobs panel — reads
   from that state. (`00274`)
2. **Make the estimate arithmetic, not predictive.** Sum the measured per-page costs over the classes the
   classification produced, and show it before the run. (`00261`)
3. **Measure the figure leg on values before committing to a redraw.** If the model cannot read a chart's scale,
   the honest output is the photograph plus the model's description, labelled as approximate. (`00286`)
4. **Keep the repair pass last and separate**, with the upscaler in it and the reader's corrections in it.
   (`00298`)
5. **Treat the laptop as a text-and-deterministic machine and rubox as the vision machine**, with the app naming
   which endpoint a leg runs on. A laptop-class vision model is a later stage, not a precondition.
6. **Do not build Docling until `00288` says what it is for.** If the need is placement and reading order, test
   the two candidates against that need specifically.

The one thing to hold onto: **the hardware makes the architecture, not the other way round.** Six resident shapes
over a 16 GB machine is why the pipeline is a sequence of phases rather than a per-page dispatch — and the reader
asked for the same shape from the other direction.