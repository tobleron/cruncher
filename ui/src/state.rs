// The server's shared plumbing: the state every handler is handed, the project root
// the on-disk routes resolve against, and the clock the JSON stores stamp their rows
// with.
//
// Split out of `main.rs` (task 00233) so a route module can name the state without
// naming the router that owns it — the composition root and the plumbing it passes
// to handlers are two reasons to change a file.

use crate::conversations::Store;
use crate::dictionary::Dictionary;
use crate::notes::NotesStore;
use crate::jobs::JobState;
use reqwest::Client;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) client: Client,
    pub(crate) store: Arc<Mutex<Store>>,
    pub(crate) notes: Arc<Mutex<NotesStore>>,
    pub(crate) jobs: Arc<Mutex<HashMap<String, JobState>>>,
    /// Effective LiteLLM gateway base URL (Settings-editable, task 00203).
    pub(crate) provider_base: Arc<std::sync::Mutex<String>>,
    /// The bound Oxford dictionary, parsed once at startup (task `00313`); `None` when
    /// `DATA_CRUNCHER_DICTIONARY` binds nothing loadable, which the route states.
    pub(crate) dictionary: Arc<Option<Dictionary>>,
    pub(crate) port: u16,
}

/// The server runs from `ui/`, so the project root is one level up.
pub(crate) fn project_root() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_default()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default()
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}