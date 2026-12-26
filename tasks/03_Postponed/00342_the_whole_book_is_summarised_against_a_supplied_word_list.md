# The Whole Book Is Summarised Against a Supplied Word List

**Priority:** 00342
**Status:** POSTPONED — 2026-12-19, by the reader: *"this task is postponed and it's not a concern right now, only
complete writing the task."* The file is complete as filed.
**Precondition:** the word list itself. The reader is copying the dictionary's raw data, with its lists, into
`dictionary/` — and neither a `Dictionaries/` folder nor a `README_vocab_lists.md` exists on this machine, measured:
a name search over the tree and a content search for `vocab_lists` / `README_vocab` across markdown, Rust, text,
Python and JSON all returned nothing. `dictionary/` is gitignored, so a fresh clone and every worktree carry none of
it. When the lists land, this moves back to `00_Pending/` with status TO_DO.
**Stage:** summarize
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**One whole-book summary written inside a vocabulary the developer supplies** — a list of 2 000 words, 3 000 words or
another band — so the edition a reader opens and a model reads is bounded by words already in the band.

## Context

**The reader, 2026-12-19:**

> *"I want you to create a new feature request task that allows cruncher app to summarize the entire book based on
> specific dictionary of words that will be provided by the developer which exist on this file under Dictionaries
> folder: README_vocab_lists.md, depending on the level of abstraction required by the user 2k words, 3k words,
> etc."*

**The folder and the file, measured 2026-12-19 — the premise does not hold yet.** No `Dictionaries/` folder and no
`README_vocab_lists.md` exist anywhere in the repository: a name search over the tree and a content search for
`vocab_lists` / `README_vocab` across `*.md`, `*.rs`, `*.txt`, `*.py`, `*.json` both returned **nothing**. What exists
is **`dictionary/`** — singular — and it is in the **main checkout only**, gitignored (`.gitignore:149`), so a fresh
clone and every worktree carry none of it:

| What | Figure |
| --- | --- |
| `dictionary/Oxford Advanced Learners Dictionary.json` | **131 811 055** bytes, **78 071** entries |
| `dictionary/OALD8_audio/oald8_audio.json` | **35 571 543** bytes (**9 303 897** gzipped) |
| `README_vocab_lists.md` | **not found** |

**The dictionary carries no level, so a band cannot be read out of it.** Scanned for `"level":`, `"cefr"`,
`"frequency"`, `"oxford"`, `"star"`, `"band"` and `"thres"` keys across the 131 MB file: **no match for any of the
seven**. An entry carries `headword`, `pronunciation`, `pos`, `inflections`, `etymology`, `images`, `blocks`. So the
2k/3k band has to be **supplied** — which is what the request says — and step 1 is where the file lands.

**The bound-file rule already exists, and this would be its third use.** `ui/src/dictionary.rs` binds
`DATA_CRUNCHER_DICTIONARY` and answers **503 naming the variable** when it is unbound; the same discipline is
`DATA_CRUNCHER_PDFIUM` and `DATA_CRUNCHER_LAYOUT_MODEL` (task `00282`). A vocabulary file is bound the same way and
says the same thing when it is missing — it never degrades into an empty list that summarises everything.

**The book's own vocabulary is already counted, and the coverage figure comes from it.**
`crates/chunk/src/tags.rs` (task `00339` step 4) counts every term's pages and repetitions with the book's own
furniture taken out first: **365 pages read, 364 carrying prose, 10 117 distinct subject terms**, and a floor table —
2 pages gives **4 698** terms, 3 gives **3 206**, 4 gives **2 458**, 5 gives **1 921**, **6 gives 1 583**. A supplied
2 000-word or 3 000-word list is measured against that table: how much of the book's own repeated vocabulary a band
covers, and how much of the book a summary can therefore carry. That is the check that keeps the feature a measured
number and not a claim.

**Two readings of "level of abstraction", and both are recorded here.** (a) **A controlled vocabulary** — the summary
is written using only words inside the supplied list, and 2k/3k is the size of that list, a graded edition. (b) **A
word budget** — the summary is 2 000 or 3 000 words long. The request's wording (*"based on specific dictionary of
words … depending on the level of abstraction"*) reads as (a), and (a) is what a word list is for; but the two produce
different artefacts, so step 1 puts the choice to the reader before any code is written.

**`Objectives.md` item 7 binds the summary itself**: *"The summary is grounded, not written. Produced by the local
model from the document's own text; nothing substitutes a programmatic stand-in for a summary or an answer."* A
vocabulary band therefore bounds **what the model may write in**, and does not turn the summary into a word filter.

**It lands beside the two books `00341` already writes.** `00341` produces one AsciiDoc book for the reader and one
markdown book for the model, at the entry root, both gitignored as derived output (`.gitignore:62-66`). Whether a
vocabulary-bounded summary is a **third rendering of the same blocks** or a **new artefact beside them** decides
whether it is ignored like the other two or shipped, and that is a decision of `00341`'s, not this one's.

## Steps

1. **Put the choice to the reader, and land the file.** Where `README_vocab_lists.md` lives — a `Dictionaries/` folder
   at the repository root, or inside the gitignored `dictionary/` — what one band looks like, and whether the request
   means reading (a) or (b) above. The list is the developer's, so it is not invented here.
2. **Bind it.** `DATA_CRUNCHER_VOCABULARY`, unbound meaning the run says which variable would have prevented it and
   **stops** (`00282`'s rule), rather than summarising against nothing.
3. **Report the coverage** of the supplied band against the book's own vocabulary — how many of the book's repeated
   terms the band carries, at each floor of `crates/chunk/src/tags.rs`, before any request is made.
4. **Write the summary inside the band**, one request per chapter on the resident model, and **mark every sentence
   that leaves the band** rather than passing it off as inside it.
5. **Expose the level in the app** as a choice the reader makes before the run, with the run's cost stated
   beforehand (`Objectives.md` → *The one drawback*), and give the command its flag name in this step rather than here.
6. **Record the measurement** over the carried books: coverage, words outside the band, and the cost in seconds.

## Verification

- A supplied band produces **one** whole-book summary and **every word of it is inside the band** — counted over the
  artefact, not asserted.
- The coverage figure is reported against the book's own vocabulary table, so a band's reach over a book is a number
  beside it and not an impression.
- The command exists, and with the list unbound it **names the variable and stops** rather than answering with an
  unbounded summary.
- `cargo test --workspace --no-fail-fast` passes and clippy is clean at **both** roots.

## Notes

- **One model is resident at a time** (`Objectives.md`), so a run at several bands is a queue and not a sweep — the
  cost table in `04_Recurring/_Recurring.md` is where the measured per-book figures go.
- `00316_speed_reading_runs_a_paragraph_at_a_time.md` is the closest pending neighbour: both are one bounded pass over
  the whole book, and the two should not each invent a runner.
- The dictionary is a **lookup, not a vocabulary** — 78 071 headwords with no level field — so it cannot supply a band
  by itself, and `00313`'s route stays a single-word popup.
- A band smaller than the book's own repeated vocabulary will necessarily leave terms out; the measure is how many,
  and which pages they fall on, so the reader can see what the summary cannot carry.
