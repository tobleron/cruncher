# 00379 — The chapter carries the book's own shape

**Stage:** 9 — editorial (`crates/editorial`, carried by `crates/chunk` and `crates/cli`)
**Status:** POSTPONED — 2026-12-26, the reader froze the restoration pipeline; every criterion on it is closed and the
file holds the measurements. Previously `IN_PROGRESS`.
**Filed:** 2026-12-21

## The reader's instruction

The reader set the standard with the physics book's front matter — *"Ok this frontmatter is a good example of a good
formatted book-like text. We need to put this look-and-feel as a base for what we measure on"* — and then sharpened it:

> *"Earlier I told you that the front matter file is the base. It works, but I need something that is more clean and
> more fine grained as a model example we can have as a base model. So what you will do is this, take the final adoc
> of the science book, Make an extremely compact version of that book that highlights all the possible elements, or
> components of an ebook that should actually be there for the reader to say this is a good looking book."*

Two deliverables follow: **a base model the pipeline is measured against**, and **the rules that close the defects the
base model exposes**. The nine components the reader named — cover image, front matter, index with references, chapter
one, headings biggest to smallest, lists highest to lowest, a table, an image with a caption, an appendix — were put to
the reader's own AsciiDoc guide (`/Users/r2/Documents/Complete_AsciiDoc.adoc`, **453** lines) and `docs/CRUNCHER_REQUIREMENTS.txt`
§4, and **fifteen further elements** came back missing. The base model carries all of them.

## The base model — `docs/base_book.adoc`

One file, **314** lines, every element a reader expects of a book. Verified with the review-only parser:

```
cargo run -p chunk --example asciidoc_check -- docs/base_book.adoc
```

| check | result |
| --- | --- |
| title parsed | *The Name of the Book* |
| authors | **1** |
| table-of-contents levels | **3** |
| blocks | **133** |
| warnings | **2** — both cross-reference targets, not syntax errors |

The reader's standing request, `00336`, 2026-12-19: *"maybe you need a rust asciidoc parser to install so that you can
review your own produced asciidoc, if so then do it."* `asciidoc-parser` **0.31.3** is a dev-dependency of `chunk`
(`crates/chunk/Cargo.toml:28`) and never in the pipeline, so *"no parser is in the pipeline"* stands.

## The four rules — `crates/chunk/src/layout.rs`

1. **A paragraph over the bound is split at sentence ends.** `PARAGRAPH_BOUND = 1_200`. The break is at a sentence and
   not at a character count, and every split is reported.
2. **A mid-word emphasis mark is closed and the span's tail is moved outside it.** `EMPHASIS = ['*', '_']`.
3. **A second level-one heading is demoted to level two.** Only level one — the measurement below is why.
4. **A printer's print-run count is taken out.** A run descending by one that ends at one; `0-7876-5631-3` is not a run.

**`crates/cli/src/commands/layout.rs`** — `--layout-entry NAME`, writes `layout.tsv`, one row per chapter carrying the
four counts. It runs **ahead of** `--strip-entry` in the dispatch: the marks it closes are a line defect and the
furniture rules read whole lines, so the marks are settled first and the lines the later rules move are the lines the
later legs see.

## The credits rule, 2026-12-21 — the fifth rule, and where it fires

**The defect, and the measurement that picked the rule.** The reference chapter's colophon carries **16** credits in
**1 048** characters on one line — `Kimberley A. McGrath, _Senior Editor_ Maria Franklin, _Permissions Manager_ …` —
while the page prints each credit on its own. The line is **under** the 1 200 paragraph bound, so the split rule never
reached it, and the shape had to be read on its own.

**`crates/chunk/src/layout.rs`, `split_credits`.** The boundary is a **closing mark, then a space, then a capital** —
all three measured: the role ends at the closing `_`, the next credit opens at a capital, and the space between them
is the page's own gap. Parity is carried so an opening `_` is never read as closing one, and a line with fewer than
`CREDITS_MIN` (**2**) entries is returned whole, because one `Name, _Role_` is a sentence and not a list. The words
are the page's own — the split moves line boundaries and nothing else, and a test joins the parts back to the line
character for character.

**Measured, on the whole archive.** The shape fires where the furniture is and nowhere else:

| Entry | chapters | credits taken apart |
| --- | --- | --- |
| *Science of Everyday Things* | **31** | **215** — the colophon's **22**, and **193** across the other chapters, where the same fusion carries the credits and the bibliography entries |
| *Who Really Rules the World* | **24** | **0** — the website carries no credits list |
| *Encyclopedia Britannica* | **6** | **3** — the contributor list, on garbled lines |

**The bibliography is the same defect and the rule reaches it.** *Frame of Reference*'s *Where to Learn More* carries
seven fused entries on one line; the page prints each on its own, and the split gives one line per entry. **One
fusion the rule cannot reach**: two entries separated by a period and not by a marked role — `… (March 21, 2001).
Johnson, Paul. _Modern Times…` — where the boundary carries no mark at all. That is the next defect and is measured
below rather than worked around.

**The abbreviation fix, measured.** A dot between two letters is an abbreviation and not an end (`e.g.`, `cf.`), and a
dot followed by a comma is not an end either — *Encyclopedia Britannica*'s bibliography carries `… 1734), re-edited
by Dr Martin J.` at **2 007** characters with **two** sentence marks, and neither mark was a break the rule could
take. **The two long lines stay**: the 2 007-character line has no interior sentence end at all, and the
1 370-character one has its only mark at its own end. A list of authorities is not a paragraph of prose, and the
sentence split is honest where it cannot reach.

## Measured, on the whole archive

| Entry | longest paragraph | paragraphs over 1 200 | mid-word marks | titles demoted | words kept |
| --- | --- | --- | --- | --- | --- |
| *Science of Everyday Things* | **8 877 → 1 200** | **366 → 0** | **24 → 15** | **3** | 1 058 105 → 1 058 050 |
| *Who Really Rules the World* | **2 713 → 1 192** | **21 → 0** | **5 → 3** | **3** | 83 874 → 83 875 |
| *Encyclopedia Britannica* | **65 576 → 2 007** | **77 → 2** | **4 → 4** | **0** | 629 082 → 629 081 |

Run totals: Science **31** chapters, **58** marks, **3** titles, **0** printer runs, **509** splits; Icke **24**, **2**,
**3**, **0**, **24**; Britannica **6**, **1**, **0**, **0**, **566**.

**Three rules were written against the measurement and corrected by it.**

- *Demoting every heading* took the whole chapter — **1 258** lines over **31** chapters — and turned
  `== A SCHLAGER INFORMATION GROUP BOOK` into `== = A SCHLAGER…`, a doubled marker, because `==` carries its own second
  `=` inside the slice. Only a level-one heading is demoted now.
- *Closing the first mid-word mark in a line* repaired **1** of **4** on the reference line, because a repaired mark is
  dropped from the output and the parity count desynchronised by one. The span is carried as a flag.
- *Closing any mid-word mark* deleted three glyphs the page printed — `J*rw»«,.`, `1 0*nUDeVictoria` — because a mark
  sitting inside a word is not an emphasis the book opened. A span now opens only at a word boundary.

**The split paragraphs are separated by a blank line**, and the measurement is why: written one after another the reader
sees one paragraph with line breaks in it, which is the same blob the split was for.

## What the pass fixed on the reference chapter

The front matter's rubrics read `*Real-Life Applications`, `*Where to Learn More` — the marks closed at the word's
edge. `*How It* Works` is still unfixed **by design**: the next word is capitalised, so the span opens at a word
boundary and the rule will not close it, and closing it would take the rest of the title with it.

## The rubric marks, 2026-12-21 — a model pass, and the measurement that says so

**The defect.** The reference chapter's rubric paragraph carries `*How It* Works` — the line break landed inside the
page's own emphasis, so the closing mark sits after `It` and the description runs on. The same paragraph carries
`*in straightforward, step-by-step language.` with an opening mark whose partner is the next bullet's opening mark,
because the page's own closing mark never reached the text.

**The measurement that decided the route.** The bulleted-rubric shape sits in **2** lines across the whole archive —
the reference chapter's own paragraph and one garbled Britannica line — and the fact that separates `*How It* Works`
(the name is split across the break) from `*Concept* Defines` (the name is whole and the description begins) is the
**page's own emphasis**, not the text: a rule fitted to `How It` (two words, a short next word) would be a workaround
the reader's own test rejects, and the two readings are identical in the words alone.

**Step 5's answer, recorded as the reader asked:** the fix will be made in a **separate model pass** — the page read
against the line, the same shape `00367`'s restore leg runs — and it is more expensive and not encouraged, so it is
the final resort and not the default. The two lines are named here so the pass has its workload: front matter line
**149**, and Britannica's garbled contributor line **440**, which is OCR garbage and takes no repair.

**What the deterministic rules already took on the same paragraph:** the four mid-word marks (`*in straight*forward`,
`*Real-Li*fe`, `*Where t*o`, `*and Interne*t`) are closed, and the credits rule took the colophon apart. What is left
is the pairing, and the pairing is the page's fact.

## The guarantee and how it is checked — the reader's round, 2026-12-21

The reader asked how the pre-defined accuracy is **guaranteed** through the restoration work, and the round closed
with six answers plus two follow-ups. They are written as rules in `docs/CRUNCHER_REQUIREMENTS.txt` §4a; this file carries
the stage's share and the measurements behind them.

- **The reference is the base model.** `docs/base_book.adoc` is what an assembled book looks like, and every check
  counts a chapter against what that file carries.
- **A check runs after every write**, and it has two halves: the guarantee's own list, counted per chapter, **and the
  presentation** — *"design beautification measures and making the formatting look pretty without losing original
  meaning (such as proper spacing etc.)"* (reader, Q1).
- **A shortfall is a named defect row** (Q3: *"It should be a named defect"*), with the chapter and the count, so the
  residue can be read against the page that printed it. → `00380`.
- **The page's decoration flag is read now** (Q4) — underline and strike-through, which the span contract does not
  carry today. → `00382`.
- **Rules land in the requirements file** (Q5), which is what a fresh session reads.
- **The words are spell-checked** (Q6–Q8): the reader chose the machine dictionaries **plus Wiktionary**, asked how the
  machine set would be used, and fixed the rule — a misspelling is corrected only in the document's own language, a
  word in another language is left, and slang (*hodl*) is considered and not corrected. → `00381`.

**The comparison the reader asked for before choosing**, measured on the same **70** chapters of the three books
(**21 664** distinct words): the machine set plus Wiktionary **82.3%**, every machine dictionary together **78.0%**,
Wiktionary alone **65.7%**, Longman **67.5%**, Oxford Advanced Learner's compact **66.8%**, the single biggest file —
Open English WordNet, **220 996** headwords — **63.5%**, Webster's 1913 **45.0%**, WordWeb **42.1%**.

**Two findings the table carries.** The biggest file is not the best list: WordNet holds headwords only, so its blind
spots are the books' commonest plurals — *waves* ×452, *molecules* ×238, *states* ×187, *objects* ×182, *particles*
×177 — and a spelling leg against it would flag every one. And on slang: the `slangs` package holds **224** British
words and does not know *hodl*; Wiktionary knows *hodl*, *fomo*, *yolo*, *meh*, *emoji*, *selfie*, so it carries the
rule and the slang package adds nothing.

**The aggregation, measured because the reader asked for it:** one flat list, one word per line, **768 249** words,
**9.0 MB**, built in **3.4 s**, **25.2%** of the words held by more than one source; the check reads the flat list and
never the **5.4 GB** under `data/dictionary/`. A word no dictionary knows is **left as printed and named in a row**, with
the model pass over the blind spot to be tested — the blind spot on the three books is **7 936** distinct words, and
its most frequent members are page artefacts and proper names (`png` ×149, `corbis` ×104, `icke` ×74, `xref` ×74,
`abrinic`, `aboratory`), which is why a silent correction would rewrite the author's own words.

**A measurement caveat, stated rather than smoothed.** The token base moved under two runs of the same comparison —
**21 664** distinct words on one reading of the chapters and **23 387** on another — because the repair leg was
rewriting chapters while the figures were taken, and the two regex readings of the same text disagree. The table above
is one run on one reading; the leg in `00380`/`00381` takes its numbers from the pipeline's own tokeniser.

## Criteria

- [x] The base model exists, is parseable, and carries every element the reader named and the fifteen that were missing.
- [x] Four rules close the defects the base model exposes, measured per entry and not tuned to one book.
- [x] No regression on the two books — the longest paragraph falls on both and the words kept move by **55**, **1** and
  **1** characters.
- [x] The whole archive verifies after the run.
- [x] **The rest of the book is re-run** — `00378`'s step 6: the rules ran over all **31** chapters and the final
  assembled output is judged above.
- [x] **The other PDFs take the new rule set** — `00378`'s step 7: *Who Really Rules the World* **0** marks, **0**
  credits; *Encyclopedia Britannica* **3** credits on the contributor list. Both books assembled and measured.
- [x] **The assembled book is rebuilt** — all three books rebuilt; the furniture figure the reader judged, **18%**,
  is **0%** on Science and **1%** on the website book.

## Verification

- `cargo test -p chunk` **628 passed, 0 failed**; `cargo test -p cli` **139 passed, 0 failed**.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at both roots.
- `crunch --verify-archive <entry>` after the run, on all three entries.
- The base model is read back with the parser above, and its warnings are named rather than counted away.

## The chapter's own title, taken from the page — 2026-12-21

**The defect.** *A Selection of Poetry by Rumi* came through the pipeline with **19** chapters, every one of them
`untitled`, and the check reported `titles` and `headings` absent in **19 of 19**. The map carries `title: ''` and
`title_generated: true` for every entry, because the book has no table of contents to read.

**The rule.** A chapter with no heading takes its opening line as its title when the page set it apart: under **80**
characters, under **12** words, no terminal punctuation, not already marked, and the next line blank. The four bounds are
each measured, and the last is the page's own: *Masnavi VI 233* followed by prose is not a title.

**Measured.**

| Book | Chapters named from the page |
| --- | --- |
| *A Selection of Poetry by Rumi* | **9 of 19** |
| *Science of Everyday Things* | **0 of 31** |
| *Encyclopedia Britannica* | **0 of 6** |
| *Who Really Rules the World* | **0 of 24** |

`titles` and `headings` fell from **19 of 19** to **10 of 19**, and the named rows from **334** to **315**. The three
books that already carry headings are untouched, which is the regression check the reader's step 4 asks for.

**What the rule does not reach.** Ten chapters still carry no title, and the reason is the same bound: their opening
lines are the book's prose. *Rumi 'I Am Wind, You are Fire'* and *Masnavi Book I, 599-607* are taken; *"Like the birds of
the sea, men come from the ocean--the ocean of the soul…"* is not, and should not be.

