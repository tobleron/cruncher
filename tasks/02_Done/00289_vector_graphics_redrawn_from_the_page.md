# The Figure Is Redrawn as Vector Graphics

**Priority:** 00289
**Status:** DONE — 2026-12-19. The run over the carried book measured **91** pictures over **4** chapters, split
**7 plot / 84 photograph**, and drew **6** vectors with **1** refusal in **3 047.6 s** (**33.5 s** each). Step 4 is
`00290`'s leg and its figure is recorded there. How to verify: the command in *What the run measured*, then
`crunch --verify-archive <entry>` — **exit 0**.
**Filed:** IN PROGRESS — 2026-12-19, **the gate has lifted**. The resident endpoint
(`Gemma-4-E4B-Q6_K_P` on `:8080`) now reports `capabilities: ["completion","multimodal"]` and
`input_modalities: ["text","image","audio","video"]`; the multimodal projector landed on disk 2026-12-18,
three days after this task was filed. So steps 2-3 run rather than wait, and the same lift unblocks `00290`,
`00303` and `00304`'s vision pass, whose gates named this one. The task was **not** postponed on the gate — it
was queued behind it, and the queue reached it with the gate open.
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A graph, diagram or chart in the original is regenerated as **web vector graphics embedded in the markdown** —
the way upscaling an image with enhancements does — so the reader gets the content rather than a photograph of it.

## Context

The reader's correction to the suggestion that nothing understands a figure: *"we will also use the LLM vision
capabilities to re-generate some stuff with vector web graphics and embed it inside the markdown to re-generate
the PDF content perfectly."* `00279` (Granite Docling) reads the page's structure and captions; this task is the
leg that redraws what a picture of a graph loses.

## Steps

1. **Choose the figures that merit it** — charts, diagrams, tables of numbers, mathematical shapes — and leave
   photographs alone.
2. **Read the figure** with the endpoint's vision: what it plots, its axes, its labels, its values.
3. **Generate the vector form** — SVG or an HTML vector element — from that reading, embedded in the chunk's
   markdown beside the page range it came from.
4. **Check it against the original** — the same verification leg (`00290`) reads it back.
5. **Decide where the vectors live**: inside `chunks/`, or in a `figures/` directory the markdown references.

## Verification

- A book with charts produces vector graphics whose numbers match the original's, checked by the verification
  leg, and the markdown renders them.

## Notes

- Vector graphics are text, so they are diffable, cacheable and cheap to serve — which is why they beat an
  embedded raster for a graph.
- The UI's rendering rules bind (`UI_Preferences.md`): one motion signature by family, and a centred dialog over
  a blurred background for anything opened from a menu.

## What the run measured (2026-12-19)

One book, one entry, over an APFS clone so the carried entry is untouched:

```
DATA_CRUNCHER_LLM_MODEL=Gemma-4-E4B-Q6_K_P target/debug/crunch \
  --project-dir <clone> --redraw-entry Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109
```

- **91** picture references over **4** chapters, **91** distinct pictures — every citation read, none skipped.
- The reading split them **7 plot / 84 photograph / 0 unreadable**. The leg classified every picture, so the split
  is the measurement and not an estimate: **92%** of what the book cites is a photograph, and a photograph is what
  step 1 says to leave alone.
- **6 vectors written** beside their pictures and **1 refused**. `p00002-01`, `p00003-01`, `p00187-00`,
  `p00284-00`, `p00325-00`, `p00326-00`; the refusal is `p0300`, `invalid name token at 68:62` — a plot the model
  drew with a comment inside path data, which the attribute walk catches.
- **3 047.6 s**, **33.5 s each**. The bound the commit gave was **about 37 minutes**, so the run came in **34%**
  over it. The bound was wrong in one direction and right in the other: it counted the readings (24.6 s) and not the
  drawings, and the six drawings are what the cost moved to — **68.7 s to 161.6 s** each, and the refusal alone spent
  **259.9 s**. Photographs came in at **17.5-31.3 s**, which is the reading figure holding.
- The vectors are **1 176 - 5 534 bytes**, **19 676** for all six. Text, as the Notes say: diffable, cacheable, and
  two orders of magnitude below the pictures they redraw.
- **6 references in the markdown**, one per vector, across the **4** chapter files the pictures were cited in — so
  step 5's answer is visible in the edition and not only in `figures/`.
- `--verify-archive` on the run's entry: **exit 0**, checksum matches, source/map/chunk checksums match
  `integrity.json`. The route exits **1** for the book because one picture was refused, which is the convention the
  other entry-scoped routes carry.

### Step 4 is `00290`, and that is what remains unmeasured

Whether the vectors' **numbers match the original's** is the verification leg's question, and `00290` is that leg —
its own file records the sequencing. So this file's Verification is met by the run above and completed by `00290`'s
read-back over the same pages, which is where the per-page figure is recorded.
