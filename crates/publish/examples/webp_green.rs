//! **Where the green comes from, and what each route costs** (task `00411`).
//!
//! Usage: `cargo run -p publish --example webp_green -- <png-or-folder> <out-dir>`
//!
//! The published plates carry a green frame — **116 of 154** — and the picture leg's own output does not: the same
//! picture comes out of `pictures::enhance` with **0** green pixels and out of the encoder with **3 408**. So the
//! green is the encoder's, and this runs one picture (or a folder of them) through both routes `image-webp` carries,
//! so the green and the byte cost are read at the step that produces them and not inferred from the file on disk.
//!
//! **The two routes are two different writers.** `image-webp` 0.2.5 carries a lossless encoder and a **pure-Rust VP8
//! writer** for the lossy one (`src/lossy/`, with its own `yuv.rs`, `loop_filter.rs` and `arithmetic_encoder.rs`),
//! and libwebp — the C library `cwebp` runs — is neither of them. So the lossy row is this crate's writer and not the
//! library the reader's own comparison was taken with, which is why both are measured and printed side by side.

use std::path::PathBuf;

use image::{ImageFormat, RgbaImage};
use image_webp::{ColorType, EncoderParams, WebPEncoder};

/// **The two routes this crate can reach**, named so a reading is taken off a file and not off a print.
const ROUTES: [&str; 2] = ["project-lossy", "project-lossless"];

/// **The quality the lossy row is measured at** — `cwebp -q 80`, the setting the module's earlier figure was taken
/// with. It lives here and not in the library because the product runs the lossless route, which has no quality.
const LOSSY_QUALITY: u8 = 80;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().collect();

    if arguments.len() < 3 {
        return Err("usage: webp_green <png-or-folder> <out-dir>".into());
    }

    let input = PathBuf::from(&arguments[1]);
    let out = PathBuf::from(&arguments[2]);

    std::fs::create_dir_all(&out)?;

    let pictures: Vec<PathBuf> = if input.is_dir() {
        let mut found: Vec<PathBuf> = std::fs::read_dir(&input)?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|kind| kind == "png"))
            .collect();
        found.sort();
        found
    } else {
        vec![input]
    };

    let mut png_total = 0usize;
    let mut route_total = [0usize; ROUTES.len()];

    for path in &pictures {
        let png = std::fs::read(path).map_err(|cause| format!("{} — {cause}", path.display()))?;
        let rgba: RgbaImage = image::load(std::io::Cursor::new(&png), ImageFormat::Png)?.to_rgba8();
        let stem = path.file_stem().expect("a picture has a name").to_string_lossy().to_string();

        png_total += png.len();

        for (index, route) in ROUTES.iter().enumerate() {
            let bytes = encode(&rgba, route)?;
            route_total[index] += bytes.len();

            std::fs::write(out.join(format!("{stem}-{route}.webp")), &bytes)?;
        }

        println!("  {stem}  png {} bytes", png.len());
    }

    println!();
    println!("  plates {}   png {} bytes", pictures.len(), png_total);

    for (index, route) in ROUTES.iter().enumerate() {
        let share = 100.0 * route_total[index] as f64 / png_total as f64;
        println!("  {route:18}  {:>12} bytes   {:.1} % of the png", route_total[index], share);
    }

    Ok(())
}

/// **One picture out as a WebP on one route**, through the same encoder the project's own `encode` reaches.
fn encode(rgba: &RgbaImage, route: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let lossy = route.ends_with("lossy");

    // **The lossy route hands the picture over opaque**, which is what the project does today, and the lossless one
    // keeps the alpha — the same two branches `publish::webp::encode` takes.
    let raw: Vec<u8> = if lossy {
        rgba.pixels().flat_map(|pixel| [pixel[0], pixel[1], pixel[2]]).collect()
    } else {
        rgba.as_raw().to_vec()
    };

    let color = if lossy { ColorType::Rgb8 } else { ColorType::Rgba8 };

    let mut out = Vec::new();
    let mut encoder = WebPEncoder::new(&mut out);

    let mut params = EncoderParams::default();
    params.use_lossy = lossy;
    params.lossy_quality = LOSSY_QUALITY;
    encoder.set_params(params);

    encoder.encode(&raw, rgba.width(), rgba.height(), color)?;

    Ok(out)
}