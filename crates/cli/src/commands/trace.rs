//! `--trace-entry NAME` (task `00400`, step 3): the source of a confirmed defect, and the rules that produced the
//! final format.
//!
//! **The reader's step 3, 2026-12-24**: *"the source of the problem is traced by looking at the very first text
//! extracted by the padlock/yolo models of that region, see how the rules applied produced that final format, and see
//! if one deterministic rule modification can prevent this minor defect or issue, if not, then a new rule should be
//! adapted that does not conflict with the rest of the rules."*
//!
//! **It runs no model.** The confirmation already spent the pass, and the trace is arithmetic over what the pipeline
//! recorded, so the rule change is made against a measurement and not against taste — which is the criterion `00400`
//! carries, and the reason `00378`'s dropped rule was measured rather than argued.
//!
//! ## The three things a trace carries
//!
//! - **The page's own lines at the place** — the first text the pipeline read for the region, read off
//!   `extract::engine::geometry`, the same read `--confirm-entry` and `--element-pass` take. The page carries
//!   typography and not AsciiDoc, which is `00398`'s measurement: the edition's marks returned **0 of 20** elements off
//!   a page.
//! - **The edition's line at the place**, beside it, so the two are read against each other and not recalled.
//! - **The rules the entry's own reports recorded for that chapter** — `furniture.tsv` names every line removed and the
//!   shape it was, `restore.tsv` names every line repaired and the rule. So the trace names what **ran** and not what is
//!   thought to have run.
//!
//! **The place is found by the same reading the confirmation used** ([`super::confirm::nearest_index`]), so the two
//! legs cannot disagree about which line on the page a flag came from.
//!
//! Exit code: `0` when every confirmed place was traced. An entry with no confirmations is reported and returns `0`.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};

use archive::resolve;
use extract::engine::structure::typography::{LineFacts, PageLines};

use super::confirm;

/// **One confirmed place**, read off the report the confirmation leg wrote.
#[derive(Debug, Clone, PartialEq)]
struct Confirmed {
    chapter: String,
    line: usize,
    shape: String,
    page: u32,
    /// The flagged line's own head, as the confirmation carried it — **the words the place is found by**, and the
    /// edition's line the reader matches a row against.
    excerpt: String,
}

/// **One traced place**, as a row of `trace.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    chapter: String,
    line: usize,
    shape: String,
    page: u32,
    /// **The page's own lines at the place**, in reading order, the line the flag came from first and [`CONTEXT`] lines
    /// either side of it, joined by [`JOIN`] so the cell holds several lines of the page.
    source: String,
    /// **The edition's line at the place**, beside the source.
    book: String,
    /// **The rules the entry's own reports recorded for that chapter**, or `none recorded`.
    rules: String,
}

/// **How many lines either side of the flagged one a trace carries**, so the region is visible and not one line — the
/// reader's step 3 asks for the region and not for a line.
const CONTEXT: usize = 2;

/// **The separator inside a source cell**, which holds several lines of the page in one cell of a tab-separated file.
const JOIN: &str = " | ";

/// `--trace-entry NAME`: every confirmed place traced to the page it came from and the rules that ran on its chapter.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let confirmed = read_confirmations(&entry)?;

    if confirmed.is_empty() {
        println!(
            "  {} carries no confirmed suspicion — --confirm-entry names the passes it ran",
            entry.display()
        );
        return Ok(0);
    }

    // **A page is read off the archived original**, the same copy the confirmation cut its crop from.
    let Some((original, bytes)) = super::read_back::archived_original_bytes(&entry, &members) else {
        println!("  {} carries no readable original — nothing can be traced", entry.display());
        return Ok(1);
    };

    let source = super::read_back::original_on_disk("trace-entry", &original, &bytes)?;
    let geometry = extract::engine::geometry(&source, &[], &ocr::Policy::from_environment(None))
        .with_context(|| format!("reading {}", source.display()))?;

    std::fs::remove_file(&source).ok();

    let ranges = confirm::map_ranges(&members);
    let furniture = rules(&std::fs::read_to_string(entry.join("furniture.tsv")).unwrap_or_default());
    let restore = rules(&std::fs::read_to_string(entry.join("restore.tsv")).unwrap_or_default());

    let rows = trace(&confirmed, &ranges, &geometry.lines, &furniture, &restore);

    std::fs::write(entry.join("trace.tsv"), table(&rows)).context("writing trace.tsv")?;

    for row in &rows {
        // **An empty source is reported and not printed as one** — the place is then not on the page the map names, and
        // a row that reads as blank says nothing about why. Measured on the first run: both sources came back empty and
        // the report carried only the rules, which read as a clean trace.
        println!(
            "  {}:{} — {}",
            chapter_stem(&row.chapter),
            row.line,
            if row.source.is_empty() { "no page line shares the line's words" } else { &row.rules }
        );
    }

    println!("{} places traced over {} pages", rows.len(), pages_of(&rows));
    println!("  {}", entry.join("trace.tsv").display());

    Ok(0)
}

/// **The confirmed places**, by column **name** and not by position, so a column added to the confirmation's report
/// later does not shift what this leg reads.
fn read_confirmations(entry: &Path) -> Result<Vec<Confirmed>> {
    let path = entry.join("confirmations.tsv");

    if !path.is_file() {
        println!("  {} carries no confirmations.tsv — run --confirm-entry first", entry.display());
        return Ok(Vec::new());
    }

    let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;

    Ok(confirmed_rows(&text))
}

/// **The rows the confirmation confirmed**, and nothing else — the reader's step 3 runs on a **confirmed** suspicion,
/// so a shape the page answered *no* on is not traced and a rule is not written for it.
fn confirmed_rows(text: &str) -> Vec<Confirmed> {
    let mut lines = text.lines();
    let Some(header) = lines.next() else { return Vec::new() };

    let names: Vec<&str> = header.split('\t').collect();
    let column = |name: &str| names.iter().position(|held| *held == name);

    lines
        .filter_map(|line| {
            let parts: Vec<&str> = line.split('\t').collect();
            let value = |name: &str| {
                column(name).and_then(|index| parts.get(index).copied()).unwrap_or_default().to_string()
            };

            (value("confirms") == "yes").then(|| Confirmed {
                chapter: value("chapter"),
                line: value("line").parse().unwrap_or(0),
                shape: value("shape"),
                page: value("page").parse().unwrap_or(0),
                excerpt: value("excerpt"),
            })
        })
        .collect()
}

/// **Every place, one row each** — the page's own lines beside the edition's, and the rules that ran on the chapter.
fn trace(
    confirmed: &[Confirmed],
    ranges: &BTreeMap<String, (u32, u32)>,
    lines: &[PageLines],
    furniture: &BTreeMap<String, BTreeMap<String, usize>>,
    restore: &BTreeMap<String, BTreeMap<String, usize>>,
) -> Vec<Row> {
    confirmed
        .iter()
        .map(|found| {
            // **The page is settled over the chapter's range** and the range's first page is the fallback, which is the
            // grain `00398` measured and not a narrower place.
            let page = page_under(ranges, lines, &found.chapter, &found.excerpt)
                .or_else(|| confirm::page_of(ranges, &found.chapter))
                .unwrap_or(found.page);
            let own = confirm::page_lines(lines, page).unwrap_or(&[]);

            Row {
                chapter: found.chapter.clone(),
                line: found.line,
                shape: found.shape.clone(),
                page,
                source: page_source(own, &found.excerpt).join(JOIN),
                book: found.excerpt.clone(),
                rules: rules_for(&found.chapter, furniture, restore),
            }
        })
        .collect()
}

/// **The page a flag's own line is on**, settled over the chapter's whole page range — the arithmetic is
/// [`confirm::page_under`], so the confirmation and the trace cut from the same page and cannot disagree about it.
///
/// `None` where the map names no range for the chapter, and the row then falls back to the page the confirmation
/// reported.
fn page_under(ranges: &BTreeMap<String, (u32, u32)>, lines: &[PageLines], chapter: &str, book: &str) -> Option<u32> {
    let (start, end) = ranges.get(&confirm::chapter_title(chapter)).copied()?;

    confirm::page_under(start, end, lines, book)
}

/// **The page's own lines at the place** — the first text the pipeline read for the region, in reading order, the line
/// the flag came from first and [`CONTEXT`] lines either side of it.
///
/// **Empty where the page carries none of the line's words**, which is a measurement and not a failure: the flag's
/// place is then not on the page the map names, and the row says so by carrying an empty source.
fn page_source(lines: &[LineFacts], book: &str) -> Vec<String> {
    let Some(at) = confirm::nearest_index(lines, book) else { return Vec::new() };

    let from = at.saturating_sub(CONTEXT);
    let to = (at + CONTEXT + 1).min(lines.len());

    lines[from..to].iter().map(|line| one_line(&line.text)).collect()
}

/// **One page line, on one line** — a cell of a tab-separated file carries no line break, and a page's own text can
/// arrive with one inside it, which split the row across two lines of the file. The same lesson the confirmation
/// carried on the model's own answer, measured on its first clean run.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// **The rules an entry's own report recorded, per chapter** — the first column names the chapter and the third the
/// rule, so a report whose `outcome` cell runs long still yields the column the trace names.
fn rules(text: &str) -> BTreeMap<String, BTreeMap<String, usize>> {
    let mut lines = text.lines();
    // **The header is skipped**, so a report is read by its columns and not by a row that is not a record.
    let Some(_) = lines.next() else { return BTreeMap::new() };

    let mut out: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();

    for line in lines {
        let parts: Vec<&str> = line.split('\t').collect();

        if let (Some(chunk), Some(rule)) = (parts.first().copied(), parts.get(2).copied()) {
            if rule.is_empty() {
                continue;
            }

            *out.entry(chunk.to_string()).or_default().entry(rule.to_string()).or_default() += 1;
        }
    }

    out
}

/// **The rules the entry's own reports recorded for a chapter**, from the two reports that name one per line.
///
/// `none recorded` and not an empty string, because a chapter the rules never touched is a fact about it and not an
/// absence of the reading — the same distinction `--element-confidence` carries for an absent figure.
fn rules_for(
    chapter: &str,
    furniture: &BTreeMap<String, BTreeMap<String, usize>>,
    restore: &BTreeMap<String, BTreeMap<String, usize>>,
) -> String {
    let mut parts: Vec<String> = Vec::new();

    for (report, held) in [("furniture", furniture), ("restore", restore)] {
        let Some(by_rule) = held.get(chapter) else { continue };

        let mut named: Vec<String> = by_rule.iter().map(|(rule, count)| format!("{rule} ×{count}")).collect();
        named.sort();

        if !named.is_empty() {
            parts.push(format!("{report}: {}", named.join(", ")));
        }
    }

    if parts.is_empty() {
        "none recorded".to_string()
    } else {
        parts.join("; ")
    }
}

/// **The chapter's own file name**, without its folder, so a report line stays short.
fn chapter_stem(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

/// **How many distinct pages the trace covered**, so a run over one page does not read as a run over the book.
fn pages_of(rows: &[Row]) -> usize {
    rows.iter().map(|row| row.page).collect::<std::collections::BTreeSet<_>>().len()
}

/// **The rows, as a side-car beside the book** — `trace.tsv`, and not inside a chapter, for the reason [`super::strip`]
/// gives: the trace is a measurement of the run and not the run's content.
fn table(rows: &[Row]) -> String {
    let mut out = String::from("chapter\tline\tshape\tpage\tsource\tbook\trules\n");

    for row in rows {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            row.chapter, row.line, row.shape, row.page, row.source, row.book, row.rules
        ));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use editorial::suspicion;

    /// The reader's own caption line — the first [`suspicion::STRAY_MARK`] the scan raised on the reader's book.
    const CAPTION: &str = ".THE FOUR ELEMENTS. be interactions of elements, the subje istry.";

    /// **Only the confirmed rows are traced**, and a shape the page answered *no* on is not — a rule is not written for
    /// a suspicion the page did not carry.
    #[test]
    fn only_the_confirmed_rows_are_traced() {
        let text = concat!(
            "chapter\tline\tshape\tflags\tpage\texcerpt\tprints\tconfirms\tread\tseconds\tnote\n",
            "chunks_adoc/00003_Kinematics and Dynamics.adoc\t53\tstray-mark\t46\t19\t.A\t.\tyes\tPRINTS\tyes\t37.4\t\n",
            "chunks_adoc/00005_Conservation Laws.adoc\t73\tglossary-inside-prose\t5\t33\tCONSERVATION\tCONSERVATION\tno\tP\tno\t40.0\t\n",
        );

        let confirmed = confirmed_rows(text);

        assert_eq!(confirmed.len(), 1, "one of the two was confirmed");
        assert_eq!(confirmed[0].chapter, "chunks_adoc/00003_Kinematics and Dynamics.adoc");
        assert_eq!(confirmed[0].line, 53);
        assert_eq!(confirmed[0].page, 19);
        assert_eq!(confirmed[0].excerpt, ".A");
    }

    /// **A column moved or added does not shift what this leg reads**, because the columns are named and not counted.
    #[test]
    fn the_columns_are_named_and_not_counted() {
        let text = "confirms\texcerpt\tchapter\tline\tshape\tpage\nyes\t.A\tchunks_adoc/a.adoc\t5\tstray-mark\t9\n";

        let confirmed = confirmed_rows(text);

        assert_eq!(confirmed.len(), 1);
        assert_eq!(confirmed[0].page, 9);
        assert_eq!(confirmed[0].excerpt, ".A");
    }

    /// **A report with no header carries no records**, so a file that is not one of these reads as empty.
    #[test]
    fn a_report_without_a_header_is_empty() {
        assert!(confirmed_rows("").is_empty());
        assert!(rules("").is_empty());
    }

    /// **The rules are counted per chapter**, and an empty rule cell is not a rule.
    #[test]
    fn the_rules_are_counted_per_chapter() {
        let held = rules("chunk\tline\tshape\texcerpt\nchunks_adoc/a.adoc\t4\trepeated label\t(Corbis.)\nchunks_adoc/a.adoc\t9\trepeated label\t(Corbis.)\n");

        assert_eq!(held.get("chunks_adoc/a.adoc").map(|inner| inner.get("repeated label").copied()), Some(Some(2)));
        assert!(rules("chunk\tline\tshape\texcerpt\nchunks_adoc/a.adoc\t4\t\t(Corbis.)\n").is_empty(), "an empty rule is not one");
    }

    /// **Both reports are named**, and a chapter neither touched reads as `none recorded`.
    #[test]
    fn both_reports_are_named_and_an_untouched_chapter_reads_as_none() {
        let furniture = rules("chunk\tline\tshape\texcerpt\nchunks_adoc/a.adoc\t4\trepeated label\t(Corbis.)\n");
        let restore = rules("chunk\tline\trule\tpage\toutcome\nchunks_adoc/a.adoc\t35\tglued-digit\t3\trepaired\n");

        assert_eq!(rules_for("chunks_adoc/a.adoc", &furniture, &restore), "furniture: repeated label ×1; restore: glued-digit ×1");
        assert_eq!(rules_for("chunks_adoc/b.adoc", &furniture, &restore), "none recorded");
    }

    /// **The region is the flagged line and the lines either side of it**, in reading order.
    #[test]
    fn the_region_carries_the_flagged_line_and_its_neighbours() {
        let line = |text: &str| LineFacts { text: text.to_string(), size: 10.0, bold: false, y: 0.0, x: 0.0 };

        let lines = vec![
            line("the four elements"),
            line("be interactions of elements"),
            line(".THE FOUR ELEMENTS. be interactions of elements, the subje istry."),
            line("Yet the subject is chemistry"),
            line("a wholly unrelated sentence about birds"),
        ];

        let source = page_source(&lines, CAPTION);

        assert_eq!(source.len(), CONTEXT * 2 + 1, "the line and the ones either side");
        assert_eq!(
            source[CONTEXT],
            ".THE FOUR ELEMENTS. be interactions of elements, the subje istry.",
            "the flagged line is the middle of the region and not its first"
        );
        assert_eq!(page_source(&lines, "nothing in common whatsoever"), Vec::<String>::new());
    }

    /// **The page is settled over the chapter's range and not taken from its head**, which the first run measured
    /// carrying a different sentence: the range is the fact the map carries and the page inside it is a measurement.
    #[test]
    fn the_page_is_taken_from_the_range_and_not_from_its_head() {
        let line = |text: &str| LineFacts { text: text.to_string(), size: 10.0, bold: false, y: 0.0, x: 0.0 };

        let ranges: BTreeMap<String, (u32, u32)> =
            [("Conservation Laws", (33, 36))].into_iter().map(|(title, range)| (title.to_string(), range)).collect();

        // **`PageLines::page` is 0-based and the map's pages are 1-based**, so the pages below are 32, 33 and 34 and the
        // physical numbers they answer to are 33, 34 and 35 — the trap the first run fell into.
        let lines = vec![
            PageLines { page: 31, height: 700.0, contents: false, lines: vec![line("a wholly unrelated sentence")] },
            PageLines { page: 32, height: 700.0, contents: false, lines: vec![line("the property is still conserved")] },
            PageLines { page: 33, height: 700.0, contents: false, lines: vec![line("conserved to the unaided senses")] },
        ];

        let page = page_under(&ranges, &lines, "chunks_adoc/00005_Conservation Laws.adoc", "conserved to the unaided senses");

        assert_eq!(page, Some(34), "the page carrying more of the line's words, and not the range's first");
        assert_eq!(page_under(&ranges, &lines, "chunks_adoc/99999_Nowhere.adoc", "anything"), None);
    }

    /// **A source cell holds several lines of the page in one line**, which is what keeps a row whole.
    #[test]
    fn a_source_cell_holds_the_region_on_one_line() {
        let line = |text: &str| LineFacts { text: text.to_string(), size: 10.0, bold: false, y: 0.0, x: 0.0 };

        let rows = vec![Row {
            chapter: "chunks_adoc/a.adoc".into(),
            line: 5,
            shape: suspicion::STRAY_MARK.to_string(),
            page: 19,
            source: page_source(&[line("a\nb")], "a b").join(JOIN),
            book: CAPTION.to_string(),
            rules: "none recorded".into(),
        }];

        let written = table(&rows);

        assert_eq!(written.lines().count(), 2, "a header and one row");
        assert!(!written.lines().nth(1).expect("the row").contains('\n'), "the cell carries no line break");
    }
}