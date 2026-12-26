//! Stripping and cleaning the body text (task 00244, Phase 5).
//!
//! Two passes, both from `_python_scripts/processing/editorial.py`. `_strip_generated_header` removes
//! what the pipeline itself wrote into a chunk file — the `# title` line, the `*Source:*` line
//! and the multi-headings line — so the model sees the body rather than the wrapper. The
//! cleanup pass then removes what the model adds back: code fences and a leading title header,
//! because this stage controls the title and the provenance block.

/// The pipeline's own markers, dropped from a chunk's body.
const MULTIPLE_HEADINGS_PREFIX: &str = "*Multiple outline headings on this page";

/// Remove the generated `# title`, `*Source:*` and multi-headings lines, keeping the body.
pub fn strip_generated_header(text: &str) -> String {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.first().map(|line| chunk::syntax::is_level(line, 1)).unwrap_or(false) {
        lines = lines.get(1..).unwrap_or(&[]).to_vec();
    }
    let cleaned: Vec<&str> = lines
        .into_iter()
        .filter(|line| {
            let trimmed = line.trim();
            !(trimmed.starts_with("*Source:") && trimmed.ends_with('*'))
                && !(trimmed.starts_with(MULTIPLE_HEADINGS_PREFIX) && trimmed.ends_with('*'))
        })
        .collect();
    let mut start = 0;
    while start < cleaned.len() && cleaned[start].trim().is_empty() {
        start += 1;
    }
    cleaned[start..].join("\n").trim().to_string()
}

/// Trim a code fence off a polished result: a leading one with an optional language tag, and
/// a trailing one. `re.sub(r"^```(?:markdown|md)?\s*|\s*```$", …)` on the stripped text.
fn strip_fences(text: &str) -> String {
    let trimmed = text.trim();
    let mut head: &str = trimmed;
    if let Some(rest) = head.strip_prefix("```") {
        let language = ["markdown", "md"].iter().find(|tag| rest.starts_with(*tag));
        let after_language = language.map(|tag| &rest[tag.len()..]).unwrap_or(rest);
        head = after_language.trim_start();
    }
    let tail: &str = head.trim_end();
    if let Some(within) = tail.strip_suffix("```") {
        within.trim_end().to_string()
    } else {
        head.to_string()
    }
}

/// `re.sub(r"^#\s+.*\n+", "", body, count=1)`: a leading heading line and the blank lines after
/// it. `\s+` is greedy and may cross newlines, and the engine shortens it until `.*\n+` can match,
/// so the run is tried longest first and the first candidate that has a newline after it wins.
/// `.` does not cross a newline, so `.*` stops at the first one and `\n+` takes the whole run that
/// follows it.
fn strip_heading(body: &str) -> Option<String> {
    let rest = body.strip_prefix('#')?;
    let whitespace = rest.len() - rest.trim_start_matches(|c: char| c.is_whitespace()).len();
    if whitespace == 0 {
        return None; // `\s+` needs at least one, so `#Title` is not a heading line
    }
    for length in (1..=whitespace).rev() {
        let after = &rest[length..];
        if let Some(line) = after.find('\n') {
            let tail = &after[line..];
            let run = tail.len() - tail.trim_start_matches('\n').len();
            return Some(after[line + run..].to_string());
        }
    }
    None
}

/// Remove the title header a polished result may have added: a leading `# …` line and any
/// blank lines after it, then a repeat of the title in any heading depth, then blanks.
pub fn clean_polished_output(polished: &str, title: &str) -> String {
    let mut body = strip_fences(polished);
    if let Some(stripped) = strip_heading(&body) {
        body = stripped.trim_start().to_string();
    }
    let mut lines: Vec<&str> = body.split('\n').collect();
    while lines.first().map(|line| line.trim().is_empty()).unwrap_or(false) {
        lines = lines.get(1..).unwrap_or(&[]).to_vec();
    }
    // Drop a first line that repeats the title, at any heading depth.
    if let Some(first) = lines.first() {
        let rest = first.trim().trim_start_matches('#').trim();
        if !rest.is_empty() && rest.eq_ignore_ascii_case(title) {
            lines = lines.get(1..).unwrap_or(&[]).to_vec();
        }
    }
    lines.join("\n").trim_start().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_generated_wrapper_is_removed_and_the_body_kept() {
        let chunk = "# River Chapter\n*Source: book.pdf, pages 1-9*\n*Multiple outline headings on this page*\n\n\nthe body\n\nmore\n";
        assert_eq!(strip_generated_header(chunk), "the body\n\nmore");
        // A body with no generated header survives untouched.
        assert_eq!(strip_generated_header("just prose"), "just prose");
    }

    #[test]
    fn a_model_added_title_and_fences_come_off() {
        assert_eq!(clean_polished_output("```markdown\n# River Chapter\n\nthe body\n```", "River Chapter"), "the body");
        assert_eq!(clean_polished_output("# river chapter\nthe body", "River Chapter"), "the body");
        assert_eq!(clean_polished_output("### River Chapter\nthe body", "river chapter"), "the body");
        // A first line that is not the title stays.
        assert_eq!(clean_polished_output("The river ran high.\nMore prose.", "River Chapter"), "The river ran high.\nMore prose.");
        // The heading comes off even when it does not repeat the title — `re.sub` removes `# …`
        // and the blank lines after it, whatever the line says. A test that only used the title
        // as the heading passed with the heading left in the body, because the second rule then
        // dropped it (found against `_python_scripts/processing/editorial.py`, task 00244).
        assert_eq!(clean_polished_output("```\n# The Kabbalah\n\nThe *kabbalah* ran.\n```", "chapter_001"), "The *kabbalah* ran.");
        // `#Title` with no space is not a heading line, and a heading with no body leaves nothing.
        assert_eq!(clean_polished_output("#Title\nthe body", "River"), "#Title\nthe body");
        // A heading with nothing after its newline is not a heading line either: `\n+` needs one.
        assert_eq!(clean_polished_output("# Heading\n\n", "River"), "# Heading");
    }
}