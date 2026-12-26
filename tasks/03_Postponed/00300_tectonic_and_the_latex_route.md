# Tectonic and the LaTeX Route — Measured When a Book Needs It

**Priority:** 00300
**Status:** POSTPONED
**Stage:** publish
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Measure whether **`tectonic`** would carry a book whose mathematics goes past Typst's equation set — and whether it
is worth the install — rather than deciding either way in advance.

## Context

The reader, 2026-12-15: *"I am not sure what tectonic will be for but if it will solve a complex problem keep it in
postponed tasks for now to check it later since you are telling me it is going to be a huge download."*

The measurement that put it here (`docs/markup-formats.md` → *LaTeX, when we can and when we should*):

- **`-t latex` carries the input unchanged** — `\(ax^2 + bx + c = 0\)`, `\frac`, `\sqrt` come out as they went in,
  because the mathematics in a markdown book *is* LaTeX mathematics. It is the only route that needs no translator
  for the worst case.
- **No engine is installed**: `pdflatex`, `xelatex`, `lualatex` and `tectonic` are all absent, and
  `pandoc -f markdown_mmd -t pdf` fails with `pdflatex: createProcess: find_executable: failed`.
- **Typst converted the same four equations** — `frac`, `sqrt`, `plus.minus`, `sum_(n = 1)^oo 1 / n^2 = pi^2 / 6` —
  and is a Rust crate, so `AGENTS.md` → *Rust* already has its answer for the case the project is in.

**Tectonic** is the smallest candidate: one self-contained binary that fetches its own packages, against a ~5 GB tree
for TeX Live. Nothing else in the product is that large, so it would be the biggest external dependency the project
could take, and it needs a written reason beside it in `AGENTS.md` → *Rust* — the same shape Tesseract's has, with
`00284` named as its replacement.

## The precondition that blocked it

**A book whose mathematics uses constructs Typst's equation set does not cover** — measured on that book, not
assumed. The named triggers (`docs/markup-formats.md`):

- `amsmath` environments — `align`, `cases`, `aligned`, `substack` — and `\operatorname`.
- Packages the equations depend on: `chemfig`, `siunitx`, `tikz`, and `biblatex` with a real bibliography style.
- **A source book that was itself set in TeX** — an arXiv paper, an older academic press — whose own equations are
  already TeX, so reproducing them means TeX. This is the one case no substitute covers, because the fidelity being
  asked for *is* the typesetting.

## Steps

1. **Wait for the precondition.** When `00295` publishes a book, record which constructs its mathematics uses
   beside the artefacts — that record is what decides whether this task is reachable.
2. **Measure `tectonic` on the four equations** the format study used, and on whatever the blocked book needs.
3. **Measure its package cache**, not just the binary — the download is the cache, and the cache is what a fresh
   clone would carry.
4. **Write the reason beside it in `AGENTS.md` → *Rust*** if it is taken, or close the task if it is not.

## Verification

- A measurement of `tectonic` against the blocked book's mathematics, and a recorded size for its cache.
- `AGENTS.md` → *Rust* carries the reason, either way.

## Notes

- **Postponed on the reader's yes, 2026-12-15** — the download is large enough that it waits for a book that needs
  it, and the decision is made against a real book rather than against a hypothetical one.
- Related: `00295` (the publisher, whose step 3 records the constructs), `00284` (OCR in Rust, the same rule),
  `00281` (the hardware floor, which a TeX tree does not touch).
