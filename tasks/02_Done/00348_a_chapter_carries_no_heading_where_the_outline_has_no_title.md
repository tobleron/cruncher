# A Chapter Carries No Heading Where the Outline Has No Title

**Priority:** 00348
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00362`. 2026-12-19, filed from the AsciiDoc review the reader asked for. The policy is decided; **the stage
is open** (reader, 2026-12-19).
**Stage:** structure
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00362_Stage3_structure_every_chapter_carries_a_name_and_the_evidence_beside_the_prose.md` (`00362`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**Every canonical chapter carries a name** — the one the outline gave it, or one the model generates for it — and the
name is marked as an addition where the pipeline made it, so a chapter file is never body prose with nothing above it.

## Context

**The reader, 2026-12-19**: *"maybe you need a rust asciidoc parser to install so that you can review your own
produced asciidoc, if so then do it."* The parser is already in, as a dev-dependency and never in the pipeline
(`asciidoc-parser` 0.31.3, `crates/chunk/Cargo.toml:28`, taken under `00336`), and the review is one command:

```bash
cargo test --offline -p chunk --test parse_back -- --ignored --nocapture
```

**Measured over the whole archive, 2026-12-19**, five live entries:

| What the review read | Figure |
| --- | --- |
| Canonical chapters that parse | **133 of 133** |
| Keeping every footnote the writer marked | **133** |
| Keeping every picture the writer marked | **133** — 0 short, 0 long |
| Carrying a parser warning | **3** |
| Carrying a heading line at all | **42 of 133** |
| Their own title read back by the parser | **42** — exactly the ones that carry a heading |

**So the parser is consistent and the gap is in the files.** Every file that carries a heading has its title read
back; the **91** that do not carry one have no doctitle to read.

**Where they sit.** **Rumi 0 of 19**, **Spinoza 1 of 60**, **Sacred Geometry 1 of 14**. The one book carrying real
outline titles — *Science of Everyday Things, Volume 2* — is **31 of 31**, with `title: Front matter` and
`title: GENERAL CONCEPTS` and **no** generated flag.

**The state is chosen, and the reason is written down** (`crates/chunk/src/chunk.rs:111-116`, task `00311`, remark
1): a fallback group the scan could not name carries `title: ""` and **no heading line**, rather than
`# Pages 128-128`, because *"a model reads the title before the content, so a page range there is the most weighty
words in the file and say nothing."*

**What is missing is the name, and the pass that supplies it has not run.** The mark does not depend on the model —
`GLOSSARY.md` → *generated title*: `title_generated` is written *"whether or not an endpoint answers"* — while the
name is replaced under `DATA_CRUNCHER_GENERATE_TITLES` by `crates/cli/src/titles.rs` (task `00278`), where *"an entry
whose title could not be had is simply absent from the result."*

## The decision, 2026-12-19

**The reader's answer, in full:**

> *"Do not run it, and do not do unecessary tests without being asked by the user. If the chapters are un-named the
> cruncher policy should decide that the model will generate titles for the chapters and for the subtitles if there is
> none. At which stage that will exactly happen in the pipeline I still do not know, because there are other model
> passes that are still undecided such as the scanning of the images and generating their descriptions for the
> markdown chunks generated for the llm."*

And, on the canonical edition: **a generated name, marked as an addition** — so the reader's own copy carries the
name even where the copy the model reads does not need one.

**Three things follow, and one of them is new.**

1. **The run is not done now.** The naming pass is not costed and not executed on the three books; the chapters stay
   as they are until the stage is settled.
2. **The policy covers subtitles as well as chapters** — *"titles for the chapters and for the subtitles if there is
   none"* — which nothing today does. The mark and the pass exist for **chapters** (`00278`, `00311`), and a subtitle
   with no name has no leg at all.
3. **The stage is undecided, and it is not this task's to settle.** It waits on the other model passes: the scan of
   the images and the descriptions they generate for the derived copy (`00335_the_vision_model_describes_a_photo_into_
   the_edition.md`) and the sequence the passes run in with evictions between them (`00304_the_model_passes_are_a_
   sequence_with_evictions.md`). One model holds the endpoint at a time, so the order decides what runs when.

**The reason `00311` gives is about the copy the model reads.** The canonical AsciiDoc is now the reader's edition and
the source of every other format (reader, 2026-12-19: *"the cannonical format from which all formats will be
converted"*), which is why the reader chose a generated name for it — a chapter opening with body prose is a defect in
the reader's copy even where it is acceptable in the model's.

## Steps

1. **Settle the stage** with `00304`, so the naming pass runs inside the sequence of model passes rather than beside
   it — and with `00335`, whose image descriptions are one of the passes it waits on.
2. **Extend the policy to subtitles.** A subtitle the scan names nothing for gets a generated name under the same mark,
   which today has no leg at all.
3. **Write the heading when a name arrives**, marked as an addition **once** in the document block and zero times in
   the chapters (`00278`, `crates/chunk/src/chunk.rs:118-121`).
4. **Keep the mark independent of the endpoint** — with the pass off and the endpoint down the run produces what it
   produced before, which is what keeps the chunker's byte-for-byte reproducibility intact (`3 265 of 3 265`).
5. **Re-run the review** when the stage is settled, and name whatever is still headingless rather than counting it.

## Verification

- **The headingless count is measured again** over the same five entries once the stage is settled, and the figure is
  reported rather than asserted to be zero.
- **Every generated name is marked** as an addition (`00278`), so a made name is told apart from the book's own.
- **Subtitles are covered by the same rule**, measured: a chapter whose subtitles carry no name shows the same gap as
  its chapters did.
- **The book with real outline titles is unchanged** — 31 of 31 before and after, on the same run.

## Open questions for the reader

1. **Where in the sequence does the naming pass sit** — before the image descriptions, after them, or alongside them?
   `00304` owns the order and `00335` is one of its passes.
2. **Does a generated subtitle carry the same mark as a generated chapter**, or is a subtitle's name treated as a
   lesser addition?
3. **Do the three books get their names at all**, once the stage is settled, or does the policy apply only to books
   processed from then on?
4. **The three files carrying a parser warning** — named and read, or left as reported? The review reports warnings
   rather than asserting on them, because the book's own pages carry marks the format reads differently.

## Notes

- **The graph needs the same names** (`00343`) — its concept set is built over chapters, and a chapter with no heading
  has no chapter name to attach a concept to. This task is upstream of it.
- **The review tool exists and is green.** It asserts that every file carrying a heading reads its own title back and
  reports the headingless count; this task changes what that reported number is.
- **No run was made for this decision.** The reader's rule, 2026-12-19: *"do not do unecessary tests without being
  asked by the user"* — so the naming pass is not costed and not executed here, and the figures above are the ones the
  review already printed.
- **This is the first defect the review found**, and the reader's chosen channel is *a task per defect*
  (2026-12-19), so their own remarks will add more without pausing this one.
