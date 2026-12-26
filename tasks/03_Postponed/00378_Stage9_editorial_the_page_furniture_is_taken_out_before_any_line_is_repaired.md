# 00378 — The page furniture is taken out before any line is repaired

**Stage:** 9 — editorial (`crates/editorial`, carried by `crates/chunk` and `crates/cli`)
**Status:** POSTPONED — 2026-12-26, the reader froze the restoration pipeline; both open criteria turn on a **page-side**
reading and not on a line-side mark rule. Previously `IN_PROGRESS`.
**Filed:** 2026-12-21

## The reader's finding

The reader opened the chapters of *Who Really Rules the World* and called two of them garbage:

> *"6 and 9 are garbage. All of this time you were working and reporting everything is fine, you did not look at the
> output? The final output is what matters, if it's bad then the assembled book will be bad."*

They were right, and the reports up to that point had been counts and not readings. The two chapters are website
pages: chapter 6 carries `|AN |INTRODUCTION |TO THE DAVID |ICKE WEBSITE`, three copies of *NEW! ORDER FROM BRIDGE OF
LOVE USA* and a column of German, Turkish and French navigation links; chapter 9 is a navigation panel — *Navigation
Option* printed **twice**, then *Main Features Page*, *Bridge of Love*, *Reptilian Archives*, *Award Winning Site!*.

**The measurement that was missing**, over the same test on every entry in the archive:

| Entry | content lines | page furniture |
| --- | --- | --- |
| *Who Really Rules the World* | **382** | **51%** |
| *Science of Everyday Things* | **1 897** | **1%** |
| *Encyclopedia Britannica*, first 100 pages | **538** | **1%** |

The two books are clean and the third is a printout of a website. Nothing in the pipeline removed any of it, and the
assembled `book.adoc` carries **18%** of the same furniture.

**What the repair leg had been doing.** `00367`'s `--restore-entry` had just repaired **33** lines of that book, and
it had repaired the words **inside** the menus — which is why the counts rose and the output did not.

## The reader's answer

Asked how the pages that carry no prose should be handled, the reader chose **strip the furniture, keep every page** —
so the leg removes lines and no page, and a page left with no prose keeps its heading, its anchor and its pictures.

## What was built

**`crates/chunk/src/furniture.rs`** — one concern: the shapes and the lines that come out. Four rules, each measured
against a book that carries none of them:

1. **A column fragment** — a line opening with the pipe Pdfium's reader puts on each fragment of a divided column.
   Measured **43** times over the website and **2** times over the physics book, where it is a heading the page
   divided (`|KINEMATICS AND PARTICLE`). Both are furniture: a reader meets half a word.
2. **A browser stamp** — a date and a clock on one line. The pattern starts at a **one- or two-digit day**, because
   the entry prints `32 6/16/2002 1:12:17 PM` and `6/16/2002 12:58:05 PM` and the two are the same stamp; a pattern
   demanding two numbers before the first slash read only the first, **21** against **24**.
3. **Letter-spaced capitals** — `H E A D L I N E S`, a page's display setting and not the book's text.
4. **A repeated label** — a line the entry prints more than once, at least **8** characters, and **not a sentence**.

**Why repetition alone is not the rule.** *Science of Everyday Things* repeats **97** lines across its chapters,
**288** instances, the longest **419** characters, and every one is a glossary definition the book prints once per
chapter that uses the term — *The product of mass multiplied by acceleration.* So the test is repetition **plus** the
line not being a sentence, which separates *ORDER FROM BRIDGE OF LOVE USA* from a definition. The eight-character
floor is there because Britannica repeats the single letter `A` **16** times over its first hundred pages, a footnote
mark and not a label.

**A rule was proposed, measured and dropped: font garbage.** The glyph soup `H Monaco Helvetica M Confidential H
€€€€ H h h F Eæ !l F MPSR BBST íÿÿ €ÿÿ L EÜ´` sits at **10%** non-ASCII characters, against the Greek title *Το
ταξ•δι του David Icke* at **26%** and the Turkish *David Icke'ýn Yolculuðu* at **8%** — so no share of unusual glyphs
separates the soup from the book's own languages, and the only line it would catch is **one in 382**. It is recorded
here rather than left as a missing rule.

**`crates/cli/src/commands/strip.rs`** — `--strip-entry NAME`, one concern: resolve the entry, collect the
chapters, write what comes back, report the count. The repeated lines are counted over the **whole entry** and not
one chapter, because site-wide furniture prints once per page and so once per chapter. It writes `furniture.tsv`, one
row per removed line naming the line number, the shape and the line itself. **It runs ahead of `--restore-entry`** in
the dispatch, on the order the reader's answer fixes.

## Measured, on the whole archive

| Entry | chapters | lines removed | lines kept |
| --- | --- | --- | --- |
| *Who Really Rules the World* | **24** | **91** | **788** |
| *Science of Everyday Things* | **31** | **14** | **7 514** |
| *Encyclopedia Britannica* | **6** | **0** | **1 243** |

The two books lose **14** lines and **0** lines against the website's **91**, so the leg fires where the furniture is
and not everywhere. Per shape over the website: **43** column fragments, **24** browser stamps, **23** repeated
labels, **1** spaced-capital line.

Checks: **617 passed, 0 failed** in `chunk`; **138 passed, 0 failed** in `cli`; clippy clean at the workspace root;
`--verify-archive` verifies **all three** entries after the run.

## What the strip did not fix, stated rather than hidden

**Chapters 6 and 9 are still not book text.** The leg took the column fragments, the stamps and the repeated labels,
and what is left in those two chapters is the **menu itself**: *Escape Enter Images from "Alice's Underground
Adventures"*, *Smaller Top Frame*, *Independent Page Site Map*, *Award Winning Site!*, and *NETZWERKGDIE WAHRHEIT
IST* — two words fused where the page broke them.

**A display rule was measured and it collides with the books.** An all-capital line of three or more words removes
**14%** of the website's remaining content lines, but **11%** of Britannica's — and the Britannica samples are a
contents page whose display titles are **split across lines** and rejoin: *INITIALS USED IN VOLUME VII. TO IDENTIFY
INDIVIDUAL CONTRIBUTORS,1 WITH THE HEADINGS OF THE ARTICLES IN THIS VOLUME SO SIGNED*. So the obvious rule takes the
book's own contents page with it, and the next step is a test that tells a website's menu apart from a book's split
display title.

**One residue the repeat rule cannot reach:** *NEW!* on its own line, which was three copies before the strip and one
after it, so it no longer repeats and the rule stops firing on it.

## Measured on 2026-12-24 — what the two open criteria turn on

Both open criteria were taken up and both turn out to need a **page-side** reading, not a line-side mark rule. The
four figures below are the reason, and they retire the routes the file had been weighing.

**A mark rule collides across the library.** Counted over every live entry's chapters:

| Mark | Rumi | Britannica ×3 | Website | *Science of Everyday Things* |
| --- | --- | --- | --- | --- |
| pipe-led `^|` | **430** of **841** | **12** / **0** / **16** | **412** of **1 392** | **0** of **5 743** |
| dot-led `^.` | **0** | **0** | **43** | **52** |
| capitals, 3+ words | **0** | **5** / **6** / **0** | **13** | **81** |

The pipe is the poetry book's own line mark — **half** of Rumi's lines carry it — so `|`-is-furniture takes the
verse with it. The dot is the reader's own book's largest count, so a dot rule lands on the reference book's
captions. **No single mark separates the website's menu from the other books' body.**

**The repeated-line signal is weak on this book**, which is what the strip's repeat rule reads: over **107** pages
and **2 971** lines, **1** line appears on **40** pages (*Welcome to the David Icke Site*, first at page 18) and
**2** on **15** (*Hidden Mysteries Books*, *Hidden Mysteries Author Menu*). A printed website carries its own menu
per page, so repetition does not name it.

**The fused pair is not reachable by the vocabulary.** `crates/extract --example lines --show 14` prints the page
holding the two runs apart — `NETZWERK` at y **214.4** and `GDIE WAHRHEIT IST` at y **247.2**, both at left edge
**135.7**, the step **32.8** against the **18.8** every neighbouring line takes. The edition's fusion is one `\x02`
break byte kept dropped by the third test of `engine/text.rs::resolve_breaks`, and neither half can be resolved:
the tail is **`GDIE`**, which is not a word, and **`NETZWERK`** is printed **0** times in the book's own text and
**0** times in the word list of **184 860** current words. So the case test — added by `00383` to keep
`Russ|lands` and `re|Corvus` whole — is not what blocks it; the book offers no form for it. The closure needs the
page's own lines, which is `00382`'s leg (*does the page hold the lines apart*), and not a mark in `crates/chunk`.

**The library's last suspicion is a caption, not a mark.** The page prints
`NEW! ORDER FROM BRIDGE OF LOVE USA` **once** (page 15, line 8) and the edition carries it **four** times — three
whole, above the three figures of the page, and one bare `.NEW!` below them, whose tail `ORDER FROM BRIDGE OF LOVE
USA` opens the next chapter. The three are `figures::citations`' recorded reading, not a defect: *"a page carrying
two figures gets the same caption on both, and that is the honest reading rather than a defect to hide"*
(`00286` step 1, **27** pages carrying two or more figures). Repeated caption lines occur in **3 of 24** chapters,
**all** on the website book — **20**, **4** and **2** repeats — and **0** on every other book, so a
*one page line, one caption* rule would be collision-free if the residue is to be closed at the caption rather
than at the mark.

## Criteria

- [x] A leg exists that removes the page furniture of a printout, measured per entry and not tuned to one book.
- [x] The reader's answer is followed — every page keeps its place, and no page is dropped.
- [x] No regression on the two books: **14** lines and **0** lines removed against the website's **91**.
- [x] The whole archive verifies after the run.
- [ ] **A menu is recognised** — the residue in chapters 6 and 9, which a display rule alone takes the books' own
      contents page with it. **Blocked on a page-side reading**: the marks collide (**430** of Rumi's **841** lines
      are pipe-led) and the repetition signal finds **1** line on **40** pages — see *Measured on 2026-12-24*.
- [ ] **The fused pair is closed** — *NETZWERKGDIE WAHRHEIT IST*, where the page broke two words apart. **Blocked on
      the page's own lines**, not on a mark: the page holds the two runs apart at y **214.4** and **247.2**, and the
      book prints neither half on its own — `NETZWERK` **0**, `GDIE` not a word. `00382` owns the leg.
- [x] **The assembled book is re-measured** — all three books rebuilt after the strip and the layout passes:
      *Science of Everyday Things* **0%**, *Who Really Rules the World* **1%** (four shared bibliography entries),
      *Encyclopedia Britannica* **0%**, against the **18%** the reader judged. Measured in `00379`.