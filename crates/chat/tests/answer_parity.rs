//! The answer path's parity job (task 00244, Phase 4, last half): `chat.evidence`'s payload
//! against `chat::Engine`'s.
//!
//! Both sides build one question's context — the two context paths, the evidence ladder and the
//! message assembly — and the **payload** is compared, not the answer. The model is behind both
//! sides and its prose is not reproducible run to run, so what is compared is what the model is
//! *given*: the messages (role by role, content by content), the sources (key by key, value by
//! value), the context mode, and the evidence text.
//!
//! Two entries are covered, because the two context paths are different code: an entry whose
//! generated summaries are all empty takes the **ranked raw chunks** lane, and an entry whose
//! summaries are filled takes the **complete generated summaries** lane. The model is not called
//! here — `answer_payload.py` stops at the payload — so the job runs in seconds.
//!
//! **One seam is bridged rather than compared.** Python counts `original.pdf` with PyMuPDF and
//! the Rust side has no PDF engine yet, so the test hands the engine the page count the pipeline
//! recorded in `map.yaml` (`Engine::with_page_counts`). With that figure in hand both sides build
//! the same metadata, which is what makes the message contents comparable at all.
//!
//! ```bash
//! cargo test --offline -p chat --test answer_parity -- --ignored --nocapture
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

/// An entry the library holds whose generated summaries are empty: the raw-chunk lane.
const RAW_ENTRY: &str = "David_Icke_-_Alice_In_Wonderland_And_The_Wtc_Disaster_7e80ef8e884c030a";
/// An entry whose chapter summaries are all written: the ingestion-summary lane.
const SUMMARY_ENTRY: &str = "David_Icke_-_Who_Really_Rules_The_World_6d840a3f283335f6";
/// `prepare_question_payload`'s default retrieval depth.
const TOP_N: usize = 5;

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The Python side's payload, built by `crates/chat/tests/support/answer_payload.py`.
fn python_payload(root: &Path, document: &str, question: &str) -> serde_json::Value {
    let interpreter = root.join("portable_tools/venv_data_cruncher/bin/python");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/answer_payload.py");
    let output = Command::new(&interpreter)
        .arg("-I")
        .arg(&script)
        .arg(root)
        .arg(document)
        .arg(question)
        .arg(TOP_N.to_string())
        .output()
        .unwrap_or_else(|error| panic!("the Python helper runs: {error}"));
    assert!(output.status.success(), "the Python helper failed: {}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("the helper's payload parses: {error} — {}", String::from_utf8_lossy(&output.stdout)))
}

/// The physical page counts the pipeline recorded for an entry, which is the figure the Python
/// side re-counts from `original.pdf` with PyMuPDF. Handing it over is what lets the metadata
/// dumps be compared byte for byte: the Rust side has no PDF engine of its own yet.
fn recorded_page_counts(root: &Path, document: &str) -> std::collections::HashMap<String, u32> {
    let entry = chat::ArchiveEntry::resolve(root.join("data").join("archive"), document)
        .unwrap_or_else(|error| panic!("the entry resolves: {error}"));
    let map = chat::read_map(&entry);
    let total = map
        .get("total_pdf_pages")
        .or_else(|| map.get("total_pages"))
        .and_then(|value| value.as_u64())
        .map(|value| value as u32);
    match total {
        Some(count) => std::iter::once((document.to_string(), count)).collect(),
        None => std::collections::HashMap::new(),
    }
}

/// The Rust side's payload, in the same shape.
fn rust_payload(root: &Path, document: &str, question: &str) -> serde_json::Value {
    let engine = chat::Engine::with_page_counts(root.join("data").join("archive"), recorded_page_counts(root, document));
    let prepared = engine
        .prepare_question_payload(&[document.to_string()], question, &[], TOP_N, None)
        .unwrap_or_else(|error| panic!("the payload builds: {error}"));
    serde_json::json!({
        "messages": prepared.messages.map(|messages| {
            messages.iter().map(|message| serde_json::json!({ "role": message.role, "content": message.content })).collect::<Vec<_>>()
        }),
        "context_mode": prepared.context_mode,
        "context_evidence": prepared.context_evidence,
        "sources": prepared.sources.iter().map(chat::Source::as_json).collect::<Vec<_>>(),
    })
}

/// A source with every key present, absent ones read as `null`, so the two sides can be walked
/// key by key: the Python dicts carry the keys with `None` values, and the Rust one omits them.
fn filled(source: &serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
    let mut map = source.as_object().cloned().unwrap_or_default();
    const KEYS: &[&str] = &[
        "document", "document_title", "chunk", "pages", "source_range", "title", "excerpt", "match",
        "page_range", "start_pdf_page", "end_pdf_page", "title_pdf_page", "title_printed_page",
        "start_printed_page", "end_printed_page", "summary_page_range_pdf", "summary_page_range_printed",
        "summary_available", "summary_scope", "raw_text_available", "chapter",
    ];
    for key in KEYS {
        map.entry(key.to_string()).or_insert_with(|| serde_json::Value::Null);
    }
    map
}

#[test]
#[ignore = "runs both implementations over the live archive"]
fn the_rust_payload_reproduces_the_python_one() {
    let root = project_root();
    let questions = ["What does the book argue about power?", "Give me an overview of the book"];

    for (label, entry) in [("raw-chunk lane", RAW_ENTRY), ("ingestion-summary lane", SUMMARY_ENTRY)] {
        let archive = root.join("data").join("archive").join(entry);
        if !archive.is_dir() {
            eprintln!("skipped {label}: {} is not in the archive", archive.display());
            continue;
        }
        for question in questions {
            let expected = python_payload(&root, entry, question);
            let found = rust_payload(&root, entry, question);

            // The mode is which lane ran, so it is checked first: a lane that differs makes
            // everything below it incomparable.
            assert_eq!(
                expected["context_mode"], found["context_mode"],
                "{label} / {question:?}: the context mode differs"
            );

            // The messages: the same count, the same roles, and identical content. This is the
            // claim that matters — the system prompt, the persona, the contract, the history
            // window and the evidence are what the model is given.
            let expected_messages = expected["messages"].as_array().cloned().unwrap_or_default();
            let found_messages = found["messages"].as_array().cloned().unwrap_or_default();
            assert_eq!(expected_messages.len(), found_messages.len(), "{label} / {question:?}: the message count differs");
            for (position, expected) in expected_messages.iter().enumerate() {
                let found = found_messages.get(position).expect("the same count");
                assert_eq!(expected["role"], found["role"], "{label} / {question:?}: message {position} role");
                if expected["content"].as_str() != found["content"].as_str() {
                    dump(label, position, expected["content"].as_str(), found["content"].as_str());
                }
                assert_eq!(
                    expected["content"].as_str(),
                    found["content"].as_str(),
                    "{}: message {position} ({}) content differs by {} characters",
                    label,
                    expected["role"].as_str().unwrap_or("?"),
                    difference(expected["content"].as_str(), found["content"].as_str()),
                );
            }

            // The sources: the same number, and every key of every one equal.
            let expected_sources = expected["sources"].as_array().cloned().unwrap_or_default();
            let found_sources = found["sources"].as_array().cloned().unwrap_or_default();
            assert_eq!(
                expected_sources.len(), found_sources.len(),
                "{label} / {question:?}: the source count differs"
            );
            let mut compared_fields = 0usize;
            for (position, expected) in expected_sources.iter().enumerate() {
                let found = filled(found_sources.get(position).expect("the same count"));
                for (key, value) in filled(expected) {
                    compared_fields += 1;
                    assert_eq!(
                        value, found[&key],
                        "{label} / {question:?}: source {position} · {key} differs — Python {value}, Rust {}",
                        found[&key]
                    );
                }
            }

            // The evidence text is compared by length and, when the lengths agree, byte for byte.
            let expected_evidence = expected["context_evidence"].as_str().unwrap_or("");
            let found_evidence = found["context_evidence"].as_str().unwrap_or("");
            let evidence_equal = expected_evidence == found_evidence;
            println!(
                "  {label} / {question:?}: {} messages, {} sources ({} fields), evidence {} chars{}",
                found_messages.len(),
                found_sources.len(),
                compared_fields,
                found_evidence.chars().count(),
                if evidence_equal { ", identical" } else { ", differs" },
            );
            assert!(evidence_equal, "{label} / {question:?}: the evidence text differs");
        }
    }
}

/// How far apart two pieces of text are, in characters — reported when the assertion fails.
fn difference(expected: Option<&str>, found: Option<&str>) -> usize {
    match (expected, found) {
        (Some(expected), Some(found)) => expected.chars().count().abs_diff(found.chars().count()),
        _ => usize::MAX,
    }
}

/// Write both sides of a differing message to the scratch directory, so a failure can be
/// examined rather than only counted.
fn dump(label: &str, position: usize, expected: Option<&str>, found: Option<&str>) {
    let directory = std::env::temp_dir().join("cruncher-answer-parity");
    std::fs::create_dir_all(&directory).ok();
    let slug = format!("{label}-{}", position);
    std::fs::write(directory.join(format!("{slug}-python.txt")), expected.unwrap_or("")).ok();
    std::fs::write(directory.join(format!("{slug}-rust.txt")), found.unwrap_or("")).ok();
    eprintln!("  wrote /tmp/cruncher-answer-parity/{slug}-{{python,rust}}.txt");
}
