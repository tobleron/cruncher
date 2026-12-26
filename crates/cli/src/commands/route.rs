//! `--route-pages FILE` (task `00326`, round 3½): which leg reads which page, decided before anything is read.
//!
//! The reader's decision, 2026-12-17: *"Route first, vision on the routed classes."* The layout model already
//! labels every page and a composite page is derivable from its regions, so the vision model reads only what the
//! counts cannot judge — and the reader's own instruction that the decision-needing stages come first makes this
//! the first stage of the plan, because everything downstream of it is aimed by it.
//!
//! **The route is a fact and not a reading**, and that is the point. [`chunk::page_class`] is a pure function over
//! one page's own fields — `PageText.regions`, `PageText.images`, `page.columns`, `PageText.text` — with no model
//! in it, so the same file routed twice yields the same rows. That is the archive's rule (an identical file
//! processed twice produces an identical entry) applied to a step that runs *before* the generative legs, whose
//! drift is **2.6 %** of tokens between two runs on one page.
//!
//! **`routes.tsv` is one row per page** and carries the count that decided it: the characters of prose, the
//! picture objects, whether the page is divided, the layout model's own labels, the bullet and numbered marks,
//! the class, and whether the vision leg is spent on it. The counts are on the row so a class can be argued
//! with from the artefact rather than taken on trust.

use std::path::Path;

use anyhow::{Context, Result};

use chunk::front_matter::{self, Markers};
use chunk::page_class::{self, Facts, PageClass};
use chunk::regions;
use extract::engine::document_with;
use extract::{Document, PageText};

/// One page's route: the class, and every count the class was read off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub page: u32,
    /// Characters of the page that are **body** — not a heading, not a caption, not furniture.
    pub prose: usize,
    pub images: usize,
    /// Whether the page is divided into columns (`PageText.columns`, the `engine::columns` reading).
    pub divided: bool,
    /// How many of the page's **kept** lines are short and entirely capitals — the figure the caption class is
    /// read off, beside the class that used it.
    pub capitals: usize,
    /// The layout model's own labels, sorted, each with its count: `doc_title:1,image:2`.
    pub labels: String,
    pub bullets: usize,
    pub numbered: usize,
    pub class: PageClass,
}

impl Row {
    /// Whether the **vision leg** is spent on this page, which is the column the sweep is aimed by.
    pub fn vision(&self) -> bool {
        self.class.needs_vision()
    }
}

/// `--route-pages FILE`: route every page of one document and write `routes.tsv` into `target`.
///
/// Returns `0` on a read. A document whose engine will not bind is the same failure `--estimate` reports —
/// `DATA_CRUNCHER_PDFIUM` named on the line — and task `00282`'s rule applies: an unbound machine is told which
/// variable would have prevented it rather than routed by a fallback.
pub fn run(source: &Path, target: &Path) -> Result<i32> {
    if !source.exists() {
        println!("  ✗ File not found: {}", source.display());
        return Ok(1);
    }

    let markers = front_matter::reference_markers();

    match document_with(source, Some(false)) {
        Ok(Document::Ok { extraction, .. }) => {
            let rows = route(&extraction.pages, &markers);
            let path = target.join("routes.tsv");

            std::fs::create_dir_all(target).with_context(|| format!("creating {}", target.display()))?;
            std::fs::write(&path, table(&rows)).with_context(|| format!("writing {}", path.display()))?;

            report(source, &path, &rows);
            Ok(0)
        }
        Ok(Document::Error { stage, error, .. }) => {
            println!("  ✗ {stage}: {error}");
            Ok(1)
        }
        Err(error) => {
            println!("  ✗ {error}");
            Ok(1)
        }
    }
}

/// Route every page, in the order the document carries them.
///
/// **One marker set for the whole book** and not one per page, so the cover — whose name is positional on
/// `page == 1` — and the pages the book marks are read against the same reference.
pub fn route(pages: &[PageText], markers: &Markers) -> Vec<Row> {
    pages
        .iter()
        .map(|page| {
            let labels: Vec<String> = page.regions.iter().map(|region| region.label.clone()).collect();
            let divided = page.columns.len() >= 2;
            let kept = kept_lines(page);

            Row {
                page: page.n,
                prose: page_class::prose_chars(&kept),
                capitals: page_class::capitals(&kept),
                images: page.images,
                divided,
                labels: census(&labels),
                bullets: page_class::bullets(&page.text),
                numbered: page_class::numbered(&page.text),
                class: page_class::classify(&facts_of(page, &kept, &labels, divided), markers),
            }
        })
        .collect()
}

/// The page's facts, on the page's **kept lines** — the router's own reading and the class's, from one call.
///
/// **The furniture comes off first**, and the measurement that put it there: the book's foot and its folio sit in
/// the page's text, so the first version counted a folio digit as body and every page came back with prose — over
/// 365 pages the composite class read **0** and p8 and p323, a display title over four essays with no prose at
/// all, were routed as prose. `regions::without_for_route` drops the lines the model labelled as furniture, by
/// position, and its set is the wider one: `header` is in it, because a running head is never body.
fn kept_lines<'a>(page: &'a PageText) -> Vec<&'a str> {
    let lines: Vec<&'a str> = page.text.lines().map(str::trim).collect();

    regions::without_for_route(page, &lines)
}

fn facts_of<'a>(page: &PageText, lines: &[&'a str], labels: &'a [String], divided: bool) -> Facts<'a> {
    Facts { page: page.n, lines: lines.to_vec(), labels, images: page.images, divided }
}

/// The label census, sorted and counted: `doc_title:1,image:2`.
///
/// **Sorted and not in decode order**, so two runs of the same page produce the same cell. The order the model
/// returned is a property of its inference and not of the page.
fn census(labels: &[String]) -> String {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for label in labels {
        match counts.iter_mut().find(|(seen, _)| seen == label) {
            Some((_, count)) => *count += 1,
            None => counts.push((label.clone(), 1)),
        }
    }
    counts.sort();

    counts
        .iter()
        .map(|(label, count)| format!("{label}:{count}"))
        .collect::<Vec<String>>()
        .join(",")
}

/// `routes.tsv`, one row per page, with the header the reader's own tooling can read.
pub fn table(rows: &[Row]) -> String {
    let mut out = String::from("page\tprose\tcapitals\timages\tcolumns\tlabels\tbullets\tnumbered\tclass\tvision\n");

    for row in rows {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            row.page,
            row.prose,
            row.capitals,
            row.images,
            row.divided,
            row.labels,
            row.bullets,
            row.numbered,
            row.class.name(),
            row.vision(),
        ));
    }

    out
}

/// The census, printed: one line per class and the pages the vision leg is spent on.
fn report(source: &Path, path: &Path, rows: &[Row]) {
    println!("\n{}", "=".repeat(60));
    println!("Page route");
    println!("{}", "=".repeat(60));
    println!("  Document: {}", source.display());
    println!("  Pages routed: {}", rows.len());

    let mut classes: Vec<(String, usize)> = Vec::new();
    for row in rows {
        let name = row.class.name().to_string();
        match classes.iter_mut().find(|(seen, _)| *seen == name) {
            Some((_, count)) => *count += 1,
            None => classes.push((name, 1)),
        }
    }
    classes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    for (name, count) in &classes {
        // **The marker follows the class's own answer** and not a name list, so the printed figure and the
        // column in `routes.tsv` cannot disagree about which class the vision leg is spent on.
        let marker = if PageClass::from_name(name).is_some_and(PageClass::needs_vision) { "  ← vision" } else { "" };
        println!("  {:<12} {:>5}{marker}", name, count);
    }

    let routed = rows.iter().filter(|row| row.vision()).count();
    println!("  Vision leg: {} of {} pages", routed, rows.len());
    println!("  Bullets: {} over {} pages", rows.iter().map(|row| row.bullets).sum::<usize>(), rows.iter().filter(|row| row.bullets > 0).count());
    println!("  Routes written to {}", path.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(n: u32, text: &str, labels: &[&str], images: usize) -> PageText {
        PageText { baseline_columns: false,
            n,
            text: text.to_string(),
            ocr: false,
            images,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: labels.iter().map(|label| extract::engine::layout::Region { label: (*label).to_string(), score: 0.5, x: 0.0, y: 0.0, right: 1.0, bottom: 1.0, text: String::new() }).collect(),
            edges: Vec::new(),
            spans: Vec::new(),
        }
    }

    /// **The label census is sorted**, so two runs of one page produce the same cell — the order the model
    /// decoded is a property of its inference and not of the page.
    #[test]
    fn the_label_census_is_sorted_and_counted() {
        let labels: Vec<String> = ["text", "doc_title", "text"].iter().map(|label| (*label).to_string()).collect();

        assert_eq!(census(&labels), "doc_title:1,text:2");
        assert_eq!(census(&[]), "", "a page with no regions carries an empty cell");
    }

    /// **Every count the class was read off is on the row**, and the class agrees with the module that made it.
    #[test]
    fn a_bullet_page_is_routed_as_a_list_and_carries_its_own_count() {
        let pages = [page(120, "The list reads:\n• first item\n• second item", &["text"], 0)];
        let rows = route(&pages, &front_matter::reference_markers());

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].class, PageClass::List);
        assert_eq!(rows[0].bullets, 2, "the glyph count is the module's own");
        assert_eq!(rows[0].numbered, 0);
        assert!(rows[0].vision(), "a list page is one of the classes the counts cannot settle");
    }

    /// **A page of prose takes no vision leg**, which is the default the route is built on: a page the route
    /// cannot name is read the way it is read today, so adding this changes no page already correct.
    #[test]
    fn a_page_of_prose_carries_no_vision_leg() {
        let pages = [page(16, "Relativity\n\nFor centuries, the model of the universe stood unchallenged.", &["text"], 0)];
        let rows = route(&pages, &front_matter::reference_markers());

        assert_eq!(rows[0].class, PageClass::Prose);
        assert!(!rows[0].vision());
        assert!(rows[0].prose > 0);
    }

    /// **The table has one row per page and a header**, so the reader's own tooling reads it without knowing the
    /// module that wrote it.
    #[test]
    fn the_table_is_one_row_per_page_under_a_header() {
        let pages = [page(1, "Cover", &["doc_title"], 1), page(2, "Body text here.", &["text"], 0)];
        let rows = route(&pages, &front_matter::reference_markers());
        let written = table(&rows);

        let lines: Vec<&str> = written.lines().collect();
        assert_eq!(lines.len(), 3, "one header and one row per page");
        assert_eq!(lines[0], "page\tprose\tcapitals\timages\tcolumns\tlabels\tbullets\tnumbered\tclass\tvision");
        assert_eq!(lines[1].split('\t').count(), 10);
        assert!(lines[1].starts_with("1\t"), "the page number is the row's first cell");
    }
}