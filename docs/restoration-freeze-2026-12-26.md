# The Restoration Pipeline, Frozen at 2026-12-26

**The reader's instruction:** *"the PDF restoration pipeline we will freeze it at that, make sure to document every
achievement and log every failure that we still have to solve. What we will begin doing now is work on every other task
that does not require the vision model passing (padlock, yolo, any other lightweight models ok), and we need to finish
the pending tasks queue."*

**What the freeze is.** The restoration work — reading the page, deciding what a line is, joining a paragraph,
polishing the chapter — stops where it stands. Nothing below is reopened by this document; every failure in it is
**logged**, not withdrawn, and each carries the task file that owns it.

**What runs instead.** Every task in `tasks/00_Pending/` whose work does not need the vision pass. **Padlock
(PP-DocLayoutV4), YOLO and any other lightweight model are permitted** — the exclusion is the vision model only.

**Where the state lives.** The task files are the living record and are updated; this document is the freeze's own
snapshot and is not edited to follow them.

---

## What the pipeline does now, measured

**The page's own left edge decides what an entry is.** The edge is carried on every page whose character baselines and
printed lines part company, paired by their words. Reach over the six live entries: **734 of 734** pages with a text
layer — Rumi **33/33**, the encyclopedia's first hundred **100/100**, its pages **46-65** **20/20**, Icke **107/107**,
*Science of Everyday Things* **365/365**. The one book with no text layer is **0 of 9**, and the reader's correction is
that *"if there is no text layer it is not processed until OCR is done"*, so the page's facts arrive with OCR.
Placement reaches **45 966 of 45 974** block lines; the **8** that do not place are **4** distinct all-caps chapter
titles, which are headings and not entries. — `00410`

**The page's own line decides a word split in half.** The case-and-length bounds were replaced by the reading *"both
halves are one printed line"*. The measurement that put the case tests out of work: **881** places end mid-word and
continue on a letter, **754** open on a capital, and the rule reaches **1** line because the book's own printing refuses
the other **753**. The new reading reaches **1 428** places carried and **4 686** refused on the carried book, **22**
and **126** on Icke, **0** and **0** on Rumi, and both readings agree on every one. The reader's own place is whole in
the edition — *much louder than 120 dB: a rock band*. — `00410`

**The closing bracket is read off the page, not off the character.** Five books come back with **0** differing lines:
*Science of Everyday Things*, Rumi, the encyclopedia's pages **46-65**, the no-text-layer entry and Icke. The
encyclopedia's first hundred moves **7**, and `paragraph_breaks` fell from **42** to **40** on the reference book and
from **135** to **133** over the six — the first movement that criterion has had. — `00405`, `00410`

**The picture route runs over every book that carries pictures.** **212 of 212** plates reconstructed: **147** of
*Science of Everyday Things* (**96** comparable), **64** of Icke (**57**), **1** of Rumi (**1**). The green edge falls
**37 → 0** on the first book and **42 → 21** on Icke, so half of Icke's green survives the route and is recorded rather
than smoothed. The route is standardised and written down. — `00405`

**The page furniture is taken out before any line is repaired.** **14** lines and **0** removed against the website's
**91**, so no regression on the two books, and the assembled figure the reader judged at **18%** is **0%** on *Science
of Everyday Things*, **1%** on *Who Really Rules the World* (four shared bibliography entries) and **0%** on the
encyclopedia. — `00378`, `00379`

**A chapter takes its title from the page.** **9 of 19** chapters named on *A Selection of Poetry by Rumi*, against
**0 of 31**, **0 of 6** and **0 of 24** on the three books that already carry headings. `titles` and `headings` fell
from **19 of 19** to **10 of 19** and the named rows from **334** to **315**. — `00379`

**One word list, and the coverage behind it.** A flat list of **768 249** words, **9.0 MB**, built in **3.4 s**, read
instead of the **5.4 GB** under `data/dictionary/`. Over **70** chapters and **21 664** distinct words: the machine set
plus Wiktionary **82.3%**, every machine dictionary together **78.0%**, Wiktionary alone **65.7%**, the biggest single
file (Open English WordNet, **220 996** headwords) **63.5%**. — `00381`

**A model answer is cached and read back.** **20.3%** of lines keep their answer across a re-cut (**2 424 of 11 967**:
physics **20.1%**, Icke **26.3%**, encyclopedia **18.7%**), and a second pass with no re-cut between them read **6 of
9** back and re-asked **1** — the one whose text the first pass had repaired. — `00304`

**The base model exists and the rules ran over the whole archive.** `docs/base_book.adoc`, **363 lines** and **1 289
words**, carries every element the reader named plus the fifteen that were missing; the four layout rules ran over all
**31** chapters and over the other two PDFs. — `00379`, `00394`

**The tree is green at the freeze.** `cargo test -q -p chunk --lib` — **790 passed, 0 failed**. `cargo test -q -p
extract --lib` — **339 passed, 0 failed, 7 ignored**. `cargo clippy --locked --workspace --all-targets -- -D
warnings` — **0** lines at both roots. `--verify-archive` passes on the encyclopedia, Rumi and Icke. The re-cut is
deterministic: two runs of the same book came back with **0** differing lines.

---

## Failures still open

### The cut, on the reader's own book — `00405`

- **The join is one place, not a class.** A word split in half and read as a defined term is rejoined with no space, and
  the rule fires on **1** line of the library. **The rest is not started**, and a second re-cut reproduces all three of
  the reader's findings exactly, so they are code defects and not stale artefacts.
- **The regression is under neither bar.** `paragraph_breaks.py` is **40** against the bar of **31** on the reference
  book and **133** against **109** over the six live entries. Both are down from **42** and **135**, so the direction is
  right and the number is short.
- **The stray word is diagnosed and not fixed.** A section title is written twice — once as the section and once inside
  the body below it. The two places the run-in is decided are `crates/chunk/src/running_head.rs` → `strip` and
  `crates/chunk/src/headings.rs` → `classify`.

### The structure leg — `00410`

- **The third rule's route is not located.** The encyclopedia's first hundred still splits *…by The Sea Lions (1849)*
  over *and finally by The Ways of the Hour (1850)* — **7** differing lines. The instrument printed **279** prose joins
  and **40** page-seam joins and `grep 'Sea Lions'` returned **0** on both, so neither `continues` site is the route and
  the leg that inserts the break is unnamed.
- **Two steps of the task are unworked.** Retire the replaced case rules, and re-measure the shape census over the six
  entries before and after.

### The furniture leg — `00378`

- **Chapters 6 and 9 are still not book text.** The leg took the column fragments, the stamps and the repeated labels;
  what is left in those two chapters is the menu itself, including *NETZWERKGDIE WAHRHEIT IST*.
- **A display rule collides across the library.** An all-capital line of three or more words removes **14%** of the
  website's remaining content lines and **11%** of Britannica's, and Britannica's samples are a contents page whose
  display titles are split across lines and rejoin. So the obvious rule takes the book's own contents page with it.
- **No single mark separates them.** Pipe-led `^|`: Rumi **430 of 841**, the website **412 of 1 392**, *Science of
  Everyday Things* **0 of 5 743**. Dot-led `^.`: the website **43**, *Science of Everyday Things* **52**. Capitals:
  **13** on the website, **81** on the physics book.
- **The repeated-line signal is weak on a printed website.** Over **107** pages and **2 971** lines, **1** line appears
  on **40** pages and **2** on **15** — a printed site carries its own menu per page, so repetition does not name it.
- **The fused pair is not reachable by the vocabulary.** The page holds *NETZWERK* at y **214.4** and *GDIE WAHRHEIT
  IST* at y **247.2**, both at left edge **135.7**, step **32.8** against the **18.8** every neighbouring line takes.
  *NETZWERK* is printed **0** times in the book's own text and **0** times in the word list of **184 860** words, and
  *GDIE* is not a word. `00382` owns the leg.
- **One residue the repeat rule cannot reach.** *NEW!* on its own line was three copies before the strip and one after,
  so it no longer repeats and the rule stops firing on it.

### The cut's own open questions — `00367`

The ten aggregated files each carry their own open questions in `tasks/02_Done/`, under the name of the file that asked
them. The cut's largest known defect class — **the indent** — is recorded there and is what the page-side readings block.

### The model sequence — `00304`

- **Steps 2, 3 and 5 are unworked.** The eviction is not recorded in `crates/phases`, the repeated swap is not
  collapsed, and the plan's shortfalls are not stated in the `crunch --floor` register.
- **The vision leg is absent until a small model is fetched.** The recommended candidate is `PaddlePaddle/
  PaddleOCR-VL-1.5` (**0.9 B**, Apache-2.0), the only candidate serving two passes at once and the only one with a
  published scan score above **90** (**93.43** on Real5-OmniDocBench). **Nothing is downloaded without the reader's
  approval.**

### The library's residue — `00394` → *Recorded defect catalogue*

**27** records open or unresolved. Each is logged here with its own figure; the file holds the fuller wording.

1. **Pictures lack captions, sizes or valid targets** — **150** pictures, **57** references resolving to no file, **64** picture-side lines undecided between caption and printed title.
2. **The base book's declared image directory is absent** — it declares `../figures` and cites `p00001-00.png` and `p00002-01.png`, which exist only inside archive entries.
3. **Detected tables are not routed as tables** — **9** table regions over **30** pages; one trade table arrives as a **10 765**-character line.
4. **Sentence and word-boundary defects remain** — **712** paragraph breaks inside sentences; cut words **550**, **504**, **261**; two titles with a leading `|`; six lines ending mid-word in a hyphen.
5. **Run-together words remain** — **49** encyclopedia rows, **26** hyphenated compounds, **23** spelled apart; `churchof` and `bishopof` remain.
6. **The spelling blind spot is unrepaired** — **555** distinct words on the physics book have no form within two edits, the wider measurement is **991**, and the model pass was not run.
7. **Eight elements have no page-side evidence contract** — `underline`, `line_through`, `bullets`, `numbered_points`, `links`, `question_marks`, `line_breaks`, `split_blocks` — leaving **398** held-open rows, **95 of 104** on the poetry book.
8. **Headingless or untitled chapters remain** — ten poetry chapters untitled; **91 of 133** canonical chapters without headings; four entries with no matching heading.
9. **Page-range fidelity is incomplete** — the re-cut census has **31** page ranges absent; the library-wide measurement was dropped.
10. **Caption order cannot be proved by the existing order metric** — caption above versus below returns **0.7101** over **27 415** pairs.
11. **Caption and image counts are not settled** — `images` moved **4 → 3** without an explaining hypothesis; the caption figure **9** predates the writer's restoration.
12. **Verse detection is not generalised or wired** — a second poetry book is required; the geometry helper is not called; non-verse marks remain in noise and maths runs.
13. **The base model is incomplete and its appearance is unconfirmed** — **19 of 20** elements; question marks deliberately omitted; the hand-written stylesheet is an approximation.
14. **The goal document carries template and table residue** — nine brand placeholders; a completion command that does not exist; rows **40-79** restarting with `|` after blank lines without a table header.
15. **The two-column fix has an unresolved gate** — the gate changes by **+5** tokens, none prose; a word-length-rule crop is also owed.
16. **The no-text-layer book is only one-ninth cut** — **9** pages read against **39** map entries.
17. **Internal names and document-header facts are missing** — **80+** internal-name lines and four header attributes the pipeline has no fact for.
18. **The canonical and derived editions still disagree** — **3 048** characters apart; assembled books **540** words apart; **27 of 31** chapters differ; an earlier record names **2 085** words lost at subdivision.
19. **The external model configuration file is not built** — required precedence is flag, environment variable, file, then endpoint resolution.
20. **Input and language support are limited** — English only; other languages detected and preserved but not supported; two Arabic books excluded; DOCX, HTML and EPUB need file-specific validation.
21. **Clones can lack book text, originals and pictures** — generated text is not shipped; originals are ignored; figures and indexes are rebuildable only where the book exists.
22. **Most image objects do not travel as pictures** — **88.6%** of **9 688** image objects classified as not pictures, including **7 476** whole pages and **1 107** rules.
23. **Structure validation is not semantic proof** — page coverage and map agreement do not prove boundary accuracy.
24. **Some subjects have no page placement** — of **70** subjects, **3** are unplaced and shown as `no pages`; they open the coarsest chapter rather than a true page slice.
25. **Icon work and a reader verdict remain open** — five chrome or rail glyphs and the reasoning bulb are hand-drawn; the shipped `eagle` reads as a garment.
26. **Telegram voice notes can be acknowledged and lost** — the watcher was alive, the note was reported, not fixed, and is tracked nowhere.
27. **Documentation path and format errors** — the README calls the extractor the PyMuPDF service client; AGENTS still says chunks are markdown; the download queue has a duplicated models path; the base book says "Second edition" while setting `:edition: first`.

---

## What waits on the eyes

Three things are held by the freeze because they need the vision pass and not a lightweight model:

- **`00371` — the rules tested on two books and vision judging the rest.** The comparison is the original PDF, the
  padlock view, the `book.adoc` after the rules and a vision reading; the reader's worry is that Britannica's cut words
  come from the rules.
- **`00382` — the page's own underline and strike-through.** Steps 1 and 2 are measured; the leg waits on the reader's
  eyes, and `00378`'s fused pair is owned by it.
- **`00394` record 13 and 25** — the base model's appearance and the reader's verdict on the first sheet.

**The standard that keeps them held, from `AGENTS.md`:** the model's own read-back returned **0 agreeing** pages out of
**19** on one set and out of **70** on another, so a pre-publication pass with no human check has no authority, and
*"the reader's own vision is the only one that has read a page correctly."* Where a part cannot be recovered the word is
**generated and marked** (`[ai]#word#`), because *"a marked word is a defect the reader can see, and an unmarked one is
a defect they cannot."*