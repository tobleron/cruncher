// `/api/title` — the one non-streaming completion the server makes: a reasoning
// fragment, or a whole conversation, labelled by the model (tasks 0125, 0141).
//
// Split out of `main.rs` (task 00233). It is the only route that writes its own
// prompt, so the tone of the labels changes here and nowhere else; the relay's
// passthrough has no prompt to hold.

use crate::provider::{authed, current_base, first_upstream_model};
use crate::state::AppState;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Value};

/// Labelling prompt for reasoning chunks (task 0125). Kept as one named
/// constant so the tone is tunable in one place.
// Task 00194: the contract now names a character ceiling as well as a word count, because
// the stored labels ran to 53 characters and 8 words against a six-word promise — inside
// it in words, well past it in length. The ceiling matches `lib/thoughts.js`'s `MAX_CHARS`,
// which is the bound the local fallback already applied.
//
// Recurring 00006: the *word* half of that match was never made. 00194's step 3 asked the prompt to
// match the measured ceiling, and the ceiling it measured is `MAX_WORDS = 7` — its completion note
// grades every case "inside 7 words and 56 characters", and `capTitle` returns 7-word labels.
// Six was the promise the stored labels broke; seven is the bound both paths are actually held to.
// The prompt's own first example — "Thinking about how I will achieve this" — is seven words, so the
// six-word line contradicted the examples directly below it.
const TITLE_SYSTEM_PROMPT: &str = concat!(
    "You give a fragment of an AI assistant's reasoning an ultra-concise label.",
    " Reply with a single line of at most seven words and at most 56 characters,",
    " no quotes, no trailing punctuation, in the style of:",
    " 'Thinking about how I will achieve this', 'Summarizing page 48',",
    " 'Checking the numbers'. Output only the label."
);

/// `kind: "topic"` (task 0141): name the whole conversation, not one reasoning
/// fragment. Same ultra-concise contract, four words.
const TOPIC_SYSTEM_PROMPT: &str = concat!(
    "You name the topic of a whole conversation between a user and an AI assistant.",
    " Reply with a single line of at most four words, no quotes, no trailing",
    " punctuation, naming what the conversation is about, in the style of:",
    " 'Baby sleep routines', 'Jung on loose thinking', 'Chapter chunking'.",
    " Output only the topic."
);

/// Non-streaming one-shot: label a reasoning fragment. Returns { title }.
async fn title(State(state): State<AppState>, Json(body): Json<Value>) -> Response {
    let text = body["text"].as_str().unwrap_or("").trim().to_string();
    if text.is_empty() {
        return (StatusCode::BAD_REQUEST, "no text").into_response();
    }
    let take: String = text.chars().take(1500).collect();
    let model = match body["model"].as_str().filter(|s| !s.is_empty()).map(String::from) {
        Some(m) => Some(m),
        None => first_upstream_model(&state.client, &current_base(&state)).await,
    };
    let system = if body["kind"].as_str() == Some("topic") {
        TOPIC_SYSTEM_PROMPT
    } else {
        TITLE_SYSTEM_PROMPT
    };
    let mut payload = json!({
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": take },
        ],
        "temperature": 0.1,
        // reasoning models burn budget on reasoning_content first, so the cap
        // must leave room for the actual label
        "max_tokens": 512,
        "stream": false,
    });
    if let Some(m) = model {
        payload["model"] = json!(m);
    }
    let resp = match authed(&state.client, reqwest::Method::POST, format!("{}/v1/chat/completions", current_base(&state)))
        .json(&payload)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => return (StatusCode::BAD_GATEWAY, e.to_string()).into_response(),
    };
    let status = resp.status();
    if !status.is_success() {
        let txt = resp.text().await.unwrap_or_default();
        return (status, txt).into_response();
    }
    match resp.json::<Value>().await {
        Ok(v) => {
            // prefer the answer channel; some reasoning models leave it empty
            // and put everything in reasoning_content
            let content = v["choices"][0]["message"]["content"]
                .as_str()
                .or_else(|| v["choices"][0]["message"]["reasoning_content"].as_str())
                .unwrap_or("");
            let title: String = content.lines().next().unwrap_or("").trim().to_string();
            Json(json!({ "title": title })).into_response()
        }
        Err(e) => (StatusCode::BAD_GATEWAY, e.to_string()).into_response(),
    }
}

pub(crate) fn routes() -> axum::Router<AppState> {
    axum::Router::new().route("/api/title", axum::routing::post(title))
}