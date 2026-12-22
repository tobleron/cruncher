//! A run of headings with no body between them is a **list** (task `00331`, rule 8).
//!
//! One concern: whether consecutive heading lines, with nothing between them, are the page's own hierarchy — a
//! display title over the sections under it — or two headings stacked by a defect.
//!
//! **The reader's decision, 2026-12-17:** *"a composite page keeps its own hierarchy."* p8 and p323 print a
//! display title over four essay titles and the page's ornament, with no prose at all, and the page prints **two**
//! levels — `headings::classify`'s `blocks_of` flattened every one of them to `## `. Measured on the two pages the
//! layout model reads: p8's `doc_title` box runs **126 → 944**, wider than the widest `text` box on the page at
//! **508 → 953**, and p323's runs **126 → 948** against **471 → 954**.
//!
//! **The bar is three, and the measurement is the empty band.** Over the **363** carried chunks **90** carry a run
//! of exactly **two** — `FRAME OF REFERENCE` / `CONCEPT`, a section name over a sub-title, which is a pair and not
//! a list — and **11** carry **three** or more. The next size up is **four**, so three sits between two measured
//! populations with nothing in the band.
//!
//! **Every line entirely capitals, and the measurement is the two runs that are not.** `00154` prints
//! `HOW IT WORKS` / `Machines and Classical` / `Mechanics` and `00335` `Broadcast Radio` / `THE DEVELOPMENT OF AM
//! AND` / `FM`: each is **one heading wrapped across two lines**, not a list, and each carries a mixed-case line.
//! The nine that are lists are all capitals throughout.
//!
//! ```bash
//! cargo run -p chunk --example furniture -- --pages 8
//! ```

use std::collections::{HashMap, HashSet};

use super::page_class::all_capitals;
use crate::syntax;
use crate::syntax::Form;

/// How many consecutive headings make a list rather than a pair.
///
/// **Three, and the band is empty:** 90 chunks carry a run of two and 11 carry three or more, with none at the
/// sizes between. See the module record for the counts.
pub const LIST_MINIMUM: usize = 3;

/// Rewrite every heading run that is a list, leaving the blocks that are not alone.
///
/// **Pure over the blocks**, so the rule can be tested without a page and without the layout model: a run is read
/// off the sequence the chunk writer already produced, and the first line keeps its heading while the rest become
/// list items. That is the page's own two levels — the display title above, the sections under it.
///
/// **The blank lines inside a run go with it**, because they are not a body: `chunk.rs` joins the blocks with a
/// blank line between them, so a surviving blank would split the list into one item per paragraph.
#[must_use]
pub fn list_runs(blocks: &[String], form: Form) -> Vec<String> {
    let runs = runs_in(blocks);

    let lists: Vec<&[usize]> = runs
        .iter()
        .filter(|run| run.len() >= LIST_MINIMUM && run.iter().all(|&index| capitals(&blocks[index], form)))
        .map(|run| run.as_slice())
        .collect();

    if lists.is_empty() {
        return blocks.to_vec();
    }

    // **One block per list, and the measurement is why.** `chunk.rs` joins the blocks with a blank line between
    // them, so writing each item as its own block put a blank line *inside* the list and the page came back as one
    // item per paragraph — `- FRAME OF REFERENCE`, blank, `- KINEMATICS AND DYNAMICS`. The heading and the items
    // under it are one block, separated by the blank line that makes the list read.
    let written: HashMap<usize, String> = lists
        .iter()
        .map(|run| {
            let title = syntax::strip_marks(blocks[run[0]].as_str(), form).trim();
            let items: Vec<String> = run[1..]
                .iter()
                .map(|&index| syntax::item(form, blocks[index].trim_start_matches(syntax::mark_of(form)).trim()))
                .collect();

            (run[0], format!("{}\n\n{}", syntax::heading(form, 2, title), items.join("\n")))
        })
        .collect();

    // **Every index the list replaces is dropped** — the items under the heading and the blank lines inside the run
    // both — because the whole run is written back as the one block at its first index.
    let dropped: HashSet<usize> = lists
        .iter()
        .flat_map(|run| {
            let first = *run.first().unwrap_or(&0);
            let last = *run.last().unwrap_or(&0);
            (first..=last).filter(move |&index| index != first)
        })
        .collect();

    blocks
        .iter()
        .enumerate()
        .filter(|(index, _)| !dropped.contains(index))
        .map(|(index, block)| written.get(&index).cloned().unwrap_or_else(|| block.clone()))
        .collect()
}

/// Every maximal run of heading blocks, **read past the blank lines between them**.
///
/// The blanks are not a body, so a heading above one and a heading below it are consecutive — the same reading
/// `defects` makes when it counts a stacked pair past the blank lines.
fn runs_in(blocks: &[String]) -> Vec<Vec<usize>> {
    let mut runs: Vec<Vec<usize>> = Vec::new();

    for (index, block) in blocks.iter().enumerate() {
        if !syntax::is_level(block, 2) {
            continue;
        }

        match runs.last_mut() {
            Some(run) if run.last().is_some_and(|last| only_blanks_between(blocks, *last, index)) => run.push(index),
            _ => runs.push(vec![index]),
        }
    }

    runs
}

/// Whether every block between two headings is blank.
fn only_blanks_between(blocks: &[String], from: usize, to: usize) -> bool {
    (from + 1..to).all(|index| blocks[index].trim().is_empty())
}

/// A heading block's text, read as capitals on the same bar the router reads a line on.
fn capitals(block: &str, form: Form) -> bool {
    all_capitals(syntax::strip_marks(block, form).trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blocks(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|line| (*line).to_string()).collect()
    }

    #[test]
    fn a_page_of_section_names_is_a_list_under_its_first() {
        // **Page 8's measurement.** The display title above the four essays under it, as `blocks_of` handed it
        // over: five headings and nothing between them.
        let carried = blocks(&[
            "## GENERAL CONCEPTS",
            "",
            "## FRAME OF REFERENCE",
            "",
            "## KINEMATICS AND DYNAMICS",
            "",
            "## DENSITY AND VOLUME",
            "",
            "## CONSERVATION LAWS",
        ]);

        assert_eq!(
            list_runs(&carried, crate::syntax::Form::Markdown),
            blocks(&[
                "## GENERAL CONCEPTS\n\n- FRAME OF REFERENCE\n- KINEMATICS AND DYNAMICS\n- DENSITY AND VOLUME\n- CONSERVATION LAWS",
            ]),
            "one block, so the writer's blank line cannot land inside the list"
        );
    }

    #[test]
    fn a_pair_of_headings_is_left_stacked() {
        // **The 90.** `FRAME OF REFERENCE` over `CONCEPT` is a section name and a sub-title, and the bar of three
        // leaves it exactly as the page prints it.
        let carried = blocks(&["## FRAME OF REFERENCE", "", "## CONCEPT"]);

        assert_eq!(list_runs(&carried, crate::syntax::Form::Markdown), carried);
    }

    #[test]
    fn a_wrapped_heading_is_not_a_list() {
        // **`00154`'s measurement.** `Machines and Classical` / `Mechanics` is one heading printed across two
        // lines, and the mixed-case line is what the capitals bar reads.
        let carried = blocks(&["## HOW IT WORKS", "", "## Machines and Classical", "", "## Mechanics"]);

        assert_eq!(list_runs(&carried, crate::syntax::Form::Markdown), carried, "a mixed-case line is a wrapped heading, not an item");
    }

    #[test]
    fn a_heading_over_a_body_is_not_a_list() {
        // The body between two headings is a body, so neither is consecutive with the other.
        let carried = blocks(&["## FLUID MECHANICS", "", "the body under it", "", "## AERODYNAMICS"]);

        assert_eq!(list_runs(&carried, crate::syntax::Form::Markdown), carried);
    }

    #[test]
    fn a_block_below_three_is_left_alone() {
        let carried = blocks(&["## SCIENCE OF EVERYDAY THINGS"]);

        assert_eq!(list_runs(&carried, crate::syntax::Form::Markdown), carried, "one heading is a heading");
    }

    #[test]
    fn a_page_with_no_run_is_returned_unchanged() {
        let carried = blocks(&["## CONCEPT", "", "The student of physics", "", "## HOW IT WORKS"]);

        assert_eq!(list_runs(&carried, crate::syntax::Form::Markdown), carried);
    }

    #[test]
    fn two_runs_on_one_page_are_both_read() {
        let carried = blocks(&[
            "## GENERAL CONCEPTS",
            "",
            "## FRAME OF REFERENCE",
            "",
            "## KINEMATICS AND DYNAMICS",
            "",
            "the body",
            "",
            "## STATICS",
            "",
            "## PRESSURE",
            "",
            "## ELASTICITY",
        ]);

        let written = list_runs(&carried, crate::syntax::Form::Markdown);

        assert_eq!(
            written,
            blocks(&[
                "## GENERAL CONCEPTS\n\n- FRAME OF REFERENCE\n- KINEMATICS AND DYNAMICS",
                "",
                "the body",
                "",
                "## STATICS\n\n- PRESSURE\n- ELASTICITY",
            ])
        );
    }
}