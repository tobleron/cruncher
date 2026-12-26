//! `--element-pass NAME` (task `00398`, steps 3 and 4): **the model pass on a crop of the exact place.**
//!
//! **The reader's instruction, 2026-12-23**: *"automatic when gate opens but it should be done in a smart way like
//! cropping the exact place where the problem occured."* So the gate is read per element at a page
//! ([`editorial::gate`]) and the crop is cut from the place that element's own detector named
//! ([`chunk::crops::cut`]), and **one request carries one problem** — the reader's own bound, and the reason a whole
//! page is not read: `00367` measured reading a *whole page* at 150 dpi returning **5** for the page's **5.52**.
//!
//! **Three things are reported and none of them is a verdict.** Which gate opened, what the crop was cut from —
//! **region** where the classification labelled a place, **fallback** where it did not — and whether the fallback was
//! used. The third is a mark and not a repair: **88.6 %** of **9 688** image objects were classified as not
//! pictures, so a picture's box can come from the wrong place, and the mark makes that visible.
//!
//! **`--read-pages` narrows the run and costs it** (`00399`'s own flag, taken here rather than duplicated). With none
//! named the set is the entry's own hard pages, the same set `--read-back-entry` reads, so the two legs look at the
//! same pages and no second rule decides which.
//!
//! **The pages and the lines come off one read** ([`extract::engine::geometry`]), because a region and a line are both
//! points from the top-left and the box is cut where they meet — two passes over the same file would be two loads of
//! it and two reads of its text.
//!
//! Exit code: `0` when every place ran, `1` when the entry has no readable original or a page could not be read.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};

use archive::resolve;
use chunk::verify;
use editorial::{check, gate};
use extract::engine::plates::Catalog;
use extract::engine::structure::typography::{Candidate, LineFacts, PageLines};
use llm::vision;

/// **What one crop turned out to be** — one row of `element-pass.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Read {
    page: u32,
    element: String,
    gate_a: bool,
    gate_b: bool,
    /// [`editorial::element_report`]'s figure for the element, the reading Gate B applied.
    figure: Option<f64>,
    /// The score of the region the classification labelled for it, under Gate A's own lookup.
    labelled: Option<f32>,
    /// **Where the box was cut from** — `region`, `fallback`, or `none` where no place was named.
    source: String,
    /// Whether the fallback was used, which is the mark the report carries.
    marked: bool,
    /// What the crop actually shows, and whether it carries the mark the pipeline read.
    mark: String,
    agrees: String,
    /// Wall seconds the pass took, `0` where no pass ran.
    seconds: f64,
    /// Why nothing was read — empty where the pass ran.
    note: String,
}

impl Read {
    /// **Whether a pass ran on it**, so the report counts passes and not rows.
    fn ran(&self) -> bool {
        self.seconds > 0.0
    }
}

/// **What the crop answered** — the two lines the ask asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Answer {
    mark: String,
    agrees: String,
}

/// `--element-pass NAME`: cut a crop per element per page, run one request per crop, and record the gate and the
/// source beside the answer.
pub fn run(archive_dir: &Path, name: &str, named: &[u32]) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    // **The set is the same set `--read-back-entry` reads**, so the two legs look at the same pages and no second
    // rule decides which pages a pass is spent on.
    let confidence = members.confidence().context("reading the entry's per-page confidence")?;
    let set = if named.is_empty() {
        verify::set_of(confidence.as_deref().unwrap_or(&[]), &super::read_back::vector_pages(&members))
    } else {
        verify::set_of_named(named)
    };

    if set.is_empty() {
        println!("  {} carries no page under review — nothing to cut a crop from", entry.display());
        return Ok(0);
    }

    // **A crop needs the book itself**, and it is cut from the copy the pipeline read.
    let Some((original, bytes)) = super::read_back::archived_original_bytes(&entry, &members) else {
        println!("  {} carries no readable original — no crop can be cut", entry.display());
        return Ok(1);
    };

    let source = super::read_back::original_on_disk("element-pass", &original, &bytes)?;
    // **No pages named, so the read is the document's own** — `extract::engine::geometry` takes an empty request as
    // the whole book and lets the OCR leg's own rule decide which pages are thin. The named pages select which crops
    // are cut out of it, and Gate B reads the same figures `--element-confidence` publishes rather than figures
    // recomputed over one page, which measured **0.0000** on a single page against **0.9870** over the book.
    let geometry = extract::engine::geometry(&source, &[], &ocr::Policy::from_environment(None))
        .with_context(|| format!("reading {}", source.display()))?;

    let catalog = Catalog::open(&source).with_context(|| format!("opening {}", source.display()))?;
    let config = llm::Config::from_environment();

    // **Gate B reads the published figure and not a second arithmetic**, so the per-element report is run over the
    // same pages the crops are cut from.
    // **An element with no figure is absent from the map and not present as `None`**, so a gate reading it reads the
    // same absence the published report carries — no figure opens Gate B.
    let figures = super::element_confidence::figures(&members, &geometry.pages)?
        .into_iter()
        .filter_map(|scope| scope.figure().map(|figure| (scope.name, figure)))
        .collect::<BTreeMap<&'static str, f64>>();

    // **The page's own heading candidates**, read off the pages the run named — one per page, the best heading on it.
    // **A narrowed read sees a narrowed book**, which `route.rs` records for the same reason: the body size the
    // candidates are scored against is the median over the pages this run read and not over the whole document.
    // **Over the whole book**, so the body size the candidates are scored against is the document's and not the one
    // page's — the same reading `route.rs` records for the furniture count.
    let candidates = extract::engine::structure::typography::candidates(&geometry.lines);

    let reads = read(&set, &geometry.pages, &geometry.lines, &candidates, &figures, &catalog, &config);

    std::fs::remove_file(&source).ok();

    let target = entry.join("element-pass.tsv");
    std::fs::write(&target, table(&reads)).with_context(|| format!("writing {}", target.display()))?;

    // **The manifest is refreshed once, after every write**, for the reason `--check-entry` gives: the manifest names
    // the files an entry holds, so a refresh inside the loop would describe an entry still being written.
    let manifest = archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    report(&reads, &target, &manifest);

    Ok(if reads.iter().any(|read| !read.note.is_empty() && read.ran()) { 1 } else { 0 })
}

/// **Every place, one row each** — every page's every element the page carries an instance of, whether a gate opened
/// on it or not, so the artefact records what was considered and not only what was read.
fn read(
    set: &[verify::Page],
    pages: &[extract::PageText],
    lines: &[PageLines],
    candidates: &[Candidate],
    figures: &BTreeMap<&'static str, f64>,
    catalog: &Catalog<'_>,
    config: &llm::Config,
) -> Vec<Read> {
    let held = held_pages(pages, lines, candidates);
    let per_page = check::ELEMENTS.len();
    let total = set.len() * per_page;

    let mut reads: Vec<Read> = Vec::with_capacity(total);
    let mut done = 0usize;

    for page in set {
        for entry in check::ELEMENTS {
            let row = read_one(page.page, entry.0, &held, figures, catalog, config);

            done += 1;
            println!("  [{}/{}] p{:04} {} — {}", done, total, page.page, entry.0, verdict(&row));

            reads.push(row);
        }
    }

    reads
}

/// **One page's own readings, keyed by the page number the pipeline names.**
struct Held<'a> {
    /// The layout model's boxes, in the model's reading order.
    regions: &'a [extract::engine::layout::Region],
    /// The page's own lines with their typography.
    lines: &'a [LineFacts],
    /// **The page's own heading candidate**, `None` where the page carries none — the best heading on it, read off the
    /// page's font sizes ([`extract::engine::structure::typography::candidates`]).
    candidate: Option<&'a Candidate>,
}

/// **The pages keyed by the number the pipeline names, with each page's three readings beside it.**
///
/// **[`PageLines::page`] is 0-based and [`extract::PageText::n`] is 1-based**, and the two meet here and nowhere
/// else, so the key is the 1-based number on both sides and the crop is cut on the same page the report names.
fn held_pages<'a>(
    pages: &'a [extract::PageText],
    lines: &'a [PageLines],
    candidates: &'a [Candidate],
) -> BTreeMap<u32, Held<'a>> {
    let heads: BTreeMap<u32, &Candidate> =
        candidates.iter().map(|found| (found.physical_page, found)).collect();

    let mut held: BTreeMap<u32, Held<'a>> = BTreeMap::new();

    for page in pages {
        let index = usize::try_from(page.n.saturating_sub(1)).unwrap_or(0);
        let own: &[LineFacts] = lines.get(index).map_or(&[], |page_lines| page_lines.lines.as_slice());

        held.insert(
            page.n,
            Held {
                regions: page.regions.as_slice(),
                lines: own,
                candidate: heads.get(&page.n).copied(),
            },
        );
    }

    held
}

/// **One element at one page** — the gates, the crop, and the pass when a gate opened.
fn read_one(
    page: u32,
    element: &str,
    held: &BTreeMap<u32, Held<'_>>,
    figures: &BTreeMap<&'static str, f64>,
    catalog: &Catalog<'_>,
    config: &llm::Config,
) -> Read {
    let blank = |note: String| Read {
        page,
        element: element.to_string(),
        gate_a: false,
        gate_b: false,
        figure: figures.get(element).copied(),
        labelled: None,
        source: "none".to_string(),
        marked: false,
        mark: String::new(),
        agrees: String::new(),
        seconds: 0.0,
        note,
    };

    let Some(own) = held.get(&page) else {
        return blank("the page is not in the read".to_string());
    };

    // **The place comes off the page's own readings** — the model's labelled box or the page's own heading candidate —
    // and not off the edition's notation, which the page does not print (`00398`, and the measurement in
    // [`editorial::gate::place`]).
    let opening = gate::of(own.regions, own.lines, own.candidate, element, figures.get(element).copied());

    let base = Read {
        page,
        element: element.to_string(),
        gate_a: opening.gate_a,
        gate_b: opening.gate_b,
        figure: figures.get(element).copied(),
        labelled: opening.labelled,
        source: source_of(&opening),
        marked: opening.crop.as_ref().is_some_and(chunk::crops::Crop::marked),
        mark: String::new(),
        agrees: String::new(),
        seconds: 0.0,
        note: String::new(),
    };

    // **No gate, no pass** — the row records the element and stops, so the artefact carries what was considered.
    if !opening.runs {
        return base;
    }

    let Some(crop) = opening.crop else {
        return Read { note: "no place was named".to_string(), ..base };
    };

    let started = Instant::now();
    let rect = extract::engine::crops::Rect {
        x: f64::from(crop.x),
        y: f64::from(crop.y),
        width: f64::from((crop.right - crop.x).max(0.0)),
        height: f64::from((crop.bottom - crop.y).max(0.0)),
    };

    let png = match catalog.region_png(page, &rect) {
        Ok(bytes) => bytes,
        Err(error) => return Read { note: error.to_string(), seconds: started.elapsed().as_secs_f64(), ..base },
    };

    let question = vision::crop(element);
    let picture = vision::data_url(&png);

    match llm::complete(config, &[vision::turn(&question, &picture)], 0.0, None) {
        Ok(completion) => match answer_of(&completion.content) {
            Some(answer) => Read {
                mark: answer.mark,
                agrees: answer.agrees,
                seconds: started.elapsed().as_secs_f64(),
                ..base
            },
            None => Read {
                note: "the answer carried no line".to_string(),
                seconds: started.elapsed().as_secs_f64(),
                ..base
            },
        },
        Err(error) => Read { note: error.to_string(), seconds: started.elapsed().as_secs_f64(), ..base },
    }
}

/// **Where the box was cut from** — the mark the task asks the report to carry, and `none` where no place was named.
fn source_of(opening: &gate::Opening) -> String {
    match opening.crop.as_ref().map(|crop| crop.source) {
        Some(chunk::crops::Source::Region) => "region".to_string(),
        Some(chunk::crops::Source::ElementBox) => "fallback".to_string(),
        None => "none".to_string(),
    }
}

/// **The two lines, and `none` where the answer carried neither** — a placeholder keeps the answer parseable without
/// a second pass, for the reason [`vision::READ_BACK`] gives.
fn answer_of(content: &str) -> Option<Answer> {
    let lines: Vec<&str> = content.lines().map(str::trim).filter(|line| !line.is_empty()).collect();

    let mut taken = lines.into_iter();
    let mark = taken.next().map(unlabeled)?.to_string();
    // **The verdict is folded and the mark is kept as written.** Measured over the 18 passes on the reference book,
    // **17** came back `yes` and **1** `Yes`, so a count read off the column as written would report 17 of 18 and
    // lose one. The mark is the model's own sentence and is carried whole.
    let agrees = taken.next().map(unlabeled)?.to_lowercase();

    Some(Answer { mark, agrees })
}

/// **The label the ask prints, taken off the answer** — a model that repeats `MARK:` and one that answers without it
/// both parse, and a sentence carrying a colon of its own is the answer and not a label.
///
/// **The label has to be named and short**, which is what keeps *yes: the crop carries a heading* whole. A bare
/// "take everything before the first colon" would read that as *the crop carries a heading* and lose the verdict.
fn unlabeled(line: &str) -> &str {
    let trimmed = line.trim();
    let Some(index) = trimmed.find(':') else { return trimmed };

    let head = trimmed[..index].to_lowercase();
    let short = trimmed[..index].chars().count() <= 16;

    if short && (head.contains("mark") || head.contains("agrees")) {
        return trimmed[index + 1..].trim();
    }

    trimmed
}

/// **The rows, as a side-car beside the chapters** — `element-pass.tsv`, and not inside a chapter, for the reason the
/// other entry legs give: the pass is a measurement of the run and not the run's content.
fn table(reads: &[Read]) -> String {
    let mut out = String::from(
        "page\telement\tgate_a\tgate_b\tfigure\tlabelled\tsource\tmarked\tmark\tagrees\tseconds\tnote\n",
    );

    for read in reads {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{}\n",
            read.page,
            read.element,
            read.gate_a,
            read.gate_b,
            figure(read.figure),
            figure(read.labelled.map(f64::from)),
            read.source,
            read.marked,
            read.mark,
            read.agrees,
            read.seconds,
            read.note
        ));
    }

    out
}

/// **An absent figure as an empty cell**, so a blank reads as no reading and not as a zero — the distinction
/// `--element-confidence` carries.
fn figure(value: Option<f64>) -> String {
    value.map_or(String::new(), |taken| format!("{taken:.4}"))
}

/// **What one place came of it**, for the progress line.
fn verdict(read: &Read) -> String {
    match &read.note {
        note if !note.is_empty() => note.clone(),
        _ if read.ran() => format!("{} — {}", read.mark, read.agrees),
        _ if read.source == "none" => "no place on the page".to_string(),
        _ if read.gate_a || read.gate_b => "a gate opened and no pass ran".to_string(),
        _ => "no gate opened".to_string(),
    }
}

/// **The one line per run**, and the three figures the task names — which gate opened, what the crop was cut from,
/// and whether the fallback was used.
fn report(reads: &[Read], target: &Path, manifest: &Path) {
    let places = reads.iter().filter(|read| read.source != "none").count();
    let gates = reads.iter().filter(|read| read.gate_a || read.gate_b).count();
    let ran = reads.iter().filter(|read| read.ran()).count();
    let marked = reads.iter().filter(|read| read.marked).count();
    let seconds: f64 = reads.iter().map(|read| read.seconds).sum();
    let pages = reads.iter().map(|read| read.page).collect::<std::collections::BTreeSet<_>>().len();

    println!(
        "{} places read over {} pages — {} with a gate open, {} passes run in {:.0} s ({:.1} s each), {} cut from the \
         fallback",
        places,
        pages,
        gates,
        ran,
        seconds,
        if ran > 0 { seconds / ran as f64 } else { 0.0 },
        marked
    );

    println!("  {} and {}", target.display(), manifest.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The two lines are the answer**, and the labels the ask prints are not part of them.
    #[test]
    fn two_lines_are_the_answer_and_one_line_is_not() {
        let answer = answer_of("MARK: a heading\nAGREES: yes\n").expect("reads");

        assert_eq!(answer.mark, "a heading");
        assert_eq!(answer.agrees, "yes");
        assert!(answer_of("MARK: a heading\n").is_none(), "one line carries no agreement");
        assert!(answer_of("\n\n").is_none(), "an empty answer carries nothing");
    }

    /// **An answer without the labels is read the same**, and a sentence carrying a colon of its own stays whole.
    #[test]
    fn an_answer_without_labels_reads_the_same_and_a_colon_in_a_sentence_stays() {
        let answer = answer_of("a heading\nyes\n").expect("reads");

        assert_eq!(answer.mark, "a heading");
        assert_eq!(answer.agrees, "yes");
        assert_eq!(unlabeled("yes: the crop carries a heading"), "yes: the crop carries a heading");
        assert_eq!(unlabeled("Line 2 (AGREES): yes"), "yes");
    }

    /// **The verdict is folded and the mark is kept as written** — measured over the 18 passes on the reference book,
    /// 17 came back `yes` and 1 `Yes`, so a count off the column as written would lose one.
    #[test]
    fn the_verdict_is_folded_and_the_mark_kept_as_written() {
        let answer = answer_of("An equation defining velocity.\nYes\n").expect("reads");

        assert_eq!(answer.agrees, "yes");
        assert_eq!(answer.mark, "An equation defining velocity.", "the mark is the model's own sentence");
    }

    /// **An absent figure is an empty cell and not a zero**, so a blank reads as no reading.
    #[test]
    fn an_absent_figure_is_blank_and_a_present_one_is_fixed() {
        assert_eq!(figure(None), "");
        assert_eq!(figure(Some(0.9031)), "0.9031");
        assert_eq!(figure(Some(f64::from(0.7_f32))), "0.7000");
    }

    /// **The source is one of three words and the mark travels with it** — region, fallback, or none.
    #[test]
    fn the_source_names_where_the_box_came_from() {
        let region = gate::Opening {
            gate_a: false,
            gate_b: true,
            runs: true,
            labelled: Some(0.9),
            crop: Some(chunk::crops::Crop {
                x: 0.0,
                y: 0.0,
                right: 10.0,
                bottom: 10.0,
                text: "titles".to_string(),
                source: chunk::crops::Source::Region,
                score: Some(0.9),
            }),
        };

        assert_eq!(source_of(&region), "region");
        assert_eq!(source_of(&gate::Opening { crop: None, ..region }), "none");
    }
}