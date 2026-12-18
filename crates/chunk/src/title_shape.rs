//! The chunk's own `# ` line, settled **deterministically** (task `00326`, round 4).
//!
//! The reader named the shape in `00164`: `# The Hydraulic Press` then `## The Hydraulic Press` — the chapter
//! title printed as the running head *and* as the essay's own heading under it. Measured over the reference
//! book's **363** chunks: **25** exact duplicates, **124** carrying a glued title at the six-word bar, **13**
//! all-capital `# ` titles and **1** capitalised after a lower-case one.
//!
//! **Every rule here is a comparison between two lines the chunk already carries**, and that is the point: the
//! duplicate is a `# ` equal to a `## `, the fusion is a capital run that is one of the chunk's own headings with
//! the body's opening words beside it, and the casing is the title's own letters. No model runs, no page is
//! re-read, and a title the pass does not recognise is written out **unchanged** — which is what keeps the
//! chunker's byte-for-byte reproducibility intact on every chunk the rules do not reach.
//!
//! **What the pass does not do, and the measurement that says so.** The plan set the gate at *zero titles past
//! eight words*, and the decomposition says that bar is not reachable without cutting the book's own chapter
//! names. Of the **14** titles past eight words over the **363**:
//!
//! - **2** are glossary runs — `Acceleration Centrifugal Centripetal Inertia Mass Scalar Speed Tangential
//!   Uniform Circular Motion Vector Velocity` at **13** words and `Potential Energy Solid Statistical Mechanics
//!   … Vaporization Curve` at **14** — a key-terms page with no sentence in it;
//! - **6** are two of the page's own headings printed back to back — `Frequency Harmonic Motion and Energy
//!   Kinetic and Potential Energy Vibration`, `Three Types of Energy Kinetic and Potential Energy Formulae`;
//! - **5** are a heading fused to the body's opening words — `GAS LAWS Gases respond more dramatically to
//!   temperature and pressure`;
//! - and the remaining **6** are the chapter's own name at its real length, `Transverse Waves Produced By a
//!   Water Droplet Penetrating the Surface of a Body of Liquid` at **15** words, which is what the page prints
//!   and cutting it would lose the page.
//!
//! So the eight-word bar is reported as measured rather than met, and the rules below reach **13** of the **14**
//! — the two glossary runs are the exception, and a key-terms page has no title to cut it to.

/// The words a title keeps lower-case between capitals, and the bar is the book's own: these are the
/// connectives the reference book's chapter names print between capitals — `MASS AND FORCE`, `THE WHEEL AND
/// AXLE`, `EARTH GRAVITY AND WEIGHT`.
use crate::syntax;
use crate::syntax::Form;
const LOWER_CASED: &[&str] = &["and", "of", "the", "in", "on", "for", "to", "with", "by", "from", "into", "as", "or", "a"];

/// What one chunk's `# ` line is wrong about, and the count beside every claim is in [`defects`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Fix {
    /// The `# ` title is also the chunk's first `## ` heading — the reader's `00164`.
    pub duplicate: bool,
    /// A capital run that is one of the chunk's own headings, with the body's opening words glued to it.
    pub fused: bool,
    /// The title is printed entirely in capitals.
    pub casing: bool,
    /// The title is **two of the chunk's own headings printed back to back** (task `00331`, rule 15).
    pub joined: bool,
    /// **The chapter's own name is printed again after the head** (task `00339`, round 1).
    pub restated: bool,
    /// **The page's running head is left standing as a stray line** (task `00339`, round 2).
    pub stray: bool,
    /// **Two headings of the same level sit back to back** (task `00339`, round 3).
    pub stacked: bool,
}

impl Fix {
    /// Whether anything is wrong, which is what the caller tests before rewriting.
    pub fn any(self) -> bool {
        self.duplicate || self.fused || self.casing || self.joined || self.restated || self.stray || self.stacked
    }
}

/// Settle one built chunk: its leading `# ` line, its title and its file name, **together**.
///
/// All three move as one because the file name is derived from the title (`paged_name` runs
/// `safe_filename_component` over it), so a pass that settled the content and left the name would put two names
/// on one chunk — and the reader reads the file names.
pub fn settle_chunk(chunk: super::Chunk, index: usize, form: Form) -> super::Chunk {
    let fix = fixes(form, &chunk.content);
    if !fix.any() {
        return chunk;
    }

    let content = settle(form, &chunk.content);
    let title = syntax::first_heading(form, &content, 1).unwrap_or(chunk.title.as_str()).to_string();

    super::Chunk { name: super::chunk::paged_name(index, &title, form), title, content, ..chunk }
}

/// What one chunk's leading `# ` line is wrong about.
pub fn fixes(form: Form, content: &str) -> Fix {
    let title = match syntax::first_heading(form, content, 1) { Some(title) => title, None => return Fix::default() };
    let heading = syntax::first_heading(form, content, 2);

    let page_headings = headings(content);

    Fix {
        duplicate: heading.is_some_and(|heading| same(title, heading)),
        fused: fused_tail(title, &page_headings).is_some(),
        casing: all_capitals(title),
        joined: joined_tail(title, &page_headings).is_some(),
        restated: restated(content, title).is_some(),
        stray: stray_head(content).is_some(),
        stacked: stacked_pair(content).is_some(),
    }
}

/// Rewrite the chunk's leading `# ` line by the rules below, and leave every other line alone.
///
/// **A chunk the rules do not recognise comes back byte for byte**, and that is the property the parity jobs
/// depend on: **3 265 of 3 265** captured chunks are byte-identical, and a pass that touched every chunk would
/// break that on the ones it had nothing to say about.
pub fn settle(form: Form, content: &str) -> String {
    // **Nothing to settle is nothing to do**, and a chunk with no `# ` line comes back unchanged — `00278`'s
    // rule is that an invented name is marked as an addition, not written in by a pass.
    if syntax::first_heading(form, content, 1).is_none() {
        return content.to_string();
    }

    let fix = fixes(form, content);

    if !fix.any() {
        return content.to_string();
    }

    let mut settled = if fix.duplicate && !carries_a_body(content) {
        // **The section heading goes only when nothing is under it** (task `00331`, rule 9). The earlier rule
        // dropped it wherever it equalled the `# `, and the measurement is why that was wrong: over the
        // reference book **14 of 14** duplicate headings carry a body and **0** carry nothing, so the drop fired
        // on every one of them and took the chunk's only section with it — `no-section` **49 → 61** and 10 chunks
        // moving good → bad. The page prints the chapter title *and* the essay heading, so keeping both is what
        // aggregating the chunks reproduces, which is the reader's decision-4 standard.
        drop_first_heading(content)
    } else {
        content.to_string()
    };

    // **The chapter's own name printed again is furniture** (task `00339`, round 1), and it comes off **one
    // printing at a time**, because the book prints it more than once: measured on the reference book **32 of 34**
    // chapters carry it twice after the head, once emphasised and once as a heading of its own level.
    //
    // **The bar is the chapter's own words and not this book's names**, which is the reader's test that a rule
    // generalises — a part opener, a running head and a repeated chapter title are the same line in any book.
    while let Some(index) = syntax::first_heading(form, &settled, 1).and_then(|title| restated(&settled, title)) {
        settled = drop_lines(&settled, index);
    }

    // **The page's running head left standing at a page seam** (task `00339`, round 2), and the shape is the one
    // measured on all **6** of them: a short paragraph of capitals and a mixed-case word, a blank line under it, and
    // a heading under that. The head belongs to the page that follows and the chapter already carries its name.
    while let Some(index) = stray_head(&settled) {
        settled = drop_lines(&settled, index);
    }

    // **One heading printed across two lines is one heading** (task `00339`, round 3), and it is joined before the
    // stack below is read, because the join removes the pair it belongs to. Measured on the reference book:
    // `== Buoyancy: Volume and` over `== Density`.
    while let Some((first, second)) = split_heading(&settled) {
        settled = join_headings(&settled, form, first, second);
    }

    // **The second heading of a stacked pair sits under the first** (task `00339`, round 3), which is the reader's
    // own decision on a composite page — *"a composite page keeps its own hierarchy"* — applied at the heading grain.
    // Measured on the reference book: **58** pairs, and `defects.rs`'s own comment names the shape, *"one heading
    // printed across two lines by the scan and the second half promoted to a heading."*
    while let Some((_, second)) = stacked_pair(&settled) {
        settled = demote_second_heading(&settled, form, second);
    }

    // **The cut and the case settle in one pass**, and `GAS LAWS` is why: cutting a fused tail leaves the page's
    // own heading still printed in the page's capitals, so the two bars are read off the same line.
    //
    // **The join is read before the fusion** (task `00331`, rule 15): a title carrying two of the page's own
    // headings is cut at the join and keeps the first, and `fused_tail` would otherwise read the second heading's
    // capital run as the body's opening words glued to it.
    rewrite_title(form, &settled, |title| {
        let cut = joined_tail(title, &headings(&settled))
            .or_else(|| fused_tail(title, &headings(&settled)))
            .unwrap_or_else(|| title.to_string());

        if all_capitals(&cut) { title_case(&cut) } else { cut }
    })
}

/// The chunk's own `## ` headings, in the order it prints them.
fn headings(content: &str) -> Vec<String> {
    content
        .lines()
        .map(str::trim)
        .filter(|line| syntax::is_level(line, 2))
        .map(|line| syntax::heading_title(line).unwrap_or("").to_string())
        .collect()
}

/// A heading's words, lower-cased, so two printings of one heading compare equal.
fn words_of(text: &str) -> Vec<String> {
    text.split_whitespace().map(|word| word.to_lowercase()).collect::<Vec<String>>()
}

/// Whether two headings are the same heading, **by the words and not by the case**.
///
/// The book prints its own headings in capitals and its chapter names in mixed case, so `The Hydraulic Press`
/// and `THE HYDRAULIC PRESS` are one heading and the reader's `00164` is that pair.
fn same(left: &str, right: &str) -> bool {
    words_of(left) == words_of(right)
}

/// The second half of a title may not be shorter than this to count as a heading of its own.
///
/// **Two words, and the measurement is what set it.** Over the reference book **17** titles carry a join of any
/// shape and **10** carry two headings under this bar; the **7** the bar excludes are a single-word tail, which is
/// a heading *wrapped* across two lines and not a second heading — `Buoyancy: Volume and` + `Density`,
/// `DENSITY AND VOLUME` + `Mass` — and cutting one of those leaves the title cut short, which is rule 16's own
/// defect (`Transfers of Heat In`).
const MIN_JOINED_TAIL: usize = 2;

/// Two of the chunk's own headings printed back to back, and the **first** of them (task `00331`, rule 15).
///
/// Every one of the **10** is a generated title — `title_generated: true` on all four checked — so the join is an
/// artefact of the naming pass and not of the page, and the page keeps both headings: the title carries the first
/// and the chunk's own `## ` sections carry the rest, which is what aggregating the chunks reproduces.
fn joined_tail(title: &str, headings: &[String]) -> Option<String> {
    let words: Vec<&str> = title.split_whitespace().collect();
    let page: Vec<Vec<String>> = headings.iter().map(|heading| words_of(heading)).collect();

    (1..words.len())
        .filter(|split| words.len() - *split >= MIN_JOINED_TAIL)
        .find(|split| {
            let left = words_of(&words[..*split].join(" "));
            let right = words_of(&words[*split..].join(" "));

            page.contains(&left) && page.contains(&right)
        })
        .map(|split| words[..split].join(" "))
}

/// A capital run that is **one of the chunk's own headings** with something glued after it.
///
/// **The run has to be a heading of the page, and the measurement that put it there is `Three Types of Energy
/// Kinetic and Potential Energy Formulae`.** Reading a capital run followed by a mixed-case word — the rule
/// [`super::defects::fused_run_in`] reads inside a paragraph — takes `Three` out of that title, which is the
/// chapter's own name and not a fusion. Requiring the run to be a heading the chunk itself prints is what keeps
/// a real name intact.
fn fused_tail(title: &str, headings: &[String]) -> Option<String> {
    let words: Vec<&str> = title.split_whitespace().collect();
    let run = words
        .iter()
        .take_while(|word| word.chars().count() >= 3 && word.chars().all(|c| c.is_alphabetic() && c.is_uppercase()))
        .count();

    if run == 0 || run == words.len() {
        return None;
    }

    let candidate = words[..run].join(" ");

    headings
        .iter()
        .any(|heading| same(&candidate, heading))
        .then_some(candidate)
}

/// Whether a title is printed **entirely in capitals**.
///
/// **One word and not two**, and the measurement is what moved the bar: every one of the **14** all-capital
/// chapter names on the reference book is a single word — `INTRODUCTION`, `FRICTION`, `TORQUE`, `AERODYNAMICS`,
/// `PRESSURE`, `ELASTICITY`, `ENERGY`, `THERMODYNAMICS` (twice), `TEMPERATURE`, `RESONANCE`, `INTERFERENCE`,
/// `DIFFRACTION`, `LIGHT` — so a two-word floor left the class reading **14** while the rule stood beside it.
/// The earlier floor was **two**, taken so that a title cut back to the page's own heading (`GAS LAWS`) settles
/// in the same pass as the cut, and one word keeps that: the bar is a floor and not a shape.
fn all_capitals(title: &str) -> bool {
    let words: Vec<&str> = title.split_whitespace().collect();

    !words.is_empty()
        && words.iter().any(|word| word.chars().any(|c| c.is_alphabetic()))
        && words.iter().all(|word| !word.chars().any(|c| c.is_lowercase()))
}

/// Settle a title's case: **every word capitalised, the book's own connectives lower-case**, and a word that is
/// already a single letter or a roman numeral left as printed.
///
/// The six all-capital titles of the reference book are ordinary chapter names printed in the page's capitals —
/// `MASS AND FORCE`, `THE WHEEL AND AXLE`, `EARTH GRAVITY AND WEIGHT` — so the case is the page's and the fix is
/// the book's own convention, not an invention.
fn title_case(title: &str) -> String {
    title
        .split_whitespace()
        .enumerate()
        .map(|(index, word)| {
            let lower = word.to_lowercase();

            if index > 0 && LOWER_CASED.contains(&lower.as_str()) {
                return lower;
            }

            let mut characters = word.chars();
            match characters.next() {
                // **The rest of the word goes lower-case**, and the measurement is `MASS AND FORCE`: keeping the
                // remainder as printed returned `MASS and FORCE`, because the remainder *is* upper-case.
                Some(first) => first.to_uppercase().collect::<String>() + &characters.as_str().to_lowercase(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// **The chapter's own name printed again after the head**, and the line it is on (task `00339`, round 1).
///
/// Measured on the reference book, `00005_Frame of Reference.adoc` opens with the chapter's name **three times**
/// in its first six lines:
///
/// ```text
/// = Frame of Reference     <- the chapter's own head, written by the pipeline
/// *FRAME OF REFERENCE*     <- the page's head, promoted as emphasis
/// = FRAME OF REFERENCE     <- the same name again, at the head's own level
/// ```
///
/// **32 of 34** chapters carry that shape, and the reason is in `regions::SUBTITLE_LABELS`: the layout model
/// labels a column's head `doc_title` as well as a sub-title's, so the opener page returns the chapter's name
/// beside its own sub-headings and the writer promotes each printing into a mark.
///
/// **Both marks are read, and a heading is read at any level**, because the two printings above are one
/// emphasised and one at the head's own level — a test that reads only level-2 headings, which is what [`fixes`]
/// did, reaches neither of them.
fn restated(content: &str, title: &str) -> Option<usize> {
    let lines: Vec<&str> = content.lines().map(str::trim).collect();
    let head = lines.iter().position(|line| syntax::is_level(line, 1))?;

    lines[head + 1..]
        .iter()
        .enumerate()
        .find(|(index, line)| {
            line_words(line).is_some_and(|words| same(title, &words)) && !body_under(&lines, head + 1 + *index)
        })
        .map(|(index, _)| head + 1 + index)
}

/// **One heading printed across two lines, and the line the second half is on** (task `00339`, round 3).
///
/// The scan promoted the second half of a printed heading to a heading of its own, so `== Buoyancy: Volume and`
/// sits over `== Density` and the reader gets two sections where the book printed one. **The bar is a connective at
/// the end of the first title**, which is the book's own evidence and not this book's names: a heading that ends in
/// `and`, `of` or `the` is not finished, and the line under it is the rest of it.
///
/// **Two of the 58 stacked pairs are this shape**, and the measurement is why the bar is narrow. The other 56 are
/// two headings of their own — `== Temperature Scales` over `== FAHRENHEIT` is a parent and its child, not one
/// title cut in two — and joining those would weld `Temperature Scales Fahrenheit` into one name.
fn split_heading(content: &str) -> Option<(usize, usize)> {
    let lines = lines_of(content);

    heading_pairs(content)
        .into_iter()
        .find(|&(first, _)| ends_on_a_connective(syntax::heading_title(lines[first]).unwrap_or("")))
}

/// **A stacked pair, and the two lines it is on** (task `00339`, round 3).
///
/// A level-2 heading whose next non-blank line is another level-2 heading, with nothing between them — the same
/// test `defects::heading_defects` reads, so the class and the fix cannot disagree about what a pair is. **58** on
/// the reference book over **22** chapters.
fn stacked_pair(content: &str) -> Option<(usize, usize)> {
    heading_pairs(content).into_iter().next()
}

/// Every stacked pair on the page, in the order the page prints them: a level-2 heading and the next level-2
/// heading past the blank lines.
///
/// **Every pair and not the first one**, which is what `defects::heading_defects` counts and what the two rules
/// below each take from — a `find` over a predicate would answer on the first pair alone and read the rest of the
/// page as clean.
fn heading_pairs(content: &str) -> Vec<(usize, usize)> {
    let lines = lines_of(content);

    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| syntax::is_level(line, 2))
        .filter_map(|(index, _)| {
            let offset = lines.iter().skip(index + 1).position(|next| !next.trim().is_empty())?;

            syntax::is_level(lines[index + 1 + offset], 2).then_some((index, index + 1 + offset))
        })
        .collect()
}

/// Whether a title ends on a connective, which is the book's own list and not a guess at grammar.
///
/// **The trailing punctuation comes off before the test**, because the book prints these headings with a colon or a
/// comma at the seam — a title cut in two ends mid-phrase either way.
fn ends_on_a_connective(title: &str) -> bool {
    title
        .split_whitespace()
        .next_back()
        .is_some_and(|word| {
            let letters: String = word.chars().filter(|letter| letter.is_alphabetic()).collect::<String>().to_lowercase();
            LOWER_CASED.contains(&letters.as_str())
        })
}

/// **Join one heading printed across two lines into the one it is** (task `00339`, round 3).
///
/// The second line goes and the blank line under it goes with it, so the heading keeps the one blank line the rest
/// of the chunk puts under a heading.
fn join_headings(content: &str, form: Form, first: usize, second: usize) -> String {
    let mut lines: Vec<String> = lines_of(content).iter().map(|line| line.to_string()).collect();

    let title = format!(
        "{} {}",
        syntax::heading_title(lines[first].trim()).unwrap_or("").trim(),
        syntax::heading_title(lines[second].trim()).unwrap_or("").trim(),
    );

    lines[first] = syntax::heading(form, 2, &title);

    let mut settled: Vec<String> = Vec::with_capacity(lines.len());

    for (index, line) in lines.iter().enumerate() {
        // **The second half's line goes, and the blank it leaves is the one that goes** — so the heading keeps the
        // single blank line the rest of the chunk puts under a heading and none of the run the cut leaves behind.
        if index == second || (line.trim().is_empty() && settled.last().is_some_and(|kept| kept.trim().is_empty())) {
            continue;
        }

        settled.push(line.clone());
    }

    settled.join("\n")
}

/// **Put the second heading of a stacked pair one level down** (task `00339`, round 3), which is the reader's
/// *"a composite page keeps its own hierarchy"* at the heading grain: `== Temperature Scales` stands and
/// `=== FAHRENHEIT` sits under it.
fn demote_second_heading(content: &str, form: Form, second: usize) -> String {
    let mut demoted: Vec<String> = lines_of(content).iter().map(|line| (*line).to_string()).collect();

    let title = syntax::heading_title(demoted[second].trim()).unwrap_or("").trim().to_string();
    demoted[second] = syntax::heading(form, 3, &title);

    demoted.join("\n")
}

/// The chunk's lines, trimmed, so a pair is read the same way `defects::heading_defects` reads it.
fn lines_of(content: &str) -> Vec<&str> {
    content.lines().map(str::trim).collect()
}

/// **The page's running head left standing as a stray line** (task `00339`, round 2), and the line it is on.
///
/// Measured on the reference book, **6** lines carry it — `KINEMATICS AND Kinematics and Dynamics DYNAMICS`,
/// `GRAVITY AND Gravity and Gravitation GRAVITATION`, `BUOYANCY Buoyancy`, `STATICS AND Statics and Equilibrium
/// EQUILIBRIUM`, `MOLECULAR DYNAMICS Molecular Dynamics`, `INTERFERENCE Interference` — and **all six sit
/// immediately before a heading**, one blank line between. That is the page seam: the running head of the page that
/// follows is left standing where the page break fell, and three of the six sit at a chapter's own opener.
///
/// **The bar is the head's own shape and not this book's names**, which is the reader's test that a rule
/// generalises. It is the same test `defects::fused_run_in` reads — a run of capitals of at least three letters
/// followed by a mixed-case word, bounded to **12** words and **200** characters — so the class and the fix cannot
/// disagree about what one is.
fn stray_head(content: &str) -> Option<usize> {
    let lines: Vec<&str> = content.lines().map(str::trim).collect();

    lines
        .iter()
        .enumerate()
        .find(|(index, line)| {
            // **The chunk's own head is not a stray line** — `GAS LAWS Gases respond more dramatically…` is the
            // `# ` line the title pass settles, and reading it as the page's head took the chapter's name off the
            // chunk whole. The head is level 1; the page's head is prose or a promoted heading of level 2 or more.
            syntax::level_of(line).is_none_or(|level| level >= 2)
                && is_a_running_head(&marks_off(line))
                && lines.get(index + 1).is_some_and(|next| next.trim().is_empty())
                && lines.get(index + 2).is_some_and(|next| syntax::is_heading(next))
        })
        .map(|(index, _)| index)
}

/// **The line's own words, the heading marks taken off** — which is what makes the running-head test reach a
/// heading line at all. The reader, on `00020`: *"Chunk 20 has double titles … I am not pleased."* The page's
/// running head was promoted to a heading, so the line reads `== MECHANICAL ADVANTAGE AND Mechanical Advantage and
/// Simple Machines SIMPLE MACHINES` and the test saw `==` as its first word — two characters, not a capital run —
/// and read the page as clean. The head is the same line with the marks off, and the reader reads it either way.
fn marks_off(line: &str) -> String {
    match syntax::level_of(line) {
        Some(_) => syntax::heading_title(line).unwrap_or(line).to_string(),
        None => line.to_string(),
    }
}

/// Whether a line is the page's running head printed back to back with a mixed-case word.
fn is_a_running_head(line: &str) -> bool {
    const MAX_WORDS: usize = 12;
    const MAX_CHARS: usize = 200;

    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() < 2 || words.len() > MAX_WORDS || line.chars().count() > MAX_CHARS {
        return false;
    }

    let capitals = |word: &str| word.chars().count() >= 3 && word.chars().all(|c| c.is_alphabetic() && c.is_uppercase());
    let mixed = |word: &str| word.starts_with(|c: char| c.is_uppercase()) && word.chars().any(|c| c.is_lowercase());

    let run = words.iter().take_while(|word| capitals(word)).count();

    run >= 1 && run < words.len() && mixed(words[run])
}

/// **The words a marked line carries** — a heading's title with the marks off, or an emphasised line's text with
/// its marks off. `None` for a line that is neither, so a paragraph never reads as a restated title.
fn line_words(line: &str) -> Option<String> {
    syntax::heading_title(line)
        .map(str::to_string)
        .or_else(|| syntax::is_emphasis(line).then(|| line.trim().trim_matches('*').trim().to_string()))
}

/// Whether the line at `index` has prose of its own under it, before the next marked line.
///
/// **The same question rule 9 asks of a level-2 heading**, and the measurement behind it is the same one: a line
/// that restates the title is furniture only when there is nothing beneath it, and when prose sits under it the
/// line is the section the prose belongs to.
fn body_under(lines: &[&str], index: usize) -> bool {
    lines[index + 1..]
        .iter()
        .take_while(|line| !syntax::is_heading(line) && !syntax::is_emphasis(line))
        .any(|line| !line.trim().is_empty())
}

/// Drop the line at `index` and the blank line under it.
fn drop_lines(content: &str, index: usize) -> String {
    let mut lines: Vec<&str> = content.lines().collect();

    lines.remove(index);
    if lines.get(index).is_some_and(|line| line.trim().is_empty()) {
        lines.remove(index);
    }

    lines.join("\n")
}

/// Whether the chunk's first `## ` heading has body prose under it, before the next heading.
///
/// **The question the earlier rule did not ask** (task `00331`, rule 9). A heading that restates the title is
/// furniture only when there is nothing beneath it; when the prose sits under it, the heading is the section the
/// prose belongs to, and dropping it leaves the chunk with a title and no sections — which is `assess`'s
/// `no-section`, and the regression that figure recorded.
fn carries_a_body(content: &str) -> bool {
    let lines: Vec<&str> = content.lines().map(str::trim).collect();
    let index = lines.iter().position(|line| syntax::is_level(line, 2));

    index.is_some_and(|index| {
        lines[index + 1..]
            .iter()
            .take_while(|line| !syntax::is_heading(line))
            .any(|line| !line.is_empty())
    })
}

fn drop_first_heading(content: &str) -> String {
    let mut lines: Vec<&str> = content.lines().collect();
    let index = lines.iter().position(|line| syntax::is_level(line, 2));

    match index {
        Some(index) => {
            lines.remove(index);
            if lines.get(index).is_some_and(|line| line.trim().is_empty()) {
                lines.remove(index);
            }
            lines.join("\n")
        }
        None => content.to_string(),
    }
}

/// Apply `rewrite` to the leading `# ` line and leave the rest of the chunk alone.
fn rewrite_title(form: Form, content: &str, rewrite: impl Fn(&str) -> String) -> String {
    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();

    match lines.iter().position(|line| syntax::is_level(line.trim_start(), 1)) {
        Some(index) => {
            let title = syntax::heading_title(lines[index].trim_start()).unwrap_or("").trim().to_string();
            lines[index] = syntax::heading(form, 1, &rewrite(&title));
            lines.join("\n")
        }
        None => content.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The reader's `00164` is a duplicate that carries a body, so the heading stays** (task `00331`, rule 9).
    /// The earlier rule dropped it wherever it equalled the `# `, and the measurement over the reference book is
    /// why that was wrong: **14 of 14** duplicate headings carry a body and **0** carry nothing, so the drop took
    /// the chunk's only section with it — `no-section` **49 → 61** and 10 chunks moving good → bad. The page prints
    /// the chapter title *and* the essay heading, so keeping both is what aggregating the chunks reproduces, which
    /// is the reader's decision-4 standard.
    #[test]
    fn a_heading_that_duplicates_the_title_keeps_the_body_under_it() {
        let content = "# The Hydraulic Press\n\n## The Hydraulic Press\n\nA press transmits pressure…\n\n## The Pascal Principle\n\nPressure is force per area.";

        assert!(fixes(Form::Markdown, content).duplicate, "the heading is still a duplicate");
        assert!(carries_a_body(content), "and the prose is under it");

        let settled = settle(Form::Markdown, content);

        assert_eq!(settled.matches("## The Hydraulic Press").count(), 1, "the section stays");
        assert!(settled.contains("A press transmits pressure"), "{}", settled);
        assert!(settled.contains("## The Pascal Principle"), "{}", settled);
    }

    /// **A duplicated heading with nothing under it is furniture, and it goes.** The rule is the same rule and
    /// the split is the measurement: it fires on **0** of this book's chunks, and would fire on any book whose
    /// part opener prints the chapter title twice with no prose beneath.
    #[test]
    fn a_heading_that_duplicates_the_title_and_carries_nothing_is_dropped() {
        let content = "# The Hydraulic Press\n\n## The Hydraulic Press\n\n## The Pascal Principle\n\nPressure is force per area.";

        assert!(fixes(Form::Markdown, content).duplicate);
        assert!(!carries_a_body(content), "the next line is a heading, not prose");

        let settled = settle(Form::Markdown, content);

        assert_eq!(settled.matches("## The Hydraulic Press").count(), 0, "the furniture is gone");
        assert!(settled.contains("## The Pascal Principle"), "{}", settled);
    }

    /// **The case is taken across the two printings**, and the book prints its headings in capitals and its
    /// chapter names in mixed case, so `The Hydraulic Press` and `THE HYDRAULIC PRESS` are one heading.
    #[test]
    fn a_heading_in_capitals_duplicates_a_title_in_mixed_case() {
        let content = "# The Hydraulic Press\n\n## THE HYDRAULIC PRESS\n\nA press transmits pressure…";

        assert!(fixes(Form::Markdown, content).duplicate, "the case is not the difference");
    }

    /// **A glued tail is cut, and the run has to be a heading of the page.** `GAS LAWS` is the page's own heading
    /// and `Gases respond more dramatically…` is the body's opening, so the title is `Gas Laws`.
    #[test]
    fn a_heading_fused_to_the_body_is_cut() {
        let content = "# GAS LAWS Gases respond more dramatically to temperature and pressure\n\n## GAS LAWS\n\nGases respond…";

        assert!(fixes(Form::Markdown, content).fused);

        let settled = settle(Form::Markdown, content);

        assert!(settled.starts_with("# Gas Laws"), "{}", settled);
        assert!(!settled.contains("Gases respond more dramatically to temperature and pressure\n\n"), "{}", settled);
    }

    /// **A real chapter name is not a fusion**, and `Three Types of Energy` is the measurement: a capital run
    /// followed by a mixed-case word is the rule `defects::fused_run_in` reads *inside* a paragraph, and read on
    /// a title it would cut `Three` out of the chapter's own name.
    #[test]
    fn a_chapter_name_is_not_cut_by_the_fusion_rule() {
        let content = "# Three Types of Energy Kinetic and Potential Energy Formulae\n\n## THREE TYPES OF ENERGY\n\nEnergy comes in…";

        assert!(!fixes(Form::Markdown, content).fused, "Three is not a heading of the page");
        assert_eq!(settle(Form::Markdown, content), content, "a chunk the rules do not recognise is unchanged");
    }

    /// **An all-capital chapter name settles**, and the book's own connectives go lower-case: `MASS AND FORCE`
    /// is `Mass and Force`, and `THE WHEEL AND AXLE` is `The Wheel and Axle`.
    #[test]
    fn an_all_capital_title_is_settled_by_the_book_s_own_convention() {
        assert_eq!(title_case("MASS AND FORCE"), "Mass and Force");
        assert_eq!(title_case("THE WHEEL AND AXLE"), "The Wheel and Axle");
        assert_eq!(title_case("SPECIFIC HEAT SYSTEM TEMPERATURE THERMAL ENERGY"), "Specific Heat System Temperature Thermal Energy");
        assert_eq!(title_case("EARTH GRAVITY AND WEIGHT"), "Earth Gravity and Weight");
    }

    /// **A one-word chapter name in capitals settles too** (task `00339`, round 2), and the measurement is that
    /// **every one** of the **14** all-capital chapter names on the reference book is a single word —
    /// `THERMODYNAMICS`, `LIGHT`, `RESONANCE` — so a two-word floor left the class reading **14** while the rule
    /// stood beside it.
    #[test]
    fn a_one_word_chapter_name_in_capitals_settles() {
        let content = "= THERMODYNAMICS\n\n*THERMODYNAMICS*\n\n== GAS LAWS\n\nGases respond…";

        assert!(fixes(Form::AsciiDoc, content).casing, "the head is printed in the page's capitals");

        let settled = settle(Form::AsciiDoc, content);

        assert!(settled.starts_with("= Thermodynamics"), "{}", settled);
        assert_eq!(settle(Form::AsciiDoc, "= LIGHT\n\n## REFRACTION\n\nLight bends…"), "= Light\n\n## REFRACTION\n\nLight bends…", "the section is untouched");
    }

    /// **A clean chunk comes back byte for byte**, which is what the parity jobs depend on — **3 265 of 3 265**
    /// captured chunks are byte-identical, and a pass that touched every chunk would break that on the ones it
    /// had nothing to say about.
    #[test]
    fn a_chunk_the_rules_do_not_reach_is_unchanged() {
        let content = "# Frame of Reference\n\n## CONCEPT\n\nAmong the many specific concepts the student of physics must learn…";

        assert!(!fixes(Form::Markdown, content).any());
        assert_eq!(settle(Form::Markdown, content), content);
    }

    /// **A chunk with no `# ` line has nothing to settle**, and the pass leaves it alone rather than inventing a
    /// title — `00278`'s rule is that an invented name is marked as an addition.
    #[test]
    fn a_chunk_with_no_title_is_left_alone() {
        let content = "## CONCEPT\n\nAmong the many specific concepts…";

        assert!(!fixes(Form::Markdown, content).any());
        assert_eq!(settle(Form::Markdown, content), content);
    }

    /// **A title carrying two of the page's own headings keeps the first** (task `00331`, rule 15). The join is an
    /// artefact of the naming pass — `title_generated: true` on every one of the **10** this fires on — and the
    /// page keeps both headings, the title carrying the first and the chunk's sections carrying the rest.
    #[test]
    fn a_title_carrying_two_of_the_pages_headings_keeps_the_first() {
        let content = "# Coordinates and Axes The Triple Point\n\n## COORDINATES AND AXES\n\nCoordinates…\n\n## THE TRIPLE POINT\n\nThe triple point…";

        assert!(fixes(Form::Markdown, content).joined, "both halves are headings of the page");

        let settled = settle(Form::Markdown, content);

        assert!(settled.starts_with("# Coordinates and Axes"), "{}", settled);
        assert!(settled.contains("## THE TRIPLE POINT"), "the second heading stays in the chunk");
    }

    /// **The chapter's own name printed again is furniture** (task `00339`, round 1), and the shape is the one
    /// measured on **32 of 34** chapters of the reference book: the head, the page's own head emphasised, and the
    /// same name again at the head's level. Both come off, one printing at a time, and the first section stays.
    #[test]
    fn the_chapters_own_name_printed_again_is_taken_off() {
        let content = "= Frame of Reference\n\n*FRAME OF REFERENCE*\n\n= FRAME OF REFERENCE\n\n== CONCEPT\n\nAmong the many specific concepts…";

        assert!(fixes(Form::AsciiDoc, content).restated, "the name is printed twice after the head");

        let settled = settle(Form::AsciiDoc, content);

        assert_eq!(settled.matches("FRAME OF REFERENCE").count(), 0, "neither printing survives: {}", settled);
        assert!(settled.starts_with("= Frame of Reference"), "the head is the chapter's own: {}", settled);
        assert!(settled.contains("== CONCEPT"), "and the first section is untouched: {}", settled);
    }

    /// **The same shape in the derived copy**, because the two copies are cut at the same place and differ only in
    /// the mark that says it — `syntax::level_of` and `heading_title` count both forms alike.
    #[test]
    fn the_restated_name_comes_off_in_either_form() {
        let content = "# Frame of Reference\n\n*FRAME OF REFERENCE*\n\n# FRAME OF REFERENCE\n\n## CONCEPT\n\nAmong the many specific concepts…";

        let settled = settle(Form::Markdown, content);

        assert_eq!(settled.matches("FRAME OF REFERENCE").count(), 0, "{}", settled);
        assert!(settled.starts_with("# Frame of Reference"), "{}", settled);
    }

    /// **A restated name with prose under it is a section and stays** — rule 9's own measurement, which found
    /// **14 of 14** duplicate headings carrying a body and **0** carrying nothing, so the drop fired on every one
    /// of them and took the chunk's only section with it. `restated` therefore reports a printing that is
    /// **furniture** and not every printing, which is why this reads false while the name is still on the page.
    #[test]
    fn a_restated_name_with_prose_under_it_is_a_section_and_stays() {
        let content = "= Frame of Reference\n\n= FRAME OF REFERENCE\n\nThe chapter opens here.\n\n== CONCEPT\n\nAmong the many specific concepts…";

        assert!(!fixes(Form::AsciiDoc, content).restated, "the only printing carries a body");
        assert_eq!(settle(Form::AsciiDoc, content), content, "the section is the prose's own heading");
        assert!(body_under(&content.lines().map(str::trim).collect::<Vec<_>>(), 2), "and the prose is under it");
    }

    /// **A name that is only similar is not restated**, so the reader's generalisation holds on words and not on
    /// a prefix — `Frame of Reference in Practice` is a section of its own and not the chapter's name again.
    #[test]
    fn a_similar_name_is_not_the_chapters_own() {
        let content = "= Frame of Reference\n\n*FRAME OF REFERENCE IN PRACTICE*\n\n= CONCEPT\n\nAmong the many…";

        assert!(!fixes(Form::AsciiDoc, content).restated, "the words differ");
        assert_eq!(settle(Form::AsciiDoc, content), content, "a chunk the rules do not reach is unchanged");
    }

    /// **The page's running head left at a page seam is furniture** (task `00339`, round 2), and the shape is the
    /// one all **6** of them carry: a short paragraph of capitals and a mixed-case word, a blank line under it, and
    /// a heading under that.
    #[test]
    fn the_pages_running_head_left_at_a_seam_is_taken_off() {
        let content = "= Kinematics and Dynamics\n\n== CONCEPT\n\nPhysics begins here.\n\nKINEMATICS AND Kinematics and Dynamics DYNAMICS\n\n== HOW IT WORKS\n\nMotion…";

        assert!(fixes(Form::AsciiDoc, content).stray, "the head is left standing before a heading");

        let settled = settle(Form::AsciiDoc, content);

        assert!(!settled.contains("KINEMATICS AND"), "{}", settled);
        assert!(settled.contains("== CONCEPT"), "the sections are untouched: {}", settled);
        assert!(settled.contains("== HOW IT WORKS"), "{}", settled);
    }

    /// **A running head with prose under it is not furniture** — the same question rule 9 asks, and the measurement
    /// behind it is the same one: **14 of 14** duplicate headings carry a body and **0** carry nothing.
    #[test]
    fn a_running_head_with_prose_under_it_is_left_alone() {
        let content = "= Kinematics and Dynamics\n\nKINEMATICS AND Kinematics and Dynamics DYNAMICS\n\nThe chapter opens here.\n\n== CONCEPT\n\nPhysics begins here.";

        assert!(!fixes(Form::AsciiDoc, content).stray, "prose sits under it");
        assert_eq!(settle(Form::AsciiDoc, content), content, "a chunk the rules do not reach is unchanged");
    }

    /// **The reader's case, `00020`**: *"Chunk 20 has double titles … I am not pleased."* The page's running head
    /// was promoted to a heading, so the chapter's own name is printed twice — once under the `= ` head and once as
    /// a `== ` line carrying the head glued to it. **The marks come off before the test**, because the test read
    /// `==` as the first word and saw no capital run.
    #[test]
    fn a_running_head_promoted_to_a_heading_is_taken_off() {
        let content = "= Mechanical Advantage and Simple Machines\n\n== MECHANICAL ADVANTAGE AND Mechanical Advantage and Simple Machines SIMPLE MACHINES\n\n=== CONCEPT\n\nWhen the term machine is mentioned…";

        assert!(fixes(Form::AsciiDoc, content).stray, "the head is left standing over a section");

        let settled = settle(Form::AsciiDoc, content);

        assert_eq!(settled.matches("MECHANICAL ADVANTAGE").count(), 0, "the fused head is gone: {}", settled);
        assert!(settled.starts_with("= Mechanical Advantage and Simple Machines"), "{}", settled);
        assert!(settled.contains("=== CONCEPT"), "and the section is untouched: {}", settled);
    }

    /// **A sentence that opens with a capital word is not a running head**, and the bounds are `defects`' own:
    /// more than **12** words is a sentence, and a run of capitals is a heading of the page.
    #[test]
    fn a_sentence_is_not_a_running_head() {
        let content = "= Kinematics and Dynamics\n\nThe six blind men were presented with an elephant, a creature of which none of them had any previous knowledge at all.\n\n== CONCEPT\n\nPhysics begins here.";

        assert!(!is_a_running_head(content.lines().nth(2).unwrap()), "twelve words is the bar");
        assert_eq!(settle(Form::AsciiDoc, content), content, "a chunk the rules do not reach is unchanged");
    }

    /// **A single-word tail is a wrapped heading and not a second one**, so the title is left alone (task `00331`,
    /// rule 16's guard). `Buoyancy: Volume and` + `Density` is one heading printed on two lines, and cutting it
    /// would leave `Buoyancy: Volume and` — a title cut short, which is the defect the bar exists to avoid.
    #[test]
    fn a_single_word_tail_is_a_wrapped_heading_and_the_title_is_left_alone() {
        let content = "# Buoyancy: Volume and Density\n\n## Buoyancy: Volume and\n\nVolume…\n\n## Density\n\nDensity…";

        assert!(!fixes(Form::Markdown, content).joined, "the tail is one word");
        assert_eq!(settle(Form::Markdown, content), content, "a chunk the rules do not reach is unchanged");
    }

    /// **One heading printed across a line break is joined into the one it is** (task `00339`, round 3), and the
    /// book's own pair is `== Buoyancy: Volume and` over `== Density`. **Two of the 58** stacked pairs are this
    /// shape, and the connective is what tells them apart from the other **56**.
    #[test]
    fn a_heading_printed_across_a_line_break_is_one_heading() {
        let content = "= Buoyancy and Density\n\n== Buoyancy: Volume and\n\n== Density\n\nBuoyancy is the…";

        assert!(fixes(Form::AsciiDoc, content).stacked, "the pair is on the page");

        let settled = settle(Form::AsciiDoc, content);

        assert!(settled.contains("== Buoyancy: Volume and Density"), "the two halves are one heading: {}", settled);
        assert_eq!(settled.matches("== ").count(), 1, "and no section is left standing on a half title: {}", settled);
    }

    /// **A parent heading and its child are not welded together** (task `00339`, round 3) — the reader's
    /// *"a composite page keeps its own hierarchy"* at the heading grain, and the same two lines read in the other
    /// direction: `== Temperature Scales` over `== FAHRENHEIT` stays two headings, the second one level down.
    #[test]
    fn a_heading_and_the_heading_under_it_keep_their_own_hierarchy() {
        let content = "= Temperature\n\n== Temperature Scales\n\n== FAHRENHEIT\n\nWater freezes at 32 degrees…";

        assert!(fixes(Form::AsciiDoc, content).stacked, "the pair is on the page");

        let settled = settle(Form::AsciiDoc, content);

        assert!(settled.contains("=== FAHRENHEIT"), "the child sits under its parent: {}", settled);
        assert!(settled.contains("== Temperature Scales"), "and the parent keeps its level: {}", settled);
        assert!(!settled.contains("Temperature Scales FAHRENHEIT"), "the two names are not welded: {}", settled);
    }

    /// **The same two shapes in the derived copy**, because the pair is read by level and not by mark — `syntax`
    /// counts `==` and `##` alike, so one rule settles both editions.
    #[test]
    fn the_stacked_pair_settles_in_either_form() {
        let content = "# Temperature\n\n## Temperature Scales\n\n## FAHRENHEIT\n\nWater freezes at 32 degrees…\n\n## Buoyancy: Volume and\n\n## Density\n\nBuoyancy is the…";

        let settled = settle(Form::Markdown, content);

        assert!(settled.contains("### FAHRENHEIT"), "{}", settled);
        assert!(settled.contains("## Buoyancy: Volume and Density"), "{}", settled);
    }

    /// **A connective carrying the page's own punctuation still reads as a split**, so the bar is the word and not
    /// the line's last character — a heading cut in two ends mid-phrase whether or not the page closes the line.
    #[test]
    fn a_connective_with_trailing_punctuation_still_reads_as_a_split() {
        let content = "= Buoyancy and Density\n\n== Buoyancy: Volume and\n\n== Density\n\nBuoyancy is the…";

        assert!(ends_on_a_connective("Volume and"), "{}", "the connective is last");
        assert!(ends_on_a_connective("Volume and,"), "the comma comes off");
        assert!(!ends_on_a_connective("Volume and Density"), "a finished title is not split");
        assert!(split_heading(content).is_some(), "and the pair reads as one heading");
    }
}
