# Resuming the queue, and the edition measured against the original

- **When:** 2026-12-19 11:25 (local)
- **Branch / HEAD at close:** `worktree-resume-pending-queue` at `3f9a2d759` (this note is committed with the work it describes)
- **Goal of the session:** *"Complete all pending tasks unattended and for every task that requires user input take the recommended path and log the decision for review when the user comes back."* Written mid-session, because the decision log has to leave the job's temporary folder to survive it.

## Summary of progress

The queue was resumed with the reader's standing instruction that the publisher assembles the EPUB and the PDF **from the stored AsciiDoc** rather than from the derived markdown, so the stale task files were corrected first. Then the measurement pass over the library ran: **12 of the 18** live archive entries are scored, page by page, against the book each was written from, and the distribution is measured rather than assumed. Four entries cannot be scored yet — their archived original is an EPUB and the measure reads a PDF. The vision read-back over the hard books is still running, at page **52 of 70** on Spinoza.

## What was done

- `tasks/01_In_Progress/00295_the_publisher_epub_and_pdf_from_the_same_markdown.md` → **renamed** to `00295_the_publisher_epub_and_pdf_from_the_canonical_asciidoc.md`, its goal re-pointed at the stored copy, and the reader's instruction quoted in its header. The correction is carried in the filename, not buried in a note.
- `tasks/00_Pending/00305_the_book_is_published_in_two_forms.md` — retitled, its diagram re-drawn from `chunks/*.adoc`, its footnote route re-pointed at the writer rather than a markdown parser, and its "derived artefact" step rewritten as *take the source as given*.
- `crates/cli/src/commands/agreement.rs` and `crates/cli/src/commands/read_back.rs` — the archived original is read out of the entry's resolved members instead of off the filesystem, the route the checksum check already carries. Three doc comments that asserted a false measurement ("13 of the library's 16 are compressed") were rewritten against what the sweep found.

**The reader redefined what is measured, and the measure was rebuilt on that definition**

- `crates/editorial/src/furniture.rs` — the book's repeated running heads, found as four-word runs **inside a line**, counted at page grain, qualifying above a quarter of the book's pages. Nine words qualified on the measured book. Line-grain is a measured correction: runs built across the page's joins made `the` a running head and set the author's whole vocabulary aside.
- `crates/editorial/src/fidelity.rs` — the four figures the reader's definition names, taken over one tokenisation of each side so they cannot disagree about what a token is: the whole page, the author's words, the digits, the order.
- `crates/editorial/src/order.rs` — the sequence figure, which a bag measure cannot see: consecutive pairs of the page's own words, each tested on its own against the earlier word's first occurrence, over the author's words and over words distinct enough to locate.
- `crates/editorial/src/agreement.rs`, `report.rs`, `lib.rs` — the token-level entry point the new figures share, the published digit predicate, and the three modules' exports.
- `crates/cli/src/commands/agreement.rs` — the route reads every page's text once before measuring any of them (furniture is a property of the book, not of a page), measures with all four figures, writes **16** columns per page into `agreement.tsv`, and prints which figure the bar reads.

## Decisions

Taken without the reader, under the goal above. Each is a point where the task asked for a choice and the recommended path was taken.

**The publisher's source**

1. **The stored AsciiDoc is the publisher's source, and the task file was renamed to say so.** The reader gave this on 2026-12-19; the rename is what makes it survive a reader who opens the folder rather than the file. It costs no dependency because the chunk writer carries the recognisers back, so the publisher reads the copy with the vocabulary that wrote it.
2. **The four places naming the published set get corrected rather than left to drift** — the two task files, the glossary and `docs/markup-formats.md`.

**What the measurement pass covers**

3. **"Every book" is the archive's live entries, not `input/`.** `input/` holds one PDF; `archive/` holds **18** live entries. Reading the task's own words ("including the ones the pipeline worked hardest on") as the input folder would have scored one book.
4. **The stored edition is what is measured**, not the derived one the chat reads. The first pass ran on the default and scored the derived copy, which is why every row named a chat file. The two give very different figures on the same book — **0.1247** derived against **0.9827** stored — so the choice decides the number, and the stored copy is the edition the reader is handed.
5. **The bar stays at 0.95 per page** (pending the write-up in the task file). Measured: **48 of 2 305** pages fall under it (**2.1 %**), **24** under 0.90, **14** under 0.80, and **42 of the 48 sit in three books**. Moving the number until nothing fails would hide the only real finding.
6. **The exit code stays per page**, so five of twelve runs report a failure while every book clears the bar at book level. The alternative — a book-level pass with the pages named — was rejected because the failing pages are the finding, not a nuisance.

**How the original is reached**

7. **The archived original is read out of the entry's resolved members**, not written a fifth time beside the checksum check's own route.
8. **It is put on a scratch file for the length of the run**, because the reading engine binds a file and not a buffer, and removed afterwards.
9. **The four EPUB originals get a second branch** rather than being skipped. Alternatives rejected: skipping them leaves **4 of 18** books unmeasured and they are the largest entries in the archive (**73–102 MB**, **1 005** chapters each); a new bookkeeping scheme would ignore that the entry's own map already carries the source-page ranges the chapters are named after.

**What is measured where**

10. **The thirteen entries this worktree holds stripped are measured in the main checkout**, through the binary built here. `archive/*/chunks/` is gitignored, so a worktree checkout carries only each entry's checksum and manifest — **13 of the 18** live entries here hold no book at all. Copying them would have been roughly **430 MB** of untracked content.
11. **Those thirteen are read through the chunk directory's fallback**, since they predate the migration and hold the other copy; the text is the same.
12. **The two books the read-back is still writing into stay out of the measure** until it closes — both routes refresh the same entry file, so two processes over one entry would race.

**Carried from earlier in the session**

13. **The page → chapter lookup lives in the command-line route**, because the chunk crate carries no YAML reader and the archive crate is only a test dependency there. Entries and chunk files are matched **by position**.
14. **A merged map record keeps the first page's printed folio** and is only widened in page numbers; re-reading the folios over the wider span would be a second change with its own measurement.
15. **The broken entry was republished in place rather than exempted from the test** — the previous copy went to the rollback store, and the alternative would have weakened the test's own claim. Measured after: **14 records against 14 chapters**, the live library **5 of 5 valid**.
16. **A disagreement in the read-back is marked and reported, not re-read** — the reading runs at temperature 0 and the same page returns the same answer, so a second pass buys a duplicate row.
17. **One call per page** for the read-back, asking what is missing and what is invented in one answer, because the reading is the cost.
18. **The Docling gap is recorded rather than filled** — no artefact in an entry says which pages the layout model touched.
19. **The redraw's vectors live in `figures/`** beside the picture under the same stem, and the demonstration run writes into a clone so the carried entry is untouched.
20. **The new command-line flag is not added to `--help`**, following the three siblings that are absent from it; adding only the new one would itself be drift.
21. **The web app's keypoint filename is mirrored, not imported**, so the two workspaces stay separate builds.
22. **The tests that move an environment variable take one lock** — a cross-module race no lock inside either module closes. Measured: one run in four failed.
23. **The reading is paid before the drawing**, so a photograph stops after the first call.

**What the reader redefined (2026-12-19, mid-session)**

24. **"Agreement with the original" is word and number accuracy, not look and layout** — *"I did not mean in terms of LOOK and LAYOUT, but … word accuracy resemblance and equation or number resemblance."* Only the layout choices that **drift meaning** are counted; a two-column page becoming one is not drift, and a picture the page is designed with is not content.
25. **A fourth figure was added — the order of the information** — *"if a caption of an image in the original ebook comes after the image, and in our asciidoc it comes before the image, that is a mis-representation."*
26. **The first reading of that figure was thrown away as an artefact rather than reported as a defect.** Page 154 came out at **0.0114** with **433** of **438** words displaced, because that page's running head is letter-spaced by the book and its letters match late in the chapter; one match set the floor near the chapter's end and took every word after it with it. Per-pair testing moved the book **0.4274 → 0.9965** and that page **0.0114 → 1.00**. The alternative was reporting 0.43 as the book's answer.
27. **The order figure is taken over words occurring no more than three times in a chapter** — `the` lands after almost anything, so counting it would answer *kept* whatever the truth is. Cost, measured: **52 591** pairs instead of the **202 891** the page-as-written reading took over.
28. **The bar of 0.95 stays on the whole-page figure**, so the bar and the library figure behind it (**48 of 2 305** under it) stay comparable. The run prints which figure it reads.
29. **The measurement is narrowed to one book by the reader** — *"we need only to measure on science on everyday things ebook … the quickest results you can give me right NOW."* The whole-library re-measure is dropped rather than deferred. Cost: the four figures are known on **365** pages and not on the library's **2 305**.
30. **An exact alignment is rejected on measurement, not on taste** — one cell per pair of tokens, so *The Deep Self*'s largest chapter (**82 339** tokens) is **6 779 710 921** cells. Both figures stay linear.
31. **Quotations are named as unmeasurable rather than silently omitted** — of the reader's five layout classes, four need a page fact and not page text, and quotations have **no reader in the tree at all**.

**The review queue, and the stop (2026-12-19, later in the session)**

32. **The review queue writes no artefact** — `--review-queue` carries the discipline `--list-archives` and `--quality-report` take, not the one `--redraw-entry` does. `00298` is a review and not a gate, and a stored queue would go stale the first time an entry was re-scored. Reversible by writing it into the entry if the reader wants it kept.
33. **One bar, two orders** — the pages under 0.90 are computed in `chunk::verify` beside the set `00290` reads back, so the reader's route (worst first) and the run's route (page order) take `REVIEW_THRESHOLD` from the module that owns it. A second constant would let two routes drift about which pages qualify.
34. **An entry with no confidence line is named apart, not counted as zero** — **13** of **18** live entries carry none. Folding them into a zero would report a clean library; naming them reports thirteen unscored books. The same choice in both routes, and in the agreement table's column, where `-` is not `0.0`.
35. **Twelve pages per book are named, and the rest are counted** — a book with ninety under the bar is read by its worst twelve and its total; the remainder is `… and N more`, reproducible by running again.
36. **`00302` closes on the live archive's figure, not the capture set's** — the task's own target (*0.90 → 50 of 1 890 pages*) is the capture set in `tests/fixtures/oracle/`; the live archive measures **259 of 655, 39.5 %** over **5** entries. Different denominators, so the mismatch is named in the file rather than reconciled.
37. **The agreement task stops where the reader put it, and the stub finding is kept** — *"completely stop the agreement task"*; `00296` moves to `03_Postponed` with its figures reproduced to the same digit, and the finding recorded: the same book scores **0.1247** against the default edition and **0.9827** against the AsciiDoc edition, because the default edition's chapter files for it are stubs.

## Verification

- `cargo test --offline -p cli -p editorial` → **43 passed, 0 failed, 3 ignored**, exit 0. (Before the three doc-comment rewrites; the rebuild and lint are still owed.)
- The measurement sweep, canonical edition, **16** entries through `target/release/crunch --agreement-entry`: **12** scored, **13** failing on a missing `cksum`-named original in this worktree, re-run in the main checkout where the books are.
- Book-level figures, stored edition: *Rumi* **0.9720** (33 pages), *Sacred Geometry* **0.9733** (18), *Science of Everyday Things Vol. 2* **0.9827** (365); *Exposing the Dream World* **0.9980** (229), *The Biggest Secret* **0.9995** (541), *Alice in Wonderland* **0.9991** (26), *Protocol of the Learned Elders* **0.9998** (78), *Companion Book* **0.9984** (3), *The Robots' Rebellion* **0.9995** (367), *The Secret Rituals* **0.9998** (247), *Who Really Rules the World* **0.9992** (107), *Bloodlines of the Illuminati* **0.9995** (292).
- Per-page distribution over the twelve, from each entry's `agreement.tsv`: **2 305** scored pages; under 0.95 — **48** (Sacred Geometry **8** of 18, Rumi **9** of 33, Science of Everyday Things **25** of 364, Exposing the Dream World **4** of 229, The Biggest Secret **2** of 541); under 0.90 — **24**; under 0.80 — **14**. The nine remaining books carry **1 890** pages and are **6** short.
- The four Britannica volumes fail in under a second each at `reading … original.epub` — the measure is the PDF reading engine.
- Scoring cost: **0.4 s** for **365** pages, **1.1 ms** a page; **0.8 s** for **541** pages.

**After the redefinition, on *Science of Everyday Things – Volume 2 – Real-Life Physics* (365 pages, all carrying text, 2.9 ms a page, 1.1 s to score, 9 words set aside as furniture):**

- whole **0.9827** — 202 775 of 206 353 tokens present, 3 578 absent, 3 151 218 invented.
- the author's words **0.9936** — 192 003 of 193 240 present.
- the numbers **0.8827** — 4 216 of 4 776 digit tokens present.
- the order **0.9965** — 52 407 of 52 591 pairs kept, 184 displaced.
- **25 pages** under the 0.95 bar, named by the run; `p0001` carries no chunk.
- `cargo test --offline -p editorial` → **60 passed, 0 failed**. `cargo test --offline -p cli --bin crunch` → **109 passed, 0 failed**. Clippy clean at both roots (`--workspace` and `ui/Cargo.toml`); release build **12.36 s**.

**The review queue, and the read-back sweep stopped (2026-12-19, later in the session):**

- `cargo test --offline -p chunk --lib verify` → **18 passed**; `cargo test --offline -p cli --bin crunch review` → **6 passed**; `cargo test --offline -p cli --bin crunch agreement` → **8 passed, 0 failed** (110 filtered out, so the cli suite is **118**). Clippy clean at both roots; release build **9.77 s**.
- `crunch --review-queue all` → **259 of 655** scored pages under 0.90 over **5** entries, **39.5 %**, **1.08 s**, exit `0`. **13** of **18** live entries carry no per-page score and are named apart rather than counted as zero.
- The read-back sweep (`00290`, step 5), stopped by the reader: *Rumi* **1** page (**45 s**), *Sacred Geometry* **3** pages (**141 s**, **47.1 s** each), *Spinoza* **70** pages (**4 857 s**, **69.4 s** each — **0** agreeing, **58** omitting, **58** inventing, **12** unread), *The Deep Self* stopped at **86 of 169** pages. Each finished book wrote its `readback.tsv` and refreshed its `integrity.json`.

## Open items / blocked on

- **The agreement measure is stopped, not open** — `tasks/03_Postponed/00296_how_close_is_the_edition_to_the_original.md`, `POSTPONED — 2026-12-19` on the reader's instruction. The four EPUB originals, the reader's five layout classes and a library-wide re-measure all travel with it and are not picked up unless the reader asks.
- **`00290` step 5** closes on the per-book read-back figures; *The Deep Self* is **86 of 169** pages read and would need a further run on the endpoint slot to finish.
- **The rest of `tasks/00_Pending/`** — **19** files, `00298` and up.
- `00303`, `GLOSSARY.md` and `docs/markup-formats.md` still name the markdown as the source of the published artefacts.