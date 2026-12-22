//! Report every word of a chapter that does not seem to be where it is, with its own position (task `00367`).
//!
//! Usage: `cargo run -p chunk --example suspicions -- <chapter or book path>`
//!
//! The measurement instrument, and the same rules the repair route runs on — which is why they live in
//! `chunk::suspicions` and not here. The side-car goes to a file and not into the chapter, so the file the archive
//! holds keeps the book's own marks and nothing else.
//!
//! Measured on *Science of Everyday Things — Volume 2* over the whole assembled book: **17 246** words under the
//! earlier rules, **232** on a chapter already clean, and **86** on the same chapter once the two rules that fired on
//! ordinary words were dropped.

use chunk::suspicions::{counts, side_car, scan};

fn main() {
    let path = std::env::args().nth(1).expect("a chapter or book path");
    let text = std::fs::read_to_string(&path).expect("read the file");

    let suspects = scan(&text);

    print!("{}", side_car(&suspects));

    let mut sorted = counts(&suspects);
    sorted.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(right.0)));

    eprintln!("--- {} suspicions ---", suspects.len());
    for (rule, count) in sorted {
        eprintln!("{count}  {rule}");
    }
}