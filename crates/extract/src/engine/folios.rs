//! The **printed folio**, read off the page's own footer (task `00288`).
//!
//! One concern: which number the page prints in its own furniture. This is the second page number
//! the reader asked a chunk to carry, beside the physical one ([`crate::PageText::n`]), and it is
//! read rather than computed because two readings of "compute it" were measured wrong on
//! *Science of Everyday Things*: the drift runs **−6 to +7** across the book (p31 → 25,
//! p346 → 353), so no constant stands in for it.
//!
//! **Why not `FPDF_GetPageLabel`.** That is [`super::map::PageFacts::label`], measured **empty on
//! this book** — `label:` appears 0 times in its `map.yaml`, against `super::map`'s standing
//! decision that printed numbering is not inferred. The label tree and the printed folio are
//! therefore both kept: the label when a file carries one, the folio when a page prints one.
//!
//! **The rule, measured over 365 pages.** A page's folio is the folio token on a line **the whole
//! book repeats**, on exactly one such line. A line's *shape* is the line with its **edge** folio
//! tokens removed from both ends, so `…PHYSICS 9`, `30 VOLUME 2: …` and `…PHYSICS iii` collapse to
//! one family instead of three. Furniture is a shape printed on more than a quarter of the pages.
//!
//! Two readings were measured wrong on the way, and both are why the rule looks like this:
//!
//! - stripping **digits only** left the romans in the shape, so `…PHYSICS iii` became a shape of its
//!   own and **0 of 326** pages were read as roman;
//! - *"the last line ending in a number"* catches a citation — `Tribune, July 14, 1995, p. 3.` on p200 —
//!   rather than a footer.
//!
//! The measured result: **2 furniture shapes at 164 and 166 pages** against a bar of **91**, giving
//! **330 of 365** pages one folio, **4 of them roman**. The front matter is numbered in romans on the
//! **same footer** as the arabic body — p4 `iii`, p5 `v`, p7 `vii` — and the book's own contents page
//! cross-checks it: p4 lists `Introduction....v` and p5 prints `v`.
//!
//! **The nine pages the rule misses** are part openers, where the folio sits **alone on a line**: p8
//! prints `1` as its opening line and `CONSERVATION LAWS` beneath it, so no furniture line carries
//! the number. [`opening`] takes those as the fallback — first line only, because all nine carry the
//! number at the top and none at the bottom. [`apply`] runs the furniture rule and then the fallback,
//! so the wire carries **339 of 365**; the remaining 26 are the cover, the title page and the
//! copyright page (p1–p3, correctly absent) and body pages whose footer family did not clear the bar.

use std::collections::{HashMap, HashSet};

use super::map::PageFacts;

/// A line printed on more than this share of the book is furniture, and the folio is on it.
///
/// The same bar `crates/extract/examples/digest.rs` uses for the running head, and the one the
/// measurement cleared: **2 shapes at 164 and 166 pages** against a bar of **91** over 365.
const FURNITURE_PAGE_SHARE: usize = 4;

/// Read every page's printed folio, in place.
///
/// Both derivations need facts a single page cannot see — one needs the whole book's repeated lines,
/// the other the page's own geometry — so this runs after the read, in the order
/// [`super::read_source`] puts it. A page that prints no folio keeps `None`, which is the honest
/// reading and not a failure.
pub fn apply(pages: &mut [PageFacts]) {
    let furniture = furniture(pages);

    for page in pages.iter_mut() {
        // The furniture rule first; [`opening`] is the fallback for the part openers, where the folio
        // sits alone on the opening line and no furniture line carries it. Measured: 330 by the
        // furniture rule, 9 more by the opening line, **339 of 365**.
        page.folio = folio_of(&page.text, &furniture).or_else(|| opening(&page.text));
    }
}

/// The shapes printed on more than a quarter of the pages.
///
/// Counted **per page**, so a page that prints the same footer twice does not count twice: the bar is
/// a share of the pages, not of the lines.
fn furniture(pages: &[PageFacts]) -> HashSet<String> {
    let bar = pages.len() / FURNITURE_PAGE_SHARE;

    let mut printed_on: HashMap<String, usize> = HashMap::new();
    for page in pages {
        let shapes: HashSet<String> = page.text.lines().map(shape).filter(|shape| !shape.is_empty()).collect();
        for shape in shapes {
            *printed_on.entry(shape).or_default() += 1;
        }
    }

    // `bar.max(1)` is a floor, not a second rule: on a book shorter than four pages the share is
    // **zero** pages, so "more than the share" would make every line on the book furniture and read a
    // digit out of the cover. A repeated line is at least two pages.
    printed_on
        .into_iter()
        .filter(|(_, pages_printed_on)| *pages_printed_on > bar.max(1))
        .map(|(shape, _)| shape)
        .collect()
}

/// The one folio a furniture line carries, or `None`.
///
/// Exactly **one** furniture line may carry a number. A line carrying two is a disagreement
/// (`VOLUME 2: REAL-LIFE PHYSICS 2`), and a page whose furniture lines disagree is left unread
/// rather than resolved by preference.
fn folio_of(text: &str, furniture: &HashSet<String>) -> Option<String> {
    let mut found: Option<String> = None;
    let mut agreed_on = 0;

    for line in text.lines() {
        let shape = shape(line);
        if shape.is_empty() || !furniture.contains(&shape) {
            continue;
        }
        if let Some(token) = folio_tokens(line) {
            found = Some(token);
            agreed_on += 1;
        }
    }

    (agreed_on == 1).then_some(found).flatten()
}

/// The **bare** folio: a page's opening line standing alone as a number.
///
/// The part openers, measured: p8 `1`, p40 `35`, p155 `155`, p323 `329`. First line only — every one
/// of the nine pages the furniture rule misses carries the number at the top and none at the bottom,
/// so the bottom is left to the body.
pub fn opening(text: &str) -> Option<String> {
    let token = text.lines().find(|line| !line.trim().is_empty())?.trim();

    is_folio(token).then(|| token.to_string())
}

/// The single folio token on a line, or `None` when there is not exactly one.
fn folio_tokens(line: &str) -> Option<String> {
    let tokens: Vec<&str> = line.split_whitespace().filter(|word| is_folio(word)).collect();

    match tokens.as_slice() {
        [token] => Some((*token).to_string()),
        _ => None,
    }
}

/// A folio token: arabic digits, or the romans the front matter is numbered in.
fn is_folio(token: &str) -> bool {
    !token.is_empty()
        && token.chars().all(|character| character.is_ascii_digit() || matches!(character, 'i' | 'v' | 'x' | 'I' | 'V' | 'X'))
}

/// A line's shape: itself with its **edge** folio tokens removed, from both ends.
///
/// Removing from both ends is what makes `…PHYSICS 30`, `30 …PHYSICS` and `…PHYSICS iii` one family.
/// Removing digits anywhere was measured to leave the romans in the shape, which put `…PHYSICS iii`
/// in a family of its own.
fn shape(line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();

    let mut first = 0;
    let mut last = words.len();
    while first < last && is_folio(words[first]) {
        first += 1;
    }
    while last > first && is_folio(words[last - 1]) {
        last -= 1;
    }

    words[first..last].join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(n: u32, text: &str) -> PageFacts {
        PageFacts { baseline_columns: false,
            n,
            text: text.to_string(),
            ocr: false,
            label: None,
            images: 0,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: Vec::new(), edges: Vec::new(), spans: Vec::new(),
        }
    }

    const FOOTER: &str = "SCIENCE OF EVERYDAY THINGS real-life Physics";

    /// The measured rule: the footer repeats, and the number sits at its edge.
    #[test]
    fn a_repeated_footer_carries_the_pages_folio() {
        // The number sits **on** the footer line, as the book prints it (`…PHYSICS 30`), not beneath it.
        let mut pages = vec![
            page(1, &format!("Conservation of Mass\n{} 30\n", FOOTER)),
            page(2, &format!("Electric Charge\n{} 31\n", FOOTER)),
            page(3, &format!("Firing a Rifle\n{} 32\n", FOOTER)),
        ];

        apply(&mut pages);

        assert_eq!(pages[0].folio.as_deref(), Some("30"));
        assert_eq!(pages[2].folio.as_deref(), Some("32"));
    }

    /// The front matter is numbered in romans **on the same footer** as the arabic body, so one family
    /// carries both — p4 `iii`, p5 `v`. Digits-only stripping failed exactly here: the romans stayed
    /// in the shape and **0 of 326** pages read as roman.
    #[test]
    fn one_footer_family_carries_romans_and_arabic_alike() {
        let mut pages = vec![
            page(4, &format!("GENERAL CONCEPTS\n{} iii\n", FOOTER)),
            page(5, &format!("INTRODUCTION\n{} v\n", FOOTER)),
            page(6, &format!("ADVISORY BOARD\n{} vii\n", FOOTER)),
            page(7, &format!("FRAME OF REFERENCE\n{} 1\n", FOOTER)),
            page(8, &format!("MOTION\n{} 3\n", FOOTER)),
        ];

        apply(&mut pages);

        assert_eq!(pages[0].folio.as_deref(), Some("iii"));
        assert_eq!(pages[1].folio.as_deref(), Some("v"));
        assert_eq!(pages[3].folio.as_deref(), Some("1"));
        assert_eq!(pages[4].folio.as_deref(), Some("3"));
    }

    /// A number on the page's **opening line alone** — the part opener, p8 — has no furniture line to
    /// sit on, so [`opening`] reads it. First line only: none of the nine measured pages carries it
    /// at the bottom.
    #[test]
    fn a_part_opener_prints_its_folio_alone() {
        assert_eq!(opening("1\nCONSERVATION LAWS\nThe conservation of mass\n").as_deref(), Some("1"));
        assert_eq!(opening("CONSERVATION LAWS\nThe conservation of mass\n9\n"), None, "the bottom is body");
    }

    /// The wrong reading, kept as a test: the last line ending in a number catches a **citation**
    /// rather than a footer (`Tribune, July 14, 1995, p. 3.`, p200). The shape rule reads it as body,
    /// because its number is not on an edge of a repeated line.
    #[test]
    fn a_citation_in_the_body_is_not_a_folio() {
        let mut pages = vec![
            page(199, &format!("Optics\n{} 197\n", FOOTER)),
            page(200, &format!("Diffraction\nTribune, July 14, 1995, p. 3.\n{} 198\n", FOOTER)),
            page(201, &format!("Interference\n{} 199\n", FOOTER)),
        ];

        apply(&mut pages);

        assert_eq!(pages[1].folio.as_deref(), Some("198"));
    }

    /// A page that prints no folio keeps `None` — the cover, the title page and the copyright page
    /// (p1–p3), which the measurement leaves out of the 339.
    #[test]
    fn a_page_with_no_repeated_furniture_reads_no_folio() {
        let mut pages = vec![
            page(1, "SCIENCE\nEVERYDAY\nTHINGS\nOF"),
            page(2, "SCIENCE\nEVERYDAY\nTHINGS\nOF"),
            page(3, "SCIENCE OF EVERYDAY THINGS VOLUME 2 Real-Life Physics"),
        ];

        apply(&mut pages);

        assert!(pages.iter().all(|page| page.folio.is_none()));
    }

    /// A furniture line carrying **two** numbers is a disagreement, and the page is left unread. The
    /// tokens have to be genuinely folio tokens: `VOLUME 2: …` carries `2:` with its colon attached,
    /// which is one token and not two.
    #[test]
    fn two_numbers_on_one_furniture_line_are_no_folio() {
        let mut pages = vec![
            page(1, "Mass\nSCIENCE OF EVERYDAY THINGS 30 31\n"),
            page(2, "Charge\nSCIENCE OF EVERYDAY THINGS 30 31\n"),
            page(3, "Momentum\nSCIENCE OF EVERYDAY THINGS 30 31\n"),
        ];

        apply(&mut pages);

        assert!(pages.iter().all(|page| page.folio.is_none()));
    }

    /// The bar counts the **pages a shape is printed on**, so the per-entry furniture stays out of it:
    /// over 20 pages the bar is 5, the footer prints on all 20 and is furniture, and a line on a single
    /// page is not. On the reference book the same bar is 91 against per-entry furniture at **38–40**.
    #[test]
    fn a_line_on_one_page_is_not_furniture() {
        let pages: Vec<PageFacts> = (1..=20)
            .map(|n| page(n, &format!("{}\n{}", FOOTER, if n == 20 { "Unique to this page" } else { "" })))
            .collect();

        let shapes = furniture(&pages);

        assert!(shapes.contains(FOOTER), "the repeated footer is furniture");
        assert!(!shapes.contains("Unique to this page"), "a line on one page is not: {shapes:?}");
    }

    /// A page that prints the same furniture twice still counts as **one** page, so a doubled footer
    /// is read the same as a single one.
    #[test]
    fn a_page_printing_a_footer_twice_counts_once() {
        let single: Vec<PageFacts> = (1..=20).map(|n| page(n, &format!("Body\n{}\n", FOOTER))).collect();
        let doubled: Vec<PageFacts> = (1..=20)
            .map(|n| page(n, &format!("Body\n{}\n{}\n", FOOTER, FOOTER)))
            .collect();

        assert_eq!(furniture(&single), furniture(&doubled), "a doubled footer is one page, not two");
    }

    /// The shape collapses the number out of either edge, which is the whole reason the families match.
    #[test]
    fn a_number_at_either_edge_does_not_change_the_shape() {
        assert_eq!(shape("SCIENCE OF EVERYDAY THINGS Physics 30"), shape("30 SCIENCE OF EVERYDAY THINGS Physics"));
        assert_eq!(shape("SCIENCE OF EVERYDAY THINGS Physics"), "SCIENCE OF EVERYDAY THINGS Physics");
        assert_eq!(shape("9"), "", "a bare folio has no shape, so it is never furniture");
    }
}