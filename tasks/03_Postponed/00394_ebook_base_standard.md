# Ebook Base Standard and Recorded Defect Review

**Priority:** 00394
**Status:** POSTPONED — 2026-12-26, the reader froze the restoration pipeline; the **27** open records below are logged
with their figures in `docs/restoration-freeze-2026-12-26.md`. Previously `IN_PROGRESS`.
**Stage:** project
**Created:** 2026-12-23
**Owner:** Agent

## Goal
Finalize the ebook base standard as a human guide and machine-readable rule table, then resolve the recorded defects one by one at the reader’s direction.

## Context
The companion reference is `docs/base_book_rules.md`; the machine-readable table is `docs/base_book_rules.json`. The reader chose a provisional core, deterministic rules first, one model problem per request at the final stage, safe heuristic fallback, visible unresolved warnings, placeholder example pictures, and reader review of the final AsciiDoc, EPUB and PDF. The current library has 6 live books; the long-run target is at least 100.

## Progress
- [x] Rule 3, first half — the renderer no longer imposes an appearance. `h4` carried `font-style: italic`; the science book prints its sub-headings in capitals with an underline. The sheet now sets the role's size only. Both books re-rendered: the standard's page 2 pictures, the science book's **92** citations, **0** missing beside either.
- [ ] Rule 3, second half — the book's own heading appearance is **not recorded** beside the heading. 31 `underline` rows in the entry read `no_page_evidence`, count 0, one per chapter, so the entry holds no fact about how the page printed them.
- [x] The page does print the underline, and the claim is now measured rather than asserted. The review read the annotation count as the page printing nothing; the reader's own vision on the crop of page 19 shows `CONCEPT`, `HOW IT WORKS` and both mixed-case sub-titles underlined, and `decoration` reads **365** pages at **0** annotations of every kind. The mark is a **drawn rule**, so it is on the page and absent from the data. The wording in `page_side.rs` is corrected and the reading is added to the standard's pending list.
- [ ] The rendered page carries **no** picture size — `<img src="p00001-00.png" alt="Placeholder cover">`. The standard scopes the size rule to the stored form, so this is recorded and not fixed: the page is the approximation, not the edition.
- [x] Standard finalised 2026-12-23 — twelve decisions taken in three rounds; the machine table carries **22 rules**, all unique, and parses. Every element a book carries is in scope, so all 20 of the reader's elements plus the 5 presentation classes are covered, which retires the audit's finding that **22 of the 27** open records had no rule of their own.
- [x] Defect 2 — base-book pictures: deterministic placeholders written; parser reports 0 warnings and the renderer reports 0 missing pictures.
- [x] Defect 1 targets — all 57 missing David Icke pictures recovered from the original PDF and restored; archive integrity verified.
- [x] Defect 1 sizes — the writer now emits plate dimensions. David Icke (57) and Rumi (1) were re-cut, assembled and verified.
- [ ] Defect 1 captions — 58 citations still lack a caption mark; page evidence or a final model pass is still needed.
- [x] Physics re-cut — completed: 31 chapters, 365 pages, 92 citations sized, 0 missing targets, archive integrity verified. Final book rendered and opened.

## Steps
1. The reader dictates defects one by one using the catalogue numbers below.
2. Apply each approved rule or repair and update the companion reference.
3. Produce the final AsciiDoc, EPUB and PDF for the reader’s review.
4. Re-score the provisional core after the 100-book scan.

## Verification
- The reader will revise the final AsciiDoc, EPUB and PDF and tell when all is good.
- Every approved defect has a deterministic rule or a named unresolved task with a visible warning.
- No model request contains multiple questions; model work occurs only after deterministic rules.

## Notes
- Placeholder pictures were chosen even though matching archive pictures exist. No download is needed.
- Statuses below are as recorded in the session and specification sweep; they are not a new verification pass.

## The second round — eleven answers, 2026-12-23

A Q&A session ran after the tree's re-cut: the reader asked, the agent answered from measured evidence, and the round
that followed took **eleven** decisions and left the frontier at **0**. Each answer landed in **three places** — the
standard, this task, and the superseded statement naming its successor — on the reader's own choice (question 7).

| # | The answer | Where it lands |
|---|---|---|
| 1 | **Prompted** for the rest of the goal — the deciding question, asked once | `AGENTS.md` → *Asking, and working unattended* |
| 2 | The reader's eyes read the **finished editions after publication**, plus **5** of **365** before it | standard → *Who reads the page*; `AGENTS.md` → *Vision double-check* |
| 3 | The two classifiers are **tested**; the combination that agrees with the page most is in force | standard → *When a model pass runs*; `00396` |
| 4 | Vision reads the original pages to find the **cause** of the word gap, **then the reader is prompted** | standard → *Editions*; `00399` |
| 5 | A confidence figure **per element**, same 0.90 bar | standard → *What the pipeline can and cannot do*; `00397` |
| 6 | The pass **runs automatically** when a gate opens, on a **crop** | standard → *When a model pass runs*; `00398` |
| 7 | **Three places** per answer | this file, the standard, the successor |
| 8 | The test measures **agreement with the page's own evidence** | `00396` |
| 9 | The crop is **the region, tightened to the element** | `00398` |
| 10 | The figure is **both numbers, the lower one deciding** | `00397` |
| 11 | With no region, **fall back to the element's box**, marked | `00398` |

**Two picks were stated rather than asked**, as conventional defaults with nothing measured moving them: the test runs
on the **4** live books that carry measured figures — the **6** less the **2** non-English — and when the two
confidence figures disagree **both are reported and the lower one binds**.

**Two reversals, and one left open.**

- The **eyes** move after publication, with the sample kept before it. `AGENTS.md` → *Vision double-check* names the
  standard as its successor. The reason the sample stays is measured: the model's own read-back returned **0 agreeing**
  pages out of **19** and out of **70**, and the reader's vision read **1779–1831** where the model read **1772–1851**.
- The **suspicion count** stops deciding what runs and becomes a review aid. `00371`'s judge line names the standard as
  its successor.
- The **gate itself is not decided** — question 3 turned it into a measurement, so Gate A cannot be built against a
  named combination until `00396` runs.

**What the round did not change.** One problem per request. The deterministic rules before every model pass. The
**0.90** bar, and the claim of a measured edition with named defects. The four stopped strategies. The
eleven-universal / ten-earned defect split.

**The machine table moved with it** — `docs/base_book_rules.json` is at schema **3**, carrying **27** rules, all
unique, and parsing. Nothing in the code reads it (measured: no `.rs`, `.py`, `.sh` or `.toml` cites it), so the bump
is a document change and not a contract change.

## Two more, the same day — 12 and 13

Asked after the cause of the word gap was measured, and both landed in three places.

| # | The answer | Where it lands |
|---|---|---|
| 12 | **Compare by title, not by position** — with the reader's side note that **the two word counts are not compared at all** | standard → *Editions*; `00399`; the `two_copies` rule |
| 13 | **Read only the unexplained part** — the model reads what the table cannot answer | standard → *Editions*; `00399` |

**The side note is a standing rule, not a measurement.** The markdown is made for the model and differs legitimately:
a link carrying only its domain, an image description in place of the image. Words the AsciiDoc does not carry are
expected there. So the recorded **540** words and **3 048** characters were never a defect figure, and the
re-measurement that replaced them — **3 949** by count, **1 651** on the body — is recorded as what the copies
actually carry apart, not as a loss.

**A defect found while producing the work, fixed and reported rather than filed.** The agreement measurement's
page-to-chapter pairing indexed **31** map entries into **1 307** derived files, so a page was compared against an
unrelated section. Page 9 prints *Frame of Reference* and was paired with the contributors page, sharing **3** of its
**169** long words. With the pairing broken the four figures read **0.1317 / 0.1240 / 0.0436 / 0.7096**; **after the
fix they read 0.9824 / 0.9933 / 0.8949 / 0.9957**, within **0.0003 / 0.0003 / 0.0122 / 0.0008** of the figures
recorded on 2026-12-19. The pairing now takes the copy whose count matches the map.

**One correction to the same finding.** The position shift was first reported as an ordering cause. Measuring the
relative order rather than the indices shows **779** of **782** unique titles form a common subsequence, so the two
copies agree on order and the difference is **insertions** — **44** more unique titles in the markdown. The shift is
a consequence of those insertions, not a defect of its own.

## The standard's own decisions, taken after the twelve

Four more were taken by the reader on 2026-12-23, in the same round as the tree's re-cut, and they land in `docs/base_book_rules.md` and `docs/base_book_rules.json`:

- **The confidence bar is 0.90, and a page under it is a named defect.** Three things read the figure today and none of them stopped a book; the stopping is the new part. On the carried book that is **16** pages of **365**.
- **The claim is a measured edition with named defects**, not a perfect one — the two copies are **540** words apart in **27** of **31** chapters.
- **When a stage cannot run, the warning names the stage** and what would have prevented it.
- **Four strategies are named as unable to work**: two models at once, fetching what the restoration needs, a page whose drawing has no picture object, and restarting a summarising run. The last is being un-stopped by a resume leg.
- **The second layout classifier takes the first's place**, and the first's figures — **5 956** regions, **437** sub-titles — are kept and marked as the old classifier's until the second runs. The second has never run and is **56 MB** read by nothing.

## The twelve decisions, 2026-12-23

Round one closed coverage and the two model questions. Round two closed the eight elements, paragraph breaks, spelling and untitled chapters. Round three closed tables, page ranges, languages and the two copies. Each answer is in `docs/base_book_rules.md` and `docs/base_book_rules.json`; what is open for the work is in the table below.

| # | Decision | Where the work is |
|---|---|---|
| 1 | Every element the books carry, not the subset the base book shows | standard; question marks stay out of the base book on the reader's choice |
| 2 | Headings: page evidence first, then both classifiers, then a model pass on one suspicious word | `heading_precedence` |
| 3 | Captions: classification, then heuristics, then one model pass per picture | `picture_captions`; closes the 58 open citations |
| 4 | Drawn figures: read the drawing, then offer the model | `drawn_figures`; page 13's graph has no image object |
| 5 | The eight elements take the page's spans first, the classifiers second | `elements_without_page_contract` |
| 6 | A paragraph break inside a sentence is dissolved | `paragraph_break_in_sentence` |
| 7 | Spelling correct only in the document's own language, plus a final model pass | `spelling` |
| 8 | An untitled chapter gets one model pass per chapter, marked in the metadata as AI-generated | `untitled_chapter_names` |
| 9 | Inside the region the classifier returns, cut rows and columns off the page's own geometry | `tables`; retires the 10 765-character line |
| 10 | Every chapter carries its pages; a missing range is a named defect and stops the clean claim | `page_ranges` |
| 11 | An unread language keeps its words as written and the book is logged | `languages` |
| 12 | The words must match; a disagreement is settled by vision, and only a meaning change is a defect | `two_copies`; a two-column page restored as one is allowed |

**Open after the round, by count:** 4 rules to build — page-break word join, run-in headings kept inline, heading role separated from appearance, vector figures recovered. Two of them already have pending task files (`00383`, `00387`, `00384`, `00389` in `00_Pending/`). Nothing in the frontier is unanswered; the remaining decisions are the 100-book re-score and the reader's own review of the finished editions.

## Recorded defect catalogue

### Open or unresolved — 27 records

1. Pictures lack captions, sizes or valid targets: 150 pictures; 57 references resolve to no file. Earlier, 64 picture-side lines were undecided between caption and printed title.
2. The base book’s declared image directory and images are absent. It declares `../figures` and cites `p00001-00.png` and `p00002-01.png`; matching filenames exist only in archive entries.
3. Detected tables are not routed as tables: 9 table regions over 30 pages; one trade table arrives as a 10 765-character line.
4. Sentence and word-boundary defects remain: 712 paragraph breaks inside sentences; cut words 550, 504 and 261; two titles with a leading `|`; six lines ending mid-word in a hyphen.
5. Run-together words remain: 49 encyclopedia rows, 26 hyphenated compounds and 23 spelled apart; `churchof` and `bishopof` remain.
6. The spelling blind spot is unmeasured or unrepaired: 555 distinct words on the physics book have no form within two edits; the wider measurement is 991; the model pass was not run.
7. Eight elements have no page-side evidence contract: `underline`, `line_through`, `bullets`, `numbered_points`, `links`, `question_marks`, `line_breaks`, `split_blocks`. This leaves 398 held-open rows, including 95 of 104 on the poetry book.
8. Headingless or untitled chapters remain: ten poetry chapters are untitled; earlier measurements found 91 of 133 canonical chapters without headings and four entries with no matching heading.
9. Page-range fidelity is incomplete: the re-cut census has 31 page ranges absent; the library-wide range measurement was dropped.
10. Caption order cannot be proved by the existing order metric: caption above versus below returns 0.7101 over 27 415 pairs.
11. Caption and image counts are not settled: `images` moved 4 → 3 without an explaining hypothesis; the caption figure 9 came from before the writer was restored.
12. Verse detection is not generalised or geometrically wired: a second poetry book is required; the geometry helper is not called; non-verse marks remain in noise and maths runs.
13. The base model is incomplete and its appearance is unconfirmed: 19 of 20 elements; question marks deliberately omitted; the hand-written stylesheet is an approximation; reader confirmation remains.
14. The goal document contains template and table-format residue: nine occurrences of brand placeholders; the completion command does not exist; rows 40–79 restart with `|` after blank lines without a table header.
15. The two-column fix has an unresolved gate and pending reader review: the gate changes by +5 tokens, none prose; a word-length-rule crop is also owed.
16. The no-text-layer book is only one-ninth cut: 9 pages read against 39 map entries.
17. Internal names and document-header facts are missing: 80+ internal-name lines and four header attributes for which the pipeline has no fact.
18. The canonical and derived editions still disagree: 3 048 characters apart; assembled books 540 words apart; 27 of 31 chapters differ; an earlier record names 2 085 words lost at subdivision.
19. The external model configuration file is not built; required precedence is flag, environment variable, file, then endpoint resolution.
20. Input and language support remain limited: English only; other languages detected and preserved but not supported; two Arabic books excluded; DOCX, HTML and EPUB support need file-specific validation.
21. Clones can lack book text, originals and pictures: generated text is not shipped; originals are ignored; figures and indexes are rebuildable only where the book exists.
22. Most image objects do not travel as pictures: 88.6% of 9 688 image objects were classified as not pictures, including 7 476 whole pages and 1 107 rules.
23. Structure validation is not semantic proof: low-confidence or missing structure needs review; page coverage and map agreement do not prove semantic boundary accuracy.
24. Some subjects have no page placement: of 70 subjects, 3 are unplaced and shown as `no pages`; they open the coarsest chapter rather than a true page slice.
25. Icon work and reader verdict remain open: five chrome or rail glyphs and the reasoning bulb are hand-drawn; the shipped `eagle` reads as a garment; reader verdict on the first sheet is owed.
26. Telegram voice notes can be acknowledged and lost: the watcher was alive, but the note was reported, not fixed, and is tracked nowhere.
27. Additional documentation path and format errors: README calls the extractor the PyMuPDF service client; AGENTS still says chunks are markdown; the download queue has a duplicated models path; the base book says “Second edition” while setting `:edition: first`.

### Explicitly resolved — 15 records

1. Failed summaries mislabeled as complete: readers now gate on a count rather than a summaries directory.
2. Periods in page references split sentences and footnotes: the period/digit guard fixed 73 of 359 shared chunks.
3. Author-intended paragraph boundaries were cut: trimming at ingest and retrieval was removed.
4. Duplicate captions, heads, footnotes and missing terminators were fixed in the recorded re-run.
5. Reader-reported edition defects were fixed, including index dots, footer naming, missing images, URL breaks, caption promotion, repeated titles, page-number leakage and ornament citations.
6. Contents headings and chapter links were wrong: fake headings reached 0; contents links reached 82 of 86 with 0 dead links.
7. The base book’s own references were dangling: three dead links and one literal reference became 0 parser warnings and 6 of 6 resolving links.
8. Chat mathematics lacked a renderer: KaTeX was added at marked seams.
9. Documentation named Markdown as the publication source: the later record makes AsciiDoc canonical.
10. Named run-together words were repaired: `attorneygeneral`, `Memoirs'of` and `Conway,returning` are gone.
11. Broken titles were reduced to zero in that census: 217 → 0.
12. The order metric’s false reading on page 154 was fixed: letter-spaced running heads produced 0.0114; per-pair testing moved the page to 1.00 and the book from 0.4274 → 0.9965.
13. The historical David Icke archive entry was broken: bare checksum, duplicate checksum and third layout were recorded and resolved historically.
14. Model identity and Arabic readings were corrected: endpoint resolution identified Gemma; `oar-ocr` superseded Tesseract for Arabic.
15. Page 14’s two columns were joined into one sentence: columns now read down their own blocks; the residual non-prose gate change is open separately.

### Historical or dated records — 13 records

1. The 2026-12-16 residue audit recorded flattened exponents, 44 lowercase mid-sentence openings, 732 Netter column fusions, a 612-page front-matter collapse, fused part-opener lists, abbreviation-unsafe cuts, caption fragility, lost geometry and stripped metadata.
2. The Science edition agreement measurement found 3 578 absent tokens, 3 151 218 invented tokens, only 4 216 of 4 776 digit tokens present, 184 displaced order pairs, 25 pages below 0.95, and `p0001` with no chunk; the task was postponed.
3. Vision read-back was poor or incomplete: Spinoza had 0 agreeing, 58 omitting, 58 inventing and 12 unread over 70 pages; The Deep Self stopped at 86 of 169 pages.
4. Measurement coverage gaps were recorded: 13 of 18 entries had no confidence line; Docling page coverage was unnamed; stubs scored 0.1247 versus 0.9827 for AsciiDoc; the summary edition had no command.
5. The 2026-12-21 picture and repair pass remained unfinished: blur, upscale, sharpen and resize were not built; a reading-model contrast pass remained; discarded chapters had 6 rows past the end and 1 chapter gone; the reference pair differed by 5 544 words.
6. Residual title, section and census defects were open at those closes: examples include glued titles, 112 `title-glued` rows, roughly 250 open boxes, a heading-ladder skip and unscaled font size 1.000; the census also listed 272 long paragraphs, 163 paragraphs ending on a word, 97 captions fused into prose, 84 glossary entries fused into prose and 46 very long paragraphs.
7. The superseded plan recorded old structural defects: no embedded outline, fixed five-page fallback groups, extractive summaries, a printed index absent from the source, inconsistent printed labels, image-only pages, non-semantic EPUB groups, incorrect one-page Protocols chunks and typography fallback adding 14 boundaries.
8. Pandoc conversion experiments recorded format losses: EPUB math stayed literal TeX; Typst misplaced footnotes, leaked attributes, lost citations and turned metadata into a horizontal rule; Djot duplicated a footnote; EPUB figure placement after reflow was unmeasured.
9. Model accuracy and determinism limitations were unmeasured: PaddleOCR-VL had not run on project pages; vision drift was 2.6%; Unlimited-SVG had no benchmark, could return incomplete SVG and downscaled plates to 2048; upscaling benefit was unmeasured.
10. Archive `map.yaml` topics were not carried: only `--chunk` attached topics; archive routes set `MapEntry::from_structure` to `None`.
11. The model probe found retrieval and citation failures: the planted needle was not returned; 37 chunks were retrieved with `grounded_in_evidence: true` but none cited; Granite invented a document from 2021.
12. Two non-icon reader verdicts were owed: `Paranoid → Evidence-first` and the bleed-band verdict.
13. A download-size measurement was corrected: 555 MB was later corrected to 530 MB because the earlier figure conflated four upscalers with the whole tier.
