// The upstream: which gateway every relayed request goes to, the auth it needs, and
// the Settings route that edits it (task 00203).
//
// Split out of `main.rs` (task 00233). One reason to change the file: how the server
// reaches a model — the address, the key, and the endpoint that changes either one.
// The relay, the labelling route and the job runner all ask this module for the
// address rather than each reading `LLAMA_BASE_URL` for themselves.

use crate::state::AppState;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Value};
use std::path::PathBuf;
use reqwest::Client;

/// The provider (LiteLLM gateway) address the reader set in Settings
/// (task 00203, route (b)): persisted beside the conversations and notes in
/// `data/`, so it survives a restart like the other two stores (§4).
const PROVIDER_PATH: &str = "data/provider.json";

pub(crate) fn env_base_url() -> String {
    std::env::var("LLAMA_BASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string())
}

/// Canonicalise a reader-entered gateway address. The relay appends
/// `/v1/...` to whatever is stored, so a trailing `/v1` the reader typed
/// is stripped once (an address *with* a path prefix keeps it). Errors
/// name the endpoint field, per task 00203 verification.
fn normalize_provider_base(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("endpoint: address is empty".to_string());
    }
    if trimmed.chars().any(|c| c.is_whitespace()) {
        return Err("endpoint: address must not contain whitespace".to_string());
    }
    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        return Err("endpoint: address must start with http:// or https://".to_string());
    }
    let no_slash = trimmed.trim_end_matches('/');
    let canonical = no_slash.strip_suffix("/v1").unwrap_or(no_slash);
    if canonical == "http:" || canonical == "https:" || canonical.is_empty() {
        return Err("endpoint: address must include a host".to_string());
    }
    Ok(canonical.to_string())
}

/// Effective gateway address at startup: the persisted Settings value when
/// present and valid, else the environment, else the default.
pub(crate) fn load_provider_base() -> String {
    if let Ok(txt) = std::fs::read_to_string(PROVIDER_PATH) {
        if let Ok(v) = serde_json::from_str::<Value>(&txt) {
            if let Some(s) = v["base_url"].as_str() {
                if let Ok(normalized) = normalize_provider_base(s) {
                    return normalized;
                }
            }
        }
    }
    env_base_url()
}

/// The gateway every relayed request goes to *now* — re-read per request so
/// a Settings save takes effect without a restart (task 00203).
pub(crate) fn current_base(state: &AppState) -> String {
    match state.provider_base.lock() {
        Ok(guard) => guard.clone(),
        Err(_) => env_base_url(),
    }
}

/// Optional upstream auth. Set when the backend is a proxy that requires a key
/// (e.g. LiteLLM's master key); a plain llama-server leaves it unset.
pub(crate) fn upstream_key() -> Option<String> {
    std::env::var("UPSTREAM_API_KEY").ok().filter(|k| !k.is_empty())
}

pub(crate) fn authed(client: &Client, method: reqwest::Method, url: String) -> reqwest::RequestBuilder {
    let rb = client.request(method, url);
    match upstream_key() {
        Some(k) => rb.bearer_auth(k),
        None => rb,
    }
}

/// First model the backend serves — the pipeline's summarizer needs a real
/// model name when DATA_CRUNCHER_LLM_MODEL is unset.
///
/// Two shapes, because the two backends do not agree (task 00215, measured):
/// a **llama-server** answers `{"models": [{"name": …}]}` and an
/// **OpenAI-shaped gateway** (LiteLLM) answers `{"data": [{"id": …}]}`. Reading
/// only `data[].id` meant every job started from the UI passed no model at all
/// and the summarizer fell back to its own default — harmless on a single-model
/// llama-server, which serves whatever name it is given (measured: a request for
/// `granite` answered `200` with `"model": "Gemma-4-E4B-Q6_K_P"`), and wrong on a
/// gateway that resolves the name.
pub(crate) async fn first_upstream_model(client: &Client, base: &str) -> Option<String> {
    let resp = authed(client, reqwest::Method::GET, format!("{}/v1/models", base))
        .send()
        .await
        .ok()?;
    let v: Value = resp.json().await.ok()?;
    first_model_id(&v)
}

/// The first model id in either listing shape, `None` when neither is present.
pub(crate) fn first_model_id(value: &Value) -> Option<String> {
    value["models"]
        .as_array()
        .and_then(|models| models.first()?.get("name")?.as_str())
        .map(String::from)
        .or_else(|| {
            value["data"]
                .as_array()
                .and_then(|models| models.first()?.get("id")?.as_str())
                .map(String::from)
        })
}

async fn config(State(state): State<AppState>) -> Response {
    Json(json!({
        "base_url": current_base(&state),
        "authed": upstream_key().is_some(),
        "port": state.port,
    }))
    .into_response()
}

/// Task 00203 route (b): the Settings endpoint edit persists beside the
/// conversations/notes (`data/provider.json`, gitignored runtime data) and
/// applies to the next request. A malformed address is rejected naming the
/// endpoint field, and the previous address stays in force.
async fn put_config(State(state): State<AppState>, Json(body): Json<Value>) -> Response {
    let raw = body["base_url"].as_str().unwrap_or("");
    let normalized = match normalize_provider_base(raw) {
        Ok(v) => v,
        Err(e) => {
            return (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response();
        }
    };
    let txt = serde_json::to_string_pretty(&json!({ "base_url": normalized })).unwrap_or_default();
    if let Some(parent) = PathBuf::from(PROVIDER_PATH).parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    if let Err(e) = tokio::fs::write(PROVIDER_PATH, txt).await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("endpoint: could not save the address ({e})") })),
        )
            .into_response();
    }
    if let Ok(mut guard) = state.provider_base.lock() {
        *guard = normalized;
    }
    config(State(state)).await
}

pub(crate) fn routes() -> axum::Router<AppState> {
    axum::Router::new().route("/api/config", axum::routing::get(config).put(put_config))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Task 00203: the Settings gateway address, canonicalised for the relay's
    // `/v1/...` appending. Errors name the endpoint field.
    #[test]
    fn provider_base_normalization() {
        assert_eq!(normalize_provider_base("http://127.0.0.1:4000").unwrap(), "http://127.0.0.1:4000");
        assert_eq!(normalize_provider_base("http://127.0.0.1:4000/").unwrap(), "http://127.0.0.1:4000");
        assert_eq!(normalize_provider_base("http://127.0.0.1:4000/v1").unwrap(), "http://127.0.0.1:4000");
        assert_eq!(normalize_provider_base("http://127.0.0.1:4000/v1/").unwrap(), "http://127.0.0.1:4000");
        // A gateway mounted under a path keeps its prefix.
        assert_eq!(normalize_provider_base("https://gw.example.com/litellm").unwrap(), "https://gw.example.com/litellm");
        assert!(normalize_provider_base("").unwrap_err().contains("endpoint"));
        assert!(normalize_provider_base("127.0.0.1:4000").unwrap_err().contains("endpoint"));
        assert!(normalize_provider_base("http://127.0.0.1:4000 /v1").unwrap_err().contains("endpoint"));
        assert!(normalize_provider_base("http://").unwrap_err().contains("endpoint"));
    }

    // Task 00215: the two backends list models under different keys, and the
    // relay had read only the OpenAI one — so every job started from the UI
    // passed no model name. Both shapes are answered here; the live endpoint's
    // own answer is `{"models":[{"name":"Gemma-4-E4B-Q6_K_P", …}]}`.
    #[test]
    fn a_model_listing_is_read_in_either_shape() {
        let llama: Value = serde_json::from_str(
            r#"{"models":[{"name":"Gemma-4-E4B-Q6_K_P","model":"Gemma-4-E4B-Q6_K_P"}]}"#,
        )
        .unwrap();
        assert_eq!(first_model_id(&llama).as_deref(), Some("Gemma-4-E4B-Q6_K_P"));

        let openai: Value = serde_json::from_str(r#"{"data":[{"id":"gpt-4o"},{"id":"other"}]}"#).unwrap();
        assert_eq!(first_model_id(&openai).as_deref(), Some("gpt-4o"));

        assert_eq!(first_model_id(&Value::Null), None);
        assert_eq!(first_model_id(&serde_json::json!({"models": []})), None);
        assert_eq!(first_model_id(&serde_json::json!({"data": [{"no_id": 1}]})), None);
    }
}