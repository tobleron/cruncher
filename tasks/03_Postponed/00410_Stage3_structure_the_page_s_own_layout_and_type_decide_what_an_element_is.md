# The page's own layout and type decide what an element is

**Priority:** 00410 (lower = more urgent)
**Status:** POSTPONED — 2026-12-26, the reader froze the restoration pipeline; the third exposed rule's route is still
open. Previously `IN_PROGRESS` — 2026-12-26, the reader took the three exposed rules in order (was `TO_DO` in
`00_Pending/`)
**Stage:** 3 — structure (`crates/chunk`, reading the page the extract leg hands it)
**Created:** 2026-12-26
**Owner:** Agent

## Goal

One algorithm that reads a page's layout, text and geometry together and assigns every line the element it is — heading, caption, footnote, credit, body, furniture, verse, definition — in place of a rule written per defect.

## Context

**The reader, 2026-12-26:** *"We need to improve heuristics because it seems we are using primitive methods. If you found some capital letters.. what does it mean anyway? This seems like we are doing a workaround for every single occurence instead of creating heuristic rules that work much more generally."* And, filing it: *"…combining rules or creating smarter algorithms for layout, text, and geometry utilization and detection to find the actual element/text type of components.. instead of creating a rule for every defect."*

**The measured cost of the per-defect route.** `crates/editorial/src/edition_shape.rs` carries **23** shapes and `crates/chunk/src/headings.rs` now carries **six** case guards — word count against `NAME_WORDS` (**8**), a terminal mark, an italic span, `capitals_only`, `opens_in_capitals`, and a raised ratio at **0.8** — every one added for a single defect the reader reported. Each guard is correct on the line it was written against and none of them says what a heading is.

**The ordering is the defect, and the better signal is already in the tree.** `headings::classify` decides *what* a line is from its letters; only afterwards do `levels::depth` and `spans::run_in_depth` read the page's type size to choose a level. The page's own scale is measured (`crates/chunk/src/levels.rs` → `lines_of`, `body_size`, `ranks`, `recurring`) and is not consulted at the decision.

**Measured over the six live entries** (`.tmp/page_facts.py`, every line of every archived original): **17 768** long lines were read, and the page's own typography separates them where letters do not — **336** are printed larger than the page's body, stand alone and carry body text under them, which is the shape of a heading; **9 734** carry none of the size fact.

**The three lines the case rules were calibrated on, read off the page** (`.tmp/probe_sizes.py`): the reader's own section title, *Magnets for Projecting Sound*, prints at **12.0** against a **10.0** body — ratio **1.20**. Both captions beside it print at **8.0** against **10.0** — ratio **0.80**, *smaller* than the body. Section headings printed at the body's own size come back at **1.00**, and a scan's initials at **1.35** (`4.3` over `3.2`). So size is a real discriminator, and `1.00` is the case where the page has nothing to say and a fallback must stand.

**The route taken, the reader's answer 2026-12-26:** *"Rewrite it on the page's typography — size, alone, body underneath — and keep case only as a fallback for pages with no usable size."*

**What carries the geometry.** `extract::engine::style::Span` carries `text`, `size`, `bold`, `italic` and `raised`, and `extract::PageText::spans` is one entry per printed line. The join between a page's span lines and its text lines is on the **words and not the position** — `crates/chunk/src/spans.rs` records **24 342** against **23 988** over the reference book — so any new leg reads a line's size by finding its words, the way `spans::run_in_depth` already does.

**Filed beside `00362_Stage3_structure_every_chapter_carries_a_name_and_the_evidence_beside_the_prose.md`**, which is the second file its stage holds in `00_Pending/`: `00362` is the edition's own evidence work and this is the detection leg, the repair-and-report pair *The Queue Is One File Per Stage* allows.

## The three rules that read a mark, measured 2026-12-26

**The reader asked whether the rules are universal, and the answer is measured rather than asserted** — the reach of
each on the six live entries (`.tmp/rule_reach2.py`, prose paragraph pairs only, AsciiDoc macro lines taken out):

| Rule | Kind | Reach over the six | Standing |
| --- | --- | --- | --- |
| `seam::completes_a_split_word` | the book's own printing | **1** line | Generalises — the book has to say yes |
| `seam::ends_on_a_mark`, the closing bracket | a mark on a line | **2** places, both correct | Narrow, and both samples are right |
| The all-caps definition arm | capitals plus a colon | **634** marks on *Science*, **4** on *Icke*, **0** on *Rumi* and on all three Britannicas | Tuned on one book's key-terms page |
| `MIN_FRACTURED_CHARS`, the case tests | Latin characters | not measurable on a script with no case | The two Arabic books are unprocessed |

**Definition marks, per book** — `^[A-Z]…:: ` in `book.adoc`, `image::` excluded: *Science of Everyday Things* **634**,
*Who Really Rules the World* **4** (all from one advertising page — `DAVIDICKE E-BOOKS AVAILABLE ON THE INTERNET::`),
*Rumi* **0**, the three Britannica volumes **0**.

**The bracket rule's two places**, both real continuations: *Encyclopedia Britannica* first hundred,
*…by The Sea Lions (1849)* over *and finally by The Ways of the Hour (1850), another novel with a purpo…* — one
bibliography sentence printed as two paragraphs; and *Who Really Rules the World*, *…the all-capital-letters
juristic10[10]* over *name/TRADE NAME that began appearing…*. Rumi **0**, both other Britannicas **0**, and the
reader's own book **0** after the fix, because the pair it had is gone.

**The reader's answer, 2026-12-26: all three, in that order** — the definition rule first, then the case and length
bounds, then the closing bracket, **each measured on every book before the next**. So step 5 below is carried as three
units rather than one, and the order is the reader's, not this file's.

**What no replacement reaches.** A page with no text layer carries no geometry, so nothing on it can answer and the
fallback stands; the scan with no text layer prints **0** sizes at all (see *Notes*, the per-page gate). The two Arabic
books in `data/input/_non_english/` have **0** archive entries, so the script-blind claim has no test set yet.

## Steps

1. Name the components a printed page carries — heading, sub-heading, caption, footnote, credit, body, furniture, verse, definition — as one set, so the algorithm assigns a class and not a verdict about one line.
2. Read each page's facts once: the body size, every line's size, weight, italics and raised runs, the line's own left and right edges, what is printed above and below it, and the page's image objects.
3. Rank every line against the page's own scale and its neighbours, and take the highest reading. **Case becomes a tie-break** for a page that carries no usable size, which is the scan case and not the rule. **Measured 2026-12-26, and the order is the other way round on this library** (see *Notes*): the ranking runs first **only where the book carries a ladder**, and the case reading stays primary on a book that does not — *Science* sets **90.1 %** of its type at one size with **1.0 %** above the body, *Rumi* **79.2 %** at one size with **0.2 %** above, so there is nothing there to rank. **The gate that decides which reading is primary is measured and coded: `levels::scaled` over `SCALE_LIMIT = 6`** — a chapter counts as scaled when at least half of its pages print no more than six distinct sizes (`crates/chunk/src/levels.rs`, task `00410`, step 1 landed).
4. Wire the leg where the page is — the write pass in `crates/chunk/src/chunk.rs`, beside the existing name test, on the reasoning already recorded there that one test at the write covers every arm. **Landed 2026-12-26:** the write builds one `Scale` per page (`Scale::of` over the page's own runs, gated by `ladder.scaled`) and hands it to `headings::classify_with`, and the promotion pass reads `Scale::reads_as_title` — the page's size and the line's marks together where the chapter carries a scale, the case reading alone where it does not.
5. Keep only the case rules the geometry cannot replace, each with the measurement that closed it, and retire the ones it does replace.
6. Re-measure the shape census and the two defect counts over the six live entries before and after, and write both figures into this file.

## Verification

- `cargo test -p chunk --lib` green, with the new leg's tests written from measured lines and carrying their counts in the doc comments — the convention every rule in this tree follows.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and the same at `ui/`, **0** lines.
- The shape census over the six live entries re-run and the two figures written here, so the result is a number and not a claim.
- The two Britannica pages still read by the reader's own vision, since the model's read-back has **0** agreeing pages of **19** and of **70**.

## Notes

**The page's type was measured over the whole library before the rewrite, and it does not carry the heading reading on most of it** (2026-12-26, `.tmp/size_tiers.py` and `.tmp/route_guards.py`). Two numbers close the question:

- **How much of each book is set above its own body.** *Science of Everyday Things* puts **90.1 %** of its **1 212 954** characters at **10.0** and **1.0 %** above it; *A Selection of Poetry by Rumi* puts **79.2 %** at **14.0** and **0.2 %** above; *Who Really Rules the World* is the one book with a real ladder at **38.8 %**; the two Britannica volumes sit at **15.1 %** and **14.2 %** above a body of **3.3**, spread continuously across **3.0–3.6**, which is a scan's noise and not a type scale. So on the two books the reader reads most, a line printed larger than the body is nearly never there to find.
- **Where the two readings meet.** Over **17 601** candidate lines the case rule and the page rule agree on **20**; of the **675** where either fires they agree on **20 — 3.0 %**. The page rule alone moves **253** and the case rule alone **402**.

**What the disagreement is made of.** Every one of the **253** page-only lines is a Britannica line, and the samples are ordinary body sentences set a fraction above the body — *"of Russia, was born at Tsarskoye Selo on the 27 th"* at **3.9/3.3**, *"After his father's death he led a wild and disorderly"* at the same. The **402** case-only lines are the opposite: Rumi's verse at **14.0/14.0** and the Britannica contributor credits at **3.6–4.2/3.2**.

**So the direction the reader chose stands, with the order reversed.** Size is read first **where the book has a ladder to read** — *Icke*, and the two Britannica volumes once their scan noise is filtered — and the line's own marks stay primary on a book that prints everything at one size. That is the same rule the pipeline already runs for a heading's *depth* (`levels::ladder` ranks over the whole book rather than one page), and it is the reason the leg is filed as a generalisation rather than a swap: the fact is real, and the books that carry it are not all of them.

**The gate itself, measured per page** (2026-12-26, `.tmp/per_page_sizes.py`, distinct type sizes on one page): *A Selection of Poetry by Rumi* comes back at a median of **1.0** with **33** of **33** pages inside a limit of six, *Who Really Rules the World* **3.0** with **106** of **107**, *Science of Everyday Things* **6.0** with **245** of **365** — three books set in a handful of sizes. The two scanned Britannica volumes come back at **36.0** and **37.0** with **none** of their **120** pages inside it, and the scan with no text layer prints **0** sizes at all. So six is the limit and it separates the two populations exactly, which is what makes the reader's fallback rule mechanical rather than a judgement: `levels::scaled`, **768 passed / 0 failed** in the chunk suite with three tests written from the measured pages.

**The page's own size is a real fact and not a sufficient reading** (2026-12-26, `.tmp/cand_*.txt`, the candidates the page's size alone admitted). Across two live entries the page's size set **40** lines above the body and carried no mark of any kind on any of them — **0** ending in `. ! ?`, **0** carrying an italic span, **0** opening with a dash — and not one of the **40** is a title: *Who Really Rules the World* contributes **38** (*"Also download one or more of the following electronic publications if…"*, **22** words; *""News is what someone, somewhere is trying to suppress,"*, **9**) and *A Selection of Poetry by Rumi* **2** (*"Plod on, plunge last in the great Sea, that so"*, **10**). Titles run **3** to **5** words. So the page **ranks** the line and the letters decide whether it is a name: `Scale::reads_as_title` requires both where the chapter carries a scale and takes the case reading alone where it does not.

**The two readings were cut over the whole library and compared** (2026-12-26, `CRUNCHER_TYPE_FORCE` forcing the case reading; every live entry re-cut both ways, `.tmp/headings_page.txt` against `.tmp/headings_case.txt`). The page reading returns **852** headings and the case reading **862**, and the **10** the difference is made of are **contents rows, not headings**: five on *Who Really Rules the World* (`== Coughlin, Rev. Charles E. - Money: Questions and Answers`, `== Tesla, Nikola - The Fantastic Inventions of Nikola Tesla`, `=== Yates, R. - SECRET PROCEEDINGS…`) and five on *Science of Everyday Things*, each carrying a dot leader and a page number (`=== Gas Laws . . . . 183`, `=== Magnetism. . . . 331`, `== Electromagnetic Spectrum . . . 340`). The counts confirm it: **7** headings carry a dot leader under the case reading and **2** under the page reading, **13** carry a trailing page number against **8**, and the **5** that carried both are gone. So the page's own type takes ten contents rows out of the heading set, which is the reader's tie-break — accuracy for the reader — and not a loss.

**The gate reads the chapters the same way twice.** *A Selection of Poetry by Rumi* **66 of 66** chapters scaled, *Who Really Rules the World* **214 of 214**, *Science of Everyday Things* **728 of 728**, and **8 of 200**, **0 of 18**, **0 of 40** on the three Britannica volumes — the scanned volumes keep the case reading because the page has no scale to rank with, which is the per-page measurement arriving at the same answer twice.

**What moved on the three Britannica entries is the case rule and not this leg.** Those entries carried **74**, **19** and **9** headings before any re-cut today; after it they carry **21**, **6** and **4**, and the forced case-only cut lands on the same **21**, **6**, **4** — so the move is the two guards landed earlier in the day (`capitals_only`, `opens_in_capitals`), measured at **90** held against **37** promoted, and not the page reading.

**A class of defect gets a number over the whole library before it is called fixed**, and the number is re-measured after the fix rather than assumed — `AGENTS.md` → *Engineering Awareness*. This task is the standing form of that rule applied to detection rather than to repair.

**The tie-break is accuracy for the reader**, so a line the page sets apart is read as the element the page set apart, and a line the page does not set apart keeps whatever reading it had. Nothing is deleted to make a class fit.

**Cost of not doing it.** Every reader remark becomes a guard, and the guards interact: the caption line `THE BIONIC COW Jury Rules Against MTBE…` was held by the cap only because it was in capitals, and it is not, which is why two of the rule's own tests failed the day it was written.

**The first of the three, landed and measured on the page's edges, 2026-12-26.** The reader took the three exposed
rules in order — *"All three, in that order"* — so step 5 runs as three units and the definition arm is the first.

**The reading is `crates/chunk/src/panels.rs`**, one concern: whether the page prints a line in an edge it repeats. An
edge is the same edge within `lines::MARGIN_POINTS` (**1.0** points) and an edge carrying **two or more** lines is a
column, on `lines::MINIMUM` — the tree's own bound for a run, so nothing is invented for it. A page the cut carries no
edges for answers nothing and the letters stand, which is the gate `00410` step 3 already runs on the page's type.

**The first version read the page's columns, and it was a regression.** `extract::PageText::columns` takes an edge only
above `engine::columns`' `COLUMN_SHARE` — a quarter of the page — so a panel below it is not a column at all. Page 17,
which carries `CALIBRATION`, comes back with **3** edges above a tenth (**12**, **36** and **36** lines of **67**) and
the panel's own **12** lines fall under a quarter. Measured on the artefact: **155** of the carried book's entries
became headings and **55** short all-caps entries went with them — `CALIBRATION:: The process of checking…` written as
`==== CALIBRATION` with its explanation left under it, the same shape the fragment bound closed in `00405` — and the
derived files went **608 → 757**. A second match, reading the page's fragment as a prefix of the line, moved
**nothing** (**479** marks both ways), which is what localised the failure to the threshold and not to the text.

**The edge reading moves nothing on the carried book, and the measurement is the reason.** Re-cut, assembled and
compared: `book.adoc` is **byte-identical** to the run with the reading forced off — **634** marks, **171** short
all-caps entries, **712** headings, **608** derived files. `extract::engine::read::bounded_edges` returns the page's
edges only where the character baselines produce **exactly** the text's own line count (`edges.len() == bounded`, else
empty), which holds on **19 of 365** pages of the carried book, and none of the pages carrying a definition is among
them. So the fact is read where the page carries it and fires nowhere today.

**What closes it, and where it lives.** Carry the page's left edge on **every** page with a text layer, in
`crates/extract` — paired by the words the way `crates/chunk/src/spans.rs` already pairs runs to lines (**24 342**
against **23 988**), and not by the position, because the position is what `bounded_edges` cannot reconcile. That is
stage **2** work and the definition arm's exposure stays open until it lands.

**Verification of the unit as landed.** `cargo test -q -p chunk --lib` — **784 passed, 0 failed** (was **781**; three
tests in `panels`, written from pages 38 and 17 of the carried book). `cargo clippy --locked --workspace --all-targets
-- -D warnings` — **0** lines. `--verify-archive` passes on the entry. The artefact is unchanged, which is the no
regression this leg was measured for.

### The edge carried on every page, and the two placements that made it read (2026-12-26)

The reader's condition was *"If we carry the edge on every page and that will solve the problem universally on all
PDFs, then approve it."* The carrying is landed: `engine::read::bounded_edges` falls through to
`engine::read::printed_edges` where the band count and the printed line count part company, and `printed_edges` pairs
the page's bands to its printed lines **by their words** — the pairing `crates/chunk/src/spans.rs` runs (**24 342**
against **23 988**) and `crates/chunk/src/columns.rs` runs on for the column crossings. Any printed line that cannot be
placed returns no edges at all, for the reason `bounded_edges` gives: an edge belonging to another line is worse than
no edge.

**Measured reach of the carrying, over the six live entries: 734 of 734 pages with a text layer.** Rumi **33/33**, the
encyclopedia's first hundred **100/100**, the pages **46-65** **20/20**, Icke **107/107**, the carried book **365/365**.
The one exception is the encyclopedia with **no text layer**, **0 of 9** — a page with no text prints no edges, so no
page fact can answer there and the letters stand. The two Arabic books in `data/input/_non_english/` are unprocessed, so
the claim holds on a page with a text layer and not on every PDF.

**The placement is what made it read, and the measurement is the pair.** With the carrying alone the leg cost **2**
entries and gained **0** — `CENTRIFIGAL` and `ATMOSPHERE` were placed on an edge carrying **one** line and read as
display lines. The cause is that the block is not a slice of the page: `kept_lines` drops the furniture and the
equations, so a slice drifts by however many lines were dropped above it. `panels::Panels::of` now takes the block's own
lines, the page's own printed lines and the edges parallel to the printed ones, and places each line **by its own text**
with a cursor, which is the pairing `columns::column_breaks` gives.

**Exact text alone was still short by six, and the page is the reason.** A page printing two columns puts both on **one**
baseline, so `FPDF_GetText` hands over one printed line carrying both. Page 31 of the carried book prints
`which has a density of 2.3 g/cm3, is 2.3. The spe` and `ARCHIMEDES’S PRINCIPLE: A rule` on **one** line, and the block
reads the two columns down separately, so its own line is a fragment of that printed line. Placed by exact text alone
those six were refused and written as headings with the explanation left under them — `ARCHIMEDES’S PRINCIPLE`,
`ABSOLUTE ZERO`, `MOLECULAR TRANSLATIONAL ENERGY`, `AMPLITUDE`, `PERIOD` — and the derived files went **608 → 614**. The
leg now takes an **exact match first** and a **fragment of a printed line second**, and the cursor moves only on an
exact one, which is the rule `printed_edges` already runs on its own side of the boundary.

**Measured after both placements: the two readings come back byte-identical.** **634** marks, **680** headings, **608** derived files, and the four entries the earlier versions misplaced —
`CENTRIFUGAL`, `ATMOSPHERE`, `CONSERVATION LAWS`, `CALIBRATION` — all carry their marks. The placement reaches
**45 966** of the book's **45 974** block lines; the **8** that do not place are **4** distinct short all-caps chapter
titles — `GAS LAWS`, `MOLECULAR DYNAMICS`, `STRUCTURE OF MATTER`, `THERMODYNAMICS` — which are headings and not
entries, so no reading turns on them.

**The short all-caps figure is a different shape from the one above.** The **171** in the section above counts the
entries the first version of this leg took away; the count in `.tmp/panels_measure.py` — a line carrying nothing but
capitals and stops — returns **26** on both readings. It is reported as measured and not reconciled with the earlier
figure, because the two are not the same shape.

**Verification of the unit as landed.** `cargo test -q -p chunk --lib` — **786 passed, 0 failed** (was **784**; the
`panels` suite is now five tests, the two newest written from page 31's two-column line and from the placement a slice
drifts off). `cargo test -q -p extract --lib` — **339 passed, 0 failed, 7 ignored**. `cargo clippy --locked --workspace
--all-targets -- -D warnings` — **0** lines. `--verify-archive` passes on the entry.

**The reach of the reading, over three books, is unchanged by it.** *Science of Everyday Things* **593** entries sit on a
repeated edge and **35** off one, every one of the **35** a heading or a wrapped title; *Who Really Rules the World*
**1** and **8**, every one a cover title; *A Selection of Poetry by Rumi* **0** and **0**. So the page's geometry and
the letters agree on **593** of the carried book's **628** term lines, and on the **35** that differ the geometry says
heading — which is what the letters' own case guards already concluded, and why the artefact does not move.

### The second exposed rule: the page's own line, and not the case of the letters (2026-12-26)

The reader took the case and length bounds in the reader's order and chose the replacement: **the page's own line and
the page's indent**, with the correction *"if there is no text layer it is not processed until OCR is done. So no text
layer is not a given"* — so the fallback is not the standing answer for the encyclopedia with no text layer, and the
page's facts are there once OCR has run.

**The measurement that put the case tests out of work.** Over the six produced editions
(`.tmp/case_reach.py`): **881** places end mid-word and continue on a letter, **754** of them opening on a capital —
and the rule reaches **1** line, because the book's own printing refuses the other **753**. So the case test was never
load-bearing; the book's vocabulary is. The length bound refuses **129** of the **881**, and the book's own printing
alone would license **6** joins, **2** of them a real paragraph break in Rumi (`…born to thee in` over `consequence of
every action`) and a capitals table in the encyclopedia (`M. A. C` over `M Ha.`), and the page's indent takes both.

**The page's fact is present on every book with a text layer**, counted as tokens whose case changes inside them: Rumi
**1**, the encyclopedia's first hundred **71**, its pages **46-65** **13**, Icke **54** and *Science of Everyday Things*
**54** — **193** across five books, and **0** on the one with no text layer, where OCR supplies them.

**`crates/chunk/src/halves.rs` is the new leg**, one concern: whether one line of the page carries both halves. Three
tests, written from page 309's `120 dB` line and from two lines that are not one. `carries` answers `None` where the
page carries no lines, so the caller keeps the reading every rule was measured against, which is the shape of gate
`crate::panels::Panels` runs.

**Where each bound went.** `seam::split_word` — a break **across** pages, where one line cannot carry both halves — loses
the case test and the length bound and keeps the page's indent, `continuation`, which is the page's answer for a new
paragraph. `seam::completes_a_split_word` — a cut **inside** a page, where there is no indent to read — loses the two
case tests and takes the page's line, and keeps the length bound: `…subject to constructive or destructive inter` over
`PERIOD:` (page 289) is refused by it, and no page fact stands in its place inside a page.

**Measured: all six entries come back byte-identical between the two readings**, `CRUNCHER_HALVES_FORCE` set and unset.
Rumi **0**, the encyclopedia's first hundred **0**, its pages **46-65** **0**, the no-text-layer entry **0**, Icke **0**,
*Science of Everyday Things* **0** differing lines. The reader's own place is whole in the edition —
`…much louder than 120 dB: a rock band, for instance, can generate` in `00027_Doppler Effect.adoc` — which is the
`00405` defect this leg was written for.

**How far the reading reaches**, counted by `CRUNCHER_HALVES_DEBUG`: *Science of Everyday Things* **1 428** places
carried and **4 686** refused, Icke **22** and **126**, Rumi **0** and **0** — the last because no definition-shaped line
exists on that book, so the arm is never reached. **The two readings agree on every one of those places**, which is the
measured no-regression result: the page's fact replaces the letters and moves nothing on any of the six.

**Verification of the unit as landed.** `cargo test -q -p chunk --lib` — **790 passed, 0 failed** (was **786**; three
tests in `halves` and the `00405` test rewritten to read the page). `cargo clippy --locked --workspace --all-targets
-- -D warnings` — **0** lines.

### The third exposed rule: the closing bracket, in flight (2026-12-26)

The reader took the three in order, so this is the third and it is **not landed**. The bracket moved off the character
and onto the page: `seam::ends_on_a_mark` no longer takes `)` and `]`, a new `seam::closes_a_parenthetical` reads the
mark, and `seam::continues` takes the sentence on past it on the page's own answer.

**The page's answer is three-state, and the measurement forced it.** `continuation` was a `bool` carrying two meanings —
the page marked a paragraph start, and the page carries nothing to say — and the encyclopedia's page 95 splits one
sentence under the second: `…was succeeded by Oak Openings and Jack Tier (1848) … by The Sea Lions (1849)` and `and
finally by The Ways of the Hour (1850), another novel with a purpose`. The page prints the pair on **one** page and the
semicolon sits on a line of its own. So `continues` takes `Option<bool>`: `Some(false)` is the page marking a paragraph
start and the only answer the bracket takes as a refusal, `None` is the page saying nothing and the mark stands, and the
disjunction keeps the old reading where the page has not spoken — which is `prose`'s own two-column measurement.

**Measured over the six entries**: *Science of Everyday Things* **0** differing lines, Rumi **0**, the encyclopedia's
pages **46-65** **0**, the no-text-layer entry **0**, Icke **0**, and the encyclopedia's first hundred **7** — the split
above. Read as a `bool` with no indents taken as a continuation, the first version split the encyclopedia by **7** lines
**and** broke three tests, so both readings were wrong and the three-state is the one that passes.

**Open, and where it stands.** The **7** lines are the same split under the three-state, so the route is not located
yet: `CRUNCHER_SEAM_DEBUG` on the entry printed **279** prose joins and **40** page-seam joins and **neither** carries
the pair — `grep 'Sea Lions'` returns **0** — so the paragraph break does not come from `seam::continues` at all, and
`ends_on_a_mark` has no other reader in the workspace. The next session opens on that: which leg inserts the break, and
whether the bracket's mark is read anywhere else.

**Verification of the unit as it stands.** `cargo test -q -p chunk --lib` — **790 passed, 0 failed**. `cargo test -q -p
extract --lib` — **339 passed, 0 failed, 7 ignored**. `cargo clippy --locked --workspace --all-targets -- -D warnings` —
**0** lines. The re-cut is **deterministic**: two runs of the encyclopedia came back with **0** differing lines.
