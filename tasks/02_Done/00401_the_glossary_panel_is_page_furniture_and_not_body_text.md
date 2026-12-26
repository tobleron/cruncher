# 00401 — The Glossary Panel Is Page Furniture, and Not Body Text

**Priority:** 00401
**Status:** DONE — 2026-12-24, filed from `00400`'s step 3 trace as `TO_DO`, taken up and closed the same day.
**Stage:** 9 — editorial (`crates/chunk`, carried by `crates/cli`) — **corrected from `2 — chunking`**, which resolves to
nothing: the table's stage 2 is *extract*, carried by `crates/extract`. The work is the furniture leg of `00378`, and
that file, `00379` and `00400` all file it at stage **9** naming `crates/chunk` as a carrier, so this file matches them.
**Created:** 2026-12-24
**Owner:** Agent

## Goal

**A glossary panel printed in a page's side column is taken out of the body text**, so a prose sentence is not cut by a
panel that happens to sit next to it on the page.

## Where it comes from — `00400`'s trace, measured on the reader's book

`00400` ran the loop the reader set on 2026-12-24: scan the finished book, confirm a suspicion on the page, trace the
source, change one rule, re-measure. Two shapes were confirmed and one rule landed. **This task owns the other one.**

The confirmed shape is `glossary-inside-prose`, **5** flags, and the page answered **yes**. The trace read the source at
physical page **37** of *Science of Everyday Things, Volume 2*, chapter *Conservation Laws*.

**The source, read off the text layer** (`cargo run -p extract --example text_dump`, the reader's own default rule —
the edition against the Pdfium output and not against the markdown):

```
page 37, line 92   only is “pushing” irrelevant to the operation of
page 37, line 93   SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 31      ← the page ends here
page 38, line 2    Conservation
page 38, line 5    CONSERVATION LAWS: A set of
page 38, line 6    principles describing physical properties
```

**So the cut is a page break and the glossary is the next page's own panel.** The paragraph ends mid-clause because the
page ends, and `CONSERVATION LAWS` with its definition is the page's apparatus, which the text layer reads in sequence.

**The panel's own label is already gone and its body is not.** `KEY TERMS` appears **3** times on the pages, **0** times
in the chapters and **0** times in `book.adoc` — a furniture rule took the marker out and left the definition fused into
the prose. That is why `--strip-entry` did not close it.

## The rule, and the one place it landed

**`crates/chunk/src/seam.rs`** — `continues()` refuses five kinds of block from a join: a heading, an emphasis, figure
furniture, a list item below, and a list item above. **A definition was not among them**, so the panel's first entry was
taken for the sentence's tail. Measured: page 37's last prose block and page 38's first block came back as **one line of
1 486 characters** carrying both, in the chapter and in the assembled book alike.

**The sixth refusal is the new rule**, and it is `00387`'s own reasoning lifted from a list to an entry: *"The page
answers whether a paragraph starts and it has nothing to say about a list — the entry is not the sentence above it, and
the entry above it is not the sentence below."*

**`crates/chunk/src/syntax.rs`** — `is_a_definition()` reads the **written** mark, `Term:: The definition of the term`.
It is not the same test as `headings::is_a_definition`, which reads the **page**: the page prints `CONSERVATION LAWS:`
and the edition carries `CONSERVATION LAWS::`, and the page's own pattern — a terminator followed by a boundary —
matches neither, because `::` is a colon followed by a colon. The two are kept apart for that reason and named in both.

**The term carries no lowercase word**, which is the fact `editorial::suspicion`'s shape reads from the other side: prose
running on before the mark is the defect, and an entry at the head of its own line is the standard's form. So a **fused**
line is not an entry here — it is the defect.

## Criteria

- [x] **The panel's body is taken out**, measured on the reader's book: the **5** `glossary-inside-prose` flags fall to
  **0** on the re-run of `--suspicion-entry`. The whole library came back to **1**, and that one is *Who Really Rules the
  World*'s `stray-mark`, which `00400` already carried.
- [x] **The rule is not keyed to one book's wording.** `KEY TERMS` appears nowhere in it: the test is a capitalised term
  closed by `::`, and the label is one instance of a shape the books share. Measured on the two control books by
  re-cutting each with the rule on and off — **byte-identical** both ways.
- [x] **It does not take Rumi's verse with it.** *A Selection of Poetry by Rumi* re-cut, stripped and assembled with the
  rule **on** and **off** gives **30 101** bytes both ways and **0** differing lines. *Encyclopedia Britannica*, first
  hundred pages, gives **759 163** bytes both ways and **0** differing lines. The strip leg is untouched: **11** lines
  out of Rumi and **0** out of Britannica, against the **0** `00378` measured.
- [x] **The words are identical to the source.** `--agreement-entry` over the reader's book, same instrument before and
  after from git: present **202 725 → 202 922**, **up 197**; the gap **3 628 → 3 542**, **narrowed 86**. The source's own
  count is **206 464**, which is the figure `00336` recorded. Rumi is byte-identical, so no word moved there at all.
- [x] **`--verify-archive` still passes** and the figures `00368` and `00372` carry still hold: **35** footnotes, **8**
  `[stem]` blocks, **31** chapters, **92** picture citations, **96** pictures published. All **six** live entries verify,
  exit **0**.
- [x] **The rule is named in the file**, and no part of it is taken from the model's reading — the read-back agreed on
  **0 of 19** pages and **0 of 70** on two sets, so the rule comes from the page's own text and the standard's mark.

## Completion — 2026-12-24

**The retouched place reads the way the page reads.** The paragraph now ends *"…Not only is “pushing” irrelevant to the
operation of"* on a line of **1 062** characters, and `CONSERVATION LAWS:: A set of principles…` stands below it on its
own line, with the next entry after a blank. **The cut is the printer's and not the pipeline's**, which is what the
Notes below asked for: the sentence is whole up to the page break and the panel is where the page put it.

**The reader's `7.8` bold question is the standard's own mark, and it is not closed by this rule.** An AsciiDoc
description-list **term renders bold**, and `docs/base_book.adoc` → *A Description List* prescribes `Term:: The
definition of the term`. What was wrong was the sentence being cut and the entry running inside it; the entry standing on
its own line with a bolded term is the book's apparatus rendered as the standard says.

| Measure | Before | After |
| --- | --- | --- |
| `glossary-inside-prose`, whole library | **5** | **0** |
| Suspicious places, whole library | **6** | **1** |
| *Science of Everyday Things* | **5** | **0** |
| The four control books | **0** | **0** |
| `book.adoc`, the reader's book | **1 248 364** bytes | **1 245 648** bytes |
| `book.epub` / `book.pdf` | **37 505 245** / **39 824 085** | **37 504 678** / **39 818 511** |
| Words present against the source | **202 725** | **202 922** |
| The gap | **3 628** | **3 542** |

**The strip's count moved and it is stated rather than hidden.** `--strip-entry` over the reader's book took **16** lines
where `00378` recorded **14**, every one a repeated label. The strip's own rules did not change; the re-cut rewrote the
chapters and the repeated lines moved with them.

**Costs, measured.** The re-cut over **365** pages ran **101.5 s**; `--agreement-entry` **98.9 s**; `--publish-entry`
**2.19 s**; the control re-cuts **8.9 s** and **41.7 s**. No download and no model pass — the rule is arithmetic on the
characters, which is the reader's own cost rule applied to a rule change rather than to a vision pass.

**Gates.** `cargo test -p chunk` **720 passed, 0 failed**; `cargo test -p cli` **179 passed, 0 failed**;
`cargo clippy --locked --workspace --all-targets -- -D warnings` exit **0**; `cargo build --release` **10.19 s**.

## Notes

- **Two readings of the retouch were open, and the one taken is the panel.** Splitting the paragraph at `TERM:: `
  restores the sentence and makes a description-list entry whose term **renders bold** — the reader's own second `7.8`
  question. Taking the panel out of the prose keeps the sentence whole and puts the entry where the page put it, with the
  standard's own mark on it. **The recommendation recorded at filing was the panel**, and that is what landed; the
  wording above says plainly that the bold term is the standard's and not a defect this rule closed.
- **The cut at *"the operation of"* is not a defect and is not repaired.** The page ends there and the sentence
  continues on the next page, so the join is the pipeline's and the break is the printer's. `00378`'s own standard is
  that the final output is what matters, and a paragraph joined across a page break is the edition's own grain.
- **The successor relationship runs one way.** `00400` owns the loop and its five steps; this task owns the rule its
  step 4 left open. Neither restates the other.