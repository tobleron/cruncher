// One entry's keypoint set as the UI sees it, and what one subject opens (task `00294`, step 3).
//
// The set is an artefact the pipeline wrote — `crunch --keypoints-entry NAME` puts `keypoints.json`
// beside the chunks — so this module reads it and nothing else generates. **It is a rebuildable file**
// (`archive::REBUILDABLE_ARCHIVE_FILES`), which is why an entry without one is a *404 and not a
// failure*: a clone that has not run the leg yet simply has no subjects to list.
//
// Split out of `library.rs` on the same rule that split it out of `main.rs`: the set is a second
// concern, and `library.rs` already carries the list, the open and the reader-facing name.

use crate::library::{chunk_dir, display_name, safe_entry_name, DOCUMENT_TEXT_BUDGET};
use crate::state::{project_root, AppState};
use axum::{
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// **The name the pipeline gives the artefact.** Mirrored, not shared, because the alternative is a
/// dependency on the whole `archive` crate — `xz2`, `sha2`, `tar` — for one string; the same stance
/// `library.rs` takes with `strip_page_markers` against `_python_scripts/web_docs.py`.
pub(crate) const KEYPOINTS_FILE: &str = "keypoints.json";

/// **One subject, as the artefact carries it.** The field names are the artefact's own, in the
/// camelCase the CLI writes, so the record needs no renaming layer.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Keypoint {
    title: String,
    #[serde(default)]
    start_page: Option<u32>,
    #[serde(default)]
    end_page: Option<u32>,
    /// The chapter the subject was read from — the entry's own title, attributed by the page it
    /// starts on. It is what the open resolves the book's text with.
    #[serde(default)]
    chapter: String,
    /// Whether the subject's pages land inside the book. Carried so the card can show it.
    #[serde(default)]
    resolves: bool,
}

/// **The whole artefact**: the set and the measurement of it.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
/// **The set's own count is not carried**, because the rows are: `count` in the artefact is
/// `keypoints.len()` and the card shows the length of what it lists, so a second field would be a second
/// answer to one question.
struct Set {
    #[serde(default)]
    in_target: bool,
    #[serde(default)]
    target: Option<Target>,
    #[serde(default)]
    traceable: usize,
    #[serde(default)]
    unplaced: usize,
    #[serde(default)]
    keypoints: Vec<Keypoint>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Target {
    min: u32,
    max: u32,
}

/// **The set an entry carries**, read from disk. `None` where there is no artefact and `None` where the
/// artefact does not parse — both read as "no subjects", because a half-read set is not a set.
fn load(name: &str) -> Option<Set> {
    let path = project_root().join("data").join("archive").join(name).join(KEYPOINTS_FILE);
    Set::parse(&std::fs::read_to_string(path).ok()?)
}

impl Set {
    /// **A set with no rows is no set**, so both routes read an empty artefact the same way — a 404 —
    /// rather than one listing nothing and the other opening nothing.
    fn parse(text: &str) -> Option<Set> {
        serde_json::from_str::<Set>(text).ok().filter(|set| !set.keypoints.is_empty())
    }
}

/// `GET /api/library/{name}/keypoints` — the set, and the measurement of it.
async fn subjects(Path(name): Path<String>) -> Response {
    if !safe_entry_name(&name) {
        return (StatusCode::BAD_REQUEST, "bad entry name").into_response();
    }
    let Some(set) = load(&name) else {
        return (StatusCode::NOT_FOUND, "no keypoint set for this entry").into_response();
    };

    Json(json!({
        "name": name,
        "title": display_name(&name),
        "count": set.keypoints.len(),
        "inTarget": set.in_target,
        "target": set.target.unwrap_or(Target { min: 0, max: 0 }),
        "traceable": set.traceable,
        "unplaced": set.unplaced,
        "keypoints": set.keypoints.iter().map(subject_row).collect::<Vec<_>>(),
    }))
    .into_response()
}

/// **One subject as the card shows it** — its pages as a pair the frontend can render as `pp. a–b`, and
/// `null` for a subject the endpoint did not place, which is `chunk::keypoints`'s own reading: the page
/// is counted apart rather than repaired.
fn subject_row(keypoint: &Keypoint) -> Value {
    json!({
        "title": keypoint.title,
        "pages": match keypoint.start_page {
            Some(start) => json!([start, keypoint.end_page]),
            None => Value::Null,
        },
        "chapter": keypoint.chapter,
        "resolves": keypoint.resolves,
    })
}

/// `GET /api/library/{name}/keypoints/{index}` — the book opened at one subject.
///
/// **The open lands on the chapter the subject was read from**, and carries the subject's own page range
/// in the heading. That is the archive's granularity and not a shortcut: a chunk is the whole outline
/// entry and no chunk is split at ingest (`AGENTS.md` → *Chunking Strategy*), so there is no page-level
/// slice of the book to serve. A chapter is what holds those pages.
async fn subject(Path(name): Path<String>, Path(index): Path<usize>) -> Response {
    if !safe_entry_name(&name) {
        return (StatusCode::BAD_REQUEST, "bad entry name").into_response();
    }
    let Some(set) = load(&name) else {
        return (StatusCode::NOT_FOUND, "no keypoint set for this entry").into_response();
    };
    let Some(keypoint) = set.keypoints.get(index) else {
        return (StatusCode::NOT_FOUND, "no such keypoint").into_response();
    };

    let entry_dir = project_root().join("data").join("archive").join(&name);

    Json(opened(&name, keypoint, &chapter_files(&entry_dir, &keypoint.chapter))).into_response()
}

/// **The chunk files one subject opens**, in the order the book prints them, and whether they are the
/// chapter's alone.
///
/// Matched on the chapter title and not on a page: the file names carry the chapter (`chunks_md/` names are
/// `<chapter> _ <subheading>`), the map entry title is printed in capitals and the file's is not, so the
/// comparison is case-folded and whitespace-collapsed. **A chapter that matches nothing serves the whole
/// entry** rather than an empty open, because a subject the reader picked has to open something — and
/// `scoped` says which of the two happened.
fn chapter_files(entry_dir: &std::path::Path, chapter: &str) -> Chapter {
    let directory = entry_dir.join(chunk_dir(entry_dir));
    let mut files: Vec<std::path::PathBuf> = match std::fs::read_dir(&directory) {
        Ok(rd) => rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().map(|e| e == "md").unwrap_or(false))
            .collect(),
        Err(_) => Vec::new(),
    };
    files.sort();

    let matched: Vec<std::path::PathBuf> = if chapter.trim().is_empty() {
        Vec::new()
    } else {
        files
            .iter()
            .filter(|path| {
                let stem = path.file_stem().unwrap_or_default().to_string_lossy();
                same_chapter(&chapter_of(&stem), chapter)
            })
            .cloned()
            .collect()
    };

    // **The whole entry when nothing matches**, so the open is never empty.
    if matched.is_empty() {
        Chapter { files, scoped: false }
    } else {
        Chapter { files: matched, scoped: true }
    }
}

/// **What one subject opens**: the files, and whether they are the chapter's alone.
struct Chapter {
    files: Vec<std::path::PathBuf>,
    scoped: bool,
}

/// **The chapter a chunk file's name carries** — what precedes the ` _ ` that joins a chapter to a
/// subheading, with the ordering prefix gone. `00002_General Concepts _ GENERAL CONCEPTS` reads to
/// `General Concepts`; `00000_Front matter` reads to `Front matter`.
fn chapter_of(stem: &str) -> String {
    // **The first ` _ ` is the only join**, measured over the whole archive rather than assumed: of
    // **1 389** `chunks_md/` names, **1 234** carry one ` _ ` and **155** carry none, and **no name carries two**
    // (the `chunks_adoc/*.adoc` names carry none at all, 133 of 133). So cutting at the first is unambiguous,
    // and a name with no join already carries the chapter alone.
    let (chapter, _subheading) = stem.split_once(" _ ").unwrap_or((stem, ""));

    // The ordering prefix is not content — `chunk::paged_name` writes `<5-digit index>_<title>` — so it is
    // dropped before the left side is read.
    // The first segment that is not the ordering prefix — `chunk`, the digits — is the chapter.
    chapter
        .split('_')
        .find(|part| {
            let part = part.trim();
            part != "chunk" && (part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()))
        })
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// **The same chapter, written two ways.** The map prints `GENERAL CONCEPTS` and the file is named
/// `General Concepts`, so the comparison folds case and collapses whitespace and leaves punctuation
/// alone — a hyphen is content in a title.
fn same_chapter(left: &str, right: &str) -> bool {
    let folded = |text: &str| text.to_lowercase().split_whitespace().collect::<Vec<&str>>().join(" ");
    let (a, b) = (folded(left), folded(right));
    !a.is_empty() && a == b
}

/// **The payload one subject opens**, in the shape `library::document` already answers with, so the
/// frontend has one open path and not two.
fn opened(name: &str, keypoint: &Keypoint, chapter: &Chapter) -> Value {
    let heading = match keypoint.start_page {
        Some(start) => match keypoint.end_page {
            Some(end) if end > start => format!("{} (pp. {}–{})", keypoint.title, start, end),
            _ => format!("{} (p. {})", keypoint.title, start),
        },
        None => keypoint.title.clone(),
    };

    let mut text = format!("# {}\n\n## {}\n", display_name(name), heading);
    if !keypoint.chapter.trim().is_empty() {
        text.push_str(&format!("\nFrom {}.\n", keypoint.chapter));
    }

    let mut loaded = 0usize;
    for path in &chapter.files {
        if text.len() >= DOCUMENT_TEXT_BUDGET {
            break;
        }
        let Ok(body) = std::fs::read_to_string(path) else { continue };
        let block = format!("\n\n{}\n", crate::library::strip_page_markers(&body));
        // Stop before the budget is overrun, but never serve an empty subject.
        if text.len() + block.len() > DOCUMENT_TEXT_BUDGET && loaded > 0 {
            break;
        }
        text.push_str(&block);
        loaded += 1;
    }

    json!({
        "name": name,
        "title": display_name(name),
        "source": "keypoints",
        "subject": keypoint.title,
        "pages": match keypoint.start_page {
            Some(start) => json!([start, keypoint.end_page]),
            None => Value::Null,
        },
        "chapter": keypoint.chapter,
        "scoped": chapter.scoped,
        "chunks": chapter.files.len(),
        "loaded": loaded,
        "truncated": loaded < chapter.files.len(),
        "text": text,
    })
}

/// The `/api/library/{name}/keypoints` group. Registered beside the library's own routes in `main.rs`.
pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/library/{name}/keypoints", axum::routing::get(subjects))
        .route("/api/library/{name}/keypoints/{index}", axum::routing::get(subject))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Task 00294: the set is read as the pipeline wrote it, and the card's rows are the artefact's rows.
    #[test]
    fn a_set_is_read_with_its_pages_and_its_measurement() {
        let set = Set::parse(
            r#"{"count": 2, "inTarget": true, "target": {"min": 50, "max": 100}, "traceable": 2,
                 "keypoints": [
                   {"title": "Static friction", "startPage": 63, "endPage": 75, "chapter": "LAWS OF MOTION", "resolves": true},
                   {"title": "Density", "startPage": null, "endPage": null, "chapter": "", "resolves": false}
                 ]}"#,
        )
        .expect("the artefact parses");

        assert_eq!(set.keypoints.len(), 2);
        assert!(set.in_target);
        assert_eq!(set.target.map(|t| t.max), Some(100));

        let placed = subject_row(&set.keypoints[0]);
        assert_eq!(placed["pages"], json!([63, 75]));
        assert_eq!(placed["chapter"], "LAWS OF MOTION");

        // `chunk::keypoints` counts an unplaced subject apart rather than repairing it, and the card
        // carries that: the pages are null, not a made-up page.
        let bare = subject_row(&set.keypoints[1]);
        assert_eq!(bare["pages"], Value::Null);
    }

    // A clone that has not run the leg has no artefact; `Set::parse` on nothing is `None`, which is the
    // 404 the handler answers with.
    #[test]
    fn an_absent_or_unreadable_set_is_no_set() {
        assert!(Set::parse("").is_none());
        assert!(Set::parse("not json").is_none());
        assert!(Set::parse("{}").is_none(), "an empty object is not a set of subjects");
    }

    // The chapter is matched on the title and not on an index, because the artefact names the chapter and
    // the file names carry it.
    #[test]
    fn the_same_chapter_is_found_under_two_writings() {
        assert!(same_chapter("GENERAL CONCEPTS", "General Concepts"));
        assert!(same_chapter("  LAWS   OF MOTION ", "Laws of Motion"));
        assert!(!same_chapter("GENERAL CONCEPTS", "FRAME OF REFERENCE"));
        assert!(!same_chapter("", "General Concepts"), "an empty chapter matches nothing");
    }

    #[test]
    fn a_file_name_reads_to_the_chapter_it_carries() {
        assert_eq!(chapter_of("00002_General Concepts _ GENERAL CONCEPTS"), "General Concepts");
        assert_eq!(chapter_of("00000_Front matter"), "Front matter");
        assert_eq!(chapter_of("chunk_007_Torque"), "Torque");
        assert_eq!(chapter_of("00030_Light"), "Light");
        // A real name from the archive (`crates/chunk/src/defects.rs` cites it), so the cut is on the join
        // and not on a title's own spaces.
        assert_eq!(
            chapter_of("00328_Electromagnetism_ The Unified Force Field"),
            "Electromagnetism"
        );
    }

    // The heading names the subject and its pages, and a subject with no pages keeps its title alone.
    #[test]
    fn a_subject_opens_under_its_own_pages() {
        let placed = Keypoint {
            title: "Static friction".into(),
            start_page: Some(63),
            end_page: Some(75),
            chapter: "Laws of Motion".into(),
            resolves: true,
        };
        let bare = Keypoint {
            title: "Density".into(),
            start_page: None,
            end_page: None,
            chapter: String::new(),
            resolves: false,
        };

        let none = || Chapter { files: Vec::new(), scoped: false };
        let opened_placed = opened("a_book_0123456789abcdef", &placed, &none());
        assert_eq!(opened_placed["source"], "keypoints");
        assert_eq!(opened_placed["subject"], "Static friction");
        assert_eq!(opened_placed["pages"], json!([63, 75]));
        let text = opened_placed["text"].as_str().expect("the text is served");
        assert!(text.contains("Static friction (pp. 63–75)"), "got {}", text);
        assert!(text.contains("From Laws of Motion"), "the chapter is named: {}", text);

        let opened_bare = opened("a_book_0123456789abcdef", &bare, &none());
        assert_eq!(opened_bare["pages"], Value::Null);
        let bare_text = opened_bare["text"].as_str().expect("the text is served");
        assert!(bare_text.contains("## Density\n"), "got {}", bare_text);
        assert!(!bare_text.contains("pp."), "a subject with no pages carries no range: {}", bare_text);
    }
}