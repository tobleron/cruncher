// The job runner: an upload is stored under `data/input/`, the pipeline runs on it in the
// background, and the board polls what it did (tasks 0130, 00203, 00244).
//
// Split out of `main.rs` (task 00233). Running a process is a different reason to
// change a file than answering a request with a payload: it holds the environment the
// pipeline is configured with, the progress file it mirrors to, and the ranking the
// board reads. Where the binary comes from is `crate::pipeline`.
//
// The runs are the CLI's own commands: an upload is `crunch data/input/<file>`, a summarising
// run is `crunch --summarize-entry <entry>`. Both mirror their progress to the same file,
// so the board shows a bar for either.
//
// Runs are **queued, bounded and ordered** (task `00297`): at most
// [`concurrency_bound`] pipeline processes run at once — the batch's own bound
// (`DATA_CRUNCHER_JOBS`, else `min(4, CPUs)`, floored at one, the CLI batch's rule) —
// because the bound is on pipeline processes, while the model calls inside them
// already serialise at the endpoint's one slot. Waiting jobs dispatch
// shortest-estimate-first (`00261`'s figure, parsed from `crunch --estimate`),
// ties broken by submission order, so a clean book is ready while a blurred one
// is still queued behind it. The queue itself lives in this module (one
// dispatcher loop); the board (`state.jobs`) holds every job's stated position.

use crate::library::safe_entry_name;
use crate::pipeline::{self, Pipeline};
use crate::provider::{current_base, first_upstream_model, upstream_key};
use crate::state::{now_ms, project_root, AppState};
use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct JobState {
    /// `queued`, `running` or `done` (task `00297` — the board once had only the last two,
    /// so a waiting job and a running one were indistinguishable in the payload).
    status: String,
    exit: Option<i32>,
    log: String,
    /// The uploaded file this job processes — the job board shows it.
    file: String,
    /// Where the pipeline mirrors its progress JSON while it runs. Kept out of
    /// the API payload; handlers read it on demand.
    #[serde(skip)]
    progress_path: Option<PathBuf>,
    /// `00261`'s estimate for this job in seconds (uploads), or the chapter-priced
    /// figure for a summarising run — `None` when no estimate could be taken, which
    /// the queue orders last rather than guessing at.
    #[serde(default)]
    estimate_secs: Option<f64>,
    /// When the run actually started, epoch ms; the board's elapsed derives from it.
    #[serde(default)]
    started_at_ms: Option<u64>,
    /// When the job entered the queue, epoch ms.
    #[serde(default)]
    queued_at_ms: u64,
    /// Submission order — the queue's tie-break when estimates are equal or absent.
    #[serde(default)]
    seq: u64,
}

/// Read a job's mirrored progress JSON, if the pipeline has written one yet.
/// (`std::path::Path` is qualified because axum's extractor already imports a
/// type of that name.)
fn read_progress(path: Option<&std::path::Path>) -> Option<Value> {
    let raw = std::fs::read_to_string(path?).ok()?;
    serde_json::from_str::<Value>(&raw).ok()
}

/// One run waiting for a free slot: everything [`launch`] needs to start it, held until
/// [`dispatch`] picks it. The board's own record of the job lives in `state.jobs`.
struct Pending {
    id: String,
    pipeline: Pipeline,
    arguments: Vec<String>,
    estimate_secs: Option<f64>,
    seq: u64,
}

/// What the queue's one dispatcher loop is told: a run arrived, or a slot freed.
/// The dispatcher owns the waiting list itself (no shared queue state to lock),
/// and runners report completion back over this channel instead of calling in —
/// which is also what keeps the future types finite: dispatch spawns launch,
/// launch's runner signals the channel, and neither names the other's future.
enum QueueEvent {
    Register(Pending),
    Finished,
}

type QueueTx = tokio::sync::mpsc::Sender<QueueEvent>;

/// The dispatcher channel, started on first use with the state of that call —
/// module state, not `AppState`: the queue is one server's behaviour (`00297`),
/// and keeping it here leaves the shared state untouched.
fn queue_tx(state: &AppState) -> QueueTx {
    static QUEUE: std::sync::OnceLock<QueueTx> = std::sync::OnceLock::new();
    QUEUE
        .get_or_init(|| {
            let (tx, rx) = tokio::sync::mpsc::channel(64);
            tokio::spawn(dispatcher(state.clone(), rx));
            tx
        })
        .clone()
}

/// Submission counter — the FIFO tie-break behind the estimate ordering.
static NEXT_SEQ: AtomicU64 = AtomicU64::new(1);

/// The concurrency bound from its two inputs: `DATA_CRUNCHER_JOBS` when it parses,
/// else `min(4, CPUs)` — the CLI batch's precedence (`crates/cli/src/commands/batch.rs`),
/// floored at one either way.
fn bound_from(configured: Option<&str>, cpus: usize) -> usize {
    let workers = configured
        .and_then(|raw| raw.trim().parse::<i64>().ok())
        .unwrap_or_else(|| (cpus as i64).min(4));
    usize::try_from(workers).unwrap_or(1).max(1)
}

/// How many pipeline runs may be going at once. The bound is on processes: the CPU-bound
/// stages parallelise across books, and the model calls inside each run already serialise
/// at the endpoint's one slot (`00297` step 2 — which bound applies when).
fn concurrency_bound() -> usize {
    let cpus = std::thread::available_parallelism().map(|count| count.get()).unwrap_or(1);
    bound_from(std::env::var("DATA_CRUNCHER_JOBS").ok().as_deref(), cpus)
}

/// Parse a duration in `phases::human`'s printed shape (`42 s`, `25 m 16 s`, `5 h 52 m`,
/// `2 d 2 h`) back to seconds — the inverse of the only form `crunch --estimate` prints.
/// Anything else (including a non-finite amount) is `None`, never a guessed figure.
fn parse_human_duration(text: &str) -> Option<f64> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.is_empty() || !tokens.len().is_multiple_of(2) {
        return None;
    }
    let mut total = 0.0;
    for pair in tokens.chunks(2) {
        let amount: f64 = pair[0].parse().ok()?;
        if !amount.is_finite() {
            return None;
        }
        let multiplier = match pair[1] {
            "s" => 1.0,
            "m" => 60.0,
            "h" => 3600.0,
            "d" => 86400.0,
            _ => return None,
        };
        total += amount * multiplier;
    }
    Some(total)
}

/// The `00261` estimate for one uploaded file, in seconds: the CLI's own figure,
/// parsed from its printed total. A failed or unparseable estimate is `None` —
/// the job still queues, ordered last among the unestimated.
fn estimate_seconds(pipeline: &Pipeline, target: &str) -> Option<f64> {
    let output = pipeline
        .command(&["--estimate".to_string(), target.to_string()])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let total = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("Total:").map(str::trim))?;
    parse_human_duration(total)
}

/// The queue ordering key: estimated seconds, with the unestimated after every
/// estimated job (`00297` step 1: shortest first, so usable books come early).
fn order_key(estimate_secs: Option<f64>) -> f64 {
    estimate_secs.unwrap_or(f64::INFINITY)
}

/// Which pending run goes next: the shortest estimate, ties broken by submission
/// order. Pure over `(estimate, seq)` pairs so the ordering is testable without
/// a pipeline binary.
fn pick_next<T>(pending: &[T], key: impl Fn(&T) -> (Option<f64>, u64)) -> Option<usize> {
    pending
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            let (estimate_a, seq_a) = key(a);
            let (estimate_b, seq_b) = key(b);
            order_key(estimate_a)
                .partial_cmp(&order_key(estimate_b))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(seq_a.cmp(&seq_b))
        })
        .map(|(index, _)| index)
}

/// Register one run on the job board and queue it. Two run shapes share this
/// (task 00245): an upload runs `crunch data/input/<file>`, a summarising run runs
/// `crunch --summarize-entry <entry>`. What differs is the command line; the
/// environment, the progress file and the job the board reads are the same.
///
/// The job enters as `queued`; the dispatcher starts it at once when a slot
/// is free, or leaves it waiting — the state the board now shows instead of
/// pretending every submitted job is already running.
///
/// `label` is what the board shows — the upload's file name, or the entry name.
async fn start_run(
    state: AppState,
    pipeline: Pipeline,
    arguments: Vec<String>,
    label: String,
    estimate_secs: Option<f64>,
) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    let seq = NEXT_SEQ.fetch_add(1, Ordering::Relaxed);
    // The pipeline mirrors its progress to this file while it runs (task 0130), so the
    // job board can poll it without parsing stdout. Both runs write one: the summarising
    // command mirrors its per-section passes into the same payload shape (task 00244).
    let progress_path = std::env::temp_dir().join(format!("datacruncher_job_{id}.json"));
    state.jobs.lock().await.insert(
        id.clone(),
        JobState {
            status: "queued".into(),
            exit: None,
            log: String::new(),
            file: label.clone(),
            progress_path: Some(progress_path),
            estimate_secs,
            started_at_ms: None,
            queued_at_ms: now_ms(),
            seq,
        },
    );
    let _ = queue_tx(&state)
        .send(QueueEvent::Register(Pending {
            id: id.clone(),
            pipeline,
            arguments,
            estimate_secs,
            seq,
        }))
        .await;
    id
}

/// The queue's one loop: own the waiting list, and whenever a run arrives or
/// a slot frees, fill the free slots shortest-estimate-first. Launches are
/// detached spawns — the status flip taken here is what the bound reads, so
/// slot filling never waits on one launch's environment resolution.
async fn dispatcher(state: AppState, mut rx: tokio::sync::mpsc::Receiver<QueueEvent>) {
    let mut waiting: Vec<Pending> = Vec::new();
    while let Some(event) = rx.recv().await {
        if let QueueEvent::Register(pending) = event {
            waiting.push(pending);
        }
        loop {
            let running = {
                let jobs = state.jobs.lock().await;
                jobs.values().filter(|job| job.status == "running").count()
            };
            if running >= concurrency_bound() {
                break;
            }
            let Some(index) = pick_next(&waiting, |p| (p.estimate_secs, p.seq)) else { break; };
            let next = waiting.remove(index);
            {
                let mut jobs = state.jobs.lock().await;
                if let Some(job) = jobs.get_mut(&next.id) {
                    job.status = "running".into();
                    job.started_at_ms = Some(now_ms());
                }
            }
            tokio::spawn(launch(state.clone(), next, queue_tx(&state)));
        }
    }
}

/// Spawn one queued run: resolve the summariser's environment as [`start_run`]
/// always did, run the command, record the outcome on the job that queued it,
/// then signal the dispatcher that its slot freed.
async fn launch(state: AppState, next: Pending, tx: QueueTx) {
    let Pending { id, pipeline, arguments, .. } = next;
    let progress_path = std::env::temp_dir().join(format!("datacruncher_job_{id}.json"));
    let jobs = state.jobs.clone();
    // Point the run's summarizer at the backend this relay serves, unless the user
    // already configured DATA_CRUNCHER_LLM_* explicitly.
    let mut base = std::env::var("DATA_CRUNCHER_LLM_BASE_URL").ok();
    if base.is_none() {
        // Task 00203: the Settings gateway (persisted, or env at startup) is
        // the backend this relay serves — the summarizer follows it.
        let b = current_base(&state);
        let b = b.trim_end_matches('/').to_string();
        base = Some(if b.ends_with("/v1") { b } else { format!("{b}/v1") });
    }
    let api_key = std::env::var("DATA_CRUNCHER_LLM_API_KEY").ok().or_else(upstream_key);
    let model = match std::env::var("DATA_CRUNCHER_LLM_MODEL").ok() {
        Some(m) => Some(m),
        None => first_upstream_model(&state.client, &current_base(&state)).await,
    };
    tokio::spawn(async move {
        let progress_for_job = progress_path.clone();
        let result = tokio::task::spawn_blocking(move || {
            let mut cmd = pipeline.command(&arguments);
            if let Some(b) = base { cmd.env("DATA_CRUNCHER_LLM_BASE_URL", b); }
            if let Some(k) = api_key { cmd.env("DATA_CRUNCHER_LLM_API_KEY", k); }
            if let Some(m) = model { cmd.env("DATA_CRUNCHER_LLM_MODEL", m); }
            cmd.env("DATA_CRUNCHER_PROGRESS_FILE", &progress_for_job);
            cmd.output()
        })
        .await;
        let (exit, log) = match result {
            Ok(Ok(o)) => {
                let mut full = String::from_utf8_lossy(&o.stdout).to_string();
                full.push_str(&String::from_utf8_lossy(&o.stderr));
                let taken: String = full
                    .chars()
                    .skip(full.chars().count().saturating_sub(2000))
                    .collect();
                (o.status.code(), taken)
            }
            Ok(Err(e)) => (Some(-1), e.to_string()),
            Err(e) => (Some(-1), e.to_string()),
        };
        // the run is over: drop the progress file, record the outcome on the
        // job that queued (keeping its estimate and timestamps), and dispatch
        // the next waiting job into the freed slot.
        let _ = std::fs::remove_file(&progress_path);
        {
            let mut jobs = jobs.lock().await;
            if let Some(job) = jobs.get_mut(&id) {
                job.status = "done".into();
                job.exit = exit;
                job.log = log;
                job.progress_path = None;
            }
        }
        // The slot is free: tell the dispatcher, which launches the next
        // waiting job into it. Signalled, not called — the runner never
        // awaits the dispatcher's future.
        let _ = tx.send(QueueEvent::Finished).await;
    });
}

/// Store an upload under data/input/ and run the pipeline on it in the
/// background; job status is polled from /api/library/jobs/<id>.
async fn upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let name = headers
        .get("x-filename")
        .and_then(|v| v.to_str().ok())
        .map(|s| PathBuf::from(s).file_name().unwrap_or_default().to_string_lossy().to_string())
        .unwrap_or_else(|| "upload.bin".to_string());
    let safe: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .collect();
    if safe.is_empty() {
        return (StatusCode::BAD_REQUEST, "bad filename").into_response();
    }
    let root = project_root();
    if let Err(e) = std::fs::create_dir_all(root.join("data").join("input")) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    if let Err(e) = std::fs::write(root.join("data").join("input").join(&safe), &body) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    // The binary is resolved before the job exists: a server with no build should answer
    // with the command that fills it rather than queue a run that can only fail.
    let pipeline = match pipeline::resolve() {
        Ok(pipeline) => pipeline,
        Err(error) => return (StatusCode::SERVICE_UNAVAILABLE, error).into_response(),
    };
    // The estimate the queue orders by (`00261`): the CLI's own figure for this
    // file, taken before the job exists so dispatch can rank it immediately.
    // The estimate's reading pass is text-only and takes seconds; a failure
    // leaves the job unestimated, queued last rather than unqueued.
    let estimate_target = format!("data/input/{safe}");
    let estimate_pipeline = pipeline.clone();
    let estimate_secs = tokio::task::spawn_blocking(move || {
        estimate_seconds(&estimate_pipeline, &estimate_target)
    })
    .await
    .ok()
    .flatten();
    let id = start_run(state, pipeline, vec![format!("data/input/{safe}")], safe.clone(), estimate_secs).await;
    (StatusCode::CREATED, Json(json!({ "id": id, "file": safe }))).into_response()
}

/// Start a summarising run for an entry the archive already holds (task 00245).
///
/// An upload runs `crunch data/input/<file>`, which **skips** a checksum already archived —
/// "Document already archived … Skipping processing" — so through the UI the only way to
/// summarise a book was to upload it again, and with `--force` that supersedes the entry it
/// has. This runs the summariser directly on the entry instead: it writes `summaries/`
/// into the entry and leaves the checksum, `map.yaml`, `chunks_adoc/` and
/// `data/archive/_superseded/` alone.
///
/// One run per entry: a second start is reported as a conflict, not queued twice, because
/// both runs would write the same `summaries/` directory. A queued run counts — two
/// starts for one entry conflict in either state (`00297`).
async fn summarise(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Response {
    if !safe_entry_name(&name) {
        return (StatusCode::BAD_REQUEST, "bad entry name").into_response();
    }
    let root = project_root();
    let entry = root.join("data").join("archive").join(&name);
    // **The derived copy, and the canonical directory when the entry carries none** (task `00336`, leg C) —
    // `library::chunk_dir` is the one place the choice is made, so a run counts the chapters the app reads.
    if !entry.join(crate::library::chunk_dir(&entry)).is_dir() {
        return (StatusCode::NOT_FOUND, "no chunks for this entry").into_response();
    }
    let pipeline = match pipeline::resolve() {
        Ok(pipeline) => pipeline,
        Err(error) => return (StatusCode::SERVICE_UNAVAILABLE, error).into_response(),
    };
    let already_running = {
        state.jobs.lock().await
            .iter()
            .any(|(_, job)| (job.status == "running" || job.status == "queued") && job.file == name)
    };
    if already_running {
        return (StatusCode::CONFLICT, "a run is already going for this entry").into_response();
    }
    // The queue figure for a summarising run: one measured summarising request
    // per chapter (300 s, `phases::Rates::chapter`'s provenance in `00215`),
    // counted off the entry's own chunks.
    let chapters = std::fs::read_dir(entry.join(crate::library::chunk_dir(&entry)))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "md"))
                .count()
        })
        .unwrap_or(0);
    let estimate_secs = (chapters > 0).then_some(chapters as f64 * 300.0);
    let id = start_run(state, pipeline, vec!["--summarize-entry".to_string(), name.clone()], name.clone(), estimate_secs).await;
    (StatusCode::CREATED, Json(json!({ "id": id, "entry": name }))).into_response()
}

/// The job board (sidebar, task 0130): every processing job with its live
/// progress. Running jobs come first, then the queue in dispatch order
/// (shortest estimate first, `00297`), then the finished. Each job carries
/// its estimate, its elapsed seconds once running, and — while queued —
/// how many jobs dispatch ahead of it.
async fn jobs(State(state): State<AppState>) -> Response {
    let jobs = state.jobs.lock().await;
    let mut queued: Vec<(f64, u64, &String)> = jobs
        .iter()
        .filter(|(_, job)| job.status == "queued")
        .map(|(id, job)| (order_key(job.estimate_secs), job.seq, id))
        .collect();
    queued.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.cmp(&b.1))
    });
    let ahead: std::collections::HashMap<&str, usize> = queued
        .iter()
        .enumerate()
        .map(|(index, (_, _, id))| (id.as_str(), index))
        .collect();
    let now = now_ms();
    let mut list: Vec<(u8, Value)> = Vec::new();
    for (id, j) in jobs.iter() {
        let rank = match j.status.as_str() {
            "running" => 0,
            "queued" => 1,
            _ => 2,
        };
        list.push((
            rank,
            json!({
                "id": id,
                "file": j.file,
                "status": j.status,
                "exit": j.exit,
                "progress": read_progress(j.progress_path.as_deref()),
                "estimate_secs": j.estimate_secs,
                "elapsed_secs": j.started_at_ms.map(|started| now.saturating_sub(started) as f64 / 1000.0),
                "queued_ahead": ahead.get(id.as_str()).copied(),
                "seq": j.seq,
            }),
        ));
    }
    list.sort_by_key(|a| a.0);
    Json(json!({ "jobs": list.into_iter().map(|(_, v)| v).collect::<Vec<_>>() })).into_response()
}

async fn job(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let jobs = state.jobs.lock().await;
    match jobs.get(&id) {
        Some(j) => Json(j.clone()).into_response(),
        None => (StatusCode::NOT_FOUND, "no such job").into_response(),
    }
}

/// The job routes. An upload is the POST side of `/api/library`, and the library
/// module owns the group it is mounted in (`crate::library::routes`), so the upload
/// router is handed over rather than registered here.
pub(crate) fn routes() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/library/jobs/{id}", axum::routing::get(job))
        .route("/api/jobs", axum::routing::get(jobs))
}

pub(crate) fn upload_router() -> axum::routing::MethodRouter<AppState> {
    axum::routing::post(upload)
}

pub(crate) fn summarise_router() -> axum::routing::MethodRouter<AppState> {
    axum::routing::post(summarise)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_durations_parse_back_and_garbage_does_not() {
        // `phases::rates::human`'s printed bands, inverted.
        assert_eq!(parse_human_duration("42 s"), Some(42.0));
        assert_eq!(parse_human_duration("25 m 16 s"), Some(1516.0));
        assert_eq!(parse_human_duration("5 h 52 m"), Some(5.0 * 3600.0 + 52.0 * 60.0));
        assert_eq!(parse_human_duration("2 d 2 h"), Some(2.0 * 86400.0 + 2.0 * 3600.0));
        assert_eq!(parse_human_duration(""), None);
        assert_eq!(parse_human_duration("soon"), None);
        assert_eq!(parse_human_duration("5"), None);
        assert_eq!(parse_human_duration("NaN s"), None, "a non-finite amount is not a figure");
        assert_eq!(parse_human_duration("5 fortnights"), None);
    }

    #[test]
    fn the_bound_is_the_batch_precedence_floored_at_one() {
        assert_eq!(bound_from(Some("2"), 16), 2);
        assert_eq!(bound_from(Some(" 3 "), 16), 3);
        assert_eq!(bound_from(Some("0"), 16), 1, "floored at one");
        assert_eq!(bound_from(Some("-3"), 16), 1, "floored at one");
        assert_eq!(bound_from(None, 16), 4, "min(4, CPUs)");
        assert_eq!(bound_from(None, 2), 2);
        assert_eq!(bound_from(Some("junk"), 16), 4, "an unparseable variable falls back like the CLI's");
    }

    #[test]
    fn the_shortest_estimate_goes_next_and_the_unestimated_go_last() {
        // (estimate, seq) pairs: a blurred book submitted first, a clean one second,
        // an unestimated one third, a second clean one fourth.
        let pending: [(Option<f64>, u64); 4] = [(Some(18000.0), 1), (Some(5.0), 2), (None, 3), (Some(5.0), 4)];
        let first = pick_next(&pending, |pair| *pair).expect("a next job");
        assert_eq!(first, 1, "the clean book jumps the blurred one");
        let mut rest: Vec<(Option<f64>, u64)> = pending.to_vec();
        rest.remove(first);
        assert_eq!(pick_next(&rest, |pair| *pair), Some(2), "equal estimates break by submission order");
        let rest: Vec<(Option<f64>, u64)> = rest.into_iter().filter(|pair| pair.1 != 4).collect();
        assert_eq!(pick_next(&rest, |pair| *pair), Some(0), "the unestimated go after every estimated job");
        assert_eq!(pick_next::<(Option<f64>, u64)>(&[], |pair| *pair), None);
    }
}
