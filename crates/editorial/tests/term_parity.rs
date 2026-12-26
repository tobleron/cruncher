//! Phase 5's editorial parity (task 00244): the deterministic parts of the pass against what
//! `editorial.py` computed on the same chunks.
//!
//! The fixture is `tests/fixtures/oracle/_editorial_expectations.json`, produced by running the Python
//! module over real archived chunks: for each, the header-stripped body, the protected terms,
//! a polished body in which every protected term was emphasised and lowercased, and the
//! restoration result. This crate recomputes all four and compares.
//!
//! The model call is not in the fixture — the LLM is behind the seam — so what is proved here
//! is the part that must not depend on it: the wrapper stripping, the term protection and the
//! deterministic restoration.
//!
//! ```bash
//! cargo test --offline -p editorial --test term_parity -- --ignored --nocapture
//! ```

use std::path::PathBuf;

use serde::Deserialize;

use editorial::{body, terms};

#[derive(Debug, Deserialize)]
struct Expectation {
    path: String,
    stripped: String,
    protected: Vec<String>,
    polished: String,
    restored: String,
    restored_terms: Vec<String>,
}

fn project_root() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
#[ignore = "reads the captured fixture"]
fn the_deterministic_pass_matches_python_on_real_chunks() {
    let root = project_root();
    let fixture = std::fs::read_to_string(root.join("tests/fixtures/oracle/_editorial_expectations.json"))
        .expect("the editorial expectations fixture is committed");
    let expectations: Vec<Expectation> = serde_json::from_str(&fixture).expect("parses");
    assert!(!expectations.is_empty(), "the fixture carries at least one chunk");

    let words = terms::english_words();
    assert!(!words.is_empty(), "the system word list is available on this machine");

    let mut compared = 0usize;
    let mut stripped_ok = 0usize;
    let mut protected_ok = 0usize;
    let mut restored_ok = 0usize;
    let mut tie_order_ok = 0usize;
    let mut restored_terms_ok = 0usize;
    let mut total_terms = 0usize;

    for expectation in &expectations {
        let chunk_path = root.join(&expectation.path);
        let content = std::fs::read_to_string(&chunk_path)
            .unwrap_or_else(|error| panic!("{}: {error}", chunk_path.display()));
        compared += 1;

        let stripped = body::strip_generated_header(&content);
        if stripped == expectation.stripped {
            stripped_ok += 1;
        } else {
            println!("  {} stripped body differs ({} vs {} chars)", expectation.path, stripped.len(), expectation.stripped.len());
        }

        // Python's set order is arbitrary; the fixture sorted it, so both sides are sorted.
        let mut protected = terms::protected_terms(&stripped, &words);
        protected.sort();
        let mut expected = expectation.protected.clone();
        expected.sort();
        total_terms += protected.len();
        if protected == expected {
            protected_ok += 1;
        } else {
            let mine: Vec<&str> = protected.iter().map(String::as_str).collect();
            let theirs: Vec<&str> = expected.iter().map(String::as_str).collect();
            let only_mine: Vec<&&str> = mine.iter().filter(|t| !theirs.contains(t)).take(8).collect();
            let only_theirs: Vec<&&str> = theirs.iter().filter(|t| !mine.contains(t)).take(8).collect();
            println!("  {} terms differ — only rebuilt {only_mine:?}, only captured {only_theirs:?}", expectation.path);
        }

        let (restored, mut restored_terms) = terms::restore_protected_terms(&stripped, &expectation.polished, &[], &words);
        // The terms the pass reports are part of the record, so they are checked too, sorted the
        // same way as the protected set — order within one restoration is not meaningful.
        restored_terms.sort();
        let mut theirs = expectation.restored_terms.clone();
        theirs.sort();
        if restored_terms == theirs {
            restored_terms_ok += 1;
        } else {
            println!("  {} restored terms differ — rebuilt {restored_terms:?}, captured {theirs:?}", expectation.path);
        }
        if restored == expectation.restored {
            restored_ok += 1;
        } else if restored_terms == theirs && restored.to_lowercase() == expectation.restored.to_lowercase() {
            // Two spellings of one term, both protected, of equal length: `sorted(terms,
            // key=len, reverse=True)` over a *set* leaves the tie to the hash seed, so the
            // Python side does not reproduce itself either (measured: PYTHONHASHSEED 0 and 42
            // restore `spinsmart`, 1 and 7 restore `SpinSmart`, same input). This port breaks
            // the tie by first appearance in the source, which is why the case differs.
            tie_order_ok += 1;
            let head = |text: &str| text[..40.min(text.len())].to_string();
            println!("  {} tie order: same terms, case differs — rebuilt {:?} / captured {:?}", expectation.path, head(&restored), head(&expectation.restored));
        } else {
            println!("  {} restoration differs", expectation.path);
            for (index, (a, b)) in restored.lines().zip(expectation.restored.lines()).enumerate() {
                if a != b {
                    println!("    line {} rebuilt:  {a:?}", index + 1);
                    println!("    line {} captured: {b:?}", index + 1);
                    break;
                }
            }
        }
    }

    println!(
        "editorial: {compared} chunks — stripped {stripped_ok}/{compared}, protected terms {protected_ok}/{compared} ({total_terms} terms), restoration {restored_ok}/{compared}, tie order {tie_order_ok}, restored terms {restored_terms_ok}/{compared}"
    );
    assert_eq!(stripped_ok, compared, "every stripped body is reproduced");
    assert_eq!(protected_ok, compared, "every protected-term set is reproduced");
    assert_eq!(restored_ok + tie_order_ok, compared, "every restoration is reproduced, or differs only in the tie the Python side leaves to its hash seed");
    assert_eq!(restored_terms_ok, compared, "every reported restoration is reproduced");
}