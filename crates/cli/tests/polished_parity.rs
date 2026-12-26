//! Pass 1's parity job (task 00244, Phase 5b): `_python_scripts/processing/editorial.py` against
//! `crunch --polished-entry`.
//!
//! Both implementations run over the same two chunk files, against an endpoint that answers the
//! same way every time (`tests/support/fake_editorial_server.py`), and the two `_Polished.md`
//! files are compared byte for byte. A real local model is not reproducible run to run, so what is
//! compared is what each side makes of an answer: the title, the provenance block, the stripped
//! fences and heading, the restored term and the audit comment.
//!
//! The two runs get **separate roots**, so neither reuses the other's checkpoints: a shared
//! `.polished-checkpoints` directory would let the second run read the first's cached chapters and
//! compare an aggregate against itself. A third run over the root the Rust side already used is the
//! checkpoint claim — same content, same artefact, no new request.
//!
//! ```bash
//! cargo test --offline -p cli --test polished_parity -- --nocapture
//! ```

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// The interpreter rule and the shared helpers, from the file the other parity jobs pull in with
/// `#[path]` (integration tests are separate crates).
#[path = "common/mod.rs"]
mod common;

/// Two chapters, so the aggregate has a join in it and the checkpoint names are exercised.
const CHAPTERS: &[(&str, &str)] = &[
    ("chunk_001_The_Kabbalah.md", "# The Kabbalah\n\n*Source: book.pdf, pages 3-9*\n\nThe kabbalah was discussed at length.\n"),
    ("chunk_002_Appendix.md", "# Appendix\n\n*Source: book.pdf, pages 10-12*\n\nAn appendix follows.\n"),
];

/// The entry directory name, which is the document title the aggregate is headed with.
const ENTRY: &str = "David_Icke_-_The_Kabbalah_1a2b3c4d5e6f7a8b";

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The stand-in endpoint, stopped when it goes out of scope. The guard matters: a child holding the
/// test's stdout keeps a piped `cargo test` open after the test has finished, so a failing
/// assertion would otherwise leave the command running.
struct Server {
    port: u16,
    child: Child,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Start the stand-in endpoint and return its port.
fn start_server(interpreter: &Path) -> Server {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/fake_editorial_server.py");
    let mut child = Command::new(interpreter)
        .arg("-I")
        .arg(&script)
        .stdout(Stdio::piped())
        // Nothing inherits the test's stderr, so a panic cannot hold the pipeline open either.
        .stderr(Stdio::null())
        .spawn()
        .expect("the stand-in endpoint starts");

    // The port is the first line the server prints; read it with a deadline rather than a sleep.
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut buffer = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        use std::io::Read;
        match child.stdout.as_mut().expect("the server's stdout").read(&mut byte) {
            Ok(0) => panic!("the server closed before printing a port"),
            Ok(_) => {
                buffer.push(byte[0]);
                if byte[0] == b'\n' {
                    break;
                }
            }
            Err(error) => panic!("reading the server's port: {error}"),
        }
        if Instant::now() > deadline {
            panic!("the server did not print a port in 30 s");
        }
    }
    let port: u16 = String::from_utf8_lossy(&buffer).trim().parse().expect("the port is a number");
    Server { port, child }
}

/// A throwaway project root holding one archive entry, so neither run touches the live archive.
fn fixture_root(directory: &str) -> PathBuf {
    let root = std::env::temp_dir().join(directory);
    let _ = std::fs::remove_dir_all(&root);
    let chunks = root.join("data").join("archive").join(ENTRY).join("chunks_adoc");
    std::fs::create_dir_all(&chunks).expect("the fixture's chunks directory");
    for (name, content) in CHAPTERS {
        std::fs::write(chunks.join(name), content).unwrap_or_else(|error| panic!("writing {name}: {error}"));
    }
    root
}

/// The environment both runs share: the stand-in endpoint, and no glossary or progress file, so
/// neither run picks up anything from the session it was started in.
fn shared_environment<'a>(command: &'a mut Command, base_url: &str) -> &'a mut Command {
    command
        .env("DATA_CRUNCHER_LLM_BASE_URL", base_url)
        .env("DATA_CRUNCHER_LLM_MODEL", "fake")
        .env_remove("DATA_CRUNCHER_PRESERVE_TERMS")
        .env_remove("DATA_CRUNCHER_PROGRESS_FILE")
}

#[test]
fn the_rust_pass_one_reproduces_the_script_byte_for_byte() {
    let Some(interpreter) = common::reference_python() else {
        eprintln!("skipped: no Python interpreter on this machine — the reference cannot run");
        return;
    };
    let server = start_server(&interpreter);
    let base_url = format!("http://127.0.0.1:{}/v1", server.port);

    // The script's own command line: `editorial.py <archive_dir>`, writing `<archive>/_Polished.md`.
    let script_root = fixture_root("cruncher-polished-parity-script");
    let entry = script_root.join("data").join("archive").join(ENTRY);
    let python = shared_environment(
        Command::new(&interpreter)
            .arg("-I")
            .arg(project_root().join("_python_scripts/processing/editorial.py"))
            .arg(&entry),
        &base_url,
    )
    .output()
    .expect("the script runs");
    assert!(python.status.success(), "the script failed: {}", String::from_utf8_lossy(&python.stderr));
    let expected = std::fs::read_to_string(entry.join("_Polished.md")).expect("the script wrote an aggregate");

    // The Rust run over its own root: `--polished-entry` takes the entry name and `--project-dir`
    // names the archive, so nothing outside the fixture is touched.
    let rust_root = fixture_root("cruncher-polished-parity-rust");
    let rust_entry = rust_root.join("data").join("archive").join(ENTRY);
    let rust = shared_environment(
        Command::new(env!("CARGO_BIN_EXE_crunch"))
            .arg("--project-dir")
            .arg(&rust_root)
            .arg("--polished-entry")
            .arg(ENTRY),
        &base_url,
    )
    .output()
    .expect("the binary runs");
    assert!(rust.status.success(), "the run failed: {}", String::from_utf8_lossy(&rust.stderr));
    let found = std::fs::read_to_string(rust_entry.join("_Polished.md")).expect("the run wrote an aggregate");

    assert_eq!(expected, found, "the aggregates differ");
    println!("  {} chapters, {} characters, identical\n---\n{found}\n---", CHAPTERS.len(), found.chars().count());

    // The parts the stand-in answer exercises: the fences and the heading come off, the term the
    // source spells differently is put back, and the provenance names each chunk.
    assert!(!found.contains("```"), "the fences are stripped");
    assert!(!found.contains("# The Kabbalah\n\n<!-- "), "the model's own heading is not doubled");
    assert!(found.contains("chunk=chunk_001_The_Kabbalah.md"), "the provenance names the chunk");
    assert!(found.contains("chunk=chunk_002_Appendix.md"), "and the second one");
    // The script's own path reads no page fields off a chunk file, so the block says so.
    assert!(found.contains("PDF physical pp. not inferred/unknown;"), "no pages are invented");
    assert!(found.starts_with("<!-- _Polished.md: faithful editorial Markdown;"), "the aggregate is headed");

    // The checkpoint claim: a second run over the same content produces the same artefact.
    let repeated = shared_environment(
        Command::new(env!("CARGO_BIN_EXE_crunch"))
            .arg("--project-dir")
            .arg(&rust_root)
            .arg("--polished-entry")
            .arg(ENTRY),
        &base_url,
    )
    .output()
    .expect("the run repeats");
    assert!(repeated.status.success(), "the repeated run failed: {}", String::from_utf8_lossy(&repeated.stderr));
    assert_eq!(
        std::fs::read_to_string(rust_entry.join("_Polished.md")).expect("the aggregate"),
        found,
        "a checkpointed re-run reproduces the same aggregate"
    );
    // Both sides leave a checkpoint per chapter, named from the chunk.
    for directory in [&script_root, &rust_root] {
        let checkpoints = directory.join("data").join("archive").join(ENTRY).join(".polished-checkpoints");
        let names: Vec<String> = std::fs::read_dir(&checkpoints)
            .unwrap_or_else(|error| panic!("reading {}: {error}", checkpoints.display()))
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"chunk_001_The_Kabbalah.md".to_string()), "{names:?}");
        assert!(names.contains(&"chunk_001_The_Kabbalah.meta.json".to_string()), "{names:?}");
    }

    let _ = std::fs::remove_dir_all(&script_root);
    let _ = std::fs::remove_dir_all(&rust_root);
}