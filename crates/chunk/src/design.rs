//! The page's own design, told apart from the book's figures (task `00339`, the reader, 2026-12-18).
//!
//! The reader, inspecting the edition: *"in regards to the images, there interwined circles image that is
//! actually part of the book design that is being included everywhere… devise a plan to detect those so as not
//! to include them in asciidoc."*
//!
//! **A picture the book prints more than once is the page's design and not the book's figure.** Measured over
//! *Science of Everyday Things - Volume 2*: **55** of the entry's **147** pictures are that ornament, on **54**
//! pages spread from page 2 to page 358, and **92** are figures.
//!
//! **The bar is the picture's own fingerprint and not its bytes**, and the measurement is why. The book prints
//! the same artwork at four sizes — 443×450, 450×450, 600×600 and 1200×1200 — so SHA-256 finds **three**
//! repeated images and **54** pictures and misses the cover crop. [`extract::engine::plates::fingerprint`]
//! averages the picture down to a fixed grid first, which makes the crop irrelevant, and **55** is the number.
//!
//! **Two bars were measured and they pick the same 55 files**, which is what makes the count a measurement and
//! not a guess:
//!
//! - the fingerprint — **94** distinct over **147** pictures, the ornament collapsing into **38 + 17**;
//! - the mean luminance of every pixel — the ornament at **252.4** on every one of them, the darkest figure at
//!   **238.9**.
//!
//! **A caption does not ride on the design.** All **55** carry the bare `[figure]` alt and no caption of their
//! own, so nothing is lost when the citation is refused; the `caption-fused-into-prose` class is re-measured
//! after the rule lands rather than assumed clean.
//!
//! **The model's label does not answer it**, which is the other candidate that was measured and refused: every
//! one of the ornament's regions arrives as `image`, the same label a photograph takes — **130** of them over
//! the book, **34** carrying a text fragment the ornament's own overlapping lines break (`ENTS`, `INTRODUCTION`,
//! `TION`). Position does not either: the ornament's boxes run from x 356–398 to x 222–569.

use std::collections::HashSet;

use extract::engine::plates::Plate;

/// Which of the book's pictures are **the page's design** rather than the book's figures.
///
/// Built **once over the whole book**, in the grain [`crate::chunk`] already runs its own book-wide sets in,
/// because a picture is only furniture when the book prints it more than once and no page can know that on its
/// own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Designs {
    repeated: HashSet<[u64; extract::engine::plates::FINGERPRINT_WORDS]>,
}

impl Designs {
    /// **Every fingerprint the book prints more than once.**
    ///
    /// A fingerprint of `0` is a plate with no picture and is skipped, so a rule and a page scan are never
    /// compared with one another — **7 476** of the library's **9 688** image objects are page scans and all
    /// of them would otherwise share one fingerprint.
    #[must_use]
    pub fn over(plates: &[Plate]) -> Self {
        let mut seen = HashSet::new();
        let mut repeated = HashSet::new();

        for plate in plates.iter().filter(|plate| plate.fingerprint != extract::engine::plates::BLANK) {
            if !seen.insert(plate.fingerprint) {
                repeated.insert(plate.fingerprint);
            }
        }

        Self { repeated }
    }

    /// **Whether this plate is the page's design.**
    #[must_use]
    pub fn is(&self, plate: &Plate) -> bool {
        self.repeated.contains(&plate.fingerprint)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use extract::engine::plates::Kind;

    fn plate(fingerprint: u64) -> Plate {
        Plate {
            page: 1,
            index: 0,
            width: 450,
            height: 450,
            dpi: 150.0,
            coverage: Some(0.30),
            kind: Kind::Figure,
            fingerprint: [fingerprint, 0, 0, 0],
        }
    }

    /// **The book's own design** (task `00339`, the reader, 2026-12-18): one ornament printed at four sizes, so
    /// the fingerprint is the same on all of them and the byte strings are not.
    #[test]
    fn a_picture_the_book_prints_more_than_once_is_the_page_s_design() {
        let designs = Designs::over(&[plate(7), plate(7), plate(7), plate(11)]);

        assert!(designs.is(&plate(7)), "the ornament is furniture, got {designs:?}");
        assert!(!designs.is(&plate(11)), "a picture printed once is a figure, got {designs:?}");
    }

    /// **A plate with no picture is never compared**, because 7 476 of the library's 9 688 image objects are
    /// page scans and every one of them would share the fingerprint `0`.
    #[test]
    fn a_plate_carrying_no_picture_is_not_furniture() {
        let designs = Designs::over(&[plate(0), plate(0), plate(0), plate(5), plate(5)]);

        assert!(!designs.is(&plate(0)), "three plates with no picture share nothing, got {designs:?}");
        assert!(designs.is(&plate(5)), "the pictures that do travel are still read, got {designs:?}");
    }
}