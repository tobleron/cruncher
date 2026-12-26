//! Cut one region of a page and write it — the crop leg measured on a real book (task `00367`).
//!
//! Usage: `cargo run -p extract --example region -- <pdf> <page> <x> <y> <width> <height> <out.png>`
//!
//! The geometry is in points, measured from the page's top-left corner, and the page is rendered at the
//! reading calibration before the region is cut and sharpened.

use std::path::Path;

use extract::engine::{crops, plates};

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let pdf = Path::new(arguments.get(1).expect("a PDF path"));
    let page: u32 = arguments.get(2).expect("a page").parse().expect("the page is a number");
    let rect = crops::Rect {
        x: arguments.get(3).expect("x").parse().expect("x is a number"),
        y: arguments.get(4).expect("y").parse().expect("y is a number"),
        width: arguments.get(5).expect("width").parse().expect("width is a number"),
        height: arguments.get(6).expect("height").parse().expect("height is a number"),
    };
    let out = Path::new(arguments.get(7).expect("an output path"));

    let catalog = plates::Catalog::open(pdf).expect("the document could not be opened");
    let png = catalog.region_png(page, &rect).expect("the region could not be cut");

    std::fs::write(out, &png).expect("the crop could not be written");
    println!(
        "{}\t{} bytes\tpage {} at {} dpi",
        out.display(),
        png.len(),
        page,
        crops::READ_DPI
    );
}