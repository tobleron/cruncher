# Vision Reads Back Every Complexly Processed Page

**Priority:** 00290
**Status:** TO_DO — 2026-12-16, **gated on the vision model**: every step past the set definition reads the
page back with the endpoint's vision, and the resident `Gemma-4-E4B-Q6_K_P` reports `modalities.vision: false`
(measured 2026-12-16 against `/props`). The vision model is a download awaiting the reader's yes; step 1 (the
set of complexly processed pages) is deterministic and stays with the task. Same gate as `00289`.
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Every page the pipeline had to work hard on is read back by the model's vision and checked against what was
written, so "polished" is a measured state and not an intention.

## Context

`Objectives.md` → *What "restored" means*, item 5: *"Every hard page is read back."* The
pages that need it are already identifiable — the quality pass marks image-only pages, the OCR leg marks the
pages it substituted text into, and the figure legs mark the pages carrying pictures (`00287`).

## Steps

1. **Define the set**: pages that were OCR'd, pages Docling read, pages a figure was redrawn for, pages whose
   text layer was thin or garbled.
2. **Read each one back** with the endpoint's vision and compare it against the chunk that was written from it.
3. **Score the comparison** — agreement, missing content, invented content — and record it per page.
4. **Decide what a disagreement does**: the page is re-read, marked, or reported to the reader in the jobs panel.
5. **Measure it over the stress library**, per book, and record the figures.

## Verification

- Every complexly processed page in a book carries a verification result, and the books' scores are in this
  file with the command that produced them.
- A page the verification disagrees with is not published as polished.

## Notes

- The verification is the leg that answers the reader's trust question: the edition is checked, not asserted.
- It runs on the same pages `00255` measures, so the two share a fixture set.
