//! The model endpoint (task 00244, Phase 7).
//!
//! One home for the completion call, which three stages used to carry as private copies:
//! `_python_scripts/summarizing/summarize.py`'s `_complete`, `_python_scripts/chat/llm.py`'s
//! `complete_with_retry` and `_python_scripts/processing/editorial.py`'s own request. They agree on the
//! endpoint and disagree on what a failure means, so this module keeps both halves apart:
//! the **request** (model, messages, temperature, optional token cap) and the **taxonomy of
//! failure**, which decides whether a retry is allowed.
//!
//! The retry rule is the measured one (task `0217`, recorded in the Phase 5 note): a transient
//! HTTP status or a connection error is retried with a doubling wait, and a **timeout is not** —
//! a request that already burned the whole budget will almost certainly burn it again, and
//! retrying turned one slow section into ~900 s.

/// **The keypoint request** (task `00294`) — the subjects a book turns on, asked per stretch of pages.
///
/// The same split [`vision`] carries: the request lives here and the record, the parse and the grounding live in
/// `chunk::keypoints`, so the endpoint's shape is one file's concern and the measurement is another's.
pub mod keypoints;

/// **The picture leg** (task `00289`) — a picture on the wire and the two readings the redraw takes.
///
/// It is a separate file because [`Message`] and [`LlmError`] already carry the request and the taxonomy of
/// failure, and the encodings and the prompts are the other's concern.
pub mod vision;

use std::time::{Duration, Instant};

use serde::ser::{Serialize, Serializer};
use thiserror::Error;

/// One message of a completion request.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Message {
    pub role: String,
    pub content: Content,
}

/// **What a message says** (task `00289`): words, or words and a picture.
///
/// The endpoint carries images natively — `modalities.vision: true` on the resident model, measured
/// 2026-12-19, three days after the projector landed on disk — and an OpenAI-shaped request asks for a picture
/// as a content **array**. A message that carries no picture keeps the bare-string form it has always gone out
/// in, so every existing call site compiles unchanged and the wire is what it was for all of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// Plain text, sent as a JSON string.
    Text(String),
    /// A run of parts, sent as a JSON array — the shape an image turn takes.
    Parts(Vec<Part>),
}

/// One part of a message: a stretch of words, or a picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    Text(String),
    /// A picture as a `data:` URL ([`crate::vision::data_url`]).
    Image(String),
}

impl Part {
    /// A stretch of words.
    pub fn text(content: impl Into<String>) -> Self {
        Self::Text(content.into())
    }

    /// A picture as a `data:` URL ([`crate::vision::data_url`]).
    pub fn image(url: impl Into<String>) -> Self {
        Self::Image(url.into())
    }

    fn json(&self) -> serde_json::Value {
        match self {
            Part::Text(text) => serde_json::json!({ "type": "text", "text": text }),
            Part::Image(url) => serde_json::json!({ "type": "image_url", "image_url": { "url": url } }),
        }
    }
}

impl Serialize for Content {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            // **The bare string is kept**, because the endpoint reads a text-only message's content as one and
            // every call in the pipeline has always sent it that way.
            Content::Text(text) => serializer.serialize_str(text),
            Content::Parts(parts) => parts.iter().map(Part::json).collect::<Vec<_>>().serialize(serializer),
        }
    }
}

impl Message {
    pub fn system(content: impl Into<String>) -> Self {
        Self { role: "system".into(), content: Content::Text(content.into()) }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self { role: "user".into(), content: Content::Text(content.into()) }
    }

    /// **A turn that carries a picture** (task `00289`): the words first and the picture after, which is the
    /// order the endpoint reads a multi-part message in.
    pub fn image(text: impl Into<String>, picture: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: Content::Parts(vec![Part::Text(text.into()), Part::Image(picture.into())]),
        }
    }

    /// **A turn carrying several pictures and the words between them** (task `00403`, the reader's decision,
    // 2026-12-24: *"One batched pass after the cut, not pair by pair while the cut runs"*).
    ///
    /// **The reading is the cost and not the answer** — [`vision::READING`] measures **24.6 s** per call — so a pass
    /// over **4** pairs is one turn and not four, and every pair's picture travels in the same request. The parts keep
    /// their order, which is what makes the answer readable: the words name the pairs and each picture follows the
    /// words it belongs to.
    pub fn parts(parts: Vec<Part>) -> Self {
        Self { role: "user".into(), content: Content::Parts(parts) }
    }
}

/// Where the endpoint is and how to speak to it. The defaults are the Python ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub timeout: Duration,
    /// **Whether the endpoint is asked to think before it answers** (task `00374`, step 4).
    ///
    /// **The measurement is why, and it was the repair leg.** A reasoning model spends the answer budget on its
    /// thinking first: the same ask on the resident endpoint ran **1 392** characters of reasoning and **585**
    /// completion tokens with thinking on, and **291** characters of answer and **59** tokens with it off — the same
    /// answer, a tenth of the tokens. Measured on real lines: **0.9 s / 2.0 s / 2.5 s** against **11.7 s / 14.6 s /
    /// 11.1 s**. So a short line does not need a minute of thinking and the leg routes by the line's own length.
    ///
    /// **The default is `true`**, which is what the endpoint does today and what every earlier figure was taken
    /// with, so a caller that says nothing gets the behaviour it has always had. `DATA_CRUNCHER_LLM_THINKING=false`
    /// turns it off.
    pub thinking: bool,
}

/// **The model named when no endpoint answers**, and the reader's choice is why it is Gemma.
///
/// The reader, 2026-12-19: *"The Gemma4 will be the main model from now on and with its new vision capability
/// recently added it will be used for all sort of tasks as the default that any user of cruncher will use … it is
/// small, it is fast, and it is accurate and it has vision and the ctx is not bad up to 128k."* The reader,
/// 2026-12-21: *"If the gemma model is functioning well on all aspects, we need to re-instate it as default model for
/// cruncher since we have modifed that in documents yesterday."*
///
/// **This is the floor and not the usual answer.** [`Config::from_environment`] asks the endpoint first, so a machine
/// running another model runs that model and this name is never used; it lands only where nothing answers, which is
/// the last rung of the chain `00357` states.
pub const FLOOR_MODEL: &str = "Gemma-4-E4B-Q6_K_P";

/// **The wall-clock budget a model lookup is given**, and it is short because the lookup is not work.
///
/// A machine with no endpoint reachable should be told which variable would have prevented the failure rather than
/// wait for a five-minute timeout on a question the pipeline does not need answered.
pub const RESOLVE_SECONDS: u64 = 3;

impl Config {
    /// The environment, with `_python_scripts/summarizing/summarize.py`'s defaults:
    /// `DATA_CRUNCHER_LLM_BASE_URL` (`http://localhost:8080/v1`, trailing slash stripped),
    /// `DATA_CRUNCHER_LLM_MODEL` (**resolved from the endpoint**, then [`FLOOR_MODEL`]),
    /// `DATA_CRUNCHER_LLM_API_KEY` (`local`) and `DATA_CRUNCHER_LLM_TIMEOUT_SECONDS` (`300`, floored at one
    /// second). `DATA_CRUNCHER_LLM_THINKING` is read for the switch in [`Config::thinking`], which is `true` when the
    /// variable is absent.
    ///
    /// **The model is resolved from the endpoint and not named**, and the reason is `00357`'s precedence chain —
    /// a flag, then the environment, then the file, then resolution from the endpoint, then the floor. The pipeline
    /// named `granite` and the requirements file carried the gap beside it: *"Measured against it:
    /// `crates/llm/src/lib.rs:118` still defaults to `granite`."* A single-model server answers with whatever it
    /// holds, so the named string was a claim about a model nobody was running — measured 2026-12-21, the endpoint
    /// on this machine holds **Gemma-4-E4B-Q6_K_P** and the default said `granite`.
    pub fn from_environment() -> Self {
        let base_url = std::env::var("DATA_CRUNCHER_LLM_BASE_URL")
            .unwrap_or_else(|_| "http://localhost:8080/v1".to_string())
            .trim_end_matches('/').to_string();
        let api_key = std::env::var("DATA_CRUNCHER_LLM_API_KEY").unwrap_or_else(|_| "local".to_string());
        // **An empty override is not an override**, so `DATA_CRUNCHER_LLM_MODEL=` falls through to the endpoint
        // rather than asking the server for a model named by nothing.
        let model = std::env::var("DATA_CRUNCHER_LLM_MODEL")
            .ok()
            .map(|named| named.trim().to_string())
            .filter(|named| !named.is_empty())
            .unwrap_or_else(|| resolve_model(&base_url, &api_key).unwrap_or_else(|| FLOOR_MODEL.to_string()));
        let seconds: i64 = std::env::var("DATA_CRUNCHER_LLM_TIMEOUT_SECONDS")
            .ok()
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(300);
        let thinking = std::env::var("DATA_CRUNCHER_LLM_THINKING")
            .map(|value| !matches!(value.trim().to_ascii_lowercase().as_str(), "false" | "0" | "off" | "no"))
            .unwrap_or(true);
        Self {
            base_url,
            api_key,
            model,
            timeout: Duration::from_secs(seconds.max(1) as u64),
            thinking,
        }
    }

    /// The endpoint a completion is posted to.
    pub fn completions_url(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }
}

/// **The model an endpoint holds**, read off `/v1/models` — and `None` when nothing answers.
///
/// The same question the web relay already asks (`first_model_id` in `ui/src/provider.rs`, which resolved
/// **Gemma-4-E4B-Q6_K_P** on 2026-12-18), so the two halves of the product do not name different models for one
/// server. `None` is a legal answer and not a failure: a machine with no endpoint reachable is told by the caller
/// which variable would have prevented it, the rule `00282` set for a PDF with no Pdfium bound.
#[must_use]
pub fn resolve_model(base_url: &str, api_key: &str) -> Option<String> {
    let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(RESOLVE_SECONDS)).build().ok()?;

    let request = client
        .get(format!("{base_url}/models"))
        .bearer_auth(api_key)
        .build()
        .ok()?;

    let answered = client.execute(request).ok()?.json::<serde_json::Value>().ok()?;

    first_model_id(&answered)
}

/// **The first model an endpoint lists**, and **four names are read**: `data[].id` from a llama-server, `models[].id`
/// from an OpenAI-shaped answer, and `models[].name` / `models[].model` from the server this machine runs.
///
/// **The third shape is the one live**, and the measurement is why: `GET /v1/models` on `:8080` answered
/// `{"models":[{"name":"…","model":"…","capabilities":["completion"]}]}` with **no `id` key at all**, so
/// [`resolve_model`] returned `None` and the pipeline named no model for a server that was answering.
fn first_model_id(value: &serde_json::Value) -> Option<String> {
    let listed = value.get("data").or_else(|| value.get("models"))?.as_array()?;

    listed
        .iter()
        .filter_map(|entry| {
            ["id", "name", "model"].iter().find_map(|key| entry.get(*key)?.as_str())
        })
        .find(|name| !name.trim().is_empty())
        .map(str::to_string)
}

/// **Whether the model an endpoint holds can read a picture**, off the same answer.
///
/// **The reader's machine carries both kinds and they are not interchangeable.** Measured 2026-12-25: the endpoint
/// held `Gemma-4-E4B-Q6_K_P` with `["completion","multimodal"]` and then a text-only `Nemotron-Labs-Dory2.0-4B…` with
/// `["completion"]`, and **three** vision passes came back **HTTP 500** against the second. So the capability is read
/// before a pass is spent rather than discovered by a failed request — the same rule `00282` set for a PDF with no
/// Pdfium bound: the caller is told which fact is missing.
#[must_use]
pub fn holds_vision(base_url: &str, api_key: &str) -> Option<bool> {
    let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(RESOLVE_SECONDS)).build().ok()?;

    let request = client
        .get(format!("{base_url}/models"))
        .bearer_auth(api_key)
        .build()
        .ok()?;

    let answered = client.execute(request).ok()?.json::<serde_json::Value>().ok()?;

    first_capabilities(&answered)
}

/// **The listed model's own capabilities**, `None` where no listed entry answers.
///
/// **This endpoint carries the fact twice and in two shapes**, measured 2026-12-25: `models[].capabilities` answers
/// `["completion"]` and `data[].architecture.input_modalities` answers `["text"]`. So both arrays and both keys are
/// read, and the first entry that names either carries the answer — reading one array alone returned `None` on a
/// server that was answering, and the run then spent five passes on a model that reads text only.
fn first_capabilities(value: &serde_json::Value) -> Option<bool> {
    let arrays = [value.get("data"), value.get("models")];

    arrays
        .iter()
        .filter_map(|array| array.as_ref()?.as_array())
        .flatten()
        .find_map(|entry| {
            // **An entry that names no model is passed over**, the same rule [`first_model_id`] follows, so the
            // capability is read off the model the server actually holds and not off a blank entry beside it.
            let named = ["id", "name", "model"].iter().find_map(|key| entry.get(*key)?.as_str())?;

            if named.trim().is_empty() {
                return None;
            }

            let capabilities = entry.get("capabilities").and_then(|found| found.as_array());
            let modalities = entry
                .get("architecture")
                .and_then(|found| found.get("input_modalities"))
                .and_then(|found| found.as_array());

        let multimodal = capabilities
            .into_iter()
            .flatten()
            .chain(modalities.into_iter().flatten())
            .filter_map(|item| item.as_str())
            .any(|item| matches!(item.to_ascii_lowercase().as_str(), "multimodal" | "image" | "vision"));

            if capabilities.is_none() && modalities.is_none() {
                return None;
            }

            Some(multimodal)
        })
}

/// A completion that arrived: the trimmed answer, the provider's usage block and the wall time.
///
/// `content` is the answer channel when the endpoint filled it, and a reasoning model's
/// `reasoning_content` when it left the answer channel empty — the fallback is applied in
/// [`complete`], so a stage reads one field and never has to know which model answered.
#[derive(Debug, Clone, PartialEq)]
pub struct Completion {
    pub content: String,
    pub usage: serde_json::Value,
    pub elapsed_ms: f64,
}

/// What went wrong, in the shape a caller branches on.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LlmError {
    /// The endpoint answered with a status. `retryable` is 429 and the 5xx family.
    #[error("HTTP {code} at {url}")]
    Http { code: u16, url: String, retryable: bool },
    /// The request ran past its budget. Never retried (task `0217`).
    #[error("request timed out after {seconds} s at {url}")]
    Timeout { seconds: u64, url: String },
    /// A response arrived that is not a completion: no `choices`, no `message`, empty content.
    #[error("malformed response: {message}")]
    Malformed { message: String },
    /// The endpoint could not be reached, or the connection broke mid-answer.
    #[error("transport failure at {url}: {message}")]
    Transport { url: String, message: String },
}

impl LlmError {
    /// Whether the caller may send the same request again.
    pub fn retryable(&self) -> bool {
        match self {
            LlmError::Http { retryable, .. } => *retryable,
            LlmError::Transport { .. } => true,
            LlmError::Timeout { .. } | LlmError::Malformed { .. } => false,
        }
    }
}

/// Whether a status is worth sending again: 429 and the 5xx family, and nothing else.
fn retryable_status(code: u16) -> bool {
    matches!(code, 429 | 500 | 502 | 503 | 504)
}

/// POST one completion and read the answer.
///
/// `attempts` is the number of tries, not the number of retries; the wait between them doubles
/// (`2^attempt` seconds), which is what both Python helpers do. A timeout returns immediately
/// with [`LlmError::Timeout`] rather than consuming an attempt.
pub fn complete(config: &Config, messages: &[Message], temperature: f64, max_tokens: Option<u32>) -> Result<Completion, LlmError> {
    complete_with_attempts(config, messages, temperature, max_tokens, 3)
}

/// [`complete`] with the caller's own attempt count, so a stage that wants one try can have it.
pub fn complete_with_attempts(
    config: &Config,
    messages: &[Message],
    temperature: f64,
    max_tokens: Option<u32>,
    attempts: usize,
) -> Result<Completion, LlmError> {
    let mut payload = serde_json::json!({
        "model": config.model,
        "messages": messages,
        "temperature": temperature,
    });
    if let Some(cap) = max_tokens {
        payload["max_tokens"] = serde_json::Value::from(cap);
    }
    // **The thinking switch** (task `00374`, step 4). A reasoning model spends the answer budget on its
    // thinking first, so a request that leaves the switch out thinks. An endpoint that has no such switch
    // ignores the block — it is the same block Asciidoc export and the Python helper never send, so sending
    // one more field costs a caller nothing it does not read.
    if !config.thinking {
        payload["chat_template_kwargs"] = serde_json::json!({ "enable_thinking": false });
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(config.timeout)
        .build()
        .map_err(|error| LlmError::Transport { url: config.completions_url(), message: error.to_string() })?;

    let mut attempt = 0;
    loop {
        let started = Instant::now();
        let answer = client
            .post(config.completions_url())
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", config.api_key))
            .body(serde_json::to_string(&payload).expect("the payload serialises"))
            .send();

        match answer {
            Ok(response) => {
                let status = response.status().as_u16();
                let successful = response.status().is_success();
                let body = response.text().unwrap_or_default();
                if !successful {
                    return Err(LlmError::Http { code: status, url: config.base_url.clone(), retryable: retryable_status(status) });
                }
                let parsed: serde_json::Value = serde_json::from_str(&body)
                    .map_err(|error| LlmError::Malformed { message: error.to_string() })?;
                let usage = parsed.get("usage").cloned().unwrap_or_else(|| serde_json::json!({}));
                let content = parsed
                    .pointer("/choices/0/message/content")
                    .and_then(serde_json::Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                    .map(str::to_string);
                // A reasoning model answers in `reasoning_content` and leaves `content` empty, so an
                // empty answer channel is only a failure when nothing else came back either. Both
                // empty is the Python helper's `empty response content`, and it is the one case a
                // caller cannot use.
                let content = match content {
                    Some(content) => content,
                    None => {
                        let reasoning = parsed
                            .pointer("/choices/0/message/reasoning_content")
                            .and_then(serde_json::Value::as_str)
                            .map(str::trim)
                            .filter(|text| !text.is_empty())
                            .map(str::to_string);
                        reasoning.ok_or_else(|| LlmError::Malformed { message: "missing choices/message/content".to_string() })?
                    }
                };
                return Ok(Completion {
                    content,
                    usage,
                    elapsed_ms: round_to_tenth(started.elapsed().as_secs_f64() * 1000.0),
                });
            }
            Err(error) => {
                // `reqwest` reports a client timeout as a kind, so the two failure shapes are
                // told apart here rather than by matching on the message text.
                let timed_out = error.is_timeout();
                let failure = if timed_out {
                    LlmError::Timeout { seconds: config.timeout.as_secs(), url: config.base_url.clone() }
                } else {
                    LlmError::Transport { url: config.base_url.clone(), message: error.to_string() }
                };
                attempt += 1;
                if attempt >= attempts.max(1) || !failure.retryable() {
                    return Err(failure);
                }
                std::thread::sleep(Duration::from_secs(u64::from(2u32).pow(attempt as u32)));
            }
        }
    }
}

/// `round(elapsed_ms, 1)`, the precision `_python_scripts/chat/llm.py` reports.
fn round_to_tenth(millis: f64) -> f64 {
    (millis * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// A one-shot HTTP server on an ephemeral port, so the transport is exercised without an
    /// endpoint: it answers once and closes.
    fn one_shot_server(response: &'static str) -> (String, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a local port");
        let address = listener.local_addr().expect("the address");
        let handle = std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buffer = [0u8; 8192];
                let _ = stream.read(&mut buffer); // the request head; the body is not parsed here
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();
            }
        });
        (format!("http://{address}/v1"), handle)
    }

    /// A canned completion, framed with the length it actually has — a wrong `Content-Length`
    /// truncates the body and the client reports it as malformed JSON.
    fn served(payload: &str) -> String {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            payload.len(),
            payload
        )
    }

    /// A one-shot server that hands back the request body it was sent, so the payload itself is
    /// observable rather than inferred from the answer.
    fn one_shot_echo() -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a local port");
        let address = listener.local_addr().expect("the address");
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("a request arrives");
            let mut buffer = vec![0u8; 65_536];
            let mut body = String::new();
            let read = stream.read(&mut buffer).expect("the request");
            // Head and body arrive in one read on a loopback socket; the head ends at a blank line.
            let slice = String::from_utf8_lossy(&buffer[..read]);
            if let Some((_, rest)) = slice.split_once("\r\n\r\n") {
                body = rest.to_string();
            }
            let _ = stream.write_all(served("{\"choices\":[{\"message\":{\"content\":\"ok\"}}]}").as_bytes());
            let _ = stream.flush();
            body
        });
        (format!("http://{address}/v1"), handle)
    }

    /// **The model is read off the endpoint and not named** (task `00376`, the reader, 2026-12-21). The reader asked
    /// for Gemma back as the default, and the answer is the resolution the requirements file already stated — a flag,
    /// then the environment, then the file, then the endpoint, then the floor — because a single-model server answers
    /// with whatever it holds. Measured: the endpoint on this machine holds **Gemma-4-E4B-Q6_K_P** while the source
    /// default said `granite`.
    #[test]
    fn the_model_is_resolved_from_the_endpoint_and_not_named() {
        let answer: &str = concat!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n",
            r#"{"data":[{"id":"Gemma-4-E4B-Q6_K_P","capabilities":["completion","multimodal"]}]}"#
        );

        let (base, handle) = one_shot_server(answer);

        assert_eq!(resolve_model(&base, "local").as_deref(), Some("Gemma-4-E4B-Q6_K_P"));

        handle.join().ok();
    }

    /// **A machine with nothing listening is an empty answer and not a failure**, and the caller names the variable
    /// that would have prevented it — the rule `00282` set for a PDF with no Pdfium bound. The port is bound and
    /// dropped so nothing answers.
    #[test]
    fn an_endpoint_that_does_not_answer_is_empty_and_not_a_failure() {
        let address = TcpListener::bind("127.0.0.1:0").expect("a local port").local_addr().expect("the address");
        drop(TcpListener::bind("127.0.0.1:0").expect("the port is taken"));

        assert_eq!(resolve_model(&format!("http://{address}/v1"), "local"), None);
    }

    /// **Both endpoint shapes are read**, and an empty list is empty: a llama-server answers `data[].id` and an
    /// OpenAI-shaped server answers `models[]`, and the web relay reads the same two (`ui/src/provider.rs`).
    #[test]
    fn both_shapes_are_read_and_an_empty_list_names_nothing() {
        assert_eq!(first_model_id(&serde_json::json!({"models": [{"id": "gpt-4o"}]})).as_deref(), Some("gpt-4o"));
        assert_eq!(first_model_id(&serde_json::json!({"data": []})), None);
        assert_eq!(first_model_id(&serde_json::json!({"data": [{"no_id": 1}]})), None);
        assert_eq!(first_model_id(&serde_json::json!({"data": [{"id": " "}]})), None, "a blank name is not a model");
        assert_eq!(first_model_id(&serde_json::Value::Null), None);
    }

    /// **The switch reaches the wire** (task `00374`, step 4). With thinking on the request carries no block,
    /// which is what every earlier figure was taken with; with it off the request names the switch, and that is
    /// the field the live endpoint reads — measured on the resident model at **0** characters of reasoning and
    /// **59** completion tokens against **1 392** and **585** with it left out.
    #[test]
    fn the_thinking_switch_is_sent_only_when_it_is_turned_off() {
        let (base_url, handle) = one_shot_echo();
        let on = Config {
            base_url,
            api_key: "local".into(),
            model: "granite".into(),
            timeout: Duration::from_secs(10),
            thinking: true,
        };
        complete(&on, &[Message::user("say ok")], 0.0, None).expect("the endpoint answers");
        let body_on = handle.join().expect("the server finishes");
        assert!(!body_on.contains("enable_thinking"), "{}", body_on);

        let (base_url, handle) = one_shot_echo();
        let off = Config {
            base_url,
            api_key: "local".into(),
            model: "granite".into(),
            timeout: Duration::from_secs(10),
            thinking: false,
        };
        complete(&off, &[Message::user("say ok")], 0.0, None).expect("the endpoint answers");
        let body_off = handle.join().expect("the server finishes");
        assert!(body_off.contains("\"enable_thinking\":false"), "{}", body_off);
    }

    #[test]
    fn a_completion_is_returned_trimmed_and_measured() {
        let (base_url, handle) = one_shot_server(Box::leak(
            served("{\"choices\":[{\"message\":{\"content\":\"  a summary  \"}}],\"usage\":{\"total_tokens\":9}}").into_boxed_str(),
        ));
        let config = Config {
            base_url,
            api_key: "local".into(),
            model: "granite".into(),
            timeout: Duration::from_secs(10),
            thinking: true,
        };
        let completion = complete(&config, &[Message::system("be faithful"), Message::user("summarise")], 0.1, None)
            .expect("the endpoint answers");
        assert_eq!(completion.content, "a summary");
        assert_eq!(completion.usage["total_tokens"], 9);
        handle.join().expect("the server finishes");
    }

    /// A reasoning model answers in `reasoning_content` and leaves the answer channel empty, so
    /// the stage reads a real answer rather than a blank one (task 00244, measured 2026-12-14).
    #[test]
    fn an_answer_channel_left_empty_falls_back_to_the_reasoning_channel() {
        let payload = "{\"choices\":[{\"message\":{\"content\":\"\",\"reasoning_content\":\"  the copy-edit  \"}}],\"usage\":{\"total_tokens\":12}}";
        let (base_url, handle) = one_shot_server(Box::leak(served(payload).into_boxed_str()));
        let config = Config {
            base_url,
            api_key: "local".into(),
            model: "granite".into(),
            timeout: Duration::from_secs(10),
            thinking: true,
        };
        let completion = complete(&config, &[Message::user("copy-edit")], 0.1, None).expect("the reasoning is the answer");
        assert_eq!(completion.content, "the copy-edit");
        handle.join().expect("the server finishes");
    }

    /// Both channels empty is the failure a caller cannot use, and it is not retried.
    #[test]
    fn an_empty_answer_and_empty_reasoning_are_malformed() {
        let payload = "{\"choices\":[{\"message\":{\"content\":\"   \",\"reasoning_content\":\"\"}}]}";
        let (base_url, handle) = one_shot_server(Box::leak(served(payload).into_boxed_str()));
        let config =
            Config { base_url, api_key: "local".into(), model: "granite".into(), timeout: Duration::from_secs(10), thinking: true };
        let failure = complete(&config, &[Message::user("copy-edit")], 0.1, None).expect_err("nothing to read");
        assert!(matches!(failure, LlmError::Malformed { .. }), "{failure}");
        handle.join().expect("the server finishes");
    }

    #[test]
    fn a_missing_answer_is_malformed_and_not_retried() {
        let (base_url, handle) = one_shot_server(Box::leak(served("{\"choices\":[]}").into_boxed_str()));
        let config =
            Config { base_url, api_key: "local".into(), model: "granite".into(), timeout: Duration::from_secs(10), thinking: true };
        let failure = complete(&config, &[Message::user("summarise")], 0.1, None).expect_err("no content");
        assert!(matches!(failure, LlmError::Malformed { .. }), "{failure}");
        assert!(!failure.retryable());
        handle.join().expect("the server finishes");
    }

    #[test]
    fn a_server_error_is_retryable_and_a_client_error_is_not() {
        assert!(retryable_status(429) && retryable_status(503));
        assert!(!retryable_status(400) && !retryable_status(404));
        let failure = LlmError::Http { code: 400, url: "http://x/v1".into(), retryable: false };
        assert!(!failure.retryable());
    }

    #[test]
    fn the_configuration_defaults_are_the_python_ones() {
        let config = Config::from_environment();
        assert!(config.base_url.starts_with("http"), "{}", config.base_url);
        assert!(!config.base_url.ends_with('/'), "{}", config.base_url);
        assert_eq!(config.completions_url(), format!("{}/chat/completions", config.base_url));
        assert!(config.timeout >= Duration::from_secs(1));
        // The default is thinking, so a caller that says nothing gets the behaviour it has always had.
        if std::env::var("DATA_CRUNCHER_LLM_THINKING").is_err() {
            assert!(config.thinking, "the switch defaults to on");
        }
    }

    // ---- task 00409: the endpoint's own shapes are read, and the capability is read with them ----

    #[test]
    fn a_server_that_names_its_model_under_name_is_still_named() {
        // **The shape this machine answers**, measured 2026-12-25: `{"models":[{"name":…,"model":…}]}` with no `id`.
        let answer = serde_json::json!({
            "models": [{
                "name": "Nemotron-Labs-Dory2.0-4B-2.7G-DMix-Q4_K_M-2loops",
                "model": "Nemotron-Labs-Dory2.0-4B-2.7G-DMix-Q4_K_M-2loops",
                "capabilities": ["completion"]
            }]
        });

        assert_eq!(
            first_model_id(&answer).as_deref(),
            Some("Nemotron-Labs-Dory2.0-4B-2.7G-DMix-Q4_K_M-2loops"),
            "the name the endpoint prints is the model's name"
        );
        assert_eq!(first_capabilities(&answer), Some(false), "a text-only model cannot read a picture");
    }

    #[test]
    fn a_multimodal_model_is_read_as_such_and_a_text_only_one_is_not() {
        let multimodal = serde_json::json!({
            "data": [{"id": "Gemma-4-E4B-Q6_K_P", "capabilities": ["completion", "multimodal"]}]
        });
        let text_only = serde_json::json!({ "data": [{ "id": "Gemma-4-E4B-Q6_K_P", "capabilities": ["completion"] }] });

        assert_eq!(first_capabilities(&multimodal), Some(true));
        assert_eq!(first_capabilities(&text_only), Some(false));
        assert_eq!(first_capabilities(&serde_json::json!({})), None, "an answer naming no model carries no capability");
    }

    #[test]
    fn an_entry_with_no_name_is_passed_over_and_the_next_one_is_read() {
        let answer = serde_json::json!({
            "models": [
                { "name": "", "capabilities": ["completion"] },
                { "name": "the-real-model", "capabilities": ["completion", "multimodal"] }
            ]
        });

        assert_eq!(first_model_id(&answer).as_deref(), Some("the-real-model"));
        assert_eq!(first_capabilities(&answer), Some(true));
    }

}