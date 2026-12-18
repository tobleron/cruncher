//! Chunk markdown (task 00244, Phase 3).
//!
//! A chunk is a markdown file with **two** parts: a heading, and the text itself. The
//! provenance is not in it (task `00311`).
//!
//! The reader, 2026-12-15, on the chunks of the complete book: *"Page ranges should not be a
//! title, because when an LLM processes the chunk it gives more importance for the title than the
//! content"* and *"The source, volume should be in the top footer … I believe they should be
//! included as metadata as well"*. Measured over `archive/Science_of_Everyday_Things…`: **361**
//! `*Source:*` lines and **336** `*Printed pages …*` lines, against `map.yaml` carrying
//! `document`, `start_page`, `end_page`, `start_printed_page`, `end_printed_page` and `page_range`
//! **once per entry** — so the per-chunk lines were a second copy of facts the entry already holds.
//! Nothing in Rust parsed them: `crates/summarize/src/polished.rs` reads `PDF physical pp.` and not
//! this line, and `crates/editorial/src/run.rs:38`'s `Chapter.pages` is supplied by its caller, so
//! the only reader was `shape.rs`'s own gate — which now reads the chunk's own page fields.
//!
//! Two naming helpers come from `legacy/scripts/utils.py` and are ported here rather than
//! re-invented, because a chunk file's name is part of the archive's identity.

use extract::engine::plates::Plate;

use crate::{contents, design, display, figures, headings, prose, ranges, regions, seam, sentences, spans, tracking};
use crate::prose::Furniture;
use crate::structure::StructureEntry;
use crate::syntax;
use crate::syntax::Form;

/// The line between pages inside a chunk body — **defined, and no longer emitted** (task `00288`).
///
/// The reader: *"things like PAGE BREAK should not be included in the chunks, these are not friendly for
/// LLM processing."* The constant stays because `ui/src/library.rs:131` and
/// `legacy/scripts/web_docs.py:185` carry independent copies of it, pinned by `tests/test_page_marker.py`,
/// so both strippers become no-ops on new chunks rather than breakages.
pub const PAGE_BREAK: &str = "\n--- PAGE BREAK ---\n";

/// `safe_filename_component`'s bound: 100 UTF-8 bytes.
pub const MAX_NAME_BYTES: usize = 100;

/// `normalize_title`: collapse every whitespace run to one space and trim.
pub fn normalize_title(title: &str) -> String {
    title.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `safe_filename_component`: keep letters, digits, spaces, dashes and underscores,
/// replace everything else, trim the edges, and truncate at `max_bytes` UTF-8 bytes
/// without splitting a character. An empty result is `untitled`.
pub fn safe_filename_component(value: &str, max_bytes: usize) -> String {
    let normalised = normalize_title(value);
    let cleaned: String = normalised
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') { c } else { '_' })
        .collect();
    let trimmed = cleaned.trim_matches([' ', '_']);
    let mut kept = String::new();
    for c in trimmed.chars() {
        let encoded = c.len_utf8();
        if kept.len() + encoded > max_bytes {
            break;
        }
        kept.push(c);
    }
    let result = kept.trim_end_matches([' ', '_']);
    if result.is_empty() { "untitled".to_string() } else { result.to_string() }
}

/// One chunk: the file it becomes and the markdown inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    pub name: String,
    pub title: String,
    pub content: String,
    pub start_page: Option<u32>,
    pub end_page: Option<u32>,
    pub level: i32,
}

/// **The sectioned leg's name, and it is the paged leg's now** — measured, not assumed. A text, EPUB or DOCX
/// source took `for_sections` and kept `chunk_{:03}_`, so the two legs named their chunks differently and the
/// reader's rule — `<5-digit index>_<title>`, opening at `00000` — held on one leg only. Both call
/// [`paged_name`], which is why one builder is left rather than two drifting apart.
fn chunk_name(index: usize, title: &str, form: Form) -> String {
    paged_name(index, title, form)
}

/// The paged route's name (task `00288`): **five digits, then the title** — `<5-digit index>_<title>`.
///
/// The reader confirmed the shape, 2026-12-15: *"Your file naming format is correct already 5 digit index
/// plus title etc."* So there is no literal `Chunk` token, and the sequence opens at **`00000`**, which on a
/// book with a cover is the cover.
///
/// Five-digit zero padding also fixes an ordering bug rather than only renaming: `summarise.rs:170` pairs
/// `chunks/` against `map.yaml` **positionally** and `ingest.rs:325`/`:580` zip them, and `chunk_0NN_`
/// sorts wrong past 999.
pub(crate) fn paged_name(index: usize, title: &str, form: Form) -> String {
    format!(
        "{:05}_{}.{}",
        index,
        safe_filename_component(title, MAX_NAME_BYTES),
        syntax::extension_of(form)
    )
}

/// Chunks for a paged source: one chunk per structure entry, **as a titled article** (task `00288`).
///
/// The reader's three rules put the book's chapter title in the metadata and its sub-titles in the chunk,
/// and a chunk may carry several paragraphs each under a sub-title the original book printed. So the body
/// is the page's prose with the book's own headings promoted, and **`PAGE_BREAK` gone** — `chunk.rs:19` keeps
/// the constant because `ui/src/library.rs:131` and `legacy/scripts/web_docs.py:185` carry independent
/// copies pinned by `tests/test_page_marker.py`, and the new route simply stops emitting it.
///
/// **The heading is written only when there is one** (task `00311`, remark 1). A fallback group the scan
/// could not name carries `title: ""`, so it carries no `# ` line rather than `# Pages 128-128` — the
/// reader's reason being that a model reads the title before the content, so a page range there is the
/// most weighty words in the file and say nothing. `shape.rs`'s `NoHeading` is then the gate that says a
/// name is missing, which is what makes `DATA_CRUNCHER_GENERATE_TITLES` the run a book with no outline
/// wants.
///
/// **The disclosure is not written per chunk.** `00278` put `*Title added by the pipeline…*` in every
/// generated chunk; the reader's rule is that it appears **once**, in the aggregated metadata, so it lands
/// in the document block and zero times in `chunks/`. `MapEntry.title_generated` stays as the fact saying
/// **which** entries are additions.
///
/// **No chunk opens or closes mid-sentence.** `sentences::cut` runs over every chunk after it is built and
/// carries the unfinished tail into the next, which is the reader's rule: *"a chunk SHOULD NEVER actually
/// be an incpmplete idea."*
///
/// `plates` is empty on every leg that has no PDF library — the sectioned sources, the parity jobs and
/// the tests.
pub fn for_paged(
    document: &extract::Extraction,
    entries: &[StructureEntry],
    plates: &[Plate],
    topics: &[Vec<String>],
    form: Form,
) -> Vec<Chunk> {
    // **Both halves of the furniture, derived from the whole book** — `from_book` rather than `of`, because
    // the count takes a line printed identically across the book and the pattern takes one whose number
    // changes, and this book's footer does both.
    let page_texts: Vec<&str> = document.pages.iter().map(|page| page.text.as_str()).collect();
    // **The model's own column heads, per page** (task `00336`, leg D) — the second reader of the repetition
    // question, beside the page's text the first one reads.
    let heads: Vec<Vec<String>> = document
        .pages
        .iter()
        .map(|page| {
            page.regions
                .iter()
                .filter(|region| region.label.as_str() == "doc_title")
                .map(|region| region.text.clone())
                .collect()
        })
        .collect();
    let furniture = Furniture::from_book(&page_texts, &heads);
    // **Every line the book prints as a head, in one shape** (task `00339`, the reader, 2026-12-18: *"a footer
    // number [1] pointing to a word called 'Frame of refernce'"*). The layout model reads a page's running head
    // as `vision_footnote` on the pages that carry it, so the head arrives as a note under the chapter's own
    // section. The head a note carries prints on the **facing** page and not on the page the note sits on, which
    // is why the set is the book's and not the page's: measured over the carried entry, **21** of **63** marks
    // carry a heading the book prints, and the page-local reading took **63 → 62**.
    let printed_heads: Vec<String> = document
        .pages
        .iter()
        .flat_map(|page| page.regions.iter())
        .filter(|region| regions::HEAD_LABELS.contains(&region.label.as_str()))
        .flat_map(|region| region.text.lines())
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(regions::tighten)
        .collect();

    // **The page's own design, taken once over the whole book** (task `00339`, the reader, 2026-12-18:
    // *"there interwined circles image that is actually part of the book design that is being included
    // everywhere… so as not to include them in asciidoc"*). A picture is only furniture when the book prints it
    // more than once, so the count cannot be taken per page — measured over the carried entry, **55** of the
    // **147** pictures are the ornament, on **54** pages, and **92** are figures.
    let designs = design::Designs::over(plates);

    // **The book's own vocabulary, from the same pages** (task `00315`, residue 1) — the reference that
    // decides a split *inside* a page, where the page's geometry cannot. Built once over the whole book and
    // handed to every page's assembly, so a word the book prints elsewhere is the same word everywhere.
    let words = seam::Words::from(&page_texts);

    let built: Vec<Chunk> = entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let title = normalize_title(&entry.title);
            let pages: Vec<&extract::PageText> = document
                .pages
                .iter()
                .filter(|page| page.n >= entry.start_page && page.n <= entry.end_page)
                .collect();

            // **The heading only when a title exists** (task `00311`, remark 1), and the provenance is not
            // here at all: `map.yaml` carries `start_page`, `end_page`, `page_range`,
            // `start_printed_page` and `end_printed_page` once per entry (`map.rs`), and a chunk repeating
            // them is the noise the reader named.
            let mut content = String::new();
            if !title.is_empty() {
                content.push_str(&format!("{}\n\n", syntax::heading(form, 1, &title)));
            }
            if let Some(part) = part_of(entry) {
                content.push_str(&format!("{}\n\n", syntax::emphasis(form, &part)));
            }
            // The multiple-headings remark is **not** written here. `map/mod.rs:210` already states it as a
            // `map.yaml` warning for every such entry, and the reader's rule is that these remarks appear
            // once in the aggregated metadata rather than in every chunk: *"text grouped at page resolution"*
            // is also no longer true, because the route promotes the page's own headings instead of grouping
            // the text at page resolution. `editorial/src/body.rs:10` still strips the line, which makes it
            // a no-op on new chunks the way `PAGE_BREAK` is.

            // The figure citation follows the page it is on, so a page's caption sits under its own text
            // rather than above the next page's.
            //
            // **The page seam rejoins the word the break split** (task `00315`, residue 1). The previous
            // page's last block is joined to the next page's first block where the next page's own indents
            // say its first line **continues** rather than opening a paragraph — `…beautifully illus` +
            // `trate the ways…`. Page by page rather than page by page's blocks, because the signal is a
            // page's: a running head or a section name is taken out first and the body's first line is
            // what answers.
            // **The citation does not take part in the join.** It is pushed after the page's own prose, so
            // the block after a page's last sentence is the figure line and not the sentence — measured on
            // *Science of Everyday Things* pages 9–10, where the first version of this join found nothing to
            // rejoin because `blocks.last()` was `![figure](figures/p00009-00.png)`. The join therefore aims
            // at the last **prose** block, and the citation stays attached to the page it is on, after the
            // rejoined sentence rather than inside it.
            let mut blocks: Vec<String> = Vec::new();
            let mut last_prose: Option<usize> = None;

            for (index, page) in pages.iter().enumerate() {
                // **The caption leaves the page's prose and is written under the picture** (task `00336`, the
                // reader, 2026-12-18). The page prints the caption as a line of its own text, so keeping it in
                // the prose put the same words above the picture as well as below it.
                let caption = figures::caption_of(plates, &designs, page.n, &page.text);
                let page_blocks = blocks_of(&figures::text_without_caption(page, caption.as_deref()), &furniture, &words, form);
                let citation = figures::block(plates, &designs, page.n, &page.text, form);

                // **The seam rejoins the sentence and not only the word** (task `00321`). `split_word` takes
                // the break out of a pair whose two halves are one word; a page that runs out at the end of a
                // **whole** word leaves the sentence unfinished and the paragraph split in two, which is the
                // defect measured at **151** paragraphs ending mid-sentence *inside* a chunk — the cut is the
                // page's, not the chunk's, so `sentences::cut` at the end never sees it. `seam::continues` is
                // the same test `prepend` already runs at a chunk boundary, and the page's own indent is the
                // gate: `continuation` false means the next page opens an indented paragraph, so the two are
                // not one sentence and staying apart is right.
                let mut joined_first = false;

                if index > 0 {
                    let continuation = seam::is_continuation(&page.text, &page.indents, &furniture);
                    if let (Some(at), Some(first)) = (last_prose, page_blocks.first()) {
                        if let Some(joined) = seam::split_word(blocks[at].as_str(), first.as_str(), continuation)
                        {
                            blocks[at] = joined;
                            joined_first = true;
                        } else if seam::continues(&blocks[at], first.as_str()) {
                            // **The indent is not this leg's gate, and the measurement is why** (task `00339`,
                            // round 6). An indent says a **new paragraph starts**; it cannot say the previous
                            // **sentence ended**.
                            //
                            // **The rule is correct and it moved nothing.** Measured before and after on the whole
                            // book: `paragraph-ends-on-a-word` **106 → 106** over 120+ characters, and the two runs
                            // came back **byte-identical** — `diff -rq` over 1 284 derived files and 34 canonical
                            // ones reported **0** differing files. So the page seam was never the gate for this
                            // class, and the rule stays because it is right, not because it earned a number.
                            //
                            // **What the residue actually is**, read off the file rather than the count: the
                            // paragraph ends `…the correct orientation of left and right is still` and the block
                            // after it is the page's **caption in capitals**, so the sentence runs on past the
                            // caption onto the next page. That is `captions.rs`'s own documented case — the
                            // caption printed *between* the two halves of one sentence — and it is the caption's
                            // position, not the page break, that leaves the sentence open.
                            //
                            // What keeps two finished thoughts apart is `seam::ends_on_a_mark`, and the full stop
                            // is its own test: `Mass is conserved.` + `and charge is conserved.` stays apart.
                            //
                            // The split-word leg above keeps its gate, because there the question is whether two
                            // halves are one word and the page's indent is the only fact that can say so.
                            // The sentence runs on: the two words stay separate and the break goes.
                            blocks[at] = format!("{} {}", blocks[at].trim_end(), first.trim_start());
                            joined_first = true;
                        }
                    }
                }

                // **The seam aims at the page's last prose block, and not its first** (task `00321`).
                // `last_prose` was the index the page's blocks *start* at, so the join ran against the wrong
                // end of the page and fired nowhere — measured: the archive came back byte-identical.
                let prose_at = blocks.len();
                // **The first block is not pushed twice** once the join has taken it into the block above.
                let pushed = page_blocks.len().saturating_sub(usize::from(joined_first));
                blocks.extend(page_blocks.iter().skip(usize::from(joined_first)).cloned());
                if pushed > 0 {
                    last_prose = Some(prose_at + pushed - 1);
                }
                if !citation.trim().is_empty() {
                    blocks.push(citation.trim().to_string());
                }
            }

            // **The block is not broken again** (task `00339`, round 8). This leg ran `sentences::break_long` over
            // every block after the seam join, on the ground that the join concatenates two paragraphs into one
            // where the sentence runs on and a chain of continuations grows a block past the bar. The reader took
            // the rule out, 2026-12-18: *"why do we break paragraphs that the original author did not intend to
            // break? I think this rule should be eliminated."* The join **reconstitutes** the author's sentence —
            // it does not make a new one — so cutting it afterwards cuts the author's paragraph, and the join's own
            // length is a measurement of how far the sentence runs, not a defect to be trimmed. `sentences::cut`
            // still runs over the finished chunk, because a chunk is the pipeline's unit and the ceiling is real.

            // The topics the model named, over the whole stretch rather than per page: a topic belongs to
            // the prose it locates in, and that prose can run across a page seam.
            mark_topics(&mut blocks, topics.get(index).map(Vec::as_slice).unwrap_or_default(), form);

            // `00328`, and the note is one thing (task `00336`, leg E) — the book's notes reach the chunk at
            // its foot, each on the page it came from, written natively: `footnote:[…]` in the canonical
            // edition and the plain line the derived copy carries, which is `00305`'s whole reason for the
            // migration. `regions::footnotes` joins a note's own lines, because the page prints one note over
            // several and the one-line reading split it — **85 of the 150** footnotes over the **363** were
            // fragments. The *inline* marker is still not written: the layout model gives a note's box and text
            // but no link to the sentence that cites it, so placing a marker would be a guess.
            // **A note the chapter already carries is not carried twice** (task `00339`, round 13). Measured over
            // the carried entry: **79** footnote marks, **8** of them consecutive duplicates and **12** repeating
            // anywhere in the same chapter — every one of them the chapter's own name, which is the layout model
            // reading the page's running head as a note on more than one page of a chapter.
            //
            // **`prose::dedupe` cannot reach it**, and the reason is the grain: `dedupe` works inside one page, and
            // a chapter spans pages, so the repetition is invisible to it. The first copy is kept, on the reason
            // `dedupe` gives — the book prints the note once and the second is the same note read again — and the
            // page each kept copy names is the page it first printed on, which is what the reader cites.
            //
            // **De-duplicated on the note's own text and not on the rendered mark**, because the two editions
            // render it differently: `footnote:[…]` carries no page and the derived line does, so a test on the
            // rendered string would compare two different things per edition.
            let mut seen: Vec<String> = Vec::new();
            for page in pages {
                for note in regions::footnotes(page, &printed_heads) {
                    if seen.contains(&note) {
                        continue;
                    }

                    seen.push(note.clone());
                    blocks.push(syntax::footnote(form, page.n, note.as_str()));
                }
            }

            content.push_str(&blocks.join("\n\n"));
            if !blocks.is_empty() {
                content.push('\n');
            }

            // **The `# ` line is settled before the chunk is built** (task `00326`, round 4), and the reason it
            // is here rather than after `close_every_chunk` is the index: the file name is derived from the
            // title, so the three move together and only this closure has the number.
            let settled = super::title_shape::settle_chunk(
                Chunk { name: String::new(), title, content, start_page: Some(entry.start_page), end_page: Some(entry.end_page), level: entry.level },
                index,
                form,
            );

            Chunk {
                name: paged_name(index, &settled.title, form),
                title: settled.title,
                content: settled.content,
                start_page: Some(entry.start_page),
                end_page: Some(entry.end_page),
                level: entry.level,
            }
        })
        .collect();

    // **The front matter is the leading entries and is kept whole** (task `00312`, the reader's point 5) —
    // `structure_for` marks the merged entry, and every other entry follows it.
    let front_matter = entries.iter().take_while(|entry| entry.front_matter).count();

    let closed = close_every_chunk(built, front_matter, &words);

    // **The contents entries link to the chapters the book carries** (task `00339`, the reader, 2026-12-18:
    // *"if the native TOC is used properly I would have expected to see hyperlinks to the topics they point at?
    // Or I am mistaken?"*). They are not mistaken: measured over the carried entry, **41** contents lines end in
    // a printed number and the canonical copy carried **0** cross-references.
    //
    // **Here and not at the writer, and the reason is what the writer has.** `syntax::contents_entry` takes a
    // title and a page and no knowledge of the other chapters, and the file name it would link to is assigned
    // only once every chunk exists. The chapter list is therefore read off the finished chunks, which is the one
    // place both editions are known.
    //
    // **The canonical edition only, and the reader's rule is why.** *"the markdown is SPECIALIZED FOR the LLM and
    // the adoc is specialized for the user"* — so the reader's copy carries the links and the derived copy keeps
    // `- <title> — <page>`, where the number is what the model needs. The printed page stays in `map.yaml`, which
    // already carries every entry's page range and its printed folio, on the reader's standing rule that the yaml
    // holds the actual pages.
    if form == Form::AsciiDoc {
        let chapters: Vec<(String, String)> =
            closed.iter().map(|chunk| (chunk.name.clone(), chunk.title.clone())).collect();

        return closed
            .into_iter()
            .map(|chunk| Chunk { content: contents::linked(&chunk.content, &chapters), ..chunk })
            .collect();
    }

    closed
}

/// The book's own outline path a chunk sits under, which is the part line: `*General Concepts ·
/// Conservation Laws*`. Absent when the book prints no outline entries, which is the honest reading.
///
/// **The book's own headings, and no generated title appended.** The sample carries `*General Concepts ·
/// Conservation Laws*` — the entry's outline headings joined — and the earlier `*General Concepts ·
/// Conservation Laws of Mass*` mixed the book's heading with the pipeline's own title. The reader's rule 1
/// puts the book's sub-titles in the chunk and the pipeline's title in the metadata, so this line stays
/// the book's alone.
fn part_of(entry: &StructureEntry) -> Option<String> {
    let headings: Vec<String> = entry
        .outline_headings
        .iter()
        .map(|heading| normalize_title(heading))
        .filter(|heading| !heading.is_empty())
        .collect();

    // **The outline's own headings, written only where they say something the title does not** (task `00339`,
    // the reader, 2026-12-18: *"In chapter 7 friction title mentioned 3 times!"* / *"In chapter 9 the same 3
    // repeated words."*). The line is the outline's headings joined, and on an entry the outline carries one
    // heading — the chapter's own name — that line **is** the title written a second time. Measured over the
    // carried copy: **6 of 31** chapters print their own name again in the first **12** lines and **4** of the 6
    // are this line (`00003`, `00004`, `00013`, `00023`), each at line **3** under the chapter's own head at
    // line **1**. The front matter is not one of them: its outline carries four headings and the line names
    // the pages inside it, which the title does not.
    let title = normalize_title(&entry.title);

    if headings.len() == 1 && headings.first().is_some_and(|heading| *heading == title) {
        return None;
    }

    (!headings.is_empty()).then(|| headings.join(" · "))
}

/// One page's blocks: the book's own headings promoted to `##`, and the prose between them broken at the
/// page's indents.
///
/// **Split first, join second** — `headings::classify` runs on the lines, before anything is joined, which
/// is the order `assemble.py` had backwards and why a title wrapping across three lines was reflowed into
/// body text.
///
/// **Public for one reader** — `examples/furniture.rs`, which prints a page's blocks with the layout model's
/// regions present and with them taken off. The two side by side is the measurement the furniture drop is
/// built on, and the head a chunk opens with is decided here rather than in `regions`.
pub fn blocks_of(page: &extract::PageText, furniture: &Furniture, words: &seam::Words, form: Form) -> Vec<String> {
    let lines: Vec<&str> = page.text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();

    // **The page's own sub-titles, by position** (task `00322`). `head_run_in` needs a `.`/`:` the sub-title
    // carries none of, so the two on pages 36–37 fell to prose; the model reads them as `paragraph_title`
    // regions at **0.967** and **0.904**. Empty where the leg did not run, and then `classify` runs the
    // run-in route it runs today.
    //
    // **Read before the count route, and the measurement is why** (`prose::Furniture::without_titles`). A
    // sub-title that repeats across the book is furniture by count and a heading by position, and the count
    // route took `CONCEPT` and `HOW IT WORKS` off page 9 — which left the line under the running head at
    // index 1, where `classify` reads it as the title's completion and fuses the page's first sentence into
    // the heading.
    let titles = regions::titles(page, furniture);
    // **The chapter's own name, and it sits one level above the page's sub-titles** (task `00336`, leg D). The
    // writer held one depth for every heading, so the tree carried none: measured over the **363** chunks,
    // `#` **363**, `##` **1 298**, **`###` 0**. The reader's rule is *"the level comes from where the title sits
    // in the book"*, and a chapter name on a page the book does not repeat it on is the highest thing that
    // page prints.
    let chapters = regions::chapter_titles(page, furniture);
    // **The sub-titles a paragraph can carry** (task `00322`, round 11) — the wider reading, `doc_title`
    // included, because page 22 prints `REAL-LIFE` / `APPLICATIONS` under that label at **0.870**. Read here
    // and used only where a sub-title is **located inside a paragraph**, further down.
    let subtitles = regions::subtitles(page);
    let kept = prose::kept_lines(&lines, &furniture.without_titles(&titles));

    // **The page's own furniture, by position, after the count route** (task `00322`). `kept_lines` drops
    // furniture by *how many pages repeat a line*, which reads a footer printed on 164 of 365 pages and
    // misses a running head printed on fewer, a folio — a different number on every page — and a section
    // name printed once. The layout model reads the same fact from where the line sits: `header` **218**,
    // `footer` **708**, `number` **362** over the book, and the drop is over the page's own text, so no
    // word is re-flowed. Empty where the leg did not run, and then `kept_lines` does exactly what it does
    // today.
    //
    // **After, and not before, and the measurement is why.** `drop_margin_head` asks whether the page's
    // *leading run* is display type, and a running head sits above that run — so taking the furniture out
    // first hands the head rule a different leading run and the whole page goes with it. Measured on page
    // 8, the part opener: the model labels the running head `header` and the section list `text`, and
    // dropping the head first left `GENERAL CONCEPTS` / `FRAME OF REFERENCE` / `KINEMATICS AND DYNAMICS` /
    // `DENSITY AND VOLUME` / `CONSERVATION LAWS` as the leading display run, so `kept_lines` returned
    // **0** lines of 7 and the chunk came back as the figure alone. After the head rule the same page keeps
    // the five and loses the two.
    let kept: Vec<&str> = regions::without(page, &kept.iter().map(String::as_str).collect::<Vec<_>>());

    // **A column carries its own title, and the title is the lines printed above the body** (task
    // `00321`). `classify` reads lines and cannot see the page's left edges, so the column route passes
    // `head` and the two lines that print at the running head's edge — `Frame of` / `Reference`,
    // `Conservation` / `Laws` — are the title's first half and its completion, one heading rather than a
    // heading promoted over prose that is not a title.
    let head = page.columns.len() >= 2;
    let references = kept;

    // **The page's own text is the reading, and the column count is the flag** (task `00321`, `00319`).
    // `extract::engine::columns` groups the page's *span* lines — `read::span_lines` reconstructs a line
    // from character baselines and splits it on every size or bold change, so a page carries **109** of
    // them against the **68** lines `FPDFText_GetBoundedText` prints — and reading those instead of the
    // page's text put the word back together badly: `…real val` and `ues. Though the value…` are one printed
    // line on the page and two span lines underneath it, so `split_word` refuses the pair by length and the
    // join takes a space. Measured over the same **357** chunks, `a paragraph ends on a word,
    // mid-sentence` went **72 → 165**. So the columns are the fact that tells `classify` the page carries a
    // title split across its lines, and `page.text` stays the page's own reading of itself.
    let blocks: Vec<String> = headings::classify(&references, head, &titles)
        .into_iter()
        .flat_map(|block| match block {
            headings::Block::Heading(title) => {
                let normalized = normalize_title(&title);
                let depth = if chapters.iter().any(|chapter| chapter == &normalized) { 1 } else { 2 };
                vec![syntax::heading(form, depth, &normalized)]
            }
            headings::Block::Prose(lines) => {
                // **A contents page's entries are one per line** (task `00331`, rule 11). The page prints one
                // entry per line and the assembly joined the section's lines into one paragraph — **637**
                // characters carrying **11** leaders on `00003`, and **332**, **396**, **398**, **286** and
                // **134** more on the same page. `crates/chunk/examples/furniture.rs -- --pages 4-7` shows the
                // entries were already separate: page 4 carries **56** lines, one entry each. Each is written as
                // one item so aggregating the chunk reproduces the page's column.
                //
                // **Only a line carrying a leader is an entry**, and the bar is measured against the whole entry
                // rather than the page it was written for: over the **363** carried chunks **0** lines outside
                // the contents chunk carry a leader, and **0** lines on it are glued at a two-leader bar — while
                // the page's own entry lines carry **one** each. A page carrying no leader comes back as one
                // [`contents::Run::Body`] and runs the assembly below exactly as it did.
                let runs = contents::expand(&lines);

                if runs.len() == 1 && matches!(runs[0], contents::Run::Body(_)) {
                    prose_blocks(page, &lines, words, form)
                } else {
                    runs
                        .into_iter()
                        .flat_map(|run| match run {
                            // **The leader is dropped and the entry is written natively** (task `00336`, the
                            // reader, 2026-12-18). A run of dots is a column the renderer draws and the page
                            // prints by hand, so the title and the page are taken apart and the dots left out.
                            // **One block per column, and the measurement is `display`'s own** — `chunk.rs`
                            // joins a page's blocks with a blank line between them, so writing one item per
                            // block put a blank line *inside* the list and the page came back as one item per
                            // paragraph. The whole column is written as the one block at its first line.
                            contents::Run::Entries(entries) => {
                                // **A line carrying more than one entry writes more than one** (task `00339`).
                                // Page 3 prints `Introduction……v Advisory Board ……vii` as **one** line, and the
                                // anchored pattern read it as a single title running from `Introduction` to `vii`
                                // with every dot inside it — which is the reader's *"still some dots in some of
                                // the first indexes"*. [`contents::split_entries`] takes each entry apart, and a
                                // line it cannot split — a prose ellipsis, since `OR` and `as` are not roman
                                // pages — keeps the line as the page printed it.
                                let items: Vec<String> = entries
                                    .into_iter()
                                    .flat_map(|entry| {
                                        let split = contents::split_entries(entry.as_str());

                                        if split.is_empty() {
                                            return vec![syntax::item(form, entry.trim())];
                                        }

                                        split
                                            .into_iter()
                                            .map(|(title, page)| syntax::contents_entry(form, title, page))
                                            .collect::<Vec<String>>()
                                    })
                                    .collect();

                                vec![items.join("\n")]
                            }
                            contents::Run::Body(body) => prose_blocks(page, &body, words, form),
                        })
                        .collect::<Vec<String>>()
                }
            }
        })
        .collect();

    // **A wrapped sub-title the text layer fused into the prose is a heading** (task `00322`, round 11). The
    // book's sub-titles **wrap** — page 19 prints `The Birth of Physics in` on one line and `Greece` on the
    // next — so no line carries one whole and `classify`'s line test never sees it, while `join_lines` puts
    // the pair back together inside the paragraph it was printed on. The sub-title is then **located at one
    // end of the paragraph** (`headings::promote_edges`), which is what keeps `CONCEPT` — also a
    // `paragraph_title` on page 9 — from splitting `…the concept of concepts…` in page 19's own prose.
    //
    // **The wider reading, and page 22's measurement.** `REAL-LIFE` / `APPLICATIONS` arrives as **`doc_title`**
    // at **0.870**, not `paragraph_title`, so the narrow set carried no title for that page and the sub-title
    // stayed buried. `regions::subtitles` takes both labels and is used here and nowhere else, so the
    // furniture reading is not handed a running head.
    //
    // **A heading the page already carries is not promoted twice, and the measurement is page 27.** The page
    // prints `Density and Volume DENSITY AND VOLUME` — the running head fused to the capitals title block —
    // and the display route took it as `## DENSITY AND VOLUME`; promoting the same reading out of the paragraph
    // below printed the heading **twice**. The page's own headings are read first and the sub-title set is
    // filtered against them, which is why this pass runs over the whole page rather than inside it.
    let carried: Vec<String> = blocks
        .iter()
        .filter(|block| syntax::carries_a_mark(block, form))
        .map(|block| normalize_title(syntax::strip_marks(block, form)))
        .collect();

    let readings: Vec<String> = subtitles
        .iter()
        .filter(|title| !carried.iter().any(|heading| *heading == normalize_title(title)))
        .cloned()
        .collect();

    let promoted: Vec<String> = blocks
        .into_iter()
        .flat_map(|block| headings::promote_edges(&block, &readings, form))
        .collect();

    // **A run of headings with no body between them is the page's own hierarchy** (task `00331`, rule 8). p8 and
    // p323 print a display title over the essays under it and nothing else, and the reader's decision is that a
    // composite page **keeps its own hierarchy** — so the display title stays a heading and the essays become
    // items under it. Run last, because the promotion above can split a heading and move a line, and the run has
    // to be read off what the page finally prints.
    display::list_runs(&promoted, form)
}

/// A page's prose lines as blocks: the body joined on the page's own indents, with the first paragraph read as
/// the page above it runs on, or as the page's own display title (task `00321`).
///
/// **One concern, and it is the assembly `blocks_of` used to carry inline** (task `00331`, rule 11) — a contents
/// page's lines are split on their leaders before this runs, so the two routes need the same body from two
/// places. Everything below is what the arm did before, unchanged.
fn prose_blocks(page: &extract::PageText, lines: &[String], words: &seam::Words, form: Form) -> Vec<String> {
    let references: Vec<&str> = lines.iter().map(String::as_str).collect();
    // **The page's own typography, written beside the reading** (task `00336`, leg E). The runs are the page's
    // characters as the engine read them — a weight, a slant and a raised position — and they arrive **beside**
    // `page.text` and not instead of it, which is the constraint `chunk.rs:339-350` records: reading the span
    // lines for the assembly took `paragraph-ends-on-a-word` **72 → 165**. So the pairing is on what a line
    // *opens with* (`spans::aligned`) and a line carrying no style comes back exactly as the page prints it.
    //
    // **Measured over the whole book** (`examples/style.rs`): **365 of 365** pages carry runs, **24 342** span
    // lines against **23 988** text lines, **23 961** of the span lines pair to a line of the page, and the marks
    // are the **298** raised runs, the **1 806** italic and the **62** bold — against the **211** powers of ten,
    // **48** unit exponents and **14** subscripts the artefacts carry flattened today.
    let marked: Vec<String> = if spans::carries_style(&page.spans) {
        let placed = spans::aligned(&references, &page.spans);
        references
            .iter()
            .zip(&placed)
            .map(|(line, runs)| spans::marked_line(line, runs, form))
            .collect()
    } else {
        references.iter().map(|line| (*line).to_string()).collect()
    };
    let references: Vec<&str> = marked.iter().map(String::as_str).collect();
    let fragments: &[String] = if page.columns.is_empty() { &page.indents } else { &[] };
    let mut paragraphs = prose::paragraphs(&references, fragments, words);

    // **The first paragraph of a two-column page is the body's continuation, not a heading**
    // (task `00321`). Page 39 opens `the rocket, but the rocket moves…` because page 38's body
    // column ran on under a glossary the text layer printed first, so the page's own first line
    // is mid-sentence and `headings::classify` promoted it to a `##` over prose that is not a
    // title. The measure is the paragraph's own shape: it opens lowercase and carries no
    // heading mark, and a display line never does.
    if page.columns.len() >= 2 {
        if let Some(first) = paragraphs.first_mut() {
            if is_body_continuation(first) {
                // **The continuation is carried, not marked** (task `00321`). A `##` over a
                // paragraph that opens `trate the ways…` is a heading the page never printed:
                // the paragraph is the body's own continuation and it stays prose, joined to the
                // page above it by the seam rather than promoted over it.
                *first = normalize_title(first);
            }
        }
    }

    // **The title the page prints above its body is a heading, and the body is not** (task
    // `00321`). Page 9's first kept line is `Frame of Reference FRAME OF REFERENCE` — the
    // running head's own title, printed twice, above `Among the many specific concepts…` — and
    // the whole page fell to prose because the run-in pattern needs a `.`/`:` terminator the
    // title carries none of. The display-only test is the fact: a line every word in capitals
    // and no terminal mark is display type, and the two lines above the body are the page's
    // title.
    // **The gate is the page's own line, and not the column count** (task `00322`). Measured:
    // `extract::engine::columns` returns **0** columns on pages 9 and 41 of *Science of Everyday
    // Things* — `crates/chunk/examples/furniture.rs` prints the count beside every page — while
    // the layout model reads two columns directly on both (left x **63–264 pt**, right
    // **275.5–477.5**). So the column count gates the promotion off on exactly the pages it was
    // written for, and the seven entry names — `MOMENTUM`, `HEAT`, `OSCILLATION`, `FREQUENCY`,
    // `ACOUSTICS`, `MAGNETISM`, `LUMINESCENCE` — came back as bare prose lines beside the
    // sub-titles the same round restored. `00319` measures the column rule against the model.
    if let Some(first) = paragraphs.first_mut() {
        if is_display_head(first) {
            *first = syntax::heading(form, 2, &normalize_title(first));
        }
    }

    paragraphs
}

/// Whether a paragraph is a **display head** — every word in capitals, no terminal mark — and so the page's
/// own title rather than its body (task `00321`).
///
/// Page 9's first kept line is `Frame of Reference FRAME OF REFERENCE`: the running head's own title,
/// printed twice, above `Among the many specific concepts…`. The run-in pattern needs a `.`/`:` terminator
/// the title carries none of, so `head_run_in` returned `None` and the whole page fell to prose. The
/// display test is the fact `classify` cannot see: a line every word in capitals with no terminal mark is
/// display type, and the lines above the body are the page's title.
fn is_display_head(paragraph: &str) -> bool {
    let words: Vec<&str> = paragraph.split_whitespace().collect();

    // **One word is a head**, and the measurement is why the bound of two was wrong: an entry's own name
    // prints as a single word in capitals — `MOMENTUM` on page 41, inside the model's `header` region at
    // x **287**, y **82** — and the two-word bound took it as body. The body's shortest line on this book is
    // **eight** words (pages 31 and 32), so nothing between the two is at risk.
    !words.is_empty()
        && !paragraph.contains(['.', '!', '?'])
        && words.iter().all(|word| word.chars().all(char::is_alphabetic) && word.chars().all(|c| !c.is_alphabetic() || c.is_uppercase()))
}

/// Whether a paragraph is the **continuation of the page above it** rather than the start of one
/// (task `00321`). The page's own text is read column by column, and a two-column page prints its body
/// interleaved with the column beside it, so the first kept line of the page is mid-sentence when the page
/// before it ran on under that column — `…irrelevant to a discussion of that system, is known as the
/// environment.` on page 38, and `the rocket, but the rocket moves much more efficiently…` on page 39.
///
/// **The measure is the paragraph's own shape**: it opens lowercase, carries no heading mark, and is not a
/// display line. A display line is all capitals and a heading marker is `#`, so neither reaches here.
fn is_body_continuation(paragraph: &str) -> bool {
    let first = paragraph.chars().next();

    first.is_some_and(char::is_lowercase)
}

/// Mark the topics the model named as headings, **located** in the stretch's prose (task `00288`).
///
/// The reader's decision, 2026-12-15: **the scan finds the titles first and the model names the rest.**
/// [`headings::classify`] has already promoted every run-in the book printed — all **4** of the sample's 4
/// on pages 36–37, deterministically — so what reaches here are the topics the book does not set apart.
///
/// **A title that does not locate is dropped, not placed.** [`headings::promote`] finds it in the page's
/// own text with the whitespace taken out, which is the only comparison that survives a spaced capital, and
/// a heading at a guessed offset would sit in the wrong sentence.
fn mark_topics(blocks: &mut [String], topics: &[String], form: Form) {
    for topic in topics {
        let position = blocks
            .iter()
            .position(|block| !syntax::carries_a_mark(block, form) && headings::promote(block, topic, form).is_some());

        if let Some(at) = position {
            // `promote` returns `head\n\n## title\n\ntail`, which is already the block shape the caller
            // joins with `\n\n`, so it replaces the one block it was found in.
            if let Some(marked) = headings::promote(&blocks[at], topic, form) {
                blocks[at] = marked;
            }
        }
    }
}

/// Every chunk closed on a complete sentence, the unfinished tail carried into the next (task `00288`).
///
/// The reader's rule: *"If it is going to be cut then it should be put in a new chunk complete on its own,
/// or complete the chunk and close it here, but never cut off."* The carried text goes to the head of the
/// **body**, after the header lines, so the next chunk's own title and source line stay at its front.
///
/// **The last chunk's tail is kept, and the measurement is why.** Carrying it into a next chunk that does
/// not exist dropped it: *A Selection of Poetry by Rumi* pages 1–4 closed on `…of dust into pure gold!
/// Look!` and the page's own last lines — `This is Love - Poems of Rumi, Annemarie Schimme` — were lost.
/// The reader asked exactly this: *"I wonder if the poem closure, closed because it ended or because it had
/// to break page."* So the tail is the reader's own second option — **complete the chunk and close it
/// here** — appended to the last body rather than cut off.
///
/// **The front matter is kept whole** (task `00312`, the reader's point 5). The first `front_matter` chunks
/// are the merged front matter — one entry, however large it runs — and the sentence cut is not applied to
/// them: measured on *Science of Everyday Things*, the cut landed after `St.` in `Professor of Biology,
/// St. John's University` and carried the rest of the advisory board out of the front matter and into the
/// part opener's chunk, so the front matter was no longer *all in one chunk*.
fn close_every_chunk(chunks: Vec<Chunk>, front_matter: usize, words: &seam::Words) -> Vec<Chunk> {
    let total = chunks.len();
    let mut closed: Vec<Chunk> = Vec::with_capacity(total);
    let mut carried: Option<String> = None;
    let mut whole = front_matter;

    for chunk in chunks {
        let content = match carried.take() {
            Some(head) => prepend(&head, &chunk.content, words),
            None => chunk.content,
        };

        // **The front matter closes uncut and carries nothing out.** The next chunk is the book's own
        // opening, not the front matter's remainder.
        if whole > 0 {
            whole -= 1;
            closed.push(Chunk { content, ..chunk });
            continue;
        }

        let cut = sentences::cut(&content);

        // **The last chunk keeps what no next chunk will take.** `carried` is only ever read by the
        // following iteration, so on the final one it would be dropped, and a dropped tail is the
        // truncated idea the rule was written against.
        if closed.len() + 1 == total {
            let kept = if cut.carried.is_empty() {
                cut.kept
            } else {
                format!("{}\n\n{}", cut.kept.trim_end(), cut.carried)
            };

            closed.push(Chunk { content: kept, ..chunk });
            continue;
        }

        carried = (!cut.carried.is_empty()).then_some(cut.carried);

        closed.push(Chunk { content: cut.kept, ..chunk });
    }

    // **A parenthesised year range keeps its separator** (task `00331`, rule 3), and the pass runs over the whole
    // chunk rather than one block because the run is a fact of the text and not of the assembly: the page prints
    // `(1824-1907)` and the text layer hands back `(18241907)`. Measured over the carried **363**: **36** such
    // runs and **all 36** split into two years. The sectioned leg (EPUB, DOCX) does not come through here and
    // does not need to — its text layer keeps the hyphen.
    //
    // **A tracked letter run is one word** (task `00331`, rule 1), for the same reason and in the same place: the
    // page prints `STANDARDIZAT ION` and the text layer hands back two words, and the repair is read off the
    // page's own complete copy of it. Both passes take the finished chunk, so neither can be undone by an
    // assembly rule landing after it.
    closed
        .into_iter()
        .map(|chunk| {
            let content = ranges::restore(&chunk.content);

            Chunk { content: tracking::restore(&content), ..chunk }
        })
        .collect()
}

/// The carry's last **prose** part — a citation, a heading and a source line are not prose.
///
/// **Measured on *Science of Everyday Things*** (task `00315`, residue 1): `00003`'s carry is page 9's tail
/// `…beautifully illus` followed by page 9's own figure citation, so `split_word` read a block ending `)` and
/// refused the join every time — the same defect the page leg had, and the same fix. The citation stays where
/// the carry put it, after the sentence the two halves make.
fn last_prose_part(parts: &[String]) -> Option<usize> {
    parts.iter().rposition(|part| {
        !syntax::is_heading(part) && !syntax::is_figure(part) && !syntax::is_emphasis(part)
    })
}

/// Put carried text at the head of a chunk's body, after its header lines.
///
/// The header is the run of lines beginning `#` or `*` — the heading and the part line — so a carried
/// tail lands under the chunk's own name and not above it.
fn prepend(head: &str, content: &str, words: &seam::Words) -> String {
    let header_end = content
        .lines()
        .take_while(|line| syntax::is_heading(line) || syntax::is_emphasis(line) || line.trim().is_empty())
        .map(|line| line.len() + 1)
        .sum::<usize>()
        .min(content.len());

    let header = &content[..header_end];
    let body = content[header_end..].trim_start();
    let carried = head.trim_end();

    let opening: Vec<&str> = body.split("\n\n").collect();
    let mut head_parts: Vec<String> = carried.split("\n\n").map(str::to_string).collect();
    let mut rest: Vec<&str> = opening.clone();

    // **The carry is a continuation by construction** (task `00315`, residue 1), so the join takes
    // `continuation = true`: the text was carried because the sentence was unfinished, and the next chunk's
    // body is what finishes it. Measured on *Science of Everyday Things*, the carried tail ends `…as noted
    // earlier—is the most fun` and the next chunk — page 11, whose first body line is `damental, and frame of
    // reference is among its` — opens with the word's second half. The page's indent signal is not available
    // here, because the carry is computed after the pages are gone, and the carry itself is the proof that
    // the two halves are one sentence.
    if let Some(at) = last_prose_part(&head_parts) {
        if prose::is_marker(&head_parts[at], opening.first().copied()) {
            head_parts.remove(at);
        }
    }

    if let Some(at) = last_prose_part(&head_parts) {
        let next = opening.first().copied().unwrap_or("");

        // **The book decides whether the two halves are one word** (task `00315`, the reader's
        // mid-sentence chunks). `ends_mid_word` is true of every line of prose, so `split_word` alone read
        // `…There are other means for measuring` + `the volume of other straight-sided objects` as one word
        // and produced `measuringthe` — measured on the new set, and the reason `00022` opened mid-word.
        // `prose::joins` is the same guard `join_lines` uses inside a page: a reference carries its own mark,
        // and an ordinary split is the book's own fact. `continues` below is not gated by it, because it takes
        // no space out and so cannot fuse anything.
        let one_word = if prose::joins(words, &head_parts[at], next) {
            seam::split_word(&head_parts[at], next, true)
        } else {
            None
        };

        if let Some(joined) = one_word {
            head_parts[at] = joined;
            rest = opening.iter().skip(1).copied().collect();
        } else if seam::continues(&head_parts[at], next) {
            // **A word boundary at the cut is a sentence continuing, not a word split** (task `00315`,
            // residue 1): the eleven that survived *Science of Everyday Things* all end the carry on a whole
            // short word and the next chunk opens lowercase, so the sentence runs on and the paragraph break
            // is the defect. `split_word` refuses them by length, and this takes the break away without
            // taking a space out — the two words are separate.
            head_parts[at] = format!("{} {}", head_parts[at].trim_end(), next.trim_start());
            rest = opening.iter().skip(1).copied().collect();
        }
    }

    // **The marker goes and the line that carries it stays** (task `00315`, residue 2), and it is a
    // deduplication rather than a deletion: the word survives in the paragraph below it. Measured on
    // *Science of Everyday Things*, `00034` opened with a lone `Momentum` over `MOMENTUM The faster an object
    // is moving…`, and the two are on **different pages** — the marker is the carried tail and the run-in is
    // the next entry's opening — so `prose::dedupe`, which runs inside one page's kept lines, cannot see the
    // pair and this does.
    // The header already carries its own blank line, so the segments are joined rather than concatenated:
    // `# Title`, then the carried text, then the body, one blank line between each.
    [header.trim_end().to_string(), head_parts.join("\n\n"), rest.join("\n\n")]
        .into_iter()
        .filter(|segment| !segment.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Chunks for a sectioned source (EPUB, DOCX, TXT, HTML): the section verbatim.
///
/// **One shape across both legs** (task `00311`): the sectioned leg stopped writing
/// `*Source: …; logical section N*` at the same time, because `map.yaml` already carries the same facts
/// per entry — `source_range` and `source_locations` on `MapEntry::from_section` — and a chunk that
/// repeats them is the duplication the paged leg's `*Source:*` line was.
pub fn for_sections(document: &extract::Extraction, form: Form) -> Vec<Chunk> {
    document
        .sections
        .iter()
        .enumerate()
        .map(|(index, section)| {
            let content = format!("{}\n\n{}", syntax::heading(form, 1, &section.title), section.content);
            Chunk {
                name: chunk_name(index, &section.title, form),
                title: section.title.clone(),
                content,
                // A sectioned source's pages are `i32` on the wire and null on every
                // source that has none; `Chunk` carries them as the physical pages they
                // are not.
                start_page: section.start_page.filter(|page| *page >= 0).map(|page| page as u32),
                end_page: section.end_page.filter(|page| *page >= 0).map(|page| page as u32),
                level: section.level,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chunk's body lines: neither a heading nor a header line, which is what the overlap check compares.
    ///
    /// The header lines are excluded because every chunk carries its own — `# <title>`, `*Source:*`,
    /// `*Printed pages*` — and those repeating across chunks is the format, not an overlap of content.
    fn body_lines(content: &str) -> Vec<&str> {
        content
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !syntax::is_heading(line) && !syntax::is_emphasis(line))
            .collect()
    }

    #[test]
    fn a_name_keeps_the_readable_part_and_stops_at_the_bound() {
        assert_eq!(safe_filename_component("Chapter  One - A Tale!", MAX_NAME_BYTES), "Chapter One - A Tale");
        assert_eq!(safe_filename_component("   ", MAX_NAME_BYTES), "untitled");
        let long = "é".repeat(60);
        assert_eq!(safe_filename_component(&long, MAX_NAME_BYTES).chars().count(), 50,
                "an accented letter is two bytes, so 50 of them fill 100");
        assert_eq!(normalize_title("  spaced\tout\n now "), "spaced out now");
    }

    /// **The reader's overlap question, and the guarantee it rests on**: *"do you have any guarantees that
    /// the next chunk will not overlap?"* Two properties hold, and both are asserted rather than assured.
    ///
    /// `carried.take()` clears the tail before the next chunk reads it, and [`sentences::cut`] returns two
    /// **disjoint** halves — `characters[..end]` and `characters[end..]` — so a sentence appears in exactly
    /// one chunk. The whole book's prose, rejoined across the chunks, is the book's prose with nothing
    /// duplicated and nothing dropped.
    #[test]
    fn consecutive_chunks_do_not_overlap_and_nothing_is_lost_between_them() {
        // Three stretches over one book, each cut mid-sentence so the carried tail lands in the next.
        let document = extract::Extraction {
            format: ".pdf".to_string(),
            paged: true,
            page_count: 3,
            pages: vec![
                extract::PageText { n: 1, text: "Mass is conserved at rest.\nThe momentum of a system".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { n: 2, text: "is the same before and after.\nCharge is conserved in an".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { n: 3, text: "isolated system.\nThe energy is conserved.".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            ],
            outline: Vec::new(),
            sections: Vec::new(),
        };
        let entries = vec![
            StructureEntry { title: "First".to_string(), level: 1, start_page: 1, end_page: 1, page_range: "1-1".to_string(), outline_headings: Vec::new(), content: None, generated: false, front_matter: false },
            StructureEntry { title: "Second".to_string(), level: 1, start_page: 2, end_page: 2, page_range: "2-2".to_string(), outline_headings: Vec::new(), content: None, generated: false, front_matter: false },
            StructureEntry { title: "Third".to_string(), level: 1, start_page: 3, end_page: 3, page_range: "3-3".to_string(), outline_headings: Vec::new(), content: None, generated: false, front_matter: false },
        ];

        let chunks = for_paged(&document, &entries, &[], &[], crate::syntax::Form::Markdown);

        assert_eq!(chunks.len(), 3, "three stretches are three chunks, got {chunks:?}");

        // **No chunk repeats a sentence the previous one already closed on.**
        for pair in chunks.windows(2) {
            let previous: Vec<&str> = body_lines(&pair[0].content);
            let current: Vec<&str> = body_lines(&pair[1].content);

            for line in &current {
                assert!(
                    !previous.contains(line),
                    "a line appears in both chunks, which is an overlap: {line:?}\n--- before ---\n{}\n--- after ---\n{}",
                    pair[0].content,
                    pair[1].content
                );
            }
        }

        // **Nothing is dropped**: every sentence of the book is in exactly one chunk.
        let all: String = chunks.iter().map(|chunk| chunk.content.as_str()).collect::<Vec<_>>().join("\n\n");

        for sentence in ["Mass is conserved at rest.", "The momentum of a system", "is the same before and after.", "Charge is conserved in an", "isolated system.", "The energy is conserved."] {
            assert_eq!(
                all.matches(sentence).count(),
                1,
                "{sentence:?} appears {} times across the chunks",
                all.matches(sentence).count()
            );
        }
    }

    /// **The front matter is kept whole** (task `00312`, the reader's point 5): *"front matter is all in one
    /// chunk."* Measured on *Science of Everyday Things*, the sentence cut landed after `St.` in
    /// `Professor of Biology, St. John's University` and carried the rest of the advisory board out of the
    /// front matter and into the part opener's chunk — so the front matter was no longer *all* in one chunk.
    /// The marked entry closes uncut and carries nothing out.
    #[test]
    fn the_front_matter_closes_whole_and_carries_nothing_into_the_body() {
        let document = extract::Extraction {
            format: ".pdf".to_string(),
            paged: true,
            page_count: 2,
            pages: vec![
                // **The measured shape**: a complete sentence and then an unfinished one, so the cut would
                // land after `St.` and carry the rest — the defect the marker exists for.
                extract::PageText { n: 1, text: "Mass is conserved. The board closes with St. John's University runs on".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { n: 2, text: "The part opens on its own pages.".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            ],
            outline: Vec::new(),
            sections: Vec::new(),
        };
        let entries = vec![
            StructureEntry { title: "Front matter".to_string(), level: 0, start_page: 1, end_page: 1, page_range: "1-1".to_string(), outline_headings: Vec::new(), content: None, generated: true, front_matter: true },
            StructureEntry { title: "The part opener".to_string(), level: 0, start_page: 2, end_page: 2, page_range: "2-2".to_string(), outline_headings: Vec::new(), content: None, generated: true, front_matter: false },
        ];

        let chunks = for_paged(&document, &entries, &[], &[], crate::syntax::Form::Markdown);

        assert_eq!(chunks.len(), 2, "two entries are two chunks, got {chunks:?}");
        assert!(
            chunks[0].content.contains("John's University runs on"),
            "the front matter closes on its own last words, not on a sentence end before them:\n{}",
            chunks[0].content
        );
        assert!(
            !chunks[1].content.contains("John's University"),
            "the body opens on its own pages, not on the front matter's remainder:\n{}",
            chunks[1].content
        );
    }

    /// The reader's two removals, asserted together: the name is `<5-digit index>_<title>` opening at
    /// `00000`, and the body carries **no** `PAGE BREAK`.
    ///
    /// Both pages here are one word each, so the margin-head rule takes them — a leading line shorter than
    /// [`prose::MARGIN_HEAD_CHARS`] and carrying no run-in is the running head, not body text — and the
    /// chunk keeps its heading and its source line with nothing under them. That is the honest reading of
    /// two pages that print no body.
    #[test]
    fn a_paged_chunk_is_named_from_zero_and_carries_no_page_break() {
        let document = extract::Extraction {
            format: ".pdf".to_string(),
            paged: true,
            page_count: 2,
            pages: vec![
                extract::PageText { n: 1, text: "One".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { n: 2, text: "Two".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            ],
            outline: Vec::new(),
            sections: Vec::new(),
        };
        let entries = vec![StructureEntry {
            title: "Chapter  One".to_string(),
            level: 1,
            start_page: 1,
            end_page: 2,
            page_range: "1-2".to_string(),
            // **No outline entries, and that is the honest reading**: the part line is the book's own path
            // and a book that prints none gets no part line rather than one built out of the pipeline's title.
            outline_headings: Vec::new(),
            content: None,
            generated: false, front_matter: false,
        }];
        let chunks = for_paged(&document, &entries, &[], &[], crate::syntax::Form::Markdown);

        assert_eq!(chunks[0].name, "00000_Chapter One.md");
        // **The heading and nothing else** (task `00311`, remarks 1 and 4): the pages print no body, so the
        // chunk is its own name with no text under it, and the provenance is `map.yaml`'s and not this file's.
        assert_eq!(chunks[0].content, "# Chapter One");
        assert!(!chunks[0].content.contains("PAGE BREAK"), "{}", chunks[0].content);
        assert!(!chunks[0].content.contains('·'), "{}", chunks[0].content);
    }

    /// The reader's rule 1: the book's own sub-titles are promoted to `##`, the enclosing section prints as
    /// the part line, and both printed folios travel with the source line.
    #[test]
    fn the_book_own_subtitles_and_folios_carry_into_the_chunk() {
        let document = extract::Extraction {
            format: ".pdf".to_string(),
            paged: true,
            page_count: 2,
            pages: vec![
                extract::PageText { n: 1, text: "ELECTRIC CHARGE.\nThe conservation of both\n".to_string(), ocr: false, images: 0, folio: Some("30".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { n: 2, text: "LINEAR MOMENTUM.\nMomentum is conserved\n".to_string(), ocr: false, images: 0, folio: Some("31".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            ],
            outline: Vec::new(),
            sections: Vec::new(),
        };
        let entries = vec![StructureEntry {
            title: "Conservation Laws of Mass".to_string(),
            level: 1,
            start_page: 1,
            end_page: 2,
            page_range: "1-2".to_string(),
            outline_headings: vec!["General Concepts".to_string(), "Conservation Laws".to_string()],
            content: None,
            generated: false, front_matter: false,
        }];
        let chunks = for_paged(&document, &entries, &[], &[], crate::syntax::Form::Markdown);

        assert_eq!(
            chunks[0].content,
            "# Conservation Laws of Mass\n\n\
             *General Concepts · Conservation Laws*\n\n\
             ## ELECTRIC CHARGE\n\n\
             The conservation of both\n\n\
             ## LINEAR MOMENTUM\n\n\
             Momentum is conserved",
            "the part line is the book's own outline path, and the title and the folios are the entry's"
        );
        assert!(!chunks[0].content.contains("Multiple outline headings"), "{}", chunks[0].content);
    }

    /// **An entry's own name is the page's heading, and the column count does not gate it** (task `00322`).
    /// Page 41 prints `Momentum MOMENTUM` — the mixed-case running head fused to the capitals title block —
    /// and `extract::engine::columns` returns **0** columns on it, so the promotion the display test was
    /// written for never ran. Measured over the book, seven entry names came back as bare prose lines.
    #[test]
    fn an_entry_name_in_capitals_is_the_pages_own_heading_on_a_page_with_no_columns() {
        // **Page 41's own shape**, and the three facts it carries: the footer the count route takes, the
        // mixed-case marker fused to the capitals head on one baseline, and the indent fragment that locates
        // the head inside that line. `columns` is empty — `extract::engine::columns` returns **0** on the
        // page — which is the measurement that took the column gate off the promotion.
        let page = extract::PageText {
            n: 1,
            text: "SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 37\nMomentum MOMENTUM\nCONCEPT\nThe faster an object is moving\n".to_string(),
            ocr: false,
            images: 0,
            folio: Some("37".to_string()),
            indents: vec!["MOMENTUM".to_string()],
            columns: Vec::new(),
            regions: vec![extract::engine::layout::Region {
                label: "paragraph_title".to_string(),
                score: 0.972,
                x: 64.0,
                y: 241.0,
                right: 155.0,
                bottom: 1341.0,
                text: "CONCEPT".to_string(),
            }],
            edges: Vec::new(), spans: Vec::new(),
        };
        let furniture = Furniture {
            lines: vec!["SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 37".to_string()],
            repeated: Vec::new(),
            ..Default::default()
        };
        let words = seam::Words::default();

        let blocks = blocks_of(&page, &furniture, &words, crate::syntax::Form::Markdown);

        assert_eq!(
            blocks.first().map(String::as_str),
            Some("## MOMENTUM"),
            "the page's own name is the heading and the page carries no columns: {blocks:?}"
        );
    }

    /// **The book's own sub-title, read by the model, is the heading over the paragraph it opens** (task
    /// `00322`, round 11). Page 19 prints `The Place of Physics in the` / `Sciences` on two lines and the
    /// model reads the box as `paragraph_title` at **0.944**, so the pair was fused into the paragraph below
    /// it by `join_lines` and the author's sub-title was carried in the prose.
    #[test]
    fn a_wrapped_sub_title_at_the_head_of_a_paragraph_is_promoted_through_the_page() {
        let page = extract::PageText {
            n: 19,
            text: "The Place of Physics in the\nSciences Physics may be regarded as the queen of the sciences\n".to_string(),
            ocr: false,
            images: 0,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: vec![extract::engine::layout::Region {
                label: "paragraph_title".to_string(),
                score: 0.944,
                x: 64.0,
                y: 505.5,
                right: 155.0,
                bottom: 520.0,
                text: "The Place of Physics in the\nSciences".to_string(),
            }],
            edges: Vec::new(), spans: Vec::new(),
        };
        let furniture = Furniture { lines: Vec::new(), repeated: Vec::new(), ..Default::default() };
        let words = seam::Words::default();

        let blocks = blocks_of(&page, &furniture, &words, crate::syntax::Form::Markdown);

        assert!(
            blocks.iter().any(|block| block.contains("## The Place of Physics in the Sciences")),
            "the sub-title is the heading over the paragraph: {blocks:?}"
        );
        assert!(
            blocks.iter().any(|block| block.contains("Physics may be regarded as the queen of the sciences")),
            "the prose under it stays: {blocks:?}"
        );
    }

    /// **A heading the page already carries is not promoted twice** (task `00322`, round 11). Page 27 prints
    /// `Density and Volume DENSITY AND VOLUME` — the running head fused to the capitals title block — and the
    /// display route took it as `## DENSITY AND VOLUME`; promoting the same reading out of the paragraph below
    /// printed the heading twice over a sentence cut in half.
    #[test]
    fn a_heading_the_page_already_carries_is_not_promoted_twice() {
        let page = extract::PageText {
            n: 27,
            text: "Density and Volume DENSITY AND VOLUME\nCONCEPT\nDensity and volume are simple topics, yet in order to work\n".to_string(),
            ocr: false,
            images: 0,
            folio: None,
            indents: vec!["CONCEPT".to_string()],
            columns: Vec::new(),
            regions: vec![extract::engine::layout::Region {
                label: "doc_title".to_string(),
                score: 0.933,
                x: 94.0,
                y: 82.0,
                right: 200.0,
                bottom: 103.0,
                text: "DENSITY AND VOLUME".to_string(),
            }],
            edges: Vec::new(), spans: Vec::new(),
        };
        let furniture = Furniture { lines: Vec::new(), repeated: Vec::new(), ..Default::default() };
        let words = seam::Words::default();

        let blocks = blocks_of(&page, &furniture, &words, crate::syntax::Form::Markdown);
        // **The heading stands once, and the depth is read off the mark rather than fixed** (task `00336`, leg
        // D). The fixture's region is a `doc_title` the book does not repeat, so the chapter's own name is
        // written at level **1** — the count is of headings, not of one depth, or this test would pass by
        // asserting the constant the leg just replaced.
        let headed = blocks
            .iter()
            .filter(|block| crate::syntax::heading_title(block.as_str()).is_some_and(|title| title == "DENSITY AND VOLUME"))
            .count();

        assert_eq!(headed, 1, "the page's own heading stands once: {blocks:?}");
    }

    /// **The same sub-title at the foot of the paragraph above it** (task `00322`, round 11). Page 19 prints
    /// `The Birth of Physics in` / `Greece` at the end of the page's body column, read as `paragraph_title`
    /// at **0.942**, and the paragraph came back ending on the sub-title — `a paragraph ends on a word`.
    #[test]
    fn a_wrapped_sub_title_at_the_foot_of_a_paragraph_is_promoted_through_the_page() {
        let page = extract::PageText {
            n: 19,
            text: "Physics may be regarded as the queen of the sciences\nThe Birth of Physics in\nGreece\n".to_string(),
            ocr: false,
            images: 0,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: vec![extract::engine::layout::Region {
                label: "paragraph_title".to_string(),
                score: 0.942,
                x: 276.5,
                y: 332.0,
                right: 380.0,
                bottom: 347.0,
                text: "The Birth of Physics in\nGreece".to_string(),
            }],
            edges: Vec::new(), spans: Vec::new(),
        };
        let furniture = Furniture { lines: Vec::new(), repeated: Vec::new(), ..Default::default() };
        let words = seam::Words::default();

        let blocks = blocks_of(&page, &furniture, &words, crate::syntax::Form::Markdown);

        assert!(
            blocks.iter().any(|block| block.contains("## The Birth of Physics in Greece")),
            "the sub-title is the heading under the paragraph: {blocks:?}"
        );
    }

    #[test]
    fn a_figure_on_a_page_is_cited_in_the_chunk_that_carries_that_page() {
        // `00287` step 4, composed through the real chunker rather than through `figures` alone: the
        // caption is read off the page's own text and the citation lands under that page, as one block among
        // the page's rather than after the whole chunk.
        let document = extract::Extraction {
            format: ".pdf".to_string(),
            paged: true,
            page_count: 2,
            pages: vec![
                extract::PageText { n: 1, text: "One".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { n: 2, text: "Table 2.12\nThe atria and ventricles.".to_string(), ocr: false, images: 1, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            ],
            outline: Vec::new(),
            sections: Vec::new(),
        };
        let entries = vec![StructureEntry {
            title: "Chapter One".to_string(),
            level: 1,
            start_page: 1,
            end_page: 2,
            page_range: "1-2".to_string(),
            // No outline entries: the part line is the book's own path, and an entry whose only heading is
            // its own title carries none rather than one that repeats the heading.
            outline_headings: Vec::new(),
            content: None,
            generated: false, front_matter: false,
        }];
        let plates = vec![extract::engine::plates::Plate {
            page: 2,
            index: 0,
            width: 916,
            height: 1_188,
            dpi: 144.0,
            coverage: Some(0.56),
            kind: extract::engine::plates::Kind::Figure,
            fingerprint: extract::engine::plates::BLANK,
        }];

        let chunks = for_paged(&document, &entries, &plates, &[], crate::syntax::Form::Markdown);

        // The citation is one block among the page's, so page 2's caption sits under page 2's own text and
        // nothing at all separates it from it.
        //
        // **The caption is written once, and under the picture** (task `00336`, the reader, 2026-12-18). The
        // page prints `Table 2.12` as a line of its own text, so the earlier reading kept it in the prose as
        // well — the same words above the picture and below it. `figures::text_without_caption` takes the line
        // out of the page's text and `syntax::figure` writes it under the picture, in both forms.
        // **The derived copy carries no picture** (task `00336`, the reader, 2026-12-18), so the caption is kept
        // beside the description's slot and the picture macro is what drops out. The canonical edition keeps the
        // picture with the caption under it, and the two copies agree about what the page says.
        assert_eq!(
            chunks[0].content,
            "# Chapter One\n\n\
             The atria and ventricles.\n\n\
             Picture (../figures/p00002-00.png) — figure: Table 2.12\n\
             Description: [pending]"
        );

        // The same document with no catalogue — the parity jobs' and the sectioned leg's case. The page's text
        // is the **same**, so `Table 2.12` stays in the prose here: with no plate on the page there is no
        // picture for the caption to sit under, and `figures::caption_of` returns `None` rather than moving a
        // line that has nowhere to go.
        let bare = for_paged(&document, &entries, &[], &[], crate::syntax::Form::Markdown);
        assert_eq!(bare[0].content, "# Chapter One\n\nTable 2.12 The atria and ventricles.");
    }

    /// **The disclosure is document-level, not per chunk** (`00278` wrote it into every generated chunk;
    /// the reader's rule is once, in the aggregated metadata). So a generated entry and a read one produce
    /// the **same** chunk body, and the only fact that separates them is the entry's own `generated` flag,
    /// which `map.rs:64` emits as `title_generated` when it is true.
    #[test]
    fn an_invented_name_prints_no_disclosure_in_the_chunk() {
        let document = extract::Extraction {
            format: ".pdf".to_string(),
            paged: true,
            page_count: 1,
            pages: vec![extract::PageText { n: 1, text: "One".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }],
            outline: Vec::new(),
            sections: Vec::new(),
        };
        let group = |generated: bool| StructureEntry {
            title: "Unstructured pages 1-1".to_string(),
            level: 0,
            start_page: 1,
            end_page: 1,
            page_range: "1-1".to_string(),
            outline_headings: Vec::new(),
            content: None,
            generated,
            front_matter: false,
        };

        let marked = for_paged(&document, &[group(true)], &[], &[], crate::syntax::Form::Markdown);
        let read = for_paged(&document, &[group(false)], &[], &[], crate::syntax::Form::Markdown);

        assert_eq!(marked[0], read[0], "the mark is the entry's flag, not a line in the chunk");
        assert!(!marked[0].content.contains("Title added by the pipeline"), "{}", marked[0].content);
        assert!(!marked[0].content.contains("title_generated"), "{}", marked[0].content);
        assert_eq!(marked[0].name, "00000_Unstructured pages 1-1.md", "the name carries the title and no mark");
    }

    #[test]
    fn a_sectioned_chunk_states_its_location_instead_of_pages() {
        let document = extract::Extraction {
            format: ".epub".to_string(),
            paged: false,
            page_count: 0,
            pages: Vec::new(),
            outline: Vec::new(),
            sections: vec![extract::Section {
                title: "Chapter One".to_string(),
                content: "The river charter.".to_string(),
                start_page: None,
                end_page: None,
                level: 0,
                source_range: Some("0-5".to_string()),
                source_locations: vec!["page_0.html".to_string()],
            }],
        };
        let chunks = for_sections(&document, crate::syntax::Form::Markdown);
        assert_eq!(chunks[0].content, "# Chapter One\n\nThe river charter.");
        assert_eq!(chunks[0].start_page, None);
    }

    /// **The carry rejoins the word the next chunk opens with** (task `00315`, residue 1). Measured on
    /// *Science of Everyday Things*: page 10's tail ends `…as noted earlier—is the most fun` and page 11 —
    /// the next entry, whose first body line is `damental, and frame of reference is among its` — opens with
    /// the word's second half. The two halves were in different chunks, which is how the chunk came to open
    /// `trate the ways…`.
    #[test]
    fn the_carried_tail_rejoins_the_word_the_next_chunk_opens_with() {
        let carried = "Among the sciences, physics—a direct offspring of philosophy, as noted earlier—is the most fun";
        let content = "# Frame of Reference\n\n*General Concepts*\n\ndamental, and frame of reference is among its most basic concepts.\n\nHence, it is necessary to take a seemingly backward approach.";

        // **The book prints the word whole elsewhere**, which is what makes the pair one word: the two pages
        // carry the split, and the rest of the book carries `fundamental`.
        let words = seam::Words::from(&[
            "Among the sciences, physics—a direct offspring of philosophy, as noted earlier—is the most fun",
            "damental, and frame of reference is among its most basic concepts.",
            "The most fundamental property of matter is that it is conserved.",
        ]);
        let rejoined = prepend(carried, content, &words);

        assert!(rejoined.starts_with("# Frame of Reference"), "the chunk keeps its own heading: {rejoined}");
        assert!(
            rejoined.contains("is the most fundamental, and frame of reference is among its most basic concepts."),
            "the word rejoins across the carry: {rejoined}"
        );
        assert!(rejoined.contains("Hence, it is necessary to take a seemingly backward approach."), "the rest of the body stays: {rejoined}");
    }

    /// **The marker goes and the line that carries it stays** (task `00315`, residue 2). Measured on
    /// *Science of Everyday Things*, `00034` opened with a lone `Momentum` over `MOMENTUM The faster an
    /// object is moving…`, and the marker is the carried tail of the previous page.
    #[test]
    fn a_carried_marker_is_dropped_when_the_next_paragraph_carries_it() {
        let rejoined = prepend("Momentum", "# Momentum\n\nMOMENTUM The faster an object is moving—whether it be a baseball.", &seam::Words::default());

        assert!(!rejoined.contains("\n\nMomentum\n\n"), "the lone marker is gone: {rejoined}");
        assert!(
            rejoined.contains("MOMENTUM The faster an object is moving"),
            "the run-in title carries the word: {rejoined}"
        );
    }

    /// **The citation does not take part in the join** (task `00315`, residue 1). Measured on *Science of
    /// Everyday Things*, `00003`'s carry is page 9's tail `…beautifully illus` followed by page 9's own figure
    /// citation, so the join read a block ending `)` and refused every time. The join aims at the carry's last
    /// **prose** part and the citation stays where the carry put it.
    #[test]
    fn a_carried_citation_does_not_block_the_join() {
        let carried =
            "On a complex level, syadvada is an illustration of relativity, and the story of the blind men beautifully illus\n\n![figure](figures/p00009-00.png)";
        let content = "# Frame of Reference\n\ntrate the ways that frame of reference affects perceptions.\n\nThese are concerns of fundamental importance.";

        let words = seam::Words::from(&["the story of the blind men beautifully illus", "trate the ways that frame of reference affects perceptions.", "a topic that can illustrate the principle in another way"]);
        let rejoined = prepend(carried, content, &words);

        assert!(rejoined.contains("illustrate the ways"), "the word rejoins: {rejoined}");
        assert!(rejoined.contains("![figure](figures/p00009-00.png)"), "the citation stays: {rejoined}");
        assert!(rejoined.contains("perceptions."), "the sentence completes: {rejoined}");
        assert!(rejoined.contains("These are concerns of fundamental importance."), "the rest of the body stays: {rejoined}");
    }

    /// **A word boundary at the cut takes the break away and keeps the space** (task `00315`, residue 1).
    /// Measured on *Science of Everyday Things*, `00018`'s carry ends `…the resistance of an object to a` and
    /// the next chunk opens `change in its motion—including a calculation.`: one sentence, two whole words,
    /// and `split_word` refuses the pair by length.
    #[test]
    fn a_word_boundary_at_the_carry_keeps_the_space() {
        let rejoined = prepend(
            "…the resistance of an object to a",
            "# Frame of Reference\n\nchange in its motion—including a calculation of the force.\n\nHence, it is necessary.",
            &seam::Words::default(),
        );

        assert!(rejoined.contains("an object to a change in its motion"), "the sentence runs on: {rejoined}");
        assert!(rejoined.contains("Hence, it is necessary."), "the rest of the body stays: {rejoined}");
    }

    /// **The carry does not fuse a whole word onto the next chunk's opening** (task `00315`, the reader's
    /// mid-sentence chunks). `00022` opened `There are other means for measuringthe volume of other
    /// straight-sided objects` because `split_word` read the pair as one word: `ends_mid_word` is true of
    /// every line of prose, and the book does not print `measuringthe`.
    #[test]
    fn a_whole_word_at_the_seam_is_not_fused_when_the_book_does_not_print_it() {
        let words = seam::Words::from(&["There are other means for measuring", "the volume of other straight-sided objects, such as a pyramid."]);
        let rejoined = prepend("There are other means for measuring", "# Measuring Volume\n\nthe volume of other straight-sided objects, such as a pyramid.", &words);

        assert!(!rejoined.contains("measuringthe"), "the two words stay apart: {rejoined}");
        assert!(
            rejoined.contains("There are other means for measuring the volume of other straight-sided objects"),
            "the sentence runs on: {rejoined}"
        );
    }

    /// The carry does not fuse a whole word onto the next chunk's opening.
    #[test]
    fn a_whole_word_at_the_carry_is_not_fused() {
        let rejoined = prepend("a matter of", "# T\n\nthing itself.", &seam::Words::default());

        assert!(!rejoined.contains("ofthing"), "two letters is below the bound: {rejoined}");
        assert!(rejoined.contains("a matter of"), "the carried tail stays whole: {rejoined}");
    }

    /// **The part line is written only where it says something the title does not** (task `00339`, the reader,
    /// 2026-12-18: *"In chapter 7 friction title mentioned 3 times!"* / *"In chapter 9 the same 3 repeated
    /// words."*). The line joins the outline's headings, and on an entry the outline carries one heading for —
    /// the chapter's own name — that line **is** the title written a second time, at line three under the
    /// chapter's own head at line one. Measured over the carried copy: **6 of 31** chapters print their own name
    /// again in the first **12** lines and **4** of the 6 are this line.
    #[test]
    fn the_part_line_is_written_only_where_it_adds_to_the_title() {
        let entry = |title: &str, headings: &[&str]| StructureEntry {
            title: title.to_string(),
            level: 1,
            start_page: 1,
            end_page: 1,
            page_range: "1-1".to_string(),
            outline_headings: headings.iter().map(|heading| (*heading).to_string()).collect(),
            content: None,
            generated: false,
            front_matter: false,
        };

        assert_eq!(
            part_of(&entry("Friction", &["Friction"])),
            None,
            "the outline carries the chapter's own name and nothing else",
        );
        assert_eq!(
            part_of(&entry("Front matter", &["Front matter", "INTRODUCTION"])),
            Some("Front matter · INTRODUCTION".to_string()),
            "the line names the pages inside the chapter, which the title does not",
        );
        assert_eq!(part_of(&entry("Friction", &[])), None, "an entry the outline carries no heading for");
    }
}