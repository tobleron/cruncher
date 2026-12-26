# 00381 — The words are spell-checked against one word list

**Priority:** 00381
**Status:** TO_DO — steps 1–5 are built and measured over three books; the reader's in-progress file is `00379`
**Stage:** 9 — editorial (`crates/editorial`, carried by `crates/cli`)
**Created:** 2026-12-21
**Owner:** Agent

## Goal

Spell-check the restored chapters against a single flat word list built from the machine's dictionaries and
Wiktionary, correcting a misspelling only where the word is in the document's own language.

## Context

The reader's answer, 2026-12-21 (question 6): *"Select the biggest dictionary json file that has the most words as a
measure of spell checking BUT before chosing that dictionary file compare between them so that I can choose which one
to use. Side note: mispelling can only be fixed if it is in the original language of the document, if it's in a
different language it is not fixed, and if a word is rather slang but not mispelling that should be put in
consideration such as (hodl instead of hold, a term used by crypto fans), so in this case research online if there is a
dictionary for slang words that we can acquire just in case."*

The comparison was run and put back to the reader, who chose **the machine set plus Wiktionary** and asked how the
machine set would be used: *"Will you aggregate them all into a single json or what?"*

**Measured, on the same 70 chapters of the three books (21 664 distinct words):**

| Source | Words | Knows the books' words |
| --- | --- | --- |
| Machine dictionaries + Wiktionary | **768 249** | **82.3%** |
| All machine dictionaries together | 318 041 | 78.0% |
| Wiktionary (downloaded, 9 MB) | 532 324 | 65.7% |
| Longman (LDOCE5) | 93 255 | 67.5% |
| Oxford Advanced Learner's, compact | 101 330 | 66.8% |
| Open English WordNet — the single biggest file | 220 996 | 63.5% |
| Webster's 1913 | 102 217 | 45.0% |
| WordWeb 10 | 51 306 | 42.1% |

**The biggest file is not the best list.** Open English WordNet carries headwords only, so against it every plural
reads as a misspelling — *waves*, *molecules*, *states*, *objects*, *particles* are its blind spots. The learner
dictionaries carry inflected forms and outscore it with a third of the words.

**The aggregation is measured, not assumed:** one flat list, one word per line, **768 249** words, **9.0 MB**, built
in **3.4 s**, with **25.2%** of the words held by more than one source. The check reads the flat list and never the
**5.4 GB** of source JSON under `data/dictionary/` (gitignored, `.gitignore` line 149).

**Slang, researched:** the `slangs` npm package holds **224** British slang words and does **not** know *hodl*;
Wiktionary knows *hodl*, *fomo*, *yolo*, *meh*, *emoji*, *selfie*. So Wiktionary carries the slang rule and the slang
package adds nothing.

**Question 8:** *"Left as printed but we need to test if a model pass (asking gemma would help if anything)."* A word
no dictionary knows is left as written and named in a row; the model pass over the blind spot is tested and reported.

## Step 1, built and measured 2026-12-21 — the aggregation the reader asked for

`crates/editorial/src/spelling.rs` reads every source under a `refined_output_json` folder once and writes one flat
list; `--wordlist [DIR]` runs it, defaulting to the project's own `data/dictionary/`.

**Measured, on this machine:** **225** sources, **764 433** words, **8.9 MB**, in **23 s** wall — against the
**768 249** the prototype measured, **0.5%** apart, the difference being the two extra renderings of the same
dictionaries the walk picks up.

**The list was verified against the books, and the number reproduces:** **82.2%** of the three books' **21 660**
distinct words are known, against the **82.3%** the prototype reported. Every word the reader named is in it —
*hodl*, *fomo*, *yolo*, *deja*, *meh*, *emoji*, *selfie*.

**Two shapes are read**, because the sources do not share one: the dictionary shape (a headword and the inflected
forms under it) and a bare list of words, which is what Wiktionary ships. Wiktionary was placed under
`data/dictionary/data/wiktionary/refined_output_json/`, inside the gitignored tree, so the walk finds it and a clone
rebuilds the list from its own sources.

**The first build was wrong and the measurement caught it.** Stopping at a source folder's own level read **10**
sources and **646 252** words, missing the open English WordNet's letter-by-letter files — `lookup/a.json` …
`lookup/z.json`. Recursing to any depth takes **225** sources, and the test now covers a file nested inside a source.

## Step 2, built 2026-12-21 — which source holds a word

`crates/editorial/src/spelling.rs` carries a **standing** per source, read from the folder the source sits in, and
`build_split` keeps two sets: every word, and the part a **current** English dictionary holds.

**Measured:** **764 433** words in the whole list and **302 148** held by a current dictionary. The two are written as
`data/dictionary/wordlist.txt` and `data/dictionary/wordlist-current.txt`, both derived.

**Why the second set exists.** Wiktionary ships **532 324** words as a bare array with **no language field at all** —
measured on its own file — so it cannot say which of its words belong to the book's language, and an **1828**
dictionary is not a modern spelling to correct against.

## Step 3, measured 2026-12-21 — the book's own language, from the book

The language rule is read from **the book's own spelling** and not from a dictionary. `spellcheck::frequency` counts
every word of an entry's chapters once, and a word is corrected only where the book prints the suggested form **five
times over** the misspelling.

| Book | Distinct words the book prints | Rows |
| --- | --- | --- |
| *Science of Everyday Things* | **11 763** | 3 273 |
| *Britannica Volume 7*, first 100 pages | **14 999** | 3 207 |

**The five tests, and what each one retired** (both books together):

| Test | Rows it accounts for |
| --- | --- |
| Plain letters — an accent is another language | 2 515 |
| Not a name — every occurrence capitalised | 2 168 |
| A current dictionary holds the form | 4 094 with no form within two edits |
| The book prints the form five times over | the rest, and the Latin |
| The form is at least three letters | 55 — *pv* → *p*, *sg* → *s* |

**The two examples that decided it:** *muove* ×1 against *move* ×187 and *shouldn* ×1 against *should* ×70 are typos and
are corrected; *australis* ×14 against *australia* ×11 are two usages and the Latin is left as printed.

## Step 4, built and measured 2026-12-21 — `spelling.tsv`

One row per word the list does not know: `chapter, word, count, class, nearest, verdict, suggested`. Every verdict is
named — `correctable`, `glued words`, `two words run together`, `the book's notation`, `no form within two edits`,
`left as printed` — the standard the reader set for the check of 2026-12-21: *"It should be a named defect."*

## Step 5, run 2026-12-21 — the corrections, and the defect they exposed

| Book | Chapters written | Words corrected | Held apart | Left as printed |
| --- | --- | --- | --- | --- |
| *Science of Everyday Things* | 29 | **9** | **321** | 2 943 |
| *Britannica Volume 7* | 3 | **31** | **61** | 3 115 |
| *Who Really Rules The World* | 8 | **2** | **12** | 588 |

**Idempotent, measured:** a second run over the physics book writes nothing, and the check's rows fall **3 273 → 2 943**
with every correctable row gone. The presentation check is unchanged at **235** named rows, all absences.

**The defect the first version of the rule had, and the measurement that caught it.** It corrected *australis* to
*australia* — Latin, and the reader's own example of a language to leave — and *soundof* to *sound*, which takes a word
out of the book. Two changes followed, both measured:

- **A word that is two words run together is held apart, not shortened** — *harmonicmotion* → *harmonic motion*,
  *kineticenergy* → *kinetic energy*, *churchof* → *church of*.
- **The split is gated on the book's own use.** Without the gate **1 075** rows in the physics book split, because the
  Latin endings *is*, *es* and *at* are English words: *xref* → *x ref*, *pendula* → *pen dula*, *minpet* → *min pet*.
  With both halves required to be current words the book itself uses, it is **277** rows, and the sample is clean:
  *harmonic motion*, *kinetic energy*, *potential energy*, *molecular dynamics*, *inertial frame*, *brownian motion*.

**The bottleneck, named.** Two Latin forms still split in the encyclopedia — *consulat* → *consul at* and *minoris* →
*minor is*, **2** rows of **53** — because their tails are English words the book prints. Nothing deterministic
separates a Latin ablative from an English word without a Latin dictionary, so these are left and reported.

## Step 6 — the shape the reader took, 2026-12-22

The reader's answer of 2026-12-21: *"Left as printed but we need to test if a model pass (asking gemma would help if
anything)."* The pass was held until the reader asked for it, by the standing rule that a costed run waits for the
reader; on 2026-12-22 the reader asked, and took it **over distinct words, on the biggest book first**.

**The figure filed here is stale, and the re-measurement is below it.** The **4 094** rows were counted before this
round's re-cut and spelling run. Measured on 2026-12-22, over the four books' `spelling.tsv`, the class *no form
within two edits* carries **1 112 rows and 991 distinct words** — the fall is the re-cut and the re-run landing, not a
narrower reading:

| Book | Rows | Distinct words |
| --- | --- | --- |
| *Science of Everyday Things* | **674** | **555** |
| *Britannica Volume 7*, first hundred | **368** | **366** |
| *Who Really Rules the World* | **60** | **60** |
| *A Selection of Poetry by Rumi* | **10** | **10** |
| **All four** | **1 112** | **991** |

**Distinct words and not rows, because a row is a word in one chapter.** The same word printed in twenty chapters is
twenty rows and one reading, and a pass over rows can give one word two different answers in two chapters. The
biggest book carries **555** distinct words, so that is the book the pass runs on first.

**What the pass costs is measured, not assumed.** `--spelling-entry` itself is deterministic and runs in **1.3 s** on
the poetry book — no model in it — so the pass is a new leg and not a slower one. The endpoint's own rates, read from
its metrics on 2026-12-22: prompt reading **249 tokens a second**, generation **17.8 tokens a second**, with
**1** request processing and **1** deferred, which is the single slot the two repair runs contend for. A verdict is a
short answer, so 555 readings at that rate are minutes of generation and not hours — the figure this file carried for
the repair leg (**2.20 h** for **246** lines) belongs to a *vision* call carrying a page picture, and does not price
this one.

**The reader's answer of 2026-12-22, in full:** *"Build it over distinct words, on the biggest book first."*

## The assembled books after the run

| Book | Lines | Characters | Held lines | Double spaces |
| --- | --- | --- | --- | --- |
| *Science of Everyday Things* | **8 872** | **1 266 124** | **215** | **0** |
| *Britannica Volume 7* | **2 406** | **757 631** | — | **0** |

**The derived copies are a second rendering and were not re-cut.** `llm/*.md` is written at ingest, so the words the
spelling leg corrected reach `book.adoc` and `book.md` and not the derived markdown; `--recut-entry` re-derives the
chapters from the extraction and would undo the restoration passes, so it is not run here. Recorded rather than smoothed.

## Steps

1. Build the flat word list in Rust — one module that reads every source once and writes the list — so the artefact
   is reproducible and no interpreter is in the pipeline. — **done, 764 433 words**
2. Keep, per word, which source holds it, because the language rule needs it: a word held only by an old dictionary is
   not a modern English spelling to correct against. — **done, 302 148 of 764 433 current**
3. Measure the document's own language per entry, from the book's own words, and hold the correction to that language. —
   **done, measured as the book's own spelling, five times over**
4. Spell-check each chapter against the list; write `spelling.tsv`, one row per candidate misspelling naming the word,
   the chapter, the count and the suggested form. — **done, 3 273 and 3 207 rows, every verdict named**
5. Correct only where the word is in the document's own language and the dictionary holds a form; leave every other
   language, and every slang word, as written. — **done over three books; idempotent**
6. Test the model pass over the blind spot on one book and report whether it improves anything. — **shaped by the
   reader, 2026-12-22: distinct words, biggest book first, 555 on *Science of Everyday Things*; not run**

## Verification

- The flat list is built by the pipeline and its size and word count are reported as measured.
- Every correction lands on a word in the document's own language; a non-English word is left, and so is slang.
- `spelling.tsv` names every candidate with its chapter and count, and the blind spot is reported rather than silent.
- No regression on the two clean books: their chapters lose no word to the check.
- The model pass over the blind spot is run over **distinct words** — one reading per word, carrying to every chapter
  that prints it — on the biggest book first, and reported with its outcome counts.

## Notes

**The rule is the reader's and not the tool's.** A dictionary knows lemmas, and a book is full of inflections, so the
first version of any spelling leg flags every plural. The measure that caught it was run against the three books
before the choice was put to the reader, and it is the reason the chosen source is a union and not the biggest file.

## The list is one word a line — 2026-12-21, the reader mid-turn

**The reader:** *"word list under dictionary is highly polluted and has some repeated words. It's not cleanly
extracted. Shouldn't the word list typically have only a single word on each line without any symbols and without
spaces?"*

**Measured over the list the sources produced, before the test was written:**

| What a line is | Lines | Share |
| --- | --- | --- |
| one word, letters only | 630 986 | **82.5%** |
| more than one word | 113 401 | **14.8%** |
| one word with a hyphen or an apostrophe | 16 949 | **2.2%** |
| a symbol or a digit | 3 098 | **0.4%** |

**The reader is right, and the list is rebuilt on the test.** `$100 a throw`, `'babe' didrikson` and
`&nbsp;rnrn    no results found.` are entries the sources carry whole — a price, a proper name, an HTML fragment — and
Webster's own inflection stems `-ate1`, `-ing2`, `-ly1` are not words either. A list that answers *is this word known*
cannot read a phrase, so every line that is not one word is left out at build time.

**The one departure from the reader's wording, and its cost.** The hyphen and the apostrophe stay. The books print
`don't`, `o'clock` and `well-known`, so a list without them names a real word as a misspelling — **16 949** lines would
have gone, more than the pollution carries.

**Measured after:** **764 434 → 647 144** words, **302 149 → 184 860** in the current half, **12.3 s** to rebuild.
Every line is one word: **0** duplicates, **0** carrying a space, **0** empty, and **15 872** carrying a non-letter —
**15 806** joined by a hyphen or an apostrophe and **66** accented or non-Latin.

**The repetitions the reader saw are not duplicates.** The list is a set, so a word enters once; what looked repeated
is Wiktionary's own inflections — `aaa`, `aaaa`, `aaaai`, `aaaanz` — which are distinct entries and are words by the
test above.

## The reader's reversal, 2026-12-21 — a mark and a footnote, not a correction

**The reader:** *"what if the original word is mispelled by the author and the dictionary detected it was mispelled,
would it be better to highlight that word in the adoc book and in the footer put the expected spelling? This way we
guarantee honesty to the original while also informing the reader."*

**Two decisions taken, both against the correction rule this task built:**

1. **The word stays as printed, marked, and the footnote carries the book's own count** — not the dictionary's guess.
   The rule does not trust a dictionary alone; it fires only when the book itself prints the suggested form five times
   over, so the footnote says what the rule actually used and the reader's own eyes stay the check.
2. **The fused words are held, not marked and not noted** (task `00383`). The reader, asked whether they are a parsing
   problem: *"glued words are probably a parsing problem right? Why would the book include glued words? The rule for
   that should not apply UNLESS it was intentionally glued by the author."* Measured on *Encyclopedia Britannica*: the
   edition carries `churchof St Irene` where the page prints *the church of St Irene*, `the attorneygeneral by
   information` where it prints *the attorney general*, `bishopof Bristol` and `Conway,returning`. Every one is a
   fusion the reading made. **`awr` and `rbr` are worse** — scan noise, not words, and the rule offered `a r` and `r r`
   as their corrections.

**So the correction half is superseded.** The mark replaces it, and the **395** words held apart across the four books
stay exactly as printed until `00383` gives them back.

**What a footnote would carry, measured:** **42** misspellings over the four books — the verdicts the rule is sure of.
Everything else is already left as printed: **5 547** rows, of which **1 111** have no form within two edits and carry
no note, because a note there is the rule admitting it cannot judge.

**The cost, written down rather than smoothed.** AsciiDoc has a footnote and CommonMark has none, and the rule is that
both renderings carry the same words — so the markdown copy carries it inline as a parenthetical, and the two editions
differ in layout where they differ here.

