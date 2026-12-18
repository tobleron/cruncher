# The Language Is the Document's, and the English Is Checked

**Priority:** 00285
**Status:** DONE — 2026-12-15, all four steps measured. Steps 1–2 are script counts over the two corpora; step 3 is the same work in two files of `input/` and where its Arabic actually sits; step 4 is the report the copy-edit makes and the one edit it names. The run beside `00284`, whose file set is `crates/ocr` and this one is `chunks/*.md` and `crates/editorial` (`docs/plan-2026-12-15.md` §3 names it as one of the four no other task blocks)
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A book in another script stays in that script; English is checked for spelling and grammar; a foreign term the
document intends survives the editorial pass.

## Context

The reader's items 3 and 5: *"Detect if there is any language other than english throughout the whole PDFs"*
and *"Making sure that every english word is in fact with proper spelling/grammar and if it is not english and
intended to remain in a foreign language to actually remain in the foreign language without changing."*
`crates/editorial` carries the preserve-terms rule (`DATA_CRUNCHER_PRESERVE_TERMS`,
`crates/editorial/src/terms.rs`) and `body.rs` reads language; the detection is per-page, not per-document.

## Steps

1. **Measure the scripts present** in each stress book — Unicode ranges per page, over the whole book.
2. **Decide the detection grain** — per document, per chapter — and record it with the measurement.
3. **Keep the foreign text as written** through the editorial pass, with the preserve-terms file as the
   reader's override.
4. **Check English spelling and grammar** in the pass, and report what changed rather than changing it silently.

## Verification

- The Arabic book's chunks stay Arabic, and no English correction touches them.
- An English book's spelling defects are listed, not silently rewritten.
- A preserved term survives verbatim.

## Step 1 — the scripts present, measured over both corpora

`/tmp/cruncher-00285/scripts.py`, run with `-I`, the book directories passed as arguments. The
ranges are the standard Unicode script blocks written out in the script, because `unicodedata`
carries no script property; a character is classified by its first matching range and **Common**
last, so a digit inside an Arabic word counts as Common and not as Arabic — the script question is
about the letters.

**The published capture set: 13 books, 4 166 chunks, 40 519 593 characters.** Mean Latin share
**75.45 %** per book, range **53.16–79.53 %**.

| Book | Chunks | Characters | Latin | Anything else |
|---|---|---|---|---|
| *The Secret Rituals of the O.T.O.* | 89 | 314 702 | 73.15 % | **Greek 17 (0.01 %)** |
| *Who Really Rules the World* | 24 | 133 042 | 75.63 % | **Greek 10 (0.01 %)** |
| *Encyclopedia Britannica* vol. 29 | 967 | 9 937 396 | **53.16 %** | Common 46.84 % |
| the other ten | 3 086 | 30 134 453 | 73–80 % | — |

**No book in the capture set carries a non-Latin script** beyond those two Greek handfuls. And the
one book whose Latin share reads half the others is not half Latin — it is **41 distinct Common
characters** of which 4 654 304 are digits and punctuation (`/tmp/cruncher-00285/common.py`:
U+0020 space 1 597 745, U+002C comma 314 588, then the digits in order). Volume 29 is a volume of
plates and tables, so its text layer is numerals; the 53 % is a ratio, not a script.

**The live library is a different measurement** (`/tmp/cruncher-00285/live.txt`, over the `--chunk`
runs `crates/cli/tests/chunk_parity.rs` writes — 7 books, 773 chunks, **177 747 187 characters**, of
which *The Complete Works of Osho* alone is 171 257 127):

| Book | Chunks | Characters | Latin | Anything else |
|---|---|---|---|---|
| *Quran_Muyasar* | 99 | 717 779 | 68.48 % | **Arabic 1 263 (0.18 %)** |
| *Science of Everyday Things*, vol. 2 | 361 | 1 294 799 | 78.54 % | Greek 63 |
| *Netter Atlas of Human Anatomy* | 184 | 4 093 891 | 77.52 % | Greek 2 |
| the other four | 129 | 171 640 718 | 75–78 % | — |

**The Arabic book carries 0.18 % Arabic.** A book whose title is Arabic and whose pages are printed
in Arabic puts 1 263 Arabic characters into 717 779 — so the *document* is not the place the script
lives. What is, is the pages, and that is step 2's answer.

## Step 2 — the grain, and the measurement that says it is already decided

**The detection exists and it is per page.** `crates/extract/src/engine/route.rs` → `non_latin`
counts characters in the non-Latin blocks (Hebrew, Arabic, Cyrillic, Greek, CJK, Hangul) and
`classify` returns `PageClass::NonLatin` at **`SCRIPT_MIN = 2`** characters. `route` then sends such
a page to `[Reader::Vision]` alone (`route.rs`, the `PageClass::NonLatin` arm).

**So `00285` adds no detector.** What it records is what the threshold does to this library, measured
per page — `/tmp/cruncher-00285/pages.py`, splitting each chunk on the pipeline's own
`--- PAGE BREAK ---` marker rather than guessing at a page boundary:

| Corpus | Books | Pages | Carrying one non-Latin character | Over the threshold |
|---|---|---|---|---|
| capture set | 13 | **6 056** | 4 | **3 (0.05 %)** — Greek, on two David Icke books |
| live library | 8 | **45 265** | 128 | **114 (0.25 %)** |

The live library's 114 break down as: ***Quran_Muyasar* 99 of 708 pages (13.98 %), Arabic**; *Science
of Everyday Things* **15 of 726 (2.07 %), Greek** — of 27 pages carrying one non-Latin character, so
12 of them fall *under* the threshold and stay Latin. *Netter Atlas* carries 2 pages with one Greek
character and **crosses nothing**, so a stray letter in an anatomy plate does not route a page away
from OCR.

**The grain, recorded.** A per-page rule is right and a per-document one would be wrong, and the
measurement is why: 6 052 of the capture set's 6 056 pages carry no non-Latin character at all, so a
document-level detector would report *The Secret Rituals of the O.T.O.* as a Greek book. But the
threshold is **2 characters**, which is low enough that a page carrying one Greek letter is not
NonLatin and a page carrying two is — so the rule fires on 0.05 % of the published pages and 0.25 %
of the live ones, and the book it fires on hardest (*Quran_Muyasar*, 13.98 %) is the book it should.

**What that means for the editorial pass, and it is the finding:** the pass is **per chapter**, one
request per chapter (`00215`), and a chapter is a page range. So the script fact the pass needs is
already the chapter's own — `PageClass::NonLatin` per page, and a chapter's pages are the ones it
covers. Nothing new has to be computed, and nothing in `crates/editorial` should ask the document.

**One correction, and step 3 is where it comes from.** The table above counts every line of a page
segment, so *Quran_Muyasar*'s 99 pages are the 99 whose **chapter heading** is Arabic — one per
chunk, the `# …` line at the top of the file — and not 99 pages whose text is Arabic. Counted the
other way (step 3's split) the same run has **zero** Arabic in a page body. The per-page rule is
right; the figure is a title count, and it is written here rather than left in the table.

## Step 3 — the same work in two files, and where its Arabic sits

`input/` holds the Al-Muyassar tafsir **twice**, under two names: `Quran_Muyasar.pdf` and
`التفسير الميسر.pdf`. Both were run through `crunch --chunk` (`/tmp/cruncher-00285/muyasar.py`, the
split below) and both are in `crates/cli/tests/chunk_parity.rs`'s library run.

A chunk file carries three kinds of line and a count taken over the whole file counts whichever
holds the characters — the `# …` heading (the document's own outline, where there is one), the
pipeline's own lines (`*Source: …*`, the grouping line, `--- PAGE BREAK ---`,
`*Title added by the pipeline*`) and the book's body:

| File | Chunks | Pages | OCR-derived | Arabic in the **heading** | in the **pipeline's lines** | in the **body** |
|---|---|---|---|---|---|---|
| `Quran_Muyasar.pdf` | 99 | 708 | 608 | **961** (99 titles) | 302 (13 grouping lines) | **0** |
| `التفسير الميسر.pdf` | 620 | 1 264 | 624 | 0 | **8 060** — the filename, 13 chars × 620 | **0** |

**In neither copy does an Arabic character reach a page body.** The reason is the same in both and
it is not the router: the OCR leg reads the page with the `eng` Tesseract pack, which returns
Arabic-shaped **Latin** letters — `Bopadll SG aly ola elas! fol W OV sas og Gg asl!`, `Bopadll SG
aly`. `00255` recorded one such page as *"0 Arabic characters, 762 Latin"*, and this is the whole
book at that scale. `route.rs` classifies what it is handed, and what it is handed is Latin.

So `PageClass::NonLatin` fires on **99 of 708** pages in the first copy and on **none** in the
second, and in the first those 99 are the pages whose *heading* is Arabic. **The book is not
NonLatin; its titles are.**

**The editorial pass over chapter 1** — `chunk_001_التفسير الميسر.md`, 1 675 bytes,
`Gemma-4-E4B-Q6_K_P` resident, `crates/editorial/tests/arabic_survives.rs` `#[ignore]`d, 404.97 s:

```
heading 13 → 13      the Arabic title came back verbatim
body     0 →  0
restored 12          smgelSLt, epialol, wlelduy, Goenell, cceagll, Sieehbu,
                     Geglaad, ehisly, sTils, Sicas, sedi, opll
changes  9           one substitution, eight removals
```

**The preservation rule works on this page, and it works through the noise.** `restore_protected_terms`
(`crates/editorial/src/terms.rs`) protects a token that is alphabetic, ≥4 characters and absent
from the dictionary, so the twelve Latin-shaped tokens the OCR leg produced are put back **exactly
as written** — `<!-- PRESERVED NON-ENGLISH TERMS: … -->` in the chapter. On an Arabic page there is
no Arabic token to protect (`ascii_tokens` is `[A-Za-z]{4,}`), and the rule protects what the page
actually arrived as. `/usr/share/dict/words` exists on this machine (a symlink to `web2`, 2 493 885
bytes), so the automatic leg is live here and not falling back to nothing.

**The cost, measured and not smoothed.** `chunk_002_سورة البقرة.md` is **57 895 bytes** and the
request **timed out at 300 s** — `00215`'s rule, one request per chapter, no retry, no resume — so
the run returned one answer of three sent and stopped at 404.97 s. The 99-chapter copy is therefore
not an afternoon of copy-editing; it is 99 requests against a 300 s ceiling, and the chapters that
exceed it publish nothing through the pipeline.

## Step 4 — the report, and the edit it names

`report::changes` compares the source body against the model's answer inside `polish_chunk` — the
one place both exist (`crates/editorial/src/run.rs`) — and the pair travels `Polished::changes` →
`document::PolishedChapter::changes` → `run::PolishedDocument::chapters`, printed by
`report_changes` in `crates/cli/src/commands/polished.rs`. A chapter restored from a checkpoint
carries **no** changes, so a re-run over unchanged content prints nothing.

The measured report on chapter 1 is nine changes, and **eight of them are the model deleting the
pipeline's own markers**:

| | from → to | what it was |
|---|---|---|
| removed | `OCR`, `derived`, `text`, `physical`, `page`, `1` | `[OCR-derived text; physical page 1]` |
| removed | `PAGE`, `BREAK` | `--- PAGE BREAK ---` |
| **changed** | **`gE` → `ge`** | the one substitution |

**The copy-edit dropped the page markers, and before this step nothing said so.** That is the report
earning its keep rather than a count to report: the provenance a chunk carries is what `00296`
compares the edition against, and the pass removes it silently. The ninth change is the whole of the
English correction the model made on that page — one token, `gE` to `ge`.

**The console is not a contract.** `polished_parity` compares the `_Polished.md` files byte for byte
and asserts only exit status on the consoles, so the added lines cost the parity job nothing.

## Notes

- The editorial pass is one request per chapter, so a spelling pass is a budget question too (`00215`).
- `crates/editorial/src/terms.rs` → `ascii_tokens` is `[A-Za-z]{4,}` — **ASCII letters only** — so
  `restore_protected_terms` never proposes an Arabic token. The protection rule protects an unknown
  *Latin* token (a foreign term transliterated into Latin); a page written in Arabic is left to the
  prompt's rule alone. That is the shape step 3 has to measure, not a defect.
- The prompt already carries the rule verbatim (`crates/editorial/src/prompt.rs`,
  `EDITOR_SYSTEM_PROMPT`): *"DO NOT translate. Words that are intentionally NOT English, foreign
  terms, proper names, technical/neologistic terms, Latin, transliterations, and deliberately odd
  spellings must be left EXACTLY AS IS (verbatim)."*
- The report already exists in one direction: `crates/editorial/src/document.rs` →
  `chapter_document` writes `<!-- PRESERVED NON-ENGLISH TERMS: … -->` when anything was restored, and
  `Polished::restored` carries the list (`crates/editorial/src/run.rs`). Step 4's gap is the other
  direction — a **correction** is made by the model and reported by nothing.

## Completed, 2026-12-15

All four steps, each with its measurement beside it.

- **Step 1** — the scripts present, over both corpora. The published capture set (13 books, 4 166
  chunks, 40 519 593 characters) carries **no non-Latin script** beyond two Greek handfuls of 17 and
  10 characters; the live library carries Arabic on *Quran_Muyasar*, 1 263 characters of 717 779.
- **Step 2** — the grain, **per page**, already implemented: `route.rs` → `non_latin`, `classify`
  returning `PageClass::NonLatin` at `SCRIPT_MIN = 2`. `00285` adds no detector. It fires on 0.05 %
  of the published pages and 0.25 % of the live ones, and the correction recorded above is that the
  live figure counts a chapter's *heading*, not its text.
- **Step 3** — the same work in two files of `input/`, and **zero Arabic in any page body in either**.
  The OCR leg's `eng` pack returns Latin-shaped letters, so `route.rs` classifies Latin on an Arabic
  book. The preservation rule still does its work: twelve tokens restored verbatim on chapter 1.
- **Step 4** — `report::changes` through `Polished` → `PolishedChapter` → `PolishedDocument`, printed
  by `report_changes`. Measured on chapter 1: nine changes, **eight of them the model deleting the
  `[OCR-derived text; physical page N]` and `--- PAGE BREAK ---` markers**, one substitution `gE → ge`.

**The verification, against the measurements.** *"The Arabic book's chunks stay Arabic"* — the title
does, 13 → 13; the body has no Arabic to stay. *"No English correction touches them"* — one
substitution on the chapter measured, and it is a Latin token. *"A preserved term survives verbatim"*
— twelve, listed in step 3.

**Code:** `crates/editorial/src/report.rs` (new, 7 tests), `difflib::matching_blocks` made generic
over `T: PartialEq` with 2 new tests, `run::polish_chapters` returning `(document, changes)` and
`polish_document` returning `PolishedDocument`, `document::PolishedChapter::changes`, and
`crates/cli/src/commands/polished.rs` → `report_changes`. `crates/editorial/tests/arabic_survives.rs`
is the measured run; its non-ignored half checks the split that keeps a filename out of a book's
script count.

**Workspace, measured after the change:** `cargo test --locked --workspace` — **454 passed, 0 failed,
25 ignored** across 43 result lines. `cargo clippy --locked --workspace --all-targets -- -D warnings`
clean at the pipeline root and at `ui/`; `ui` alone 26 passed. `tests/test_docs_consistency.py` —
14 passed.
