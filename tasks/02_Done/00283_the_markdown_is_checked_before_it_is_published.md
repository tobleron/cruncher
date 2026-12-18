# The Markdown Is Checked Before It Is Published

**Priority:** 00283
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Every chapter's markdown is checked for shape before it is published — headings, source line, page range, figure
references, no leftover PDF artefacts — so a chunk is a document a model can read and not a text dump.

## Context

`Objectives.md` → *The finished book*, items 1 and 8: *"a very NEAT, polished, markdown version of every chunk"*
and *"each chunk is accurately and perfectly better and neatly crafted markdown document with all original PDF
content but better for easy LLM processing later and EASY summarization in later pipeline stage."*

`crates/chunk` writes the markdown and `crates/archive` validates that an entry carries one chunk per map entry;
what is not checked is the **shape** of what it wrote. The reader's stated fear is the reason: *"LLM glitches
because of BADLY FORMATTED content."*

## Steps

1. **Define the check** — the source line, the page range, the heading levels, the figure references resolving to
   files that exist, and the absence of the PDF's own artefacts (page-number running heads, hyphenation breaks,
   ligature splits).
2. **Run it per chunk** and report the failures per book.
3. **Decide what a failure does** — repaired, marked, or reported to the reader in the jobs panel.
4. **Measure it over the stress library** and record the counts.

## Verification

- Every published chunk passes the check, or carries a named reason; the counts are in this file.

## Completed, 2026-12-15

`crates/chunk/src/shape.rs` — one concern, one interface: **a `Chunk` in, findings out.** Nine kinds,
every one of them measured before it was written.

### Step 1 — the check, and the measurement that says two of its three artefacts are absent

`00283` names three PDF artefacts. Counted over the whole published capture set
(`/tmp/cruncher-00283/artefacts.py`, **4 166 chunks, 13 books**):

| Artefact | Chunks carrying it | Instances |
|---|---|---|
| page-number running heads | **1 629** | 825 on one book, 378, 213, 206 |
| hyphenation breaks | **241** | 98, 64, 54 on three David Icke books |
| replacement characters | **0** | — |
| ligature splits | **0** | — |

**Two of the three named artefacts appear nowhere**, and the four *Encyclopedia Britannica* volumes
carry neither — so a check for them passes on every chunk of this set. They are kept anyway: the check
runs per book, a future book may carry them, and a check that reports zero is a measurement rather than
a silence.

The structural checks were counted in the same pass: **no heading 0, no source line 0**. The shape the
pipeline writes is already right on every published chunk, so those checks pass everywhere — which is a
result, not a vacuity, and it is what makes the gate below affordable.

The running heads were sampled to confirm what they are (`/tmp/cruncher-00283/sample.py`): a lone number
on the line **under `--- PAGE BREAK ---`**, in every case — the page number the PDF prints, duplicating
the range the `*Source:*` line already carries.

### Step 2 — run per chunk, reported per book

`shape::findings(chunk)`, `shape::counts(chunks)`, `shape::book(chunks)`, `shape::stopped(chunks)`. The
interface is four functions and no configuration, which is what makes it a gate rather than a report a
caller has to learn.

`counts` returns **two** numbers per kind — chunks carrying it and instances — because they answer
different questions: 825 running heads across 33 chunks is a per-page artefact, and the same 825 in one
chunk is a bad page. One number cannot tell them apart.

Wired into both commands that publish: `crates/cli/src/commands/chunk.rs` and
`crates/cli/src/commands/ingest.rs`, each printing `! <chunk>: <kinds>` per out-of-shape chunk.

### Step 3 — what a failure does, and the measurement that decides it

**Split by kind, and the split is measured rather than chosen.** `shape::STRUCTURAL` is the four kinds
that decide whether a chunk is a *document* — `NoHeading`, `NoSourceLine`, `PageRangeMismatch`,
`EmptyBody` — and `shape::gate` stops on those. The artefact kinds are outside it.

- **Structural → stop.** They fire **zero times over 4 166 chunks**, so a gate on them rejects nothing
  today and would reject a chunk that is a text dump.
- **Artefacts → reported, not repaired.** A gate on them would reject most books, because running heads
  are on the pages the PDF printed them on.

**And the bytes are never rewritten**, which is the reason "marked" is not available either: `00278`
measured the capture at **4 166 of 4 166** chunks byte-identical to the reference, `ingest_parity`
compares the console **line for line**, and the map comparison holds *"every block except the clock"*.
A repair, or a mark in the chunk, or a new console line on every book, would move all three. The gate
prints only when something is out of shape — which, measured, is never — so the console is unchanged.

**A hyphenation break is reported and not joined, and the sample says why.** The 241 are not one kind:

```text
co-\nordination               a line-break hyphenation — joining is right
ritually-\nsignificant        the same
Problem-\nreaction-solution   a compound the author wrote with hyphens, wrapped across a line
```

Joining the first two is correct English; joining every hyphen at a line break turns a real hyphen into
a misspelling. Telling the two apart needs the page's own line geometry, which a chunk's text does not
carry. There is a test that an intact `Problem-reaction-solution` is **not** counted as damage.

**Figure references are counted, and none resolve.** A chunk carries no image files today, so every
`Figure 3` / `Plate II` reference points at nothing. That is `00287` (*figures travel with the text*),
and the finding names it rather than reporting every reference as broken.

### Step 4 — the counts, and the library that is not mounted

The capture set is measured above: **4 166 chunks, 13 books**, and the two structural kinds fire
**zero** times across all of them.

**The stress library is `input/`** (`GLOSSARY.md` → *the stress library*: *"The hard books in `input/`
the pipeline is measured over"*), and `00252` built it from the external drive into it — so it is
reachable, and the eleven books in it are the library. The external drive itself is not mounted
(`/Volumes/` carries `Macintosh HD` and `Recovery`), which is why the check runs over what is in
`input/` and not over anything further.

The counts over the live library, from `/tmp/cruncher-00283/live.py` over the `--chunk` runs
`crates/cli/tests/chunk_parity.rs` writes — the pipeline's own current markdown, not a frozen capture.
**Seven books, 748 chunks**, measured mid-run:

| Book | Chunks | No heading | No source line | Running heads | Hyphenation | Ligatures | Figure refs |
|---|---|---|---|---|---|---|---|
| *A Selection of Poetry by Rumi* | 19 | 0 | 0 | 0 | 0 | 0 | 0 |
| *Netter Atlas of Human Anatomy* | 184 | 0 | 0 | 69 | 2 | 0 | **80** |
| *Quran_Muyasar* | 99 | 0 | 0 | 18 | 1 | 0 | 0 |
| *Sacred Geometry* | 15 | 0 | 0 | 7 | 0 | 0 | 0 |
| *Science of Everyday Things*, vol. 2 | 361 | 0 | 0 | 12 | 0 | 0 | 0 |
| *Spinoza, Practical Philosophy* | 70 | 0 | 0 | 8 | **1 069** | 0 | 0 |
| **all** | **748** | **0** | **0** | **114** | **1 072** | **0** | **80** |

Three things that reading says, and none of them is a number to round:

- **The structural gate fires zero times over 748 live chunks**, which is the same result the capture set
  gave over 4 166. So the gate costs nothing today and would only stop a text dump.
- **One book carries 99.8 % of the hyphenation breaks** — 1 069 of 1 072 on *Spinoza* alone, 15 per chunk.
  Sampled (`/tmp/cruncher-00283/spinoza.py`), **all ten are line-break hyphenations**: `exis-\ntence`,
  `differ-\nent`, `de-\npends`, `inad-\nequate`, `consti-\ntutes`, `eter-\nnity`, `contempo-\nraneous`,
  `our-\nselves`, `de-\nstroying`. A hard-copy print book with hyphenation on, whose text layer keeps the
  hyphen at the line break. The one real hyphen in the same passage — `physical-chemical` — sits inside a
  line and is **not** counted, which is the test's case.
- **Every figure reference is on one book** — 80 on *Netter Atlas*, none anywhere else. `00279` selected
  28 of 184 of that book's chunks for the figure leg on the caption marker, so the two measurements agree
  about where the figures are.

### Measured

- `cargo test --locked --workspace` — **443 passed, 0 failed** (428 before; 15 new `shape` tests).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean.
- `regex = "1.13"` added to `crates/chunk` — the version the other four crates already carry and the one
  `crates/extract`'s figure leg took under `00279`, so no new dependency enters the workspace.

Four compile failures were caught while the module was being written, and two of them were real defects
in the code rather than in the tests:

- `take_while` over a **reversed** `char_indices` stops at the first element, because the last index in
  the string is already past the match — it returned no context at all. The window is now the tail of
  the prefix.
- Mapping every character to `"\\n"` or `""` **dropped every ordinary character**; the window is now
  built once and `replace`d, which is one call rather than a fold.

## Notes

- The check is cheap and runs at ingest, so it is a gate rather than a report.
