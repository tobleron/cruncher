# The Reader Reviews the Troubling Areas, and the Model Fixes Them

**Priority:** 00298
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00368`. TO_DO
**Aggregated into:** `00368_publish_the_book_is_published_in_two_forms_and_read_by_the_reader.md` (`00368`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** app
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A review loop: the pages the pipeline is least sure of are shown to the reader, the reader **points at what is
wrong**, and the model repairs the final markdown with whichever leg can.

## Context

The reader, 2026-12-15:

> *"After careful assessment and analysis and the reproduction of the content, depending on the complexity of the
> source content a confidence level will be assigned for that page and the user will be asked to review the
> content by pointing at the troubling areas, and with the user input (human input) to the ai model, it will be
> able to fix these issues in the final markdown document by whatever technique is available."* … *"If the image is
> blurred, the user may ask to upscale the image with image upscaling model (klein 3 model which we can include in
> the package later if needed). If the text is wrong the human reader can inform the ai of it so the end-result is
> correctly made. If the graph is not clear and the vector web graphics is not sharp… it can be done."*

> *"Depending on the confidence level of the complex processed pages and contents, there will be an option in
> cruncher to choose between 2 things: 1. Either to keep the default option to 'review' these complex pages to
> perfect them. 2. OR to let the cruncher process them with vision capability LLM and write the confidence level of
> the complex elements and its approximated interpretation or representation to the user (in case the user has no
> time to process manually) but if they choose this choice they bear responsibility for accuracy. 3. But the user
> will have the option to review and perfect the gaps/missing/bad quality content at any later time if they wished
> as it will be registered inside the cruncher app for that PDF."*

**Two handlings, chosen by the reader** (`Objectives.md` → *What "restored" means*, item 5):

1. **Review** — the default. The queue below the threshold is worked through, as this task describes.
2. **Automatic** — the vision-capable model processes the complex pages and publishes each element's confidence
   level with its approximated interpretation. The reader takes responsibility for those pages' accuracy, and the
   app says so at the moment of the choice rather than after it.

Both leave the review **available later**: the gaps are registered against that PDF inside the app, and the reader
may perfect them at any time — so the automatic path is a deferral of the review, not a loss of it, and the
registered gaps are what makes the deferral recoverable.

The confidence number is `00280`; this task is what the reader does with it. **It is a review, not a gate** — a
book is published and chatable whether or not the review happens, and the review improves the edition rather than
unlocking it.

## Steps

1. **Sort the queue** — the pages below `00280`'s threshold, worst first, per book.
2. **Show the pair**: the rendered original page beside the markdown the pipeline wrote. The reader's complaint
   has to be made against something they can see, or "the text is wrong" is not actionable.
3. **Take the reader's pointer** — a region of the page, or a selection in the markdown, or a written correction.
   Any of the three is enough; the pointer is what the repair is aimed at.
4. **Repair with the leg that fits**: a blurred region → an upscaling model over the rendered crop (the
   Real-ESRGAN family — `docs/model-choices.md` §4; **no "klein 3" model exists**, dropped by the reader on
   2026-12-15); wrong text → the reader's correction applied and re-checked; a soft vector graphic → `00289`'s
   redraw at a higher fidelity.
5. **Record what was repaired** — the page, the region, the leg used, the before and after. The repair is part of
   the archive entry, so a re-run does not lose it and `00296` can score the repaired state.
6. **Re-score** — the repaired page's confidence is recalculated (`00280`), and the edition's agreement
   (`00296`) is recomputed over it.

## Verification

- A book whose review queue is non-empty, reviewed, re-scored, and whose edition scores higher than before.
- The repaired regions recorded in the archive entry, with the leg named.

## Notes

- **Nothing is downloaded without the reader's approval**, and the loop works without the upscaling model: the
  text correction and the vector redraw need no new file.
- **The polished edition is the product, not only the chat's input** (the reader, 2026-12-15): *"I want the
  produced markdown to be a PERFECT version of the PDF, not only for chatting with it and summarization
  but because I want this feature to be PART of the offered package of what cruncher can offer, to polish
  bad PDFs into neat and clean ones."* So the upscaler is a **shipping feature** — the edition a reader
  opens is the polished one — and `00293`'s assembled book carries the polished figures.
- **The reader is the reader, not the coder** (`Objectives.md`): the review is a panel in `ui/`, over a blurred
  background, opening on the same `appear` animation (`UI_Preferences.md` §1–§2).
- The repair writes to the **edition**, never back to the original — the archived `original.*` is the checksummed
  source and stays untouched.
- Related: `00280` (the score), `00289` (the redraw), `00287` (the figures), `00296` (the bar).
