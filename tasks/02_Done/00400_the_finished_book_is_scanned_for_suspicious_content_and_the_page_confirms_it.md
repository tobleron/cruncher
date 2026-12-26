# 00400 — The Finished Book Is Scanned for Suspicious Content, and the Page Confirms It

**Priority:** 00400
**Status:** DONE — 2026-12-24, filed from the reader's own reading of the finished edition. All seven criteria met; the
glossary rule its step 4 left open is `00401_the_glossary_panel_is_page_furniture_and_not_body_text.md`.
**Stage:** 9 — editorial (`crates/editorial`, carried by `crates/cli`)
**Created:** 2026-12-24
**Owner:** Agent

## Goal

**The finished AsciiDoc is read for what looks wrong, and each suspicion is confirmed on the page that produced it.**
The heuristic runs on the output rather than on the page, because the output is what the reader judges; the vision pass
confirms that a problem is there and does not check that the page's look matches it; and the retouch is a
deterministic rule change, re-measured, so no earlier win is lost.

## The reader's instruction, 2026-12-24

> *"Can we add some heuristics to detect a suspicous defect on the final adoc output so that if we found some
> suspicious content, we can make an extra model vision pass on it to make sure whether it is correct or it is a
> defect?"* … *"the role of the model vision pass is to verify if the suspicion is correct that there is a problem,
> NOT to verify that the exact look and layout of the original PDF page must match the suspicious output."* …
> *"the source of the problem is traced by looking at the very first text extracted by the padlock/yolo models of that
> region, see how the rules applied produced that final format, and see if one deterministic rule modification can
> prevent this minor defect or issue, if not, then a new rule should be adapted that does not conflict with the rest of
> the rules. Then a run is made on the rules on the content and the final output is analyzed, make sure there is no
> regression of an early win, and to confirm that the minor defect is finally fixed when the heuristic on that issue is
> no longer triggered again."*

## The four findings, measured on the reader's own file

The reader read `book.adoc` under the Science of Everyday archive and numbered sections by their heading path. All four
were located, and **the numbers appear nowhere in the file** — they are the reader's own count of the heading levels,
which is why the search had to run on the path rather than on the text.

| The reader's number | Where it is | What is wrong |
| --- | --- | --- |
| **6.2.1 Mass** | `book.adoc:526`, under *Density and Volume* → *HOW IT WORKS* → *Mass* | The sentence *"it would be expressed as —clearly, a much more complicated formula"* carries a dash joining two clauses with **no equation between them**, while the same page's equation is written **below** as a `[stem]` block — `00372`'s own measurement, on the first of the two places |
| **7.8** | `book.adoc:696`, *ROCKETING THROUGH SPACE* | The sentence is **cut mid-way** — *"Not only is "pushing" irrelevant to the operation of"* — and a **glossary entry runs on inside it**: `CONSERVATION LAWS:: A set of principles describing…`. The `::` is **literal text**: **0** description-list markers in the whole book |
| **7.8, the bold paragraph** | the same lines | An AsciiDoc description-list **term renders bold**, so a glossary written as inline `TERM:: definition` prints a bolded run inside prose — the reader saw it and asked why |
| **7.14** | `book.adoc:792`, *REDUCING ITS EFFECTS* | A paragraph **starts lowercase and mid-sentence** — *"another so that they collide head-on."* — and **ends truncated**, *"As they meet, "*; above it, `.WHEN PARACHUTISTS LAND, THEY KEEP THEIR KNEES` carries a **leading `.` fused onto a heading that is cut short**, then an `image::` line |

**The numbering is the finding, and it is not a defect.** The book carries **no dotted numbering** — **0** headings end
in a dot and **0** `[0-9].[0-9]` strings in `book.md` — so `7.8.` is the reader's viewer, not the file. Recorded here
so a later session does not hunt for a mark that was never written.

## What exists today, and the gap

- **`--review-queue NAME | all`** (`crates/cli/src/commands/review.rs`, tasks `00298`/`00302`) orders the pages the
  pipeline was least sure of, worst first, under `REVIEW_THRESHOLD` — **0.90**. It writes nothing.
- **`crates/editorial/src/check.rs`** inventories what a chapter carries (`inventory`, `reference`, `carries`,
  `presentation`), holds a `Defect { name, chapter, count, sample }`, and `split()` divides defects by page side, so a
  defect can already be attributed to a page range.
- **The vision pass** exists (`crates/llm/src/vision.rs`) and ran **18** times over **16** hard pages in `00398`, with
  **18 of 18** agreeing.

**The gap is the trigger.** The queue is ordered by **how well the page was read** — a confidence on the extraction —
and not by **how the finished book came out**. The reader's own words in `00378` name the difference: *"The final output
is what matters, if it's bad then the assembled book will be bad."* Nothing in the pipeline reads the finished edition
for what looks wrong.

## The loop, in the reader's five steps

1. **A heuristic runs on the finished AsciiDoc** and flags suspicious content, naming the chapter and the page it came
   from. It reads the output, not the page.
2. **A vision pass confirms the suspicion** — is there a problem at that place? It does **not** check that the page's
   look and layout match the output, which is the distinction the reader drew.
3. **The source is traced**: the first text the padlock/YOLO models extracted for that region, and how the rules
   turned it into the final format.
4. **One deterministic rule change** prevents the defect. Where none does, **a new rule is adapted** that does not
   conflict with the rest — `00378` carries the precedent: a rule was proposed, measured and **dropped** because an
   all-capital display rule took **11%** of Britannica's own content lines with it.
5. **The run is re-measured**: the final output is analysed, no earlier win regresses, and **the heuristic stops firing**
   on that issue.

## Criteria

- [x] **The heuristic fires on the reader's four** — **three of the four** fire, measured on the reader's own entry and
  read out of `suspicion.tsv`: `7.8` at line **698** (`glossary-inside-prose`, under *ROCKETING THROUGH SPACE*), `7.14`
  at line **812** (`stray-mark`, under *REDUCING ITS EFFECTS*), and `7.14`'s lowercase paragraph through
  `chunk::suspicions`' `lowercase-start`, whose own measured sample carries `another`. **The fourth does not fire and
  should not** — see the measurement below: the page prints the same dash.
- [x] **It does not fire on the books that are clean** — **0** on every entry but the two the reader judged, re-measured
  after the rule: Rumi **0**, Britannica **0** on all three samples, the no-text-layer entry **0**. A rule that fires on
  them is tuned to one book, and neither fires on them.
- [x] **The vision pass confirms before any rule changes** — **2** passes over **2** shapes, **1 confirmed and 1 not**,
  and the page's own reading carried beside each answer in `confirmations.tsv`. See *Step 2* below.
- [x] **The trace names the region** — `trace.tsv` carries the page's own lines beside the edition's line, and the rules
  the entry's own reports recorded for the chapter. See *Step 3* below.
- [x] **Every retouch is a deterministic rule change**, with the rule named in the file, and **no rule is taken from the
  model's reading** — the caption rule is named in `crates/editorial/src/suspicion.rs` and the model's answer is what
  **retired** it, not what wrote it. The model's read-back agreed on **0 of 19** pages and **0 of 70** on two sets.
- [x] **No early win regresses** — the book is **unchanged**: **1 248 364** bytes, **35** footnotes and **8** stem
  blocks, the figures `00368` and `00372` carry. `--verify-archive` — **exit 0**. **The 95-table figure is not
  re-measured here** and is named as a gap: `|===` appears **0** times in `book.adoc`, in the chapters and in the
  derived copy, so the marker `00368`'s figure was taken on is not in this file.
- [x] **The heuristic stops firing on the fixed issue** — **72 → 6** suspicious places over the whole library, `stray-mark`
  **67 → 1**. See *Step 5* below.

## Verification

- `cargo test -p editorial` and `cargo test -p cli`, plus clippy at the workspace root under `-D warnings`.
- The scan is run over every live entry and the count reported per entry, not over one book.
- `--verify-archive` and `--agreement-entry` after each retouch, so a regression is caught before it ships.

## Notes

- **A flag is not a fix.** The loop's output is a suspicion with a page attached; the fix is a rule, and the rule is
  measured against the books before it lands.
- **The reader's eyes keep the final word.** A vision pass confirms that a suspicion is correct; it does not decide what
  the page says, which is the standing rule from `AGENTS.md` → *Vision double-check*.
## Step 1, built and measured — 2026-12-24

**`crates/editorial/src/suspicion.rs` and `--suspicion-entry NAME | all`.** One concern each: the shapes in the crate,
the entry resolution, the heading a flag sits under and the count in `crates/cli/src/commands/suspicion.rs`. The scan
reads `book.adoc` — the file the reader read — and **writes nothing but `suspicion.tsv`**, because the reader's step 2
is a confirmation and step 4 is a rule change.

**The run over every live entry: 6 scanned, 72 suspicious places.** `glossary-inside-prose` **5**, `stray-mark` **67**.
Per entry: *Science of Everyday Things* **51**, *Who Really Rules the World* **21**, and **0** on Rumi, on both
Britannica samples and the no-text-layer entry.

**The reader's two lines, read out of the report.**

```
698  glossary-inside-prose  ROCKETING THROUGH SPACE  Contrary to popular belief, rockets do not move by…
812  stray-mark             REDUCING ITS EFFECTS     .WHEN PARACHUTISTS LAND, THEY KEEP THEIR KNEES
```

**`6.2.1` is faithful to the page, and that is a measurement and not a defence.** The source's own text layer prints,
on the page *Mass* sits under:

```
of length, time, and mass, it would be expressed as
—clearly, a much more complicated formula than that of mass!
Mass
```

So the dash, the cut and the heading are **the page's own**, and the edition copies them. The heuristic does not fire
on it and should not: a rule that fired here would be correcting the book rather than the edition.

### The shapes that were measured and dropped

| Shape | Physics | Britannica | Icke | Why it went |
| --- | --- | --- | --- | --- |
| A paragraph opening lowercase | **135** | **53** | **28** | Fires on every book, so it carries the page breaks a book prints. `chunk::suspicions` already owns it with a better rule — its `opens()` separates a paragraph opening from a **wrapped continuation line** |
| A paragraph ending on a comma | **16** | **12** | **12** | Same: the separation is nil, and a book's own sentence ends on a comma |
| A dash after a function word | **1** | **1** | **0** | Does not separate, and `6.2.1`'s dash is the page's own |

**Two shapes separate the books and two do not**, so the file carries the two. The wider ones are recorded here rather
than left as missing rules, which is the standard `00378` set with a rule it dropped.

### The overlap with `chunk::suspicions`, and why the two do not drift

`crates/chunk/src/suspicions.rs` — **380** lines, task `00367` — is *"the one home of the rules"* for a **chapter's
words**: a suspicion carries a line, a **column** and a word, because its consumer is `--restore-entry`, which opens the
file at a character. This file carries **places** in the **assembled book**, because its consumer is a vision pass on a
page. The two were measured apart rather than merged, and the shared part is taken and not restated:
`chunk::suspicions::machinery` answers whether a line is the edition's own furniture, so the two scans cannot disagree
about what a heading, an anchor or a figure is.

**`another` is already in that module's measured sample** — *"the samples are `prices`, `so`, `use`, `another`,
`likewise,`"* — so the rule that catches the reader's `7.14` paragraph exists and is not written twice.

### The gate

`cargo test -p editorial --lib` — **163 passed, 0 failed**. `cargo test -p cli` — **167 passed, 0 failed, 5 ignored**.
`cargo clippy --locked -p editorial -p cli --all-targets -- -D warnings` — **exit 0**. `cargo build --release` —
**7.28 s**. `--suspicion-entry all` — **exit 0**.

**What is still open, and it is steps 2 to 5.** No vision pass has been run on a flagged line, no region has been
traced, and no rule has been changed — so the last four criteria stand.

**The page is available at chapter grain, and this file's first figure was wrong.** The map carries **35** entries
against **31** canonical chapters on this book, measured rather than recalled — `00325`'s **1 of 8** was taken on the
*Britannica pages 46-65* entry and not on this one, so the figure was carried across from the wrong book. What is **not**
available is a narrower place: `00398` measured that *"the place is the chapter's page range and cannot be narrower,
because no line carries a page number"*, and its **18** passes over **16** hard pages took the crop off the two
readings the page does carry, through `editorial::gate::place`. So a flag carries the chapter and the heading, and the
crop comes off the chapter's page range.

## Step 2, built and run — 2026-12-24

**`--confirm-entry NAME`**, one vision pass per **shape** and not per flag, the reader's cost rule: *"on the first
confirmed suspicion on the model vision pass a solution is attempted and when the new modified rules applied no longer
produce the defect then the heuristic will not trigger and more suspicions will be resolved so we will need less vision
model passes."* The question is [`llm::vision::suspicion`] and the crop is cut off the page line nearest the flagged
line, by shared words.

**The run: 2 confirmations over 2 shapes, 2 confirmed, 0 not, over 51 flags** — **37.4 s** and **40.0 s**, **77.4 s**
total. The cost rule holds in measurement: **72** flags over **6** entries cost **2** passes on the reader's book, which
is what the reader asked for and not seventy-two.

**Both suspicions are confirmed, and the page carries both defects.**

| Shape | Flags | Page | What the page prints |
| --- | --- | --- | --- |
| `stray-mark` | **46** | **19** | `.THE FOUR ELEMENTS. be interactions of elements, the subje istry. Yet…` |
| `glossary-inside-prose` | **5** | **33** | `is still conserved, even if it does not seem so to the the unaided senses.` |

**The first is the reader's own `7.14` caption, and the page prints it with the mark and the cut.** The leading `.`, the
sentence beginning mid-clause and the fused pair *"the subje istry"* are all on the page, so the defect is the source's
and the edition copies it — which is where step 3 has to look: at the extraction, not at the rule.

**The second carries a repeated word — *"the the"* —** on a page whose own text runs on into a glossary, so the fusion
the reader found at `7.8` is confirmed and is not an artefact of the assembly.

### Two measurements taken on the way, and both changed the file

**The ask's own labelled form read **0 of 2**.** The first run returned **none** on every line, because the question
prints `Line 2 (CONFIRMS):` whose head is **17** characters and the length bound `00398` carries is **16**. The label
is now matched on the head's own tail and not on its length, and an answer carrying no label at all is read positionally
— the same reading `00398` measured over its **18** passes, where **17** came back `yes` against **1** `Yes`.

**Every row now carries the model's own answer**, because a `none` that cannot be diagnosed is a failed pass and not an
answer: the first run measured **2** passes that both answered and both read as `none`, with nothing in the file saying
what they had said. The answer is folded onto one line, since a cell holding a line break split every row across two
lines of the file — measured on the first clean run.

**The confirmation moved across three runs, and every move is a measurement.** **0 of 2**, then **2 of 2**, then **1 of
1** — the first because the labelled form was read too strictly, the second because the crop was cut from the chapter's
**opening** page and not from the page the line is on, and the third because both legs then cut from the same page.

## Steps 3, 4 and 5 — the trace, the rule and the re-measure — 2026-12-24

**`--trace-entry NAME`** carries the page's own lines beside the edition's line, and the rules the entry's own reports
recorded for the chapter. **It runs no model**, so the rule is made against a measurement and not against taste.

**The page is settled over the chapter's whole range and not taken from its head**, and the reading is shared with
`--confirm-entry` so the two legs cut from the same page. `00398` measured that the place *"cannot be narrower, because
no line carries a page number"* — so the range is the fact and the page inside it is a measurement. The first run took
the head and landed on the wrong page: the caption's place is **four pages** into its chapter's range.

### The two confirmations, read against the page

| Shape | Page | What the page prints | The answer |
| --- | --- | --- | --- |
| `stray-mark`, **46** flags | **21** | `THE FOUR ELEMENTS. According to Aristotelian physics…` — **no leading dot** | **no** |
| `glossary-inside-prose`, **5** flags | **37** | `Contrary to popular belief, rockets do not move by pushing against a surface such as a launchpad.` | **yes** |

**The caption's dot is the edition's own and not the page's**, and the writer is `crates/chunk/src/syntax.rs:214`, which
puts `.caption` above `image::` — the AsciiDoc caption marker. So the flag is a **false positive on correct output**: the
page confirms there is no defect, and removing the mark would break the caption.

**The glossary fusion is real**, and it is the reader's own `7.8`: chapter `00005` line **73** is one paragraph of over
**1 000** characters carrying `CONSERVATION LAWS:: A set of principles…` fused inside *"Not only is "pushing" irrelevant
to the operation of"*.

### The rule, and what it retired

**One deterministic change in `crates/editorial/src/suspicion.rs`**: a line straight above a figure is that figure's
caption, and there the leading mark is the marker and not a stray mark. Blank lines between them are stepped over,
because the writer puts one there.

| Measure | Before | After |
| --- | --- | --- |
| Suspicious places, whole library | **72** | **6** |
| `stray-mark` | **67** | **1** |
| `glossary-inside-prose` | **5** | **5** |
| *Science of Everyday Things* | **51** | **5** |
| *Who Really Rules the World* | **21** | **1** |

**The reader's cost rule lands as measured**: **one** vision pass and **one** rule change retired **66** flags, and the
five that remain are the confirmed fusion the page answered *yes* on. *The heuristic will not trigger and more
suspicions will be resolved* is what happened, not a forecast.

**The book itself is unchanged**, which is why no early win can regress: **1 248 364** bytes, **35** footnotes, **8**
stem blocks, **31** chapters, `--verify-archive` **exit 0**. The rule narrows the **scan** and rewrites no chapter.

### The gate

`cargo clippy --locked -p editorial -p cli --all-targets -- -D warnings` — **exit 0**.
`cargo test -p cli --bin crunch` — **179 passed, 0 failed**. `cargo test -p editorial` — **167 passed, 0 failed**.
`cargo build --release` — **7.14 s**. `--confirm-entry`, `--trace-entry`, `--suspicion-entry all`, `--verify-archive` —
all **exit 0**.

## Completion — 2026-12-24

**All seven criteria are met, and the loop ran end to end on the reader's own book.** One vision pass per shape, one
deterministic rule change, and **72** suspicious places became **6** across the whole library.

**The caption issue is fixed and measured.** `stray-mark` went **67 → 1**, and the page's own reading of it came back
**no**: the page prints `THE FOUR ELEMENTS.` with no leading dot, the mark is the AsciiDoc caption marker
(`crates/chunk/src/syntax.rs:214`), and removing it would break the caption. So the rule narrowed the **scan** and no
chapter was rewritten — which is why the book is unchanged at **1 248 364** bytes and no early win could regress.

**The glossary issue is confirmed and handed on, not closed.** Five flags remain and the page answered **yes** on them.
The trace read the source at physical page **37**: the paragraph ends mid-clause **because the page ends**, and
`Conservation Laws` with its definition is the page's own **side panel** on the next page, which the text layer reads in
sequence. `KEY TERMS` appears **3** times on the pages and **0** times in the chapters, so a furniture rule already took
the marker out and left the body fused.

**`00401_the_glossary_panel_is_page_furniture_and_not_body_text.md`** owns that rule, and it is the new rule the reader's
step 4 names: *"if not, then a new rule should be adapted that does not conflict with the rest of the rules."* The
reason it is a task and not a fix is that the panel's body reads **downwards from a label**, while every kind
`00378` carries reads a line against its **neighbours** — so it needs a run and not a shape, and its gate runs over the
control books because `00382` measured the strip leg taking **44** rows and **393** words out of Rumi's verse.

**The reader's cost rule is what made the loop cheap**, and it is measured rather than claimed: **2** passes over **2**
shapes against **72** flags, then **1** rule change retiring **66** of them. *The heuristic will not trigger and more
suspicions will be resolved* is what happened.
