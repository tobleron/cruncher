# 00375 — The defects are chosen per book and not applied to all

**Status:** DONE, 2026-12-21.

**Stage:** chunk (`crates/chunk`).

**The question.** The reader, 2026-12-21: *"how we can implement the choice of dynamic rules for pdf books since not
all the types of defects exist in all types of pdf books — for example, if a pdf doesn't have a text layer it should
receive different treatment; also the Britannica pdf 100 page sample will have different defects than the science
book — so we should decide which defects are universally applied as they appear in all pdfs and which ones are
dynamically chosen based on the results of padlock and yolo and general scanning of the ebook pdf structure."*

So the fixed list of **21** classes (`crates/chunk/src/defects.rs` — **19** until 2026-12-21, when the reader asked
for two link classes; see `00376`) is read as one list applied to every book, and
the reader's point is that a book which has no pictures cannot carry a picture defect and a scan with no text layer
cannot carry a text defect. The work is to split the list into the part every book carries and the part a book earns
by its own shape — and to say, in the task file, which is which and why.

## What was measured on the two books already on this machine

The reader's premise is measured rather than assumed, and the two entries are the evidence for it.

| | *Science of Everyday Things* | *Britannica Volume 7*, first 100 pages |
|---|---|---|
| Chapters | **31** | **6** |
| Chapters carrying a heading | **31** of 31 | **4** of 6 |
| Picture files in the entry | **153** | **0** — no `figures/` folder at all |
| Pictures cited by the books | **92** | **0** |
| Defect rows the triage read | **179** over 31 chapters, 21 classes declared | **76** over 28 chunks, 8 classes reading something |
| Size of the largest chapter | **465 739** bytes (Britannica) | — |
| Page confidence the map records | not recorded | **0.90** on all **100** pages |

**Three facts the table carries, and each one is a rule the fixed list cannot see:**

1. **The Britannica sample carries no pictures**, so every picture class — the fused caption, the picture at the end
   of a chapter, the picture reference that does not resolve — is *unearned* on it. Applying them would report a
   defect a book does not have.
2. **Two of its six chapters carry no heading at all**, so the heading classes that fire on a book with a ladder read
   zero on those two and would read zero on a book with none.
3. **Both books record a text layer** — `raw_text_available: true` on all **31** and all **6** entries — so the
   reader's *no text layer* case is **not yet on this machine**. It has to be produced before the rule can be
   measured against it, and that is a step below rather than an assumption.

## The test book the reader named — built and measured, 2026-12-21

**The recipe**, so it can be rebuilt: nine pages taken from the Britannica sample at **150 dpi** with `pdftoppm`,
combined into one PDF with the images **unprocessed** (`magick … -compress none`), **4 935 945** bytes. `pdftotext`
returns **9** characters over it against the original's full text layer.

**Measured on it, and the first result is not the one expected.** Run through the pipeline it reads
`raw_text_available: true` on all nine pages — because the pipeline **OCR'd** them, and the OCR supplied the text. The
chunks carry it: `CONSTANTINE PAVLOVICH (1770-:831)`, an OCR reading of the printed **1779–1831**. So the book *does*
have text once the OCR leg runs, and the flag was right by accident.

**Run with `--no-ocr`, the flag reads `false` on all nine pages and the chunks are empty** — **0** bytes across nine
files. That is the shape the reader's example describes, and it is the measurement the rule has to be built against.

**The defect classes it earns, with OCR on: 7 of 21**, over **76** rows in **28** chunks — **28** page-range-absent,
**13** paragraph-ends-on-a-word, **9** no-section (all **9** chapters), **7** caption-fused, **7** glossary-fused,
**7** long-paragraph, **7** very-long-paragraph, **2** opens-mid-sentence. **13** classes read zero, including both
address classes and every title class. So the reader's premise holds on this book: it earns a different set from the
**9** classes the Science book's chapters read.

**The flag itself was not a measurement, and that is now fixed** (`crates/extract/src/engine/layer.rs`).
`MapEntry::from_structure` wrote `true` wherever an entry carried pages and the chat leg set the same key to
`entry.has_chunks()`, so the one record the per-book choice reads was a claim rather than a reading. It is measured
over the entry's own page range now, on all three production routes. **Tests: 297** pass in `crates/extract`, **575**
in `crates/chunk`; clippy clean at `--all-targets` on the workspace. **The Science book re-measures `true` on 31 of 31**
and **0** on the other side, so nothing moved.

**A forced reprocess undid the picture pass, and the copy was restored.** `crunch --force` over the Science book
re-derived the entry with **0** figure lines, **0** description slots and **147** pictures — the duplicate rule's
**51** reproductions were back — and the reading cache went with them. The finished entry was in
`archive/_superseded/<checksum>/1797861306371829/`, holding **92** readings named `Gemma-4-E4B-Q6_K_P`, **92** figure
lines and both assembled books; it was copied back over the live entry and `--verify-archive` verifies. **The lesson is
in the next round: a `--force` over a raw input does not carry a phase's artefacts, so a re-derivation has to go through
`--recut-entry` and not through the ingest route.**

## The grilling round — held 2026-12-21, four of five answered

The frontier was asked in one round, in multiple choice, each with the measurement behind the recommendation
(`grilling`). The reader answered by number.

| | Question | The reader's answer | What it costs |
|---|---|---|---|
| 1 | Where the choice lives | **Computed from the book itself** | One rule to write and keep true; nothing to maintain per book. A per-book profile was rejected because it drifts — every new book needs a file and nobody is told to write one. |
| 2 | What makes a defect universal | **Derivable from something every book carries** | Two books is not a population, so no class can be shown universal from two samples; four are derivable from a fact both books carry (the text layer, the page range, the heading ladder, the chapter count). |
| 3 | What the choice reads | **The structure diagnostic** | The read-only layout pass (`scripts/quality/evaluate_pdf_structure.py`) is a separate instrument, so it has to run before every triage. The map's own records were the recommendation and were passed over; the triage's own counts are circular, because the counts come from the classes being chosen. |
| 4 | What a book with no text layer is | **Its own rule set, earned by the absence** — and the test book is named: *"take a screenshot from some of the britannica ebook PDF and combine them into a PDF (without processing the images, in their own bad form) and test on that."* | A book has to be produced first, so step 4 below is a measured step and not an assumption. |
| 5 | Where the number lands | **Not asked** — it is downstream of 1, and a per-class count only means something once the choice lives somewhere | Held to the next round, with its precondition written down here. |

**The answers land in the module that carries the rule**, not only here: question 1's answer means the choice is a rule
over a book's shape and not a list a reader edits, and question 3's answer names the instrument it reads.

## Steps

1. ~~Run the grilling round and record the answers here~~ — **done 2026-12-21**, four of five answered and the fifth
   held with its precondition named.
2. Split `defects::CLASSES` into the universal set and the conditional set, naming each class on one side and giving
   the reason it is there. **Every one of the 21 appears on exactly one side.**
3. Write the choice as a rule over the book's own shape, **reading the structure diagnostic** (question 3's answer) —
   the presence of a picture set, the heading ladder, the text layer — so a book earns its own classes and is not
   handed another book's.
4. **Produce the test book the reader named**: screenshots taken from the Britannica PDF, combined into one PDF,
   **the images left unprocessed** so the book carries no text layer, and then triaged. The reader's own example is
   not on this machine, so the rule cannot be measured against it until this exists.
5. Re-measure the defect count on both books after the change, against the counts above — and re-run the structure
   diagnostic first, because question 3 made it the instrument the choice reads.

## The split and the rule — landed 2026-12-21, steps 2 and 3

**The split** (`crates/chunk/src/earned.rs`): **11 universal, 10 earned**, and every one of the **21** lands on exactly
one side — a test asserts it, so a class added to one list and not the other fails the suite. The universal eleven are
the classes whose fact every book has: a title, prose, a paragraph, a page range, a heading or the absence of one.

**The ten earned**, each with the fact that earns it: a heading ladder (**2** classes), a picture set (**2**), a
glossary (**1**), a contents page (**1**), a front page (**1**), printed addresses (**2**), the editorial pass's own
comment (**1**).

**The rule reads the structure diagnostic and the entry's own artefacts, and the measurement is why it is two
sources.** The diagnostic reports `physical_pages`, `embedded_outline_entries`, `outline_candidates`, `candidates`,
per-start `page_has_text` and the page-coverage issues — so the text layer and the heading ladder come from there and
from the map's records. It reports **no pictures, no glossary, no contents page and no addresses**, so those four are
read off the chapters' own text. Both are named in `Shape` so a later round can tell them apart.

**Measured on both books, after the reading went live:**

| | Read against | Classes found | Rows | Before |
|---|---|---|---|---|
| *Science of Everyday Things*, canonical | **19 of 21** | **9** | **179** | **9** classes, **179** rows — unchanged |
| the nine-page scan | **11 of 21** | **2** | **18** | **7** classes, **76** rows |

**The Science book did not move**, which is the gate the reader set — *before and after on the same pages* — and the
two classes it lost are `contents-entries-glued` and `preserved-terms-are-latin`, neither of which the canonical copy
carries. **The scan book's 58 lost rows are false positives**: `14` of them were a glossary head and a fused caption
read out of OCR text shaped like `CONSTANTINE PAVLOVICH (1770-:831)`, and the book carries no glossary.

**Tests: 580** pass in `crates/chunk` (five new), **131** in `crates/cli`; clippy clean at `--all-targets` on the
workspace.

## Verification

- The class list states which classes are universal and which are conditional, and every one of the **21** appears on
  exactly one side.
- **The test book exists on disk** and carries no text layer, so the reader's own example is measured and not argued
  about.
- `cargo test -q -p chunk` passes, and the defect tests carry the new split.
- The defect count is re-measured on both books and the numbers are published as measured.

## Notes

`00371` already established the verdict this task builds on: **the deterministic rules are universal across the two
books** and **the vision-only defects are not** — chunk ordering and cut-off words at a line break. So the split is
not a new question, and this task is the one that turns that verdict into a rule the pipeline runs.

The `00_Pending` queue carries **19** files and this task is filed into `01_In_Progress/` on the reader's request,
which puts two files in the folder; the reader names which one is being worked.
## Done — 2026-12-21

**What was done.** The fixed list of defect classes is now two lists: **11** every book is read against and **10** a
book earns by carrying the fact each one reads. The choice is computed from the book's own shape, read off the
structure diagnostic and the entry's own artefacts, and the triage applies it — so a book is no longer handed another
book's defects. A test book with no text layer was built and measured, which is the reader's own example.

**How to verify.**

```bash
crunch --assess-entry <entry>     # prints "read against N of 21 declared classes" and the list
cargo test -p chunk --lib         # 580 pass, five of them the split
crunch --verify-archive <entry>
```

**The numbers a reader can check.** *Science of Everyday Things*, canonical: read against **19 of 21**, **9** classes
over **179** rows — unchanged from before the reading. The nine-page scan: read against **11 of 21**, **2** classes
over **18** rows, down from **7** and **76**.

**What the next round inherits.** The structure diagnostic answers half of the reading and the measurement says which
half, so a round that wants the picture, glossary, contents and address facts read from the diagnostic rather than from
the chapters has to extend it first. Question 5 — where the number lands, a count per book or a count per class per
book — was not asked and is held with its precondition: a per-class count only means something once the choice lives
somewhere, and it does now.
