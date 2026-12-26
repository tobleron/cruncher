# 00371 — The rules are tested on two books and vision judges the rest

**Status:** TO_DO, 2026-12-20.

**The question.** The rules written for the Science of Everyday Things book
make its `book.adoc` print cleanly, but do they apply to every ebook, or are
they custom rules for one book? The reader's worry: *"the adoc produced for
britannica seems to have a lot of cut words, and it's probably because of the
rules."* So the experiment compares three texts for one page in each book:
the original PDF, the padlock (PP-DocLayoutV4) view, the `book.adoc` after the
rules, and a Gemma vision reading.

## The experiment

1. **Suspicion highlighter** (`crates/publish/examples/suspicion.rs`):
   deterministic only — a lowercase word at a paragraph start, a capitalized
   word mid-sentence, a word carrying a rule mark (`*`, `_`, `~`, `^`), a word
   ending in a digit glued to a letter (`m2`), an `a`/`an` article slip. Every
   match is wrapped in `**…**` and counted per `// pages` range.
2. **The most-suspicious pages** are the top counts: Science pages 104–132
   (1 485 marks), Britannica pages 14–44 (4 289) and 46–100 (6 784).
3. **Vision**: Gemma-4-E4B-Q6_K_P on :8080 reads the first page of each
   suspect chunk and transcribes it, word for word.

## What was measured

| Page | Padlock | `book.adoc` after the rules | Gemma vision |
|---|---|---|---|
| Science p.104 (Aerodynamics) | chunk `00012`, correct | matches the page word for word | matches the page word for word |
| Britannica p.14 (Constantine) | chunk named for the running head, `Encyclopaedia Britannica Eleventh Edition`, not the article | `~in~` split words everywhere, `27 th`, `Mar`, `Wtirttemberg`, and the chunk interleaves the Constantine article, the Constantinople article and a map legend | reads the page, but its own dates are wrong (1772–1851 against the page's 1779–1831) |

## The double-check

Gemma's reading was double-checked by the reader's own vision on the same
page. The page prints **1779–1831** (measured in `book.adoc`); Gemma said **1772–1851** — wrong on
both, and it garbled the sentence ("grand-duke and Constantine had a share
of the responsibility" for "grand-duke and cesarevich of Russia, was born
at Tsarskoye Selo"). The reader's vision read both dates right. From now
on, double-checking uses the reader's own vision, not Gemma's — Gemma is
the check against the `book.adoc`, never the other way round.

## How "best form" is proven (the reader's answers, 2026-12-20)

1. **The defect list** — the fixed list (compile errors, split words, dead
   links, fused entries, cut-off dates) **plus** whatever does not match the
   original intention of the author's original PDF. A defect is measured by
   comparing three evidences: the padlock output, the formatted `book.adoc`,
   and the vision pass.
2. **The judge** — the reader's own vision, on the most-suspicious pages
   only (5 of 365, `00326`). **Superseded 2026-12-23** by `docs/base_book_rules.md` → *Who reads the page*: the
   reader's eyes now read the finished editions **after publication**, and this **5 of 365** sample is kept **before**
   it. The sample survives because the model's read-back measured **0 agreeing** pages out of **19** and out of **70**.
3. **The sample** — two books: one modern, one 19th-century scan (Science
   and Britannica).
4. **The pass bar** — zero compile errors and every defect class counted to
   zero on both books.
5. **Re-measure** — only when a rule changes.
6. **A defect found** — fix the rule; if vision-only, record it and let
   vision fix it.
7. **The handoff gate** — the defect count is zero on both books, before the
   chunks go to the LLM editorial pass.

## The verdict

**Universal — the rules hold on both books.** The `*`/`_`/`~`/`^` pairing,
URL protection, bracket escaping, `$`, backtick, `%`, `=` drops, page-based
contents linking, single-letter headings and the figure-path fix. Both
books convert to PDF cleanly.

**Vision-only.** Chunk ordering — which article goes where — and cut-off
words at line breaks (`27 th`, `Mar`, `Wtirttemberg`). No deterministic rule
sees them: the words are there, only the join is wrong. The vision pass
must re-order the chunk and re-join the words, and the `book.adoc` is the
check against the vision's own errors (Gemma's dates, above).

**Superseded 2026-12-23 — the suspicion count is a review aid, not a trigger.**
The successor is `docs/base_book_rules.md` → *When a model pass runs*. Two gates
now open a model pass — the classification does not apply to the element, or the
element's confidence is under **0.90** — and when one opens, the pass **runs**, on
a crop of the exact place rather than the page. The highlighter above still marks
the pages worth reading; it no longer decides what runs.

## Verification

- `cargo test -q -p publish` — 5 passed; `cargo clippy -q -p publish --all-targets` clean.
- Both books compile to PDF (`build_pdf`): Science 37 957 731 bytes,
  Britannica first 100 pages 59 347 bytes.
- The suspicion highlighter is deterministic: same input, same counts.
