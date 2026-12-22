# 00385 — Stage 4: the page's own columns break the prose where the geometry arrives on nothing

## The defect, named

`00384` wired the page's geometry into the cut and stopped there. Measured over the
encyclopedia's first hundred pages, the two readings part company sharply:

```
pages 100  geometry arrives 4  columns by frequency 97  by baseline 95  overlap 0
```

(`cargo run -p extract --release --example baselines -- --book <book> --pages 1-100 --summary`)

So the geometry arrives on **4** pages and the columns are read on **97** — and
`columns::column_breaks`, the reading written for the other **96**, had **no call site
outside its own tests**. The columns were read and never used, which is the same shape
`00319`'s `edge_breaks` was in before `163c72023` wired it.

**What the reader receives.** With no break on the page, the paragrapher joins the whole
two-column spread into one paragraph:

```
00003_Encyclopaedia Britannica Eleventh Edition.adoc:90   22 437 characters
```

— *Constinople*, one paragraph carrying both columns and every page between them.

## The rule

**The page's columns break the prose where the geometry arrives on nothing.** `page.edges`
runs first where it arrives; where it does not, `column_breaks` reads the page's own
columns and returns the lines that open one.

## Where it landed

| Book | rule off | wired | movement |
|---|---|---|---|
| *A Selection of Poetry by Rumi* | 5 128 | 5 128 | **0** |
| *Science of Everyday Things*, vol. 2 | 199 282 | 199 295 | **+13** |
| *Who Really Rules the World* | 19 617 | 19 617 | **0** |
| *Encyclopedia Britannica*, vol. 7, first 100 | 126 955 | 126 961 | **+6** |

**The look is the finding, and it is measured.** The encyclopedia's worst paragraph falls
**22 437 → 10 765** characters, and *Science of Everyday Things* loses **half** its long
lines — **148 → 86** over 2 000 characters, longest **8 910 → 5 105**. The encyclopedia's
count of long lines rises **116 → 126**, because the one giant paragraph became several
shorter ones rather than disappearing.

**The movement is not prose.** The word multisets differ by date ranges cut
(`(1627-1691)` → `(1627-` + `1691)`), chapter anchors, heading marks and two repositioned
glyphs. Poetry and Icke are identical word for word.

**A break landing between two halves of one printed line is the cost.** The page prints
`(1627-` and `1691)` on two lines and the paragrapher used to close the break inside the
word; a column break between them turns the pair into two blocks and the join takes a
space. That is **+11** of the physics book's **+13**.

## The gate

The paragrapher no longer joins a whole two-column spread into one paragraph, and the
worst paragraph on each of the four books is measured after the rule rather than assumed.

**Measured: `cargo test -p chunk --lib` 665 passed, 0 failed**; `cargo test -p extract --lib`
303 passed, 0 failed; `cargo clippy --workspace --all-targets -- -D warnings` clean.

## The cost the rule brought, and the guard on it

The break the columns found lands between two halves of one printed line, and the
paragrapher used to close that break inside the word. Taking it turns the pair into two
blocks and the join takes a space, which is **+11** of the physics book's **+13**.

**The guard: a break does not land between two lines the book prints as one word**
(`columns::breaks_closing_a_word`, reading `prose::joins`). Measured against the same build
with the wiring on and the guard off:

| Book | wired | guarded |
|---|---|---|
| *A Selection of Poetry by Rumi* | 5 128 | 5 128 |
| *Science of Everyday Things*, vol. 2 | 199 295 | **199 288** |
| *Who Really Rules the World* | 19 617 | 19 619 |
| *Encyclopedia Britannica*, vol. 7, first 100 | 126 961 | 126 961 |

**The look is held**: the encyclopedia's long lines stay **126** with the longest **10 765**, and
*Science of Everyday Things* stays **86** with the longest **5 105**. So the guard returns
physics **+13 → +6** and costs *Who Really Rules the World* **+2**, and those two are heading
marks and chapter anchors — `[[chapter-00013-thebioniccow]]`, two `===` — with no prose moved.

**The alternative measured and rejected.** The shape test alone (`seam::split_word`) gives
physics **+12** and *Who Really Rules the World* **0** — **18** tokens across the four books
against the join predicate's **14** — so it over-fires on the book that moves and is not taken.

**The date range stays cut, and the reason is the predicate.** `prose::joins` reads **letters
only**, and `(1627-` carries none, so `(1627-1691)` and `(1738-1822)` still come back split. That
is the remaining **+4** and it is named here rather than left to a later session.

## What is left, and it is a different defect

**The remaining worst line is a table**, not a two-column paragraph — `00003:110`, **10 765**
characters, opening `400,000 300,000 250,000 … Total . £T 7,000,000 Cereals . Mohair Carpets
. Silk and cocoons`. A trade table read as prose is its own class and belongs to the
triage (`00326`) rather than to this rule.

**The date range is a second cost of this rule**, and narrowing it means deciding which
break wins where a column hand-over and a printed line break fall on the same pair of lines.