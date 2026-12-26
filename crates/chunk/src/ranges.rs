//! A parenthesised year range keeps its separator (task `00331`, rule 3).
//!
//! The text layer drops the hyphen between two numbers, so the page's `(1824-1907)` arrives as `(18241907)` and
//! the fact is wrong rather than merely ugly: a reader meets a number, not a life. Measured over the carried
//! **363** chunks: **36** parenthesised runs of eight digits, and **all 36** split into two years between 1000
//! and 2999 — `(1596-1650)`, `(1564-1642)`, `(1831-1879)`, `(1642-1727)`, `(1824-1907)`, `(1857-1894)`,
//! `(1856-1943)`. The fix list carried **3**, taken off the `\(\d{4}-?\s` bar; the figure above is the class,
//! not the instances that bar happened to catch.
//!
//! **One concern: whether a digit run is two years, and where the separator goes.** The bar is the run's own
//! shape — **eight** digits inside parentheses, splitting **4/4**, both halves years — so an ISBN, a catalogue
//! number and a decimal are left alone: `2001050121` is ten digits, `48331-3535` already carries its hyphen, and
//! `3.141592` is not inside parentheses. Nothing is inferred from the book's own dates, which is the test the
//! reader gave: the rule is a class of PDF and not an instance of this one.
//!
//! **What is not here.** A run that is *not* eight digits — `(182419`, three of the fix list's own — is left as
//! it arrives, because `182419` is `1824-19` and `182-419` and nothing in the string says which. The page's own
//! typography is the fact that would settle it and it is not carried.

/// A year, as the range's halves are read: four digits, and a year a printed book means by one.
const YEAR_MIN: u32 = 1_000;
const YEAR_MAX: u32 = 2_999;

/// The digits of a range: two years, four apiece.
const RUN_DIGITS: usize = 8;
const YEAR_DIGITS: usize = 4;

/// Every parenthesised run of digits that is two years, with the separator put back.
///
/// The rest of the text is returned as it arrived, so a chunk with no range is unchanged and the pass costs
/// nothing where it does not apply.
#[must_use]
pub fn restore(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(at) = rest.find('(') {
        out.push_str(&rest[..=at]);
        rest = &rest[at + 1..];

        // Digits are ASCII, so the character count is the byte count and the slice is safe.
        let digits: usize = rest.chars().take_while(char::is_ascii_digit).count();
        let taken: usize = digits.min(RUN_DIGITS);
        let run = &rest[..taken];

        // The guard runs first, so the slices below are only taken when the run is a year pair's length.
        if digits == RUN_DIGITS && years([&run[..YEAR_DIGITS], &run[YEAR_DIGITS..]]) {
            out.push_str(&format!("{}-{}", &run[..YEAR_DIGITS], &run[YEAR_DIGITS..]));
        } else {
            out.push_str(run);
        }

        rest = &rest[taken..];
    }

    out.push_str(rest);
    out
}

/// Whether both halves are years, which is what tells a range from a number.
fn years(halves: [&str; 2]) -> bool {
    halves.into_iter().all(|half| {
        half.len() == YEAR_DIGITS
            && half.chars().all(|c| c.is_ascii_digit())
            && half.parse::<u32>().is_ok_and(|year| (YEAR_MIN..=YEAR_MAX).contains(&year))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The page's own range, with the separator back** (task `00331`, rule 3). Every one of the **36** runs the
    /// carried chunks carry is a pair of years, and `(1824-1907)` is the one the fix list named.
    #[test]
    fn a_year_range_keeps_its_separator() {
        assert_eq!(restore("(18241907)"), "(1824-1907)");
        assert_eq!(restore("(15961650),"), "(1596-1650),");
        assert_eq!(restore("Albert Einstein (18791955) began"), "Albert Einstein (1879-1955) began");
    }

    /// **A number that is not two years is left as it arrived** — the bar is the run's own shape and not the
    /// book's subject matter, so an ISBN, a catalogue number and a decimal are untouched.
    #[test]
    fn a_run_that_is_not_two_years_is_left_alone() {
        assert_eq!(restore("2001050121"), "2001050121", "ten digits");
        assert_eq!(restore("48331-3535"), "48331-3535", "the hyphen is already there");
        assert_eq!(restore("3.141592"), "3.141592", "a decimal is not inside parentheses");
        assert_eq!(restore("(182419"), "(182419", "six digits, and 1824-19 or 182-419");
        assert_eq!(restore("(p00002-00.png)"), "(p00002-00.png)", "a figure's own name");
    }

    /// **A half that is not a year is left alone**, so a run of eight digits that is a number keeps its digits.
    #[test]
    fn a_half_that_is_not_a_year_is_left_alone() {
        assert_eq!(restore("(99999999)"), "(99999999)");
        assert_eq!(restore("(00001234)"), "(00001234)");
    }

    /// **A chunk with no range is unchanged**, which is every page but the ones that print a life or a date.
    #[test]
    fn a_chunk_with_no_range_is_unchanged() {
        let text = "The conservation of mass states that total mass is constant.\n\n## GENERAL CONCEPTS\n";

        assert_eq!(restore(text), text);
    }
}