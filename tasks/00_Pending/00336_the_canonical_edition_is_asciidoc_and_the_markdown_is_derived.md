# The canonical edition is AsciiDoc, and the markdown is derived from it

**Priority:** 00336

**Status:** IN_PROGRESS — 2026-12-19, mid-way. The AsciiDoc writer and the derived markdown are built and measured
(**873 passed**, clippy clean at both roots). **The two sides disagree, and that is the work left:** measured on
*Science of Everyday Things* on 2026-12-19 the canonical copy carries **1 212 067** characters and the derived one
**1 209 019**, over **31** canonical files and **1 236** derived ones, and the assembled books are **540** words apart.
The earlier figure — **1 197 323** identical to the last character — is **stale** and predates that measurement.
**Also remaining:** the run-in test is not landed and two gates are **not met**, each with its reason recorded below.
**In progress:** 2026-12-19 — the reader's focus: *"keep only that staged file inside in-progress so I can focus."*
**Stage:** chunk
**Created:** 2026-12-18
**Owner:** Agent

## Goal

The PDF is read with every tool the pipeline has, and what it sees is written as **AsciiDoc chunks** — `chunks/*.adoc`,
the canonical edition and the reader's own view — respecting the layout the markdown could not hold: footnote, table of
contents, superscript, indentation, lists and heading levels. **The markdown is then deduced from that**, compacted and
optimised for the model rather than for a reader, in `llm/*.md`. AsciiDoc is the main format produced, from which every
other format is converted later; it is not generated on request.

## Context

**The reader, 2026-12-18:**

> *"cruncher will analyze the PDF with every tool and procedure available, then it will convert all what it sees INTO
> asciidoc formatted chunks, but these chunks will try to respect more the layout and formatting of the original PDF
> document especially the things which are not clean text, like footnote, table of contents, superscript, indentation,
> lists, heading levels etc. After generating the asciidoc accurately, the markdown will be deduced FROM IT optimized
> specifically for LLM consumption. Asciidoc will not be generated upon request, it is going to be the main format
> produced from which ANY other format will be converted later. I will need to see the asciidoc files as they are
> generated under archive folder so I guarantee that everything is correct."*

And the constraint that sets the shape of the whole migration:

> *"You do not have to change the current rules that allowed us to reach this accurate level of chunking, we will just
> need to make some tweaks to the syntax to match asciidoc's syntax instead of markdown's."*

So this is **not** a restructure into a block tree. The rules, the per-page assembly and the seam logic stay; the
**marks** move behind one module and two writers render them.

**The decision this reopens.** `docs/markup-formats.md` → *The decision, settled 2026-12-15* holds CommonMark as the
stored form and AsciiDoc as a published artefact, and names the reopener in its own table: *"The reader wants AsciiDoc
as the **stored** form, which would break the parity jobs and `marked` 15."* That reopener is pulled. `00305` and
`00295` are written the other way round — markdown as the source, `book.adoc` derived from it — and both are re-read
against this task.

### The reader's six decisions, 2026-12-18

1. **`chunks/*.adoc` is canonical and reader-facing; `llm/*.md` is derived.** The chunk directory keeps the file names,
   the five-digit index and the title convention; the derived copy goes to a second directory and the filters repoint.
2. **Everything generated from the book leaves git, and the history is trimmed.** *"The chunks are actually OMITTED
   not COMMITED (I read it wrong, these chunks are ebook generated and any such thing should not be uploaded to git, we
   should trim it from the history as well if any)."* Measured: **4 590 tracked files under `archive/`, 56 MB**, of
   which **4 529** are chunk markdown, **8** summaries and **15** `map.yaml`; `.git` is **268 MB**; the largest
   historical blobs are generated text — **1 445 497** and **736 702** bytes of chunk, `_Polished.md` at **1 391 550**,
   `Encyclopedia_Britannica,_Volume_1`'s `map.yaml` at **480 157**. `figures/` (`.gitignore:43`),
   `search_index.json` (`:30`), `.polished-checkpoints/` (`:35`) and `tests/fixtures/oracle/*/chunks/` (`:71`) are
   already ignored. **`cksum` and `integrity.json` stay tracked.**
3. **Migrate first, re-measure after.** `00331` is still in progress — **1 331** defect rows, **137** in shape / **226**
   defecting over the **363**, roughly **250** open boxes, rules 4, 6, 7 and 19 unlanded. Its remaining rules are
   written against the new syntax **once**, and every figure is re-measured after.
4. **The chat reads the derived markdown.** Retrieval, the index, the summaries and the app keep reading markdown — it
   becomes a derived copy rather than the source, so nothing in the chat or the index changes behaviour.
5. **The footer is written once** in the document header, with the **folio kept per chunk** — because AsciiDoc has **no
   per-page footer**, its only page syntax being `<<<`.
6. **All four preservations** — per-character style, native footnotes, tables from the `table` regions, and
   indentation and centring as layout blocks.

### The Python parity, kept

**The reader, 2026-12-18,** in three moves: *"you always mention the word parity … we should completely drop that as it
is a waste of development time because we have proven by actually seeing that the current stack is producing very
accurate results and we need nothing from the old legacy python parity scripts. Do you agree or not?"* — then *"Are they
scripts that are just there to enhance our checks on the chunks or they are old pipelines?"* — and, after the answer, ***"ok then do not delete them."*** The first move was reversed by the third, so the jobs stay.

**They are checkers, not pipelines.** The old pipeline is `legacy/scripts/` — **25** Python files, **1.0 MB**, plus the
retired web app at `legacy/web_app/`, **568 KB** — and nothing in the product runs it: every mention under `crates/` is
a doc comment naming where a Rust module was ported from (`crates/editorial/src/lib.rs:4`,
`crates/llm/src/lib.rs:4-5`, and six more in `editorial/`). The parity jobs are **16** Rust test files in
`crates/*/tests/`: **11** spawn a process, **13** reference a `.py`, and **3** compare against a file already on disk
with no Python at all (`hits_parity` against `hits.json`, `index_parity` against `search_index.json`,
`markdown_parity` against `summary.md`). **12 of the 16 are `#[ignore]`d and 4 run on every test run** —
`cli/chat_cli_parity`, `cli/chat_parity`, `cli/polished_parity`, `summarize/polished_parity`.

**Why they are not needed.** What they prove is reproduction of a snapshot taken before the work began, and every round
since has deliberately moved the output — **357 → 363** chunks, the front matter split into one entry per kind, the
lists written as one block — so each round re-baselines them. One has never been a gate: `chunk_parity` declares the
two disagree and only prints the difference. The product is now judged on its own output by the reader's cycle.

**What dropping them costs, stated rather than smoothed over.** A byte diff catches *any* change; the triage counts
catch the **thirteen** classes it knows about, so a change outside them would go unnoticed. `legacy/scripts/` and the
capture stay, and `tests/test_page_marker.py` stays because it greps `ui/src/*.rs` to keep the Rust and Python halves
of `strip_page_markers` in step — the one place the two genuinely share a contract.

### What the migration recovers, measured on both sides

Over **365** source pages (`/tmp/cruncher-00322r-digest/pages`) and the **363** carried chunks:

| Gap | In the source | In the chunks | Owner |
| --- | --- | --- | --- |
| Heading depth | `doc_title` **48**, `paragraph_title` **437** | `#` **363**, `##` **1 298**, **`###` 0** | `chunk.rs:364`, `:485`; `regions.rs:54` keeps `TITLE_LABELS = ["paragraph_title"]` alone because `doc_title` on p9 is the running head |
| Powers of ten | `6.67 × 10⁻¹¹`, `5.98 × 10²⁴` | `6.67 • 10-11`, `5.98 • 1024` — **211** | **0** super/subscript glyphs in the source; the raised position exists only as font size and baseline |
| Unit exponents | `kg/m³`, `N/m²` | `kg/m3`, `N/m2` — **48** | Same |
| Subscripts | `H₂O`, `m₁m₂` | `H2O`, `m1m2` — **14** | Same |
| Bold | read per character | **0** | `read.rs:199-210`; dies at `PageText` |
| Italic | `font_is_italic()` available | **0** | **0** matches in `crates/` and `ui/src/` — never read |
| Tables | **7** `table` regions | **0** grid lines | `table` is in **no** label set — `regions.rs:47,83` carry furniture and footnotes only |
| Footnotes | **76** `vision_footnote` + **3** `footnote` | **192** marker strings over **82** chunks, against **44** in the source | `regions::footnotes()` (`regions.rs:89`) exists; `chunk.rs:229` writes it as a literal line |
| Lists | **22** line-initial bullets | **0** | `display.rs:45` writes runs of headings as lists, not the page's own items |
| Indentation | fragments survive as `PageText.indents` | **0** lines | `lib.rs:114` |

### What AsciiDoc gives, checked against the format's own reference

- **Superscript and subscript are native** — `^super^script`, `~sub~script`. Asciidoctor's text page states the mark
  for each and the quick reference carries a worked example, so **211 + 48 + 14** flattened runs come back as markup.
- **Footnotes are native** — `footnote:[…]`, plus a reusable named form. CommonMark has none, which is `00305`'s reason.
- **Tables are native in four shapes** — `|===`, the `,===` CSV shorthand, `:===` DSV, `[%header,cols=…]`.
- **Layout blocks are native** — quote `____`, sidebar `****`, example `====`, literal `....`, listing `----`, open `--`.
- **A TOC is a document attribute** — `:toc:` — not a macro.
- **There is no per-page footer.** That is what decision 5 answers.
- **`asciidocr` 0.4.0 is not a dependency today** — `Cargo.lock` carries `pulldown-cmark` (in `crates/publish`) and
  `zip` 9.9.0 and **no** AsciiDoc crate. Writing AsciiDoc needs no parser; a parse-back check would need
  `asciidoc-parser` 0.31.2 (82 409 downloads). Crates are not assets, so `00305`'s note applies.

## Steps

### Leg 0 — the generated files leave the repository, and the history is trimmed

1. `.gitignore` gains `archive/*/chunks/`, `archive/*/llm/`, `archive/*/summaries/`, `archive/*/_Summary.md`,
   `archive/*/_Polished.md`, `archive/*/map.yaml` and the derived reports — `assessment.tsv`, `defects.tsv`,
   `analysis.json`, `routes.tsv`, `confidence.tsv`, `yolo26-list-measurement.json`.
2. `git rm --cached` the already-tracked paths in one commit, so the working tree keeps every file.
3. `git-filter-repo` is installed at `/opt/homebrew/bin/git-filter-repo`; the history pass rewrites every commit that
   touched a generated path, and the reclamation is reported as measured, not estimated.
4. The public mirror is re-pushed (`README.md` → *Publishing to GitHub*, recurring `00009`,
   `scripts/publish_github.py`) so the two do not diverge, and **every existing clone re-clones** — said before the
   pass, not after.
5. `verify_integrity` tolerates the absent members through `REBUILDABLE_ARCHIVE_FILES`
   (`crates/archive/src/lib.rs:43`), the way it already does for `search_index.json` and `figures/`.
6. The reason is rewritten where it is kept — `README.md:243-256` and `GLOSSARY.md:21,24` — with the reader's sentence
   beside task `00251`, Fix 3's *"the archive ships in the repository"*, so the reversal is traceable.

#### Leg 0, landed 2026-12-18 — measured

| | Before | After |
| --- | --- | --- |
| Tracked files under `archive/` | **4 590** | **32** |
| `.git` | **268 MB** | **300 MB** — see below; the reclamation is **0 bytes** |
| Commits in `--all` | **635** | **621** |
| `git status` | clean | clean |
| Chunk files on disk | **4 529** | **4 529** |

The **32** are fourteen `cksum`, fifteen `integrity.json`, two `README.md` and `page_legacy_2026-12-11.html` — the
entry's own record and not its text.

**What the pass actually removed, measured rather than assumed.** `git log --all --name-only` over the pre-trim
history names **65 875** distinct paths under `archive/`, of which **65 666** are generated, plus **26** under an old
top-level `processing/summaries/` and **13** under `output/oracle/` — the capture's earlier home, since moved to
`tests/fixtures/oracle/` by task `00251`, Fix 2. **The capture's own 13 `map.yaml` stay tracked** on purpose: they are
the frozen reference the parity jobs diff against, not the product's output. **14** of the **635** commits changed
nothing but generated paths, so those are the only ones the rewrite pruned.

**Two corrections the pass forced, both recorded rather than silently fixed.** `--invert-paths` was missing from the
first run, which kept the generated paths and dropped everything else — HEAD's tree came out empty and the whole
repository read as untracked. It was restored from a `git bundle` of all refs (**258 MB**, taken before the pass,
because the repository keeps no remote and its history is the rollback source) and re-run with the flag. And the
second worktree, `/Users/r2/Desktop/Cruncher-opencode-batches` on `task/00332-opencode-batches`, held **4 556** staged
generated paths against the rewritten HEAD; its index was reset, which leaves the files on disk and untracked under
that branch's older `.gitignore` (**37** entries), and its branch picks up the new ignore rules when it lands.

**`REBUILDABLE_ARCHIVE_FILES` went from three names to fourteen** (`crates/archive/src/lib.rs`), and `rebuildable`
now distinguishes a **directory prefix** (a name ending in `/`) from an **exact file name**, because the list carries
both kinds: `chunks/` must take every chunk and `map.yaml` must take only the map. A test names the split
(`the_books_own_text_is_rebuildable_so_a_clone_without_it_still_verifies`). Two more derived folders the measurement
found and the original list did not name joined `.gitignore`: `archive/*/.summary-checkpoints/` (**261** paths ever
tracked under it) and `archive/_chunk_samples/`.

**The reclamation is 0 bytes, and the reason is two tags** (measured 2026-12-18, after legs A–H landed). Every branch
was rewritten: `main`, `feature/ui-chrome-and-figures` and `task/00332-opencode-batches` each carry **zero** generated
chunk paths, and the largest blob reachable from `HEAD` is `docs/figures/pair-candidates/sheet.png` at
**1 112 317** bytes — no chunk text at all. But `refs/tags/round-2` pins **59 075** of them and
`refs/tags/webui-round-1-close` pins **59 071**, so the pre-trim objects stay reachable and `git count-objects -vH`
reads `size-pack: 297.00 MiB` against the **268 MB** baseline. The **38 MB** this table carried was measured against
a repository that had not been rewritten, and `README.md`'s copy of it is corrected to the measured figure.

**Moving the tags is a policy call and not a silent one.** `CHANGELOG.md` → *What gets tagged, and nothing else* owns
what a tag names, and `round-2` and `webui-round-1-close` are round closes — re-pointing them at the rewritten history
would put a different commit under a name that records a round. So the gate's *"`​.git` smaller than 268 MB"* reads
**not met**, with the reason named here rather than worked around.

**Measured after:** `cargo test --workspace` **828 passed, 0 failed, 49 ignored**; clippy clean at both roots.

**The fresh clone, measured.** A clone of the repository holds **747** files, **32** under `archive/` and **no** book
text — two `README.md` and nothing else. `--verify-archive` on it reads:

```
✗ Archive is incomplete on this machine: Science_of_Everyday_Things_…_3eca697a132ba109
  513 members named by integrity.json are absent — 512 generated, 1 the archived original.
```

The bare ✗ that stood there before named nothing, so corruption and a machine that does not carry the book read the
same. `validity::absent_members` now names them (`crates/archive/src/validity.rs`), split by whether the member is
**derived** (`rebuildable`) or is `original.*`, which is **ignored by extension** and has never been in git — that
half is pre-existing and not a regression of this leg. The same entry on the working tree still verifies:
`✓ Archive integrity verified`, `Source, map, and chunk SHA-256 checksums match integrity.json`.

**The mirror carries a smaller snapshot.** `scripts/publish_github.py` force-pushed **748 files, 16.5 MB** to
`tobleron/cruncher` `main` (`ecab33a`), against the committed tree leg 0 started from — **5 305 files, 59.7 MB**, of
which `archive/` was **4 590 files, 44.6 MB**. The mirror is a snapshot and not this repository's history
(task `00221`), so a clone taken before the push shares no commit with one taken after it.

### Leg A — the page contract carries the style (`crates/extract`)

`read.rs:119` `span_lines` already splits a page's characters into runs on size and bold (`:127`
`unscaled_font_size()`, `:199-210` `bold`, `:209` `bold_font_name()`), and `:187`/`:193` `flush` builds
`LineFacts { text, size, bold, y, x }` (`engine/structure/typography.rs:23`). All of it stops inside the engine —
`PageText` (`crates/extract/src/lib.rs:79-153`) carries `text, ocr, images, folio, indents, columns, regions, edges`.

- Add **`PageText.spans`** — the runs, per line, carrying `text`, the unscaled size, `bold`, an **italic** flag and a
  **raised** mark against the line's own modal size and baseline. `#[serde(default)]`, documented as absent on a
  version-*N* document, in the same point space as `LineFacts.x`/`y`, version bumped.
- **Read `font_is_italic()`** — `pdfium-render` 0.9.7 exposes it at `src/pdf/document/page/text/char.rs:330`.
- **The constraint that makes this safe.** `chunk.rs:339-350` records that reading `page.columns` and the span lines
  for *assembly* took `paragraph-ends-on-a-word` **72 → 165** — worse. So `spans` carries style **beside** the line and
  the assembly keeps reading `page.text`, `page.columns` and `page.indents` as it does. The alignment of run *k* to
  line *n* is a step with its own test.

#### Leg A, landed 2026-12-18 — measured

**What landed.** `crates/extract/src/engine/style.rs` (new) reads the page's characters and ships one entry per
line, each carrying `text`, the size, `bold`, `italic` and a `Raised` mark. `PageText.spans`
(`crates/extract/src/lib.rs`) and `PageFacts.spans` (`engine/map/mod.rs`) carry it, `SCHEMA_VERSION` went **3 → 4**,
the field is `#[serde(default)]` and documented as absent on a version-3 document, and `MIN_SCHEMA_VERSION` still
reads **2**.

**Measured over the reference book**, `cargo test -p extract --test style_over_a_real_book -- --ignored`:

| | Measured | Against |
| --- | --- | --- |
| Pages carrying runs | **365 of 365** | every page |
| Lines shipped / bounded lines carried | **24 342 / 23 988** | one per page, see below |
| Runs carried | **97 430** | |
| Set above the body baseline | **199** | the plan's **211** powers of ten + **48** unit exponents |
| Set below it | **99** | the plan's **14** subscripts |
| Bold runs | **62** | **0** in every artefact today |
| Italic runs | **1 806** | **0**, and `grep italic` read **0 matches** over `crates/` and `ui/src/` |

**Three corrections, each found by measuring and not assumed.**

1. **`unscaled_font_size()` is 1.000 on every character of this book** while `scaled_font_size()` reads **54.000**
   and **63.750** on the title pages, because the document sets its type through the text matrix. The banding reads
   the scaled figure. *This is a finding for Leg D, not a fix here:* `read.rs:127` is the same call, which is why
   `LineFacts.size` carries no size and the typography leg answered **0 candidates over 365 pages**. Moving it moves
   `LineFacts.size` and the 42 % heading rule, so it belongs with the heading levels.
2. **The alignment is the stream's own line breaks.** Two inferred alignments were measured and are worse: grouping
   by baseline and matching the text read **26.9%** of the book's lines, and matching by count read **1.8%**,
   because a band's text carries no space where the bounded text has one (`"Neil Schlager,Editor"`) and one band
   merges two visual lines. The character stream carries the same `\r\n` the bounded text is split on, so a line is a
   segment of the stream. **The stream can carry a line the bounded text omits** — **24 342** against **23 988**, one
   per page on this book, an imposition stamp on page 1 (`"SET/V2Phys.tpgs 9/24/01 11:41 AM Page 1"`) that
   `PdfPageText::all` does not carry — so a reader finds one line's marks by its text and not by its index.
3. **A mark is small type against the line's body and off its baseline.** Without the size gate the same book read
   **5 905** raised and **8 454** lowered runs against **211** powers of ten, because a caption under a display line
   and the far column of a divided page are full-size runs at another baseline (`Below 1.00 of 10.00 "ciples that "`).
   With the gate — `SMALL_RATIO` against the body, and `RAISED_EM = 0.6` of the body — it reads **199** and **99**.

**The gate.** `--assess-entry` on the carried entry, after `cargo build --release`: **363** chunks assessed, **137**
in shape, **226** defecting, **1 331** rows over **15** classes — the same figures as before the leg, which is the
proof the assembly did not move. `cargo test --workspace` reads **836 passed, 0 failed, 50 ignored** over **49**
suites, and clippy is clean at both roots.

### Leg B — one module owns the marks (`crates/chunk/src/syntax.rs`, new)

`pub enum Form { AsciiDoc, Markdown }`, one function per mark — `heading(level, title)`, `item`, `figure`, `footnote`,
`emphasis`, `table`, `quote`, `sidebar`, `literal`, `thematic_break` — and the readers' predicates, so the defect
classes read the marks and not the syntax: `is_heading`, `level_of`, `is_item`, `is_figure`. Today those are literal
prefixes in `shape.rs:158-161`, `assess.rs:122,125,166-172,191`, `defects.rs:181,265,267,294,296,373,394`,
`seam.rs:176`, `captions.rs:265`, `display.rs:96,102`, `title_shape.rs:135,144,270,282,302` and `chunk.rs:637`.

#### Leg B, landed 2026-12-18 — measured

**What landed.** `crates/chunk/src/syntax.rs` (new, 8 tests) owns `Form { AsciiDoc, Markdown }`, one function per
mark — `heading`, `item`, `emphasis`, `figure`, `footnote`, `table`, `quote`, `sidebar`, `literal`,
`thematic_break` — and the readers' predicates: `level_of`, `is_heading`, `is_level`, `heading_title`, `is_item`,
`is_figure`, `is_emphasis`, `first_heading`. **[`FORM`] is the one place the choice is made**, so leg C's swap is
that constant and the derived writer's own argument.

**Two forms share more than the plan assumed**, and it is written down beside the module: a list item is `- ` in
both and emphasis is `*…*` in both, so `item` and `emphasis` take the form and ignore it. What genuinely differs
is the figure (`![alt](path)` against `image::path[alt]`), the footnote — CommonMark has none, `00305`'s whole
reason — and the layout blocks, which AsciiDoc has natively.

**Eleven files were routed through it**, and one outside `crates/chunk`: `chunk.rs` (7 emission sites and the
paragraph finder), `display.rs`, `figures.rs`, `headings.rs`, `shape.rs`, `assess.rs`, `defects.rs`, `seam.rs`,
`captions.rs`, `title_shape.rs` — whose own `first_line(content, "#")` is now `syntax::first_heading(content, 1)`,
kept **loose on purpose**, because tightening it would change which chunks the pass touches and the pass is
measured on 3 265 captured chunks that come back byte for byte — and `editorial/src/body.rs`, which reads the
chunk's leading heading through `chunk::syntax`.

**Two readers stay outside it, and why.** `summarize/src/assemble.rs:65` re-levels the **summary's** own chapter
markdown and `summarize` does not depend on `chunk`; `crates/chunk/examples/route.rs:94` and the test assertions
are fixtures, not the pipeline. Both are named for leg G.

**The gate, measured three ways.**

| Check | Result |
| --- | --- |
| The 363 chunk files, pre-leg-B build against post-leg-B build | **byte-identical** (`diff -r`, 0 lines) |
| `map.yaml` | **6 943 lines both**, differing only in `processed_at` |
| `--assess-entry` over the carried entry | **363** assessed, **137** in shape, **226** defecting, **1 331** rows, **15** classes — unchanged |
| `cargo test -p chunk --lib` | **310 passed, 0 failed** (302 before the leg, plus the 8 new tests) |
| `cargo test --workspace` | **844 passed, 0 failed, 50 ignored** |
| clippy, both roots | clean |

The byte-identity proof was taken against a **detached worktree at `e11005b98`** rather than against the archive,
because the archive's own chunks predate several commits: against them 359 of 363 bodies differ, and every
difference is the **title line** — the archive was carried from a run with `DATA_CRUNCHER_GENERATE_TITLES=1` and
the fresh run has no endpoint. Same input, same book, two builds: nothing moved.

### Leg C — the two writers, with the syntax swapped

`chunk.rs:153` `# {title}` → `= {title}`; `:156` `*{part}*` (`:285` `part_of`) → an emphasis line or a `discrete`
heading; `:364` and `:485` `## {}` → `== {}`; `:382` `- {entry}` → an AsciiDoc list item; `headings.rs:623` `marked`
(`:626`); `display.rs:71`; `figures.rs:104` `![alt](path)` → `image::path[alt]`; `title_shape.rs:62,94,282,299`.
`chunk.rs:229`'s `format!("Footnote (p. {}): {note}", page.n)` stops being a literal line. `crates/chunk/src/llm.rs`
(new) carries `pub fn derive(chunks: &[Chunk], entries: &[MapEntry]) -> Vec<(String, String)>` — a rendering of
`Form::Markdown` plus the compaction, not a parse of the AsciiDoc, so the two copies cannot drift about what the book
says. `chunk.rs:92` `paged_name` keeps `{:05}_{title}` and takes the extension as an argument; `:45`
`safe_filename_component` is unchanged. `crates/cli/src/commands/chunk.rs:250` `publish` (`:259-265`) writes both
directories; `crates/archive/src/writer.rs:24-41` `Entry` carries a second vector beside `chunks`, written at
`:192-194`, and **`writer.rs:94-95`'s integrity scope naming `chunks/*.md`** names the AsciiDoc.

#### Leg C, landed 2026-12-18 — measured

**What landed.** `syntax::FORM` is [`Form::AsciiDoc`] and the form is threaded through every emitting function, so
`chunks/*.adoc` is the canonical edition and `llm/*.md` is the derived copy. `crates/chunk/src/llm.rs` (new) exposes
`derive(document, target, titles, plates, topics)`, which runs the same `chunks_in` with [`Form::Markdown`] — the
same arguments and the same structure pass, so the two copies carry one title per entry and neither is a parse of
the other. All three writers publish both directories: `cli/chunk.rs` `publish`, `cli/ingest.rs` (whose entry
writer now takes one `Payload` per concern rather than eight positional arguments, which clippy's
`too_many_arguments` forced), and `cli/run.rs`, which writes `llm/` beside `chunks/` in a run's own artefacts.
`archive::writer::Entry` carries `derived`, `core_files` walks `chunks` as `.adoc` and `llm` as `.md`, the
integrity scope reads *"cksum, original source, map.yaml, chunks/*.adoc, llm/*.md, and figures/*.png"*, and
`archive::validity` counts **either** extension in `chunks/` — the **14** live entries on this machine were carried
before the migration and hold `.md`, and reading one extension reported a migration as corruption (**14** invalid
of **14**).

**The reader half of the leg, which the measurement forced.** Leg B's gate was that no `format!("## {}")` survived
outside `syntax`, and that held — but **twelve readers still keyed on the literal `#`**, so the canonical copy was
written in one syntax and read in another. Measured on the first run of the swapped syntax: **1 295 bare `==` lines**
in the canonical copy against **0** in the derived one, and **12** chunk files whose heading counts disagreed. The
cause is `chunk.rs:425` `.filter(|block| block.starts_with('#'))` and its eleven siblings: the passes that reshape
a chunk never saw an AsciiDoc heading. `syntax` gained `carries_a_mark(line, form)` and `strip_marks(line, form)`,
asked by the form where one is in scope and by the loose `is_heading` where none is, and after that routing:
**1 295 → 0** bare lines, **12 → 2** disagreeing files, and the two copies carry the same **1 305** headings.

**The cost of the loose reader, measured rather than assumed.** Over the **363** chunks exactly **one** line opens
with `=` — `= (100 lb/1.36) = 73.53 lb…`, an equation — which AsciiDoc reads as a level-1 heading and CommonMark
does not, and **zero** canonical lines open with `#`. One line in **2 605**. The two disagreeing files are
`00233`/`00234`: the same caption-and-footnote block sits in the first chunk on one side and the second on the
other, because the markdown footnote line (`Footnote (p. 235): Temperature`, 32 characters) is longer than the
native one (`footnote:[Temperature]`, 22) and the assembly's boundary reads the length. Both runs of one build are
**byte-identical to each other**, so it is a form cost and not nondeterminism.

**Leg G's repointing was pulled forward, because leg C's publication broke it.** Once `chunks/` carries `.adoc`,
the eight readers filtering `starts_with("chunks/") && ends_with(".md")` find nothing: measured,
`--build-index` reported *"no chunks"* and `--assess-entry` assessed **0** over the carried entry. `archive` now
exposes `is_derived_chunk(path)` and `cli/{list,index,quality,assess}.rs`, `chat/entry.rs`, `chat/cross.rs` and
`phases/phase.rs` ask it. `chat::Entry` reads **`llm/` when the entry carries it and `chunks/` when it does not**,
because the **14** live entries have no `llm/` — with `llm/` asked for alone both chat parity jobs, which run on
every test, came back *"No relevant chunks found"* over an entry whose chunks are on disk. The fallback retires
when the entries are re-carried. `copy_good` had the same literal, so the triage copied **no file for any row**
while `tmp_bad_chunks/` held **284** stale files: `kept` printed **0** over **363** assessed.

**The gate, measured.**

| Check | Result |
| --- | --- |
| `llm/*.md` against the pre-migration markdown, all **363** | **byte-identical** (`diff -r`, **0** lines) |
| `map.yaml` | **6 943** lines both, **0** apart from `processed_at` |
| Two runs of one build, each copy against itself | **0** diff lines both |
| Canonical against derived: chunk count | **363 / 363** |
| Canonical against derived: headings | **1 305 / 1 305**, the same titles |
| Bare heading lines | **0 / 0** (from **1 295 / 0**) |
| Reader's cycle on the carried entry | `--verify-checksum` OK, `--verify-archive` ✓, `--build-index` **built, 363 chunks** |
| `--assess-entry` | **363** assessed, **137** in shape, **226** defecting, **15** classes, **1 333** rows; `tmp_good_chunks/` **137**, `tmp_bad_chunks/` **226** |
| `cargo test --workspace` | **847 passed, 0 failed, 50 ignored** over **49** suites |
| clippy, both roots | clean |

**The one figure that moved, and why.** `1 331 → 1 333` rows. It is **not** the reader change: rebuilding with the
pre-migration predicate reads **1 333** too, so the routing moved **0** rows. The two rows are this run's copies
carrying `untitled` names, where the entry's earlier chunks carried generated titles — which is the title pass at
the close (`DATA_CRUNCHER_GENERATE_TITLES=1`) and not a defect of the syntax.

### Leg D — heading levels and titles

**The level comes from position, not from the label.** `regions.rs:54` keeps `TITLE_LABELS = ["paragraph_title"]` alone
because `doc_title` on page 9 carries the running head `FRAME OF REFERENCE`, and `regions.rs:68` puts `doc_title` in
`SUBTITLE_LABELS` because page 22's `REAL-LIFE / APPLICATIONS` is read at **0.870**. So: a `doc_title` that repeats
across pages is furniture; one that does not is a level-1 heading; `paragraph_title` is level 2; a run-in heading
located inside a paragraph by `headings::promote`/`promote_edge`/`promote_edges` (`:508,531,566`) is level 3.
`running_head.rs` owns the repetition test (`HEAD_OPENING_RATE = 7`, `carries_a_title_run`, `is_capitals`).
`Chunk.level` (`chunk.rs:66-74`) and `MapEntry.level` (`map.rs:80`, written at `:180`) already carry an integer.

#### Leg D, half landed 2026-12-18 — measured

**What landed.** The level comes from **position**, not from the label, and it is written down beside the route
that reaches it: `headings::RUN_IN_LEVEL` is **3**, so a heading located inside a paragraph sits one level below
the page's own headings, which `chunk.rs` writes at level 2 from `paragraph_title`. And `regions::titles` admits
a `doc_title` **only where the book does not repeat it**, asking with `prose::Furniture` — the book's own
repetition set — rather than with a count of this book. Seven `headings` assertions and one `chunk` filter moved
with the rule, and `regions` gained the test that decides it: a head the book does not repeat is a heading by
position, the same label on a head the book repeats is furniture.

**The gate's first condition, met.** `###` reads **12** over the **363**, against **0** before the leg. The total
is **1 305** on both sides and unmoved — **5** at level 1, **1 288** at level 2, **12** at level 3 — so twelve
headings that were written one level down as run-ins are now the page's own, and nothing was added or lost.
`map.yaml` is **0** lines apart from `processed_at`. The derived copy's diff against the pre-migration output is
**48 lines, every one a heading mark**: 24 headings moved and nothing else moved.

| | Before the leg | After |
| --- | --- | --- |
| Level 1 | 5 | **5** |
| Level 2 | 1 300 | **1 288** |
| Level 3 | **0** | **12** |
| Total | 1 305 | **1 305** |

**The gate's second condition, not met, and the reason measured.** Page 9 still writes `## FRAME OF REFERENCE`.
The repetition set is built from **the page's own text lines**, and a `doc_title` region's text is not among them
on every page: `crates/chunk/examples/furniture.rs -- --heads` now prints the set, and over pages 2–97 the book
carries **73** repeated patterns — all **73** surviving the case fold — which reach **3** of the **19** column
heads: `KINEMATICS AND DYNAMICS` on page 19 and `KEY TERMS` on pages 31, 71 and 80. `FRAME OF REFERENCE` on page
9 reads **false**. So the rule fires where the set reaches and not where it does not, and leg D's remaining half
is to build the repetition set from the **regions** as well as the page's text.

**Two things measured on the way, and kept because they are the reason.** The footer's bar is **30** pages and a
section's even pages print the section's name, so `Furniture::lines` cannot answer this question — `prose.rs:979`
already records the section heads at **5 to 14** pages each, which is why `head_patterns` exists at the head's own
bar of **two**. And the case fold was needed: the book prints a section's name two ways, `Frame of Reference` on
its opener and `FRAME OF REFERENCE` in the running head, so a case-sensitive match against a mixed-case pattern
moved **nothing at all** — measured, both readings gave **5 / 1 288 / 12**.

**Tests and lint.** `cargo test -p chunk --lib` **313 passed, 0 failed**. `cargo test --workspace` **847 passed,
0 failed, 50 ignored** over **49** suites. clippy clean at both roots.

#### Leg D, landed 2026-12-18 — measured

**What landed, in two moves.** First the repetition set came from **the model's own labels** rather than from the
page's text: `prose::Furniture` carries `heads`, the `doc_title` texts the book prints on more than one page at the
head's own bar of two, case-folded, and `chunk::for_paged` builds it over every page. Measured: **847 passed,
0 failed**, `map.yaml` unmoved, and the level counts moved by **one heading** — level 2 **1 288 → 1 287**, level 3
**12 → 13**. Page 9 was still `## FRAME OF REFERENCE`, and the instrument named why: the book carries **3** counted
column heads, `REAL-LIFE APPLICATIONS` (p22) is one of them and `FRAME OF REFERENCE` (p9) is not.

**Then the bar was measured against the whole book, and it reversed the label set's own reason.**
`furniture.rs -- --head-counts` counts every `doc_title` text by how many pages carry it: the book has **34**
distinct texts over **48** regions, of which `KEY TERMS` on **9** pages and `REAL-LIFE APPLICATIONS` on **6** are
the two that repeat — `THERMODYNAMICS` on 2 — and the other **31** print on exactly **one** page. Raising the bar
to 3 loses `THERMODYNAMICS` and gains nothing; lowering it to 1 promotes **34**, running heads included. **Two is
the seam**, and it is where the leg already stood.

So `regions.rs:54`'s note was measured against the *label* and not against the *page*: page 9's running head is
`SCIENCE OF EVERYDAY THINGS` and `VOLUME 2: REAL-LIFE PHYSICS`, both already taken by count — the instrument prints
all three as furniture on pages 9 and 19 — and `FRAME OF REFERENCE` is the **chapter's name**. So `regions` gained
`chapter_titles`, the `doc_title` half of `titles` read through one shared predicate, and `chunk.rs` writes those
at **level 1** where every heading was written at one constant depth.

| | Before the leg | After |
| --- | --- | --- |
| Level 1 | 5 | **27** |
| Level 2 | 1 287 | **1 265** |
| Level 3 | 13 | **13** |
| Total | 1 305 | **1 305** |

**The gate, met on all three conditions.** `###` reads **13** against **0** before the leg. **0** running heads are
promoted on p9, p19 and p22: the running heads on those pages are the book's title lines and the folio, taken by
count, and the two `FRAME OF REFERENCE` headings that remain (`00016`, `00300`) are level **2** and unmoved from the
previous run — section headings inside the chapter, not the column head. The seven chunks the reader named each
still carry the class that describes them: `00015` Relativity, `00058` friction, `00164` the hydraulic press,
`00265` frequency, `00294` holographic memory, `00320` light and electromagnetism, `00358` fluorescence.

**The diff, and what it moved.** **86 lines** against the previous run, **28** of them heading marks, every one a
chapter name moving up a level — `INTRODUCTION`, `FRICTION`, `PROJECTILE MOTION`, `TORQUE`, `AERODYNAMICS`,
`PRESSURE`, `ELASTICITY`, `ENERGY`, `TEMPERATURE`, `RESONANCE`, `DIFFRACTION`. The **26** level-1 chunks are the
front matter and the book's own chapter openers: `00000_Cover`, `00002_Copyright`, `00003_Table Of Contents`,
`00008_Frame of Reference`, `00026_Density and Volume`, `00032_Conservation Laws`, `00048_Centripetal Force`,
`00062_Laws of Motion`, `00095_Fluid Mechanics`, `00241_Thermal Expansion`, `00295_Doppler Effect` and the rest.

**`map.yaml` gained eight chapter titles, measured.** Eight entries carried `title: ''` and now name themselves —
`Frame of Reference`, `Density and Volume`, `Conservation Laws`, `Centripetal Force`, `Laws of Motion`,
`Fluid Mechanics`, `Thermal Expansion`, `Doppler Effect`. That is **16** diff lines and no other change.

**The derived copy agrees with the canonical one**: **26 / 1 265 / 13**, the same **1 305**, one fewer level-1 line
only because the cover's own title line is the document's title attribute on that side.

**Tests and lint.** `cargo test -p chunk --lib` **314 passed, 0 failed** — the new reader test decides both halves:
a chapter name the book does not repeat is the chapter's own, a sub-title under the column head is not, and a
repeated head is furniture. `cargo test --workspace --no-fail-fast` **848 passed, 0 failed, 50 ignored** over **49**
suites. clippy clean at both roots.

### Leg E — the four preservations

1. **Per-character style** — `*bold*`, `_italic_`, `^raised^`, `~lowered~`, so the **211**, **48** and **14** flattened
   runs stop being digits. The **6** split capital words (`ELECTROMAGNET IC`, `HOLOGRAPH IC`, `KELV IN`, `KINET IC`,
   `ULTR ASON`) are letter-spacing, not style, and stay with `tracking.rs`.
2. **Native footnotes** — `regions::footnotes()` (`regions.rs:89`) and `FOOTNOTE_LABELS` (`:83`) already exist; the
   marker goes inline as `footnote:[…]` and the note stays at the foot of the chunk, which is `00328`'s decided form
   made native. Against **192** marker strings over **82** chunks and **44** in the source.
3. **Tables from the 7 `table` regions** — `Region` (`engine/layout.rs:59-70`) carries `label`, `score`, `x`, `y`,
   `right`, `bottom` and `text`, so the box and the page's text inside it are there and **the cells are not**. Add
   `table` to a label set, group the page's lines inside each box, lay them out by the box's own column edges as `|===`
   or `,===`. **Measured before written** — 7 boxes on 365 pages is a small set and the cell recovery can fail.
4. **Indentation and centring** — `PageText.indents` (`lib.rs:114`) and `page.edges` (`:153`) choose the block: quote
   `____`, sidebar `****`, example `====`, literal `....`.

**The reader's two-column exception.** `page.columns` (`lib.rs:129`) is read column by column and stays that way — a
divided page is not a layout the reader is shown — with the one exception of a `table` region inside it.
`chunk.rs:339-350` is the reason the columns stay a reading and not a layout.

#### Leg E step 1, landed 2026-12-18 — measured: the per-character style

**Two new modules, one per concern.** `crates/chunk/src/spans.rs` answers **which run belongs to which line** — the
alignment, which leg A's gate called a step with its own test — and `syntax` gained the four writers (`bold`,
`italic`, `superscript`, `subscript`), all four the same in both forms against the format's own reference. The marks
reach the writer at `chunk.rs`'s `prose_blocks`, **beside** `page.text` and not instead of it, which is the
constraint `chunk.rs:339-350` records.

**The alignment, measured over the whole book** (`crates/chunk/examples/style.rs`, new): **365 of 365** pages carry
runs, **24 342** span lines against **23 988** text lines and **97 430** runs, and **23 961** of the span lines open
on one of their page's own text lines. The counts differ, which is why the pairing is on what a line *starts with*
and an unplaceable run line carries nothing rather than landing on the nearest line.

**The marks over the 363**, after the two bars below: **163** superscripts, **107** subscripts and **1 419** italics
over **66** chunks — against **0** of every kind before the leg. The powers of ten are the reader's own: `10^6^`
**13**, `10^3^` **12**, `10^9^` **7**, `10^25^` **5**, `10^-5^` **5**.

**Two false marks, both found by running the book and both measured rather than reasoned about.**

The first wrote every raised run, and produced `^Structure of Matter^`, `^Thermodynamics^`, `^Molecular Dynamics^`
and `^Ultrasonics^` — page titles read as raised against the body. **Two of the book's run-in headings went with
them** (`=== MatterSTRUCTURE OF MATTER`, `=== THERMODYNAMICS Thermodynamics`), because a title that arrives marked no
longer matches the reading `headings::classify` compares it against. Tracing one gave the fact: page 201 prints
`Structure of MatterSTRUCTURE OF MAT TER` — the running head at **2.00 pt** on a line whose largest run is **24.00**,
which is *smaller* than the title, so a one-sided test admitted it. `-- --ratios` over the whole book shows the two
populations do not meet:

| Size against the line's largest | Raised runs |
| --- | --- |
| 0.05–0.10 | **17** — another block of type on the same printed line |
| 0.10–0.45 | **0** — nothing |
| 0.45–0.80 | **459** — the scripts, **431** of them at 0.65–0.70 |
| above 0.80 | **0** — `style::SMALL_RATIO` assigns no raised mark above it |

So the floor is **0.4**, taken from the gap and not from either population's edge, and the ceiling is the engine's
own `SMALL_RATIO` (**0.85**).

The second survived that band: a whole sentence arriving as `^sec2—it is easy to obtain her mass…^`. `-- --lengths`
separates the two kinds and gives the ceiling — of the **464** raised runs the writer marks, **441** hold one or two
characters, **19** hold three to five, **4** hold six to ten and **none** holds more than ten, while every run above
ten in the book (**361** at eleven to twenty, **467** at twenty-one to fifty) is an *italic*, which legitimately
holds a phrase. So the ceiling is **10 characters** and it binds the script alone.

| | Before the leg | After |
| --- | --- | --- |
| Superscripts | **0** | **163**, longest **3** characters |
| Subscripts | **0** | **107** |
| Italics | **0** | **1 419** |
| Bold | **0** | written by the same predicate |
| Heading levels | 27 / 1 265 / 13 | **27 / 1 265 / 13** |
| `map.yaml` | — | **2** lines, `processed_at` only |
| Chunk files | 363 / 363 | **363 / 363** |

**Tests and lint.** `cargo test -p chunk --lib` **325 passed, 0 failed** — seven of them in `spans`, and four of
those came from a run over the book rather than from a unit: the inverted slice on an all-whitespace run
(`byte range starts at 1 but ends at 0`, which the suite passed while the run panicked) and the two false marks
above. `cargo test --workspace --no-fail-fast` **859 passed, 0 failed, 50 ignored** over **49** suites. clippy clean
at both roots.

#### Leg E step 2, landed 2026-12-18 — measured: native footnotes

**A footnote is a note and the page prints it over several lines.** `regions::footnotes` returned **every line** the
footnote regions carry, so one note printed over four lines arrived as four footnotes cut mid-sentence — `…THIS
KICK,` on one and `…WITH A VELOCITY IN THE OPPOSITE DIRECTION…` on the next. Measured over the **363** before the
change: **150** native footnotes, of which **69** held a single word and **16** held two — **85 were fragments**.

One region is now one note, its own lines joined; two regions stay two notes, and a region carrying nothing is
dropped rather than written as an empty footnote.

| | Before | After |
| --- | --- | --- |
| Footnotes | **150** | **79** — the source's own **79** regions (76 `vision_footnote` + 3 `footnote`) |
| Holding one word | **69** | **15** |
| Chunks carrying one | 54 | **54** |

The notes come back whole: *"AS THIS HUNTER FIRES HIS RIFLE, THE RIFLE PRODUCES A BACKWARD “KICK” AGAINST HIS
SHOULDER. THIS KICK, WITH A VELOCITY IN THE OPPOSITE DIRECTION OF THE BULLET'S TRAJECTORY, HAS A MOMENTUM EXACTLY
THE SAME AS THAT OF THE BULLET ITSELF: HENCE MOMENTUM IS CONSERVED."* Against the plan's own figures — **192**
marker strings over **82** chunks and **44** in the source — the count is now the source's exactly.

**The inline marker is still not written**, and the reason is `00328`'s: the layout model gives a note's box and
text but no link to the sentence that cites it, so placing a marker would be a guess.

**Nothing else moved**: heading levels **27 / 1 265 / 13**, `map.yaml` **2** lines apart, **363 / 363** files, the
marks intact at **163 / 107 / 1 419**. `cargo test -p chunk --lib` **325 passed**, `cargo test --workspace`
**859 passed, 0 failed** over **49** suites, clippy clean at both roots.

#### Leg E step 3, measured 2026-12-18 — the seven boxes are glossaries, not tables

**The plan's step 3 asked for tables and the pages print none.** `furniture.rs -- --tables` over the whole book
finds **7** boxes on **365** pages, scores **0.36–0.82**, and every one carries **43 to 62 lines** of
`TERM: definition` pairs wrapped across lines in **one** column — no second cell on any line, and no column edges
to lay a grid out by. The pairs number **94** over **356** lines.

**And the terms already reach the chunks.** All **94** of them appear in the **363**, and **88** of them as a
heading over their own definition — `== AIRFOIL` over *"The design of an airplane's wing when seen from the end…"*.
So this is a question of form and not of reach, which is what the plan's own note predicted: *"the cell recovery is
the part that can fail."* It fails, because there is nothing to recover.

**The form is therefore left as it is, and the reason is written down.** `|===` would be wrong for a box with no
grid, and a description list would take the term off the heading levels the book's own hierarchy sits on — the tie-break
is the one that serves the reader's accuracy, and `== TERM` over its definition is the accurate reading of a page
that prints a term above its definition. The gate figure moves from **0 of 7** to **7 of 7 boxes reaching a chunk**,
as the glossary they are.

**What is left in these boxes is the fusion**, which is `00331`'s class and not this leg's: the definition arrives
joined — `The design of an airplane'swing` — because the page prints `airplane's` at the end of a line and `wing` at
the start of the next and the join takes no space. That is `glossary-fused-into-prose`, **81** rows.

#### Leg E step 4, measured 2026-12-18 — the book prints no indentation to lay out

`furniture.rs -- --indents` over the whole book gives three numbers, and they answer the step rather than deferring
it:

| | Measured |
| --- | --- |
| Pages carrying indents | **330 of 365** |
| Indent fragments | **2 179** — **2 141** in the body, **38** on the front matter |
| Pages carrying an edge reading (`page.edges`) | **0 of 365** |
| Lines set in from the margin | **0** |
| Lines centred on the page | **0** |

**The fragments are paragraph openings**, and the book already uses them: page 21's are *"Actually, Aristotle's
id…", "THE FOUR ELEMENTS. Accor…", "The differing weights an…"*, page 24's *"According to Galileo's p…"*.
`prose_blocks` passes `page.indents` to `prose::paragraphs` as the fragments that break the body, so **2 141** of
them are already doing that work and `0` indented lines is not a lost reading.

**What a layout block would need is not there.** A quote, a verse line or an example is a paragraph **set in beside
the margin**, and the fact that says so is `page.edges` — the left edge of every span line — which is **empty on
every one of the 365 pages**. So `0` lines are set in and `0` are centred, and the rule has no fact to stand on in
this book.

**The rule is therefore not written as a module**, and the reason is the deletion test: a module nothing calls is a
pass-through, and the only predicate available today would fire on nothing. The step stays open with the number
beside it, which is the plan's own discipline — *measured before written* — and the standing rule's: a book that
prints nothing of a kind reads **0** for that kind rather than being excluded from it.

**Leg E is measured to its end**: the style (**163 / 107 / 1 419**), the footnotes (**79**, the source's own count)
and the two facts above.

### Leg F — the derived copy

`crates/chunk/src/llm.rs`: **the front matter becomes one file** — cover title, description, preface, foreword, and the
contents as **`title: page`** lines, the reader's own example. `front_matter::Kind` (`front_matter.rs:50`),
`kind_of`/`name_for` (`:178`) name the pages and `00331` round 2's one-entry-per-kind split is what the compaction
merges back. **The contents come from `map.yaml`, not from the page's dot runs** — `structure::from_outline` already
turns the contents page into outline entries and `MapEntry` (`map.rs:78-104`) carries `start_page`/`end_page`/
`page_range`; `contents::expand` (`contents.rs:47`) returns `Run::Entries` with each line's own leader, which is the
canonical copy's form. `MIN_ENTRIES = 40` (`front_matter.rs:97`) is the bar the contents page passes at **44**. Body
chunks keep the page citation and drop the layout space.

**Leg F, landed 2026-12-18 — measured.** `llm.rs`'s `compact` merges the front matter into one file and rewrites the
dot runs as `title: page`, and the run over the book gives **363** canonical files against **360** derived, with
`00000_Front matter.md` carrying the four front-matter pages: **6 125 → 4 593** bytes. The whole derived copy is
**1 223 401 → 1 221 894** bytes, **1 507** smaller. **24** dot runs became citations — `- Frame of Reference: 3`,
`- Kinematics and Dynamics: 13`, `- Density and Volume: 21` — and **13** leaders remain, on the pages that print none.

**What the gate found, and it was not the compaction.** Measured over the **359** chunks present on both sides, the
two copies disagreed about what the page said on **73** of them: `00251` ended mid-sentence on the canonical side and
carried the caption, the figure and the note on the derived one, and `00010` closed on `Footnote (p.` with
`11): Wave Motion` opening `00011`. The cause is `sentences.rs:41`'s `last_sentence_end`, which takes the period
inside `p. 11` as a sentence end — so the derived copy's own footnote marker closed a sentence at `p.` and cut the
note in two, while the canonical `footnote:[Wave Motion]` carries no period and cut nowhere. **The divergence predates
leg F** — the same **73** chunks and the same deltas are in `legE5`, taken before the compaction landed — so it is a
leg-C residue the gate exposed rather than one the compaction made.

**The guard, and the measurement that fixed it.** A period followed by a digit is not a sentence end: `p. 11`, `10.5`
and `Fig. 3` all put a number after the period and no sentence in this book opens on one. The first version guarded
`characters[after]` and **did nothing**, because `p. 11` puts a space first — the guard has to read past the
whitespace to the next word. After it: **73 → 18** chunks move content, and the two copies carry **the same text
character for character** — **1 197 323** characters on both sides of the body, identical to the last character. Every
remaining difference is a mark's own length: `00187`'s **24** bytes disappear once the marks are normalised away, and
the two normalised texts diff empty. `cargo test -p chunk --lib` **329 passed, 0 failed**; the workspace **863
passed, 0 failed**; clippy clean at both roots.

**The gate, condition by condition, as measured.**

| Condition | Measured |
| --- | --- |
| One front-matter file per book | **Met** — **360** derived files, one `00000_Front matter.md` over pages 1-3 |
| Every `title: page` line resolves to a real `map.yaml` entry | **39 of 42**, measured after the title pass — and the test is **containment**, not equality, because the generated names are composites. **271 of the 363** run past four words (`General Concepts Frame of Reference Kinematics and Dynamics`), so the book's own printed chapter name is a substring of the entry and not the entry. The **3** that resolve on nothing: `Introduction: v Advisory Board` (two entries fused on one printed line), `Bernoulli’s Principle` (page 112, a chapter the pass did not name) and `General Subject Index` (page 373, the index at the back, whose printed page runs past the book's **365** pages) |
| The derived copy is smaller per chunk | **Smaller as a book — 1 507 bytes. Equal per chunk — 3 391 on both sides**, and **25 bytes larger** across the 359 shared body chunks, because the markdown marks are a hair longer than the AsciiDoc ones in **18** chunks. The plan's body compactions have no fact left in this book: the running heads and folios are already dropped by the furniture route, `00328` keeps the note at the foot, `00335` owns the figure description and leg E step 3 measured that the **7** `table` boxes are glossaries with no grid |

One citation reads `General Subject Index: 373` in a **365**-page book, which is a **printed** page and not a PDF
page — `map.yaml` carries both, and the citation is the printed one the reader sees.

**The title pass ran, and it moved the second condition the other way before settling it.** `DATA_CRUNCHER_GENERATE_TITLES=1`
over the book named **363 of 363** entries and left **0** `untitled`, so the first measurement above — **8 of 42**, taken
while **351** entries carried `''` — was re-taken on the titled set and came back **5 of 42** on exact matching. The
reason is that the generated names are **composites**: the model named each group by what it holds, and **271 of the
363** run past four words. So equality is the wrong test for a contents line, and **containment** is the right one —
**39 of 42** resolve that way, and the **3** that do not are named above.

**The contents stay the book's own printed names**, and that is measured rather than a preference: a generated title
is a composite of a whole group, so taking the map's title verbatim would replace `Aerodynamics` with
*General Concepts Frame of Reference Kinematics and Dynamics* — the page's own name is the accurate one, and the
citation is what a reader of the contents needs.

### Leg G — the repointing, the tree and the documents

The filters: `commands/index.rs:31` · `chat/src/entry.rs:72,81` · `chat/src/chunks.rs:64,98-107,70,78,124` ·
`chat/src/budget.rs:40-70` · `chat/src/cross.rs:113` · `commands/summarise.rs:148,160` · `commands/polished.rs:141,162-166` ·
`summarize/src/polished.rs:167,208-227` · `editorial/src/body.rs:15-84`, `document.rs:50`, `provenance.rs:66`,
`run.rs:270-298` · `ui/src/library.rs:211,278-298`, `ui/src/search.rs:81-82`. Each is a directory or extension
constant, not a rule, and `ui/src/library.rs:222-235` reads the `00078_Title` convention out of the **file name**, which
is unchanged. `crates/phases/src/phase.rs:254`'s artefact note names both directories.

The documents that would drift: `README.md:202-226` (the tree — its `chunk_001_Title.md` naming is stale against
`paged_name`'s `{:05}_` anyway, and it gains `llm/` and `.adoc`), `README.md:243-256` (the tracked-file figures, now
**zero**), `GLOSSARY.md:21,24`, `docs/markup-formats.md` → *The decision*, `AGENTS.md` → *Rust*, and `00305`/`00295`/
`00303` re-read against the reversed direction.

**Leg G, landed 2026-12-18 — measured.** Seven of the ten filters were already repointed by leg C — `index.rs`
carries the `llm` fixture, `chat/src/entry.rs:76` and `ui/src/library.rs:45` each hold a `chunk_dir` selector, and
`phases/src/phase.rs:252-253` names both directories. What leg G added is the **directory half** of the question,
asked once: `archive::chunk_dir(entry)` beside `archive::is_derived_chunk`, over two named constants
(`CANONICAL_CHUNKS_DIR`, `DERIVED_CHUNKS_DIR`) so the pair cannot drift, and the three readers that still named
`chunks/` literal now go through it — `commands/summarise.rs:41`, `commands/polished.rs:39` and `:56`. Measured:
`cargo test -p archive --lib` **14 passed, 0 failed**, the workspace **865 passed, 0 failed**, clippy clean at both
roots, and the new test covers both halves — an entry carrying `llm/` reads `llm/`, and one carried before the
migration still reads `chunks/`.

**`summarize/src/polished.rs:159` is not a filter and was left alone**, because it globs `polished_chapters/`, the
intermediate directory pass 1 writes, and that directory's own naming is internal to the two passes.

**The documents, as written.** `README.md`'s tree now carries both directories with the `{:05}_{title}` names and
the measured sentence beside them — **1 197 323** characters on each side. `GLOSSARY.md`'s integrity row names
`chunks/*.adoc` and `llm/*.md`; its **chunk** row states the two files as one assembly read two ways; its published-
artefacts row reverses to *"AsciiDoc is the stored form and markdown is derived from it"* with the reader's sentence
beside it. `docs/markup-formats.md` → *The decision* carries a dated **reversal** paragraph and all three rows turned
— *The stored form* is AsciiDoc, *The derived copy* is CommonMark, and the row that held *"AsciiDoc, as the stored
form"* out is **taken**, because the reopener it named is the one that fired. `AGENTS.md` → *Rust* records that the
stored form **takes no dependency at all**, since writing AsciiDoc is string building, and that `asciidocr`,
`asciidoc-parser` and `tree-sitter-asciidoc` stay out for that reason.

### Leg H — the parity jobs are kept, repointed, and the figures re-measured

**The reader, 2026-12-18: *"ok then do not delete them."*** So all **16** stay, with `legacy/scripts/`, the capture and
the pure-Python suites. What the migration asks of them is measured, not assumed:

| Job | What it reads | What the migration asks |
| --- | --- | --- |
| `search/tests/index_parity.rs` | `entry.join("chunks")` at `:33`, filtered by extension at `:40` | **Repoint at `llm/`** — it rebuilds the index from the chunk directory |
| `cli/tests/chat_parity.rs`, `cli/tests/chat_cli_parity.rs` | The live archive's entry (`archive` ×7 and ×12) | **Repoint at `llm/`** — both run on every test, no `#[ignore]` |
| `cli/tests/chunk_parity.rs:192-193` | Asserts `["00000_Document text.md"]` | **The extension is asserted**, so it takes the new one |
| `chunk/tests/oracle_parity.rs` | The capture's `chunks/`, **3 265** files, `#[ignore]` ×4 | **Stays disagreeing** — it reproduces a frozen `.md` capture the product has outgrown, and is left switched off |
| `cli/tests/polished_parity.rs:30-31`, `summarize/tests/polished_parity.rs` | Their own fixtures, written as `# Title\n\n*Source: …*` | **Unaffected** — self-contained, and both run on every test |
| `summarize/tests/markdown_parity.rs`, `cli/tests/summary_parity.rs` | `summaries/` | **Unaffected** by the chunk format; `summaries/` leaves git in leg 0 |
| The rest | `hits.json`, `_editorial_expectations.json`, the engine's own JSON | **Unaffected** |

So the keeping costs **three repointings and one extension assertion**, and one job — `oracle_parity` — stays a
disagreement that is switched off rather than a gate. Re-run the reader's cycle — `crunch --chunk`, `rm -f` the entry's
chunk files before copying, `--build-index`, `--verify-archive`, `--assess-entry` — and re-measure every figure.

**Leg H, landed 2026-12-18 — measured.** Two of the four repointings were already done: `chunk_parity` asserts both
directories and both extensions (`00000_Document text.adoc` in `chunks/`, `00000_Document text.md` in `llm/`), and
both chat jobs go through `chat/src/entry.rs`'s `chunk_dir`, so they follow the shared predicate. What leg H added is
`search/tests/index_parity.rs`, whose two loops read `entry.join("chunks")` filtered by `.md` — now
`entry.join(archive::chunk_dir(&entry))`. **Measured on the library:** *14 of 14 entries written by `--build-index`
reproduced byte for byte*, reading the derived copy.

**One stale literal, and it was stale rather than wrong.** `index_parity.rs:173` asserted **thirteen** indexed entries
and the library carries **14**, so the job failed on a count and not on a byte. The count is now read off the archive
and printed, and what the assertion still proves is that the loop visited **every** entry that qualifies — which is
the part worth asserting and the part a hard-coded number cannot carry.

**The reader's cycle, run over the book.** `--chunk` into `/tmp/cruncher-00336/legF2`; the entry's chunk files
removed before copying, so no stale file survives (**363** canonical, **360** derived); `--build-index` — *built:
(360 chunks)*, reading `llm/`; `--verify-archive` — *✓ Archive integrity verified*, original checksum matching and
*Source, map, and chunk SHA-256 checksums match integrity.json*; `--assess-entry` — **360 chunks assessed, 143 in
shape, 217 defecting, 1 188 rows over 11 classes**.

**Every figure, before and after.**

| | Before | After |
| --- | --- | --- |
| Chunks carried | **363** | **363** canonical / **360** derived |
| Defect rows | **1 331** | **1 188** untitled, **1 302** titled |
| In shape / defecting | **137 / 226** | **143 / 217** on both |
| Distinct classes | **13** | **11** untitled, **14** titled |
| Heading levels | `#` 363, `##` 1 298, `###` 0 | **27 / 1 265 / 13**, total **1 305** — identical on both sides |
| `###` headings | **0** | **13** (level 3, on both sides) |
| `caption-fused-into-prose` | **107** | **120** — **up**, and the one class the migration made worse |
| `glossary-fused-into-prose` | **81** | **81** |
| `images-at-end` | **78** | **71** |
| `long-paragraph` / `very-long-paragraph` | **211 / 40** | **211 / 42** |
| `opens-mid-sentence` | **59** | **57** |
| `paragraph-ends-on-a-word` | **155** | **147** |
| `stacked-headings` | **75** | **55** |
| `title-glued` | **112** | **112** — and the **0** above was an artefact, corrected here |
| `page-range-absent` | **363 of 363** | **360 of 360** — every chunk, by design: the range is `map.yaml`'s |
| Footnote markers | **192** over **82** | **79**, on both sides — the source's own **79** footnote regions |
| `table` regions reaching a chunk | **0** of **7** | **0** — leg E step 3 measured the **7** boxes as glossaries, **94** `TERM: definition` pairs, all **94** already arriving and **88** as a heading over their definition |
| Indented lines | **0** | **0** — leg E step 4 measured **2 179** indent fragments, **0** of **365** pages carrying an edge reading |

Two classes appear that the table above did not carry: **`no-section` 38** and **`run-in-heading-fused` 6**.

**The titled set, measured after `DATA_TITLE_GENERATE_TITLES=1` named 363 of 363 entries.** Carried into the entry,
`--build-index` rebuilt at **360** chunks, `--verify-archive` passed and `--assess-entry` read **360 assessed, 143 in
shape, 217 defecting, 1 302 rows over 14 classes**. The in-shape and defecting counts are **identical** to the
untitled run, and **114** more rows appeared — every one of them a title class the `untitled` names had hidden:
**`title-glued` 112**, **`title-all-caps` 2**, **`title-caps-after-lowercase` 1**, and `stacked-headings` **55 → 54**.

**So `title-glued` was never fixed by this migration.** The **0** in the table above was measured on a set where every
chunk was named `untitled`, and the class could not fire on a name that carries no title. It reads **112** on the
titled set, which is the figure it read before the migration began — so the honest line is *unchanged*, and the
earlier one is corrected here rather than left standing.

**The one regression, named.** `caption-fused-into-prose` went **107 → 120** while every other fusion class fell. The
count is over **360** chunks against **363**, so it is not the smaller set; it is the **per-character style** leg E
step 1 landed, which marks a caption's italic runs and so gives `captions` more to fuse against. That is the trade
the reader's decision 4 asked for — the style arrives, and the caption's boundary moves with it — and it belongs to
`00331`'s rules rather than to this migration.

**The aggregation check**, the close's own gate: the canonical chunks carry **1 197 323** characters of the book's
text and the derived copy carries **the same 1 197 323**, identical to the last character, so the two copies agree
about what the page says and the derived copy is **1 507 bytes smaller** as a book.

## Verification

- **Leg 0's own check, before anything is built on it:** `git status` clean with the generated files on disk; a fresh
  clone holds **no** book text and still verifies an entry present on the machine; `.git` smaller than **268 MB**,
  reported as measured; the mirror matches the rewritten history.
- **Leg C's gate is a count comparison:** the `Form::Markdown` rendering over the **363** reproduces today's **1 331**
  defect rows class for class — the only proof the syntax swap moved nothing, and the reason it lands before the
  content legs.
- **Leg D:** `###` reads above **0** over the **363**, since it is **0** today against the model's two levels; **0**
  running heads promoted on p9, p19 and p22; the seven chunks the reader named — `00015`, `00058`, `00164`, `00265`,
  `00294`, `00320`, `00358` — each still carry the class that describes them.
- **Leg F:** one front-matter file per book; every `title: page` line resolves to a real `map.yaml` entry; the derived
  copy is smaller per chunk than the canonical one, measured over the **363**.
- `cargo test --workspace` and `cargo clippy --locked --workspace --all-targets -- -D warnings` at **both** roots;
  `cargo test -p chunk --lib` after any `crates/chunk` change (today **302** passed, 0 failed).
- `target/release/crunch` is rebuilt after any `crates/` change **before** `--assess-entry` — the last triage read a
  stale binary and reported **1 339** against the real **1 331**.
- `DATA_CRUNCHER_PDFIUM=/private/tmp/cruncher-00249-pdfium/lib/libpdfium.dylib` and
  `DATA_CRUNCHER_LAYOUT_MODEL=models/inference.onnx` are exported **in the same shell call** as the run.
- The reader's four spot readings stay the regression sample: **`00078`** (`9.8 m/sec2`, `2,070 kg2/1 m2`,
  `6.67 • 10-11 (N • m2)/kg2`, `m1m2`, `EARTH , GRAVITY, AND WE IGHT.`, one ~2 500-character paragraph, the sub-head
  *Applying the Gravitational Formula* inside the prose), **`00104`** (the photo caption as the page's only heading,
  `105): Aero- dynamics`, the caption written three times, `Footnote (p. 106): Aerodynamics` with no content,
  `slowmoving`), **`00202`** (`## BROWNIAN MOTION AND KINET IC THEORY`), **`00240`** (the first line opening
  `ple, a pyrometer…`, and `## WHERE TO LEARN MORE` with nothing under it).
- **The worst case, not one ebook** — a rule is generalised over the **365** pages before it is written, and a book
  that prints nothing of a kind reads **0** for that kind rather than being excluded.
- **A parse-back check**, if `asciidoc-parser` 0.31.2 is taken as a dev-dependency: every canonical chunk parses, and
  the parsed tree carries the same headings, lists, tables and footnotes the writer emitted.
- **The aggregation check is the close's own gate**: the canonical chunks concatenated in `map.yaml` order reproduce the
  book's page sequence — headings, lists, captions, footnotes and tables in place.

## Notes

- **The restored edition is the chunks** — `00331` decision 4, 2026-12-17. A fix is right when aggregating the chunks
  reproduces the page, not when the chunk reads better alone, and that standard binds every leg here.
- **The vision pass is routed, not per page** — `00331` decision 1. `00335`'s figure descriptions land as metadata on
  the figure in the canonical edition and as plain text in the derived copy, cached per page against the **2.6%** drift.
  Its double-check is the reader's own vision, not Gemma's — measured 2026-12-20, `00371`.
- **One model resident at a time**, so no leg needs the endpoint: 0, A, B, C, D and G are deterministic, and E and F
  read the page's own facts. Title generation (`DATA_CRUNCHER_GENERATE_TITLES=1`) stays a scheduled phase.
- **Nothing is downloaded without the reader's approval**, and the crates are not assets — `00305`'s note is the
  standing rule for `asciidocr`, `asciidoc-parser` and `comrak`.
- **A claim about the finished edition is measured on a book, not asserted** — every figure is re-measured after the leg
  that claims to move it.
- **The history trim is one task, not two.** It is a different kind of work, but it gates everything after it, so it is
  leg 0 of this file rather than a second file in `00_Pending/`.
## The reader's four observations, 2026-12-18, and the four decisions

The reader woke mid-close and named four things by reading the carried chunks, and asked whether the sweep found
others: *"Ok, here are the problems I notice so far by checking some files and you tell me if there are others when
you make sweep."* All four are measured on the page before they were written, and each has a decision attached.

### 1. The contents are not native AsciiDoc

**Measured.** `00003_Table Of Contents.adoc` carries **25** dot runs over **108** lines and `:toc:` appears nowhere,
so the page's own leaders are written verbatim. The derived copy rewrote **24** of them as `title: page`.

**The reader's decision:** *"Write the contents natively and drop the leaders."*

**Landed.** `contents::split_entry` takes a printed entry apart into the title and the page, and
`syntax::contents_entry` writes it as one list item — `- Frame of Reference — 3`. **The page number stays**, because
it is the only thing the entry is for, and the dots go because they are a column the renderer draws and the page
prints by hand. Both forms produce the same string, so the two copies cannot disagree about what the page lists.

**`:toc:` stays with the publisher and not with the chunk**, and the reason is where the attribute reads: it
generates a table of contents out of the document's own headings, and a contents page carries none of them. That is
`00305`'s leg.

**Two defects the same page exposed, both landed.** The whole column was written as **one item per block**, and
`chunk.rs` joins blocks with a blank line, so the list came back with a blank line inside it — the failure
`display.rs` already records for its own lists. And the front matter's own entries close on **roman** numerals,
which a digits-only leader bar read as **body**, so the page's first entry arrived as prose with its leaders
intact — on the one page the rule exists for. `contents::LEADER` now takes `[0-9]{1,4}|[ivxIVX]+`, the same capture
the derived copy has always used.

### 2. The images are not references inside the chunks

**Measured.** **147** image macros over the whole edition and **one** distinct alt text — the literal `figure`,
**147 of 147**. And on chunk `00050` the caption came **before** the photograph.

**The reader's decision:** *"The original caption must be included as a caption just like in the original for the
asciidoc and the markdown representation. However a vision pass later will include the description of the image as
metadata in both asciidoc and markdown… This way we have both the original caption title representation faithful to
the author and the description that helps the LLM understand more when asked a question."* — and, on `00050`: *"the
caption of the photograph appears BEFORE the photograph, is that correct? Or it should be after?"*

**Landed.** The caption travels **under** the picture in both forms, and the line is taken out of the page's prose
so it is written **once** rather than above and below it. The reason it was before is the assembly: the caption is
the page's own text and the citation is appended after the page's text, so the page's order put it first.

**The alt text is the plate's own class and not the caption**, because the reader's two parts are the author's
caption and the description a vision pass adds later (`00335`), and the alt text is neither. It stays populated so a
figure the book does not label still names itself. `00335` is re-read against this and its step 4 rewritten, so the
description lands **beside** the caption and not in place of it.

### 3. The heading levels are not hierarchical

**Measured.** Level 1 **27**, level 2 **1 265**, level 3 **13**, total **1 305**, identical on both sides, and
**829** adjacent same-level `==` pairs. Of the **1 264** level-2 headings, **1 070** are all capitals and **194**
mixed case. Separately, **23** chunks carry **two** level-1 titles — `00002_Copyright` holds `= Copyright` and
`= SCIENCE OF EVERYDAY THINGS VOLUME 2 Real-Life physics`.

**The reader's doubt about the source is right.** `cargo run -p chunk --example style -- --find "THE TRIPLE POINT"`
shows the page prints `THE TRIPLE POINT. ` at **9.00 pt** inside a paragraph whose largest run is **10.00**, with
**false false** for bold and italic. It is a **run-in head set inside prose at a smaller size**, not a display title
— so leg D's rule puts most of them at level **2** when the source does not print two display titles. Only **13**
reach level 3.

**Not yet landed.** The run-in test is the page's own size: a heading run **smaller** than the line's largest run and
followed by prose on the same line is level **3**. `read.rs:127`'s `unscaled_font_size()`, which reads **1.000** on
every character of this book, is the leg-D finding this waits on.

### 4. Chunks 15 and 16 are one passage

**Measured.** `00015` ends `…"…for most people, to whom Newtonian physics...` and `00016` opens `were perfectly
comprehensible, relativity never became more than a vague source of unease.` They are **two generated entries over
the same page range**, each given its own title. The measured class is `opens-mid-sentence`, **57**.

**The reader's decision:** *"Merge — a carried tail joins the chunks."*

**Landed** (`crates/chunk/src/merge.rs`). `seam::continues` already answers whether a block carries on and the page
join runs it at every page break; `merge::merge_carried_tails` runs the same question at the **chunk** boundary,
where the title lands. The merged chunk keeps the first one's name and opening page, takes the second's closing
page, and the names are renumbered so the five-digit sequence stays contiguous. **The title that stood between the
two halves is taken out with the merge**, because the reader's rule is *"NOT to leave an unfinished sentence under a
title into a new chunk"* and the title is the thing the sentence was left under.

**What it costs, stated rather than hidden.** The chunks are one per `map.yaml` entry, so merging makes the two
counts differ and `summarise.rs` pairs them positionally — it takes `entries.get(position)` and falls back to the
heading and the file stem when the pair is absent, so a merge degrades the titles past the merge point rather than
failing.

**Measured on the book:** the run produced **362** canonical and **359** derived against **363** and **360**, and
`00015_Relativity and its implications` and `00016_Relativity and Absolutes_ Definitions and Concepts` are now one
chunk with everything after closing up.

### The two side notes, and the sweep's own findings

- **Chunk `00044`'s equation was wrong**, and the reader asked whether it was: *"p (momentum) is equal to m_v_,* and
  KE (kinetic energy) equals ^1^ ⁄2 m_*v*2."* Page 45 prints `components of velocity and mass: ` + **p** +
  ` (momentum) is equal to ` + *m* + **v** + `,`, so `*p*` is right and `_m_*v*` is what the page sets. `marked_line`
  walked the **marked** runs alone and drained the line's characters from the front, so the prose in front of the
  equation was consumed into the marks. Every mark now sits on its own characters.
- **Chunk `00105` opens `designed his mechanical wings are.`** and the reader asked whether words were chopped. The
  fragment appears **once in the whole book**, on page 107, and page 106 ends on a full stop
  (`…this keeps the wing aloft.`), so there was no half to join — **the sentence's first half is not in the extracted
  text at all**. On the same page the cause sits next door: the folio is glued into a body line,
  `…no matter how apparently well104 VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS that they have wings.`
- **The sweep's other classes**, reported to the reader: `title-glued` **112**, `caption-fused-into-prose` **120**,
  `glossary-fused-into-prose` **81**, `images-at-end` **71**, `long-paragraph` **211**,
  `paragraph-ends-on-a-word` **147**, `stacked-headings` **54**, `no-section` **38**, `page-range-absent` **360 of
  360**, `title-all-caps` **2**, `title-caps-after-lowercase` **1**, and the **23** chunks carrying two level-1
  titles.

### The parse-back check, the plan's last verification item

`asciidoc-parser` **0.31.3** is a dev-dependency of `chunk` and `archive` joins it so the test can walk the live
entries; `Parser::new().with_catalog_assets(true)` is what makes the catalogue's images non-empty. Measured over the
**363**: **363 parse, 363 carry their title, 363 keep every footnote, 363 keep every picture, 30 carry a warning.**
Three facts had to be measured before the assertion could be written — the catalogue is empty without the assets
flag, the parser quotes `Aristotle's` as `Aristotle&#8217;s`, and after the entities it still sets `’` for `'` and
`…` for `...` with a zero-width space after it.

---

## The reader's two further observations, 2026-12-18, and the two decisions

The reader, on the carried set: *"Side note: The markdown files intended for LLM consumption will not have images,
so instead of the image placeholders for it, put a placeholder for the image description that will be generated
from the LLM to describe what is in the photo in addition to the original caption by the original book author.
Also, anything before 'chapter 1' or the very first page that has actual content that is not frontmatter, should be
in front matter a single chunk, revise the current number of chunks and let us discuss if this choice is correct or
not, but I believe that when LLM processes information frontmatter will need a single pass for its single summary
that would be enough for it, and the information in frontmatter is closely related and contained relative to each
other and need to be together. Right?"*

### 5. The derived copy carries no picture, and the caption stays beside a named slot

**Landed** (`3aefb0272`). `syntax::figure` takes the two forms apart where the reader asked:

| | canonical (`chunks/*.adoc`) | derived (`llm/*.md`) |
| --- | --- | --- |
| a plate | `image::figures/p00051-00.png[figure]` then the author's caption under it | `Picture (figures/p00051-00.png) — figure: A CLOTHOID LOOP IN HAINES CITY, FLORIDA.` then `Description: [pending]` |

**The author's caption is kept in both**, which is the reader's own earlier decision — *"The original caption must
be included as a caption just like in the original for the asciidoc and the markdown representation"* — and what
drops out is the picture macro. **The slot says what is missing rather than standing empty**, which is `00278`'s
rule that an addition is said to be one, and it gives `00335` one line to write into instead of a block to find.

`syntax::is_figure` reads the third shape, and the reason is `merge::is_prose`: a reader that knows only the two
marks would read `Picture (…)` as prose and the carried-tail merge would run off a figure block.

**Measured on the book:** **147** picture macros, **one** alt text — the literal `figure`, **147 of 147** — until
`a6d68f2cb` made the alt text the plate's own class.

### 6. The front of a book is one chunk, and the rule is the book's own numbering

**The reader's question was whether the first content page can be found deterministically at all, and the answer
is yes — the rule is already in the code.** `front_matter::ending` reads the book's own numbering: the front of a
book is numbered in romans or not at all, and the body starts at the first **arabic** folio. Measured page by page
on *Science of Everyday Things*:

| page | folio the book prints |
| --- | --- |
| p1–p3 | none |
| p4 | `iii` |
| p5 | `v` |
| p6 | `vi` |
| p7 | `vii` |
| **p8** | **`1`** |

**The disagreement the measurement turned up, and the reader's call.** The book's own contents page (p4) names the
first topic as *Frame of Reference … 3*, and folio 3 is on **p9**; it never names p8. Page 8 carries folio `1` and
**161** characters of part names — `GENERAL CONCEPTS / FRAME OF REFERENCE / KINEMATICS AND DYNAMICS / …` — and
**no sentence at all**, duplicating what p4 already lists. So the numbering says the content starts at p8 and the
book's own contents says p9. **The reader took the numbering** — *"p8 — follow the numbering"* — so the front
matter is p1 to p7 and **one** chunk, `00000_Front matter`.

**Why `00326` round 2 is reversed, and what the measurement says about it.** `00326` took the front apart one entry
per page because the chunk it merged was *"under the name of a different one of them"*, with **15** sections and
**15** unfinished paragraphs over a cover, an imprint, a copyright page, the contents, an introduction, the LoC
verso and an advisory board. **The failure was the name and not the merge**: one entry carrying one name,
`structure::FRONT_MATTER_NAME`, is the front matter, and the pages' own headings stay inside it.

**The reader's reasoning, measured.** *"frontmatter will need a single pass for its single summary"* — summarising
is one request per chapter, 300 s each, no retry, so seven front entries cost seven requests and one costs one. The
front measures **11 233** characters across its seven pages (Cover **9**, Imprint **169**, Copyright **3 198**,
Table Of Contents **2 749**, Introduction **2 790**, Comments and Suggestions **1 581**, Advisory Board **737**),
which is above the **8 000**-character trim cap and well under the **120 000** whole-chapter allowance — so a
front-matter question retrieves the whole of it rather than one page among six siblings.

**The count.** **363 → 357** canonical. The derived copy was already **360**, because `llm::compact` merges only
the four *named* kinds and the three generated names slipped through; `is_front_matter` now reads
`Front matter` as well, so the two copies carry the same number.

**The bound on the run is gone** (the reader: *"Unbounded, and how likely it is to have a frontmatter more than 20
pages? Do not worry about size since they will be summarized in all cases."*), and the measurement says it never
fired on a book that numbers its content: this book's front is **7** pages, and the two books that would trip a
bound of twenty — *A Selection of Poetry by Rumi*, *Encyclopedia Britannica, Volume 7* — print **no arabic folio
at all**, so they reach `None` before the bound is ever asked about. What the bound refused was the book's own
claim. `MAX_FRONT_MATTER_PAGES` stays where the outline-usability test reads it (`structure.rs:97,102`).

**The run is bounded again, by the book's own outline** (`00367`, the reader, 2026-12-21: *"1 if it solves the problem
permanently"*). The unbounded run is kept where the outline names no chapter, and capped where it does: a file
carrying more than one book can have a first book that prints **no folio at all**, so the first arabic folio found is
thousands of pages later and inside the second book. Measured on the atlas file — the first book prints no folio, the
first arabic folio is **2,771 pages later**, and the merge took **216** destinations the outline already names into one
entry spanning pages **2-2,772**. `front_matter::numbered_part` bounds the run at the page before the first destination
whose title opens with a number, which on that file is `1. Introduction` at page **45**, so the front ends at **44**.
The rule here is not reversed for a book that does not number its parts: *Encyclopedia Britannica, Volume 7* and *Who
Really Rules the World* name **24** destinations between them, none numbered, and both keep the unbounded run.

**The name is not generated for.** `name_generated` and `cli::titles::generate` both filter on
`entry.generated && entry.title.is_empty()`, so the request is not spent on a name the structure pass already has —
the same rule `name_front_matter` already runs.

**Verification.** `cargo test -p chunk --lib` **338 passed, 0 failed**; `cargo test --workspace --no-fail-fast`
**873 passed, 0 failed**; clippy clean at both roots.
