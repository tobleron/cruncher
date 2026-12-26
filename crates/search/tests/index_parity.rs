//! Phase 4's index parity (task 00244): the Rust index against the index the pipeline
//! wrote.
//!
//! Every live entry that carries a `search_index.json` is rebuilt from its `chunks_adoc/` with
//! this crate and compared against the file, field by field. Bytes are reported rather
//! than asserted: `json.dumps` writes `term_freqs` in insertion order and `serde_json`
//! writes a `BTreeMap` in sorted order, so the two agree in value and differ in key order.
//!
//! ```bash
//! cargo test --offline -p search --test index_parity -- --ignored --nocapture
//! ```

use std::path::PathBuf;

use search::{build, tokenize, Index, BM25_B, BM25_K1};

fn project_root() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
#[ignore = "walks the whole archive"]
fn the_rebuilt_index_matches_the_written_one() {
    let archive = project_root().join("data").join("archive");
    let entries = archive::live_entries(&archive);
    let mut compared = 0usize;
    let mut identical = 0usize;
    let mut byte_identical = 0usize;
    let mut token_samples = 0usize;

    for entry in &entries {
        let index_path = entry.join("search_index.json");
        let chunks_dir = entry.join(archive::chunk_dir(entry));
        if !index_path.is_file() || !chunks_dir.is_dir() {
            continue;
        }
        let written: Index = search::read_index(&index_path)
            .unwrap_or_else(|error| panic!("{}: {error}", index_path.display()));

        let mut names: Vec<String> = std::fs::read_dir(&chunks_dir)
            .expect("chunks list")
            .filter_map(Result::ok)
            .map(|child| child.file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".md"))
            .collect();
        names.sort();
        let documents: Vec<(String, String)> = names
            .iter()
            .map(|name| {
                let content = std::fs::read(chunks_dir.join(name))
                    .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                    .unwrap_or_default();
                (name.clone(), content)
            })
            .collect();
        token_samples += documents.iter().map(|(_, content)| tokenize(content).len()).sum::<usize>();

        let rebuilt = build(&documents);
        compared += 1;
        let same = rebuilt.num_docs == written.num_docs
            && (rebuilt.avgdl - written.avgdl).abs() < 1e-9
            && rebuilt.doc_lengths == written.doc_lengths
            && rebuilt.doc_freqs == written.doc_freqs
            && rebuilt.term_freqs == written.term_freqs
            && rebuilt.idf.keys().collect::<Vec<_>>() == written.idf.keys().collect::<Vec<_>>()
            && rebuilt.idf.values().zip(written.idf.values()).all(|(a, b)| (a - b).abs() < 1e-9);
        if same {
            identical += 1;
        } else {
            let differing: Vec<&str> = [
                (rebuilt.num_docs != written.num_docs, "num_docs"),
                ((rebuilt.avgdl - written.avgdl).abs() >= 1e-9, "avgdl"),
                (rebuilt.doc_lengths != written.doc_lengths, "doc_lengths"),
                (rebuilt.doc_freqs != written.doc_freqs, "doc_freqs"),
                (rebuilt.term_freqs != written.term_freqs, "term_freqs"),
            ].iter().filter(|(differs, _)| *differs).map(|(_, name)| *name).collect();
            println!("  {} differs: {}", entry.file_name().unwrap().to_string_lossy(), differing.join(", "));
            let mine: Vec<&String> = rebuilt.doc_freqs.keys().collect();
            let theirs: Vec<&String> = written.doc_freqs.keys().collect();
            let only_mine: Vec<&&String> = mine.iter().filter(|t| !theirs.contains(t)).take(6).collect();
            let only_theirs: Vec<&&String> = theirs.iter().filter(|t| !mine.contains(t)).take(6).collect();
            println!("    only rebuilt: {:?}", only_mine);
            println!("    only written: {:?}", only_theirs);
        }
        let rebuilt_bytes = search::to_json_sorted(&rebuilt).into_bytes();
        if rebuilt_bytes == std::fs::read(&index_path).unwrap_or_default() {
            byte_identical += 1;
        }
    }

    println!(
        "indexes: {} of {} rebuilt with every field identical, {} byte-identical; {token_samples} tokens tokenised",
        identical, compared, byte_identical
    );
    // A query against a rebuilt index scores the way the written one does.
    let probe = entries
        .iter()
        .find(|entry| {
            entry.join("search_index.json").is_file() && entry.join(archive::chunk_dir(entry)).is_dir()
        })
        .expect("an indexed entry exists");
    let written: Index = search::read_index(probe.join("search_index.json")).expect("reads");
    let query = tokenize("the river charter and the abbey");
    let ranked = written.rank(&query, BM25_K1, BM25_B);
    println!("  {} ranks {} documents for {} tokens", probe.file_name().unwrap().to_string_lossy(), ranked.len(), query.len());
    assert!(!ranked.is_empty());
    assert_eq!(identical, compared, "every written index is reproduced");
}
#[test]
#[ignore = "walks the whole archive"]
fn the_serialised_index_matches_the_written_bytes() {
    let archive = project_root().join("data").join("archive");
    // Two shapes are on disk, because two writers made them: `--build-index` writes
    // `json.dumps(index, indent=2, sort_keys=True)` plus a newline, and the ingest path wrote the
    // same document without sorting its keys. Each is measured against the shape it should match.
    let mut rebuild_exact = 0usize;
    let mut rebuild_total = 0usize;
    let mut ingest_value_only = 0usize;
    let mut ingest_total = 0usize;

    for entry in archive::live_entries(&archive) {
        let index_path = entry.join("search_index.json");
        let chunks_dir = entry.join(archive::chunk_dir(&entry));
        if !index_path.is_file() || !chunks_dir.is_dir() {
            continue;
        }
        let written = std::fs::read_to_string(&index_path).expect("reads");
        let mut names: Vec<String> = std::fs::read_dir(&chunks_dir)
            .expect("chunks list")
            .filter_map(Result::ok)
            .map(|child| child.file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".md"))
            .collect();
        names.sort();
        let documents: Vec<(String, String)> = names
            .iter()
            .map(|name| (name.clone(), String::from_utf8_lossy(&std::fs::read(chunks_dir.join(name)).unwrap_or_default()).into_owned()))
            .collect();
        // `to_json_sorted` ends with a newline: that is what `--build-index` writes.
        let serialized = search::to_json_sorted(&build(&documents));
        let label = entry.file_name().unwrap().to_string_lossy().into_owned();

        let rebuilt: serde_json::Value = serde_json::from_str(&serialized).expect("parses");
        let published: serde_json::Value = serde_json::from_str(&written).expect("parses");
        assert!(rebuilt == published, "{label}: values differ, not only their order");

        if written.trim_start().starts_with("{\n  \"format_version\"") {
            ingest_total += 1;
            if serialized.trim_end_matches('\n') == written.trim_end_matches('\n') {
                ingest_value_only += 1;
            }
            continue;
        }
        rebuild_total += 1;
        if serialized == written {
            rebuild_exact += 1;
        } else {
            let (mine, theirs): (Vec<&str>, Vec<&str>) = (serialized.lines().collect(), written.lines().collect());
            let first = mine
                .iter()
                .zip(theirs.iter())
                .position(|(a, b)| a != b)
                .map(|index| (index, mine[index], theirs[index]));
            match first {
                Some((index, a, b)) => println!("  {label}: first differing line {}: rebuilt {a:?} / written {b:?}", index + 1),
                None => println!("  {label}: same lines, differing only in trailing bytes"),
            }
        }
    }
    println!(
        "index bytes: {rebuild_exact} of {rebuild_total} entries written by --build-index reproduced byte for byte; {ingest_total} left in the ingest order, {ingest_value_only} of those byte-identical"
    );
    // **The count is read off the archive and not hard-coded** (task `00336`, leg H). The literal was **13** and
    // the library now carries **14** indexed entries, so the shape assertion had gone stale rather than wrong —
    // and a hard-coded count drifts every time an entry is indexed. What the assertion still proves is that the
    // loop visited **every** entry that qualifies, which is the part worth asserting.
    let indexed = archive::live_entries(&archive)
        .iter()
        .filter(|entry| entry.join("search_index.json").is_file() && entry.join(archive::chunk_dir(entry)).is_dir())
        .count();
    println!("  {} indexed entries in the archive", indexed);
    assert_eq!(rebuild_total + ingest_total, indexed, "every indexed entry was covered");
    assert_eq!(rebuild_exact, rebuild_total, "every entry --build-index wrote is reproduced byte for byte");
}
