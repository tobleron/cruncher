# The paragraph is the author's, and the two skeletons

- **When:** 2026-12-18 19:56 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `e074fc44b`
- **Goal of the session:** finish the chapter and chunk polish on the reference book — the rounds that take both
  editions to clean — and land the tags and the mindmap as skeletons.

## Summary of progress

The polish ran to its close. The reader asked why the pipeline breaks paragraphs the author did not intend to break,
took the rule out, and then set the retrieval rule beside it: a paragraph is never trimmed even when the budget is
short. Both were the same error and both are gone, measured before and after over the whole book. The entry was
re-carried and verified, both editions were measured in one run, and the defect census came back at **8** live
classes over **1 249** chunks. The tags and the mindmap landed as code shapes with no assertions and nothing
presented, on the reader's instruction.

What is left is the later stage the reader ordered: the tags in full, the mindmap in full, the bullet rule measured
out, the vision runtime at the training resolution, and the trial over eight books.

## What was done

- `crates/chunk/src/sentences.rs` — `break_long`, `blocks_of`, `sentences_of` and the three bars removed, with the
  reader's question recorded where the leg was. Five tests went with it.
- `crates/chunk/src/prose.rs`, `crates/chunk/src/chunk.rs` — the two call sites of that leg, each replaced by the
  note saying why the paragraph is not cut there.
- `crates/chat/src/budget.rs` — the best-matching paragraph now goes in whole whatever the budget; an overshoot is
  closed by dropping whole paragraphs (`whole_paragraphs_within`) and the first paragraph is never dropped. Both
  character slices and their two markers are gone.
- `crates/chunk/src/tags.rs` *(new)* — the vocabulary function with its three answers as doc comments, the frequency
  bar recorded as undecided, the pages enumerated.
- `crates/chunk/src/mindmap.rs` *(new)* — the node and edge shape over `map.yaml`'s own records, three kinds of
  edge named, two of them waiting on legs that do not exist yet.
- `crates/chunk/src/lib.rs` — both modules declared.
- `crates/chunk/src/captions.rs` — a caption the page prints twice carries the name once, with two tests.
- `crates/chunk/src/syntax.rs`, `crates/cli/src/commands/chunk.rs`, `crates/cli/src/commands/run.rs` —
  `syntax::terminated` and the four write sites that now call it, with a test.
- `crates/chunk/src/prose.rs`, `crates/chunk/src/regions.rs` — a chapter head the page prints in two cases carries
  the name once, read at the title grain and with two tests.
- `crates/chunk/src/chunk.rs` — a note the chapter already carries is not carried twice, de-duplicated on the note's
  own text rather than the rendered mark.
- `archive/…/integrity.json` — refreshed by `--build-index` after the re-carry.
- `tasks/01_In_Progress/00339_each_chapter_is_one_file_and_the_markdown_carries_the_topics.md` — rounds 6, 7, 8 and
  9 recorded with their figures.

Commits: `fix: the author's paragraph is never cut, at ingest or at retrieval (00339)`,
`feat: the tags and the mindmap land as skeletons (00339)`, `docs: rounds six to nine are recorded in the task
file (00339)`, `fix: a caption the page prints twice carries the name once (00339)`,
`fix: every chunk file ends on a newline (00339)`, `docs: rounds ten and eleven are recorded, with the census
blind spots (00339)`, `fix: a footnote the chapter already carries is not carried twice (00339)`,
`fix: a chapter head printed in two cases carries the name once (00339)`,
`docs: rounds twelve and thirteen are recorded, with the last fused head (00339)`.

## Decisions

- **The author owns the paragraph boundary, at ingest and at retrieval.** The reader, 2026-12-18: *"why do we break
  paragraphs that the original author did not intend to break? I think this rule should be eliminated what do you
  think?"* — and *"a paragraph is not allowed to trim even if budget is not enough, what happens is that the llm
  will decide to either include all the winning (highest probability of relevance) paragraphs."* The alternative
  rejected was keeping a ceiling on the paragraph for the model's sake; the measurement says the ceiling was
  pre-empting a cut retrieval made at a character count, and every paragraph this book carries fits the **64k**
  floor. Recorded in `CRUNCHER_REQUIREMENTS.txt` §2 and in the two modules above.
- **The first paragraph is never dropped.** When it alone exceeds the share the share is the figure that yields,
  because dropping the winner would answer the question with the runner-up. Recorded in `crates/chat/src/budget.rs`.
- **The tags and the mindmap are skeletons and nothing is presented.** The reader: *"put the basic skeleton in the
  code base for future refinement and testing."* Recorded in both modules' doc comments and in the task file.

## Verification

- `cargo test --workspace --no-fail-fast` — **947 passed, 0 failed**.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` at the workspace root — **0** errors or warnings;
  the same at `ui/` — **0**.
- `cargo build --release`, then `crunch --chunk` over the reference book with `DATA_CRUNCHER_PDFIUM` and
  `DATA_CRUNCHER_LAYOUT_MODEL` exported in the same call — exit **0**, **31** canonical chapters and **1 249**
  derived chunks.
- The re-carry came back byte-identical to the run on both directories: `diff -rq` reported **0** differing files on
  each side. `crunch --build-index` built over **1 249** chunks; `crunch --verify-archive` passed on the checksum,
  the source, the map and every chunk SHA-256.
- `crunch --assess-entry` — **1 249** chunks assessed, **958** in shape, **291** defecting, **8** classes, **2 087**
  rows, **11** classes reading zero.
- Paragraph measurements over the whole book, before and after, by `measure/paragraphs.py`: **3 016 → 2 920**
  paragraphs, over **1 500** characters **293 → 261**, over **3 000** **0 → 51**, over **6 000** **0 → 7**, over the
  **8 000** trim bound **5**, longest **2 992 → 16 712**.
- Chapter 20, the reader's own complaint: a name carried **twice** in the first **12** lines is now **2 of 31**
  chapters, against **32 of 34** at the start of the work.
- Rounds 10 and 11, measured on a further full re-run and re-carry: captions lifted **64**, carrying the run
  doubled **2 → 0**; files without a terminator **1 184 → 0** on the derived side and **31 → 0** on the canonical
  one. `cargo test --workspace --no-fail-fast` after both — **950 passed, 0 failed**; clippy clean at both roots.
- **The census did not move** — the same **8** classes over **2 087** rows, every class at the same figure — because
  `defects.rs` reads paragraph and heading shapes and no leg reaches a file's last byte or a caption's internal
  repetition. Both defects were found by reading the carried files.
- `cargo test -p chunk --test oracle_parity -- --ignored` — **1 passed, 2 failed**, and the same two fail with
  today's changes stashed, so the divergence predates both legs. It is a file-count and title difference (**20**
  names against **23** on one book), which `00288` and `00312` already record.
- Rounds 12 and 13, measured on a further full re-run: doubled chapter heads **10 of 31 → 0 of 31**, every chapter
  now opening on its own name; footnote marks **79 → 63**, consecutive duplicates **8 → 0**, repeats in a chapter
  **12 → 0**; captions lifted **64** with **0** doubled and **0** files without a terminator on either side.
  `cargo test -p chunk` — **396 passed, 0 failed**; clippy clean at both roots.
- **The one chapter head still fused** — `00020`, `= MatterSTRUCTURE OF MATTER`, the chapter's name and the page's
  running head glued with no space between them, the map carrying `MatterSTRUCTURE OF MAT TER`. `spans.rs` already
  records the page: the running head prints at **2.00 pt** on a line whose largest run is **24.00**, so it is
  *smaller* than the title and a one-sided size test admitted it. One file of **31**; the fix belongs to the
  line-join and not to the title rule.

## Open items / blocked on

- **The archive's `map.yaml` carries no topics.** Only `crates/cli/src/commands/chunk.rs` attaches `topics` to a
  record; the archive routes build through `MapEntry::from_structure`, which sets it to `None`. So the reader's
  question — how many markdown topics belong to one chapter — is answered in the run's output and not in the entry
  they read. Landing it adds two keys to every record, which the parity jobs read byte for byte against the capture
  set. Tracked in `tasks/01_In_Progress/00339_each_chapter_is_one_file_and_the_markdown_carries_the_topics.md`.
- **Round 4b, undecided** — whether `glossary-fused-into-prose` should name what it finds: **75** bibliography runs,
  **14** prose with a colon, **6** headings with a colon and **0** glossary entries.
- **The later stage**, ordered by the reader: tags in full with tests, the mindmap in full, the bullet rule measured
  out (`List-item` peaks at **0.170**), the YOLO runtime at **1280×1280**, `00331`'s remaining rules, the trial over
  eight books via `scripts/run_book.py`, `00337` scanned-page conditioning, `00338` reading an EPUB.
- **The census has two blind spots**, and the finding is the reason to keep reading the files: a doubled caption and
  a missing terminator are defects the reader sees and the table does not count. Tracked in the task file beside
  rounds 10 and 11.
- **The reader's three retrieval rules are agreed on scores and waiting on the effort rule.** They asked for the
  best method that maximises accuracy inside the budget and for cruncher to work out how much effort a question
  needs — stop early when the top candidate already carries solid evidence, investigate deeper when it does not —
  and whether all of it can be measured algorithmically. Answered; the answer is a ranked ladder with a measurable
  stop condition and a coverage figure computed on the question's own words. Not yet coded.
- **The public mirror** — `git push` is the reader's side task and the repository keeps no remote, so
  `scripts/publish_github.py` publishes the snapshot at a round close.
- **`tmp_good_chunks/` and `tmp_bad_chunks/`** are still gitignored (`.gitignore:118-119`); the question put to the
  reader is unanswered.
## The close of the stretch — rounds 15 to 20, and the reader's six questions

Six rounds landed, each with its own measurement, and the reader's four findings were answered from the original
pages rather than from the code.

**What the reader found, and what the page said.** *`speARCHIMEDES'S`* in chapter 4 is PDF page 31, a **two-column**
page: the left column is the `KEY TERMS` glossary and the right column carries the run-in head
`SPECIFIC GRAVITY AND THE DENSITIES OF PLANETS`. The prose ends `…is 2.3. The spe-` at the column edge and its
continuation is on the next page, so the glossary's first entry was welded onto the prose's cut — one line, two
defects. *`== THEM`* in chapter 23 is PDF page 244, where one caption is printed over three capitals lines and the
third carries a full stop, so the run-in leg promoted the caption's own tail to a heading. The repeated names are
**6 of 31** chapters printing their own name in the first 12 lines, **4** of them from the part line.

**The two rules that were measured wrong and are recorded wrong.** The footnote leg first read the page's own
heads only, which took **63 → 62** — one — because the head a note carries prints on the *facing* page; the
book-wide set takes it to **41**. The caption leg first read the run's *length*, which broke
`["CONSERVATION OF MASS.", "ELECTRIC CHARGE."]` — two consecutive run-in headings — into prose; the bar that works
is *where the run closes*, because a caption wraps mid-sentence and a run-in closes on its own line. Both are
written down beside the round, because a rule that was tried first and refused is the reason the second one is
narrow.

**The reader's determinism question, answered.** Three rules read a fact of the page and work on any PDF — the
picture path, the contents line, the address. The footnote rule is deterministic but bounded by the model's labels.
One limit is named rather than smoothed: several thresholds were measured on this book, so **the rules are general
and the constants are book-derived**. The `--labels` census is the instrument that would show whether a label set
carries onto another book.

**The reader's editorial-pass question, answered.** Not as a replacement and not early over every chunk: the
archive is verified by checksum and the parity jobs compare byte for byte, so a non-reproducible pass breaks the
contract; the measured cost is one request per chapter at 300 s with no retry and no resume; and a rewrite that
does not carry the page provenance breaks the retrieval the project is for. But the census answers it with a
number — the model **already labels the two families the rules guess at**, `figure_title: 64` for captions and
`aside_text: 42` for glossary boxes — so the next round reads the model's own label instead of a text-layer guess.
The one place a pass would earn its cost first is the front matter.

**The reader's page-number question, answered.** **0** page numbers arrive as a line of their own in either
edition; the front matter's contents list carries **2** visible ones, which are the book's own printed entries;
**24** chapters carry their page as a hidden attribute; the markdown copy carries **0** of either. The model reads
**362** folios over **365** pages, **4** roman.

**The sweep, both editions.** Canonical **2 075 rows over 7 classes → 2 037 over 6**; derived **2 097 over 6 →
2 059 over 5**. `paragraph-ends-on-a-word` **160 → 135**, `glossary-fused-into-prose` **199 → 195**,
`caption-fused-into-prose` **112 → 110**, and one class that went the wrong way, named: `no-section` **67 → 68**.

**Six commits and one docs commit**, all with the reader's quote in the message: `a0abc5e84` (the wrapped caption),
`57f436227` (the part line), `7888b7819` (the progress script sends a file), `37569e07e` (the folio census),
`dcf4172bf` (the carried entry's integrity), `f1ccb76ff` (the record). **409 chunk tests pass, 0 fail. Clippy clean
at both roots.**

**The route check.** The reader reported *"i have not received any replies from you"*; the API answered
`ok: true` on message **90** into chat **6331617916** (`rogue800`), the queue held **0** unacknowledged updates and
the offset file was at **630235638**, so the send route is confirmed and the gap was on the reading side, not the
sending one. The front-matter file went as an attachment (**89**).
