//! `--redraw-entry NAME` (task `00289`): the entry's figures read with vision, and the plots redrawn as vector
//! graphics.
//!
//! The reader, 2026-12-16: *"we will also use the LLM vision capabilities to re-generate some stuff with vector web
//! graphics and embed it inside the markdown to re-generate the PDF content perfectly."*
//!
//! This module is the **reading and the writing**; the judgement and the check are [`chunk::redraw`], the split
//! `commands/assess.rs` already carries over `chunk::assess`. One picture is read once and its kind is settled
//! before the second pass is paid for — the vector pass runs on the plots alone, which is what bounds the cost:
//! **24.6 s** per reading and **94.6 s** per vector, measured 2026-12-19 at `temperature 0.0`.
//!
//! **The vector goes beside the picture and under its own stem** (`figures/p00011-00.svg` next to
//! `figures/p00011-00.png`), and the chapter's citation stays where it was, above the mark. That is step 5's answer
//! taken without the reader: the entry already carries `figures/` and every citation already resolves against it, so
//! a second directory would be a second home for the same figure. Logged for review in the session note.
//!
//! **The chapter file is edited in place and the manifest is refreshed after it**, because `integrity.json` names
//! every file the entry holds: a route that writes without refreshing leaves the manifest describing an entry that
//! no longer matches. `--verify-archive` after a run is what proves it.
//!
//! **A refused vector is reported and the picture is left alone.** The model's first answer carried CSS comments
//! inside `d=` path data — legal XML, unreadable as SVG — so a document that will not pass [`chunk::redraw::check`]
//! is a row in `figures.tsv` and not a file in the entry.
//!
//! **The pictures are read out of the resolved entry and not off disk**, so a compressed entry is read the same way
//! a loose one is: [`archive::resolve`] answers either from the directory or out of the payload.
//!
//! Exit code: `0` when every cited picture was read, `1` when a reading failed, a vector was refused or a picture
//! was not in the entry. An entry citing no picture is an empty run and returns `0`, the convention
//! `--assess-entry` carries.

use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};

use chunk::redraw::{self, Kind};
use chunk::syntax::{self, Form};
use llm::vision;

/// **What one picture turned out to be, and what came of it** — one row of `figures.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    /// The picture's file name, `p00011-00.png`.
    picture: String,
    /// The source page off the picture's own file name.
    page: u32,
    /// The reading's verdict, or [`Kind::Unclassified`] where nothing could be read.
    kind: Kind,
    /// The vector file written for it, when one was.
    vector: Option<String>,
    /// Wall seconds over every call this picture took.
    seconds: f64,
    /// Why nothing was written — empty when the picture is a photograph and the pass had nothing to do.
    note: String,
}

/// **The file name a citation path carries** — `../figures/p00011-00.png` is `p00011-00.png`.
fn picture_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// `--redraw-entry NAME`: read every picture the entry cites, redraw the plots, and cite the vectors in the
/// chapter files that carry their pictures.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = archive::resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    // **One copy is read, the one the environment names**, and the mark is written in that copy's own form: the
    // reader reads the derived copy by default (`DATA_CRUNCHER_CHUNK_EDITION=adoc` takes the canonical one), so a
    // route that spliced both would put a vector line where no reader looks for it.
    let edition = archive::Edition::from_environment();
    let form = form_of(edition);

    // **Every picture the copy cites**, each beside the chapter that cites it. The census is the *cited* pictures and
    // not every file in `figures/`: measured over the carried entry, **91** are cited across **84** chapters against
    // **147** on disk, and `design.rs` has already found **55** of those **147** to be the page's ornament.
    let citations = citations(&members, edition);

    let distinct = distinct_pictures(&citations);
    if distinct.is_empty() {
        println!("  {} carries no cited picture — nothing to redraw", edition.directory());
        return Ok(0);
    }

    let config = llm::Config::from_environment();
    let rows = read(&distinct, &config, &members, &entry);

    // **The vectors are cited in the chapters that carry their pictures.** A picture printed in two chapters is read
    // once and drawn once, and cited twice.
    let chapters = cite(&members, &rows, &entry, edition, form)?;

    let target = entry.join("figures.tsv");
    std::fs::write(&target, table(&rows)).with_context(|| format!("writing {}", target.display()))?;

    // **The manifest is refreshed last**, over the entry's own files, so `integrity.json` names the vectors and the
    // edited chapters rather than the entry as it stood before the pass.
    let manifest = archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    report(&rows, citations.len(), chapters, &target, &manifest);

    Ok(if rows.iter().any(|row| !row.note.is_empty()) { 1 } else { 0 })
}

/// **Every picture a chapter file cites**, in reading order, each beside the chapter that carries it.
fn citations(members: &archive::Members, edition: archive::Edition) -> Vec<(String, redraw::Citation)> {
    let mut found: Vec<(String, redraw::Citation)> = Vec::new();

    for (key, bytes) in members.0.iter() {
        if !edition.is_chunk(key) {
            continue;
        }
        let text = String::from_utf8_lossy(bytes);
        found.extend(redraw::citations_of(&text).into_iter().map(|citation| (key.clone(), citation)));
    }

    found
}

/// **The distinct pictures**, in the order the chapters first cite them.
///
/// A picture printed in two chapters is read **once** — the reading costs **24.6 s** and would be paid twice for one
/// picture and one answer.
fn distinct_pictures(citations: &[(String, redraw::Citation)]) -> Vec<redraw::Citation> {
    let mut seen: Vec<redraw::Citation> = Vec::new();

    for (_, citation) in citations.iter() {
        if !seen.iter().any(|known| known.path == citation.path) {
            seen.push(citation.clone());
        }
    }

    seen
}

/// **Read every picture and redraw the plots**, one pass per picture, one row each.
///
/// The reading settles the kind first and the vector pass is paid for only on the plots (`00289`, step 1), so a
/// photograph costs **24.6 s** and stops. Every failure becomes a row with a note rather than a stop: the run
/// reports what it could not do and still writes what it could.
///
/// **Every picture is reported as it settles.** The pass is bounded by **91** readings at **24.6 s** — about
/// **37 minutes** — and a run that prints nothing until the end can be waited on but not watched: a failure at
/// picture 90 would arrive with the whole cost already paid. The count is known, so the line says `[3/91]`.
fn read(
    pictures: &[redraw::Citation],
    config: &llm::Config,
    members: &archive::Members,
    entry: &Path,
) -> Vec<Row> {
    pictures
        .iter()
        .enumerate()
        .map(|(index, citation)| {
            let row = read_one(citation, config, members, entry);

            println!(
                "  [{}/{}] {} p{:04} — {}",
                index + 1,
                pictures.len(),
                row.picture,
                row.page,
                outcome(&row)
            );

            row
        })
        .collect()
}

/// **What one picture came of it** — the line [`read`] prints, carrying the row's own three facts.
fn outcome(row: &Row) -> String {
    match (&row.vector, row.note.as_str()) {
        (Some(vector), _) => format!("{} → {}", row.kind.name(), vector),
        (None, "") => format!("{} — nothing to redraw", row.kind.name()),
        (None, note) => format!("{} — {}", row.kind.name(), note),
    }
}

/// **One picture's reading and its redraw** — [`read`]'s body, split out so the progress line has one place to
/// print from and the row it reports has one place to be built.
fn read_one(
    citation: &redraw::Citation,
    config: &llm::Config,
    members: &archive::Members,
    entry: &Path,
) -> Row {
    let picture = picture_name(&citation.path).to_string();
    let started = Instant::now();

    // **The picture is read out of the entry**, so a compressed entry is read the same way a loose one is.
    let Some(bytes) = members.get(&format!("figures/{picture}")) else {
        return Row {
            picture,
            page: citation.page,
            kind: Kind::Unclassified,
            vector: None,
            seconds: 0.0,
            note: "the picture is not in the entry".to_string(),
        };
    };

    let data_url = vision::data_url(bytes);
    let answer = match llm::complete(config, &[vision::turn(vision::READING, &data_url)], 0.0, None) {
        Ok(completion) => completion.content,
        Err(error) => {
            return Row {
                picture,
                page: citation.page,
                kind: Kind::Unclassified,
                vector: None,
                seconds: started.elapsed().as_secs_f64(),
                note: error.to_string(),
            };
        },
    };

    let kind = Kind::of(answer.lines().next().unwrap_or_default());
    if !kind.merits_a_redraw() {
        return Row {
            picture,
            page: citation.page,
            kind,
            vector: None,
            seconds: started.elapsed().as_secs_f64(),
            note: String::new(),
        };
    }

    match redraw_figure(config, &data_url, citation, entry) {
        Ok(vector) => Row {
            picture,
            page: citation.page,
            kind,
            vector: Some(vector),
            seconds: started.elapsed().as_secs_f64(),
            note: String::new(),
        },
        Err(note) => Row {
            picture,
            page: citation.page,
            kind,
            vector: None,
            seconds: started.elapsed().as_secs_f64(),
            note,
        },
    }
}

/// **The vector pass on one plot**: ask, lift, check, write, and hand back the file's name.
///
/// `Err` carries the reason, and the row still says what the reading found — the picture was a plot, and the drawing
/// did not arrive.
fn redraw_figure(config: &llm::Config, data_url: &str, citation: &redraw::Citation, entry: &Path) -> Result<String, String> {
    let answer = match llm::complete(config, &[vision::turn(vision::VECTOR, data_url)], 0.0, None) {
        Ok(completion) => completion.content,
        Err(error) => return Err(error.to_string()),
    };

    let svg = redraw::svg_of(&answer).ok_or_else(|| "the answer carried no vector".to_string())?;
    redraw::check(&svg)?;

    // **The vector is written beside the picture it redraws and under the same stem**, so the citation the chapter
    // already carries can be extended with one line naming the drawing.
    let target = entry.join("figures").join(citation.svg_name());
    std::fs::write(&target, svg).with_context(|| format!("writing {}", target.display())).map_err(|error| error.to_string())?;

    Ok(citation.svg_name())
}

/// **Cite every vector in the chapter files that carry its picture**, editing each in place.
///
/// A chapter whose pictures produced no vector is **not rewritten**, so an untouched file stays byte for byte — the
/// run's effect is a count and not a diff over the whole entry.
fn cite(
    members: &archive::Members,
    rows: &[Row],
    entry: &Path,
    edition: archive::Edition,
    form: Form,
) -> Result<usize> {
    let mut edited = 0;

    for (key, bytes) in members.0.iter().filter(|(key, _)| edition.is_chunk(key)) {
        let text = String::from_utf8_lossy(bytes);
        let mut marked = text.to_string();
        let mut inserted = 0;

        for citation in redraw::citations_of(&text) {
            if let Some(next) = splice(&marked, &citation, rows, form) {
                marked = next;
                inserted += 1;
            }
        }

        if inserted == 0 {
            continue;
        }

        let target = entry.join(key);
        std::fs::write(&target, marked).with_context(|| format!("writing {}", target.display()))?;
        edited += 1;
    }

    Ok(edited)
}

/// **One chapter's text with the vector mark spliced under the citation that produced it**, and `None` when nothing
/// was inserted.
///
/// **Idempotent** on the mark's own path: a chapter that already carries `figures/p00011-00.svg` is left alone, so a
/// second run over the same entry writes no second copy of the line.
///
/// The rest of the file is copied through untouched — the mark goes in at the end of the citation's line, so nothing
/// else in the entry changes and the run's effect is a diff of the marks and not of the chapters.
fn splice(text: &str, citation: &redraw::Citation, rows: &[Row], form: Form) -> Option<String> {
    // **Nothing to cite when the picture produced no vector** — a photograph is left alone, and so is a plot whose
    // drawing was refused.
    let has_vector = rows
        .iter()
        .find(|row| row.picture == picture_name(&citation.path))
        .is_some_and(|row| row.vector.is_some());
    if !has_vector {
        return None;
    }

    // **Idempotent on the mark's own path**, so a second run over the same entry writes no second copy.
    if text.contains(&citation.svg_path()) {
        return None;
    }

    let head = format!("Picture ({})", citation.path);
    let at = text.find(&head)?;
    let line_end = text[at..].find('\n').map_or(text.len(), |offset| at + offset);

    let mut out = String::with_capacity(text.len() + 128);
    out.push_str(&text[..line_end]);
    out.push_str("\n\n");
    out.push_str(&syntax::vector(form, &citation.alt, &citation.svg_path(), citation.page));
    out.push_str(&text[line_end..]);

    Some(out)
}

/// `figures.tsv`: one row per cited picture, tab separated, header first.
fn table(rows: &[Row]) -> String {
    let mut out = String::from("picture\tpage\tkind\tvector\tseconds\tnote\n");

    for row in rows.iter() {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{:.1}\t{}\n",
            row.picture,
            row.page,
            row.kind.name(),
            row.vector.as_deref().unwrap_or("-"),
            row.seconds,
            row.note,
        ));
    }

    out
}

/// **What the pass measured**, printed as it lands: the split, the vectors, the refusals and the cost.
fn report(rows: &[Row], citations: usize, chapters: usize, target: &Path, manifest: &Path) {
    let count = |wanted: Kind| rows.iter().filter(|row| row.kind == wanted).count();
    let written = rows.iter().filter(|row| row.vector.is_some()).count();
    let refused = rows.iter().filter(|row| row.vector.is_none() && !row.note.is_empty()).count();
    let seconds: f64 = rows.iter().map(|row| row.seconds).sum();

    println!("  {} picture reference(s) over {} chapter(s), {} distinct picture(s)", citations, chapters, rows.len());
    println!(
        "  the reading split them {} plot / {} photograph / {} unreadable",
        count(Kind::Plot),
        count(Kind::Photograph),
        count(Kind::Unclassified)
    );
    println!("  {} vector(s) written beside their pictures, {} refused", written, refused);
    println!("  {:.1} s over {} picture(s), {:.1} s each", seconds, rows.len(), seconds / f64::max(rows.len() as f64, 1.0));
    println!("  Wrote {}", target.display());
    println!("  Refreshed {}", manifest.display());
}

/// **The form one rendering's marks are written in** — the canonical copy is AsciiDoc and the derived copy is
/// CommonMark, the pair [`chunk::syntax::FORM`] and [`archive::Edition`] already fix. No edition-to-mark mapping
/// exists yet, so this is the one place holding it.
fn form_of(edition: archive::Edition) -> Form {
    match edition {
        archive::Edition::Canonical => Form::AsciiDoc,
        archive::Edition::Derived => Form::Markdown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn citation(path: &str) -> redraw::Citation {
        redraw::Citation {
            path: path.to_string(),
            page: redraw::page_of(path).unwrap_or(0),
            alt: "figure".to_string(),
            caption: Some("THE FOUR ELEMENTS".to_string()),
        }
    }

    fn row(picture: &str, kind: Kind, vector: Option<&str>, note: &str) -> Row {
        Row {
            picture: picture.to_string(),
            page: redraw::page_of(&format!("../figures/{picture}")).unwrap_or(0),
            kind,
            vector: vector.map(str::to_string),
            seconds: 12.0,
            note: note.to_string(),
        }
    }

    /// **A picture cited in two chapters is read once** — the reading is the expensive half (`00289`).
    #[test]
    fn a_picture_cited_twice_is_read_once() {
        let citations = vec![
            ("00011_a.md".to_string(), citation("../figures/p00011-00.png")),
            ("00012_b.md".to_string(), citation("../figures/p00011-00.png")),
            ("00013_c.md".to_string(), citation("../figures/p00013-01.png")),
        ];

        let distinct = distinct_pictures(&citations);

        assert_eq!(distinct.len(), 2, "two pictures, got {}", distinct.len());
        assert_eq!(distinct[0].path, "../figures/p00011-00.png", "the first citation keeps its place");
    }

    /// **A vector mark is written only where a vector was**, and it carries the picture's own directory and page.
    #[test]
    fn a_vector_is_cited_where_its_picture_produced_one() {
        let rows = vec![
            row("p00011-00.png", Kind::Plot, Some("p00011-00.svg"), ""),
            row("p00013-01.png", Kind::Photograph, None, ""),
        ];
        let marked = citation("../figures/p00011-00.png");
        let plain = citation("../figures/p00013-01.png");

        assert_eq!(
            splice("Picture (../figures/p00011-00.png) — figure: A CLOTHOID LOOP\n", &marked, &rows, Form::Markdown),
            Some("Picture (../figures/p00011-00.png) — figure: A CLOTHOID LOOP\n\n![figure](../figures/p00011-00.svg) — *vector redraw of the figure on page 11*\n".to_string()),
        );
        assert_eq!(
            splice("Picture (../figures/p00013-01.png) — figure: X\n", &plain, &rows, Form::Markdown),
            None,
            "a photograph is left alone"
        );
    }

    /// **A second run over the same entry writes nothing**, because the mark's own path is already in the chapter.
    #[test]
    fn a_second_run_cites_the_vector_only_once() {
        let rows = vec![row("p00011-00.png", Kind::Plot, Some("p00011-00.svg"), "")];
        let marked = citation("../figures/p00011-00.png");
        let once = splice("Picture (../figures/p00011-00.png) — figure: A\n", &marked, &rows, Form::Markdown).expect("it splices");

        assert_eq!(splice(&once, &marked, &rows, Form::Markdown), None, "the second pass is empty");
    }

    /// **The rest of the chapter is untouched**, so the run's effect is the mark and not a rewrite.
    #[test]
    fn the_mark_goes_under_the_citation_and_nothing_else_moves() {
        let rows = vec![row("p00011-00.png", Kind::Plot, Some("p00011-00.svg"), "")];
        let marked = citation("../figures/p00011-00.png");
        let before = "# A CLOTHOID LOOP\n\nPicture (../figures/p00011-00.png) — figure: A CLOTHOID LOOP\n\nThe body text follows.\n";

        let after = splice(before, &marked, &rows, Form::Markdown).expect("it splices");

        assert!(after.contains("The body text follows.\n"), "{}", after);
        assert_eq!(after.matches("Picture (").count(), 1, "the citation is not duplicated");
    }

    /// **The mark follows the copy**, so the canonical edition carries `image::` and the derived copy the picture
    /// reference, and neither is written into the other.
    #[test]
    fn the_mark_is_written_in_the_copy_the_reader_takes() {
        let rows = vec![row("p00011-00.png", Kind::Plot, Some("p00011-00.svg"), "")];
        let marked = citation("../figures/p00011-00.png");
        let line = "Picture (../figures/p00011-00.png) — figure: A\n";

        assert_eq!(
            splice(line, &marked, &rows, Form::AsciiDoc),
            Some("Picture (../figures/p00011-00.png) — figure: A\n\nimage::../figures/p00011-00.svg[figure]\n\n*Vector redraw of the figure on page 11*\n".to_string()),
        );
    }

    /// **`figures.tsv` is one row per picture** with the kind, the vector, the cost and the reason, and a picture
    /// with no vector carries `-` rather than an empty field.
    #[test]
    fn the_table_names_every_picture_and_what_came_of_it() {
        let table = table(&[
            row("p00011-00.png", Kind::Plot, Some("p00011-00.svg"), ""),
            row("p00013-01.png", Kind::Photograph, None, ""),
            row("p00021-00.png", Kind::Unclassified, None, "the picture is not in the entry"),
        ]);
        let lines: Vec<&str> = table.lines().collect();

        assert_eq!(lines.len(), 4, "a header and three rows");
        assert_eq!(lines[0].split('\t').count(), 6, "six columns: {}", lines[0]);
        assert_eq!(lines[1].split('\t').nth(3), Some("p00011-00.svg"));
        assert_eq!(lines[2].split('\t').nth(3), Some("-"), "an absent vector is a dash");
        assert!(lines[3].contains("not in the entry"), "{}", lines[3]);
    }

    /// **A refused vector is counted as refused and not as written**, which is the distinction the task's
    /// verification is read against.
    #[test]
    fn the_counts_separate_written_vectors_from_refusals() {
        let rows = [
            row("p00011-00.png", Kind::Plot, Some("p00011-00.svg"), ""),
            row("p00012-00.png", Kind::Plot, None, "a CSS comment sits inside d attribute value(s)"),
            row("p00013-01.png", Kind::Photograph, None, ""),
        ];

        let written = rows.iter().filter(|row| row.vector.is_some()).count();
        let refused = rows.iter().filter(|row| row.vector.is_none() && !row.note.is_empty()).count();

        assert_eq!(written, 1);
        assert_eq!(refused, 1, "a refusal is not a photograph");
        assert_eq!(rows.iter().filter(|row| !row.note.is_empty()).count(), 1, "one row carries a note");
    }

    /// **The form follows the rendering** — the pair `chunk::syntax::FORM` and `archive::Edition` fix.
    #[test]
    fn the_canonical_copy_is_asciidoc_and_the_derived_copy_is_markdown() {
        assert_eq!(form_of(archive::Edition::Canonical), Form::AsciiDoc);
        assert_eq!(form_of(archive::Edition::Derived), Form::Markdown);
    }
}