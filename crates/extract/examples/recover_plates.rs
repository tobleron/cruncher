//! Recover the pictures a PDF carries without calling a model.
//!
//! Usage: `cargo run -p extract --example recover_plates -- <pdf> <output-dir>`.

use std::path::PathBuf;

use extract::engine::plates::Catalog;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() != 3 {
        return Err("usage: recover_plates <pdf> <output-dir>".into());
    }

    let source = PathBuf::from(&arguments[1]);
    let output = PathBuf::from(&arguments[2]);
    std::fs::create_dir_all(&output)?;

    let catalog = Catalog::open(&source)?;
    let mut written = 0;
    for plate in catalog.traveling() {
        let name = format!("{}.png", plate.name());
        let bytes = catalog.png(plate)?;
        std::fs::write(output.join(name), bytes)?;
        written += 1;
    }

    println!("wrote {written} pictures to {}", output.display());
    Ok(())
}
