//! The HTML leg (task 00249): markup into text records.
//!
//! The reference is `_html_records` (`_python_scripts/processing/crunch.py`, line 1045), a
//! 30-line `HTMLParser` subclass whose algorithm is a **stream**, not a tree:
//!
//! ```python
//! BLOCKS  = {"h1", "h2", "h3", "p", "li", "div", "section"}
//! HEADINGS = {"h1", "h2", "h3"}
//! # start tag in BLOCKS: flush whatever is being captured, then start capturing this tag
//! # text:                append it if something is being captured or the innermost open
//! #                       tag is a heading
//! # end tag:             pop the stack if it matches, and flush if the capture is this tag
//! # close:               flush whatever is left
//! ```
//!
//! That is why the port is a token stream over the HTML Standard tokenizer rather than a DOM
//! walk: a DOM re-shapes the same markup. `<div>hello <p>world</p> tail</div>` yields
//! `["hello", "world"]` from the reference — the stray `tail` is dropped, because nothing is
//! captured once `</p>` closed the paragraph — and a DOM walk of the same document carries
//! all three. So `html5ever::tokenizer::Tokenizer` is driven with a `TokenSink` that keeps
//! the capture buffer and the tag stack, which is the reference's state and nothing else.
//!
//! Four details that the two tokenizers would otherwise disagree on, each reproduced:
//!
//! - **`<script>` / `<style>` content arrives as text.** `HTMLParser` puts them in CDATA mode;
//!   here the sink answers `RawData`, which puts the tokenizer in the same state.
//! - **a self-closing tag is a start tag and an end tag.** `HTMLParser::handle_startendtag`
//!   calls both handlers, so `<div/>` opens and immediately flushes.
//! - **character references are already decoded** in the text (`convert_charrefs=True` on the
//!   reference side, and the tokenizer resolves them here).
//! - **a NUL byte is text**, not a control character to drop.

use std::cell::RefCell;

use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{
    BufferQueue, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts,
};
use html5ever::tendril::StrTendril;

use super::sections::TextRecord;

/// `BLOCKS` — the tags whose text is captured as one block.
const BLOCKS: &[&str] = &["h1", "h2", "h3", "p", "li", "div", "section"];

/// `HEADINGS` — the subset of `BLOCKS` that is a heading.
const HEADINGS: &[&str] = &["h1", "h2", "h3"];

/// Markup to text records, in document order.
pub fn records(markup: &str) -> Vec<TextRecord> {
    let sink = BlockSink(RefCell::new(Scanner::default()));
    let tokenizer = Tokenizer::new(sink, TokenizerOpts::default());

    let queue = BufferQueue::default();
    queue.push_back(StrTendril::from(markup));
    let _ = tokenizer.feed(&queue);
    tokenizer.end();

    // `parser.close()` on the reference side: whatever is still being captured at the end of
    // the document is a block. The tokenizer holds the sink it was started with.
    let mut scanner = tokenizer.sink.0.into_inner();
    if let Some(tag) = scanner.capture {
        scanner.flush(tag);
    }
    scanner.blocks
}

/// The reference's `Blocks` parser: a capture buffer, a tag stack, and the flushed blocks.
#[derive(Default)]
struct Scanner {
    blocks: Vec<TextRecord>,
    stack: Vec<&'static str>,
    buffer: Vec<String>,
    capture: Option<&'static str>,
}

impl Scanner {
    /// `_flush`: the captured text with every run of whitespace collapsed to one space, and
    /// kept only when something is left.
    fn flush(&mut self, tag: &str) {
        let value: String = self.buffer.concat().split_whitespace().collect::<Vec<_>>().join(" ");
        if !value.is_empty() {
            // **The depth is the tag's and not a constant** (`00338` step 4, carried by `00369` criterion 1). `HEADINGS`
            // is `h1`, `h2`, `h3`, so the digit in the tag is the markup's own statement of how deep the heading sits —
            // and a body block carries `0`, which is what every source without a depth carries.
            self.blocks.push(TextRecord { value, is_heading: is_heading(tag), level: depth_of(tag) });
        }
        self.buffer.clear();
        self.capture = None;
    }

    /// `handle_starttag`, for a tag that is not a block and therefore does nothing here.
    fn start(&mut self, name: &str) {
        let Some(block) = block_name(name) else { return };
        // Flush any in-progress capture instead of losing its text.
        if let Some(capture) = self.capture {
            self.flush(capture);
        }
        self.capture = Some(block);
        self.buffer.clear();
        self.stack.push(block);
    }

    /// `handle_endtag`.
    fn end(&mut self, name: &str) {
        if self.stack.last().is_some_and(|open| *open == name) {
            self.stack.pop();
        }
        if self.capture.is_some_and(|capture| capture == name) {
            self.flush(name);
        }
    }

    /// `handle_data`'s condition: text is kept while something is captured, or while the
    /// innermost open tag is a heading — so a heading's own text is a record even with no
    /// block open.
    fn keeps_text(&self) -> bool {
        self.capture.is_some() || self.stack.last().is_some_and(|open| is_heading(open))
    }
}

struct BlockSink(RefCell<Scanner>);

impl TokenSink for BlockSink {
    type Handle = ();

    fn process_token(&self, token: Token, _line_number: u64) -> TokenSinkResult<()> {
        let mut scanner = self.0.borrow_mut();
        match token {
            Token::TagToken(tag) => {
                // The tokenizer lower-cases tag names already, so the reference's
                // `HTMLParser` case folding needs no work here.
                // The tokenizer hands the tag's local name already lower-cased, so the
                // reference's `HTMLParser` case folding needs no work here.
                let name: &str = &tag.name;
                match tag.kind {
                    TagKind::StartTag => {
                        if name == "script" {
                            return TokenSinkResult::RawData(RawKind::ScriptData);
                        }
                        if name == "style" {
                            // `<style>` is rawtext in the HTML Standard, and `HTMLParser`
                            // puts it in CDATA mode — the same reading either side makes.
                            return TokenSinkResult::RawData(RawKind::Rawtext);
                        }
                        scanner.start(name);
                        if tag.self_closing {
                            scanner.end(name);
                        }
                    }
                    TagKind::EndTag => scanner.end(name),
                }
                TokenSinkResult::Continue
            }
            Token::CharacterTokens(text) => {
                if scanner.keeps_text() {
                    scanner.buffer.push(text.to_string());
                }
                TokenSinkResult::Continue
            }
            Token::NullCharacterToken => {
                if scanner.keeps_text() {
                    scanner.buffer.push('\u{0}'.to_string());
                }
                TokenSinkResult::Continue
            }
            // Comments, doctypes and parse errors have no handler on the reference side.
            _ => TokenSinkResult::Continue,
        }
    }
}

/// `BLOCKS` membership, kept as a `'static` name so the capture buffer can name the tag it
/// is holding without owning a string per token.
fn block_name(name: &str) -> Option<&'static str> {
    BLOCKS.iter().copied().find(|candidate| *candidate == name)
}

fn is_heading(name: &str) -> bool {
    HEADINGS.contains(&name)
}

/// **How deep a heading the markup set it at**, and `0` for a block that is not one (`00338` step 4). `HEADINGS` is
/// `h1`, `h2`, `h3`, so the digit the tag ends in *is* the depth; anything else carries `0`, which is the same value
/// every source without a markup depth carries, so one number answers both.
fn depth_of(name: &str) -> u32 {
    if !is_heading(name) {
        return 0;
    }

    // **The digits are read as a number and not counted**, which the test below caught: `h2` carries one
    // digit, so counting returned `1` for every heading and the whole leg read as flat again — the same
    // defect one step later. The run is taken in reverse to find the digits, then put back in order.
    let digits = name.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<String>();
    digits.chars().rev().collect::<String>().parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;

    /// The reference's own `_html_records`, reached the way `_python_scripts/extract_service.py`
    /// reaches the reference: `legacy/` on the path, the static method called directly. It is
    /// written to a scratch file rather than kept in `_python_scripts/`, which holds operational
    /// scripts only — and written once, because every fragment below asks the same question.
    const REFERENCE: &str = r#"
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
sys.path.insert(0, str(root / "_python_scripts"))

from processing.crunch import DataCruncher

print(json.dumps(DataCruncher._html_records(sys.argv[2]), ensure_ascii=False))
"#;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn reference_script() -> PathBuf {
        static SCRIPT: OnceLock<PathBuf> = OnceLock::new();
        SCRIPT
            .get_or_init(|| {
                let path = std::env::temp_dir().join("cruncher-00249-html-reference.py");
                std::fs::write(&path, REFERENCE).expect("the reference script writes");
                path
            })
            .clone()
    }

    /// Run one markup fragment against the reference, which is the only way to know whether
    /// the two tokenizers agree on it.
    fn reference(markup: &str) -> Vec<(String, bool)> {
        let output = std::process::Command::new(crate::interpreter::resolve(root()).expect("an interpreter"))
            .arg("-I")
            .arg(reference_script())
            .arg(root())
            .arg(markup)
            .output()
            .expect("the reference runs");
        assert!(output.status.success(), "the reference failed: {}", String::from_utf8_lossy(&output.stderr));
        serde_json::from_str(&String::from_utf8_lossy(&output.stdout)).expect("the reference answers JSON")
    }

    fn agree(markup: &str) {
        let expected: Vec<(String, bool)> = reference(markup);
        let actual: Vec<(String, bool)> =
            records(markup).into_iter().map(|record| (record.value, record.is_heading)).collect();
        assert_eq!(actual, expected, "the two readers disagree on {markup:?}");
    }

    #[test]
    fn a_paragraph_of_text_is_one_block() {
        agree("<p>SpinSmart Software http //ww Copyright.</p>");
    }

    #[test]
    fn a_heading_is_a_block_marked_as_one() {
        agree("<div><h2>Encyclopedia Britannica</h2><p>a body</p></div>");
    }

    #[test]
    fn mixed_content_keeps_only_the_blocks() {
        // The measured difference from a DOM walk: `tail` is dropped by the reference,
        // because nothing is captured once `</p>` closed the paragraph.
        agree("<div>hello <p>world</p> tail</div>");
    }

    #[test]
    fn nested_blocks_flush_the_outer_capture() {
        agree("<section><li>one</li><li>two</li></section>");
    }

    #[test]
    fn text_with_no_block_open_is_dropped() {
        agree("bare text<div>a block</div>");
    }

    #[test]
    fn a_self_closing_block_flushes_immediately() {
        agree("<div/>text after");
    }

    #[test]
    fn character_references_are_already_decoded() {
        agree("<p>spin &amp; smart &#8212; 1911</p>");
    }

    #[test]
    fn a_non_well_formed_page_still_reads() {
        // The fact that decides the parser: 324 of Volume 29's 983 spine items refuse
        // `ElementTree`, so a strict XML reader cannot carry the EPUB leg.
        let markup = "<html><body><p>unclosed & broken < div";
        assert!(!records(markup).is_empty());
    }

    #[test]
    fn script_and_style_content_is_text_and_not_markup() {
        agree("<div><style>p { color: red }</style><p>a > b</p></div>");
    }

    #[test]
    fn an_unclosed_block_is_flushed_at_the_end_of_the_document() {
        agree("<div>a block that never closes");
    }

    #[test]
    fn whitespace_runs_collapse_to_one_space() {
        agree("<p>  a   b \n c  </p>");
    }

    #[test]
    fn a_block_of_only_whitespace_is_not_a_record() {
        assert!(records("<div>   </div>").is_empty());
    }

    /// **A heading carries the depth its own tag set it at** (`00338` step 4, carried by `00369` criterion 1).
    /// `HEADINGS` is `h1`, `h2`, `h3`, so the digit the tag ends in *is* the markup's statement of how deep it
    /// sits, and a body block carries `0` — the same number every source without a markup depth carries.
    #[test]
    fn a_heading_carries_the_depth_its_own_tag_set_it_at() {
        let marked = records("<h1>Book</h1><h2>Chapter</h2><h3>Part</h3><p>a body</p>")
            .into_iter()
            .map(|record| (record.value, record.level))
            .collect::<Vec<_>>();
        assert_eq!(
            marked,
            vec![
                ("Book".to_string(), 1),
                ("Chapter".to_string(), 2),
                ("Part".to_string(), 3),
                ("a body".to_string(), 0),
            ]);
    }

    #[test]
    fn a_null_byte_is_text_rather_than_a_dropped_control_byte() {
        // The PDF engine drops C0 control bytes; the HTML leg keeps what the reference's
        // `handle_data` received.
        let blocks = records("<p>a\u{0}b</p>");
        assert_eq!(blocks.len(), 1);
        assert!(blocks[0].value.contains('\u{0}'), "the NUL survives: {:?}", blocks[0].value);
    }
}