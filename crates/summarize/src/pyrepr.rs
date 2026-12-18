//! CPython's `repr` for a string, because the prompts are built with `{title!r}`.
//!
//! The choice of quote and the escapes are part of the request text: Python writes
//! `'Chapter One'`, Rust's `{:?}` would write `"Chapter One"`, and the two produce
//! different prompts to the same model. Reproduced here rather than approximated.

/// CPython's `repr(str)`: single quotes unless the string holds a single quote and no
/// double quote, backslash and control characters escaped, printable Unicode kept.
pub fn python_repr(value: &str) -> String {
    let quote = if value.contains('\'') && !value.contains('"') { '"' } else { '\'' };
    let mut out = String::new();
    out.push(quote);
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || (c as u32) == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_title_is_single_quoted_the_way_python_quotes_it() {
        assert_eq!(python_repr("Chapter One"), "'Chapter One'");
        assert_eq!(python_repr("O'Brien"), "\"O'Brien\"");
        assert_eq!(python_repr("say \"this\""), "'say \"this\"'");
        assert_eq!(python_repr("it's \"both\""), "'it\\'s \"both\"'");
    }

    #[test]
    fn control_characters_are_escaped_and_printable_text_is_kept() {
        assert_eq!(python_repr("a\nb"), "'a\\nb'");
        assert_eq!(python_repr("a\tb"), "'a\\tb'");
        assert_eq!(python_repr("a\u{1}b"), "'a\\x01b'");
        assert_eq!(python_repr("café — ιθφαλλος"), "'café — ιθφαλλος'");
        assert_eq!(python_repr(""), "''");
    }
}