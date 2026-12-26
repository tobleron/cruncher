//! The binary itself (task 00251).
//!
//! `tesseract stdin stdout -l <lang>` — the same invocation the reference makes
//! (`_python_scripts/processing/crunch.py:1011`), with its timeout and its two failure shapes
//! kept apart: a timeout keeps the page's own text, a non-zero exit is the run's failure.
//!
//! The image is written by a thread. A page at 2× is larger than a pipe buffer, so writing it on
//! the calling thread while the child fills stdout would deadlock — which is the reason this is
//! not the one-liner it looks like.

use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::policy::Policy;

/// Every way one page's recognition can fail, so the caller can decide which are survivable.
#[derive(Debug, thiserror::Error)]
pub enum OcrError {
    /// No Tesseract on the PATH. The reference warns once when OCR is auto and raises when it
    /// was forced; deciding between those is the caller's, so the variant is public.
    #[error("the tesseract executable is unavailable")]
    MissingTool,

    /// The binary did not start, or its answer could not be read.
    #[error("tesseract could not be run: {message}")]
    Unrunnable { message: String },

    /// The page took longer than `DATA_CRUNCHER_OCR_TIMEOUT`.
    #[error("OCR timed out on page {page}; keeping the page's own text")]
    Timeout { page: u32 },

    /// The binary ran and failed.
    #[error("Tesseract failed on page {page}: {stderr}")]
    Failed { page: u32, stderr: String },
}

impl OcrError {
    /// Whether the failure is "no Tesseract" — the one the reference treats as survivable.
    pub fn is_missing_tool(&self) -> bool {
        matches!(self, Self::MissingTool)
    }
}

/// Run Tesseract over one page's picture and return its text, trimmed.
///
/// The count the answer is judged by is [`crate::chars::visible_chars`], which is the rule's and not
/// this reader's — `00284` step 5 puts a second reader behind the same seam, and both are measured
/// with one count.
pub fn recognise(executable: &std::path::Path, image: &[u8], policy: &Policy, page: u32) -> Result<String, OcrError> {
    if executable.as_os_str().is_empty() {
        return Err(OcrError::MissingTool);
    }

    let mut child: Child = Command::new(executable)
        .arg("stdin")
        .arg("stdout")
        .arg("-l")
        .arg(&policy.language)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|cause| OcrError::Unrunnable { message: cause.to_string() })?;

    let mut stdin = child.stdin.take().expect("stdin is piped");
    let image = image.to_vec();
    let writer = thread::spawn(move || {
        let _ = stdin.write_all(&image);
    });

    let deadline = Instant::now() + policy.timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(25)),
            Ok(None) => {
                let _ = child.kill();
                let _ = writer.join();
                return Err(OcrError::Timeout { page });
            }
            Err(cause) => return Err(OcrError::Unrunnable { message: cause.to_string() }),
        }
    }

    let _ = writer.join();
    let output = child
        .wait_with_output()
        .map_err(|cause| OcrError::Unrunnable { message: cause.to_string() })?;

    if !output.status.success() {
        return Err(OcrError::Failed { page, stderr: String::from_utf8_lossy(&output.stderr).trim().to_string() });
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn policy(executable: Option<&str>) -> Policy {
        Policy {
            requested: None,
            language: "eng".to_string(),
            scale: 2.0,
            timeout: Duration::from_secs(1),
            executable: executable.map(std::path::PathBuf::from),
            // These tests run the binary leg, so the engine they exercise is the one they name.
            engine: crate::policy::Engine::Tesseract,
        }
    }

    #[test]
    fn a_missing_binary_is_named_as_such_and_nothing_else_is() {
        assert!(recognise(std::path::Path::new(""), &[], &policy(None), 3).expect_err("no binary").is_missing_tool());
        assert!(!OcrError::Timeout { page: 3 }.is_missing_tool());
        assert!(!OcrError::Failed { page: 3, stderr: String::new() }.is_missing_tool());
    }

    #[test]
    fn a_binary_that_is_not_one_exits_rather_than_hanging() {
        // `/bin/sh` is on every machine this runs on and reads a picture as a script, so the
        // answer is a non-zero exit — which is the failure the caller reports.
        let failure = recognise(std::path::Path::new("/bin/sh"), b"P6\n1 1\n255\n\x00\x00\x00", &policy(Some("/bin/sh")), 1);
        match failure {
            Ok(_) => panic!("a shell is not a recogniser"),
            Err(OcrError::Failed { page, .. }) => assert_eq!(page, 1),
            Err(other) => panic!("expected a failure of the run: {other}"),
        }
    }

}