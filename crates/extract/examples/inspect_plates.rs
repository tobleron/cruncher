//! Print the image objects on one PDF page and their classification.
//!
//! Usage: `cargo run -p extract --example inspect_plates -- <pdf> <page>`.

use std::path::PathBuf;

use extract::engine::plates::Catalog;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() != 3 {
        return Err("usage: inspect_plates <pdf> <page>".into());
    }

    let source = PathBuf::from(&arguments[1]);
    let page: u32 = arguments[2].parse()?;
    let catalog = Catalog::open(&source)?;
    for plate in catalog.plates().iter().filter(|plate| plate.page == page) {
        println!(
            "index={} kind={} width={} height={} coverage={:?} travels={}",
            plate.index,
            plate.kind.name(),
            plate.width,
            plate.height,
            plate.coverage,
            plate.travels()
        );
    }
    Ok(())
}
