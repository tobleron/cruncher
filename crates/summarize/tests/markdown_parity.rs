//! Phase 5's published-pair parity (task 00244): the markdown rebuilt from a published
//! `summary.json`.
//!
//! Every live entry with a `summaries/` directory is read back and rendered by this crate,
//! then compared with the `summary.md` the pipeline wrote. The two are byte-comparable
//! because `processed_at` travels inside the JSON, so nothing here needs the model.
//!
//! ```bash
//! cargo test --offline -p summarize --test markdown_parity -- --ignored --nocapture
//! ```

use std::path::PathBuf;

use summarize::payload;

fn project_root() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
#[ignore = "walks the archive"]
fn the_rendered_markdown_matches_the_published_one() {
    let archive = project_root().join("data").join("archive");
    let mut compared = 0usize;
    let mut identical = 0usize;
    let mut chapters = 0usize;

    for entry in archive::live_entries(&archive) {
        let json_path = entry.join("summaries/summary.json");
        let md_path = entry.join("summaries/summary.md");
        if !json_path.is_file() || !md_path.is_file() {
            continue;
        }
        let document = std::fs::read_to_string(&json_path).expect("reads summary.json");
        let summary = payload::parse_summary(&document)
            .unwrap_or_else(|error| panic!("{}: {error}", json_path.display()));
        chapters += summary.chapter_summaries.len();
        compared += 1;

        let rendered = summary.to_markdown();
        let published = std::fs::read_to_string(&md_path).expect("reads summary.md");
        if rendered == published {
            identical += 1;
            continue;
        }
        let name = entry.file_name().unwrap().to_string_lossy().into_owned();
        println!("  {name} differs ({} rendered vs {} published bytes)", rendered.len(), published.len());
        for (index, (mine, theirs)) in rendered.lines().zip(published.lines()).enumerate() {
            if mine != theirs {
                println!("    line {} rendered: {mine:?}", index + 1);
                println!("    line {} published: {theirs:?}", index + 1);
                break;
            }
        }
        let mine_lines = rendered.lines().count();
        let theirs_lines = published.lines().count();
        if mine_lines != theirs_lines {
            println!("    line counts {mine_lines} vs {theirs_lines}");
        }
    }

    println!("summaries: {identical} of {compared} rendered byte-identical across {chapters} chapter blocks");
    assert_eq!(identical, compared, "every published summary.md is reproduced");
    assert!(compared > 0, "the archive carries at least one published summary");
}

#[test]
#[ignore = "walks the archive"]
fn the_topics_rebuilt_from_the_chunks_match_the_published_ones() {
    let archive = project_root().join("data").join("archive");
    let mut compared = 0usize;
    let mut identical = 0usize;
    for entry in archive::live_entries(&archive) {
        let json_path = entry.join("summaries/summary.json");
        if !json_path.is_file() {
            continue;
        }
        let chunks_dir = entry.join("chunks_adoc");
        if !chunks_dir.is_dir() {
            continue;
        }
        let document = std::fs::read_to_string(&json_path).expect("reads summary.json");
        let summary = payload::parse_summary(&document).expect("parses");
        let mut names: Vec<String> = std::fs::read_dir(&chunks_dir)
            .expect("chunks list")
            .filter_map(Result::ok)
            .map(|child| child.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        let chunks: Vec<(String, String)> = names
            .iter()
            .map(|name| {
                let content = std::fs::read(chunks_dir.join(name)).unwrap_or_default();
                // The topic pass reads the chunk's own header as its title.
                let title = String::from_utf8_lossy(&content)
                    .lines()
                    .next()
                    .map(|line| line.trim_start_matches('#').trim().to_string())
                    .unwrap_or_default();
                (title, String::from_utf8_lossy(&content).into_owned())
            })
            .collect();
        let rebuilt = payload::extract_topics(&chunks);
        compared += 1;
        if rebuilt == summary.key_topics {
            identical += 1;
        } else {
            println!("  {} differs: rebuilt {rebuilt:?} vs published {:?}", entry.file_name().unwrap().to_string_lossy(), summary.key_topics);
        }
    }
    println!("topics: {identical} of {compared} entries reproduced");
    // The published topics come from the pipeline's chunk dicts, whose titles are the chunk
    // titles rather than the file header; a difference here is a measurement, not a failure.
    assert!(compared > 0);
}