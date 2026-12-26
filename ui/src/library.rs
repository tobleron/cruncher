// The archive as the UI sees it: the list of live entries, and one entry opened into
// the chat up to a measured budget (tasks 00178, 00186, 00193).
//
// Split out of `main.rs` (task 00233). Reading the archive is the only handler family
// that turns files on disk into a payload, so the budgets, the reader-facing name and
// the page separator all live together — and their tests beside them.

// The artefact's name is `crate::keypoints`' and not repeated here, because the list has to ask the
// same question the set route answers (`has_keypoints`).
use crate::keypoints::KEYPOINTS_FILE;
use crate::state::{project_root, AppState};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use std::path::PathBuf;

/// A path segment naming one archive entry: not empty, not the parent, and carrying no
/// separator, so it cannot escape `data/archive/`. Task 00245 put the same guard on a second
/// route, which is why it is one function with a test rather than two inline checks.
pub(crate) fn safe_entry_name(name: &str) -> bool {
    !name.is_empty() && name != ".." && !name.contains('/') && !name.contains('\\')
}

/// How many section summaries an entry's `summaries/summary.json` really carries (recurring
/// `00006`). **The file existing is not the test.**
///
/// `_python_scripts/summarizing/summarize.py` publishes a pair on every run — including one whose sections
/// all failed, marked `complete: false`, `Status: Partial` and
/// `overall_summary_status: "no section summaries available"`. Measured 2026-12-13: all four of
/// Alice in Wonderland's sections timed out at 300 s under four concurrent runs on one endpoint, and
/// the pair it published is a `Status: Partial` header and a list of key-topic words, with no prose.
/// A reader that took the file's presence for "summarised" hid the trigger that would retry the book
/// and then opened that stub as the whole book, labelled `source: "summaries"`. Both readers below go
/// through this one predicate, so a failed run reads as "no summaries" everywhere at once.
/// **The directory an entry's chunks are read from** (task `00336`, leg C).
///
/// The derived copy is what the reader's decision 4 puts the app on — *"the chat reads the derived markdown"* —
/// so the app reads `chunks_md/*.md`, the markdown deduced from the canonical edition, and `chunks_adoc/*.adoc` is the
/// reader's own view. The canonical directory is read when an entry carries **no** derived copy, because the
/// **14** live entries on this machine were carried before the migration and hold `chunks_adoc/*.md` alone: reading
/// `chunks_md/` alone reported *"no chunks for this entry"* over an entry with **363** on disk. One function, because
/// four readers were carrying the same literal.
pub(super) fn chunk_dir(entry: &std::path::Path) -> &'static str {
    if entry.join("chunks_md").is_dir() { "chunks_md" } else { "chunks_adoc" }
}

fn summary_section_count(json_text: &str) -> usize {
    let parsed: serde_json::Value = match serde_json::from_str(json_text) {
        Ok(value) => value,
        Err(_) => return 0,
    };
    parsed
        .get("completed_sections")
        .and_then(|v| v.as_u64())
        // Older payloads carry no counter; the array is the same fact in another shape.
        .or_else(|| {
            parsed
                .get("chapter_summaries")
                .and_then(|v| v.as_array())
                .map(|a| a.len() as u64)
        })
        .unwrap_or(0) as usize
}

/// The same, read from the entry. An absent or unreadable payload counts as zero.
// `std::path::Path` is qualified because axum's extractor already imports a type of that name.
fn summary_sections(entry_dir: &std::path::Path) -> usize {
    std::fs::read_to_string(entry_dir.join("summaries").join("summary.json"))
        .map(|text| summary_section_count(&text))
        .unwrap_or(0)
}

/// Live archive entries: name, chunk count, summary flag, checksum. Skips the
/// `_`-prefixed special directories (same skip-set as the Python side).
async fn library(State(_state): State<AppState>) -> Response {
    let archive = project_root().join("data").join("archive");
    let mut entries = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&archive) {
        let mut dirs: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.is_dir() && !p.file_name().unwrap_or_default().to_string_lossy().starts_with('_')
            })
            .collect();
        dirs.sort();
        for dir in dirs {
            let name = dir.file_name().unwrap_or_default().to_string_lossy().to_string();
            let chunks = std::fs::read_dir(dir.join(chunk_dir(&dir))).map(|rd| rd.count()).unwrap_or(0);
            let has_summary = summary_sections(&dir) > 0;
            let cksum = std::fs::read_to_string(dir.join("cksum"))
                .ok()
                .and_then(|s| s.split_whitespace().next().map(String::from))
                .unwrap_or_default();
            // Task 00294: whether the entry carries a keypoint set, so the card can put the subjects
            // trigger on the rows that have them and not on every row — the same shape the summary badge
            // uses. The artefact is rebuildable, so an entry without one is normal and not an error.
            let has_keypoints = dir.join(KEYPOINTS_FILE).is_file();
            entries.push(json!({
                "name": name,
                "chunks": chunks,
                "has_summary": has_summary,
                "has_keypoints": has_keypoints,
                "cksum": cksum,
            }));
        }
    }
    Json(json!({ "entries": entries })).into_response()
}

/// How much of an entry's chunk text one open may carry, and how many of its headings the
/// contents list shows (task 00178). Both are measured against the archive, not chosen.
///
/// The archive's median entry is **0.87 MB** of chunks and the largest is **10.1 MB** across
/// 1 005 files, and a median chunk is **9 KB** (range 173 B – 293 KB) — so a whole book cannot be
/// handed to the chat in one turn, and a body budget alone would open one to a handful of chunks with
/// no sign of what the rest holds. The contents list is therefore always carried, so every
/// open shows the book's shape, and the text budget carries the front of it.
///
/// Re-measured 2026-12-13 against the **13** live entries (`4 166` chunks between them); the figures
/// before that date — 8.4 MB median, 979 files, 5 KB median chunk — described a 45-entry library that
/// `00191`'s cleanup removed and the oracle run of `00244` replaced. The conclusion did not move: the
/// largest entry is still an order of magnitude over the budget, only now it is an EPUB volume.
/// **Shared with `crate::keypoints`**, so a subject opens on the same budget a book does: two budgets
/// would let one route cut a book shorter than the other for no reason the reader could see (task `00294`).
pub(crate) const DOCUMENT_TEXT_BUDGET: usize = 60_000;
const DOCUMENT_CONTENTS_CAP: usize = 200;

/// The pipeline's own page separator, and the one place it is taken out of text the **chat** is
/// served (task 00186 — reader: *"Why do I see PAGE BREAK in chat window?"*).
///
/// It is not a regression from the chrome work: the marker is older than the UI, written into the chunk
/// markdown by `_python_scripts/chunking/toc_chunker.py:532`, `_python_scripts/processing/crunch.py:1350` and
/// `_python_scripts/processing/pdf_to_markdown.py:138`. What is recent is that chunk *text* now reaches the
/// chat window — task 00178 puts an opened book into an assistant turn.
///
/// **Dropped at the source, not rendered.** `marked` reads `--- PAGE BREAK ---` as a paragraph, not a
/// thematic break (those are `---`, `***`, `___`), so the dashes and the words both reached the screen.
/// Rewriting it to a bare `---` would render an `<hr>`, and `blockify()` gives every non-`space` token a
/// block — so a book opening of 58 KB carrying **26 – 27** markers (measured on three live entries) would
/// grow 26 – 27 checkmarks for rules that carry no information, against §3.
///
/// **The archive keeps it.** In `data/archive/*/chunks_adoc/*.md` the marker is load-bearing: **1 890** of them
/// across the 13 live entries (measured 2026-12-13; the 4 317 across 45 entries was the pre-cleanup
/// library), and a reader of the markdown needs to know where one source page ended. This
/// function runs on the way out, never on the way in.
///
/// Mirrored in `_python_scripts/web_docs.py` (`strip_page_markers`) so the Search card's snippet — the other
/// place chunk text reaches the screen — takes the same decision.
const PAGE_MARKER: &str = "--- PAGE BREAK ---";

pub(crate) fn strip_page_markers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    // The removal leaves runs of blank lines where a page ended; a run is collapsed to the single
    // break markdown already reads as a paragraph seam.
    let mut blanks = 0usize;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == PAGE_MARKER {
            continue;
        }
        if trimmed.is_empty() {
            blanks += 1;
            if blanks > 1 {
                continue;
            }
        } else {
            blanks = 0;
        }
        // Only trailing whitespace is cut: leading indentation is content inside a list or a
        // fenced block, and the marker removal is not a reason to re-indent the book.
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

/// `David_Icke_-_Alice_In_Wonderland_..._b1a9ed3dbc9b03d2_forced_20261129012854761995` reads to
/// the reader as `David Icke — Alice In Wonderland …`: the reprocess stamp and the checksum are
/// bookkeeping, and `_-_` is an em dash written out so the directory name stays portable.
pub(crate) fn display_name(name: &str) -> String {
    let mut parts: Vec<&str> = name.split('_').collect();
    while let Some(last) = parts.last() {
        let bare = last.strip_prefix("forced_").unwrap_or(last);
        // a reprocess stamp is a 17-digit epoch; a short digit run is content —
        // "… Volume 29" must survive, so only a long one is taken off
        let is_stamp = bare.len() >= 10 && bare.chars().all(|c| c.is_ascii_digit());
        let is_hash = last.len() == 16 && last.chars().all(|c| c.is_ascii_hexdigit());
        if *last == "forced" || is_stamp || is_hash {
            parts.pop();
        } else {
            break;
        }
    }
    // A separator that *is* a dash or an ellipsis arrives as its own word once the name is split
    // on `_` — `David_Icke_-_Alice` splits into ["David", "Icke", "-", "Alice"] — so the two
    // replacements below never matched and the reader got `David Icke - Alice In Wonderland ...`.
    // Found by the test written for task 00186: the doc comment above promises the em dash and the
    // ellipsis, and the code delivered hyphens and dots. Each punctuation segment is rewritten here,
    // where the split has already happened, instead of patched back onto the joined string.
    let words: Vec<String> = parts
        .iter()
        .map(|p| match *p {
            "-" => "—".to_string(),
            "..." | ".." => "…".to_string(),
            other => other.to_string(),
        })
        .collect();
    words.join(" ").split_whitespace().collect::<Vec<&str>>().join(" ")
}

/// One archive entry, opened into the chat: its contents list, then its chunk text up to
/// `DOCUMENT_TEXT_BUDGET`. Returns
/// `{ name, source, chunks, contents, contentsTruncated, loaded, truncated, text }`.
///
/// The chunks are the one payload **every** live entry has — measured 2026-12-13, **0 of 13**
/// entries carry a `summaries/` directory (the 3 of 45 was the pre-cleanup library, and `00215` is the
/// task that puts summaries back) — so there is a single code path and no
/// per-entry branching in the UI. `text.len()` is bytes, not characters, which is the
/// conservative reading for multi-byte text.
async fn document(Path(name): Path<String>) -> Response {
    let archive = project_root().join("data").join("archive");
    if !safe_entry_name(&name) {
        return (StatusCode::BAD_REQUEST, "bad entry name").into_response();
    }
    let entry_dir = archive.join(&name);
    let chunks_dir = entry_dir.join(chunk_dir(&entry_dir));
    let mut files: Vec<PathBuf> = match std::fs::read_dir(&chunks_dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().map(|e| e == "md").unwrap_or(false))
            .collect(),
        Err(_) => Vec::new(),
    };
    if files.is_empty() {
        return (StatusCode::NOT_FOUND, "no chunks for this entry").into_response();
    }
    files.sort();

    // `chunk_001_Alice In Wonderland And The World Trade Center Disaster.md` reads to the
    // reader as `Alice In Wonderland And The World Trade Center Disaster`: the `chunk` word and
    // the numeric prefix order the files and the extension says nothing, so neither is shown.
    let titles: Vec<String> = files
        .iter()
        .map(|p| {
            let stem = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let labelled = stem
                .split('_')
                .skip_while(|part| {
                    *part == "chunk" || (!part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
                })
                .collect::<Vec<_>>()
                .join(" ");
            // `_` stands for a space in a directory name, so a doubled separator leaves a
            // doubled space; the contents list reads better without it
            let collapsed: Vec<&str> = labelled.split_whitespace().collect();
            if collapsed.is_empty() { stem } else { collapsed.join(" ") }
        })
        .collect();

    let contents: Vec<String> = titles.iter().take(DOCUMENT_CONTENTS_CAP).cloned().collect();

    // Task 00193: opening a book happens at the level of its content
    // summaries, the way the pipeline works — `summaries/summary.md` is the
    // payload when the entry has one (measured 2026-12-13: a 24-chapter
    // book's summary.md is ~27 KB against the 60,000 budget, where its
    // chunk text is ~133 KB and truncates mid-book; summary.json carries
    // the same prose plus duplicated map metadata, so .md stays the
    // payload). Without summaries the chunk text below is the explicit
    // fallback. Either way the contents list is always carried, so an
    // open shows the book's shape even when the text budget cuts it short.
    let entry_dir = archive.join(&name);
    // Gated on the same predicate as the list: a run whose sections all failed publishes a pair, so
    // the file being there is not enough — the open has to fall through to the chunk text.
    let summary_md = entry_dir.join("summaries").join("summary.md");
    if summary_sections(&entry_dir) > 0 {
        if let Ok(md) = std::fs::read_to_string(&summary_md) {
            let mut text = format!("# {}\n\n{}", display_name(&name), strip_page_markers(&md).trim());
            if text.len() > DOCUMENT_TEXT_BUDGET {
                let mut cut = DOCUMENT_TEXT_BUDGET;
                while !text.is_char_boundary(cut) {
                    cut -= 1;
                }
                text.truncate(cut);
                text.push_str("\n\n… (the summary continues in the archive; ask about a chapter for its pages.)");
            }
            return Json(json!({
                "name": name,
                "title": display_name(&name),
                "source": "summaries",
                "chunks": files.len(),
                "contents": contents,
                "contentsTruncated": titles.len() > contents.len(),
                "loaded": 0,
                "truncated": text.len() > DOCUMENT_TEXT_BUDGET,
                "text": text,
            }))
            .into_response();
        }
    }

    // The contents list is always carried, so an open shows the book's shape even when the
    // text budget cuts it short — otherwise a 979-chunk volume opens with two chunks and no
    // sign of what the other 977 hold.
    let mut text = format!("# {}\n\n## Contents\n\n", display_name(&name));
    for (i, t) in contents.iter().enumerate() {
        text.push_str(&format!("{}. {}\n", i + 1, t));
    }
    if titles.len() > contents.len() {
        text.push_str(&format!("\n… and {} more.\n", titles.len() - contents.len()));
    }

    let mut loaded = 0usize;
    for (i, path) in files.iter().enumerate() {
        if text.len() >= DOCUMENT_TEXT_BUDGET {
            break;
        }
        let Ok(body) = std::fs::read_to_string(path) else { continue };
        // Task 00186: the page separator is the pipeline's furniture, so it is taken out on the
        // way to the chat. The archive keeps it.
        let body = strip_page_markers(&body);
        let block = format!("\n\n## {}\n\n{}\n", titles[i], body);
        // stop before the budget is overrun, but never return an empty opening
        if text.len() + block.len() > DOCUMENT_TEXT_BUDGET && loaded > 0 {
            break;
        }
        text.push_str(&block);
        loaded += 1;
    }

    Json(json!({
        "name": name,
        "title": display_name(&name),
        "source": "chunks",
        "chunks": files.len(),
        "contents": contents,
        "contentsTruncated": titles.len() > contents.len(),
        "loaded": loaded,
        "truncated": loaded < files.len(),
        "text": text,
    }))
    .into_response()
}

/// The `/api/library` group. Both POST sides belong to the job runner — the upload
/// (`crate::jobs::upload`) and the summarising run (`crate::jobs::summarise`) — so the
/// caller hands both in and the library owns the two routes it answers itself.
pub(crate) fn routes(
    upload: axum::routing::MethodRouter<AppState>,
    summarise: axum::routing::MethodRouter<AppState>,
) -> axum::Router<AppState> {
    // `{name}` is registered after the static `jobs` segment so the job route still wins
    axum::Router::new()
        .route("/api/library", axum::routing::get(library).post(upload))
        .route("/api/library/{name}", axum::routing::get(document))
        // Task 00245: a book already archived can be summarised without re-uploading it.
        .route("/api/library/{name}/summarise", summarise)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Task 00245: one guard, two routes. An entry name is a path segment, so anything
    // that carries a separator or names the parent is rejected before it reaches disk.
    #[test]
    fn an_entry_name_cannot_escape_the_archive() {
        assert!(safe_entry_name("David_Icke_-_Bloodlines_of_the_Illuminati_8f4f366e2eec0cb1"));
        assert!(!safe_entry_name(""));
        assert!(!safe_entry_name(".."));
        assert!(!safe_entry_name("../_templates"));
        assert!(!safe_entry_name("a/b"));
        assert!(!safe_entry_name("a\\b"));
    }

    // Recurring `00006`: the pair a fully-failed run publishes has to read as "no summaries". Both
    // shapes are the real payloads measured on 2026-12-13 — Alice's four sections all timed out,
    // the other two entries came back `complete: true`.
    #[test]
    fn a_run_whose_sections_all_failed_is_not_a_summary() {
        let failed = r#"{"complete": false, "completed_sections": 0, "chapter_summaries": [],
                         "overall_summary_status": "no section summaries available"}"#;
        let done = r#"{"complete": true, "completed_sections": 24, "chapter_summaries": [{"a": 1}]}"#;
        let legacy = r#"{"chapter_summaries": [{"a": 1}, {"b": 2}]}"#;
        assert_eq!(summary_section_count(failed), 0);
        assert_eq!(summary_section_count(done), 24);
        assert_eq!(summary_section_count(legacy), 2);
        assert_eq!(summary_section_count("not json"), 0);
        assert_eq!(summary_section_count("{}"), 0);
    }

    // Task 00186: the marker is the pipeline's furniture and leaves with it; the page seam
    // stays as the single blank line markdown already reads as a paragraph break.
    #[test]
    fn page_markers_leave_the_served_text() {
        let served = strip_page_markers("one page\n\n--- PAGE BREAK ---\n\nnext page\n");
        assert_eq!(served, "one page\n\nnext page\n");
        assert!(!served.contains("PAGE BREAK"));
    }

    #[test]
    fn a_run_of_seams_collapses_to_one_break() {
        let served = strip_page_markers("a\n\n\n--- PAGE BREAK ---\n\n\n\nb\n");
        assert_eq!(served, "a\n\nb\n");
    }

    #[test]
    fn indentation_survives_the_removal() {
        // Leading whitespace is content inside a list or a fenced block.
        let served = strip_page_markers("- item\n\n--- PAGE BREAK ---\n\n  indented\n");
        assert_eq!(served, "- item\n\n  indented\n");
    }

    #[test]
    fn text_without_the_marker_is_untouched() {
        let served = strip_page_markers("# Title\n\n## Contents\n\n1. First\n");
        assert_eq!(served, "# Title\n\n## Contents\n\n1. First\n");
    }

    // Task 00178: the display name is bookkeeping stripped from a directory name.
    #[test]
    fn display_names_carry_the_book_and_lose_the_stamp() {
        assert_eq!(
            display_name("David_Icke_-_Alice_In_Wonderland_..._b1a9ed3dbc9b03d2_forced_20261129012854761995"),
            "David Icke — Alice In Wonderland …"
        );
        assert_eq!(display_name("ocr_test"), "ocr test");
    }
}