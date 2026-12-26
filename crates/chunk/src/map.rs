//! The `map.yaml` entries block (task 00244, Phase 3).
//!
//! `map.yaml` is the traceability record: every section to its source page range. The
//! Rust side produces the **entries** — the part that is arithmetic over the structure
//! pass — and the surrounding blocks stay where they come from: `processed_at` is a
//! clock, and `page_numbering` / `extraction_quality` / `outline_destination_checks`
//! are facts only the PDF engine can supply. They travel through the stage as data
//! rather than being recomputed here.
//!
//! Two kinds of entry, because two kinds of source exist: a paged entry carries physical
//! pages and a `page_range`, a sectioned entry carries `null` pages and whatever source
//! range its file names give it.
//!
//! **Bytes, honestly.** PyYAML writes these files with `default_flow_style=False`,
//! sorted keys, block sequences for lists, and an 84-column fold that continues long
//! scalars on an indented next line. This emitter writes unfolded scalars and no anchors
//! (measured earlier: 45 differing lines on a 145-line capture, and 33 of 657 on a real
//! book), so the claim is **interop**: Python reads what this writes and the values are
//! identical. Where the two differ byte for byte is PyYAML's folding and its `&id001`
//! anchors, listed in the task file rather than papered over.
//!
//! The whole file is written here — entries **and** the facts the extraction service
//! supplied — because a serialiser's resolver is not PyYAML's (measured 2026-12-14: it wrote
//! a timestamp and `yes` plain, which Python reads back as a date and a boolean).

use extract::Section;

use crate::chunk::normalize_title;
use crate::structure::StructureEntry;

/// Printed page numbers, where the PDF carries explicit labels. All three are `None` on
/// every entry of every captured book — 4 094 of them — which is why the pipeline
/// records printed numbering as "preserved, not inferred".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrintedPages {
    pub title: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
}

/// The printed numbers of one entry's pages, **read off the pages themselves** (task `00288`).
///
/// `PrintedPages` was never filled before this: `crates/cli` passed `PrintedPages::default()` at
/// `commands/chunk.rs:204` and `commands/run.rs:287`, and `ingest.rs` read `page_numbering.printed_page_map`
/// — the PDF's own page labels, measured **empty on every captured book, 4 094 of 4 094 entries**. The
/// reader's answer on the second page number was *"Read the printed folio"*, and `engine::folios` now
/// reads it off each page's own footer: **330 of 365** pages on *Science of Everyday Things*, **4 of them
/// roman**, against an arabic drift of **−6 to +7** (p31 → 25, p346 → 353).
///
/// **Read per page and never computed from a counter**, which is the whole reason this is a function and
/// not arithmetic: no constant serves that drift, and the front matter is numbered in romans on the same
/// footer as the arabic body (p4 `iii`, p5 `v`, p7 `vii`, p8 `1`).
///
/// `title` stays `None` — the book's `FPDF_GetPageLabel` gives no label name on any captured page, so a
/// title here would be invented rather than read. A page that prints no folio contributes nothing, which
/// is the cover, the imprint and the copyright page.
pub fn printed_over(pages: &[extract::PageText], start: u32, end: u32) -> PrintedPages {
    let folios: Vec<&str> = pages
        .iter()
        .filter(|page| page.n >= start && page.n <= end)
        .filter_map(|page| page.folio.as_deref())
        .collect();

    PrintedPages {
        title: None,
        start: folios.first().map(|folio| (*folio).to_string()),
        end: folios.last().map(|folio| (*folio).to_string()),
    }
}

/// One `map.yaml` entry, in the fields the structure pass and the caller between them
/// can supply.
///
/// `PartialEq` and not `Eq`: `confidence` is an `f64` (`00280` step 4), and a float has no `Eq`. Nothing
/// here needed one — no `MapEntry` sits in a `BTreeMap` or a `HashSet` — so the derive loses a bound
/// rather than the score losing its precision.
#[derive(Debug, Clone, PartialEq)]
pub struct MapEntry {
    pub title: String,
    pub level: i32,
    /// `None` on a sectioned source, where pages are not physical.
    pub start_page: Option<u32>,
    pub end_page: Option<u32>,
    /// `"start-end"`, or `None` on a sectioned source.
    pub page_range: Option<String>,
    pub printed: PrintedPages,
    /// **Whether the entry's pages carry a text layer**, and the reason it is a field and not a claim is that it was
    /// one for a while: [`MapEntry::from_structure`] wrote `true` wherever an entry carried pages, so a book with no
    /// text layer at all reported `true` on every page of it — measured on `data/input/Britannica_Volume_7_no_text_layer.pdf`
    /// on 2026-12-21, **nine pages** rendered from the Britannica sample with the images unprocessed, where `pdftotext`
    /// returns **9** characters and the map still read `true` on all nine.
    ///
    /// A caller that has the pages measures it: [`extract::engine::layer::over`] over the entry's own range, chained
    /// with [`MapEntry::with_raw_text`]. The default stays `true` because [`from_structure`] is a transcription of a
    /// structure pass that holds no page text on the outline leg, and a transcription that guesses is worse than one
    /// that says nothing — but the three production routes all measure it now.
    pub raw_text_available: bool,
    pub source_range: Option<String>,
    pub source_locations: Option<Vec<String>>,
    pub outline_headings: Option<Vec<String>>,
    /// `00278` — whether the title is the pipeline's own. Emitted **only when true**, so an
    /// outline book's entries block is byte-identical to the reference's and the two legs are
    /// told apart in `map.yaml` without a key appearing on every entry.
    pub title_generated: bool,
    /// `00280` step 4 — how far the pipeline trusts what it wrote for this chunk, the **weakest page**
    /// in its range (`extract::engine::confidence::over`). Emitted **only when present**, on the same
    /// precedent as `title_generated`: a sectioned source has no physical pages and gets no number, so
    /// the capture's entries block does not move.
    ///
    /// **Per chunk and not per page.** `00280` asks for both, and the per-page half needs an artefact the
    /// entry does not have — `map.yaml` is one entry per chunk and a chunk spans pages — which is an
    /// archive-format change and `docs/adr/` holds it. This is the smaller half, and it is what
    /// `00298`'s review queue and `00296`'s distribution read.
    pub confidence: Option<f64>,
    /// **The markdown topics this chapter carries** (task `00339`, the reader, 2026-12-18).
    ///
    /// *"do we have the information in the yaml file on how many chunk files in markdown (topics) belong to a
    /// single chapter? This information will be useful for when the user asks cruncher about a certain topic, the
    /// LLM needs to be aware of the chapter boundary to decide if they will process all the chunks in that
    /// boundary or some of the chunks but at least they will know the boundaries of the chapter."*
    ///
    /// **Absent unless the chapter carries more than one**, on the same precedent as `title_generated` and
    /// `confidence`: a chapter the book prints as one block has one topic and the whole chapter, so the key on
    /// every record would say nothing that `page_range` does not already say. `None` on a sectioned source.
    pub topics: Option<Vec<crate::topics::Topic>>,
    /// **The names of the book's vocabulary that this chapter's pages carry** (task `00339`, step 4, the reader,
    /// 2026-12-18: *"the yaml will have the chunk representing which page ranges, which topics, and which tags"*).
    ///
    /// **Names, and not the definitions.** [`crate::tags::Tag`] carries the pages a term prints on and how often
    /// it prints, and that is written **once, at the document level**, in the `tags:` block — so a term's pages are
    /// not repeated on every chapter that prints it. One vocabulary in one place is the answer to the second of the
    /// three kinds of bloat the task file names.
    ///
    /// **Absent when the chapter carries none**, on the same precedent as every key above: a chapter whose pages
    /// print no term over the bar has no tags to say, and `tags: []` on every record would be a key saying nothing.
    /// `None` on a sectioned source, which has no physical pages for the vocabulary to be read off.
    pub tags: Option<Vec<String>>,
}

impl MapEntry {
    /// The paged leg: physical pages on both sides of the record.
    ///
    /// `confidence` arrives already computed — the caller holds the page facts and this module does not
    /// reach for them, so `from_structure` stays a transcription of the structure pass. Pass `None` and
    /// the key is absent, which is what a caller with no page facts has.
    pub fn from_structure(entry: &StructureEntry, printed: PrintedPages, confidence: Option<f64>) -> Self {
        MapEntry {
            title: normalize_title(&entry.title),
            level: entry.level,
            start_page: Some(entry.start_page),
            end_page: Some(entry.end_page),
            page_range: Some(entry.page_range.clone()),
            printed,
            raw_text_available: true,
            source_range: None,
            source_locations: None,
            outline_headings: if entry.has_grouped_headings() {
                Some(entry.outline_headings.iter().map(|heading| normalize_title(heading)).collect())
            } else {
                None
            },
            title_generated: entry.generated,
            confidence,
            topics: None,
            // **The vocabulary is a book-wide arithmetic** ([`crate::tags`]), so a caller that has not taken it
            // over the whole book has no names to give — the same reason `confidence` arrives already computed.
            tags: None,
        }
    }

    /// **The text layer, measured by the caller and not assumed by this module**, and the setter exists so the twelve
    /// test sites that transcribe a structure pass keep reading `true` while the three production routes measure it.
    #[must_use]
    pub fn with_raw_text(mut self, present: bool) -> Self {
        self.raw_text_available = present;
        self
    }

    /// The sectioned leg: no physical pages, and the source range the file names give.
    pub fn from_section(section: &Section, source_locations: Option<Vec<String>>) -> Self {
        MapEntry {
            title: normalize_title(&section.title),
            level: section.level,
            start_page: section.start_page.filter(|page| *page >= 0).map(|page| page as u32),
            end_page: section.end_page.filter(|page| *page >= 0).map(|page| page as u32),
            page_range: None,
            printed: PrintedPages::default(),
            raw_text_available: section.source_range.is_some(),
            source_range: section.source_range.clone(),
            source_locations: source_locations.filter(|locations| !locations.is_empty()),
            outline_headings: None,
            title_generated: false,
            // A sectioned source has no physical pages, so there is no page to score and no number to
            // emit — which is the case the key's "only when present" rule exists for.
            confidence: None,
            topics: None,
            tags: None,
        }
    }

    /// **The physical pages this entry covers, enumerated** (task `00336`, the reader, 2026-12-18).
    ///
    /// *"I prefer yaml to hold the actual pages and not use - to represent a range, so in this case it will not be
    /// 20-25, it will be pages 20,21,22,23,24,25 for that chunk recorded in the yaml. That way it will reduce
    /// guess work for the LLM to deduce that a page was in the range by doing the math."*
    ///
    /// **The pages are the book's and not a copy's**, which is what makes this safe for both: `map.yaml` is one
    /// record per structure entry and the structure pass runs once, so the same records describe the canonical
    /// edition and the derived one. `None` on a sectioned source, where pages are not physical.
    ///
    /// **An inverted pair prints the page it opens on**, not an empty range: the span is the fact and an end
    /// before the start is the structure pass saying the entry covers the page it opens on.
    #[must_use]
    pub fn pages(&self) -> Option<Vec<u32>> {
        let start = self.start_page?;
        let end = self.end_page?.max(start);

        Some((start..=end).collect())
    }

    /// **`"start-end"`, derived from the same pair [`Self::pages`] enumerates** (task `00336`, leg 2).
    ///
    /// The written file derives it rather than printing [`Self::page_range`], so the two keys cannot disagree
    /// about which pages an entry covers — one source of truth, spelled the two ways a reader needs. Four
    /// readers parse the dash form and stay untouched: `summarize::run::parse_page_range`,
    /// `summarize::polished::page_range`, `commands::summarise::map_page_range` and `commands::inspect`.
    #[must_use]
    pub fn page_range_text(&self) -> Option<String> {
        let start = self.start_page?;
        let end = self.end_page?.max(start);

        Some(format!("{start}-{end}"))
    }
}

/// The per-page confidence artefact (`00302`): one `<page>\t<score>` line per
/// page, the score `extract::engine::confidence::of` computed for that page, at
/// the same two decimals the per-chunk key above is emitted with. The format is
/// `docs/adr/per-page-confidence.md`'s; the archive crate reads it back
/// (`parse_confidence`) and tolerates its absence on entries written before it.
pub fn confidence_tsv(pages: &[extract::engine::map::PageFacts]) -> String {
    let mut out = String::from("# page\tconfidence\n");
    for page in pages {
        out.push_str(&format!("{}\t{:.2}\n", page.n, extract::engine::confidence::of(page)));
    }
    out
}

/// The block PyYAML writes for `entries`: keys sorted, lists as block sequences.
pub fn emit(entries: &[MapEntry]) -> String {
    let mut out = String::from("entries:\n");
    for entry in entries {
        let mut fields: Vec<(String, Vec<String>)> = vec![
            // **The count is the length of the enumeration** (task `00336`, leg 2), so the two keys cannot
            // disagree about how many pages an entry covers — and an inverted pair counts as the one page it
            // opens on rather than underflowing, which is what the measurement caught.
            ("actual_page_count".into(), match entry.pages() {
                Some(pages) => vec![format!("{}", pages.len())],
                None => vec!["null".to_string()],
            }),
            ("end_page".into(), number(entry.end_page)),
            ("end_pdf_page".into(), number(entry.end_page)),
            ("end_printed_page".into(), vec![scalar(entry.printed.end.as_deref())]),
            ("level".into(), vec![format!("{}", entry.level)]),
            // **The pages are enumerated, and the range is derived from the same pair** (task `00336`, leg 2,
            // the reader, 2026-12-18) — *"I prefer yaml to hold the actual pages and not use - to represent a
            // range … That way it will reduce guess work for the LLM to deduce that a page was in the range by
            // doing the math."* Measured over the carried **357** records: **354** cover one page, **2** cover
            // two and **1** covers seven, so enumerating every page costs **8** extra lines over the whole book.
            ("page_range".into(), vec![scalar(entry.page_range_text().as_deref())]),
            ("raw_text_available".into(), vec![if entry.raw_text_available { "true" } else { "false" }.to_string()]),
            ("start_page".into(), number(entry.start_page)),
            ("start_pdf_page".into(), number(entry.start_page)),
            ("start_printed_page".into(), vec![scalar(entry.printed.start.as_deref())]),
            ("summary_available".into(), vec!["false".to_string()]),
            ("summary_page_range_pdf".into(), vec!["null".to_string()]),
            ("summary_page_range_printed".into(), vec!["null".to_string()]),
            ("summary_scope".into(), vec!["null".to_string()]),
            ("title".into(), vec![scalar(Some(entry.title.as_str()))]),
            ("title_pdf_page".into(), number(entry.start_page)),
            ("title_printed_page".into(), vec![scalar(entry.printed.title.as_deref())]),
        ];
        // **The record's own pages**, one line each, sorted into place with the rest (task `00336`, leg 2).
        if let Some(pages) = entry.pages() {
            fields.push((
                "pages".into(),
                pages.iter().map(|page| format!("{page}")).collect::<Vec<String>>(),
            ));
        }
        if let Some(range) = &entry.source_range {
            fields.push(("source_range".into(), vec![scalar(Some(range.as_str()))]));
        }
        if let Some(locations) = &entry.source_locations {
            fields.push(("source_locations".into(), locations.iter().map(|l| scalar(Some(l.as_str()))).collect()));
        }
        if let Some(headings) = &entry.outline_headings {
            fields.push(("outline_headings".into(), headings.iter().map(|h| scalar(Some(h.as_str()))).collect()));
        }
        if entry.title_generated {
            fields.push(("title_generated".into(), vec!["true".to_string()]));
        }
        if let Some(confidence) = entry.confidence {
            // Two decimals, the register the score is reported in: `00280`'s weights are measured shares
            // of 1.0 and a page's score is `1.0 - loss`, so a third decimal is noise a reader cannot check.
            // `title_generated` sets the precedent — the key is emitted **only when present**, so a
            // sectioned source and a caller with no page facts get an entries block that does not move.
            fields.push(("confidence".into(), vec![format!("{confidence:.2}")]));
        }
        // **How many markdown files this chapter carries** (task `00339`, the reader, 2026-12-18). The count is
        // the length of the block below, on the same rule `actual_page_count` takes off `pages:` — so the number
        // and the list cannot disagree about how much of the derived copy belongs to this chapter.
        if let Some(topics) = &entry.topics {
            fields.push(("markdown_chunks".into(), vec![format!("{}", topics.len())]));
        }
        // **The tag names, and the definitions stay at the document level** (task `00339`, step 4). A plain list
        // of scalars, so the flat path above carries it and `"tags"` sorts into place among the record's own keys —
        // after `summary_*` and before `title` — with no special case here. `scalar` is the quoting the other
        // name lists take, and a term can be any word the book prints.
        if let Some(tags) = &entry.tags {
            fields.push(("tags".into(), tags.iter().map(|tag| scalar(Some(tag.as_str()))).collect()));
        }
        fields.sort_by(|left, right| left.0.cmp(&right.0));
        for (index, (name, values)) in fields.iter().enumerate() {
            let indent = if index == 0 { "- " } else { "  " };
            match values.len() {
                0 => {
                    out.push_str(indent);
                    out.push_str(name);
                    out.push_str(": []\n");
                }
                1 => {
                    out.push_str(indent);
                    out.push_str(name);
                    out.push_str(": ");
                    out.push_str(&values[0]);
                    out.push('\n');
                }
                _ => {
                    out.push_str(indent);
                    out.push_str(name);
                    out.push_str(":\n");
                    for value in values {
                        out.push_str("  - ");
                        out.push_str(value);
                        out.push('\n');
                    }
                }
            }
        }

        // **The topics, nested, and written after the flat fields** (task `00339`, the reader, 2026-12-18). The
        // loop above carries `name: [values]` and cannot carry a record inside a record, and `"title" < "topics"`
        // in the sort puts this key last among the record's own anyway — so writing it here is the order the sort
        // would have chosen rather than an exception to it.
        //
        // **Every topic enumerates its own pages**, which is the reader's standing rule — *"I prefer yaml to hold
        // the actual pages and not use - to represent a range"* — at the topic grain, and it is affordable for the
        // reason it was affordable at the chapter grain: the topics **tile** the chapter, so every page appears
        // once per chapter and the whole book costs the **365** pages it has, not one per page per topic.
        if let Some(topics) = &entry.topics {
            out.push_str("  topics:\n");
            for topic in topics {
                out.push_str("  - title: ");
                out.push_str(&scalar(Some(topic.title.as_str())));
                out.push('\n');
                // **The pages are written the way the record's own pages are written** — bare numbers, not
                // quoted ones. `scalar` quotes anything that parses as a number, which is right for a title that
                // happens to be digits and wrong here: the record above prints `start_page: 5` bare through
                // `number`, so a topic printing `'5'` would put two spellings of one fact in one record.
                out.push_str("    start_page: ");
                out.push_str(&number(topic.start_page)[0]);
                out.push('\n');
                out.push_str("    end_page: ");
                out.push_str(&number(topic.end_page)[0]);
                out.push('\n');
                // **The pages are enumerated only where the topic has one**, which is the reader's own rule and
                // the measurement that made it affordable: the model labels 437 `paragraph_title` regions over
                // 257 pages against 1 266 level-2 headings, so about a third carry a page and the rest say so.
                if let (Some(start), Some(end)) = (topic.start_page, topic.end_page) {
                    out.push_str("    pages:\n");
                    for page in start..=end {
                        out.push_str("    - ");
                        out.push_str(&page.to_string());
                        out.push('\n');
                    }
                }
            }
        }
    }
    out
}

/// The disclosure the reader put **once** in the aggregated metadata (task `00288`): the per-chunk line
/// `*Title added by the pipeline — not in the original ebook.*` left the chunks, and the document block
/// carries the same fact once, while the per-entry `title_generated` flag stays the fact saying
/// **which** entries are additions. The sample's `metadata.json` is the same rule in JSON: *"that note
/// appears here, once, and not inside any chunk."* Measured on the book: **357 of 357** entries are
/// generated, so the note is in force on every run of this route.
const TITLE_NOTE: &str = "Where a stretch carries no title of its own the pipeline names it and marks it generated — title_generated marks those entries, and the note appears here, once, and not inside any chunk";

/// The note line, when any entry's title is an addition — a book whose titles are all the book's own
/// carries no note. In [`emit_file`] it sorts after `entries:`; in [`emit_document`] it goes in among the
/// fact keys, because the file's top-level order stays sorted (task `00244`, Phase 7).
fn title_note(entries: &[MapEntry]) -> Option<String> {
    entries
        .iter()
        .any(|entry| entry.title_generated)
        .then(|| format!("title_note: {}\n", scalar(Some(TITLE_NOTE))))
}

/// The whole file, for a source whose only blocks are the document name and entries.
pub fn emit_file(document_name: &str, entries: &[MapEntry]) -> String {
    let note = title_note(entries).unwrap_or_default();
    format!("document: {}\n{}{}", scalar(Some(document_name)), emit(entries), note)
}

/// The whole `map.yaml`, with the facts the extraction service supplied (task 00244,
/// Phase 7): page numbering and printed-page labels, the extraction-quality pass,
/// structure detection and warnings — blocks only the PDF engine can produce.
///
/// **Why appending keeps the file sorted.** PyYAML writes top-level keys in sorted order,
/// and `document` and `entries` are already the first two alphabetically, so every fact key
/// (`extraction_quality`, `ocr_pages`, `outline_destination_checks`, `page_numbering`,
/// `processed_at`, `structure_detection`, `total_pages`, `total_pdf_pages`, `warnings`)
/// sorts after them. Concatenation therefore produces the same key order without a merge
/// step, and the facts are emitted with their keys sorted at every depth.
///
/// **Why the facts are written by hand rather than serialised.** Two measured reasons, both
/// against `serde_yaml` (2026-12-14):
///
/// - **Its resolver is not PyYAML's.** `serde_yaml` writes the timestamp `2026-12-14T06:27:22`
///   plain and `yes` plain; PyYAML quotes both, because its resolver reads them back as a
///   timestamp and a boolean. A plain `yes` written here is read by Python as `True`, and a
///   plain timestamp is read back as a date rather than the string it is.
/// - **Feature unification decides the key order.** `serde_json::Map` is a `BTreeMap` when no
///   crate in the build asks for `preserve_order` and an insertion-ordered map when one does, so
///   the same facts rendered sorted or in the order the service answered depending on what else
///   was compiled — `cargo test -p chunk` passed the ordering test where `cargo test
///   --workspace` failed it.
///
/// **Bytes, again.** PyYAML folds long scalars at 84 columns and emits `&id001` anchors for a
/// repeated object; this emitter does neither. The claim is interop — Python parses what this
/// writes and the values are identical — and `crates/chunk`'s parity test measures it against a
/// real entry.
pub fn emit_document(
    document_name: &str,
    entries: &[MapEntry],
    facts: &serde_json::Map<String, serde_json::Value>,
) -> String {
    let mut out = format!("document: {}\n{}", scalar(Some(document_name)), emit(entries));
    // **The disclosure is document-level** (task `00288`), inserted into the facts so the sorted-key
    // order holds: `title_note` sorts after `target_characters` and before `total_pages`.
    if title_note(entries).is_some() {
        let mut with_note = facts.clone();
        with_note.insert("title_note".into(), serde_json::Value::String(TITLE_NOTE.to_string()));
        out.push_str(&emit_mapping(&with_note, 0));
        return out;
    }
    // An empty facts map is nothing to append, not a flow-style `{}`.
    if !facts.is_empty() {
        out.push_str(&emit_mapping(facts, 0));
    }
    out
}

/// One mapping, keys sorted, at `indent` columns: `key: scalar`, `key:` followed by a nested
/// block, or `key: []` / `key: {}` when it holds nothing.
fn emit_mapping(facts: &serde_json::Map<String, serde_json::Value>, indent: usize) -> String {
    let mut keys: Vec<&String> = facts.keys().collect();
    keys.sort();
    let pad = " ".repeat(indent);
    keys.into_iter()
        .fold(String::new(), |mut out, key| {
            let value = facts.get(key.as_str()).unwrap_or(&serde_json::Value::Null);
            out.push_str(&emit_value(key.as_str(), value, indent, &pad));
            out
        })
}

fn emit_value(key: &str, value: &serde_json::Value, indent: usize, pad: &str) -> String {
    match value {
        serde_json::Value::Null => format!("{pad}{key}: null\n"),
        serde_json::Value::Bool(flag) => format!("{pad}{key}: {}\n", flag),
        serde_json::Value::Number(number) => format!("{pad}{key}: {number}\n"),
        serde_json::Value::String(text) => format!("{pad}{key}: {}\n", scalar(Some(text.as_str()))),
        serde_json::Value::Array(items) if items.is_empty() => format!("{pad}{key}: []\n"),
        serde_json::Value::Object(object) if object.is_empty() => format!("{pad}{key}: {{}}\n"),
        // A sequence: PyYAML puts the dashes at the key's own column, not one deeper.
        serde_json::Value::Array(items) => items.iter().fold(format!("{pad}{key}:\n"), |mut out, item| {
            match item {
                serde_json::Value::Object(object) => {
                    let block = emit_mapping(object, indent + 2);
                    // The first key sits on the dash line — `  - pdf_page: 3` — and the rest of
                    // the block keeps the deeper column it was emitted at.
                    let deep = " ".repeat(indent + 2);
                    let body = block.strip_prefix(deep.as_str()).unwrap_or(block.as_str());
                    match body.find('\n') {
                        Some(split) => {
                            out.push_str(&format!("{pad}- {}\n", &body[..split]));
                            // The rest keeps the column it was emitted at; the newline the dash
                            // line ended with is not written twice.
                            out.push_str(&body[split + 1..]);
                        }
                        None => out.push_str(&format!("{pad}- {body}\n")),
                    }
                    out
                }
                other => out + &format!("{pad}- {}\n", inline(other)),
            }
        }),
        serde_json::Value::Object(object) => format!("{pad}{key}:\n{}", emit_mapping(object, indent + 2)),
    }
}

/// A scalar inside a sequence: the same quoting the keys use.
fn inline(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => scalar(Some(text.as_str())),
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(flag) => flag.to_string(),
        serde_json::Value::Number(number) => number.to_string(),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => "{}".to_string(),
    }
}

fn number(page: Option<u32>) -> Vec<String> {
    vec![page.map(|page| page.to_string()).unwrap_or_else(|| "null".to_string())]
}

/// One YAML scalar: plain when PyYAML would leave it plain, single-quoted otherwise.
fn scalar(value: Option<&str>) -> String {
    match value {
        None => "null".to_string(),
        Some(text) if needs_quotes(text) => format!("'{}'", text.replace('\'', "''")),
        Some(text) => text.to_string(),
    }
}

const RESERVED: [&str; 14] = [
    "true", "False", "TRUE", "false", "FALSE", "yes", "Yes", "YES", "no", "No", "NO",
    "null", "Null", "NULL",
];

/// PyYAML's timestamp resolver: a bare `YYYY-M-D`, or one followed by a time. Such a scalar
/// resolves to a timestamp *type*, so PyYAML quotes it to keep it a string — measured
/// 2026-12-14: the `processed_at` stamp written plain came back from `yaml.safe_load` as a
/// `datetime`, not the string the pipeline holds.
fn looks_like_timestamp(text: &str) -> bool {
    let bytes = text.as_bytes();
    let digits = |from: usize, count: usize| from + count <= bytes.len() && bytes[from..from + count].iter().all(u8::is_ascii_digit);
    let digit = |index: usize| bytes.get(index).is_some_and(u8::is_ascii_digit);

    if !digits(0, 4) || bytes.get(4) != Some(&b'-') || !digit(5) {
        return false;
    }
    let month = usize::from(digit(6)) + 1; // one or two digits
    let dash = 4 + month + 1;
    if bytes.get(dash) != Some(&b'-') || !digit(dash + 1) {
        return false;
    }
    let day = dash + 2 + usize::from(digit(dash + 2));
    // A bare date resolves as a timestamp; a time follows a `T`, `t` or a space.
    let rest = &text[day..];
    rest.is_empty()
        || rest.starts_with(['T', 't', ' ']) && rest.chars().nth(1).is_some_and(|c| c.is_ascii_digit())
}

fn needs_quotes(text: &str) -> bool {
    if text.is_empty() || text.trim() != text {
        return true;
    }
    if RESERVED.contains(&text) || text.parse::<i64>().is_ok() || text.parse::<f64>().is_ok() {
        return true;
    }
    if text.chars().any(|c| matches!(c, '\n' | '\r' | '\t')) {
        return true;
    }
    if looks_like_timestamp(text) {
        return true;
    }
    if "-?:,[]{}#&*!|>'\"%@`".contains(text.chars().next().unwrap_or(' ')) {
        return true;
    }
    // A colon or a comment marker inside the scalar changes how it reads.
    text.contains(": ") || text.contains(" #") || text.ends_with(':')
}

#[cfg(test)]
mod tests {
    use super::*;
    use extract::OutlineEntry;

    #[test]
    fn confidence_tsv_carries_one_line_per_page_in_order() {
        // Task `00302`'s emission: the header the archive parser skips, then one
        // tab-separated line per page in the order the facts arrive, scores at
        // the two-decimal register the per-chunk key uses.
        let page = |n: u32| extract::engine::map::PageFacts { baseline_columns: false,
            n,
            text: "Ordinary body text with enough words to read as a page of prose here.".to_string(),
            ocr: false,
            label: None,
            images: 0,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: Vec::new(),
            edges: Vec::new(),
            spans: Vec::new(),
        };
        let tsv = confidence_tsv(&[page(1), page(2)]);
        let mut lines = tsv.lines();
        assert_eq!(lines.next(), Some("# page\tconfidence"));
        for (line, want_page) in lines.zip([1_u32, 2]) {
            let (page, score) = line.split_once('\t').expect("tab-separated");
            assert_eq!(page.parse::<u32>().expect("page number"), want_page);
            assert!(score.parse::<f64>().is_ok_and(|s| (0.0..=1.0).contains(&s)), "score in range: {score}");
            assert_eq!(score.matches('.').count(), 1);
            assert_eq!(score.split('.').nth(1).map(str::len), Some(2), "two decimals");
        }
        assert_eq!(confidence_tsv(&[]), "# page\tconfidence\n", "no pages, header only");
    }

    #[test]
    fn scalars_are_quoted_the_way_pyyaml_quotes_them() {
        assert_eq!(scalar(Some("Alice In Wonderland")), "Alice In Wonderland");
        assert_eq!(scalar(Some("- David Icke -")), "'- David Icke -'");
        assert_eq!(scalar(Some("Recommended reading:")), "'Recommended reading:'");
        assert_eq!(scalar(Some("REPTILIANS: WHY THEY ARE OBSESSED")), "'REPTILIANS: WHY THEY ARE OBSESSED'");
        // A quote or tilde inside a plain scalar is legal, and PyYAML leaves it plain.
        assert_eq!(scalar(Some("Welcome to David Icke's WebSite ~ www.davidicke.com")),
                "Welcome to David Icke's WebSite ~ www.davidicke.com");
        assert_eq!(scalar(Some("true")), "'true'");
        assert_eq!(scalar(None), "null");
    }

    #[test]
    fn entries_carry_the_fields_the_capture_records() {
        let entry = MapEntry::from_structure(
            &StructureEntry {
                title: "Chapter One".to_string(),
                level: 1,
                start_page: 1,
                end_page: 6,
                page_range: "1-6".to_string(),
                outline_headings: vec!["Chapter One".to_string()],
                content: None,
                generated: false, front_matter: false,
            },
            PrintedPages::default(), None,
        );
        let block = emit(std::slice::from_ref(&entry));
        assert!(block.starts_with("entries:\n- actual_page_count: 6\n"), "{block}");
        assert!(block.contains("  page_range: 1-6\n"));
        assert!(block.contains("  title_printed_page: null\n"));
        assert!(block.contains("  summary_available: false\n"));
        // Sorted, the way PyYAML writes them. **A block sequence's items are not keys**, so `  - 1` is skipped
        // and the first entry's own `- actual_page_count` keeps its name.
        let names: Vec<&str> = block
            .lines()
            .skip(1)
            .filter(|line| !line.starts_with("  - "))
            .map(|line| line.trim_start().trim_start_matches("- ").split(':').next().unwrap())
            .collect();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted);
    }

    /// **The record enumerates its own pages** (task `00336`, leg 2, the reader, 2026-12-18) — *"I prefer yaml to
    /// hold the actual pages and not use - to represent a range … That way it will reduce guess work for the LLM
    /// to deduce that a page was in the range by doing the math."* The reader's own example is **20 to 25**, so
    /// the six pages are named and the range is derived from the same pair rather than written beside it.
    #[test]
    fn the_record_names_every_page_and_derives_the_range_from_the_same_pair() {
        let entry = MapEntry {
            start_page: Some(20),
            end_page: Some(25),
            ..MapEntry::from_structure(
                &StructureEntry {
                    title: "Chapter".to_string(), level: 1, start_page: 20, end_page: 25,
                    page_range: "20-25".to_string(), outline_headings: Vec::new(),
                    content: None, generated: false, front_matter: false,
                },
                PrintedPages::default(), None,
            )
        };

        assert_eq!(entry.pages().as_deref(), Some([20, 21, 22, 23, 24, 25].as_slice()));
        assert_eq!(entry.page_range_text().as_deref(), Some("20-25"));

        let block = emit(std::slice::from_ref(&entry));
        assert!(block.contains("  pages:\n"), "the pages are a block sequence: {block}");
        for page in 20..=25 {
            assert!(block.contains(&format!("  - {page}\n")), "page {page} is named: {block}");
        }
        assert!(block.contains("  page_range: 20-25\n"), "the range is still a range for the four dash readers");
    }

    /// **The front matter's record names all seven pages**, which is the only entry in the carried book that
    /// covers more than two — measured: **354** records cover one page, **2** cover two, **1** covers seven, and
    /// the enumeration costs **8** extra lines over the whole book.
    #[test]
    fn the_front_of_the_book_lists_its_own_seven_pages() {
        let entry = MapEntry::from_structure(
            &StructureEntry {
                title: "Front matter".to_string(), level: 0, start_page: 1, end_page: 7,
                page_range: "1-7".to_string(), outline_headings: Vec::new(),
                content: None, generated: true, front_matter: true,
            },
            PrintedPages::default(), None,
        );

        assert_eq!(entry.pages().as_deref(), Some((1..=7).collect::<Vec<u32>>().as_slice()));
        assert!(emit(std::slice::from_ref(&entry)).contains("  - 7\n"));
    }

    /// **A sectioned source has no pages, so neither key appears** — the same "only when present" precedent
    /// `title_generated` and `confidence` set, and the reason an EPUB's entries block does not move.
    #[test]
    fn a_sectioned_entry_has_no_pages_and_no_range() {
        let section = extract::Section {
            title: "Chapter One".to_string(),
            content: "The body.".to_string(),
            start_page: None,
            end_page: None,
            level: 0,
            source_range: None,
            source_locations: Vec::new(),
        };
        let entry = MapEntry::from_section(&section, None);

        assert_eq!(entry.pages(), None);
        assert_eq!(entry.page_range_text(), None);

        let block = emit(std::slice::from_ref(&entry));
        assert!(!block.contains("pages"), "no page key on a source that has no pages: {block}");
        assert!(block.contains("  page_range: null\n"));
    }

    /// **An inverted pair prints the page it opens on**, not an empty range: the span is the fact and an end
    /// before the start is the structure pass saying the entry covers the page it opens on. **The written range
    /// is derived, not copied**, so the two keys cannot disagree — the structure entry said `"9-4"` and the file
    /// says `"9-9"`, which is the drift the derivation exists to remove.
    #[test]
    fn an_inverted_pair_is_the_page_it_opens_on_and_not_an_empty_range() {
        let entry = MapEntry::from_structure(
            &StructureEntry {
                title: "Chapter".to_string(), level: 1, start_page: 9, end_page: 4,
                page_range: "9-4".to_string(), outline_headings: Vec::new(),
                content: None, generated: false, front_matter: false,
            },
            PrintedPages::default(), None,
        );

        assert_eq!(entry.pages().as_deref(), Some([9].as_slice()));
        assert_eq!(entry.page_range_text().as_deref(), Some("9-9"));
        assert!(!emit(std::slice::from_ref(&entry)).contains("9-4"), "the entry's own range is not printed");
    }

    #[test]
    fn a_list_is_a_block_sequence_at_the_key_indent() {
        let entry = MapEntry::from_structure(
            &StructureEntry {
                title: "Chapter One".to_string(),
                level: 1,
                start_page: 7,
                end_page: 8,
                page_range: "7-8".to_string(),
                outline_headings: vec!["Chapter One".to_string(), "Section A".to_string()],
                content: None,
                generated: false, front_matter: false,
            },
            PrintedPages::default(), None,
        );
        let block = emit(std::slice::from_ref(&entry));
        assert!(block.contains("  outline_headings:\n  - Chapter One\n  - Section A\n"), "{block}");
        assert_eq!(entry.level, 1);
    }

    #[test]
    fn the_facts_are_appended_and_the_whole_document_stays_sorted() {
        // Phase 7: the entries this crate derived, the facts the PDF engine supplied.
        let mut facts = serde_json::Map::new();
        facts.insert("warnings".into(), serde_json::json!(["a warning"]));
        facts.insert("total_pages".into(), serde_json::json!(476));
        facts.insert("processed_at".into(), serde_json::json!("2026-12-14T05:17:57.969391"));
        facts.insert("page_numbering".into(), serde_json::json!({"content_start_pdf_page": 13}));

        let entry = MapEntry::from_structure(
            &StructureEntry {
                title: "Chapter One".to_string(), level: 1, start_page: 1, end_page: 12,
                page_range: "1-12".to_string(), outline_headings: vec!["Chapter One".to_string()],
                content: None,
                generated: false, front_matter: false,
            },
            PrintedPages::default(), None,
        );
        let document = emit_document("book.pdf", std::slice::from_ref(&entry), &facts);

        // Top-level keys, in the order they were written.
        let keys: Vec<&str> = document
            .lines()
            // A top-level key starts at column 0 with a letter; an entry's own lines start
            // with `- ` or with indentation, and a folded continuation is indented too.
            .filter(|line| line.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && line.contains(':'))
            .map(|line| line.split(':').next().unwrap_or(line))
            .collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted, "{keys:?}");
        assert_eq!(keys.first().copied(), Some("document"));
        assert!(document.contains("entries:\n- actual_page_count: 12\n"), "{document}");
        assert!(document.contains("warnings:\n- a warning\n"), "{document}");
        assert!(document.contains("page_numbering:\n  content_start_pdf_page: 13\n"), "{document}");
        // An entry with no facts is the two blocks and nothing else — not a flow-style `{}`.
        assert_eq!(emit_file("book.pdf", &[]), "document: book.pdf\nentries:\n");
    }

    /// **The disclosure is carried once, in the document block** (task `00288`): the reader's rule puts
    /// the remark once in the aggregated metadata, and the per-entry `title_generated` flag stays the
    /// fact saying which entries are additions. The note sorts among the fact keys — after
    /// `target_characters`, before `total_pages` — keeping the file's top-level order sorted, and a book
    /// whose titles are all the book's own carries no note at all.
    #[test]
    fn the_generated_title_note_is_carried_once_and_sorts_among_the_facts() {
        let mut facts = serde_json::Map::new();
        facts.insert("target_characters".into(), serde_json::json!(2000));
        facts.insert("total_pages".into(), serde_json::json!(365));

        let entry = MapEntry::from_structure(
            &StructureEntry {
                title: "A generated title".to_string(), level: 0, start_page: 1, end_page: 1,
                page_range: "1-1".to_string(), outline_headings: Vec::new(), content: None,
                generated: true, front_matter: false,
            },
            PrintedPages::default(), None,
        );
        let document = emit_document("book.pdf", std::slice::from_ref(&entry), &facts);

        assert_eq!(document.matches("title_note:").count(), 1, "{document}");
        let keys: Vec<&str> = document
            .lines()
            .filter(|line| line.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && line.contains(':'))
            .map(|line| line.split(':').next().unwrap_or(line))
            .collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted, "{keys:?}");
        assert!(
            document.contains("title_note: Where a stretch carries no title of its own the pipeline names it"),
            "{document}"
        );

        // **The book's own titles carry no note.**
        let plain = MapEntry::from_structure(
            &StructureEntry {
                title: "Frame of Reference".to_string(), level: 0, start_page: 1, end_page: 1,
                page_range: "1-1".to_string(), outline_headings: Vec::new(), content: None,
                generated: false, front_matter: false,
            },
            PrintedPages::default(), None,
        );
        let clean = emit_document("book.pdf", std::slice::from_ref(&plain), &facts);
        assert!(!clean.contains("title_note"), "{clean}");
    }

    /// The facts are quoted the way PyYAML resolves them, at every depth. Measured
    /// 2026-12-14: a serialiser wrote the `processed_at` stamp and `yes` plain, and Python read
    /// them back as a `datetime` and a boolean rather than as the strings the pipeline holds.
    #[test]
    fn the_facts_carry_the_quoting_pyyaml_resolves() {
        let mut facts = serde_json::Map::new();
        facts.insert("processed_at".into(), serde_json::json!("2026-12-14T06:27:22.391897"));
        facts.insert("total_pages".into(), serde_json::json!(476));
        facts.insert("page_numbering".into(), serde_json::json!({
            "printed_page_labels_embedded": true,
            "printed_page_offset": 0,
            "printed_page_map": [{"pdf_page": 13, "printed_page": "1"}, {"pdf_page": 14, "printed_page": "2"}],
        }));
        facts.insert("warnings".into(), serde_json::json!(["yes", "no", "a warning"]));

        let document = emit_document("book.pdf", &[], &facts);
        assert!(document.contains("processed_at: '2026-12-14T06:27:22.391897'\n"), "{document}");
        assert!(document.contains("total_pages: 476\n"), "{document}");
        assert!(document.contains("printed_page_labels_embedded: true\n"), "{document}");
        // A sequence sits at its key's own column, and the first key rides the dash.
        assert!(
            document.contains(
                "  printed_page_map:\n  - pdf_page: 13\n    printed_page: '1'\n  - pdf_page: 14\n    printed_page: '2'\n"
            ),
            "{document}"
        );
        // `yes` and `no` are booleans to PyYAML, so they are quoted.
        assert!(document.contains("warnings:\n- 'yes'\n- 'no'\n- a warning\n"), "{document}");
        // And the values round-trip: what Python reads back is what the service supplied.
        assert_eq!(document.lines().filter(|line| line.starts_with("processed_at")).count(), 1);
    }

    /// The reader's answer on the second page number — *"Read the printed folio"* — measured on the real
    /// book: p36 prints `30` and p37 prints `31`, so the entry carries both.
    #[test]
    fn the_printed_folios_of_an_entry_are_read_off_its_own_pages() {
        let pages = vec![
            extract::PageText { baseline_columns: false, n: 36, text: String::new(), ocr: false, images: 0, folio: Some("30".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 37, text: String::new(), ocr: false, images: 0, folio: Some("31".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ];

        let printed = printed_over(&pages, 36, 37);

        assert_eq!(printed.start.as_deref(), Some("30"));
        assert_eq!(printed.end.as_deref(), Some("31"));
        assert_eq!(printed.title, None, "the PDF gives no label name on any captured page");
    }

    /// **Read per page and never computed from a counter** — the arabic drift runs **−6 to +7** across the
    /// reference book, and the front matter is numbered in romans on the same footer as the body, so no
    /// constant serves it.
    #[test]
    fn the_front_matter_romans_are_read_and_not_computed() {
        let pages = vec![
            extract::PageText { baseline_columns: false, n: 4, text: String::new(), ocr: false, images: 0, folio: Some("iii".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 5, text: String::new(), ocr: false, images: 0, folio: Some("v".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 31, text: String::new(), ocr: false, images: 0, folio: Some("25".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ];

        assert_eq!(printed_over(&pages, 4, 5).start.as_deref(), Some("iii"), "the contents page");
        assert_eq!(printed_over(&pages, 4, 5).end.as_deref(), Some("v"), "the introduction, which the book's own contents lists");
        assert_eq!(printed_over(&pages, 31, 31).start.as_deref(), Some("25"), "p31 prints 25, six back");
    }

    /// A page that prints no folio contributes nothing, which is the cover, the imprint and the copyright
    /// page — and a stretch of none of them carries no printed numbers at all.
    #[test]
    fn a_page_with_no_folio_contributes_nothing() {
        let pages = vec![
            extract::PageText { baseline_columns: false, n: 1, text: String::new(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 2, text: String::new(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ];

        let printed = printed_over(&pages, 1, 2);

        assert_eq!(printed, PrintedPages::default());
    }

    /// A page outside the entry's range is not its folio, so the count is the entry's and not the book's.
    #[test]
    fn a_page_outside_the_entry_range_is_not_the_entrys_folio() {
        let pages = vec![
            extract::PageText { baseline_columns: false, n: 10, text: String::new(), ocr: false, images: 0, folio: Some("8".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 11, text: String::new(), ocr: false, images: 0, folio: Some("9".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            extract::PageText { baseline_columns: false, n: 12, text: String::new(), ocr: false, images: 0, folio: Some("10".to_string()), indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ];

        let printed = printed_over(&pages, 11, 12);

        assert_eq!(printed.start.as_deref(), Some("9"));
        assert_eq!(printed.end.as_deref(), Some("10"));
    }

    #[test]
    fn the_generated_name_is_recorded_on_the_entry_and_only_on_it() {
        let group = |generated: bool| StructureEntry {
            title: "Unstructured pages 1-4".to_string(), level: 0, start_page: 1, end_page: 4,
            page_range: "1-4".to_string(), outline_headings: Vec::new(), content: None, generated,
            front_matter: false,
        };
        let block = emit(std::slice::from_ref(&MapEntry::from_structure(&group(true), PrintedPages::default(), None)));
        assert!(block.contains("  title_generated: true\n"), "{}", block);

        let read = MapEntry::from_structure(
            &group(false), PrintedPages::default(), None,
        );
        assert!(!emit(std::slice::from_ref(&read)).contains("title_generated"),
                "an outline book's entries block stays byte-identical to the reference's");
    }

    /// The rendering does not depend on how the facts were built. `serde_json::Map` keeps
    /// insertion order when a crate in the build enables `preserve_order` and sorts when none
    /// does, so the same facts could render two ways across the workspace; PyYAML sorts, and
    /// the sort is done here (measured 2026-12-14: the test above passed or failed on that).
    #[test]
    fn the_facts_render_sorted_whichever_order_they_were_built_in() {
        let entry = MapEntry::from_structure(
            &StructureEntry {
                title: "Chapter One".to_string(), level: 1, start_page: 1, end_page: 12,
                page_range: "1-12".to_string(), outline_headings: Vec::new(), content: None, generated: false, front_matter: false,
            },
            PrintedPages::default(), None,
        );
        let mut shuffled = serde_json::Map::new();
        shuffled.insert("warnings".into(), serde_json::json!(["a warning"]));
        shuffled.insert("total_pages".into(), serde_json::json!(476));
        shuffled.insert("page_numbering".into(), serde_json::json!({"printed_page_offset": 2, "content_start_pdf_page": 13}));

        let mut ordered = serde_json::Map::new();
        ordered.insert("page_numbering".into(), serde_json::json!({"content_start_pdf_page": 13, "printed_page_offset": 2}));
        ordered.insert("total_pages".into(), serde_json::json!(476));
        ordered.insert("warnings".into(), serde_json::json!(["a warning"]));

        assert_eq!(
            emit_document("book.pdf", std::slice::from_ref(&entry), &shuffled),
            emit_document("book.pdf", std::slice::from_ref(&entry), &ordered),
            "the two documents are the same bytes"
        );
        let document = emit_document("book.pdf", std::slice::from_ref(&entry), &shuffled);
        // Nested keys are sorted too, which is what PyYAML writes.
        assert!(
            document.contains("  content_start_pdf_page: 13\n  printed_page_offset: 2\n"),
            "{document}"
        );
    }

    #[test]
    fn a_sectioned_entry_carries_null_pages_and_its_source_range() {
        let section = Section {
            title: "EPUB source pages 0-5".to_string(),
            content: "body".to_string(),
            start_page: None,
            end_page: None,
            level: 0,
            source_range: Some("0-5".to_string()),
            source_locations: vec!["page_0.html".to_string(), "page_1.html".to_string()],
        };
        let entry = MapEntry::from_section(&section, Some(section.source_locations.clone()));
        let block = emit(std::slice::from_ref(&entry));
        assert!(block.contains("  start_page: null\n"), "{block}");
        assert!(block.contains("  page_range: null\n"));
        assert!(block.contains("  source_range: 0-5\n"));
        assert!(block.contains("  source_locations:\n  - page_0.html\n  - page_1.html\n"), "{block}");
        assert!(entry.raw_text_available);
    }

    #[test]
    fn the_structure_pass_feeds_the_record() {
        let outline = vec![
            OutlineEntry { level: 1, title: "Chapter One".to_string(), page: 0 },
            OutlineEntry { level: 2, title: "Section A".to_string(), page: 4 },
        ];
        let entries = crate::structure::from_outline(&outline, 10);
        assert_eq!(entries.len(), 2);
        let record = MapEntry::from_structure(&entries[1], PrintedPages::default(), None);
        assert_eq!(record.title, "Section A");
        assert_eq!(record.start_page, Some(5));
        assert_eq!(record.end_page, Some(10));
    }
}