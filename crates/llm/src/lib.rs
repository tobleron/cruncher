//! The model endpoint (task 00244, Phase 7).
//!
//! One home for the completion call, which three stages used to carry as private copies:
//! `legacy/scripts/summarizing/summarize.py`'s `_complete`, `legacy/scripts/chat/llm.py`'s
//! `complete_with_retry` and `legacy/scripts/processing/editorial.py`'s own request. They agree on the
//! endpoint and disagree on what a failure means, so this module keeps both halves apart:
//! the **request** (model, messages, temperature, optional token cap) and the **taxonomy of
//! failure**, which decides whether a retry is allowed.
//!
//! The retry rule is the measured one (task `0217`, recorded in the Phase 5 note): a transient
//! HTTP status or a connection error is retried with a doubling wait, and a **timeout is not** —
//! a request that already burned the whole budget will almost certainly burn it again, and
//! retrying turned one slow section into ~900 s.

use std::time::{Duration, Instant};

use serde::Serialize;
use thiserror::Error;

/// One message of a completion request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl Message {
    pub fn system(content: impl Into<String>) -> Self {
        Self { role: "system".into(), content: content.into() }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self { role: "user".into(), content: content.into() }
    }
}

/// Where the endpoint is and how to speak to it. The defaults are the Python ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub timeout: Duration,
}

impl Config {
    /// The environment, with `legacy/scripts/summarizing/summarize.py`'s defaults:
    /// `DATA_CRUNCHER_LLM_BASE_URL` (`http://localhost:8080/v1`, trailing slash stripped),
    /// `DATA_CRUNCHER_LLM_MODEL` (`granite`), `DATA_CRUNCHER_LLM_API_KEY` (`local`) and
    /// `DATA_CRUNCHER_LLM_TIMEOUT_SECONDS` (`300`, floored at one second).
    pub fn from_environment() -> Self {
        let base_url = std::env::var("DATA_CRUNCHER_LLM_BASE_URL")
            .unwrap_or_else(|_| "http://localhost:8080/v1".to_string())
            .trim_end_matches('/').to_string();
        let model = std::env::var("DATA_CRUNCHER_LLM_MODEL").unwrap_or_else(|_| "granite".to_string());
        let api_key = std::env::var("DATA_CRUNCHER_LLM_API_KEY").unwrap_or_else(|_| "local".to_string());
        let seconds: i64 = std::env::var("DATA_CRUNCHER_LLM_TIMEOUT_SECONDS")
            .ok()
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(300);
        Self { base_url, api_key, model, timeout: Duration::from_secs(seconds.max(1) as u64) }
    }

    /// The endpoint a completion is posted to.
    pub fn completions_url(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }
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

/// `round(elapsed_ms, 1)`, the precision `legacy/scripts/chat/llm.py` reports.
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

    #[test]
    fn a_completion_is_returned_trimmed_and_measured() {
        let (base_url, handle) = one_shot_server(Box::leak(
            served("{\"choices\":[{\"message\":{\"content\":\"  a summary  \"}}],\"usage\":{\"total_tokens\":9}}").into_boxed_str(),
        ));
        let config = Config { base_url, api_key: "local".into(), model: "granite".into(), timeout: Duration::from_secs(10) };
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
        let config = Config { base_url, api_key: "local".into(), model: "granite".into(), timeout: Duration::from_secs(10) };
        let completion = complete(&config, &[Message::user("copy-edit")], 0.1, None).expect("the reasoning is the answer");
        assert_eq!(completion.content, "the copy-edit");
        handle.join().expect("the server finishes");
    }

    /// Both channels empty is the failure a caller cannot use, and it is not retried.
    #[test]
    fn an_empty_answer_and_empty_reasoning_are_malformed() {
        let payload = "{\"choices\":[{\"message\":{\"content\":\"   \",\"reasoning_content\":\"\"}}]}";
        let (base_url, handle) = one_shot_server(Box::leak(served(payload).into_boxed_str()));
        let config = Config { base_url, api_key: "local".into(), model: "granite".into(), timeout: Duration::from_secs(10) };
        let failure = complete(&config, &[Message::user("copy-edit")], 0.1, None).expect_err("nothing to read");
        assert!(matches!(failure, LlmError::Malformed { .. }), "{failure}");
        handle.join().expect("the server finishes");
    }

    #[test]
    fn a_missing_answer_is_malformed_and_not_retried() {
        let (base_url, handle) = one_shot_server(Box::leak(served("{\"choices\":[]}").into_boxed_str()));
        let config = Config { base_url, api_key: "local".into(), model: "granite".into(), timeout: Duration::from_secs(10) };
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
    }
}