//! Chunking (task 00244, Phase 3): the structure pass and the chunk markdown.
//!
//! The pipeline decides where a document's sections are and writes each one out as a
//! markdown chunk with a source line. This crate does the same from the extraction
//! contract — `crates/extract`'s `Extraction` — with no PDF engine and no clock, which
//! is what makes it the first stage that can leave Python behind outright.
//!
//! Three legs, one per kind of source:
//!
//! - a **paged source with an outline** — the outline's destinations become page starts,
//!   entries landing on one physical page are grouped and said so;
//! - a **paged source without one** — pages are grouped toward a character budget on
//!   physical boundaries, a group never split;
//! - a **sectioned source** (EPUB, DOCX, TXT, HTML) — the section is the chunk, and its
//!   location is stated as a logical section or source pages rather than as pages.
//!
//! `map.rs` produces the `map.yaml` **entries** block; the surrounding blocks are facts
//! only the PDF engine has, so they travel through as data.

/// The per-chunk assessment — what one chunk is, and whether it is in shape (task `00326`).
pub mod assess;
/// **Reading one answer out of a reply** (task `00367`) — the marks a corrected line is asked to sit between, and the
/// lines read when it carries none. A reasoning model puts its thinking **inside** the answer, so the position of a
/// line in a reply carries nothing and the marks do.
pub mod answers;
/// **A model leg's answer, stored and read back** (task `00304` step 6, the reader, 2026-12-22: *"Cache both, keyed on
/// the line and the model."*) — the shape [`descriptions`] already uses for the picture readings, under a key that
/// carries the rule, the line and the page's own copy of it, and gated on the model that made the answer.
pub mod cache;
/// The per-chunk defect pass — what one chunk is wrong about, with the evidence beside every count
/// (task `00326`, round 3). [`assess`] gates the triage; this lists the work.
pub mod defects;
pub mod captions;
/// **The crop a model pass reads — the exact place, not the page** (task `00398`, the reader, 2026-12-23: *"cropping
/// the exact place where the problem occured"*). The region the classification returns, tightened to the element, and
/// the element's own box where no region exists — marked, because **88.6%** of **9 688** image objects were
/// classified as not pictures and a picture's box then comes from the wrong place.
pub mod crops;
/// **Where a page's printed lines divide** (tasks `00319`, `00384`): the page's own geometry, its columns read by
/// text, and the one line the text layer fused out of two. Measured on page 14 of *A Selection of Poetry by Rumi*,
/// where two columns are printed **138.7 pt** apart on one baseline and arrive as one line.
pub mod columns;
/// **The page furniture a printout carries, and the lines that come out** (task `00378`, the reader, 2026-12-21:
/// *"The final output is what matters, if it's bad then the assembled book will be bad"*). Measured over the
/// library: **51%** of *Who Really Rules the World*'s content lines are furniture against **1%** on the two books,
/// and no leg removed any of it — so [`crate::restore`] was repairing the words inside the menus.
pub mod furniture;
/// **A chapter's own formatting** (task `00379`, the reader, 2026-12-21: *"this frontmatter is a good example of a
/// good formatted book-like text. We need to put this look-and-feel as a base for what we measure on"*). Five
/// deterministic rules, measured on the reference chapter: a mark closed mid-word, a second level-one heading, a
/// paragraph of **2 389** characters, the printer's print-run count, and a credits list fused into one line — the
/// colophon's **16** credits in **1 048** characters, where the page prints each on its own.
pub mod layout;
/// **The presentation of a run of lines** (task `00380`, the reader's 2026-12-21: *"design beautification measures and
/// making the formatting look pretty without losing original meaning (such as proper spacing etc.)"*). A run of items
/// — one name per line — is held where the page put it with a hard break, and a wrapped paragraph is left alone. The
/// check that found the residue is [`editorial::check`].
pub mod spacing;
pub mod chunk;
/// **What a picture is, in one line the model can read** (task `00376`, the reader, 2026-12-21: *"the picture figure
/// number + the description generated for that picture in ultra concise output … as if it is like metadata"*). The
/// reading is a vision pass and not a fact the book prints, so it is cached per figure — and measured over the entry
/// today: **92** picture lines and **92** empty slots, **184** lines the model reads and cannot use.
pub mod descriptions;
pub mod earned;
/// **A picture the book prints more than once is the page's design** (task `00339`, the reader, 2026-12-18:
/// *"there interwined circles image that is actually part of the book design"*). The reader's own ornament is
/// **55** of the entry's **147** pictures, and the bar is the picture's own fingerprint rather than its bytes.
pub mod design;
/// **A heading never skips a depth** (task `00374`) — the chapter's own ladder read in order, so a sub-heading
/// cannot land two levels below the heading above it. Measured over the assembled edition: **7** skips, and the clamp
/// changes exactly those **7** and nothing else.
pub mod depths;
/// **A run of headings with no body between them is a list** (task `00331`, rule 8) — the reader's decision that a
/// composite page keeps its own hierarchy, read off the sequence the chunk writer already produced.
pub mod display;
/// **A contents page's entries are one per line** (task `00331`, rule 11) — the page's own leaders, read as the
/// boundaries the page prints between its entries.
pub mod contents;
pub mod figures;
/// The route a book takes, and what follows from it (task `00288`).
pub mod front_matter;
pub mod headings;
/// **The keypoint set a document carries beyond its own outline** (task `00294`, the reader's item 10: *"from 50 to
/// 100 keypoint topics aside from the topics extracted from the index"*). The record, the parse and the grounding
/// are here and the endpoint's prompt is `crates/llm`, because the set is measured against the book and not written
/// free: the duplicate test is against the outline's own titles and an unplaced page keeps `None`.
pub mod keypoints;
/// **The derived copy the chat, the index and the app read** (task `00336`, leg C) — the same blocks written in
/// markdown, so the canonical edition can be AsciiDoc and nothing in the chat changes behaviour.
pub mod llm;
/// **The address the derived edition carries** (task `00374`, the reader, 2026-12-21: *"the markdown version chunks
/// should not have the complete link but only a compact mention of the domain"*). The canonical copy keeps the whole
/// address because a person reads it and a link resolves; the derived copy is read by a model, which reads the name
/// of the site and does not click.
pub mod links;
/// **A carried tail merges the chunks it crosses** (task `00336`, the reader, 2026-12-18) — so no chunk opens
/// mid-sentence under a title, which is the rule the reader's chunks `00015` and `00016` asked for.
pub mod merge;
pub mod map;
/// **The whole book by relationship, and not by order** (task `00340`) — a skeleton: the node and edge shapes are
/// here and nothing is written or presented, so the later stage refines them without unwinding a built feature.
pub mod mindmap;
pub mod prose;
/// **The figure redrawn as vector graphics** (task `00289`, the reader: *"re-generate some stuff with vector web
/// graphics and embed it inside the markdown"*). The kind comes off the endpoint's own reading — **5 photographs
/// and 1 diagram** over six pictures at 24.6 s each — because the pixels cannot make the call on a scan — and the
/// vector form is **checked and refused** when it is not well-formed XML.
pub mod redraw;
/// **A parenthesised year range keeps its separator** (task `00331`, rule 3) — the text layer drops the hyphen
/// between two numbers, so `(1824-1907)` arrives as `(18241907)`.
pub mod ranges;
/// The page's furniture, dropped by the layout model's own positions (task `00322`).
pub mod regions;
/// **What one page is**, and which leg is allowed to read it (task `00326`, round 3½). The router the vision leg
/// is aimed by — the reader's decision, *"route first, vision on the routed classes"*.
pub mod page_class;
/// **Whether the page carries a line in one of its own columns** (task `00410`, step 5). The key-terms panel is
/// printed in the page's columns, and the page's own edge is the fact the capitals were standing in for — measured
/// **593** entries on a column against **35** off one on the carried book, every one of the **35** a heading.
pub mod panels;
/// **Whether the page prints both halves of a split on one line** (task `00410`, step 5). The seam's case and length
/// bounds were character tests; the page's own line is what replaces them — measured over the six produced editions,
/// **754** of the **881** places ending mid-word open on a capital and the rule still reaches **1** line, because the
/// book's own printing refuses the other **753**.
pub mod halves;
/// **Where a heading stands in the chapter it is written into** (the reader's review, 2026-12-20). A heading names
/// the block beneath it, and the carried book's contents page hands its entries over first and its own title last —
/// the title was **80** lines under the list it heads. Measured over **1 240** headings the test fires on **one**.
pub mod ordering;
pub mod route;
/// **A fused word is written the way the book prints it** (tasks `00319`, `00320`) — the hyphen the book prints
/// elsewhere comes back, and two words the book prints are split at the seam the token shows.
pub mod roots;
/// The page seam, where a word split across a page break is rejoined (task `00315`).
pub mod seam;
pub mod sentences;
pub mod shape;
/// **Whether the two halves of a break are one word or two** (task `00403`) — the score the reader asked for, in
/// their own order: the page first, then the dictionaries, and the model's cropped page only for what both leave
/// open.
pub mod wording;
pub mod structure;
/// **How a mark is written, in both forms** (task `00336`, leg B) — the canonical edition is AsciiDoc and the
/// markdown the chat reads is derived from the same blocks, so no writer and no reader carries a literal prefix.
pub mod syntax;
/// **Which run belongs to which line** (task `00336`, leg E) — the page's characters carry a weight, a slant and
/// a raised position, and the assembly reads `page.text`, so the runs are paired to its lines rather than
/// replacing them.
pub mod spans;
pub mod typography;
/// **The words of a chapter that do not seem to be where they are** (task `00367`) — the count and the addresses of
/// the defects, and the repair belongs to the model. One home for the rules, so the route that repairs a chapter and
/// the instrument that reports one cannot drift about what counts.
pub mod suspicions;
/// **One suspect line repaired** (task `00367`) — the question put to the model and the four checks its answer has to
/// pass. The reading and the writing back are the route's, in the split `redraw` carries.
pub mod restore;
/// **How deep a heading sits, taken from the page's own type sizes** (task `00367`) — the hierarchy the hand cut was
/// made against, written as a rule so the remaining chapters are cut by the pipeline and not by an edit.
pub mod levels;
/// The page's own display lines, kept as the lines the page prints them (`00367`).
pub mod lines;
/// The marks the text reader leaves behind, repaired by the program and not by the model (`00367`).
pub mod marks;
/// **The book's own vocabulary, and the tags its topics carry** (task `00339` step 4) — a skeleton: the shapes are
/// here, the frequency bar is recorded as undecided, and `map.yaml` writes no `tags:` block yet.
pub mod tags;
/// **One chapter cut into topic chunks at the book's own sub-headings** (task `00339`) — the AsciiDoc edition
/// stays one file per chapter and the markdown edition divides each chapter at the headings the book prints.
pub mod topics;
/// The chunk's own `# ` line, settled deterministically (task `00326`, round 4).
pub mod title_shape;
/// **A tracked letter run is one word** (task `00331`, rule 1) — letter-spacing puts a space between glyphs, so the
/// text layer carries the word in pieces and the page's own complete copy of it is the repair.
pub mod tracking;
/// **A running head fused into a body line** (task `00331`, rule 5) — the head is printed at the top of a page, so
/// the text layer reads it onto the body's baseline and it arrives at the front or the end of a line, where no
/// whole-line furniture reaches it.
pub mod running_head;
/// **Which pages the verification leg reads back** (task `00290`, step 1 — *"every hard page is read back"*). The
/// set is a threshold over `00280`'s own score, which already carries the page's four signals as weights, so no
/// second pass over the page facts is made; the reading itself is `cli::commands::read_back`.
pub mod verify;
/// **Whether a run of held-apart lines is verse** (task `00389`) — the mark fires on the page's shape and asks
/// nothing about what the run says, so **1 077** marked rows in **111** runs carried it and only one book's worth
/// of them is verse. The reading is the run's own punctuation and the page's own geometry.
pub mod verse;

pub use chunk::{Chunk, MAX_NAME_BYTES, PAGE_BREAK, normalize_title};
pub use structure::{StructureEntry, DEFAULT_FALLBACK_CHARS};

/// `DATA_CRUNCHER_PDF_FALLBACK_CHARS`, floored as the pipeline floors it.
pub fn fallback_target(override_chars: Option<usize>) -> usize {
    override_chars.unwrap_or(DEFAULT_FALLBACK_CHARS).max(structure::MIN_FALLBACK_CHARS)
}

/// Which leg a document takes, and what it produces.
///
/// `titles` names the groups the **fallback** invented, in order, and is empty when the caller has
/// no endpoint or has not asked for generated names (`00278`). An outline book has none, so the
/// argument is inert on every book the outline leg takes.
pub fn structure_for(document: &extract::Extraction, target_chars: usize, titles: &[String]) -> Vec<StructureEntry> {
    // Where the book's own numbering says the front matter ends. **The label is bounded by it** (task
    // `00331`, rule 13): a body page can carry the same words the front does — measured on *Science of
    // Everyday Things*, `Copyright` on p127 and `edited by` on p259, p267 and p322, a bibliography and a
    // `KEY TERMS` glossary — so an unbounded `name_for` named four body pages for the front matter.
    // **The run stops where the book's own outline names a chapter** (task `00367`, the reader, 2026-12-21:
    // *"1 if it solves the problem permanently"*). The first arabic folio can be thousands of pages deep on a file
    // carrying more than one book — the atlas file's first book prints no folio at all, so the first arabic folio
    // found is **2,771 pages later** and inside the second book — and the merge then swallowed **216** destinations
    // the outline already names into one entry spanning pages **2-2,772**. `numbered_part` bounds the run by the
    // book's own numbering of its parts and answers `None` where the outline names none, so `00336`'s unbounded run
    // stands on a book that does not number them.
    let front_last = front_matter::ending(&document.pages).map(|last| match front_matter::numbered_part(&document.outline) {
        Some(stop) => last.min(stop),
        None => last,
    });
    let entries = if !document.paged {
        Vec::new()
    } else if document.outline.is_empty() || !structure::outline_is_usable(&structure::from_outline(&document.outline, document.page_count), document.page_count) {
        let pages: Vec<(u32, &str)> = document
            .pages
            .iter()
            .map(|page| (page.n, page.text.as_str()))
            .collect();
        // **The front of the book is one entry** (task `00336`, the reader, 2026-12-18), reversing `00326` round
        // 2's one-entry-per-page split. The book's own numbering says where the front ends —
        // `front_matter::ending`, the first page carrying an arabic folio — and the reader's reasoning is that
        // the front *"will need a single pass for its single summary"* and that its pages are *"closely related
        // and contained relative to each other"*. The body is grouped as it was.
        match front_last {
            Some(last) => {
                let front: Vec<(u32, &str, Option<String>)> = document
                    .pages
                    .iter()
                    .take_while(|page| page.n <= last)
                    .map(|page| (page.n, page.text.as_str(), page.folio.clone()))
                    .collect();
                let body: Vec<(u32, &str)> = pages.iter().skip_while(|(page, _)| *page <= last).copied().collect();

                let mut entries = structure::front_entry(&front).into_iter().collect::<Vec<_>>();
                entries.extend(structure::page_groups(&body, target_chars));
                entries
            },
            None => structure::page_groups(&pages, target_chars),
        }
    } else {
        // **The front is one entry on this route too** (task `00339`, round 7). The merge above only ran when the
        // outline was empty or unusable, so a book with a usable outline took `from_outline` — one entry per
        // destination page — and the two copies disagreed about the front: three files on the canonical side
        // against one on the derived. `structure::merge_front` takes the same cut on both routes.
        structure::merge_front(structure::from_outline(&document.outline, document.page_count), front_last)
    };
    name_generated(entries, titles)
        .into_iter()
        .map(|entry| name_front_matter(entry, &document.pages, front_last))
        .collect()
}

/// Name an entry whose **first page** the book marks as front matter (task `00311`, remark 5).
///
/// [`front_matter::name_for`] reads the page's own words, and only a positive mark yields a name — so the
/// cover, the imprint, the copyright page and the contents page are named and every other page is left on
/// the name it already has. The reader asked for exactly this: *"The chunk file names should be
/// representative of what they include of content, especially the front matter chunks, like cover,
/// preface, toc, etc."*
///
/// **The label outranks a generated name.** A cover carries no title of its own, so `titles::generate` can
/// only guess at it, while `Cover` is read off the page.
///
/// Per entry and not per page, because an entry is the unit: a group opening on the cover is named for the
/// cover it opens on, which is what it is.
fn name_front_matter(entry: StructureEntry, pages: &[extract::PageText], front_last: Option<u32>) -> StructureEntry {
    // **A group of several pages is not one page's name** (task `00312`). Since `00326`'s round 2 the front
    // matter is **one entry per page**, so this branch no longer fires on the front — it fires on a body group
    // that runs across pages, where naming it for the page it opens on would say a sixth of what it holds and
    // the name it carries is the one `cli` generated for all of it.
    if entry.start_page != entry.end_page {
        return entry;
    }

    // **A page past the front matter is not front matter** (task `00331`, rule 13). `kind_of` matches the
    // book's own words wherever they occur, and body pages carry them: `Copyright` on p127 inside Kaiko and
    // Piccard's prose, `edited by` on p259, p267 and p322 inside bibliographies and a `KEY TERMS` glossary.
    // The book's own numbering is the bound, so the label stops where the front stops.
    if front_last.is_none_or(|last| entry.start_page > last) {
        return entry;
    }

    let markers = front_matter::reference_markers();
    let opening = pages.iter().find(|page| page.n == entry.start_page);

    match opening.and_then(|page| front_matter::name_for(page.n, &page.text, &markers)) {
        Some(name) => StructureEntry { title: name.to_string(), ..entry },
        None => entry,
    }
}

/// Replace an invented group's name with one the caller generated. `titles` lines up with the
/// **generated** entries in order; a shorter list leaves the rest on their page-range name, which
/// is the state a run with no endpoint is in.
///
/// **An entry that already carries a name keeps it** (task `00336`), and the rule is the one
/// [`name_front_matter`] already runs — a name the structure pass has is not replaced by a generated one. The
/// front matter is the case that needs it: [`structure::FRONT_MATTER_NAME`] names the whole of a book's front,
/// and the pass has nothing to add to a name that already says what the entry is. `cli` filters on the same
/// test, so the request is not spent on it either.
/// **Public, and the reason is the re-cut** (task `00362`, step 1). [`structure_for`] builds the entries itself
/// and applies the names inside it, so an entry the names were never applied to has no route to one — and the
/// re-cut route does not build its entries, it reads them off the entry's own `map.yaml`
/// (`crates/cli/src/commands/recut.rs`). Measured over the six live entries: **20** canonical chapters of **90**
/// carry no heading line, on **Rumi 12**, the encyclopedia's no-text-layer book **7** and Icke **1**, and every one
/// of those records carries `title: ''` with `title_generated: true` — so the flag the naming pass filters on is
/// already there and the only thing missing was this pairing. **One copy of the rule**, because two would drift on
/// the first entry whose name the endpoint did not answer for.
pub fn name_generated(mut entries: Vec<StructureEntry>, titles: &[String]) -> Vec<StructureEntry> {
    let mut generated = titles.iter();
    for entry in &mut entries {
        if entry.generated && entry.title.is_empty() {
            if let Some(title) = generated.next() {
                entry.title = normalize_title(title);
            }
        }
    }
    entries
}

/// The chunks a document produces, on whichever leg its structure took.
///
/// `plates` is the document's plate catalogue (`00287`, `crates/extract`'s `engine::plates::Catalog`), and
/// it is empty on every leg that has no PDF library bound — the sectioned sources, the parity jobs and the
/// tests. A chunk built from an empty catalogue is byte for byte what it was before `00287`, which is what
/// `crates/chunk/tests/oracle_parity.rs` holds over 3 265 captured chunks.
pub fn chunks_for(
    document: &extract::Extraction,
    target_chars: usize,
    titles: &[String],
    plates: &[extract::engine::plates::Plate],
    topics: &[Vec<String>],
) -> Vec<Chunk> {
    chunks_for_with_survivors(document, target_chars, titles, plates, topics).0
}

/// **The canonical chunks and the structure entries that survived the merge** (task `00336`, leg 1).
///
/// The form stays inside the crate, so the command does not name the syntax it is writing — `chunks_for`
/// delegates here and discards the indices, and the one caller that needs them is `commands/chunk.rs`, which
/// drops the matching `map.yaml` records before it copies the settled titles onto the chunks.
pub fn chunks_for_with_survivors(
    document: &extract::Extraction,
    target_chars: usize,
    titles: &[String],
    plates: &[extract::engine::plates::Plate],
    topics: &[Vec<String>],
) -> (Vec<Chunk>, Vec<usize>) {
    chunks_in_with_survivors(document, target_chars, titles, plates, topics, syntax::FORM, &descriptions::Descriptions::empty())
}

/// The same chunks in one given syntax (task `00336`, leg C).
///
/// **One assembly, two renderings** — the reader's decision 1: `chunks_adoc/*.adoc` is the canonical edition and the
/// markdown the chat, the index and the app read is the derived copy. The form reaches every mark the writer
/// emits and nothing else, so the two copies cannot disagree about what the book says: they are the same blocks
/// read two ways, and [`crate::llm`] applies the compaction on top of the derived one.
pub fn chunks_in(
    document: &extract::Extraction,
    target_chars: usize,
    titles: &[String],
    plates: &[extract::engine::plates::Plate],
    topics: &[Vec<String>],
    form: syntax::Form,
) -> Vec<Chunk> {
    chunks_in_with_survivors(document, target_chars, titles, plates, topics, form, &descriptions::Descriptions::empty()).0
}

/// **The chunks and the structure entries that survived the carried-tail merge** (task `00336`, leg 1).
///
/// The second half is what `--verify-archive` needs. A merge makes two structure entries into one passage, so the
/// chunks and the map records would disagree about how many there are: measured on the reference book, **357**
/// records against **356** chunks, and `archive::validity::entry_valid` requires the two counts to be equal, so
/// the entry was reported **incomplete or corrupt** over nothing wrong with it. The caller drops the records at
/// these indices, which keeps `map.yaml` one entry per chunk without losing the passage's own name — the merged
/// chunk keeps the first entry's title, and `merge::without_title` takes the second's mark out of the prose.
///
/// `chunks_in` delegates here and discards the indices, so no existing caller changes shape.
pub fn chunks_in_with_survivors(
    document: &extract::Extraction,
    target_chars: usize,
    titles: &[String],
    plates: &[extract::engine::plates::Plate],
    topics: &[Vec<String>],
    form: syntax::Form,
    descriptions: &descriptions::Descriptions,
) -> (Vec<Chunk>, Vec<usize>) {
    // **A carried tail merges the chunks it crosses** (task `00336`, the reader, 2026-12-18), on both legs and
    // in both forms, so the two copies merge the same seams and cannot drift about where one passage ends.
    if !document.paged {
        return merge::merge_carried_tails_with_survivors(chunk::for_sections(document, form), form);
    }
    let entries = structure_for(document, target_chars, titles);
    merge::merge_carried_tails_with_survivors(chunk::for_paged(document, &entries, plates, topics, form, descriptions), form)
}

/// **Both renderings over a structure the entry already carries** (task `00360`).
///
/// [`chunks_for`] and [`chunks_in`] derive the structure from the document. This takes the entries an archive
/// entry's own `map.yaml` already records, so re-cutting a book runs the writer's current rules over the chapters
/// the reader is reviewing rather than re-deriving where those chapters begin. The reason is measured: on
/// *Science of Everyday Things, Volume 2* the entry holds **31** chapters while the outline route returns **1**
/// today, and the reference implementation returns **350** — three answers to one question, so a re-cut has to
/// take the entry's own structure as the fact it is.
///
/// **The carried-tail merge runs on both legs**, as it does on [`chunks_in_with_survivors`], so the two copies
/// keep merging the same seams and cannot drift about where one passage ends. **Topics are not carried**, and the
/// measurement is that no live entry has any to lose — `00339` step 2's subdivision is written by `--chunk` and
/// none of the five entries that hold chapters carries a `topics` key.
pub fn recut(
    document: &extract::Extraction,
    entries: &[StructureEntry],
    plates: &[extract::engine::plates::Plate],
    topics: &[Vec<String>],
    descriptions: &descriptions::Descriptions,
) -> (Vec<Chunk>, Vec<Chunk>) {
    let canonical = merge::merge_carried_tails(
        chunk::for_paged(document, entries, plates, topics, syntax::FORM, descriptions),
        syntax::FORM,
    );

    (canonical, llm::derive_over(document, entries, plates, topics, descriptions))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paged(outline: Vec<extract::OutlineEntry>, pages: Vec<extract::PageText>) -> extract::Extraction {
        extract::Extraction {
            format: ".pdf".to_string(),
            paged: true,
            page_count: pages.len() as u32,
            pages,
            outline,
            sections: Vec::new(),
        }
    }

    #[test]
    fn a_paged_source_without_an_outline_falls_back_to_page_groups() {
        let document = paged(Vec::new(), vec![
            extract::PageText { baseline_columns: false, n: 1, text: "a".repeat(1500), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 2, text: "b".repeat(1500), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ]);
        let entries = structure_for(&document, fallback_target(None), &[]);
        assert_eq!(entries.len(), 2, "each page is its own group once the budget is passed");
        // **No title at all** (task `00311`, remark 1) — the reader: *"Page ranges should not be a title,
        // because when an LLM processes the chunk it gives more importance for the title than the content."*
        // `generated: true` is the fact that says a name is owed, and `page_range` still carries the pages.
        assert_eq!(entries[0].title, "", "a group the scan could not name carries no title");
        assert_eq!(entries[0].page_range, "1-1", "the range is a fact on the entry, not a heading");
        assert!(entries.iter().all(|entry| entry.generated));
    }

    #[test]
    fn a_generated_name_is_replaced_when_one_arrives_and_left_alone_when_none_does() {
        let document = paged(Vec::new(), vec![
            extract::PageText { baseline_columns: false, n: 1, text: "a".repeat(1500), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 2, text: "b".repeat(1500), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ]);

        let named = structure_for(&document, fallback_target(None), &["The Two Rivers".to_string()]);
        assert_eq!(named[0].title, "The Two Rivers", "the first generated group takes the first title");
        assert_eq!(named[1].title, "", "a shorter list leaves the rest unnamed");
        assert!(named.iter().all(|entry| entry.generated), "the mark survives the rename");

        let unnamed = structure_for(&document, fallback_target(None), &[]);
        assert_eq!(unnamed[0].title, "", "no endpoint, no name");
    }

    /// **The front matter is named off the book's own pages** (task `00311`, remark 5): a cover, an imprint,
    /// a copyright page and a contents page each carry the mark that names them, and every other page keeps
    /// the name it already has.
    #[test]
    fn a_front_matter_page_is_named_by_its_own_marks() {
        let pages = vec![
            extract::PageText { baseline_columns: false, n: 1, text: "SCIENCE\nEVERYDAY\nTHINGS\nOF".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 2, text: "Copyright © 2002\nISBN 0-7382-0812-3".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 3, text: "INTRODUCTION\nOverview of the Series".to_string(), ocr: false, images: 0, folio: Some("v".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ];
        let entries = vec![
            StructureEntry { title: String::new(), level: 0, start_page: 1, end_page: 1, page_range: "1-1".to_string(), outline_headings: Vec::new(), content: None, generated: true, front_matter: false },
            StructureEntry { title: String::new(), level: 0, start_page: 2, end_page: 2, page_range: "2-2".to_string(), outline_headings: Vec::new(), content: None, generated: true, front_matter: false },
            StructureEntry { title: String::new(), level: 0, start_page: 3, end_page: 3, page_range: "3-3".to_string(), outline_headings: Vec::new(), content: None, generated: true, front_matter: false },
        ];

        let named: Vec<String> = entries
            .into_iter()
            .map(|entry| name_front_matter(entry, &pages, Some(3)))
            .map(|entry| entry.title)
            .collect();

        assert_eq!(named, vec!["Cover".to_string(), "Copyright".to_string(), String::new()],
                "the cover and the copyright page are named by their own marks; the introduction is not");
    }

    /// **The front of the book is one entry** (task `00336`, the reader, 2026-12-18), reversing `00326` round
    /// 2's one-entry-per-page split. Measured over the reference book's own numbering — p1-p3 print no folio,
    /// p4 `iii`, p7 `vii`, p8 `1` — the front is p1 to p7 and comes out as **one** entry named `Front matter`.
    /// `00312` had it as one; before that the character target cut it into six.
    #[test]
    fn the_front_of_the_book_is_one_entry_and_the_body_is_grouped_as_it_was() {
        let mut pages: Vec<extract::PageText> = (1..=8)
            .map(|n| extract::PageText { baseline_columns: false,
                n,
                text: "x".repeat(900),
                ocr: false,
                images: 0,
                folio: match n {
                    1..=3 => None,
                    4..=7 => Some(["iii", "v", "vi", "vii"][(n - 4) as usize].to_string()),
                    _ => Some("1".to_string()),
                },
                indents: Vec::new(),
                columns: Vec::new(),
                regions: Vec::new(),
                edges: Vec::new(),
                spans: Vec::new(),
            })
            .collect();
        pages.push(extract::PageText { baseline_columns: false, n: 9, text: "x".repeat(900), ocr: false, images: 0, folio: Some("3".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() });

        let document = paged(Vec::new(), pages);
        let entries = structure_for(&document, fallback_target(None), &[]);

        let ranges: Vec<&str> = entries.iter().map(|entry| entry.page_range.as_str()).collect();
        assert_eq!(ranges, vec!["1-7", "8-9"], "the front is one entry and the body is grouped, got {:?}", ranges);

        assert_eq!(entries[0].title, structure::FRONT_MATTER_NAME, "the front is named for the whole of it");
        assert!(entries[0].front_matter, "the merged run is front matter");
        assert!(entries[0].generated, "the name is the pipeline's own and is said to be one");

        assert_eq!(entries[1].start_page, 8, "the body starts where the book numbers in arabic");
        assert!(!entries[1].front_matter, "the body is not front matter");
    }

    /// **The merged front carries one name and not the page it opens on** (task `00336`). The cover, the
    /// copyright page and an introduction each carry their own marks, and the reader's point is that the whole
    /// of the front is one chunk — *"the information in frontmatter is closely related and contained relative
    /// to each other and need to be together"* — so `Cover` would name a seventh of it.
    #[test]
    fn the_merged_front_is_named_for_the_whole_and_not_for_its_first_page() {
        let pages = vec![
            extract::PageText { baseline_columns: false, n: 1, text: "SCIENCE\nEVERYDAY\nTHINGS\nOF".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 2, text: "Copyright © 2002\nISBN 0-7382-0812-3".to_string(), ocr: false, images: 0, folio: Some("iii".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 3, text: "INTRODUCTION\nOverview of the Series".to_string(), ocr: false, images: 0, folio: Some("v".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 4, text: "x".repeat(900), ocr: false, images: 0, folio: Some("1".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ];

        let entries = structure_for(&paged(Vec::new(), pages), fallback_target(None), &[]);

        assert_eq!(entries.len(), 2, "three front pages as one entry, and the body");
        assert_eq!(entries[0].page_range, "1-3", "the whole of the front is one entry");
        assert_eq!(entries[0].title, structure::FRONT_MATTER_NAME, "named for the whole and not for the cover");
        assert!(entries[0].generated, "the name is the pipeline's own and is said to be one");
        assert_eq!(entries[1].start_page, 4, "the body starts where the book numbers in arabic");
        assert!(entries.iter().all(|entry| entry.front_matter == (entry.start_page <= 3)), "the front ends where the book numbers in arabic");
    }

    /// **A merged front matter keeps the name generated for all of it** and is not named for the page it
    /// opens on: `Cover` would say a sixth of what the chunk holds.
    #[test]
    fn a_merged_front_matter_is_not_named_for_its_first_page() {
        let pages = vec![
            extract::PageText { baseline_columns: false, n: 1, text: "SCIENCE\nEVERYDAY\nTHINGS\nOF".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 2, text: "Copyright © 2002".to_string(), ocr: false, images: 0, folio: Some("iii".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ];
        let entry = StructureEntry { title: "Cover and Copyright".to_string(), level: 0, start_page: 1, end_page: 2, page_range: "1-2".to_string(), outline_headings: Vec::new(), content: None, generated: true, front_matter: false };

        let named = name_front_matter(entry, &pages, Some(2));

        assert_eq!(named.title, "Cover and Copyright", "the chunk is more than the cover");
    }

    /// **A body page carrying the front matter's own words keeps its own name** (task `00331`, rule 13).
    /// Measured on *Science of Everyday Things*: `Copyright` occurs on p127 inside Kaiko and Piccard's prose
    /// and `edited by` on p259, p267 and p322 inside bibliographies and a `KEY TERMS` glossary, so an
    /// unbounded `name_for` named four body pages for the front matter.
    #[test]
    fn a_body_page_carrying_the_front_words_is_not_labelled_for_the_front() {
        let pages = vec![
            extract::PageText { baseline_columns: false, n: 1, text: "SCIENCE\nEVERYDAY\nTHINGS\nOF".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 2, text: "Copyright © 2002".to_string(), ocr: false, images: 0, folio: Some("iii".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 3, text: "Chapter one. Chapter two.".to_string(), ocr: false, images: 0, folio: Some("1".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ];
        let entry = StructureEntry { title: "Kaiko and Piccard".to_string(), level: 0, start_page: 3, end_page: 3, page_range: "3-3".to_string(), outline_headings: Vec::new(), content: None, generated: false, front_matter: false };

        let named = name_front_matter(entry, &pages, Some(2));
        assert_eq!(named.title, "Kaiko and Piccard", "p3 is past the front matter the book numbers");

        // The same page inside the front is still labelled, so the bound does not switch the leg off.
        let inside = StructureEntry { title: "Kaiko and Piccard".to_string(), level: 0, start_page: 2, end_page: 2, page_range: "2-2".to_string(), outline_headings: Vec::new(), content: None, generated: false, front_matter: false };
        assert_eq!(name_front_matter(inside, &pages, Some(2)).title, "Copyright", "and a marked front page keeps its label");
    }

    #[test]
    fn the_budget_override_is_floored_like_the_environment_variable() {
        assert_eq!(fallback_target(Some(10)), structure::MIN_FALLBACK_CHARS);
        assert_eq!(fallback_target(None), DEFAULT_FALLBACK_CHARS);
        assert_eq!(fallback_target(Some(5000)), 5000);
    }

    #[test]
    fn a_sectioned_source_has_no_structure_pass_of_its_own() {
        let document = extract::Extraction {
            format: ".epub".to_string(),
            paged: false,
            page_count: 0,
            pages: Vec::new(),
            outline: Vec::new(),
            sections: vec![extract::Section {
                title: "Chapter One".to_string(),
                content: "body".to_string(),
                start_page: None,
                end_page: None,
                level: 0,
                source_range: None,
                source_locations: Vec::new(),
            }],
        };
        assert!(structure_for(&document, fallback_target(None), &[]).is_empty());
        let chunks = chunks_in(&document, fallback_target(None), &[], &[], &[], crate::syntax::Form::Markdown);
        assert_eq!(chunks.len(), 1);
        // **One shape across both legs** (task `00311`): the sectioned leg stopped writing the
        // `*Source: …; logical section N*` line, and the facts it carried are on `MapEntry::from_section`
        // as `source_range` and `source_locations`.
        assert_eq!(chunks[0].content, "# Chapter One\n\nbody");
        assert!(!chunks[0].content.contains("*Source:"), "{}", chunks[0].content);
    }
}