//! The book's own headings, found in the page's lines (task `00288`).
//!
//! One concern: which lines are the author's section titles, and where they sit.
//!
//! **Split first, join second** — the order `assemble.py` had backwards. It joined the page into prose
//! and *then* looked for headings, which is why `Conservation of Linear / Momentum: Rifles and / Rockets`
//! — a title that **wraps across three lines** in `pages/0037.txt:14-16` — was reflowed into body text.
//! Joining first reflows a wrapped title into the middle of a sentence, and no later pass can tell it
//! apart from prose. So [`classify`] runs on the **lines**, before [`super::prose::page_prose`] joins
//! them.
//!
//! Two sources of a heading, and they are not the same kind of fact:
//!
//! - **spaced capitals**, from [`extract::engine::structure::runin`], deterministically. Measured over
//!   365 pages: **1 368 runs, 1 001 distinct**, and **4 of the 4 headings** in the sample chunk. The runs
//!   are returned **verbatim, not de-spaced**, because `E L E C T R I C C H A R G E .` carries no wide gap
//!   and de-spacing two adjacent runs by hand would yield `ELECTRICCHARGE` with no way back to the word
//!   boundary.
//! - **mixed case**, from the model. The reader's decision, 2026-12-15: **the scan finds the titles first
//!   and the model names the rest.** Two readings of a purely deterministic rule were measured and both
//!   fail over all 365 pages — *short + no terminal punctuation* gives **15 924** candidates, and *30–45
//!   characters* gives **5 438** whose samples are body text (`is to explain how scientific phenomena can
//!   be`, 45 characters, p5). Length does not separate them: the page mixes a **40–59** column with
//!   **87–145** full-width lines.
//!
//! **Why [`promote`] compares with the whitespace taken out.** A title the model returns as
//! `ELECTRIC CHARGE` has to match the page's `E L E C T R I C C H A R G E`, and both reduce to the same
//! character sequence once the spaces are removed — which is the only comparison that survives the
//! spaced form without having to recover a word boundary the page never printed. The match is then
//! mapped back to the page's own byte offsets, so a title that does not locate is dropped rather than
//! inserted at a guessed position.

use regex::Regex;

use super::regions::collapse;
use super::seam::Words;
use crate::syntax;
use crate::syntax::Form;

/// A run-in title: capitals, closed by a period **or a colon**, and **one word or several**. `A` is one
/// letter, so single-letter words count.
///
/// **The colon is the second shape, and the measurement is why** (task `00312`). The glossary pages mark every
/// entry with `CONSERVATION OF MASS: A physical principle stating that total mass is constant…` and the
/// pattern only accepted a period, so page 38's eight entries stayed in the prose as **one paragraph of 1 900
/// characters**. Counted over all 365 pages of the reference book: **234** lines open with two or more
/// capitals and a colon against **232** with a period — the same shape, roughly half a page apart, and the
/// period-only rule took one of them.
///
/// **And a single word is a term too**, measured the same way: **402** lines open with one capital word and a
/// colon, and every one of them is a glossary entry — `ABSOLUTE: Fixed; not dependent on`, `MASS: A measure of
/// inertia`, `VACUUM: Space entirely devoid of`. A two-word minimum left `CONSERVE:`, `FRICTION:`,
/// `MOMENTUM:` and `SYSTEM:` inside the paragraph under `CONSERVATION OF MASS`, which is the same defect one
/// word shorter.
static RUN_IN: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();

/// The run-in pattern, compiled once.
///
/// **The terminator must be a boundary** (task `00312`): a period or colon followed by whitespace or the
/// end of the line — the second capture group, because the `regex` crate has no look-around. Measured over
/// the 357 chunks: **14** of them carried a `## D` heading, every one from the reference pages breaking
/// `Washington, / D.C.: National Geographic Society, 1996.` across lines — `D` alone matched the pattern
/// and was promoted, and `D` is an initial, not a title. Without the boundary the `.` after the initial
/// closes a "title" and the rest of the citation (`C.: National Geographic Society, 1996.`) becomes the
/// prose under it. With it, `D.C.:` matches nothing at the head and the line stays prose, while every
/// measured shape still matches: `ELECTRIC CHARGE.` at the end of a line, `FIRING A RIFLE. The
/// conservation` with prose after it, and the glossary's `MASS: A measure of inertia` — the terminator is
/// followed by a space in all of them.
///
/// The boundary is **captured, not looked at**: `head_run_in` takes the title from group 1 and the prose
/// from the text after the whole match, so a consumed space is trimmed off exactly as a looked-at one was.
pub fn run_in() -> &'static Regex {
    RUN_IN.get_or_init(|| Regex::new(CAPITALS).expect("a valid pattern"))
}

/// **A capital token, and the book's own names carry an apostrophe or a hyphen in one.**
///
/// The pattern stopped at the first character that was not a letter, so `BERNOULLI’S PRINCIPLE.` — printed on its own
/// line in capitals between two paragraphs of the pressure chapter — matched nothing at its head and stayed prose,
/// while the reader's contents entry for the same section had nowhere to arrive. The two marks are the book's own:
/// `WORLD’S TALLEST PEAK` and `REAL-LIFE APPLICATIONS` print the same way.
const CAPITALS: &str = r"\b([A-Z][A-Z'’-]*(?: [A-Z][A-Z'’-]*){0,6})[.:](\s|$)";

/// The run-in pattern **without the token cap**, for the fold's continuations only (task `00312`).
///
/// The first match keeps the cap — an author's printed title runs to seven tokens at most on this book —
/// but a continuation can run past it: the p276 caption prints `A COMMON EXAMPLE OF RESONANCE: A PARENT
/// PUSHES HER CHILD ON A SWING.` on **one line**, and its continuation is **8** tokens, so the capped
/// pattern finds no match at offset 0 and the fold stops with the title cut in half. Measured on the
/// 00312d set: the cap left **1** of the 7 shapes, and this one takes it to **0**.
static RUN_IN_CONTINUATION: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();

fn run_in_continuation() -> &'static Regex {
    RUN_IN_CONTINUATION.get_or_init(|| {
        Regex::new(r"\b([A-Z][A-Z'’-]*(?: [A-Z][A-Z'’-]*)*)[.:](\s|$)").expect("a valid pattern")
    })
}

/// One passage of a page: a heading the book printed, a term the book defined, or the prose around them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// A section title the book set apart, verbatim as the page prints it, without its closing period.
    Heading(String),
    /// **A term the page defines, and the explanation after it** (task `00399`).
    ///
    /// The two are carried apart because the mark goes between them — [`crate::syntax::definition`] writes
    /// `Term:: explanation`, the description list the book's own standard prescribes — and the explanation runs
    /// onto the lines under the term on a key-terms page, so [`push_prose`] appends into this variant rather than
    /// opening a prose block beside it.
    Definition { term: String, explanation: String },
    /// Lines of body text, still unjoined — the caller joins them, in order.
    Prose(Vec<String>),
}

/// Classify a page's lines into headings and prose runs, **before** anything is joined.
///
/// `head` is **true when the page's first kept line already carries the title** — a fact of the page's own
/// left edges, which [`classify`] cannot see: `Conservation` and `Laws` print on two lines at one edge on
/// page 39 and both are half of `Conservation Laws`. The column route passes it; every other caller passes
/// `false`.
///
/// `words` is the book's own vocabulary ([`super::seam::Words`]), and it is here for **one decision**: whether
/// a title the column wrapped across two lines joins with a space or without one. `MO` + `MENTUM` is one word
/// and `ELECTRICAL` + `CHARGE` is two, and the book prints the first and not the second
/// ([`join_halves`]). Empty where a caller has no pages to read it from, and then the join takes a space.
///
/// A line is a heading when a run-in sits at its **head** — whether it fills the line or prose follows it
/// on the same line. `ELECTRIC CHARGE.` becomes the heading alone; `FIRING A RIFLE. The conservation`
/// becomes the heading and the rest is the prose under it.
///
/// **The head is the rule, and the measurement is why.** The whole-line rule alone promoted **2** of the
/// sample's **4** headings over pages 36–37, because `ELECTRIC CHARGE. The conservation of both linear…`
/// and `FIRING A RIFLE. The conservation` are run-ins that *open* a line. A run-in **inside** a line is
/// still body text — `Momentum is a property REAL-LIFE APPLICATIONS of a moving body` — because splitting
/// mid-sentence is what [`super::sentences`] is for, and a wrapped mixed-case title is what [`promote`] is for.
pub fn classify(lines: &[&str], head: bool, titles: &[String], words: &Words) -> Vec<Block> {
    classify_with(
        lines,
        head,
        titles,
        words,
        &crate::typography::Scale::case_only(),
        &crate::panels::Panels::case_only(),
            &crate::halves::Halves::case_only(),
    )
}

/// [`classify`], with the chapter's own type read alongside the letters (task `00410`).
///
/// **The page's fact leads where the chapter carries a scale and the case reading stays primary where it does
/// not** (the reader, 2026-12-26: *"keep case only as a fallback for pages with no usable size"*). `Scale` carries
/// both answers, so every existing test runs on the case reading unchanged — measured over **17 601** candidate
/// lines the two readings meet on **20** of the **675** where either fires, so the fallback is not a corner case.
///
/// **The page's columns are read beside it** (task `00410`, step 5, [`crate::panels`]). The definition arm asks
/// whether the page carries the term in one of its own columns, and a page the cut carries no columns for answers
/// nothing and the letters stand — the same shape of gate, on the page's other fact. Measured: **593** entries on a
/// column against **35** off one on the carried book, and every one of the **35** is a heading or a wrapped title.
pub fn classify_with(
    lines: &[&str],
    head: bool,
    titles: &[String],
    words: &Words,
    scale: &crate::typography::Scale,
    panels: &crate::panels::Panels,
    halves: &crate::halves::Halves,
) -> Vec<Block> {
    let kept: Vec<&str> = lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();

    // **A page whose every line is display type is a list of headings** (task `00321`). A part opener prints
    // one section name per line and nothing else — page 155 keeps `WORK AND ENERGY WORK AND ENERGY`,
    // `MECHANICAL ADVANTAGE AND`, `SIMPLE MACHINES`, `ENERGY` — and `head_run_in` needs a `.`/`:` terminator
    // which a part opener carries none of, so every one of them fell to prose and `join_lines` fused the
    // page into a single line. Measured over the archive's 357 chunks, **7** carry no prose at all and every
    // one of the seven is such a page (`00001`, `00033`, `00124`, `00147`, `00172`, `00296`, `00314`).
    //
    // **No terminal mark anywhere is the guard that keeps a caption out.** A caption set in small capitals
    // carries a full stop (`…FROM CAR JACKS TO TOILETS.`), so a caption page is not display-only and its
    // lines stay captions.
    // **A display page is a list of headings, and the column's own head is one title** (task `00321`).
    // A part opener prints one section name per line and nothing else, so every line is display type;
    // but a column whose first two lines are `Conservation` / `Laws` is one title split across the page's
    // lines, and promoting each on its own yields `## Conservation` and `## Laws` over the same heading.
    // The first line is the title's first half and the second carries the run-in that completes it.
    // **A column whose whole body is display type is one title per pair of lines** (task `00321`). A part
    // opener prints one section name per line, so every line is display type and each is its own heading;
    // but a column whose first two lines are `Conservation` / `Laws` is one title split across them, and
    // promoting each on its own yields `## Conservation` and `## Laws` over the same heading.
    if !kept.is_empty() && kept.iter().all(|line| is_display(line)) {
        // **A display page is a list of headings, one per line** (task `00321`). A part opener prints one
        // section name per line — page 155's `WORK AND ENERGY`, `MECHANICAL ADVANTAGE AND`, `SIMPLE
        // MACHINES`, `ENERGY` — and every one of them is its own heading. The `head` flag pairs two lines
        // into one title only where the page is **not** display-only, which is a column whose first two
        // lines are `Conservation` / `Laws`: there the run-in pattern needs a `.`/`:` the second line
        // carries, and the pair is one title rather than two.
        return display_headings(&kept);
    }

    // **A caption's own lines are not headings** (task `00339`, the reader, 2026-12-18: *"Chapter 23 'THEM' as a
    // title???"*). Page 244 prints the caption over three capitals lines and the third — `THEM. (Milepost 92
    // 1/2/Corbis. Reproduced by permission.)` — carries a full stop, so `head_run_in` promoted it to `== THEM`
    // above the credit and the caption's own tail became the heading the reader asked about.
    //
    // **[`crate::captions::wrapped`] is the caption leg's own run walk, one line wider**, so the two read the
    // page's typography the same way and cannot disagree about which line is a caption — and the bar that
    // tells the two apart is the wrap itself: **a caption wraps across the column and a run-in heading is one
    // line**. [`crate::captions::marks`] stays one line wide for [`join_lines`], where the caption is fused
    // into the sentence above it and has nothing to wrap with.
    //
    // **Position for position over the page's own lines**, because [`kept`] drops the blank ones and the loop
    // below walks every line.
    let marked = crate::captions::wrapped(&kept);
    let mut captioned = vec![false; lines.len()];

    for (position, index) in (0..lines.len()).filter(|index| !lines[*index].trim().is_empty()).enumerate() {
        captioned[index] = marked[position];
    }

    let mut blocks: Vec<Block> = Vec::new();

    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if captioned[index] {
            push_prose(&mut blocks, trimmed);
            continue;
        }

        // **A line the layout model labels a sub-title is a heading, and the position is the fact** (task
        // `00322`). `head_run_in` needs a `.`/`:` terminator, which a sub-title carries none of, so
        // `Other Conservation Laws` and `REAL-LIFE APPLICATIONS` on pages 36–37 fell to prose while the
        // run-ins around them were promoted — the route's two headings there are `## CONSERVATION OF MASS.
        // Mass itself is relative…` and `## ELECTRIC CHARGE`, and the committed sample names **4** over the
        // same pages. The model reads the same fact from where the line sits: both are `paragraph_title`
        // regions at **0.967** and **0.904**.
        //
        // **The whitespace is collapsed on both sides**, because a sub-title set over two lines arrives in the
        // box as `REAL-LIFE\nAPPLICATIONS` and the page's own text prints it on one line.
        //
        // **A heading is a name, and the run is measured against that** (task `00322`). Page 78 keeps one
        // line — `acceleration must have an inverse relationship. This can be illustrated by performing a
        // simple` — and it came back as the chunk's only heading. It is a body sentence whose own line
        // fusion cut it in half: the text layer prints the column beside it *before* the column the body
        // continues in, so a sentence's tail lands on the next page's head and the head is mid-sentence from
        // the book's own reading. A display line never opens lowercase and never carries a terminal mark, so
        // the two facts are the shape and the position together.
        // **A line the page printed as a contents entry is not a title** (task `00339`, the reader, 2026-12-18:
        // *"Still some dots in some of the first indexes… which was supposed to be converted to asciidoc
        // format."*). The page prints `Introduction.............................................v Advisory Board
        // ......................................vii` and this loop promoted it to `== Introduction…v Advisory
        // Board …vii` — a heading carrying every dot — so [`super::contents::expand`] never saw the line and the
        // leader survived into the edition the reader reads. **The promotion runs before the contents leg**, so
        // the fix is here and above it: a leader is the page's typography for a column of entries and a
        // heading is a name, and the two cannot be the same line. [`contents::is_an_entry`] is the same bar
        // [`expand`] reads, so the two legs cannot disagree about which line is which.
        if super::contents::is_an_entry(trimmed) {
            push_prose(&mut blocks, trimmed);
            continue;
        }

        // **A term the page defines is not a heading** (task `00399`, the reader: *"these do not look like titles,
        // they are physics definitions … this needs to be detected rather than fix"*), and **the test runs here and
        // above every arm below** — the arms are how a line was read and the definition is what the page printed.
        //
        // **Above the layout model's own promotion as well as the run-in arms.** Page 17's terms arrive as
        // `paragraph_title` regions, so [`titles`] would promote `CALIBRATION` even where no run-in matched; the
        // reader's class is **459** of **1 348** headings and both routes reach it.
        //
        // **Two guards, and the five failures are what they cost.** Run on the suite alone the rule demoted four
        // **headings**, and every one of the four is a line the book already had a name for: the caption
        // `A COMMON EXAMPLE OF RESONANCE: A PARENT PUSHES HER CHILD ON A SWING.` (task `00312`), the wrapped titles
        // `CONSERVATION OF ELECTRICAL` / `CHARGE:` and `CONSERVATION OF ANGULAR MO` / `MENTUM:` (task `00321`), and
        // the reader's own defect of 2026-12-19 — *"This title was new lined in the middle after the word FRAME and
        // it was merged into a paragraph instead of being completely in a new line as a title on its own."* So the
        // colon is **necessary and not sufficient**, and the two readings that separate them are already here:
        // [`continues_a_title`] takes the rest of the line as the title running on, and [`wrapped_first`] takes the
        // line above as the title's first half.
        //
        // **The words are kept and the mark is dropped**, on the same tie-break [`is_a_name`] runs on: the term and
        // its explanation go to the reader as the description list the book's own standard prescribes, and nothing
        // is invented to hold them.
        if let Some((term, explanation)) = is_a_definition(trimmed)
            .filter(|(_, explanation)| !continues_a_title(explanation))
            // **The rest may be the first half of a title the column wrapped** (task `00341`), which is the case
            // the reader's own defect is: `AMERICA AND CHINA: FRAME` over `OF REFERENCE IN PRACTICE.` — `FRAME` is
            // capitals only and the line below opens with a capital, so it is the title running on and not the
            // explanation of a term. [`wraps_ahead`] is the test the run-in arm below already reads.
            .filter(|(_, explanation)| !wraps_ahead(explanation, lines.get(index + 1)))
            .filter(|_| wrapped_first(&blocks).is_none())
            // **The term may be the rest of a word the line above ran out inside** (task `00405`, the reader's own
            // place). Page 309 prints `120 dB: a rock band, for instance, can generate` on **one line** and the
            // edition carried `…much louder than 120 d` over `B: a rock band…`, so `B` was read as a term and the
            // description mark went onto a fragment of `dB` — the reader's 2026-12-26 question, *"29.11.2 section in
            // adoc book / d / B a rock band.. / Does this seem proper?"*. [`seam::completes_a_split_word`] is the
            // test: the line above ends on a lowercase letter, this one opens on a capital, and the book prints `dB`.
            // **The description list keeps every entry it had** — over the six assembled editions **1** line carries
            // the rule, and the **172** entries the page prints in capitals stay entries.
            .filter(|(term, _)| {
                let above = index.checked_sub(1).and_then(|at| lines.get(at)).copied();
                !above.is_some_and(|line| crate::seam::completes_a_split_word(line, term, words, halves))
            })
            // **The page carries the term in one of its own columns** (task `00410`, step 5, [`crate::panels`]). The
            // arm above reads capitals and a colon, which is a mark on a line and not a fact about the page: measured
            // over the six live entries it carries **634** marks on *Science of Everyday Things*, **4** on *Who Really
            // Rules the World* — all from one advertising page — and **0** on *Rumi* and on all three Britannica
            // volumes. **The panel is printed in the page's columns**, and the page's own edge reads the **43** lines
            // the column does not carry as what they are: headings and wrapped titles. *MOTION:* over *The motion of
            // an object around the cente…*, `AMERICA AND CHINA: FRAME` over *OF REFERENCE IN PRACTICE.*, *FOOT AND
            // MOUTH:* over *THE UNTOLD STORIES* — the four shapes the guards above were each written for, read off the
            // page instead of off the letters. **A page with no columns answers nothing**, so every reading this file
            // was measured against stands.
            .filter(|_| panels.admits(index))
        {
            blocks.push(Block::Definition { term, explanation });
            continue;
        }

        if titles.iter().any(|title| title.as_str() == collapse(trimmed)) && is_title_shape(trimmed) {
            blocks.push(Block::Heading(trimmed.to_string()));
            continue;
        }

        // **The first line of a column carries the title's first half** (task `00321`). `Conservation` prints
        // at x **491.8** and `Laws` at **535.4** — the running head's edge, not the body's — and the second
        // line carries the `:` the run-in pattern needs, so `Laws` alone matched and `## Laws` was promoted
        // with `Conservation` left dangling above it. `head` is the fact `classify` cannot see: the page's
        // own left edges. The first line is taken as printed, and index 1 joins it to the run-in below.
        // **Index 0 on a column is the title's first half, and it is taken as printed** (task `00321`).
        // The run-in pattern needs a `.`/`:` terminator, which a mixed-case title — `Conservation` — carries
        // none of, so `head_run_in` returns `None` and the line falls to prose with `Laws` promoted above it
        // as its own heading. The position is the fact: the first line of a column is the title.
        // **A run-in at index 0 is still the author's title** (task `00322`, round 14). The guard above took
        // every first line of a two-column page as prose, and the book is two-column on **333 of 365** pages,
        // so a glossary entry at the head of the page never reached the run-in arms below: page 22 keeps
        // `ENERGY. Thermal and electromagnetic energy…` as the chunk's first line and it came back as a
        // paragraph opening on the run-in. Measured over the 357: **24** of them. The position is a fact about
        // a **title's first half**, and a line that carries a run-in is not one — `head_run_in` returning
        // `None` is the test, and `Conservation` still falls to prose on it.
        if head && index == 0 && head_run_in(trimmed).is_none() {
            push_prose(&mut blocks, trimmed);
            continue;
        }

        // **Index 1 on a column is the run-in that completes the line above it** (task `00321`), and the
        // pair is one heading. The run-in pattern needs a `.`/`:` terminator, which a title carrying none —
        // `Laws` — does not match at all, so the guard is the position and the first line's shape.
        if head && index == 1 {
            if let Some((title, rest)) = head_run_in(trimmed) {
                blocks.push(Block::Heading(title_of(&first_line(&blocks), &title)));
                if !rest.is_empty() {
                    push_prose(&mut blocks, rest);
                }
                continue;
            }

            // **MEASUREMENT — the fallback is switched off** (task `00322`, round 13). The position is not
            // the fact: `head` is `page.columns.len() >= 2` and the book is two-column on **333 of 365**
            // pages, so this fires on nearly every page and fuses the page's **first two kept lines**, which
            // on ordinary body pages are two consecutive lines of one wrapped sentence. Page 23 keeps
            // `The character of Salviati argued for Galileo's` and `ideas and Simplicio for those of
            // Aristotle, while` — one sentence, one column, consecutive lines — and the fallback popped the
            // first and printed `## <line 0> <line 1>`. Measured over the 357 chunks: **197** headings run
            // past 70 characters with no internal mark and **69** of them sit on a chunk that opens
            // mid-sentence. The run below measures what the fallback earns before the edge gate replaces it.
            let first = match blocks.last() {
                Some(Block::Prose(lines)) if lines.len() == 1 => lines.first().map(String::as_str).unwrap_or("").to_string(),
                _ => String::new(),
            };

            if !first.is_empty() && joins_a_title(&first) {
                blocks.pop();
                blocks.push(Block::Heading(title_of(&first, trimmed)));
                continue;
            }

            push_prose(&mut blocks, trimmed);
            continue;
        }

        // A run-in at the head is the author's title. Whether prose follows it on the same line decides
        // only whether a second block is opened, and the rest joins into the prose under the heading.
        match head_run_in(trimmed) {
            // **The line above is a title's first half, and the two are one heading** (task `00341`, the
            // reader's defect, 2026-12-19: *"This title was new lined in the middle after the word FRAME and
            // it was merged into a paragraph instead of being completely in a new line as a title on its
            // own."*). The page prints `AMERICA AND CHINA: FRAME` over `OF REFERENCE IN PRACTICE. An old
            // joke…` — one title wrapped across the column, with the body opening on its second line.
            //
            // **The `!head` guard is what left it dangling, and the measurement is the page.** `head` is
            // `page.columns.len() >= 2` and this book is two-column on **333 of 365** pages, so on the page
            // that carries the defect the wrapped-title route was switched off and the run-in fell to the
            // plain arm below: `== OF REFERENCE IN PRACTICE` promoted, `AMERICA AND CHINA: FRAME` left glued
            // to the foot of the paragraph above it. `head` says where the **page's first** line sits and
            // cannot say anything about a line halfway down the column, so the two facts were never in
            // conflict — the guard was a position reading a different question.
            //
            // **`00312` read this shape as prose, and the reader reversed it.** The reasoning then was that
            // the join could not be decided by hand — `MO` + `MENTUM` is one word, `ELECTRICAL` + `CHARGE` is
            // two — so the honest reading was prose rather than a heading cut in half. `seam::Words` decides
            // the join off the book's own vocabulary ([`join_halves`]), which is the part that was missing, so
            // the title stands whole and the body keeps its own line under it.
            // **The run-in completes a title the column's own edge already began** (task `00321`). The
            // page's first kept line and the second are the two halves of one title — `Conservation` /
            // `Laws` on page 39 — and the second carries the `.`/`:` the run-in pattern needs. `classify`
            // reads lines and cannot see the edges, so it promoted `Laws` to `## Laws` on its own; the
            // column route passes `head` and the pair stays one title instead of two.
            Some((title, rest)) if wrapped_first(&blocks).is_some() => {
                let first = wrapped_first(&blocks).map(str::to_string).unwrap_or_default();
                pop_prose_line(&mut blocks);
                blocks.push(Block::Heading(join_halves(&first, &title, words)));
                if !rest.is_empty() {
                    push_prose(&mut blocks, rest);
                }
            }
            // **This line's run-in carries the title's continuation on the next line**, so taking it
            // truncates the title — see [`wraps_ahead`].
            Some((_, rest)) if wraps_ahead(rest, lines.get(index + 1)) => push_prose(&mut blocks, trimmed),
            // **The run-in completes a title already printed above it, and the two are one heading**
            // (task `00321`). `Conservation` / `Laws` on page 39 print at **491.8** and **535.4** — the
            // running head's edge, not the body's — and the second line carries the `:` the run-in pattern
            // needs, so `Laws` alone matched and `## Laws` was promoted with `Conservation` left dangling
            // above it. `head` is the fact `classify` cannot see: the first line is the title's first half.
            // **`head` is the line's own position**: index 0 is the title's first half and index 1 is the
            // run-in that completes it, so the guard is the position and not the flag alone.
            Some((title, rest)) if head && index == 1 => {
                blocks.push(Block::Heading(title_of(&first_line(&blocks), &title)));
                if !rest.is_empty() {
                    push_prose(&mut blocks, rest);
                }
            }
            Some((title, rest)) => {
                blocks.push(Block::Heading(title));
                if !rest.is_empty() {
                    push_prose(&mut blocks, rest);
                }
            }
            None => push_prose(&mut blocks, trimmed),
        }
    }

    // **A long title held as prose comes back as the heading it is** (task `00362`). The pass runs at the one read
    // point so every arm above is covered by the same test, the way `is_a_name` is run at the write in
    // `crate::chunk` rather than inside each arm.
    promote_long_titles(blocks, scale)
}

/// The words a section name does not **end** on (task `00318`). A display line closing on one of them is the
/// first half of a name that wrapped: page 40 prints `KINEMATICS AND` over `PARTICLE DYNAMICS`, and the
/// contents page (p4) prints the same name as `KINEMATICS AND PARTICLE` over `DYNAMICS` — two different wraps
/// of one title, and neither line carries it whole.
const WRAP_WORDS: &[&str] = &["AND", "OF", "THE", "IN", "FOR", "WITH", "ON", "TO"];

/// A display-only page is a list of headings, **a wrapped name is one heading**, and a name the page prints
/// twice is one heading (task `00318`).
///
/// **The measurement is page 40.** The part opener prints `KINEMATICS AND` / `PARTICLE DYNAMICS` /
/// `KINEMATICS AND` / `PARTICLE DYNAMICS` — the part's own name, wrapped and doubled — and one heading per
/// line came back as **four**, `## KINEMATICS AND` twice over `## PARTICLE DYNAMICS` twice. The per-line
/// collapse in `prose::kept_lines` cannot reach it: `collapse_repeats` works on **one line**, and the page's
/// p8 doubling (`GENERAL CONCEPTS GENERAL CONCEPTS`) is on one line while p40's is across four.
///
/// **The wrap is read off the line's own last word**, and the page is the guard: this branch runs only where
/// **every** line is display type, so a caption wrapped before its full stop is not here — a caption carries
/// the mark on its last line and the page is not display-only.
fn display_headings(kept: &[&str]) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::with_capacity(kept.len());
    let mut index = 0;

    while index < kept.len() {
        let mut name = kept[index].to_string();

        // **A name that ends on a function word runs on under the next line**, and the join keeps the words
        // the page printed: `KINEMATICS AND` + `PARTICLE DYNAMICS` is the title, not `KINEMATICS ANDPARTICLE`.
        while ends_on_wrap_word(&name) && index + 1 < kept.len() {
            index += 1;
            name = format!("{name} {}", kept[index]);
        }

        // **A name the page prints twice is one heading** — the same doubling `collapse_repeats` takes on one
        // line, read here across the lines the wrap put it on.
        if !out.last().is_some_and(|last| matches!(last, Block::Heading(held) if held == &name)) {
            out.push(Block::Heading(name));
        }

        index += 1;
    }

    out
}

/// Whether a display line closes on a word a section name does not end on.
fn ends_on_wrap_word(line: &str) -> bool {
    // **The case is the page's and not the book's** — a title in mixed case ends on `and`, and [`WRAP_WORDS`] is set
    // in the capitals the display lines print, so the comparison is made on the upper-cased token.
    line.split_whitespace()
        .last()
        .is_some_and(|last| WRAP_WORDS.contains(&last.to_uppercase().as_str()))
}

/// **Whether the rest of a line is the title's own continuation and not the explanation of a term** (task `00399`).
///
/// **The reader's own defect of 2026-12-19 is the case.** `AMERICA AND CHINA: FRAME OF REFERENCE IN PRACTICE.`
/// carries a colon, so [`is_a_definition`] reads it as a term — and the rest after the colon is **more capitals
/// closed by a full stop**, which is the title running on and not a definition of anything. The same reading takes
/// `A COMMON EXAMPLE OF RESONANCE: A PARENT PUSHES HER CHILD ON A SWING.` (task `00312`), whose continuation runs
/// **8** tokens past the first match's cap of **7**, which is why [`run_in_continuation`] is uncapped and this is
/// the same test.
///
/// **The pattern is the book's own and not a new one**, so the two legs cannot disagree about which line is which:
/// a line whose rest opens with capitals closed by a terminator is a title, and one whose rest opens mixed case —
/// `Fixed; not dependent on anything else.` — is an explanation.
fn continues_a_title(rest: &str) -> bool {
    let trimmed = rest.trim_start();

    run_in_continuation()
        .captures(trimmed)
        .is_some_and(|captured| captured.get(0).is_some_and(|span| span.start() == 0))
}

/// One title made of the line above and this one's run-in, in the order the page prints them.
fn title_of(first: &str, run_in: &str) -> String {
    format!("{first} {run_in}").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The first line of a page's kept lines, which is the title's first half on a column that carries one.
///
/// `None` on a page with no blocks yet, which is the honest reading: nothing above the run-in to join.
fn first_line(blocks: &[Block]) -> String {
    match blocks.first() {
        Some(Block::Prose(lines)) => lines.first().map(String::as_str).unwrap_or("").to_string(),
        Some(Block::Heading(title)) => title.clone(),
        // **A definition is a term and its explanation, and not a title's first half** (task `00399`). Page 17
        // prints one term per line, so joining the next line's run-in onto the term above would fuse two
        // definitions — `ABSOLUTE` + `CALIBRATION` — which is the fusion the reader's five are made of.
        Some(Block::Definition { .. }) | None => String::new(),
    }
}

/// The words a title's first half may carry and still be a name (task `00341`).
///
/// **The bar is the one [`super::title_shape`] already sets**, and the measurement is the two populations it
/// separates. Over the reader's defect the first halves are **3 to 5** words — `AMERICA AND CHINA: FRAME`,
/// `CONSERVATION OF ELECTRICAL`, `ASTRONOMY AND RELATIVE MOTION` — while a wrapped **sentence** in small caps
/// fills the column it prints in: page 244's caption runs **13** and **15** words on the two lines above its
/// own tail. Eight is between them, and it is the same count the eight-word title gate is set at.
const WRAPPED_TITLE_WORDS: usize = 8;

/// **The length a name may run to** — the same bar [`is_a_name`] reads at the other end of the page.
pub const NAME_WORDS: usize = WRAPPED_TITLE_WORDS;

/// **A long title is still a title** (task `00362`, the reader, 2026-12-25: *"Are these titles that are left out and
/// not detected as titles? Magnets for Projecting Sound: Microphones, Loudspeakers, Car Horns, and Electric Bells"*).
///
/// [`is_a_name`] caps a name at [`NAME_WORDS`] — **8** — and the cap was calibrated on page 244 of *Science of Everyday
/// Things*, Volume 2, where section titles run **3 to 5** words against captions of **13** and **15**. The reader's own
/// line is **11** words, its sibling **13**, and the marked one beside them exactly **8** — which is where the cap
/// lands. Measured over every canonical chapter of the six live entries: **401** title-shaped lines held as prose,
/// **90** in the band a real section title lives in, **76** of those standing alone.
///
/// **The cap is kept for the two classes it was calibrated against** — all-caps captions and italic book credits — and
/// this is the second, narrower arm beside it. Counted over the whole library before it was written: **51** promoted
/// and **544** held, so the **14** run-in caption lines the cap holds stay held, and both of the reader's own lines are
/// inside the **51**.
#[must_use]
pub fn is_a_long_title(line: &str) -> bool {
    if !carries_the_marks(line) {
        return false;
    }

    // **A line in small capitals is all capitals**, and the page's own reading of it is content, so a line that is
    // entirely capitals belongs to [`is_display`] and not to this arm.
    if capitals_only(line) {
        return false;
    }

    // **A line that opens in full capitals is a caption, a footnote or a credit, and not a title** (task `00362`).
    // Measured over every canonical chapter of the six live entries: **90** held by this guard against **37** promoted,
    // and the **90** are captions ("A CLOTHOID LOOP IN A ROLLER COASTER…"), footnotes (`footnote:[BECAUSE OF EARTH'S…`),
    // author credits ("THOMAS WILLIAM FOx, M.Sc.TECH.") and bibliographies ("CA:: Lucent Books, 1990."). Not one of the
    // **90** is a section title, and the reader's own **11**-word line is inside the **37**.
    if opens_in_capitals(line) {
        return false;
    }

    let cased: Vec<&str> = line
        .split_whitespace()
        .filter(|word| word.chars().filter(|character| character.is_alphabetic()).count() >= 4)
        .collect();

    if cased.is_empty() {
        return false;
    }

    let raised = cased
        .iter()
        .filter(|word| word.chars().next().is_some_and(|character| character.is_uppercase()))
        .count();

    // **Title Case, and not one word in it lower** — the bar the reader's own two lines clear.
    (raised as f64 / cased.len() as f64) >= 0.8
}

/// **The marks both readings read** (task `00410`).
///
/// A name's length, a signature, a definition, a terminal mark and an italic span are facts about the line and not
/// about its letters, so the page reading and the case reading take the same answer from them — the page decides
/// *which* lines are read and the marks decide which of those are titles. Measured over **17 601** candidate lines:
/// the page reading moves **253** and the case reading **402**, meeting on **20** of the **675** where either fires.
#[must_use]
pub fn carries_the_marks(line: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();

    words.len() > NAME_WORDS
        && !is_a_signature(line)
        && is_a_definition(line).is_none()
        && !line.ends_with(['.', '!', '?'])
        && !line.contains('_')
}

/// **A long title held as prose becomes the heading it is**, and the fact is what is below it (task `00362`).
///
/// **A caption is separated from a title by what is under it, and not by what it is.** The band measurement splits the
/// **90** lines **76** standing alone against **14** running into the line beneath them, and those **14** are the same
/// **14** the cap was calibrated on — so the two readings agree on the same facts and only the standalone ones move.
///
/// **The page's own lines are already one block**, because [`push_prose`] joins consecutive prose into a paragraph — so
/// the title is read off the **first line** of a block and the rest of the block is the paragraph under it. A title
/// with nothing below it has no fact to read, and stays where it was read from.
///
/// **The page's type leads this read** (task `00410`, the reader, 2026-12-26: *"size, alone, body underneath"*): where
/// the chapter carries a scale, a line the page set above its own body is the heading it is even when the case bar
/// holds it, and `Scale::case_only()` leaves the case reading the only one — measured over **17 601** candidate lines
/// the two meet on **20** of the **675** where either fires, so the fallback is not a corner case.
fn promote_long_titles(blocks: Vec<Block>, scale: &crate::typography::Scale) -> Vec<Block> {
    blocks.into_iter().flat_map(|block| promote_one(block, scale)).collect()
}

fn promote_one(block: Block, scale: &crate::typography::Scale) -> Vec<Block> {
    match block {
        // **Both facts fire where the chapter carries a scale, and the case reading stands alone where it does
        // not** (task `00410`, `Scale::reads_as_title`). The page's size ranks the line and the letters decide
        // whether it is a name, measured at **40** lines the page's size alone admitted across two books and none of
        // them a title.
        Block::Prose(lines) if lines.len() > 1 && scale.reads_as_title(&lines[0]) => {
            let head = Block::Heading(lines[0].clone());
            let under = promote_long_titles(vec![Block::Prose(lines[1..].to_vec())], scale);
            std::iter::once(head).chain(under).collect()
        }
        other => vec![other],
    }
}

/// The line before this one, when it is a **title's first half** and the run-in below completes it
/// (task `00341`).
///
/// **A heading above the line is not a first half** — the heading closed the block the run-in would
/// otherwise continue. **A long display line is not one either**: a sentence wrapped in small caps is
/// capitals-only for the same reason a title is, and [`WRAPPED_TITLE_WORDS`] is what tells them apart.
fn wrapped_first(blocks: &[Block]) -> Option<&str> {
    let previous = match blocks.last() {
        Some(Block::Prose(lines)) => lines.last().map(String::as_str),
        // **A definition is not a title's first half** (task `00399`), on the same reasoning [`first_line`] gives:
        // a key-terms page prints one term per line and the line below it is the next term, not the rest of this one.
        Some(Block::Heading(_)) | Some(Block::Definition { .. }) | None => None,
    };

    previous.filter(|line| capitals_only(line) && line.split_whitespace().count() <= WRAPPED_TITLE_WORDS)
}

/// One title from the two halves, **and the join is the book's own vocabulary's decision** (task `00315`).
///
/// `00312` could not decide it by hand and said so: `CONSERVATION OF ANGULAR MO` + `MENTUM:` is one word where
/// `CONSERVATION OF ELECTRICAL` + `CHARGE:` is two, and a space in the wrong one of them yields `MO MENTUM` or
/// `ELECTRICALCHARGE`. `Words::prints_join` answers it from the pages — the book prints `momentum` and does not
/// print `electricalcharge` — which is the fact the fold was missing.
fn join_halves(first: &str, run_in: &str, words: &Words) -> String {
    let joined = if words.prints_join(first, run_in) {
        format!("{first}{run_in}")
    } else {
        format!("{first} {run_in}")
    };

    joined.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Take the last line out of the open prose block, and the block with it when nothing is left in it.
///
/// The first half is in the prose because nothing promoted it before the run-in below arrived, so folding the
/// pair into one heading has to empty it out of the paragraph it was dangling at the foot of.
fn pop_prose_line(blocks: &mut Vec<Block>) {
    let emptied = match blocks.last_mut() {
        Some(Block::Prose(lines)) => {
            lines.pop();
            lines.is_empty()
        }
        _ => false,
    };

    if emptied {
        blocks.pop();
    }
}

/// **A line that opens in full capitals is a caption, a footnote or a credit** (task `00362`), and the first three words
/// are where the page puts it: a caption's opening words are set in capitals and its own body is not, `footnote:[…]`
/// opens the same way, and so does an author credit. A word of **two** letters and more is required, so an article or an
/// initial in the head of a title does not hold it.
fn opens_in_capitals(line: &str) -> bool {
    line.split_whitespace()
        .take(3)
        .any(|word| {
            let letters: Vec<char> = word.chars().filter(|character| character.is_alphabetic()).collect();
            letters.len() >= 2 && letters.iter().all(|character| character.is_uppercase())
        })
}

/// A line in capitals with no closing punctuation — a section label, or the first half of one that wrapped.
pub fn capitals_only(line: &str) -> bool {
    let cased: Vec<char> = line.chars().filter(|character| character.is_alphabetic()).collect();

    !cased.is_empty() && cased.iter().all(|character| character.is_uppercase())
}

/// Whether a line is **display type** — every word in capitals, two words or more, and carrying no
/// terminal mark.
///
/// **One word is a name too**, and the measurement says so: page 155's last line is `ENERGY`, alone, and
/// requiring two left the page out of the display-only test so the whole page fell to prose and fused.
/// The absent terminal mark is what keeps a caption out — a caption set in small capitals closes on a full
/// stop and is content.
fn is_display(line: &str) -> bool {
    capitals_only(line) && !line.ends_with(['.', '?', '!'])
}

/// Whether the line above a run-in is a **title's first half** and not a column line of body text
/// (task `00322`, round 13).
///
/// **The position is not the fact, and the measurement is the page.** `head` is `page.columns.len() >= 2`
/// (`chunk.rs:322`) and `extract::engine::columns` returns two columns on **333 of 365** pages of this book,
/// so the guard fired on nearly every page and fused the page's **first two kept lines** into one heading.
/// On an ordinary body page those two lines are consecutive lines of one wrapped sentence: page 23 keeps
/// `The character of Salviati argued for Galileo's` and `ideas and Simplicio for those of Aristotle, while`
/// — one sentence, one column — and the fallback printed `## <line 0> <line 1>` over the prose below it.
/// Counted over the 357 chunks: **197** headings run past 70 characters carrying no internal mark, and
/// **69** of them sit on a chunk that opens mid-sentence.
///
/// **What separates the two is the length of the first half**, measured on the pairs themselves. A title
/// wraps after a word or two — `Conservation` is **1** word and **12** characters, `Frame of` is **2** and
/// **9** — while a body line fills the column it prints in: page 23's first line is **6** words and **45**
/// characters, and the book's body lines run **40–59** and **87–145**. Two words is the calibration, and
/// it is the same reading `is_display` takes of a name: a title is short, a sentence is not.
///
/// **Two wider readings were measured and both are worse**, over all 357:
///
/// - taking **every** run-in line (`head_run_in(first).is_some()`) restores the glossary's terms — the
///   all-caps run-in class stays at **5** — but puts **10** more chunks back on a mid-sentence opening
///   (**31 → 41**), because a definition's first half is then the heading over the rest of it.
/// - capping that at **four** words lands between them (**35** and **20**), which buys neither.
///
/// So the run-in arm is **named, not taken**: the glossary's `ANGLE OF SHEAR: The angle of deformation…`
/// stays a bare line under variant one and is round 14's, not this gate's.
fn joins_a_title(first: &str) -> bool {
    // **A line of initials is not a title, in either arm** — `G. H` is every word in capitals, so it reaches
    // [`is_display`] and comes in as a heading even when [`is_a_name`] refuses it. Both arms read the same rule.
    if is_a_signature(first) {
        return false;
    }

    is_display(first) || (first.split_whitespace().count() <= 2 && is_title_shape(first))
}

/// Whether a line has the shape of a **title** rather than a sentence (task `00322`).
///
/// Two facts, both the book's own: it **does not open lowercase**, and it **carries no terminal mark**.
/// Page 78 keeps one line — `acceleration must have an inverse relationship. This can be illustrated by
/// performing a simple` — and it came back as the chunk's only heading, because the model's sub-title test
/// is the position and the position said sub-title. The line is a body sentence cut in half by the text
/// layer: the column beside it prints first, so a sentence's tail lands on the next page's head. A title
/// opens with a capital and closes on none of `.`, `!`, `?`, and the two readings disagree nowhere else on
/// this book.
fn is_title_shape(line: &str) -> bool {
    !line.chars().next().is_some_and(char::is_lowercase) && !line.ends_with(['.', '!', '?'])
}

/// **A heading is a name, and a name is short** — the reader's review of the assembled edition, 2026-12-20: *"for any
/// problem you see in that adoc that can ONLY be solved with a vision pass then that's the only things we don't put
/// rules for so that it doesn't turn into special workarounds, but only deterministic rules."*
///
/// **One test, and the measurement is why it is one.** *Science of Everyday Things, Volume 2* carries **1 278**
/// headings; **14** of them are lines the reader would not call a title — a caption running the column it prints in,
/// a paragraph promoted above the prose it belongs to, a definition cut off at the page's edge — and **every one of
/// the 14** runs past [`NAME_WORDS`], while **0** of the other **1 264** does.
///
/// **Two further tests were written and dropped**, because neither was carried by a measurement and one of them broke
/// a name the book prints: `heading(Form::Markdown, 3, "deep")` opens lowercase and is a title. The three together
/// failed on the same **14**, so the extra two bought nothing and cost a correct heading.
///
/// **The count is the one [`WRAPPED_TITLE_WORDS`] already sets**, and it is not fitted to a page: the same constant
/// was calibrated on the pairs at page 244, whose caption runs **13** and **15** words against titles of **3 to 5**.
pub fn is_a_name(title: &str) -> bool {
    let words: Vec<&str> = title
        .split_whitespace()
        .filter(|word| word.chars().any(|character| character.is_alphabetic()))
        .collect();

    // **One letter is an initial, not a name.** A photo credit split across lines
    // (`(Photograph by Lester` / `V` / `Bergman/Corbis…`) promotes the initial
    // alone, and the same happens for `H`, `A`, `F`, `J` — seven in this book.
    // A name of one letter names nothing, in any book.
    if words.len() == 1 && words[0].chars().filter(|c| c.is_alphabetic()).count() == 1 {
        return false;
    }

    // **A line of initials is a signature, and a signature is not a title** (task `00394`, the reader, 2026-12-25:
    // *"part of a name but was isolated in new line as a title!"*). The rule above rejects **one** initial and lets two
    // through, which is exactly how the Britannica's signed-articles list came in as headings: *Articles in This
    // Volume So Signed* prints each article under the signer's initials, and `=== G. H` (line **158**) sits above
    // `Fo. George Herbert Fowler, F.Z.S., F.L.S., Ph.D.` — the initials of the man named below, promoted to a heading.
    // Measured over every canonical chapter of the six live entries: **102** such lines, **65** on the Britannica's
    // first hundred pages, **16** on its no-text-layer scan, **11** on *Science*, **7** on pages 46-65, **3** on Rumi.
    if is_a_signature(title) {
        return false;
    }

    words.len() <= NAME_WORDS
}

/// **Whether a line is initials and nothing else** — every word one to three capitals, signed or unsigned.
///
/// It carries three things the page produces and none of them is a title: a signer's initials under a signed article,
/// a margin letter of an alphabetical guide (`G` and `H` printed down the side of the list, which the text layer
/// joins into one line), and an editor's initials in a credit. **A single letter is the one-word case** the guard in
/// [`is_a_name`] was calibrated on, so this rule **includes** it rather than sitting beside it.
#[must_use]
pub fn is_a_signature(line: &str) -> bool {
    let words: Vec<&str> = line
        .split_whitespace()
        .map(|word| word.trim_matches(['.', ',']))
        .filter(|word| !word.is_empty())
        .collect();

    if words.is_empty() {
        return false;
    }

    words.iter().all(|word| {
        let letters: Vec<char> = word.chars().filter(|character| character.is_alphabetic()).collect();

        (1..=3).contains(&letters.len()) && letters.iter().all(|character| character.is_uppercase())
    })
}

/// **Whether a line is a definition and not a heading** — a term set off at the line's head, closed by a colon,
/// with the explanation after it (task `00399`).
///
/// **The reader, 2026-12-24:** *"these do not look like titles, they are physics definitions such that Name of Term:
/// Scientific explanation of physics term. So this needs to be detected rather than fix. There is nothing to fix
/// here, because it's not a title!!"*
///
/// ## The colon is the fact, and the measurement is the split
///
/// Over *Science of Everyday Things*, Volume 2, [`run_in`] at offset 0 finds **423** lines closed by a **colon** and
/// **79** closed by a **full stop**. Every colon-closed line is a `TERM: explanation` pair — page 17 prints
/// `ABSOLUTE: Fixed; not dependent on anything else.` and `CALIBRATION: The process of checking and correcting…` —
/// and every full-stop line is a heading with prose or a photo credit under it: `METRIC VS. BRITISH. Scientists
/// almost always use`. **A test on the capitals alone would demote the second class**, and the book prints **1 064**
/// all-capital headings against **26** carrying a colon, so the capitals carry almost nothing.
///
/// ## What the detection costs, measured
///
/// **459** of the **1 348** headings the canonical edition marks are printed by the page as `TERM: explanation`, so
/// **34.1 %** of them stop being headings and **889** stay headings. The two heaviest chapters are *Thermodynamics*
/// (**90**) and *Thermal Expansion* (**60**), which is where the book's key-terms apparatus sits — **61** of the
/// **366** pages carry a *Key Terms* rubric.
///
/// ## The reader's own five are three of these
///
/// `ACCELERATION CENTER OF GRAVITY` is the page's `ACCELERATION:` and `CENTER OF GRAVITY:` printed apart on page
/// 133, and `APERTURE DIFFRACTION` is `APERTURE:` and `DIFFRACTION:` in the Light chapter. **The fusion was two
/// definitions read as one title**, and the colon ends both of them, so the detection settles the cause rather than
/// patching the symptom. The other two — an equation and a chapter's own name — are not definitions and stay as
/// they are, because the reader's rule is that a claim about the edition is measured and not asserted.
///
/// **The explanation has to be there.** A term closed by a colon with nothing after it is the page's own label and
/// not a definition of anything, so [`is_a_definition`] returns `None` and the line keeps whatever reading it had.
#[must_use]
pub fn is_a_definition(line: &str) -> Option<(String, String)> {
    let captured = run_in().captures(line)?;
    let whole = captured.get(0)?.as_str();

    // **The match has to begin at the line's head**, for the reason [`head_run_in`] gives: a run-in found further
    // in is body text, and `is_match` alone would take either.
    if captured.get(0)?.start() != 0 {
        return None;
    }

    let term = captured.get(1)?.as_str().trim();
    // **The match begins at offset 0**, checked above, so the match's own end is the line's offset into it.
    let explanation = line[captured.get(0)?.end()..].trim();

    if term.is_empty() || explanation.is_empty() {
        return None;
    }

    // **The separator is read off the match itself**, between the term the pattern took and the boundary it
    // captured — the same slice [`head_run_in`] takes, and the same fact.
    let separator = &whole[captured.get(1)?.end()..whole.len() - captured.get(2)?.as_str().len()];

    if !separator.starts_with(':') {
        return None;
    }

    Some((term.to_string(), explanation.to_string()))
}

/// **The panel is lifted off the prose line the page printed it against** (the reader, 2026-12-24: *"After the
/// paragraph"*).
///
/// The text layer reads a page's side column and its body column as **one line** where the two meet, so the body's
/// last word and the panel's first entry arrive fused — page 240 of *Science of Everyday Things*, Volume 2 prints
/// `changes as well. This makes possible much quickABSOLUTE ZERO: The temperature,`. [`is_a_definition`] returns
/// `None` on it, which is right: the fused line is the defect and not an entry. The reader's ruling is where the
/// panel sits, and this is the leg that carries it out — the prose closes where the body's prose ends, the entry is
/// read as the entry the page printed, and the panel stands **after** the paragraph.
///
/// **Two guards, and each is the page's own fact.** The transition is **inside a word**, because two columns run
/// together leave no space between them and `…the Newton: A…` has one. The term carries **no lowercase letter**, so
/// a mixed-case name before a colon stays prose and not an entry. Measured over the six assembled editions:
/// **5** lines of *Science of Everyday Things* carry the fusion and **0** of the other five.
#[must_use]
pub fn lifts_a_definition_off(line: &str) -> Option<(&str, &str)> {
    let characters: Vec<char> = line.chars().collect();

    for index in 1..characters.len() {
        if characters[index - 1].is_whitespace()
            || !characters[index - 1].is_lowercase()
            || !characters[index].is_uppercase()
        {
            continue;
        }

        let tail: String = characters[index..].iter().collect();
        let at = line.len() - tail.len();

        if let Some((term, _)) = is_a_definition(&tail) {
            if term.chars().all(|character| !character.is_lowercase()) {
                let prose = line[..at].trim_end();

                if !prose.is_empty() {
                    return Some((prose, line[at..].trim()));
                }
            }
        }
    }

    None
}

/// Append `text` to the open prose block, or open one.
fn push_prose(blocks: &mut Vec<Block>, text: &str) {
    match blocks.last_mut() {
        Some(Block::Prose(open)) => open.push(text.to_string()),
        // **A definition's explanation runs onto the lines under the term** (task `00399`). Page 17 of *Science of
        // Everyday Things* prints `CALIBRATION:` and the rest of its definition on the lines below it, so the
        // explanation is one run and not a paragraph standing beside the term it explains.
        Some(Block::Definition { explanation, .. }) => {
            if !explanation.is_empty() {
                explanation.push(' ');
            }

            explanation.push_str(text);
        },
        _ => blocks.push(Block::Prose(vec![text.to_string()])),
    }
}

/// The run-in at a line's **head**, as the title and whatever prose follows it.
///
/// `None` when no run-in starts the line.
///
/// **The title runs past the first terminator when the rest opens with more capitals closed by one**
/// (task `00312`). Measured over the 357 chunks: **7** carried a heading cut in half — the pattern closing
/// at the first period or colon while the title runs on. `METRIC VS. BRITISH. Scientists almost always use`
/// (p14, one line) promoted `## METRIC VS` with `BRITISH. Scientists…` dangling at the head of the paragraph
/// under it; `AMERICA AND CHINA: FRAME` / `OF REFERENCE IN PRACTICE.` (p10, wrapped across two lines) did the
/// same. The fold takes every same-line continuation: `METRIC VS. BRITISH` becomes the whole title and
/// `Scientists…` the prose under it. The glossary's term-and-definition shape is untouched — `CONSERVATION
/// OF MASS: A physical principle…` — because the rest is mixed case and the fold never fires.
fn head_run_in(line: &str) -> Option<(String, &str)> {
    let first = run_in().captures(line)?;
    let match_span = first.get(0)?;

    // The match has to begin at offset 0: a run-in found further in is body text, and `is_match` alone
    // would take either.
    if match_span.start() != 0 {
        return None;
    }

    let mut title = first.get(1)?.as_str().to_string();
    // The terminator that closed the title so far, taken from the match itself: the title, then the
    // terminator, then the boundary the pattern captured.
    let mut separator =
        &match_span.as_str()[first.get(1)?.end()..match_span.end() - first.get(2)?.as_str().len()];

    let mut rest = &line[match_span.end()..];

    // **Every continuation folds into the title** (task `00312`), while the rest keeps opening with
    // capitals closed by a terminator. `METRIC VS.` takes `BRITISH.`; a mixed-case rest — a definition, a
    // paragraph — ends the fold where the title ended. The continuation pattern is **uncapped**, because
    // the p276 caption's continuation runs to 8 tokens, past the first match's cap of 7.
    loop {
        let trimmed = rest.trim_start();
        let captures = match run_in_continuation().captures(trimmed) {
            Some(captures) => captures,
            None => break,
        };
        let continuation_span = captures.get(0)?;
        if continuation_span.start() != 0 {
            break;
        }

        title = format!("{title}{separator} {}", captures.get(1)?.as_str());
        separator = &continuation_span.as_str()
            [captures.get(1)?.end()..continuation_span.end() - captures.get(2)?.as_str().len()];
        rest = &trimmed[continuation_span.end()..];
    }

    // **A cut whose title is one letter is not a cut** (the reader, 2026-12-26: *"Edwin H Armstrong / H is still
    // in a new line of its own. So it seems you did not solve this problem"*).
    //
    // The page prints one paragraph and one of its lines opens `H. Armstrong (1890-1954). This was FM, or frequency
    // modulation…` — *Science of Everyday Things*, Volume 2, page **339**, the whole paragraph one text line at
    // x **154**. The run-in pattern reads `H.` as a title and the sentence after it as the prose under it, and the
    // write then refuses the heading — [`is_a_name`] reads one letter as an initial and not a name — so the words
    // came back as **two** paragraphs with `H` alone between them and the period gone, because the terminator is
    // consumed by the pattern. Measured over the six assembled editions: **35** lines are a lone single letter —
    // *Science* **8**, the Britannica's first hundred **20**, its scan **3**, Rumi **2**, pages 46-65 **2** — and
    // the same shape carries the photo credit `(Photograph by Lester` / `V` / `Bergman/Corbis…`.
    //
    // **The read is narrowed, not the write.** [`is_a_name`] as a whole would refuse every cut past
    // [`NAME_WORDS`] tokens, and the earlier win is exactly that: a caption whose continuation runs past the
    // pattern's cap of **7** folds whole and prints as one title (task `00312`, page 276), which is a real
    // heading and stayed one when [`is_a_long_title`] was tested against it. What an initial cannot carry is the
    // break itself, so the cut is refused on that fact alone and every other cut is left where it was.
    if title.chars().filter(|character| character.is_alphabetic()).count() <= 1 {
        return None;
    }

    Some((title, rest.trim_start()))
}

/// Whether the run-in's rest is the **title's continuation on the next line** (task `00312`).
///
/// `AMERICA AND CHINA: FRAME` prints on one line with the title's second half on the next —
/// `OF REFERENCE IN PRACTICE. An old joke…` — so taking the first half as a heading truncates it and leaves
/// the rest dangling in the prose under it. The pair is prose and the title survives verbatim inside it, the
/// way the sample keeps `Conservation of Linear Momentum: Rifles and Rockets`. The rest has to be capitals
/// with no prose mixed in, and the next line has to open with a capital: a mixed-case rest is a definition
/// or a paragraph, and the heading stands.
fn wraps_ahead(rest: &str, next: Option<&&str>) -> bool {
    !rest.is_empty()
        && capitals_only(rest)
        && next.is_some_and(|line| line.trim().chars().next().is_some_and(char::is_uppercase))
}

/// Mark a title the model returned as a heading, **located** in the prose.
///
/// `None` when the title does not locate, which is the honest reading: `assemble.py` inserted the
/// fragments it could find and dropped the rest, and a heading placed at a guessed offset would sit in
/// the wrong sentence.
pub fn promote(prose: &str, title: &str, form: Form) -> Option<String> {
    let (start, after) = locate(prose, title)?;

    Some(marked(prose, start, after, title, form))
}

/// A sub-title the page's own reading placed at **one end of a paragraph** (task `00322`, round 11).
///
/// **The book's sub-titles wrap, and the text layer fuses the pair into the prose.** Page 19 prints
/// `The Birth of Physics in` on one line and `Greece` on the next, and `join_lines` puts them back together
/// as one string at the **foot** of the paragraph above — `…the most basic science—physics. The Birth of
/// Physics in Greece`. The same page prints `The Place of Physics in the` / `Sciences` at the **head** of the
/// paragraph under it. Both are the author's sub-title, both read by the layout model as `paragraph_title`
/// at **0.944** and **0.942**, and neither is a line the page carries whole, so `classify`'s line test never
/// sees one.
///
/// **The guard is the paragraph's own ends, and the measurement is why.** Locating a title anywhere in a
/// paragraph is not enough: the model reads `CONCEPT` as a `paragraph_title` on page 9, and `CONCEPT`
/// squeezed is the same character sequence as the `concept` in `…the concept of concepts…` on page 19's own
/// paragraph — so an unguarded locate split that sentence in two and promoted a common noun to a heading.
/// A fused sub-title sits at an end of the paragraph it was printed on, because the pair it wrapped over is
/// the paragraph's last lines or its first, so **the title occupies one end** and the split leaves one side
/// empty. A title found between two prose runs is not that shape and is left where it is.
pub fn promote_edge(prose: &str, title: &str, form: Form) -> Option<String> {
    let (start, after) = locate(prose, title)?;
    let head = prose[..start].trim();
    let tail = prose[after..].trim();

    if !head.is_empty() && !tail.is_empty() {
        return None;
    }

    // **A title at the head has to leave a sentence behind it, and the measurement is page 27** (task
    // `00322`, round 11). The page prints `Density and Volume DENSITY AND VOLUME` — the running head fused to
    // the capitals title block — above `Density and volume are simple topics, yet in order to work…`, and the
    // case-folded comparison took the sub-title out of the **front of that sentence**, leaving
    // `are simple topics…` as the paragraph. The sub-title is the sentence's own subject there, not a heading
    // over it, and the tell is the same one `is_body_continuation` reads: the text after it opens lowercase.
    if head.is_empty() && tail.chars().next().is_some_and(char::is_lowercase) {
        return None;
    }

    Some(marked(prose, start, after, title, form))
}

/// Split a paragraph at **every** sub-title the page's own reading placed at one of its ends.
///
/// **A paragraph can carry two, and the measurement is why.** Page 19's body paragraph opens on
/// `The Place of Physics in the Sciences` and closes on `The Birth of Physics in Greece` — both
/// `paragraph_title`, at **0.944** and **0.942** — and the first version of this leg promoted the head and
/// left the foot buried, because one `find_map` takes one title per paragraph. Measured over the 357 chunks:
/// **15** changed, and `The Birth of Physics in Greece` was still the paragraph's tail in the one chunk where
/// both ends carried a sub-title.
///
/// **The pass count is bounded, and it ends.** Every pass either splits a block into more blocks or turns one
/// into a heading, and a heading is never split again — so a paragraph of `n` sub-titles is split at most
/// `n` times and the loop runs out. The bound is the page's own sub-title count, measured at **four** on
/// page 19.
pub fn promote_edges(paragraph: &str, titles: &[String], form: Form) -> Vec<String> {
    let mut blocks: Vec<String> = vec![paragraph.to_string()];

    for _ in 0..titles.len() + 1 {
        let current = std::mem::take(&mut blocks);
        let mut changed = false;

        for block in current {
            // **A heading is not split again** — the same policy `mark_topics` keeps, and the reason the loop
            // ends: the display head a page's own reading produced is already marked.
            if syntax::carries_a_mark(&block, form) {
                blocks.push(block);
                continue;
            }

            match titles.iter().find_map(|title| promote_edge(&block, title, form)) {
                Some(marked) => {
                    changed = true;
                    blocks.extend(marked.split("\n\n").map(str::to_string));
                }
                None => blocks.push(block),
            }
        }

        if !changed {
            break;
        }
    }

    blocks
}

/// Where a title sits in a paragraph, as byte offsets: the start of the title, and the offset just past
/// its closing period. `None` when the title does not locate.
fn locate(prose: &str, title: &str) -> Option<(usize, usize)> {
    let (haystack, offsets) = squeezed(prose);
    let (needle, _) = squeezed(title);
    if needle.is_empty() {
        return None;
    }

    let at = find(&haystack, &needle)?;
    let start = *offsets.get(at)?;
    // The byte offset just past the matched run, so the heading takes the title and no more.
    let mut after = offsets.get(at + needle.len()).copied().unwrap_or(prose.len());

    // The title's own closing period belongs to the heading: `ELECTRIC CHARGE.` marks the title and the
    // prose after it does not open on the punctuation.
    while prose[after..].starts_with('.') {
        after += 1;
    }

    Some((start, after))
}

/// **A run-in heading is one level below the page's own headings** (task `00336`, leg D). `chunk.rs` writes the
/// page's `paragraph_title` headings at level 2, so a heading found inside a paragraph is level 3 — the depth
/// the reader's point 1 asked for, and the one the tree had none of: `###` read **0** over the **363** chunks.
const RUN_IN_LEVEL: usize = 3;

/// **The level comes from position, not from the label** (task `00336`, leg D).
///
/// `promote`, `promote_edge` and `promote_edges` are the only routes that reach a heading **located inside a
/// paragraph**, so they are the ones that write [`RUN_IN_LEVEL`]. Measured before the change: `#` **363**,
/// `##` **1 298** and **`###` 0** over the **363** chunks — every heading in the book was written at one depth,
/// so the tree carried no depth in it. `regions.rs:54` keeps `TITLE_LABELS` to `paragraph_title` alone for the
/// same reason: a `doc_title` on page 9 is the running head, and the label does not say which of the two it is.
fn marked(prose: &str, start: usize, after: usize, title: &str, form: Form) -> String {
    let head = prose[..start].trim();
    let tail = prose[after..].trim();
    let heading = syntax::heading(form, RUN_IN_LEVEL, title.trim());

    match (head.is_empty(), tail.is_empty()) {
        (true, true) => heading,
        (true, false) => format!("{heading}\n\n{tail}"),
        (false, true) => format!("{head}\n\n{heading}"),
        (false, false) => format!("{head}\n\n{heading}\n\n{tail}"),
    }
}

/// The text with its whitespace removed and its case folded, and the **byte offset of every surviving
/// character** in the original.
///
/// The offsets are what let a match found in the squeezed text be placed back in the page: without them
/// the heading would go in at a position counted in a string the page is not written in.
///
/// **Both sides are characters, and the measurement is why.** The first version kept the squeezed text as a
/// `String` and indexed the offset table by the byte position `find` returned, which is the same index only
/// while every surviving character is one byte. Page 19's own paragraph carries an em dash — `…the most
/// basic science—physics. The Birth of Physics in Greece` — and the three-byte character shifted the table
/// by two, so the heading was placed four characters late and the paragraph above it came back ending on
/// `The B`. A `Vec<char>` on both sides makes the index one thing.
fn squeezed(text: &str) -> (Vec<char>, Vec<usize>) {
    let mut out: Vec<char> = Vec::new();
    let mut offsets = Vec::new();
    let mut offset = 0;

    for character in text.chars() {
        if !character.is_whitespace() {
            out.push(character.to_ascii_uppercase());
            offsets.push(offset);
        }
        offset += character.len_utf8();
    }

    (out, offsets)
}

/// The position of the first run of `needle` in `haystack`, as an index into both.
fn find(haystack: &[char], needle: &[char]) -> Option<usize> {
    if needle.len() > haystack.len() {
        return None;
    }

    (0..=haystack.len() - needle.len()).position(|at| &haystack[at..at + needle.len()] == needle)
}

/// **A heading the page split across two lines is one heading** (task `00326`, Round 5).
///
/// The reader's own case, measured on *Science of Everyday Things — Volume 2*: the page prints
/// `Buoyancy: Volume and` and, three lines under it, `Density` — one section name wrapped, and the book carried two
/// headings and two anchors for it. The join takes **three facts, all of them the page's own**: the two headings sit
/// at the **same level**, the first **ends on a wrap word**, and the second is a **title shape** of no more than three
/// words.
///
/// **An initial is not a wrap word.** `R. A` and `R. A. Nicholson` in the poetry book are the same name split, and
/// the first ends on `A`, which a naive reading of a short final token takes as a function word — so the test asks for
/// a word of **three characters or more**, which every entry of [`WRAP_WORDS`] carries and no initial does. Measured
/// over the six live books: **1** pair joins, and it is the reader's.
pub fn join_a_split_heading(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut written: Vec<String> = Vec::with_capacity(lines.len());

    let mut index = 0usize;

    while index < lines.len() {
        let line = lines[index];
        let level = syntax::level_of(line.trim_start());

        // **The heading beside it sits under a blank line**, because the page's blocks are separated by one — so the
        // pair is read past the gap and the gap is not what decides it.
        let mut probe = index + 1;

        while probe < lines.len() && lines[probe].trim().is_empty() {
            probe += 1;
        }

        let following = lines.get(probe).and_then(|next| syntax::level_of(next.trim_start()));

        let joins = level
            .zip(following)
            .map(|(above, below)| {
                above == below
                    && is_a_split_continuation(lines[probe].trim_start())
                    && (ends_on_wrap_word(line.trim_start()) || neither_name_is_in_capitals(line, lines[probe]))
            })
            .unwrap_or(false);

        // **The level of the heading that survives is the level it was printed at**, so the mark is rebuilt from it
        // and the reader's own copy keeps the depth the page gave the name.
        let depth = level.unwrap_or(1);

        if joins {
            // **The first heading keeps its own mark and the second keeps nothing** — the page printed one name, and
            // the mark under the tail would name a heading that no longer exists.
            written.push(format!(
                "{} {} {}",
                "=".repeat(depth),
                syntax::strip_marks(line.trim_start(), Form::AsciiDoc).trim(),
                syntax::strip_marks(lines[probe].trim_start(), Form::AsciiDoc).trim()
            ));

            index = probe + 1;

            continue;
        }

        written.push(line.to_string());
        index += 1;
    }

    written.join("\n")
}

/// **Whether both names are printed in the book's own mixed case** (task `00326`, the reader, 2026-12-26:
/// *"does the original PDF shape appear in other ebooks as well and can deterministically be resolved?"*).
///
/// [`WRAP_WORDS`] holds the words a name set in **capitals** does not end on, because the display lines print that
/// way — the book prints **1 125** of its **1 346** `## ` headings in capitals, which is the page's own form and not
/// a defect of a name. A name in **mixed case** wraps on a content word instead: *Machines and Classical* over
/// *Mechanics*, *When the Temperature* over *Changes*, *What Makes the Glass* over *Shatter*. So a pair is one name
/// when **neither** side is set in capitals, and the test is measured to separate **3** of the **13** same-level
/// pairs on the reader's book from the **10** that are two names — every one of which carries a capital side.
fn neither_name_is_in_capitals(above: &str, below: &str) -> bool {
    !capitals_only(above) && !capitals_only(below)
}

/// **Whether a heading line is the tail of the name above it** — a title shape of three words or fewer.
fn is_a_split_continuation(line: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();

    words.len() <= 3 && is_title_shape(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The tests run without a vocabulary**, so the fold's join takes a space.
    ///
    /// `classify` takes the book's own words to decide whether a wrapped title joins with a space or without
    /// one, and a test that has no pages has no book to read them from. The tests below that need the decision
    /// call [`super::classify`] directly with words built from the page's own lines.
    fn classify(lines: &[&str], head: bool, titles: &[String]) -> Vec<Block> {
        super::classify(lines, head, titles, &Words::from(&[]))
    }

    /// **A fragment of a word is not a defined term** (task `00405`, the reader's place, 2026-12-26: *"29.11.2
    /// section in adoc book / d / B a rock band.. / Does this seem proper?"*). Page 309 prints `120 dB: a rock band,
    /// for instance, can generate` on one line; the edition carried `…much louder than 120 d` over `B: a rock band…`
    /// and read the fragment `B` as a term, so the description mark landed on it.
    #[test]
    fn a_fragment_of_a_word_below_a_sentence_is_not_a_defined_term() {
        let words = Words::from(&[
            "Of course, sounds can be much louder than 120 d",
            "B: a rock band, for instance, can generate sounds of 125 dB",
        ]);

        let blocks = classify_with(
            &[
                "Of course, sounds can be much louder than 120 d",
                "B: a rock band, for instance, can generate sounds of 125 dB",
            ],
            false,
            &[],
            &words,
            &crate::typography::Scale::case_only(),
            &crate::panels::Panels::case_only(),
            &crate::halves::Halves::case_only(),
        );

        assert!(
            blocks.iter().all(|block| !matches!(block, Block::Definition { .. })),
            "no entry was written off a fragment: {blocks:?}"
        );
    }

    /// **A word above a term keeps the entry** (task `00405`, the regression). Page 289 prints
    /// `…subject to constructive or destructive inter-` over `PERIOD: For wave motion…`, and run without the
    /// fragment bound the rule took that entry from `PERIOD::` to `=== PERIOD` with its explanation left under it.
    #[test]
    fn a_word_above_a_term_is_not_a_fragment_of_it() {
        let words = Words::from(&["interperiod, and the interference"]);

        let blocks = classify_with(
            &[
                "Visible light is subject to constructive or destructive inter",
                "PERIOD: For wave motion, a period is the amount of time",
            ],
            false,
            &[],
            &words,
            &crate::typography::Scale::case_only(),
            &crate::panels::Panels::case_only(),
            &crate::halves::Halves::case_only(),
        );

        assert!(
            matches!(blocks.last(), Some(Block::Definition { .. })),
            "the key-terms entry keeps its mark: {blocks:?}"
        );
    }

    /// **The page's own entries keep their mark** (task `00405`). A key-terms entry sits under a line the page
    /// closed, so there is no case change inside the pair and the entry is still an entry — the **172** the
    /// carried book prints in capitals are the measurement this keeps.
    #[test]
    fn a_term_under_a_closed_line_is_still_a_defined_term() {
        let words = Words::from(&["A measure of inertia, indicating a change in velocity."]);

        let blocks = classify_with(
            &[
                "A measure of inertia, indicating a change in velocity.",
                "MASS: A measure of inertia",
            ],
            false,
            &[],
            &words,
            &crate::typography::Scale::case_only(),
            &crate::panels::Panels::case_only(),
            &crate::halves::Halves::case_only(),
        );

        assert!(
            matches!(blocks.last(), Some(Block::Definition { .. })),
            "the page's entry is still an entry: {blocks:?}"
        );
    }

    /// The sample chunk's headings are all run-ins in the page text.
    #[test]
    fn a_line_that_is_only_a_run_in_becomes_the_heading() {
        let blocks = classify(&["ELECTRIC CHARGE.", "The conservation of both linear and angular momentum"], false, &[]);

        assert_eq!(blocks[0], Block::Heading("ELECTRIC CHARGE".to_string()), "the closing period is the punctuation, not the title");
        assert!(matches!(&blocks[1], Block::Prose(lines) if lines.len() == 1));
    }

    /// Two run-ins are **two** headings: the sample has four, and merging them would collapse sections.
    #[test]
    fn two_run_ins_are_two_headings_not_one() {
        let blocks = classify(&["CONSERVATION OF MASS.", "ELECTRIC CHARGE."], false, &[]);

        assert_eq!(blocks.len(), 2, "got {blocks:?}");
    }

    /// A run-in **inside** body text keeps the whole line as prose: splitting mid-sentence is
    /// [`super::sentences`]'s job, not this one's.
    #[test]
    fn a_run_in_inside_a_sentence_stays_prose() {
        let blocks = classify(&["Momentum is a property REAL-LIFE APPLICATIONS of a moving body"], false, &[]);

        assert!(matches!(&blocks[0], Block::Prose(_)), "got {blocks:?}");
    }

    /// **The head is the rule**, and the measurement is why: the whole-line rule alone promoted **2** of the
    /// sample's **4** headings over pages 36–37, because `FIRING A RIFLE. The conservation` opens a line
    /// and prose follows it on the same line.
    #[test]
    fn a_run_in_that_opens_a_line_is_the_heading_and_the_rest_is_the_prose_under_it() {
        let blocks = classify(&["FIRING A RIFLE. The conservation", "of linear momentum is reflected in"], false, &[]);

        assert_eq!(blocks[0], Block::Heading("FIRING A RIFLE".to_string()), "got {blocks:?}");
        assert!(
            matches!(&blocks[1], Block::Prose(lines) if lines == &vec!["The conservation".to_string(), "of linear momentum is reflected in".to_string()]),
            "the prose under the heading joins into one block, got {blocks:?}"
        );
    }

    /// **A run-in at the head of a column is the author's title, and the position does not take it**
    /// (task `00322`, round 14). The book is two-column on **333 of 365** pages, so the first line of nearly
    /// every page took the position guard and a glossary entry at the head never reached the run-in arms.
    #[test]
    fn a_run_in_at_the_head_of_a_column_is_the_heading_under_it() {
        let blocks = classify(&["ENERGY. Thermal and electromagnetic energy"], true, &[]);

        assert_eq!(blocks[0], Block::Heading("ENERGY".to_string()), "got {blocks:?}");
        assert!(matches!(&blocks[1], Block::Prose(lines) if lines.len() == 1), "got {blocks:?}");
    }

    /// **The position is not the fact** (task `00322`, round 13). Page 23's first two kept lines are
    /// consecutive lines of one wrapped sentence in one column, and the book is two-column on **333 of 365**
    /// pages, so the guard fired on nearly every page and printed `## <line 0> <line 1>` over the prose
    /// below it. The two lines stay prose.
    #[test]
    fn two_lines_of_one_wrapped_sentence_are_not_a_split_title() {
        let blocks = classify(
            &[
                "The character of Salviati argued for Galileo’s",
                "ideas and Simplicio for those of Aristotle, while",
                "the genial Sagredo sat by and made occasional",
            ],
            true,
            &[],
        );

        assert!(
            matches!(&blocks[0], Block::Prose(lines) if lines.len() == 3),
            "the three lines are one paragraph, got {blocks:?}"
        );
    }

    /// The same page's other case: the title and its prose share one line and the split is at the period.
    #[test]
    fn a_run_in_with_prose_on_the_same_line_is_split_at_the_period() {
        let blocks = classify(&["ELECTRIC CHARGE. The conservation of both linear and angular momentum"], false, &[]);

        assert_eq!(blocks[0], Block::Heading("ELECTRIC CHARGE".to_string()), "got {blocks:?}");
        assert!(matches!(&blocks[1], Block::Prose(lines) if lines.len() == 1), "got {blocks:?}");
    }

    /// `Conservation` and `Laws` print 7 and 6 times over the book, and `Laws` alone is six characters;
    /// the run-in pattern is what tells them apart from ordinary short lines.
    #[test]
    fn the_margin_head_is_not_a_heading() {
        let blocks = classify(&["Conservation", "Laws", "CONSERVATION OF MASS."], false, &[]);

        assert!(matches!(&blocks[0], Block::Prose(_)));
        assert_eq!(blocks.last(), Some(&Block::Heading("CONSERVATION OF MASS".to_string())));
    }

    /// **The head is one title, and the column is the fact that says so** (task `00321`). Page 39 prints
    /// `Conservation` at x **491.8** and `Laws` at **535.4** — the running head's edge, not the body's — and
    /// the second line carries the `:` the run-in pattern needs, so `Laws` alone matched and `## Laws` was
    /// promoted with `Conservation` left dangling above it. `classify` reads lines; the edges are the caller's.
    #[test]
    fn a_title_split_across_two_lines_is_one_heading() {
        let blocks = classify(&["Conservation", "Laws"], true, &[]);

        assert_eq!(blocks, vec![Block::Heading("Conservation Laws".to_string())], "got {blocks:?}");
    }

    /// **A sub-title the run-in pattern cannot see is a heading anyway** (task `00322`). `head_run_in` needs a
    /// `.`/`:` terminator, which `Other Conservation Laws` and `REAL-LIFE APPLICATIONS` carry none of, so both
    /// fell to prose on pages 36–37 while the run-ins around them were promoted — and the committed sample
    /// names **4** headings over the same two pages.
    #[test]
    fn a_sub_title_the_model_labelled_is_a_heading_without_a_terminator() {
        let titles = vec!["Other Conservation Laws".to_string()];
        let blocks = classify(&["In addition to the conservation of energy", "Other Conservation Laws"], false, &titles);

        assert_eq!(
            blocks,
            vec![
                Block::Prose(vec!["In addition to the conservation of energy".to_string()]),
                Block::Heading("Other Conservation Laws".to_string()),
            ],
            "got {blocks:?}"
        );
    }

    /// **The comparison collapses the whitespace on both sides**, because a sub-title set over two lines
    /// arrives in the box as `REAL-LIFE\nAPPLICATIONS` and the page's own text prints it on one line.
    #[test]
    fn a_sub_title_set_over_two_lines_locates_on_one_line() {
        let titles = vec!["REAL-LIFE APPLICATIONS".to_string()];
        let blocks = classify(&["REAL-LIFE APPLICATIONS"], false, &titles);

        assert_eq!(blocks, vec![Block::Heading("REAL-LIFE APPLICATIONS".to_string())], "got {blocks:?}");
    }

    /// The sample's fourth heading, which is a run-in and a sentence opener at once.
    #[test]
    fn a_run_in_closed_by_a_period_is_a_heading() {
        assert_eq!(classify(&["ROCKETING THROUGH SPACE."], false, &[])[0], Block::Heading("ROCKETING THROUGH SPACE".to_string()));
    }

    /// A title the model returned is located and marked, and a title that does not locate is dropped
    /// rather than inserted at a guessed offset.
    #[test]
    fn a_returned_title_is_located_before_it_is_marked() {
        let prose = "REAL-LIFE APPLICATIONS Conservation of Linear Momentum: Rifles and Rockets FIRING A RIFLE.";

        let marked = promote(prose, "Conservation of Linear Momentum: Rifles and Rockets", crate::syntax::Form::Markdown).expect("the title locates");

        assert!(marked.contains("### Conservation of Linear Momentum: Rifles and Rockets"));
        assert_eq!(promote(prose, "A title the page never printed", crate::syntax::Form::Markdown), None);
    }

    /// **A wrapped sub-title fused to the foot of a paragraph is a heading** (task `00322`, round 11). Page 19
    /// prints `The Birth of Physics in` on one line and `Greece` on the next, the model reads the box as
    /// `paragraph_title` at **0.942**, and `join_lines` puts the pair back together at the foot of the
    /// paragraph above it — so the author's sub-title was carried in the prose as the paragraph's tail.
    #[test]
    fn a_sub_title_at_the_foot_of_a_paragraph_becomes_the_heading_under_it() {
        let prose = "…the realm of the most basic science—physics. The Birth of Physics in Greece";

        let marked = promote_edge(prose, "The Birth of Physics in Greece", crate::syntax::Form::Markdown).expect("the sub-title locates");

        assert_eq!(
            marked,
            "…the realm of the most basic science—physics.\n\n### The Birth of Physics in Greece",
            "got {marked:?}"
        );
    }

    /// **The same sub-title at the head of the paragraph below it.** Page 19 prints
    /// `The Place of Physics in the` / `Sciences` above `Physics may be regarded as the queen of the
    /// sciences`, read as `paragraph_title` at **0.944**, and the fused pair opened the paragraph.
    #[test]
    fn a_sub_title_at_the_head_of_a_paragraph_is_the_heading_over_it() {
        let prose = "The Place of Physics in the Sciences Physics may be regarded as the queen of the sciences";

        let marked = promote_edge(prose, "The Place of Physics in the Sciences", crate::syntax::Form::Markdown).expect("the sub-title locates");

        assert_eq!(
            marked,
            "### The Place of Physics in the Sciences\n\nPhysics may be regarded as the queen of the sciences",
            "got {marked:?}"
        );
    }

    /// **A wrapped section name is one heading** (task `00318`). Page 40's part opener prints
    /// `KINEMATICS AND` over `PARTICLE DYNAMICS` and the contents page prints the same name as
    /// `KINEMATICS AND PARTICLE` over `DYNAMICS` — two wraps of one title, and neither line carries it whole.
    #[test]
    fn a_wrapped_section_name_is_one_heading() {
        let blocks = classify(&["KINEMATICS AND", "PARTICLE DYNAMICS"], false, &[]);

        assert_eq!(blocks, vec![Block::Heading("KINEMATICS AND PARTICLE DYNAMICS".to_string())], "got {blocks:?}");
    }

    /// **A name the page prints twice is one heading** (task `00318`). Page 40 prints the wrapped name twice,
    /// and one heading per line came back as four.
    #[test]
    fn a_section_name_printed_twice_is_one_heading() {
        let blocks = classify(&["KINEMATICS AND", "PARTICLE DYNAMICS", "KINEMATICS AND", "PARTICLE DYNAMICS"], false, &[]);

        assert_eq!(blocks, vec![Block::Heading("KINEMATICS AND PARTICLE DYNAMICS".to_string())], "got {blocks:?}");
    }

    /// **A section list keeps one name per line** (task `00321`). Page 155 prints `WORK AND ENERGY`,
    /// `MECHANICAL ADVANTAGE AND`, `SIMPLE MACHINES`, `ENERGY` — the second is a wrapped name and joins the
    /// third, and the other three stand.
    #[test]
    fn a_part_opener_keeps_one_heading_per_name() {
        let blocks = classify(&["WORK AND ENERGY", "MECHANICAL ADVANTAGE AND", "SIMPLE MACHINES", "ENERGY"], false, &[]);

        assert_eq!(
            blocks,
            vec![
                Block::Heading("WORK AND ENERGY".to_string()),
                Block::Heading("MECHANICAL ADVANTAGE AND SIMPLE MACHINES".to_string()),
                Block::Heading("ENERGY".to_string()),
            ],
            "got {blocks:?}"
        );
    }

    /// **A sub-title taken out of the front of a sentence leaves the sentence behind it cut** (task `00322`,
    /// round 11). Page 27 prints `Density and Volume DENSITY AND VOLUME` above `Density and volume are simple
    /// topics, …`, and the case-folded comparison took the sub-title out of the sentence's own subject.
    #[test]
    fn a_sub_title_inside_a_sentence_is_not_promoted() {
        let prose = "Density and volume are simple topics, yet in order to work within any of the hard sciences";

        assert_eq!(promote_edge(prose, "DENSITY AND VOLUME", crate::syntax::Form::Markdown), None, "the sub-title is the sentence's subject");
    }

    /// **A paragraph carrying a sub-title at both ends is split at both** (task `00322`, round 11). Page 19's
    /// body paragraph opens on `The Place of Physics in the Sciences` and closes on `The Birth of Physics in
    /// Greece`, both `paragraph_title`, and one title per paragraph left the foot buried.
    #[test]
    fn a_paragraph_carrying_two_sub_titles_is_split_at_both_ends() {
        let titles = vec![
            "The Place of Physics in the Sciences".to_string(),
            "The Birth of Physics in Greece".to_string(),
        ];
        let prose = "The Place of Physics in the Sciences Physics may be regarded as the queen of the sciences …the most basic science—physics. The Birth of Physics in Greece";

        let blocks = promote_edges(prose, &titles, crate::syntax::Form::Markdown);

        assert_eq!(
            blocks,
            vec![
                "### The Place of Physics in the Sciences".to_string(),
                "Physics may be regarded as the queen of the sciences …the most basic science—physics.".to_string(),
                "### The Birth of Physics in Greece".to_string(),
            ],
            "got {blocks:?}"
        );
    }

    /// **A common word inside a paragraph is not a sub-title, and the measurement is why.** The model reads
    /// `CONCEPT` as a `paragraph_title` on page 9, and squeezed `CONCEPT` is the `concept` in page 19's own
    /// paragraph — an unguarded locate promoted a common noun to a heading and split the sentence in two.
    #[test]
    fn a_common_word_between_two_prose_runs_is_not_promoted() {
        let prose = "Webster's defines physics as a science that deals with matter and energy, the concept of which is fundamental";

        assert_eq!(promote_edge(prose, "CONCEPT", crate::syntax::Form::Markdown), None, "the title sits between two prose runs");
    }

    /// **A heading is a name, and a sentence is not one** (task `00322`). Page 78 keeps one line —
    /// `acceleration must have an inverse relationship. This can be illustrated by performing a simple` — and
    /// the model's sub-title test is the position, so the position said sub-title and a body sentence came
    /// back as the chunk's only heading. The shape is the book's own fact: a title opens upper case and
    /// carries no terminal mark, and a sentence does neither.
    #[test]
    fn a_sub_title_that_is_a_sentence_stays_prose() {
        let titles = vec!["acceleration must have an inverse relationship".to_string()];
        let blocks = classify(&["acceleration must have an inverse relationship"], false, &titles);

        assert!(matches!(&blocks[0], Block::Prose(_)), "got {blocks:?}");
    }

    /// **A line the model did not read is a heading on its own shape**, and the display-only branch is what
    /// decides it: `MOMENTUM` on page 41 prints inside the model's `header` region, so it is not a
    /// `paragraph_title`, and the route's own display test takes it.
    #[test]
    fn a_display_line_is_a_heading_without_a_reading() {
        let blocks = classify(&["MOMENTUM"], false, &[]);

        assert_eq!(blocks, vec![Block::Heading("MOMENTUM".to_string())], "got {blocks:?}");
    }

    /// **A signer's initials are not a title, in either arm** (task `00394`, the reader, 2026-12-25: *"part of a name
    /// but was isolated in new line as a title!"*). *Articles in This Volume So Signed* prints `G. H` above
    /// `Fo. George Herbert Fowler, F.Z.S., F.L.S., Ph.D.` — the initials of the man named below — and every word being
    /// in capitals took it through the display arm. Measured over the six live entries: **102** such lines.
    #[test]
    fn a_line_of_initials_is_not_a_heading_in_either_arm() {
        assert!(!is_a_name("G. H"), "the signer's initials name nobody");
        assert!(!is_a_name("A. M. C. A. M. CI"), "and a longer string of them is still initials");
        assert!(is_a_signature("R. A."), "the poetry book's dedication is initials");

        // **A real title keeps its place**, and the guard does not reach it: a word of four letters and more is not
        // an initial, so `SOUND` on the front matter of *Science of Everyday Things* stands as it did.
        assert!(is_a_name("SOUND"), "a word of four letters is a name");
        assert!(is_a_name("MOMENTUM"), "and so is a longer one");

        let blocks = classify(&["G. H", "Fo. George Herbert Fowler, F.Z.S."], false, &[]);
        assert!(matches!(&blocks[0], Block::Prose(_)), "the initials stay prose, got {blocks:?}");
    }

    /// **A long title is a title, and a long caption is not** (task `00362`, the reader, 2026-12-25:
    /// *"Are these titles that are left out and not detected as titles?"*). Both lines are the reader's own, from
    /// `00028_Light and Electromagnetism.adoc`: **11** words at line 52 and **13** at line 58, against the marked
    /// **8** at line 46 where the cap lands.
    #[test]
    fn a_long_title_is_a_heading_and_a_long_caption_is_not() {
        let reader = "Magnets for Projecting Sound: Microphones, Loudspeakers, Car Horns, and Electric Bells";
        assert!(is_a_long_title(reader), "the reader's own section title, {reader:?}");

        // **The cap keeps holding the two classes it was calibrated against** — page 244's captions run **13** and
        // **15** words against titles of **3 to 5**.
        let caption = "A COMMON EXAMPLE OF RESONANCE: A PARENT PUSHES HER CHILD ON A SWING OF SIX WORDS";
        assert!(!is_a_long_title(caption), "a caption in small capitals is content, not a name");

        let credited = "The Science of Everyday Things_ A Book of Real-Life Physics for the Kitchen Table";
        assert!(!is_a_long_title(credited), "an italic book credit carries its own mark");

        let sentence = "The conservation of linear momentum is reflected in the rifles and the rockets";
        assert!(!is_a_long_title(sentence), "a sentence's own words are lower, so the case bar holds it");

        // **A signature is not a long title** — the guard the initials rule reads applies here too.
        assert!(!is_a_long_title("G. H. F. J. B. R. A. M. T. P. F. C. W. M. W. P. W. T. R. H. A. N. A. L. J. M. J. F. E"), "initials of any length");
    }

    /// **The promoted title takes the line and the paragraph keeps its place under it** (task `00362`). Measured
    /// over the whole library before the rule was written: **51** promoted and **544** held, the **14** run-in
    /// lines staying held.
    #[test]
    fn a_standalone_long_title_becomes_the_heading_over_the_prose_under_it() {
        let title = "Magnets for Projecting Sound: Microphones, Loudspeakers, Car Horns, and Electric Bells";
        let blocks = classify(&[title, "A magnet is a piece of iron that has become magnetised"], false, &[]);

        assert_eq!(blocks[0], Block::Heading(title.to_string()), "got {blocks:?}");
        assert!(matches!(&blocks[1], Block::Prose(lines) if lines.len() == 1), "got {blocks:?}");

        // **A caption running into the line beneath it stays held** — the **14** the band measurement found.
        let caption = "THE BIONIC COW Jury Rules Against MTBE and Octane Ratings Across Every Engine Built";
        let held = classify(&[caption, "The jury returned a verdict"], false, &[]);
        assert!(matches!(&held[0], Block::Prose(_)), "a caption in capitals is not promoted, got {held:?}");

        // **A two-line paragraph above a title is not promoted** — the fact is what is *below* a title, and the
        // line above it is the body.
        let paragraph = classify(&["One line of the body text.", "The Conservation of Angular Momentum"], false, &[]);
        assert!(matches!(&paragraph[0], Block::Prose(_)), "got {paragraph:?}");
    }

    /// The spaced-capital case the model returned in `split.json`: `E L E C T R I C C H A R G E` and
    /// `ELECTRIC CHARGE` are the same character sequence once the spaces are out, which is the only
    /// comparison that survives the spaced form.
    #[test]
    fn the_spaced_form_locates_the_closed_title() {
        let prose = "E L E C T R I C C H A R G E . The conservation of both linear momentum";

        let marked = promote(prose, "ELECTRIC CHARGE", crate::syntax::Form::Markdown).expect("the spaced form locates the closed one");

        assert!(marked.starts_with("### ELECTRIC CHARGE"), "got {marked:?}");
    }

    /// The heading lands where the title starts in the page, not where the squeezed text says it is, and
    /// the title's own period does not leak into the prose after it.
    #[test]
    fn the_heading_is_placed_at_the_pages_own_offset() {
        let prose = "  Leading prose.   ELECTRIC CHARGE. The rest follows.";

        let marked = promote(prose, "ELECTRIC CHARGE", crate::syntax::Form::Markdown).expect("the title locates");

        assert_eq!(marked, "Leading prose.\n\n### ELECTRIC CHARGE\n\nThe rest follows.");
    }

    /// **The glossary's own shape is a definition and not a heading** (task `00312`, re-cut by `00399` and the
    /// reader, 2026-12-24: *"these do not look like titles, they are physics definitions … this needs to be detected
    /// rather than fix"*).
    ///
    /// **The earlier reading is kept as history and not as the expectation.** Task `00312` took the term as a
    /// heading and the definition as the prose under it, and the reason it had was real: the period-only rule left
    /// all eight of page 38's entries in one paragraph of **1 900** characters. Measured over the whole book:
    /// **234** lines open this way against **232** closed by a period. What `00312` settled is that the two are
    /// **not one paragraph**; what `00399` settles is that the pair is a **description list** and not a heading over
    /// prose, and the mark is the book's own standard's — `Term:: The definition of the term`.
    #[test]
    fn a_term_closed_by_a_colon_is_a_definition_and_not_a_heading() {
        let blocks = classify(&["CONSERVATION OF MASS: A physical principle stating that total mass is con", "stant, and is unaffected by factors"], false, &[]);

        assert_eq!(
            blocks[0],
            Block::Definition { term: "CONSERVATION OF MASS".to_string(), explanation: "A physical principle stating that total mass is con stant, and is unaffected by factors".to_string() },
            "the term and its explanation are one entry, got {blocks:?}",
        );
        assert_eq!(blocks.len(), 1, "the explanation runs onto the line under the term and is not a block beside it, got {blocks:?}");
    }

    /// **The colon is the fact and not the capitals** (task `00399`). Page 17 prints
    /// `ABSOLUTE: Fixed; not dependent on anything else.` and the book prints **1 064** all-capital headings
    /// against **26** carrying a colon, so a test on the capitals would carry almost nothing.
    #[test]
    fn a_term_with_its_explanation_is_a_definition() {
        assert_eq!(
            is_a_definition("ABSOLUTE: Fixed; not dependent on anything else."),
            Some(("ABSOLUTE".to_string(), "Fixed; not dependent on anything else.".to_string())),
        );
    }

    /// **The panel is lifted off the fused line** (the reader, 2026-12-24: *"After the paragraph"*). The text layer
    /// reads a page's side column and its body column as one line where the two meet, so page 240 of *Science of
    /// Everyday Things*, Volume 2 prints the body's last word and the panel's first entry as one line.
    #[test]
    fn a_term_fused_into_the_body_line_is_lifted_off_it() {
        assert_eq!(
            lifts_a_definition_off("changes as well. This makes possible much quickABSOLUTE ZERO: The temperature,"),
            Some((
                "changes as well. This makes possible much quick",
                "ABSOLUTE ZERO: The temperature,"
            )),
        );
    }

    /// **A space before the term is not the page's fusion, and a mixed-case name is not an entry.** The first keeps
    /// an ordinary colon out of the leg and the second keeps `…the Newton: A…` as prose.
    #[test]
    fn a_name_before_a_colon_is_prose_and_not_an_entry() {
        assert_eq!(lifts_a_definition_off("…the Newton: A law of motion."), None);
        assert_eq!(lifts_a_definition_off("Momentum is conserved. ABSOLUTE: Fixed."), None);
        assert_eq!(
            lifts_a_definition_off("…heat is conducted with heat. As with the thermocouMOLECULAR TRANSLATIONAL ENERGY:"),
            None,
            "a term with no explanation on its line is the page's label",
        );
    }

    /// **A full stop is a heading's own terminator and not a definition's** (task `00399`). The book closes
    /// **423** lines with a colon and **79** with a full stop, and every full-stop line is a heading with prose or
    /// a photo credit under it.
    #[test]
    fn a_term_closed_by_a_full_stop_is_not_a_definition() {
        assert_eq!(is_a_definition("METRIC VS. BRITISH. Scientists almost always use"), None);
    }

    /// **A term with nothing after it is the page's label**, and the line keeps whatever reading it had.
    #[test]
    fn a_term_with_no_explanation_is_not_a_definition() {
        assert_eq!(is_a_definition("FRAME OF REFERENCE:"), None);
    }

    /// **A run-in found further in is body text**, for the reason [`head_run_in`] gives.
    #[test]
    fn a_term_inside_a_line_is_not_a_definition() {
        assert_eq!(is_a_definition("Momentum is a property ABSOLUTE: Fixed; not dependent on anything else."), None);
    }

    /// **The rest of the line may be the title running on** (task `00399`, the reader's defect of 2026-12-19).
    /// `AMERICA AND CHINA: FRAME OF REFERENCE IN PRACTICE.` carries a colon, and the rest is more capitals closed
    /// by a full stop, which is the title and not an explanation.
    #[test]
    fn a_capitals_continuation_is_a_title_and_not_an_explanation() {
        assert!(continues_a_title("FRAME OF REFERENCE IN PRACTICE. An old joke follows"));
        assert!(!continues_a_title("Fixed; not dependent on anything else."));
    }

    /// **The description list is the same mark in both renderings** (task `00399`), because a description list is
    /// `term::` in AsciiDoc and in CommonMark alike — and the reader's ruling is that the two are not compared with
    /// each other, so one mark is what keeps the definition out of the comparison.
    #[test]
    fn the_description_list_folds_the_column_bleed_out_of_the_term() {
        assert_eq!(
            crate::syntax::definition("CONSERVATION OF ELECTRICAL                      FRICTION", "The friction of …"),
            "CONSERVATION OF ELECTRICAL FRICTION:: The friction of …",
        );
        assert_eq!(crate::syntax::definition("ABSOLUTE", ""), "ABSOLUTE::", "a term with no definition is the page's label");
    }

    /// **A wrapped title is one heading, whole** (task `00341`, reversing `00312`'s prose reading). The first
    /// half prints on the line above with no terminator and the run-in below completes it, so the pair folds
    /// into `CONSERVATION OF ELECTRICAL CHARGE` and the body keeps its own line under it.
    #[test]
    fn a_run_in_completing_a_wrapped_title_is_one_heading() {
        let blocks = classify(&["CONSERVATION OF ELECTRICAL", "CHARGE: A physical law which holds"], false, &[]);

        assert_eq!(
            blocks[0],
            Block::Heading("CONSERVATION OF ELECTRICAL CHARGE".to_string()),
            "the two halves are one title, got {blocks:?}"
        );
        assert!(
            matches!(&blocks[1], Block::Prose(lines) if lines == &vec!["A physical law which holds".to_string()]),
            "the body under it is the prose the line carried, got {blocks:?}",
        );
    }

    /// **A word the column split is rejoined without a space**, off the book's own vocabulary
    /// (task `00315`, applied to the fold). `CONSERVATION OF ANGULAR MO` + `MENTUM:` is one word because the
    /// book prints `momentum`, and a space in that join would print `ANGULAR MO MENTUM`.
    #[test]
    fn a_split_word_in_a_wrapped_title_is_rejoined_without_a_space() {
        let words = Words::from(&["the conservation of angular momentum of a moving body"]);
        let blocks = super::classify(
            &["CONSERVATION OF ANGULAR MO", "MENTUM: A property of a moving body"],
            false,
            &[],
            &words,
        );

        assert_eq!(
            blocks[0],
            Block::Heading("CONSERVATION OF ANGULAR MOMENTUM".to_string()),
            "the split word is rejoined, got {blocks:?}"
        );
    }

    /// **A continuation past the token cap folds whole** (task `00312`, p276): the caption prints on one
    /// line — `A COMMON EXAMPLE OF RESONANCE: A PARENT PUSHES HER CHILD ON A SWING. (Photograph by …)` —
    /// and its continuation is **8** tokens, past the run-in pattern's cap of **7**, so the capped pattern
    /// found no match at offset 0 and left the title cut in half with the caption dangling under it.
    #[test]
    fn a_long_all_caps_continuation_folds_whole() {
        let blocks = classify(
            &[
                "A COMMON EXAMPLE OF RESONANCE: A PARENT PUSHES HER CHILD ON A SWING. (Photograph by Annie Griffiths Belt/Corbis.)",
            ],
            false,
            &[],
        );

        assert_eq!(
            blocks[0],
            Block::Heading("A COMMON EXAMPLE OF RESONANCE: A PARENT PUSHES HER CHILD ON A SWING".to_string()),
            "the whole caption is the title, got {blocks:?}"
        );
        assert!(
            matches!(&blocks[1], Block::Prose(lines) if lines == &vec!["(Photograph by Annie Griffiths Belt/Corbis.)".to_string()]),
            "the photograph credit is the prose under it, got {blocks:?}"
        );
    }

    /// **The title runs past the first terminator when the rest opens with more capitals** (task `00312`,
    /// p14): `METRIC VS. BRITISH. Scientists almost always use` prints as **one line** — the heading
    /// carries an internal period and the paragraph follows it — and closing at the first period promoted
    /// `## METRIC VS` with `BRITISH. Scientists…` dangling at the head of the paragraph under it.
    #[test]
    fn the_title_takes_every_same_line_continuation_in_capitals() {
        let blocks = classify(&["METRIC VS. BRITISH. Scientists almost always use the metric system"], false, &[]);

        assert_eq!(
            blocks[0],
            Block::Heading("METRIC VS. BRITISH".to_string()),
            "the whole title survives, got {blocks:?}"
        );
        assert!(
            matches!(&blocks[1], Block::Prose(lines) if lines == &vec!["Scientists almost always use the metric system".to_string()]),
            "the prose under it is what follows the title, got {blocks:?}"
        );
    }

    /// **The reader's own defect** (task `00341`, 2026-12-19): *"This title was new lined in the middle after
    /// the word FRAME and it was merged into a paragraph instead of being completely in a new line as a title
    /// on its own."* Page 10 prints `AMERICA AND CHINA: FRAME` over `OF REFERENCE IN PRACTICE. An old joke…`,
    /// and the title stands whole on one line with the body under it.
    #[test]
    fn the_title_wrapped_across_the_column_stands_whole_on_one_line() {
        let blocks = classify(&["AMERICA AND CHINA: FRAME", "OF REFERENCE IN PRACTICE. An old joke follows"], false, &[]);

        assert_eq!(
            blocks[0],
            Block::Heading("AMERICA AND CHINA: FRAME OF REFERENCE IN PRACTICE".to_string()),
            "the title is whole and on its own line, got {blocks:?}"
        );
        assert!(
            matches!(&blocks[1], Block::Prose(lines) if lines == &vec!["An old joke follows".to_string()]),
            "the body keeps its own line under the title, got {blocks:?}",
        );
    }

    /// **A definition does not fold into the term** (task `00312`): the fold fires only while the rest
    /// opens with capitals closed by a terminator, and the glossary's definition is mixed case.
    #[test]
    fn a_definition_does_not_fold_into_the_term() {
        assert_eq!(
            head_run_in("CONSERVATION OF MASS: A physical principle").expect("the run-in locates"),
            ("CONSERVATION OF MASS".to_string(), "A physical principle")
        );
    }

    /// The same rule does not reach a run-in that **opens** a paragraph: the line above it ends in a sentence,
    /// not in capitals, so `ELECTRIC CHARGE.` is still the author's heading.
    #[test]
    fn a_run_in_after_a_sentence_is_still_a_heading() {
        let blocks = classify(&["The charge of each proton remains the same.", "ELECTRIC CHARGE. The conservation"], false, &[]);

        // **The prose above the heading stays its own block**, so the heading is the second one and not the
        // first — the rule suppresses a heading cut in half and nothing else.
        assert_eq!(blocks[1], Block::Heading("ELECTRIC CHARGE".to_string()), "got {blocks:?}");
        assert!(matches!(&blocks[0], Block::Prose(_)), "got {blocks:?}");
    }

    /// A title with nothing in it locates nothing.
    #[test]
    fn an_empty_title_is_not_marked() {
        assert_eq!(promote("Some prose.", "   ", crate::syntax::Form::Markdown), None);
    }

    /// **The initial is not a title** (task `00312`): the reference pages break `Washington, / D.C.:
    /// National Geographic Society, 1996.` across lines and **14** chunks carried a `## D` heading — the
    /// `.` after the initial closed a "title" and the rest of the citation became the prose under it. The
    /// terminator has to be a boundary: `D.C.:` matches nothing at the head and the line stays prose.
    #[test]
    fn a_citation_initial_is_not_a_heading() {
        let blocks = classify(
            &[
                "Suplee, Curt. Everyday Science Explained. Washington,",
                "D.C.: National Geographic Society, 1996.",
            ],
            false,
            &[],
        );

        // **One prose block, the citation whole** — the second line opens no heading, so it joins the
        // paragraph above it exactly as ordinary prose does.
        assert_eq!(blocks.len(), 1, "the citation is one prose block, got {blocks:?}");
        assert!(
            matches!(&blocks[0], Block::Prose(lines) if lines.len() == 2),
            "both lines are the citation's prose, got {blocks:?}"
        );
    }

    /// **An initial inside a paragraph does not break it** (the reader, 2026-12-26: *"Edwin H Armstrong / H is
    /// still in a new line of its own"*). *Science of Everyday Things*, Volume 2, page **339** prints one paragraph
    /// and one of its lines opens `H. Armstrong (1890-1954). This was FM, or frequency modulation…` — the whole
    /// paragraph is one text line at x **154**, so the initial is the paragraph's own and not a heading above it.
    /// Measured over the six assembled editions the shape came back **35** times, one line of a single letter.
    #[test]
    fn an_initial_inside_a_paragraph_does_not_break_it() {
        let blocks = classify(
            &[
                "radios tended to lose their signal when going under a bridge, thanks to",
                "H. Armstrong (1890-1954). This was FM, or frequency modulation.",
            ],
            false,
            &[],
        );

        // **One prose block, the initial inside it** — the cut that made the heading is refused, so no line of a
        // single letter is ever produced and the page's own period stays with the sentence.
        assert_eq!(blocks.len(), 1, "the paragraph is one block, got {blocks:?}");
        assert!(
            matches!(&blocks[0], Block::Prose(lines) if lines.len() == 2),
            "both lines are the paragraph's, got {blocks:?}"
        );
        assert!(
            !blocks.iter().any(|block| matches!(block, Block::Heading(_))),
            "no heading is cut out of an initial, got {blocks:?}"
        );
    }

    /// **A contents line is not a heading, however the page prints it** (task `00339`, the reader, 2026-12-18:
    /// *"Still some dots in some of the first indexes… which was supposed to be converted to asciidoc format."*).
    /// Page 3 prints two entries on **one** line and the loop promoted the whole of it to `== Introduction…v
    /// Advisory Board …vii`, so every dot reached the edition the reader reads. A heading is a name; a leader is
    /// the page's typography between a title and its page, and the two cannot be the same line.
    #[test]
    fn a_line_carrying_a_leader_is_prose_and_not_a_heading() {
        let blocks = classify(
            &[
                "Introduction.............................................v Advisory Board ......................................vii",
            ],
            false,
            &[],
        );

        assert!(
            matches!(&blocks[..], [Block::Prose(lines)] if lines.len() == 1),
            "the page's own line stays prose for the contents leg to take apart, got {blocks:?}",
        );
    }

    /// **A caption's own tail is not a heading** (task `00339`, the reader, 2026-12-18: *"Chapter 23 'THEM' as a
    /// title???"*). Page 244 prints the caption over three capitals lines and the third carries a full stop, so
    /// `head_run_in` promoted it to `== THEM` above the credit — the heading the reader asked about, and the
    /// caption's own last words.
    #[test]
    fn a_wrapped_captions_tail_is_prose_and_not_a_heading() {
        let blocks = classify(
            &[
                "BECAUSE STEEL HAS A RELATIVELY HIGH COEFFICIENT OF THERMAL EXPANSION, STANDARD RAILROAD TRACKS ARE",
                "CONSTRUCTED SO THAT THEY CAN SAFELY EXPAND ON A HOT DAY WITHOUT DERAILING THE TRAINS TRAVELING OVER",
                "THEM. (Milepost 92 1/2/Corbis. Reproduced by permission.)",
            ],
            false,
            &[],
        );

        assert!(
            blocks.iter().all(|block| matches!(block, Block::Prose(_))),
            "the caption is one block and no line of it is a heading, got {blocks:?}",
        );
    }

    /// **One letter is an initial, not a name** — a credit split across
    /// lines promotes the letter alone (`V`, `H`, `A`), while a one-word
    /// name like `CONCEPT` stays a heading.
    #[test]
    fn a_single_letter_is_not_a_name() {
        assert!(!is_a_name("V"));
        assert!(!is_a_name("H"));
        assert!(is_a_name("CONCEPT"));
        assert!(is_a_name("MASS"));
    }

    /// **The reader's own split heading joins, and a same-level pair that is not a wrap does not** (task `00326`).
    #[test]
    fn a_split_heading_is_one_heading() {
        let split = "= Density and Volume\n\n=== Buoyancy: Volume and\n\n=== Density\n\nConsider again";

        assert_eq!(
            join_a_split_heading(split),
            "= Density and Volume\n\n=== Buoyancy: Volume and Density\n\nConsider again",
            "the page printed one section name wrapped"
        );

        // **An initial is not a wrap word** — the poetry book prints the same name twice.
        let initials = "=== R. A\n\n=== R. A. Nicholson";

        assert_eq!(join_a_split_heading(initials), initials, "a split name is not a wrap word");

        // **Two headings at different levels are two headings.**
        let levels = "== Bibliography of\n\n=== Preface";

        assert_eq!(join_a_split_heading(levels), levels, "the level is the page's own answer");
    }

    /// **A name in mixed case wraps on a content word** (task `00326`, 2026-12-26). [`WRAP_WORDS`] holds the words a
    /// name in **capitals** does not end on, so the three names the reader's book prints in mixed case did not join:
    /// *Machines and Classical* over *Mechanics*, *When the Temperature* over *Changes*, *What Makes the Glass* over
    /// *Shatter*. All three are one essay title, and the test that takes them is the page's own form — **neither** side
    /// set in capitals — which leaves the **10** same-level pairs that are two names alone.
    #[test]
    fn a_name_in_mixed_case_is_one_name_when_neither_side_is_in_capitals() {
        let mixed = "= Forces\n\n==== Machines and Classical\n\n==== Mechanics\n\nThere are four known types";

        assert_eq!(
            join_a_split_heading(mixed),
            "= Forces\n\n==== Machines and Classical Mechanics\n\nThere are four known types",
            "the page printed one essay title wrapped"
        );

        // **A capital side is the page's own section label**, so the pair is two names and not one — measured on
        // **10** of the reader's book's **13** same-level pairs, every one carrying a capital side.
        let label = "= Forces\n\n==== Pressure and the Human Body\n\n==== AIR PRESSURE\n\nThere are four";

        assert_eq!(
            join_a_split_heading(label),
            label,
            "a label beside a title is two names, not one"
        );
    }

}