# The definitions are detected, and the prefix is dropped

- **When:** 2026-12-24 04:18 (local)
- **Branch / HEAD at close:** `main` at `66eefc4d4`, with the session note and the objectives edit committed below it
- **Goal of the session:** land the reader's three answers on *Science of Everyday Things*, Volume 2 — the check's
  pair, the chapter prefix and the definitions mis-classified as headings.

## Summary of progress

**All three answers landed and are measured.** The reader answered in one turn: *"Drop the prefix"*, the
definitions ruling, and *"Let us polish perfectly science of everyday ebook first"*.

The prefix is gone, so a topic's title is the heading the book prints and the chapter's own name stands where the
book prints no heading. The boundary is not lost, because the topics are written inside the chapter's own record.

The definitions are **detected by a rule on the shape of the line and not by a list of terms**: a capitalised term
at the head, closed by a colon, with the explanation after it. **459 of 1 348** marked headings fall to it and **889**
stay. On the book's key-terms page the run came back with **1** heading where it had **12**.

The reader's question mid-turn — *"Are you customizing the heading.rs to detect the exact terms that are actually
not headings?"* — is answered **no**, and the reason is the reader's own standing rule: deterministic rules and not
special workarounds, and a lookup table would be the second.

## What was done

- `crates/chunk/src/topics.rs` — the composition gone; `feat: the topic's title is the heading and not the chapter (00399)`, `9473968f0`
- `crates/chunk/src/llm.rs` — one test expectation re-pointed
- `crates/chunk/src/headings.rs`, `syntax.rs`, `chunk.rs` — the detection, the mark and the render;
  `feat: a term the page defines is not a heading (00399)`, `66eefc4d4`
- `tasks/00_Pending/00399_…md` — the three answers, the measurements, the table of demoted headings and the residual
- `docs/Objectives.md` — **this goal runs unattended**, written beside the goal as `AGENTS.md` requires

## Decisions

- **The factor for this goal is unattended**, taken from the reader's handover rather than asked again, and written
  beside the goal in `docs/Objectives.md`. The earlier answer for the base standard was *prompted*
  (`tasks/01_In_Progress/00394_ebook_base_standard.md`) and the two do not conflict: the factor belongs to the goal
  it was answered for.
- **The colon is necessary and not sufficient.** Run on its own the rule demoted four headings, every one a line the
  book already had a name for, so three guards were taken from tests already in the file. Alternatives rejected: a
  test on the capitals alone — the book prints **1 064** all-capital headings against **26** carrying a colon, so it
  would carry almost nothing; a list of the book's terms — the reader's standing rule.
- **The mark takes no rendering form**, because a description list is `term::` in both and the reader's ruling is that
  the two renderings are not compared with each other.
- **The residual is left.** **4** lines are a term closed by a colon with nothing after it on that line and **1** of
  those **4** is followed by prose. One case in **366** pages is not a rule, so the number is recorded and the line
  stays a heading.

## The reader's goal, set mid-session

**The reader, 2026-12-24:** *"Complete as many tasks as you can autonomously, unattended without asking user any
prompts. But if you have to, then accept the recommended action and save the decision inside the session and account
for it."*

So the rest of this session runs **unattended**: no prompts, the recommended action taken, and every decision written
below. The factor is also written beside the goal in `docs/Objectives.md`, which is where `AGENTS.md` puts it.

## Decisions taken unattended, and accounted for

- **The reader asked twice whether the module was being customised to this book's words.** Measured: the new
  detection names **zero** book terms, and of **78** whole-word hits in production code **60** are the Rust word
  `Object` and **4** the prompt word *subject**. Full table in `00399`.
- **One real gap, found by the question and closed:** the imprint marker named this book's publisher, the one
  book-specific literal in the production code. Three options offered, the recommended one taken — **derive it from
  the book** — and the derivation turned out to be a **removal**, measured at **0** pages changed on each of **three**
  books. **A positional rule was measured and rejected**: *Encyclopedia Britannica* prints its copyright page on
  **p2** and its title page on **p3**, the reverse order.

## Verification

- `cargo test -p chunk` — **700 passed, 0 failed**, up from **694**; **703** after the marker change.
- `cargo test --workspace` — **1 506 passed, 0 failed**, up from **1 500**; **1 508** after the marker change.
- The marker comparison, over `pdftotext -f 1 -l 8 -layout` of **three** books — the old list and the new list side
  by side: **0** pages change on *Science of Everyday Things*, *Encyclopedia Britannica*, Volume 7, and *A Selection
  of Poetry by Rumi*.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean at **both** roots.
- `cargo run -p chunk --release --example route -- --pages 17` — **12** headings before the change, **1** after;
  **11 of 12** terms came back as `TERM:: explanation`.
- The measurement that set the rule, over `pdftotext -layout` of the archived original: **61 of 366** pages carry a
  *Key Terms* rubric, **450** definition-shaped lines over **70** pages, **423** run-ins closed by a colon against
  **79** closed by a full stop, **459 of 1 348** marked headings printed as `TERM: explanation`.
- Telegram notices **281** pushed; the watcher restarted on `_python_scripts/watch_telegram.sh` after the old one
  was found running from a path that no longer exists.

## Open items / blocked on

- **The reader's eyes on the finished editions**, after publication — *"I will read it but not now.."*
- **`00396`** — the two layout classifiers tested against the page; `00397` and `00398` sit behind it.
- **`00383`, `00384`/`00385`, `00387`** — free Stage 4 work.
- **`title_generated`** appears **once** in `map.yaml`; not yet re-measured after the prefix drop.
- **Two of the reader's five headings are not this class** — the name on page **7** and the equation — and stay as
  they are, tracked in `00399`.

## Next steps, in order

1. Re-chunk the reference book so `crunch --title-gap` reads the new copy, then run it:
   `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium/libpdfium.dylib target/release/crunch --title-gap Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109`
   — the reader's rule is that a claim about the edition is measured on a book, and **459** fewer headings is a
   claim until it is re-measured.
2. `cargo run -p chunk --release --example route -- --pages 133` and `-- --pages 347` — the two chapters carrying the
   reader's fusions, to confirm the rule reaches their cause and not only the symptom.
3. `00396` — free now, and it unblocks `00397` and `00398`.