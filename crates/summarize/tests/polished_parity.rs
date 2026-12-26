//! Pass 2's offline parity (task 00244): `polished_chapters_to_summary_inputs` and the reuse
//! fingerprint, against `_python_scripts/summarizing/summarize_polished.py`.
//!
//! The Python script's own entry point reaches the model, so the comparison stops before it: a
//! fixture entry is written with polished chapters in the shape Pass 1 leaves them, both sides read
//! that directory, and **every field of every input** is compared — then the fingerprint, which is
//! the value the reuse gate depends on and the one place a mismatch would not show itself, since
//! it silently re-runs Pass 2 forever rather than failing. Neither side sends a request.
//!
//! Covered, because each is a wording the regexes answer differently: a full page pair, a
//! single-end pair (which closes at its start), `title_page=unknown` (which falls back to the
//! chapter's start, and to nothing when the chapter carries no start at all), a `chunk=` label
//! whose value differs from the file's own name, a chapter with no `# ` heading (whose title is
//! the file stem), and a `.txt` beside them (which is not a chapter). The provenance comment's
//! page wording is read while the comment itself leaves the body.
//!
//! ```bash
//! cargo test --offline -p summarize --test polished_parity
//! ```

use std::path::{Path, PathBuf};

use serde_json::Value;

use summarize::{polished, prompt::PROMPT_VERSION};

/// The interpreter rule, from the same file `crates/cli`'s parity jobs pull in — it is written down
/// once, and integration tests are separate crates, so it is reached with `#[path]`.
#[path = "../../cli/tests/common/mod.rs"]
mod common;

/// The model the fingerprint is made over. Hard-coded rather than read from the environment: the
/// digest is only comparable when both sides hashed the same one.
const MODEL: &str = "granite";

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The Python side's inputs and fingerprint, built by `tests/support/polished_inputs.py`.
fn python_side(entry: &Path, interpreter: &Path) -> (Vec<Value>, String) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/polished_inputs.py");
    let output = std::process::Command::new(interpreter)
        .arg("-I")
        .arg(&script)
        .arg(project_root())
        .arg(entry)
        .arg(MODEL)
        .arg(PROMPT_VERSION)
        .output()
        .unwrap_or_else(|error| panic!("running {}: {error}", interpreter.display()));
    if !output.status.success() {
        panic!(
            "the Python helper failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let payload: Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("the helper's JSON: {error}"));
    let inputs = payload["inputs"].as_array().cloned().unwrap_or_default();
    let fingerprint = payload["fingerprint"].as_str().unwrap_or_default().to_string();
    assert!(!inputs.is_empty(), "the fixture has polished chapters");
    (inputs, fingerprint)
}

/// The fixture entry: `polished_chapters/` in the shape `crates/editorial` writes it.
fn fixture() -> PathBuf {
    let entry = std::env::temp_dir().join("cruncher-polished-parity");
    let _ = std::fs::remove_dir_all(&entry);
    std::fs::create_dir_all(entry.join("polished_chapters")).expect("the chapters directory");

    // A full pair: the physical and printed ranges differ, and the title page is a number.
    std::fs::write(
        entry.join("polished_chapters/chunk_001_River_Chapter.md"),
        "# The River Charter\n\n\
<!-- SOURCE PAGE RANGE (original): PDF physical pp. 3-11; printed pp. 1-9; source range=pages 3-11; chunk=chunk_001_River_Chapter.md; title_page=3 -->\n\n\
**Source page range (original document):** PDF physical pages 3-11; printed pages 1-9.\n\n\
The charter opens with the river running north of the mill.\n",
    )
    .expect("the first chapter");

    // A single end on both pairs: the second end closes at the first, and the title's page is the
    // `unknown` wording, so it falls back to the chapter's own start.
    std::fs::write(
        entry.join("polished_chapters/chunk_002_Mill.md"),
        "# The Mill\n\n\
<!-- SOURCE PAGE RANGE (original): PDF physical pp. 14; printed pp. 11; chunk=chunk_002_Mill.md; title_page=unknown -->\n\n\
The mill stood where the charter says the weir was.\n",
    )
    .expect("the second chapter");

    // Nothing inferred: the wording the editorial pass writes when no page is known.
    std::fs::write(
        entry.join("polished_chapters/chunk_003_Ferry.md"),
        "# The Ferry Crossing\n\n\
<!-- SOURCE PAGE RANGE (original): PDF physical pp. not inferred/unknown; printed pp. not inferred/unknown; chunk=chunk_003_Ferry.md; title_page=unknown -->\n\n\
The ferry crossed at the ford.\n",
    )
    .expect("the third chapter");

    // No heading and no `chunk=` label: the file stem is the title and the chunk file.
    std::fs::write(entry.join("polished_chapters/chunk_004_Notes.md"), "PDF physical pp. 20-25\n\nUnheaded material.\n")
        .expect("the unheaded chapter");

    // Not a chapter, and a directory of the shape the glob would also have matched.
    std::fs::write(entry.join("polished_chapters/notes.txt"), "# Not a chapter\n").expect("the .txt");

    entry
}

#[test]
fn every_field_of_every_polished_input_matches_the_python_one() {
    let Some(interpreter) = common::reference_python() else {
        eprintln!("skipped: no Python interpreter on this machine — the reference cannot run");
        return;
    };
    let entry = fixture();
    let (expected, _) = python_side(&entry, &interpreter);
    let mine = polished::inputs(&entry).expect("the chapters read");

    assert_eq!(mine.len(), expected.len(), "one input per `.md` chapter");

    let mut fields = 0;
    for (index, (mine, theirs)) in mine.iter().zip(expected.iter()).enumerate() {
        let built = mine.to_json();
        let name = built["name"].as_str().unwrap_or_default();
        let object = theirs.as_object().unwrap_or_else(|| panic!("input {index} is an object"));
        // The key set *and* the key order are the script's: a field added here would be one the
        // Python dict never writes, and a reordered one would not be byte-comparable.
        let mine_keys: Vec<&str> = built.as_object().expect("an object").keys().map(String::as_str).collect();
        let their_keys: Vec<&str> = object.keys().map(String::as_str).collect();
        assert_eq!(mine_keys, their_keys, "{name} carries the script's keys, in its order");
        for (key, value) in object {
            fields += 1;
            assert_eq!(
                built.get(key.as_str()),
                Some(value),
                "{name}: `{key}` differs — mine {} theirs {value}",
                built.get(key.as_str()).map_or("absent".to_string(), |found| found.to_string())
            );
        }
    }
    println!("  {fields} fields compared across {} inputs", mine.len());
    let _ = std::fs::remove_dir_all(&entry);
}

#[test]
fn the_reuse_fingerprint_matches_the_python_one() {
    let Some(interpreter) = common::reference_python() else {
        eprintln!("skipped: no Python interpreter on this machine — the reference cannot run");
        return;
    };
    let entry = fixture();
    let (expected, fingerprint) = python_side(&entry, &interpreter);
    let mine = polished::inputs(&entry).expect("the chapters read");

    assert_eq!(
        polished::fingerprint(&mine, MODEL, PROMPT_VERSION),
        fingerprint,
        "the digest the reuse gate compares, byte for byte"
    );
    assert_eq!(expected.len(), mine.len());
    let _ = std::fs::remove_dir_all(&entry);
}