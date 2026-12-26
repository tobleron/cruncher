# data/sample-chunks — the route, on three books

Chunked under the reader's chunk rules, so the route can be compared by eye and against the sample it was
tuned against.

| File | Book | Pages | Chars | Paragraphs |
| --- | --- | --- | --- | --- |
| `00001_Conservation_Laws_of_Mass.md` | Science of Everyday Things | 36–37 | 9 197 | 13 |
| `00000_Conservation_Laws_of_Mass_rust_route.md` | the same two pages, **native Rust route** | 36–37 | 9 146 | 19 |
| `00000_The_Rumi_Selection_rust_route.md` | A Selection of Poetry by Rumi | 1–4 | 3 012 | 25 |

The first is the **sample** the reader judged — one temp-0 model request over the stretch, assembled by
`/tmp/cruncher-chunkwork/scripts/assemble.py`. The other two are the **native Rust route**, `crates/chunk`,
with no model in the leg. Run them yourself:

```bash
DATA_CRUNCHER_PDFIUM=… cargo run -p chunk --locked --example route -- --pages 36-37
DATA_CRUNCHER_PDFIUM=… cargo run -p chunk --locked --example route \
  --book "A Selection of Poetry by Rumi (33p).pdf" --title "The Rumi Selection" --part "" --pages 1-4
```

`--book`, `--title` and `--part` take the three facts the sample's one request supplied, so any book in
`data/input/` runs without editing the file. **Seven books measured**, and every one returns `PAGE BREAK` **0**,
`Unstructured` **0**, `title_generated` **0** and the per-chunk disclosure **0**.

## Did the Rumi chunk close on the poem's end, or on a page seam?

**On the page seam** — the reader asked exactly this, and the measurement is what it found. Page 4's last
three lines are:

```
of dust into pure gold!
Look! This is Love - Poems of Rumi,
Annemarie Schimme
```

`Look!` closes a sentence, so the cut stopped there and the page's remaining lines — the poem's own closing
title and its translator's name — were **carried into a next chunk that did not exist and dropped**. The
fix is in `close_every_chunk`: on the last chunk the tail is appended rather than carried, which is the
reader's own second option, *"complete the chunk and close it here, but never cut off."* Both lines are now
in the chunk, and it ends **27 blocks** later than before.

**And the closure is still not a poem's end, because the page is not one.** `Annemarie Schimme` is a word cut
mid-way — the book's own last printed line on that page — so `closes_on_a_sentence` reads **false** and that
is the honest state, not a defect of the cut. A book whose last page ends mid-word cannot close on a
sentence; what the route now guarantees is that **nothing is lost between the two halves**.

## What the sample and the route agree on

Measured over *Science of Everyday Things*, and asserted in
`crates/chunk/tests/route_over_a_real_book.rs`:

- **4 headings, in the book's own order** — `CONSERVATION OF MASS`, `ELECTRIC CHARGE`, `FIRING A RIFLE`,
  `ROCKETING THROUGH SPACE`. All four are the book's own run-in titles, found deterministically by
  `crates/extract`'s `runin::sections`, and every one of them is promoted to `##`.
- **The paragraphs, and here the sample undercounts: 13 against the route's 19.** Both break where the book
  indents, not by character count — but the sample's page-margin reading lost seven paragraphs' breaks
  because their indent fragments did not locate in the joined prose: four of them sit inside one
  **2 624-character** block and three inside one **1 818-character** block. The route's per-column bounded
  rule (task `00312`) marks **8** on p36 and **9** on p37, and every paragraph the book prints survives as
  its own block — **19**, measured over the two pages.
- **0** of each of `PAGE BREAK`, `Unstructured`, `title_generated`, `Title added by the pipeline`.
- **9 197 vs 9 146 characters** — the difference is the two header lines that moved into `map.yaml`
  (difference 1 below); the body is the book's own prose on both sides.

## Where the sample and the route differ, and why the route is right

Three differences, `diff`-able, all named rather than hidden:

1. **Both page numbers left the chunk** (task `00311`, remark 4). The route carried them for a while —
   `*Source: …, pages 36-37*` and `*Printed pages 30-31*` — on the claim that four modules parsed the
   source line. **That claim was measured wrong**: `crates/summarize/src/polished.rs` reads
   `PDF physical pp.` and not this line, `crates/editorial/src/run.rs:38`'s `Chapter.pages` is supplied
   by its caller, and the only reader was `chunk/src/shape.rs`'s own gate. `map.yaml` carries
   `document`, `start_page`, `end_page`, `page_range`, `start_printed_page` and `end_printed_page` once
   per entry, so the two lines were a second copy of facts the entry already holds — measured over the
   archived book, **361** `*Source:*` lines and **336** `*Printed pages …*` lines.
2. **The part line.** `*General Concepts · Conservation Laws*` on both, now — the book's own outline path
   joined, with no generated title appended. The earlier `*General Concepts · Conservation Laws of Mass*`
   mixed the book's heading with the pipeline's own title; the reader's rule 1 puts the book's sub-titles in
   the chunk and the pipeline's title in the metadata.
3. **The last sentence, and the page is not a sentence.** Both end `…Not only is "pushing" irrelevant to
   the operation of` — the book's own last printed line on p37, an idea cut in half. The route keeps it as
   the final block rather than dropping it (`close_every_chunk` — the reader's own second option,
   *"complete the chunk and close it here, but never cut off"*), so nothing is lost between the two halves;
   in a whole-book run the continuation lands in the next chunk. `closes_on_a_sentence` reads **false**, and
   that is the honest state of a page that ends mid-line.

## The three facts handed over

The sample is not reproduced byte for byte by design. Three decisions came from the model in one request
(`split.json`: 1 185 completion tokens, 55 s) and are **supplied** to the route as the entry the scan
would hand it: the page range, the title, and the printed folios. Everything else — the margin head, the
furniture, the paragraph breaks, the heading promotion, the hyphen closing, the sentence closing — is the
route's own.

`metadata.json` is the sample's aggregated block, and the disclosure rule lives in it: **once**, in the
metadata, and zero times inside any chunk.