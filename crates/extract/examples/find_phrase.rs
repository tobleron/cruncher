//! Find a phrase in every page of a PDF and print its page and matching lines.
//!
//! Usage: `cargo run -p extract --example find_phrase -- <pdf> <phrase>`.

use std::path::PathBuf;

use extract::engine::native;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() < 3 {
        return Err("usage: find_phrase <pdf> <phrase>".into());
    }

    let source = PathBuf::from(&arguments[1]);
    let needle = arguments[2..].join(" ").to_lowercase();
    let pdfium = native::pdfium()?;
    let document = pdfium.load_pdf_from_file(&source, None)?;
    let pages = document.pages();

    for index in pages.as_range() {
        let page = pages.get(index)?;
        let text = page.text()?;
        let all = text.all();
        if all.to_lowercase().contains(&needle) {
            println!("PAGE {}", index + 1);
            for line in all.lines() {
                if line.to_lowercase().contains(&needle) {
                    println!("{line}");
                }
            }
        }
    }
    Ok(())
}
