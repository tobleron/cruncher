//! **The picture leg's scan, run over a book's published figures** (task `00326`, round 7).
//!
//! Usage: `cargo run -p extract --example picture_scan -- <entry>`, where `<entry>` is an archive entry holding
//! `figures/`.
//!
//! **The figure it exists for is `SPREAD_TARGET`** — the local difference a picture is sharpened toward — and the
//! reader's rule is that the analysis is per image and not fitted on a sample: *"the edge analysis should be PER image
//! not a standard measured on a sample because each image is different."* So the distribution is printed and the
//! target is read off it, not the other way round.
//!
//! **The measure runs on grey and the mask runs on colour**, which is the reconciliation the reader asked for: the
//! crop leg's buffer is grey because `cut` returns one, and a picture's colour is what the mask has to keep.

use std::path::PathBuf;

use extract::engine::sharpen::{scan, MASK_SCALE, SPREAD_TARGET};

/// One figure and what the scan read off it.
type Row = (String, u32, u32, f64, f64);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() != 2 {
        return Err("usage: picture_scan <entry>".into());
    }

    let figures = PathBuf::from(&arguments[1]).join("figures");
    if !figures.is_dir() {
        return Err(format!("{} holds no figures folder", arguments[1]).into());
    }

    let mut names: Vec<PathBuf> = std::fs::read_dir(&figures)?
        .filter_map(|entry| entry.ok().map(|found| found.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
        .collect();
    names.sort();

    let mut rows: Vec<Row> = Vec::new();

    for path in &names {
        let greyed = image::open(path)?.to_luma8();
        let (width, height) = greyed.dimensions();

        let reading = scan(greyed.as_raw(), width as usize, height as usize);

        rows.push((
            path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            width,
            height,
            reading.mid_tone,
            reading.spread,
        ));
    }

    rows.sort_by(|left, right| left.4.partial_cmp(&right.4).unwrap_or(std::cmp::Ordering::Equal));

    for row in &rows {
        println!("{} {}x{} mid_tone={:.2} spread={:.2}", row.0, row.1, row.2, row.3, row.4);
    }

    let spreads: Vec<f64> = rows.iter().map(|row| row.4).collect();

    // **Sorted on its own**, because `rows` is sorted by spread and a median read off an unsorted set is not one.
    let mut mid_tones: Vec<f64> = rows.iter().map(|row| row.3).collect();
    mid_tones.sort_by(f64::total_cmp);

    println!();
    println!("figures={}", rows.len());
    println!(
        "spread min={:.2} p10={:.2} median={:.2} p90={:.2} max={:.2}",
        spreads.first().copied().unwrap_or(0.0),
        percentile(&spreads, 0.10),
        percentile(&spreads, 0.50),
        percentile(&spreads, 0.90),
        spreads.last().copied().unwrap_or(0.0)
    );
    println!(
        "mid_tone min={:.2} median={:.2} max={:.2}",
        mid_tones.first().copied().unwrap_or(0.0),
        percentile(&mid_tones, 0.50),
        mid_tones.last().copied().unwrap_or(0.0)
    );
    println!("SPREAD_TARGET={:.1} MASK_SCALE={}", SPREAD_TARGET, MASK_SCALE);
    println!(
        "pictures under the target={} of {} — those are the ones the first pass sharpens",
        spreads.iter().filter(|&&value| value < SPREAD_TARGET).count(),
        rows.len()
    );

    Ok(())
}

/// **One percentile of a sorted set**, and the set is sorted by the caller.
fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }

    let last = sorted.len() - 1;
    sorted[(fraction * last as f64).round() as usize]
}