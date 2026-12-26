// The conversations store and its routes: the JSON file, the record shape the
// frontend reads back, and the four verbs over it.
//
// Split out of `main.rs` (task 00233) — one store, one file, one reason to change.
// The notes a closed conversation takes with it are the notes store's rule, not
// this module's (`crate::notes::drop_conversation_notes`).

use crate::notes;
use crate::state::{now_ms, AppState};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

const DATA_PATH: &str = "data/conversations.json";

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Store {
    conversations: Vec<Conversation>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Conversation {
    id: String,
    title: String,
    created_at: u64,
    updated_at: u64,
    messages: Vec<Value>,
    /// LLM-labelled reasoning chunks, newest last (task 0125).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    thoughts: Vec<Value>,
    /// `title` is an LLM-chosen topic rather than the first prompt's words
    /// (task 0141): until it is set, the tab shows `Topic #N`.
    #[serde(default)]
    titled: bool,
}

#[derive(Deserialize)]
struct ConversationBody {
    title: Option<String>,
    messages: Option<Vec<Value>>,
    thoughts: Option<Vec<Value>>,
    titled: Option<bool>,
}

pub(crate) async fn load_store() -> Store {
    match tokio::fs::read_to_string(DATA_PATH).await {
        Ok(txt) => serde_json::from_str(&txt).unwrap_or_default(),
        Err(_) => Store::default(),
    }
}

async fn save_store(store: &Store) -> Result<(), String> {
    if let Some(parent) = PathBuf::from(DATA_PATH).parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    let txt = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    tokio::fs::write(DATA_PATH, txt).await.map_err(|e| e.to_string())
}

async fn list_conversations(State(state): State<AppState>) -> Response {
    let store = state.store.lock().await;
    Json(store.conversations.clone()).into_response()
}

async fn get_conversation(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let store = state.store.lock().await;
    match store.conversations.iter().find(|c| c.id == id) {
        Some(c) => Json(c.clone()).into_response(),
        None => (StatusCode::NOT_FOUND, "no such conversation").into_response(),
    }
}

async fn create_conversation(State(state): State<AppState>, Json(body): Json<ConversationBody>) -> Response {
    let mut store = state.store.lock().await;
    let conv = Conversation {
        id: uuid::Uuid::new_v4().to_string(),
        title: body.title.unwrap_or_else(|| "New chat".to_string()),
        created_at: now_ms(),
        updated_at: now_ms(),
        messages: body.messages.unwrap_or_default(),
        thoughts: body.thoughts.unwrap_or_default(),
        // Task 00193: a book-opened conversation is titled by its book from
        // the first moment (the tab carries the book's name, Topic N never
        // shows) — the caller may say so at creation.
        titled: body.titled.unwrap_or(false),
    };
    store.conversations.push(conv.clone());
    if let Err(e) = save_store(&store).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, e).into_response();
    }
    (StatusCode::CREATED, Json(conv)).into_response()
}

async fn update_conversation(State(state): State<AppState>, Path(id): Path<String>, Json(body): Json<ConversationBody>) -> Response {
    let mut store = state.store.lock().await;
    let conv = match store.conversations.iter_mut().find(|c| c.id == id) {
        Some(c) => c,
        None => return (StatusCode::NOT_FOUND, "no such conversation").into_response(),
    };
    if let Some(t) = body.title {
        conv.title = t;
    }
    if let Some(m) = body.messages {
        conv.messages = m;
    }
    if let Some(t) = body.thoughts {
        conv.thoughts = t;
    }
    if let Some(t) = body.titled {
        conv.titled = t;
    }
    conv.updated_at = now_ms();
    let out = conv.clone();
    if let Err(e) = save_store(&store).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, e).into_response();
    }
    Json(out).into_response()
}

async fn delete_conversation(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let mut store = state.store.lock().await;
    let before = store.conversations.len();
    store.conversations.retain(|c| c.id != id);
    if store.conversations.len() == before {
        return (StatusCode::NOT_FOUND, "no such conversation").into_response();
    }
    if let Err(e) = save_store(&store).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, e).into_response();
    }
    drop(store);
    // Task 00196: the closing of a conversation takes its own notes with it, and the
    // rule for which notes those are lives with the notes store.
    if let Err(e) = notes::drop_conversation_notes(&state.notes, &id).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, e).into_response();
    }
    StatusCode::NO_CONTENT.into_response()
}

pub(crate) fn routes() -> axum::Router<AppState> {
    axum::Router::new().route(
        "/api/conversations",
        axum::routing::get(list_conversations).post(create_conversation),
    )
    .route(
        "/api/conversations/{id}",
        axum::routing::get(get_conversation)
            .put(update_conversation)
            .delete(delete_conversation),
    )
}