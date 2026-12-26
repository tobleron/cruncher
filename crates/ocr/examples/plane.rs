//! **The page the second classifier is actually handed** (task `00396`).
//!
//! The second classifier returns **one `Picture` region covering the whole page** on page 9 of the reference book,
//! while the same graph read through Python on the same page returns **130 candidates over the confidence bar**, of
//! which **80** are `Text`, **35** are `Section-header` and **15** are `Page-footer`. The decode is the same in both
//! — the graph's own header says `[1, 15, 21504]`, four coordinate channels then eleven class channels, each of
//! length `anchors` — so the difference has to be in what reaches the model, and this is the instrument that says
//! what that is.
//!
//! It builds the plane the way [`ocr::yolo::plane_of`] does, prints what the plane holds, and writes it out as raw
//! float32 so the Python side can run the graph on **these exact bytes** and the two answers can be put side by side.
//!
//! ```bash
//! cargo run -p ocr --example plane -- <page.png> <plane.f32> [resized.png]
//! ```
//!
//! **Exit code `0`** when the page was read and written; a page that will not load is named and stops.

use std::path::PathBuf;

use image::imageops::FilterType;
use image::ImageReader;

use ocr::yolo::{letterbox, plane_of, SIDE};

fn main() {
    let arguments: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();

    if arguments.is_empty() {
        panic!("passing a page: cargo run -p ocr --example plane -- <page.png> [plane.f32]");
    }

    let page = &arguments[0];

    let image = ImageReader::open(page)
        .unwrap_or_else(|cause| panic!("{} would not open: {cause}", page.display()))
        .with_guessed_format()
        .unwrap_or_else(|cause| panic!("{} has no format: {cause}", page.display()))
        .decode()
        .unwrap_or_else(|cause| panic!("{} would not decode: {cause}", page.display()))
        .to_rgb8();

    let (width, height) = image.dimensions();

    let (across, down, scale, offset_x, offset_y) = letterbox(width as usize, height as usize);

    let resized = image::imageops::resize(&image, across as u32, down as u32, FilterType::Triangle);

    // **The resized page, before it is placed** — the step between the render and the plane. The ink share here is
    // what the plane can only hold, so a blank page at this point is the resize's and not the placement's.
    let (rw, rh) = resized.dimensions();
    let dark = resized.pixels().filter(|pixel| pixel.0.iter().any(|value| *value < 128)).count();

    println!(
        "  resized to {}×{} — {} of {} pixels carry a dark channel ({:.1} %)",
        rw, rh, dark, rw * rh, 100.0 * dark as f64 / (rw * rh) as f64
    );

    let plane = plane_of(&resized, across, offset_x, offset_y);

    println!("page {}×{} -> letterboxed {}×{} at scale {:.3}, offsets {}, {}", width, height, across, down, scale, offset_x, offset_y);
    println!("plane {} floats for a {}×{}×{} input", plane.len(), SIDE, SIDE, 3);

    // **What the plane holds.** A page that never landed in it reads as padding everywhere, and the padding is 114
    // grey over 255, so the share of pixels at the pad value is the number that says which happened.
    let pad = 114.0 / 255.0;
    let at_pad = plane.iter().filter(|value| (*value - pad).abs() < 1.0e-6).count();
    let mean: f64 = plane.iter().map(|value| *value as f64).sum::<f64>() / plane.len() as f64;
    let (low, high) = plane.iter().fold((f32::MAX, f32::MIN), |acc, value| (acc.0.min(*value), acc.1.max(*value)));

    println!("  mean {:.4}   min {:.4}   max {:.4}", mean, low, high);
    println!("  at the pad value: {} of {} ({:.1} %)", at_pad, plane.len(), 100.0 * at_pad as f64 / plane.len() as f64);

    // **The placed region alone**, which is the page and not the padding — the share of it that is ink. **Read off
    // the three planes**, because the buffer is channel-planed: one pixel's grey is the mean of its three channels
    // one whole plane apart, and reading it interleaved would take one channel's red for the pixel's grey.
    let plane_size = SIDE * SIDE;
    let mut placed: Vec<f32> = Vec::with_capacity(across * down);

    for row in 0..down {
        for column in 0..across {
            let index = (offset_y + row) * SIDE + offset_x + column;

            placed.push((plane[index] + plane[plane_size + index] + plane[2 * plane_size + index]) / 3.0);
        }
    }

    let ink = placed.iter().filter(|value| **value < 0.5).count();

    println!(
        "  the placed page: {} floats, mean {:.4}, {} of them below 0.5 ({:.1} %)",
        placed.len(),
        placed.iter().map(|value| *value as f64).sum::<f64>() / placed.len() as f64,
        ink,
        100.0 * ink as f64 / placed.len() as f64
    );

    // **The resized page as a picture**, so the step between the render and the plane can be looked at and not only
    // counted. The ink share says how much survived; the picture says where it landed.
    if let Some(picture) = arguments.get(2) {
        resized.save(picture).unwrap_or_else(|cause| panic!("{} would not save: {cause}", picture.display()));
        println!("  the resized page written to {}", picture.display());
    }

    // **The plane itself**, as raw float32, so the other side of the comparison runs the graph on these bytes rather
    // than on a plane it built itself — which is what made the input the cause and not the decode.
    if let Some(out) = arguments.get(1) {
        std::fs::write(out, bytemuck_plane(&plane)).unwrap_or_else(|cause| panic!("{} would not write: {cause}", out.display()));
        println!("  the plane written to {}", out.display());
    }
}

/// **The plane as bytes**, little-endian float32, which is the layout the graph and numpy both read.
fn bytemuck_plane(plane: &[f32]) -> Vec<u8> {
    plane.iter().flat_map(|value| value.to_le_bytes()).collect()
}

