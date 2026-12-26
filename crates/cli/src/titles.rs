//! `00278` — the name the pipeline gives a group it invented.
//!
//! A fallback group is named `Unstructured pages 1-3`, which says **where** it is and nothing about
//! **what** it holds. The reader's rule: *"give AI generated titles to make processing it easier
//! (given that we will mention that this is an enhancement feature that was not in the original
//! ebook)."*
//!
//! So the generation is the feature and the **mark** is the invariant: `crates/chunk` marks every
//! invented name as an addition in the chunk and in `map.yaml` whether or not an endpoint answers, and
//! this module only replaces the name. `DATA_CRUNCHER_GENERATE_TITLES` turns the replacement on; with
//! it off — and with the endpoint down — the run produces exactly what it produced before, which is
//! what keeps the chunker's byte-for-byte reproducibility (`3 265 of 3 265` captured chunks) intact.

use chunk::prose::{kept_lines, Furniture};
use chunk::StructureEntry;
use llm::{Config, Message};

/// The characters of a group's own text the title is read from. A group can run past the fallback
/// target and a page can run past that too, so the request is bounded here rather than by the group.
const MAX_SOURCE_CHARS: usize = 4_000;

/// The tokens a title is allowed to use. One line, so a title cannot arrive as a paragraph.
const MAX_TOKENS: u32 = 48;

/// **Whether the endpoint is asked to think before it answers a name**, and it is not (`00362`, step 1).
///
/// `00374`'s measured finding is that a reasoning model spends the answer budget on its thinking first, and the
/// naming pass is the case that proves it on this machine: asked to name three pages of Rumi with thinking on, the
/// resident endpoint spent the whole **48**-token budget on reasoning and returned **0** characters in the answer
/// channel — so the fallback in `crates/llm` read the reasoning instead and **19 of 19** Rumi chapters came back
/// named after the prompt's own scaffolding, `Input: … Task: Name the section these pages hold in … Constraint 1`.
/// The same ask with the switch off returned **12** characters in the answer channel and **0** in the reasoning one.
///
/// **A name is one line and at most eight words**, so there is nothing to reason about: the source is read, the name
/// is written. The route *narrows* the switch and never widens it, so `DATA_CRUNCHER_LLM_THINKING=false` still
/// reaches every other leg untouched.
const NAME_THINKING: bool = false;

/// One title per **generated** entry, in order. An entry whose title could not be had is simply
/// absent from the result, so the caller's list may be shorter than the number of groups — and
/// [`chunk::structure_for`] leaves those groups on their page-range name.
/// `pages` is the book's own pages, and the title is read from **what the chunk carries** rather than from
/// the raw text — see [`source_of`].
pub fn generate(entries: &[StructureEntry], pages: &[extract::PageText]) -> Vec<String> {
    if !asked_for() {
        return Vec::new();
    }

    let config = naming_config(Config::from_environment());
    // **Counted over the whole book, once** — the furniture is a property of the book and not of a group, so
    // reading it per entry would recount every page for every entry.
    let furniture = Furniture::from_book(
        &pages.iter().map(|page| page.text.as_str()).collect::<Vec<_>>(),
        &{pages.iter().map(|page| page.regions.iter().filter(|region| region.label.as_str() == "doc_title").map(|region| region.text.clone()).collect::<Vec<_>>()).collect::<Vec<_>>()}
    );

    // **The pair carries its entry's index** so a repeat can be settled against the page it is on: the result is
    // a list of titles and an entry whose title could not be had is simply absent, so the position in the result
    // is not the position in `entries` and a duplicate cannot be traced back without the index.
    // **An entry that already carries a name is not named again** (task `00336`) — the same test
    // `chunk::name_generated` runs, so the request is not spent on a name the structure pass already has. The
    // front matter is the case: one entry for the whole of a book's front, named `Front matter`.
    let named: Vec<(usize, String)> = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.generated && entry.title.is_empty())
        .filter_map(|(index, entry)| title(&config, entry, pages, &furniture).map(|title| (index, title)))
        .collect();

    settle_repeats(named, entries).into_iter().map(|(_, title)| title).collect()
}

/// A title carried by more than one entry takes **the page it is on** (task `00331`, rule 14).
///
/// The first copy keeps the name and every later one carries its page, because the page is the one fact every
/// entry has and the citation already names it. Measured over the reference book's **363** entries after rule 13
/// took the front-matter labels off the body pages: **3** titles carried twice and **3** extra copies —
/// `Mechanical Advantage and Simple Machines` (pp. 156, 157), `The Hydraulic Press` (pp. 159, 166) and
/// `Wave Motion Terminology Definitions` (pp. 303, 344), the last two key-terms pages whose own first headings
/// are the *same* word, which is why the distinguisher is the page and not the heading.
///
/// An entry with no page keeps the name it has: a title without a page to name it by is not made worse by a
/// suffix that says nothing.
fn settle_repeats(named: Vec<(usize, String)>, entries: &[StructureEntry]) -> Vec<(usize, String)> {
    let mut seen = std::collections::HashSet::new();

    named
        .into_iter()
        .map(|(index, title)| {
            if seen.insert(title.clone()) {
                return (index, title);
            }

            // The **start** page when the entry has one and the end when it does not — both are plain `u32` on
            // `StructureEntry`, so "has one" is a number above zero and not an `Option`.
            let page = entries
                .get(index)
                .and_then(|entry| [entry.start_page, entry.end_page].into_iter().find(|page| *page > 0));

            // **No parentheses, and the measurement is the chunk's own file name** (task `00331`, rule 14). The
            // title becomes the file's name through the archive's sanitiser, which turns `(` and `)` into `_`, so
            // `(p. 344)` landed on disk as `00341_Wave Motion Terminology Definitions _p_ 344.md` — a space inside
            // a name and two stray underscores, in the one place the reader opens. `p344` names the same page and
            // survives the sanitiser whole.
            match page {
                Some(page) => (index, format!("{title} p{page}")),
                None => (index, title),
            }
        })
        .collect()
}

/// The words a group is named from, **the same words the chunk carries** (task `00312`, the reader's point
/// 3).
///
/// **Measured over the 361 generated titles of *Science of Everyday Things*: 121 named the chunk after the
/// book's own section furniture** — `REAL-LIFE APPLICATIONS Points and Graphs`, `Key Terms _continued`,
/// `Torque Concept How It Works Real-Life Applications` — and **10** after its running head, `VOLUME 2_
/// REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS`. The cause was the source: `entry.content` is the structure
/// pass's raw join of the page text, furniture and footers included, so the model was shown `KEY TERMS` and
/// `30 VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS` beside the prose and named what it read.
///
/// So the request goes through the same deterministic assembly the body goes through —
/// [`kept_lines`], with the book's furniture dropped by count and by pattern — and the book's own headings
/// stay in, because a heading is the best name a page has.
///
/// **`entry.content` is the fallback, and it is what a sectioned source has.** A source with no pages
/// carries its text on the entry and nowhere else.
fn source_of(entry: &StructureEntry, pages: &[extract::PageText], furniture: &Furniture) -> String {
    if pages.is_empty() {
        return entry.content.as_deref().unwrap_or_default().chars().take(MAX_SOURCE_CHARS).collect();
    }

    let lines: Vec<&str> = pages
        .iter()
        .filter(|page| page.n >= entry.start_page && page.n <= entry.end_page)
        .flat_map(|page| page.text.lines().map(str::trim).filter(|line| !line.is_empty()))
        .collect();

    kept_lines(&lines, furniture).join(" ").chars().take(MAX_SOURCE_CHARS).collect()
}

/// **The config a name is asked with** (`00362`, step 1). [`NAME_THINKING`] and the reader's switch, narrowed
/// rather than widened, on the same shape `crates/cli/src/commands/restore.rs` gives a repair.
fn naming_config(config: Config) -> Config {
    Config { thinking: NAME_THINKING && config.thinking, ..config }
}

/// Whether the reader asked for the generated names. Off by default, so the chunker stays
/// reproducible and offline-clean and the enhancement is the thing that is turned on.
fn asked_for() -> bool {
    std::env::var("DATA_CRUNCHER_GENERATE_TITLES")
        .map(|value| matches!(value.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

/// One group's title, or `None` when the endpoint did not answer. One attempt and no retry: a title
/// is an addition, so a failed one costs a name and nothing else (`0217`'s rule for a stage that
/// must not hang a run).
fn title(config: &Config, entry: &StructureEntry, pages: &[extract::PageText], furniture: &Furniture) -> Option<String> {
    let source = source_of(entry, pages, furniture);
    if source.trim().is_empty() {
        return None;
    }

    let messages = [
        Message::system(
            "You name a section of a book. Answer with the title alone: no quotation marks, no explanation.",
        ),
        Message::user(format!(
            "These are the pages {}-{} of the book. Name the section they hold in at most eight words.\n\n{}",
            entry.start_page, entry.end_page, source
        )),
    ];

    llm::complete_with_attempts(config, &messages, 0.0, Some(MAX_TOKENS), 1)
        .ok()
        .map(|completion| chunk::normalize_title(&completion.content))
        .filter(|title| !title.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(start: u32, end: u32, content: &str) -> StructureEntry {
        StructureEntry {
            title: format!("Unstructured pages {start}-{end}"),
            level: 0,
            start_page: start,
            end_page: end,
            page_range: format!("{start}-{end}"),
            outline_headings: Vec::new(),
            content: Some(content.to_string()),
            generated: true, front_matter: false,
        }
    }

    /// **A repeated title takes the page it is on** (task `00331`, rule 14). The first copy keeps the name and the
    /// later one carries its page, because the page is the one fact every entry has and the citation names it.
    /// The measurement is the reference book's own pair `The Hydraulic Press` on pp. **159** and **166**.
    #[test]
    fn a_repeated_title_takes_the_page_it_is_on() {
        let entries = vec![group(159, 159, "a"), group(166, 166, "b")];
        let named = vec![(0usize, "The Hydraulic Press".to_string()), (1usize, "The Hydraulic Press".to_string())];

        let settled = settle_repeats(named, &entries);

        assert_eq!(settled[0].1, "The Hydraulic Press", "the first copy keeps the name");
        assert_eq!(settled[1].1, "The Hydraulic Press p166", "the second carries its page");
    }

    /// **A title carried once is left alone**, and **an entry with no page keeps the name** rather than taking a
    /// suffix that says nothing.
    #[test]
    fn a_title_carried_once_and_a_copy_with_no_page_are_left_alone() {
        let once = vec![(0usize, "The Lever".to_string())];
        assert_eq!(settle_repeats(once, &[group(159, 159, "a")])[0].1, "The Lever");

        let mut bare = group(1, 1, "b");
        bare.start_page = 0;
        bare.end_page = 0;
        let named = vec![(0usize, "The Lever".to_string()), (1usize, "The Lever".to_string())];
        let settled = settle_repeats(named, &[group(159, 159, "a"), bare]);

        assert_eq!(settled[1].1, "The Lever", "no page to name it by, so no suffix");
    }

    #[test]
    fn with_the_flag_off_no_title_is_asked_for_and_the_run_is_unchanged() {
        let _flag = crate::env_serial::hold();
        std::env::remove_var("DATA_CRUNCHER_GENERATE_TITLES");
        assert!(!asked_for());
        assert!(generate(&[group(1, 3, "the river runs north of the mill")], &[]).is_empty());
    }

    #[test]
    fn the_flag_reads_the_same_spellings_the_vision_flag_does() {
        let _flag = crate::env_serial::hold();
        for value in ["1", "true", "yes", "on", "TRUE", " On "] {
            std::env::set_var("DATA_CRUNCHER_GENERATE_TITLES", value);
            assert!(asked_for(), "{value}");
        }
        for value in ["0", "false", "no", "off", ""] {
            std::env::set_var("DATA_CRUNCHER_GENERATE_TITLES", value);
            assert!(!asked_for(), "{value}");
        }
        std::env::remove_var("DATA_CRUNCHER_GENERATE_TITLES");
    }

    /// **The title is read from what the chunk carries** (task `00312`, the reader's point 3). Measured over
    /// the 361 generated names: **121** named the chunk after the book's own section furniture and **10** after
    /// its running head, because the source was the structure pass's raw join and the model was shown
    /// `KEY TERMS` and `30 VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS` beside the prose.
    #[test]
    fn the_furniture_is_out_of_the_source_a_title_is_read_from() {
        let _flag = crate::env_serial::hold();
        std::env::set_var("DATA_CRUNCHER_GENERATE_TITLES", "1");

        // The measured shape: the per-entry furniture prints over thirty pages and the running head prints on
        // every one of them, so both clear the bar of thirty.
        let pages: Vec<extract::PageText> = (1..=31)
            .map(|n| extract::PageText { baseline_columns: false,
                n,
                text: if n == 1 {
                    "The conservation of mass states that total mass is constant\nKEY TERMS\n30 VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS\n".to_string()
                } else {
                    format!("Body text on page {n}\nKEY TERMS\n{n} VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS\n")
                },
                ocr: false,
                images: 0,
                folio: Some(n.to_string()),
                indents: Vec::new(),
                columns: Vec::new(),
                regions: Vec::new(),
                edges: Vec::new(),
                spans: Vec::new(),
            })
            .collect();

        let furniture = Furniture::from_book(
        &pages.iter().map(|page| page.text.as_str()).collect::<Vec<_>>(),
        &{pages.iter().map(|page| page.regions.iter().filter(|region| region.label.as_str() == "doc_title").map(|region| region.text.clone()).collect::<Vec<_>>()).collect::<Vec<_>>()}
    );
        let source = source_of(&group(1, 1, ""), &pages, &furniture);

        assert!(source.contains("The conservation of mass states that total mass is constant"), "{source}");
        assert!(!source.contains("KEY TERMS"), "the section furniture is not part of the name: {source}");
        assert!(!source.contains("VOLUME 2"), "the running head is not part of the name: {source}");

        std::env::remove_var("DATA_CRUNCHER_GENERATE_TITLES");
    }

    /// **A name is asked for without the model thinking first** (`00362`, step 1). Measured on the resident endpoint:
    /// thinking on spent the whole **48**-token budget on reasoning and returned **0** characters of answer, so **19 of
    /// 19** Rumi chapters were named after the prompt's own scaffolding; off, the same ask returned **12** characters of
    /// answer. The reader's switch still reaches every other leg, and the route narrows and never widens.
    #[test]
    fn a_name_is_asked_for_without_thinking_whatever_the_environment_says() {
        let on = Config { thinking: true, ..Config::from_environment() };
        assert!(!naming_config(on).thinking, "the switch narrows for a name");

        let off = Config { thinking: false, ..Config::from_environment() };
        assert!(!naming_config(off).thinking, "and it is already off where the reader turned it off");

        let base = Config::from_environment();
        assert_eq!(
            naming_config(base.clone()).base_url,
            base.base_url,
            "nothing else about the config moves"
        );
    }

    #[test]
    fn a_group_with_no_text_is_not_sent_to_the_endpoint() {
        let _flag = crate::env_serial::hold();
        std::env::set_var("DATA_CRUNCHER_GENERATE_TITLES", "1");
        assert!(generate(&[group(1, 3, "   ")], &[]).is_empty(), "there is nothing to name");
        std::env::remove_var("DATA_CRUNCHER_GENERATE_TITLES");
    }
}