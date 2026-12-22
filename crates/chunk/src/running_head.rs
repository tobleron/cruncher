//! A running head fused into a body line is furniture at the **front or the end** of that line (task `00331`,
//! rule 5).
//!
//! One concern: whether the words a page's head prints have been read onto the same baseline as the page's
//! body, and if so, taking them off again without taking the body with them.
//!
//! **Why the whole-line furniture cannot reach it.** `prose::head_patterns` builds `^(?:…)$`, anchored to the
//! whole line, and `prose::drop_furniture` drops whole lines — so a head fused into a body line is not a line of
//! its own and no pattern sees it. Measured on *Science of Everyday Things*, page 185's first line is
//! `they simply bounce off one another, only to col- Gas Laws`, and page 186's is `Gas Laws the pressure of the
//! propellant forces the product`: the same running head, at the **end** of one page's column line and at the
//! **front** of the next page's first. Both survive the count route and the position route, because neither is a
//! line the book repeats.
//!
//! **The bar is the book's own body, and it is not a stop list.** `The`, `As`, `A`, `In`, `This` and `If` open
//! body lines all over the book and would pass any case-based bar, so the test is how often the book opens its
//! body with the fragment — **per page the fragment prints on**, which is [`HEAD_OPENING_RATE`]'s measurement:
//! every section name on this book reaches a rate of **6.0** and the first thing that is not one reaches **9.0**.
//!
//! **One cost is named rather than hidden.** The strip is admitted only where the body on the far side of the cut
//! opens lower-case, so a head taken off the **front** of a line always leaves a lower-case opening — and
//! `defects` counts a lower-case opening as `opens-mid-sentence`. The two are the same test read in opposite
//! directions. Under the reader's standard the strip is still right, because the page prints the head at the top
//! and the body below it; the six cases where it is *not* faithful are the heading duplicates, which rule 8 owns.
//!
//! ```bash
//! cargo run -p chunk --example furniture -- --pages 185-186
//! ```

use std::collections::{HashMap, HashSet};

use super::prose::{is_roman, HEAD_DISPLAY_WORDS, HEAD_FURNITURE_PAGES, HEAD_REGION_LINES};

/// How often, **per page the fragment prints on**, the book may open its body with it and still be a running head.
///
/// **The rate, not the share — and the first bar was measured too loose.** The share was one per cent of the
/// book's body lines, **287** on this book, which admitted `In` at **281** openings and `As` at **133**: both are
/// sentence openers, and the re-run over the whole book showed it, with `opens-mid-sentence` going **45 → 70**
/// while `paragraph-ends-on-a-word` went **174 → 156**. Dividing by the pages a shape prints on is the per-page
/// rate, and on *Science of Everyday Things* the two populations part at a measured gap:
///
/// | shape | openings | pages | rate |
/// | --- | --- | --- | --- |
/// | `ELECTROMAGNETIC` | 12 | 2 | **6.0** |
/// | `Frequency` | 20 | 5 | 4.0 |
/// | `Heat` | 30 | 9 | 3.3 |
/// | `WHERE TO LEARN MORE` | 36 | 4 | **9.0** |
/// | `Beiser,` | 29 | 2 | 14.5 |
/// | `If` | 43 | 2 | 21.5 |
/// | `As` | 133 | 6 | 22.2 |
/// | `In` | 281 | 6 | 46.8 |
/// | `The` | 1 099 | 8 | 137.4 |
///
/// Every section name reaches **6.0** and the first thing that is not one reaches **9.0**, so the bar sits at
/// **seven**, inside that gap rather than between two guessed numbers. The comparison is integer — `count <=
/// rate × pages` — so no float enters the pipeline, and it is per book because the pages are the book's own.
pub const HEAD_OPENING_RATE: usize = 7;

/// The running head a book prints, read off its own pages.
///
/// Empty where the book prints no repeated head. `Furniture` carries it beside the counted lines and the
/// repeated patterns, because all three are **the book's own** and none of the three reaches another.
#[derive(Debug, Clone, Default)]
pub struct RunningHeads {
    /// Head-region shapes the book repeats and does not open its body with.
    shapes: Vec<String>,
}

impl RunningHeads {
    /// Read the running head off a whole book's pages.
    ///
    /// A shape is counted **once per page**, the way `prose::head_patterns` counts, so a page printing the same
    /// head twice counts once — and the head region is the page's first [`HEAD_REGION_LINES`] lines, which is
    /// the region the whole-line reader already reads.
    #[must_use]
    pub fn from_book(pages: &[&str]) -> Self {
        let mut head_pages: HashMap<String, HashSet<usize>> = HashMap::new();
        let mut openings: HashMap<String, usize> = HashMap::new();
        let mut body_lines = 0usize;

        for (index, page) in pages.iter().enumerate() {
            let lines: Vec<&str> = page.lines().map(str::trim).filter(|line| !line.is_empty()).collect();

            for (position, line) in lines.iter().enumerate() {
                let in_head_region = position < HEAD_REGION_LINES;

                if !in_head_region {
                    body_lines += 1;
                }

                for fragment in fragments(line) {
                    if in_head_region {
                        head_pages.entry(fragment).or_default().insert(index);
                    } else {
                        *openings.entry(fragment).or_default() += 1;
                    }
                }
            }
        }

        let mut shapes: Vec<String> = head_pages
            .into_iter()
            // **A book with no body lines has no evidence of a body to fuse into**, so nothing is a running
            // head — and the rate below would divide by nothing.
            .filter(|(_, pages)| body_lines > 0 && pages.len() >= HEAD_FURNITURE_PAGES)
            .filter(|(shape, _)| !only_folios(shape))
            // **The book opens its body with a running head at the rate of a section name**, and a section
            // name's rate is its openings over the pages that print it. See [`HEAD_OPENING_RATE`].
            .filter(|(shape, pages)| {
                openings
                    .get(shape)
                    .is_none_or(|&count| count <= HEAD_OPENING_RATE.saturating_mul(pages.len()))
            })
            .map(|(shape, _)| shape)
            .collect();

        // **The order is the book's own and not the hash table's** (task `00388`). [`std::collections::HashMap`]
        // is seeded per process, so an unsorted collect hands [`strip`] a different order on every run, and two
        // shapes of one length matching the same line are decided by whichever came first. [`strip`] reads by
        // length, so the sort changes no reading — it only takes this one ordering out of the run. **Measured, the
        // sort did not settle the re-cut on its own**: six re-cuts of *Who Really Rules the World* still came back
        // **518, 507, 516, 507, 507, 509** blocks with it in place, and the run left is the column margin's own tie
        // in [`crate::columns`], fixed there and measured at **525** on every run since.
        shapes.sort();

        RunningHeads { shapes }
    }

    /// The same reading with the pages a page's own layout labels sub-titles taken out (task `00322`).
    ///
    /// **A sub-title is not a running head however many pages print it**, for the reason `prose`'s own record
    /// gives: `CONCEPT` and `HOW IT WORKS` are read as `paragraph_title` inside the page's column, and taking
    /// them cost the chunk two headings and a title completed by the sentence under it.
    ///
    /// **A shape carrying a sub-title at its front goes too**, and the measurement is why: the page prints
    /// `CONCEPT the student of mechanics reads it`, so `CONCEPT the` is a head-region shape of its own and
    /// taking only `CONCEPT` left `CONCEPT the` in the book and cut the next line's own first words off it.
    #[must_use]
    pub fn without(&self, titled: &[String]) -> Self {
        RunningHeads {
            shapes: self
                .shapes
                .iter()
                .filter(|shape| !titled.iter().any(|title| shape.starts_with(title.trim())))
                .cloned()
                .collect(),
        }
    }

    /// Whether the book prints no repeated head at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.shapes.is_empty()
    }

    /// One page's line with its fused running head gone, **over the head region only**.
    ///
    /// `position` is the line's own place in the page, and the region is the limit and the reason: the head is
    /// printed at the top of a page, so the fusion happens on the page's opening lines — page 185's first line
    /// carries `Gas Laws` at its end and page 186's first carries it at its front. Unrestricted, the same rule
    /// would take a body line's closing word off wherever that word happens to be a section name, and
    /// `…as will be shown later by Newton` would lose `Newton`.
    #[must_use]
    pub fn strip_at<'a>(&self, line: &'a str, position: usize) -> Option<&'a str> {
        if position >= HEAD_REGION_LINES {
            return None;
        }

        self.strip(line)
    }

    /// The line with the running head gone, where one is fused to its front or its end.
    ///
    /// **The longest fragment first**, because a book prints both `SCIENCE` and `SCIENCE OF EVERYDAY THINGS` and
    /// the shorter one would leave the longer standing in the body.
    ///
    /// **The body has to be longer than the head**, and the measurement is why: `Frame of` is a heading and its
    /// own first word is a shape too, so the weaker test — *the body survives* — cut it to `of`. A head is
    /// printed at the top of a page and the line under it is a column line of prose, so the body carries more
    /// words than the head; a heading no longer than its own opening is a heading and not a fusion.
    #[must_use]
    pub fn strip<'a>(&self, line: &'a str) -> Option<&'a str> {
        if self.shapes.is_empty() {
            return None;
        }

        let words = word_spans(line);
        let bound = words.len().min(HEAD_DISPLAY_WORDS);

        (1..=bound).rev().find_map(|length| {
            let rest = words.len() - length;

            // Neither half may be the whole line, and the body must outweigh the head.
            if length == 0 || rest == 0 || rest <= length {
                return None;
            }

            // **The body on the far side of the cut reads as prose**, and the measurement is three failures.
            // The first bar — a repeated fragment — cut `SCIENCE OF EVERYDAY` off the front matter's own title
            // line and `Press,` off the end of a bibliography line, because both repeat across pages. A running
            // head is fused to the *continuation* of a page's prose, so the body under the cut opens or closes
            // lower-case: page 186's reads `the pressure of the propellant…` and page 185's `…only to col-`,
            // while the title's reads `THINGS VOLUME 2…` and the bibliography's `(St. James`.
            if self.shapes.contains(&joined(&words[..length])) {
                let body = &line[words[length].0..];

                if opens_lower_case(body.split_whitespace().next()) && !carries_a_title_run(body) {
                    return Some(body);
                }
            }

            if self.shapes.contains(&joined(&words[rest..])) {
                let body = line[..words[rest].0].trim_end();

                if opens_lower_case(body.split_whitespace().next_back()) && !carries_a_title_run(body) {
                    return Some(body);
                }
            }

            None
        })
    }
}

/// How many capitals in a row make the page's own title block rather than a word of prose.
///
/// **Three, and the measurement is the four lines it saves.** The book prints a page's title block in capitals and
/// the running head above it in the body's case, so the two fuse onto one line — page 9 reads
/// `Frame of Reference FRAME OF REFERENCE` — and cutting the head off leaves the title block's own remainder in
/// the body: `of Reference`. The same line prints on pages **63** (`Laws of Motion LAWS OF MOTION`), **362** and
/// **189**, and all four leave a two-word fragment behind.
pub const TITLE_RUN_WORDS: usize = 3;

/// Whether a line carries the page's own title block, in capitals.
///
/// **Per line, and not per book**, which is what makes it reach the four the frequency bars cannot: `Frame`, `Laws`
/// and `Gas` open the body four to six times and are not running heads, while `Dynamics`, `Advantage`,
/// `Gravitation`, `Effect` and `Principle` open it **zero** times and are. No count separates them, because a
/// section name that opens no body line at all looks exactly like a rare sentence opener. The line itself carries
/// the answer — the capitals beside the head are the page's title block.
fn carries_a_title_run(line: &str) -> bool {
    runs_of_capitals(line).any(|length| length >= TITLE_RUN_WORDS)
}

/// The length of every run of capitals in a line, **running**, so a run of five reports 1, 2, 3, 4, 5.
fn runs_of_capitals(line: &str) -> impl Iterator<Item = usize> + '_ {
    line.split_whitespace().scan(0usize, |run, word| {
        *run = if is_capitals(word) { *run + 1 } else { 0 };
        Some(*run)
    })
}

/// Whether a word is set in capitals: it carries letters, and no lower-case one in it.
///
/// **No length floor**, and the measurement is `FRAME OF REFERENCE`: `OF` is two characters, and a floor of three
/// broke the run in half so the title block read as two runs of one and the bar — which is measured on the run —
/// let the cut through.
fn is_capitals(word: &str) -> bool {
    word.chars().any(|character: char| character.is_alphabetic())
        && !word.chars().any(|character: char| character.is_lowercase())
}

/// Whether a word of the body opens lower-case — the far side of a fusion has to read as prose.
///
/// **A word, and not a character**, because page 185's body closes on `col-`, a hyphenated break, and a
/// character test read the hyphen and rejected the fusion it was written for. The test is *not upper-case*
/// rather than *is lower-case*, so a body opening on a digit or a mark is kept.
fn opens_lower_case(word: Option<&str>) -> bool {
    word.is_some_and(|word| !word.starts_with(|character: char| character.is_uppercase()))
}

/// The line's words, each with the byte offset it opens at.
fn word_spans(line: &str) -> Vec<(usize, &str)> {
    let mut spans: Vec<(usize, &str)> = Vec::new();
    let mut open: Option<usize> = None;

    for (offset, character) in line.char_indices() {
        if character.is_whitespace() {
            open = None;
            continue;
        }

        match open {
            Some(start) => {
                if let Some((_, last)) = spans.last_mut() {
                    *last = &line[start..offset + character.len_utf8()];
                }
            }
            None => {
                open = Some(offset);
                spans.push((offset, &line[offset..offset + character.len_utf8()]));
            }
        }
    }

    spans
}

/// The words joined back with single spaces, so a shape counted from a line matches a shape built from words.
fn joined(words: &[(usize, &str)]) -> String {
    words.iter().map(|(_, word)| *word).collect::<Vec<_>>().join(" ")
}

/// Every 1..=`HEAD_DISPLAY_WORDS`-word prefix and suffix of a line, opening on an uppercase letter.
///
/// The counting side, kept apart from [`RunningHeads::strip`] because the count runs over the whole book and is
/// read more than once. The case test is what keeps a body line's own words out: a running head is set as a
/// name, so its first letter is a capital.
fn fragments(line: &str) -> Vec<String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let bound = words.len().min(HEAD_DISPLAY_WORDS);

    (1..=bound)
        .flat_map(move |length| {
            [
                words.iter().take(length).copied().collect::<Vec<_>>().join(" "),
                words.iter().skip(words.len() - length).copied().collect::<Vec<_>>().join(" "),
            ]
            .into_iter()
        })
        .filter(|fragment: &String| !fragment.is_empty() && fragment.starts_with(char::is_uppercase))
        .collect()
}

/// Whether a shape is nothing but folios — a bare page number at the head of a page.
///
/// `prose::drop_margin_head` already takes the bare folio, and an all-digit shape would otherwise take any body
/// line that is a number.
fn only_folios(shape: &str) -> bool {
    shape.split_whitespace().all(|token| {
        token.chars().all(|character| character.is_ascii_digit() || is_roman(character))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One page of the reference book's own shape: the head fused to the page's first line, then the body.
    ///
    /// The body is four lines and the head region is [`HEAD_REGION_LINES`], so a page carries **one** body line
    /// and the book's own share bar has something to read.
    ///
    /// **The two lines under the head open lower-case**, and that is the test's own doing: a page whose second
    /// head line opens on a capital makes that word a repeated head shape too, and `A propellant` did exactly
    /// that and buried the shape under test.
    fn page(head: &str) -> String {
        format!(
            "{head}\n             out through the nozzle when the nozzle is depressed, and the product leaves.\n             a propellant propels the product itself through the spray nozzle when it is.\n             There are a number of examples of the disastrous effects of heating a gas."
        )
    }

    #[test]
    fn a_running_head_at_the_front_of_a_line_is_taken_off_and_the_body_stays() {
        let built: Vec<String> = vec![
            page("Gas Laws the pressure of the propellant forces the product"),
            page("Gas Laws and the pressure of a propellant forces it"),
        ];
        let pages: Vec<&str> = built.iter().map(String::as_str).collect();
        let heads = RunningHeads::from_book(&pages);

        assert_eq!(
            heads.strip("Gas Laws the pressure of the propellant forces the product"),
            Some("the pressure of the propellant forces the product")
        );
    }

    #[test]
    fn a_running_head_at_the_end_of_a_line_is_taken_off_and_the_body_stays() {
        let built: Vec<String> = vec![
            page("they simply bounce off one another, only to col- Gas Laws"),
            page("lide with other molecules and so on, with no energy lost Gas Laws"),
        ];
        let pages: Vec<&str> = built.iter().map(String::as_str).collect();
        let heads = RunningHeads::from_book(&pages);

        assert_eq!(
            heads.strip("they simply bounce off one another, only to col- Gas Laws"),
            Some("they simply bounce off one another, only to col-")
        );
    }

    #[test]
    fn the_longer_head_wins_over_the_shorter_one() {
        let built: Vec<String> = vec![
            page("SCIENCE OF EVERYDAY THINGS the student of mechanics reads"),
            page("SCIENCE OF EVERYDAY THINGS the same page prints again"),
        ];
        let pages: Vec<&str> = built.iter().map(String::as_str).collect();
        let heads = RunningHeads::from_book(&pages);

        assert_eq!(
            heads.strip("SCIENCE OF EVERYDAY THINGS the student of mechanics reads"),
            Some("the student of mechanics reads")
        );
    }

    /// The book has to carry the rate the bar reads, and the first version of this test did not: two pages with
    /// one body line each gave `The pressure` a rate of **1**, which every bar admits, so the strip went through
    /// and the assertion failed. The real book puts `The` at **137** openings over **8** pages.
    fn pages_opening_with(opener: &str, body_lines: usize) -> Vec<String> {
        let body = (0..body_lines)
            .map(|_| format!("{opener} of a gas is the force per unit area."))
            .collect::<Vec<_>>()
            .join("\n");

        (0..2).map(|_| format!("{opener}\n{opener}\n{opener}\n{body}")).collect()
    }

    #[test]
    fn a_sentence_opener_is_not_a_running_head() {
        // **24 openings over 2 pages is a rate of 12**, against the section names' 6.0 and [`HEAD_OPENING_RATE`]
        // at 7 — so the book's own reading keeps it.
        let built = pages_opening_with("The pressure", 12);
        let pages: Vec<&str> = built.iter().map(String::as_str).collect();
        let heads = RunningHeads::from_book(&pages);

        assert_eq!(heads.strip("The pressure of a gas is equal to the sum"), None);
    }

    #[test]
    fn a_section_name_at_the_measured_rate_is_a_running_head() {
        // **12 openings over 2 pages is a rate of 6**, the highest any section name on this book reaches, and the
        // body on the far side of the cut opens lower-case — so the strip is taken.
        let built = pages_opening_with("Electromagnetic", 6);
        let pages: Vec<&str> = built.iter().map(String::as_str).collect();
        let heads = RunningHeads::from_book(&pages);

        assert_eq!(
            heads.strip("Electromagnetic the spectrum runs from radio to gamma"),
            Some("the spectrum runs from radio to gamma")
        );
    }

    #[test]
    fn a_head_fused_to_the_capitals_title_block_is_not_cut() {
        // **Page 9's measurement.** The running head prints above the page's own title block, in the body's case,
        // so the two fuse onto one line — and cutting the head off left `of Reference` standing in the body beside
        // `## FRAME OF REFERENCE`. Pages **63**, **362** and **189** print the same line.
        let built: Vec<String> = vec![
            page("Frame of Reference FRAME OF REFERENCE"),
            page("Frame of Reference FRAME OF REFERENCE"),
        ];
        let pages: Vec<&str> = built.iter().map(String::as_str).collect();
        let heads = RunningHeads::from_book(&pages);

        assert!(heads.shapes.contains(&"Frame".to_string()), "got {:?}", heads.shapes);
        assert_eq!(heads.strip("Frame of Reference FRAME OF REFERENCE"), None);
    }

    #[test]
    fn the_capitals_run_is_measured_in_words_and_not_in_characters() {
        // `OF` is two characters, so a length floor broke `FRAME OF REFERENCE` into two runs of one and the bar
        // let the cut through. The four cases are the four lines the book actually prints.
        assert!(carries_a_title_run("FRAME OF REFERENCE"));
        assert!(carries_a_title_run("of Reference FRAME OF REFERENCE"));
        assert!(!carries_a_title_run("the pressure of the propellant forces the product"));
        assert!(!carries_a_title_run("The colliding lumps of clay, on the other"));
    }

    #[test]
    fn a_line_that_is_only_the_head_is_left_to_the_whole_line_reader() {
        let heads = RunningHeads::from_book(&["Gas Laws", "Gas Laws"]);

        assert_eq!(heads.strip("Gas Laws"), None);
    }

    #[test]
    fn a_bare_folio_at_a_pages_head_is_not_a_running_head() {
        let built: Vec<String> = vec![
            page("1 the pressure of the propellant forces it"),
            page("35 out through the nozzle when depressed"),
        ];
        let pages: Vec<&str> = built.iter().map(String::as_str).collect();
        let heads = RunningHeads::from_book(&pages);

        assert!(heads.is_empty(), "a folio is taken by the margin head, not here: {:?}", heads.shapes);
    }

    #[test]
    fn a_book_with_no_repeated_head_strips_nothing() {
        let built: Vec<String> = vec![page("one page of prose"), page("another page of prose")];
        let pages: Vec<&str> = built.iter().map(String::as_str).collect();
        let heads = RunningHeads::from_book(&pages);

        assert!(heads.is_empty());
        assert_eq!(heads.strip("one page of prose carries the words"), None);
    }

    #[test]
    fn a_body_line_deep_in_a_page_keeps_its_closing_word() {
        let built: Vec<String> = vec![
            page("Dynamics of a rotating rigid body"),
            page("Dynamics of a fluid held at rest"),
        ];
        let pages: Vec<&str> = built.iter().map(String::as_str).collect();
        let heads = RunningHeads::from_book(&pages);

        // The fusion happens on the page's opening lines, so a later line keeps its ending.
        assert_eq!(
            heads.strip_at("as will be shown later by Newton", HEAD_REGION_LINES),
            None,
            "position {} is past the head region",
            HEAD_REGION_LINES
        );
    }

    #[test]
    fn a_sub_title_is_not_a_running_head() {
        let built: Vec<String> = vec![
            page("CONCEPT the student of mechanics reads it here"),
            page("CONCEPT the same page prints it again below"),
        ];
        let pages: Vec<&str> = built.iter().map(String::as_str).collect();
        let heads = RunningHeads::from_book(&pages);
        let without = heads.without(&["CONCEPT".to_string()]);

        // **`CONCEPT the` goes with it**: the page prints the sub-title fused to the first body word, so the
        // four-word shape repeats too and taking only `CONCEPT` would cut the line's own first word off it.
        assert!(without.is_empty(), "got {:?}", without.shapes);
    }
}
