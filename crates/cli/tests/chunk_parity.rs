//! `--chunk`'s parity job (task 00244, Phase 6 tail): `_python_scripts/chunking/toc_chunker.py <file>`
//! against `crunch --chunk <file>`.
//!
//! **The two runs are not expected to agree, and the job's deliverable is the measurement.** The
//! script carries its own outline parsing; the Rust command runs the pipeline's (task `00246`,
//! step 2 decided by the reader), and the two disagree on a real book in counts, in names and in
//! page ranges. So the tests below assert what must hold — the console shape, the exit codes, the
//! artefacts a run says it wrote actually being there — and *print* the disagreement rather than
//! smoothing it over with an equality that would fail.
//!
//! Two of the tests need no book at all and run in `cargo test --offline -p cli`: a missing file
//! is refused, and a source the script cannot read is still chunked. The third walks the library
//! and is `#[ignore]`d, the way the other parity jobs are:
//!
//! ```bash
//! cargo test --offline -p cli --test chunk_parity -- --ignored --nocapture
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

use chunk::chunk::normalize_title;

/// The repository root, from the manifest directory (a test binary's cwd is the crate).
fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(command: &mut Command) -> (String, Option<i32>) {
    let output = command.output().expect("the command runs");
    (String::from_utf8_lossy(&output.stdout).into_owned(), output.status.code())
}

/// One number off the console, as `  Key: value`. `None` when the line is not there — which is
/// what a run that died before printing it looks like.
fn printed(text: &str, key: &str) -> Option<String> {
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("  {key}: ")))
        .map(str::to_string)
}

/// The last line a run printed that says something — the reason a failed run names, which is what a
/// skipped book is reported by rather than by an exit code alone.
///
/// Punctuation is not a reason: `ExtractError`'s message is multi-line and the last line of it is a
/// closing `)`, which was measured and is why this filters on a letter rather than on emptiness.
fn last_line_of(text: &str) -> String {
    text.lines()
        .rev()
        .map(str::trim)
        .find(|line| line.chars().any(char::is_alphanumeric))
        .map(str::to_string)
        .unwrap_or_else(|| "nothing printed".to_string())
}

/// A run's counts, as the console reports them.
#[derive(Debug, Default)]
struct Counts {
    pages: Option<String>,
    outline: Option<String>,
    map: Option<String>,
    chunks: Option<String>,
}

fn counts_of(text: &str) -> Counts {
    Counts {
        pages: printed(text, "Total pages"),
        outline: printed(text, "Outline entries"),
        map: printed(text, "Map entries"),
        chunks: printed(text, "Chunks created"),
    }
}

/// The `entries` block of a `map.yaml`, as `(title, start page, end page)` with the titles
/// normalised the way both sides normalise them.
fn map_entries(map_yaml: &[u8]) -> Vec<(String, Option<i64>, Option<i64>)> {
    let parsed: serde_yaml::Value = serde_yaml::from_slice(map_yaml).expect("the map parses");
    parsed
        .get("entries")
        .and_then(serde_yaml::Value::as_sequence)
        .map(|entries| {
            entries
                .iter()
                .filter_map(|entry| {
                    let title = normalize_title(entry.get("title")?.as_str()?);
                    Some((title, entry.get("start_page").and_then(serde_yaml::Value::as_i64), entry.get("end_page").and_then(serde_yaml::Value::as_i64)))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn chunk_files(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(directory)
        .map(|listing| {
            listing
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Every document the library holds as a loose original: `data/input/` first, then the archive, in
/// name order.
///
/// **Two filters, both added under task `00282`, and both for the same reason.** `read_dir` returns
/// everything in a directory, and the working tree's `data/input/` carries more than documents — a
/// directory left by an earlier measurement and a `.json` beside it — so handing those to `--chunk`
/// asked a pipeline to read a folder. And `data/input/` is no longer empty: this file's own note said
/// *"the archive is what the job reads"*, which stopped being true when the library arrived in it.
/// So the set is the extensions the pipeline reads (`crates/extract`, `engine::handles` and
/// `engine::sources::handles` — the same list `ExtractError::Format` names), and a directory is not
/// a document.
fn documents() -> Vec<PathBuf> {
    let root = project_root();
    let from_input = read_dir(root.join("data").join("input"))
        .into_iter()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && readable(path))
        .collect::<Vec<_>>();
    let from_archive = read_dir(root.join("data").join("archive"))
        .into_iter()
        .flat_map(|entry| {
            let directory = entry.path();
            // A compressed entry keeps `cksum` plain and its original inside `payload.lzma`, so
            // there is no loose file to hand either implementation; the suffix is `original.pdf`
            // or `original.Pdf`, and neither is assumed here.
            read_dir(directory.clone())
                .into_iter()
                .filter(|file| file.file_name().to_string_lossy().starts_with("original."))
                .map(move |file| directory.join(file.file_name()))
        })
        .collect::<Vec<_>>();
    from_input.into_iter().chain(from_archive).filter(|path| readable(path)).collect()
}

/// Whether the pipeline reads this extension. The same list `ExtractError::Format` names, so a
/// document the job hands to `--chunk` is one the engine has a reader for.
fn readable(path: &Path) -> bool {
    path.extension()
        .map(|extension| {
            let extension = extension.to_string_lossy().to_lowercase();
            matches!(extension.as_str(), "pdf" | "epub" | "docx" | "txt" | "html")
        })
        .unwrap_or(false)
}

/// One directory listing, in name order, empty when the directory is not there.
fn read_dir(path: PathBuf) -> Vec<std::fs::DirEntry> {
    let mut entries: Vec<std::fs::DirEntry> = std::fs::read_dir(&path)
        .map(|listing| listing.filter_map(Result::ok).collect())
        .unwrap_or_default();
    entries.sort_by_key(|entry| entry.file_name());
    entries
}

/// A file the script warns about and then reads anyway is the case the warning is for; a file it
/// cannot read at all is the case this command now covers. Measured: `fitz.open` on an EPUB
/// segfaults the script (exit 139), while the extraction service reads it as 1 005 sections.
#[test]
fn a_non_pdf_source_is_warned_about_and_still_chunked() {
    let root = project_root();
    let scratch = std::env::temp_dir().join("cruncher-chunk-parity-text");
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).expect("the scratch directory");
    let source = scratch.join("charter.txt");
    std::fs::write(&source, "The river charter records that the river runs north of the mill.\n").expect("the source");
    let output = scratch.join("out");

    let (text, code) = run(
        Command::new(env!("CARGO_BIN_EXE_crunch"))
            .arg("--chunk")
            .arg(&source)
            .arg("--output")
            .arg(&output)
            .arg("--project-dir")
            .arg(&root),
    );
    assert_eq!(code, Some(0), "a source with no pages is a run, not a failure");
    assert!(text.starts_with("WARNING: File may not be a PDF: charter.txt\n"), "{text}");
    assert!(text.contains("  Document: charter.txt\n"), "{text}");

    // A sectioned source has no pages, so the chunk list prints the page numbers as `None` — the
    // same `f"… (pp. {start}-{end})"` interpolation the script's own list uses.
    //
    // **The name is the paged leg's**, and the reader authorised it: `<5-digit index>_<title>` opening at
    // `00000` (*"Your file naming format is correct already 5 digit index plus title etc."*). The sectioned
    // leg took `chunk_{:03}_` and kept it, so both legs called one builder and this assertion moved with them.
    // **Both directories, because the migration writes two copies** (task `00336`, leg C): `chunks_adoc/` carries the
    // canonical edition and `chunks_md/` the derived copy the chat, the index and the app read. The name convention
    // and the five-digit index are unchanged on both sides — only the extension is the form's.
    assert!(text.contains("00000_Document text.adoc (pp. None-None)\n"), "{text}");
    assert_eq!(chunk_files(&output.join("chunks_adoc")), vec!["00000_Document text.adoc".to_string()]);
    assert_eq!(chunk_files(&output.join("chunks_md")), vec!["00000_Document text.md".to_string()]);
}

/// `main()` checks the file before it checks the suffix, so a missing file is `ERROR:`, not the
/// ingest branch's `  ✗ File not found:`, and exits 1.
#[test]
fn a_missing_file_is_reported_and_exits_one() {
    let (text, code) = run(
        Command::new(env!("CARGO_BIN_EXE_crunch"))
            .arg("--chunk")
            .arg("/no/such/book.pdf")
            .arg("--project-dir")
            .arg(project_root()),
    );
    assert_eq!(code, Some(1));
    assert_eq!(text, "ERROR: File not found: /no/such/book.pdf\n");
}

/// The measurement: every document in the library, both implementations, and the disagreement
/// printed as numbers.
///
/// Asserted per document: the Rust run exits 0 and writes what its console says it wrote; and
/// where the script ran at all, the two agree on the page count — both read the same PDF, so a
/// disagreement there would be a defect in the seam rather than a difference of parsers.
#[test]
#[ignore = "runs the Python script over the library"]
fn the_two_structure_passes_are_measured_over_the_library() {
    let root = project_root();
    let interpreter = root.join("portable_tools/venv_data_cruncher/bin/python");
    let scratch = std::env::temp_dir().join("cruncher-chunk-parity-library");
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).expect("the scratch directory");

    println!(
        "  {:<46} {:>7} {:>8} {:>7} {:>7} {:>8} {:>7} {:>7}",
        "document", "py code", "py outline", "py map", "py chunks", "rs outline", "rs map", "rs chunks"
    );

    for (index, document) in documents().into_iter().enumerate() {
        // The file's own name, not its parent's: every book under `data/input/` shares the parent `input`,
        // so the parent named every row `input` and the table — which is the job's deliverable — said
        // nothing about which book a row was.
        let name = document
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| document.to_string_lossy().into_owned());

        // **The scratch directory is keyed on the position as well as the name, because the name is not
        // unique.** `documents()` walks the archive too, and every archived original is named
        // `original.<ext>` — the archived copy's own name, per `README.md` → *Archive Entry Format* and
        // `docs/GLOSSARY.md` — so thirteen distinct books arrive under one file name. Keyed on the name alone
        // they shared one directory and `--chunk` appended to it: `original.Pdf` printed *3 chunks* and
        // the directory held **26** files, 23 of them left by the book before it. The console figure was
        // right and the disk count was the collision, so the assertion failed on the harness rather than
        // on the pipeline. The printed row keeps the file name; only the directory is disambiguated.
        let parent = document
            .parent()
            .and_then(|parent| parent.file_name())
            .map(|parent| parent.to_string_lossy().into_owned())
            .unwrap_or_else(|| String::from("_root"));
        let slug = format!("{index:02}-{parent}-{name}");
        let python_dir = scratch.join(format!("{slug}.py"));
        let rust_dir = scratch.join(format!("{slug}.rust"));

        let (python_out, python_code) = run(
            Command::new(&interpreter)
                .arg("-I")
                .arg(root.join("_python_scripts/chunking/toc_chunker.py"))
                .arg(&document)
                .arg("--output")
                .arg(&python_dir),
        );
        let (rust_out, rust_code) = run(
            Command::new(env!("CARGO_BIN_EXE_crunch"))
                .arg("--chunk")
                .arg(&document)
                .arg("--output")
                .arg(&rust_dir)
                .arg("--project-dir")
                .arg(&root),
        );

        // **A book neither implementation can read is reported, not asserted away.** `00277` recorded
        // *Fk It (Fuck It)* as `FormatError` — unreadable by Pdfium — and asserting exit 0 on every
        // entry would make the job fail on a book the reference cannot read either. The pair of exit
        // codes is what decides it: both non-zero is the book, one non-zero is a divergence.
        if python_code != Some(0) && rust_code != Some(0) {
            println!(
                "  {:<46} {:>7} {:>8} {:>7} {:>7} {:>8} {:>7} {:>7}",
                name.chars().take(46).collect::<String>(), "crash", "-", "-", "-", "-", "-", "-"
            );
            println!("    neither reads it: script exited {python_code:?}, ported run exited {rust_code:?}");
            println!("    {}", last_line_of(&rust_out));
            continue;
        }

        // The Rust run is the ported one: it exits 0 and its artefacts are where it said.
        assert_eq!(rust_code, Some(0), "{name}: the ported run exits the way the script's success does");
        let rust = counts_of(&rust_out);
        let on_disk = map_entries(&std::fs::read(rust_dir.join("map.yaml")).expect("the map is written"));
        let files = chunk_files(&rust_dir.join("chunks_adoc"));
        assert_eq!(
            rust.map.as_deref().map(|count| count.parse::<usize>().ok()),
            Some(Some(on_disk.len())),
            "{name}: the map on disk is the count the console printed"
        );
        assert_eq!(
            rust.chunks.as_deref().map(|count| count.parse::<usize>().ok()),
            Some(Some(files.len())),
            "{name}: the chunk files are the count the console printed"
        );
        assert!(rust_dir.join("analysis.json").is_file(), "{name}: the analysis artefact is written");

        let python = counts_of(&python_out);
        println!(
            "  {:<46} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7}",
            truncate(&name, 46),
            python_code.map_or_else(|| "crash".to_string(), |code| code.to_string()),
            python.outline.as_deref().unwrap_or("-"),
            python.map.as_deref().unwrap_or("-"),
            python.chunks.as_deref().unwrap_or("-"),
            rust.outline.as_deref().unwrap_or("-"),
            rust.map.as_deref().unwrap_or("-"),
            rust.chunks.as_deref().unwrap_or("-"),
        );

        // Where the script ran at all, the page count is the same number: both read one PDF.
        if python_code == Some(0) {
            assert_eq!(python.pages, rust.pages, "{name}: the page count, both reading the same PDF");
        }

        // And the structure itself, on the books where both produced a map.
        let python_entries = map_entries(&std::fs::read(python_dir.join("map.yaml")).unwrap_or_default());
        let shared: Vec<&str> = python_entries
            .iter()
            .map(|(title, _, _)| title.as_str())
            .filter(|title| on_disk.iter().any(|(other, _, _)| other == title))
            .collect();
        let ranges_agree = python_entries
            .iter()
            .filter(|(title, start, end)| {
                on_disk
                    .iter()
                    .find(|(other, _, _)| other == title.as_str())
                    .is_some_and(|(_, other_start, other_end)| *start == *other_start && *end == *other_end)
            })
            .count();
        println!(
            "    {name}: {}/{} outline titles shared, {} of {} shared titles carry the same page range \
             (script {} chunks from {} entries; ported {} chunks from {} entries)",
            shared.len(),
            python_entries.len(),
            ranges_agree,
            shared.len(),
            python.chunks.as_deref().unwrap_or("?"),
            python_entries.len(),
            files.len(),
            on_disk.len(),
        );
    }
}

fn truncate(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}