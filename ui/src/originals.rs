// The reader's own original, served so a citation can open it at the page it names (`00368`, criterion 1, from
// `00292`).
//
// The reader, 2026-12-15, item 11: *"show the reference of the page number accurately to the user connected to the
// original ebook so if the user decides to go to that page and read it they will find the topic."* The retrieval
// already carries the page — `crates/chat`'s hit has `page_range` and the search row publishes it — so what was
// missing is the file behind the number.
//
// **The original is the archived copy and not a render** (`00292`'s own reading). `ui/` depends on `chat` and not on
// `extract`, so the page is not re-rendered in process: the reader is handed the file the pipeline read and the
// browser's own viewer opens it at the cited page. That is also the more faithful of the two — a render is the
// pipeline's picture of a page and the file is the page.
//
// **The name is read off `cksum`, not assumed** — the same rule `crates/cli/src/commands/repair.rs` and
// `crates/extract/src/repaired.rs` run, and for the same reason: the checksum manifest names the **archived** copy,
// which is not always the input filename.
//
// **A packed entry is resolved out of its payload.** `original.*` lives inside `payload.lzma`, so those bytes come
// through `archive::resolve` rather than off the entry's own directory. Measured over the six live entries on this
// machine, **0** are packed, so the loose route is the one every reader meets today and the packed one is carried
// for an entry that is.
//
// Statuses: `400` on an entry name that could escape the archive, `404` on a missing entry, on one whose manifest
// names no original, and on one whose original is not on disk; `200` with the file's own content type.

use crate::library::safe_entry_name;
use crate::state::project_root;
use archive::{resolve, Members};
use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};

/// **The content type a served original carries**, and it is the extension's and not a constant, because the archive
/// holds a PDF, a DOCX, an EPUB, an HTML page and a plain text file (`AGENTS.md` → *Folder Structure*). Nothing is
/// invented for an extension the pipeline does not read.
fn content_type(filename: &str) -> &'static str {
    match filename.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "pdf" => "application/pdf",
        "epub" => "application/epub+zip",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "html" | "htm" => "text/html; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// **The archived original's name, read off the entry's own `cksum`**, and `None` where the manifest names no
/// `original.*`.
///
/// **The reading is the archive crate's and not this file's** (recurring `00002`, seam 3, run of 2026-12-27). This
/// used to take `split_whitespace().nth(1)` off the first line, which reads the second field and accepts any
/// manifest; `archive::parse_cksum_bytes` checks the digest is 64 hex characters and rejects an empty name. The
/// bytes are what a packed entry has in hand — its `cksum` is inside `payload.lzma`, so there is no path to give a
/// path-taking reader — which is why the archive carries both forms.
pub fn archived_original(members: &Members) -> Option<String> {
    let filename = archive::parse_cksum_bytes(members.get("cksum")?)?.filename;

    filename.starts_with("original.").then(|| filename.to_string())
}

/// **The original's bytes and its name**, off disk for a loose entry and out of the payload for a packed one.
///
/// **One file is read for a loose entry and the whole payload for a packed one.** `resolve` materialises every
/// member, which for the reference book is an entry of **162 MB**, so the loose route reads the original alone; the
/// packed route pays the payload because its members have nowhere else to be read from. Measured **0** of the six
/// live entries packed, so the cost is carried and not met by any reader today.
fn original_bytes(entry: &std::path::Path) -> Option<(String, Vec<u8>)> {
    if archive::is_compressed(entry) {
        let members = resolve(entry).ok()?;
        let filename = archived_original(&members)?;

        return members
            .get(&filename)
            .map(<[u8]>::to_vec)
            .map(|bytes| (filename, bytes));
    }

    let filename = archived_original(&manifest_members(entry))?;

    std::fs::read(entry.join(&filename)).ok().map(|bytes| (filename, bytes))
}

/// **The entry's checksum manifest, and nothing else** — the one file the loose route needs before it knows which
/// file to read. A directory that cannot be read carries no manifest, and the route answers `404` on it.
fn manifest_members(entry: &std::path::Path) -> Members {
    let cksum = std::fs::read(entry.join("cksum")).ok();

    Members(cksum.map(|bytes| [("cksum".to_string(), bytes)].into_iter().collect()).unwrap_or_default())
}

async fn original(Path(name): Path<String>) -> Response {
    if !safe_entry_name(&name) {
        return (StatusCode::BAD_REQUEST, "bad entry name").into_response();
    }

    let entry = project_root().join("data").join("archive").join(&name);

    if !entry.is_dir() {
        return (StatusCode::NOT_FOUND, format!("no archive entry: {name}")).into_response();
    }

    let Some((filename, bytes)) = original_bytes(&entry) else {
        return (StatusCode::NOT_FOUND, format!("{name} carries no original to open")).into_response();
    };

    // **`inline`, so the browser opens the page rather than offering a download** — the reader is looking at the book
    // and not filing it. `private` because the file is this reader's own archive copy and not a shared asset.
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type(&filename).to_string()),
            (header::CACHE_CONTROL, "private, max-age=86400".to_string()),
            (header::CONTENT_DISPOSITION, format!("inline; filename=\"{filename}\"")),
        ],
        bytes,
    )
        .into_response()
}

pub(crate) fn routes() -> axum::Router<crate::state::AppState> {
    axum::Router::new().route("/api/library/{name}/original", axum::routing::get(original))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(lines: &[&str]) -> Members {
        let entries: Vec<(String, Vec<u8>)> = lines.iter().map(|line| ("cksum".to_string(), line.as_bytes().to_vec())).collect();
        Members(entries.into_iter().collect())
    }

    /// **The name is the archive's and not the input's.** The manifest names the copy the archive holds, so an entry
    /// whose input was `Book (final).pdf` carries `original.pdf` and the reader opens that — the rule `00361` measured
    /// on the repaired scan.
    ///
    /// **The digest is the whole one, and the fixture used to carry sixteen.** `8fedaf3929e5fb66` is the form the
    /// *directory name* takes — the first 16 hex of the sha256 — while the manifest itself carries all 64, measured
    /// against the live entry: `8fedaf3929e5fb66812e8cf025c6d14b90adc24a3904eb632d13ec7803a28673`. The reader now
    /// checks that, so a fixture in the short form stopped answering and the two forms are no longer confused.
    #[test]
    fn the_original_is_named_by_the_manifest_and_not_by_the_input() {
        assert_eq!(
            archived_original(&manifest(&[
                "8fedaf3929e5fb66812e8cf025c6d14b90adc24a3904eb632d13ec7803a28673  original.pdf"
            ]))
            .as_deref(),
            Some("original.pdf")
        );
    }

    /// **A truncated digest is a fact and not an answer** (recurring `00002`, seam 3). The reading is the archive
    /// crate's now, and it rejects a manifest whose digest is not 64 hex characters — so an entry carrying the
    /// directory-name form instead of the sha256 answers `None` rather than a filename. The weaker hand-rolled
    /// reader accepted it, which is the leak the seam carried.
    #[test]
    fn a_truncated_digest_names_no_original() {
        assert_eq!(archived_original(&manifest(&["8fedaf3929e5fb66  original.pdf"])).as_deref(), None);
    }

    /// **A manifest naming nothing of the kind is a fact and not a crash.** An entry with no original answers `404`,
    /// the same shape a missing entry answers.
    #[test]
    fn a_manifest_naming_no_original_is_none() {
        assert_eq!(archived_original(&manifest(&["abc123 chapter.md"])), None);
        assert_eq!(archived_original(&manifest(&[])), None, "an entry with no manifest");
    }

    /// **The content type is the file's**, so a served EPUB reflows as an ebook and a served PDF prints.
    #[test]
    fn each_extension_serves_as_what_it_is() {
        assert_eq!(content_type("original.pdf"), "application/pdf");
        assert_eq!(content_type("original.EPUB"), "application/epub+zip");
        assert_eq!(content_type("original.docx"), content_type("original.DOCX"));
        assert_eq!(content_type("original.txt"), "application/octet-stream", "no type is invented for one");
    }

    /// **The same guard the library routes carry** (task 00245): a segment cannot escape `data/archive/`.
    #[test]
    fn an_entry_name_cannot_escape_the_archive() {
        for bad in ["", "..", "a/b", "a\\b"] {
            assert!(!safe_entry_name(bad), "{bad:?}");
        }
        assert!(safe_entry_name("Science_of_Everyday_Things_3eca697a132ba109"));
    }

    /// **A missing manifest reads as no original and not as a panic** — the route's `404` is reachable from an entry
    /// whose directory holds no `cksum` at all.
    #[test]
    fn an_entry_with_no_manifest_carries_no_original() {
        assert_eq!(archived_original(&manifest_members(std::path::Path::new("/nonexistent"))), None);
    }
}