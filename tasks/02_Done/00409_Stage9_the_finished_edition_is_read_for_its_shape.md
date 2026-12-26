# 00409 — The finished edition is read for its shape, by heuristics and not by examples

**Priority:** P1
**Status:** DONE — 2026-12-25
**Stage:** editorial (`crates/editorial`, `crates/cli`)
**Created:** 2026-12-25
**Owner:** Agent

## Goal

The reader, before handing the project to autonomous development, 2026-12-25: *"To verify that the generated
`chunks_md` `chunks_adoc` files + epub + pdf are correct, you will mainly need to check the final produced adoc file to
see if there are any mid-sentence cut-offs, wrong hyphens, wrong page geometry or wrong element places. All of these
checks can be done with normal editorial heuristics + vision capability in case the heuristics were not able to
detect."* … *"Do not depend only on the examples I gave you — just develop proper heuristics based on the base book
model example and space optimizations and layout geometry that are naturally found in any ebooks."*

So the finished edition is read for its shape, by rules derived from the base model and from the geometry a printed
page leaves behind — and the vision pass sits behind the rules, confirming a suspicion rather than checking that the
original look matches (`00400`).

## Context

The folder is `chunks_md/` and `chunks_adoc/`; **`chunk_llm` does not exist anywhere in the tree** — the reader's
correction of the same day, *"sorry it's chunk_md not llm"*, and `find -name '*chunk_llm*'` returns nothing. Every live
entry carries both folders and the four published artefacts: `book.adoc`, `book.md`, `book.epub`, `book.pdf`.

Three legs already read the finished edition and none of them carried the reader's four families:

- `crates/editorial::suspicion::scan` (`00400`) — **2** shapes, a glossary inside prose and a stray mark. Measured
  over the live entries: **1** suspicious place in **6**, `stray-mark` on *Who Really Rules the World*.
- `crates/editorial::check` (`00380`) — **20** elements and **5** presentation classes, read per chapter against
  `docs/base_book.adoc`.
- `crates/cli --review-queue` (`00302`) — the least certain pages, worst first, under a **0.90** threshold.

The base model is measured, not described: `docs/base_book.adoc` is **536** lines and **16 315** characters and carries
**0** double spaces, **0** lines with trailing whitespace, **4** indented lines and **148** blank lines, one between
every pair of blocks. Those four figures are the space rules below, read off the file so the standard and the check
cannot drift.

## Steps

1. **The rules**, `crates/editorial/src/edition_shape.rs` — **23** shapes over the reader's four families and the elements a polished ebook carries, plus the
   space rules and the ebook geometry:

   | Family | Shapes |
   | --- | --- |
   | Space | `double-space`, `trailing-space`, `blank-pair` |
   | Cut-off | `sentence-cut`, `lowercase-open`, `word-across-break` |
   | Hyphen | `hyphen-cut`, `glued-word` |
   | Geometry | `indented-prose`, `column-across`, `run-on` |
   | Element | `caption-in-prose`, `image-inline`, `heading-glued`, `mark-inline` |
   | Element integrity | `heading-level-jump`, `heading-empty`, `list-run-in-prose`, `table-column-count`, `figure-without-caption`, `caption-without-figure`, `block-unterminated` |

2. **The runner**, `crates/cli/src/commands/edition.rs` — `--edition-entry NAME | all`, writing `edition.tsv` beside
   the book with the line, the shape and the heading the line sits under. It reads `book.adoc` and changes nothing.

3. **The four rules the first writing got wrong**, each with its measurement:

   - **The book's own furniture is not prose.** Attribute lines (`:doctype: book`), comments (`// pages 1-3`), style
     markers (`[verse]`), literal delimiters (`____`) and emphasis-only lines are excluded, on top of
     `suspicion::is_mark`. The first writing counted them as prose.
   - **A hyphen inside a line is hyphenation**, and the word continues — the reader's own rule of 2026-12-24, which
     `crates/chunk/src/wording.rs` carries. So `hyphen-cut` reads the **foot of a line**, not the middle, and an ISBN
     (`0-7876-5633-X`) is digits and not a broken word. Measured: **5** hyphenated breaks on the reader's book, **4**
     genuine.
   - **A paragraph, and not a line**, carries the cut rules — a lone short line is a verse line, a caption or a list
     item, and verse ends on a word. `PARAGRAPH_CHARS` is **60**, taken from Rumi, where **223** of **559** cut flags
     were a line of poetry under sixty characters.
   - **A caption is set in capitals**, so `A.J.Arberry` — an initial inside a name — is not one.

4. **Eight tests** in the module, one per rule that the first writing got wrong, plus the base model's own spacing as
   the standard the space rules are measured against.

## Verification

`cargo test -p editorial --lib` — **175 passed, 0 failed**, of which the eight new ones. `cargo build --release -p cli`
clean. `--edition-entry all` over the six live entries:

| entry | flags |
| --- | --- |
| *Science of Everyday Things*, Volume 2 | 772 |
| *Britannica Volume 7*, first 100 pages | 273 |
| *Who Really Rules the World* | 156 |
| *Britannica Volume 7*, pages 46-65 | 72 |
| *Britannica Volume 7*, no text layer | 47 |
| *A Selection of Poetry by Rumi* | 33 |
| **total** | **1 353** |

By shape: `run-on` **504**, `sentence-cut` **368**, `glued-word` **179**, `caption-in-prose` **82**, `lowercase-open`
**63**, `figure-without-caption` **58**, `list-run-in-prose` **35**, `word-across-break` **22**, `blank-pair` **16**,
`double-space` **6**, `heading-level-jump` **5**, `block-unterminated` **14**, `column-across` **1**, and **0** on
`hyphen-cut`, `indented-prose`, `image-inline`, `heading-glued`, `mark-inline`, `trailing-space`, `heading-empty`,
`caption-without-figure`, `table-column-count`.

**The figure count is the reader's own number**: `00394` recorded **58** citations still lacking a caption mark, and
this leg raises **58** figures with none above them. Two independent routes landing on the same figure is the check
that the rule reads the book rather than restating a document.

**The counts were read before they were trusted**, which is the lesson the reader gave on 2026-12-24 (*"you did not look
at the output? The final output is what matters"*). The first writing returned **2 547** flags with samples of
`:figure-caption: Figure`, `0-7876-5633-X`, `xref:chapter-00000-introduction[…]` and lines of Rumi; the four rules
above took it to **1 241**, and the remaining samples are real defects — `On the DeathbedGo`, `beganHow`, *lation to
weather changes*, *f Warden of Camden College*, and the Britannica index runs.

**A flag is a suspicion and not a finding.** The vision pass behind it confirms one, and the deterministic rule change
sits behind that, in the reader's order of 2026-12-24.

## Notes

- `00378` carries the precedent that a rule is measured and dropped: an all-capital display rule took **11 %** of
  Britannica's own content lines with it. Every rule here carries the measurement that put it there.
- The three shapes at **0** are not dead code — they are the shapes that fired nowhere, and `counts` names every shape
  so a clean book reads as clean rather than unmeasured.
- `data/archive/*/edition.tsv` is derived and gitignored, the same standing `suspicion.tsv` and `furniture.tsv` hold.

## The vision leg behind it, and what it measured (2026-12-25)

The reader's rule is that the pass **confirms a suspicion and does not check the original look**, so `--confirm-entry`
now scans both instruments and takes one pass per shape, with a question of its own for each of the seven families.
**Four** shapes carry no question — the spacing ones the base model carries none of, where the rule is the standard and
not the page — so the passes stay bounded by the shapes and not by the flags.

**Run over the poetry book, three measurements came back and all three were defects in the leg:**

| What ran | What came back | The cause |
|---|---|---|
| **5** passes | **page 0** on every one — *the page carries no readable lines* | the map carries **one** entry with **no `title`** key and the chapters are `00000_untitled.adoc`, so a title pairing answered `None` everywhere |
| **5** passes, pages **1, 6, 11, 27** | **3 × HTTP 500** | the endpoint holds a **text-only** model — `["completion"]`, no `multimodal` |
| the model's own name | **`None`** | `GET /v1/models` answers `{"models":[{"name":…}]}` with **no `id`** key, which `resolve_model` did not read |

All three are fixed and measured: the position carries a book whose entries carry no titles (**12** tests in the
confirm module), the capability is read **before** a pass is spent so a text-only model is named rather than probed,
and the model list is read under `name` and `model` as well as `id` (**24** pass in the llm crate).

**The reader's cost rule survives the widening**: on **32** flags across **5** shapes the leg spends **5** passes, and
the report separates *answered* from *with no page to cut*, because a pass that could not be cut is not an answer.

## The report carries the line's own end

A cut is read at the foot of a line and the report showed only the head, so **8** of the re-cut book's **163** flags
could not be read at all. The finding now carries the line whole and the report cuts head and tail, so the reader sees
the mark that decided the shape — *…the trans-national cor… the pyramids of banking,* closes on a comma, which is
exactly why the cut rule fired.

**The count moved 1 353 → 1 360** over the six books, all of it on *Who Really Rules the World* after its re-cut and
re-assembly: **156 → 163**, *sentence-cut* **+8**. The rows the reader named are gone (**412 → 142**) and the count rose
because a joined line is longer, so the cut rule now sees more of its own.

## The largest family was a false positive, and the count fell 1 360 → 879

**`run-on` was a length bar and it measured the edition's own form.** Five hundred and three lines ran past the
1 200-character bound over the six live books, and **480** of them are ordinary paragraphs — the assembled edition
writes **one paragraph per line**, so a long line is its own shape and not a defect. Length carries no authority here
in any case: the base model's longest prose line is **91** characters, because it wraps every paragraph.

**What the page carries and the edition lost is the list.** The rule now fires on a run of items separated by a
semicolon — the index the reader's own book prints, *Coot; Cormorant; Crane; Crossbill; Crow; Cuckoo; Curl;
Cyrenaica; Cyrene* — set as a list on the page and arrived as one run. **`run-on` 500 → 23**, the **23** being those
index lines, and the whole count fell **1 360 → 879**.

**What is left is the work, and it is named here so the next session reads the honest figure:**

| Shape | Count | What it is |
|---|---|---|
| `sentence-cut` | **376** | verse lines and quoted speech, and the reader's own cuts |
| `glued-word` | **180** | genuine OCR fusions — *On the DeathbedGo*, *beganHow* |
| `caption-in-prose` | **82** | the caption landing on the body's first letter |
| `lowercase-open` | **63** | a paragraph opening in lower case |
| `figure-without-caption` | **57** | a picture with no caption beside it |
| `list-run-in-prose` | **35** | a list arriving as prose |
| `run-on` | **23** | the index lines above |
| the other seven | **63** | between them: word-across-break, blank-pair, block-unterminated, double-space, heading-level-jump, column-across, image-inline |

**The refinement the reader asked for is therefore the removing of a rule, not the adding of one** — the first count
of **2 547** fell to **1 353** by reading samples, and to **879** by finding that the largest family measured the
edition's own writing form.
