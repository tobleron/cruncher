//! Cut the region of a page where one phrase stands, and write it — the page-match leg measured on a real book
//! (task `00367`).
//!
//! Usage: `cargo run -p extract --example phrase -- <pdf> <page> <phrase> <out.png>`
//!
//! Nothing here supplies a coordinate. The page's own search says where the phrase stands, and the crop is cut
//! from that box, so the same call on the same book and page gives the same picture every time.

use std::path::Path;

use extract::engine::plates;

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let pdf = Path::new(arguments.get(1).expect("a PDF path"));
    let page: u32 = arguments.get(2).expect("a page").parse().expect("the page is a number");
    let phrase = arguments.get(3).expect("a phrase").clone();
    let out = Path::new(arguments.get(4).expect("an output path"));

    let catalog = plates::Catalog::open(pdf).expect("the document could not be opened");

    match catalog.phrase_png(page, &phrase).expect("the page could not be searched") {
        Some(png) => {
            std::fs::write(out, &png).expect("the crop could not be written");
            println!("{}\t{} bytes\tpage {}\t{}", out.display(), png.len(), page, phrase);
        }
        None => println!("page {page} prints no {phrase:?}\tthe page and the chapter disagree"),
    }
}