//! **Where a heading stands in the chapter it is written into.**
//!
//! A heading names the block beneath it, and the page does not always print it there. The carried book's contents
//! page hands its entries over first and its own title last, so the assembled edition read `- General Subject
//! Index` and then `== CONTENTS` — **80** lines under the list the title heads, with **41** entries above it that
//! belonged to no heading of their own.
//!
//! **The test is the page's own shape, read three ways at once**, because none of the three holds alone:
//!
//! 1. entries **above** the heading — the block is real and it is above;
//! 2. no entries **below** it — the heading does not head a section of its own;
//! 3. the next heading beneath it is **shallower** than itself — what follows is a new region, not this heading's
//!    own content.
//!
//! Measured over the carried book's **31** chapters and **1 240** headings, the three together fire on **one** line.
//! The measurement is what retires the two readings that would have been workarounds. Entries above and none below
//! fires on **seven**, because a heading whose section opens with a clipped display line (`Mechanical Advantage and`)
//! or with its own `Concept` rubric looks identical from the outside; and the shallower heading beneath retires all
//! six of them, because a heading at level two followed by level three heads the section it sits in.
//!
//! **The block is lifted whole, anchor included**, and it goes to the head of the chapter's first entry rather than
//! above the entries nearest it: the nearest five are the tail of the last category, and a title placed there would
//! sit inside the list a second time.

use crate::syntax;

/// **The order the chapter's own lines stand in**, with a block title lifted to the head of its block.
///
/// A chapter with no such heading comes back unchanged, line for line — the pass moves nothing it cannot place.
///
/// **Both forms are read by one function, and that is not an oversight**: [`syntax::level_of`] counts `#` and `=`
/// alike and an entry is `- ` in both, so the placement a page asks for is the placement in either edition. The
/// reader's copy carries the links and the derived copy keeps the printed page, and neither is an ordering.
pub fn lift_block_titles(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();

    let Some((title, block_from, into)) = place(&lines) else {
        return content.to_string();
    };

    // **The block is the heading and every id above it** — an id detached from its heading would name nothing.
    let moved: Vec<String> = lines[block_from..=title].iter().map(|line| (*line).to_string()).collect();

    // **The seam keeps one blank line, not two.** The blank above the block belongs to the content before it and the
    // blank below it belonged to the heading's own position, so lifting leaves the page printing two in a row. Where
    // both are blank, the second goes with the block; where only one is, the page's spacing stands as it was.
    let seam = title + 1;

    let doubled = lines.get(seam).is_some_and(|line| line.trim().is_empty())
        && block_from > 0
        && lines[block_from - 1].trim().is_empty();

    // **Every line before the insertion point keeps its index**, because the block is lifted from below it, so the
    // entry the title is placed above does not shift.
    let rest: Vec<String> = lines
        .iter()
        .enumerate()
        .filter(|(index, _)| !((block_from..=title).contains(index) || (doubled && *index == seam)))
        .map(|(_, line)| (*line).to_string())
        .collect();

    let mut lifted: Vec<String> = rest[..into].to_vec();
    lifted.extend(moved);
    lifted.extend(rest[into..].to_vec());

    syntax::terminated(&lifted.join("\n"))
}

/// **The heading to lift, the first line of its block, and the line it is placed above** — or `None` where the
/// chapter carries no such heading.
fn place(lines: &[&str]) -> Option<(usize, usize, usize)> {
    let marked: Vec<(usize, usize)> = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| syntax::level_of(line.trim_start()).map(|level| (index, level)))
        .collect();

    let first_entry = lines.iter().position(|line| line.trim_start().starts_with("- "))?;

    marked.iter().find_map(|&(index, level)| {
        if entries_above(lines, index) == 0 || entries_below(lines, index) > 0 || index <= first_entry {
            return None;
        }

        // **What follows decides it**: a deeper heading is this heading's own section, a shallower one is the next
        // region of the book, and no heading at all leaves the block unplaced rather than moved.
        let shallower = marked
            .iter()
            .find(|(other, _)| *other > index)
            .is_some_and(|(_, next)| *next < level);

        shallower.then_some((index, block_start(lines, index), first_entry))
    })
}

/// **How many entries the heading has above it**, counting past the blank lines and the ids between.
fn entries_above(lines: &[&str], index: usize) -> usize {
    run(lines, |step| index.checked_sub(step))
}

/// **How many entries the heading has below it.**
fn entries_below(lines: &[&str], index: usize) -> usize {
    run(lines, |step| index.checked_add(step))
}

/// The entries on one side of a heading, stepping away from it and stopping at the first line that is not an entry.
fn run(lines: &[&str], next: impl Fn(usize) -> Option<usize>) -> usize {
    let mut held = 0;
    let mut step = 1;

    while let Some(position) = next(step) {
        let Some(line) = lines.get(position) else { break };
        let trimmed = line.trim_start();

        if trimmed.is_empty() || trimmed.starts_with("[[") {
            step += 1;
            continue;
        }

        if !trimmed.starts_with("- ") {
            break;
        }

        held += 1;
        step += 1;
    }

    held
}

/// **The first line of the heading's block** — the heading itself, or the id standing directly above it.
fn block_start(lines: &[&str], index: usize) -> usize {
    let mut start = index;

    while start > 0 && lines[start - 1].trim_start().starts_with("[[") {
        start -= 1;
    }

    start
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content(lines: &[&str]) -> String {
        syntax::terminated(&lines.join("\n"))
    }

    #[test]
    fn a_title_under_its_own_list_is_lifted_to_the_head_of_it() {
        let book = content(&[
            "= Front matter",
            "Copyright notice.",
            "- Introduction — v",
            "- Advisory Board — vii",
            "",
            "[[chapter-00000-generalconcepts]]",
            "== GENERAL CONCEPTS",
            "- Frame of Reference — 3",
            "",
            "[[chapter-00000-contents]]",
            "== CONTENTS",
            "",
            "= INTRODUCTION",
        ]);

        let lifted = lift_block_titles(&book);

        assert_eq!(
            lifted,
            content(&[
                "= Front matter",
                "Copyright notice.",
                "[[chapter-00000-contents]]",
                "== CONTENTS",
                "- Introduction — v",
                "- Advisory Board — vii",
                "",
                "[[chapter-00000-generalconcepts]]",
                "== GENERAL CONCEPTS",
                "- Frame of Reference — 3",
                "",
                "= INTRODUCTION",
            ])
        );
    }

    #[test]
    fn a_heading_over_its_own_section_stays_where_the_page_put_it() {
        // **The six that the first two readings cannot tell apart**: entries above, none below, and a deeper heading
        // beneath — the section's own rubric. Lifting either would put a category title above the wrong entries.
        let chapter = content(&[
            "= Conservation Laws",
            "- Momentum — 37",
            "",
            "[[chapter-00005-momentum]]",
            "== MOMENTUM",
            "",
            "[[chapter-00005-concept]]",
            "=== Concept",
            "Momentum is the product of mass and velocity.",
        ]);

        assert_eq!(lift_block_titles(&chapter), chapter);
    }

    #[test]
    fn a_heading_with_a_clipped_line_under_it_stays_where_the_page_put_it() {
        // The carried book's `WORK AND ENERGY`: its own entries follow a display line the page split, so nothing
        // sits beneath the heading and the first two readings match it exactly.
        let chapter = content(&[
            "= Front matter",
            "- Fluid Mechanics — 95",
            "",
            "[[chapter-00000-workandenergy]]",
            "== WORK AND ENERGY",
            "",
            "Mechanical Advantage and",
            "- Simple Machines — 157",
        ]);

        assert_eq!(lift_block_titles(&chapter), chapter);
    }

    #[test]
    fn a_chapter_with_no_entries_is_returned_line_for_line() {
        let chapter = content(&["= Light", "== Refraction", "Light bends entering a denser medium."]);

        assert_eq!(lift_block_titles(&chapter), chapter);
    }

    #[test]
    fn a_title_with_no_heading_beneath_it_is_not_moved() {
        // **No heading at all leaves the block unplaced**, because there is no region beneath it to prove the
        // heading belongs above rather than at the end of the chapter.
        let chapter = content(&["= Front matter", "- Introduction — v", "- Advisory Board — vii", "== CONTENTS"]);

        assert_eq!(lift_block_titles(&chapter), chapter);
    }

    #[test]
    fn the_markdown_form_is_placed_by_the_same_reading() {
        let derived = content(&["# Front matter", "- Introduction — v", "## CONTENTS", "# INTRODUCTION"]);

        assert_eq!(
            lift_block_titles(&derived),
            content(&["# Front matter", "## CONTENTS", "- Introduction — v", "# INTRODUCTION"])
        );
    }
}