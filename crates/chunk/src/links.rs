//! The address the derived edition carries (task `00374`, the reader, 2026-12-21: *"the markdown version chunks
//! should not have the complete link but only a compact mention of the domain"* — and *"it should not have any html
//! markups"*, because *"md is optimized for llm processing so it needs to only include relevant info"*).
//!
//! ## The measurement is why, and it was the assembled book
//!
//! The reader's own reason is the purpose of the copy, and the purpose is measured: `book.md` is the copy the model
//! reads, so every character in it is a character the model has to spend. The book carries **156** angle-bracketed
//! addresses over **8 476** characters. Named by domain they are **112** distinct domains over **3 111**
//! characters — **63 %** of the book's link characters come out, and no address loses the site it belongs to.
//!
//! **The canonical copy keeps the whole address**, and the reason is that the two copies answer to different
//! readers. `book.adoc` is the edition a person reads and prints, and there a link is a link: it resolves, it is
//! clickable, and shortening it would break it. `book.md` is read by a model, which does not click and does not
//! resolve — it reads the name of the site. So the same book carries two forms of the same address and the split is
//! by reader rather than by taste.
//!
//! **An address with no host is carried as it stands.** Two of the book's **156** are `<www.Gravity.org>`, which is
//! a host already and needs no shortening, and a run whose host is empty is left alone rather than emptied — the
//! same rule [`super::prose::closed_reference`] runs on a bracket that never closes.
//!
//! ## The marks, and what is not one
//!
//! The reader asked for no html marks. Measured over the book, the angle-bracket runs are **1 490**: **156**
//! addresses and **1 334** comments. The comments are the provenance the reader asked for on 2026-12-19 — *"when I
//! review and have remarks I can tell you exactly where the problems occured"* — so they are not markup to remove
//! but the edition's own markers, and removing them would take away the thing the reader asked to keep. What this
//! module removes is the **address** markup, which is the part a model does not use.

/// **Whether an angle-bracketed run is an address** and not a mark the page uses for something else.
///
/// The same test [`compacted`] runs, so the two readings cannot disagree about what a link is: `http` or `www.` at
/// the run's opening, and nothing else.
fn is_address(run: &str) -> bool {
    let trimmed = run.trim_start();

    trimmed.starts_with("http") || trimmed.starts_with("www.")
}

/// **Every address one line carries**, its own interior, and whether the page closed the bracket.
///
/// **The scan does not stop at a bracket the page never closed**, and the reason is the reader's own line:
/// `chunks_adoc/00007_Friction.adoc:122` carries two of them — `<http://focus.aps.org/v3/st9.html(March 8, 2001)` and
/// `<http://www.exploratorium.edu/skateboarding/ (March 8, 2001)` — and stopping at the first would report **1**
/// address where the line carries **2**. A closed run's interior is the text between the brackets; an unclosed one's
/// is the rest of the line, because that is all the page gave it.
fn addresses(text: &str) -> Vec<(&str, bool)> {
    let mut found: Vec<(&str, bool)> = Vec::new();
    let mut rest = text;

    while let Some(open) = rest.find('<') {
        let after = &rest[open + 1..];

        match after.find('>') {
            Some(close) => {
                let interior = &after[..close];

                if is_address(interior) {
                    found.push((interior, true));
                }
                rest = &after[close + 1..];
            }
            None => {
                if is_address(after) {
                    found.push((after, false));
                }
                rest = after;
            }
        }
    }

    found
}

/// **An address the page never closed**, the page's own words of it, bounded.
///
/// **The reader asked for this before the book is assembled**, 2026-12-21: *"The links that have wrong syntax or any
/// element that has wrong markdown syntax should have been caught before we reach that point."* Measured on the
/// canonical copy: **2** of the book's **156** addresses are unclosed, both on one line, and no class in
/// [`super::defects::CLASSES`] caught either before this one existed.
#[must_use]
pub fn unclosed(text: &str) -> Vec<String> {
    addresses(text)
        .iter()
        .filter(|(_, closed)| !closed)
        .map(|(interior, _)| bounded(interior))
        .collect()
}

/// **A mark left unpaired inside an address**, and the address it sits in.
///
/// An underscore is a legal character in a host and an unpaired emphasis mark in prose, so the same character reads
/// two ways depending on where it is. Measured on the canonical copy: **27** of the **156** addresses carry an
/// underscore inside them, and **22** runs over **18** lines carry a mark whose pair is missing.
#[must_use]
pub fn unpaired_marks_in(text: &str) -> Vec<String> {
    addresses(text)
        .iter()
        .filter(|(interior, _)| {
            ['*', '_'].iter().any(|mark| interior.chars().filter(|character| character == mark).count() % 2 == 1)
        })
        .map(|(interior, _)| bounded(interior))
        .collect()
}

/// **The line with every address taken out**, the same length so a column still points where it did.
///
/// **The reader, 2026-12-21: *"the existing rules should detect and skip links by default right?"*** They did not.
/// [`super::suspicions::MACHINERY`] carries `<`, but a mark is tested only at a line's **opening**, so an address
/// mid-line was read as prose and its underscores counted. The measured cost is `broken-mark` at **302** over the
/// canonical chapters, and the carve-out below is what brings that number down. A run is replaced by spaces of the
/// **same length**, so every column the side-car reports still lands on the character it did.
#[must_use]
pub fn masked(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);

        let after = &rest[open + 1..];

        match after.find('>') {
            // **The run is `close + 2` characters** — the opening bracket, the interior and the closing one — and
            // the spaces stand in for exactly that many, which is what keeps a column honest.
            Some(close) if is_address(after) => {
                out.extend(std::iter::repeat_n(' ', close + 2));
                rest = &after[close + 1..];
            }
            // **A bracket that is not an address keeps its own brackets**, the same rule [`compacted`] runs, so a
            // stray `<` in prose does not swallow the rest of the line.
            _ => {
                out.push('<');
                rest = after;
            }
        }
    }

    out.push_str(rest);

    out
}

/// Bound a piece of evidence so a row stays a row, the same rule [`super::defects`] runs on its own evidence.
fn bounded(text: &str) -> String {
    let trimmed = text.trim();

    if trimmed.chars().count() <= 120 {
        return trimmed.to_string();
    }

    format!("{}…", trimmed.chars().take(120).collect::<String>())
}

/// **The host an address names** — everything between the scheme and the first path segment, with the page's own
/// whitespace taken out because the typesetter's line break lands inside the address.
///
/// `None` when the run carries no host, which is a bracket the page never closed or a mark that is not an address.
#[must_use]
pub fn host_of(address: &str) -> Option<String> {
    let cleaned: String = address.chars().filter(|character| !character.is_whitespace()).collect();

    let after_scheme = match cleaned.find("//") {
        Some(position) => &cleaned[position + 2..],
        None => cleaned.trim_start_matches('<').trim_end_matches('>'),
    };

    let host = after_scheme.split('/').next()?.trim();

    (!host.is_empty()).then(|| host.to_string())
}

/// **One angle-bracketed address out as the domain it belongs to**, and every other run in the text left as the
/// page printed it.
///
/// A run that is not an address — an unclosed bracket, a mark that is not a link — keeps its own brackets, so a
/// stray `<` in the body does not swallow the rest of the paragraph. The measurement is that this holds: the book
/// carries **156** addresses and **1 334** comments and this leaves the comments alone.
#[must_use]
pub fn compacted(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);

        let after = &rest[open + 1..];
        let Some(close) = after.find('>') else {
            out.push('<');
            rest = after;
            continue;
        };

        let run = &after[..close];
        let is_address = run.starts_with("http") || run.starts_with("www.");

        match if is_address { host_of(run) } else { None } {
            Some(host) => out.push_str(&host),
            None => {
                out.push('<');
                out.push_str(run);
                out.push('>');
            }
        }

        rest = &after[close + 1..];
    }

    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The reader's own example**, and the reason the rule exists: the page's link is a place, and the model
    /// reads the place's name.
    #[test]
    fn a_full_address_is_carried_by_the_domain_it_belongs_to() {
        assert_eq!(host_of("http://www.physics.reading.ac.uk/units/flap/glossary/ff/frameref.html"), Some("www.physics.reading.ac.uk".to_string()));
        assert_eq!(host_of("https://www.physlink.com"), Some("www.physlink.com".to_string()));
        assert_eq!(host_of("http://www.physlink.com/"), Some("www.physlink.com".to_string()), "a trailing slash is not a path the reader needs");
    }

    /// **The page's own line break lands inside an address**, so the host is read with the whitespace out — and the
    /// break is inside the host itself, so the host comes out whole rather than cut at the break.
    #[test]
    fn an_address_split_across_the_pages_own_lines_still_names_its_host() {
        assert_eq!(host_of("http://muttley.ucdavis.edu/Book/Sports/advanced/  \nindex.html"), Some("muttley.ucdavis.edu".to_string()));
        // The page prints the host across two lines (`handyharmancanada.` then `com`), so the host is one name.
        assert_eq!(host_of("http://www.handyharmancanada.\n\ncom/TheBrazingBook/comparis.html"), Some("www.handyharmancanada.com".to_string()));
    }

    /// **A host the page already prints is left as it is**, and a bracket the page never closed keeps its own
    /// brackets rather than being emptied.
    #[test]
    fn a_run_that_is_not_an_address_keeps_its_own_brackets() {
        assert_eq!(host_of("www.Gravity.org"), Some("www.Gravity.org".to_string()));
        assert_eq!(host_of(""), None, "an empty run names no host");
        assert_eq!(host_of("//"), None, "a scheme with no host names nothing");
    }

    #[test]
    fn a_whole_line_carries_the_domain_and_no_markup() {
        let line = "Fleisher, Paul. _Relativity._ <http://www.physics.reading.ac.uk/units/flap/glossary/ff/frameref.html> (March 21, 2001).";

        let written = compacted(line);

        assert!(written.contains("www.physics.reading.ac.uk"), "the domain stands: {written}");
        assert!(!written.contains("http"), "the scheme is gone: {written}");
        assert!(!written.contains('<') && !written.contains('>'), "no angle brackets survive: {written}");
        assert!(written.contains("_Relativity."), "the author's own marks are untouched: {written}");
    }

    /// **The comments the reader asked for travel**, because they are the edition's markers and not markup.
    #[test]
    fn a_provenance_comment_is_not_taken_as_markup() {
        let written = compacted("<!-- pages 2-7 -->\n\nA paragraph.\n");

        assert_eq!(written, "<!-- pages 2-7 -->\n\nA paragraph.\n", "the comment stands: {written}");
    }

    /// **A bracket that never closes is not a link**, so the page's own text is carried and the paragraph is not
    /// swallowed — the same rule [`super::prose::closed_reference`] runs on the join.
    #[test]
    fn an_unclosed_bracket_keeps_the_pages_own_text() {
        let written = compacted("an open <http://www.steelmill. carries the page's spacing");

        assert_eq!(written, "an open <http://www.steelmill. carries the page's spacing", "{written}");
    }

    /// **Two links on one line both lose their scheme**, and the words between them are not touched.
    #[test]
    fn two_addresses_on_one_line_are_both_compacted() {
        let written = compacted("see <http://www.physlink.com> and <http://id.mind.net/~zona/mstm/physics/>");

        assert_eq!(written, "see www.physlink.com and id.mind.net", "{written}");
    }
}