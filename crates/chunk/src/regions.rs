//! The page's furniture, dropped **by position** (task `00322`).
//!
//! `prose::Furniture::from_book` takes the furniture from **how many pages repeat a line** — the counted
//! lines at a bar of thirty, and the footer and head-region patterns at bars of two and thirty. It works
//! because the book prints the same footer on 164 and 166 of its 365 pages, and it fails where the fact is
//! not a count: a mixed-case running head prints on too few pages to reach either bar, a page's folio is a
//! **different number on every page**, and a section name printed once is indistinguishable from prose by
//! frequency alone (`Conservation` and `Laws` print 7 and 6 times — ordinary short lines by count).
//!
//! The layout model reads the same fact from **where the line sits**. Measured over *Science of Everyday
//! Things*, 365 of 365 pages come back in the model's reading order with the furniture labelled by position:
//! `footer` **708**, `number` **362**, `header` **218** and `footer_image` **1**, against `text` **3 152**
//! and `paragraph_title` **437** for the body. On page 9 the two `footer` regions carry `SCIENCE OF
//! EVERYDAY THINGS` and `VOLUME 2: REAL-LIFE PHYSICS` at y 748 and 747.5 and `number` carries `3` at y 747.
//!
//! **The page's own text is still the reading.** A region carries the bounded text of its box — the same
//! `FPDFText_GetBoundedText` call that produces `PageText::text` — so a line is dropped here only when the
//! page's own text prints it inside a region the model labelled as furniture. Nothing is re-flowed and no
//! word is invented, which is what keeps the drop from being able to lose content.
//!
//! **Empty where the leg did not run**, which is the honest reading: no regions means no positions, and
//! [`super::prose::kept_lines`] takes the furniture by count exactly as it does today.

use std::collections::HashSet;

use extract::PageText;

/// The labels the model uses for a page's furniture.
///
/// `footer` is the foot, `number` the folio, and the two image labels a header or footer printed as a
/// picture. **`header` is not here, and the measurement is why.** On an entry's first page the running head
/// *is* the entry's name: page 41 prints `Momentum MOMENTUM` — the mixed-case running head fused to the
/// capitals title block — and the model labels that box `header`. Taking it left five entry pages opening on
/// a sentence promoted to a heading with the name gone (`## The faster an object is moving…` for
/// *Momentum*), so the head edge carries the page's own title and is read as content. `header` still reaches
/// the drop where the running head prints alone, because `prose::Furniture`'s count route reads it there —
/// 218 of the book's regions are labelled `header` and the book prints the same one on most pages.
///
/// **`doc_title` is not here either** — on page 9 it carries the page's own head, `FRAME OF REFERENCE`.
const FURNITURE_LABELS: &[&str] = &["footer", "number", "header_image", "footer_image"];

/// The labels the **router** treats as furniture: [`FURNITURE_LABELS`] plus `header`.
///
/// The two sets differ by one label and the difference is a question, not an inconsistency — the chunk writer
/// asks *what is this page's content* and a head can be it, while [`super::page_class`] asks *does this page have
/// body at all* and a head never is. [`without_for_route`] carries the measurement.
pub const ROUTER_FURNITURE: &[&str] = &["footer", "number", "header_image", "footer_image", "header"];

/// The labels the model uses for a page's **headings**.
///
/// **`paragraph_title` alone, and the measurement is why.** Pages 36–37 of *Science of Everyday Things* carry
/// **two** headings the route does not produce: `Other Conservation Laws` at **0.967** and
/// `REAL-LIFE APPLICATIONS` at **0.904**, both labelled `paragraph_title`. The route's two headings there are
/// `## CONSERVATION OF MASS. Mass itself is relative…` and `## ELECTRIC CHARGE` — run-ins inside `text`
/// regions, the first of them fused to the prose under it — and `head_run_in` needs a `.`/`:` the sub-title
/// carries none of, so neither is promoted. The committed sample names **4** headings over the same pages.
///
/// **`doc_title` is not here yet**, and the reason is page 9: the model labels the running head's box
/// `doc_title` at y 82–103, so taking it would promote 48 running heads to headings. **`figure_title` (64)
/// and `table_title` are captions**, which `captions.rs` peels, and are not added here.
const TITLE_LABELS: &[&str] = &["paragraph_title"];

/// **The label a column's head arrives under, admitted only where the book does not repeat it** (task `00336`,
/// leg D). Page 9 carries `FRAME OF REFERENCE`, page 19 `KINEMATICS AND DYNAMICS` and page 22 `REAL-LIFE /
/// APPLICATIONS` under `doc_title`, and the running head is the same label — so taking the label alone would
/// promote **48** running heads to headings. The repetition set is `prose::Furniture::lines`, the book's own,
/// computed over the whole book: the question is asked with a fact the pipeline holds and not with a count of
/// this one book.
const DOC_TITLE_LABELS: &[&str] = &["doc_title"];

/// The labels a **sub-title** can arrive under (task `00322`, round 11).
///
/// **`doc_title` is here, and the measurement is page 22.** The book prints `REAL-LIFE` on one line and
/// `APPLICATIONS` on the next at the head of the right column, and the model reads that box as **`doc_title`**
/// at **0.870** — not `paragraph_title`. On page 9 the same label carries `FRAME OF REFERENCE`, the page's own
/// head, and on page 19 `KINEMATICS AND DYNAMICS`; `doc_title` is the label for a column's head, and on some
/// pages that head *is* a sub-title.
///
/// **Wider than [`TITLE_LABELS`], and only for the located promotion.** `without_titles` and `classify` keep
/// `paragraph_title` alone, because taking `doc_title` into the furniture reading would hand a running head
/// back as content on the pages that print one. The sub-title set is read here and used where the title is
/// **located inside a paragraph**, which is the leg that was missing them.
const SUBTITLE_LABELS: &[&str] = &["paragraph_title", "doc_title"];

/// The labels a page's **displayed mathematics** arrive under (task `00372`).
///
/// **The model reads them and nothing downstream wrote them.** The layout pass over all **365** pages of *Science of
/// Everyday Things*, Volume 2 returns **8** `display_formula` regions on **6** pages — **27**, **43** (twice), **49**,
/// **50**, **183**, **270** (twice) — and the page's own text carries the same words inside the prose. Page 27's
/// fraction arrives as **three** lines between two clauses, and the edition wrote it once absent and once fused into
/// the sentence under it.
///
/// **`inline_formula` is not here, and the measurement is page 27.** Its two regions carry `l, t,` and `m,` — pieces
/// of one sentence at the body size — so promoting them would cut the prose at commas.
const MATHEMATICS_LABELS: &[&str] = &["display_formula"];

/// The page's **displayed equations**, one per region, each kept as the page prints it — its own lines apart.
///
/// **The region's own text is the equation**, and the measurement is page 27: the box at **713,795–791,846** carries
/// `M • D`, `t`, `2`, which are the same three lines the page's text layer prints and the prose runs through.
///
/// **One region is one equation**, the reasoning [`footnotes`] gives for a note: the box is the fact, so two
/// equations on one page stay apart and one equation's lines do not. **The lines stay apart for the same reason** —
/// page 183's second equation arrives as **six** fragments and joining them would write one line the page does not
/// print.
pub fn mathematics(page: &PageText) -> Vec<Vec<String>> {
    page.regions
        .iter()
        .filter(|region| MATHEMATICS_LABELS.contains(&region.label.as_str()))
        .map(|region| region.text.lines().map(collapse).filter(|line| !line.is_empty()).collect::<Vec<String>>())
        .filter(|lines| !lines.is_empty())
        .collect()
}

/// The labels a page's **footnotes** arrive under (task `00328`).
///
/// The layout model reads them and nothing downstream wrote them: measured on *Science of Everyday
/// Things*, **0** footnote markers in the 363 chunks against **76** `vision_footnote` and **3**
/// `footnote` regions on the same pages. They are neither furniture nor a title, so the label sets
/// above dropped them by silence; this set is the one that carries them.
pub const FOOTNOTE_LABELS: &[&str] = &["vision_footnote", "footnote"];

/// The page's footnote **notes** — one per region, the region's own lines joined (task `00336`, leg E).
///
/// **A footnote is a note and the page prints it over several lines**, and the measurement is what the one-line
/// reading produced over the **363**: **150** native footnotes of which **69** held a single word and **16** held
/// two, and the long ones arrived cut mid-sentence — `…THIS KICK,` on one line and `…WITH A VELOCITY IN THE
/// OPPOSITE DIRECTION…` on the next, one note in two. **85 of the 150** were fragments.
///
/// **One region is one note and two regions are two notes** — the note's own box is the fact, so consecutive
/// notes on a page stay apart and a note's lines do not.
///
/// Owned, unlike [`furniture`]: the lines are joined rather than sliced, and **150** of them per book is not the
/// **5 956** allocations the furniture comparison runs.
pub fn footnotes(page: &PageText, printed: &[String]) -> Vec<String> {
    let mut heads = heads_on(page);
    // **The book's own heads, beside the page's** (task `00339`, measured). The page-local set is not enough and
    // the measurement is why: with it alone **63** marks fell to **62** — one — because the running head a note
    // carries prints on the *facing* page and not on the page the note sits on. `00003` carries
    // `footnote:[Frame of Reference]` and the book prints `FRAME OF REFERENCE` at the head of page 9.
    heads.extend(printed.iter().cloned());

    page.regions
        .iter()
        .filter(|region| FOOTNOTE_LABELS.contains(&region.label.as_str()))
        .map(|region| {
            region
                .text
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|note| !note.is_empty())
        // **A note whose text is a line the page prints as a head is the head** (task `00339`, the reader,
        // 2026-12-18: *"In chapter 3 I see CONCEPTS and then a footer number [1] pointing to a word called
        // 'Frame of refernce' at the end of the page. Does this make sense to you? … Are you sure it was that
        // way in the original book?"*). It was not: the page prints `FRAME OF REFERENCE` as its running head and
        // the model read the same box as `vision_footnote`, so the head arrived as a note under the chapter's own
        // `== CONCEPT`. Measured over the carried copy: **21** notes whose text is a heading the book prints, of
        // **63** marks — a third of them — and the reader's `[1]` is one.
        .filter(|note| !heads.contains(&tighten(note)))
        .collect()
}

/// **The boxes a page's head prints in** — the running head, the entry's own name and the section title, in the
/// three labels the model gives them on this book.
///
/// **`footer` and `number` are here and the measurement is the reader's own `[1]`.** A note the reader saw at the
/// *end of the page* arrived under a footnote label while the words it carried print at the page's head, so the
/// set is every box a head can print in and not the one label the run expected.
pub const HEAD_LABELS: &[&str] = &["header", "doc_title", "paragraph_title", "footer", "number"];

/// **Every line the page prints as a head, in one shape** (task `00339`).
///
/// **The words alone and folded**, because the page prints the same head two ways: `00012` carries
/// `footnote:[Aero- dynamics]` and `footnote:[Aerodynamics]` two lines apart, one head broken across the
/// column's edge. A note and a head are the same text when they are the same words, and the comparison has to
/// survive the page's own line breaks.
fn heads_on(page: &PageText) -> Vec<String> {
    page.regions
        .iter()
        .filter(|region| HEAD_LABELS.contains(&region.label.as_str()))
        .flat_map(|region| region.text.lines())
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(tighten)
        .collect()
}

/// **A line reduced to its words** — `FRAME OF REFERENCE` and `Frame of Reference` are one head.
pub fn tighten(line: &str) -> String {
    line.chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(|character| character.to_lowercase())
        .collect()
}

/// Every line a page's furniture regions carry, trimmed and in the order the model read them.
///
/// **Borrowed, not owned**: the lines are slices of the regions' own text, and the call runs per page over a
/// whole book, so an owned copy would allocate 5 956 times to compare 365 pages' lines against them.
pub fn furniture(page: &PageText) -> Vec<&str> {
    furniture_in(page, FURNITURE_LABELS)
}

/// The same reading over a caller's own label set — the router's is wider, and
/// [`ROUTER_FURNITURE`] carries the measurement.
fn furniture_in<'a>(page: &'a PageText, labels: &[&str]) -> Vec<&'a str> {
    page.regions
        .iter()
        .filter(|region| labels.contains(&region.label.as_str()))
        .flat_map(|region| region.text.lines())
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

/// The page's lines less the ones its furniture regions carry.
///
/// **Every word of the line is printed by a furniture box, in the same case** — and that is one rule, not two,
/// because the two shapes the page presents are the same fact at two sizes.
///
/// *The foot on one baseline.* `FPDFText_GetBoundedText` prints a page's furniture on **one** line when it is
/// set on one baseline, so page 9's foot arrives as `SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 3`
/// while the model answers three regions — `footer`, `footer`, `number` — each carrying a piece of it. Line
/// equality retired **nothing** over the whole book against that line; every word of it is in the furniture,
/// so the rule takes it.
///
/// *Case is the fact that separates the furniture from the prose*, and the measurement that put it there. With
/// the case folded, the same rule took `Volume 2: Real-Life Physics` out of the introduction's list of four
/// volumes on page 5 — those words are printed in the foot as `VOLUME 2: REAL-LIFE PHYSICS` — and the chunk
/// came back reading `Volume 1 … Volume 3 … Volume 4`, with `Physics` gone from `Arrangement of Real Life
/// Physics`. The book prints its furniture in **capitals** and its prose in mixed case, and on page 41 the
/// entry's own head prints as `Momentum MOMENTUM`, the mixed-case running head fused to the capitals title
/// block: `Momentum` is in no box, so the line stays and the entry keeps its name.
///
/// **A line another region also carries is not furniture**, and the measurement that put it there. An entry's
/// first page prints the entry's name **twice** — once as the running head at the head edge, once as the title
/// block above the body — so `BERNOULLI'S PRINCIPLE` sits in the `header` region and in the page's own title
/// region on the same page. Taking it left the entry pages opening on a sentence promoted to a heading
/// (`## Bernoulli's principle, sometimes known as…`) with the name gone, and the reader's named defect
/// `00019`'s `EXTENDING THE REALM OF PHYS ICAL STUDY` is the same shape. Where the line prints only in the
/// furniture — the foot, the running head on a page that carries no title — it goes.
pub fn without<'a>(page: &PageText, lines: &[&'a str]) -> Vec<&'a str> {
    without_in(page, lines, FURNITURE_LABELS)
}

/// The page's lines less the ones the **router** treats as furniture ([`ROUTER_FURNITURE`]).
///
/// **Wider than [`without`], and `header` is the whole difference.** The chunk writer keeps `header` because on
/// an entry's first page the head *is* the entry's name — the measured case is page 41's `Momentum MOMENTUM`,
/// where taking the head left five entry pages opening on a sentence. The router asks a different question —
/// *does this page have body at all* — and a head is never body: p8 and p323 of the reference book print the
/// running head and its mixed-case subtitle `real-life Physics` (17 characters) and nothing else, so
/// [`without`] handed back **44** characters of "prose" and the composite class read **0 of 365** pages.
pub fn without_for_route<'a>(page: &PageText, lines: &[&'a str]) -> Vec<&'a str> {
    without_in(page, lines, ROUTER_FURNITURE)
}

fn without_in<'a>(page: &PageText, lines: &[&'a str], labels: &[&str]) -> Vec<&'a str> {
    let words = words_of_in(page, labels);
    if words.is_empty() {
        return lines.to_vec();
    }

    let elsewhere = elsewhere_in(page, labels);

    lines
        .iter()
        .copied()
        .filter(|line| !taken(line, &words) || elsewhere.contains(line))
        .collect()
}

/// The page's headings as the model reads them, **with the whitespace collapsed**.
///
/// The collapse is the reason the comparison works: a sub-title set over two lines arrives in the box as
/// `REAL-LIFE\nAPPLICATIONS` and the page's own text prints it on **one** line, so a line-by-line comparison
/// matches nothing. Both sides are collapsed the same way, which is the comparison `headings::promote` already
/// makes between a returned title and the page's text.
///
/// **Empty where the leg did not run**, which is the honest reading: no regions means no headings by position,
/// and `headings::classify` runs the run-in route it runs today.
pub fn titles(page: &PageText, furniture: &crate::prose::Furniture) -> Vec<String> {
    // **The model's own reading answers it** (task `00336`, leg D). `Furniture::lines` carries the **footer's**
    // bar — thirty pages — and a section's even pages print the section's name at **5 to 14**, so it cannot
    // answer this question; `Furniture::repeated` reads the page's **text**, and a head the model labels in
    // another shape is not in it: measured over pages 2–97 the book's **73** patterns reach **3** of the **19**
    // column heads and page 9's `FRAME OF REFERENCE` reads **false**. `Furniture::heads` counts the model's own
    // `doc_title` labels over the whole book at the head's bar of **two** pages, case-folded, because the book
    // prints a section's name two ways — `Frame of Reference` on its opener and `FRAME OF REFERENCE` in the
    // running head — and a case-sensitive comparison moved nothing at all when it was tried first.
    page.regions
        .iter()
        .filter(|region| {
            TITLE_LABELS.contains(&region.label.as_str())
                || (DOC_TITLE_LABELS.contains(&region.label.as_str()) && !repeats_a_head(&region.text, furniture))
        })
        // **A title the page prints twice in two cases carries it once** (task `00339`, round 12) — measured:
        // **10** of the **31** canonical chapters opened `= FRICTION Friction`. The collapse is `prose`'s own rule
        // read at the title grain, and the duplicate it leaves against the chunk's own head is settled by
        // `title_shape::same_heading`, which compares headings by words and not by case.
        .map(|region| crate::prose::collapse_title(&collapse(&region.text)))
        .filter(|title| !title.is_empty())
        .collect()
}

/// Whether the book prints this head on more than one page — the test [`titles`] admits a `doc_title` on.
fn repeats_a_head(title: &str, furniture: &crate::prose::Furniture) -> bool {
    furniture.heads.contains(&collapse(title).to_lowercase())
}

/// The page's **chapter titles** — the `doc_title` regions the book does not repeat (task `00336`, leg D).
///
/// **A subset of [`titles`], and the writer gives these one level above the rest.** The plan's rule is *"a
/// `doc_title` that repeats across pages is furniture; a `doc_title` that does not is a level-1 heading"*, and
/// this reader is the half that answers the second clause, so the depth is the reader's fact and not a
/// constant the writer holds.
///
/// **The measurement that reversed `TITLE_LABELS`' own reason.** The note above it says `doc_title` is left out
/// because page 9 carries the running head there, *"so taking it would promote 48 running heads to headings"*.
/// Counted over the whole book the label carries **34** distinct texts on **48** regions: `KEY TERMS` on **9**
/// pages and `REAL-LIFE APPLICATIONS` on **6** are the two that repeat, and the other **32** print on exactly
/// one. Page 9's own running head is `SCIENCE OF EVERYDAY THINGS`, which [`super::prose`] already takes by
/// count — so `FRAME OF REFERENCE` on page 9 is the **chapter's name**, and the 48 was a count of the label
/// taken against the page rather than against what the page prints.
pub fn chapter_titles(page: &PageText, furniture: &crate::prose::Furniture) -> Vec<String> {
    page.regions
        .iter()
        .filter(|region| {
            DOC_TITLE_LABELS.contains(&region.label.as_str()) && !repeats_a_head(&region.text, furniture)
        })
        // **A title the page prints twice in two cases carries it once** (task `00339`, round 12) — measured:
        // **10** of the **31** canonical chapters opened `= FRICTION Friction`, `= TORQUE Torque`, `= PRESSURE
        // Pressure`. The duplicate this leaves against the chunk's own head is settled by
        // `title_shape::same_heading`, which compares headings by words and not by case.
        //
        // **[`labelled`] does not take it, and the reason is the label set**: this reader and [`titles`] both read
        // `doc_title`, the page's own running head, which is the one printed in two cases. `labelled` reads
        // `SUBTITLE_LABELS`, a section's name set in one case, and there is nothing to choose between.
        .map(|region| crate::prose::collapse_title(&collapse(&region.text)))
        .filter(|title| !title.is_empty())
        .collect()
}

/// The page's **sub-titles**, by position, with the whitespace collapsed — the reading [`super::headings`]
/// locates inside a paragraph.
///
/// **Wider than [`titles`], and the measurement is page 22**: `REAL-LIFE` / `APPLICATIONS` at the head of the
/// right column arrives as **`doc_title`** at **0.870**, so the `paragraph_title`-only reading carried no
/// title for the page and the sub-title stayed buried in the prose above it.
pub fn subtitles(page: &PageText) -> Vec<String> {
    labelled(page, SUBTITLE_LABELS)
}

/// The pages' labelled regions, collapsed and emptied of the ones with nothing in them.
fn labelled(page: &PageText, labels: &[&str]) -> Vec<String> {
    page.regions
        .iter()
        .filter(|region| labels.contains(&region.label.as_str()))
        .map(|region| collapse(&region.text))
        .filter(|title| !title.is_empty())
        .collect()
}

/// A page's text with every run of whitespace taken to one space.
pub(crate) fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether a line is the page's furniture: every one of its words printed by a furniture box, as printed.
fn taken(line: &str, words: &HashSet<String>) -> bool {
    let tokens: Vec<&str> = line.split_whitespace().collect();

    !tokens.is_empty() && tokens.iter().all(|word| words.contains(*word))
}

/// Every word the page's furniture boxes print, **in the case the page prints them**.
fn words_of_in(page: &PageText, labels: &[&str]) -> HashSet<String> {
    furniture_in(page, labels)
        .iter()
        .flat_map(|line| line.split_whitespace())
        .map(str::to_string)
        .collect()
}

/// Every line the page's **non-furniture** regions carry — the title, the body, a caption.
fn elsewhere_in<'a>(page: &'a PageText, labels: &[&str]) -> Vec<&'a str> {
    page.regions
        .iter()
        .filter(|region| !labels.contains(&region.label.as_str()))
        .flat_map(|region| region.text.lines())
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(label: &str, y: f32, text: &str) -> extract::engine::layout::Region {
        extract::engine::layout::Region {
            label: label.to_string(),
            score: 0.9,
            x: 64.0,
            y,
            right: 528.0,
            bottom: y + 10.0,
            text: text.to_string(),
        }
    }

    fn page(regions: Vec<extract::engine::layout::Region>) -> PageText {
        PageText { baseline_columns: false,
            n: 9,
            text: String::new(),
            ocr: false,
            images: 0,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions,
            edges: Vec::new(), spans: Vec::new(),
        }
    }

    #[test]
    fn the_footnotes_are_read_off_the_regions_and_the_furniture_is_not_one() {
        // `00328`: the model's own labels for a note, carried instead of dropped.
        let regions = vec![
            region("footer", 748.0, "VOLUME 2: REAL-LIFE PHYSICS"),
            region("vision_footnote", 700.0, "rigid bodies: the distance squared"),
            region("footnote", 690.0, "   "),
            region("footnote", 680.0, "second note line"),
        ];
        let notes_page = page(regions);
        // **One region is one note**, and a region carrying nothing is dropped rather than written as an empty
        // footnote. Two regions are two notes.
        assert_eq!(
            footnotes(&notes_page, &[]),
            vec!["rigid bodies: the distance squared".to_string(), "second note line".to_string()],
            "one region is one note"
        );
        assert_eq!(furniture(&notes_page), vec!["VOLUME 2: REAL-LIFE PHYSICS"], "a note is not furniture");

        // **A note printed over several lines is one note** (task `00336`, leg E) — the page's own printing,
        // measured over the **363**: **85 of the 150** footnotes were fragments of a note cut mid-sentence.
        let wrapped_page = page(vec![region(
            "footnote",
            690.0,
            "AS THIS HUNTER FIRES HIS RIFLE,\nTHE RIFLE PRODUCES A BACKWARD KICK",
        )]);
        assert_eq!(
            footnotes(&wrapped_page, &[]),
            vec!["AS THIS HUNTER FIRES HIS RIFLE, THE RIFLE PRODUCES A BACKWARD KICK".to_string()],
            "the page prints one note over several lines"
        );
    }

    #[test]
    fn the_furniture_is_read_off_the_regions_the_model_labelled() {
        // Page 9's measured pair, plus the folio: the two footers at y 748 and 747.5 and `3` at y 747.
        let regions = vec![
            region("footer", 748.0, "SCIENCE OF EVERYDAY THINGS\nVOLUME 2: REAL-LIFE PHYSICS"),
            region("number", 747.0, "3"),
        ];

        assert_eq!(
            furniture(&page(regions)),
            vec!["SCIENCE OF EVERYDAY THINGS", "VOLUME 2: REAL-LIFE PHYSICS", "3"]
        );
    }

    #[test]
    fn a_page_title_is_not_furniture_and_stays_in_the_prose() {
        // `doc_title` carries `FRAME OF REFERENCE` on page 9 — the page's own head, and content.
        let regions = vec![region("doc_title", 82.0, "FRAME OF REFERENCE")];
        let lines = ["FRAME OF REFERENCE", "Among the many specific concepts the student of"];

        assert!(furniture(&page(regions.clone())).is_empty());
        assert_eq!(without(&page(regions), &lines), lines, "the head is not dropped as furniture");
    }

    #[test]
    fn a_body_line_equal_to_the_folio_is_dropped_by_equality_only() {
        // `number` carries `3` on page 9. A body line of `3` is the same printing and goes; `30` is not,
        // and a substring test would have taken it.
        let regions = vec![region("number", 747.0, "3")];
        let lines = ["3", "30", "the body"];

        assert_eq!(without(&page(regions), &lines), vec!["30", "the body"]);
    }

    #[test]
    fn a_foot_printed_on_one_baseline_is_taken_whole() {
        // **Page 9's measurement, and the reason the concatenation is part of the rule.**
        // `FPDFText_GetBoundedText` prints the running head and the folio on one line when they share a
        // baseline, so the page's own text carries one line while the model answers three regions each
        // carrying a piece of it. Equality took nothing; the joined regions reproduce the line exactly.
        let regions = vec![
            region("footer", 748.0, "SCIENCE OF EVERYDAY THINGS"),
            region("footer", 747.5, "VOLUME 2: REAL-LIFE PHYSICS"),
            region("number", 747.0, "3"),
        ];
        let lines = [
            "SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 3",
            "Among the many specific concepts the student of",
        ];

        assert_eq!(without(&page(regions), &lines), vec!["Among the many specific concepts the student of"]);
    }

    #[test]
    fn mixed_case_prose_under_a_capital_foot_stays() {
        // **Page 5's measurement, and the reason the comparison keeps the case.** The foot prints
        // `VOLUME 2: REAL-LIFE PHYSICS`; the introduction's list of four volumes prints `Volume 2:
        // Real-Life Physics` in mixed case. A case-folded word test took the prose line and the chunk came
        // back reading `Volume 1 … Volume 3 … Volume 4`.
        let regions = vec![region("footer", 748.0, "VOLUME 2: REAL-LIFE PHYSICS")];
        let lines = ["VOLUME 2: REAL-LIFE PHYSICS", "Volume 2: Real-Life Physics", "Volume 3: Real-Life Biology"];

        assert_eq!(
            without(&page(regions), &lines),
            vec!["Volume 2: Real-Life Physics", "Volume 3: Real-Life Biology"],
            "the capitals go and the prose of the same words stays"
        );
    }

    #[test]
    fn an_entry_keeps_its_name_when_the_running_head_fuses_to_the_title_block() {
        // **Page 41's measurement.** The entry's head prints as `Momentum MOMENTUM` — the mixed-case running
        // head fused to the capitals title block — and the `header` box carries `MOMENTUM` only. `Momentum` is
        // in no box, so the line stays and the entry keeps its name in the heading.
        let regions = vec![region("header", 82.5, "MOMENTUM")];
        let lines = ["Momentum MOMENTUM", "CONCEPT", "The faster an object is moving"];

        assert_eq!(without(&page(regions), &lines), lines);
    }

    #[test]
    fn the_page_headings_are_read_off_the_title_regions() {
        // **Pages 36–37's measurement.** `Other Conservation Laws` at 0.967 and `REAL-LIFE APPLICATIONS` at
        // 0.904 are `paragraph_title` regions, and the second is set over two lines in the box while the page's
        // own text prints it on one — so both sides are collapsed the same way.
        let regions = vec![
            region("paragraph_title", 605.5, "Other Conservation Laws"),
            region("paragraph_title", 206.5, "REAL-LIFE\nAPPLICATIONS"),
            region("text", 52.5, "CONSERVATION OF MASS."),
        ];

        assert_eq!(
            titles(&page(regions), &crate::prose::Furniture::default()),
            vec!["Other Conservation Laws".to_string(), "REAL-LIFE APPLICATIONS".to_string()]
        );
    }

    /// **The column's head is a heading when the book does not repeat it, and furniture when it does**
    /// (task `00336`, leg D; task `00322` round 11 named the reading). Page 22 prints `REAL-LIFE` on one line
    /// and `APPLICATIONS` on the next at the head of the right column under **`doc_title`** at **0.870**, and
    /// page 9 carries the page's own running head under the same label — so the label alone does not decide
    /// and the **book's repetition set** does.
    #[test]
    fn a_sub_title_under_the_column_head_is_read_by_the_wider_set() {
        let regions = vec![
            region("doc_title", 52.5, "REAL-LIFE\nAPPLICATIONS"),
            region("paragraph_title", 104.0, "Move"),
            region("text", 122.0, "By the sixteenth century, the Aristotelian worldview"),
        ];

        assert_eq!(
            subtitles(&page(regions.clone())),
            vec!["REAL-LIFE APPLICATIONS".to_string(), "Move".to_string()],
            "the column head carries a sub-title and the reading takes it"
        );
        assert_eq!(
            titles(&page(regions.clone()), &crate::prose::Furniture::default()),
            vec!["REAL-LIFE APPLICATIONS".to_string(), "Move".to_string()],
            "a head the book does not repeat is a heading by position"
        );

        // **The same label, a head the book prints on many pages** — page 9's running head. The repetition set
        // is the book's own, so the answer comes from a fact the pipeline holds and not from this page.
        let repeated = crate::prose::Furniture {
            // The model's own reading, counted over the book at the head's bar of two pages.
            heads: ["real-life applications"].into_iter().map(String::from).collect(),
            ..crate::prose::Furniture::default()
        };
        assert_eq!(
            titles(&page(regions), &repeated),
            vec!["Move".to_string()],
            "a head the book repeats is furniture, and the running head is not promoted"
        );
    }

    /// **The chapter's name and the page's sub-title are two depths, and the reader names which is which**
    /// (task `00336`, leg D). The writer's depth was one constant for every heading, so the tree carried none;
    /// the fact that separates them is the same fact `titles` asks — whether the book repeats the head.
    #[test]
    fn the_chapter_name_is_read_apart_from_the_sub_title_under_it() {
        let regions = vec![
            region("doc_title", 52.5, "DENSITY AND VOLUME"),
            region("paragraph_title", 104.0, "CONCEPT"),
        ];

        assert_eq!(
            chapter_titles(&page(regions.clone()), &crate::prose::Furniture::default()),
            vec!["DENSITY AND VOLUME".to_string()],
            "a chapter name the book does not repeat is the chapter's own"
        );
        assert!(
            !chapter_titles(&page(regions.clone()), &crate::prose::Furniture::default())
                .iter()
                .any(|title| title == "CONCEPT"),
            "a sub-title under the column head is not the chapter's name"
        );

        // The same reader, on a head the book repeats: the page prints no chapter of its own.
        let repeated = crate::prose::Furniture {
            heads: ["density and volume"].into_iter().map(String::from).collect(),
            ..crate::prose::Furniture::default()
        };
        assert!(chapter_titles(&page(regions), &repeated).is_empty(), "a repeated head is furniture, not a chapter");
    }

    #[test]
    fn a_page_without_title_regions_has_no_headings_by_position() {
        // The run-in route stands, exactly as it does today.
        assert!(titles(&page(vec![region("text", 52.5, "CONSERVATION OF MASS.")]), &crate::prose::Furniture::default()).is_empty());
    }

    #[test]
    fn the_head_edge_is_content_and_only_the_foot_is_furniture() {
        // **Page 41's measurement, and the reason `header` is out of the labels.** The entry's head prints as
        // `Momentum MOMENTUM` — the mixed-case running head fused to the capitals title block — in a box the
        // model labels `header`, so the name stays and the entry keeps its heading. The folio is furniture on
        // every page and goes.
        let regions = vec![region("header", 82.5, "MOMENTUM"), region("number", 747.0, "37")];
        let lines = ["Momentum MOMENTUM", "CONCEPT", "The faster an object is moving", "37"];

        assert_eq!(
            without(&page(regions), &lines),
            vec!["Momentum MOMENTUM", "CONCEPT", "The faster an object is moving"],
            "the head edge is the page's own title, and only the foot is furniture"
        );
    }

    #[test]
    fn a_part_opener_keeps_its_section_list_under_a_running_head() {
        // **Page 8's measurement.** The model labels the running head `header` and the section list `text`, and
        // taking the head first would have handed `drop_margin_head` the section list as the page's leading
        // display run — so the head stays here and the count route reads it on the pages that repeat it.
        let regions = vec![
            region("header", 209.5, "SCIENCE OF EVERYDAY THINGS real-life Physics"),
            region("number", 748.5, "1"),
        ];
        let lines = [
            "1",
            "SCIENCE OF EVERYDAY THINGS real-life Physics",
            "GENERAL CONCEPTS GENERAL CONCEPTS",
            "CONSERVATION LAWS",
        ];

        assert_eq!(
            without(&page(regions), &lines),
            vec!["SCIENCE OF EVERYDAY THINGS real-life Physics", "GENERAL CONCEPTS GENERAL CONCEPTS", "CONSERVATION LAWS"],
            "the folio goes and the head edge and the section list stay"
        );
    }

    #[test]
    fn a_page_without_regions_loses_nothing() {
        let lines = ["SCIENCE OF EVERYDAY THINGS", "the body"];
        assert_eq!(without(&page(Vec::new()), &lines), lines, "no positions means the count route stands");
    }

    /// **A note carrying the page's own head is the head and not a note** (task `00339`, the reader, 2026-12-18:
    /// *"a footer number [1] pointing to a word called 'Frame of refernce' at the end of the page"*). The page
    /// prints `FRAME OF REFERENCE` at its head and the model read the same box as `vision_footnote`, so the head
    /// arrived under the chapter's `== CONCEPT` as a footnote the reader got nothing out of.
    #[test]
    fn a_note_carrying_the_pages_own_head_is_not_a_note() {
        let regions = vec![
            region("doc_title", 40.0, "FRAME OF REFERENCE"),
            region("doc_title", 50.0, "Aero- dynamics"),
            region("vision_footnote", 700.0, "Frame of Reference"),
            region("vision_footnote", 705.0, "Aerodynamics"),
            region("vision_footnote", 710.0, "rigid bodies: the distance squared"),
        ];

        assert_eq!(
            footnotes(&page(regions), &[]),
            vec!["rigid bodies: the distance squared".to_string()],
            "two heads arrive as notes, and the case and the hyphen are not a difference",
        );
    }

    #[test]
    fn an_equation_is_one_block_and_its_lines_stay_apart() {
        // Task `00372`, measured on page 27: the box at **713,795–791,846** carries `M • D`, `t`, `2` — the same
        // three lines the page's text layer prints and the prose runs through — and page 183's second equation
        // arrives as **six** fragments.
        let equations_page = page(vec![
            region("text", 400.0, "According to the second law of motion, weight is a force"),
            region("display_formula", 397.5, "M • D\nt\n2"),
            region("inline_formula", 347.0, "l, t,"),
        ]);
        assert_eq!(
            mathematics(&equations_page),
            vec![vec!["M • D".to_string(), "t".to_string(), "2".to_string()]],
            "one region is one equation, and its lines stay apart"
        );

        // **A region carrying nothing is dropped**, the reasoning [`footnotes`] gives for a note.
        assert!(mathematics(&page(vec![region("display_formula", 397.5, "   ")])).is_empty(), "an empty box is not");
    }
}