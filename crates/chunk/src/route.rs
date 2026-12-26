//! Which route a book takes (task `00288`).
//!
//! One concern: whether the book marks its own sections, and what follows from that. The reader's three
//! title rules put the book's own sub-titles at the heading level and the generated ones at the **same**
//! level, so the route decides how much of that level the book supplies and how much the model has to
//! name.
//!
//! The decision is **programmatic and counts two things** — no model in it. The reader asked for this to
//! be reproducible rather than a one-shot answer (*"can it be reproduced programmatically or this is just
//! a one shot LLM output"*), and the count is the part that is: the model is asked only for what the
//! scan could not find.
//!
//! Measured over *Science of Everyday Things*, 365 pages: **0 outline entries, 0 typography candidates,
//! 1 368 run-in titles** — so a book with no outline and no bookmarks still takes the **Titles** route,
//! because the book prints its own headings and those are the author's. Only a book that prints neither
//! falls to **Context**, where every located paragraph is named.
//!
//! **Why not name every paragraph on every book.** A paragraph start is not always a topic: page 36 has
//! **6** located paragraph starts and **3** real sub-titles. Naming all six would title three
//! continuations and demote two of the book's own headings. The book carries **8 407** located paragraph
//! starts against 365 pages of the author's prose, and the chat retrieves **per chunk**, so a paragraph
//! title buys nothing at retrieval time — what the chat sees is the chunk's title and the headings inside
//! it. Every generated title is also one more place that can steer the later chat toward the model's
//! conclusions rather than the author's paragraphs, which is the reader's reason for keeping them short
//! and neutral.

/// Where a book's sections come from, in the order of preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The book carries an outline — embedded bookmarks, or a contents page the scan read.
    Outline,
    /// The book prints its own headings: run-in titles, or lines the typography pass marked. No
    /// outline, but the sections are the author's.
    Titles,
    /// The book marks nothing. The scan locates the paragraphs and the model names them, **every** one.
    Context,
}

impl Route {
    /// The route a book's own counts decide.
    ///
    /// `outline` is the number of outline entries the structure pass produced; `marked` is the number of
    /// headings the book prints itself — the run-in titles and the typography candidates, counted
    /// together because both are a line the book set apart as a section.
    pub fn of(outline: usize, marked: usize) -> Route {
        match (outline, marked) {
            (0, 0) => Route::Context,
            (0, _) => Route::Titles,
            (_, _) => Route::Outline,
        }
    }

    /// Whether **every** located paragraph is named, rather than only the topics the book leaves
    /// unnamed. True on [`Route::Context`] alone: there the book marks nothing, so nothing stands
    /// between the reader and the topic.
    ///
    /// The reader's rule 2 asks for a title on every topic-bearing paragraph; this is the one case where
    /// that is literal rather than selective, and it is why the count is **capped per stretch** there —
    /// a book that marks nothing would otherwise carry every paragraph start it has, **8 407** on the
    /// reference book's measure.
    pub fn names_every_paragraph(&self) -> bool {
        matches!(self, Route::Context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reference book, measured: 0 outline entries, 0 typography candidates, 1 368 run-in titles.
    #[test]
    fn a_book_with_no_outline_but_printed_headings_takes_the_titles_route() {
        assert_eq!(Route::of(0, 1_368), Route::Titles);
        assert!(!Route::of(0, 1_368).names_every_paragraph());
    }

    /// An outline outranks the headings, because it is the book's own statement of its sections.
    #[test]
    fn an_outline_outranks_the_headings() {
        assert_eq!(Route::of(9, 1_368), Route::Outline);
        assert_eq!(Route::of(9, 0), Route::Outline);
    }

    /// A book that marks nothing falls to the route where every paragraph is named.
    #[test]
    fn a_book_that_marks_nothing_names_every_paragraph() {
        assert_eq!(Route::of(0, 0), Route::Context);
        assert!(Route::of(0, 0).names_every_paragraph());
    }

    /// One marked line is enough: the route is about whether the book supplies the level at all.
    #[test]
    fn one_printed_heading_is_enough_to_take_the_titles_route() {
        assert_eq!(Route::of(0, 1), Route::Titles);
    }
}