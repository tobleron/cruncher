//! Build the sample book the publisher's verification reads: two chapters in the **canonical edition's marks** —
//! one with a maths block, an anchor, a caption and a figure — written to the path in argv[1] (default `book.epub` in
//! the working directory). The source is the canonical copy and not the reading copy, for the reason the reader gave
//! on 2026-12-24: the three reader's editions carry the picture and the caption.

use std::io::Write as _;

use publish::{build_epub, BookMeta, Chapter, MediaFile};

fn main() {
    let meta = BookMeta {
        title: "Sample Book & <Angles>",
        identifier: "urn:cruncher:00295-sample",
        language: "en",
        creator: "Cruncher publisher (sample)",
    };
    let chapters = [
        Chapter {
            id: "kinematics",
            title: "Kinematics",
            text: "= Kinematics\n\n[[kinematics]]\n== Solve it\n\nSolve it now.\n\n[stem]\n----\nx = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}\n----\n\nline one\nline two\n\n.Plate\nimage::p00001-00.png[figure, 2483, 1031]\n\n- one\n- two\n",
        },
        Chapter {
            id: "sums",
            title: "Sums",
            text: "= Sums\n\n[stem]\n----\n\\sum_{n=1}^{\\infty} \\frac{1}{n^2} = \\frac{\\pi^2}{6}\n----\n",
        },
    ];
    let media = [MediaFile { name: "figures/p00001-00.png", bytes: b"\x89PNG\r\n\x1a\nsample-plate" }];
    let bytes = build_epub(&meta, &chapters, &media).expect("the sample book builds");
    let path = std::env::args().nth(1).unwrap_or_else(|| "book.epub".to_string());
    std::fs::File::create(&path).expect("output creates").write_all(&bytes).expect("output writes");
    println!("{} bytes -> {path}", bytes.len());
}
