// Study Notes (task 00166 → 00196): the store, the routes that read and write it,
// and the rule for which notes a conversation's bar shows.
//
// Its own module because it is a second persistence with its own file, its own
// record shape and its own query rule — `data/study_notes.json` beside
// `data/conversations.json`, not a second half of the conversation store
// (task 00233, `Agents.md` → *Engineering Awareness*).

use crate::state::{now_ms, AppState};
use axum::{
    extract::{Path, RawQuery, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::PathBuf;
use tokio::sync::Mutex;

/// Study Notes live beside the conversations, on the same relative path and by the
/// same route shape (task 00166 / `docs/UI_Preferences.md` §4). Browser storage is not
/// the store: a note the reader wrote about a document has to survive a restart.
const NOTES_PATH: &str = "data/study_notes.json";

/// A Study Note (task 00166). `anchor` is what makes a note attachable to one of
/// the checkmarked elements from 00165: it names the conversation, the message and
/// the block, and carries the block's own text so the note still reads if the
/// conversation has moved on.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct NoteAnchor {
    conversation: Option<String>,
    message: u64,
    block: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    quote: Option<String>,
}

/// Task 00196: **a note belongs to the conversation it was taken in.** The anchor
/// already named one (`App.svelte`'s `takeNote` writes `conversation: activeId`), so
/// the field the store was missing was the one the note's own attachment implies.
///
/// `None` is a real state and not a broken one: a note written with no conversation
/// open, and every stored note that predates the field. Such a note is **listed in
/// its own labelled group**, never dropped — `#[serde(default)]` is what lets an old
/// file load at all, and the listing is what keeps it readable.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Note {
    id: String,
    text: String,
    created_at: u64,
    updated_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    conversation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    anchor: Option<NoteAnchor>,
}

#[derive(Deserialize)]
struct NoteBody {
    text: Option<String>,
    anchor: Option<NoteAnchor>,
    /// The conversation on screen when the note was taken. Absent or blank means no
    /// conversation, and the anchor's own conversation is the fallback — an anchored
    /// note is attached to a place, so it is never left untied by a missing field.
    conversation: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct NotesStore {
    notes: Vec<Note>,
}

pub(crate) async fn load_notes() -> NotesStore {
    match tokio::fs::read_to_string(NOTES_PATH).await {
        Ok(txt) => serde_json::from_str(&txt).unwrap_or_default(),
        Err(_) => NotesStore::default(),
    }
}

async fn save_notes(store: &NotesStore) -> Result<(), String> {
    if let Some(parent) = PathBuf::from(NOTES_PATH).parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    let txt = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    tokio::fs::write(NOTES_PATH, txt).await.map_err(|e| e.to_string())
}

/// One `key=value` pair out of a raw query string. Hand-parsed rather than taken
/// through an extractor because the only parameter is a conversation id — a UUID —
/// so there is nothing to percent-decode.
fn query_param(query: Option<&str>, key: &str) -> Option<String> {
    let found = query?.split('&').find(|pair| pair.starts_with(&format!("{key}=")))?;
    let value = found[key.len() + 1..].trim();
    if value.is_empty() {
        return None;
    }
    Some(value.to_string())
}

/// Split the store into **the notes of one conversation** and **the notes with no
/// conversation at all**. Pure, so the rule is testable off the server, and it is the
/// whole of task 00196's rule: the bar is a conversation's bar, and the untied notes
/// are listed beside it rather than dropped or repeated.
fn notes_split(store: &NotesStore, conversation: Option<&str>) -> (Vec<Note>, Vec<Note>) {
    let own = match conversation {
        Some(id) => store
            .notes
            .iter()
            .filter(|n| n.conversation.as_deref() == Some(id))
            .cloned()
            .collect(),
        // No conversation on screen: nothing is attached to it, so the list is empty.
        None => Vec::new(),
    };
    let unattached = store
        .notes
        .iter()
        .filter(|n| n.conversation.is_none())
        .cloned()
        .collect();
    (own, unattached)
}

/// Task 00196: a conversation's notes are that conversation's, so closing it takes
/// them with it — `docs/UI_Preferences.md` §11, nothing is left pointing at nothing. Only
/// the notes it owns: a note with no conversation belongs to no conversation, so no
/// conversation's closing can take it.
///
/// Kept here rather than in the conversations route so the store's own file is
/// written only by this module; `Err` means the notes changed but the write failed.
pub(crate) async fn drop_conversation_notes(
    notes: &Mutex<NotesStore>,
    id: &str,
) -> Result<(), String> {
    let mut store = notes.lock().await;
    let before = store.notes.len();
    store.notes.retain(|n| n.conversation.as_deref() == Some(id));
    if store.notes.len() != before && save_notes(&store).await.is_err() {
        return Err("notes were not cleaned up".to_string());
    }
    Ok(())
}

/// `GET /api/study-notes?conversation=<id>` answers with the notes the bar for that
/// conversation shows. With no parameter it answers with the untied ones only — the
/// store is not handed over whole, because the bar is not the whole store (§5 puts the
/// rule here, not in a browser-side filter).
async fn list_notes(State(state): State<AppState>, RawQuery(query): RawQuery) -> Response {
    let conversation = query_param(query.as_deref(), "conversation");
    let store = state.notes.lock().await;
    let (notes, unattached) = notes_split(&store, conversation.as_deref());
    Json(json!({ "conversation": conversation, "notes": notes, "unattached": unattached }))
        .into_response()
}

async fn create_note(State(state): State<AppState>, Json(body): Json<NoteBody>) -> Response {
    let text = body.text.unwrap_or_default();
    if text.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "a note needs text").into_response();
    }
    let conversation = body
        .conversation
        .filter(|c| !c.trim().is_empty())
        .or_else(|| body.anchor.as_ref().and_then(|a| a.conversation.clone()));
    let mut store = state.notes.lock().await;
    let note = Note {
        id: uuid::Uuid::new_v4().to_string(),
        text,
        created_at: now_ms(),
        updated_at: now_ms(),
        conversation,
        anchor: body.anchor,
    };
    store.notes.push(note.clone());
    if let Err(e) = save_notes(&store).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, e).into_response();
    }
    (StatusCode::CREATED, Json(note)).into_response()
}

/// Delete is a real delete on the store, not a UI-only hide (`docs/UI_Preferences.md` §4).
async fn delete_note(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let mut store = state.notes.lock().await;
    let before = store.notes.len();
    store.notes.retain(|n| n.id != id);
    if store.notes.len() == before {
        return (StatusCode::NOT_FOUND, "no such note").into_response();
    }
    if let Err(e) = save_notes(&store).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, e).into_response();
    }
    StatusCode::NO_CONTENT.into_response()
}

pub(crate) fn routes() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/study-notes", axum::routing::get(list_notes).post(create_note))
        .route("/api/study-notes/{id}", axum::routing::delete(delete_note))
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- Task 00196: a note belongs to a conversation ----

    fn note(id: &str, conversation: Option<&str>) -> Note {
        Note {
            id: id.to_string(),
            text: id.to_string(),
            created_at: 0,
            updated_at: 0,
            conversation: conversation.map(String::from),
            anchor: None,
        }
    }

    #[test]
    fn a_note_loads_without_the_conversation_field() {
        // The shape every stored note had before the field existed. `#[serde(default)]`
        // is what makes it load rather than fail the whole file.
        let store: NotesStore =
            serde_json::from_str(r#"{"notes":[{"id":"a","text":"t","created_at":0,"updated_at":0}]}"#)
                .unwrap();
        assert_eq!(store.notes.len(), 1);
        assert_eq!(store.notes[0].conversation, None);
    }

    #[test]
    fn a_conversations_own_notes_and_nothing_else() {
        let store = NotesStore {
            notes: vec![note("a1", Some("A")), note("b1", Some("B")), note("free", None)],
        };
        let (own, unattached) = notes_split(&store, Some("A"));
        assert_eq!(own.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["a1"]);
        assert_eq!(unattached.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["free"]);
    }

    #[test]
    fn with_no_conversation_open_the_list_is_empty_and_the_free_notes_are_still_listed() {
        let store = NotesStore {
            notes: vec![note("a1", Some("A")), note("free", None)],
        };
        let (own, unattached) = notes_split(&store, None);
        assert!(own.is_empty(), "nothing is attached to no conversation");
        assert_eq!(unattached.len(), 1, "a free note is never dropped");
    }

    #[test]
    fn an_unknown_conversation_reads_as_empty_not_as_everything() {
        let store = NotesStore {
            notes: vec![note("a1", Some("A")), note("free", None)],
        };
        let (own, _) = notes_split(&store, Some("C"));
        assert!(own.is_empty());
    }

    #[test]
    fn the_query_parameter_is_read_and_an_empty_one_reads_as_none() {
        assert_eq!(query_param(Some("conversation=A"), "conversation").as_deref(), Some("A"));
        assert_eq!(query_param(Some("x=1&conversation=B"), "conversation").as_deref(), Some("B"));
        assert_eq!(query_param(Some("conversation="), "conversation"), None);
        assert_eq!(query_param(None, "conversation"), None);
        assert_eq!(query_param(Some("conversationX=A"), "conversation"), None);
    }
}