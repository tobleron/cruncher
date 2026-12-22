# The Language Is Detected Over The Whole Document And The Arabic Pair Is Excluded

**Priority:** 00358
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00361`. 2026-12-19, filed by the audit `00352`: the decision had no task and no recorded result.
**Stage:** extract
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00361_Stage2_extract_the_reading_leg_repairs_the_scan_names_the_language_and_settles_the_disagreement.md` (`00361`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**A book's main language is detected over the whole document**, a minority of foreign words never decides it, every
foreign word survives as written, and the two Arabic books are out of the library.

## Context

**The reader, 2026-12-19:**

> *"Every document language should be detected and the singled out few words that are not english would not determine
> the main language of the document but they are preserved for original author intended meaning accuracy. Also the main
> language for the ebooks are detected because cruncher for now is specalized in English language, other languages are
> not supported now and it should be clear."*

And: **the two Arabic books are excluded from the library.**

**Measured, and the gap.** `00285` is DONE (2026-12-15) at the **script-count** level over two corpora — *"Steps 1–2 are
script counts over the two corpora; step 3 is the same work in two files of `input/`"* — which is a different
measurement from a language decided over a whole book. And **no entry in the archive records a language**: `language`
appears in the `map.yaml` files only as a **tag value**, and the **18** live entries in this checkout carry no language
field at all. So the decision has no recorded result to build on.

**What the reader's rule adds over `00285`.** Detection over the whole document rather than a count of scripts; a
minority of foreign words **not** deciding the language; the specialisation stated — English for now, other languages
detected and preserved and not supported; and the exclusion of the pair.

## Steps

1. **Detect over the whole document** and record the result in the entry, so the claim has a field to point at.
2. **Weight it so a minority does not decide it** — the reader's rule, and the case it exists for is a book with a
   quoted foreign passage.
3. **Preserve every foreign word as written**, which `00285` already does at the editorial pass.
4. **Name the two Arabic books and exclude them from the library**, measured on the listing rather than asserted.

## Verification

- **Every live entry carries a detected language**, and the count is reported over the **18** entries in this checkout
  — the figure measured, not assumed to be one per entry.
- **A book with a foreign passage keeps its main language**, measured on a book that has one, so the weighting is
  shown rather than claimed.
- **The exclusion is measured on the listing**: the two books are absent from it, and the count before and after is
  reported.
- **The specialisation is stated where a reader meets it** — the app and the requirements, not only in a task file.

## Open questions for the reader

1. **Which two entries are the Arabic pair?** None is named today, and no entry records a language to identify them by.
2. **Is an excluded book deleted, archived, or listed as excluded?** The archive survives every document
   (`Objectives.md` item 9), so exclusion is a listing rule unless the reader means removal.
3. **Does a non-English book still get an edition**, or is it stopped with the reason named — `00282`'s rule applied to
   the language?
4. **Where the detected language is shown** — in the library list, or on the book.

## Notes

- **`00285` is the predecessor and stays in `02_Done/`**; this task extends it rather than repeating it, and names the
  difference — script counts against a language decided over a book.
- **The Arabic recognizer is already routed** in the reading engine (`00284`), so exclusion is a library decision and
  not a missing capability.
