# The chunk is formatted as prose, and the front matter is one chunk

**Priority:** 00312
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A chunk is a portion of information that makes sense as a whole, not a dump of the page's lines — so the
route's output has to be readable prose that aggregates into an ebook, deterministically, with the one LLM
call left to the editorial pass. The reader's five points: the blank lines and short width, the formatting
that does not make sense, the generated titles, the aggregated shape, and **all the front matter in one
chunk**.

## Context

The reader, 2026-12-15, verbatim:

> *"a chunk does not mean unformatted text. It means a portion of information that together they make sense
> as a whole. So the cover page should include a photo or a title just like any other book. The TOC should
> be formatted, like any other book. The copyright information it's ok to exist in a single chunk, BUT all
> has to be in consideration that these chunks will be aggregated to complete a fully published ebook …
> 1. Analyze the chunk documents see if they are properly formatted or not. Some text goes to leave many new
> line spaces and short width for some reason, determine the cause and fix it. … 5. Now do it so that front
> matter is all in one chunk. The rest we can leave as is for now."*

> *"Analyze -> Fix -> Generate -> Repeat until all the chunks are human readable properly formatted
> documents … the objective is to achieve this level of proper formatting programmatically in a
> deterministic way, and ONLY the last editorial pass will include a single LLM call on a single chunk."*

**Measured over the 361 archived chunks** (`archive/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/chunks`):

| Fact | Measured |
| --- | --- |
| Blank lines | **8 574**, every run of length **1** |
| Non-blank lines | **8 938**, median width **47** characters |
| Lines under 40 characters | **1 934** |
| Chunks carrying a blank line | **361 of 361** |
| Front-matter chunks | **6** — `1-2` Cover, `3` Copyright, `4` Contents, `5` Introduction, `6` LoC verso, `7-8` Advisory Board |

`00035_Conservation Laws_ A set of principles.md` is the defect in one file: 24 blocks of ~40 characters, a
blank line between each, and words split across them — `A phys` / `ical principle` / `stant,`.

**The cause, measured with `crates/extract/examples/geometry.rs`** (three new readings added to it for this
task — `--edges`, `--lines`, `--indents`, `--marks`):

| Reading | Lines marked over the book | Median per page | Pages marking none |
| --- | --- | --- | --- |
| today — one page margin, no bound | **8 407** | 16 | 19 |
| bounded at 40 pt | 1 113 | 3 | 44 |
| **per column, bounded at 40 pt** | **2 179** | 5 | 35 |

The offset histogram is what separates them: **0-19 pt carries 1 038 lines** (a paragraph indent), the
buckets to 179 pt carry 350 in total, and **180-239 pt carries 6 669** — a second column, not an indent.

- **Page 38** prints two columns, at x **177.75** (34 lines) and **366.75** (36 lines). The page margin is
  the larger, so every line of the other column is "indented" by 189 pt: **35 fragments**, one per line.
- **Page 36** is the counter-case and it is wrong the other way: three columns — a left margin at **153.5**
  whose four paragraph starts sit at **171.64**, a right margin at **366.5** whose six sit at **384.64**. The
  page margin is the right one, so the left column's four paragraph starts are **missed** (they are 195 pt to
  its left) and the rule marks 6 of the 10.

So the indent is measured against the wrong margin in both directions: a column to the right is taken for an
indent, and a column to the left is invisible.

**The oracle is the shape to reach** (`sample-chunks/00001_Conservation_Laws_of_Mass.md`): `# Title`,
`*Part*`, `## Sub-heading`, then paragraphs of **300-2 634** characters. Page 36 is the page that sample was
cut from, so the per-column reading has to keep its 6 marks there.

## Steps

1. **Pre-task commit** — the geometry diagnostic's three new readings, which are the measurements above.
2. **The indent is per column and bounded** (`crates/extract/src/engine/indents.rs`): a line's margin is the
   modal edge among the lines printed within `COLUMN_POINTS` of it, and a line is indented only inside
   `(INDENT_POINTS, MAX_INDENT_POINTS]`. A second column is not an indent.
3. **The front matter is one chunk** (`crates/chunk`): the pages the book marks as front matter form one
   group, formatted as the edition prints them — the cover's figure and title, the imprint, the copyright,
   the contents.
4. **The run-in pattern reaches a term closed by a colon** (`crates/chunk/src/headings.rs`): the glossary
   pages mark every entry with `CONSERVATION OF MASS:` and the pattern only accepts a period, so those pages
   have no heading and no paragraph break at all.
5. **The titles named off a footer** — `00360` and `00004` carry furniture rather than prose.
6. **Re-run and inspect**, looping until the chunks read.

## Verification

- `cargo test --workspace`, clippy clean on both roots, the Python suite with `DATA_CRUNCHER_PDFIUM` bound.
- `crates/extract/examples/geometry.rs --indents` reports the per-column figure, and `--marks` over pages
  36-40 shows the left column's paragraph starts marked and the second column's lines not.
- `crates/chunk/examples/route.rs --pages 36-38` prints the sample's shape: paragraphs of hundreds of
  characters, not blocks of forty.
- Counted over the regenerated chunks: blank-line runs, the median line width, and the front-matter chunk
  count — **one**, not six.
- The whole-book run reproduces the naming assertion over all **365** pages.

## The regenerated set, measured (2026-12-16, `crates/cli` whole-book run, 357 chunks)

| Fact | 361-chunk set | 357-chunk set |
| --- | --- | --- |
| Blank lines | **8 574** | **4 185**, every run of length **1** |
| Median line width | **47** | **135** |
| Generated names carrying section furniture | **121** | **0** |
| Names matching `^\d{5}_` with a title | — | **357 of 357** |
| `PAGE BREAK` / `Unstructured` / `title_generated` / per-chunk disclosure | — | **0** each |
| Front-matter chunks | **6** | **1** — `00000`, pages 1-7, folios `iii`-`vii` |
| `##` headings promoted from the book's own run-ins | — | **870** |
| Figure plates written beside the chunks citing them | — | **147** |

The archive entry carries this set (`2e2f0cbf8`): 361 old chunks and 149 old figures replaced by 357 and
147, index rebuilt, `crunch --verify-archive` passes. The real-book route test's paragraph figure was
stale — it asserted the 00288-era route's **14**, which merged seven paragraphs into two blocks of
2 624 and 1 818 characters because their indent fragments did not locate; the per-column rule marks **8**
on p36 and **9** on p37 and the measured figure is **19** (`cad097d`), the on-disk snapshot and the
`sample-chunks` README refreshed to it. All six real-book route tests pass with Pdfium bound.

**Both residues were fixed (`df086b8`) and the set re-run (`bk79ugo7a`, exit 0):**

| Fact | Measured on the re-run |
| --- | --- |
| `## D` headings | **0** — was **14**; the run-in terminator is now a captured boundary (`(\s|$)`), so `Washington, / D.C.:` closes as prose |
| Roman furniture fused into prose | **0** — p4 `iii`, p5 `v`, p6 `vi`, p7 `vii` all read as folios, head and foot |
| Front matter | **1** chunk, pages 1-7, closing on the board's own `Ottawa, Ontario, Canada`; `St. John's University` intact and nothing carried into the part opener |
| Blank lines / median width | **4 144** / **137** — the 357-set's 4 185 / 135, no regression |
| `##` headings / figure plates | **848** / **147** |
| Forbidden strings, bad names | **0** each, **0** of 357 |

**The part-opener listing is kept, and the judgement is recorded.** Each part opener's last line is the
book's own part-opener content — the part's title, the sections it contains, the part's illustration — which
is what a published ebook's part page carries. The doubled line is the book's own print, measured with
`geometry --lines` on p8: `GENERAL CONCEPTS GENERAL CONCEPTS`, the banner and the listing head on one line;
and `VOLUME 2 Real-Life physics …` inside the front matter is the imprint page's own title line, once in the
whole set. Both stay.

**One residue remains, measured on the re-run: the section-name running head, fused into the prose at every
page seam.** The book prints a two-line section-name head at the top of every even page (`Frame of` /
`Reference`, p10) and the mixed-case running head `SCIENCE OF EVERYDAY THINGS real-life Physics` at every
part opener. Head-region shapes measured over the book: `Motion` **14**, `Electromagnetic` / `Spectrum`
**13**, `Frame of` / `Reference` **9**, `Density and` / `Volume` **5**, the mixed-case head **9** — every one
under the footer's bar of thirty, because a section's even pages print its name and the book has more
sections than thirty pages, so none was furniture and all survived. In the chunks they fuse at the seam and
wedge between the halves of a word split across pages: `perh` / `Frame of Reference` / `trate` (p9-p10),
`fun|damental` (p12), `one.` / `Momentum` / `hand` (p42-43). Both the old and the new set carry them, so this
is the route's own residue, not a regression.

**The fix — a second furniture reader over the head region** (`crates/chunk/src/prose.rs`): the page's first
`HEAD_REGION_LINES = 3` lines, folio-collapsed shapes counted once per page, a bar of
`HEAD_FURNITURE_PAGES = 2` — a head-position repeat is the stronger signal. **Anchored to the whole line**, so
a body line containing a section name survives (`contrary to Momentum popular belief`); **a shape made only of
folios yields no pattern** — the bare folio on a part opener is already the margin head, and an all-digit
pattern would take any numeric body line. The one-page shapes — the section openers' doubled headings
(`Frame of Reference FRAME OF REFERENCE`), the part listings — are shapes of their own and survive.

Measured: the chunk library **120 passed** (4 new tests), the six real-book route tests pass with Pdfium
bound, the workspace **601 passed, 0 failed**, clippy clean on both roots, and the whole-book re-run is
running (`bckguzlc5`). The oracle-parity job fails the same way at HEAD and at the fix — the Phase 0 capture
predates the route's rename, by design.

**The truncated-title residue is measured and fixed** (`bckguzlc5` counted, 2026-12-16): **7 shapes** carried
a heading cut in half with the second half dangling at the head of the paragraph under it —
`AMERICA AND CHINA` / `FRAME OF REFERENCE IN PRACTICE.` (p10), `METRIC VS` / `BRITISH.` (p14),
`BRITISH VS` / `SI UNITS.` (p76), `HEAT` / `ENERGY IN TRANSIT.` (p234), `A COMMON EXAMPLE OF RESONANCE` /
`A PARENT PUSHES HER CHILD ON A SWING.` (p276), `TRANSFER VS` / `COMBINATION.` (p285), `THE SONIC BOOM` /
`A RELATED EFFECT.` (p301). **Two mechanisms, both printed shapes measured with `geometry --lines`:**

- **Same line** (p14: `METRIC VS. BRITISH. Scientists…` is **one** printed line; p276: the caption is one
  line): the run-in pattern closes at the **first** terminator while the title carries an internal period or
  colon. The fix is a fold in `headings.rs::head_run_in` — while the rest keeps opening with capitals closed
  by a terminator, the continuation joins the title: `METRIC VS. BRITISH` becomes the whole heading and
  `Scientists…` the prose under it. A mixed-case rest — a glossary definition, a paragraph — ends the fold
  where the title ended, so `CONSERVATION OF MASS: A physical principle…` is untouched.
- **Across lines** (p10: `AMERICA AND CHINA: FRAME` with `OF REFERENCE IN PRACTICE.` on the next): the rest is
  the title's continuation printed on the next line. The fix is `wraps_ahead` in `classify` — a rest that is
  capitals-only with the next line opening in capitals keeps the pair as **prose**, title verbatim inside it,
  the way the sample keeps `Conservation of Linear Momentum: Rifles and Rockets`.

Measured: the chunk library **123 passed** (3 new tests — the same-line fold, the wrapped title, the
definition not folding), the workspace **604 passed, 0 failed**, clippy clean on both roots, the six
real-book route tests **6 passed, 0 failed** with Pdfium bound, oracle-parity failing identically by design.

**The re-run is measured (`bo5upivvf`, exit 0, 357 chunks / 147 plates): 6 of the 7 shapes are fixed.**

| Figure | 00312c set | 00312d set |
| --- | --- | --- |
| Truncated-title shapes | **7** | **1** — the p276 caption only |
| p10 wrapped title | split | **whole in prose**: `AMERICA AND CHINA: FRAME OF REFERENCE IN PRACTICE. An old joke…` |
| p14 same-line | `## METRIC VS` | **`## METRIC VS. BRITISH`** + `Scientists…` under it |
| p76 / p234 / p285 / p301 | split | **0 each** (`SI UNITS.`, `ENERGY IN TRANSIT.`, `COMBINATION.`, `A RELATED EFFECT.`) |
| Blank lines / median width | 4 111 / 138 | **4 104 / 138.5** |
| `## D` / roman furniture / front matter | 0 / 0 / 1 | **0 / 0 / 1** |
| Forbidden strings / bad names | 0 / 0 | **0 / 0** |
| `##` headings | 845 | **841** — the folded continuations left the set |
| Recorded residues | 2 wedges, 2 `Momentum` lines | **1 wedge, 2 `Momentum` lines** — unchanged |

**The 7th shape is measured and fixed: the p276 caption's continuation runs past the token cap.** The caption
prints on one line — `A COMMON EXAMPLE OF RESONANCE: A PARENT PUSHES HER CHILD ON A SWING. (Photograph by …)`
— and its continuation is **8** tokens against the run-in pattern's cap of **7** (1 + 6 repetitions), so the
capped pattern finds no match at offset 0 and the fold stops with the title cut in half. The fix is a second
pattern, `run_in_continuation`, **uncapped**, used by the fold loop only — the first match keeps the cap,
because an author's printed title runs to seven tokens at most on this book. Verified on the page: the route
example over p276 prints `## A COMMON EXAMPLE OF RESONANCE: A PARENT PUSHES HER CHILD ON A SWING` with
`(Photograph by Annie Griffiths Belt/Corbis. Reproduced by permission.)` as the prose under it. Chunk library
**124 passed** (1 new test), clippy clean.

**The final set is measured (`bx2o0nqq5`, exit 0, `00312e`): all 7 shapes resolved, and the archive
entry carries it.**

| Figure | 00312e set |
| --- | --- |
| Truncated-title shapes | **0** — the caption folds whole: `## A COMMON EXAMPLE OF RESONANCE: A PARENT PUSHES HER CHILD ON A SWING` (p276), the photograph credit under it; the two "dangling" hits left in the count are both substrings of the folded titles, on the heading's own line |
| Blank lines / median width | **4 104** / **138.5** |
| `## D` / roman furniture / front matter | **0** / **0** / **1** |
| Forbidden strings / bad names | **0** / **0**, 357 chunks, 147 plates |
| `##` headings | **841** |
| Recorded residues | **1 wedge, 2 `Momentum` lines** — the page-seam shapes of the text layer, recorded not fixed |

The archive entry was replaced in place — old `chunks/` and `figures/` deleted, the 357 and 147 copied in,
`map.yaml` replaced — then `crunch --build-index` (**357 chunks**, `search_index.json` and `integrity.json`
refreshed) and `crunch --verify-archive` pass: the original checksum matches, and the source, map and chunk
SHA-256s match `integrity.json`. Git history is the rollback source for the old set; nothing went to
`_superseded/`, the same precedent as `2e2f0cbf8`.

**Completion.** The route is deterministic and no model is in it but the naming leg; the chunks read as
prose, the front matter is one chunk, every name carries a title, and the aggregated shape is an ebook the
publisher (`00293`, `00305`) can print. The reader's visual review is `00311`, which stays in progress over
these chunks.

## Notes

- **The route is deterministic and the model is not in it.** Only the editorial pass takes an LLM call, one
  per chunk, and `DATA_CRUNCHER_GENERATE_TITLES` stays the one place the pipeline asks a model for a name.
- **`00311` stays in progress** — its remainder is the reader's visual review of the chunks, and this task
  changes those chunks, so the two are read together.