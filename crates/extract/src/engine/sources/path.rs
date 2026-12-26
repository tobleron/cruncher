//! The path leg the EPUB reader gets from `pathlib` and `urllib.parse` (task 00249).
//!
//! Four operations, all of them the reference's own:
//!
//! - `unquote` — `urllib.parse.unquote`, on the OPF's `full-path` and on every manifest
//!   `href`. An EPUB spine that names a file with a space carries `%20`, and the archive's
//!   member is named with the space.
//! - a fragment cut — `href.split("#", 1)[0]`, so `page_3.html#frag` resolves to the file.
//! - `parent` and `join` — `Path(opf_path).parent` and `(base / href).as_posix()`, which is
//!   posix component joining: `.` components dropped, `..` **kept** (never collapsed), and no
//!   component invented for an empty base. `Path("content.opf").parent` is `Path('.')`, whose
//!   parts are empty, so a root-level OPF joins to the bare file name.
//! - `file_name` — `Path(href).name`, the last real component.

/// Percent-decode one path or href, the way `urllib.parse.unquote` does: `%41` becomes `A`,
/// a `%` that is not a valid escape is left as written, and a byte that is not UTF-8 becomes
/// the replacement character (Python decodes permissively on the same reading).
pub fn unquote(value: &str) -> String {
    let bytes: Vec<u8> = escape_bytes(value).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn escape_bytes(value: &str) -> impl Iterator<Item = u8> + '_ {
    let bytes = value.as_bytes();
    let mut index = 0;
    std::iter::from_fn(move || {
        if index >= bytes.len() {
            return None;
        }
        let byte = bytes[index];
        if byte == b'%'
            && index + 2 < bytes.len()
            && bytes[index + 1].is_ascii_hexdigit()
            && bytes[index + 2].is_ascii_hexdigit()
        {
            let decoded = (hex(bytes[index + 1]) << 4) | hex(bytes[index + 2]);
            index += 3;
            return Some(decoded);
        }
        index += 1;
        Some(byte)
    })
}

fn hex(digit: u8) -> u8 {
    match digit {
        b'0'..=b'9' => digit - b'0',
        b'a'..=b'f' => digit - b'a' + 10,
        _ => digit - b'A' + 10,
    }
}

/// The fragment cut: everything before the first `#`.
pub fn without_fragment(value: &str) -> &str {
    value.split('#').next().unwrap_or(value)
}

/// `Path(path).parent` — the components with the last one removed, `.` and empty components
/// already dropped, so a file at the archive root has no base.
pub fn parent(path: &str) -> Vec<String> {
    let components = components(path);
    match components.len() {
        0 => Vec::new(),
        _ => components[..components.len() - 1].to_vec(),
    }
}

/// `(base / href).as_posix()` — component joining with `..` kept and nothing normalised away.
pub fn join(base: &[String], href: &str) -> String {
    let mut parts: Vec<String> = base.to_vec();
    parts.extend(components(href));
    parts.join("/")
}

/// `Path(href).name` — the last real component, and empty when there is none.
pub fn file_name(path: &str) -> String {
    components(path).last().cloned().unwrap_or_default()
}

/// The components of a posix path: split on `/`, dropping the empty and `.` ones. `..` is a
/// component here, not something to resolve.
fn components(path: &str) -> Vec<String> {
    path.split('/').filter(|component| !component.is_empty() && *component != ".").map(str::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_percent_encoded_href_decodes_to_the_member_name() {
        assert_eq!(unquote("EPUB/page%203.html"), "EPUB/page 3.html");
        assert_eq!(unquote("page%2D3.html"), "page-3.html");
    }

    #[test]
    fn an_escape_that_is_not_one_is_left_as_written() {
        assert_eq!(unquote("100%of.html"), "100%of.html");
        assert_eq!(unquote("page_%2.html"), "page_%2.html");
    }

    #[test]
    fn a_fragment_is_cut_before_the_file_is_resolved() {
        assert_eq!(without_fragment("page_3.html#section"), "page_3.html");
        assert_eq!(without_fragment("page_3.html"), "page_3.html");
    }

    #[test]
    fn a_root_level_package_has_no_base_to_join_with() {
        assert!(parent("content.opf").is_empty());
        assert_eq!(join(&parent("content.opf"), "page_3.html"), "page_3.html");
    }

    #[test]
    fn a_package_in_a_directory_joins_to_it() {
        assert_eq!(parent("EPUB/content.opf"), vec!["EPUB".to_string()]);
        assert_eq!(join(&parent("EPUB/content.opf"), "../page_3.html"), "EPUB/../page_3.html");
    }

    #[test]
    fn a_file_name_is_the_last_real_component() {
        assert_eq!(file_name("EPUB/page_3.html"), "page_3.html");
        assert_eq!(file_name("EPUB/"), "EPUB");
        assert_eq!(file_name("."), "");
        assert_eq!(file_name("a//b"), "b");
    }
}