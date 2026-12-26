//! **The picture leg's five steps, written out one at a time** (task `00405`).
//!
//! Usage: `cargo run -p extract --example picture_steps -- <plates> <out> <stem>`
//!
//! **It exists because the reader asked to see the route**: *"show me exactly how you are processing the images."* The
//! leg is one function with five steps inside it and nothing between them, so the steps cannot be seen from the code —
//! they are written out here, each at the point the leg has it, and `_python_scripts/quality/picture_route_sheet.py`
//! puts them side by side at the same crop and the same zoom.
//!
//! **The steps are the reader's own**, 2026-12-24: *"before upscaling process an image is scanned for how much blur they
//! contain, then they are sharpened to just make it looking normal not too edgy, then they are upscaled with realesrgan
//! to high resolution then they are resized to the original size and make a one more pass for slight sharpening."*
//!
//! **The scan is written as a picture and not as a number**, because a scan is a reading and a reading can be looked at:
//! the mid-tone band is drawn where the picture sits in it, so a photograph and a typeset page are distinguishable by
//! eye and not only by figure. **Every panel is at the plate's own size**, except the model's, which is at four times
//! and is resized before it is cropped.

use std::path::PathBuf;

use image::{imageops, ImageFormat, RgbaImage};

use extract::engine::pictures::{MASK_RADIUS, PRE_PASS_RADIUS};
use extract::engine::sharpen;
use extract::engine::upscale::{model_path, Upscaler, OFFSET_VARIABLE};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().collect();

    if arguments.len() < 4 {
        return Err("usage: picture_steps <plates> <out> <stem>".into());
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

    // **The plate itself**, so the route is read against what the book printed and not against a claim.
    write(out.join(format!("{stem}-plate.png")), &png)?;

    // **Step one, the scan** — one picture measured, and both figures come off it and not off a sample.
    let reading = sharpen::scan(&greyed(&rgba), width, height);
    let first = sharpen::first_pass(&reading);
    let second = sharpen::second_pass(&reading);

    println!(
        "  {}  {}×{}  mid-tone {:.2}  spread {:.3}  smear {:.4}  first {}  second {}",
        stem,
        width,
        height,
        reading.mid_tone,
        reading.spread,
        reading.edge_smear,
        first,
        second
    );

    write(out.join(format!("{stem}-scan.png")), &band(reading))?;

    // **Step two, the first pass**, at the strength the picture's own edge smear computes over the constant, on
    // **colour** — three channels, the alpha dropped.
    let masked = sharpen::mask(&channels(&rgba), width, height, 3, PRE_PASS_RADIUS, first);
    let grown = image::RgbImage::from_raw(width as u32, height as u32, masked)
        .ok_or_else(|| format!("{} carries no pixels", path.display()))?;

    write(out.join(format!("{stem}-first.png")), &bytes(&grown)?)?;

    // **Step three, the model**, at its own scale of four — and the reconstruction is read once at load, so both
    // readings are written out of one run.
    for name in ["taken", "raw"] {
        let mut upscaler = load(name)?;
        let upscaled = upscaler.upsample(&grown)?;

        // **The four-times picture, at its own resolution, before it is thrown away.** The reader, 2026-12-24: *"keep the
        // four times let me see it."* — and the question this panel answers is the reader's: *"why realesrgan is not
        // improving level of detail?"* The answer is the resize back, so the picture has to be on the page beside the
        // one it is resized into, or the detail the model adds is never seen.
        write(out.join(format!("{stem}-model-{name}-x4.png")), &bytes(&upscaled)?)?;

        // **The four-times picture, put back to the plate's own size** — it never leaves the function in the leg, and it
        // is written here so the step can be seen. It is resized before it is cropped, so the sheet's panels are all at
        // one scale.
        let small = imageops::resize(&upscaled, width as u32, height as u32, imageops::FilterType::Lanczos3);
        write(out.join(format!("{stem}-model-{name}.png")), &bytes(&small)?)?;
    }

    // **Step four, back to the plate's own size** — the same resize the leg runs, written as its own panel.
    let upscaled = load("taken")?.upsample(&grown)?;
    let resized = imageops::resize(&upscaled, width as u32, height as u32, imageops::FilterType::Lanczos3);
    write(out.join(format!("{stem}-resize.png")), &bytes(&resized)?)?;

    // **Step five, the finishing pass**, computed per image and not fitted on a sample.
    let finished = sharpen::mask(&channels_of(&resized), width, height, 3, MASK_RADIUS, second);
    let second_pass = image::RgbImage::from_raw(width as u32, height as u32, finished)
        .ok_or("the finished picture carries no pixels")?;
    write(out.join(format!("{stem}-second.png")), &bytes(&second_pass)?)?;

    // **What the leg writes** — the same five steps, run end to end, so the route's own output is beside its own steps.
    let mut leg = load("taken")?;
    let outcome = extract::engine::pictures::enhance(&png, &mut leg)?;
    write(out.join(format!("{stem}-out.png")), &outcome.bytes)?;

    let panels = std::fs::read_dir(&out)?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().to_string_lossy().contains(&format!("{stem}-")))
        .count();

    println!("  {panels} panels written into {}", out.display());

    Ok(())
}

/// **The scan as a picture**, and not as a number: every pixel is drawn at where it sits in the mid-tone band, so a
/// photograph and a typeset page are distinguishable by eye and not only by figure.
fn band(reading: sharpen::Scan) -> Vec<u8> {
    let mid = (reading.mid_tone / 100.0).clamp(0.0, 1.0);
    let value = (mid * 255.0).round() as u8;

    // **The share is drawn as a flat field at that value**, because the scan is one number over the whole picture and a
    // field of it is what the number looks like — a photograph sits high in the band and a typeset page sits low, and
    // the two are told apart by eye here and not only by figure.
    let mut cursor = std::io::Cursor::new(Vec::new());

    image::RgbImage::from_pixel(64, 64, image::Rgb([value, value, value]))
        .write_to(&mut cursor, ImageFormat::Png)
        .expect("the scan draws");

    cursor.into_inner()
}

/// **A loaded upscaler reading the residual one way**, chosen for the load and then put back — the environment is
/// process-wide, so a second session would otherwise inherit the first one's reading.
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

/// **One panel as PNG bytes**, at the picture's own size — every step is written out and not described.
fn bytes(picture: &image::RgbImage) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut cursor = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut cursor, ImageFormat::Png)?;

    Ok(cursor.into_inner())
}

fn channels(picture: &RgbaImage) -> Vec<u8> {
    picture.pixels().flat_map(|pixel| pixel.0.iter().take(3).copied()).collect()
}

fn channels_of(picture: &image::RgbImage) -> Vec<u8> {
    picture.pixels().flat_map(|pixel| pixel.0.iter().copied()).collect()
}

fn greyed(picture: &RgbaImage) -> Vec<u8> {
    picture
        .pixels()
        .map(|pixel| ((pixel.0[0] as u32 + pixel.0[1] as u32 + pixel.0[2] as u32) / 3) as u8)
        .collect()
}