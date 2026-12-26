//! Chunk markdown (task 00244, Phase 3).
//!
//! A chunk is a markdown file with **two** parts: a heading, and the text itself. The
//! provenance is not in it (task `00311`).
//!
//! The reader, 2026-12-15, on the chunks of the complete book: *"Page ranges should not be a
//! title, because when an LLM processes the chunk it gives more importance for the title than the
//! content"* and *"The source, volume should be in the top footer … I believe they should be
//! included as metadata as well"*. Measured over `data/archive/Science_of_Everyday_Things…`: **361**
//! `*Source:*` lines and **336** `*Printed pages …*` lines, against `map.yaml` carrying
//! `document`, `start_page`, `end_page`, `start_printed_page`, `end_printed_page` and `page_range`
//! **once per entry** — so the per-chunk lines were a second copy of facts the entry already holds.
//! Nothing in Rust parsed them: `crates/summarize/src/polished.rs` reads `PDF physical pp.` and not
//! this line, and `crates/editorial/src/run.rs:38`'s `Chapter.pages` is supplied by its caller, so
//! the only reader was `shape.rs`'s own gate — which now reads the chunk's own page fields.
//!
//! Two naming helpers come from `_python_scripts/utils.py` and are ported here rather than
//! re-invented, because a chunk file's name is part of the archive's identity.

use std::collections::HashSet;

use super::levels;
use super::lines;
use extract::engine::plates::Plate;

use crate::{
    columns, contents, design, display, figures, headings, map, ordering, prose, ranges, regions, seam, sentences,
    spans, tracking, wording,
};
use crate::prose::Furniture;
use crate::structure::StructureEntry;
use crate::syntax;
use crate::syntax::Form;
use crate::verse;

/// The line between pages inside a chunk body — **defined, and no longer emitted** (task `00288`).
///
/// The reader: *"things like PAGE BREAK should not be included in the chunks, these are not friendly for
/// LLM processing."* The constant stays because `ui/src/library.rs:131` and
/// `_python_scripts/web_docs.py:185` carry independent copies of it, pinned by `tests/test_page_marker.py`,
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

    /// **The page the book prints on this chapter's first page**, as the book prints it — `181`, or `vii`.
    ///
    /// [`start_page`] is the engine's count and a contents entry carries the book's own number, so the two are not
    /// comparable and the choice of chapter could not be made from either alone. The carried book prints *Thermodynamics*
    /// twice, at **181-202** and at **216-235**, and its contents entry for printed page **216** reached the first; the
    /// folio is what says which one owns the page the reader was given.
    pub printed_start: Option<String>,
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
/// `chunks_adoc/` against `map.yaml` **positionally** and `ingest.rs:325`/`:580` zip them, and `chunk_0NN_`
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
/// the constant because `ui/src/library.rs:131` and `_python_scripts/web_docs.py:185` carry independent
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
/// in the document block and zero times in `chunks_adoc/`. `MapEntry.title_generated` stays as the fact saying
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
    descriptions: &crate::descriptions::Descriptions,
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

    // **A note carrying a chapter's own name is the running head, not a note** (task `00367`, the reader's review:
    // *"the number [1] that hyperlinks or references the footer should be near the term that the footer explains, but
    // now I see the number floating somewhere and I do not see the term it is referring to"*).
    //
    // **Measured over the carried entry: 41 footnote marks and all 41 stand alone on their own line**, so none carries
    // a marker beside a term — which is the limit `00328` records, that the layout model gives a note's box and text
    // but no link to the sentence citing it. The chapter named in the note is the fixable half: chapter 4's opening
    // note is `footnote:[Kinematics and Dynamics]`, and those words are chapter 3's own title, printed at the head of
    // the facing page. `printed_heads` cannot catch it because the page's text layer does not print them at all —
    // `examples/phrase` answers *"page 27 prints no Kinematics"* and *"page 28 prints no Kinematics"* — so the head
    // set is empty where the note sits and the model labelled the box `vision_footnote`, which is not a head label.
    // The chapter's own name is the fact that survives that, and it is the book's, not the page's.
    let names: Vec<String> = entries.iter().map(|entry| regions::tighten(&normalize_title(&entry.title))).collect();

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

    // **The word list the score reads after the page** (task `00403`, the reader, 2026-12-24: *"I agree with the
    // page first then dictionaries"*). Built once over the book for the same reason `words` is, and **absent where
    // the root carries none** — a machine with no dictionary reads every pair as two words rather than failing, the
    // rule `00282` set for a machine with no Pdfium bound. The variable is the one the extract leg resolves its own
    // break byte against, so one list answers both legs and not two.
    let lists = wording::Lists::from_environment();

    // **The forms the same book prints its fused words in** (tasks `00319`, `00320`, [`crate::roots`]) — the same
    // pages and the same reason, and a second table because `seam::Words` takes the hyphen out of every token and
    // so can never find `one-third`. Measured over *Science of Everyday Things*, the book prints `well-known`
    // **fourteen** times against **0** instances of `well known`, and its chapters carry `wellknown`.
    let roots = crate::roots::Roots::from(&page_texts);

    // **The pairs the score leaves open, gathered over the whole book** (task `00403`, the reader's decision 4:
    // *"One batched pass after the cut, not pair by pair while the cut runs"*). The cut runs without asking anything,
    // and the pairs it could not settle are written once at the end, each with the page it falls on so the crop the
    // reader chose can be taken from the page.
    let mut splits: Vec<wording::Score> = Vec::new();
    let mut tally = wording::Tally::default();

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
            // **The page's own left edges, carried across the seam** — the join below has to know whether the
            // break falls between two lines the page holds apart, and that is a fact about two pages at once.
            let mut previous_edges: Option<&[f64]> = None;

            // **The ladder is read once, over the chapter's own pages**, because a size printed on one page is the
            // chapter's title and one printed on several is a section head — and a page read alone ranks both the same.
            let ladder = Ladder::of(&pages);

            for (index, page) in pages.iter().enumerate() {
                // **The caption leaves the page's prose and is written under the picture** (task `00336`, the
                // reader, 2026-12-18). The page prints the caption as a line of its own text, so keeping it in
                // the prose put the same words above the picture as well as below it.
                let caption = figures::caption_of(plates, &designs, page.n, &page.text);
                let page_blocks = blocks_of(&figures::text_without_caption(page, caption.as_deref()), &furniture, &words, &roots, form, &ladder);
                let citation = figures::block(plates, &designs, page.n, &page.text, form, descriptions);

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
                    // **The page's own answer about the break, read once** (task `00403`) — whether the two lines sit
                    // off their own page's modal margin. It decides a hyphen (the reader, 2026-12-24: *"The page's
                    // edges decide"*) and it is the same fact the sentence join below already reads, so the page is
                    // asked once rather than twice.
                    let held_apart =
                        previous_edges.is_some_and(|previous| lines::held_apart_at_the_edges(previous, &page.edges));

                    if let (Some(at), Some(first)) = (last_prose, page_blocks.first()) {
                        // **The score comes first, and it is the page's own facts then the dictionaries** (task
                        // `00403`). `Answer::One` is the pair the page says is one word, so `split_word` fuses it
                        // under its own page guards; anything else falls through to `continues`, which takes the break
                        // away and keeps the two words apart — the reading every pair had before the score existed,
                        // so **no win is lost**: the **33** the book prints still fuse and the **7 305** in no list
                        // still stay apart. What is new is the **121** the dictionaries carry and the book does not
                        // print, which are **gathered** rather than guessed at.
                        let scored = wording::score(
                            &blocks[at],
                            first.as_str(),
                            &words,
                            lists.as_ref(),
                            wording::Break { held_apart, page: page.n, before: pages[index - 1].n },
                        );

                        tally.note(scored.as_ref());

                        if let Some(score) = scored
                            .as_ref()
                            .filter(|score| score.answer == wording::Answer::Open)
                            .cloned()
                        {
                            splits.push(score);
                        }

                        let joined = if scored
                            .as_ref()
                            .is_some_and(|score| score.answer == wording::Answer::One)
                        {
                            seam::split_word(&blocks[at], first.as_str(), continuation, &words)
                        } else {
                            None
                        };

                        if let Some(joined) = joined {
                            blocks[at] = joined;
                            joined_first = true;
                        } else if {
                            let carries = seam::continues(&blocks[at], first.as_str(), Some(continuation));

                            if std::env::var("CRUNCHER_SEAM_DEBUG").is_ok() {
                                eprintln!("page seam carries={} above=…{} below={}…", carries, &blocks[at][blocks[at].len().saturating_sub(30)..], &first[..first.len().min(30)]);
                            }

                            carries
                        } && !held_apart {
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
                    // **The seam aims at the page's prose and not at the furniture the picture sits in** (the
                    // reader, 2026-12-24, on 8.2.2). Page 51 ends on the picture's caption, so the join took the
                    // caption for the sentence's head — and a caption ends on the credit's italic mark, which
                    // [`seam::ends_on_a_mark`] refuses, so page 52's opening line arrived as a paragraph of its own
                    // and the reader saw *"the seat."* start one. Measured: the last block of page 51 is the
                    // caption, and the join ran against it and nowhere. The figure stands on its own line and the
                    // prose above it stays the sentence's head.
                    last_prose = (prose_at..prose_at + pushed)
                        .rev()
                        .find(|at| {
                            let block = &blocks[*at];
                            // **A display line is not the prose the seam aims at either**, and the measurement is
                            // the second reader report the same day: 9.3's caption closes on `TURN THE CAR AND TO
                            // STOP`, which `headings::promote` writes as a section title, so skipping the furniture
                            // left the join aiming at a title and carrying the next page's prose into it.
                            // **The panel is the page's apparatus and not the prose the seam aims at** (the reader,
                            // 2026-12-24: *"After the paragraph"*). The paragraph above the panel keeps the seam, the
                            // panel stands after it, and the sentence's tail — printed on the page below — joins to
                            // the paragraph and not to the entry. Measured: page 240 ends `…much quick` with the
                            // panel under it and page 241 opens `er temperature readings…`, so the reader's 24.14
                            // arrived as a paragraph with no head.
                            !prose::is_furniture(block)
                                && !headings::capitals_only(block)
                                && !syntax::is_a_definition(block)
                        })
                        .or(last_prose);
                }
                if !citation.trim().is_empty() {
                    blocks.push(citation.trim().to_string());
                }

                previous_edges = Some(&page.edges);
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
                    if seen.contains(&note) || names.contains(&regions::tighten(&note)) {
                        continue;
                    }

                    seen.push(note.clone());
                    blocks.push(syntax::footnote(form, page.n, note.as_str()));
                }
            }

            // **The heading ladder is read in order** (task `00374`, the reader: *"Revise the title heading's order
            // is it correct across the entire book or there are some logical errors like some small headings before
            // bigger headings"*). Measured over the assembled edition: **7** of the **1 287** headings skip the depth
            // above them and every one of the **7** sits in the Thermodynamics chapter, `===` and then `=====`. The
            // clamp takes exactly those seven and leaves the other **1 280** as the page printed them.
            let blocks = crate::depths::clamp(&blocks, form);

            content.push_str(&blocks.join("\n\n"));
            if !blocks.is_empty() {
                content.push('\n');
            }

            // **A heading that repeats the chapter's own title is not printed twice** (task `00352`, the reader:
            // *"General concepts title repeated among many other repated titles."*). The page prints the
            // chapter's name as its own display line and the outline carries the same name, so the chunk took
            // both — `= General Concepts` over `== GENERAL CONCEPTS` — and the assembled book then showed the
            // title twice, once at the assembly's level and once shifted below it.
            let content = drop_repeated_leading_heading(&content, &title);

            // **The `# ` line is settled before the chunk is built** (task `00326`, round 4), and the reason it
            // is here rather than after `close_every_chunk` is the index: the file name is derived from the
            // title, so the three move together and only this closure has the number.
            let settled = super::title_shape::settle_chunk(
                Chunk {
                    name: String::new(),
                    title,
                    content,
                    start_page: Some(entry.start_page),
                    end_page: Some(entry.end_page),
                    level: entry.level,
                    // **The book's own number, read off the pages** — the same reading `map.yaml` takes of the same
                    // entry, so the chapter and the record cannot disagree about the page the reader was given.
                    printed_start: map::printed_over(&document.pages, entry.start_page, entry.end_page).start,
                },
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
                printed_start: settled.printed_start,
            }
        })
        .collect();

    // **The pairs the score left open travel to a file** (task `00403`, the reader, 2026-12-24: *"Written to a file"*
    // and *"One batched pass after the cut, not pair by pair while the cut runs"*). The cut finds them while it runs
    // and the question is asked after it, so the two do not share a process, and each pair carries **both** of its
    // pages because the reader's picture is cut from both and tiled: *"first page crop then below it second page crop
    // then combined in one image"*.
    //
    // **The cut runs once per form**, so the file is written twice over the same pages and the same pairs — the two
    // runs came back identical on **331** scored pairs, and the second write is the same document.
    let held = lists.as_ref().map_or(0, wording::Lists::count);

    if let Err(cause) = wording::write(&wording::splits_path(), &splits, &tally, held) {
        eprintln!("  – the open word splits were not written to {}: {cause}", wording::splits_path().display());
    }

    let suffixes = splits.iter().filter(|score| score.suffix).count();

    eprintln!(
        "SPLIT\tseen={}\tone={}\ttwo={}\topen={}\tunscored={}\tsuffix={}\tlist={}",
        tally.total(),
        tally.one,
        tally.two,
        tally.open,
        tally.unscored,
        suffixes,
        held
    );

    // **The front matter is the leading entries and is kept whole** (task `00312`, the reader's point 5) —
    // `structure_for` marks the merged entry, and every other entry follows it.
    let front_matter = entries.iter().take_while(|entry| entry.front_matter).count();

    let closed = close_every_chunk(built, front_matter, &words);

    // **A heading the page split is one heading** (task `00326`, Round 5). The page prints `Buoyancy: Volume and` and
    // three lines under it `Density`, which the book carried as two headings and two anchors for one section name.
    // The join reads three facts off the page — the same level, the first ending on a wrap word, the second a title
    // shape of three words or fewer — and it runs on **both** editions, because the split is a fact about the page
    // and not about the form the reader reads it in.
    let closed: Vec<Chunk> = closed
        .into_iter()
        .map(|chunk| Chunk { content: headings::join_a_split_heading(&chunk.content), ..chunk })
        .collect();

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
        // **Every heading carries its own anchor** (the reader's review, 2026-12-20). The book is one document, so
        // an entry can only arrive somewhere if somewhere carries an id, and until now only a chapter did: the
        // assembled book carried **31** anchors and **1 178** headings under them, so **60** of the **85** contents
        // entries had no target to reach. The reader's own framing of the gap: *"each one of them should have a page
        // where they are, and clicking on the hyperlink will get you there."*
        //
        // **The chapter's own heading is not anchored here**, because the assembly already writes that anchor
        // (`assemble::anchor_of`) and it is the chapter's file name that the number comes from — a second one would
        // give the same heading two ids. So the anchors here are the headings **inside** a chapter, level two and
        // deeper, and their id is the chapter's own number plus the heading's words.
        // **A block title stands above the block it names** (the reader's review, 2026-12-20), and the page's own
        // order is not that order: the carried book's contents page hands its entries over first and its own title
        // last, so the assembled edition printed `- General Subject Index` and then `== CONTENTS`, **80** lines under
        // the list the title heads. [`ordering`] reads the page's shape three ways at once and fires on **1** of the
        // **1 240** headings, which is what retires the two readings that would have moved six correct headings.
        let anchored: Vec<Chunk> = closed
            .iter()
            .map(|chunk| {
                let titled = anchored_headings(chunk, form);

                Chunk { content: ordering::lift_block_titles(&titled.content), ..titled }
            })
            .collect();

        let targets: Vec<contents::Target> = targets_of(&anchored, form);

        return anchored
            .into_iter()
            .map(|chunk| {
                // **An entry does not link to the list it sits in** (the reader's review, 2026-12-20). *Thermodynamics*
                // is printed twice — once as a contents line in the front matter and once as two chapters — so the
                // entry for printed page **216** linked to `chapter-00000-thermodynamics`, a heading inside the very
                // chapter that carries the entry: the reader would click an entry and arrive at the list they had just
                // read. The entry's own chapter is therefore not a target for its entries, and the five-digit number
                // is what keeps `chapter-00001` out of `chapter-00000`'s own.
                let own = format!("chapter-{}", chapter_digits(&chunk.name));

                Chunk { content: contents::linked(&chunk.content, &targets, &own), ..chunk }
            })
            .collect();
    }

    closed
}

/// **The chapter's number as the assembly reads it**, which is the prefix every anchor in it carries.
fn chapter_digits(name: &str) -> String {
    name.trim().chars().take_while(|character| character.is_ascii_digit()).collect()
}

/// **Whether a heading is the chapter's own name in the page's display setting**, glued to it.
///
/// **The case is folded and the spacing is kept**, and the spacing is the fact. The two settings met on the page with
/// no space between them, so the join is readable off the printed line and not off the letters.
///
/// **The letters alone took every heading that ends on the chapter's name, and the measurement is why that is wrong.**
/// Over *Science of Everyday Things*, Volume 2, **57** headings end on their chapter's name and **56** of them are
/// sub-headings the book prints: *Blood Pressure* under *Pressure*, *Roller Coasters and Centripetal Force* under
/// *Centripetal Force*, *Nuclear Magnetic Resonance* under *Resonance*. The rule ran on the canonical edition only,
/// so the two copies came apart by exactly those — **1 292** headings against the derived copy's **1 349** — and the
/// six the *Pressure* chapter lost were *Measuring Pressure*, *Buoyancy and Pressure*, *Air Pressure*, *Hydrostatic
/// Pressure*, *The Response to Changes in Air Pressure* and *Blood Pressure*.
///
/// **One of the 57 is the case the rule was written for.** Page 201 prints `Structure of` beside
/// `S T R U C T U R E O F M AT T E R`, so the second half arrives as `MatterSTRUCTURE OF MATTER` — the chapter's name
/// in the display setting with a piece of its own words glued in front and no space where the settings met. That is
/// the only one of the **57** whose join carries no space, so the boundary is what separates the two and the
/// letters are not.
///
/// **A heading longer than the chapter's own name and ending on it** stays the first half of the test; the boundary
/// at the join is the second.
///
/// **Read on both legs**, and the reason is the measurement above: the canonical edition takes the line off in
/// [`anchored_headings`], which runs on `Form::AsciiDoc` only, so a test private to that pass leaves the derived copy
/// carrying a heading the reader's copy does not. [`crate::topics`] reads the same one.
pub(crate) fn repeats_the_chapter(heading: &str, chapter: &str) -> bool {
    // **A chapter the scan could not name carries no name to repeat**, and an empty name is a suffix of every line.
    if chapter.trim().is_empty() {
        return false;
    }

    let held = heading.to_lowercase();
    let own = chapter.to_lowercase();

    // **The offset is counted in characters and not bytes**, because `to_lowercase` can widen a character and the
    // index below has to land on a boundary.
    let before = held.chars().count().checked_sub(own.chars().count());

    match before {
        Some(offset) if offset > 0 && held.ends_with(&own) => {
            held.chars().nth(offset - 1).is_some_and(|character| !character.is_whitespace())
        },
        _ => false,
    }
}

/// **A heading's own words, as an identifier** — lower case, letters and figures only.
fn slug_of(title: &str) -> String {
    title
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(|character| character.to_lowercase())
        .collect()
}

/// **One chapter, read once: every heading is named, and every heading has an id.**
///
/// **The test is here and not in the routes, and the measurement is why.** `syntax::heading` already carries
/// [`headings::is_a_name`], and that alone took **14 → 3**: three lines still arrived as headings, each one a title
/// fused with the prose beside it by a route that writes the mark and the text together. So the rule is read on the
/// finished chapter — what the reader receives — and no route can carry a line past it.
///
/// **A repeated name inside one chapter repeats the id**, and the first of them takes the link — the same reading
/// [`contents::same_words`] takes of a duplicate chapter name, and the measurement is that the carried book holds
/// **1 268** headings over **31** chapters, so the id is the chapter's number plus the words and nothing else.
fn anchored_headings(chunk: &Chunk, form: Form) -> Chunk {
    let digits = chapter_digits(&chunk.name);

    if digits.is_empty() {
        return chunk.clone();
    }

    // **The chapter's own title is the first heading, and the assembly anchors that one** — so every heading after
    // it carries an id, **at every level**. The measurement is why the level is not the gate: the front matter prints
    // two further titles at level one, `SCIENCE OF EVERYDAY THINGS VOLUME 2 Real-Life physics` and `INTRODUCTION`, and
    // the contents entry for *Introduction* had nowhere to arrive because level one carried no id at all. Over the
    // whole book there are **2** such titles and both are the front matter's.
    let own: Option<usize> = chunk.content.lines().position(|line| syntax::level_of(line.trim_start()) == Some(1));

    let lines: Vec<String> = chunk
        .content
        .lines()
        .enumerate()
        .flat_map(|(index, line)| {
            let trimmed = line.trim_start();

            match syntax::level_of(trimmed) {
                // **Every heading takes the test**, and the test runs at every level: the last of the **14** is a line
                // at level **1** inside a chapter's body, which the assembly re-levels into the book, so a pass that
                // stopped at level two let it through.
                Some(_) => {
                    let title = normalize_title(syntax::strip_marks(trimmed, form));

                    // **A line that is not a name keeps its words and loses its mark**, because the tie-break is
                    // accuracy for the reader and the page put the words there.
                    if !headings::is_a_name(&title) {
                        return vec![title];
                    }

                    // **The chapter's own name is printed once, in the page's display setting**, and the second copy
                    // is not content: page 201 prints `Structure of` beside `S T R U C T U R E O F M AT T E R`, so the
                    // second half arrives as `MatterSTRUCTURE OF MATTER` — four words, which passes the name test, and
                    // a line the reader reads under the chapter that already carries the name. Taking the mark off
                    // alone was measured and is not enough: the fragment still printed as prose. The test is the
                    // letters — where a heading's own letters end with the chapter's, it is that name in the display
                    // setting, and the name is already on the chapter's own heading.
                    if repeats_the_chapter(&title, &chunk.title) {
                        return vec![];
                    }

                    if own == Some(index) || title.trim().is_empty() {
                        vec![line.to_string()]
                    } else {
                        vec![format!("[[chapter-{digits}-{}]]", slug_of(&title)), line.to_string()]
                    }
                },
                _ => vec![line.to_string()],
            }
        })
        .collect();

    Chunk { content: syntax::terminated(&lines.join("\n")), ..chunk.clone() }
}

/// **Every place an entry can arrive: the chapters and every heading inside them.**
///
/// The chapter comes before its own headings, so an entry naming a chapter still links to the chapter and not to a
/// heading of the same name inside it — the order the match reads is the order the book prints them.
///
/// **A line that is not a name carries no target**, because the same test that took its mark off also took the id off
/// it: an entry linking to a line the book prints as prose would arrive at nothing.
fn targets_of(chunks: &[Chunk], form: Form) -> Vec<contents::Target> {
    let mut targets: Vec<contents::Target> = Vec::new();

    for chunk in chunks {
        let digits = chapter_digits(&chunk.name);

        if digits.is_empty() {
            continue;
        }

        // **The chapter carries the page the book prints there**, and that is what breaks a tie between two chapters
        // of one name: the carried book prints *Thermodynamics* at **181-202** and at **216-235**, and the contents
        // entry for **216** reached the first by order alone.
        targets.push(contents::Target {
            anchor: format!("chapter-{digits}"),
            name: normalize_title(&chunk.title),
            printed_start: chunk.printed_start.clone(),
        });

        // **The same set the chapter carries ids for**, and the chapter's own title is excluded because the line
        // above carries it: a second target for the same heading would let an entry arrive at either one.
        let own: Option<usize> = chunk.content.lines().position(|line| syntax::level_of(line.trim_start()) == Some(1));

        for (index, line) in chunk.content.lines().enumerate() {
            let trimmed = line.trim_start();

            if syntax::level_of(trimmed).is_some() && own != Some(index) {
                let title = normalize_title(syntax::strip_marks(trimmed, form));

                if !title.trim().is_empty()
                    && headings::is_a_name(&title)
                    && !repeats_the_chapter(&title, &chunk.title)
                {
                    // **A heading inside a chapter carries no page of its own**, because the chapter's folio is the
                    // page the chapter *opens* on and this heading prints a later one — so the tie-break reads chapter
                    // names and every heading keeps the reading it had.
                    targets.push(contents::Target {
                        anchor: format!("chapter-{digits}-{}", slug_of(&title)),
                        name: title,
                        printed_start: None,
                    });
                }
            }
        }
    }

    targets
}

/// **The leading headings that repeat the chapter's own title are dropped** (task `00352`).
///
/// The scan starts at the chapter's own title heading and walks forward while what it finds says the same
/// words, so a chapter whose page prints its own name as a display line keeps **one** heading and not two.
/// The test is the words and not the case or the marks — `General Concepts` against `GENERAL CONCEPTS` — which
/// is [`super::contents::same_words`]'s reading of the same question, and it is why the assembled book stopped
/// showing the title twice.
///
/// **It stops at the first heading that says something else**, and at the first prose, so a repeated
/// sub-heading deeper in the chapter is not touched: the reader's rule preserves the chapter's own names and
/// this removes only the copy that repeats the one above it.
fn drop_repeated_leading_heading(content: &str, title: &str) -> String {
    let words = |text: &str| text.split_whitespace().map(|word| word.to_lowercase()).collect::<Vec<String>>();
    let target = words(title);

    if target.is_empty() {
        return content.to_string();
    }

    let lines: Vec<&str> = content.lines().collect();
    let Some(start) = lines.iter().position(|line| syntax::heading_title(line.trim_start()).is_some()) else {
        return content.to_string();
    };

    let mut drop: Vec<usize> = Vec::new();

    for (index, line) in lines.iter().enumerate().skip(start + 1) {
        let trimmed = line.trim_start();

        // A blank, a comment or the part line carries no heading and does not end the scan.
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("<!--") {
            continue;
        }
        if syntax::is_emphasis(trimmed) {
            continue;
        }

        if syntax::heading_title(trimmed).is_some_and(|text| words(text.trim()) == target) {
            drop.push(index);
            // The blank under it goes with it, so the chapter does not open on two blank lines.
            if lines.get(index + 1).is_some_and(|following| following.trim().is_empty()) {
                drop.push(index + 1);
            }
            continue;
        }

        break;
    }

    if drop.is_empty() {
        return content.to_string();
    }

    let kept: Vec<&str> = lines
        .iter()
        .enumerate()
        .filter(|(index, _)| !drop.contains(index))
        .map(|(_, line)| *line)
        .collect();

    // **The file's own ending is kept** (task `00352`), the way `contents::linked` keeps it: a chunk that ended
    // on a newline still ends on one, so the drop moves no blank line into the chapter's tail.
    if content.ends_with('\n') {
        format!("{}\n", kept.join("\n"))
    } else {
        kept.join("\n")
    }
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
    // **A heading that repeats the entry's own name is not written into the line** (the reader, 2026-12-20:
    // *"I still see 'Front matter' you did not fix that one?"*). The line is the book's headings joined, and the
    // reader's rule 1 puts the book's sub-titles in the chunk and the pipeline's title in the metadata — so a heading
    // standing where the name already is says the name twice. Measured on the carried book: the front entry's own
    // outline carries `Front matter` first among **4** headings, and the line printed it beside the heading it
    // repeated. The bar is on the position of the repetition and not on which leg named it, so it holds on every book.
    let title = normalize_title(&entry.title);
    let headings: Vec<String> = entry
        .outline_headings
        .iter()
        .map(|heading| normalize_title(heading))
        .filter(|heading| !heading.is_empty() && *heading != title)
        .collect();

    // **The outline's own headings, written only where they say something the title does not** (task `00339`,
    // the reader, 2026-12-18: *"In chapter 7 friction title mentioned 3 times!"* / *"In chapter 9 the same 3
    // repeated words."*). The line is the outline's headings joined, and on an entry the outline carries one
    // heading — the chapter's own name — that line **is** the title written a second time. Measured over the
    // carried copy: **6 of 31** chapters print their own name again in the first **12** lines and **4** of the 6
    // are this line (`00003`, `00004`, `00013`, `00023`), each at line **3** under the chapter's own head at
    // line **1**. **The front matter joins that list** (the reader, 2026-12-20): its outline carries `Front matter`
    // first among four headings, so the line named the entry twice and the earlier reading — *"the line names the
    // pages inside it, which the title does not"* — was measured against a line that no longer exists.
    (!headings.is_empty()).then(|| headings.join(" · "))
}

/// **A chapter's own type ladder**, read once over its pages (`crates/chunk/src/levels.rs`, task `00367`).
///
/// The depth a heading takes was a two-way test — the chapter's name or not — measured over the carried book as
/// **25** and **29** top-level headings on two chapters whose own pages print three heading sizes. The ladder is
/// the same fact read off the pages: the body size the most of the chapter's text is set at, and the sizes that
/// repeat across its pages, which is what tells a section head from the chapter's own title.
///
/// **Empty where no page carries text**, and then the writer keeps its own two-way test rather than ranking every
/// line at the top — an empty ladder is the honest reading of a page with no type to read.
#[derive(Debug, Clone, PartialEq)]
pub struct Ladder {
    pub body: f64,
    pub ranks: levels::Ranks,
    /// The size the chapter's own title is set at, read off its opening page — `None` where no page carries type.
    pub title: Option<f64>,
    /// Whether the chapter's pages carry a readable type scale (task `00410`). `false` on a scanned page whose
    /// optical reading scatters over a hundred sizes and on a page with no text at all — `levels::scaled` over
    /// `SCALE_LIMIT`.
    pub scaled: bool,
}

impl Ladder {
    /// **The ladder a chapter's pages print.**
    #[must_use]
    pub fn of(pages: &[&extract::PageText]) -> Self {
        // **One entry per page, and the measurement is why** (task `00367`). `levels::recurring` counts a size once
        // *per page*, so a size printed on more than one page is a section head — and a chapter collapsed into a
        // single slice is one page, where no size can recur. Measured: the re-cut left **226** line-block lines and
        // the wrapped title still read `|The Cannonball or the`, because the ladder came back empty and the depth
        // fell to the two-way test on every page of the book.
        let measured: Vec<Vec<levels::Line>> = pages.iter().map(|page| levels::lines_of(page)).collect();
        let per_page: Vec<&[levels::Line]> = measured.iter().map(Vec::as_slice).collect();

        let body = levels::body_size(measured.iter().flat_map(|page| page.iter()));
        let ranks = levels::ladder(&per_page, body);
        let title = levels::title_size(&per_page);
        let scaled = levels::scaled(&per_page);

        Self { body, ranks, title, scaled }
    }

    /// **Whether the pages carry type to read off** — the gate the writer branches on.
    #[must_use]
    pub fn measured(&self) -> bool {
        !self.ranks.is_empty()
    }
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
pub fn blocks_of(page: &extract::PageText, furniture: &Furniture, words: &seam::Words, roots: &crate::roots::Roots, form: Form, ladder: &Ladder) -> Vec<String> {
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

    // **The page's displayed equations leave the prose and are written as their own block** (task `00372`, step 2).
    // The fragments **are** the equation, so the block replaces them and does not sit beside them — measured on the
    // reader's own chapter, `00004_Density and Volume`: page 27 prints `M • D`, `t`, `2` between two clauses, and the
    // edition wrote it once absent (*"it would be expressed as —clearly, a much more complicated formula than that of
    // mass!"*) and once fused into the sentence under it (*"…and is M ^•^ D t 2 convertible with energy"*). **The words
    // are the same words**, so keeping both prints the equation twice and leaves it split.
    //
    // **The test is the region's own lines**, collapsed the same way on both sides, and the measurement is that page
    // 27's box carries exactly the three lines the page's text prints. `inline_formula` is not read, for the reason
    // [`regions::MATHEMATICS_LABELS`] gives — its two regions on that page carry `l, t,` and `m,`, pieces of one
    // sentence, and promoting them would cut the prose at commas.
    let equations = regions::mathematics(page);
    let equation_lines: HashSet<&str> = equations.iter().flatten().map(String::as_str).collect();
    let kept: Vec<&str> = kept
        .into_iter()
        .filter(|line| {
            let collapsed = regions::collapse(line);
            !equation_lines.contains(collapsed.as_str())
        })
        .collect();

    // **A column carries its own title, and the title is the lines printed above the body** (task
    // `00321`). `classify` reads lines and cannot see the page's left edges, so the column route passes
    // `head` and the two lines that print at the running head's edge — `Frame of` / `Reference`,
    // `Conservation` / `Laws` — are the title's first half and its completion, one heading rather than a
    // heading promoted over prose that is not a title.
    let head = page.columns.len() >= 2;
    // **The panel is lifted off the prose line it was printed against** (the reader, 2026-12-24: *"After the
    // paragraph"*), so the body's prose closes where it ends and the entry is read as the entry the page printed.
    // The two halves are slices of the page's own line, so no word is re-flowed and none is invented.
    let references: Vec<&str> = kept
        .iter()
        .copied()
        .flat_map(|line| match headings::lifts_a_definition_off(line) {
            Some((prose, entry)) => vec![prose, entry],
            None => vec![line],
        })
        .collect();

    // **The page's own text is the reading, and the column count is the flag** (task `00321`, `00319`).
    // `extract::engine::columns` groups the page's *span* lines — `read::span_lines` reconstructs a line
    // from character baselines and splits it on every size or bold change, so a page carries **109** of
    // them against the **68** lines `FPDFText_GetBoundedText` prints — and reading those instead of the
    // page's text put the word back together badly: `…real val` and `ues. Though the value…` are one printed
    // line on the page and two span lines underneath it, so `split_word` refuses the pair by length and the
    // join takes a space. Measured over the same **357** chunks, `a paragraph ends on a word,
    // mid-sentence` went **72 → 165**. So the columns are the fact that tells `classify` the page carries a
    // title split across its lines, and `page.text` stays the page's own reading of itself.
    // **The page's own type is the fact that decides which lines are read as elements** (task `00410`, the reader,
    // 2026-12-26: *"size, alone, body underneath — and keep case only as a fallback for pages with no usable size"*).
    // `ladder.scaled` is the gate — `levels::scaled` over `SCALE_LIMIT = 6` — measured at a median of **1.0** distinct
    // sizes on *A Selection of Poetry by Rumi* with **33** of **33** pages inside the limit and **36.0** / **37.0** on
    // the two scanned Britannica volumes with **none** of their **120** pages inside it, so a chapter with a readable
    // type leads with the page's fact and a chapter without one keeps the case reading. The sizes come off the page's
    // own runs and not off its text, for the reason recorded above: `…real val` and `ues.` are one printed line and two
    // span lines underneath it.
    let scale = if std::env::var("CRUNCHER_TYPE_FORCE").is_ok() {
        crate::typography::Scale::case_only()
    } else {
        crate::typography::Scale::of(&references, &page.spans, ladder.scaled, ladder.body)
    };

    // **The page's own edge decides whether a line is an entry** (task `00410`, step 5, [`crate::panels`]). The
    // definition arm reads capitals and a colon, which is a mark on a line, and the key-terms panel is printed in the
    // page's columns — so the edge is the fact and the letters were standing in for it.
    // **The lines are placed in the edges by their own text**, for the reason `columns::column_breaks` gives: the block
    // is not a slice of the page, because the furniture and the equations were taken out of it before it arrived. A
    // page the cut carries no edges for answers nothing, and the letters stand.
    let printed: Vec<&str> = page.text.lines().collect();

    let panels = if std::env::var("CRUNCHER_PANELS_FORCE").is_ok() {
        crate::panels::Panels::case_only()
    } else {
        crate::panels::Panels::of(&references, &printed, &page.edges)
    };

    // **The page's own line carries both halves of a split** (task `00410`, step 5, [`crate::halves`]). The seam's case
    // and length bounds were character tests, and the page's line is the fact the reader took them out for.
    let halves = if std::env::var("CRUNCHER_HALVES_FORCE").is_ok() {
        crate::halves::Halves::case_only()
    } else {
        crate::halves::Halves::of(&printed)
    };

    let mut blocks: Vec<String> =
        headings::classify_with(&references, head, &titles, words, &scale, &panels, &halves)
            .into_iter()
            .flat_map(|block| match block {
                headings::Block::Heading(title) => {
                    // **A heading is a name, and a line that is not one stays prose** (the reader's review,
                    // 2026-12-20). The test runs **here** and not in the arms above, because the arms are how a page's
                    // lines were read and the name is what the reader receives: one test at the write covers every arm,
                    // so no route can promote a caption, a paragraph or a definition cut off at the page's edge.
                    // Measured over the assembled edition: **14** of **1 278** headings fail it and every one of the
                    // **14** is such a line, while **0** of the other **1 264** does.
                    //
                    // **The words are kept, and the heading is dropped** — the tie-break is accuracy for the reader, so
                    // a line that is not a title is written where it was read from rather than removed.
                    //
                    // **A line the page set above its body is read by the page's own fact** (task `00410`): where the
                    // chapter carries a scale, the write reads it the same way the classification did, so a heading the
                    // promotion pass took back on the page's size is not lost again here.
                    if !headings::is_a_name(&title)
                        && !headings::is_a_long_title(&title)
                        && !scale.carries(&title)
                    {
                        return prose_blocks(page, &[title], words, roots, form, ladder);
                    }

                let normalized = normalize_title(&title);
                // **The depth comes off the chapter's own pages where they carry type to read**, and the two-way test
                // stands where they do not — a scan has no sizes to rank, and inventing a depth for it would rank
                // every heading on the page at the top.
                let two_way = if chapters.iter().any(|chapter| chapter == &normalized) { 1 } else { 2 };
                let depth = if ladder.measured() {
                    levels::depth(page, &normalized, ladder.body, &ladder.ranks, ladder.title).unwrap_or(two_way)
                } else {
                    two_way
                };

                // **A heading the page sets inside its own prose takes level three** (`00336`, leg D, the reader's
                // own rule: *"the level comes from where the title sits in the book"*). The page's type is the fact
                // and [`spans::run_in_head`] reads it, so a run-in is moved and a display title — which is not
                // smaller than its own line — keeps the depth above. **Only where the page carries sizes to read**,
                // for the reason `two_way` gives: a scan has no sizes, and inventing a depth for one would rank
                // every heading on the page at the top.
                let depth = if ladder.measured() {
                    spans::run_in_depth(&page.spans, &normalized, ladder.body).unwrap_or(depth)
                } else {
                    depth
                };

                vec![syntax::heading(form, depth, &normalized)]
            }
            // **A term the page defines is written as the description list the standard prescribes** (task `00399`,
            // the reader: *"they are physics definitions such that Name of Term: Scientific explanation of physics
            // term"*), and **not as a heading**. The test is [`headings::is_a_definition`] and it ran in `classify`,
            // so no route promotes a definition; this arm is where the mark is written, on the same reasoning the
            // heading arm above gives — the arms are how a line was read and the mark is what the reader receives.
            //
            // **The measured class is 459 of 1 348** headings on *Science of Everyday Things*, Volume 2, so **889**
            // real headings stay headings and the two heaviest chapters are *Thermodynamics* and *Thermal
            // Expansion*, where the book's key-terms apparatus sits.
            headings::Block::Definition { term, explanation } => vec![syntax::definition(&term, &explanation)],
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
                    prose_blocks(page, &lines, words, roots, form, ladder)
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
                            contents::Run::Body(body) => prose_blocks(page, &body, words, roots, form, ladder),
                        })
                        .collect::<Vec<String>>()
                }
            }
        })
        .collect();

    // **The equations are written after the page's own blocks, and that is where the page prints them**
    // (task `00372`, step 3). Holding a position inside the page's read would need the lines split at the equation
    // and each half classified on its own, which duplicates the read below — and the measurement says the split is
    // not needed: page 27 prints the equation **last**, and page 28 opens with the sentence's tail, *"convertible
    // with energy."* So the block at the end of the page's blocks is the page's own order, and the sentence is cut
    // by the book's page break and not by this leg. **The words stay** — measured on the re-cut, every one of them.
    //
    // **One region is one block**, so two equations on a page stay apart, and **the lines stay apart inside it** —
    // page 183's second equation arrives as six fragments and joining them would write one line the page does not
    // print. `crates/publish` reads the mark: `adoc.rs` takes `[stem]` over a delimited block and `lib.rs` turns the
    // span into MathML.
    for equation in &equations {
        blocks.push(syntax::equation(form, &equation.join("\n")));
    }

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
/// **Where a block of lines sits in the page's own text**, so the page's left edges can be read against it.
///
/// **The first line's own position, and zero when it cannot be found.** The block is a contiguous run of the page's
/// lines — `headings::classify` takes the headings off the front and the rest are the prose — so the first line locates
/// the whole block. **A line that is not found gives zero**, which is the honest reading: the page's opening edge, and
/// the caller's bound then decides whether the rule runs at all.
fn block_offset(text: &str, lines: &[&str]) -> usize {
    let Some(opening) = lines.first() else { return 0 };

    let taken = opening.trim();
    if taken.is_empty() {
        return 0;
    }

    text.lines().position(|line| line.trim() == taken).unwrap_or(0)
}

// **Where the page's own lines cross from one column into the next** (task `00319`, wired, then re-cut by `00384`).
//
// The rule was written and never reached the cut: `prose::paragraphs` passed `&[]` for the breaks, so every page
// read as one column and two columns printed side by side were read **across**. The crossings are now read once, on
// the whole block, in `prose_blocks` — [`columns::edge_breaks`] where the page's own geometry arrives and
// [`columns::read_down`] where it does not — and a stretch of the block is read against the seams that fall inside
// it by [`columns::seams_within`].
//
// **The edges arrive empty on most pages**, because `bounded_edges` refuses the reading whenever the band count and
// the printed line count part company — measured over the four books the line geometry lines up with the printed
// text on **19 of 365** pages of *Science of Everyday Things* and **4 of 100** of the encyclopedia's first hundred,
// and a page carrying two columns on one baseline always parts them. So the geometry runs first and the columns run
// where it finds nothing.

fn prose_blocks(page: &extract::PageText, lines: &[String], words: &seam::Words, roots: &crate::roots::Roots, form: Form, ladder: &Ladder) -> Vec<String> {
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
    // **The seam a styled run leaves is joined out, and not left for a later leg** (task `00367`,
    // `crates/chunk/src/marks.rs`). The text reader splits one emphasis at every size or weight change, so an
    // emphasis starting inside a word arrives as two runs and the mark between them is left standing: `Reprod__uced`,
    // `W__inters.`, `Aeron__autics`. Measured over the assembled edition, **68** of them on *Science of Everyday
    // Things* and **1** on *Who Really Rules the World*, every one inside a word — and the repair is arithmetic on
    // the characters, the same on every line, so the model is never asked for it.
    //
    // **It runs after the marks are written**, because the seam is what the writing leaves: the page sets one
    // slanted phrase, the splitter emits a run per change, and [`spans::marked_line`] closes one mark and opens the
    // next on the same character pair.
    let marked: Vec<String> = marked.into_iter().map(|line| crate::marks::join_line(&line).0).collect();

    // **The word the text reader fused is written the way the book prints it** (tasks `00319`, `00320`,
    // [`crate::roots`]). The atlas hands back `AnatomyExecutive` and the physics book hands back `onethird`, and
    // both are the page's own text rather than anything the cut did: *Netter's Atlas*, page 18 carries the join at
    // **9.0 points** against a line whose letter advances run **4.5 to 13.5**, so no gap is left to read. The
    // repair is the book's own vocabulary — the hyphen it prints elsewhere comes back, and two words it prints are
    // split at the seam the token shows — and a reference line is left alone, because a reference prints its own
    // tokens with no spaces of its own.
    let marked: Vec<String> = marked.into_iter().map(|line| crate::roots::split_line(&line, roots)).collect();

    // **The page whose columns were read off a shared baseline is the page this runs on** (task `00384`). The
    // engine carries which reading answered — `page.baseline_columns` — and the cut acts on those pages alone:
    // measured over the four books they are **54 of 605** (poetry **1**, physics **19**, Icke **7**, the
    // encyclopedia's first hundred **27**), and read down on **every** page the prose books moved by **+87 words**
    // across **21** chapters with the columns landing in the wrong block.
    //
    // **The line the page prints as two is written as two.** Page 14 of *A Selection of Poetry by Rumi* prints
    // `What is the mi'raj` at x **130.5** and `mi'raj according to Islamic tradition` at x **269.2** on one baseline,
    // **138.7 pt** apart, with the footnote **12** between them, and the text layer hands back all three as one
    // line — so both column readings match neither half and the edition carries the two columns as one sentence.
    // **The page's own columns carry the fact**, and [`columns::split_columns`] reads the split off them, run
    // **after the marks are written** so the footnote stays on the column it marks.
    let kept: Vec<&str> = marked.iter().map(String::as_str).collect();
    let carried: Vec<String> = if page.baseline_columns {
        columns::split_columns(&kept, &page.columns)
    } else {
        kept.iter().map(|line| (*line).to_string()).collect()
    };
    let references: Vec<&str> = carried.iter().map(String::as_str).collect();

    // **The page's columns are read down, and not across.** A page printed in two columns arrives interleaved by
    // baseline, so the stream's order is left, right, left, right and every reader downstream joins the wrong ends —
    // page 14 of *A Selection of Poetry by Rumi* carries both columns inside one block even after the fused line is
    // split. [`columns::read_down`] orders the lines instead, and a break lands at every hand-over. **The page's own
    // geometry runs first**, for the reason `column_crossings` gave: where the edges arrive, the measured reading
    // stands and the order is the page's.
    // **The page's columns are read where the geometry arrives on no page** (task `00385`). `bounded_edges` refuses
    // the geometry reading whenever the band count and the printed line count part company, so it arrives on **4 of
    // 100** pages of the encyclopedia's first hundred — and the frequency reading returns columns on **97**. The
    // columns were therefore read and never used: [`columns::column_breaks`] had no call site outside its own tests,
    // which is the same shape `00319`'s `edge_breaks` was in before `163c72023` wired it. Measured: the paragrapher
    // joined a whole two-column page into one paragraph, **22 437 characters** on one line.
    let text_lines: Vec<&str> = page.text.lines().collect();
    let found = if page.edges.is_empty() {
        columns::column_breaks(&references, &page.columns)
    } else {
        columns::edge_breaks(&references, &text_lines, &page.edges)
    };
    let geometry: Vec<usize> = columns::breaks_closing_a_word(&found, &references, words);

    // **The reading runs where the page printed two columns on one line** — the fact the split above read off the
    // page's own columns. [`columns::read_down`] narrows it further and refuses a page whose lines its columns do
    // not all carry. Measured: read down on every baseline page the prose books moved **+87 words** across **21**
    // chapters with the columns spliced mid-word; run where the split landed and every line is carried, the four
    // books move **+5 words** over **381 pages** and every one of them is a heading mark or a chapter anchor.
    let fused = carried.len() != kept.len();

    let read: Option<(Vec<String>, Vec<usize>)> = if geometry.is_empty() && fused {
        columns::read_down(&references, &page.columns)
    } else {
        None
    };

    let ordered: Vec<String> = read
        .clone()
        .map_or_else(|| references.iter().map(|line| (*line).to_string()).collect(), |(lines, _)| lines);
    let references: Vec<&str> = ordered.iter().map(String::as_str).collect();
    let seams: Vec<usize> = read.map_or_else(|| geometry, |(_, seams)| seams);

    let fragments: &[String] = if page.columns.is_empty() { &page.indents } else { &[] };

    // **A run of printed lines that is not prose stays a run of lines** (task `00367`, the reader: *"the
    // frontmatter adoc file should be processed by the model to re-format it to look like a proper ebook would"*).
    // The title page prints four lines and the paragrapher joined them into one sentence; the same shape is the
    // imprint, the copyright block, the printer's key and the advisory board's name over its appointment. The
    // paragrapher is run over the prose **between** the runs and the runs are written as lines, in the order the
    // page prints them.
    // **The page's own type carries the test**, for the reason `lines::is_typed` gives: the title page prints its
    // three lines in sentence case above the body, and a case-only test found fewer than two of them and fused the
    // whole front matter into one paragraph. The sizes come from the page's own spans, aligned the way the marked
    // line below is already aligned.
    let sizes: Vec<f64> = if page.spans.is_empty() {
        vec![0.0; references.len()]
    } else {
        spans::aligned(&references, &page.spans)
            .iter()
            .map(|runs| runs.iter().map(|span| span.size).fold(0.0, f64::max))
            .collect()
    };
    let measured: Vec<levels::Line> = references
        .iter()
        .zip(&sizes)
        .map(|(line, size)| levels::Line { size: *size, chars: line.chars().count() })
        .collect();
    // **The body is the chapter's, and not the page's** (task `00374`). A cover page carries eight lines and the
    // imprint is the most text on it, so the page's own measure reads the body as **12.0** — the size of the two
    // lines below the imprint — and every line of the imprint then fails the display test, because it is set at or
    // below a body that is not the body. The chapter prints its body at **10.0** and says so on every page, so the
    // chapter's own measure is the fact and the page's is an artefact of a page with no body text on it.
    let body = if ladder.measured() { ladder.body } else { levels::body_size(measured.iter()) };
    let mut groups = lines::runs_typed(&references, &sizes, body);

    // **The lines the page sets apart stay apart** (task `00382`, the reader's cycle step 6). A run of display type is
    // one kind of run the page holds apart; centred verse is another and carries no display type at all — measured on
    // *A Selection of Poetry by Rumi*, **42%** of the book's lines sit in a run whose left edges move, against **5%**
    // on the two prose books. The page's own edges decide it, and a run already claimed by the type rule is left to it
    // so a title is still written as a title (`chunk.rs:1106`).
    // **The edges are the page's, and the lines are a block inside them** (task `00382`). `page.edges` carries one
    // left edge per line of `page.text`, and the lines this cut reads are the page's prose block — `headings::classify`
    // has already taken the headings off — so a run has to be shifted by the block's own offset before it is read.
    // Measured: a page whose edges run to **33** cut **30** lines, and reading the run at its page index panicked on
    // `references[*start..*end]`. **A block that cannot be located is left to the paragrapher**, for the reason the
    // other located readings give: the rule would be acting on an edge that belongs to a different line.
    let offset = block_offset(&page.text, &references);
    let held: Vec<(usize, usize)> = if offset + references.len() <= page.edges.len() {
        lines::runs_set_apart(&page.edges[offset..offset + references.len()])
            .into_iter()
            .filter(|(start, end)| *end <= references.len() && start < end)
            .filter(|(start, end)| !groups.iter().any(|(taken_start, taken_end)| *start < *taken_end && *taken_start < *end))
            .collect()
    } else {
        Vec::new()
    };

    groups.extend(held);
    groups.sort();
    let mut paragraphs = if groups.is_empty() {
        // **The page decides inside the page on the ungrouped path as well** (the reader, 2026-12-24: *"Let the page
        // decide, inside the page too"*). The grouped path below ends on a join run over the page's own indents; this
        // path ended on the split's own join, which on a two-column page runs with `fragments` emptied — measured:
        // `PAGE 110 indents=9 columns=2` and the pair `…the fearsome` / `B-2 “Stealth”` reached the join as
        // `fragments=0 continuation=false`, and **the page-level join never ran for page 110 at all**, because it
        // lives inside the grouped branch and this page carries no groups. So the reader's 14.3 was
        // refused on a capital with the page's nine indents never asked. The pass runs only where the split had no
        // evidence of its own, so a page whose fragments are the page's indents is not joined twice.
        let split = prose::paragraphs_split(&references, fragments, words, &seams);
        if fragments.is_empty() {
            prose::join_across_breaks(split, &page.indents)
        } else {
            split
        }
    } else {
        let mut written: Vec<String> = Vec::new();
        let mut between: Vec<&str> = Vec::new();
        let mut cursor = 0;

        for (start, end) in &groups {
            between.extend_from_slice(&references[cursor..*start]);
            if !between.is_empty() {
                // The page's own indents belong to the **first** prose run, which is where a paragraph boundary
                // can be read; a run later in the page has none of the page's opening to carry.
                let opening = std::mem::take(&mut between);
                written.extend(prose::paragraphs_split(
                    &opening,
                    if cursor == 0 { fragments } else { &[] },
                    words,
                    &columns::seams_within(&seams, cursor, opening.len())
                ));
            }

            let group: Vec<String> = references[*start..*end].iter().map(|line| (*line).to_string()).collect();
            // **A run set at a size the chapter's own ladder carries is one title, not a row** (task `00367`, the
            // reader's review: *"I see | before the titles which is not a syntax for headings in adoc right?"*). The
            // book prints a title at about forty characters a line, so one title arrives as three physical lines, and
            // the run below wrote each as a row of a line block. The size decides: a size the chapter prints on more
            // than one page is a section head, and a size it prints once is its title — both are headings, and only a
            // size off the ladder is display type that stays a run of lines.
            // **Measured over the assembled edition: 95 runs**, 74 of two lines and 18 of three, and the wrapped title
            // is the majority of them. The one known casualty is the front matter's staff credits, which are set at
            // 12.0 and so read as a heading rather than a list — one run of 95.
            let size = sizes[*start..*end].iter().copied().fold(0.0, f64::max);
            // **The run is read before it is written** (task `00389`). The page holds a run apart and
            // `lines::MINIMUM` is **2**, so every run arrived with a line block on every row and nothing asked what
            // the rows said: measured over the four assembled books, **1 077** marked rows in **111** runs, and only
            // Rumi's **623** are verse — the encyclopedia's **12** are OCR noise and maths, Icke's **440** are
            // cover-page fragments and the physics book's **2** are a chapter title. `verse::is_verse` reads the run
            // on the reader's two signals, and the mark **stays** on the runs that are not verse, on the reader's
            // ruling of 2026-12-22; the reading decides the **form** and not whether the lines are held.
            let words_in_run: Vec<&str> = group.iter().map(String::as_str).collect();
            if std::env::var_os("DATA_CRUNCHER_VERSE_REPORT").is_some() {
                let taken: Vec<&str> = words_in_run.iter().map(|line| line.trim()).filter(|line| !line.is_empty()).collect();
                let longest = taken.iter().map(|line| line.chars().count()).max().unwrap_or(0);
                let closed = taken.iter().filter(|line| verse::ends_on_a_terminal(line)).count();
                let display = taken.iter().filter(|line| lines::is_display(line)).count();
                eprintln!(
                    "VERSE\tlines={}\tlongest={}\tclosed={}\tdisplay={}\tverse={}\tsample={}",
                    taken.len(),
                    longest,
                    closed,
                    display,
                    verse::is_verse(&words_in_run),
                    taken.iter().take(3).map(|line| line.chars().take(48).collect::<String>()).collect::<Vec<_>>().join(" / ")
                );
            }
            // **A run whose every line is display type is one title the page wrapped** (task `00387`, the reader's
            // own defect: *"some titles precede with `|`"*). The size above is off the chapter's ladder — a contents
            // entry and a cover page are set at a size the chapter prints once — so [`levels::level`] answers `None`
            // and the run fell to [`lines::block`], which writes `|` on every row. The case is read before the
            // verse and before the block, and the depth is the one the chapter's section heads take: **measured over
            // six books, 11 runs** answer it, **9** cover-page titles, the OCR encyclopedia's title page and the
            // physics book's contents entry, and **18** runs carrying a display line beside prose stay rows.
            match levels::level(size, ladder.body, &ladder.ranks, ladder.title) {
                Some(depth) => written.push(syntax::heading(form, depth, &normalize_title(&lines::join(&group)))),
                None if lines::is_a_title(&words_in_run) => {
                    written.push(syntax::heading(form, levels::SECTION_HEAD_LEVEL, &normalize_title(&lines::join(&group))))
                }
                None if verse::is_verse(&words_in_run) => written.push(lines::verse_block(form, &group)),
                // **One thing the page wrapped is one line, and not a list** (task `00373`). The reader's own
                // case: a caption's opening printed over three lines arrived with the second half marked as rows,
                // so one sentence was cut in two places. The mark's place is the fact — a run whose closed lines
                // are only its last is one thing wrapped, and one whose non-final lines close is separate items.
                None if lines::is_wrapped(&words_in_run) => written.push(lines::join(&group)),
                None => written.push(lines::block(form, &group)),
            }
            cursor = *end;
        }

        between.extend_from_slice(&references[cursor..]);
        if !between.is_empty() {
            written.extend(prose::paragraphs_split(&between, &[], words, &columns::seams_within(&seams, cursor, between.len())));
        }

        // **The hand-over between two columns is one sentence, and it is asked here** (task `00387`). Each stretch
        // above is cut by its own `paragraphs_split` call, so the join ran **inside** a column and never between
        // two of them — and the column hand-over is exactly where the book's sentence runs on. Measured on the
        // encyclopedia's first hundred pages after the re-cut: **410** breaks over six chapters, of which **248**
        // satisfy the join's own predicate. The runs written between the stretches are refused by their own marks
        // (`|` is a line block, `=` and `#` are headings), so the pass touches prose only.
        // **The page's own indents are the join's evidence, and they survive the column read** (the reader,
        // 2026-12-24: *"Let the page decide, inside the page too"*). `fragments` above is emptied when a page is read
        // in columns, because a column's fragments must not bound the other column's paragraphs — that is a question
        // about paragraph boundaries inside a segment. The join asks a different question, whether the block below a
        // break opens a paragraph, and the page's indents are already per column (`extract::engine::indents`,
        // task `00312`). Measured: `page 110` carries **9** fragments and `fragments=0` reached the join, so the
        // reader's 14.3 — *"…including the fearsome"* over *"B-2 “Stealth” bomber"* — was refused on a capital with
        // the page's own evidence thrown away.
        prose::join_across_breaks(written, &page.indents)
    };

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

    // **One phrase set in one style is one mark, and the join runs over the paragraph** (task `00374`). Inside
    // `marked_line` the rule already runs on a single printed line, but the pairs this book carries arrive from two
    // lines of the page — `_(Duomo/Corbis. Reproduced by_` on one and `permission.)_` on the next, each carrying one
    // mark — and the paragrapher joins them into a line that does carry the pair. Measured on the re-cut before the
    // move: **76** such pairs across **24** chapters, every one a title broken over a line of the page.
    paragraphs.iter_mut().for_each(|paragraph| *paragraph = spans::one_mark(paragraph));

    // **The runs are written whole**, for the reason `lines::blockify` gives: AsciiDoc joins consecutive rows into
    // one paragraph, so three separate rows of the title page would have rendered as one sentence.
    lines::blockify(&paragraphs, form)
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
        !syntax::is_heading(part) && !syntax::is_figure_furniture(part) && !syntax::is_emphasis(part)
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
            seam::split_word(&head_parts[at], next, true, words)
        } else {
            None
        };

        if let Some(joined) = one_word {
            head_parts[at] = joined;
            rest = opening.iter().skip(1).copied().collect();
        } else if seam::continues(&head_parts[at], next, None) {
            // **There is no page here to read, so the character tests decide** — the same reading `merge` takes,
            // and for the same reason: this is a chunk seam, and the page's answer belongs to a page seam. The
            // page's own geometry reaches the join at `chunk.rs`'s page loop and nowhere else.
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
            // **The heading takes the depth the source's own markup set it at** (`00338` step 4, carried by `00369`
            // criterion 1). Every section arrived at level 1 before this, so a tagged EPUB's `<h1>` over its `<h2>` was
            // written as one flat level and the book's own hierarchy was lost at the write — the last of the three
            // places it was dropped, the other two being `sections::group` and the HTML leg's own tag.
            //
            // **`0` is the level a source without a depth carries and it stays level one**, so a DOCX, a `.txt` and an
            // EPUB read as source-page groups are written exactly as they were: the reference carries no depth on any
            // of them, and this is an addition and not a change of behaviour for those sources.
            let depth = usize::try_from(section.level).ok().filter(|depth| *depth > 0).unwrap_or(1);
            let content = format!("{}\n\n{}", syntax::heading(form, depth, &section.title), section.content);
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
                    printed_start: None,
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
                extract::PageText { baseline_columns: false, n: 1, text: "Mass is conserved at rest.\nThe momentum of a system".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { baseline_columns: false, n: 2, text: "is the same before and after.\nCharge is conserved in an".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { baseline_columns: false, n: 3, text: "isolated system.\nThe energy is conserved.".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            ],
            outline: Vec::new(),
            sections: Vec::new(),
        };
        let entries = vec![
            StructureEntry { title: "First".to_string(), level: 1, start_page: 1, end_page: 1, page_range: "1-1".to_string(), outline_headings: Vec::new(), content: None, generated: false, front_matter: false },
            StructureEntry { title: "Second".to_string(), level: 1, start_page: 2, end_page: 2, page_range: "2-2".to_string(), outline_headings: Vec::new(), content: None, generated: false, front_matter: false },
            StructureEntry { title: "Third".to_string(), level: 1, start_page: 3, end_page: 3, page_range: "3-3".to_string(), outline_headings: Vec::new(), content: None, generated: false, front_matter: false },
        ];

        let chunks = for_paged(&document, &entries, &[], &[], crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty());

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
                extract::PageText { baseline_columns: false, n: 1, text: "Mass is conserved. The board closes with St. John's University runs on".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { baseline_columns: false, n: 2, text: "The part opens on its own pages.".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            ],
            outline: Vec::new(),
            sections: Vec::new(),
        };
        let entries = vec![
            StructureEntry { title: "Front matter".to_string(), level: 0, start_page: 1, end_page: 1, page_range: "1-1".to_string(), outline_headings: Vec::new(), content: None, generated: true, front_matter: true },
            StructureEntry { title: "The part opener".to_string(), level: 0, start_page: 2, end_page: 2, page_range: "2-2".to_string(), outline_headings: Vec::new(), content: None, generated: true, front_matter: false },
        ];

        let chunks = for_paged(&document, &entries, &[], &[], crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty());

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
                extract::PageText { baseline_columns: false, n: 1, text: "One".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { baseline_columns: false, n: 2, text: "Two".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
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
        let chunks = for_paged(&document, &entries, &[], &[], crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty());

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
                extract::PageText { baseline_columns: false, n: 1, text: "ELECTRIC CHARGE.\nThe conservation of both\n".to_string(), ocr: false, images: 0, folio: Some("30".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { baseline_columns: false, n: 2, text: "LINEAR MOMENTUM.\nMomentum is conserved\n".to_string(), ocr: false, images: 0, folio: Some("31".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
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
        let chunks = for_paged(&document, &entries, &[], &[], crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty());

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
        let page = extract::PageText { baseline_columns: false,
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

        let blocks = blocks_of(&page, &furniture, &words, &crate::roots::Roots::from(&[page.text.as_str()]), crate::syntax::Form::Markdown, &Ladder { body: 0.0, ranks: Vec::new(), title: None, scaled: false });

        assert_eq!(
            blocks.first().map(String::as_str),
            Some("## MOMENTUM"),
            "the page's own name is the heading and the page carries no columns: {blocks:?}"
        );
    }

    /// **The page's own columns break the prose where the geometry arrives on nothing** (task `00385`). `bounded_edges`
    /// refuses the geometry reading whenever the band count and the printed line count part company, so it arrives on
    /// **4 of 100** pages of the encyclopedia's first hundred while the frequency reading returns columns on **97** —
    /// so the columns were read and never used, and the paragrapher joined a whole two-column spread into one
    /// paragraph, **22 437 characters** on one line.
    #[test]
    fn the_pages_columns_break_the_prose_where_the_geometry_arrives_on_nothing() {
        let page = extract::PageText { baseline_columns: false,
            n: 1,
            text: "the porticoes were removed\nThe great mosques\nof the Ottoman empire\n".to_string(),
            ocr: false,
            images: 0,
            folio: None,
            indents: Vec::new(),
            columns: vec![
                vec!["the porticoes were removed".to_string()],
                vec!["The great mosques".to_string(), "of the Ottoman empire".to_string()],
            ],
            regions: Vec::new(),
            edges: Vec::new(),
            spans: Vec::new(),
        };
        let lines: Vec<String> = page
            .text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        let words = seam::Words::default();
        let roots = crate::roots::Roots::from(&[page.text.as_str()]);

        let blocks = prose_blocks(&page, &lines, &words, &roots, crate::syntax::Form::AsciiDoc, &Ladder { body: 0.0, ranks: Vec::new(), title: None, scaled: false });

        assert_eq!(
            blocks.len(),
            2,
            "the second column opens its own block rather than joining into the first: {blocks:?}"
        );
        assert_eq!(blocks[0], "the porticoes were removed", "{blocks:?}");
        assert!(
            blocks[1].contains("The great mosques"),
            "the second column's own lines stay in the second block: {blocks:?}"
        );
    }

    /// **The book's own sub-title, read by the model, is the heading over the paragraph it opens** (task
    /// `00322`, round 11). Page 19 prints `The Place of Physics in the` / `Sciences` on two lines and the
    /// model reads the box as `paragraph_title` at **0.944**, so the pair was fused into the paragraph below
    /// it by `join_lines` and the author's sub-title was carried in the prose.
    #[test]
    fn a_wrapped_sub_title_at_the_head_of_a_paragraph_is_promoted_through_the_page() {
        let page = extract::PageText { baseline_columns: false,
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

        let blocks = blocks_of(&page, &furniture, &words, &crate::roots::Roots::from(&[page.text.as_str()]), crate::syntax::Form::Markdown, &Ladder { body: 0.0, ranks: Vec::new(), title: None, scaled: false });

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
        let page = extract::PageText { baseline_columns: false,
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

        let blocks = blocks_of(&page, &furniture, &words, &crate::roots::Roots::from(&[page.text.as_str()]), crate::syntax::Form::Markdown, &Ladder { body: 0.0, ranks: Vec::new(), title: None, scaled: false });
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
        let page = extract::PageText { baseline_columns: false,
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

        let blocks = blocks_of(&page, &furniture, &words, &crate::roots::Roots::from(&[page.text.as_str()]), crate::syntax::Form::Markdown, &Ladder { body: 0.0, ranks: Vec::new(), title: None, scaled: false });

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
                extract::PageText { baseline_columns: false, n: 1, text: "One".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
                extract::PageText { baseline_columns: false, n: 2, text: "Table 2.12\nThe atria and ventricles.".to_string(), ocr: false, images: 1, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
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

        let chunks = for_paged(&document, &entries, &plates, &[], crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty());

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
             Picture (../figures/p00002-00.webp) — figure: Table 2.12\n\
             Description: [pending]"
        );

        // The same document with no catalogue — the parity jobs' and the sectioned leg's case. The page's text
        // is the **same**, so `Table 2.12` stays in the prose here: with no plate on the page there is no
        // picture for the caption to sit under, and `figures::caption_of` returns `None` rather than moving a
        // line that has nowhere to go.
        let bare = for_paged(&document, &entries, &[], &[], crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty());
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
            pages: vec![extract::PageText { baseline_columns: false, n: 1, text: "One".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }],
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

        let marked = for_paged(&document, &[group(true)], &[], &[], crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty());
        let read = for_paged(&document, &[group(false)], &[], &[], crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty());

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

    /// **The heading is written at the depth the source set it at, in both forms** (`00338` step 4, carried by
    /// `00369` criterion 1). Measured before the fix: every section arrived at level one, so an `<h1>` over its
    /// `<h2>` was written `#` and `#` and the book's own hierarchy was gone from the canonical edition.
    #[test]
    fn a_section_takes_the_depth_the_markup_set_it_at_in_both_forms() {
        let section = |level: i32| extract::Section {
            title: "Chapter One".to_string(),
            content: "The river charter.".to_string(),
            start_page: None,
            end_page: None,
            level,
            source_range: None,
            source_locations: Vec::new(),
        };
        let document = |sections: Vec<extract::Section>| extract::Extraction {
            format: ".epub".to_string(),
            paged: false,
            page_count: 0,
            pages: Vec::new(),
            outline: Vec::new(),
            sections,
        };
        let first_line = |level: i32, form: crate::syntax::Form| {
            for_sections(&document(vec![section(level)]), form)
                .first()
                .expect("a section yields a chunk")
                .content
                .lines()
                .next()
                .unwrap_or("")
                .to_string()
        };

        assert_eq!(first_line(2, crate::syntax::Form::AsciiDoc), "== Chapter One");
        assert_eq!(first_line(2, crate::syntax::Form::Markdown), "## Chapter One");
        assert_eq!(
            first_line(0, crate::syntax::Form::Markdown),
            "# Chapter One",
            "a source carrying no depth stays level one, exactly as it was before"
        );
        assert_eq!(
            first_line(-1, crate::syntax::Form::Markdown),
            "# Chapter One",
            "a negative level on the wire is not a depth"
        );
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
        // **The name is not written twice** (the reader, 2026-12-20: *"I still see 'Front matter' you did not fix
        // that one?"*). The heading that repeats the entry's own name is taken out and the rest of the line stands —
        // the page's own headings are what the line is for.
        assert_eq!(
            part_of(&entry("Front matter", &["Front matter", "INTRODUCTION"])),
            Some("INTRODUCTION".to_string()),
            "the repeated name is out and the page's own heading stays",
        );
        assert_eq!(
            part_of(&entry("Friction", &["Kinematics", "Friction", "Laws of Motion"])),
            Some("Kinematics · Laws of Motion".to_string()),
            "the bar is on the repetition and not on the leg that named it",
        );
        assert_eq!(part_of(&entry("Friction", &[])), None, "an entry the outline carries no heading for");
    }

    /// **The page's own copy of the chapter's title is dropped** (task `00352`, the reader: *"General concepts
    /// title repeated among many other repated titles"*). The outline carries the name and the page prints the
    /// same name as its own display line, so the chunk took both and the assembled book showed the title twice.
    #[test]
    fn a_leading_heading_that_repeats_the_chapters_title_is_dropped() {
        let content = "= General Concepts\n\n*Front matter · INTRODUCTION*\n\n== GENERAL CONCEPTS\n\n- FRAME OF REFERENCE\n";

        assert_eq!(
            drop_repeated_leading_heading(content, "General Concepts"),
            "= General Concepts\n\n*Front matter · INTRODUCTION*\n\n- FRAME OF REFERENCE\n",
            "the chapter's own heading stays and the copy under it goes"
        );
    }

    /// **A heading that says something else stays**, and so does one deeper in the chapter — the scan stops at
    /// the first heading that is not a copy, so the reader's own sub-headings are not taken.
    #[test]
    fn a_heading_that_says_something_else_stays() {
        let content = "= Frame of Reference\n\n== CONCEPT\n\nBody.\n\n== FRAME OF REFERENCE IN PRACTICE\n";

        assert_eq!(drop_repeated_leading_heading(content, "Frame of Reference"), content);
    }

    /// **A chapter the outline named nothing carries no heading to repeat**, and nothing is dropped.
    #[test]
    fn an_untitled_chapter_loses_nothing() {
        let content = "Pages 128-128 of a book with no outline.\n";

        assert_eq!(drop_repeated_leading_heading(content, ""), content);
    }

    /// **The display fragment is the case the rule was written for** (task `00399`), and the two settings met with no
    /// space between them — which is the only fact that tells it from a sub-heading.
    #[test]
    fn a_heading_glued_to_the_chapters_name_is_the_display_setting() {
        assert!(repeats_the_chapter("MatterSTRUCTURE OF MATTER", "Structure of Matter"));
    }

    /// **A sub-heading that ends on the chapter's name is a sub-heading**, and the book prints **56** of them against
    /// the **1** above — *Blood Pressure* under *Pressure*, *Nuclear Magnetic Resonance* under *Resonance*.
    #[test]
    fn a_sub_heading_ending_on_the_chapters_name_is_kept() {
        assert!(!repeats_the_chapter("NUCLEAR MAGNETIC RESONANCE", "Resonance"));
        assert!(!repeats_the_chapter("BLOOD PRESSURE", "Pressure"));
        assert!(!repeats_the_chapter("Roller Coasters and Centripetal Force", "Centripetal Force"));
        assert!(!repeats_the_chapter("THE FIRST LAW OF THERMODYNAMICS", "Thermodynamics"));
    }

    /// **The chapter's own name, carried once, is not a second copy** — the letters-equal case the first half of the
    /// test already retired.
    #[test]
    fn a_heading_of_the_same_length_as_the_chapters_name_is_not_a_copy() {
        assert!(!repeats_the_chapter("RESONANCE", "Resonance"));
    }

    /// **A chapter the scan could not name carries no name to repeat**, so no heading is taken off it.
    #[test]
    fn an_untitled_chapter_repeats_nothing() {
        assert!(!repeats_the_chapter("RESONANCE", ""));
        assert!(!repeats_the_chapter("MatterSTRUCTURE OF MATTER", "   "));
    }

    fn chapter(name: &str, title: &str, content: &str) -> Chunk {
        Chunk { name: name.to_string(), title: title.to_string(), content: content.to_string(),
                start_page: Some(1), end_page: Some(2), level: 1, printed_start: None }
    }

    /// **A second title inside a chapter carries an id, and the chapter's own does not** (the reader's review,
    /// 2026-12-20). The front matter prints two further titles at level one and the contents entry for *Introduction*
    /// had nowhere to arrive, because level one carried no id and the assembly anchors only the first heading.
    #[test]
    fn a_second_title_inside_a_chapter_carries_an_id() {
        let written = anchored_headings(
            &chapter("00000_Front matter", "Front matter", "= Front matter\n\n= INTRODUCTION\n\nBody.\n"),
            Form::AsciiDoc,
        );

        assert_eq!(
            written.content,
            "= Front matter\n\n[[chapter-00000-introduction]]\n= INTRODUCTION\n\nBody.\n",
            "the chapter's own heading keeps the assembly's id and the later one takes its own"
        );
    }

    /// **The target list carries the same set**, so an entry for the later title arrives somewhere.
    #[test]
    fn the_targets_cover_every_heading_that_carries_an_id() {
        let chapters = [chapter("00000_Front matter", "Front matter",
                                "= Front matter\n\n[[chapter-00000-introduction]]\n= INTRODUCTION\n")];

        let targets = targets_of(&chapters, Form::AsciiDoc);

        assert!(targets.iter().any(|target| target.anchor == "chapter-00000-introduction"));
        assert_eq!(
            targets.iter().filter(|target| target.anchor == "chapter-00000").count(),
            1,
            "the chapter's own heading is reachable once, as the chapter"
        );
    }
}