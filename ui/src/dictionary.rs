//! `/api/dictionary?q=<word>` — one lookup in the bound Oxford dictionary (task `00313`).
//!
//! The data file is **bound, not carried**: `data/dictionary/Oxford Advanced Learners
//! Dictionary.json` (125.7 MiB, 78 071 entries, measured 2026-12-16) is gitignored like
//! `data/input/*.pdf`, so a fresh clone has no copy and the server binds it at run time by
//! `DATA_CRUNCHER_DICTIONARY` — `00282`'s rule for Pdfium, applied to a reference file.
//! Unbound or unloadable, the server still starts and this route answers 503 saying
//! which variable would have prevented it.
//!
//! The load path is **parse-once at startup** (step 2, measured before chosen): parsing
//! the real file took 0.76 s and building the folded index 0.06 s (Python, 2026-12-17),
//! against seconds per lookup for any lazy scan of 125.7 MiB. Startup prints the entry
//! count, key count and load seconds so the cost is visible, not discovered.
//!
//! The lookup rule (step 3) is folded and two-pass. [`fold`] lowercases, straightens
//! curly apostrophes and trims edge punctuation; the index first takes every headword
//! folded, then fills the gaps with each entry's `inflections` forms — so `runs` finds
//! *run* unless the dictionary carries `runs` as its own headword (it does), and a real
//! headword always beats another entry's inflection list. A miss is stated as a miss:
//! 404 with the word named, never a blank.
//!
//! Only the popup's fields are kept (`headword`, `pronunciation`, `pos`, `blocks`);
//! etymology, images, examples-as-a-separate-list and cross-references are dropped at
//! load, the examples already being blocks of their own kind in the body.

use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use serde::Serialize;
use serde_json::{json, Value};

use crate::state::AppState;

/// One block of an entry body, in source order.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Block {
    pub(crate) kind: String,
    pub(crate) text: String,
}

/// The fields the popup shows; everything else in the source entry is dropped at load.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Entry {
    pub(crate) headword: String,
    /// `{"BrE": …, "NAmE": …}` in the source, or `null` — passed through as written.
    pub(crate) pronunciation: Value,
    pub(crate) pos: Vec<String>,
    pub(crate) blocks: Vec<Block>,
}

/// The bound dictionary: compact entries plus the folded lookup index over them.
pub(crate) struct Dictionary {
    index: HashMap<String, usize>,
    entries: Vec<Entry>,
}

/// Fold a chat word or a headword to the key they are compared by: trimmed, lowercased,
/// curly apostrophes straightened, and edge punctuation removed (an apostrophe or hyphen
/// at the edge survives, so `'15` folds to `'15`, not `15`).
pub(crate) fn fold(word: &str) -> String {
    let straight: String = word
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{02bc}' => '\'',
            other => other,
        })
        .collect();
    straight
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-')
        .to_string()
}

impl Dictionary {
    /// The entry a word finds, folded — `None` is the honest miss.
    pub(crate) fn lookup(&self, word: &str) -> Option<&Entry> {
        self.index.get(&fold(word)).map(|&i| &self.entries[i])
    }
}

/// Load the dictionary at `path`: compact the entries, then index headwords first and
/// inflections second (see the module doc for why the passes are separate).
fn load(path: &Path) -> Result<Dictionary, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read: {e}"))?;
    let value: Value = serde_json::from_slice(&bytes).map_err(|e| format!("parse: {e}"))?;
    let source = value
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| String::from("no `entries` array in the bound file"))?;

    let mut index: HashMap<String, usize> = HashMap::with_capacity(source.len() * 3 / 2);
    for (i, raw) in source.iter().enumerate() {
        let key = fold(raw.get("headword").and_then(Value::as_str).unwrap_or_default());
        if !key.is_empty() {
            index.entry(key).or_insert(i);
        }
    }
    for (i, raw) in source.iter().enumerate() {
        if let Some(forms) = raw.get("inflections").and_then(Value::as_str) {
            for form in forms.split_whitespace() {
                let key = fold(form);
                if !key.is_empty() {
                    index.entry(key).or_insert(i);
                }
            }
        }
    }

    Ok(Dictionary {
        index,
        entries: source.iter().map(compact).collect(),
    })
}

/// One source entry, kept only as far as the popup shows it.
fn compact(raw: &Value) -> Entry {
    let strings = |key: &str| -> Vec<String> {
        raw.get(key)
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    Entry {
        headword: raw
            .get("headword")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        pronunciation: raw.get("pronunciation").cloned().unwrap_or(Value::Null),
        pos: strings("pos"),
        blocks: raw
            .get("blocks")
            .and_then(Value::as_array)
            .map(|blocks| {
                blocks
                    .iter()
                    .map(|block| Block {
                        kind: block.get("kind").and_then(Value::as_str).unwrap_or_default().to_string(),
                        text: block.get("text").and_then(Value::as_str).unwrap_or_default().to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// Bind and load what `DATA_CRUNCHER_DICTIONARY` names, with the report the startup
/// line prints. Unbound or unloadable is a stated `None`, not a failed start.
pub(crate) fn load_bound() -> (Option<Dictionary>, String) {
    let Some(path) = std::env::var_os("DATA_CRUNCHER_DICTIONARY") else {
        return (
            None,
            String::from(
                "dictionary: none bound (DATA_CRUNCHER_DICTIONARY unset) — /api/dictionary answers 503",
            ),
        );
    };
    let started = Instant::now();
    match load(Path::new(&path)) {
        Ok(dictionary) => {
            let report = format!(
                "dictionary: bound at {} — {} entries, {} folded keys, loaded in {:.2}s",
                Path::new(&path).display(),
                dictionary.entries.len(),
                dictionary.index.len(),
                started.elapsed().as_secs_f64()
            );
            (Some(dictionary), report)
        }
        Err(error) => (
            None,
            format!(
                "dictionary: {} did not load ({error}) — /api/dictionary answers 503",
                Path::new(&path).display()
            ),
        ),
    }
}

/// `GET /api/dictionary?q=<word>` — the hit, the stated miss, or the stated absence.
async fn lookup(State(state): State<AppState>, Query(query): Query<HashMap<String, String>>) -> Response {
    let word = query.get("q").map(|q| q.trim().to_string()).unwrap_or_default();
    if word.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"found": false, "error": "a word is needed: /api/dictionary?q=run"})),
        )
            .into_response();
    }
    match &*state.dictionary {
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "found": false,
                "word": word,
                "error": "no dictionary is bound on this install — set DATA_CRUNCHER_DICTIONARY to the Oxford JSON (00313)",
            })),
        )
            .into_response(),
        Some(dictionary) => match dictionary.lookup(&word) {
            Some(entry) => Json(json!({"found": true, "word": word, "entry": entry})).into_response(),
            None => (
                StatusCode::NOT_FOUND,
                Json(json!({
                    "found": false,
                    "word": word,
                    "error": format!("\"{word}\" is not in the Oxford Advanced Learner's Dictionary"),
                })),
            )
                .into_response(),
        },
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route("/api/dictionary", axum::routing::get(lookup))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_meets_the_chat_word_where_it_is_written() {
        assert_eq!(fold("Run"), "run");
        assert_eq!(fold("  RUNS "), "runs");
        assert_eq!(fold("\u{2019}15"), "'15", "a marked headword keeps its mark");
        assert_eq!(fold("word,"), "word", "edge punctuation goes");
        assert_eq!(fold("don\u{2019}t"), "don't", "the curly apostrophe straightens");
        assert_eq!(fold(""), "");
    }

    /// A dictionary file in the source's own shape, written where the test can load it.
    fn fixture() -> Dictionary {
        let source = json!({
            "entries": [
                {"headword": "alpha", "pronunciation": null, "pos": ["noun"],
                 "inflections": "beta alphas",
                 "blocks": [{"kind": "sense", "text": "the first"}]},
                {"headword": "beta", "pronunciation": {"BrE": "b", "NAmE": "b"}, "pos": ["noun"],
                 "inflections": "",
                 "blocks": [{"kind": "sense", "text": "the second"}]},
                {"headword": "run", "pronunciation": {"BrE": "r\u{028c}n"}, "pos": ["verb"],
                 "inflections": "runs ran",
                 "blocks": [{"kind": "sense", "text": "to move fast"}]},
            ]
        });
        // Per-call random suffix: the fixture tests run in parallel threads of one
        // process, and a pid-only name let one test delete the file under another.
        use std::hash::{BuildHasher as _, Hasher as _};
        let salt = std::collections::hash_map::RandomState::new().build_hasher().finish();
        let path = std::env::temp_dir().join(format!("cruncher-dictionary-{}-{salt}.json", std::process::id()));
        std::fs::write(&path, source.to_string()).expect("write the fixture");
        let dictionary = load(&path).expect("load the fixture");
        let _ = std::fs::remove_file(&path);
        dictionary
    }

    #[test]
    fn a_headword_beats_another_entrys_inflection() {
        let dictionary = fixture();
        // `beta` is a headword of its own and also alpha's first inflection: the headword
        // pass runs first, so the hit is beta's entry, not alpha's.
        assert_eq!(dictionary.lookup("beta").map(|e| e.headword.as_str()), Some("beta"));
        // An inflection with no headword of its own still finds its entry.
        assert_eq!(dictionary.lookup("alphas").map(|e| e.headword.as_str()), Some("alpha"));
    }

    #[test]
    fn hit_folded_hit_and_stated_miss() {
        let dictionary = fixture();
        assert_eq!(dictionary.lookup("run").map(|e| e.pos.len()), Some(1));
        assert_eq!(dictionary.lookup("RUN").map(|e| e.headword.as_str()), Some("run"));
        assert_eq!(dictionary.lookup("ran").map(|e| e.headword.as_str()), Some("run"));
        assert!(dictionary.lookup("zzqx").is_none(), "the miss is a miss, not a guess");
    }
}
