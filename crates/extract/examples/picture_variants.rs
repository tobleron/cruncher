//! **One plate, every reading of it, in one run** (task `00405`).
//!
//! Usage: `cargo run -p extract --example picture_variants -- <plates> <out> <stem>`
//!
//! **It exists because the reader asked to see the routes side by side**, 2026-12-24: *"the original image is superior to
//! what we have produced"*, so the plate, the leg as it ran and the leg as it now runs have to be on one screen at the
//! same crop and the same zoom, and not described.
//!
//! **Four variants are written, and both readings of the residual come out of one run.** The first is the leg's own
//! sharpening with **no model at all**, so it can be seen on its own; the other two are the reader's five steps with the
//! model in the middle, differing only in the reconstruction:
//!
//! 1. `sharpen` — the two passes, nothing between them.
//! 2. `raw` — the residual added as the model returns it, which is the reading the published edition carried: **11–12
//!    levels** of lift on **89 of 96** pictures and **37 of 96** with a green edge.
//! 3. `taken` — the residual's own offset taken off each channel, the correction of the same task.
//!
//! **The model is loaded twice rather than the run made twice**, because the reconstruction is read once at load — so one
//! run of this example puts both readings of the same plate on disk, and a reader comparing them is not comparing two
//! builds. `<plates>` is the folder the plate came from, and `<stem>` is the plate's name without its extension.

use std::path::PathBuf;

use image::{imageops, ImageFormat, RgbImage};

use extract::engine::pictures::{MASK_RADIUS, PRE_PASS_RADIUS};
use extract::engine::sharpen;
use extract::engine::upscale::{model_path, Upscaler, OFFSET_VARIABLE, MODEL_SCALE};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().collect();

    if arguments.len() < 4 {
        return Err("usage: picture_variants <plates> <out> <stem>".into());
    }

    let plates = PathBuf::from(&arguments[1]);
    let out = PathBuf::from(&arguments[2]);
    let stem = arguments[3].clone();

    std::fs::create_dir_all(&out)?;

    let path = plates.join(format!("{stem}.png"));
    let png = std::fs::read(&path).map_err(|cause| format!("{} — {cause}", path.display()))?;

    let rgba = image::load(std::io::Cursor::new(&png), ImageFormat::Png)?.to_rgba8();
    let (width, height) = rgba.dimensions();
    let (width, height) = (width as usize, height as usize);

    // **The scan is one picture measured once**, and it gives both pass strengths and nothing else — the same reading
    // every variant runs on, so the three differ in the model and not in the sharpening.
    let reading = sharpen::scan(&greyed(&rgba), width, height);
    let first = sharpen::first_pass(&reading);
    let second = sharpen::second_pass(&reading);

    let masked = sharpen::mask(&interleaved_of(&rgba), width, height, 3, PRE_PASS_RADIUS, first);
    let grown = RgbImage::from_raw(width as u32, height as u32, masked)
        .ok_or_else(|| format!("{} carries no pixels", path.display()))?;

    println!(
        "  {}  {}×{}  mid-tone {:.3}  spread {:.3}  first {}  second {}",
        stem,
        width,
        height,
        reading.mid_tone,
        reading.spread,
        first,
        second
    );

    // **The plate itself is written beside them**, so the sheet's first panel comes off the same instrument and not off
    // a copy the reader has to find.
    write(out.join(format!("{stem}-plate.png")), &png)?;

    // **The two passes with no model** — what the leg's own sharpening looks like on its own, run on the picture in
    // front of the second pass rather than on the plate, because that is where the leg puts it.
    let back = imageops::resize(&grown, width as u32, height as u32, imageops::FilterType::Lanczos3);
    let sharpened = sharpen::mask(&channels_of(&back), width, height, 3, MASK_RADIUS, second);

    write(out.join(format!("{stem}-sharpen.png")), &png_of(width, height, sharpened)?)?;

    // **Both readings of the residual, on one plate**, and they come out of this one run.
    for name in ["taken", "raw"] {
        let mut upscaler = load(name)?;

        let upscaled = upscaler.upsample(&grown)?;
        let back = imageops::resize(&upscaled, width as u32, height as u32, imageops::FilterType::Lanczos3);
        let finished = sharpen::mask(&channels_of(&back), width, height, 3, MASK_RADIUS, second);

        write(out.join(format!("{stem}-{name}.png")), &png_of(width, height, finished)?)?;
    }

    println!("  four readings at {MODEL_SCALE}× and back, written into {}", out.display());

    Ok(())
}

/// **A loaded upscaler reading the residual one way**, chosen for the load and then put back.
///
/// `taken` subtracts the residual's own offset from each channel; `raw` adds the residual as the model returns it, which
/// is the reading the published edition carried. **The standing name is process-wide**, so it is restored after the
/// load rather than left on the process — the second session would otherwise inherit the first one's reading.
fn load(name: &str) -> Result<Upscaler, Box<dyn std::error::Error>> {
    let previous = std::env::var(OFFSET_VARIABLE).ok();

    std::env::set_var(OFFSET_VARIABLE, name);
    let upscaler = Upscaler::load(&model_path());

    match previous {
        Some(value) => std::env::set_var(OFFSET_VARIABLE, value),
        None => std::env::remove_var(OFFSET_VARIABLE),
    }

    upscaler.map_err(|cause| format!("{name} — {cause}")).map_err(Into::into)
}

fn write(path: PathBuf, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::write(&path, bytes)?;
    println!("  {}  {} bytes", path.file_name().unwrap_or_default().to_string_lossy(), bytes.len());
    Ok(())
}

/// **A three-channel buffer as PNG bytes**, which is every variant's last step and the leg's own.
fn png_of(width: usize, height: usize, bytes: Vec<u8>) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let picture = RgbImage::from_raw(width as u32, height as u32, bytes)
        .ok_or("the finished picture carries no pixels")?;

    let mut cursor = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut cursor, ImageFormat::Png)?;

    Ok(cursor.into_inner())
}

/// **Interleaved bytes out, one byte a channel**, in the order the mask reads them.
///
/// **The two pictures the leg reads carry a different number of channels** — the plate has an alpha the leg drops and
/// the reconstruction carries none — so each is read off its own pixels rather than cast, and the channel count stays
/// the picture's own.
fn interleaved_of(picture: &image::RgbaImage) -> Vec<u8> {
    picture.pixels().flat_map(|pixel| pixel.0.iter().copied()).collect()
}

/// **The same reading over a picture with no alpha**, which is the reconstruction the leg hands to the second pass.
fn channels_of(picture: &RgbImage) -> Vec<u8> {
    picture.pixels().flat_map(|pixel| pixel.0.iter().copied()).collect()
}

/// **The picture as one grey byte per pixel**, the leg's own arithmetic and not a second one — `(r + g + b) / 3`.
fn greyed(rgba: &image::RgbaImage) -> Vec<u8> {
    rgba.pixels()
        .map(|pixel| ((pixel.0[0] as u32 + pixel.0[1] as u32 + pixel.0[2] as u32) / 3) as u8)
        .collect()
}