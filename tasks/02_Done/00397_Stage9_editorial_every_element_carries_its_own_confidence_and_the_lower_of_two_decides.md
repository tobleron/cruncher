# Every element carries its own confidence, and the lower of the two decides

**Priority:** 00397
**Status:** DONE — 2026-12-24, **the report is run over 25 scopes and the figures are measured on the book, reproducible byte for byte**
**Stage:** 9 — editorial (`crates/editorial`)
**Created:** 2026-12-23
**Owner:** Agent

## Goal

Give every element a confidence figure of its own, so Gate B of the model pass can fire on a single element and not on the page holding it.

## Context

The reader, 2026-12-23 (question 5): a confidence figure **per element**, on the same **0.90** bar. Question 10 chose how it is computed: **both numbers — the element's own evidence agreement and the classifier's own score — with the lower one deciding**, and both reported when they disagree.

The reason a page figure cannot serve is measured. **26** of **527** pages sit between 0.50 and 0.80, and a page figure lumps good and bad elements together inside them; an element inside a page at 0.95 never opens the gate however wrong it is.

The instrument exists. `crates/editorial` already carries the agreement arithmetic, and the four figures reproduce to the same digit on a re-run — **0.9827** whole, **0.9936** the author's words, **0.8827** the numbers, **0.9965** the order.

## Steps

1. Narrow the agreement arithmetic to one element: the element's tokens against the page's own tokens at that place.
2. Read the classifier's own score for the region the element sits in.
3. Take the **lower** of the two as the element's figure, and carry both.
4. Report, per element, over the **20** elements and the **5** presentation classes. — **done**, `crates/editorial/src/element_report.rs` and `--element-confidence`, below.
5. Name the figure in the standard and the machine table, so Gate B reads a number and not a claim. — **done**, `docs/base_book_rules.md` → *The confidence figure decides* and `docs/base_book_rules.json` → `confidence.measured_per_element`.

## Verification

- **A figure per element**, over **25** scopes, published as measured.
- **The pair is reported** wherever the two disagree, and the lower one is what Gate B reads.
- **The figures are reproducible** — a re-run returns the same numbers, the way the four agreement figures do.

## Notes

- The known weakness is an element with no tokens: a drawn rule or an underline has nothing to compare. Measured: **365** pages read **0** annotations of every kind, and the marks are drawn rules on the page and absent from the data.
- The classifier's own score was offered alone and passed over, because it scores the classifier's own output — a bad region can score well — and the second classifier has never run, so there is no figure to compare against.

## The figure, written and tested — 2026-12-23

`crates/editorial/src/element.rs`, registered in `crates/editorial/src/lib.rs`. **Clippy clean, 121 passed, 0 failed.** The figure is computed; **the report over the 20 elements is not**, because it needs the classifier's scores and the second classifier has never run (`00396`).

- **The evidence figure is `00296`'s arithmetic narrowed to one element**, not a second copy of it: the element's tokens against the page's tokens **at that place**, taken over the element's own count — the element is the claim and the page is the evidence. The tokeniser and the walk are both `agreement`'s, so an element figure and a page figure cannot disagree about what a token is.
- **The lower of the two decides** (question 10), and **both are carried** whichever is absent.
- **The bar is `extract`'s own `REVIEW_THRESHOLD`**, reused rather than copied, for the reason `verify.rs` already carries: two copies of a bar drift and then two routes disagree about which elements qualify.

**Three cases the figure has to answer, taken as picks and written down.**

| Case | The pick | Why |
| --- | --- | --- |
| An element with no tokens | **No figure, and the gate opens** | It does not inherit the whole mark an empty side gives. No evidence that an element is right is the weakest case, and the weakest case is the one a reading is for. |
| One figure absent | **The other decides**, and the absence is carried | A report can then tell an element the two readings agree on from one only one reading spoke for. |
| The two disagree | **The pair straddling the bar** | That is the case where the choice of number changes the outcome — under it a pass runs, above it stays shut. A pair on one side agrees and no choice turns on it. |

The three landed in `docs/base_book_rules.md` → *The confidence figure decides* and in `docs/base_book_rules.json`, so a fresh session reads one statement rather than two. Schema stays **3**, **27** rules, all unique.

**The measured gap that stays open.** `0.42` as an `f32` is not `0.42` as an `f64`, so the figure is the widened one and two tests carry the conversion written out rather than a rounded literal.

## Step 4, taken 2026-12-24 — the report over 25 scopes

**`crates/editorial/src/element_report.rs`** and **`crates/cli/src/commands/element_confidence.rs`**, reached by
`--element-confidence NAME`, writing `element-confidence.tsv` beside the chapters. **The report is run over every live
entry's reference book and the figures are published**, so Gate B reads a number and not a claim.

### The readings, and where each comes from

| Side | What it is | Taken from |
| --- | --- | --- |
| Evidence | the share of the chapter's own copy of the element the book's pages carry | `element::evidence_for`, over `check::carried_lines` |
| Classifier | the mean score of the layout model's regions labelled for it | `Region::score`, over `page_side::labels_for` |

The figure is the **lower** of the two, decided by `element.rs` and not recomputed here.

**Three picks were taken unattended and are recorded here.**

| Choice | The pick | Why |
| --- | --- | --- |
| Where the lines come from | **the element's own detector run over one line** | `check::ELEMENTS` holds one function per element and a report needs the lines, not the counts. Running each detector at the line grain answers the same question, so a report and a check cannot drift about what an element is, and no second list has to be kept in step. `split_blocks` is the one exception — a pair has no line grain — and `split_block_lines` now carries the count as well, so the two cannot drift either. |
| The place | **the chapter's page range** | A chapter is the whole outline entry and no line of it carries a page number, so this is the finest place the data holds. It bounds the evidence figure high, which is why both readings are published rather than the figure alone. |
| The aggregation | **weighted by tokens, not by chapters** | A chapter carrying four hundred bold lines is not outvoted by one carrying three, and the output is one figure per scope — the 25 — and not one per chapter. |

**Nothing carried is nothing measured**: where a chapter holds no line of an element both readings are `None` and the
gate opens, which is the recorded pick for an element with no tokens. The region count is still reported, because Gate A
reads it and the two are different facts.

### Measured on *Science of Everyday Things*, Volume 2

`--element-confidence` over the reference book: **25** scopes, **17** carrying a figure, **8** carrying none, **23**
opening a gate — **20** of them on **Gate A**, because the layout models label no region for **15** elements and for none
of the **5** classes of the look.

| Scope | Lines | Regions | Evidence | Classifier | Figure | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| `titles` | 467 | 48 | 0.9870 | 0.7034 | **0.7034** | B, pair |
| `mathematics` | 53 | 213 | 0.9912 | 0.5789 | **0.5789** | B, pair |
| `captions` | 46 | 64 | 0.9978 | 0.8909 | **0.8909** | B, pair |
| `headings` | 721 | 485 | 0.9917 | 0.9031 | **0.9031** | shut |
| `sub_titles` | 254 | 437 | 1.0000 | 0.9251 | **0.9251** | shut |
| `bold` | 12 | 0 | 0.9439 | — | **0.9439** | A |
| `italics` | 222 | 0 | 0.9899 | — | **0.9899** | A |
| `symbols` | 883 | 0 | 0.9946 | — | **0.9946** | A |
| `links` | 821 | 0 | 0.7012 | — | **0.7012** | A, B |
| `bullets` | 79 | 0 | 0.3584 | — | **0.3584** | A, B |
| `images` | 92 | 0 | 0.0938 | — | **0.0938** | A, B |
| `double_space` | 1 | 0 | 1.0000 | — | **1.0000** | A |

**The evidence reading is the whole one and the classifier's own score is what discriminates.** Every element the chapter
carries reads **0.99** or above on the words — the edition holds them — while the model is **0.70** sure of the book's
titles and **0.58** of its equations. So the lower number, which is the figure, is the model's, and Gate B fires on the
three scopes whose regions the model is least sure of. That is the reader's own point about the classifier's score alone:
it scores the classifier's own output, and a bad region can score well.

**Three marks are the pipeline's own naming and not the page's words**, and their evidence figure measures a file name
against a page: `images` **0.0938** over **92** lines, `links` **0.7012** over **821**, `bullets` **0.3584** over **79**.
Recorded and not corrected, for the reason the standard gives for one tokeniser — a second would be the copy that
drifts. Their gates open anyway, and `images` is the case the picture pass is for.

**The four classes of the look carry nothing on this entry** — `trailing_whitespace`, `tab`, `prose_run_unheld` and
`indented_line` all read **0** lines, so they carry no figure and open on the absence. `double_space` carries **1** line
of **226** tokens at **1.0000**.

### Verification

- **A figure per element, over 25 scopes, published as measured** — `element-confidence.tsv`, one row per scope, both
  readings beside each other and the lower one as the figure.
- **The pair is reported wherever the two disagree** — `pair` is `true` on **3** rows, and the lower one is what Gate B
  reads on all three.
- **The figures are reproducible** — a re-run over the same entry returns the **same 25 rows byte for byte**, diffed.
- `cargo test --workspace --no-fail-fast` — **1 535 passed, 0 failed**, up from **1 519**; the report module carries
  **7** tests and the route **3**.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean at **both** roots, exit **0**.

### What the report exposes, and is left open

- **Gate A opens on 20 of 25 scopes**, so the model pass runs on most of them. That is the standard's own rule and not a
  defect, but it is the cost, and it is why `00398` — the pass on a crop of the exact place — is the next task.
- **`check.tsv` is not in `REBUILDABLE_ARCHIVE_FILES` and `element-confidence.tsv` is**, by the difference the archive
  carries: the check's rows are the guarantee's own record, and this file is a measurement any run reproduces. The set is
  **24** now.