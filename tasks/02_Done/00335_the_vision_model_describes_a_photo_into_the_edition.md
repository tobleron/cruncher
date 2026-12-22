# The vision model describes a photo, and the description travels as metadata

**Priority:** 00335
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00366`.
**Stage:** extract
**Created:** 2026-12-18
**Owner:** Agent

**Swept into:** `00366_Stage2_extract_the_nine_page_readings_are_swept_as_one_troubleshooting_pass.md` (`00366`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate into one troubleshooting task so as not to be lost."*

## Goal

A picture in the document gets **described by the vision model**, the description is stored as **metadata on the
figure** in the canonical edition, and the copy the model is later fed carries that description **as plain text** —
so a figure is answerable from without anyone looking at the plate.

## Context

**The reader, 2026-12-18:** *"add this as a pending task to make the vision model describe a photo and we then put it
as metadata into the asciidoc and put it plainly in the markdown given to the model later."* It arrives beside
`03_Postponed/00344_a_composite_page_treated_as_a_cover.md` and `00305_the_book_is_published_in_two_forms.md`, and
it is the first job the **resident model's vision capability** is used for: `run_gemma4_q6k.sh` binds `--mmproj` on
the f16 projector (**990 288 832 bytes**, `--image-max-tokens 1024`, `USE_VISION=0` for text-only), committed
`a16d8da` in the separate `Local_AI` repository. **The wiring is dry-run in both modes and no image has been sent** —
the server stayed text-only while the chunk run generated titles through `:8080`, and the projector adds ~0.92 GiB
to a ~10 GiB budget on a 16 GB machine.

**What the pipeline has today, and what it loses.** `crates/chunk/src/figures.rs:98` `cite` writes one line per
figure and `block:85` places it; the citation's **size and ppi were dropped on purpose** (`:88-96`), and the PNGs
carry **no `pHYs` chunk** (`IHDR / IDAT / IEND` only), so nothing on disk records the plate's resolution. Measured
over the carried **363**: **144** chunks carry a figure, **147** figure files, and **78** put every image at the
very end (`images-at-end`). The page's ornament is kept as a content picture — `p00323-00.png` is the decorative
circle p8 and p323 print at the page edge, not a photograph.

**The layout model cannot say what a picture is.** Its **19** labels carry `image` (**130** boxes) and nothing
finer, and `00290_vision_verifies_every_complex_page.md` is the open task for the same gap from the other side. The
route is already decided (`00331` §4½, decision 1): **route first, vision on the routed classes** — a composite page
is derivable from its regions, so the vision model reads only what the counts cannot judge, and **every finding is
cached per page** because the generative legs drift **2.6%** of tokens between two runs on the same page
(`docs/model-choices.md` §0) and an uncached reading does not survive a re-run.

**Where the description lands.** The canonical edition carries it as **metadata on the figure**, not as body text —
the same place `map.yaml` carries the page range and `integrity.json` the checksums. The reader's framing is that
this is why the edition moves to a richer markup first (`00331` §AH, `03_Postponed/00335`'s sibling): the markdown
the model is fed is a **derived view** written for retrieval, so a figure's description is a field it can read
rather than a paragraph it has to infer.

## Steps

1. **Route the pages** from `PageText.regions` and `page.columns` — a figure on a page the layout model reads as
   `image` with no `paragraph_title` and no prose is the class that goes to the vision model. The four classes are
   named in `00331` §4½: composite pages, caption against heading, list pages, and the plates.
2. **Send one plate per page**, capped: `--image-max-tokens 1024` at 128k context, and the description asked for as
   **what the picture shows**, its subject, and whether it is **content or ornament**. Nothing is asserted about the
   model's answer — it is a reading, and it is recorded as one.
3. **Cache per page**, keyed on the page and the model, so an identical file processed twice produces an identical
   entry — the archive's own rule, and the reason the drift figure matters.
4. **Write it as metadata beside the figure** in the canonical edition, and **plain text in the markdown** the model
   is fed: the description on the line the citation already writes, so `figures::cite`'s one line carries it and
   nothing else moves.
5. **Mark the ornament** as the page's graphic rather than a content picture, which is `UnresolvedFigure`
   (`shape.rs:147`) — the class that should say so, and the one `00286`'s first step reads.
6. **Restore the size and ppi the citation dropped**, because the description needs the plate's resolution to say
   whether it is legible, and the PNGs carry no `pHYs` chunk to read it from.

## Verification

- **Every routed page has a cached finding**, and a re-run of the same file reproduces the same text — measured on
  the two runs, not assumed from the drift figure.
- **A figure's description is answerable from without the plate**: a question about a photograph is answered from the
  chunk alone, and the answer names the page.
- **The ornament is not a content picture** on p8 and p323, and `UnresolvedFigure` reads **0**.
- **`images-at-end` does not go up** from **78** over the **363**, which is the figure the last round moved when a
  list item was read as prose.
- **`cargo test --workspace` and `cargo clippy --locked --workspace --all-targets -- -D warnings`** at both roots.

## Notes

- **The vision pass is not per page.** Decision 1 of `00331`, 2026-12-17: *"Route first, vision on the routed
  classes."* The layout model already classifies every page, so the vision model reads only what the counts cannot
  judge — and this task is the first job that reading is used for.
- **One model resident at a time**, so the description pass is a scheduled phase and not a per-page utility: a 3 B
  VLM per page does not fit beside the resident model on 16 GB.
- **The description is a reading, not a fact.** It is cached, it is marked as generated, and it is never written over
  the plate's own text — the same standing rule the summaries follow.
- **The markdown the model is fed is not for the reader.** The reader, 2026-12-18: the conversion back is *"ONLY to
  feed the model with it, for answering questions without the formatting baggage"* — so the front matter can be one
  page carrying the cover's description alone.
## Re-read against the caption the reader settled, 2026-12-18 (task `00336`)

**The reader, on the figures:** *"The original caption must be included as a caption just like in the original for
the asciidoc and the markdown representation. However a vision pass later will include the description of the image
as metadata in both asciidoc and markdown… This way we have both the original caption title representation faithful
to the author and the description that helps the LLM understand more when asked a question."*

**So the figure carries two things, and they are not the same thing.** The **author's caption** is the page's own
printed line and it is carried as a caption; the **description** is a reading the vision model makes and it is
carried as metadata. This task owns the second and nothing in it touches the first.

**What `00336` landed, so this task does not re-do it.** The caption now travels **under** the picture in both
forms — the reader's own question on chunk `00050` was *"the caption of the photograph appears BEFORE the
photograph, is that correct? Or it should be after?"* — and it is taken out of the page's prose so it is written
**once** rather than above and below the picture. `syntax::figure` takes the caption and `figures::text_without_
caption` takes the line out; both are measured over the **363** in `00336`.

**Step 4 is rewritten against that.** The description goes on the block **beside** the caption, not on the line the
citation writes — the citation's line is now the picture and the caption under it, and `figures::cite` returns
`image::…[figure]` with the caption beneath, so the description is a third member of the block and not a
substitution for either of the first two. **The alt text is the plate's own class and not the caption**, because
the reader's two parts are the caption and the description and the alt text is neither; it stays populated so a
figure the book does not label still names itself.

**`images-at-end` is re-measured after, not assumed.** It read **78** over the **363** before this task, and the
caption moving under the picture is exactly the kind of change that moves it, so the figure is taken again on the
carried set rather than carried forward.

**The slot exists now, in the derived copy** (task `00336`, the reader, 2026-12-18: *"instead of the image
placeholders for it, put a placeholder for the image description that will be generated from the LLM to describe
what is in the photo in addition to the original caption by the original book author"*). `syntax::figure` writes
the two forms apart, and the markdown carries **no picture macro**:

| form | a plate |
| --- | --- |
| canonical | `image::figures/p00051-00.png[figure]` then the author's caption under it |
| derived | `Picture (figures/p00051-00.png) — figure: A CLOTHOID LOOP IN HAINES CITY, FLORIDA.` then `Description: [pending]` |

**So this task has one line to write into and not a block to find.** `Description: [pending]` is the slot, it says
what is missing rather than standing empty (`00278`'s rule that an addition is said to be one), and the author's
caption stays on the line above it in both forms. `syntax::is_figure` reads the derived shape, so a reader of the
chunk does not take it for prose. **147** pictures on the reference book, every one of them carrying the literal
alt text `figure` before `a6d68f2cb`.
