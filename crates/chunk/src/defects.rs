//! The per-chunk defect pass (task `00326`, round 3): what one chunk is wrong about, named, with the
//! chunk's own words beside every count.
//!
//! The reader, 2026-12-17: *"process one by one, find the defected chunks and side note it and tell me how
//! you will fix each one of the defects after you process all the chunks."*
//!
//! **Two instruments and not one, and the reason is their owners.** [`super::assess`] answers whether a
//! chunk is *in shape* and gates the triage; this answers *what is wrong with it* and lists the work. `assess`
//! counts four classes so the reader can check a number; a defect needs the line it came from so the reader
//! can open the file and see it.
//!
//! **Every class is a rule over the chunk's own markdown, and none is a model.** The reason is the archive's
//! rule — an identical file processed twice produces an identical entry — and the measured drift of the
//! generative legs, **2.6%** of tokens between two runs on the same page. A defect read by a model would not
//! be reproducible, so the classes here are counts, flags and the chunk's own words.
//!
//! **What is named and not detected is written down**, not papered over: the letterspaced capitals the scan
//! prints inside a running head (`EARTH , GRAV ITY, AND WE IGHT.` on `00078`) have no rule that survives a
//! normal all-caps title (`EARTH GRAVITY AND WEIGHT` — every word there is ≥3 letters and every pair is a
//! real pair), so they are the reader's eye and not this instrument.
//!
//! **Measured over the reference book's 363 chunks, 2026-12-17: 15 classes, 1 399 rows.** Three of the
//! seventeen named classes read **zero**, and each zero is measured rather than assumed —
//! `title-carries-index` and `title-underscored` read the *file name*'s figures, which are the archive's own
//! convention (`map.yaml`'s **364** titles carry **0** underscores), and `preserved-terms-are-latin` reads a
//! comment the **editorial** pass writes: **0** chunks carry it, `_Polished.md` carries it.

use super::assess;
use super::front_matter::{self, Markers};
use super::Chunk;
use crate::syntax;

/// A paragraph over this many characters is long, and over twice that is very long.
///
/// **Both figures are measured on `chunks_adoc/` at the bar this module reads, and the two bars are not the same.**
/// Over **1 500**: **245** paragraphs in **211** chunks of the book's **1 844** paragraphs — the reader's
/// report's figure, and it holds. Over **3 000**: **40** in **40**. The reader's report counted **81** over
/// **2 500**, which is a *different bar*: measured here, `>2500` is **81** and `>3000` is **40**, so the figure
/// is right and it belongs to the bar it was taken at. Naming the bar beside the number is what keeps a later
/// round from reading `40` as a fall from `81`.
const LONG: usize = 1_500;
const VERY_LONG: usize = 2 * LONG;

/// A title of this many words with no punctuation is two headings printed back to back. **The bar is
/// inclusive, and counting the shape is why**: `Coordinates and Axes The Triple Point` is **six** words —
/// Coordinates, and, Axes, The, Triple, Point — no mark, and two of the chunk's own headings joined, so a
/// title *of* six is the defect. The first version took the reader's figure of seven and read the shape at
/// zero, which is what a count taken from a report rather than from the file costs.
const GLUED_WORDS: usize = 6;

/// One defect in one chunk: the class, how many, and the chunk's own words the count came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defect {
    /// The class's name, kebab-case, and stable across runs so a later round can measure it down.
    pub name: &'static str,
    /// How many the chunk carries. `1` for a flag.
    pub count: usize,
    /// The chunk's own words the count was read from, trimmed and bounded, so the reader can open the file
    /// and check the count against something.
    pub evidence: String,
}

/// **Every class the pass can name**, in the order the modules declare them.
///
/// **The list exists so a class reading zero can be reported as zero** rather than disappearing. [`defects`]
/// keeps a chunk's own rows where `count > 0`, which is right per chunk and wrong per book: a rule that took a
/// class from **14** to **0** leaves no row behind, so the next round reads the class as never declared. The
/// reader's gate is *before and after on the same pages*, and a class missing from the after is not a before.
pub const CLASSES: &[&str] = &[
    "title-carries-index",
    "title-all-caps",
    "title-underscored",
    "title-glued",
    "title-caps-after-lowercase",
    "opens-mid-sentence",
    "paragraph-ends-on-a-word",
    "run-in-heading-fused",
    "stacked-headings",
    "no-section",
    "images-at-end",
    "caption-fused-into-prose",
    "glossary-fused-into-prose",
    "address-unclosed",
    "address-mark-unpaired",
    "long-paragraph",
    "very-long-paragraph",
    "contents-entries-glued",
    "front-page-empty",
    "page-range-absent",
    "preserved-terms-are-latin",
];

/// Every defect one chunk carries, in the order the classes are declared.
pub fn defects(chunk: &Chunk, pages: Option<(u32, u32)>, markers: &Markers) -> Vec<Defect> {
    let lines: Vec<&str> = chunk.content.lines().collect();
    let paragraphs = assess::paragraphs(&lines);
    let headings: Vec<&str> = headings(&lines);

    let mut found: Vec<Defect> = Vec::new();

    found.extend(title_defects(&chunk.title));
    found.extend(seam_defects(&paragraphs));
    found.extend(heading_defects(&lines, &headings));
    found.extend(picture_defects(&lines));
    found.extend(address_defects(&lines));
    found.extend(body_defects(&paragraphs));
    found.extend(front_matter_defects(chunk, &paragraphs, markers));
    found.extend(provenance_defects(chunk, pages, markers));

    found.retain(|defect| defect.count > 0);
    found
}

/// A title's trailing page marker — ` p157` — taken off, so the name the page printed is what the classes read.
///
/// The marker is written by `crates/cli/src/titles.rs` when a title is carried by more than one entry, and it is
/// the one fact every entry has, so it is not part of the name and not part of the glue count.
fn page_marker(title: &str) -> &str {
    let marker: usize = title
        .split_whitespace()
        .last()
        .filter(|word| word.len() > 1 && word.starts_with('p') && word[1..].chars().all(|c| c.is_ascii_digit()))
        // `checked_sub` because a whole name is not a marker: `p157` is the title, and the subtraction
        // underflows on it rather than returning zero.
        .and_then(|word| title.len().checked_sub(word.len() + 1))
        .unwrap_or(0);

    if marker == 0 { title } else { &title[..marker] }
}

/// The title the chunk prints under its own `# `.
///
/// **Two classes read zero, and the zero is measured rather than assumed.** The earlier plan reported the file
/// index on **357** titles and an underscore on **72**; both figures were taken off the **file name**, which
/// carries the archive's own numbering (`00078_`) and sanitises `:` into `_` — `crates/chunk`'s naming, not the
/// book's. `map.yaml`'s own titles hold neither: `grep -c "title: .*_"` over the reference book's **364**
/// `title:` lines is **0**, and p331's is `'Electromagnetism: The Unified Force Field'`, colon intact, against
/// the file `00328_Electromagnetism_ The Unified Force Field.md`. So the title is clean and the pair stays at
/// **0** rather than reporting the pipeline's own convention as a defect of the book.
fn title_defects(title: &str) -> Vec<Defect> {
    let trimmed = title.trim();
    // **A trailing page marker is the pipeline's, not the page's, and the measurement is `00155`** (task `00331`,
    // rule 14). A title carried twice takes the page it is on, so `Mechanical Advantage and Simple Machines` became
    // `… p157` — **six** words with no mark between them, which put it over `GLUED_WORDS` and made the class fire
    // on a name the page never printed that way. Measured on the carry: `title-glued` **114 → 115**, the one gain
    // being this chunk. The marker is taken off before the name is read, and the rest of the classes read the
    // title as it stands.
    let name = page_marker(trimmed);
    let words: Vec<&str> = name.split_whitespace().collect();
    let punctuated = name.chars().any(|character| matches!(character, '.' | ':' | ',' | ';' | '!' | '?' | '-' | '–' | '—' | '\'' | '"' | '(' ));

    vec![
        // **The file index printed as part of the title.** `00078` was on **357** of the earlier run, and it
        // is the pipeline's own numbering rather than the book's, so it is an addition inside a name.
        Defect {
            name: "title-carries-index",
            count: usize::from(starts_with_index(trimmed)),
            evidence: trimmed.to_string(),
        },
        // **The whole title in capitals** — measured **13** of the book's **363**, and the earlier plan's
        // **126** is not this count. The two figures are of different things: this reads the chunk's own `# `
        // title, where **13** are all-caps, while the book prints **1 125 of 1 346** `## ` section headings in
        // capitals, which is the page's own form and not a defect of a name (`docs/Objectives.md` → *What
        // "restored" means*: the language is the document's). The census is named below and not gated.
        Defect {
            name: "title-all-caps",
            count: usize::from(!trimmed.is_empty() && trimmed.chars().any(|c| c.is_alphabetic()) && !trimmed.chars().any(|c| c.is_lowercase())),
            evidence: trimmed.to_string(),
        },
        // **An underscore where a colon or an apostrophe belongs.** **72**, and the reason is that the file
        // name is derived from the title, so a title that arrives with `_` in it keeps it.
        Defect { name: "title-underscored", count: usize::from(trimmed.contains('_')), evidence: trimmed.to_string() },
        // **Two headings back to back with no mark between them.** `Coordinates and Axes The Triple Point`.
        Defect {
            name: "title-glued",
            count: usize::from(words.len() >= GLUED_WORDS && !punctuated),
            evidence: trimmed.to_string(),
        },
        // **A lowercase word immediately followed by capitals.** `Kinematics and Dynamics DYNAMICS` — the
        // book's own heading fused to the name the pipeline gave the chunk.
        Defect {
            name: "title-caps-after-lowercase",
            count: caps_after_lowercase(trimmed),
            evidence: trimmed.to_string(),
        },
    ]
}

/// Whether the title opens with the file's own five-digit index and an underscore.
fn starts_with_index(title: &str) -> bool {
    let prefix: Vec<char> = title.chars().take(6).collect();
    prefix.len() == 6 && prefix[..5].iter().all(|c| c.is_ascii_digit()) && prefix[5] == '_'
}

/// How many times a lower-case word is followed immediately by a run of four or more capitals.
fn caps_after_lowercase(title: &str) -> usize {
    let words: Vec<&str> = title.split_whitespace().collect();

    words
        .windows(2)
        .filter(|pair| {
            let (before, after) = (pair[0], pair[1]);
            before.chars().last().is_some_and(|last| last.is_lowercase())
                && after.chars().count() >= 4
                && after.chars().all(|c| !c.is_lowercase() && !c.is_whitespace())
                && after.chars().any(|c| c.is_alphabetic())
        })
        .count()
}

/// Whether a paragraph is a **list** rather than prose — the form `display` writes a run of headings into.
fn is_item(paragraph: &str) -> bool {
    syntax::is_item(paragraph)
}

/// The page-seam classes: a chunk that opens inside a sentence, and paragraphs that end mid-thought.
fn seam_defects(paragraphs: &[String]) -> Vec<Defect> {
    let opens_mid_sentence = paragraphs
        .first()
        .map(|paragraph| paragraph.trim_start().chars().next().is_some_and(|first| first.is_lowercase()))
        .unwrap_or(false);

    // **A list item is not a paragraph**, and the measurement is the four chunks rule 8 turned into lists:
    // `00007` **+4**, `00039` **+7**, `00095` **+4**, `00320` **+4**, with no prose moving at all. The class asks
    // whether a paragraph ends mid-thought — a page seam leaving a sentence open — and an item of a list of section
    // names ends on a word because that is what the page prints. Read as prose it is a false positive.
    let ends_on_a_word: Vec<&String> = paragraphs
        .iter()
        .filter(|paragraph| !is_item(paragraph))
        .filter(|paragraph| paragraph.chars().last().is_some_and(|last| last.is_alphanumeric()))
        .collect();

    vec![
        Defect {
            name: "opens-mid-sentence",
            count: usize::from(opens_mid_sentence),
            evidence: paragraphs.first().map(|p| bounded(p)).unwrap_or_default(),
        },
        // **A paragraph that ends on a word.** The reader's own class, *"a paragraph ends on a word,
        // mid-sentence"*. **140** of the **363** carry one and **180** paragraphs in total, and the cause is
        // the page seam rather than the chunk: `00321`'s join fires where the next page's indents say its
        // first line continues, and a page that runs out at the end of a whole word leaves the sentence open.
        Defect {
            name: "paragraph-ends-on-a-word",
            count: ends_on_a_word.len(),
            evidence: ends_on_a_word.first().map(|p| bounded(p)).unwrap_or_default(),
        },
        // **The page's running header fused to the chapter title.** Found by *reading* the files and not by
        // the counts above: `00018` prints `KINEMATICS AND Kinematics and Dynamics DYNAMICS` on its own line,
        // and the same shape is on **6** chunks — `GRAVITY AND Gravity and Gravitation GRAVITATION`,
        // `STATICS AND Statics and Equilibrium EQUILIBRIUM`, `BUOYANCY Buoyancy`. The closest existing class,
        // `title-caps-after-lowercase`, read **1**, because it looks at the title and not at the page's first
        // line, so a count taken from a report is not the same as a count taken from the file.
        Defect {
            name: "run-in-heading-fused",
            count: paragraphs.iter().filter(|paragraph| fused_run_in(paragraph)).count(),
            evidence: paragraphs.iter().find(|paragraph| fused_run_in(paragraph)).map(|p| bounded(p)).unwrap_or_default(),
        },
    ]
}

/// Whether a short paragraph is the page's running header printed back to back with the chapter title.
///
/// The rule is a run of **all-capital words** followed immediately by a **mixed-case word**, bounded to a
/// heading's length — **200** characters and **12** words — so a sentence that happens to open with a capital
/// word is not one. Measured on the reference book: **6** paragraphs in **6** chunks, and every one of the six
/// is the shape (`BUOYANCY Buoyancy`, `INTERFERENCE Interference`).
fn fused_run_in(paragraph: &str) -> bool {
    const MAX_CHARS: usize = 200;
    const MAX_WORDS: usize = 12;

    let words: Vec<&str> = paragraph.split_whitespace().collect();
    if words.len() < 2 || words.len() > MAX_WORDS || paragraph.chars().count() > MAX_CHARS {
        return false;
    }

    let capitals = |word: &str| word.chars().count() >= 3 && word.chars().all(|c| c.is_alphabetic() && c.is_uppercase());
    let mixed = |word: &str| word.starts_with(|c: char| c.is_uppercase()) && word.chars().any(|c| c.is_lowercase());

    let run = words.iter().take_while(|word| capitals(word)).count();

    run >= 1 && run < words.len() && mixed(words[run])
}

/// The heading classes: stacked headings, and a chunk that prints none at all.
fn heading_defects(lines: &[&str], headings: &[&str]) -> Vec<Defect> {
    // **Two headings with no body between them.** The measured shape is `POINTING THE WAY TOWARD` /
    // `## NEWTON` on `00017` and `MASS AND GRAVITATIONAL` / `## ACCELERATION` on `00018` — one heading
    // printed across two lines by the scan and the second half promoted to a heading. **133** on the
    // earlier run.
    //
    // The blank lines between two headings do not make a body, so the next heading is found past them: a
    // `## ` line whose next non-blank line is another `## ` line is one pair.
    let stacked = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| syntax::is_level(line, 2))
        .filter(|(index, _)| {
            lines.iter().skip(*index + 1).find(|line| !line.trim().is_empty()).is_some_and(|next| syntax::is_level(next, 2))
        })
        .count();

    vec![
        Defect { name: "stacked-headings", count: stacked, evidence: headings.first().copied().unwrap_or_default().to_string() },
        // **No section at all.** **49** of the **363**, and every one of them is a front page or a page the
        // scan gave no heading — which is why the count moved **up** by two in round 2 rather than down: a
        // one-page front chunk has no `##` heading to fail on.
        Defect { name: "no-section", count: usize::from(headings.is_empty()), evidence: String::new() },
    ]
}

/// The picture classes: the images parked at the end, and a caption fused into the prose beside them.
fn picture_defects(lines: &[&str]) -> Vec<Defect> {
    let images: Vec<&&str> = lines.iter().filter(|line| line.contains("![")).collect();
    // **A list item is not prose**, and `display` is the measurement that put it here (task `00331`, rule 8). A
    // composite page's essays became list items under the display title, and this test reads any line that is not
    // a heading and not a picture as prose — so the seven pages that became lists moved `images-at-end` **78 → 85**
    // without a picture moving at all. The question is whether the *prose* ends before the pictures, and a list of
    // section names is not prose.
    let last_prose = lines
        .iter()
        .rposition(|line| !syntax::is_heading(line) && !is_item(line) && !line.trim().is_empty() && !line.contains("!["));
    let at_the_end = match last_prose {
        Some(text) => lines.iter().enumerate().all(|(index, line)| !line.contains("![") || index > text),
        None => false,
    };
    let captions = fused_caps_runs(assess::paragraphs(lines));
    let glossaries = fused_glossary(assess::paragraphs(lines));

    vec![
        Defect {
            name: "images-at-end",
            count: usize::from(at_the_end && !images.is_empty()),
            evidence: images.first().map(|line| line.to_string()).unwrap_or_default(),
        },
        // **A caption printed inside the prose.** `00328` carries
        // `This in turn MAGLEV TRAINS, LIKE THIS EXPERIMENTAL ONE IN MIYAZAKI, JAPAN, MAY REPRESENT THE
        // FUTURE OF would make possible…` — the plate's caption run into the sentence around it, which is
        // why the sentence has no verb and the caption has no place. **26** as separate all-caps paragraphs
        // and **10** merged into body text on the earlier run.
        Defect {
            name: "caption-fused-into-prose",
            count: captions.len(),
            evidence: captions.first().cloned().unwrap_or_default(),
        },
        // **A glossary entry fused into the prose.** `00328` carries `comELECTROMAGNET: A type of magnet in
        // which an object is charged…` — the marginal definition `electromagnet:` with its first letters
        // taken by the line above it.
        Defect {
            name: "glossary-fused-into-prose",
            count: glossaries.len(),
            evidence: glossaries.first().cloned().unwrap_or_default(),
        },
    ]
}

/// **The address classes**: a link whose bracket never closed, and a mark left unpaired inside one.
///
/// **The reader asked for both before the book is assembled**, 2026-12-21: *"The links that have wrong syntax or any
/// element that has wrong markdown syntax should have been caught before we reach that point."* Neither was caught —
/// both sat inside a line no class in this file read, and the triage reported **2 149** rows over **8** classes with
/// no row for either.
///
/// **Measured on both copies of the reference book, 2026-12-21, and the two differ by one class.** Canonical:
/// **2** unclosed and **22** unpaired over **18** lines. Derived: **2** unclosed and **0** unpaired. Both unclosed
/// addresses are the same pair, on one line — `chunks_adoc/00007_Friction.adoc:122`, where the page's own typesetting ran
/// the closing bracket away — and the derived copy carries them because a bracket the page never closed keeps the
/// page's own text (`links::compacted`'s own test), so it survives the compaction into one file,
/// `00193_Friction _ Friction.md`.
///
/// **The unpaired class reads zero on the derived copy and that is the measurement, not an absence.** The derived
/// copy carries an address as a bare domain, so there is no bracket left for a mark to sit inside; the canonical copy
/// keeps the whole address, because a person reads it and a link resolves there.
fn address_defects(lines: &[&str]) -> Vec<Defect> {
    let unclosed: Vec<String> = lines.iter().flat_map(|line| super::links::unclosed(line)).collect();
    let unpaired: Vec<String> = lines.iter().flat_map(|line| super::links::unpaired_marks_in(line)).collect();

    vec![
        Defect {
            name: "address-unclosed",
            count: unclosed.len(),
            evidence: unclosed.first().cloned().unwrap_or_default(),
        },
        Defect {
            name: "address-mark-unpaired",
            count: unpaired.len(),
            evidence: unpaired.first().cloned().unwrap_or_default(),
        },
    ]
}

/// The body classes: long paragraphs, and a chunk whose heading has nothing under it.
fn body_defects(paragraphs: &[String]) -> Vec<Defect> {
    let long = paragraphs.iter().filter(|p| p.chars().count() > LONG).count();
    let very_long = paragraphs.iter().filter(|p| p.chars().count() > VERY_LONG).count();

    vec![
        Defect { name: "long-paragraph", count: long, evidence: String::new() },
        Defect { name: "very-long-paragraph", count: very_long, evidence: String::new() },
    ]
}

/// The front matter's own classes: a contents page whose entries are glued into one paragraph, and a front
/// page whose text never arrived.
fn front_matter_defects(chunk: &Chunk, paragraphs: &[String], markers: &Markers) -> Vec<Defect> {
    let kind = front_matter::name_for(chunk.start_page.unwrap_or(0), &chunk.content, markers);
    let contents = kind == Some("Table Of Contents");

    // **The dot runs sit in one paragraph.** `00003_Table Of Contents.md` holds
    // `Frame of Reference…… 3 Kinematics and Dynamics …… 13 Density and Volume …… 21 …` as a single block,
    // because the page's lines are joined by the prose assembler. The book's contents is the routing source
    // (`front_matter.rs`), so a contents page that is one paragraph cannot route anything.
    let glued = usize::from(
        contents
            && paragraphs
                .iter()
                .any(|paragraph| front_matter::dot_runs(paragraph) >= 3),
    );

    // **A front page whose text never arrived.** `00000_Cover.md` is **9 bytes** — `# Cover` and nothing
    // else — against the cover's own `SCIENCE / EVERYDAY / THINGS / OF`. The words are dropped as furniture
    // because the book prints them in its foot, so the cover is the one page whose whole text is furniture.
    let empty = usize::from(
        chunk.start_page == Some(1)
            && !paragraphs.iter().any(|paragraph| !paragraph.trim().is_empty()),
    );

    vec![
        Defect { name: "contents-entries-glued", count: glued, evidence: String::new() },
        Defect { name: "front-page-empty", count: empty, evidence: String::new() },
    ]
}

/// The provenance classes: the page range the chunk does not carry, and the glossary comment whose terms
/// are not the book's foreign words.
fn provenance_defects(chunk: &Chunk, pages: Option<(u32, u32)>, markers: &Markers) -> Vec<Defect> {
    // **The chunk carries no page range at all.** `*Source:*` is **0** over the earlier run and the
    // `<!-- SOURCE PAGE RANGE` comment is what `00325` is about: `polished.rs:174` reads the range back off
    // the chunk's own text by a regex that matches nothing, so every chapter comes back `not inferred`.
    let absent = usize::from(!chunk.content.contains("SOURCE PAGE RANGE") && !chunk.content.contains("*Source:"));

    // **The preserved-terms comment lists words the book does not treat as foreign.** Measured: the comment
    // is in **260** chunks and absent in **97**, and the terms it lists are `involving`, `viewing`,
    // `fastest`, `http`, `html` — English words and URL fragments, so `preserve_terms_exact` is reading a
    // glossary rather than the document's own vocabulary.
    let terms = preserved_terms(&chunk.content, markers);
    let latin = usize::from(!terms.is_empty() && terms.iter().all(|term| term.is_ascii()));

    vec![
        Defect {
            name: "page-range-absent",
            count: absent,
            evidence: pages.map_or(String::from("-"), |(start, end)| format!("{start}-{end}")),
        },
        Defect { name: "preserved-terms-are-latin", count: latin, evidence: terms.join(", ") },
    ]
}

/// The chunk's `## ` headings, in the order the chunk prints them.
fn headings<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines
        .iter()
        .filter(|line| syntax::is_level(line, 2))
        .map(|line| syntax::heading_title(line).unwrap_or(""))
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

/// **A run of three or more capitals inside a sentence**, bounded to 120 characters so the evidence is a
/// caption and not a page.
fn fused_caps_runs(paragraphs: Vec<String>) -> Vec<String> {
    paragraphs
        .iter()
        .filter(|paragraph| paragraph.chars().count() > 200)
        .filter_map(|paragraph| {
            let words: Vec<&str> = paragraph.split_whitespace().collect();
            words
                .windows(3)
                .find(|window| window.iter().all(|word| word.chars().count() >= 3 && word.chars().all(|c| !c.is_lowercase() && !c.is_whitespace())))
                .map(|window| bounded(&window.join(" ")))
        })
        .collect()
}

/// **A lower-case word fused to capitals and closed by a colon** — `comELECTROMAGNET:`.
fn fused_glossary(paragraphs: Vec<String>) -> Vec<String> {
    paragraphs
        .iter()
        .filter_map(|paragraph| {
            let words: Vec<&str> = paragraph.split_whitespace().collect();
            words
                .iter()
                .position(|word| {
                    word.ends_with(':')
                        && word.chars().any(|c| c.is_lowercase())
                        && word.chars().any(|c| c.is_uppercase())
                })
                .map(|index| bounded(words[index]))
        })
        .collect()
}

/// The terms the chunk's `PRESERVED NON-ENGLISH TERMS` comment carries, comma separated.
fn preserved_terms(content: &str, _markers: &Markers) -> Vec<String> {
    let Some(line) = content.lines().find(|line| line.contains("PRESERVED NON-ENGLISH TERMS")) else {
        return Vec::new();
    };

    line.split(':')
        .skip(1)
        .flat_map(|tail| tail.split(','))
        .map(str::trim)
        .filter(|term| !term.is_empty() && term.len() < 40)
        .take(12)
        .map(str::to_string)
        .collect()
}

/// Bound a piece of evidence so a row stays a row and the file stays readable.
fn bounded(text: &str) -> String {
    let trimmed = text.trim();

    // **A line inside the bound is returned as it stands**, so the evidence is the chunk's own words and
    // not the bound's.
    if trimmed.chars().count() <= 120 {
        return trimmed.to_string();
    }
    format!("{}…", trimmed.chars().take(120).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(name: &str, title: &str, content: &str) -> Chunk {
        Chunk { name: name.to_string(), title: title.to_string(), content: content.to_string(), start_page: None, end_page: None, level: 0, printed_start: None }
    }

    fn markers() -> Markers {
        front_matter::reference_markers()
    }

    /// **The file index is an addition inside a name**, and the rule takes the first five characters only —
    /// `000078` is six digits and is not the file's index shape.
    #[test]
    fn a_title_carrying_the_file_index_is_a_defect() {
        assert!(starts_with_index("00078_Golf balls and dimples"));
        assert!(!starts_with_index("000078_Golf"), "six digits is not the index shape");
        assert!(!starts_with_index("Frame of Reference"));
    }

    /// **A page's running header fused to the chapter title is one defect**, and a sentence opening on a
    /// capital word is not. Both shapes are the book's own: the six measured on `chunks_adoc/` are
    /// `KINEMATICS AND Kinematics and Dynamics DYNAMICS`, `GRAVITY AND Gravity and Gravitation GRAVITATION`,
    /// `STATICS AND Statics and Equilibrium EQUILIBRIUM`, `MOLECULAR DYNAMICS Molecular Dynamics`,
    /// `BUOYANCY Buoyancy` and `INTERFERENCE Interference`.
    #[test]
    fn a_fused_run_in_heading_is_reported_and_a_sentence_is_not() {
        assert!(fused_run_in("KINEMATICS AND Kinematics and Dynamics DYNAMICS"));
        assert!(fused_run_in("BUOYANCY Buoyancy"));
        assert!(!fused_run_in("Buoyancy is the principle that a body in a fluid"), "a sentence, not a heading");
        let repeated = "EARTH GRAVITY AND WEIGHT".repeat(20);
        assert!(!fused_run_in(&repeated), "a heading is short; prose is not");
    }

    /// **A lowercase word followed by capitals is the book's heading fused to the pipeline's name**, measured
    /// on `00018_Kinematics and Dynamics DYNAMICS`, and a plain Title Case title carries none.
    #[test]
    fn capitals_after_a_lowercase_word_are_counted() {
        assert_eq!(caps_after_lowercase("Kinematics and Dynamics DYNAMICS"), 1);
        assert_eq!(caps_after_lowercase("Frame of Reference"), 0);
        assert_eq!(caps_after_lowercase("Electromagnetism: The Unified Force Field"), 0);
    }

    /// **A list item is not a paragraph that ends mid-thought.** `00007` and `00039` became lists under rule 8 and
    /// carried the class **+4** and **+7** with no prose moving at all, because every item of a list of section
    /// names ends on a word — which is what the page prints. The same items read as prose do carry it.
    #[test]
    fn a_list_of_section_names_does_not_end_on_a_word() {
        let listed = chunk("00007_General.md", "General Concepts", "## GENERAL CONCEPTS\n\n- FRAME OF REFERENCE\n- KINEMATICS AND DYNAMICS");
        let prose = chunk("00007_General.md", "General Concepts", "## GENERAL CONCEPTS\n\nFRAME OF REFERENCE\nKINEMATICS AND DYNAMICS");

        // **A count of zero carries no row** — `defects` retains only what a chunk carries — so the list reads
        // as the class being *absent* and the prose as it being *there*.
        assert!(
            !defects(&listed, None, &markers()).iter().any(|d| d.name == "paragraph-ends-on-a-word"),
            "the items are a list, not paragraphs"
        );
        assert_eq!(
            defects(&prose, None, &markers()).iter().find(|d| d.name == "paragraph-ends-on-a-word").map(|d| d.count),
            Some(1),
            "the same lines read as prose end on a word"
        );
    }

    /// **A title of six words and no mark is two headings printed back to back**, which is the measured
    /// `Coordinates and Axes The Triple Point` — six words, and a colon in the same length is not.
    #[test]
    fn a_long_unpunctuated_title_is_two_headings_joined() {
        let defects = title_defects("Coordinates and Axes The Triple Point");

        assert_eq!(defects.iter().find(|d| d.name == "title-glued").map(|d| d.count), Some(1));
        let punctuated = title_defects("Electromagnetism: The Unified Force Field of Motion");
        assert_eq!(punctuated.iter().find(|d| d.name == "title-glued").map(|d| d.count), Some(0), "a colon is a mark");
    }

    /// **The title carries neither the file index nor an underscore** — the two figures the earlier plan
    /// reported were taken off the file name, where the archive puts its own numbering and sanitises `:` into
    /// `_`. Measured on p331's own title against the file `00328_Electromagnetism_ The Unified Force Field.md`.
    #[test]
    fn the_clean_title_carries_neither_index_nor_underscore() {
        let found = title_defects("Electromagnetism: The Unified Force Field");

        assert_eq!(found.iter().find(|d| d.name == "title-carries-index").map(|d| d.count), Some(0));
        assert_eq!(found.iter().find(|d| d.name == "title-underscored").map(|d| d.count), Some(0));
    }

    /// **Two headings with no body between them are stacked**, and the measured shape is `00017`'s
    /// `POINTING THE WAY TOWARD` / `## NEWTON`.
    #[test]
    fn headings_with_no_body_between_are_stacked() {
        let lines: Vec<&str> = "# Pointing the way toward\n\n## NEWTON\n\n## Acceleration\n\nA body falls.".lines().collect();

        assert_eq!(heading_defects(&lines, &headings(&lines))[0].count, 1, "one pair, `## NEWTON` into `## Acceleration`");
        let clean: Vec<&str> = "# Momentum\n\n## Conservation\n\nMomentum is conserved.".lines().collect();
        assert_eq!(heading_defects(&clean, &headings(&clean))[0].count, 0);
    }

    /// **A caption inside a long sentence is fused**, measured on `00328`'s
    /// `MAGLEV TRAINS, LIKE THIS EXPERIMENTAL ONE IN MIYAZAKI, JAPAN, MAY REPRESENT THE FUTURE OF`.
    #[test]
    fn a_caption_run_inside_prose_is_reported() {
        let content = "# Electromagnetism\n\n## Mass Transit\n\nThis in turn MAGLEV TRAINS, LIKE THIS EXPERIMENTAL ONE IN MIYAZAKI, JAPAN, MAY REPRESENT THE FUTURE OF would make possible a form of transport that could move large numbers of people in relative comfort.";

        let defects = defects(&chunk("00328_a.md", "Electromagnetism", content), Some((300, 300)), &markers());

        assert!(defects.iter().any(|d| d.name == "caption-fused-into-prose" && d.count == 1), "{:?}", defects);
    }

    /// **A glossary head fused into the prose**, measured on `00328`'s `comELECTROMAGNET:` — the marginal
    /// definition with its first letters taken by the line above it.
    #[test]
    fn a_fused_glossary_head_is_reported() {
        let content = "# Electromagnetism\n\n## Mass Transit\n\nThus an electromagnet can be turned on or off. comELECTROMAGNET: A type of magnet in which an object is charged by an electrical current.";

        let defects = defects(&chunk("00328_a.md", "Electromagnetism", content), Some((300, 300)), &markers());

        let found = defects.iter().find(|d| d.name == "glossary-fused-into-prose");
        assert_eq!(found.map(|d| d.count), Some(1), "{:?}", defects);
        assert!(found.map(|d| d.evidence.contains(':')).unwrap_or(false), "the evidence is the head itself");
    }

    /// **A contents page whose entries sit in one paragraph** is the routing source unreadable, measured on
    /// `00003_Table Of Contents.md` — and **the same page one entry per line is not a defect**, which is what
    /// makes the count a fact about the assembly rather than about the page.
    ///
    /// The fixture is the real page's shape: **44** dot runs, the bar `front_matter::MIN_ENTRIES` is set
    /// against, so `name_for` names the page. Two synthetic entries measure **2**, under the bar, and the
    /// first version of this test asserted a contents page on them.
    /// **A trailing page marker is not part of the name** (task `00331`, rule 14). `00155` is the measurement:
    /// the title carried twice takes the page it is on, and `… p157` is **six** words with no mark between them,
    /// which put it over `GLUED_WORDS` and made the class fire on a name the page never printed that way.
    #[test]
    fn a_page_marker_does_not_put_a_title_over_the_glue_bar() {
        let marked = title_defects("Mechanical Advantage and Simple Machines p157");

        assert_eq!(marked.iter().find(|d| d.name == "title-glued").map(|d| d.count), Some(0), "five words and a marker");
        assert_eq!(page_marker("Mechanical Advantage and Simple Machines p157"), "Mechanical Advantage and Simple Machines");
        assert_eq!(page_marker("The Hydraulic Press"), "The Hydraulic Press", "no marker, so the title as it stands");
        assert_eq!(page_marker("p157"), "p157", "a whole name is not a marker");
    }

    #[test]
    fn a_contents_page_glued_into_one_paragraph_is_reported() {
        let entries: Vec<String> = (1..=44).map(|index| format!("Entry {}....................... {}", index, index)).collect();
        let glued = format!("# Table Of Contents\n\n## GENERAL CONCEPTS\n\n{}", entries.join(" "));
        let one_per_line: String = format!(
            "# Table Of Contents\n\n## GENERAL CONCEPTS\n\n{}",
            (1..=44).map(|index| format!("Entry {}....................... {}", index, index)).collect::<Vec<_>>().join("\n\n"),
        );

        let count = |content: &str| {
            let mut page = chunk("00003_a.md", "Table Of Contents", content);
            page.start_page = Some(4);
            let found = front_matter_defects(&page, &assess::paragraphs(&content.lines().collect::<Vec<_>>()), &markers());

            found.iter().find(|d| d.name == "contents-entries-glued").map(|d| d.count)
        };

        assert_eq!(count(&glued), Some(1), "the whole contents in one paragraph");
        assert_eq!(count(&one_per_line), Some(0), "one entry per line is the page as the book prints it");
    }

    /// **A front page whose text never arrived** — `00000_Cover.md` is **9 bytes**, `# Cover` and nothing
    /// else, because the cover's own words are the words the book prints in its foot.
    #[test]
    fn an_empty_cover_page_is_reported() {
        let cover = chunk("00000_a.md", "Cover", "# Cover\n\n");
        let mut cover = cover;
        cover.start_page = Some(1);

        let found = front_matter_defects(&cover, &assess::paragraphs(&cover.content.lines().collect::<Vec<_>>()), &markers());

        assert_eq!(found.iter().find(|d| d.name == "front-page-empty").map(|d| d.count), Some(1), "{:?}", found);
    }

    /// **The page's own line, and both of its addresses.** `chunks_adoc/00007_Friction.adoc:122` carries
    /// `<http://focus.aps.org/v3/st9.html(March 8, 2001)` and `<http://www.exploratorium.edu/skateboarding/
    /// (March 8, 2001)` with no closing bracket anywhere on the line, and a rule that stopped at the first `<` would
    /// report **1** where the line carries **2**.
    #[test]
    fn an_address_the_page_never_closed_is_reported_twice_on_one_line() {
        let line = "_Skateboard Science_ (Web site). <http://focus.aps.org/v3/st9.html(March 8, 2001). Rutherford. <http://www.exploratorium.edu/skateboarding/ (March 8, 2001).";

        let found = address_defects(&[line]);

        assert_eq!(found.iter().find(|d| d.name == "address-unclosed").map(|d| d.count), Some(2), "{:?}", found);
        assert_eq!(found.iter().find(|d| d.name == "address-mark-unpaired").map(|d| d.count), Some(0));
    }

    /// **A well-formed address carries nothing**, and a comment is not an address: the book carries **1 334**
    /// `<!-- … -->` comments and none of them is a link.
    #[test]
    fn a_closed_address_and_a_comment_read_clean() {
        let lines = [
            "Fleisher, Paul. _Relativity._ <http://www.physics.reading.ac.uk/units/flap/frameref.html> (March 21, 2001).",
            "<!-- pages 2-7 -->",
            "a body in motion stays in motion, v < 5 m/s",
        ];

        let found = address_defects(&lines);

        assert_eq!(found.iter().find(|d| d.name == "address-unclosed").map(|d| d.count), Some(0), "{:?}", found);
        assert_eq!(found.iter().find(|d| d.name == "address-mark-unpaired").map(|d| d.count), Some(0), "{:?}", found);
    }

    /// **An underscore inside a host is a legal character and not a broken mark**, and an odd one is: the same
    /// character reads two ways by where it sits, which is why this is a class of its own and not the mark rule.
    /// Measured: **27** of the book's **156** addresses carry an underscore.
    #[test]
    fn a_mark_left_unpaired_inside_an_address_is_reported() {
        let paired = address_defects(&["see <http://www.handyharmancanada.com/TheBrazingBook/comparis.html>"]);
        let lone = address_defects(&["see <http://muttley.ucdavis.edu/_Book/Advanced/index.html>"]);
        let doubled = address_defects(&["see <http://www.physlink.com/advanced__index.html>"]);

        assert_eq!(paired.iter().find(|d| d.name == "address-mark-unpaired").map(|d| d.count), Some(0));
        assert_eq!(lone.iter().find(|d| d.name == "address-mark-unpaired").map(|d| d.count), Some(1), "{:?}", lone);
        assert_eq!(doubled.iter().find(|d| d.name == "address-mark-unpaired").map(|d| d.count), Some(0), "a pair is a pair");
    }

    /// **The evidence is bounded**, so a row stays a row: a 400-character paragraph is reported as 120
    /// characters and an ellipsis, and a line inside the bound is returned as it stands.
    #[test]
    fn evidence_is_bounded_and_marked() {
        let long: String = "a".repeat(400);

        let taken = bounded(&long);

        assert_eq!(taken.chars().count(), 121, "120 characters and the mark");
        assert!(taken.ends_with('…'), "{}", taken);
        assert_eq!(bounded("  short  "), "short", "a short line is returned as it stands");
    }

    /// **Every class a chunk can carry is one the book declares**, so a class read at zero is reported as zero and
    /// not dropped as though it were never there. The list and the seven group functions are two copies of the same
    /// fact, and this is what keeps them from drifting apart.
    #[test]
    fn every_class_a_chunk_can_carry_is_declared() {
        let body = format!("= GAS LAWS\n\n== GAS LAWS\n\n== PRESSURE\n\n![fig](f.png)\n\nBuoyancy Archimedes Displacement Density\n\n{}", "a".repeat(1_600));

        let loaded = chunk(
            "00001_a.md",
            "GAS LAWS Gases respond more dramatically to temperature and pressure of the whole body of gas",
            &body,
        );

        let found = defects(&loaded, None, &markers());
        let named: Vec<&str> = found.iter().map(|defect| defect.name).collect();

        assert!(!named.is_empty(), "a chunk this shape carries something: {:?}", named);
        assert!(named.iter().all(|name| CLASSES.contains(name)), "undeclared: {:?}", named);

        let unique: Vec<&str> = { let mut seen: Vec<&str> = Vec::new(); CLASSES.iter().copied().filter(|name| !seen.contains(name) && { seen.push(name); true }).collect() };
        assert_eq!(unique.len(), CLASSES.len(), "a class is declared once: {:?}", CLASSES);
    }

    /// **A chunk in shape carries no defect but the two that are true of every chapter** — the missing page
    /// range, which `00325` owns, and nothing else.
    #[test]
    fn a_clean_chunk_carries_only_the_provenance_defect() {
        let content = "# Golf Balls\n\n## Why They Are Dimpled\n\nA dimpled ball reduces drag, and it flies further than a smooth one.";

        let found = defects(&chunk("00001_a.md", "Golf Balls", content), Some((9, 9)), &markers());

        assert_eq!(found.iter().map(|d| d.name).collect::<Vec<_>>(), vec!["page-range-absent"], "{:?}", found);
    }
}