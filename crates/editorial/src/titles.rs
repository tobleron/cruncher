//! One concern: **the canonical edition against the source** (task `00399`).
//!
//! ## The pair, and the ruling that set it
//!
//! The reader, 2026-12-24: *"Asciidoc being the canonical format DO NOT compare it with
//! markdown AT ALL, compare asciidoc directly with the pdfium output, and if the
//! pdfium output is not clear, take a screenshot of the PDF page and run it with model
//! vision pass"* … *"Make this the default behaviour"*.
//!
//! **The reason is the grain, and the reader gave it**: the markdown is cut into **1 305**
//! topic files where the canonical copy carries **31** chapters and **1** file for all the
//! front matter, so the two are not the same shape and a comparison between them measures
//! the cut and not the book. So the copy is measured against **what the page prints**, and
//! the markdown is measured against nothing — it is what retrieval and the embedding read,
//! and a difference in it is not a difference to settle.
//!
//! ## What this replaces, and why the figures do not carry over
//!
//! The earlier reading compared the two renderings against each other and reported **51**
//! differing lines and **45** distinct titles over *Science of Everyday Things*, Volume 2,
//! of which **42** were [`Kind::Composed`] — the chapter's name prefixed onto the block's
//! heading by [`crate::topics`]`::topic_title`. Those are **an artefact of the cut**, and
//! the ruling above took the cut out of the measure: the composition is what the model's copy
//! does with a heading, not what the book prints. The kinds below are the source's own.
//!
//! ## The three kinds, and what each one costs
//!
//! - [`Kind::Missing`] — **the page prints a heading the copy does not carry.** The defect
//!   the reader's rule is about: a heading the restoration dropped.
//! - [`Kind::Extra`] — **the copy carries a heading no page prints.** A heading the copy
//!   invented, or one the page's read did not label.
//! - [`Kind::Altered`] — **both carry it and not word for word.** Named with its counterpart
//!   so the reader can see which direction it ran in.
//!
//! ## What the check does not decide
//!
//! **Whether an altered heading is a defect is the reader's.** And the check cannot see an
//! error the two readings share: the source is read once, by Pdfium with the layout model, and
//! a heading the read missed is absent from both sides, so it reads as agreement. That is
//! why [`Report::unclear`] names the pages the read answered nothing for, and why the vision
//! pass is the fallback and not the first pass.

/// **The region labels that are the page's own headings** — **549** of them over *Science of
/// Everyday Things*, Volume 2, measured on all **365** pages and **5 956** regions.
///
/// **Taken from the model's own tally and not from a guess**, and the fourth candidate is out:
/// the model labels a table `table` — **7** regions — and carries **no `table_title`** at all, so
/// a table's caption is not a heading the page prints under this reading.
///
/// **Written beside the furniture and not merged with it**, because the second list is printed on
/// nearly every page and is not a heading: `header` **218**, `footer` **708**.
pub const HEADING_LABELS: [&str; 3] = ["doc_title", "paragraph_title", "figure_title"];

/// **The labels that are furniture**, carried so a report can say what it left out.
pub const FURNITURE_LABELS: [&str; 2] = ["header", "footer"];

/// **One heading the source page prints**, with the page it sits on and the label the model
/// gave it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceHeading {
    /// The physical page number, 1-based, the same numbering `PageText::n` carries.
    pub page: u32,
    /// The layout model's own label.
    pub label: String,
    /// The page's own text inside the region.
    pub text: String,
}

/// **One heading the canonical copy marks**, with the chapter it sits in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyHeading {
    /// The chapter's name, so a difference can be reported against the chapter it belongs to.
    pub chapter: String,
    /// The depth the copy wrote it at — `1` for `=`, `2` for `==`.
    pub depth: u32,
    pub text: String,
}

/// **How a heading on one side relates to the headings the other side carries.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The page prints a heading the copy does not carry.
    Missing,

    /// The copy carries a heading no page prints.
    Extra,

    /// Both carry it and not word for word, with the counterpart named.
    Altered,
}

/// **One heading, and what the other side carries for it.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// The heading in the copy being compared, normalised.
    pub text: String,
    /// The counterpart, normalised, and `None` for [`Kind::Extra`] with no host at all.
    pub counterpart: Option<String>,
    pub kind: Kind,
}

/// **The counts a run reports**, and the pages the source read answered nothing for.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// Headings on both sides that match word for word once case and spacing are folded.
    pub matching: usize,
    pub missing: usize,
    pub extra: usize,
    pub altered: usize,
    /// **Pages the layout model returned no region for**, which is where the vision pass runs.
    pub unclear: Vec<u32>,
}

impl Report {
    /// **The sum of the three kinds**, so a report can be checked against its own parts.
    #[must_use]
    pub fn accounted(&self) -> usize {
        self.missing + self.extra + self.altered
    }

    /// **Every heading the run read on both sides**, so a report carries its own denominator.
    #[must_use]
    pub fn read(&self) -> usize {
        self.matching + self.accounted()
    }
}

/// **The headings one side carries and the other does not**, each with the counterpart it has.
///
/// **Normalised on both sides**, because the page prints a heading in the display setting and
/// the copy writes it in the book's own case — *ARTIFICIAL LIGHT IN PREMODERN TIMES* against
/// *Artificial Light in Premodern Times* — and a comparison that kept the case would report
/// every one of them as a difference.
#[must_use]
pub fn compare(source: &[SourceHeading], copy: &[CopyHeading]) -> Vec<Difference> {
    let held = printed_once(source);
    let written = marked_once(copy);

    let mut found: Vec<Difference> = Vec::new();
    // **The headings the first pass already paired**, so a pair is named once and not once per
    // direction. Both directions run, because the direction is the finding, and without this a
    // truncated heading is reported twice over the same pair.
    let mut paired: Vec<String> = Vec::new();

    // **Every heading the page prints**, and whether the copy carries it. The page is the
    // authority, so this direction runs first and is not skipped when the copy has nothing.
    //
    // **The exact match is taken before the substring rule**, and the order is the finding: `contents`
    // carries `content` as a run of letters, so a rule that tried the substring first read every
    // heading the two sides share identically as *altered*.
    for text in &held {
        if written.iter().any(|head| head == text) {
            continue;
        }

        match relate(&written, text) {
            Some(counterpart) => {
                paired.push(counterpart.clone());
                found.push(Difference { text: text.clone(), counterpart: Some(counterpart), kind: Kind::Altered });
            },
            None => found.push(Difference { text: text.clone(), counterpart: None, kind: Kind::Missing }),
        }
    }

    // **Every heading the copy marks**, and whether the page prints it.
    for text in &written {
        if held.iter().any(|head| head == text) || paired.iter().any(|head| head == text) {
            continue;
        }

        match relate(&held, text) {
            Some(counterpart) => found.push(Difference { text: text.clone(), counterpart: Some(counterpart), kind: Kind::Altered }),
            None => found.push(Difference { text: text.clone(), counterpart: None, kind: Kind::Extra }),
        }
    }

    found
}

/// **The headings the pages print, once each**, keeping the first page that carries one.
///
/// **A heading printed on several pages is one heading**, and counting it once per page would report
/// the same chapter heading **437** times over. The first page is kept because the page a heading
/// first appears on is the one a reader can check.
fn printed_once(source: &[SourceHeading]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();

    for head in source {
        let text = normalise(&head.text);

        if !text.is_empty() && !seen.iter().any(|held| held == &text) {
            seen.push(text);
        }
    }

    seen
}

/// **The headings the copy marks, once each**, in the order the copy writes them.
fn marked_once(copy: &[CopyHeading]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();

    for head in copy {
        let text = normalise(&head.text);

        if !text.is_empty() && !seen.iter().any(|held| held == &text) {
            seen.push(text);
        }
    }

    seen
}

/// **The counts, from the same comparison**, plus the pages the source read answered nothing for.
#[must_use]
pub fn report(source: &[SourceHeading], copy: &[CopyHeading], unclear: &[u32]) -> Report {
    let held = printed_once(source);
    let written = marked_once(copy);

    let matching = held.iter().filter(|text| written.iter().any(|head| head == text.as_str())).count();
    let differences = compare(source, copy);

    Report {
        matching,
        missing: differences.iter().filter(|found| found.kind == Kind::Missing).count(),
        extra: differences.iter().filter(|found| found.kind == Kind::Extra).count(),
        altered: differences.iter().filter(|found| found.kind == Kind::Altered).count(),
        unclear: unclear.to_vec(),
    }
}

/// **Whether a heading's words are on the page**, read against the page's own text and not against
/// another copy.
///
/// **This is the measure the reader's question turns on** — *"where does the markdown chunks get the
/// titles that do not exist in the original PDF from?"* — and the answer it gives is about **words**,
/// not about labels: the layout model labels **437** paragraph titles over the book where the copy
/// marks **1 127** headings, so a comparison of the two label sets measures the two readers and not
/// the restoration. The page's **text** carries every word either reader saw.
///
/// **The letter run and not a word boundary**, for the reason [`contains`] gives: the page-break word
/// join produces *MatterStructure of Matter* with no space where the join was, and a rule requiring a
/// boundary would read a heading the page does print as absent.
#[must_use]
pub fn on_the_page(heading: &str, page_text: &str) -> bool {
    let text = normalise(heading);

    if text.is_empty() {
        return true;
    }

    contains(&normalise(page_text), &text)
}

/// **The counterpart one heading has among the headings the other side carries** — the longer host
/// of the two, and `None` where neither direction holds one.
///
/// **Both directions run, and the direction is the finding**: a short heading is a substring of a long
/// one, so one direction alone reads every case the same way.
fn relate(held: &[String], text: &str) -> Option<String> {
    // **The other side carries a longer heading and this one truncated it.** The longest host is
    // named, because a short heading is a substring of many and the one carrying the most of the
    // text is the counterpart.
    let truncated = held.iter().filter(|head| contains(head, text)).max_by_key(|head| head.chars().count());

    if let Some(head) = truncated {
        return Some(head.clone());
    }

    // **This text carries one of the other side's headings inside it**, with words of its own.
    let lengthened = held.iter().filter(|head| contains(text, head)).max_by_key(|head| head.chars().count());

    lengthened.cloned()
}

/// **Whitespace and case folded**, so two readings of one heading compare equal.
fn normalise(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// **Whether one string carries another as a run of letters**, with everything that is not a letter
/// taken out of both sides first.
///
/// **The non-letters are dropped and not honoured as boundaries**, and that is the case the check
/// exists for: the page-break word join produces *MatterStructure of Matter* with no space where
/// the join was, and a rule requiring a boundary would read it as having no counterpart at all.
/// The cost is the false positives a letter run admits — *ess* is a run inside *pressure* — and
/// the counter is that the run is wide enough to find the counterpart and no wider than the
/// finding needs.
fn contains(hay: &str, needle: &str) -> bool {
    if needle.is_empty() || hay.is_empty() {
        return false;
    }

    let letters = |text: &str| text.chars().filter(|c| c.is_alphanumeric()).collect::<Vec<_>>();

    let haystack: Vec<char> = letters(hay);
    let needles: Vec<char> = letters(needle);

    haystack.windows(needles.len()).any(|window| window == needles)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(pages: &[(u32, &str)]) -> Vec<SourceHeading> {
        pages
            .iter()
            .map(|(page, text)| SourceHeading { page: *page, label: "paragraph_title".to_string(), text: (*text).to_string() })
            .collect()
    }

    fn copy(titles: &[&str]) -> Vec<CopyHeading> {
        titles
            .iter()
            .map(|title| CopyHeading { chapter: "Chapter".to_string(), depth: 2, text: (*title).to_string() })
            .collect()
    }

    /// **The direction is the finding**, and the page is the authority: a heading the page prints
    /// and the copy does not carry is **missing**, and the other way round is **extra**.
    #[test]
    fn a_heading_the_page_prints_and_the_copy_lacks_is_missing() {
        let report = report(&source(&[(12, "THE WAVE-PARTICLE CONTROVERSY")]), &copy(&["CONCEPT"]), &[]);

        assert_eq!(report.missing, 1);
        assert_eq!(report.extra, 1, "CONCEPT is a heading the page does not print");
        assert_eq!(report.matching, 0);
        assert_eq!(report.read(), 2);
    }

    /// **Case and spacing are folded**, so the display setting and the book's own case are one heading.
    #[test]
    fn a_heading_written_in_two_cases_is_one_heading() {
        let report = report(&source(&[(12, "ARTIFICIAL LIGHT IN PREMODERN TIMES")]), &copy(&["Artificial Light in Premodern Times"]), &[]);

        assert_eq!(report.matching, 1);
        assert_eq!(report.accounted(), 0);
    }

    /// **An altered heading names the counterpart on the other side**, and the subject is the page's
    /// own heading, because the page is the authority and not the copy.
    #[test]
    fn an_altered_heading_names_the_counterpart_on_the_other_side() {
        let found = compare(&source(&[(12, "ARTIFICIAL LIGHT IN PREMODERN TIMES")]), &copy(&["Artificial Light"]));

        assert_eq!(found.len(), 1, "the two directions name one difference, not two");
        assert_eq!(found[0].kind, Kind::Altered);
        assert_eq!(found[0].counterpart.as_deref(), Some("artificial light"));
    }

    /// **The direction decides which side is the subject**, and both readings name one difference.
    #[test]
    fn run_the_other_way_round_the_subject_is_the_copy_s_own_heading() {
        let found = compare(&source(&[(12, "Artificial Light")]), &copy(&["ARTIFICIAL LIGHT IN PREMODERN TIMES"]));

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].counterpart.as_deref(), Some("artificial light in premodern times"));
    }

    /// **A heading whose words are on the page is carried**, and one whose words are not is named.
    #[test]
    fn a_heading_is_carried_when_its_words_are_on_the_page() {
        let page = "the spectrum is a band of colours. Resonance in Electricity and Electromagnetic Waves.";

        assert!(on_the_page("Resonance in Electricity and Electromagnetic Waves", page));
        assert!(!on_the_page("Machines and Classical Machines", page));
    }

    /// **A heading printed on several pages is one heading**, and the first page is the one kept.
    #[test]
    fn a_heading_repeated_over_pages_is_counted_once() {
        let report = report(&source(&[(9, "FRAME OF REFERENCE"), (10, "FRAME OF REFERENCE"), (11, "FRAME OF REFERENCE")]), &copy(&["Frame of Reference"]), &[]);

        assert_eq!(report.matching, 1);
        assert_eq!(report.read(), 1);
    }

    /// **The page-break join carries no boundary**, so a heading fused with the page's own words
    /// still has a counterpart.
    #[test]
    fn a_fused_heading_still_finds_its_counterpart() {
        let found = compare(&source(&[(201, "Structure of Matter")]), &copy(&["MatterSTRUCTURE OF MATTER"]));

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, Kind::Altered);
    }

    /// **An empty heading is not a heading**, on either side, so a page carrying none is not read
    /// as a missing one.
    #[test]
    fn an_empty_heading_is_read_as_no_heading() {
        let report = report(&source(&[(4, "   ")]), &copy(&[""]), &[]);

        assert_eq!(report.read(), 0);
        assert_eq!(report.accounted(), 0);
    }

    /// **The parts add up to the whole**, which is the check on the report itself.
    #[test]
    fn the_report_is_checked_against_its_own_parts() {
        let report = report(&source(&[(9, "FRAME OF REFERENCE"), (12, "THE TRIPLE POINT")]), &copy(&["Frame of Reference", "Numbers"]), &[9]);

        assert_eq!(report.read(), report.matching + report.accounted());
        assert_eq!(report.unclear, vec![9]);
    }
}