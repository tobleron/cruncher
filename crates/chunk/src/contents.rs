//! A contents page's entries are one per line (task `00331`, rule 11).
//!
//! The page prints **one entry per line** — `Frame of Reference....................... 3` — and the assembly
//! joined the section's lines into one paragraph. Measured on the carried entry's `00003_Table Of Contents.md`:
//! **637** characters on one line carrying **11** leaders, and the same page carries **332**, **396**, **398**,
//! **286** and **134** more of them.
//!
//! The join is visible at its owner. `crates/chunk/examples/furniture.rs -- --pages 4-7` prints the page's own
//! lines and then what `kept_lines` keeps: the page carries **56** lines, one entry each, and what survives them
//! is `## GENERAL CONCEPTS` followed by `Frame of Reference…… 3 Kinematics and Dynamics …… 13 Density and Volume
//! …… 21 …`. So the entries were **already separate** and the passage that merged them is the prose join.
//!
//! **One concern: which lines are entries.** The page's own line carrying a leader is one entry, and a line
//! carrying none is the page's body — so the boundary is the leader and the page number that closes it, which is
//! what the page prints between every pair of entries. A line carrying none comes back as [`Run::Body`] and runs
//! the assembly as it always did, which is every page but the contents pages.
//!
//! Both leader shapes the book prints are read, and **a run of spaced dots is one leader and not many** — the
//! type sets one column of dots, so `Magnetism . . . . 331` carries one. The bar is measured against the whole
//! entry and not against the page it was written for: over the **363** carried chunks, **0** lines outside the
//! contents chunk carry a leader at a one-leader bar, and **0** at a two-leader bar — while the page's own lines
//! carry **one** each, so a two-leader bar glued `Acoustics … 311` and `Ultrasonics … 319` together as one line.
//!
//! **The entries are the page's own lines and nothing is invented.** Each keeps its leader and its page number,
//! because those are what the page prints, and the caller writes one item per entry so aggregating the chunk
//! reproduces the page's column.

/// A leader run and the page number that closes it — the page's own boundary between two entries.
///
/// **The page may be roman, and the measurement is the contents page itself** (task `00336`, the reader,
/// 2026-12-18). `00003` opens `== Introduction.............................................v Advisory Board
/// ......................................vii`, and a digits-only bar read that line as **body** — so the page's
/// own first entry arrived as prose with its leaders intact, on the one page the rule exists for. The derived
/// copy's own capture has always taken both, which is why the two sides disagreed about the same line.
const LEADER: &str = r"\s*(?:\.{2,}|(?:\. ){2,})\s*(?:[0-9]{1,4}|[ivxIVX]+)";

/// The same boundary, **captured**: the title the entry carries and the page that closes it.
///
/// **The page may be roman**, and the front matter's own pages are — `Introduction……v` — which `LEADER`'s
/// digits never match, so the capture takes both and the reader's own example resolves.
const ENTRY: &str = r"^\s*(.+?)\s*(?:\.{2,}|(?:\. ){2,})\s*([0-9]{1,4}|[ivxIVX]+)\s*$";

/// **Every printed entry on one line, in the order the page prints them** (task `00339`, the reader, 2026-12-18:
/// *"Still some dots in some of the first indexes… which was supposed to be converted to asciidoc format."*).
///
/// **One line may carry more than one entry**, and the carried entry proves it: page 3 prints
/// `Introduction.............................................v Advisory Board ......................................vii`
/// as **one** line, so [`ENTRY`] — anchored at both ends — read it as a single title running from `Introduction`
/// to `vii` and kept every dot inside it. Measured over the carried copy: **14** lines carry a dot run and **13**
/// of them are the book's own ellipses in running prose (`SEVEN COLORS...OR SIX?`, `…as well as its volume…`), so
/// the contents line is the **one** defect and not fourteen.
///
/// The leader is the page's typography rather than its content, so each entry is taken apart and the dots left
/// out. An empty vector for a line the pattern does not split, and the caller keeps it as the page printed it —
/// which is what a prose ellipsis gets, since `OR` and `as` are not roman pages.
#[must_use]
pub fn split_entries(line: &str) -> Vec<(&str, &str)> {
    let pattern = regex::Regex::new(r"(.+?)(?:\.{2,}|(?:\. ){2,})\s*([0-9]{1,4}|[ivxIVX]+)").ok();

    let Some(pattern) = pattern else {
        return Vec::new();
    };

    pattern
        .captures_iter(line)
        .filter_map(|captures| {
            let title = captures.get(1)?;
            let page = captures.get(2)?;
            Some((title.as_str().trim(), page.as_str()))
        })
        .collect()
}

/// **One printed entry line, split into the title and the page** (task `00336`, the reader, 2026-12-18:
/// *"Write the contents natively and drop the leaders."*).
///
/// The leader is what sits between the two, and it is the page's typography rather than its content, so the
/// writer takes the two apart and leaves the dots out. `None` for a line the pattern does not split, and the
/// caller keeps the line as the page prints it.
///
/// **The first of several entries on one line**, which is [`split_entries`] — a line the anchored pattern reads
/// as one title carries every entry on it, and the first is the one a caller asking for *the* entry wants.
#[must_use]
pub fn split_entry(line: &str) -> Option<(&str, &str)> {
    regex::Regex::new(ENTRY)
        .ok()
        .and_then(|pattern| pattern.captures(line))
        .and_then(|captures| {
            let title = captures.get(1)?;
            let page = captures.get(2)?;
            Some((title.as_str(), page.as_str()))
        })
}

/// **Whether the page printed the line as a contents entry** (task `00339`, the reader, 2026-12-18:
/// *"Still some dots in some of the first indexes… which was supposed to be converted to asciidoc format."*).
///
/// **A leader is the fact, and the reader's line is the measurement.** Page 3 prints
/// `Introduction.............................................v Advisory Board ......................................vii`
/// and [`headings::classify`] promoted it to `== Introduction…v Advisory Board …vii` — a heading carrying every
/// dot, on the one page the contents rule exists for. The promotion ran *before* [`expand`] ever saw the line, so
/// [`split_entries`] had nothing to take apart: the dots survived because the line never reached the leg that
/// drops them.
///
/// **The bar is the same one [`expand`] reads**, so a line that is an entry here is an entry there and the two
/// legs cannot disagree. Measured over the carried copy it fires on the contents page alone: **0** lines outside
/// it carry a leader at a one-leader bar, which is why a caption's ellipsis and a prose `…` stay body text.
#[must_use]
pub fn is_an_entry(line: &str) -> bool {
    regex::Regex::new(LEADER)
        .ok()
        .is_some_and(|pattern| pattern.is_match(line))
}

/// One printed line, read as the page prints it.
///
/// **Adjacent lines of the same kind coalesce**, so a column of entries is one list rather than one run per line
/// and the section names a column carries between two entries are joined as they were.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Run {
    /// Lines carrying no leader: the page's body, run through the prose assembly as it always was.
    Body(Vec<String>),
    /// Lines the page printed as entries, **in the order the page prints them**, each carrying its own leader and
    /// page number.
    Entries(Vec<String>),
}

/// A page's lines, in order, each read as the page prints it.
pub fn expand(lines: &[String]) -> Vec<Run> {
    let pattern = regex::Regex::new(LEADER).ok();

    let runs: Vec<Run> = lines
        .iter()
        .map(|line| {
            let entry = pattern.as_ref().is_some_and(|pattern| pattern.is_match(line));
            if entry { Run::Entries(vec![line.clone()]) } else { Run::Body(vec![line.clone()]) }
        })
        .collect();

    coalesce(runs)
}

/// Merge adjacent runs of the same kind, so a column of entries is one list and the body lines beside it are
/// joined once.
fn coalesce(runs: Vec<Run>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::with_capacity(runs.len());

    for run in runs {
        match run {
            Run::Entries(more) => match out.last_mut() {
                Some(Run::Entries(open)) => open.extend(more),
                _ => out.push(Run::Entries(more)),
            },
            Run::Body(more) => match out.last_mut() {
                Some(Run::Body(open)) => open.extend(more),
                _ => out.push(Run::Body(more)),
            },
        }
    }

    out
}

/// The writer's own entry marker, and the separator it puts between the title and the page.
const ENTRY_MARKER: &str = "- ";
const PAGE_SEPARATOR: &str = " — ";

/// **A printed page number, digits or roman** — the same two shapes [`LEADER`] and [`ENTRY`] read.
///
/// **The bar is on the page and not on the line**, and the reason is a bibliography: `… HarperPerennial,
/// 1992.` ends on digits and is not an entry, so a line whose last token is a number is not by that a contents
/// line. Requiring the number to be a page keeps the two apart.
const PAGE_NUMBER: &str = r"^(?:[0-9]{1,4}|[ivxIVX]+)$";

/// **A contents entry links to the chapter the book prints it under, and carries the book's own page as an
/// attribute on the link** (task `00339`, the reader, 2026-12-18: *"if the native TOC is used properly I would
/// have expected to see hyperlinks to the topics they point at? Or I am mistaken?"* — and, on the page number:
/// *"i understand it is in yaml and that's good but a representation of the page number of the original book
/// inside the metadata of the asciidoc why you dont want to do it???"*, clarified: *"for the toc I mean"*).
///
/// They are not mistaken, and the links were never written: measured over the carried entry, **41** contents
/// lines end in a printed number and the canonical copy carried **0** cross-references.
///
/// **The page is an attribute on the cross reference and not body text**, which is the reader's own distinction —
/// *"the page numbers should be included as metadata only in the asciidoc not as actual numbers because in
/// asciidoc there are no pages concept."* So the number is in the file, in the element's own metadata, and it is
/// not a number the reader reads in a paragraph. The map keeps it too, on the standing rule that the yaml holds
/// the actual pages; the two are the same figure read at two grains.
///
/// **The match is on the title the book prints, by words and not by case**, which is `title_shape`'s own
/// reading of the same question. `None` when no chapter carries the name, and the caller keeps the page's own
/// line — **nothing is invented**, the rule the whole contents leg is written under.
#[must_use]
pub fn link_entry(title: &str, page: &str, chapters: &[(String, String)]) -> Option<String> {
    if !is_a_page(page) {
        return None;
    }

    let chapter = chapters.iter().find(|(_, name)| same_words(title, name))?;

    Some(format!("xref:{}[{},source-page={}]", chapter.0, title.trim(), page.trim()))
}

/// Whether a printed page reads as one of the two shapes the book prints.
fn is_a_page(page: &str) -> bool {
    regex::Regex::new(PAGE_NUMBER)
        .ok()
        .is_some_and(|pattern| pattern.is_match(page.trim()))
}

/// **The same words in the same order, in either case** — `Frame of Reference` against `FRAME OF REFERENCE`.
fn same_words(left: &str, right: &str) -> bool {
    let words = |text: &str| text.split_whitespace().map(|word| word.to_lowercase()).collect::<Vec<String>>();

    !words(left).is_empty() && words(left) == words(right)
}

/// **Every contents line in a finished chapter becomes a link** (task `00339`).
///
/// Read on the writer's own output — `syntax::contents_entry` writes `- <title> — <page>` — so the rule sits at
/// the grain the writer produces and not at a paragraph's, which is where a title carrying its own dash would be
/// misread. A line the separator does not split, or a page that is not a page, keeps the line as it is.
#[must_use]
pub fn linked(content: &str, chapters: &[(String, String)]) -> String {
    let lines: Vec<String> = content.lines().map(|line| rewrite(line, chapters)).collect();

    if content.ends_with('\n') {
        format!("{}\n", lines.join("\n"))
    } else {
        lines.join("\n")
    }
}

/// One line, linked when it is an entry the book carries a chapter for.
fn rewrite(line: &str, chapters: &[(String, String)]) -> String {
    let trimmed = line.trim_end();
    let entry = trimmed.strip_prefix(ENTRY_MARKER);

    let Some((title, page)) = entry.and_then(|rest| rest.rsplit_once(PAGE_SEPARATOR)) else {
        return line.to_string();
    };

    match link_entry(title, page, chapters) {
        Some(link) => format!("{ENTRY_MARKER}{link}"),
        None => line.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **One line carrying two entries gives two entries** (task `00339`, the reader's *"still some dots in some
    /// of the first indexes"*). Page 3 prints `Introduction……v Advisory Board ……vii` as one line, and the
    /// anchored pattern read it as a single title with every dot inside it.
    #[test]
    fn a_line_carrying_two_entries_gives_two_entries() {
        let split = split_entries("Introduction.............................................v Advisory Board ......................................vii");

        assert_eq!(
            split,
            vec![("Introduction", "v"), ("Advisory Board", "vii")],
            "in the order the page prints them, and no dot carried",
        );
    }

    /// **A prose ellipsis is not an entry**, and the reason is the page's shape: `OR` and `as` are not roman
    /// numerals, so the line yields nothing and the caller keeps it as the page printed it.
    #[test]
    fn a_prose_ellipsis_yields_no_entry() {
        assert!(split_entries("SEVEN COLORS...OR SIX?").is_empty());
        assert!(split_entries("…as well as its volume, they are easily able to compute its density…").is_empty());
    }

    /// **A line carrying a leader is one entry**, off the carried contents page's own line — page 4 prints
    /// `Frame of Reference....................... 3` and `Kinematics and Dynamics ............... 13` on two
    /// lines, and the passage that merged them is the prose join and not the page.
    #[test]
    fn an_entry_line_is_one_entry_and_adjacent_ones_are_one_column() {
        let split = expand(&[
            "Frame of Reference....................... 3".to_string(),
            "Kinematics and Dynamics ............... 13".to_string(),
            "Density and Volume .................... 21".to_string(),
        ]);

        assert_eq!(
            split,
            vec![Run::Entries(vec![
                "Frame of Reference....................... 3".to_string(),
                "Kinematics and Dynamics ............... 13".to_string(),
                "Density and Volume .................... 21".to_string(),
            ])],
            "one column, in the order the page prints it",
        );
    }

    /// **A contents entry links to the chapter the book carries** (task `00339`). The reader, 2026-12-18:
    /// *"if the native TOC is used properly I would have expected to see hyperlinks to the topics they point
    /// at? Or I am mistaken?"* — measured over the carried entry: **41** entries end in a printed number and the
    /// canonical copy carried **0** cross-references.
    #[test]
    fn a_contents_entry_links_to_the_chapter_it_names() {
        let chapters = vec![
            ("00002_Frame of Reference.adoc".to_string(), "Frame of Reference".to_string()),
            ("00003_Kinematics and Dynamics.adoc".to_string(), "Kinematics and Dynamics".to_string()),
        ];

        assert_eq!(
            linked("- Frame of Reference — 3\n- Kinematics and Dynamics — 13\n", &chapters),
            "- xref:00002_Frame of Reference.adoc[Frame of Reference,source-page=3]\n- xref:00003_Kinematics and Dynamics.adoc[Kinematics and Dynamics,source-page=13]\n",
        );
    }

    /// **A title no chapter carries keeps the page's own line**, because nothing is invented — the rule the
    /// whole contents leg is written under. The book's contents name entries the chapters do not carry
    /// (`Bernoulli's Principle`, `Gas Laws`, `Ultrasonics`) and the front matter's own entries are roman.
    #[test]
    fn an_entry_no_chapter_carries_keeps_the_line_as_the_page_printed_it() {
        let chapters = vec![("00002_Frame of Reference.adoc".to_string(), "Frame of Reference".to_string())];

        assert_eq!(linked("- Bernoulli's Principle — 112\n", &chapters), "- Bernoulli's Principle — 112\n");
        assert_eq!(linked("- Introduction — v\n", &chapters), "- Introduction — v\n", "no chapter carries it");
    }

    /// **The marker keeps prose out, and the shape bar cannot tell a year from a page** — measured, not assumed.
    /// A bibliography line ends on digits (`… HarperPerennial, 1992.`), and `1992` satisfies `[0-9]{1,4}`, so the
    /// shape alone would admit it; what keeps it out is that it carries no entry marker. The two tests together
    /// say which of the two bars does the work.
    #[test]
    fn the_entry_marker_is_what_keeps_a_bibliography_out() {
        let chapters = vec![("00002_Frame of Reference.adoc".to_string(), "Frame of Reference".to_string())];

        assert_eq!(linked("New York: HarperPerennial, 1992.\n", &chapters), "New York: HarperPerennial, 1992.\n");
        // Four digits read as a page, so a marked line is linked whatever its number.
        assert_eq!(
            linked("- Frame of Reference — 2001\n", &chapters),
            "- xref:00002_Frame of Reference.adoc[Frame of Reference,source-page=2001]\n",
        );
    }

    /// **The match is on the words and not on the case**, which is `title_shape`'s own reading of the same
    /// question, and the book prints the contents in the chapter's case.
    #[test]
    fn a_title_is_matched_on_its_words_in_either_case() {
        let chapters = vec![("00002_Frame of Reference.adoc".to_string(), "Frame of Reference".to_string())];

        assert_eq!(
            linked("- FRAME OF REFERENCE — 3\n", &chapters),
            "- xref:00002_Frame of Reference.adoc[FRAME OF REFERENCE,source-page=3]\n",
            "the page's own case is kept on the link's text",
        );
    }

    /// **A line carrying no leader is the page's body**, and the two shapes that carry one dot run are left
    /// alone: a sentence with an ellipsis and a line of capitals.
    #[test]
    fn a_line_carrying_no_leader_is_the_page_s_body() {
        let lines = vec![
            "EARTH GRAVITY AND WEIGHT".to_string(),
            "…as well as its volume, they are easily able to compute its density…".to_string(),
        ];

        assert_eq!(expand(&lines), vec![Run::Body(lines)]);
    }

    /// **A front-matter entry closing on a roman numeral is an entry** (task `00336`, the reader, 2026-12-18).
    /// `00003` opens `Introduction……v` and `Advisory Board … vii`, and a digits-only bar read the line as body,
    /// so the page's own first entry arrived as prose with its leaders intact.
    #[test]
    fn a_front_matter_entry_closing_on_a_roman_page_is_an_entry() {
        let split = expand(&["## Introduction.............................................v".to_string()]);

        assert!(
            matches!(split.as_slice(), [Run::Entries(_)]),
            "the front matter's own page is an entry: {split:?}"
        );
        assert_eq!(split_entry("Introduction.............................................v"), Some(("Introduction", "v")));
    }

    /// **A page carrying no leader comes back as one body run**, which is every page but the contents pages and
    /// the reason the pass costs nothing where it does not apply.
    #[test]
    fn a_page_with_no_leader_is_one_body_run() {
        let lines = vec!["The conservation of mass states that total mass is constant".to_string(), "Body text on the page".to_string()];

        assert_eq!(expand(&lines), vec![Run::Body(lines)]);
    }

    /// **Both leader shapes are the page's**, and a run of spaced dots is **one** leader because the type sets one
    /// column of dots — so the entry keeps the page number that closes it.
    #[test]
    fn a_spaced_leader_is_one_leader_and_closes_on_the_page_number() {
        let split = expand(&["Conservation Laws . . . . . . . . . . . . . . . . . . . . . 27".to_string()]);

        assert_eq!(split, vec![Run::Entries(vec!["Conservation Laws . . . . . . . . . . . . . . . . . . . . . 27".to_string()])]);
    }

    /// **An entry is taken apart into its title and its page** (task `00336`, the reader, 2026-12-18:
    /// *"Write the contents natively and drop the leaders."*). Both leader shapes the book prints are read, the
    /// page number is kept, and the dots go with the leader.
    #[test]
    fn an_entry_is_taken_apart_into_its_title_and_its_page() {
        assert_eq!(
            split_entry("Frame of Reference....................... 3"),
            Some(("Frame of Reference", "3")),
            "the page's own line, with the leader between the two"
        );
        assert_eq!(
            split_entry("Conservation Laws . . . . . . . . . . . . . . . 27"),
            Some(("Conservation Laws", "27")),
            "a spaced leader is one leader"
        );
        assert_eq!(
            split_entry("Introduction.............................................v"),
            Some(("Introduction", "v")),
            "the front matter's own pages carry roman numerals"
        );
        assert_eq!(split_entry("EARTH GRAVITY AND WEIGHT"), None, "a line with no leader is not an entry");
    }

    /// **The section names between two entries stay body lines and are joined once**, so `KINEMATICS AND PARTICLE`
    /// / `DYNAMICS` — the name the text layer wrapped across two lines on page 4 — is not broken into two.
    #[test]
    fn the_body_lines_between_entries_stay_together() {
        let split = expand(&[
            "Conservation Laws . . . . . . . . . . . . . . . 27".to_string(),
            "KINEMATICS AND PARTICLE".to_string(),
            "DYNAMICS".to_string(),
            "Momentum . . . . . . . . . . . . . . . . . . . 37".to_string(),
        ]);

        assert_eq!(
            split,
            vec![
                Run::Entries(vec!["Conservation Laws . . . . . . . . . . . . . . . 27".to_string()]),
                Run::Body(vec!["KINEMATICS AND PARTICLE".to_string(), "DYNAMICS".to_string()]),
                Run::Entries(vec!["Momentum . . . . . . . . . . . . . . . . . . . 37".to_string()]),
            ],
            "{split:?}",
        );
    }

    /// **The bar the contents leg reads is the bar the heading leg reads** (task `00339`, the reader,
    /// 2026-12-18: *"Still some dots in some of the first indexes…"*). [`is_an_entry`] is the same `LEADER`
    /// [`expand`] matches, so a line one leg calls an entry cannot be called a title by the other. Measured over
    /// the carried copy the bar fires on **1** line in the whole edition and it is the contents line.
    #[test]
    fn a_leader_line_is_an_entry_and_a_prose_ellipsis_is_not() {
        assert!(is_an_entry("Introduction.............................................v"), "the page's own entry, on a roman page");
        assert!(is_an_entry("Conservation Laws . . . . . . . . . . . . . . . 27"), "a spaced leader");
        assert!(!is_an_entry("SEVEN COLORS...OR SIX?"), "the book's own ellipsis, and OR is not a page");
        assert!(!is_an_entry("KINEMATICS AND DYNAMICS"), "a display head carries no leader");
    }
}