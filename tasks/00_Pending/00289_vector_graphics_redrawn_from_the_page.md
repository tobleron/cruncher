# The Figure Is Redrawn as Vector Graphics

**Priority:** 00289
**Status:** TO_DO — 2026-12-16, **gated on the vision model**: the resident endpoint
(`Gemma-4-E4B-Q6_K_P`, `/Users/r2/Desktop/Local_AI/models/Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q6_K_P.gguf`)
reports `modalities.vision: false`, and the vision model is a download awaiting the reader's yes. Steps 2-4
read the figure with the endpoint's vision and cannot run before it; step 1 (choosing the figures that merit
the redraw) is deterministic and stays with the task. The same gate holds `00290`, `00303` and `00304`'s
vision pass — they are postponed with their own gates when the queue reaches them.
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
