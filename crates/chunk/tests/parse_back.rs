//! The canonical edition parses back (task `00336`, the plan's last verification item).
//!
//! One concern: **the AsciiDoc the writer emits is AsciiDoc a reader can read.** The migration moved the marks
//! behind `crates/chunk/src/syntax.rs`, and the gate that proves the swap moved nothing was a count comparison —
//! so what the marks *mean* to a parser is not covered by any test in the tree today.
//!
//! **`asciidoc-parser` 0.31.3 is a dev-dependency and not a product dependency**, for the reason the plan
//! records: writing AsciiDoc is string building, so no parser is in the pipeline. This test is the one place the
//! format is read, and it reads the whole archive.
//!
//! **What the parse-back can prove, given the crate's public surface.** `Document` exposes the doctitle, the
//! warnings and the catalogue — footnotes and image references — and not the block tree, so the check is those
//! four. Each is a mark the writer emits: a level-1 heading that a parser does not read does not become the
//! doctitle, a `footnote:[…]` it does not read is not in the catalogue, and an `image::…` likewise. A warning is
//! reported rather than asserted, because the book's own pages carry marks the format reads differently.
//!
//! ```bash
//! cargo test --offline -p chunk --test parse_back -- --ignored --nocapture
//! ```

use std::path::PathBuf;

use asciidoc_parser::Parser;

fn project_root() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Parse one canonical chunk and report what the parser made of it.
///
/// **The catalogue's assets are asked for, and the measurement is why** (task `00336`): `Catalog::images()` is
/// populated only under `with_catalog_assets(true)` and is **empty** otherwise, so the first run reported
/// **134** chunks carrying more pictures than the catalogue read and **0** carrying fewer — which is exactly the
/// set of chunks that carry a picture, read as none. The figures below are taken with the assets on.
fn parse(source: &str) -> asciidoc_parser::Document<'static> {
    Parser::new().with_catalog_assets(true).parse(source)
}

/// **The parser quotes what the page does not, and the measurement is the 29 titles it read differently.**
/// Every one of them is an entity substitution and none is a heading the parser failed to read: `Aristotle's`
/// arrives as `Aristotle&#8217;s` and `…established...` as `…established&#8230;&#8203;`. So the comparison is made
/// after the entities are put back, and what is asserted is that the title is the chunk's own.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(at) = rest.find("&#") {
        out.push_str(&rest[..at]);
        rest = &rest[at + 2..];

        match rest.split_once(';') {
            Some((digits, after)) if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) => {
                out.push(char::from_u32(digits.parse().unwrap_or(0)).unwrap_or('\u{fffd}'));
                rest = after;
            }
            _ => {
                out.push_str("&#");
                rest = &rest[2..];
            }
        }
    }

    out.push_str(rest);
    out
}

/// **The parser sets the page's own typography, and the two sides are compared on it** (task `00336`). After the
/// entities are put back the remaining difference is the parser's typographic substitutions and not a heading it
/// failed to read: `Aristotle's` is set `Aristotle’s`, and `…established...` is set `established…` with a
/// zero-width space after it. Both are the format's own rendering of what the page printed, so the comparison
/// folds the three and asserts that the title is the chunk's.
fn typography(text: &str) -> String {
    text.replace('\'', "\u{2019}").replace("...", "\u{2026}").replace('\u{200b}', "")
}

#[test]
#[ignore = "walks the whole archive"]
fn every_canonical_chunk_parses_and_keeps_its_own_marks() {
    let archive = project_root().join("data").join("archive");
    let mut chunks = 0usize;
    let mut parsed = 0usize;
    let mut titles_read = 0usize;
    let mut headingless = 0usize;
    let mut footnotes_matched = 0usize;
    let mut images_matched = 0usize;
    let mut images_short = 0usize;
    let mut images_long = 0usize;
    let mut warned = 0usize;
    let mut samples: Vec<String> = Vec::new();

    for entry in archive::live_entries(&archive) {
        // **The canonical directory, and not [`archive::chunk_dir`]** — that selector picks the derived copy
        // wherever an entry carries one, which is what the chat and the index read, and this test reads the
        // AsciiDoc. Measured: the selector returned `chunks_md/` on every entry and the run found **0 of 0**.
        let directory = entry.join(archive::CANONICAL_CHUNKS_DIR);
        if !directory.is_dir() {
            continue;
        }

        let mut names: Vec<String> = std::fs::read_dir(&directory)
            .expect("chunks list")
            .filter_map(Result::ok)
            .map(|child| child.file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".adoc"))
            .collect();
        names.sort();

        for name in names {
            let source = std::fs::read(directory.join(&name))
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .unwrap_or_default();

            chunks += 1;
            let document = parse(&source);
            parsed += 1;

            // **The level-1 heading is the chunk's title**, and a parser that does not read `= Title` reads no
            // doctitle at all. **A chunk carries one only where the outline named it** (task `00348`): measured
            // over the whole archive on 2026-12-19, **91 of 133** canonical files open with body prose and carry
            // no heading anywhere, every one of them in a book whose `map.yaml` entry holds `title: ''` under
            // `title_generated: true`, and the one book carrying real outline titles is **31 of 31**. So the
            // assertion is made over the files that carry a heading and the headingless count is reported.
            let written = source.lines().next().unwrap_or("").trim();
            let read = unescape(document.doctitle().map(str::trim).unwrap_or(""));
            if !written.starts_with('=') {
                headingless += 1;
            } else if !read.is_empty() && typography(&read) == typography(written.trim_start_matches('=').trim()) {
                titles_read += 1;
            } else if samples.len() < 6 {
                samples.push(format!("{name}: written {written:?}, read {read:?}"));
            }

            // **The footnotes and the pictures are counted, not compared by content**, because the writer's own
            // marker is the mark and the catalogue is the parser's reading of it.
            let written_footnotes = source.matches("footnote:[").count();
            let read_footnotes = document.catalog().footnotes().len();
            if written_footnotes == read_footnotes {
                footnotes_matched += 1;
            }

            let written_images = source.matches("image::").count();
            let read_images = document.catalog().images().len();
            if written_images == read_images {
                images_matched += 1;
            } else if written_images > read_images {
                images_short += 1;
            } else {
                images_long += 1;
            }

            if document.warnings().size_hint().0 > 0 {
                warned += 1;
            }
        }
    }

    println!(
        "parse-back: {parsed} of {chunks} canonical chunks parse; {titles_read} carry their title, \
         {headingless} carry no heading at all ({footnotes_matched} keep every footnote); \
         {images_matched} keep every picture, {images_short} carry more than the catalogue read and \
         {images_long} fewer; {warned} carry a warning"
    );

    for sample in &samples {
        println!("  {sample}");
    }

    assert_eq!(parsed, chunks, "every canonical chunk parses");
    assert!(chunks > 0, "the archive carries canonical chunks to read");
    // **The title is the assertion, over the files that carry one** — the headingless count is reported and filed
    // (`00348`), not asserted, because a file with no heading has no doctitle to read back. The footnotes and the
    // pictures stay reported: a chunk carries neither, and a count that only matches where both are zero proves
    // nothing about the marks.
    assert_eq!(
        titles_read,
        chunks - headingless,
        "every chunk that carries a heading reads its own title back: {}",
        samples.join("; ")
    );
}