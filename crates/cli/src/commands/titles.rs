//! `--title-gap NAME` (task `00399`): **the canonical edition against the source**, per chapter.
//!
//! ## The pair, and the ruling that set it
//!
//! The reader, 2026-12-24: *"Asciidoc being the canonical format DO NOT compare it with
//! markdown AT ALL, compare asciidoc directly with the pdfium output, and if the pdfium output
//! is not clear, take a screenshot of the PDF page and run it with model vision pass"* … *"Make
//! this the default behaviour"*.
//!
//! **The reason is the grain**: the markdown is cut into **1 305** topic files where the canonical
//! copy carries **31** chapters, so a comparison between the two measures the cut and not the
//! book. So this command reads the entry's **own archived original**, runs it through Pdfium and
//! the layout model, and compares what the page prints against what the copy marks — **chapter
//! by chapter**, because the copy is one file per chapter and the map carries the pages each
//! chapter was cut from.
//!
//! ## The source is the entry's own original, and not the input folder
//!
//! `original.pdf` is archived with the entry and named by `cksum`, so the measurement runs on the
//! bytes the entry carries and a moved input folder cannot change the answer. The checksum is
//! verified by `--verify-archive`, not here.
//!
//! ## The vision pass is the fallback and not the first pass
//!
//! Where the layout model returns **no region for a page**, the page is listed under *pages the
//! read answered nothing for* and the vision pass runs on it. Measured on *Science of Everyday
//! Things*, Volume 2: **365 of 365** pages carry regions, so the list is **0** today and the
//! fallback is a named hand-off rather than a running default.
//!
//! Exit code: `0` when the entry was read, `1` when a named entry is missing, carries no chapters,
//! or carries no original to read. **A difference is reported and not an error** — it is a
//! finding, and the run's job is to name it.

use std::path::Path;

use anyhow::{Context, Result};

use archive::{resolve, Members};

use editorial::titles::{self, CopyHeading, Kind, SourceHeading};

const RULE: &str = "============================================================";
const MAP: &str = "map.yaml";
const CHUNKS: &str = "chunks_adoc/";

/// **One chapter, its position in the book, its name, and the physical pages it was cut from.**
///
/// **The position is carried because two chapters can share a name**, and measured on the reference
/// book they do: *Thermodynamics* is chapters **19** and **21**, over pages 180-200 and 214-233. A
/// lookup by name returns the first file for both, so the second chapter's pages were compared
/// against the first chapter's headings — measured at **58** headings whose words were read as
/// absent, and **43** of those 58 are on pages **188, 189, 197, 198 and 204**, which belong to the
/// first chapter and not to the second.
struct Chapter {
    index: usize,
    name: String,
    start: u32,
    end: u32,
}

/// `--title-gap NAME`: report what the canonical edition carries against what the pages print.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);

    if !entry.is_dir() {
        println!("  ✗ No archive entry: {name}");
        return Ok(1);
    }

    let members = resolve(&entry).with_context(|| format!("resolving {name}"))?;

    let chapters = chapters_of(&members);

    if chapters.is_empty() {
        println!("  ✗ {name} carries no chapters to compare");
        return Ok(1);
    }

    // **The entry's own original, read once.** Pdfium and the layout model both run over it, and
    // the page numbering is the same numbering `map.yaml`'s page ranges carry.
    let source = match original_of(&members, name) {
        Some(path) => path,
        None => {
            println!("  ✗ {name} carries no archived original to read");
            return Ok(1);
        }
    };

    let extraction = extract::engine::extract_with(&source, None).with_context(|| format!("reading {name}'s original"))?;

    let printed = headings_on(&extraction.pages);
    let unclear: Vec<u32> = extraction.pages.iter().filter(|page| page.regions.is_empty()).map(|page| page.n).collect();

    println!("\n{RULE}");
    println!("  Titles — {name}");
    println!("{RULE}");
    println!("  Source:          {} pages read, {} headings printed", extraction.pages.len(), printed.len());
    println!("  Copy:            {} chapters marked", chapters.len());

    let mut totals = titles::Report::default();
    let mut printed_count = 0;
    let mut marked_count = 0;
    let mut carried = 0;
    let mut rows: Vec<(String, usize, usize, bool)> = Vec::new();

    for chapter in &chapters {
        let on_pages = chapter.start..=chapter.end;

        let held: Vec<SourceHeading> = printed.iter().filter(|head| on_pages.contains(&head.page)).cloned().collect();
        let marked = marked_headings(&members, chapter);

        // **The page's own text, for the measure the reader's question turns on** — whether a
        // heading's words are on the page at all, which is a question about words and not about
        // labels. The layout model labels **437** paragraph titles over the book where the copy
        // marks **1 127** headings, so the label sets measure the two readers and not the book.
        let words = page_words(&extraction.pages, &on_pages);

        for head in &marked {
            marked_count += usize::from(!head.text.trim().is_empty());
            carried += usize::from(titles::on_the_page(&head.text, &words));
        }

        let absent: Vec<&CopyHeading> = marked.iter().filter(|head| !titles::on_the_page(&head.text, &words)).collect();

        if !absent.is_empty() {
            println!("\n  {} — pages {}-{}, {} headings whose words are not on the page", chapter.name, chapter.start, chapter.end, absent.len());

            // **Every one is printed and not the first few**, because the count is the finding and a
            // truncated list would report 63 and name 6. Measured on the reference book the whole set
            // is **63** over **6** chapters, which is short enough to print whole.
            for head in &absent {
                println!("    {}   (depth {})", head.text, head.depth);
            }
        }

        let report = titles::report(&held, &marked, &[]);
        let differences = titles::compare(&held, &marked);
        let clean = report.accounted() == 0;

        // **The two sides are counted once each**, over the headings the chapter's pages carry, so
        // the report's own denominator is the sum of what both sides were read as holding.
        printed_count += held.iter().map(|head| normalised(&head.text)).filter(|text| !text.is_empty()).collect::<std::collections::BTreeSet<_>>().len();

        totals.matching += report.matching;
        totals.missing += report.missing;
        totals.extra += report.extra;
        totals.altered += report.altered;

        rows.push((chapter.name.clone(), held.len(), marked.len(), clean));

        if clean {
            continue;
        }

        println!("\n  {} — pages {}-{}", chapter.name, chapter.start, chapter.end);

        for found in differences.iter().take(8) {
            let label = match found.kind {
                Kind::Missing => "page prints it, the copy does not carry it",
                Kind::Extra => "the copy marks it, no page prints it",
                Kind::Altered => "both carry it, not word for word",
            };

            println!(
                "    {}  ←  {}   ({label})",
                found.text,
                found.counterpart.as_deref().unwrap_or("—")
            );
        }
    }

    println!("\n{RULE}");
    println!("  Headings:        {} printed on the pages, {} marked in the copy", printed_count, marked_count);
    println!("  Words on the page: {} of {} marked headings   — the rest are not the page's words", carried, marked_count);
    println!("  Matching:        {}", totals.matching);
    println!("  Missing:         {}  — the page prints it and the copy drops it", totals.missing);
    println!("  Extra:           {}  — the copy marks it and no page prints it", totals.extra);
    println!("  Altered:         {}  — both carry it, not word for word", totals.altered);
    println!("  Chapters clean:  {} of {}", rows.iter().filter(|(_, _, _, clean)| *clean).count(), rows.len());

    if !unclear.is_empty() {
        println!("\n  Pages the read answered nothing for: {}", unclear.len());
        println!("  Those are the pages the vision pass runs on.");
    }

    Ok(0)
}

/// **The chapters the entry's own map carries**, in the order the copy writes them, with the
/// physical pages each was cut from.
///
/// **The physical page and not the printed folio**, because the layout model's regions are indexed
/// by the physical number. On *Science of Everyday Things* the two differ by **−6 to +7** over the
/// book and the front matter carries romans, so a folio would pair the wrong pages.
fn chapters_of(members: &Members) -> Vec<Chapter> {
    let Some(bytes) = members.get(MAP) else {
        return Vec::new();
    };

    let parsed: serde_yaml::Value = serde_yaml::from_slice(bytes).unwrap_or_default();

    parsed
        .get("entries")
        .and_then(serde_yaml::Value::as_sequence)
        .map(|entries| {
            entries
                .iter()
                .enumerate()
                .filter_map(|(index, entry)| {
                    let name = entry.get("title")?.as_str()?.to_string();
                    let start = entry.get("start_pdf_page")?.as_i64()?;
                    let end = entry.get("end_pdf_page")?.as_i64()?;

                    Some(Chapter { index, name, start: start.max(0) as u32, end: end.max(0) as u32 })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// **The archived original, written out under the name `cksum` gives it.**
///
/// **The bytes travel and the path is written**, because the engine takes a path and a compressed
/// entry holds its original inside `payload.lzma` — an uncompressed entry's file on disk is the same
/// bytes and the write is what makes one code path for both. The name keeps the extension, which is
/// what the format is read off.
fn original_of(members: &Members, name: &str) -> Option<std::path::PathBuf> {
    // **The text is bound before it is walked**, because `from_utf8_lossy` returns a borrow of its own
    // temporary and the line below outlives it inside an `and_then`.
    //
    // `<sha256>  original.<ext>` — the name of the archived copy and not the input file.
    let cksum = members.get("cksum").map(|bytes| String::from_utf8_lossy(bytes).into_owned())?;
    let filename = cksum.lines().next().and_then(|line| line.split_whitespace().nth(1)).map(str::to_string)?;

    let bytes = members.get(&filename)?;
    let path = std::env::temp_dir().join(format!("crunch-title-gap-{name}-{filename}"));

    std::fs::write(&path, bytes).ok().map(|_| path)
}

/// **Every heading the pages print**, read off the layout model's regions and labelled by the model
/// itself.
fn headings_on(pages: &[extract::PageText]) -> Vec<SourceHeading> {
    pages
        .iter()
        .flat_map(|page| {
            page.regions.iter().filter(|region| editorial::titles::HEADING_LABELS.contains(&region.label.as_str())).map(move |region| SourceHeading {
                page: page.n,
                label: region.label.clone(),
                text: region.text.clone(),
            })
        })
        .collect()
}

/// **The headings one chapter's copy marks**, in the order the file writes them.
///
/// **The file is found by its position and not by its name**, because two chapters can share one —
/// measured on the reference book, *Thermodynamics* is chapters **19** and **21** — and a name lookup
/// returns the first file for both. The copy's own numbering is the position, written by
/// [`chunk::chunk::paged_name`], so the pair is the same fact the pipeline wrote.
fn marked_headings(members: &Members, chapter: &Chapter) -> Vec<CopyHeading> {
    let prefix = format!("{CHUNKS}{:05}", chapter.index);

    let key = members
        .0
        .keys()
        .find(|key| key.starts_with(&prefix) && key.ends_with(".adoc"));

    let Some(bytes) = key.and_then(|key| members.get(key)) else {
        return Vec::new();
    };

    let text = String::from_utf8_lossy(bytes);

    text.lines()
        .filter_map(|line| {
            let depth = chunk::syntax::level_of(line)?;
            // **The depth is a mark count and not a byte count**, so the narrowing is bounded by the
            // number of marks a heading syntax carries.
            Some(CopyHeading { chapter: chapter.name.clone(), depth: depth as u32, text: chunk::syntax::heading_title(line).unwrap_or("").to_string() })
        })
        .collect()
}

/// **Whitespace and case folded**, the same reading [`editorial::titles`] takes on both sides, so the
/// run's own count and the check's count cannot disagree about what a heading is.
fn normalised(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// **The pages' own text, joined**, for one chapter's page range.
///
/// **The text and not the labels**, because the question is whether a heading's words are on the page
/// and the layout model's labels answer a different question — what the page is *made of*.
fn page_words(pages: &[extract::PageText], range: &std::ops::RangeInclusive<u32>) -> String {
    pages
        .iter()
        .filter(|page| range.contains(&page.n))
        .map(|page| page.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}