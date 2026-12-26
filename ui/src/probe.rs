// The self-tests the app runs against whatever model the reader configured (task 00250).
//
// Three checks, one concern each: the **context floor**, a **needle-in-haystack** retrieval
// at that window, and **quality** over the live library — the same two the pipeline was
// measured with by hand on 2026-12-14, a grounded summarisation and a cited answer. The
// reader's reason for them is flexibility: the app takes any OpenAI-compatible endpoint, so
// what the endpoint can do has to be measured rather than assumed.
//
// Every check answers with a structured verdict — the measured number beside the limit it is
// judged against — because a bare pass/fail hides the only thing worth knowing when a model
// is marginal: how far it fell short. A failure is a verdict with `ok: false`, not a 500, so
// one unreachable check does not hide the other two.

use crate::provider::{authed, current_base, first_upstream_model};
use crate::state::{project_root, AppState};
use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use serde::Serialize;
use serde_json::{json, Value};

/// The context floor, in tokens. `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS` defaults to 120 000
/// characters of evidence and the answer call (`crates/chat/src/answer.rs:691`) sends **no**
/// `max_tokens`, so a model below the floor truncates silently instead of failing — which is
/// exactly the degradation a probe exists to surface.
pub const MIN_CONTEXT_TOKENS: u64 = 128_000;

/// A fact planted at a known depth, and the phrase only the planted sentence carries.
const NEEDLE_FACT: &str = "The mill's ledger records the water level twice daily, at dawn and at dusk.";
const NEEDLE_KEY: &str = "dawn and at dusk";

/// The fixed passage the summarising probe runs over, with terms distinctive enough that an
/// answer sharing them came from the text rather than from the model's priors.
const PASSAGE: &str = "\
The weir keeper's ledger is bound in oilcloth and kept above the flood line. Each entry \
records the hour, the water level in feet and inches, and the name of whoever was on watch. \
The level is measured twice daily, at dawn and at dusk, and written in ink that survives rain. \
When the gate is opened the ledger names who opened it and when; when the river rises above the \
marked line, the entry carries the height above it. The charter of 1847 granted the mill the \
right to the weir and the duty of reporting every breach to the river board.";

/// The distinctive terms of `PASSAGE`, filtered the way `distinctive_tokens` filters any text —
/// the assertion that the fixed passage really carries terms worth looking for.
#[cfg(test)]
const PASSAGE_MARKERS: &[&str] = &["ledger", "charter", "oilcloth", "keeper"];

/// How much evidence the quality probe hands the model. The app's own chat path budgets
/// `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS` (120 000); the probe is deliberately far inside it, so a
/// failed probe is the model's doing and not the budget's.
const EVIDENCE_BUDGET: usize = 24_000;

/// How many chunks the citation probe retrieves — the same count the Search card takes.
const TOP_N: usize = 3;

// --------------------------------------------------------------------------- verdicts

#[derive(Debug, Serialize)]
pub struct Verdict {
    pub check: &'static str,
    pub ok: bool,
    pub measured: Value,
    pub limit: Value,
    pub detail: String,
}

fn verdict(
    check: &'static str,
    ok: bool,
    measured: Value,
    limit: Value,
    detail: impl Into<String>,
) -> Verdict {
    Verdict { check, ok, measured, limit, detail: detail.into() }
}

/// The context check, from a window the upstream did or did not report. `None` is a failure
/// with a named cause, not a pass: an unmeasured window is the thing the reader cannot decide on.
pub fn context_verdict(window: Option<u64>) -> Verdict {
    match window {
        Some(n) => verdict(
            "context",
            n >= MIN_CONTEXT_TOKENS,
            json!({ "n_ctx": n }),
            json!(MIN_CONTEXT_TOKENS),
            if n >= MIN_CONTEXT_TOKENS {
                format!("the upstream reports a {n} token window — at or above the floor")
            } else {
                format!("the upstream reports a {n} token window — {} short of the {MIN_CONTEXT_TOKENS} floor",
                        MIN_CONTEXT_TOKENS - n)
            },
        ),
        None => verdict(
            "context",
            false,
            Value::Null,
            json!(MIN_CONTEXT_TOKENS),
            "the upstream reports no context window — /props carried no n_ctx",
        ),
    }
}

/// The needle check: did the answer carry the phrase that only the planted sentence holds.
pub fn needle_verdict(answer: &str, depth: f64, prompt_tokens: Option<u64>) -> Verdict {
    let found = answer.to_lowercase().contains(NEEDLE_KEY);
    verdict(
        "needle",
        found,
        json!({ "depth": depth, "prompt_tokens": prompt_tokens }),
        json!(NEEDLE_KEY),
        if found {
            format!("the planted fact at {:.0}% of the document came back in the answer", depth * 100.0)
        } else {
            format!("the planted fact at {:.0}% of the document did not come back — the answer names neither '{NEEDLE_KEY}' nor the ledger entry", depth * 100.0)
        },
    )
}

/// The summarising check: an answer that shares distinctive terms of the passage is grounded;
/// an empty one or one sharing none was written from priors.
pub fn grounding_verdict(answer: &str, evidence: &str) -> Verdict {
    let shared: Vec<String> = shared_terms(answer, evidence);
    let empty = answer.trim().is_empty();
    verdict(
        "summary",
        !empty && shared.len() >= 2,
        json!({ "shared_terms": shared, "characters": answer.trim().len() }),
        json!(2),
        if empty {
            "the model returned an empty summary".to_string()
        } else if shared.len() >= 2 {
            format!("the summary shares {} terms with the evidence ({})", shared.len(), shared.join(", "))
        } else {
            format!("the summary shares only {} term(s) with the evidence — {}", shared.len(), shared.join(", "))
        },
    )
}

/// Does the answer carry one of a hit's page ranges, in any of the shapes a citation takes —
/// `5-16`, `5–16`, `[5, 16]`, `pages 5-16`. The app's own chat path prints these from the
/// citation module rather than from the model, so a model that names them is doing the work the
/// app would otherwise do for it.
pub fn page_cited(answer: &str, hit: &chat::Hit) -> bool {
    let Some((a, b)) = hit.page_range else { return false };
    [
        format!("{a}-{b}"),
        format!("{a}–{b}"),
        format!("[{a}, {b}]"),
        format!("pages {a}-{b}"),
    ]
    .iter()
    .any(|shape| answer.contains(shape.as_str()))
}

pub fn citation_verdict(answer: &str, hits: &[chat::Hit]) -> Verdict {
    let cited: Vec<&str> = hits
        .iter()
        .filter(|hit| answer.contains(hit.file.as_str()) || answer.contains(hit.title.as_str()))
        .map(|hit| hit.file.as_str())
        .collect();
    let pages: Vec<Value> = hits
        .iter()
        .filter_map(|hit| hit.page_range.map(|(a, b)| json!([a, b])))
        .collect();
    let pages_cited = hits.iter().filter(|hit| page_cited(answer, hit)).count();
    // The answer's opening goes into the verdict, so a failed citation is diagnosable from the
    // response alone — the first run reported "cited none of the 27" with no way to see *what* the
    // model said instead, and the cause had to be guessed.
    let excerpt: String = answer.chars().take(240).collect();
    let grounded = !shared_terms(answer, &hits.iter().map(|h| h.content.as_str()).collect::<Vec<_>>().join("\n")).is_empty();
    verdict(
        "citation",
        !cited.is_empty() || pages_cited > 0,
        json!({
            "cited": cited,
            "pages_cited": pages_cited,
            "grounded_in_evidence": grounded,
            "retrieved": hits.len(),
            "page_ranges": pages,
            "answer_excerpt": excerpt,
        }),
        json!(hits.len()),
        if cited.is_empty() && pages_cited == 0 {
            format!(
                "the answer cites none of the {} chunks retrieval returned{}",
                hits.len(),
                if grounded { " — and it is grounded in their text" } else { " — and it is not grounded in their text either" }
            )
        } else {
            format!(
                "the answer cites {} chunk(s) and {} page range(s) of the {} chunks retrieval returned",
                cited.len(),
                pages_cited,
                hits.len()
            )
        },
    )
}

/// A subject worth asking about, taken from what the retrieval returned: the first distinctive term
/// of the top hit. A title is not one — article titles in this library are proper nouns the model
/// will paraphrase into nonsense.
pub fn subject_term(hits: &[chat::Hit]) -> Option<String> {
    hits.first()
        .and_then(|hit| distinctive_tokens(&hit.content).into_iter().next())
}

/// Terms of `evidence` an answer could only have got from it: words of six characters or more,
/// lowercased, de-duplicated, minus the connective vocabulary every English text shares.
pub fn shared_terms(answer: &str, evidence: &str) -> Vec<String> {
    let wanted: Vec<String> = distinctive_tokens(evidence);
    let produced = distinct_words(answer);
    wanted.into_iter().filter(|term| produced.contains(term)).collect()
}

pub fn distinctive_tokens(text: &str) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for word in distinct_words(text) {
        if word.len() >= 6 && !STOPWORDS.contains(&word.as_str()) && !seen.contains(&word) {
            seen.push(word.to_string());
        }
    }
    seen
}

fn distinct_words(text: &str) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for word in text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 3)
    {
        if !seen.iter().any(|w| w == word) {
            seen.push(word.to_string());
        }
    }
    seen
}

const STOPWORDS: &[&str] = &[
    "about", "above", "after", "again", "because", "every", "which", "their", "there", "these",
    "those", "through", "under", "until", "where", "while", "would", "should", "could", "other",
    "some", "than", "then", "this", "that", "with", "without", "from", "into", "over", "also",
    "only", "onto", "each", "when", "what", "have", "has", "were", "been", "were", "said",
];

// --------------------------------------------------------------------------- the documents

/// Deterministic filler: a fixed vocabulary walked by index arithmetic, so the same depth always
/// yields the same text and the test can assert on it. No randomness, no external corpus.
fn filler_characters(count: usize) -> String {
    const WORDS: [&str; 12] = [
        "mill", "ledger", "river", "water", "gate", "watch", "dawn", "dusk", "charter",
        "entry", "level", "bank",
    ];
    let mut out = String::with_capacity(count + WORDS.len());
    let mut i = 0;
    while out.len() < count {
        let word = WORDS[(i * 7 + i / 11) % WORDS.len()];
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
        i += 1;
    }
    out.truncate(count.min(out.len()));
    out
}

/// A document of roughly `target_chars` with `NEEDLE_FACT` planted where the cumulative length
/// crosses `depth` of it. Returns the document and the character offset the fact landed at.
pub fn planted_document(target_chars: usize, depth: f64) -> (String, usize) {
    let depth = depth.clamp(0.0, 1.0);
    let at = (target_chars as f64 * depth) as usize;
    let mut out = String::with_capacity(target_chars + NEEDLE_FACT.len());
    let mut planted = false;
    while out.len() + NEEDLE_FACT.len() < target_chars {
        out.push_str(&filler_characters(400));
        out.push('\n');
        if !planted && out.len() >= at {
            out.push_str(NEEDLE_FACT);
            out.push('\n');
            planted = true;
        }
    }
    if !planted {
        out.push_str(NEEDLE_FACT);
    }
    (out, at)
}

// --------------------------------------------------------------------------- the upstream

/// The context window the upstream reports, read from `/props`. Measured 2026-12-14 against the
/// resident llama-server: `default_generation_settings.n_ctx` = 128000. `/v1/models` carries
/// **names only** in both listing shapes, so `/props` is the one place the number exists.
async fn upstream_context_window(state: &AppState) -> Option<u64> {
    let resp = authed(&state.client, reqwest::Method::GET, format!("{}/props", current_base(state)))
        .send()
        .await
        .ok()?;
    let value: Value = resp.json().await.ok()?;
    value["default_generation_settings"]["n_ctx"].as_u64()
}

/// One completion against the configured endpoint, unstreamed, with the model name the
/// upstream serves. A failure comes back as a string so the caller can answer it as a verdict.
async fn complete(state: &AppState, messages: Value, temperature: f64, max_tokens: u32) -> Result<Value, String> {
    let base = current_base(state);
    let model = first_upstream_model(&state.client, &base)
        .await
        .unwrap_or_else(|| "local".to_string());
    let body = json!({
        "model": model,
        "messages": messages,
        "temperature": temperature,
        "max_tokens": max_tokens,
        "stream": false,
    });
    let resp = authed(&state.client, reqwest::Method::POST, format!("{}/v1/chat/completions", base))
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("the endpoint is unreachable: {e}"))?;
    let status = resp.status();
    let value: Value = resp.json().await.map_err(|e| format!("the endpoint answered no JSON: {e}"))?;
    if !status.is_success() {
        return Err(format!("the endpoint answered {} — {}", status.as_u16(), value));
    }
    Ok(value)
}

fn answer_of(reply: &Value) -> String {
    reply["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn prompt_tokens_of(reply: &Value) -> Option<u64> {
    reply["usage"]["prompt_tokens"].as_u64()
}

// --------------------------------------------------------------------------- the routes

async fn context(State(state): State<AppState>) -> Json<Verdict> {
    Json(context_verdict(upstream_context_window(&state).await))
}

/// The needle check at one depth. `?depth=` picks where the fact is planted; the default is the
/// middle of the window, which is where a retrieval over a long document is hardest to hit.
async fn needle(State(state): State<AppState>, Query(params): Query<NeedleQuery>) -> Json<Verdict> {
    let depth = params.depth.unwrap_or(0.5).clamp(0.0, 1.0);
    let window = upstream_context_window(&state).await.unwrap_or(MIN_CONTEXT_TOKENS);
    let target = (window.saturating_sub(1_024) as f64 * 4.0) as usize; // ~4 characters per token
    let (document, offset) = planted_document(target, depth);

    let messages = json!([
        { "role": "system", "content": "Answer the question from the document. Quote the sentence that answers it." },
        { "role": "user", "content": format!("{document}\n\nQuestion: When is the mill's water level measured, and in what is the ledger written?") }
    ]);
    let reply = match complete(&state, messages, 0.0, 256).await {
        Ok(reply) => reply,
        Err(error) => {
            return Json(verdict("needle", false, json!({ "depth": depth }), json!(NEEDLE_KEY), error));
        }
    };
    let _ = offset; // the placement is reported by the verdict's own depth, not here
    Json(needle_verdict(&answer_of(&reply), depth, prompt_tokens_of(&reply)))
}

#[derive(Debug, Default, serde::Deserialize)]
pub struct NeedleQuery {
    pub depth: Option<f64>,
}

/// Quality, as two checks: a grounded summarisation of a fixed passage, and a cited answer over
/// the live library — the two the pipeline was measured with by hand.
async fn quality_verdicts(state: &AppState) -> Value {
    let summary = summarise_probe(state).await;
    let citation = citation_probe(state).await;
    json!({ "verdicts": [summary, citation] })
}

async fn quality(State(state): State<AppState>) -> Json<Value> {
    Json(quality_verdicts(&state).await)
}

async fn summarise_probe(state: &AppState) -> Verdict {
    let messages = json!([
        { "role": "system", "content": "Summarise the passage in two sentences. Use only what it says." },
        { "role": "user", "content": PASSAGE }
    ]);
    match complete(state, messages, 0.1, 256).await {
        Ok(reply) => grounding_verdict(&answer_of(&reply), PASSAGE),
        Err(error) => verdict("summary", false, Value::Null, json!(2), error),
    }
}

async fn citation_probe(state: &AppState) -> Verdict {
    let archive = project_root().join("data").join("archive");
    // The question is drawn from what the library *holds*, not from a fixed passage: the first run
    // asked the passage's own question ("the mill's ledger…") against the live archive, retrieved 27
    // unrelated hits and the answer cited none of them — a correct verdict about a badly posed
    // question. Retrieval first, then a question about what came back, is the shape that tests the
    // pair (retrieve → answer → cite) rather than the coincidence of one query matching a book.
    let opening = "What does the first chapter cover, and which pages does it run to?".to_string();
    let query = opening.clone(); // the closure takes ownership; the prompt still needs it
    let (document, hits) = tokio::task::spawn_blocking(move || retrieve(&archive, &query))
        .await
        .unwrap_or_default();

    let (document, hits) = match hits {
        Some(hits) => (document, hits),
        None => {
            return verdict(
                "citation",
                false,
                json!({ "retrieved": 0 }),
                json!(1),
                "no live archive entries — the library is empty, so nothing can be cited",
            )
        }
    };

    // The question is drawn from the top hit's **text**, not from its title: a title here is a
    // Britannica article name, and asking "what does <title> cover?" over 37 chunks from thirteen
    // books answered "the transpyloric line of C. Addison" and the "Vavasseur-Ehrhardt control
    // valve" (measured 2026-12-14) — a coherent-looking sentence about nothing the evidence said.
    // One retrieval, because each `Retriever` rebuilds the BM25 index over the library
    // (4 166 chunks across 13 entries) and the run is measured, not free.
    let question = subject_term(&hits)
        .map(|term| format!("What does the evidence say about {term}?"))
        .unwrap_or(opening);

    let evidence: String = hits
        .iter()
        .map(|hit| format!("[{} · pages {:?}]\n{}", hit.file, hit.page_range, hit.content))
        .take_while(|piece| piece.len() < EVIDENCE_BUDGET)
        .collect::<Vec<_>>()
        .join("\n\n");

    let messages = json!([
        { "role": "system", "content": "Answer from the evidence. Name the chunk file and the page range you used." },
        { "role": "user", "content": format!("{evidence}\n\nQuestion: {question}") }
    ]);
    match complete(state, messages, 0.1, 512).await {
        Ok(reply) => citation_verdict(&answer_of(&reply), &hits),
        Err(error) => verdict("citation", false, json!({ "document": document }), json!(hits.len()), error),
    }
}

/// Retrieve over the live library and keep the hits that carry text. Blocking — the retriever
/// walks the archive and builds a BM25 index — so callers move it off the runtime. It goes
/// through `cross_document`, the same entry walk `ui/src/search.rs` uses, rather than through
/// the private per-entry path, so the probe ranks exactly what the Search card ranks.
fn retrieve(archive: &std::path::Path, question: &str) -> (String, Option<Vec<chat::Hit>>) {
    let retriever = chat::Retriever::new(archive);
    let ranked = chat::cross_document(&retriever, question, TOP_N).unwrap_or_default();
    let hits: Vec<chat::Hit> = ranked
        .iter()
        .filter(|row| !row.hit.content.is_empty())
        .map(|row| row.hit.clone())
        .collect();
    let name = ranked.first().map(|row| row.name.clone()).unwrap_or_default();
    if hits.is_empty() {
        (name, None)
    } else {
        (name, Some(hits))
    }
}

/// Every check in one call, in order — the route the app's dialog runs, so the reader sees the
/// whole picture without waiting on four requests.
async fn all(State(state): State<AppState>) -> Json<Value> {
    let context = context_verdict(upstream_context_window(&state).await);
    let mut verdicts = vec![serde_json::to_value(&context).unwrap_or(Value::Null)];
    if let Some(list) = quality_verdicts(&state).await["verdicts"].as_array() {
        verdicts.extend(list.iter().cloned());
    }
    Json(json!({ "verdicts": verdicts }))
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/probe/context", get(context))
        .route("/api/probe/needle", get(needle))
        .route("/api/probe/quality", get(quality))
        .route("/api/probe/all", get(all))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_context_verdict_reports_the_measured_window_against_the_floor() {
        let at_floor = context_verdict(Some(MIN_CONTEXT_TOKENS));
        assert!(at_floor.ok, "128k is the floor, so it passes");
        assert_eq!(at_floor.measured["n_ctx"].as_u64(), Some(128_000));

        let short = context_verdict(Some(32_768));
        assert!(!short.ok, "32k is under the floor");
        assert!(short.detail.contains("95232"), "the shortfall is named: {}", short.detail);

        let unknown = context_verdict(None);
        assert!(!unknown.ok, "an unmeasured window is not a pass");
        assert!(unknown.detail.contains("no context window"));
    }

    #[test]
    fn the_planted_document_puts_the_fact_where_the_depth_says() {
        let (document, offset) = planted_document(4_000, 0.5);
        assert!(document.contains(NEEDLE_FACT), "the fact is in the document");
        assert!(document.len() >= 4_000, "the document reaches its target: {}", document.len());
        assert_eq!(offset, 2_000, "the offset is the depth the caller asked for");
        // The fact sits at the crossing, so the text before it is filler and after it is more.
        assert!(document[..offset].contains("ledger"));
    }

    #[test]
    fn the_planted_document_clamps_a_depth_outside_the_window() {
        let (above, _) = planted_document(2_000, 4.0);
        let (below, _) = planted_document(2_000, -1.0);
        assert!(above.contains(NEEDLE_FACT) && below.contains(NEEDLE_FACT));
    }

    #[test]
    fn the_needle_verdict_needs_the_planted_phrase() {
        assert!(needle_verdict("It is measured at dawn and at dusk.", 0.5, Some(1_000)).ok);
        let missed = needle_verdict("The ledger records the hour and the watch.", 0.5, Some(1_000));
        assert!(!missed.ok);
        assert!(missed.detail.contains("50%"), "the depth is reported: {}", missed.detail);
    }

    #[test]
    fn the_grounding_verdict_counts_shared_terms_and_an_empty_answer() {
        let grounded = grounding_verdict(
            "The weir keeper's ledger records the hour, the level and the watch.",
            PASSAGE,
        );
        assert!(grounded.ok, "two terms are shared: {}", grounded.detail);

        let invented = grounding_verdict("A 1997 novel about a coastal town.", PASSAGE);
        assert!(!invented.ok, "no shared term: {}", invented.detail);

        assert!(!grounding_verdict("   ", PASSAGE).ok, "an empty answer is not grounded");
    }

    #[test]
    fn the_citation_verdict_names_only_what_retrieval_returned() {
        let hit = chat::Hit {
            document: "book".into(),
            file: "chunk_001_The_Weir.md".into(),
            title: "The Weir".into(),
            chapter: "The Weir".into(),
            page_range: Some((3, 9)),
            source_range: None,
            score: 4.2,
            text_score: 4.2,
            content: String::new(),
            full_content: String::new(),
            match_kind: chat::MatchKind::Scored,
        };
        let cited = citation_verdict("See chunk_001_The_Weir.md, pages 3-9.", std::slice::from_ref(&hit));
        assert!(cited.ok, "{}", cited.detail);
        assert_eq!(cited.measured["cited"].as_array().map(Vec::len), Some(1));

        let uncited = citation_verdict("The ledger records water levels.", &[hit]);
        assert!(!uncited.ok, "{}", uncited.detail);
    }

    #[test]
    fn a_page_citation_is_read_in_every_shape_a_citation_takes() {
        let hit = chat::Hit {
            document: "book".into(),
            file: "chunk_001.md".into(),
            title: "The Weir".into(),
            chapter: "The Weir".into(),
            page_range: Some((5, 16)),
            source_range: None,
            score: 1.0,
            text_score: 1.0,
            content: String::new(),
            full_content: String::new(),
            match_kind: chat::MatchKind::Scored,
        };
        for shape in ["5-16", "5–16", "[5, 16]", "pages 5-16"] {
            assert!(page_cited(&format!("Source: {shape}"), &hit), "{shape} is read as a citation");
        }
        assert!(!page_cited("Source: 5-17", &hit), "a different range is not this hit's");
        let unpaginated = chat::Hit { page_range: None, ..hit.clone() };
        assert!(!page_cited("Source: 5-16", &unpaginated), "an EPUB hit carries no page range");
    }

    #[test]
    fn the_subject_term_comes_from_the_evidence_not_from_a_title() {
        let hit = chat::Hit {
            document: "book".into(),
            file: "chunk_001.md".into(),
            title: "Britannica Volume 1".into(),
            chapter: "Britannica".into(),
            page_range: None,
            source_range: None,
            score: 1.0,
            text_score: 1.0,
            content: "The oilcloth ledger records the water level.".into(),
            full_content: String::new(),
            match_kind: chat::MatchKind::Scored,
        };
        assert_eq!(subject_term(std::slice::from_ref(&hit)).as_deref(), Some("oilcloth"));
        assert_eq!(subject_term(&[]), None, "nothing retrieved means no subject");
    }

    #[test]
    fn the_passage_marks_are_the_terms_the_probe_looks_for() {
        let tokens = distinctive_tokens(PASSAGE);
        for marker in PASSAGE_MARKERS {
            assert!(
                tokens.iter().any(|t| t == *marker),
                "{marker} is distinctive enough to be found: {tokens:?}"
            );
        }
        assert!(!tokens.iter().any(|t| t == "the"), "connective vocabulary is filtered out");
    }
}