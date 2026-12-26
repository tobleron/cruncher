# The page's own type reads a heading, and the feasibility answer is measured

- **When:** 2026-12-26 03:20 (local), closed 11:38
- **Branch / HEAD at close:** `main` at `bcc88475a`, with the six-book rebuild chain still
  running in the background (`proc_6db13280878d`, log `.tmp/recut_chain.log`)
- **Goal of the session:** turn the reader's method critique into a landed rule — the page's
  typography decides what an element is — answer whether every PDF shape can produce an
  ebook by accurate detection of every element, and fix the two defects the reader is
  looking at in the published books: the lone `H` line and the `::` marks.

## Summary of progress

The heuristics leg (`00410`) landed in two commits: the page's type scale now decides which
reading is primary, and the write pass reads the page's size together with the line's own
marks. Measured first, the page's size **alone** is not a sufficient reading — **40** lines
above the body across two books and none of them a title — so the two facts are conjoined
where a scale exists and the case reading stands alone where it does not, which is the
reader's own chosen route. Over the whole library, cut like-for-like on one build, the page
reading returns **852** headings against the case reading's **862**, and all **10** of the
difference are contents rows. The e2e suite passed once Pdfium was bound. The feasibility
question is answered with counts over all **18** books rather than as an opinion.

Both defects the reader then named are fixed in code and committed. The `::` marks are
AsciiDoc's own description-list mark, so the canonical copy was right and the two published
editions were wrong: neither route read the mark, so it printed as characters. The lone `H`
is not the paragrapher at all — a leg that lifts a title fused to prose read the initial as
a heading and the write then refused it, leaving the letter alone with its period gone.

## What was done

- `crates/chunk/src/levels.rs` — `sizes_on_page`, `SCALE_LIMIT = 6`, `scaled`; the gate is a
  majority vote over a chapter's pages, so a book keeps one reading (`852ec7a66`).
- `crates/chunk/src/typography.rs` — **new module**, `Scale` with `carries`, `reads_as_title`,
  `Scale::of`, six tests over measured lines (`87039a989`).
- `crates/chunk/src/headings.rs` — `classify_with` beside `classify`, and the promotion pass
  reading `Scale::reads_as_title` (`87039a989`).
- `crates/chunk/src/chunk.rs` — one `Scale` built per page and handed to the classification;
  `CRUNCHER_TYPE_FORCE` so the case reading is reachable on one build (`6cd8e6270`).
- `tasks/00_Pending/00410_Stage3_structure_the_page_s_own_layout_and_type_decide_what_an_element_is.md`
  — Steps 1, 3 and 4 marked landed; four measurement notes added.
- `data/archive/*/check.tsv` and `integrity.json` — the check leg ran over all six entries.
- `crates/archive/src/lib.rs` — the liveness rule reads the leading `_` mark and not a list of
  three folder names (`3248933a3`).
- `crates/cli/src/commands/publish.rs` — `--publish-entry all` resolved through
  `archive::live_entries`, the reading the assemble and check legs already carry (`719f2e945`).
- `crates/publish/src/{lib,adoc,pdf}.rs` — `definition_of`, the one shared read of the
  description-list mark, and a branch in each published edition so the term is set apart and
  the mark never reaches the page (`39daa4bae`).
- `crates/chunk/src/headings.rs` — a run-in cut whose title is one letter is refused, so an
  initial inside a paragraph no longer breaks it; one test from the reader's own page (`bcc88475a`).

## Decisions

- **Conjunction, not substitution.** The page's size ranks the line and the letters decide
  whether it is a name. Size alone was measured and rejected: **40** candidates, **0** ending
  in `. ! ?`, **0** carrying an italic span, **0** opening with a dash, running **9–22** words
  against a title's **3–5**. Recorded in `00410` and in `Scale::reads_as_title`.
- **The diagnostic went before the commit, not behind a flag.** `TYPE`, `CAND`, `MOVE`,
  `set_apart_count()` and the free `is_set_apart` were removed once the census had answered
  the question; only the reading switch stayed, because the comparison needs it.
- **A count taken from a different binary proves nothing.** The first "identical on all six"
  claim was wrong — the forced flag was still exported in the shell. Corrected by re-cutting
  both ways on one build (`6e8fac1bb`).
- **A re-cut is stable per entry.** `.tmp/recut_stable.py` fingerprints a folder, re-cuts, and
  fingerprints again: *Who Really Rules the World* returns the same hash, so the earlier drift
  was the build, not the run.
- **One read, two editions.** The description-list mark is read once in the publisher's crate
  root and called from both routes, so the ebook and the print cannot drift apart on it. The
  alternatives — a branch in each file, or reading it in the chunker — were rejected: the
  canonical copy is right as it stands, so the fault is the renderings and not the source.
- **The read is narrowed, not the write.** The write's own name test was tried first at the
  read point and it broke an earlier win, because every cut past eight tokens is a real
  heading (task `00312`, page 276 — a caption that folds whole). One test failed, so the
  guard is one letter wide and nothing wider. Recorded in `head_run_in`.
- **A sample of six cannot answer a whole-library question.** The green-edge figure of `0` was
  six pictures per entry; measured over every plate it is **116 of 154**. The earlier figure
  is withdrawn here and not corrected in the older note, which is a dated snapshot.

## Verification

- `cargo test -p chunk --lib` → **773 passed, 0 failed** in **0.09 s**; `cargo clippy
  --workspace --all-targets -- -D warnings` → **0** error or warning lines.
- `pytest tests/e2e -q` → **6 passed** in **810.11 s (13:30)**, with `DATA_CRUNCHER_PDFIUM`
  bound. The earlier **6 failed in 1.96 s** was the same suite without the binding.
- `--check-entry` over all six → **90 chapters checked, 150 named defects, 468 held open**.
- `python3 .tmp/headings_count.py` → **15 / 21 / 6 / 4 / 94 / 722** under the case reading and
  the same on four entries under the page reading; **852** against **862** headings overall.
- `python3 .tmp/defects.py` → repeated title **1**, orphan heading **103**, sentence cut **979**.
- Gate readings: **66 of 66**, **214 of 214**, **728 of 728**, **8 of 200**, **0 of 18**, **0 of 40**.
- `--assemble-entry all` → exit **0**, **6** books assembled, no failure line, against exit **1**
  before the liveness fix; `--publish-entry all` → exit **0**, **6** published, every `book.pdf`
  written **12-26 04:16** against a `book.adoc` of the same minute.
- Green edges over six plates on two entries: **0**, against **7 254** measured before the picture
  fixes (`python3 .tmp/green_edge.py`, venv Python). **Superseded in this session**: measured
  over every plate — `python3 .tmp/green_shape.py <entry>/figures` — the two entries carrying
  figures hold **154** plates and **116** carry green-dominant pixels (*Icke* **41 of 57**,
  *Science* **75 of 97**), **115** of them border-shaped and one a tint; `python3 .tmp/source_green.py`
  on *Science* page 1 at 150 dpi returns **0** green, and `crates/publish/src/webp.rs` decodes
  and re-encodes with nothing composited.
- The `::` census (`execute_code` over the six `book.adoc`): **789** lines carry the mark,
  **149** of them picture marks and **640** dictionary entries, **639** with a term in all
  capitals and **1** mixed case; per entry **1 / 0 / 0 / 0 / 61 / 727**.
- The lone-letter census: **35** lines over the six books — *Science* **8**, the Britannica's
  first hundred **20**, its scan **3**, Rumi **2**, pages 46-65 **2**. *Science* page **339**
  holds the paragraph as one text block at x **154** with the initial inside it, and
  `--trace-entry` traced **1** unrelated place.
- `cargo test -p chunk --lib` → **774 passed, 0 failed**; `cargo test -p publish --lib` →
  **48 passed, 0 failed**; `cargo clippy -p chunk -p publish --all-targets -- -D warnings` →
  **0**; `cargo build --release -p cli` → finished.
- `cargo test -p archive --lib` → **16 passed, 0 failed**; `cargo test -p cli --bins` → **201 passed, 0 failed**.

## Open items / blocked on

- The picture leg cannot re-run: the masters are gone, so the re-opened gate must re-plate from
  `original.pdf`. Tracked in `00404`. The plates carry green on **116 of 154** — the green is
  upstream of the encoder, so the correction belongs to the figure stage and no fix is written.
- The two fixes landed in the artefacts after the note was written: the chain ran clean over all
  six — re-cut, assembled, published — and `python3 .tmp/published_check.py` measures the
  **published** editions: **0** marks in every ebook and every print edition (**662** pages and
  **116** parts read), against **789** in the canonical copies, and single-letter lines **35 → 5**.
  The five that remain are a different class: a signature (`R.`), a citation initial (`A`, `T.`)
  and equation fragments inside a displayed block (`V`, `T`).
- `00361` step 1, the repaired scan, has no measurement and no artefact.
- The endpoint's queue dominates a run: **88.9 s** for **8** tokens against **0.8 s** of work.

## Next steps, in order

1. `python3 .tmp/published_check.py` after any further re-cut — it reads the **published**
   editions, not the canonical copy, so it is the check the reader's own complaint is measured
   against: **0** marks and **5** single-letter lines are the figures it is compared to.
2. `python3 .tmp/green_shape.py data/archive/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/figures`
   after any re-plate — **116 of 154** is the figure it is compared against.
3. Read a published book with the reader's own eyes — the sample of 5 of 365 pages the standing
   rule asks for before a published edition is trusted.
4. `python3 .tmp/headings_count.py` after any re-cut, and read `.tmp/headings_page.txt` against
   the previous one before quoting any heading number.
5. Re-plate the pictures from `original.pdf` before the picture leg is re-run (`00404`).