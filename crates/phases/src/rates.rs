//! What a leg costs, in seconds, measured on books that were run.
//!
//! The rates live here and not in `crates/cli` because **two phases price on them**: `00261`'s
//! estimate and this crate's plan. One set of numbers, one place — the same argument
//! [`extract::engine::route`]'s `LOW_TEXT_CHARS` makes about the 20-character floor: two copies drift
//! the first time one is extended.
//!
//! `docs/Objectives.md` → *Accuracy above speed*: *"The app calculates how long a given PDF will take, from
//! what the scan shows it … and tells the reader before the run starts. The estimate is the reason
//! 'days' is acceptable: it is known, not discovered."*
//!
//! **It is arithmetic, not prediction.** Each rate is a book that was run and a divisor:
//!
//! | Rate | Book | Measured |
//! |---|---|---|
//! | [`Rates::clean`] | *The Modern Theologians*, 844 text pages | 11 s → **0.013 s a page** |
//! | [`Rates::ocr`] | *Spinoza*, 70 image-only pages | 138 s → **1.97 s a page** |
//! | [`Rates::blurred`] | *The Deep Self*, 169 pages of a 72 ppi blur | 1 516 s → **8.97 s a page** |
//! | [`Rates::vision`] | one page on rubox, transfer included (`00255`) | **10 s** |
//! | [`Rates::chapter`] | one summarising request (`00215`) | 300 s timeout |
//!
//! A leg that has not been run has **no rate**, and the plan reports it as outstanding rather than
//! inventing one. That is what keeps the figure honest: the estimate is of this install's run.

/// The measured seconds, per page or per chapter, for one kind of work.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rates {
    /// A page with a text layer and no figures: 11 s over 844 pages (`00253`).
    pub clean: f64,
    /// An image-only or thin page through OCR: 138 s over 70 pages (`00253`).
    pub ocr: f64,
    /// A blurred or garbled page, which OCR derives end to end: 1 516 s over 169 pages (`00253`).
    pub blurred: f64,
    /// One page read by the endpoint's vision, including the transfer (`00255`).
    pub vision: f64,
    /// One summarising request, the 300 s timeout `00215` runs with.
    pub chapter: f64,
}

/// The rates the stress library measured (`00253`, `00255`). Every number is a divisor over a book
/// that ran, and the task file names which book each came from.
pub const MEASURED: Rates = Rates {
    clean: 0.013,
    ocr: 1.97,
    blurred: 8.97,
    vision: 10.0,
    chapter: 300.0,
};

/// Seconds as a duration a reader can hold in their head.
///
/// The bands are the ones the measured books fall in: a clean book is **seconds**, an OCR book is
/// **minutes**, a blurred one is **hours**, and a chapter's summaries are **days** — which is the
/// range `docs/Objectives.md` says is ordinary for the hard books.
pub fn human(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    match total {
        0..=59 => format!("{total} s"),
        60..=3599 => format!("{} m {} s", total / 60, total % 60),
        3600..=86399 => format!("{} h {} m", total / 3600, (total % 3600) / 60),
        _ => format!("{} d {} h", total / 86400, (total % 86400) / 3600),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_duration_reads_as_a_duration() {
        assert_eq!(human(42.0), "42 s");
        assert_eq!(human(1516.0), "25 m 16 s");
        assert_eq!(human(5.0 * 3600.0), "5 h 0 m");
        assert_eq!(human(50.0 * 3600.0), "2 d 2 h");
        assert_eq!(human(3.0 * 86400.0), "3 d 0 h");
    }

    #[test]
    fn a_negative_duration_reads_as_nothing() {
        assert_eq!(human(-5.0), "0 s");
    }
}