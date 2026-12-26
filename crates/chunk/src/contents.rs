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

    // **A line ending in a conjunction is the first half of the next entry.**
    // The page wraps an entry across two lines — `Mechanical Advantage and` /
    // `Simple Machines ........ 157` — so the first half carries no leader
    // and the second carries the page. Joining the two restores the entry
    // whole, in any book: the conjunction, not the wording, is the seam.
    let mut joined: Vec<String> = Vec::with_capacity(lines.len());
    for line in lines {
        if let Some(last) = joined.last_mut() {
            let ends_on_conjunction = last
                .split_whitespace()
                .last()
                .is_some_and(|word| matches!(word.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase().as_str(), "and" | "or"));
            if ends_on_conjunction && pattern.as_ref().is_some_and(|p| p.is_match(line)) {
                *last = format!("{} {}", last.trim_end(), line.trim());
                continue;
            }
        }
        joined.push(line.clone());
    }

    let runs: Vec<Run> = joined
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

/// **A place an entry can arrive, and the page the book prints there.**
///
/// **The page is what breaks a tie between two places of the same name**, and the carried book is the measurement:
/// *Thermodynamics* is printed twice, at **181-202** and at **216-235**, and its contents entry for printed page
/// **216** reached the first — the chapter the reader was not given. The engine's page count and the book's own
/// number are not comparable, so the entry's number can only be read against the book's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub anchor: String,
    pub name: String,

    /// **The page the book prints on this place's first page**, as the book prints it — `181`, or `vii`.
    ///
    /// A heading **inside** a chapter carries `None`, because the chapter's folio is the page the chapter *opens* on
    /// and a heading further in prints a later one. The tie-break therefore reads chapter names, and every heading
    /// keeps the reading it had before.
    pub printed_start: Option<String>,
}

impl Target {
    /// **The arabic page this place opens on** — `None` for a roman folio and for a place that carries none, which
    /// is the front matter's own `vii` and every heading inside a chapter.
    fn opens_on(&self) -> Option<u32> {
        self.printed_start.as_deref()?.trim().parse().ok()
    }
}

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
pub fn link_entry(title: &str, page: &str, chapters: &[Target], own: &str) -> Option<String> {
    let page = page.trim();

    // **A list the book prints without pages still links**, and the measurement is the gap it closed. The book prints
    // its contents twice: once with a printed page beside every entry — the **43** in the front matter — and once as
    // a column of section names with no page at all, on the part opener. The second list carried **38** entries whose
    // words a heading of the book carries, and every one of them was thrown away by a guard written for something
    // else: `is_a_page` keeps a bibliography's `- … HarperPerennial, 1992.` out of the contents leg, and a line with
    // no page is not that line. The page is an attribute on the link, so where there is none the link carries none.
    if page.is_empty() {
        let chapter = target_for(title, "", chapters, own)?;

        return Some(format!("xref:{}[{}]", chapter.anchor, title.trim()));
    }

    if !is_a_page(page) {
        return None;
    }

    let chapter = target_for(title, page, chapters, own)?;

    Some(format!("xref:{}[{},source-page={}]", chapter.anchor, title.trim(), page))
}

/// Whether a printed page reads as one of the two shapes the book prints.
fn is_a_page(page: &str) -> bool {
    regex::Regex::new(PAGE_NUMBER)
        .ok()
        .is_some_and(|pattern| pattern.is_match(page.trim()))
}

/// **The same words in the same order, in either case** — `Frame of Reference` against `FRAME OF REFERENCE`.
fn same_words(left: &str, right: &str) -> bool {
    !words_of(left).is_empty() && words_of(left) == words_of(right)
}

fn words_of(text: &str) -> Vec<String> {
    text.split_whitespace().map(|word| word.to_lowercase()).collect()
}

/// **The place an entry arrives at: the name it carries, or the book's own longer title for it.**
///
/// **The contents entry is shorter than the heading, and that is the book's own doing.** Measured over the carried
/// edition's **11** entries no heading carries the words of: `GRAVITY` is printed as `SPECIFIC GRAVITY`, `Simple
/// Machines` as `MECHANICAL ADVANTAGE AND SIMPLE MACHINES`, `Advisory Board` as `ADVISORY BOARD TITLE`, and
/// `AND OSCILLATION` — an entry the page split across two lines — as `WAVE MOTION AND OSCILLATION`. Five of the eleven
/// are that shape, and the entry names the section while the book prints the section's whole title.
///
/// **The exact match is tried first and the shortest title takes the rest**, and both are the reason: a reader who
/// clicks an entry wants the section it names, and where two headings contain the words the shorter one is the
/// section and the longer one is a title that quotes it — `SPECIFIC GRAVITY` against `SPECIFIC GRAVITY AND THE
/// DENSITIES OF PLANETS`.
///
/// **And where the same name is printed twice, the page the reader was given owns the link** — the book prints
/// *Thermodynamics* at **181-202** and at **216-235**, and the entry for **216** took the first by order alone. The
/// place opening on the latest printed page at or before the entry's own is the one the entry names; a roman folio
/// and a heading inside a chapter carry no page, so both keep the reading they had.
fn target_for<'a>(title: &str, page: &str, chapters: &'a [Target], own: &str) -> Option<&'a Target> {
    // **An empty exclusion excludes nothing**, and the measurement is what the filter had been doing: `starts_with("")`
    // is true of every anchor, so the part opener's own column — which passes no exclusion, because its own chapter
    // *is* where its section sits — reached an empty list and every one of its entries fell to the shortest-title
    // fallback. The exact match is now tried first, which is the rule this function has always stated.
    let reachable: Vec<&Target> = chapters
        .iter()
        .filter(|target| own.is_empty() || !target.anchor.starts_with(own))
        .collect();

    let named: Vec<&Target> = reachable
        .iter()
        .copied()
        .filter(|target| same_words(title, &target.name))
        .collect();

    on_the_page(page, &named)
        .or_else(|| named.first().copied())
        .or_else(|| shortest_containing(title, chapters))
        .or_else(|| page_inside(page, &reachable))
}

/// **The chapter whose pages the entry's page falls inside** — the last one
/// opening at or before it, with a next chapter opening after it. The name
/// failed, so the page alone decides: an entry for a page no chapter opens
/// on still belongs to the chapter that spans it. The next-chapter bound
/// keeps an entry past the last chapter (a subject index at page 373 in a
/// book ending at 365) from linking into it, in any book.
fn page_inside<'a>(page: &str, chapters: &[&'a Target]) -> Option<&'a Target> {
    let asked = page.trim().parse::<u32>().ok()?;

    let starts: Vec<Option<u32>> = chapters.iter().map(|target| target.opens_on()).collect();
    chapters
        .iter()
        .zip(&starts)
        // **The last match, read backwards** — the same answer `.filter(..).last()` gives, taken from the end
        // instead of walking the whole chain to its last element.
        .rev()
        .find(|(target, start)| {
            start.is_some_and(|opens| opens <= asked)
                && chapters
                    .iter()
                    .skip_while(|other| other.anchor != target.anchor)
                    .skip(1)
                    .filter_map(|other| other.opens_on())
                    .next()
                    .is_some_and(|next| next > asked)
        })
        .map(|(target, _)| *target)
}

/// **The place the entry's own page falls inside** — the latest one opening at or before it.
fn on_the_page<'a>(page: &str, named: &[&'a Target]) -> Option<&'a Target> {
    let asked = page.trim().parse::<u32>().ok()?;

    named
        .iter()
        .copied()
        .filter(|target| target.opens_on().is_some_and(|opens| opens <= asked))
        .max_by_key(|target| target.opens_on().unwrap_or_default())
}

fn shortest_containing<'a>(title: &str, chapters: &'a [Target]) -> Option<&'a Target> {
    let entry = words_of(title);

    if entry.is_empty() {
        return None;
    }

    chapters
        .iter()
        .filter(|target| {
            let held = words_of(&target.name);

            held.len() >= entry.len() && held.windows(entry.len()).any(|window| *window == entry)
        })
        .min_by_key(|target| words_of(&target.name).len())
}

/// **Every contents line in a finished chapter becomes a link** (task `00339`).
///
/// Read on the writer's own output — `syntax::contents_entry` writes `- <title> — <page>` — so the rule sits at
/// the grain the writer produces and not at a paragraph's, which is where a title carrying its own dash would be
/// misread. A line the separator does not split, or a page that is not a page, keeps the line as it is.
#[must_use]
pub fn linked(content: &str, chapters: &[Target], own: &str) -> String {
    let lines: Vec<String> = content.lines().map(|line| rewrite(line, chapters, own)).collect();

    if content.ends_with('\n') {
        format!("{}\n", lines.join("\n"))
    } else {
        lines.join("\n")
    }
}

/// One line, linked when it is an entry the book carries a chapter for.
fn rewrite(line: &str, chapters: &[Target], own: &str) -> String {
    let trimmed = line.trim_end();
    let entry = trimmed.strip_prefix(ENTRY_MARKER);

    let Some((title, page)) = entry.and_then(|rest| rest.rsplit_once(PAGE_SEPARATOR)) else {
        // **A line with no page beside it is still an entry the book may carry** — the part opener's own column,
        // measured at **38** entries whose words a heading carries. `link_entry` returns `None` where nothing carries
        // the name, so a prose line that is not an entry comes back exactly as the page printed it.
        //
        // **The entry's own chapter is not excluded here**, and the measurement is the four it cost: a part opener's
        // column carries no page, and its own chapter *is* where its section sits — `MAGNETISM`, `ACOUSTICS`,
        // `MOLECULAR DYNAMICS` and `ULTRASONICS` all linked into the chapter that carries them, which is the right
        // place. Only a contents page with printed pages beside its entries has its own list as a target.
        return entry
            .and_then(|rest| link_entry(rest, "", chapters, ""))
            .map(|link| format!("{ENTRY_MARKER}{link}"))
            .unwrap_or_else(|| line.to_string());
    };

    match link_entry(title, page, chapters, own) {
        Some(link) => format!("{ENTRY_MARKER}{link}"),
        // **An entry nothing carries keeps its title, and the page leaves the line** (the reader, 2026-12-20:
        // *"Momentum 37 is still the same as well"*, on the earlier *"Why the backslashes?"*). Two routes were tried
        // and both failed on the same reader-visible fact — the number is printed:
        //
        // - `- <title> // page <page>` printed the marker, because `//` opens a comment only at the **start** of a
        //   line, so mid-line the reader reads it as text.
        // - `- <title> — <page>` keeps the writer's own line and still prints the number, which is the figure the
        //   reader filed twice.
        //
        // **The number has nowhere to be invisible** unless the entry links to something, and an entry's own
        // attribute is metadata only on a link — so where there is nothing to link to, the number leaves the text
        // and stays where it already is: `map.yaml` carries every entry's page range and its printed folio, and the
        // derived copy keeps `- <title> — <page>` because the model reads the number. Measured on the carried entry:
        // **19** of the **43** entries took this arm and **24** linked. The gap is a match that stops at chapter
        // titles — `Momentum` appears **4** times as a heading the book prints, so the link is reachable once the
        // match reads headings at any level, and section anchors are what is missing.
        None => format!("{ENTRY_MARKER}{}", title.trim()),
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
            Target { anchor: "00002_Frame of Reference.adoc".to_string(), name: "Frame of Reference".to_string(),
                     printed_start: Some("1".to_string()) },
            Target { anchor: "00003_Kinematics and Dynamics.adoc".to_string(), name: "Kinematics and Dynamics".to_string(),
                     printed_start: Some("13".to_string()) },
        ];

        assert_eq!(
            linked("- Frame of Reference — 3\n- Kinematics and Dynamics — 13\n", &chapters, ""),
            "- xref:00002_Frame of Reference.adoc[Frame of Reference,source-page=3]\n- xref:00003_Kinematics and Dynamics.adoc[Kinematics and Dynamics,source-page=13]\n",
        );
    }

    /// **A title nothing carries keeps its words and loses its number** (the reader, 2026-12-20: *"Momentum 37 is
    /// still the same as well"*). Nothing is invented — the title is the page's — and the page is not lost: `map.yaml`
    /// carries every entry's page range and its printed folio, and the derived copy keeps the number for the model.
    /// The book's contents name entries the chapters do not carry (`Bernoulli's Principle`, `Gas Laws`,
    /// `Ultrasonics`) and the front matter's own entries are roman, so both shapes take this arm.
    #[test]
    fn an_entry_no_chapter_carries_keeps_its_words_and_loses_its_number() {
        let chapters = vec![Target { anchor: "00002_Frame of Reference.adoc".to_string(),
                                name: "Frame of Reference".to_string(), printed_start: Some("1".to_string()) }];

        assert_eq!(linked("- Bernoulli's Principle — 112\n", &chapters, ""), "- Bernoulli's Principle\n");
        assert_eq!(linked("- Introduction — v\n", &chapters, ""), "- Introduction\n", "no chapter carries it");
    }

    /// **The marker keeps prose out, and the shape bar cannot tell a year from a page** — measured, not assumed.
    /// A bibliography line ends on digits (`… HarperPerennial, 1992.`), and `1992` satisfies `[0-9]{1,4}`, so the
    /// shape alone would admit it; what keeps it out is that it carries no entry marker. The two tests together
    /// say which of the two bars does the work.
    #[test]
    fn the_entry_marker_is_what_keeps_a_bibliography_out() {
        let chapters = vec![Target { anchor: "00002_Frame of Reference.adoc".to_string(),
                                name: "Frame of Reference".to_string(), printed_start: Some("1".to_string()) }];

        assert_eq!(linked("New York: HarperPerennial, 1992.\n", &chapters, ""), "New York: HarperPerennial, 1992.\n");
        // Four digits read as a page, so a marked line is linked whatever its number.
        assert_eq!(
            linked("- Frame of Reference — 2001\n", &chapters, ""),
            "- xref:00002_Frame of Reference.adoc[Frame of Reference,source-page=2001]\n",
        );
    }

    /// **The match is on the words and not on the case**, which is `title_shape`'s own reading of the same
    /// question, and the book prints the contents in the chapter's case.
    #[test]
    fn a_title_is_matched_on_its_words_in_either_case() {
        let chapters = vec![Target { anchor: "00002_Frame of Reference.adoc".to_string(),
                                name: "Frame of Reference".to_string(), printed_start: Some("1".to_string()) }];

        assert_eq!(
            linked("- FRAME OF REFERENCE — 3\n", &chapters, ""),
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

    /// **Where a name is printed twice, the page the reader was given owns the link** — the carried book's own case,
    /// and the figures are `map.yaml`'s: *Thermodynamics* at **181-202** and at **216-235**, with the contents entry
    /// for printed page **216**. The first of them took the link by order alone, which sent the reader to the chapter
    /// two pages short of the one the book printed the entry against.
    #[test]
    fn the_page_the_book_prints_chooses_between_two_chapters_of_one_name() {
        let chapters = vec![
            Target { anchor: "chapter-00019".to_string(), name: "Thermodynamics".to_string(),
                     printed_start: Some("181".to_string()) },
            Target { anchor: "chapter-00021".to_string(), name: "Thermodynamics".to_string(),
                     printed_start: Some("216".to_string()) },
        ];

        assert_eq!(
            linked("- Thermodynamics — 216\n", &chapters, ""),
            "- xref:chapter-00021[Thermodynamics,source-page=216]\n",
            "the entry for 216 reaches the chapter that opens on 216"
        );
        assert_eq!(
            linked("- Thermodynamics — 190\n", &chapters, ""),
            "- xref:chapter-00019[Thermodynamics,source-page=190]\n",
            "an earlier page still reaches the earlier chapter"
        );
    }

    /// **A roman folio carries no page to break the tie with**, so the first name match stands — the reading the leg
    /// had before, kept where the book's own number cannot be compared.
    #[test]
    fn a_roman_folio_does_not_choose_between_two_chapters() {
        let chapters = vec![
            Target { anchor: "chapter-00002".to_string(), name: "Frame of Reference".to_string(),
                     printed_start: Some("iii".to_string()) },
            Target { anchor: "chapter-00003".to_string(), name: "Frame of Reference".to_string(),
                     printed_start: Some("13".to_string()) },
        ];

        assert_eq!(
            linked("- Frame of Reference — v\n", &chapters, ""),
            "- xref:chapter-00002[Frame of Reference,source-page=v]\n",
            "a roman page compares to nothing, so the order stands"
        );
    }

    /// **A name no chapter carries still links by its page** — the entry's
    /// words are not the match, its page is. *Gravity and Gravitation* at
    /// **69** falls inside *Laws of Motion* (59–77), and *Ultrasonics* at
    /// **319** inside *Doppler Effect* (301–330), in any book.
    #[test]
    fn an_entry_no_name_carries_links_by_its_page() {
        let chapters = vec![
            Target { anchor: "chapter-00008".to_string(), name: "Laws of Motion".to_string(),
                     printed_start: Some("59".to_string()) },
            Target { anchor: "chapter-00009".to_string(), name: "Projectile Motion".to_string(),
                     printed_start: Some("78".to_string()) },
        ];

        assert_eq!(
            linked("- Gravity and Gravitation — 69\n", &chapters, ""),
            "- xref:chapter-00008[Gravity and Gravitation,source-page=69]\n",
            "the page inside the chapter decides, not the name"
        );
    }

    /// **A page past the last chapter links nowhere** — the next chapter is
    /// what bounds the span, so a subject index at 373 in a book ending at
    /// 365 keeps its words and loses its number.
    #[test]
    fn an_entry_past_the_last_chapter_keeps_its_words_and_loses_its_number() {
        let chapters = vec![
            Target { anchor: "chapter-00030".to_string(), name: "Light".to_string(),
                     printed_start: Some("354".to_string()) },
        ];

        assert_eq!(
            linked("- General Subject Index — 373\n", &chapters, ""),
            "- General Subject Index\n",
            "no next chapter bounds the page, so nothing is invented"
        );
    }

    /// **A line ending in a conjunction joins the entry below it** — the
    /// page wraps the entry, and the first half carries no leader.
    #[test]
    fn a_conjunction_joins_the_entry_below_it() {
        let split = expand(&[
            "Mechanical Advantage and".to_string(),
            "Simple Machines .................. 157".to_string(),
        ]);

        assert_eq!(
            split,
            vec![Run::Entries(vec!["Mechanical Advantage and Simple Machines .................. 157".to_string()])],
            "one entry, whole, on the page's own words"
        );
    }
}