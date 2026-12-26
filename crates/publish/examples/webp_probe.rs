//! One PNG out as a WebP with the project's own Rust route (task `00374`).
//!
//! Usage: `cargo run -p publish --example webp_probe -- <in.png> <out.webp>`
//!
//! The measurement instrument for the small-pictures step. The reader's remark 5 asked where
//! the conversion to webp lands; this is the instrument that answers whether the pipeline can
//! carry it in Rust, against the `cwebp` binary the earlier figure was taken with.
//!
//! **The route is lossless** (task `00411`, 2026-12-26), so what this writes is what the product writes and not a
//! comparison against a setting.

use std::path::PathBuf;

fn main() {
    let input = PathBuf::from(std::env::args().nth(1).expect("a png file"));
    let output = PathBuf::from(std::env::args().nth(2).expect("an output path"));

    let png = std::fs::read(&input).expect("read the png");

    match publish::webp::encode(&png) {
        Some(bytes) => {
            std::fs::write(&output, &bytes).expect("write the webp");
            println!("OK png {} -> webp {} -> {}", png.len(), bytes.len(), output.display());
        }
        None => println!("ERR the picture did not encode"),
    }
}