# 00383 — The words the page printed apart stay apart

**Priority:** 00383
**Status:** PENDING — the defect is measured; the leg is not started
**Stage:** 4 — chunk (`crates/chunk`)
**Created:** 2026-12-21
**Owner:** Agent

## Goal

A word the page prints as two words arrives in the edition as one, and the edition writes it back that way. The reader
gets *churchof* where the page prints *the church of St Irene*.

## Context

**The reader, 2026-12-21, asking about the spelling rule's glued-word verdict:** *"glued words are probably a parsing
problem right? Why would the book include glued words? The rule for that should not apply UNLESS it was intentionally
glued by the author. Are you sure of that?"*

**The reader is right, and the books show it.** Measured on *Encyclopedia Britannica*, Volume 7, where the spell check
reported them:

| What the edition carries | What the page prints | Times |
| --- | --- | --- |
| `churchof St Irene` | the **church of** St Irene | 1 |
| `the attorneygeneral by information` | the **attorney general** | 1 |
| `bishopof Bristol` | **bishop of** Bristol | 1 |
| `Conway,returning, with five other towns` | Conway, **returning,** | 1 |
| `Memoirs'of field-Marshal` | Memoirs **'** of | 1 |

Every one is a fusion the reading made. None is a word the author set as one.

**And two of them are not words at all.** `awr` (4 occurrences) and `rbr` (2) sit in the scan's own noise — the same
pass that printed `J rT0_5A_`, `wanlomelry` and `MarQUiS` — and the spelling rule offered `a r` and `r r` as their
corrections, which is nonsense. So the verdict was reading scan noise as English.

## The measurement that sizes it

The spelling check reports the fused words under two verdicts, **glued words** and **two words run together**, and the
counts over the four books are:

| Book | glued | run together | correctable |
| --- | --- | --- | --- |
| *Science of Everyday Things* | 0 | 0 | 0 |
| *Encyclopedia Britannica* | 8 | 53 | 30 |
| *Who Really Rules the World* | 0 | 0 | 0 |
| *A Selection of Poetry by Rumi* | 0 | 0 | 0 |

**91 rows on one book**, and the other three carry none — because their corrections had already been applied when the
check re-ran, so the figure is a floor and not the library's total. Measured before the corrections landed: **395**
words held apart across the four books.

**The cut already has a leg for this** (`crates/chunk/src/roots.rs`, `split_line`), which runs at cut time and splits
"two words the book prints" at the seam a token shows — the atlas hands back `AnatomyExecutive` and the physics book
`onethird`. So the leg exists and these words survive it. The question this task opens is **why**, and the answer is
not yet known.

## Steps

1. Read the page for one of the measured words and establish which leg fused it — the text reader, the span join, or
   `roots` — before any rule is written. The reader's rule is that a claim is measured on a book and not asserted.
2. Establish why `roots::split_line` did not take them. Its bar is that both halves are current words **and** each is
   printed by the book at least three times, and `church`, `of`, `attorney`, `general` all pass that, so the bar is not
   the reason.
3. Fix the fusion at the leg that caused it, and re-measure the four books.
4. Report the figure the spelling check then carries, so the held-apart count falls or is explained.

## Step 1, measured 2026-12-22 — the leg is the reader, not the cut

**The fused words are made before the cut ever sees them.** `crates/extract/src/engine/text.rs::normalise` drops every
C0 control byte except `\n` and `\t`, and the page's own break byte `\x02` is among them, so `the attorney\x02general`
arrives as `the attorneymonal`. `roots::split_line` runs downstream of that and has nothing left to split.

**The page, read directly** (`crates/extract/examples/lines.rs --show 41`, *Encyclopedia Britannica* first hundred):

```
    12  197  attacked, or by proceedings a,t the instance of the attorney^B
    12  202  general by information or indictment for a libel on the adminis^B
```

The byte stands at the end of one line and the next line opens with its other half, and the same page carries
`prover|sion`, `proceed|ings`, `adminis|tration`, `corpora|tion`, `insinua|tion`, `pro|prietors`, `Dis|patch`,
`journal|ists` — so the byte is a break the page prints in place of a newline, and it falls **inside** words as often
as between them.

**And the byte is a line break, measured on every book** (`crates/extract/examples/gaps.rs --breaks`):

| Book | `\x02` count | Median step | `\n`'s step | Same baseline |
| --- | --- | --- | --- | --- |
| *Encyclopedia Britannica*, first hundred | 370 | **4.79 pt** | 4.79 | **0** |
| *Science of Everyday Things* | 4 327 | **12.69 pt** | 12.72 | **8** |
| *Encyclopedia Britannica*, Volume 7 | 3 906 | — | — | — |
| *A Selection of Poetry by Rumi* | 2 | — | — | — |

**So `text.rs`'s own conclusion — *"the byte is a line break"* — was right and its remedy was the wrong half.** It
dropped the break, which fuses every pair it stands between.

## Step 2, measured 2026-12-22 — the trade the module note recorded, re-taken

`engine/text.rs` records the decision as **5 fusions against 2 006 splits**, taken with the byte read as a filler. That
figure was reached with the book's own vocabulary, and the vocabulary cannot answer the question: read with the byte
dropped every fused form is a word the book "prints", and read with the byte kept none is. Measured both ways over the
reference book (`crates/chunk/examples/splits.rs`):

| Vocabulary | Fused — joined | Halves both printed — spaced |
| --- | --- | --- |
| Built with the byte dropped | **4 305** | **0** |
| Built as the page prints it | 3 912 | 393 |

**The word list breaks the circle**, because it sits outside the book (`00381`, `dictionary/wordlist-current.txt`,
**184 860** current words). Three tests, in order: the fused form is a word → join; both halves are current words **and**
both read lower-case → space; otherwise → join as today.

| Book | Breaks | Joined | **Spaced** | Left as today |
| --- | --- | --- | --- | --- |
| *Science of Everyday Things* | 4 327 | 4 067 | **111** | 149 |
| *Encyclopedia Britannica*, Volume 7 | 3 906 | 3 100 | **268** | 538 |
| *Encyclopedia Britannica*, first hundred | 370 | 315 | **17** | 38 |
| *A Selection of Poetry by Rumi* | 2 | 0 | **0** | 2 |
| **Total** | **8 605** | **7 482** | **396** | **727** |

**The case test is what makes it precise, and it was measured rather than assumed.** Without it the encyclopedia's
first hundred carries **28** candidates and the list takes `Russ|lands`, `re|Corvus`, `differ|Fig`, `large|Convolvulus`,
`Card|well` and `Lough|borough` as word boundaries — a heading cut in two and a caption's neighbour. With it the same
book carries **17**, and the reference book's own list reads `center|point`, `world|view`, `one|third`, `pounds|per`,
`three|dimensional`, `kilograms|per`, `cubic|centimeter`, `roller|coaster`, `law|enforcement`, `balance|point`,
`above|described` — the `onethird` family the earlier note named, and far more of it than the note counted.

**So the 2 006 are not a cost of this rule.** They are the intra-word splits — `measure|ments`, `per|ceptions`,
`roller|coaster` — and the word list keeps **4 067** of the reference book's breaks joined, which is those words whole.
The rule takes the 111 word-boundary pairs and leaves them apart.

## Steps 3 and 4, measured 2026-12-22 — the fall, and what is left in it

**The re-cut had already run.** The driver walking the three books re-cuts before it runs the chain, so all four books
stand on the word-list rule when this is measured. Step 4's figure is the spelling check's own, read off each entry's
`spelling.tsv`:

| Book | glued | run together | held |
| --- | --- | --- | --- |
| *Science of Everyday Things* | **0** | **0** | **0** |
| *Encyclopedia Britannica*, first hundred | **0** | **49** | **49** |
| *Who Really Rules the World* | **0** | **0** | **0** |
| *A Selection of Poetry by Rumi* | **0** | **0** | **0** |
| **All four** | **0** | **49** | **49** |

**The glued class is empty on every book**, against the **8** this file measured on the encyclopedia, and the
run-together class fell **53 → 49**. Held together: **61 → 49**, a fall of **12**.

**Three of the five named cases are gone.** `attorneygeneral`, `Memoirs'of` and `Conway,returning` no longer appear;
**`churchof` and `bishopof` are still carried**, and `churchof` is the word the reader's own example names. So the
fusion is fixed where the break byte stood between two current words and **not** where one half is a proper noun's
neighbour — `church of St Irene`, `bishop of Bristol`.

**The 49 are not one defect.** Grouped by what the dictionary holds:

| Group | Rows | Examples |
| --- | --- | --- |
| The nearest form is hyphenated | **26** | `abovementioned`, `selfgovernment`, `wellestablished`, `bestknown`, `constitutionalgovernment` |
| A nearest form, spelled apart | **23** | `churchof`, `bishopof`, `electionof`, `contempteach`, `relatingto` |
| No nearest form at all | **0** | — |

So **26** are compounds the book prints hyphenated and the dictionary confirms, and **23** are two words the check
offers apart — the class this task owns. The 26 belong to a hyphen rule and not to the break byte, and are recorded
here rather than merged, because the two have different fixes.

## Verification

- The four books re-cut with the measured words written as the page prints them.
- `--agreement-entry` over the books with no lost word — the same measure the other legs are held to.
- The spelling check's glued and run-together counts fall, and the fall is reported rather than assumed.

## Notes

**This is a defect of the edition's own making, and it is the reader's guarantee.** Item 1 of the guarantee is that the
author's meaning is preserved and the words are preserved: *"definitely textual word preservation and accuracy"*. A word
the page prints as two and the edition writes as one is not that word.

**It is filed apart from `00381`** because the two are different legs and different fixes. `00381` owns the spelling of
a word the book prints; this owns a word the book does not print. The reader's answer of 2026-12-21 — that a fused word
is held unless the author glued it on purpose — is what makes the separation: the author did not glue these.

**The consequence for the spelling rule, taken 2026-12-21.** The reader chose a **mark plus a footnote carrying the
book's own count** for a misspelling, and the glued and run-together verdicts are **held** — neither marked nor noted —
because they are not the author's words. So `00381`'s correction half is replaced by the mark, and the 395 held words
stay exactly as printed until this task gives them back.