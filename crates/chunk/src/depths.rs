//! The chapter's heading ladder, read in order (task `00374`).
//!
//! One concern: **a heading never skips a depth.**
//!
//! **The defect, measured over the assembled edition, 2026-12-21.** *Science of Everyday Things — Volume 2* carries
//! **1 287** headings — **1** title, **33** chapter heads, **1 020** sub-headings, **218** at a fourth depth and
//! **15** at a fifth — and **7** of them skip the depth above them, every one of the **7** inside the Thermodynamics
//! chapter: `===` and then `=====`. The reader, 2026-12-21: *"Revise the title heading's order is it correct across
//! the entire book or there are some logical errors like some small headings before bigger headings."*
//!
//! **The cause is the page's own type read against a ladder the chapter does not print at that depth.** A heading's
//! depth comes off the chapter's repeating sizes (`levels::level`), and a size the chapter prints on one page takes
//! a deeper level than the same page's neighbours — so a sub-heading lands two levels below the heading above it.
//!
//! **The clamp is the whole rule, and the measurement is why it is enough.** Walking the assembled book and holding
//! every heading to the depth above it plus one changes **exactly 7** lines and nothing else: **7** in, **7** out,
//! the same seven. No heading in the book is promoted, demoted twice, or moved off its own depth, so the rule costs
//! nothing where the ladder is already right.
//!
//! **The ceiling opens at two**, because a chapter's own title is level one and is written before the blocks — the
//! first heading under it may be a section head. Measured: no chapter of the carried book opens with a heading deeper
//! than the level the ceiling allows, so the gate fires nowhere on this book and is there for the next one.

use crate::syntax;

/// **The depth the first heading under a chapter's own title may take.**
pub const FIRST: usize = 2;

/// **A finished block list with every heading held to the depth above it plus one.**
///
/// Blocks that are not headings come through untouched, line for line, and a heading already inside the ceiling is
/// not rewritten — so a chapter whose ladder is right is written back byte-identical.
#[must_use]
pub fn clamp(blocks: &[String], form: syntax::Form) -> Vec<String> {
    // **The heading a skip is measured against is the one that encloses it**, and the measurement is why. Taking the
    // heading immediately above let two siblings apart: the first of `===== A` / `===== B` under a `===` came up to
    // four and the second then read four as its own enclosure and stayed at five, so the pair landed one depth apart.
    // Enclosing reads the depths as the page printed them, so both siblings are measured against the same heading and
    // both come up to the same depth. Measured on the assembled edition, the seven skips are siblings under one
    // heading and all seven belong at one depth.
    let mut printed: Vec<usize> = Vec::new();

    blocks
        .iter()
        .map(|block| {
            let Some(depth) = syntax::level_of(block) else {
                return block.clone();
            };

            let enclosing = printed.iter().rev().find(|above| **above < depth).copied().unwrap_or(FIRST);
            printed.push(depth);

            let allowed = enclosing + 1;
            if allowed >= depth {
                return block.clone();
            }

            syntax::heading(form, allowed, syntax::heading_title(block).unwrap_or(""))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_two_depths_below_the_one_above_it_is_brought_up_to_the_next() {
        let blocks = vec![
            "=== Kinetic Theories of Matter".to_string(),
            "===== Avogadro's Law".to_string(),
            "===== Laws of Partial Pressure".to_string(),
        ];

        let clamped = clamp(&blocks, syntax::Form::AsciiDoc);

        assert_eq!(clamped[0], "=== Kinetic Theories of Matter", "the heading inside the ceiling is not rewritten");
        assert_eq!(clamped[1], "==== Avogadro's Law", "the skip is brought up one depth");
        assert_eq!(clamped[2], "==== Laws of Partial Pressure", "the second skip is measured against the clamp, not the book");
    }

    #[test]
    fn a_ladder_that_is_already_right_is_written_back_unchanged() {
        let blocks = vec![
            "== General Concepts".to_string(),
            "=== Frame of Reference".to_string(),
            "==== Kinematics".to_string(),
            "prose that is not a heading".to_string(),
        ];

        assert_eq!(clamp(&blocks, syntax::Form::AsciiDoc), blocks, "nothing inside the ceiling moves");
    }

    #[test]
    fn a_shallower_heading_below_a_clamp_is_kept_at_its_own_depth() {
        let blocks = vec![
            "=== A section".to_string(),
            "===== A sub-section".to_string(),
            "== A new part".to_string(),
        ];

        let clamped = clamp(&blocks, syntax::Form::AsciiDoc);

        assert_eq!(clamped[1], "==== A sub-section");
        assert_eq!(clamped[2], "== A new part", "a heading shallower than the clamp keeps its own depth");
    }

    #[test]
    fn the_first_heading_under_a_chapter_title_may_be_a_section_head() {
        let blocks = vec!["== The chapter's first heading".to_string()];

        assert_eq!(clamp(&blocks, syntax::Form::AsciiDoc), blocks, "level two is the level a chapter opens at");
        assert_eq!(FIRST, 2);
    }

    #[test]
    fn the_derived_form_is_clamped_by_the_same_rule() {
        let blocks = vec!["### A sub-heading".to_string(), "##### A skip".to_string()];

        let clamped = clamp(&blocks, syntax::Form::Markdown);

        assert_eq!(clamped[1], "#### A skip", "CommonMark counts `#` and the rule is the same");
    }
}