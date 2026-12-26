//! `--polished-entry NAME` (task 00244, Phase 5b): `_python_scripts/processing/editorial.py <archive_dir>`.
//!
//! The standalone Pass 1: every chunk of an entry the archive already holds, copy-edited by the
//! local endpoint into `_Polished.md`, with a checkpoint per chapter so a re-run over unchanged
//! content makes no request (task `006`).
//!
//! Two callers run the same pass and disagree on what a chapter's title is, so both are
//! reproduced here rather than merged:
//!
//! - [`run`] is the **script's own** command line. It takes the title from the file's stem and
//!   reads no page range, so the provenance block reports the pages as unknown — the block says
//!   what the chunk file itself carries, and a chunk file carries no page fields.
//! - [`pass_one`] is `crunch.py::_run_editorial_pass`, which the ingest path runs under `--polished`.
//!   It takes the title from the chunk's first `# ` heading and the physical page range from the
//!   `map.yaml` beside `chunks_adoc/` (task `00331`, rule 12 — the range used to be read off a
//!   `*Source: … pages X-Y*` header, and the chunk files carry no such header, which is why
//!   `page-range-absent` read **363 of 363**), and writes `polished_chapters/` beside the
//!   aggregate so Pass 2 can summarise from the polished text rather than the raw chunks.
//!
//! Neither prints per-chapter progress; the run mirrors it to `DATA_CRUNCHER_PROGRESS_FILE` the
//! way the other entry-scoped commands do, so the web app's job board has a bar for it.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value;

use archive;
use editorial::document::PolishedChapter;
use editorial::run::{Chapter, Polisher, PolishedDocument};

use crate::progress;

/// `--polished-entry NAME`: Pass 1 over an entry already in the archive. Returns the script's
/// exit code, which is `0` — `main()` writes the file and returns rather than raising, and an
/// entry with no `chunks_adoc/` is an empty run, not a failure (`sorted(Path(…).glob(…))` on a missing
/// directory yields nothing).
pub fn run(archive_dir: &Path, name: &str, output: Option<&Path>) -> Result<i32> {
    let entry = archive_dir.join(name);
    // **The derived copy** (task `00336`, leg G) — Pass 1 reads the markdown the chat reads.
    let owned = read_chunks(&entry.join(archive::chunk_dir(&entry)), false, Some(&entry.join("map.yaml")))?;
    let chapters: Vec<Chapter<'_>> = owned.iter().map(OwnedChunk::to_chapter).collect();

    let polished = polish(&chapters, &entry, None)?;
    let target = output.map_or_else(|| entry.join("_Polished.md"), Path::to_path_buf);
    write_atomically(&target, &polished.document).with_context(|| format!("writing {}", target.display()))?;
    report_changes(&polished.chapters);
    println!("Wrote {}", target.display());
    Ok(0)
}

/// `_run_editorial_pass`: Pass 1 for the ingest path, writing `polished_chapters/` for Pass 2 and
/// returning the aggregate's path.
pub fn pass_one(archive: &Path) -> Result<PathBuf> {
    // **The derived copy** (task `00336`, leg G) — the same predicate, over the ingest directory.
    let owned = read_chunks(&archive.join(archive::chunk_dir(archive)), true, Some(&archive.join("map.yaml")))?;
    let chapters: Vec<Chapter<'_>> = owned.iter().map(OwnedChunk::to_chapter).collect();

    let polished = polish(&chapters, archive, Some(&archive.join("polished_chapters")))?;
    let target = archive.join("_Polished.md");
    write_atomically(&target, &polished.document).with_context(|| format!("writing {}", target.display()))?;
    report_changes(&polished.chapters);
    println!("  ✓ Pass 1 editorial: wrote {}", target.display());
    Ok(target)
}

/// The pass itself, over chapters already read off disk. [`editorial::PolishedDocument`] carries
/// the per-chapter change report beside the aggregate (`00285`, step 4).
fn polish(chapters: &[Chapter<'_>], entry: &Path, chapters_out: Option<&Path>) -> Result<PolishedDocument> {
    let polisher = Polisher::from_environment();
    polisher
        .polish_document(
            chapters,
            &entry_name(entry),
            Some(&entry.join(".polished-checkpoints")),
            chapters_out,
            &|done, total, detail| {
                // The whole window is the pass: an entry-scoped run has no earlier stage beside it.
                let fraction = (done as f64 / total as f64).clamp(0.0, 1.0);
                progress::report(fraction, "Pass 1 editorial", detail, Some(done), Some(total));
            },
        )
        .context("Pass 1 editorial")
}

/// Print what the copy-edit changed, `00285` step 4: *"report what changed rather than changing it
/// silently."*
///
/// **The console is not a contract.** `polished_parity` compares the `_Polished.md` files byte for
/// byte and asserts only exit status on the consoles, so a line added here costs the parity job
/// nothing — and the report is the evidence a reader checks when the edition is compared against the
/// original (`00296`).
///
/// A chapter restored from a checkpoint carries **no** changes (`document::PolishedChapter`), so a
/// re-run over unchanged content prints nothing: the first run reported the edits and the second did
/// not re-polish, which is the honest reading rather than a loss.
fn report_changes(chapters: &[PolishedChapter]) {
    let reported: Vec<&PolishedChapter> = chapters.iter().filter(|chapter| !chapter.changes.is_empty()).collect();
    if reported.is_empty() {
        println!("  Pass 1 editorial: the copy-edit changed no token in any chapter.");
        return;
    }

    let total: usize = reported.iter().map(|chapter| chapter.changes.len()).sum();
    let corrected: usize = reported
        .iter()
        .map(|chapter| chapter.changes.iter().filter(|change| change.is_substitution()).count())
        .sum();
    println!("  Pass 1 editorial: {} token(s) changed in {} of {} chapter(s) — {} of them substitutions.", total, reported.len(), chapters.len(), corrected);
    for chapter in reported {
        println!("  [{}] — {} change(s)", chapter.name, chapter.changes.len());
        for change in &chapter.changes {
            if change.is_substitution() {
                println!("      {} → {}", change.from, change.to);
            } else if change.from.is_empty() {
                println!("      added {}", change.to);
            } else {
                println!("      removed {}", change.from);
            }
        }
    }
}

/// `chunks_adoc/*.md` in `sorted(…glob("*.md"))` order, with the fields both callers derive from it.
/// `with_headings` is the ingest path's **title** rule; the script's is the file stem. **It does not
/// govern the page range** (`00325`, measured 2026-12-24): the two were coupled so that the
/// entry-scoped run reproduced the script byte for byte, and the coupling cost the reader the page —
/// every one of the **eight** chapters of a real entry printed `not inferred/unknown`, including the
/// one the map does name. The range is the map's whenever a map was passed. The parity job carries no
/// `map.yaml` (`polished_parity.rs` writes chunks only), so both sides report unknown there either way.
///
/// `map_path` is the entry's `map.yaml` (`00325`, and `00331` rule 12 on this side): the page range
/// is the map entry's, paired positionally exactly as the summariser pairs them
/// (`summarise::sections`), because the chunk header is not where this book keeps it — measured:
/// **350 of 350** polished chapters printed `not inferred/unknown`, the whole book, not a rare
/// branch. Passed by the caller rather than inferred from the chunks directory, so a caller that
/// holds the entry states which map it read.
fn read_chunks(chunks_dir: &Path, with_headings: bool, map_path: Option<&Path>) -> Result<Vec<OwnedChunk>> {
    let map = map_path.map(crate::commands::summarise::load_map).unwrap_or(serde_json::Value::Null);
    let entries: Vec<serde_json::Value> = map
        .get("entries")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut files: Vec<PathBuf> = match std::fs::read_dir(chunks_dir) {
        Ok(entries) => entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_file() && path.extension().and_then(|extension| extension.to_str()) == Some("md"))
            .collect(),
        // A missing directory yields no chunks on the Python side, not an error.
        Err(_) => Vec::new(),
    };
    files.sort();

    // The map's entries pair with the chunk files positionally, over the same sorted order the
    // summariser pairs them in (`summarise::read_sections`).
    let ranges = physical_ranges(&entries);

    files
        .into_iter()
        .enumerate()
        .map(|(position, path)| {
            let content = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            let name = path.file_name().map_or(String::new(), |name| name.to_string_lossy().into_owned());
            let stem = path.file_stem().map_or(String::new(), |stem| stem.to_string_lossy().into_owned());
            // `next((ln[2:].strip() for ln in content.splitlines() if ln.startswith("# ")), f.stem)`
            let heading = with_headings.then(|| content.lines().find(|line| line.starts_with("# ")).map(|line| line[2..].trim())).flatten();
            // **The index comes off the title on both rules** (`00325`, gate item 3, measured
            // 2026-12-24): a real entry's derived chapters carry `###`-level headings — **0** of
            // **eight** start `# ` — so the heading rule finds nothing and the title falls to the
            // file's stem, which is where the `00000_` index lives. The strip is the same on either
            // source, so the entry-scoped run's chapters are titled by the book and not by the file.
            let title = without_chunk_index(heading.unwrap_or(stem.as_str()));
            // The range is the map entry's and not the chunk's own text (task `00331`, rule 12;
            // `00325` on the opencode lane). The header regex is **not** kept as a fallback: it was
            // measured to match nothing on this book, so it can only supply a wrong number where
            // the map has no entry. **Both callers take it** (`00325`, measured 2026-12-24): it used to
            // be gated on `with_headings`, so the entry-scoped run — the one the reader runs — reported
            // the range unknown on every chapter and the map's own pair was thrown away.
            let pages = ranges.get(position).copied().flatten();
            Ok(OwnedChunk { name, title, content, pages })
        })
        .collect()
}

/// The physical page range each `map.yaml` entry names, positionally against `chunks_adoc/*.md`.
///
/// `start_pdf_page` and `end_pdf_page` are the **physical** side — the page the PDF is on — which is
/// what `provenance::build_from` wants. `start_page` carries the same number (`crates/chunk/src/map.rs:183-184`
/// writes both from `entry.start_page`, measured **363 of 363** entries identical on the reference
/// book), so the pair is chosen by its name and not by its value. An absent map, an entry with no
/// pair, or a page count that does not match gives `None`, and the provenance block says unknown
/// rather than guessing.
fn physical_ranges(entries: &[Value]) -> Vec<Option<(u32, u32)>> {
    entries
        .iter()
        .map(|entry| {
            let start = entry.get("start_pdf_page").and_then(Value::as_u64)?;
            let end = entry.get("end_pdf_page").and_then(Value::as_u64)?;
            Some((start as u32, end as u32))
        })
        .collect()
}

/// One chunk's identity and text, as the pass takes it.
struct OwnedChunk {
    name: String,
    title: String,
    content: String,
    pages: Option<(u32, u32)>,
}

impl OwnedChunk {
    fn to_chapter(&self) -> Chapter<'_> {
        Chapter { name: self.name.clone(), title: self.title.clone(), content: &self.content, pages: self.pages }
    }
}

/// A title with the archive's own `00078_` index taken off it (`00325`): the chunk index is the
/// file's convention, not the book's title. **It runs on the file stem as well as on a heading**,
/// because a real entry's chapters carry `###`-level headings and the stem is where the index is
/// (`00325`, measured 2026-12-24). A name that is not a digit run is left as it is — `chunk_001_…`
/// keeps its name, which is what the parity job's fixture is named after.
fn without_chunk_index(title: &str) -> String {
    match title.split_once('_') {
        Some((index, rest)) if index.len() >= 3 && index.chars().all(|c| c.is_ascii_digit()) => rest.to_string(),
        _ => title.to_string(),
    }
}

/// The archive entry's own name, which is the document title the aggregate is headed with.
fn entry_name(entry: &Path) -> String {
    entry.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// `tmp.write_text(md)` then `tmp.replace(out)`, with the suffix the script appends.
fn write_atomically(target: &Path, contents: &str) -> Result<()> {
    let temporary = PathBuf::from(format!("{}.tmp", target.display()));
    std::fs::write(&temporary, contents).with_context(|| format!("writing {}", temporary.display()))?;
    std::fs::rename(&temporary, target).with_context(|| format!("renaming into {}", target.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    // The map is read by the caller in the product and by the fixture in the test, so the import
    // lives where it is used rather than at the top of a module that no longer calls it.
    use crate::commands::summarise::load_map;

    #[test]
    fn the_page_range_comes_from_the_map_and_not_from_the_chunk_text() {
        let directory = std::env::temp_dir().join("cruncher-polished-range");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(directory.join("chunks_adoc")).expect("the chunks directory");
        // A `*Source:*` header naming a *different* range, so the test tells the two readings apart.
        std::fs::write(directory.join("chunks_adoc/chunk_002_The_River_Charter.md"), "# The River Charter\n\n*Source: book.pdf, pages 3-9*\n\nBody.").expect("the chunk");
        std::fs::write(
            directory.join("map.yaml"),
            "entries:\n- title: The River Charter\n  start_pdf_page: 11\n  end_pdf_page: 24\n  page_range: 11-24\n",
        ).expect("the map");

        let map = directory.join("map.yaml");
        let ranges = physical_ranges(&load_map(&map).get("entries").and_then(Value::as_array).cloned().unwrap_or_default());
        assert_eq!(ranges, vec![Some((11, 24))], "the map's own pair, and not the header's");
        assert_eq!(read_chunks(&directory.join("chunks_adoc"), true, Some(&map)).expect("read")[0].pages, Some((11, 24)));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn an_entry_with_no_page_pair_gives_no_range_rather_than_a_guess() {
        let directory = std::env::temp_dir().join("cruncher-polished-nopair");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(directory.join("chunks_adoc")).expect("the chunks directory");
        let map = directory.join("map.yaml");
        std::fs::write(&map, "entries:\n- title: Cover\n  start_pdf_page: null\n  end_pdf_page: null\n").expect("the map");

        let ranges = physical_ranges(&load_map(&map).get("entries").and_then(Value::as_array).cloned().unwrap_or_default());
        assert_eq!(ranges, vec![None], "the block says unknown");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_title_is_the_file_stem_on_one_caller_and_the_heading_on_the_other() {
        let directory = std::env::temp_dir().join("cruncher-polished-titles");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("the chunks directory");
        std::fs::write(directory.join("chunk_002_The_River_Charter.md"), "# The River Charter\n\nBody.").expect("the chunk");

        let by_stem = read_chunks(&directory, false, None).expect("the chunks read");
        assert_eq!(by_stem[0].title, "chunk_002_The_River_Charter", "the script takes the file's stem");
        let by_heading = read_chunks(&directory, true, None).expect("the chunks read");
        assert_eq!(by_heading[0].title, "The River Charter", "the ingest path takes the heading");
        assert_eq!(by_heading[0].pages, None, "no map beside the chunks, so no range — not a guess");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_page_range_comes_from_the_map_and_the_title_drops_its_index() {
        // Task `00325`, on a fixture shaped like the book: the chunk carries no `*Source:*`
        // line, so the header regex finds nothing and the map entry is the only range.
        let directory = std::env::temp_dir().join("cruncher-polished-map-pages");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("the chunks directory");
        std::fs::write(directory.join("00078_Golf balls are dimpled.md"), "# 00078_Golf balls are dimpled\n\nThe body.").expect("the chunk");
        let map = directory.join("map.yaml");
        // The physical pair, by the field `physical_ranges` reads — `start_page` carries the same
        // number (`crates/chunk/src/map.rs:183-184`) and the fixture names the one it means.
        std::fs::write(&map, "entries:\n  - title: Golf balls are dimpled\n    start_pdf_page: 31\n    end_pdf_page: 33\n").expect("the map");

        let without_map = read_chunks(&directory, true, None).expect("the chunks read");
        assert_eq!(without_map[0].pages, None, "no header line and no map, no range");
        let with_map = read_chunks(&directory, true, Some(&map)).expect("the chunks read");
        assert_eq!(with_map[0].pages, Some((31, 33)), "the map's range, paired positionally");
        assert_eq!(with_map[0].title, "Golf balls are dimpled", "the index is the file's, not the title");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_entry_scoped_run_carries_the_range_the_map_names() {
        // Task `00325`, measured 2026-12-24 on a real entry: **eight** chapters against **one** map
        // entry, and the range was gated on the ingest path's title rule — so every chapter printed
        // `not inferred/unknown`, including the one the map does name. The entry-scoped caller takes
        // the file stem as its title and takes the page all the same.
        let directory = std::env::temp_dir().join("cruncher-polished-entry-range");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("the chunks directory");
        std::fs::write(directory.join("00000_Continued Fractions.md"), "# 00000_Continued Fractions\n\nBody.").expect("the first");
        std::fs::write(directory.join("00001_equation x 2.md"), "# 00001_equation x 2\n\nBody.").expect("the second");
        let map = directory.join("map.yaml");
        std::fs::write(&map, "entries:\n  - title: CONTINUED FRACTIONS\n    start_pdf_page: 1\n    end_pdf_page: 20\n").expect("the map");

        let chapters = read_chunks(&directory, false, Some(&map)).expect("the chunks read");
        assert_eq!(chapters.len(), 2, "both chapters, in the order the pass reads them");
        assert_eq!(chapters[0].pages, Some((1, 20)), "the range the map names for the first");
        assert_eq!(chapters[1].pages, None, "the map names one entry, so the second has none");
        assert_eq!(chapters[0].title, "Continued Fractions", "the file's index is off the title the book prints");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_missing_chunks_directory_reads_as_no_chapters() {
        let absent = std::env::temp_dir().join("cruncher-polished-absent");
        let _ = std::fs::remove_dir_all(&absent);
        assert!(read_chunks(&absent, true, None).expect("no chunks, no error").is_empty());
    }

    #[test]
    fn the_entry_name_is_the_directory_name() {
        assert_eq!(entry_name(Path::new("data/archive/David_Icke_-_Bloodlines_1a2b3c")), "David_Icke_-_Bloodlines_1a2b3c");
    }
}