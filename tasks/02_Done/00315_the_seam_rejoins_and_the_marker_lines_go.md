# The Seam Rejoins the Word and the Marker Lines Go

**Priority:** 00315
**Status:** IN_PROGRESS — 2026-12-16, opened. The wedge is measured at the seam: page 9's text **ends** at its
line 62 (`…and the story of the blind men beautifully illus`) and page 10 resumes at its line 4 (`trate the
ways that frame of reference affects perceptions.`), after page 10's own headers. `trate` is **not** among
page 10's indented paragraph starts (`These two terms, of cour`, `AMERICA AND CHINA: FRAME`,
`The difference between b`, `Indeed, most people woul`, `A landing in San Francis`, `The principle is the sam`),
so it is a continuation line and the join is safe on that signal.
**Created:** 2026-12-16
**Owner:** Agent

## Goal

The three named residues in the chunk leg go to **zero**, deterministically — no model call, no invention.
Each has a signal already in the codebase; none of them is a limit of what the pipeline can compute.

## Context

Measured 2026-12-16 on *Science of Everyday Things* (`archive/…3eca697a132ba109`, 357 chunks, 147 plates):

**1. The page-seam wedge.** `00003:7` opens `trate the ways that frame of reference affects perceptions.` The
word is split across the seam: page 9's tail ends mid-word (`…illus`) and page 10's body begins `trate the
ways…`, and `chunk.rs` joins the carried tail to the next page's blocks with `\n\n`, so the word never
rejoins. `prose.rs`'s `close_hyphens` already closes U+00AD **and** the ASCII rule *within* a page — the same
arithmetic at the seam is the fix, and the signal is the carried text's last fragment against the next page's
first body line: a fragment ending mid-word, the next line starting lowercase, no sentence terminator between
them.

**2. The two marker lines.** `00034:3` is a lone `Momentum` sitting between the heading and `MOMENTUM The
faster an object is moving…` — the page's own section marker printed in mixed case above the run-in title that
repeats it in capitals. `00041:3` is the bare line with no run-in title under it. Both are **position and
repetition** facts, the class `prose.rs`'s margin-head rule (dropped by position) and `Furniture::from_book`
(dropped by count) already resolve.

**3. The run-in head strings.** `00001` opens
`GENERAL CONCEPTS GENERAL CONCEPTS FRAME OF REFERENCE KINEMATICS AND DYNAMICS DENSITY AND VOLUME CONSERVATION
LAWS` — a part-opener page's own section list, left as prose because `head_run_in` requires a `.`/`:`
terminator. The adjacent repetition (`GENERAL CONCEPTS GENERAL CONCEPTS`) is itself the furniture signal, and
the titles are recoverable from the book (`runin::sections`, the entry's own headings).

## Measurement (2026-12-16)

**The three residues are the same class on every book, at different sizes** — counted over every chunk of
five books run through the same route, not sampled:

| residue | Science of Everyday Things | Netter Atlas | Sacred Geometry | Spinoza | Britannica vol 7 |
| --- | --- | --- | --- | --- | --- |
| chunks | 357 | 183 | 15 | 60 | 2 |
| page-seam wedges | 115 | 1 784 | 3 | 24 | 68 645 |
| chunks opening lowercase | 23 | 13 | 0 | 26 | 0 |
| marker lines | 3 | 2 | 0 | 0 | 0 |
| doubled / run-in head strings | 13 | 9 | 0 | 0 | 26 |

Two readings follow, and both bound the work:

- **The classes are universal and the magnitudes are not.** A rule written against *Science of Everyday
  Things*'s wedges would be wrong on Netter's 1 784, so the join reads **the page's own geometry** — whether
  the next page's first kept line is an indented paragraph start — and no book's words. Production code in
  `crates/chunk` and `crates/extract` carries **0** book words, counted with the doc comments excluded; every
  mention of the books is a test fixture or a recorded measurement.
- **The OCR class is separate and is not this task's.** `crates/ocr` writes no `indents`, so an image-only
  page has no line geometry to read: no mark to close and no paragraph signal. **No live archive entry carries
  `ocr: true`** and all five books above are 0 OCR-marked pages, so every figure here is a text layer. The
  image-only class is `00289`/`00290`'s.

**The first version of the join found nothing to rejoin, and the measurement said why.** Page 9's blocks end
with its own figure citation, so `blocks.last()` was `![figure](figures/p00009-00.png)` and not the sentence
above it. The join therefore aims at the last **prose** block, and the citation stays attached to the page it
is on — after the rejoined sentence rather than inside it.

**The two guard constants are measured, not chosen.** `MIN_FRACTURED_CHARS = 3` refuses `of`, `an`, `in` and
`is`; it does **not** refuse `the`, which is three characters, and the second guard is the page's own indent —
a new paragraph indents on the new page, so `…the English system, the` + `metric system is neatly…` stays
apart. The two are not redundant: length takes the short words wherever the page marks nothing, and the indent
takes the word boundary wherever the page marks a paragraph.

**Both marker rules are deduplications, which is why neither can lose content.** The marker's word survives in
the line below it (`Momentum` above `MOMENTUM The faster an object is moving…`), and the doubled run survives
as its first half with **the rest of the line kept** — the part opener's `GENERAL CONCEPTS GENERAL CONCEPTS
FRAME OF REFERENCE KINEMATICS AND DYNAMICS DENSITY AND VOLUME CONSERVATION LAWS` collapses to the book's own
six section names, not to `GENERAL CONCEPTS`. The run has to be two words or more, because `had had` and
`that that` are English.

## Measurement (2026-12-16, after the join) — `ba670be`

**Two of the five books are at zero, and the other three are characterised**, counted over every chunk of the
same route before and after:

| residue | Science of Everyday Things | Netter Atlas | Sacred Geometry | Spinoza | Britannica vol 7 |
| --- | --- | --- | --- | --- | --- |
| chunks | 357 | 183 | 15 | 60 | 2 |
| page-seam wedges | 115 → **0** | 1 784 → **733** | 3 → **0** | 24 → **1** | 68 645 → **194** |
| marker lines | 3 → **0** | 2 → 1 | 0 | 0 | 0 |
| doubled / run-in head strings | 13 → 11 | 9 → 8 | 0 | 0 | 26 → 19 |

The `00312` figures hold on the new set: 357 chunks, 147 plates, bad names **0**, `PAGE BREAK` /
`Unstructured` / `title_generated` / the per-chunk disclosure all **0**, `## D` **0**, front matter **1**.
`cargo test --workspace` **644 passed, 0 failed**; clippy clean at both roots under `-D warnings`.

**Four rules carry the whole movement, and each was measured before it was built:**

1. **At the seam the page answers it** — a new paragraph indents, so a next page whose first kept line carries
   none is a continuation. That is `seam::is_continuation`, and it is why Spinoza went 24 → 1.
2. **Inside a page the book answers it** — the geometry cannot, because every line of a justified paragraph
   ends on a letter and the next opens lowercase, and the first version of the join fused `speeds` onto
   `approaching`. So the two halves are one word **when the book prints the word**: `illustrate` is printed 13
   times across 36 chunks, and `most` + `important` is not. **The vocabulary is built from the pages and not
   from the chunks** — the chunks are this leg's own output, and the first measurement of the rule read
   `offorce`, `footand` and `thegovernor` as words because it had been handed the fusions it would make.
3. **The cut can land between two whole words** — `…an object to a` + `change in its motion` is one sentence
   and two words, which `split_word` refuses by length, so `seam::continues` takes the break away without
   taking a space out. Eleven of these survived on *Science of Everyday Things* and every one is that shape.
4. **A paragraph break does not land inside a sentence** — the fragments that remained were located where the
   sentence continues rather than where a paragraph opens (`…the scientific principle or` / `theory around
   which the entry…`), so `breaks_in` refuses a break whose text before it ends on a letter and whose text
   after it opens lowercase.

**The citation was blocking the join, twice.** `00003`'s carry is page 9's tail followed by page 9's own figure
citation, so the join read a block ending `)` and refused every time; it now aims at the carry's last **prose**
part, the way the page leg already does, and the citation stays where the carry put it.

**What is left, named rather than hidden.** Netter's 733 are an atlas's captions and labels fused the way its
pages print them — `…y fibers innervate the lower` / `nerve. Several brain stem nu…` is a label run into the
body, and the class is the atlas's own layout, not a split word. Britannica's 194 are the collapse `00314`
records. The head strings are the part opener's section list — `GENERAL CONCEPTS FRAME OF REFERENCE
KINEMATICS AND DYNAMICS DENSITY AND VOLUME CONSERVATION LAWS` — which step 3 promotes on the book's own titles
(`runin::sections`) rather than collapsing, and the doubling is already gone (`GENERAL CONCEPTS GENERAL
CONCEPTS` → the six names once).

### Step 3's scope, measured (`d2c8c01`)

**Eleven blocks, and the class is mixed** — counted over every chunk of *Science of Everyday Things*: **13**
all-capitals blocks with no sentence terminator, of which **11** are part openers and section lists
(`00000`, `00001`, `00033`, `00089`, `00124`, `00147`, `00172`, `00243` twice, `00296`) and **2** are caption
sentences set in capitals (`00144` `A HUMAN BONE HAS A GREATER “ULTIMATE STRENGTH”`, `00157` `A SCREW, LIKE
THIS CORKSCREW USED TO OPEN A BOTTLE OF WINE, IS AN INCLINED PLANE…`). A promotion rule reading "all capitals"
would turn both captions into headings.

**`runin::sections` cannot see the list, and the measurement is why.** That leg finds **spaced capitals** —
`C O N S E R V AT I O N   OF   MASS.`, with inter-letter gaps of one to nine spaces and `MIN_RUN_TOKENS = 4`
tokens of one or two capitals — while a part opener prints **plain** capitals (`GENERAL CONCEPTS FRAME OF
REFERENCE …`). The two forms share no token, so the promotion cannot read the list off that leg as it stands.

**What the match would have to be:** de-space both sides and compare, which is safe because the *output* is
the book's own plain-capitals text and the de-spaced form is only the key. `E L E C T R I C C H A R G E .`
de-spaces to `ELECTRICCHARGE`, which is why the module refuses to *produce* de-spaced text — and `00296` shows
the same hazard arriving from the text layer instead, as `ULTRASON ICS`.

## Steps

1. **Rejoin the seam** — the carried tail's last fragment against the next page's first body line, with the
   measurement that says when a join is safe and when the two lines are separate paragraphs.
2. **Drop the marker lines** — a lone token line between a heading and the prose whose text duplicates the
   following run-in title's head word, and the bare repeated marker; by position first, by count second.
3. **Resolve the head strings** — promote the part-opener's section list to headings, or drop it as furniture,
   on the book's own titles rather than on a guess.
4. **Re-measure the residues** over the whole book, and the `00312` figures beside them.

## Verification

- Residue wedge **0**, `Momentum` lines **0**, run-in head strings **0** or promoted — counted over every
  chunk, not sampled.
- The `00312` measurements unchanged: 357 chunks, 147 plates, forbidden strings **0**, bad names **0**,
  `## D` **0**, front matter **1**.
- `cargo test --workspace` and clippy at both roots.

## Measurement (2026-12-16, the caption leg) — the reader's mid-sentence chunks

The reader opened the archive entry and named two chunks: *"00015_GALILEO_S REVOLUTION IN PHYSICS.md -->
Sentence starting mid way. Is that ok? 00023_Buoyancy_ Volume and Density.md --> Same problem and even file 22
has no beginning of sentence, this means that you are actually removing entire sentences from the original pdf.
Are you?"*

**Nothing is removed, and the measurement says so.** Of 357 chunks, **66** opened lowercase, and `00022`'s
first sentence is the second half of one that begins on the previous page — *"Of course, the object being
measured cannot be water-soluble."* The page prints the caption `SINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS
ITS VOLUME, THEY ARE EASILY ABLE TO COMPUTE ITS DENSITY—APPROXIMATELY 5 G/CM3.` **between** the halves, Pdfium
returns it among the body lines at its own vertical position, the prose assembly joined it into the sentence,
and the caption's own full stop became the chunk's last sentence end — so `sentences::cut` found nothing to
carry and the tail was left dangling. **104 of 357** chunks carried one.

### Three bounds, measured and rejected

| Bound | Measured | Why it fails |
| --- | --- | --- |
| Tokens ≥ 5 | `WORK AND ENERGY WORK AND ENERGY` is **six** tokens on one line | Lifts a part opener's section name out of the list, and its doubling goes uncollapsed |
| Tokens ≥ 6 | `HOW A STEEL SHIP FLOATS` is **five**, a caption | Leaves a caption fused into the prose above it |
| No sentence terminator | the residue this task measures | **Backwards**: the captions are the runs that carry one |

**The run's own terminator is the signal.** Over the whole book — 23 988 body lines, **917** capitals-only
runs — **113** carry a sentence terminator and **804** do not, and the 113 are the captions
(`CONSERVATION OF MASS.`, `HOW A STEAM ENGINE WORKS.`, `BERNOULLI'S PRINCIPLE. A`, `A HUMAN BONE HAS A GREATER
"ULTIMATE STRENGTH"` / `THAN THAT OF CONCRETE. (`) while the 804 are the section names and the wrapped
fragments (`GENERAL CONCEPTS`, `KINEMATICS AND PARTICLE`, `POINTING THE WAY TOWARD`). A caption **wraps across
the page's column**, so its halves are consecutive lines and only the run carries the full stop — which is why
`marks` marks every line of a marked run rather than the line that happens to hold the mark.

### Four things the page turned out to carry

- **The figure's credit rides on the caption's own line.** Page 28 prints the caption and `(Corbis. Reproduced
  by permission.)` as **one** line, and the credit is mixed case, so the case test failed on the whole line and
  the caption stayed fused. `without_credit` takes the trailing parenthetical group off before the case is read.
- **A bare credit is not prose.** `00014` closed on `…it would seem reasonable—on the` with `## ARISTOTLE` and
  `(The Bettmann Archive. Reproduced by permission.)` under it, and the credit's full stop was the chunk's last
  sentence end. `is_credit` peels it with the caption.
- **The carry fused a whole word.** `00022` came back as `There are other means for measuringthe volume` —
  `split_word`'s `ends_mid_word` is true of **every** line of prose, and `prepend` never consulted the book.
  `prose::joins` now guards the carry the way `join_lines` guards a page: the book does not print
  `measuringthe`. `continues` is not gated by it, because it takes no space out.
- **A character offset is not a byte offset.** `without_credit` sliced by character index into a byte string and
  panicked on `φ` — `end byte index 19 is not a char boundary`, page 28.

### The figures, before → after, same route

| measure | before | after |
| --- | --- | --- |
| chunks opening lowercase | **66** | **44** |
| `00022` opens | `the volume of other straight-sided objects` | `There are other means for measuring the volume of other straight-sided objects` |
| `00023` opens | `measured cannot be water-soluble;` | `Of course, the object being measured cannot be water-soluble;` |
| `00015` opens | `surface of it, at least—to accept…` | `Therefore, it would seem reasonable—on the surface of it, at least—to accept…` |
| seam wedges | 0 | **0** |
| marker lines | 0 | **0** |
| run-in head strings | 11 | 11 |
| `perfectlycomprehensible` | present | **`perfectly comprehensible`** |

`cargo test --workspace` **661 passed, 0 failed**; clippy clean at both roots under `-D warnings`.

**What is left is named, not hidden:** 44 chunks still open lowercase, and every one of them is a chunk whose
boundary falls where the page prints **no** caption and **no** sentence end between the two halves — the
boundary is the book's own section break and the text layer split the sentence across it. That is the
`00293` assembly's problem, not this leg's: the chunks are correct as page ranges, and re-leveling the join is
what aggregation does.

### Step 3's key, measured and not there (2026-12-16)

`00315` recorded that the part opener's section list could be promoted *"on the book's own titles
(`runin::sections`)"*. **Measured, it cannot** — over *Science of Everyday Things*, 23 988 body lines:

- **694** run-in titles, de-spaced (every space removed, uppercased) — the key the plan named.
- **829** all-capital lines with no sentence terminator.
- **16** of them match the key: `FLUID MECHANICS`, `FRAME OF REFERENCE`, `CONSERVATION LAWS`,
  `CENTRIPETAL FORCE`, `MOLECULAR DYNAMICS`, `THERMAL EXPANSION`, `ELECTROMAGNETIC FORCE`, `WAVE MOTION`,
  `DOPPLER EFFECT`, `SIMPLE HARMONIC MOTION`, `DESTRUCTIVE INTERFERENCE`, `ELECTROMAGNETIC SPECTRUM`.

The part openers' own names are **not in the set** — `GENERAL CONCEPTS`, `KINEMATICS AND DYNAMICS`,
`DENSITY AND VOLUME`, `WORK AND ENERGY`, `WAVE MOTION AND OSCILLATION`, `LIGHT AND ELECTROMAGNETISM` — because
those section names are never printed as a run-in title anywhere in the book. They appear on the **contents
page** (p4, `GENERAL CONCEPTS`, `Frame of Reference..... 3`) and in the part opener, and nowhere else, so the
run-in scan cannot see them.

**Two further bounds, measured the same day and rejected:**

| Bound | Measured | Why it fails |
| --- | --- | --- |
| A closed-class ending | 714 of 829 read as "complete" | `KINEMATICS AND PARTICLE`, `AMERICA AND CHINA: FRAME`, `ASTRONOMY AND RELATIVE`, `METHODS OF DETERMINING` end on a **content** word and are the first half of a wrapped name |
| The next line continues it | not computable without the key | `KINEMATICS AND PARTICLE` / `DYNAMICS` continues; `FRAME OF REFERENCE` / `KINEMATICS AND DYNAMICS` does not — and telling them apart needs the name set |

**So the promotion is filed, not done.** `00318` in `00_Pending/` carries it, with the key that does exist: the
book's own **contents page**. `analysis.json` measures `outline: 0` and `page_headings: 0` on this book, so
nothing reads p4 structurally today, and `00293` — the assembly — is where the aggregated edition has the
outline to level a part's section list against.

## Completion (2026-12-16)

**The three named residues are at zero on the book they were measured on**, deterministically, with no model
call:

| residue | before | after |
| --- | --- | --- |
| 1. The page-seam wedge | 115 | **0** |
| 2. The marker lines | 3 | **0** |
| 3. The run-in head strings | 13 | 11 — **step 3 filed as `00318`** |

And the reader's mid-sentence chunks, which arrived mid-task: **66 → 44** chunks open lowercase, and the three
named (`00015`, `00022`, `00023`) all open on a complete sentence. `crates/chunk/src/captions.rs` is new, one
concern, and `crates/chunk/src/seam.rs` carries the seam.

**How to verify:**

```bash
DATA_CRUNCHER_PDFIUM=… ./target/release/crunch --chunk "input/Science of Everyday Things - Volume 2 - Real-Life Physics.pdf" --output <dir>
python3 -I /tmp/cruncher-00315-scripts/residues.py <dir>   # seam_wedge 0, marker_lines 0
python3 -I /tmp/cruncher-00315-scripts/edges.py <dir>      # 44 chunks opening lowercase
```

The `00312` figures hold: **357** chunks, **147** plates, `PAGE BREAK` / `Unstructured` / `title_generated` /
the per-chunk disclosure all **0**, bad names **0**, `## D` **0**, `## headings` **841**. `cargo test
--workspace` **661 passed, 0 failed**, clippy clean at both roots under `-D warnings`.

**What is left, and where it went.** The verification line asks for wedge **0** on *every* chunk, and it is met
on three books and not on two — *Science of Everyday Things* **0**, Sacred Geometry **0**, Spinoza **1**, Netter
**732**, Britannica **204**. Netter's are **columns**, not split words (`UltrasoundProfessor of Clinical
Anatomy`, `Acetabulum Acromion Clavicle`, `ForeheadEyeHead Nose Face Cheek Mouth Chin`), and the signal for
them — the line's left edge, `LineFacts.x` — is available rather than invented, so **`00319`** carries it. Step
3's key was measured and is not there: **16** of **829** all-capital lines match one of the **694** de-spaced
run-in titles, and the part openers' own names are not in the set, so **`00318`** carries the promotion on the
book's contents page.

## Notes

- **Where the deterministic limit actually is:** meaning, not arithmetic. Which of two candidate joins is right
  when the seam is ambiguous, whether a caption belongs to the figure beside it (`00290`, vision), and whether
  a generated title is apt (the model's leg) are the editorial passes — the goal reserved exactly one LLM call
  per chunk for those, and this task spends none.
- Related: `00312` (the prose route and its recorded residues), `00311` (the reader's visual review over these
  chunks), `00288_figures…` (where residue 3 was first recorded).