//! Splitting a chapter's source across requests (task 00244, Phase 5).
//!
//! `_split_preserving_text` from `_python_scripts/summarizing/summarize.py`. The walk is over
//! `re.findall(r"\s+|\S+", text)` — runs of whitespace and runs of non-whitespace are
//! units, so indentation and blank lines travel with the text rather than being dropped —
//! and the pieces rejoin to the original exactly: `assert "".join(pieces) == text` is the
//! pipeline's own guarantee. A unit longer than the budget is cut on the budget, by code
//! points, the way Python's `unit[:max_chars]` does.

/// The units of `text` as `\s+|\S+` matches them: whitespace runs and the rest.
fn units(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let trimmed = rest.trim_start_matches(|c: char| c.is_whitespace());
        if trimmed.len() == rest.len() {
            let head = trimmed.split(|c: char| c.is_whitespace()).next().unwrap_or("");
            rest = &trimmed[head.len()..];
            return if head.is_empty() { None } else { Some(head) };
        }
        let run = rest.len() - trimmed.len();
        let head = &rest[..run];
        rest = trimmed;
        Some(head)
    })
}

/// Split `text` into pieces of at most `max_chars` characters, keeping whitespace with
/// the text and concatenating back to `text`.
pub fn split_preserving_text(text: &str, max_chars: usize) -> Vec<String> {
    let max_chars = max_chars.max(1);
    let mut pieces: Vec<String> = Vec::new();
    let mut current = String::new();
    for unit in units(text) {
        let mut remaining: Vec<char> = unit.chars().collect();
        while remaining.len() > max_chars {
            if !current.is_empty() {
                pieces.push(std::mem::take(&mut current));
            }
            pieces.push(remaining.drain(..max_chars).collect());
        }
        if !current.is_empty() && current.chars().count() + remaining.len() > max_chars {
            pieces.push(std::mem::take(&mut current));
        }
        current.extend(remaining);
    }
    if !current.is_empty() {
        pieces.push(current);
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_rejoin_to_the_original_text() {
        let text = "one\n\ntwo\n\nthree\n\nfour\n";
        for budget in [4usize, 5, 8, 12, 40] {
            let pieces = split_preserving_text(text, budget);
            assert_eq!(pieces.concat(), text, "budget {budget}: {pieces:?}");
            assert!(
                pieces.iter().all(|piece| piece.chars().count() <= budget.max(4)),
                "budget {budget}: {pieces:?}"
            );
        }
    }

    #[test]
    fn a_unit_longer_than_the_budget_is_cut_on_it() {
        let text = "x".repeat(25);
        let pieces = split_preserving_text(&text, 10);
        assert_eq!(pieces.len(), 3);
        assert_eq!(pieces.concat(), text);
    }

    #[test]
    fn indentation_and_blank_lines_travelling_with_the_text() {
        // The same input Python's `\s+|\S+` walk gives, line for line.
        assert_eq!(
            split_preserving_text("    indented line\n    another\n", 10),
            vec!["    ".to_string(), "indented ".to_string(), "line\n    ".to_string(), "another\n".to_string()]
        );
        assert_eq!(
            split_preserving_text("one\n\ntwo\n\nthree\n\nfour\n", 5),
            vec!["one\n\n".to_string(), "two\n\n".to_string(), "three".to_string(), "\n\n".to_string(), "four\n".to_string()]
        );
    }

    #[test]
    fn a_text_that_fits_stays_whole() {
        assert_eq!(split_preserving_text("the river charter", 100), vec!["the river charter".to_string()]);
        assert!(split_preserving_text("", 10).is_empty());
    }
}