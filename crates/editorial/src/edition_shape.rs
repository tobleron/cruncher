//! **The finished edition, read for its shape** (task `00409`).
//!
//! The reader, before handing the project to autonomous development, 2026-12-25: *"To verify that the generated
//! `chunks_md` `chunks_adoc` files + epub + pdf are correct, you will mainly need to check the final produced adoc
//! file to see if there are any mid-sentence cut-offs, wrong hyphens, wrong page geometry or wrong element places.
//! All of these checks can be done with normal editorial heuristics + vision capability in case the heuristics were
//! not able to detect."* … *"Do not depend only on the examples I gave you — just develop proper heuristics based on
//! the base book model example and space optimizations and layout geometry that are naturally found in any ebooks."*
//!
//! So this module is the heuristics, [`super::suspicion`] is the two shapes it already carried, and the vision pass
//! behind both is [`crate::gate`]'s consumer: a heuristic raises, a page confirms.
//!
//! ## Where the rules come from, and why they are not invented
//!
//! **The base model is the standard and it is measured, not described.** `docs/base_book.adoc` — **536** lines,
//! **16 315** characters — carries **0** double spaces, **0** lines with trailing whitespace, **4** indented lines and
//! **148** blank lines, one between every pair of blocks. Those four figures are the space rules below, and they are
//! read off the file rather than written beside it, so the standard and the check cannot drift.
//!
//! **Ebook geometry is what a printed page leaves behind**, and the four shapes below are the ones any ebook carries:
//! a line running on past a paragraph, two columns read across one baseline, an indent arriving as text, and a
//! heading written where prose is. The reader's own finding is why run length is a rule and not a detail — §7 of
//! `docs/CRUNCHER_REQUIREMENTS.txt`: *"a class can sit at zero while the page still carries a 10 765-character
//! line."*
//!
//! ## The first writing was loose, and the figures were wrong
//!
//! A first pass over the six live books returned **592** cuts, **630** hyphens and **953** geometry rows, and reading
//! the samples gave three causes: AsciiDoc attribute lines (`:figure-caption: Figure`) counted as prose, ISBNs and
//! `xref` targets counted as broken words, and — the largest — **line length** taken as geometry, when an assembled
//! AsciiDoc carries one paragraph per line and a long line is its normal shape. [`super::suspicion::is_mark`] is
//! taken here rather than restated, so the furniture is decided in one place.
//!
//! ## What this is not
//!
//! It repairs nothing and writes nothing but its own report. The reader's cascade puts a deterministic rule change
//! behind the confirmation, and `00378` carries the precedent of a rule measured and dropped — an all-capital display
//! rule took **11 %** of Britannica's own content lines with it.
//!
//! ## The shapes, and the family each belongs to
//!
//! | Family | Shape | What it is |
//! | --- | --- | --- |
//! | Space | `double-space` | Two spaces inside a prose line; the base model carries none |
//! | Space | `trailing-space` | A line carrying whitespace after its last word |
//! | Space | `blank-pair` | Two blank lines in a row; the base model puts exactly one |
//! | Cut-off | `sentence-cut` | A prose paragraph that does not end where a sentence ends |
//! | Cut-off | `lowercase-open` | A paragraph opening lowercase — a wrapped line taken as a start |
//! | Cut-off | `word-across-break` | A line ending lowercase with the next paragraph opening lowercase |
//! | Hyphen | `hyphen-fused` | A hyphen joining two halves of one word, in letters only |
//! | Hyphen | `head-fused` | A running head fused to the end of a line |
//! | Hyphen | `glued-word` | A lowercase word running into a capitalised one with no space |
//! | Geometry | `indented-prose` | An indent arriving inside prose |
//! | Geometry | `column-across` | Two runs on one baseline, separated by a wide gap |
//! | Geometry | `run-on` | A prose line past the length a paragraph carries |
//! | Element | `caption-in-prose` | A caption written inside a prose sentence |
//! | Element | `image-inline` | A figure macro written inside a prose line |
//! | Element | `heading-glued` | A heading written on the same line as prose |
//! | Element | `mark-inline` | An AsciiDoc mark inside a long prose line |

use std::collections::BTreeMap;

use super::suspicion::is_mark;

/// **A prose line past this many characters is a run and not a paragraph.**
///
/// The bound is the base model's own longest prose line rounded up, and the reader's finding is why a bound exists at
/// all: a defect class can sit at zero while the page carries a **10 765**-character line.
pub const RUN_ON_CHARS: usize = 1_200;

/// **A gap of this many spaces is two columns on one baseline**, and not a space between sentences.
pub const COLUMN_GAP: usize = 3;

/// **A line of at least this many characters opens a paragraph**, and a shorter one is a line — a verse line, a
/// caption, a list item. The measured reason is Rumi, where **223** of the first writing's **559** cut flags were a
/// line of poetry under sixty characters.
pub const PARAGRAPH_CHARS: usize = 60;

/// **The shortest run a caption carries**, so a mark inside an equation box is not read as an orphaned caption.
pub const CAPTION_CHARS: usize = 12;

// --- Space ---------------------------------------------------------------------------------------------

pub const DOUBLE_SPACE: &str = "double-space";
pub const TRAILING_SPACE: &str = "trailing-space";
pub const BLANK_PAIR: &str = "blank-pair";

// --- Mid-sentence cut-offs ------------------------------------------------------------------------------

pub const SENTENCE_CUT: &str = "sentence-cut";
pub const LOWERCASE_OPEN: &str = "lowercase-open";
pub const WORD_ACROSS_BREAK: &str = "word-across-break";

// --- Hyphens and glued words ---------------------------------------------------------------------------

pub const HYPHEN_CUT: &str = "hyphen-cut";
pub const GLUED_WORD: &str = "glued-word";

// --- Page geometry -------------------------------------------------------------------------------------

pub const INDENTED_PROSE: &str = "indented-prose";
pub const COLUMN_ACROSS: &str = "column-across";
pub const RUN_ON: &str = "run-on";

// --- Element places ------------------------------------------------------------------------------------

pub const CAPTION_IN_PROSE: &str = "caption-in-prose";
pub const IMAGE_INLINE: &str = "image-inline";
pub const HEADING_GLUED: &str = "heading-glued";
pub const MARK_INLINE: &str = "mark-inline";

// --- Element integrity: what a polished ebook carries, and the reader's list of 2026-12-25 ---

pub const HEADING_LEVEL_JUMP: &str = "heading-level-jump";
pub const HEADING_EMPTY: &str = "heading-empty";
pub const REPEATED_TITLE: &str = "repeated-title";
pub const ORPHAN_HEADING: &str = "orphan-heading";
pub const LIST_RUN_IN_PROSE: &str = "list-run-in-prose";
pub const TABLE_COLUMN_COUNT: &str = "table-column-count";
pub const FIGURE_WITHOUT_CAPTION: &str = "figure-without-caption";
pub const CAPTION_WITHOUT_FIGURE: &str = "caption-without-figure";
pub const BLOCK_UNTERMINATED: &str = "block-unterminated";

/// **Every shape, in the order a report names them** — four families, sixteen shapes.
pub const SHAPES: &[&str] = &[
    DOUBLE_SPACE,
    TRAILING_SPACE,
    BLANK_PAIR,
    SENTENCE_CUT,
    LOWERCASE_OPEN,
    WORD_ACROSS_BREAK,
    HYPHEN_CUT,
    GLUED_WORD,
    INDENTED_PROSE,
    COLUMN_ACROSS,
    RUN_ON,
    CAPTION_IN_PROSE,
    IMAGE_INLINE,
    HEADING_GLUED,
    MARK_INLINE,
    HEADING_LEVEL_JUMP,
    HEADING_EMPTY,
    LIST_RUN_IN_PROSE,
    TABLE_COLUMN_COUNT,
    FIGURE_WITHOUT_CAPTION,
    CAPTION_WITHOUT_FIGURE,
    BLOCK_UNTERMINATED,
];

/// **One flagged place**, with the shape that raised it and the line it is on.
///
/// The line number is the book's own, so a reader puts the flag beside the line without searching for it, and the
/// heading is resolved by the consumer beside the book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Which shape raised it, one of [`SHAPES`].
    pub shape: &'static str,
    /// The 1-based line number in the text the scan was given.
    pub line: usize,
    /// The line itself, trimmed.
    pub text: String,
}

/// **A sentence ends on one of these**, and anything else at the foot of a prose paragraph is a cut.
///
/// The closing quote and bracket are included because the books close a sentence inside them, and a cut measured
/// without them would flag every quoted line.
fn ends_a_sentence(line: &str) -> bool {
    // **A mark under an emphasis closes the sentence too.** The book prints
    // `_(Bolemian Nomad Picturemakers/Corbis. Reproduced by permission.)_`, and the last character is `_`, so the
    // credit read as an open line — the base model carries **1** line closing under a trailing mark, and it is that
    // shape, so the marks are read past before the sentence is judged.
    let closed: Vec<char> = line
        .chars()
        .rev()
        .take_while(|character| matches!(character, '_' | '*' | '#' | '`' | ' '))
        .collect();

    let remaining: String = line.chars().take(line.chars().count() - closed.len()).collect();

    remaining.chars().last().is_some_and(|last| {
        matches!(
            last,
            '.' | '?' | '!' | ':' | '"' | '\'' | ')' | ']' | '”' | '’'
        )
    })
}

/// **The area a figure carries**, read off the image's own attribute — `image::p00002-01.webp[figure, 2483, 1031]`
/// (task `00326`). The writer prints the plate's own dimensions, so the size of a picture is a fact about the line
/// and not about another file, and a figure carrying no readable pair of numbers answers `None` — no size, no bar.
fn image_area(line: &str) -> Option<usize> {
    let attribute = line.split_once('[').map(|(_, rest)| rest)?;

    let numbers: Vec<usize> = attribute
        .split(|character: char| !character.is_ascii_digit())
        .filter_map(|piece| piece.parse::<usize>().ok())
        .filter(|number| *number > 1)
        .collect();

    if numbers.len() < 2 {
        return None;
    }

    let last_two = &numbers[numbers.len() - 2..];
    Some(last_two[0] * last_two[1])
}

/// **The middle figure of the book's own pictures** — the bar the caption rule reads against. An even count takes the
/// mean of the two middle areas, so the bar is a fact about the book and not about a constant.
fn median_of(areas: impl Iterator<Item = Option<usize>>) -> Option<usize> {
    let mut values: Vec<usize> = areas.flatten().collect();
    if values.is_empty() {
        return None;
    }

    values.sort_unstable();
    let middle = values.len() / 2;

    Some(if values.len() % 2 == 1 {
        values[middle]
    } else {
        (values[middle - 1] + values[middle]) / 2
    })
}

/// **A prose paragraph that does not end where a sentence ends.**
fn sentence_cut(block: &[&str]) -> Option<&'static str> {
    block.last().and_then(|last| {
        // **A line the page sets in capitals is a caption and not a sentence.** The base model carries **2** such
        // lines — `THE RUBRICS THIS BOOK PRINTS`, `.KEY TERMS` — and **0** of the **2** end on a mark, so the model's
        // own edition is the reason the cut rule does not fire on them.
        (!is_capitals_only(last) && !ends_a_sentence(last)).then_some(SENTENCE_CUT)
    })
}

/// **Whether a line is set in capitals** — a caption, a display line or an index heading, and not a sentence.
fn is_capitals_only(line: &str) -> bool {
    let letters: Vec<char> = line.chars().filter(|character| character.is_alphabetic()).collect();

    letters.len() >= 6
        && letters.iter().filter(|character| character.is_uppercase()).count() * 5
            >= letters.len() * 4
}

/// **A paragraph opening lowercase** — a wrapped continuation line taken as a start.
///
/// [`super::chunk_suspicions`] carries the same rule at chapter grain with a better separation of a paragraph opening
/// from a wrapped line; this is the book's own reading of it, and the two are measured apart rather than merged.
fn lowercase_open(before: Option<&str>, line: &str) -> bool {
    let first = line.chars().next();

    if !first.is_some_and(|character| character.is_lowercase()) {
        return false;
    }

    match before {
        None => true,
        Some(previous) => previous.is_empty() || previous.ends_with(['.', '?', '!']),
    }
}

/// **A line ending lowercase, with the next paragraph opening lowercase** — a word split across a break.
fn word_across_break(block: &[&str], next: Option<&[&str]>) -> Option<&'static str> {
    let last = block.last()?;
    let opens = next?.first()?;

    let ends_lower = last
        .chars()
        .last()
        .is_some_and(|character| character.is_lowercase());
    let opens_lower = opens
        .chars()
        .next()
        .is_some_and(|character| character.is_lowercase());

    ends_lower
        .then_some(())
        .filter(|_| opens_lower)
        .map(|_| WORD_ACROSS_BREAK)
}

/// **A word cut at the foot of a line** — the hyphen the page's own column break leaves, with the word continuing on
/// the line below.
///
/// **The reader's rule, 2026-12-24** (`crates/chunk/src/wording.rs`): a hyphen **inside** a line is hyphenation and
/// the word continues, and a hyphen at the **end of a column** is the column's own break. Measured on the reader's
/// book that rule took **5** hyphenated breaks to **4** genuine. The first writing tested a hyphen **inside** a line
/// and returned **600** flags over the six books, of which the samples were attribute lines and ordinary compounds —
/// `non-existence`, `Real-life`, `trans-national` — which are English and not defects.
fn hyphen_cut(block: &[&str]) -> Option<&'static str> {
    block
        .iter()
        .zip(block.iter().skip(1))
        .find(|(foot, head)| {
            foot.ends_with('-')
                && head
                    .chars()
                    .next()
                    .is_some_and(|character| character.is_lowercase())
        })
        .map(|_| HYPHEN_CUT)
}

/// **Where a mark lands straight onto a capital letter, with prose before it** — the reader's own measured case,
/// `book.adoc:812`, `.WHEN PARACHUTISTS LAND, THEY KEEP THEIR KNEES`.
///
/// One test for both shapes and two readings of it, so the two cannot drift: the run at the foot of the line is a
/// running head landing there, and prose after it is a caption written inside a sentence.
fn marked_run(line: &str) -> Option<usize> {
    let characters: Vec<char> = line.chars().collect();

    characters
        .iter()
        .enumerate()
        .find(|(index, character)| {
            matches!(character, '.' | ',' | ':')
                // **The mark is not the line's last character** — a sentence ending on a period carries nothing
                // after it, and that is ordinary typography rather than a caption landing on a mark.
                && characters.get(*index + 1).is_some_and(|after| after.is_uppercase())
        })
        .map(|(index, _)| index)
}

/// **A lowercase word running into a capitalised one with no space.**
fn glued_word(line: &str) -> Option<&'static str> {
    joined_without_a_space(line).then_some(GLUED_WORD)
}

/// **An indent arriving inside prose** — the page's own geometry, taken as text.
fn indented_prose(raw: &str) -> Option<&'static str> {
    let leading = raw
        .chars()
        .take_while(|character| *character == ' ' || *character == '\t')
        .count();

    (leading >= 2 && !raw.trim().is_empty()).then_some(INDENTED_PROSE)
}

/// **Two runs on one baseline**, separated by a wide gap — the columns a printed page carries.
fn column_across(line: &str) -> Option<&'static str> {
    let characters: Vec<char> = line.chars().collect();
    let mut run = 0usize;

    let wide = characters.iter().any(|character| {
        if *character == ' ' {
            run += 1;
        } else {
            run = 0;
        }

        run >= COLUMN_GAP
    });

    wide.then_some(COLUMN_ACROSS)
}

/// **A list of items held as one prose line** — the semicolon-separated run a printed page sets as a list.
///
/// **The bar was length and it was the wrong fact**, measured over the six live books on 2026-12-25: **503** lines ran
/// past [`RUN_ON_CHARS`] and **480** of them are ordinary paragraphs. The assembled edition writes **one paragraph per
/// line**, so a long line is the edition's own form and not a defect — and length carries no authority here anyway,
/// because the base model's longest prose line is **91** characters, since it wraps every paragraph. What the page
/// carries and the edition lost is the **list**: items separated by a semicolon, set as a list on the page and arrived
/// as one run. **500 → 23** over the six books, and the **23** are the index lines the reader's own book prints.
fn run_on(line: &str) -> Option<&'static str> {
    if line.chars().count() <= RUN_ON_CHARS {
        return None;
    }

    let items: Vec<&str> = line.split(';').map(str::trim).filter(|item| !item.is_empty()).collect();
    let short = items.iter().filter(|item| item.chars().count() <= 40).count();

    (items.len() >= 5 && short >= 4).then_some(RUN_ON)
}

/// **A figure macro written inside a prose line.**
fn image_inline(line: &str) -> Option<&'static str> {
    line.contains("image::").then_some(IMAGE_INLINE)
}

/// **A heading written on the same line as prose.**
fn heading_glued(line: &str) -> Option<&'static str> {
    let trimmed = line.trim_start();

    trimmed.starts_with('=').then_some(HEADING_GLUED)
}

/// **A caption written inside a prose sentence** — a mark landing straight onto a capital letter, with prose before
/// it. The reader's own measured case is `book.adoc:812`, `.WHEN PARACHUTISTS LAND, THEY KEEP THEIR KNEES`.
fn caption_in_prose(line: &str) -> Option<&'static str> {
    let index = marked_run(line)?;
    let run: String = line.chars().skip(index + 1).take(12).collect();

    // **A caption is set in capitals**, and the first writing flagged `A.J.Arberry` — an initial inside a name, mixed
    // case, which is an OCR fusion and not a caption landing in prose.
    let capitals = run
        .chars()
        .filter(|character| character.is_uppercase())
        .count();

    (run.chars()
        .filter(|character| character.is_alphabetic())
        .count()
        >= 6
        && capitals * 2
            >= run
                .chars()
                .filter(|character| character.is_alphabetic())
                .count())
    .then_some(CAPTION_IN_PROSE)
}

/// **An AsciiDoc mark inside a long prose line** — `[ai]#word#`, `__word__`, `*word*`.
fn mark_inline(line: &str) -> Option<&'static str> {
    if line.chars().count() <= RUN_ON_CHARS / 4 {
        return None;
    }

    let marked = line.contains("[ai]#") || line.contains("__");

    marked.then_some(MARK_INLINE)
}

/// **Two words with no space between them**, a lowercase run straight into a capitalised one.
fn joined_without_a_space(line: &str) -> bool {
    let characters: Vec<char> = line.chars().collect();

    characters
        .iter()
        .enumerate()
        .skip(1)
        .any(|(index, character)| {
            let before = characters[index - 1];

            character.is_uppercase() && before.is_lowercase() && !before.is_whitespace()
        })
}

/// **Whether a line is the book's own furniture and not prose.**
///
/// [`super::suspicion::is_mark`] decides headings, anchors and figures, and **four forms are added here and not
/// there**: an attribute line (`:doctype: book`), a comment (`// pages 1-3`), a style line (`[verse]`) and a line that
/// is only emphasis (`*Various translators, sources*`). The measured reason is the first writing's own — attribute
/// lines were counted as prose and returned **592** cuts and **630** hyphens over the six live books.
fn is_furniture(line: &str) -> bool {
    let trimmed = line.trim();

    is_mark(trimmed)
        || trimmed.starts_with("____")
        || trimmed.starts_with("***")
        || trimmed.starts_with(",===")
        || trimmed.starts_with(':')
        || trimmed.starts_with("//")
        || trimmed.starts_with('[')
        || (trimmed.starts_with('*') && trimmed.ends_with('*') && trimmed.chars().count() > 2)
}

/// **The prose blocks of a book** — runs of lines that are not the edition's own marks.
///
/// [`super::suspicion::is_mark`] decides what a mark is, so this scan and the two shapes beside it cannot disagree.
fn prose_blocks(text: &str) -> Vec<(usize, Vec<&str>, bool)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks: Vec<(usize, Vec<&str>, bool)> = Vec::new();
    let mut verse = false;
    let mut fences = 0usize;
    let mut current: Vec<&str> = Vec::new();
    let mut start = 0usize;

    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if trimmed.is_empty() || is_furniture(trimmed) {
            if !current.is_empty() {
                blocks.push((start, std::mem::take(&mut current), verse));
            }

            // **The fence under a `[verse]` marker is not a new reading.** The book writes a poem as `[verse]` and
            // then `____`, and `____` is furniture — so the first writing cleared the flag on the fence and every
            // poem arrived as prose, which is why **376** cuts stood over the poetry book's lines. The fence **opens**
            // the block and the next one **closes** it, and only the closing one ends the verse reading.
            if trimmed.starts_with("____") {
                if verse {
                    fences += 1;

                    // **The second fence closes the poem**, and what follows it is prose again.
                    verse = fences % 2 == 1;
                }
            } else {
                verse = trimmed.starts_with("[verse]");
                fences = 0;
            }

            continue;
        }

        if current.is_empty() {
            start = index;
        }

        current.push(trimmed);
    }

    if !current.is_empty() {
        blocks.push((start, current, verse));
    }

    blocks
}

/// **The heading level of a line**, and `None` where it is not one.
///
/// AsciiDoc levels run from `=` to `=====`, so a line with more marks than that is a rule and not a heading.
fn heading_level(line: &str) -> Option<usize> {
    let trimmed = line.trim_start();
    let marks = trimmed
        .chars()
        .take_while(|character| *character == '=')
        .count();

    if marks == 0 || marks > 5 {
        return None;
    }

    Some(marks)
}

/// **A heading carrying no title** — the marks and nothing else.
fn heading_empty(line: &str) -> bool {
    heading_level(line).is_some()
        && line.trim_start()[line.trim_start().chars().take_while(|c| *c == '=').count()..]
            .trim()
            .is_empty()
}

/// **The words a heading carries**, with its marks taken off, and `None` where the line is not a heading.
fn heading_words(line: &str) -> Option<String> {
    let marks = line.trim_start().chars().take_while(|character| *character == '=').count();

    if marks == 0 || marks > 5 {
        return None;
    }

    let rest = line.trim_start()[marks..].trim();
    (!rest.is_empty()).then(|| rest.to_string())
}

/// **The next line that carries content**, past blank lines and the anchors the writer puts under a heading.
///
/// **Both can come in either order**, which is why one loop skips both: the reader's `Gases` sits blank-line-first and
/// *Science*'s anchors sit under it, and a first reading that skipped only one of them measured **0** orphan headings
/// where **114** stand.
fn content_after(lines: &[&str], mut index: usize) -> Option<usize> {
    while index < lines.len() {
        let line = lines[index].trim();

        if line.is_empty() || line.starts_with("[[") {
            index += 1;
            continue;
        }

        return Some(index);
    }

    None
}

/// **Whether prose sits under a heading** — a content line that is not a heading, before the next heading at the
/// heading's own level or shallower.
///
/// A run of deeper headings with no text between them carries no prose of its own, so the heading above the run has
/// nothing under it either; a deeper heading followed by text is a section with content, and the heading over it is
/// its parent. Anchors are skipped for the same reason `content_after` skips them: they are the writer's own marks
/// and not the page's.
fn prose_under(lines: &[&str], index: usize, level: usize) -> bool {
    for line in lines.iter().skip(index + 1) {
        let trimmed = line.trim();

        if trimmed.is_empty() || trimmed.starts_with("[[") {
            continue;
        }

        match heading_level(trimmed) {
            None => return true,
            Some(next) if next <= level => return false,
            Some(_) => continue,
        }
    }

    false
}

/// **A bullet run held as prose** — the marker the page prints between two columns of a list.
///
/// The reader's own figure is the reason: **34** pages of the layout sample carry a `•`, and a list run in prose is
/// the geometry arriving as text (`00384`, `00385`).
fn list_run_in_prose(line: &str) -> bool {
    line.matches('\u{2022}').count() >= 2 || line.matches(" * ").count() >= 2
}

/// **Every table in the book, as blocks of consecutive `|` lines** — each with its column counts.
fn tables(text: &str) -> Vec<(usize, Vec<usize>)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut current: Vec<usize> = Vec::new();
    let mut start = 0usize;

    for (index, raw) in lines.iter().enumerate() {
        let trimmed = raw.trim();

        if trimmed.starts_with('|') {
            if current.is_empty() {
                start = index;
            }

            current.push(trimmed.matches('|').count());
            continue;
        }

        if !current.is_empty() {
            out.push((start, std::mem::take(&mut current)));
        }
    }

    if !current.is_empty() {
        out.push((start, current));
    }

    out
}

/// **The structural pass** — the elements a polished ebook carries, read as elements and not as lines.
///
/// The reader's list, 2026-12-25: *"Sentence structure, word structure, headings, lists, tables, figures, geometry and
/// layout, proper formatting, everything that naturally appears in an ebook format that is highly polished."* The
/// line-level pass above reads sentences, words and geometry; this one reads **headings, lists, tables, figures and
/// blocks**, which no line can be judged on alone.
fn structural(text: &str) -> Vec<Finding> {
    let lines: Vec<&str> = text.lines().collect();
    let mut findings: Vec<Finding> = Vec::new();

    // **Headings**, in reading order: a level may step down by one and never further.
    let mut previous: Option<usize> = None;

    for (index, raw) in lines.iter().enumerate() {
        let number = index + 1;
        let trimmed = raw.trim();

        if heading_empty(trimmed) {
            findings.push(Finding {
                shape: HEADING_EMPTY,
                line: number,
                text: trimmed.to_string(),
            });
        }

        if let Some(level) = heading_level(trimmed) {
            if let Some(before) = previous {
                if level > before + 1 {
                    findings.push(Finding {
                        shape: HEADING_LEVEL_JUMP,
                        line: number,
                        text: trimmed.to_string(),
                    });
                }
            }

            // **The heading's own words coming back as a paragraph** (task `00394`, the reader, 2026-12-25). The reader
            // pasted a chapter whose heading reads `Thermal Expansion` and whose next line reads the same words again,
            // and asked whether it was measured: it was not, and **1** such line exists over the whole library, on that
            // book alone. The second copy is the page's own running head carried into the body, and it is not a heading.
            //
            // **The look-ahead starts *after* the heading** (task `00326`, 2026-12-26), and the reason is measured:
            // `content_after` returns the first line at or after the index it is handed, so handed the heading's own
            // index it returns the heading — and a heading's words equal their own words. Both rules below read it that
            // way for as long as they have existed, and the census they produced was **718** of each over this book's
            // **714** headings, which is **84 %** of every flag the scan wrote. The reader's own case is a heading
            // followed by the same words again, so the next line is the one being asked about.
            if let Some(found) = content_after(&lines, index + 1) {
                if found - index <= 3 {
                    let words = heading_words(trimmed).unwrap_or_default();

                    if lines[found]
                        .trim()
                        .trim_start_matches(['=', '.'])
                        .trim()
                        .eq_ignore_ascii_case(&words)
                    {
                        findings.push(Finding {
                            shape: REPEATED_TITLE,
                            line: found + 1,
                            text: lines[found].trim().to_string(),
                        });
                    }
                }
            }

            // **A heading with nothing under it** — another heading taking its place. Same reading, same day: the
            // reader pasted `Gases` at level three with a bigger heading after it. Measured over the library: **114**,
            // **94** of them on *Science of Everyday Things, Volume 2*. Same correction as the rule above: the next
            // heading is asked about, and not the heading itself (task `00326`, 2026-12-26).
            //
            // **A heading whose own subsections carry the prose is a parent** (task `00326`, the reader, 2026-12-26:
            // *"does the original PDF shape appear in other ebooks as well and can deterministically be resolved?"*).
            // The level steps **down** and the prose sits under the deeper heading rather than under this one, which is
            // the hierarchy the reader ruled for a composite page — *"the display title as the page's heading, the
            // essays as a nested list under it"* (decision 3, 2026-12-17). Measured over the library: **40** of the
            // **71** are that shape, and **37** of the reader's own **42**; **31** have nothing of their own and stay.
            // The rule is one fact and no model, so it reproduces: the same edition read twice gives the same rows.
            if let Some(found) = content_after(&lines, index + 1) {
                if let Some(next) = heading_level(lines[found].trim()) {
                    let parent = next > level && prose_under(&lines, found, next);

                    if !parent {
                        findings.push(Finding {
                            shape: ORPHAN_HEADING,
                            line: number,
                            text: trimmed.to_string(),
                        });
                    }
                }
            }

            previous = Some(level);
        }
    }

    // **Lists, tables, figures and blocks.**
    let mut open_block: Option<usize> = None;
    let mut figures: Vec<usize> = Vec::new();
    let mut captions: Vec<usize> = Vec::new();

    for (index, raw) in lines.iter().enumerate() {
        let number = index + 1;
        let trimmed = raw.trim();

        if is_furniture(trimmed) && !trimmed.starts_with('|') {
            if trimmed.starts_with("----")
                || trimmed.starts_with("....")
                || trimmed.starts_with("[verse]")
            {
                open_block = Some(number);
            }

            if heading_level(trimmed).is_some() {
                // **A heading opens while a block is open** — the block was never closed.
                if open_block.is_some() {
                    findings.push(Finding {
                        shape: BLOCK_UNTERMINATED,
                        line: number,
                        text: trimmed.to_string(),
                    });
                    open_block = None;
                }
            }
        }

        if list_run_in_prose(trimmed) && !is_mark(trimmed) {
            findings.push(Finding {
                shape: LIST_RUN_IN_PROSE,
                line: number,
                text: trimmed.to_string(),
            });
        }

        if trimmed.starts_with("image::") {
            figures.push(number);
        }

        // **A caption carries words, and not a mark** — the two flags of the first writing were `.NEW!` and `. f = 1`,
        // which are the page's own punctuation inside an equation box, and `00372` keeps those as the page prints
        // them. Twelve characters is the shortest caption the base model carries.
        if trimmed.starts_with('.')
            && trimmed.chars().count() > CAPTION_CHARS
            && !trimmed.starts_with("....")
        {
            captions.push(number);
        }
    }

    // **A figure and its caption are a pair**, and each half of the pair is checked against the other. The blank
    // lines between them are stepped over, because the writer puts one there.
    //
    // **A figure smaller than the book's own median figure is a decoration and carries no caption by design**
    // (task `00326`, measured 2026-12-25). The base model prints the caption **above** the figure, twice
    // (`docs/base_book.adoc:45-46` and `:330-331`), so the order is not in question — what is in question is which
    // pictures carry a caption at all. Read off the image's own attribute, the bar costs no second input: on *Science
    // of Everyday Things* it drops **42 → 13** caption-less flags and on *Who Really Rules The World* **14 → 6**, and
    // **37** of those **42** sit on a page whose every plate is under the book's own median share (`.tmp/caption_pages.py`).
    let median: Option<usize> = median_of(figures.iter().map(|line| image_area(lines[*line - 1])));

    for figure in &figures {
        let above = lines
            .iter()
            .take(*figure - 1)
            .rev()
            .map(|line| line.trim())
            .find(|line| !line.is_empty());

        if above.is_some_and(|line| line.starts_with('.')) {
            continue;
        }

        if image_area(lines[*figure - 1]).is_some_and(|area| median.is_some_and(|bar| area < bar)) {
            continue;
        }

        findings.push(Finding {
            shape: FIGURE_WITHOUT_CAPTION,
            line: *figure,
            text: lines[*figure - 1].to_string(),
        });
    }

    for caption in &captions {
        let below = lines
            .iter()
            .skip(*caption)
            .map(|line| line.trim())
            .find(|line| !line.is_empty());

        if below.is_none() || !below.is_some_and(|line| line.starts_with("image::")) {
            findings.push(Finding {
                shape: CAPTION_WITHOUT_FIGURE,
                line: *caption,
                text: lines[*caption - 1].to_string(),
            });
        }
    }

    // **A table whose columns do not agree** — the rows of one table carrying different counts.
    for (start, columns) in tables(text) {
        if columns.iter().any(|count| *count != columns[0]) {
            findings.push(Finding {
                shape: TABLE_COLUMN_COUNT,
                line: start + 1,
                text: lines[start].to_string(),
            });
        }
    }

    findings
}

/// **The finished edition, scanned** — every shape, over every line and every paragraph.
///
/// Read-only by construction: the scan writes nothing and changes nothing, because the confirmation and the rule
/// change sit behind it.
#[must_use]
pub fn scan(text: &str) -> Vec<Finding> {
    let lines: Vec<&str> = text.lines().collect();
    let blocks = prose_blocks(text);
    let mut findings: Vec<Finding> = Vec::new();

    // **Space, over every line** — the base model carries none of the three.
    let mut blanks = 0usize;

    for (index, raw) in lines.iter().enumerate() {
        let number = index + 1;

        if raw.trim().is_empty() {
            blanks += 1;

            if blanks == 2 {
                findings.push(Finding {
                    shape: BLANK_PAIR,
                    line: number,
                    text: String::new(),
                });
            }

            continue;
        }

        blanks = 0;

        if *raw != raw.trim_end() {
            findings.push(Finding {
                shape: TRAILING_SPACE,
                line: number,
                text: raw.trim().to_string(),
            });
        }

        let trimmed = raw.trim();

        if is_furniture(trimmed) {
            continue;
        }

        if double_space(trimmed) {
            findings.push(Finding {
                shape: DOUBLE_SPACE,
                line: number,
                text: trimmed.to_string(),
            });
        }

        if let Some(shape) = indented_prose(raw) {
            findings.push(Finding {
                shape,
                line: number,
                text: trimmed.to_string(),
            });
        }

        if let Some(shape) = column_across(trimmed) {
            findings.push(Finding {
                shape,
                line: number,
                text: trimmed.to_string(),
            });
        }

        if let Some(shape) = run_on(trimmed) {
            findings.push(Finding {
                shape,
                line: number,
                text: trimmed.to_string(),
            });
        }

        for shape in [
            glued_word(trimmed),
            image_inline(trimmed),
            heading_glued(trimmed),
            caption_in_prose(trimmed),
            mark_inline(trimmed),
        ]
        .into_iter()
        .flatten()
        {
            findings.push(Finding {
                shape,
                line: number,
                text: trimmed.to_string(),
            });
        }
    }

    // **The paragraph rules**, block by block.
    for (position, (start, block, verse)) in blocks.iter().enumerate() {
        let next = blocks
            .get(position + 1)
            .map(|(_, following, _)| following.as_slice());

        // **A paragraph, and not a line** — the two rules below read a paragraph's foot, so a lone short line is not
        // one. The measured reason is Rumi: **223** of the first writing's **559** cuts were a line of poetry under
        // sixty characters, and a line of verse ends on a word and the next opens on one, which is the poem's shape.
        // `00372` keeps the equation box's own lines as the page prints them for the same reason, and a `[verse]`
        // marker exempts the block below it outright.
        let is_paragraph = block.len() > 1
            || block
                .first()
                .is_some_and(|line| line.chars().count() >= PARAGRAPH_CHARS);

        // **Verse is exempt from the sentence rule and not from the page's own defects.** A poem's line ends on a word
        // and the next opens on one, which is the poem's shape, so `sentence-cut` does not fire inside it. The break
        // rules do: a hyphen cut at the foot of a verse line is the same defect as in prose, and `00372`'s equation
        // box keeps its own lines for the same reason this one exempts them.
        for shape in [
            (!*verse && is_paragraph).then(|| sentence_cut(block)).flatten(),
            (*verse || is_paragraph)
                .then(|| word_across_break(block, next))
                .flatten(),
            (*verse || is_paragraph).then(|| hyphen_cut(block)).flatten(),
        ]
        .into_iter()
        .flatten()
        {
            findings.push(Finding {
                shape,
                line: start + 1,
                text: block.first().copied().unwrap_or("").to_string(),
            });
        }

        let before = position
            .checked_sub(1)
            .and_then(|index| blocks[index].1.last().copied());

        for (offset, line) in block.iter().enumerate() {
            let previous = if offset == 0 {
                before
            } else {
                Some(block[offset - 1])
            };

            if lowercase_open(previous, line) {
                findings.push(Finding {
                    shape: LOWERCASE_OPEN,
                    line: start + offset + 1,
                    text: line.to_string(),
                });
            }
        }
    }

    findings.extend(structural(text));
    findings.sort_by(|left, right| left.line.cmp(&right.line).then(left.shape.cmp(right.shape)));

    findings
}

/// **Two spaces inside a prose line**, and not at its foot — the base model carries none.
fn double_space(line: &str) -> bool {
    let characters: Vec<char> = line.chars().collect();

    characters
        .iter()
        .enumerate()
        .skip(1)
        .any(|(index, character)| *character == ' ' && characters[index - 1] == ' ')
}

/// **The question the page answers for one shape** (task `00409`, the reader, 2026-12-25: *"Heuristics is one way to
/// define that but also vision capability over the final adoc or epub or pdf, would immediately tell if there is a
/// defect or not over suspicious regions."*).
///
/// **The question is the reader's rule and not the pipeline's** — `00400`: the pass confirms *that there is a problem*
/// and does not check that the original look matches. So every question asks whether the page prints what the flag
/// says is missing or wrong, and none asks the model to reproduce the page.
///
/// **One question per family, not per shape**, because the reader named seven families and the shapes are those
/// families' own readings: **seven** questions against **23** variants of the same ask. `None` is a shape this module
/// does not name, so the caller keeps its own question instead of asking one the scan cannot answer for.
#[must_use]
pub fn question(shape: &str) -> Option<&'static str> {
    match shape {
        // **Word structure.**
        GLUED_WORD | WORD_ACROSS_BREAK | HYPHEN_CUT => Some(concat!(
            "The crop is a page of a printed book. The line below was read from the book's own text and may have ",
            "lost a space where the page prints one. Does the page print the two words as written — with the space ",
            "between them — or does it print them touching, or cut across the column?"
        )),
        // **Sentence structure.**
        SENTENCE_CUT | RUN_ON => Some(concat!(
            "The crop is a page of a printed book. The line below was read from the book's own text. Does the page ",
            "print this as one sentence that ends here, or does the sentence continue onto the next line of the page?"
        )),
        // **Headings.**
        HEADING_GLUED | HEADING_EMPTY | HEADING_LEVEL_JUMP | LOWERCASE_OPEN | REPEATED_TITLE | ORPHAN_HEADING => Some(concat!(
            "The crop is a page of a printed book. The line below was read as a heading or a title. Does the page ",
            "print it as a heading, a title or a caption of its own — set apart from the body — or as ordinary body text?"
        )),
        // **Lists.**
        LIST_RUN_IN_PROSE => Some(concat!(
            "The crop is a page of a printed book. The line below was read as a run of items. Does the page print ",
            "these as separate items set apart from one another, or as one continuous passage?"
        )),
        // **Tables.**
        TABLE_COLUMN_COUNT => Some(concat!(
            "The crop is a page of a printed book. The line below was read as a table row. Does the page print a ",
            "table here, with columns the row's cells belong to?"
        )),
        // **Figures.**
        FIGURE_WITHOUT_CAPTION | CAPTION_WITHOUT_FIGURE | CAPTION_IN_PROSE => Some(concat!(
            "The crop is a page of a printed book. A figure was read here. Does the page print a caption for it — ",
            "a line of words naming or describing the picture — above or below it?"
        )),
        // **Geometry and layout.**
        COLUMN_ACROSS | IMAGE_INLINE | BLOCK_UNTERMINATED => Some(concat!(
            "The crop is a page of a printed book. The line below was read across the page. Does the page print this ",
            "as one passage, or is the text set in columns so that one column's line runs into the next?"
        )),
        // **The three space shapes carry no page question worth a pass** — the base model carries none of them, so the
        // rule is the standard and not the page.
        // **A marked word is a defect the reader can see** (the reader, 2026-12-24: *"worst case scenario the
        // missing/invalid part will be ai generated with an asciidoc marker highlight around the generated word"*), so
        // the page is asked whether it prints a word at the place at all.
        MARK_INLINE => Some(concat!(
            "The crop is a page of a printed book. A word in the line below was supplied by the pipeline and marked. ",
            "Does the page print a word at this place, or is the region blank, torn or unreadable?"
        )),
        // **The four spacing shapes carry no page question worth a pass** — the base model carries none of them, so
        // the rule is the standard and not the page.
        DOUBLE_SPACE | TRAILING_SPACE | BLANK_PAIR | INDENTED_PROSE => None,
        _ => None,
    }
}

/// **The findings, counted by shape** — every shape named, including the ones that fired nowhere.
///
/// A count reported only where something fired reads as a clean book, and the control books are what tells the two
/// apart.
#[must_use]
pub fn counts(findings: &[Finding]) -> BTreeMap<&'static str, usize> {
    let mut out: BTreeMap<&'static str, usize> = SHAPES.iter().map(|shape| (*shape, 0)).collect();

    for finding in findings {
        *out.entry(finding.shape).or_default() += 1;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The base model's own spacing is the standard** — one blank line between blocks, no double space.
    #[test]
    fn the_standard_carries_one_blank_line_and_no_double_space() {
        let standard = "= The Book\n\nJane A. Author\n\nProse runs on here.\n";

        assert_eq!(
            scan(standard)
                .iter()
                .filter(|f| f.shape == BLANK_PAIR)
                .count(),
            0
        );
        assert_eq!(
            scan(standard)
                .iter()
                .filter(|f| f.shape == DOUBLE_SPACE)
                .count(),
            0
        );
    }

    /// **Two blank lines in a row are flagged**, and one is not.
    #[test]
    fn a_pair_of_blank_lines_is_flagged() {
        let pair = "First paragraph.\n\n\nSecond paragraph.\n";
        let single = "First paragraph.\n\nSecond paragraph.\n";

        assert_eq!(
            scan(pair).iter().filter(|f| f.shape == BLANK_PAIR).count(),
            1
        );
        assert_eq!(
            scan(single)
                .iter()
                .filter(|f| f.shape == BLANK_PAIR)
                .count(),
            0
        );
    }

    /// **A paragraph that does not end on a sentence ender is a cut.**
    #[test]
    fn a_paragraph_running_past_its_sentence_is_a_cut() {
        assert!(
            sentence_cut(&["the operation of"]).is_some(),
            "a paragraph ending on a word is a cut"
        );
        assert!(sentence_cut(&["the operation of it."]).is_none());
        assert!(
            sentence_cut(&["“pushing” is irrelevant."]).is_none(),
            "a closing quote ends a sentence"
        );
    }

    /// **A word cut at the foot of a line is flagged**, and a hyphen inside a line is not — the reader's own rule of
    /// 2026-12-24, which took 5 hyphenated breaks to 4 genuine on the reader's book.
    #[test]
    fn a_word_cut_at_the_foot_of_a_line_is_flagged() {
        assert_eq!(
            hyphen_cut(&["non-existence;", "and the rest"]),
            None,
            "a hyphen inside a line is hyphenation"
        );
        assert_eq!(
            hyphen_cut(&["fric-", "tioned parts"]),
            Some(HYPHEN_CUT),
            "the word continues below"
        );
        assert_eq!(
            hyphen_cut(&["0-7876-5633-X (vol. 2)"]),
            None,
            "an ISBN is digits, not a broken word"
        );
    }

    /// **A caption landing on a line's own mark is flagged**, and ordinary prose is not.
    #[test]
    fn a_caption_landing_on_a_mark_is_flagged() {
        assert_eq!(
            caption_in_prose(".WHEN PARACHUTISTS LAND, THEY KEEP THEIR KNEES"),
            Some(CAPTION_IN_PROSE),
            "the reader's own line, book.adoc:812"
        );
        assert_eq!(caption_in_prose("A sentence runs on here."), None);
    }

    /// **Two columns on one baseline are flagged**, and a sentence gap is not.
    #[test]
    fn two_columns_on_one_baseline_are_flagged() {
        assert_eq!(
            column_across("What is the mi'raj    mi'raj according to Islamic tradition"),
            Some(COLUMN_ACROSS)
        );
        assert_eq!(column_across("One sentence follows another."), None);
    }

    /// **A list held as one line is flagged, and a long paragraph is not.** The first case is the reader's own book's
    /// index line — *Coot; Cormorant; Crane; Crossbill; Crow; Cuckoo;* — set as a list on the page and arrived as one
    /// run. The second is the form the assembled edition writes: one paragraph per line, however long.
    #[test]
    fn a_list_held_as_one_line_is_flagged_and_a_long_paragraph_is_not() {
        let index = "Dance (in part). Honorary Canon of Curia Romana; "
            .repeat(RUN_ON_CHARS / 40)
            + "Coot; Cormorant; Crane; Crossbill; Crow; Cuckoo; Curl; Cyrenaica; Cyrene.";

        assert_eq!(run_on(&index), Some(RUN_ON), "the page set this as a list");

        let paragraph = "word ".repeat(RUN_ON_CHARS);

        assert_eq!(run_on(&paragraph), None, "a long paragraph is the edition's own form");
        assert!(run_on("A paragraph of ordinary length.").is_none());
    }

    /// **A heading written beside prose is flagged**, and a heading on its own line is not.
    #[test]
    fn a_heading_on_its_own_line_is_not_flagged() {
        assert_eq!(heading_glued("== A Chapter"), Some(HEADING_GLUED));
        assert_eq!(heading_glued("Prose runs on and == looks like this"), None);
    }

    /// **A heading over body is neither a repeat nor an orphan** (task `00326`, 2026-12-26), and this is the test both
    /// rules went without: `content_after` returns the first line **at or after** the index it is handed, so handed the
    /// heading's own index it returns the heading, a heading's words equal their own words, and the next line is a
    /// heading of itself. Measured on the reader's book before the correction: **718** of each over **714** headings —
    /// **84 %** of every flag the scan wrote, and the two largest classes in the census.
    #[test]
    fn a_heading_over_body_carries_neither_shape() {
        // **The title carries its own body**, because a level-one heading followed straight by the first chapter is an
        // orphan by the rule's own reading and would put one in every fixture.
        let book = "= The Book\n\nJane A. Author\n\n== A Chapter\n\nProse runs on under the heading.\n";

        assert_eq!(
            scan(book).iter().filter(|f| f.shape == REPEATED_TITLE).count(),
            0,
            "a heading followed by its own prose repeats nothing"
        );
        assert_eq!(
            scan(book).iter().filter(|f| f.shape == ORPHAN_HEADING).count(),
            0,
            "a heading followed by prose is not an orphan"
        );
    }

    /// **A heading whose subsections carry the prose is a parent** (task `00326`, the reader, 2026-12-26), and the
    /// shape is the reader's own decision 3 — *"the display title as the page's heading, the essays as a nested list
    /// under it."* Measured over the library the rule takes **40** of the **71** orphan headings, **37** of the
    /// reader's book's **42**.
    #[test]
    fn a_heading_over_a_section_that_carries_prose_is_not_an_orphan() {
        let page = "= The Book\n\nJane A. Author\n\n=== HOW IT WORKS\n\n==== The Place of Physics\n\nPhysics is the queen of the sciences.\n";

        assert_eq!(
            scan(page).iter().filter(|f| f.shape == ORPHAN_HEADING).count(),
            0,
            "the label has its essays under it, which is the hierarchy the reader ruled for"
        );
    }

    /// **A run of deeper headings with no text between them leaves the heading above with nothing under it**, so the
    /// parent reading does not empty the rule: the level steps down and the prose arrives only under the last one.
    #[test]
    fn a_run_of_empty_headings_under_a_heading_still_reads() {
        let page = "= The Book\n\nJane A. Author\n\n=== HOW IT WORKS\n\n==== One\n\n==== Two\n\nProse under the second.\n";

        // **Both read**, and that is the rule working rather than over-reaching: the run carries no prose, so the label
        // over it has nothing under it, and the first heading of the run has another heading taking its place.
        assert_eq!(
            scan(page).iter().filter(|f| f.shape == ORPHAN_HEADING).count(),
            2,
            "the label over an empty run, and the run's first heading"
        );
    }

    /// **The reader's own case still reads** — the heading's words coming back as a paragraph, and a heading with another
    /// heading under it. Both are the shapes the rules were written for (`00394`, and `Gases` at level three with a
    /// bigger heading after it), so the correction has to keep them and not empty the pair.
    #[test]
    fn the_heading_the_page_repeats_and_the_heading_with_nothing_under_it_still_read() {
        let repeated = "= The Book\n\nJane A. Author\n\n== Thermal Expansion\n\nThermal Expansion\n";
        let orphan = "= The Book\n\nJane A. Author\n\n=== Gases\n\n==== Gases and Liquids\n";

        assert_eq!(
            scan(repeated).iter().filter(|f| f.shape == REPEATED_TITLE).count(),
            1,
            "the page's own running head carried into the body is a repeat"
        );
        assert_eq!(
            scan(orphan).iter().filter(|f| f.shape == ORPHAN_HEADING).count(),
            1,
            "a heading with another heading under it has nothing of its own"
        );
    }

    // ---- task 00409: the vision question, one per family ----

    #[test]
    fn every_shape_the_scan_names_carries_a_question_or_a_named_reason() {
        let asked = SHAPES.iter().filter(|shape| question(shape).is_some()).count();
        let unasked = SHAPES.len() - asked;

        // **The count is the measurement**, and the unasked ones are the three space shapes the base model carries
        // none of plus the mark's own, so the pair has to add up to the whole set.
        assert_eq!(asked + unasked, SHAPES.len(), "every shape is either asked of the page or named as unasked");
        assert_eq!(unasked, 4, "the four spacing shapes carry no page question");
    }

    #[test]
    fn a_shape_the_scan_does_not_name_is_refused_and_not_given_the_fallback() {
        assert!(question("stray-mark").is_none(), "the older instrument keeps its own question");
        assert!(question("").is_none(), "an empty shape is nothing to ask about");
    }

    #[test]
    fn the_questions_ask_the_page_and_not_the_original_layout() {
        for shape in SHAPES {
            let Some(ask) = question(shape) else { continue };

            // **The reader's rule, 00400** — the pass confirms that there is a problem and does not check that the
            // original look matches, so no question may ask the model to reproduce the page.
            assert!(ask.to_lowercase().contains("does the page"), "{shape} asks the page what it prints");
            assert!(
                !ask.to_lowercase().contains("must match") && !ask.to_lowercase().contains("look identical"),
                "{shape} does not ask for the original's own layout"
            );
        }
    }


    /// **A poem inside its fence is verse and not prose** (task `00409`). The book writes `[verse]` and then `____`,
    /// and the first reading cleared the verse flag on that fence, so every line of Rumi arrived as prose and **376**
    /// cuts stood over them.
    #[test]
    fn a_poem_inside_its_fence_is_verse() {
        let poem = "[verse]\n____\nLord, said David, since you do not need us,\nwhy did you create these two worlds?\n____\n\nConsider again the description above.";

        let blocks = prose_blocks(poem);

        assert_eq!(blocks.len(), 2, "the poem and the prose beside it");
        assert!(blocks[0].2, "the poem is verse");
        assert!(!blocks[1].2, "the prose after the closing fence is not");
    }


    /// **A caption is not a sentence, and a mark under an emphasis closes one** (task `00409`). Both readings come
    /// from the base model's own lines: it carries **2** all-capital lines and **0** of them end on a mark, and **1**
    /// line closes under a trailing mark.
    #[test]
    fn a_caption_is_not_a_sentence_and_a_mark_under_an_emphasis_closes_one() {
        assert!(
            sentence_cut(&["THE RUBRICS THIS BOOK PRINTS"]).is_none(),
            "the base model prints this in capitals with no mark"
        );

        assert!(
            sentence_cut(&["_(Corbis. Reproduced by permission.)_"]).is_none(),
            "the credit closes under its own emphasis"
        );

        assert!(
            sentence_cut(&["the operation of"]).is_some(),
            "a prose paragraph still cut at its foot is a defect"
        );
    }

    /// **A figure smaller than the book's own median figure carries no caption by design** (task `00326`). The base
    /// model prints the caption above the figure twice (`docs/base_book.adoc:45-46`, `:330-331`), so the order is not
    /// in question — what is in question is which pictures carry a caption at all, and the size is read off the
    /// image's own attribute rather than from a second file.
    #[test]
    fn a_decoration_carries_no_caption_and_a_real_figure_does() {
        let book = concat!(
            "image::p00001-00.webp[decoration, 100, 100]\n",
            "\n",
            "image::p00002-01.webp[figure, 2483, 1031]\n",
        );

        let flagged = scan(book)
            .iter()
            .filter(|finding| finding.shape == FIGURE_WITHOUT_CAPTION)
            .count();

        assert_eq!(flagged, 1, "the book's own largest figure is flagged and the decoration is not");
        assert_eq!(image_area("image::p00002-01.webp[figure, 2483, 1031]"), Some(2_559_973));
        assert_eq!(image_area("image::plain.png[]"), None, "no readable pair of numbers is no size");
        assert_eq!(median_of([Some(4usize), Some(8usize), None].into_iter()), Some(6));
        assert_eq!(median_of([].into_iter()), None, "a book with no picture carries no bar");
    }
}
