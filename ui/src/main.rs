// cruncher: a small Rust server in front of a local llama-server.
//
// It proxies the OpenAI-compatible chat completions endpoint (streaming SSE
// passthrough), exposes the model list and health, persists conversations to
// a JSON file, and serves the built Svelte frontend from ./static.

use axum::{extract::DefaultBodyLimit, Router};
mod conversations;
mod dictionary;
mod jobs;
mod keypoints;
mod labels;
mod library;
mod notes;
mod originals;
mod pipeline;
mod probe;
mod provider;
mod relay;
mod search;
mod state;
use conversations::load_store;
use jobs::{summarise_router, upload_router};
use notes::load_notes;
use provider::load_provider_base;
use state::AppState;
use std::collections::HashMap;
use reqwest::Client;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let initial_base = load_provider_base();
    let (dictionary, dictionary_report) = dictionary::load_bound();
    println!("{dictionary_report}");
    let state = AppState {
        client: Client::new(),
        store: Arc::new(Mutex::new(load_store().await)),
        notes: Arc::new(Mutex::new(load_notes().await)),
        jobs: Arc::new(Mutex::new(HashMap::new())),
        provider_base: Arc::new(std::sync::Mutex::new(initial_base.clone())),
        dictionary: Arc::new(dictionary),
        port: std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8090),
    };

    let port = state.port;

    let app = Router::new()
        .merge(relay::routes())
        .merge(conversations::routes())
        .merge(notes::routes())
        .merge(library::routes(upload_router(), summarise_router()))
        // Task 00294: the keypoint set is a second concern on the library's own routes, so it is merged
        // beside them rather than folded into `library.rs`.
        .merge(keypoints::routes())
        // `00368`, criterion 1: the reader's own original, opened at the page a citation names. A second concern on
        // the library's routes for the same reason `00294`'s is — one handler per route group.
        .merge(originals::routes())
        .merge(jobs::routes())
        .merge(provider::routes())
        .merge(probe::routes())
        .merge(search::routes())
        .merge(labels::routes())
        .merge(dictionary::routes())
        .fallback_service(ServeDir::new("static"))
        .layer(DefaultBodyLimit::max(200 * 1024 * 1024))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.expect("bind");
    println!("cruncher listening on http://0.0.0.0:{port} (llama-server: {})", initial_base);
    axum::serve(listener, app).await.expect("serve");
}
