//! The book's own vocabulary, and the tags its topics carry (task `00339` step 4, `00340`).
//!
//! **A skeleton, and the reader asked for one** — *"put the basic skeleton in the code base for future
//! refinement and testing."* So the shapes are here, nothing is written into `map.yaml` and nothing is
//! presented, and the frequency bar stays a decision rather than a tuned constant: a half-built feature is
//! harder to unwind than an unbuilt one.
//!
//! **The reader's own rule for what a tag is**, task `00339`: *"unique tags will be extracted from these topics
//! … and included either in the yaml file or some other place whatever suits better. This way the yaml will have
//! the chunk representing which page ranges, which topics, and which tags."* And the verification line beside
//! it: *"Every tag carries the pages it prints on, and a tag that appears once in the whole book is not a tag."*
//!
//! So a tag is **a word the book repeats**, carrying **the pages it prints on** — and a word printed once is
//! vocabulary but not a tag. That is the third answer below, and it is the one that needs the reader's number.
//!
//! **Why the pages are a list and not a range** (the reader, earlier in `00339`): *"I prefer yaml to hold the
//! actual pages and not use - to represent a range, so in this case it will not be 20-25, it will be pages
//! 20,21,22,23,24,25 for that chunk recorded in the yaml. That way it will reduce guess work for the LLM to
//! deduce that a page was in the range by doing the math."* `map.yaml` already carries `pages:` that way, so a
//! tag's pages are recorded the same way and the two cannot disagree.

/// **One tag: the term, the pages it prints on, and how often it prints.**
///
/// `count` is carried beside `pages` rather than derived from it, because the two are different facts once the
/// frequency bar exists: a term can print on one page twice, and a term can print on five pages once each. The
/// bar reads `count`; the citation reads `pages`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    /// The term as the book prints it, lower-cased for matching and kept as printed for reading.
    pub term: String,

    /// **The pages it prints on, one entry per page** — not a range, for the reason above.
    pub pages: Vec<u32>,

    /// How many times the term prints across the whole book. The frequency bar reads this.
    pub count: usize,
}

/// **The minimum number of pages a term has to print on to be a tag.**
///
/// **Undecided, and recorded as undecided rather than tuned.** The reader's rule is that a term printed once in
/// the whole book is not a tag, which sets the floor at **2** and no further. Whether a term that prints twice
/// on the same page is a tag is the open half, and `Tag::count` carries the figure so the question can be
/// answered from the data rather than from a constant.
pub const MIN_PAGES: usize = 2;

/// **The vocabulary a book's pages carry, and the tags among it.**
///
/// Three answers, and each is a fact read off the page rather than a judgement:
///
/// 1. **The terms** — the words the book prints, matched on the page's own text, with the book's furniture
///    (running heads, footers, figure credits) taken out first, because a footer prints on every page and would
///    otherwise make the footer the most repeated word in the book.
/// 2. **The pages each term prints on** — one entry per page, in the order the pages run, so the citation a
///    tag carries is the book's own and not a range the reader has to do arithmetic on.
/// 3. **Which of them are tags** — those above [`MIN_PAGES`], which is the reader's own rule and the only bar
///    here. Everything else is vocabulary: present, counted, and not promoted.
///
/// **Reproducible by construction.** The same book processed twice yields the same tags, because nothing here
/// consults a model and every figure is read off the page's text. That is `00339`'s verification line — *"the
/// same book processed twice yields the same tags, so the vocabulary is reproducible and not generated"* — and
/// it is why the function takes pages and not an extraction: the input is the text and the answer is the text.
#[must_use]
pub fn vocabulary(pages: &[(u32, &str)]) -> Vec<Tag> {
    // **The body is the skeleton's and it returns nothing yet.** The reading is the page's own text and the
    // furniture rule is `prose::Furniture`, which needs the whole book to name its repeated lines — so the leg
    // is measurable only against a book, and the shape above is what the later stage refines. Returning an empty
    // vector is the honest answer for a function with no measurement behind it, and it is said here rather than
    // left to be discovered.
    let _ = pages;

    Vec::new()
}

/// **The tags a topic carries**, for `map.yaml` to record beside the topic's pages.
///
/// The topic is the derived copy's own unit — one markdown file per topic inside a chapter — so a tag is
/// recorded per topic and the chapter's record carries the union. **Not wired up yet**: `map.yaml` writes no
/// `tags:` block, and the reader's placement question (*"either in the yaml file or some other place whatever
/// suits better"*) is answered by the block being on the record the chat already reads.
#[must_use]
pub fn for_topic(pages: &[(u32, &str)]) -> Vec<Tag> {
    vocabulary(pages)
}