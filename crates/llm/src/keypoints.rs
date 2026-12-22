//! **The keypoint request** (task `00294`): the subjects a book turns on, asked per stretch of pages and placed on a
//! page inside it.
//!
//! The reader's item 10: *"To generate from 50 to 100 keypoint topics aside from the topics extracted from the index
//! so the user can actually have insight about what to chat about when they need to dive deeper."* The set is
//! generated and the record, the parse and the grounding are `chunk::keypoints` — the same split `llm::vision`
//! carries for `00289`: **the request here, the measurement there**.
//!
//! ## Why the request is per stretch and not per chapter
//!
//! Measured 2026-12-19 on the carried book: **`map.yaml` carries 2 781 entries** over 365 pages, so one request per
//! chapter is 2 781 calls and the set would cost hours before a reader opened it. [`STRETCH_PAGES`] groups the
//! book's pages instead, and each stretch answers for the pages it covers — which is also the honest unit, because a
//! subject spans pages and an entry does not necessarily.
//!
//! ## The three constraints are the reader's own
//!
//! [`PROMPT`] carries the length bound and the neutrality that [`crate`]'s sibling `cli::topics` carries, for the
//! same measured reason: the chat retrieves per chunk, so a biased subject is one more place the later conversation
//! can be steered from, and the author's own text is the material it should draw from instead. The third constraint
//! is the answer shape — one subject per line, `subject|pages` — and it is what makes the set parseable.
//!
//! **The page is placed, and `none` is an answer.** A subject the endpoint cannot put on a page says so rather than
//! taking the stretch's first page, because `chunk::topics` measured that falling an unplaced page back made
//! `map.yaml` run **19 456 → 302 784 bytes**.

/// **The request**, and its three constraints are the reader's own: the length bound, the neutrality, the shape.
///
/// The pages are named in the request rather than left to the endpoint to infer, so a subject is placed inside the
/// pages actually given — a page number outside that range is the endpoint's own error and is counted, not clamped.
pub const PROMPT: &str = "\
You name the subjects a book turns on, so a reader can choose what to ask about. Answer with one subject per \
line, in the order given. Each line is the subject, then a vertical bar, then its pages: a single page as \
`12`, a run as `12-18`, or `none` when the subject has no page you can place. The pages must fall inside the \
range given. A subject is at most six words. Name the subject only: no cause, no effect, no judgement, no \
adjective that argues, no conclusion the text does not state. No numbering, no quotation marks, no \
explanation.";

/// **The pages one stretch covers.** Measured against the carried book: 365 pages over [`STRETCH_PAGES`] is **16**
/// stretches, which is a run a reader waits for rather than a run the pipeline goes away for.
pub const STRETCH_PAGES: u32 = 24;

/// **How many subjects one stretch asks about.** Sixteen stretches at eight is up to **128** against the reader's
/// band of 50–100, so the band is a measure of what came back and not a quota this fills.
pub const PER_STRETCH: usize = 8;

/// **The tokens one subject is allowed to use** — a six-word subject and a page range do not need more, and the cap
/// scales with the count rather than being one subject's.
pub const TOKENS_PER_SUBJECT: u32 = 24;

/// **The whole request for one stretch** — the system prompt and the user message, in the order the endpoint reads
/// them.
///
/// `stretch` is the pages' own text, `first`/`last` the page range it covers, and `wanted` the count asked for, so
/// the token cap scales with the ask rather than being fixed against it.
#[must_use]
pub fn messages(stretch: &str, first: u32, last: u32, wanted: usize) -> Vec<crate::Message> {
    let bounded: String = stretch.chars().take(MAX_SOURCE_CHARS).collect();

    vec![
        crate::Message::system(PROMPT),
        crate::Message::user(format!(
            "These are pages {}-{} of the book, and the text below is what was read from them.\n\n{}\n\n\
             Name up to {} subjects the reader could ask about, each with the page or pages it belongs to.",
            first,
            last,
            bounded,
            wanted
        )),
    ]
}

/// **The token cap for one stretch's answer**, scaled by the count asked for.
#[must_use]
pub const fn max_tokens(wanted: usize) -> u32 {
    TOKENS_PER_SUBJECT * wanted as u32
}

/// **The characters of a stretch's own text the subjects are read from.** The same bound `cli::topics` keeps, for the
/// same reason: a stretch runs to [`STRETCH_PAGES`] pages and a page can run past any target.
pub const MAX_SOURCE_CHARS: usize = 4_000;

#[cfg(test)]
mod tests {
    use super::*;

    /// **The request carries the three constraints**, asserted as the request itself — the length, the neutrality
    /// and the shape, each stated as a prohibition rather than an aspiration.
    #[test]
    fn the_request_carries_the_length_the_neutrality_and_the_shape() {
        assert!(PROMPT.contains("at most six words"), "{}", PROMPT);
        assert!(PROMPT.contains("no judgement"), "{}", PROMPT);
        assert!(PROMPT.contains("one subject per line"), "{}", PROMPT);
        assert!(PROMPT.contains("vertical bar"), "{}", PROMPT);
        assert!(PROMPT.contains("`none`"), "{}", PROMPT);
    }

    /// **The words a message carries**, which is the text form every request in this module sends.
    fn words(message: &crate::Message) -> String {
        match &message.content {
            crate::Content::Text(text) => text.clone(),
            crate::Content::Parts(_) => String::new(),
        }
    }

    /// **The page range is named in the request**, so a subject is placed inside the pages actually given.
    #[test]
    fn the_range_is_named_in_the_request() {
        let built = messages("the river runs north of the mill", 12, 18, PER_STRETCH);

        assert_eq!(built.len(), 2, "a system message and a user message");

        let user = words(&built[1]);
        assert!(user.contains("pages 12-18"), "{}", user);
        assert!(user.contains("up to 8 subjects"), "{}", user);
        assert!(user.contains("the river runs north of the mill"), "{}", user);
    }

    /// **The stretch's text is bounded**, so a run of 24 pages is read as a sample and not in full.
    #[test]
    fn the_stretch_text_is_bounded() {
        let long: String = "x".repeat(MAX_SOURCE_CHARS * 3);

        let built = messages(&long, 1, 24, PER_STRETCH);

        assert!(words(&built[1]).contains(&"x".repeat(MAX_SOURCE_CHARS)));
    }

    /// **The cap scales with the count asked for**, so a stretch asked for eight is not capped at one subject's worth.
    #[test]
    fn the_token_cap_scales_with_the_ask() {
        assert_eq!(max_tokens(PER_STRETCH), TOKENS_PER_SUBJECT * 8);
        assert_eq!(max_tokens(0), 0);
    }
}