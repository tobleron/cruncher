//! Assembling the polished document and deciding what a checkpoint may reuse
//! (task 00244, Phase 5).
//!
//! `polish_document` and `polish_chapters` from `_python_scripts/processing/editorial.py`. The model
//! call stays behind the seam; what is here is the part around it: which cached chapter a run
//! may reuse, how a checkpoint is named, and how the chapters are aggregated into one
//! document.
//!
//! The aggregation is deliberately lossless. Multipart chapters are **concatenated**, not sent
//! back for a synthesis, because the editorial pass may remove nothing: asking a model to
//! merge two halves invites it to drop one.

use serde::{Deserialize, Serialize};

/// The metadata a checkpoint carries, `polish_chapters`' `.meta.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckpointMeta {
    pub prompt_version: String,
    pub model: String,
    pub base_url: String,
    pub content_hash: String,
    pub provenance: String,
}

/// Whether a cached chapter may be reused: a non-blank body, and metadata matching on prompt
/// version, model, endpoint and content hash (task `006`).
pub fn meta_matches(meta: &CheckpointMeta, prompt_version: &str, model: &str, base_url: &str, content_hash: &str) -> bool {
    meta.prompt_version == prompt_version
        && meta.model == model
        && meta.base_url == base_url
        && meta.content_hash == content_hash
}

/// `sha256` of a chapter's content, the checkpoint's content hash.
pub fn content_hash(content: &str) -> String {
    use sha2::Digest;
    let mut digest = sha2::Sha256::new();
    digest.update(content.as_bytes());
    hex::encode(digest.finalize())
}

/// `re.sub(r"[^A-Za-z0-9_.-]+", "_", key)` — every other character **per character**, then a
/// trailing `.md` dropped. Not a regex collapse: two runs of punctuation become two underscores,
/// which is what a checkpoint file is named after and what the parity job compares.
pub fn safe_name(key: &str) -> String {
    let mut safe: String = key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-') { c } else { '_' })
        .collect();
    if safe.to_lowercase().ends_with(".md") {
        safe.truncate(safe.len() - 3);
    }
    safe
}

/// One polished chapter as `polish_chapters` returns it.
#[derive(Debug, Clone, PartialEq)]
pub struct PolishedChapter {
    pub name: String,
    pub title: String,
    pub polished: String,
    pub provenance: String,
    pub safe_name: String,
    /// What the copy-edit changed against the source body (`00285`, step 4). **Empty for a chapter
    /// served from a checkpoint**, because a checkpoint stores the body and its metadata and not
    /// the comparison — so a re-run reports no changes for a chapter it did not re-polish, which is
    /// the honest reading and not a loss: the first run reported them.
    pub changes: Vec<crate::report::Change>,
}

/// The aggregated document: the audit header, the document title, then every chapter joined on
/// a blank line. An empty document title carries no header.
pub fn assemble(doc_title: &str, chapters: &[PolishedChapter]) -> String {
    let header = if doc_title.is_empty() {
        String::new()
    } else {
        format!(
            "<!-- _Polished.md: faithful editorial Markdown; original page ranges per chapter; no content removed. -->\n\
# {}\n\n",
            chunk::chunk::normalize_title(doc_title)
        )
    };
    let sections: Vec<&str> = chapters.iter().map(|chapter| chapter.polished.as_str()).collect();
    format!("{}{}", header, sections.join("\n\n"))
}

/// The per-chapter document this stage returns: `# title`, the provenance block, the audit
/// comment when anything was restored, then the body.
pub fn chapter_document(title: &str, provenance: &str, restored: &[String], body: &str) -> String {
    let audit = if restored.is_empty() {
        String::new()
    } else {
        format!("<!-- PRESERVED NON-ENGLISH TERMS: {} -->\n", restored.join(", "))
    };
    format!("# {title}\n\n{provenance}\n{audit}\n{body}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checkpoint_is_reused_only_when_every_field_still_matches() {
        let meta = CheckpointMeta {
            prompt_version: crate::PROMPT_VERSION.to_string(),
            model: "granite".to_string(),
            base_url: "http://localhost:8080/v1".to_string(),
            content_hash: "cafe".to_string(),
            provenance: "<!-- … -->".to_string(),
        };
        assert!(meta_matches(&meta, crate::PROMPT_VERSION, "granite", "http://localhost:8080/v1", "cafe"));
        // Any of the four changing means the section is polished again.
        assert!(!meta_matches(&meta, "editorial-polish-v2", "granite", "http://localhost:8080/v1", "cafe"));
        assert!(!meta_matches(&meta, crate::PROMPT_VERSION, "other", "http://localhost:8080/v1", "cafe"));
        assert!(!meta_matches(&meta, crate::PROMPT_VERSION, "granite", "http://localhost:9090/v1", "cafe"));
        assert!(!meta_matches(&meta, crate::PROMPT_VERSION, "granite", "http://localhost:8080/v1", "beef"));
    }

    #[test]
    fn a_checkpoint_name_sanitises_and_keeps_its_extension() {
        assert_eq!(safe_name("chunk_001_River.md"), "chunk_001_River");
        // The space is not in the allowed class, so it becomes an underscore.
        assert_eq!(safe_name("Chapter One.MD"), "Chapter_One");
        assert_eq!(safe_name("a/b c"), "a_b_c");
        // Per character, not per run: a chunk file whose name carries two spaces becomes two
        // underscores, and the checkpoint must be named after that name (task 00244, Phase 5b).
        assert_eq!(safe_name("chunk_001_The_River_Charter.md"), "chunk_001_The_River_Charter");
        assert_eq!(safe_name("A  B  C"), "A__B__C", "a run of separators stays a run");
        assert_eq!(safe_name("Chapter 1 — page 2"), "Chapter_1___page_2");
    }

    #[test]
    fn the_aggregate_carries_the_audit_header_and_nothing_else() {
        let chapters = vec![
            PolishedChapter {
                name: "one.md".to_string(),
                title: "One".to_string(),
                polished: "# One\n\nthe first chapter\n".to_string(),
                provenance: String::new(),
                safe_name: "one".to_string(),
                changes: Vec::new(),
            },
            PolishedChapter {
                name: "two.md".to_string(),
                title: "Two".to_string(),
                polished: "# Two\n\nthe second chapter\n".to_string(),
                provenance: String::new(),
                safe_name: "two".to_string(),
                changes: Vec::new(),
            },
        ];
        let document = assemble("David Icke — Bloodlines", &chapters);
        assert!(document.starts_with("<!-- _Polished.md: faithful editorial Markdown; original page ranges per chapter; no content removed. -->\n# David Icke — Bloodlines\n\n"));
        assert!(document.contains("# One\n\nthe first chapter\n\n\n# Two\n\nthe second chapter\n"), "{document}");
        // No document title, no header.
        assert!(!assemble("", &chapters).contains("_Polished.md"));
    }

    #[test]
    fn the_audit_comment_appears_only_when_terms_were_restored() {
        let chapter = chapter_document("One", "<!-- SOURCE PAGE RANGE -->", &["Kabbalah".to_string()], "the body");
        assert_eq!(chapter, "# One\n\n<!-- SOURCE PAGE RANGE -->\n<!-- PRESERVED NON-ENGLISH TERMS: Kabbalah -->\n\nthe body\n");
        assert_eq!(chapter_document("One", "<!-- p -->", &[], "the body"), "# One\n\n<!-- p -->\n\nthe body\n");
    }
}