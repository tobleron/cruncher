// Cross-document search: the whole library for one query, ranked by the pipeline's own
// retrieval (`crates/chat::cross`, task 00244) and answered with the payload the Search
// card reads.
//
// Split out of `main.rs` (task 00233). The route is a hand-off to the pipeline's own
// retrieval code — the ranking is not re-implemented here — so it is its own reason to
// change a file, beside the archive-reading handlers that rank nothing. What is here is the
// payload: the canonical entry name, the snippet, the excerpt, the page range.
//
// It used to shell out to the venv Python (`_python_scripts/web_docs.py`'s `cross_document_search`)
// through a `-c` script; the ranking is Rust now, so the route calls it in-process and the
// interpreter is off the path for this request entirely.

use crate::library::strip_page_markers;
use crate::state::project_root;
use axum::{response::{IntoResponse, Response}, Json};
use chat::{cross_document, Ranked};
use serde_json::{json, Value};

/// The number of rows a search answers with, and the number of hits each entry contributes.
/// The Python hand-off passed 8 (`TOPN`'s default in the `-c` script it shelled out to), and
/// the payload keeps that number.
const TOP_N: usize = 8;

/// The snippet a row carries as its tooltip: the served text with its runs of whitespace
/// collapsed, cut at 240 characters.
const SNIPPET_CHARS: usize = 240;

/// The excerpt a row carries: the hit's text cut at 500 characters.
const EXCERPT_CHARS: usize = 500;

async fn search(Json(body): Json<Value>) -> Response {
    let query = body["query"].as_str().unwrap_or("").to_string();
    let root = project_root();
    // The query is answered back in the payload, so the ranking gets its own copy: the
    // closure takes it by move and the response reads it afterwards.
    let for_ranking = query.clone();
    // The ranking is synchronous file and BM25 work over every live entry, so it runs off
    // the async runtime's threads (`rust-async-patterns`: the pipeline is not async work).
    let ranked = tokio::task::spawn_blocking(move || rank(&root, &for_ranking)).await;
    match ranked {
        Ok(Ok(rows)) => Json(payload(&query, &rows)).into_response(),
        // A failure is answered the way `cross_document_search` answers one: the query, no
        // rows, and the error beside them — the Search card renders `results.error`.
        Ok(Err(error)) => Json(error_payload(&query, &error.to_string())).into_response(),
        Err(error) => Json(error_payload(&query, &error.to_string())).into_response(),
    }
}

/// Walk the live library and rank it. An error here is an entry the retrieval could not
/// read, and `cross_document_search` lets it through to the payload rather than answering
/// half a list.
fn rank(root: &std::path::Path, query: &str) -> Result<Vec<Ranked>, chat::ChatError> {
    let retriever = chat::Retriever::new(root.join("data").join("archive"));
    cross_document(&retriever, query, TOP_N)
}

fn payload(query: &str, ranked: &[Ranked]) -> Value {
    let results: Vec<Value> = ranked.iter().take(TOP_N).map(row).collect();
    // `count` is how many there were before the cut, which is what the Python side reports.
    json!({ "query": query, "results": results, "count": ranked.len() })
}

fn error_payload(query: &str, error: &str) -> Value {
    json!({ "query": query, "results": [], "count": 0, "error": error })
}

fn row(ranked: &Ranked) -> Value {
    let hit = &ranked.hit;
    json!({
        "name": ranked.name,
        "content_fingerprint": ranked.fingerprint,
        // `hit.get("document") or entry.name`: the hit names the document it was found in,
        // and the entry name stands in when it does not.
        "document": if hit.document.is_empty() { ranked.name.clone() } else { hit.document.clone() },
        "chunk": hit.file.clone(),
        "title": hit.title.clone(),
        "page_range": hit.page_range.map(|(start, end)| json!([start, end])),
        "source_range": hit.source_range.clone(),
        "score": hit.score,
        "snippet": collapsed(&strip_page_markers(&hit.content), SNIPPET_CHARS),
        "content": excerpt(&hit.content, EXCERPT_CHARS),
    })
}

/// `" ".join(text.split())[:240]`: every run of whitespace to one space, then a character
/// cut. `str.split()` drops empty runs, so the result carries no doubled space.
fn collapsed(text: &str, limit: usize) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    excerpt(&joined, limit)
}

/// `text[:limit]`, counted in characters as Python counts them.
fn excerpt(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

pub(crate) fn routes() -> axum::Router<crate::state::AppState> {
    axum::Router::new().route("/api/search", axum::routing::post(search))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_snippet_carries_one_space_per_seam_and_the_excerpt_counts_characters() {
        // Task 00186: the page separator leaves with the snippet, and the runs around it
        // collapse to the single space the row's tooltip shows.
        assert_eq!(collapsed("one page\n\n--- PAGE BREAK ---\n\n\n  next   page\n", 240), "one page --- PAGE BREAK --- next page");
        // A cut is in characters, not bytes: a multi-byte letter is one character.
        assert_eq!(excerpt("aaaééé", 4), "aaaé");
        assert_eq!(excerpt("short", 240), "short");
    }

    #[test]
    fn a_row_carries_the_entry_the_hit_was_found_in() {
        let ranked = Ranked {
            name: "Bloodlines_of_the_Illuminati_8f4f366e2eec0cb1".into(),
            fingerprint: "a-fingerprint".into(),
            hit: chat::Hit {
                document: String::new(),
                file: "chunk_002_Chapter.md".into(),
                title: "Chapter 2".into(),
                chapter: "Chapter 2".into(),
                page_range: Some((5, 16)),
                source_range: None,
                score: 4.5,
                text_score: 4.5,
                content: "The Astor family…".into(),
                full_content: String::new(),
                match_kind: chat::MatchKind::Scored,
            },
        };
        let row = row(&ranked);
        // The empty document name falls back to the entry, as `hit.get("document") or entry.name` does.
        assert_eq!(row["document"], row["name"]);
        assert_eq!(row["chunk"], "chunk_002_Chapter.md");
        assert_eq!(row["page_range"], json!([5, 16]));
        assert_eq!(row["content_fingerprint"], "a-fingerprint");
        // The four fields the Search card reads are on the row (task 00164): the name, the
        // chunk, the snippet as the tooltip, and the page range as `pp. a–b`.
        for field in ["name", "chunk", "snippet", "page_range"] {
            assert!(row.get(field).is_some(), "{field} is on the row");
        }
    }
}