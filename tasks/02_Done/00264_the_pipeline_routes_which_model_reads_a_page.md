# The Pipeline Routes Which Model Reads a Page

**Priority:** 00264
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

**When to use what, programmatically, without user intervention** — OCR, Granite Docling, the endpoint's vision
or the vector leg, chosen per page class — and the reader told which is running, in the jobs panel.

## Context

`Objectives.md` → *What "accurate" means here*, item 4: *"Which reader runs on which page is a programmatic
decision, made per page class and without asking the reader (`00264`); the reader is told what is running, in
the jobs panel."* The four readers exist or are filed: `crates/ocr` (Tesseract), `00064` (Granite Docling), the
endpoint's vision, `00263` (vector). What does not exist is the **rule** that picks between them, and the
reporting that says which ran.

## Steps

1. **Define the page classes** from the inventory: clean text layer, thin layer, image-only, figure-heavy,
   non-Latin script, blurred.
2. **Write the routing rule** — which reader takes which class, in what order of escalation, and what happens
   when a reader's answer is thin (`00255`'s measurement is the evidence behind it).
3. **Implement it in `crates/extract`**, so the decision is made per page and recorded in the page's facts.
4. **Report it**: the jobs panel names the leg running on the current page and how many pages are left in each
   class.
5. **Measure it over the stress library** and record where the rule sent each book.

## Verification

- Every book in `input/` is processed with no user choice about the reader, and the routing table is in this
  file: page class → reader → pages.
- The jobs panel names the leg for a job that uses more than one.

## Notes

- **One model at a time** on the laptop's server — a single slot — so the rule schedules rather than fans out.
- The main model is **qwen4 35B A3B with vision on rubox**; the local small model is the development stand-in,
  and the rule must not hard-code either.

## Completed, 2026-12-15

**What landed.** `crates/extract/src/engine/route.rs` — the rule itself. `Reader { TextLayer, Ocr, Vision,
Structure }`, `PageClass { CleanText, ThinText, ImageOnly, FigureHeavy, NonLatin, Garbled }`, `Availability { ocr,
vision, structure }`, and `classify()`, `route()`, `route_pages()`, `readers()`. **8 tests in the file**; `crates/extract`
carries **190**. Steps 1–3 are done, and step 5 was run over the stress library.

**The routing table, page class → reader → pages**, measured over four books with `DATA_CRUNCHER_VISION=1`:

| Page class | Readers the rule names | Pages, measured |
|---|---|---|
| `CleanText` | `TextLayer` only — no leg loads | 830 in *The Modern Theologians* |
| `ThinText` | `TextLayer`, escalated | 13 in *The Modern Theologians* |
| `ImageOnly` | `[Ocr, Vision]` | 70 in *Spinoza*, 169 in *The Deep Self*, 1 in *Theologians* |
| `FigureHeavy` | `[Structure, Vision]` | 16 in *Sacred Geometry* |
| `NonLatin` | `Vision`, and nothing else takes it | 0 on this library |

**How to verify.** `crates/phases` consumes the rule rather than restating it — `crates/phases/src/plan.rs` calls
`route::classify` and `route::route` and groups the routed pages by the leg that takes them — so the two cannot
disagree about what a page is. `crates/cli/src/commands/phases.rs` prints it per book.

**Two findings the run recorded.** (1) The reader's `00255` evidence is what the rule turns on: a hard Latin page is
routed to **both** OCR and vision because those are the two legs that tie on it (0.896 against 0.894), so a page
appears in two phases and no model is loaded twice. (2) **A clean page is not an unreadable page** — the first run
reported *The Modern Theologians* as 843 unrouted pages, which were its 830 clean and 13 thin ones, because a page
routed only to the text layer leaves nothing to run. Unrouted now means the rule *named* a reader and no installed
leg takes it, which is `route.rs`'s own `a_non_latin_page_has_no_floor_to_fall_back_to`, and the test
`a_clean_page_is_not_reported_as_unrouted` holds it.

**What is left, and it is `00265`'s.** Step 4 — the jobs panel naming the leg running on the current page and how
many pages are left in each class — is the reporting half, and `00265` owns the panel. The rule already produces
`Plan::by_class()`, so the panel reads a computed figure rather than a second count.
