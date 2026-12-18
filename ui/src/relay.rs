// The OpenAI-compatible relay: health, the model list, and chat completions with
// forced streaming (SSE passes through verbatim).
//
// Split out of `main.rs` (task 00233) — the route group whose only job is to pass a
// request to the backend the Settings address names. Where the request goes is the
// provider module's question; this one is what leaves the server.

use crate::provider::{authed, current_base};
use crate::state::AppState;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Value};

/// Turn a reqwest response into an axum one (status + body bytes).
async fn relay(r: reqwest::Response) -> Response {
    let status = r.status();
    match r.bytes().await {
        Ok(bytes) => (status, bytes).into_response(),
        Err(e) => (StatusCode::BAD_GATEWAY, e.to_string()).into_response(),
    }
}

async fn health(State(state): State<AppState>) -> Response {
    let ok = authed(&state.client, reqwest::Method::GET, format!("{}/health", current_base(&state)))
        .send()
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false);
    Json(json!({ "ok": ok })).into_response()
}

async fn models(State(state): State<AppState>) -> Response {
    match authed(&state.client, reqwest::Method::GET, format!("{}/v1/models", current_base(&state)))
        .send()
        .await
    {
        Ok(r) => relay(r).await,
        Err(e) => (StatusCode::BAD_GATEWAY, e.to_string()).into_response(),
    }
}

// `/api/tokenize` was here until task 00232 — a proxy with zero callers. The frontend
// estimates tokens from the streamed characters (`App.svelte:664`, `lib/throughput.js:92`),
// so the route and its handler went rather than staying for parity with the upstream.

/// Proxy /v1/chat/completions with forced streaming; SSE passes through verbatim.
async fn chat(State(state): State<AppState>, Json(mut body): Json<Value>) -> Response {
    body["stream"] = json!(true);
    let resp = match authed(&state.client, reqwest::Method::POST, format!("{}/v1/chat/completions", current_base(&state)))
        .json(&body)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => return (StatusCode::BAD_GATEWAY, format!("llama-server unreachable: {e}")).into_response(),
    };
    let status = resp.status();
    if !status.is_success() {
        let txt = resp.text().await.unwrap_or_default();
        return (status, txt).into_response();
    }
    let stream = resp.bytes_stream();
    Response::builder()
        .status(status)
        .header("content-type", "text/event-stream")
        .header("cache-control", "no-cache")
        .body(axum::body::Body::from_stream(stream))
        .unwrap()
}

pub(crate) fn routes() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/health", axum::routing::get(health))
        .route("/api/models", axum::routing::get(models))
        .route("/api/chat", axum::routing::post(chat))
}