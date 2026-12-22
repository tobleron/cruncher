//! The per-write check (task `00380`): what a chapter carries, counted against the base model.
//!
//! **Why this exists.** The reader asked how the pre-defined accuracy is *guaranteed* through the restoration work
//! (2026-12-21) and answered the frontier with two decisions that bind every write: a measured check runs after every
//! write — *"Yes, 1. But, make sure to include design beautification measures and making the formatting look pretty
//! without losing original meaning (such as proper spacing etc.)"* — and a shortfall arrives as **a named defect row**
//! and not a percentage: *"It should be a named defect"*.
//!
//! **The reference is the base model, and it is read rather than written down beside it.** `docs/base_book.adoc` is the
//! base model of what an assembled book looks like, so [`reference`] is the same inventory taken over that file: one
//! list of elements, two readings, and the two cannot drift because there is only one list.
//!
//! **Two halves, both measured.** [`inventory`] counts the elements of the reader's guarantee — the marks, the lists,
//! the mathematics, the blocks kept whole, the links, the pictures, the captions — and [`presentation`] counts the
//! look: spacing, double spaces, trailing whitespace, indentation. Nothing here moves a word, because moving words is
//! the layout leg's work (`crates/chunk/src/layout.rs`) and the check has to stay able to report what a leg left.
//!
//! **What the counts are.** A count is lines carrying an element, or occurrences for a mark, and a word can carry the
//! same element twice — so the figure is a weight and not a set. That is why [`Check`] carries the element table as
//! well as the shortfall rows: the reader can read a chapter's own figures rather than only its losses.

use std::collections::BTreeMap;

use crate::page_side;

/// **One element of the reader's guarantee**, and the number of lines of a text that carry it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub name: &'static str,
    pub lines: usize,
}

/// **The look of a chapter** — the beautification half, counted and sampled, and not repaired here.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Presentation {
    /// How many lines of each class the chapter carries.
    pub counts: BTreeMap<&'static str, usize>,
    /// The first line of each class, so a row can be read against the line that printed it.
    pub samples: BTreeMap<&'static str, String>,
}

/// **One named defect**: what is missing, where it was found, how much of it, and a line that shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defect {
    pub name: String,
    pub chapter: String,
    pub count: usize,
    pub sample: String,
}

/// **One chapter, judged**: the element table, the look, and the rows the two produce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub chapter: String,
    pub elements: Vec<Element>,
    pub presentation: Presentation,
    pub defects: Vec<Defect>,
}

type Detector = fn(&str) -> usize;

/// **The reader's own list, in the reader's order** (`CRUNCHER_REQUIREMENTS.txt` §4a), plus the presentation classes.
/// `headings` is the union of `titles` and `sub_titles` and is listed beside them because the reader names all three.
pub const ELEMENTS: &[(&str, Detector)] = &[
    ("titles", titles),
    ("sub_titles", sub_titles),
    ("headings", headings),
    ("bold", bold),
    ("italics", italics),
    ("underline", underline),
    ("line_through", line_through),
    ("superscript", superscript),
    ("bullets", bullets),
    ("numbered_points", numbered_points),
    ("symbols", symbols),
    ("question_marks", question_marks),
    ("mathematics", mathematics),
    ("line_breaks", line_breaks),
    ("split_blocks", split_blocks),
    ("indentation", indentation),
    ("capitals", capitals),
    ("links", links),
    ("images", images),
    ("captions", captions),
];

const PRESENTATION_CLASSES: &[&str] = &["double_space", "trailing_whitespace", "tab", "prose_run_unheld", "indented_line"];

/// **The symbols the author writes on purpose** — and the list is measured against the library, not written from taste.
///
/// **Measured, over the four books: 58 characters the pages print outside the list this file carried**, led by `—`
/// **1 827** times, `’` **845**, `”` **773**, `“` **765**, and the Greek letters of the physics book's own notation
/// (`δ` 28, `λ` 12, `π` 8, `θ` 6, `φ` 5). So the element read every chapter as carrying no symbol at all.
///
/// **What is deliberately not in it: the accented letters.** `é`, `ÿ`, `ö`, `ç`, `Ð`, `Þ` are the author's own language
/// and the spelling rule owns them (`00381`), not the symbol list — a word written in another language is not a symbol
/// the author set among the prose.
pub(crate) const SYMBOLS: &[char] = &[
    '•', '†', '‡', '§', '©', '®', '™', '¶', '°', '±', '×', '÷', '≈', '≤', '≥', '→', '←', '↑', '↓', '✓', '✗', '◆', '●',
    '♦', '♠', '♥', '♣', '€', '£', '¥',
    // **The punctuation the pages set** — the dash the book breaks a clause on, the quotes, the guillemets, the
    // fraction bar and the raised figures.
    '—', '–', '…', '·', '«', '»', '‘', '’', '“', '”', '„', '´', '¨', '⁄', '¾', '½', '¹', '²',
    // **The Greek letters the books write** — the physics book's own notation, measured at 28, 12, 8, 6 and 5 uses.
    'α', 'β', 'γ', 'δ', 'ε', 'ζ', 'η', 'θ', 'ι', 'κ', 'λ', 'μ', 'ν', 'ο', 'π', 'ρ', 'σ', 'τ', 'υ', 'φ', 'χ', 'ψ', 'ω',
    'Α', 'Β', 'Γ', 'Δ', 'Ε', 'Ζ', 'Η', 'Θ', 'Ι', 'Κ', 'Λ', 'Μ', 'Ν', 'Ο', 'Π', 'Ρ', 'Σ', 'Τ', 'Υ', 'Φ', 'Χ', 'Ψ', 'Ω',
];

const MATHEMATICS_MARKS: &[&str] = &["stem:[", "latexmath:[", "[stem]", "[latexmath]", "++++"];

const LINK_MARKS: &[&str] = &["http://", "https://", "mailto:", "link:", "<<", "xref:", "[["];

/// **The inventory of any text** — the base model and a chapter are read with the same function.
pub fn inventory(text: &str) -> Vec<Element> {
    ELEMENTS.iter().map(|(name, detector)| Element { name, lines: detector(text) }).collect()
}

/// **The reference**: what the base model carries, which is every element it carries at all.
pub fn reference(text: &str) -> Vec<Element> {
    inventory(text)
}

/// **The look of a chapter**, counted per class with the first offending line of each.
pub fn presentation(text: &str) -> Presentation {
    let mut counts: BTreeMap<&'static str, usize> = PRESENTATION_CLASSES.iter().map(|name| (*name, 0usize)).collect();
    let mut samples: BTreeMap<&'static str, String> = BTreeMap::new();

    let lines: Vec<&str> = text.lines().collect();

    let take = |class: &'static str, line: &str, counts: &mut BTreeMap<&'static str, usize>, samples: &mut BTreeMap<&'static str, String>| {
        counts.entry(class).and_modify(|held| *held += 1).or_insert(1);
        samples.entry(class).or_insert_with(|| line.to_string());
    };

    // **The delimited blocks are held apart by their own delimiters** (task `00389`). A verse block writes `____`
    // around the lines the page sets apart, and before this the checker read every pair of those lines as an unheld
    // prose run — measured on *A Selection of Poetry by Rumi*: **216** rows of `prose_run_unheld` over **7**
    // chapters, sample `____`, on a book whose verse the writer had just held apart correctly. The flag is toggled
    // on every delimiter so the opening and closing lines are covered too, and both are held by the block.
    let mut inside_a_block = false;

    for (index, line) in lines.iter().enumerate() {
        if is_a_delimiter(line.trim()) {
            inside_a_block = !inside_a_block;
        }
        if line.trim_start().contains("  ") {
            take("double_space", line, &mut counts, &mut samples);
        }
        if line.ends_with(' ') || line.ends_with('\t') {
            take("trailing_whitespace", line, &mut counts, &mut samples);
        }
        if line.contains('\t') {
            take("tab", line, &mut counts, &mut samples);
        }
        if leading_spaces(line) >= 2 && !is_a_list_marker(line) {
            take("indented_line", line, &mut counts, &mut samples);
        }
        // **A run the writer has not held apart.** Two prose lines with no blank line between them collapse into one
        // paragraph when the book is rendered, so the run is a defect — unless the line before it carries a hard break,
        // which is what `chunk::spacing` places (`00380`), and then the run is held where the page put it. A line
        // inside a delimited block is never an unheld run, for the reason above.
        if index > 0 && !inside_a_block && is_prose(line) && is_prose(lines[index - 1]) && !held_apart(lines[index - 1]) {
            take("prose_run_unheld", line, &mut counts, &mut samples);
        }
    }

    Presentation { counts, samples }
}

/// **One chapter judged against a reference** — the element table, the look, and the named rows.
pub fn check(reference: &[Element], chapter: &str, text: &str) -> Check {
    let elements = inventory(text);
    let presentation = presentation(text);

    let mut defects: Vec<Defect> = Vec::new();

    // **An element the base model carries and the chapter does not** is a row, and its count is what the chapter
    // holds — zero — so the row reads as an absence and not as a number out of nowhere.
    for carried in reference.iter().filter(|element| element.lines > 0) {
        let held = elements.iter().find(|element| element.name == carried.name).map_or(0, |element| element.lines);
        if held == 0 {
            defects.push(Defect {
                name: carried.name.to_string(),
                chapter: chapter.to_string(),
                count: 0,
                sample: format!("the base model carries {} of it", carried.lines),
            });
        }
    }

    for class in PRESENTATION_CLASSES {
        let held = presentation.counts.get(*class).copied().unwrap_or(0);
        if held == 0 {
            continue;
        }
        defects.push(Defect {
            name: (*class).to_string(),
            chapter: chapter.to_string(),
            count: held,
            sample: presentation.samples.get(*class).cloned().unwrap_or_default(),
        });
    }

    Check { chapter: chapter.to_string(), elements, presentation, defects }
}

/// **An absence split into the two kinds** (task `00380`, [`crate::page_side`]): the rows that are defects and the
/// rows the page carries no evidence for.
///
/// **The rule, and the asymmetry inside it.** An element the page contract answers and the chapter's own pages do not
/// carry is **not a defect and writes no row** — the page says the element is not there, which settles it. An element
/// the contract carries **no mark for** writes a row of the second kind, because neither side can say and the residue
/// stays visible rather than quietly leaving the count.
///
/// **Why the second kind is a row and not a silence.** The reader's gate is the books clean, so both kinds have to
/// leave the defect count — but a chapter that carries no picture because the book has none and a chapter that
/// carries no picture because the leg dropped one are different facts, and a silence cannot tell them apart. The
/// `kind` column is what tells them, and the count reads the `defect` rows only.
///
/// **A named row with a count above zero is always a defect**, because it is something the chapter carries and not an
/// absence, and the presentation classes are the look and not the page's inventory.
#[must_use]
pub fn split(defects: &[Defect], side: &page_side::PageSide, from: u32, to: u32) -> (Vec<Defect>, Vec<Defect>) {
    let mut proved: Vec<Defect> = Vec::new();
    let mut unproven: Vec<Defect> = Vec::new();

    for defect in defects {
        if defect.count > 0 {
            proved.push(defect.clone());
            continue;
        }

        if page_side::ANSWERED.contains(&defect.name.as_str()) {
            if side.carries(from, to, &defect.name) {
                proved.push(defect.clone());
            }
            continue;
        }

        if page_side::UNANSWERED.contains(&defect.name.as_str()) {
            unproven.push(defect.clone());
            continue;
        }

        proved.push(defect.clone());
    }

    (proved, unproven)
}

/// **The heading level a line opens**, `1` for a book title and `2` for a chapter title.
fn heading_level(line: &str) -> Option<usize> {
    let equals = line.chars().take_while(|character| *character == '=').count();
    if equals == 0 {
        return None;
    }
    line.as_bytes().get(equals).is_some_and(|byte| *byte == b' ').then_some(equals)
}

/// **A pair of marks around a word** — `*bold*`, `_italic_`, `^raised^` — where the closing mark falls on a boundary.
fn marked(line: &str, mark: char) -> usize {
    let characters: Vec<char> = line.chars().collect();
    let boundary = |index: usize| match characters.get(index + 1) {
        None => true,
        Some(character) => character.is_whitespace() || matches!(character, '.' | ',' | ';' | ':' | '!' | '?' | '"' | ')'),
    };

    let mut found = 0usize;
    let mut index = 0usize;
    while index < characters.len() {
        if characters[index] != mark || !characters.get(index + 1).is_some_and(|character| character.is_alphanumeric()) {
            index += 1;
            continue;
        }
        match (index + 2..characters.len()).find(|&close| characters[close] == mark && boundary(close)) {
            Some(close) => {
                found += 1;
                index = close + 1;
            }
            None => index += 1,
        }
    }

    found
}

fn is_a_list_marker(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("* ") || trimmed.starts_with("- ") || trimmed.starts_with(". ")
}

fn is_prose(line: &str) -> bool {
    let trimmed = line.trim();
    !trimmed.is_empty()
        && !is_a_list_marker(line)
        && heading_level(trimmed).is_none()
        && !trimmed.starts_with('|')
        && !is_a_delimiter(trimmed)
}

/// **A block delimiter** — the four AsciiDoc marks that open and close a block, and a delimiter is a mark and not
/// prose. `____` is the one the base model carries twice, for a quotation and for verse (`00389`), and reading it as
/// prose put **216** rows on the poetry book.
fn is_a_delimiter(line: &str) -> bool {
    matches!(line, "____" | "====" | "****" | "----")
}

/// **Whether a line carries a hard break**, the AsciiDoc mark that holds one line inside a paragraph.
fn held_apart(line: &str) -> bool {
    line.trim_end().ends_with('+')
}

fn leading_spaces(line: &str) -> usize {
    line.chars().take_while(|character| *character == ' ').count()
}

fn occurrences(text: &str, needle: &str) -> usize {
    text.matches(needle).count()
}

fn titles(text: &str) -> usize {
    text.lines().filter(|line| heading_level(line).is_some_and(|level| (1..=2).contains(&level))).count()
}

fn sub_titles(text: &str) -> usize {
    text.lines().filter(|line| heading_level(line).is_some_and(|level| level >= 3)).count()
}

fn headings(text: &str) -> usize {
    text.lines().filter(|line| heading_level(line).is_some()).count()
}

fn bold(text: &str) -> usize {
    text.lines().map(|line| marked(line, '*')).sum()
}

fn italics(text: &str) -> usize {
    text.lines().map(|line| marked(line, '_')).sum()
}

fn underline(text: &str) -> usize {
    occurrences(text, "[.underline]")
}

fn line_through(text: &str) -> usize {
    occurrences(text, "[.line-through]")
}

fn superscript(text: &str) -> usize {
    text.lines().map(|line| marked(line, '^')).sum()
}

fn bullets(text: &str) -> usize {
    text.lines().filter(|line| line.trim_start().starts_with("* ") || line.trim_start().starts_with("- ")).count()
}

fn numbered_points(text: &str) -> usize {
    text.lines().filter(|line| line.trim_start().starts_with(". ")).count()
}

fn symbols(text: &str) -> usize {
    text.chars().filter(|character| SYMBOLS.contains(character)).count()
}

fn question_marks(text: &str) -> usize {
    text.chars().filter(|character| *character == '?').count()
}

/// **The mathematics a text carries** — the AsciiDoc marks **and** the figures the page sets against each other.
///
/// **The marks alone read a physics book at zero**, measured: *Science of Everyday Things* carries **123** lines with a
/// raised or lowered figure and **78** with figures set against each other by `=`, and not one `stem:[`. The book writes
/// its mathematics as `_m_/_V_ = 10/0.91 = 11 g/cm^3^`, so reading only the marks reports an absence that is not one —
/// and the base model the reader chose carries no `stem:` either, so the detector was the outlier and not the book.
fn mathematics(text: &str) -> usize {
    let marks = MATHEMATICS_MARKS.iter().map(|mark| occurrences(text, mark)).sum::<usize>();

    marks + text.lines().filter(|line| carries_an_equation(line)).count()
}

/// **A line carrying an equation** — figures set against each other by `=`, a multiplication or division sign, or a
/// figure raised or lowered beside another. **A digit has to sit on both sides of the `=`**, because the book's own
/// cross references carry `source-page=3`, which the looser reading counted as **78** lines of the physics book.
fn carries_an_equation(line: &str) -> bool {
    let characters: Vec<char> = line.chars().collect();

    for (index, character) in characters.iter().enumerate() {
        if *character == '=' && figures_either_side(&characters, index) {
            return true;
        }
        if matches!(character, '×' | '÷') {
            return true;
        }
        if *character == '^' && characters.get(index + 1).is_some_and(|next| next.is_ascii_digit()) {
            return true;
        }
    }

    false
}

/// **Whether a digit sits on both sides of the mark at `index`**, past any spaces.
fn figures_either_side(characters: &[char], index: usize) -> bool {
    let before = index
        .checked_sub(1)
        .and_then(|previous| characters.get(previous))
        .copied()
        .filter(|character| !character.is_whitespace())
        .is_some_and(|character| character.is_ascii_digit());

    let after = characters
        .get(index + 1)
        .copied()
        .filter(|character| !character.is_whitespace())
        .is_some_and(|character| character.is_ascii_digit());

    before && after
}

fn line_breaks(text: &str) -> usize {
    text.lines().filter(|line| is_a_held_line(line)).count()
}

/// **A line the page holds apart, and the edition carries it.**
///
/// **The reader's item is *"new lines"*** (`CRUNCHER_REQUIREMENTS.txt` §4a), and the edition has three marks for it:
/// AsciiDoc's hard break (` +`), the line block (`00382`, `|` on every row the page sets apart) and the thematic
/// break. **The line block was missing and it was the largest of the three** — measured on *A Selection of Poetry by
/// Rumi*, where the cut writes **567** rows of it and the check still reported the element absent from all **19**
/// chapters, because the detector read only the hard break.
///
/// **The derived copy's own mark is counted too**, so the two editions cannot disagree: `chunk::lines::block` writes
/// two trailing spaces on every row but the last, which is the CommonMark hard break.
fn is_a_held_line(line: &str) -> bool {
    // **The trailing spaces are the mark and are not trimmed away** — measured: trimming first erased the derived
    // copy's own hard break and the element read **0** of it.
    line.ends_with("  ")
        || line.trim_end().ends_with(" +")
        || line.trim_start().starts_with('|')
        || matches!(line.trim(), "[%hardbreaks]" | "____")
}

/// **A block the page broke** — a line that does not end a sentence, followed by a line that opens lower-case. That is
/// the reader's item: *"a block of information inter-related so they have to stay together regardless if it spans
/// several columns or pages"*.
fn split_blocks(text: &str) -> usize {
    let carried: Vec<&str> = text.lines().map(str::trim_start).filter(|line| !line.is_empty()).collect();

    carried.windows(2).filter(|pair| ends_mid_sentence(pair[0]) && opens_lower_case(pair[1])).count()
}

fn ends_mid_sentence(line: &str) -> bool {
    matches!(line.chars().last(), Some(character) if !matches!(character, '.' | '!' | '?' | ':' | ';' | '"' | '”' | ')'))
}

fn opens_lower_case(line: &str) -> bool {
    matches!(line.chars().next(), Some(character) if character.is_lowercase())
}

fn indentation(text: &str) -> usize {
    text.lines()
        .filter(|line| leading_spaces(line) >= 2 && !is_a_list_marker(line))
        .count()
}

fn capitals(text: &str) -> usize {
    text.lines()
        .filter(|line| {
            let trimmed = line.trim();
            trimmed.split_whitespace().count() >= 2
                && trimmed.chars().any(|character| character.is_alphabetic())
                && trimmed.chars().filter(|character| character.is_alphabetic()).all(|character| character.is_uppercase())
        })
        .count()
}

fn links(text: &str) -> usize {
    LINK_MARKS.iter().map(|mark| occurrences(text, mark)).sum()
}

fn images(text: &str) -> usize {
    // `"image:"` covers the block form `"image::"` too, so one count reads both.
    occurrences(text, "image:")
}

fn captions(text: &str) -> usize {
    text.lines()
        .filter(|line| {
            let trimmed = line.trim_start();
            (trimmed.starts_with('.') && trimmed.chars().nth(1).is_some_and(|character| character.is_uppercase()))
                || line.contains("caption=")
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(check: &Check) -> Vec<&str> {
        check.defects.iter().map(|defect| defect.name.as_str()).collect()
    }

    #[test]
    fn the_lines_the_page_holds_apart_are_read_as_the_reader_s_own_item() {
        // **The three marks the edition writes**, measured on *A Selection of Poetry by Rumi* where the cut writes
        // 567 rows of the line block and the check reported the element absent from all 19 chapters.
        assert_eq!(line_breaks("|Lord, said David, since you do not need us,\n|why did you create these two worlds?"), 2);
        assert_eq!(line_breaks("a hard break +\n"), 1);
        assert_eq!(line_breaks("the derived copy's own hard break  \n"), 1);

        assert_eq!(line_breaks("a paragraph, held whole, with no break in it"), 0);
    }

    #[test]
    fn the_reference_is_the_same_inventory_taken_over_the_base_model() {
        let carried = reference("= Title\n\n*Bold* and _italic_ and [.underline]#underlined#.\n\n* a point\n");

        assert_eq!(carried.iter().find(|element| element.name == "bold").map(|element| element.lines), Some(1));
        assert_eq!(carried.iter().find(|element| element.name == "bullets").map(|element| element.lines), Some(1));
        assert_eq!(carried.iter().find(|element| element.name == "underline").map(|element| element.lines), Some(1));
    }

    #[test]
    fn an_element_the_base_model_carries_and_the_chapter_lacks_becomes_a_named_row() {
        let reference = reference("*Bold*\n");
        let judged = check(&reference, "chunks/00002_frame.adoc", "the mass is 5 kg.\n");

        assert_eq!(names(&judged), vec!["bold"], "the row names the defect and the chapter carries no count of it");
        assert_eq!(judged.defects[0].count, 0);
        assert_eq!(judged.defects[0].chapter, "chunks/00002_frame.adoc");
    }

    #[test]
    fn a_chapter_that_carries_everything_reports_no_defect() {
        let text = "= Title\n\n*Bold* and _italic_, both under [.line-through]#struck#.\n\n* a point\n. a numbered point\n";
        let judged = check(&reference(text), "chunks/00001_x.adoc", text);

        assert!(judged.defects.is_empty(), "nothing is missing, so there is no row: {:?}", names(&judged));
    }

    #[test]
    fn the_look_is_counted_and_sampled() {
        let looked = presentation("a line  with two spaces. \nsecond line\n");

        assert_eq!(looked.counts.get("double_space").copied(), Some(1));
        assert_eq!(looked.counts.get("trailing_whitespace").copied(), Some(1));
        assert_eq!(looked.samples.get("double_space").map(String::as_str), Some("a line  with two spaces. "));
        assert_eq!(looked.counts.get("tab").copied(), Some(0), "an absent class is reported at zero and not dropped");
    }

    #[test]
    fn a_page_that_broke_a_block_is_counted() {
        let broken = split_blocks("the theory holds that\nthe particles carry the charge.\n");

        assert_eq!(broken, 1, "a line ending mid-sentence followed by a lower-case line");
        assert_eq!(split_blocks("the theory holds.\nThe particles carry it.\n"), 0);
    }

    #[test]
    fn a_run_the_writer_has_held_apart_is_not_a_defect() {
        let held = presentation("one name, _Editor_ +\nnext name, _Specialist_\n");
        let unheld = presentation("one name, _Editor_\nnext name, _Specialist_\n");

        assert_eq!(held.counts.get("prose_run_unheld").copied(), Some(0), "the line before carries a hard break");
        assert_eq!(unheld.counts.get("prose_run_unheld").copied(), Some(1), "nothing holds the two apart");
    }

    #[test]
    fn the_marks_a_page_prints_are_read() {
        assert_eq!(bold("the *mass* is *five* kg."), 2);
        assert_eq!(bold("* a point"), 0, "a bullet is not a mark");
        assert_eq!(superscript("the kg/m^3^ figure"), 1);
        assert_eq!(capitals("INITIALS USED IN THIS VOLUME"), 1);
        assert_eq!(capitals("the mass is five kg"), 0);
    }

    #[test]
    fn a_figure_set_against_another_is_an_equation_and_a_page_reference_is_not() {
        assert!(carries_an_equation("the density is _m_/_V_ = 10/0.91 = 11 g/cm^3^"), "figures on both sides of the mark");
        assert!(!carries_an_equation("- xref:chapter-00002[Frame of Reference,source-page=3]"), "a page reference is not an equation");
        assert!(carries_an_equation("a raised figure g/cm^3^"), "a figure raised beside another");
        assert!(carries_an_equation("three times 4 × 2"), "a multiplication sign");
        assert!(!carries_an_equation("ordinary prose with no figures"), "no figures at all");
    }

    #[test]
    fn the_book_s_own_mathematics_is_counted_and_not_only_the_marks() {
        let marks = inventory("a literal block\n++++\n++++\n");
        let written = inventory("its volume must be measured in a liquid, _m_/_V_ = 10/0.91 = 11 g/cm^3^");

        let maths = |elements: &Vec<Element>| elements.iter().find(|element| element.name == "mathematics").map(|element| element.lines).unwrap_or(0);

        assert_eq!(maths(&marks), 2, "the two delimiters of a literal block");
        assert_eq!(maths(&written), 1, "the book's own written form, which the marks alone read at zero");
    }

    fn row(name: &str, count: usize) -> Defect {
        Defect { name: name.to_string(), chapter: "chunks/00001_x.adoc".to_string(), count, sample: String::new() }
    }

    /// **An absence the page does not carry is not a defect** (task `00380`). *A Selection of Poetry by Rumi* carries
    /// bold on **6 of 33** pages, so a chapter whose pages carry none reports no row and one whose pages do carries a
    /// row — and the two are different facts about the same book.
    #[test]
    fn an_absence_the_page_does_not_carry_leaves_no_row() {
        let side = crate::page_side::read(&[
            crate::page_side::fixture(&[("heavy", true, false)], 0, 0, &[]),
            crate::page_side::fixture(&[("plain", false, false)], 0, 0, &[]),
        ]);

        let (proved, unproven) = split(&[row("bold", 0)], &side, 2, 2);

        assert!(proved.is_empty(), "the second page prints no bold, so the absence is not a defect");
        assert!(unproven.is_empty(), "bold is answered, so it is settled and not held open");

        let (proved, _) = split(&[row("bold", 0)], &side, 1, 1);
        assert_eq!(proved.len(), 1, "the first page prints bold, so the absence is a defect");
    }

    /// **An element the contract carries no mark for stays visible** rather than leaving the count, because a chapter
    /// with no picture because the book has none and a chapter with none because a leg dropped one are different facts.
    #[test]
    fn an_absence_the_page_cannot_answer_is_held_open_and_not_counted() {
        let side = crate::page_side::read(&[crate::page_side::fixture(&[], 0, 0, &[])]);

        let (proved, unproven) = split(&[row("underline", 0), row("images", 0)], &side, 1, 1);

        assert_eq!(unproven.iter().map(|defect| defect.name.as_str()).collect::<Vec<_>>(), vec!["underline"]);
        assert!(proved.is_empty(), "images is answered and the page carries none, so it is settled");
    }

    /// **A row with a count above zero is always a defect**, because it is something the chapter carries and not an
    /// absence, and the presentation classes are the look and not the page's inventory.
    #[test]
    fn a_named_row_and_a_presentation_row_are_defects_whatever_the_page_carries() {
        let side = crate::page_side::read(&[crate::page_side::fixture(&[], 0, 0, &[])]);

        let (proved, unproven) = split(&[row("prose_run_unheld", 27), row("double_space", 3)], &side, 1, 1);

        assert_eq!(proved.len(), 2);
        assert!(unproven.is_empty());
    }

    /// **The verse block the writer holds apart is not an unheld run** (task `00389`). Measured on *A Selection of
    /// Poetry by Rumi*: **216** rows of `prose_run_unheld` over **7** chapters with the sample `____`, on a book
    /// whose verse had just been written correctly.
    #[test]
    fn the_lines_inside_a_delimited_block_are_held_by_the_delimiters() {
        let verse = "[verse, Psalm 23]\n____\nThe Lord is my shepherd;\nI shall not want.\n\nHe maketh me to lie down\n____\n";

        let looked = presentation(verse);

        assert_eq!(looked.counts.get("prose_run_unheld").copied(), Some(0), "the block holds its own lines apart");

        let unheld = presentation("The Lord is my shepherd;\nI shall not want.\n");

        assert_eq!(unheld.counts.get("prose_run_unheld").copied(), Some(1), "the same two lines with no block around them");
    }

    #[test]
    fn a_delimiter_is_a_mark_and_not_prose() {
        assert!(is_a_delimiter("____"));
        assert!(is_a_delimiter("===="));
        assert!(!is_a_delimiter("the Lord is my shepherd;"));
        assert!(!is_prose("____"), "a delimiter is not a prose line");
    }
}
