//! Build the sample book the publisher's verification reads: two chapters
//! (one with mathematics and a figure, one with a hard line break), written
//! to the path in argv[1] (default `book.epub` in the working directory).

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
            markdown: "# Kinematics\n\nSolve $ax^2 + bx + c = 0$ now.\n\n$$x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}$$\n\nline one  \nline two\n\n![plate](figures/p00001-00.png)\n\n- one\n- two\n",
        },
        Chapter {
            id: "sums",
            title: "Sums",
            markdown: "# Sums\n\n$$\\sum_{n=1}^{\\infty} \\frac{1}{n^2} = \\frac{\\pi^2}{6}$$\n",
        },
    ];
    let media = [MediaFile { name: "figures/p00001-00.png", bytes: b"\x89PNG\r\n\x1a\nsample-plate" }];
    let bytes = build_epub(&meta, &chapters, &media).expect("the sample book builds");
    let path = std::env::args().nth(1).unwrap_or_else(|| "book.epub".to_string());
    std::fs::File::create(&path).expect("output creates").write_all(&bytes).expect("output writes");
    println!("{} bytes -> {path}", bytes.len());
}
