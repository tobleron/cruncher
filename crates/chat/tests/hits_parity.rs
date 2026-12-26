//! Phase 4's second parity job (task 00244): the Rust retrieval against `hits.json`.
//!
//! For each of the thirteen captured books, every one of the twenty fixed questions is
//! retrieved in Rust over the live archive entry and compared with what the Python
//! pipeline recorded: **the same files, in the same order, with the same scores within a
//! stated tolerance and the same content hashes**. The content hash is over the
//! retrieval-trimmed evidence, so the comparison also covers the trim arithmetic.
//!
//! The tolerance is **1e-9 relative to the magnitude of the score** (`abs(diff) <= 1e-9 *
//! max(1.0, abs(expected))`), chosen because both sides sum the same float64 terms in the
//! same order — BM25 over the sorted query terms, then the bonuses — so the only source of
//! difference is the parse and format of the JSON round trip. What the run measured is
//! reported below the assertion, not assumed.
//!
//! ```bash
//! cargo test --offline -p chat --test hits_parity -- --ignored --nocapture
//! ```

use std::path::{Path, PathBuf};

use chat::{Request, Retriever};

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_json(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(path).expect("the file reads"))
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Relative to the magnitude of the expected score.
const SCORE_TOLERANCE: f64 = 1e-9;

fn scores_match(expected: f64, found: f64) -> bool {
    (expected - found).abs() <= SCORE_TOLERANCE * expected.abs().max(1.0)
}

#[test]
#[ignore = "runs the whole oracle against the live archive"]
fn the_rust_retrieval_reproduces_the_captured_hits() {
    let root = project_root();
    let oracle = root.join("tests/fixtures/oracle");
    let oracle_index = read_json(&oracle.join("_oracle.json"));
    let entries: Vec<String> = oracle_index["entries"]
        .as_array()
        .expect("the oracle index lists entries")
        .iter()
        .map(|entry| entry.as_str().expect("an entry name"))
        .map(str::to_string)
        .collect();
    let top_n = oracle_index["top_n"].as_u64().unwrap_or(5) as usize;

    let retriever = Retriever::new(root.join("data").join("archive"));
    let mut books = 0usize;
    let mut questions = 0usize;
    let mut compared_hits = 0usize;
    let mut files_match = 0usize;
    let mut order_match = 0usize;
    let mut scores_match_count = 0usize;
    let mut hashes_match = 0usize;
    let mut worst_score_gap = 0.0f64;
    let mut mismatching_books: Vec<String> = Vec::new();
    let mut empty_sets = 0usize;

    for entry in &entries {
        let captured = read_json(&oracle.join(entry).join("hits.json"));
        let book_questions = captured.as_array().cloned().unwrap_or_default();
        let mut book_ok = true;
        let mut book_counts = 0usize;
        let mut book_gap = 0.0f64;

        for question in &book_questions {
            let expected_results = question["results"].as_array().cloned().unwrap_or_default();
            let text = question["question"].as_str().unwrap_or_default();
            let found = retriever
                .retrieve(&Request::keyword(entry, text, top_n))
                .unwrap_or_else(|error| panic!("{entry}: {error}"));

            questions += 1;
            if found.is_empty() {
                empty_sets += 1;
            }
            book_counts += expected_results.len();
            compared_hits += expected_results.len().max(found.len());
            let same_files = expected_results.iter().map(|hit| hit["file"].as_str())
                .zip(found.iter().map(|hit| hit.file.as_str()))
                .collect::<Vec<_>>();
            let same_order = same_files.iter().all(|(expected, actual)| *expected == Some(*actual));
            let hashes_agree = expected_results
                .iter()
                .zip(found.iter())
                .all(|(expected, actual)| {
                    expected["content_sha256"].as_str() == Some(actual.content_sha256().as_str())
                });
            let scores_agree = expected_results
                .iter()
                .zip(found.iter())
                .all(|(expected, actual)| {
                    let expected_score = expected["score"].as_f64().unwrap_or_default();
                    let gap = (expected_score - actual.score).abs();
                    book_gap = book_gap.max(gap);
                    scores_match(expected_score, actual.score)
                });
            worst_score_gap = worst_score_gap.max(book_gap);

            if same_files.iter().all(|(expected, actual)| *expected == Some(*actual)) {
                files_match += 1;
            }
            if same_order {
                order_match += 1;
            }
            if hashes_agree {
                hashes_match += 1;
            }
            if scores_agree {
                scores_match_count += 1;
            }
            if !(same_order && hashes_agree && scores_agree) {
                book_ok = false;
                for (expected, actual) in expected_results.iter().zip(found.iter()) {
                    let expected_hash = expected["content_sha256"].as_str().unwrap_or("");
                    let actual_hash = actual.content_sha256();
                    if expected_hash != actual_hash {
                        println!(
                            "  ? {} / {} — recorded {} chars, found {} chars",
                            text, actual.file, expected_hash, actual_hash
                        );
                    }
                }
            }
        }

        books += 1;
        if !book_ok {
            mismatching_books.push(entry.clone());
        }
        println!(
            "{entry}: {} questions, {} hits compared, score gap {:.3e}",
            book_questions.len(), book_counts, book_gap
        );
    }

    println!(
        "\ntotals: {books} books, {questions} questions, {compared_hits} hit slots \
         — files {} , order {}, scores {} , hashes {} of {questions}; \
         worst score gap {:.6e}; empty result sets {empty_sets}",
        files_match, order_match, scores_match_count, hashes_match, worst_score_gap
    );
    if !mismatching_books.is_empty() {
        println!("books with a difference: {mismatching_books:?}");
    }

    assert_eq!(mismatching_books, Vec::<String>::new(), "every book reproduces");
}