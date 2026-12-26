# Every Chapter Carries a Name, and the Evidence Beside the Prose

**Priority:** 00362
**Status:** IN_PROGRESS — 2026-12-26, **step 1 worked**: the naming pass runs on the entry route. The file was moved into this folder on 2026-12-19 and unstarted; the reader's queue of 2026-12-26 (*"work on every other task that does not require the vision model passing … and we need to finish the pending tasks queue"*) put it to work.
**Stage:** structure
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**What a chapter carries is settled once**: every canonical chapter has a name even where the outline gave it none,
and the material that supports the author's claim is stored beside the prose as its own kind of information.

## Context

**Aggregated from two task files**, remarked and moved to `02_Done/` rather than edited:

- `00348_a_chapter_carries_no_heading_where_the_outline_has_no_title.md`
- `00346_the_complementary_material_is_stored_as_evidence_beside_the_prose.md`

**The reader's method, 2026-12-19:** *"Aggregate the tasks into staged with detailed checkboxes that track progress.
But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and
create newly numbered aggregated staged tasks."*

**Why these two are one task.** Both decide what a chapter carries, and both are answered where the structure is
built rather than where the book is written: the outline's missing title is a structure fact and the complementary
material is stored against the passage the structure names. The stage is `structure` — the first one either changes —
and `00346`'s storage is written by the chunk leg beside it.

**What the two figures behind them are.** `00348` measures the headingless count over the same **five** entries once
the stage is settled; `00346` is measured on the reader's own case shape, a year and the material that supports the
claim, so the answer comes from the stored evidence and not from the prose alone.

## Progress

- [ ] **The headingless count is measured again** over the same five entries once the stage is settled, and the figure
  is reported — `00348`'s own criterion. Every canonical chapter carries a name: the one the outline gave it, or one
  the model generates for it, and a generated name is marked as an addition.
- [ ] **A question asking for support is answered from the material**, measured on the reader's own case shape —
  `00346`'s own criterion. The evidence and the notions are stored as a classified second kind of information beside
  the prose, not folded into it.
- [ ] **The two are measured on the same books**, so the heading figure and the support figure come from one pass
  rather than two runs that could disagree about what the book says.

## Verification

- **The headingless count is a reported number**, over the same five entries the earlier figure was taken on, so the
  change is a difference between two measurements and not a claim.
- **The support answer cites the stored material**, not the prose it supports — the distinction the storage exists to
  keep.

## Notes

- **`00348` touches the parity jobs**, because `_python_scripts/chunking/` groups by the same arithmetic and a
  generated title is an addition the reference does not make.
- **The stage is `structure` and the storage lands in `chunk`**, named here rather than split into a second task:
  the reader asked for aggregation, and a task per stage is a feature or a stage of a decision, not a file per line
  of it.

## Open questions carried forward

**8 numbered questions** stood under an *Open questions* heading in the files this task aggregated, and the move took them out of the queue — so they are named here rather than left in `02_Done/`.

| File | Questions |
| --- | --- |
| `00346` | 4 |
| `00348` | 4 |

**Several were answered by later rounds inside those files**, which is why the count is larger than the questions still standing: a file records its questions first and the reader's answers after, under a round heading. So the figure is the number of questions filed, and reading a file is what tells which are open.

**The questions are read from the files, not restated here** — `02_Done/` holds them, and a restatement would be a second copy that drifts.

## The naming pass on the entry route, and the defect it found (`00362`, step 1, 2026-12-26)

**The route was missing a call, not a rule.** The naming pass ran at ingest (`crates/cli/src/commands/chunk.rs`,
`crates/cli/src/commands/ingest.rs`) and nowhere on `--recut-entry`, which reads the chapters off the entry's own
`map.yaml` — so a re-cut wrote the chapters with the names the map carries and never named a headingless one. The
flags were already on the entries: measured over the map, every record that needs a name carries `title: ''` with
`title_generated: true`, and `structure_entry` reads that flag. What landed is the call and the pairing, in
`crates/cli/src/commands/recut.rs`, using `chunk::name_generated` — which `crates/chunk/src/lib.rs` now carries as
**public**, one copy of the rule rather than two that drift.

**The headingless count before the pass**, measured over every live entry with `.tmp/headingless.py`:

| Entry | Canonical files | Carrying a heading line | Named `untitled` |
| --- | --- | --- | --- |
| *A Selection of Poetry by Rumi* | 19 | 7 | 19 |
| Britannica, first 100 pages | 6 | 6 | 0 |
| Britannica, no text layer | 9 | 2 | 9 |
| Britannica, pages 46-65 | 1 | 1 | 0 |
| *Who Really Rules the World* | 24 | 23 | 0 |
| *Science of Everyday Things*, Volume 2 | 31 | 31 | 0 |
| **Total** | **90** | **70** | **28** |

**Three entries carry headingless chapters**: Rumi **12**, the no-text-layer book **7**, Icke **1**. The criterion's
*"the same five entries"* is stale — the tree carries **six** — and the figure is reported over the six, which is the
shape `00358`'s entry count took when `00361` closed it.

**The writer takes the heading from the title** (`crates/chunk/src/chunk.rs`, `for_paged`: `if !title.is_empty()`),
so a chapter named on this route arrives with its heading line and one the endpoint did not answer for keeps the
headingless form it had. `00348` step 3's *"zero times in the chapters"* is already the standing rule — the disclosure
appears **once**, in the aggregated metadata (`crates/chunk/src/chunk.rs`'s own doc comment) — and the mark is
`MapEntry.title_generated`, which the re-cut leaves on the records it names.

### The defect: the model answered the prompt, not the page

**Measured on the resident endpoint, thinking on** — asked to name three pages of Rumi:

- **0** characters in the answer channel, the whole **48**-token budget spent in `reasoning_content`.
- `crates/llm` falls back to the reasoning channel when the answer is empty, so the fallback read the model's
  thinking as the name.
- **19 of 19** Rumi chapters came back named after the prompt's own scaffolding —
  `00000_Input_ Pages 1-3 of a book _poetry by Rumi__ _ Task_ Name the section these pages hold in_ _ Constra.adoc`.

**The same ask with the switch off**: **12** characters in the answer channel (`Introduction`), **0** in the reasoning
one. That is `00374`'s measured finding again — a reasoning model spends the answer budget on its thinking first —
and the fix is the one `00374` gave the repair leg: `NAME_THINKING` in `crates/cli/src/titles.rs`, narrowing the
reader's switch and never widening it, on the shape `crates/cli/src/commands/restore.rs` carries.

**The entry was put back**, not left holding the junk names. `--recut-entry` with the flag off re-cut Rumi again and
the measure came back **90 / 70 / 20 / 28** — the same figures as before the pass ran, which also proves the
flag-off route is reproducible. The 19 names are owed and wait for the model, because the reader is on the Mac
(2026-12-26: *"do not try local models for your work in this session as I am doing some work on my mac"*).

**The decision taken unattended, and why.** The pass was run **now**, while `00304` — where the naming pass sits in
the sequence — is postponed. `00348` step 1 makes the ordering a question for `00304`, and the alternative was to
wait. It was taken because the ordering question is about *whether* a name is asked for at ingest and at re-cut
equally, and this changes only the re-cut's copy of a pass that already runs at ingest; nothing about the sequence
moves. The tie-break is accuracy for the reader: a chapter with no name is the defect the reader meets, and `00348`
step 5 is *"name whatever is still headingless rather than counting it."*

**Verification of what landed**: `cargo test -p cli` **205 passed, 0 failed** (up from **204** — the new switch test),
clippy clean with `-D warnings` at the workspace root and at `ui/`, and the headingless measure re-taken after the
change rather than assumed.

## Long titles are held as prose, and the reason is one constant (`00362`, the reader, 2026-12-25)

The reader, looking at the assembled *Science of Everyday Things* edition, asked whether these are titles left out and
not detected as titles: *"Magnets for Projecting Sound: Microphones, Loudspeakers, Car Horns, and Electric Bells"*.
**They are**, and the cause is one number.

**The line and its two siblings, in `chunks_adoc/00028_Light and Electromagnetism.adoc`:**

- line **46** — `=== Magnets for Detection: Burglar Alarms, Magnetometers, and MRI` — **8** words, marked, anchored.
- line **52** — `Magnets for Projecting Sound: Microphones, Loudspeakers, Car Horns, and Electric Bells` — **11** words, unmarked.
- line **58** — `Recording and Reading Data Using Magnets: From Records and Tapes to Disk Drives` — **13** words, unmarked.

**`is_a_name` in `crates/chunk/src/headings.rs` caps a name at `NAME_WORDS = 8`**, so the sibling that lands on the cap
is a heading and the two past it are prose. The cap was calibrated on page 244 of this same book (`00322`, round 13):
titles there run **3 to 5** words and the captions **13 to 15**, so a long science title falls on the caption's side of
the calibration. The cap holds **14** mis-promoted lines out of **1 278** headings on that book, and **0** correct ones.

**Measured over the whole library.** Title-shaped lines held as prose: **401**. In the band a real section title lives
in — over the cap and **20** words or fewer — **90**, of which **76** stand alone and **14** run into the line below
them; those **14** are the same count the cap was built on. Per book: *Science* **54**, *Icke* **29**, Britannica
first-100 **5**, Rumi **1**, Britannica no-text-layer **1**.

**The rule to write, and the measurement behind it.** A line over the cap is a name when it is **Title Case** — a
caption in this book is set in capitals — carries **no terminal mark**, carries **no italic span** (a book credit reads
`Ardley, Neil. _The Science Book of Gravity._`), **stands alone**, and is **followed by prose**. Counted over the whole
library before it was written: **51** lines promoted, **544** held — *Science* **19**, *Icke* **25**, Britannica **7** —
and **both of the reader's own lines are in the 51**. The all-caps captions and the book credits stay prose, which is
what the cap was for, so the win it carries is not given up.

