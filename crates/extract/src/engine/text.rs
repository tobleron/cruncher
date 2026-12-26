//! The two text normalisations the engine measurement named (task 00249, step 2).
//!
//! `FPDFText_GetBoundedText` — what `PdfPageText::all()` calls — does not emit the same
//! bytes PyMuPDF's reader does, and the difference is mechanical rather than semantic.
//! Measured over the nine PDF books in the live archive (`/tmp` probe against
//! `tests/fixtures/oracle/*/extraction.json`):
//!
//! - **line endings**: 67 673 `\r\n` pairs on the pdfium side against 67 673 `\n` on the
//!   PyMuPDF side — one byte per line, nothing else.
//! - **control bytes**: `\x02` on the pdfium side (`contrary\x02wise`,
//!   `ritually\x02significant`), zero on the reference side, which drops them.
//!
//! **The byte is a line break, and dropping it is still the right reading** (task `00322`, round 12,
//! measured with `crates/extract/examples/{gaps,splits}.rs`). Over all **365** pages of *Science of
//! Everyday Things* `\x02` steps the page's own leading — median **12.69 pt** against `\n`'s **12.72** —
//! and jumps back to the column's left edge (**−194.39** against **−191.05**), landing on one baseline
//! **8** times in **4 327**. So it is a break, not a filler.
//!
//! **But the break does not say whether its two halves are one word**, and the book cannot say it
//! either. `crates/chunk/examples/splits.rs` sorts every break against the book's own vocabulary into
//! four cells — **922** both halves printed, **615** head only, **784** tail only, **2 006** neither —
//! and the cells overlap: `under|standing` and `present|ed` sit in the same cell as `prin|ciples`. Read
//! as a newline the byte fuses nothing and splits **2 006** words the page had printed whole
//! (`perceptions`, `measurements`, `rollercoaster`); read as a filler it fuses **5** word-boundary
//! pairs (`onethird` ×2, `wellknown` ×2, `poundsper-square-inch`) and leaves the rest whole. The
//! trade is measured at **5 against 2 006**, so the byte stays dropped and the five are named.
//!
//! Both fixes are pure here so they are testable without the native library, and they are
//! the whole of it: after them **0 of 1 890 pages are byte-identical**, because the
//! remaining difference is layout — where a line breaks, whether a sentence ends in one
//! space or two, whether a soft hyphen join is kept. See the task file's step 4.

/// Normalise one page's text to the shape the reference produces.
///
/// `\r\n` and a lone `\r` both become `\n`, and every C0 control byte except `\n` and
/// `\t` is dropped — `\x02` among them, though it is a line break (see the module note). Nothing else
/// is touched: no case folding, no space collapsing, no re-wrapping — those would move the text
/// *away* from the reference, which keeps double spaces after a sentence and splits lines at layout
/// boundaries.
pub fn normalise(raw: &str) -> String {
    let unified = raw.replace("\r\n", "\n").replace('\r', "\n");
    unified
        .chars()
        .filter(|character| matches!(character, '\n' | '\t') || *character >= '\u{20}')
        .collect()
}

/// **The page's own break byte, resolved against a word list** (task `00383`).
///
/// `\x02` is the line break the page prints in place of a newline, measured on every book — *Encyclopedia
/// Britannica*'s first hundred steps **4.79 pt** across it against `\n`'s **4.79**, on one baseline **0** times in
/// **370**; *Science of Everyday Things* **12.69** against **12.72**, **8** in **4 327**. [`normalise`] drops it, and
/// dropping it fuses every pair it stands between: the reader's page prints `the attorney\x02general` and the edition
/// carried `attorneymonal`'s neighbour, `the attorneygeneral by information`.
///
/// **The book cannot answer whether the two halves are one word, and that is why the list is outside it.** Read with
/// the byte dropped every fused form is a token the book "prints"; read with the byte kept none is. Measured over the
/// reference book both ways (`crates/chunk/examples/splits.rs`): **4 305 joined, 0 spaced** against **3 912 and 393**.
/// The current word list (`00381`) sits outside the book and settles it.
///
/// **Three tests, in order**, and the middle one carries the case test that makes it precise:
///
/// 1. The fused form is a word → the byte stays dropped, and the word is whole. `measure|ments`,
///    `per|ceptions`, `roller|coaster` — **4 067** of the reference book's breaks.
/// 2. Both halves are current words **and both read lower-case** → the byte becomes a space. `one|third`,
///    `pounds|per`, `center|point`, `attorney|general` — **111** on the reference book, **396** over four books.
/// 3. Otherwise the byte stays dropped, exactly as today — **727** over the four books.
///
/// **The case test is measured, not assumed.** Without it the encyclopedia's first hundred carries **28** candidates
/// and the list takes `Russ|lands`, `re|Corvus`, `differ|Fig`, `large|Convolvulus`, `Card|well` and `Lough|borough` as
/// word boundaries — a heading cut in two and a caption's neighbour. With it the same book carries **17**.
///
/// **The word list is optional**, and a run without one takes [`normalise`] and changes nothing: a machine with no
/// dictionary is told so rather than silently reading the old way.
pub fn resolve_breaks(raw: &str, words: &std::collections::HashSet<String>) -> String {
    let unified = raw.replace("\r\n", "\n").replace('\r', "\n");
    let characters: Vec<char> = unified.chars().collect();

    let mut resolved = String::with_capacity(characters.len());

    for (index, character) in characters.iter().enumerate() {
        if *character != '\u{2}' {
            // **Every C0 control byte except `\n` and `\t` is dropped**, as [`normalise`] does — the break byte is
            // the only one this leg reads, and the rest stay the reference's own.
            if matches!(character, '\n' | '\t') || *character >= '\u{20}' {
                resolved.push(*character);
            }
            continue;
        }

        let head = trailing_letters(&characters[..index]);
        let tail = leading_letters(&characters[index + 1..]);

        let fused: String = format!("{head}{tail}").to_lowercase();
        let prose = is_lower_case(&head) && is_lower_case(&tail);

        if words.contains(&fused) || !(prose && words.contains(&head.to_lowercase()) && words.contains(&tail.to_lowercase()))
        {
            continue;
        }

        resolved.push(' ');
    }

    resolved
}

/// **`DATA_CRUNCHER_WORDLIST`, the word list the break byte is resolved against** (task `00383`).
///
/// **Empty when the variable is unset, and that is the reading the pipeline has always taken** —
/// [`resolve_breaks`] with no list drops every break byte, byte for byte what [`normalise`] produced. So a machine
/// with no dictionary reads as it always has, and the run says which variable would have changed it rather than
/// falling silently into the reference, the rule `00282` set for Pdfium.
///
/// The list is the one `00381` builds — `crunch --wordlist`, one word a line, **184 860** current words.
///
/// **The variable names a folder and not a file**, and the first reading took it for a file. Every run that set
/// `DATA_CRUNCHER_WORDLIST=data/dictionary` therefore read a directory, `read_to_string` failed, the list came back
/// empty and the notice said the folder *carries no words* — while the folder carries **184 860** current words and
/// **647 144** whole ones. The sibling commands already resolve it this way (`spellcheck.rs`, `spelling.rs`:
/// `root.join("wordlist-current.txt")`), so the two now agree, and the **current** list is the one read, because that
/// is the count the documentation names.
pub fn word_list() -> std::collections::HashSet<String> {
    let path = std::env::var("DATA_CRUNCHER_WORDLIST")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    let Some(path) = path else {
        unbound("DATA_CRUNCHER_WORDLIST is unset");
        return std::collections::HashSet::new();
    };

    let read = list_under(&path).unwrap_or_default();

    if read.is_empty() {
        unbound(&format!("{path} carries no words"));
    }

    read.lines()
        .map(|line| line.trim().to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

/// **The list a named path carries**, a folder resolved the way the sibling commands resolve it and a file read as
/// itself. `None` where neither exists, which is the fact the notice names.
fn list_under(path: &str) -> Option<String> {
    let named = std::path::Path::new(path);

    if named.is_dir() {
        return ["wordlist-current.txt", "wordlist.txt"]
            .iter()
            .map(|file| named.join(file))
            .find_map(|candidate| std::fs::read_to_string(candidate).ok())
            .filter(|read| !read.trim().is_empty());
    }

    std::fs::read_to_string(named).ok().filter(|read| !read.trim().is_empty())
}

/// **The notice, printed once per process** — every read of a document asks for the list, and the fact is one fact.
/// A run reading four books would otherwise carry the line four times.
fn unbound(cause: &str) {
    static NOTED: std::sync::OnceLock<()> = std::sync::OnceLock::new();

    NOTED.get_or_init(|| eprintln!("  {cause} — the page's break byte is dropped, so two words it prints between can arrive as one"));
}

/// **The letters trailing a position**, the typesetter's marks left behind — `Co-noniste` ends on a mark and the
/// halves are compared letters only, the same reading [`crate::engine::structure`] takes at the seam.
fn trailing_letters(characters: &[char]) -> String {
    let letters: Vec<char> = characters
        .iter()
        .rev()
        .take_while(|character| character.is_alphanumeric())
        .copied()
        .collect();

    letters.iter().rev().collect()
}

/// **The letters opening from a position**, read the same way.
fn leading_letters(characters: &[char]) -> String {
    characters.iter().take_while(|character| character.is_alphanumeric()).copied().collect()
}

/// **Whether a fragment reads as prose** — no capital anywhere in it, and not empty.
fn is_lower_case(fragment: &str) -> bool {
    !fragment.is_empty() && fragment.chars().all(|character| !character.is_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crlf_page_becomes_the_line_endings_the_reference_emits() {
        assert_eq!(normalise("one\r\ntwo\r\n"), "one\ntwo\n");
    }

    #[test]
    fn a_lone_carriage_return_is_a_line_break_too() {
        assert_eq!(normalise("one\rtwo\r"), "one\ntwo\n");
    }

    #[test]
    fn the_control_bytes_the_reference_drops_are_dropped() {
        // The measured pair: `contrary\x02wise`, `ritually\x02significant`. Page 29 prints
        // `it is one\u{2}third`, and the module note carries the measurement behind the drop.
        assert_eq!(normalise("contrary\u{2}wise"), "contrarywise");
        assert_eq!(normalise("volume measure\u{2}ments"), "volume measurements");
        assert_eq!(normalise("a\u{0}b\u{1}c"), "abc");
    }

    #[test]
    fn a_tab_and_a_newline_survive() {
        assert_eq!(normalise("a\tb\nc"), "a\tb\nc");
    }

    fn list(words: &[&str]) -> std::collections::HashSet<String> {
        words.iter().map(|word| (*word).to_string()).collect()
    }

    #[test]
    fn two_words_the_page_printed_apart_stay_apart() {
        // The reader's own measured word: *Encyclopedia Britannica* page 41 prints `the attorney` at the end of
        // one line and `general` at the start of the next, and the edition carried `attorneygeneral`.
        let words = list(&["attorney", "general"]);

        assert_eq!(resolve_breaks("the attorney\u{2}general by information", &words), "the attorney general by information");
    }

    #[test]
    fn one_word_the_page_split_stays_whole() {
        // `measure|ments` and `per|ceptions` are the same shape and the fused form is the word, so the byte stays
        // dropped — measured at 4 067 of the reference book's breaks.
        let words = list(&["measurements", "perceptions"]);

        assert_eq!(resolve_breaks("volume measure\u{2}ments", &words), "volume measurements");
        assert_eq!(resolve_breaks("per\u{2}ceptions", &words), "perceptions");
    }

    #[test]
    fn a_heading_cut_in_two_is_not_a_word_boundary() {
        // **The case test, and the measurement behind it.** Without it the encyclopedia's first hundred carries
        // 28 candidates and the list takes `differ|Fig` and `large|Convolvulus` as word boundaries.
        let words = list(&["differ", "fig", "large", "convolvulus"]);

        assert_eq!(resolve_breaks("differ\u{2}Fig", &words), "differFig");
        assert_eq!(resolve_breaks("large\u{2}Convolvulus", &words), "largeConvolvulus");
    }

    #[test]
    fn a_run_with_no_word_list_reads_exactly_as_it_always_has() {
        // The empty set is [`normalise`] byte for byte, so a machine with no dictionary changes nothing.
        let empty = std::collections::HashSet::new();

        assert_eq!(resolve_breaks("the attorney\u{2}general", &empty), "the attorneygeneral");
        assert_eq!(resolve_breaks("volume measure\u{2}ments", &empty), "volume measurements");
        assert_eq!(resolve_breaks("a\u{0}b\u{1}c", &empty), "abc");
    }

    #[test]
    fn nothing_else_is_touched() {
        // Double spaces after a sentence are the reference's own, so they stay.
        assert_eq!(normalise("will.  Any who"), "will.  Any who");
        assert_eq!(normalise("café — naïve “quoted”"), "café — naïve “quoted”");
    }

    /// **The variable names a folder, and the folder's own list is read** (task `00383`). The first reading took it
    /// for a file, so every run that pointed it at `data/dictionary` read a directory and reported the folder as
    /// carrying no words — while the folder carries 184 860 current words.
    #[test]
    fn a_word_list_folder_resolves_to_the_list_inside_it() {
        let directory = std::env::temp_dir().join("cruncher_word_list_probe");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("the probe folder");

        std::fs::write(directory.join("wordlist-current.txt"), "Attorney\nGENERAL\n").expect("the current list");
        std::fs::write(directory.join("wordlist.txt"), "attorney\ngeneral\nwhole\n").expect("the whole list");

        let read = list_under(directory.to_string_lossy().as_ref()).expect("the folder carries a list");

        assert!(
            read.contains("Attorney"),
            "the current list is the one read, which is the count the documentation names"
        );

        // **A folder with neither file carries nothing**, and that is the fact the notice names.
        let empty = std::env::temp_dir().join("cruncher_word_list_empty");
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).expect("the empty folder");

        assert!(list_under(empty.to_string_lossy().as_ref()).is_none(), "an empty folder carries no words");

        let _ = std::fs::remove_dir_all(&directory);
        let _ = std::fs::remove_dir_all(&empty);
    }
}