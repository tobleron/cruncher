//! The helpers the parity jobs share (task 00244, Phase 7).
//!
//! Two things live here, both because more than one job needs them and a rule written down twice is a
//! rule that drifts:
//!
//! - `reference_python` — which interpreter the reference implementation runs on. The rule itself is
//!   `extract::interpreter::resolve`, the one the extraction stage runs the service with, so the jobs
//!   and the product agree on it rather than each naming a venv path.
//! - `compare_summaries` — the summarising jobs' comparison, so the two jobs measure the same way
//!   rather than each inventing its own folding of the clock and the endpoint's prose.
//!
//! Integration tests are separate crates, so a shared module is pulled in with `#[path]`; the helpers
//! one binary does not use are allowed rather than split across two files. `crates/summarize` pulls
//! this same file in, which is why it holds nothing crate-specific.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use serde_json::Value;

/// The repository root, from the manifest directory (a test binary's cwd is the crate).
pub fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The interpreter for the reference implementation, or `None` when this machine carries none.
///
/// The preference order lives in `crates/extract/src/interpreter.rs` — `DATA_CRUNCHER_PYTHON`, the
/// portable venv, the repository's `.venv`, then `python3` / `python` on PATH — because the product
/// resolves the same question for `_python_scripts/extract_service.py`. What is here is only the test's half
/// of it: `portable_tools/` is untracked, so a checkout of the public mirror has no venv, and a job
/// with no interpreter anywhere skips with a printed reason instead of failing at spawn (measured
/// 2026-12-14, run `49306904051`: `crates/cli/tests/chat_cli_parity.rs:25`,
/// `Os { code: 2, kind: NotFound }`, with the other five CI jobs passing).
pub fn reference_python() -> Option<PathBuf> {
    extract::interpreter::resolve(project_root())
}

pub fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Fold a run's own clock: `processed_at` in the JSON document and `**Processed:**` in the markdown
/// rendering. The two runs stamp it apart, so the lines are only comparable once it is folded.
pub fn fold_clock(text: &str) -> String {
    text.lines()
        .map(|line| {
            ["\"processed_at\":", "**Processed:**"]
                .iter()
                .find_map(|marker| {
                    line.find(*marker).map(|at| format!("{} <clock>", &line[..at + marker.len()]))
                })
                .unwrap_or_else(|| line.to_string())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn keys(value: &Value) -> Vec<String> {
    value.as_object().map(|object| object.keys().cloned().collect()).unwrap_or_default()
}

/// Two published documents, compared: the same keys in the same order, the clock and the endpoint's
/// prose folded away, and every field the driver decides equal — including the metadata both read
/// off `map.yaml` and the per-section block key for key.
pub fn compare_summaries(python: &Value, rust: &Value) {
    // `processed_at` is the run's own clock; `overall_summary` and the `summary` inside every section
    // block are the endpoint's prose, so they carry into `chapter_summaries`. Those two keys are the
    // whole of what a second run may differ on.
    let clocked = |value: &Value| {
        let mut copy = value.clone();
        if let Some(object) = copy.as_object_mut() {
            object.insert("processed_at".into(), serde_json::json!("<clock>"));
        }
        copy
    };
    let (raw, other) = (clocked(python), clocked(rust));
    assert_eq!(keys(&raw), keys(&other), "the same keys, in the same order");
    let differing: Vec<String> = keys(&raw)
        .into_iter()
        .filter(|key| raw.get(key.as_str()) != other.get(key.as_str()))
        .collect();
    assert_eq!(
        differing,
        vec!["overall_summary".to_string(), "chapter_summaries".to_string()],
        "only the endpoint's prose differs, and nothing else does"
    );
    let sections = raw["chapter_summaries"].as_array().map(Vec::len).unwrap_or_default();
    println!(
        "  summary.json: {} of {} keys equal apart from the clock; the endpoint's prose is in {} ({} section(s))",
        keys(&raw).len() - differing.len(),
        keys(&raw).len(),
        differing.len(),
        sections
    );

    // With the prose folded, the two documents are equal key for key.
    let folded = |value: &Value| {
        let mut copy = value.clone();
        let object = copy.as_object_mut().expect("a summary document is an object");
        object.insert("overall_summary".into(), serde_json::json!("<prose>"));
        if let Some(chapters) = object.get_mut("chapter_summaries").and_then(Value::as_array_mut) {
            for chapter in chapters {
                if let Some(block) = chapter.as_object_mut() {
                    block.insert("summary".into(), serde_json::json!("<prose>"));
                }
            }
        }
        copy
    };
    let (left, right) = (folded(&raw), folded(&other));
    let driver_diffs: Vec<String> = keys(&left)
        .into_iter()
        .filter(|key| left.get(key.as_str()) != right.get(key.as_str()))
        .collect();
    assert!(driver_diffs.is_empty(), "every field but the endpoint's prose agrees: {driver_diffs:?}");
    assert_eq!(left["document_metadata"], right["document_metadata"], "document_metadata");
    assert_eq!(left["chapter_map"], right["chapter_map"], "chapter_map");
    assert_eq!(left["key_topics"], right["key_topics"], "key_topics are deterministic");
    assert_eq!(left["llm"], right["llm"], "the endpoint block");

    // Inside a section block the same holds key by key: the block's own fields are the driver's, and
    // `summary` is the endpoint's.
    let blocks = |value: &Value| -> Vec<serde_json::Map<String, Value>> {
        value["chapter_summaries"]
            .as_array()
            .map(|chapters| chapters.iter().filter_map(|chapter| chapter.as_object().cloned()).collect())
            .unwrap_or_default()
    };
    let (left_blocks, right_blocks) = (blocks(&raw), blocks(&other));
    assert_eq!(left_blocks.len(), right_blocks.len(), "one block per section");
    for (position, (left, right)) in left_blocks.iter().zip(right_blocks.iter()).enumerate() {
        assert_eq!(
            left.keys().collect::<Vec<_>>(),
            right.keys().collect::<Vec<_>>(),
            "section {position}: the per-section block, key for key"
        );
        let field_diffs: Vec<&str> = left
            .keys()
            .filter(|key| left.get(key.as_str()) != right.get(key.as_str()))
            .map(String::as_str)
            .collect();
        assert_eq!(field_diffs, vec!["summary"], "section {position}: only the summary is the endpoint's own prose");
    }
    println!("  chapter_summaries: {} section(s), every field equal but `summary`", left_blocks.len());
}