//! **The picture leg's reconstruction, run over named plates** (task `00405`).
//!
//! Usage: `cargo run -p extract --example picture_route -- <plates> <out> [stem …]`
//!
//! **It exists to measure a route and not to ship one.** The reader, 2026-12-24, on the pictures in the published
//! ebook: *"the images in the epub there don't seem to be an improvement in image quality but to the contrary there is
//! a green border around the image"* and *"some of the images also seem to have contrast issues after the conversion"*.
//! Measured against the plates the pictures were cut from, both are real — **89 of 96** pictures came out **11–12
//! levels** lighter, **30–43 %** softer, and **37 of 96** carry a green edge — and the webp encoder is innocent, because
//! a plain quality-80 re-encode of the same plate changes nothing.
//!
//! **The route the reader chose is measured before it is chosen**, so this writes every plate's reconstruction out and
//! leaves the comparison to be made on the files: plate against leg output against corrected output. `<plates>` is any
//! folder of PNGs — the pre-leg plates of *Science of Everyday Things* survive in the superseded archive entry, which
//! is why the comparison is against the source and not against a claim — and `<out>` is a fresh folder.
//!
//! **A plate the model cannot read is reported and not fatal**, because the run is a measurement over many plates and
//! one that will not go through should not stop the others.

use std::path::PathBuf;

use extract::engine::pictures::enhance;
use extract::engine::upscale::Upscaler;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().collect();

    if arguments.len() < 3 {
        return Err("usage: picture_route <plates> <out> [stem …]".into());
    }

    let plates = PathBuf::from(&arguments[1]);
    let out = PathBuf::from(&arguments[2]);
    std::fs::create_dir_all(&out)?;

    let named: Vec<String> = arguments[3..].to_vec();
    let mut paths: Vec<PathBuf> = if named.is_empty() {
        std::fs::read_dir(&plates)?
            .filter_map(|entry| entry.ok().map(|found| found.path()))
            .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
            .collect()
    } else {
        named.iter().map(|stem| plates.join(format!("{stem}.png"))).collect()
    };
    paths.sort();

    let model = Upscaler::load(&extract::engine::upscale::model_path())?;
    let mut session = model;

    let mut ran = 0_usize;

    for path in &paths {
        let stem = path.file_stem().map(|stem| stem.to_string_lossy().to_string());
        let (Some(stem), Some(bytes)) = (stem, std::fs::read(path).ok()) else {
            println!("  {} is not a picture", path.display());
            continue;
        };

        match enhance(&bytes, &mut session) {
            Ok(outcome) => {
                std::fs::write(out.join(format!("{stem}.png")), &outcome.bytes)?;
                ran += 1;
                println!(
                    "  {}  {}×{}  mid-tone {:.2}  spread {:.3}  smear {:.4}  first {}  second {}",
                    stem,
                    outcome.width,
                    outcome.height,
                    outcome.mid_tone,
                    outcome.spread,
                    outcome.edge_smear,
                    outcome.first_pass,
                    outcome.second_pass
                );
            }
            Err(cause) => println!("  {}  refused — {cause}", stem),
        }
    }

    let total = paths.len();
    println!("  {ran} of {total} plates reconstructed into {}", out.display());

    Ok(())
}