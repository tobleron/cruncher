//! `--describe-figures NAME` (task `00376`): one line per picture, and it is cached in the entry.
//!
//! The reader, 2026-12-21: *"The markdown will have the picture figure number + the description generated for that
//! picture in ultra concise output so that it does not add a lot of noise the content but still let the model that
//! will process the markdown chunk later to have a gist of what it is, as if it is like metadata."*
//!
//! **The reading is a reading and not a fact**, so it is stored beside the pictures it describes and named with the
//! model that made it — `00335` step 3's cache, keyed on the figure and the model, for the reason the archive's own
//! rule gives: an identical file processed twice produces an identical entry, and a leg that drifts between runs
//! breaks that rule unless its answer is computed once and read back.
//!
//! **Only the pictures the book cites are read.** Measured over the entry: **147** picture files and **92** cited by
//! the chapters, so **55** would be described and never read by anyone. The cited set is taken off the canonical
//! chapters, which is the same set the book resolves against.
//!
//! **A picture that will not be described keeps its slot**, and the run says how many were left rather than writing
//! a number beside nothing — the same reading `assemble::write_pictures` takes over a book that can carry hundreds.
//!
//! Exit code: `0` when the run reached the endpoint, `1` when a named entry is missing, packed, or carries no
//! pictures to read.

use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};

use archive::is_compressed;
use chunk::descriptions::{self, Descriptions};
use llm::{self, Config};

const RULE: &str = "============================================================";

/// **One entry's cited pictures, each described once and cached.**
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);

    if !entry.is_dir() {
        println!("  ✗ No archive entry: {name}");
        return Ok(1);
    }

    if is_compressed(&entry) {
        println!("  – {name} is packed — its pictures live inside the payload and are not read beside it");
        return Ok(1);
    }

    let figures = entry.join("figures");
    let cache = figures.join(descriptions::FILE);
    let mut readings = Descriptions::read(&cache);

    let config = Config::from_environment();
    readings.with_model(config.model.clone());

    let cited = cited_pictures(&entry)?;

    if cited.is_empty() {
        println!("  ✗ {name} carries no cited pictures to describe");
        return Ok(1);
    }

    println!("{RULE}");
    println!("  Describing the pictures — {name}");
    println!("{RULE}");
    println!("  Cited pictures:       {}", cited.len());
    println!("  Already described:    {}", readings.count());

    let mut described = 0usize;
    let mut failed = 0usize;
    let mut seconds = 0.0f64;
    let started = Instant::now();

    for (index, figure) in cited.iter().enumerate() {
        if readings.lookup(figure).is_some() {
            continue;
        }

        let path = figures.join(format!("{figure}.png"));
        let png = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let caption = caption_of(&entry, figure);

        let turn = llm::Message::image(descriptions::question(caption.as_deref()), llm::vision::data_url(&png));
        let answer = llm::complete(&config, &[turn], 0.0, Some(descriptions::TOKENS));
        seconds += answer.as_ref().map_or(0.0, |completion| completion.elapsed_ms / 1000.0);

        match answer {
            Ok(completion) => match descriptions::settled(&completion.content) {
                Some(description) => {
                    readings.put(figure, description);
                    described += 1;
                }
                None => {
                    failed += 1;
                    println!("  ! {} — the answer was not a line", figure);
                }
            },
            Err(cause) => {
                failed += 1;
                println!("  ! {} — the endpoint failed: {cause}", figure);
            }
        }

        if (index + 1) % 10 == 0 {
            println!("  {}  picture {} of {}  {}  {:.1} s a picture", elapsed(started), index + 1, cited.len(), readings.count(), seconds / (index + 1) as f64);
        }
    }

    if described > 0 || readings.count() > 0 {
        readings.write(&cache).context("writing the readings beside the pictures")?;
    }

    println!("{RULE}");
    println!("  Described now:        {described}");
    println!("  Left as they were:    {failed}");
    println!("  Carried in the entry: {}", readings.count());
    println!("  {}  {}", if seconds > 0.0 { format!("{:.1} s a picture", seconds / described.max(1) as f64) } else { "no call was priced".to_string() }, elapsed(started));
    println!("  {}", cache.display());
    println!("{RULE}");
    println!();
    println!("  Re-cut the entry to carry them in both editions.");

    Ok(0)
}

/// **The pictures the book cites**, off the canonical chapters — the same set the assembled book resolves against,
/// so nothing is described that no reader will meet.
fn cited_pictures(entry: &Path) -> Result<Vec<String>> {
    let chapters = entry.join("chunks_adoc");
    let mut names: Vec<String> = Vec::new();

    let Ok(entries) = std::fs::read_dir(&chapters) else { return Ok(names) };

    for directory in entries.flatten() {
        let path = directory.path();

        if path.extension().map(|extension| extension != "adoc").unwrap_or(true) {
            continue;
        }

        let Ok(text) = std::fs::read_to_string(&path) else { continue };

        for line in text.lines() {
            // The reference is `image::../figures/p00021-00.png[figure]`, and the name the entry files the picture
            // under is the last stretch of the path with the mark taken off it.
            let Some(address) = line.trim().strip_prefix("image::") else { continue };
            let name = address.split('/').next_back().unwrap_or(address);
            let stem = name.split('[').next().unwrap_or(name).trim_end_matches(".png");

            if !stem.is_empty() && !names.iter().any(|held: &String| held == stem) {
                names.push(stem.to_string());
            }
        }
    }

    names.sort();

    Ok(names)
}

/// **The caption the book prints under a picture**, when it prints one — offered to the model so the description says
/// what the caption does not, and not a repeat of it.
fn caption_of(entry: &Path, figure: &str) -> Option<String> {
    let chapters = entry.join("chunks_adoc");
    let Ok(entries) = std::fs::read_dir(&chapters) else { return None };

    for directory in entries.flatten() {
        let path = directory.path();

        if path.extension().map(|extension| extension != "adoc").unwrap_or(true) {
            continue;
        }

        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let lines: Vec<&str> = text.lines().collect();

        for (index, line) in lines.iter().enumerate() {
            if !line.trim().contains(&format!("{figure}.png")) {
                continue;
            }

            // **The caption is the line above the mark** (task `00390`), because the canonical edition writes it in
            // the block's own title mark. **And it is a caption only when it carries that mark**, so a picture the
            // book does not caption reads as one rather than taking the prose above it — which is what the old
            // reading did, since every non-empty line under a picture qualified.
            let preceding = lines[..index].iter().rev().map(|line| line.trim()).find(|line| !line.is_empty());

            return preceding
                .filter(|line| line.starts_with('.') && !line.starts_with(". "))
                .map(|line| line.trim_start_matches('.').to_string());
        }
    }

    None
}

fn elapsed(started: Instant) -> String {
    let seconds = started.elapsed().as_secs();
    format!("{} min {} s", seconds / 60, seconds % 60)
}