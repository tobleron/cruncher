//! `--read-back-entry NAME` (task `00290`): every hard page rendered and read back, and the page's answer against
//! the text the pipeline wrote from it.
//!
//! The reader's goal for the edition, `docs/Objectives.md` → *What "restored" means*, item 5: *"Every hard page is read
//! back."* `00289` reads back every **picture** the book cites; this route reads back the **pages** that were hard —
//! the set [`chunk::verify::set_of`] names, **16 of 365** on the carried book, measured 2026-12-19 — so the two legs
//! are disjoint and neither pays for what the other settled.
//!
//! **The page is rendered and read, and the three measures come from one call** (`00290` step 3: agreement, missing
//! content, invented content). The reading is the cost — **24.6 s** at `temperature 0.0`, `00289`'s measurement —
//! and a re-read of the same page at the same temperature is the same answer, so a disagreement is reported and not
//! retried. That is step 4's answer taken without the reader, logged for review in the session note.
//!
//! **The render comes out of the entry's own original**, because a page the pipeline read is a page of *that* book:
//! [`extract::engine::plates::Catalog`] holds the Pdfium document open and renders at
//! [`extract::engine::plates::PAGE_READ_SCALE`], the layout leg's own scale, so both legs look at the page the same
//! way. The original is read off disk by the name `cksum` carries, and an entry whose original sits inside
//! `payload.lzma` has no loose copy to render — reported, not silently skipped.
//!
//! **The comparison text is the chunk the page belongs to**, taken from `map.yaml`'s per-entry `pages`, bounded to
//! [`chat::budget::DEFAULT_TRIM_CHARS`] — the same figure the retrieval leg trims a hit to, so a page is compared
//! against a page's worth of text and not against a whole chapter.
//!
//! **Nothing in the entry is edited.** The route writes one artefact, `readback.tsv`, and refreshes the manifest
//! over it — `--verify-archive` after a run is what proves the refresh, the discipline `--redraw-entry` carries.
//!
//! Exit code: `0` when every page in the set was read, `1` when a page could not be read or carries no chunk. An
//! entry with no page under review is an empty run and returns `0`, the convention `--assess-entry` and
//! `--redraw-entry` carry.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result};

use chat::budget::DEFAULT_TRIM_CHARS;
use chunk::verify::{self, Answer, Reason};
use extract::engine::plates::{Catalog, PAGE_READ_SCALE};
use llm::vision;

/// **What one page turned out to be** — one row of `readback.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    /// The page number.
    page: u32,
    /// Every reason the page is in the set, as [`chunk::verify::set_of`] named them.
    reasons: Vec<Reason>,
    /// The endpoint's answer, when one arrived.
    answer: Option<Answer>,
    /// Wall seconds the page's read took.
    seconds: f64,
    /// Why nothing was read — empty when the page was read.
    note: String,
}

/// **Which chunk carries which page**, off the entry's own `map.yaml`.
///
/// **Read by two legs** (`00296`, [`super::agreement`], takes it to find the chapter a page was written into), so
/// the mapping is one and not two.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct PageOwners {
    /// **The chunk file each page belongs to**, readable by the leg that measures against the same mapping
    /// (`00296`, [`super::agreement`]).
    pub(crate) owner: BTreeMap<u32, String>,
}

impl PageOwners {
    /// **The chunk file a page belongs to**, or `None` when no entry claims it — a page outside every range, which
    /// is what a front-matter page or an unnumbered plate can be.
    #[must_use]
    pub fn owner(&self, page: u32) -> Option<&str> {
        self.owner.get(&page).map(String::as_str)
    }

}

/// `--read-back-entry NAME`: render every page the set names, read it back, and record the page against the text
/// written from it.
///
/// **`named` narrows the set** (`00399`): where the caller named pages, those are read and the entry's own score is
/// not consulted, because the reader's answer 13 bound a vision pass to the unexplained part only.
pub fn run(archive_dir: &Path, name: &str, named: &[u32]) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = archive::resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let edition = archive::Edition::from_environment();

    // **The set is built from what the entry already keeps**: the per-page confidence line (`00302`) and the pages
    // `00289` drew a vector for (`figures.tsv`). Neither is recomputed here.
    let confidence = members.confidence().context("reading the entry's per-page confidence")?;
    let set = if named.is_empty() {
        verify::set_of(confidence.as_deref().unwrap_or(&[]), &vector_pages(&members))
    } else {
        verify::set_of_named(named)
    };

    if set.is_empty() {
        println!("  {} carries no page under review — nothing to read back", edition.directory());
        return Ok(0);
    }

    // **The render needs the book itself**, and a page is read from the copy the pipeline read.
    let Some(source) = archived_original(&entry) else {
        println!(
            "  {} carries no loose original to render — an entry packed into payload.lzma has no original.* on disk",
            entry.display()
        );
        return Ok(1);
    };

    let catalog = Catalog::open(&source).with_context(|| format!("opening {}", source.display()))?;
    let owners = page_owners(&members, edition);
    let config = llm::Config::from_environment();

    let rows = read(&set, &owners, &catalog, &members, &config);

    let target = entry.join("readback.tsv");
    std::fs::write(&target, table(&rows)).with_context(|| format!("writing {}", target.display()))?;

    // **The manifest is refreshed over the artefact just written**, so `integrity.json` names it.
    let manifest = archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    report(&rows, &owners, &target, &manifest);

    Ok(if rows.iter().any(|row| !row.note.is_empty()) { 1 } else { 0 })
}

/// **The pages `00289` drew a vector for**, off the entry's own `figures.tsv` — the reason half of the set that is
/// not a score.
///
/// `figures.tsv` is one row per cited picture with a `-` where the picture produced no vector, so a photograph does
/// not put its page in the set: the reading leg already settled it.
pub(crate) fn vector_pages(members: &archive::Members) -> Vec<(u32, String)> {
    let Some(bytes) = members.get("figures.tsv") else { return Vec::new() };
    let text = String::from_utf8_lossy(bytes);

    text.lines()
        .skip(1)
        .filter_map(|line| {
            let columns: Vec<&str> = line.split('\t').collect();
            let page: u32 = columns.get(1)?.parse().ok()?;
            let vector = columns.get(3)?;

            (!vector.is_empty() && *vector != "-").then(|| (page, (*vector).to_string()))
        })
        .collect()
}

/// **Which chunk carries which page**, from the entry's own `map.yaml` and the copy's own chunk files.
///
/// **Entries and chunk files are matched by position**, because the map names no file: `map.yaml` is one entry per
/// chunk in writing order and `archive::validity` already counts the two against each other, so the i-th entry and
/// the i-th chunk file in sorted order are the same chapter.
///
/// **The position rule only holds while the two counts agree, and the copy has to be the one the map describes.** The
/// canonical copy carries one file per chapter — **31** against **31** map entries on the carried book — while the
/// derived copy subdivides the same book into named sections, **1 307** files against those same **31** entries.
/// Taking the derived list landed a page on an unrelated section: page 9 prints *Frame of Reference* and its CONCEPT
/// paragraph, and was paired with the contributors page, sharing **3** of its **169** long words. The four agreement
/// figures moved with it — **0.1317 / 0.1240 / 0.0436 / 0.7096** against the **0.9827 / 0.9936 / 0.8827 / 0.9965**
/// recorded on 2026-12-19 — and came back to **0.9824 / 0.9933 / 0.8949 / 0.9957** once the copy is chosen by count.
///
/// **Three branches, because a list of the wrong length is not a list the map can describe:** the requested copy where
/// its count matches the map, the other where only its does, and the requested one when neither matches — so an entry
/// that runs past the end of a list stays unowned rather than taking a file from the other copy.
///
/// **`pages` first and the range only where it is absent** — a sectioned entry has no physical pages, and a range
/// entry that does carry its page list is read off that list rather than inferred.
pub(crate) fn page_owners(members: &archive::Members, edition: archive::Edition) -> PageOwners {
    let Some(bytes) = members.get("map.yaml") else { return PageOwners::default() };
    let Ok(parsed) = serde_yaml::from_slice::<serde_yaml::Value>(bytes) else { return PageOwners::default() };
    let Some(entries) = parsed.get("entries").and_then(|entries| entries.as_sequence()) else {
        return PageOwners::default();
    };

    let count = entries.len();

    let list = |wanted: archive::Edition| -> Vec<&str> {
        let mut files: Vec<&str> = members
            .0
            .iter()
            .filter(|(key, _)| wanted.is_chunk(key))
            .map(|(key, _)| key.as_str())
            .collect();
        files.sort();
        files
    };

    // **The requested copy where its count matches the map, the other where only its does, and the requested one
    // when neither matches** — a list whose length disagrees with the map cannot be paired by position, and an entry
    // that runs past the end of a list is left unowned rather than given a file from another copy.
    let own = list(edition);
    let other = list(match edition {
        archive::Edition::Canonical => archive::Edition::Derived,
        archive::Edition::Derived => archive::Edition::Canonical,
    });
    let chunks: Vec<&str> = if own.len() == count {
        own
    } else if other.len() == count {
        other
    } else {
        own
    };

    let mut owner: BTreeMap<u32, String> = BTreeMap::new();

    for (index, entry) in entries.iter().enumerate() {
        let Some(file) = chunks.get(index) else { break };

        for page in pages_of(entry) {
            owner.insert(page, (*file).to_string());
        }
    }

    PageOwners { owner }
}

/// **The pages one map entry claims** — its own list, or every page between its start and its end.
///
/// **One rule, read by two legs** — `00290` reads it to find the chunk a page belongs to and `00294`
/// ([`super::keypoints`]) reads it to find the pages a chapter claims, and a second copy of it would be the copy
/// that drifted.
pub(crate) fn pages_of(entry: &serde_yaml::Value) -> Vec<u32> {
    if let Some(pages) = entry.get("pages").and_then(|pages| pages.as_sequence()) {
        return pages.iter().filter_map(|page| page.as_u64().map(|count| count as u32)).collect();
    }

    let start = entry.get("start_page").and_then(|page| page.as_u64());
    let end = entry.get("end_page").and_then(|page| page.as_u64());

    match (start, end) {
        (Some(start), Some(end)) if end >= start => (start..=end).map(|page| page as u32).collect(),
        _ => Vec::new(),
    }
}

/// **The original on a path the reading engine can bind.**
///
/// Pdfium binds a file and not a buffer, so a compressed entry's original — which `pack` keeps inside
/// `payload.lzma` — is written to a scratch file for the length of the run and removed after it. The label is the
/// caller's own command and the name is the archived one `cksum` carries, so two commands over two entries do not
/// collide, and the scratch pattern is the one the archive crate's own tests carry (`std::env::temp_dir()`).
///
/// **It moved here rather than being copied**, for the reason [`archived_original_bytes`] gives: the two are one
/// concern — getting the entry's original to an engine that can bind it — and a second copy is the copy that drifts.
pub(crate) fn original_on_disk(label: &str, name: &str, bytes: &[u8]) -> Result<PathBuf> {
    let scratch = std::env::temp_dir().join(format!("cruncher-{label}-{name}"));
    std::fs::write(&scratch, bytes).with_context(|| format!("writing {}", scratch.display()))?;

    Ok(scratch)
}

/// **The archived original on disk**, by the name `cksum` carries, then by any `original.*` in the entry.
///
/// **A compressed entry has no loose copy** — `pack` stores the original inside `payload.lzma` — and this route
/// returns `None` for it, because the file is not there to hand an engine. [`archived_original_bytes`] is the route
/// that reaches a compressed entry, and it is the one the agreement measure takes.
///
/// **Read by one leg** (`00290`, [`super::read_back`], which renders the page as a picture as well as reading its
/// text), so the resolution stays in one place rather than becoming a fifth copy beside `migrate`, `list` and
/// `verify`.
pub(crate) fn archived_original(entry: &Path) -> Option<PathBuf> {
    let named = archive::parse_cksum(entry.join("cksum")).map(|cksum| entry.join(cksum.filename));
    if named.as_deref().is_some_and(Path::is_file) {
        return named;
    }

    std::fs::read_dir(entry)
        .ok()?
        .flatten()
        .map(|found| found.path())
        .filter(|path| path.is_file())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("original."))
        })
}

/// **The archived original's own bytes**, by the name `cksum` carries, out of the entry's members.
///
/// **This is the route a packed entry is measured through.** `pack` stores the original inside `payload.lzma`, so
/// there is no file on disk to hand an engine — but [`archive::resolve`] has already put those bytes in memory, and
/// [`archive::verify_checksum`] reads them the same way.
///
/// **What the sweep measured, 2026-12-19, and it is not what this was written for.** **None** of the library's
/// entries is packed — every one is loose — and **13 of the 18** carry no original at all, because `data/archive/*/chunks_adoc/`
/// is gitignored (`.gitignore:57`) and a worktree checkout therefore holds only the tracked `cksum` and
/// `integrity.json`. Those thirteen are measured in the main checkout, where the books are; the packed route stays
/// because it is the one `verify_checksum` carries and a packed entry has no other.
///
/// **Read by two legs** — `00290` ([`super::read_back`]) and `00296` ([`super::agreement`]) both need the original
/// the pipeline read, so the resolution stays here rather than becoming a fifth copy beside `migrate`, `list` and
/// `verify`.
pub(crate) fn archived_original_bytes(entry: &Path, members: &archive::Members) -> Option<(String, Vec<u8>)> {
    let cksum = archive::parse_cksum(entry.join("cksum"))?;
    let bytes = members.get(&cksum.filename)?.to_vec();

    Some((cksum.filename, bytes))
}

/// **Read every page in the set**, one pass per page, one row each, each reported as it settles.
///
/// Every failure becomes a row with a note rather than a stop, so the run reports what it could not read and still
/// writes what it could — the convention `--redraw-entry` carries over **91** readings.
fn read(
    set: &[verify::Page],
    owners: &PageOwners,
    catalog: &Catalog<'_>,
    members: &archive::Members,
    config: &llm::Config,
) -> Vec<Row> {
    set.iter()
        .enumerate()
        .map(|(index, page)| {
            let row = read_one(page, owners, catalog, members, config);

            println!("  [{}/{}] p{:04} {} — {}", index + 1, set.len(), page.page, reasons_of(page), verdict(&row));

            row
        })
        .collect()
}

/// **Every reason a page is in the set, in one word each** — `confidence+vector`.
fn reasons_of(page: &verify::Page) -> String {
    reason_names(&page.reasons)
}

/// **The same, from the reasons alone** — a row that was never read back carries its reasons and no page.
fn reason_names(reasons: &[Reason]) -> String {
    reasons.iter().map(Reason::name).collect::<Vec<&str>>().join("+")
}

/// **What one page came of it** — [`read`]'s body, split out so the progress line has one place to print from.
fn read_one(
    page: &verify::Page,
    owners: &PageOwners,
    catalog: &Catalog<'_>,
    members: &archive::Members,
    config: &llm::Config,
) -> Row {
    let started = Instant::now();
    let row = |answer: Option<Answer>, note: String| Row {
        page: page.page,
        reasons: page.reasons.clone(),
        answer,
        seconds: started.elapsed().as_secs_f64(),
        note,
    };

    // **A page no chunk claims is reported and not read** — there is no written text to compare the page against,
    // and the call would cost 24.6 s to answer nothing.
    let Some(file) = owners.owner(page.page) else {
        return row(None, "no chunk carries this page".to_string());
    };

    let written = written_text(members, file);

    let png = match catalog.page_png(page.page, PAGE_READ_SCALE) {
        Ok(bytes) => bytes,
        Err(error) => return row(None, error.to_string()),
    };

    let question = vision::read_back(&written);
    let picture = vision::data_url(&png);

    let answer = match llm::complete(config, &[vision::turn(&question, &picture)], 0.0, None) {
        Ok(completion) => verify::answer_of(&completion.content),
        Err(error) => return row(None, error.to_string()),
    };

    row(Some(answer), String::new())
}

/// **The text written from a page**, the chunk that carries it bounded to a page's worth.
///
/// **Bounded, and the bound is the retrieval leg's** (`chat::budget::DEFAULT_TRIM_CHARS`, **8 000**) rather than a
/// number of this route's own: a chapter can run to tens of thousands of characters, and putting all of it beside
/// one page asks the model to find the page inside it.
fn written_text(members: &archive::Members, file: &str) -> String {
    let Some(bytes) = members.get(file) else { return String::new() };

    String::from_utf8_lossy(bytes).chars().take(DEFAULT_TRIM_CHARS).collect()
}

/// **What one page turned out to be**, for the progress line and the table — the two failures named apart, because
/// `00290` step 3 scores them apart.
fn verdict(row: &Row) -> String {
    match &row.answer {
        None => row.note.clone(),
        Some(answer) if !answer.complete() => "not read — the answer carried no line".to_string(),
        Some(answer) => {
            let mut faults: Vec<String> = Vec::new();

            if answer.omits_something() {
                faults.push(format!("omits {}", answer.omits));
            }
            if answer.claims_something() {
                faults.push(format!("invents {}", answer.claims));
            }

            if faults.is_empty() { "agrees".to_string() } else { faults.join(", ") }
        },
    }
}

/// `readback.tsv`: one row per page read back, tab separated, header first.
fn table(rows: &[Row]) -> String {
    let mut out = String::from("page\treasons\twhat\tomits\tclaims\tseconds\tnote\n");

    for row in rows.iter() {
        let (what, omits, claims) = match &row.answer {
            Some(answer) => (answer.what.clone(), answer.omits.clone(), answer.claims.clone()),
            None => (String::new(), String::new(), String::new()),
        };

        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{:.1}\t{}\n",
            row.page,
            reason_names(&row.reasons),
            what,
            if omits.is_empty() { "-" } else { &omits },
            if claims.is_empty() { "-" } else { &claims },
            row.seconds,
            row.note,
        ));
    }

    out
}

/// **What the pass measured**, printed as it lands: the split, the failures and the cost.
fn report(rows: &[Row], owners: &PageOwners, target: &Path, manifest: &Path) {
    let agreed = rows.iter().filter(|row| row.answer.as_ref().is_some_and(Answer::agrees)).count();
    let omitting = rows.iter().filter(|row| row.answer.as_ref().is_some_and(Answer::omits_something)).count();
    let claiming = rows.iter().filter(|row| row.answer.as_ref().is_some_and(Answer::claims_something)).count();
    let unread = rows.iter().filter(|row| row.answer.is_none() || !row.answer.as_ref().is_some_and(Answer::complete)).count();
    let seconds: f64 = rows.iter().map(|row| row.seconds).sum();

    println!("  {} page(s) read back, {} chunk(s) claim a page", rows.len(), owners.owner.len());
    println!(
        "  the readings split them {} agreeing / {} omitting / {} inventing / {} unread",
        agreed,
        omitting,
        claiming,
        unread
    );
    println!(
        "  {:.1} s over {} page(s), {:.1} s each",
        seconds,
        rows.len(),
        seconds / f64::max(rows.len() as f64, 1.0)
    );
    println!("  Wrote {}", target.display());
    println!("  Refreshed {}", manifest.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn members(entries: &str, chunks: &[&str]) -> archive::Members {
        let mut members = BTreeMap::new();

        for (index, chunk) in chunks.iter().enumerate() {
            members.insert((*chunk).to_string(), format!("chapter {index}\n").into_bytes());
        }

        if !entries.is_empty() {
            members.insert("map.yaml".to_string(), format!("document: a book\nentries:\n{entries}").into_bytes());
        }

        archive::Members(members)
    }

    /// **The map names which chunk carries which page**, off the entry's own page list.
    #[test]
    fn the_map_names_which_chunk_carries_a_page() {
        let members = members(
            "- title: A\n  pages:\n  - 2\n  - 3\n- title: B\n  pages:\n  - 4\n  - 5\n",
            &["chunks_adoc/00000_a.adoc", "chunks_adoc/00001_b.adoc"],
        );

        let owners = page_owners(&members, archive::Edition::Canonical);

        assert_eq!(owners.owner(3), Some("chunks_adoc/00000_a.adoc"));
        assert_eq!(owners.owner(4), Some("chunks_adoc/00001_b.adoc"));
    }

    /// **An entry with no page list falls back to its range**, which is what a legacy entry carries.
    #[test]
    fn an_entry_with_no_page_list_falls_back_to_its_range() {
        let members = members("- title: A\n  start_page: 7\n  end_page: 9\n", &["chunks_adoc/00000_a.adoc"]);

        let owners = page_owners(&members, archive::Edition::Canonical);

        assert_eq!(owners.owner(8), Some("chunks_adoc/00000_a.adoc"));
        assert_eq!(owners.owner(10), None, "the range stops where it says");
    }

    /// **An entry carrying no pages claims none**, rather than every page — a sectioned source has no physical pages.
    #[test]
    fn a_sectioned_entry_claims_no_page() {
        let members = members("- title: A\n  start_page: null\n", &["chunks_adoc/00000_a.adoc"]);

        assert!(page_owners(&members, archive::Edition::Canonical).owner.is_empty());
    }

    /// **More entries than chunk files leaves the surplus unowned** — the count mismatch is reported by the archive,
    /// not papered over here by handing every page to the last chapter.
    #[test]
    fn more_entries_than_chunks_leave_the_surplus_unowned() {
        let members = members(
            "- title: A\n  pages:\n  - 1\n- title: B\n  pages:\n  - 2\n",
            &["chunks_adoc/00000_a.adoc"],
        );

        let owners = page_owners(&members, archive::Edition::Canonical);

        assert_eq!(owners.owner(1), Some("chunks_adoc/00000_a.adoc"));
        assert_eq!(owners.owner(2), None);
    }

    /// **The copy whose count matches the map is the one the pages are paired against.** The derived copy subdivides
    /// one book into named sections, so it holds more files than the map has entries, and pairing by position into it
    /// lands a page on an unrelated section — measured on the carried book: **31** entries against **1 307** files,
    /// and page 9 paired with the contributors page sharing **3** of its **169** long words.
    #[test]
    fn the_copy_whose_count_matches_the_map_is_the_one_paired() {
        let members = members(
            "- title: A\n  pages:\n  - 2\n- title: B\n  pages:\n  - 3\n",
            &[
                "chunks_adoc/00000_a.adoc",
                "chunks_adoc/00001_b.adoc",
                "chunks_md/00000_a_one.md",
                "chunks_md/00001_b_two.md",
                "chunks_md/00002_b_three.md",
            ],
        );

        let owners = page_owners(&members, archive::Edition::Derived);

        assert_eq!(owners.owner(2), Some("chunks_adoc/00000_a.adoc"));
        assert_eq!(owners.owner(3), Some("chunks_adoc/00001_b.adoc"));
    }

    /// **Where neither copy matches the map, the requested one is kept** — an entry running past the end of a list
    /// stays unowned rather than taking a file from the other copy.
    #[test]
    fn where_neither_copy_matches_the_requested_one_is_kept() {
        let members = members(
            "- title: A\n  pages:\n  - 2\n- title: B\n  pages:\n  - 3\n",
            &["chunks_md/00000_a_one.md", "chunks_md/00001_b_two.md", "chunks_md/00002_c_three.md"],
        );

        let owners = page_owners(&members, archive::Edition::Derived);

        assert_eq!(owners.owner(2), Some("chunks_md/00000_a_one.md"));
        assert_eq!(owners.owner(3), Some("chunks_md/00001_b_two.md"));
        assert_eq!(owners.owner(4), None, "the third file has no entry to pair with");
    }

    /// **Only the pages with a vector join the set**, so a photograph the reading leg settled does not put its page
    /// back in the queue.
    #[test]
    fn only_a_drawn_vector_puts_its_page_in_the_set() {
        let mut members = BTreeMap::new();
        members.insert(
            "figures.tsv".to_string(),
            "picture\tpage\tkind\tvector\tseconds\tnote\n\
             p00011-00.png\t11\tplot\tp00011-00.svg\t94.6\t\n\
             p00013-01.png\t13\tphotograph\t-\t24.6\t\n"
                .to_string()
                .into_bytes(),
        );

        let pages = vector_pages(&archive::Members(members));

        assert_eq!(pages, vec![(11, "p00011-00.svg".to_string())], "the photograph's page stays out");
    }

    /// **An entry with no `figures.tsv` has no vector pages**, which is an entry predating `00289`.
    #[test]
    fn an_entry_without_a_table_has_no_vector_pages() {
        assert!(vector_pages(&members("", &[])).is_empty());
    }

    /// **One row per page** with the reasons, the three measures, the cost and the reason, and an absent measure is a
    /// dash rather than an empty field.
    #[test]
    fn the_table_names_every_page_and_what_was_found() {
        let rows = vec![
            Row {
                page: 11,
                reasons: vec![Reason::Confidence(0.85)],
                answer: Some(Answer {
                    what: "a lever".to_string(),
                    omits: verify::NONE.to_string(),
                    claims: verify::NONE.to_string(),
                }),
                seconds: 24.6,
                note: String::new(),
            },
            Row {
                page: 13,
                reasons: vec![Reason::Vector("p00013-00.svg".to_string())],
                answer: None,
                seconds: 0.0,
                note: "no chunk carries this page".to_string(),
            },
        ];

        let written = table(&rows);
        let lines: Vec<&str> = written.lines().collect();

        assert_eq!(lines.len(), 3, "a header and two rows");
        assert_eq!(lines[0].split('\t').count(), 7, "seven columns: {}", lines[0]);
        assert_eq!(lines[1].split('\t').next(), Some("11"));
        assert_eq!(lines[1].split('\t').nth(1), Some("confidence"), "the reason is a word");
        assert_eq!(lines[2].split('\t').nth(3), Some("-"), "an absent measure is a dash");
        assert!(lines[2].contains("no chunk carries this page"), "{}", lines[2]);
    }

    /// **The verdict names what was wrong and not that it was wrong**, and an incomplete answer is not read rather
    /// than agreed with.
    #[test]
    fn the_verdict_names_what_was_found() {
        let row = |answer: Option<Answer>, note: &str| Row {
            page: 1,
            reasons: Vec::new(),
            answer,
            seconds: 1.0,
            note: note.to_string(),
        };

        let agreeing = row(
            Some(Answer { what: "a lever".into(), omits: verify::NONE.into(), claims: verify::NONE.into() }),
            "",
        );
        let faulty = row(
            Some(Answer { what: "a lever".into(), omits: "the scale bar".into(), claims: "a clock".into() }),
            "",
        );
        let partial = row(Some(Answer { what: "a lever".into(), omits: String::new(), claims: String::new() }), "");

        assert_eq!(verdict(&agreeing), "agrees");
        assert_eq!(verdict(&faulty), "omits the scale bar, invents a clock", "both failures are named");
        assert_eq!(verdict(&partial), "not read — the answer carried no line");
        assert_eq!(verdict(&row(None, "the render failed")), "the render failed");
    }

    /// **The comparison text is bounded**, so a long chapter is read beside one page and not beside all of itself.
    #[test]
    fn the_comparison_text_is_bounded_to_a_page() {
        let mut members = BTreeMap::new();
        members.insert("chunks_adoc/00000_a.adoc".to_string(), vec![b'x'; DEFAULT_TRIM_CHARS * 3]);

        let held = archive::Members(members);
        let text = written_text(&held, "chunks_adoc/00000_a.adoc");

        assert_eq!(text.len(), DEFAULT_TRIM_CHARS, "the chapter is bounded");
        assert_eq!(written_text(&held, "chunks_adoc/missing.adoc"), "", "a missing chunk is empty");
    }

    /// **The original is found by the name `cksum` carries**, which is what a compressed entry's manifest names too.
    #[test]
    fn the_original_is_found_by_the_checksum() {
        let dir = std::env::temp_dir().join(format!("readback-cksum-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("the folder is made");
        std::fs::write(dir.join("original.pdf"), b"%PDF").expect("the original is written");
        std::fs::write(dir.join("cksum"), format!("{}  original.pdf\n", "a".repeat(64))).expect("the cksum is written");

        let found = archived_original(&dir);

        assert_eq!(found.as_deref(), Some(dir.join("original.pdf").as_path()));

        std::fs::remove_dir_all(&dir).ok();
    }

    /// **An entry with no original is reported rather than rendered blind.**
    #[test]
    fn an_entry_with_no_original_is_none() {
        let dir = std::env::temp_dir().join(format!("readback-none-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("the folder is made");

        assert!(archived_original(&dir).is_none(), "nothing to render");

        std::fs::remove_dir_all(&dir).ok();
    }
}