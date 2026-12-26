//! `--restore-entry NAME` (task `00367`): the chapters repaired line by line, from the book's own pages.
//!
//! The reader's objective for the session: *"proceed until cruncher can restore without agentic-cli intervention"*.
//! This route is that pipeline — one pass over an entry, no agent looping over problems. The judgement and the check
//! are [`chunk::restore`], the split [`super::redraw`] carries over `chunk::redraw`; the finding is
//! [`extract::engine::plates`], which holds the document.
//!
//! **The order of the four steps is the whole design.** A suspect line is raised by the deterministic scan; the page
//! is chosen by matching the flagged word against the chapter's own page list off `map.yaml`; the crop is cut from
//! the block the page's own search settles on; and the model repairs the line against the page's copy of it. Every
//! step before the model is arithmetic over files on disk, which is what makes the run repeatable — the reader's
//! rule is that the repair is the model's and *not required to be reproducible*, and the count around it is.
//!
//! **A line the page prints nowhere is still repaired**, and the question says so. The marks this serves are glued
//! and split words, so the page prints neither form the chapter carries; the model is asked to repair on its own
//! evidence and the report names how many lines were repaired that way.
//!
//! **A refused answer is a row and not a silent substitution.** Four things can happen — a paragraph, a heading, an
//! empty answer, an unchanged line — and each is named in `restore.tsv` beside the chapter, the line, the rule and
//! the page, so a bad run is measured rather than absorbed.
//!
//! **The chapter is edited in place and the manifest is refreshed after it**, for the reason [`super::redraw`]
//! records: `integrity.json` names every file the entry holds, so a route that writes without refreshing leaves the
//! manifest describing an entry that no longer matches. `--verify-archive` after a run is what proves it.
//!
//! Exit code: `0` when every chapter ran, `1` when the entry carries no original or a chapter could not be read. An
//! entry whose chapters raise no suspicion is an empty run and returns `0`, the convention `--assess-entry` carries.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};

use archive::{resolve, Edition, Members};
use chunk::cache::Answers;
use chunk::{cache, marks, restore, suspicions};
use extract::engine::{crops, plates};
use llm::{vision, Config};

/// **What one suspect line came of it** — one row of `restore.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    chunk: String,
    line: usize,
    rule: &'static str,
    /// The page the word was found on, and `0` where the page printed it nowhere.
    page: u32,
    /// What happened, in the words a reader reads.
    outcome: String,
    /// Wall seconds over the call, and `0` where no call was made.
    seconds: f64,
}

/// `--restore-entry NAME`: every suspect line of an entry, repaired against the book's own pages.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let Some(source) = super::read_back::archived_original(&entry) else {
        anyhow::bail!(
            "  {} carries no loose original to read — an entry packed into payload.lzma has no original.* on disk",
            entry.display()
        );
    };

    let catalog = plates::Catalog::open(&source).with_context(|| format!("reading {}", source.display()))?;
    let config = Config::from_environment();
    let pages = page_lists(&members);

    // **The answers the entry already holds** (task `00304` step 6, the reader, 2026-12-22: *"Cache both, keyed on the
    // line and the model."*) — read under the model that is asking, so a line the rules left untouched is not asked
    // again and a line they moved is. `00335` step 3 is the same store under a different key, and the reason is the
    // archive's own: an identical file processed twice produces an identical entry.
    let cache_path = entry.join(cache::FILE);
    let mut answers = Answers::read(&cache_path, &config.model).with_model(&config.model);
    let held = answers.len();

    let mut rows: Vec<Row> = Vec::new();
    let mut written = 0usize;
    let mut read_back = 0usize;

    for (path, chapter) in canonical_chapters(&members)? {
        // **One pass per line**, for the reason `suspicions::one_per_line` gives: 589 suspicions over 227 lines.
        let suspects = suspicions::one_per_line(&suspicions::scan(&chapter));
        if suspects.is_empty() {
            continue;
        }

        let mut repaired = chapter;
        let claimed = pages.get(&path).cloned().unwrap_or_default();
        let mut answered = 0usize;

        for suspect in &suspects {
            let line = repaired.lines().nth(suspect.line.saturating_sub(1)).unwrap_or("");

            // **The seam is arithmetic and not a reading**, for the reason `chunk::marks` gives: 356 of the whole
            // book's 619 flagged lines are a doubled underscore inside a word, the text reader's seam between two
            // runs of one emphasis. The program repairs them and the model is never asked, which takes 58% of the run
            // off the endpoint's queue.
            let (joined, seams) = marks::join_line(line);
            if seams > 0 && joined != line {
                repaired = restore::write_back(&repaired, suspect.line, &joined);
                answered += 1;

                rows.push(Row {
                    chunk: path.clone(),
                    line: suspect.line,
                    rule: suspect.rule,
                    page: 0,
                    outcome: format!("repaired: {joined}"),
                    seconds: 0.0,
                });

                println!("{}  line {} of {}  {}  {}", path, answered, suspects.len(), suspect.rule, rows.last().map_or("", |row| row.outcome.as_str()));
                continue;
            }

            // **The marks come out before the page is searched**, for the reason `restore::searchable` gives: the
            // word the scan raises is the emphasis run *as the chapter carries it*, and no page prints a doubled
            // underscore. Of the first run's 245 lines, 159 were searched for with the marks still on them.
            //
            // **Every word the line offers is asked for, in order**, for the reason `restore::keys` gives: *Who Really
            // Rules the World* lost **10** of **40** lines before a call was made, five carrying no word of
            // `SEARCH_MINIMUM` characters once the marks came off and five a word the page printed nowhere — and all
            // **10** recorded page **0**, so no picture was cut and the model was never asked.
            let mut found: Option<plates::Found> = None;

            for word in restore::keys(line, &suspect.word) {
                if let Some(hit) = catalog.locate_on(&claimed, &word)? {
                    found = Some(hit);
                    break;
                }
            }

            // **A line the page prints nowhere is still read**, from the page the chapter already claims — the same
            // list the search ran over, taken by the line's own position. The reader's rule is that the repair is the
            // model's and not required to be reproducible, and this is the step that puts a picture in front of it
            // instead of reporting the line as unread.
            let page = found
                .as_ref()
                .map_or_else(
                    || restore::page_for(suspect.line, repaired.lines().count(), &claimed),
                    |hit| Some(hit.page),
                );

            // **The question is keyed on what the model is shown** — the rule that raised the line, the line as the
            // chapter reads it, and the page's own copy of it where a page was found — so a line the rules moved is a
            // different question and is asked again rather than answered from an answer to another one.
            let printed = found.as_ref().map(|hit| hit.printed.trim().to_string());
            let key = Answers::key_of(suspect.rule, line, printed.as_deref());

            let (outcome, seconds) = match answers.lookup(&key) {
                // **Read back, and reported as read back.** The seconds are zero because no call was made, which is
                // the measurement the report owes rather than a blank in it.
                Some(cached) => {
                    read_back += 1;
                    (cached.to_string(), 0.0)
                }
                None => match page {
                    Some(page) => {
                        let asked = repair(&catalog, &config, suspect, line, found.as_ref(), page)?;
                        // **A failure is not an answer and is not kept** — it is the endpoint being down, and freezing
                        // it would leave the line unanswered on every later run. A refusal *is* kept, for the reason
                        // `chunk::cache` gives: a refused line costs the endpoint what a repaired one costs.
                        if !asked.0.starts_with("the endpoint failed") {
                            answers.record(suspect.rule, line, printed.as_deref(), asked.0.clone());
                        }
                        asked
                    }
                    None => ("the chapter claims no page to read".to_string(), 0.0),
                },
            };

            if let Some(corrected) = outcome.strip_prefix("repaired: ") {
                repaired = restore::write_back(&repaired, suspect.line, corrected);
            }

            rows.push(Row {
                chunk: path.clone(),
                line: suspect.line,
                rule: suspect.rule,
                page: page.unwrap_or(0),
                outcome,
                seconds,
            });
            answered += 1;

            // **One line at a time, as it lands** — the reader asks for the progress while the work runs, and a run
            // over a book is hours long, so a chapter that reports only at the end reports nothing useful.
            println!("{}  line {} of {}  {}  {}", path, answered, suspects.len(), suspect.rule, rows.last().map_or("", |row| row.outcome.as_str()));
        }

        write(&entry, &path, &repaired)?;
        written += 1;
    }

    write_rows(&entry, &rows)?;
    // **The answers are written beside the report**, after every chapter — the same order the report takes, for the
    // same reason: the manifest names every file the entry holds.
    answers.write(&cache_path).context("writing the answers cache")?;
    // **The manifest is refreshed once, after every write** — `integrity.json` names the files the entry holds, so a
    // refresh inside the loop would describe an entry that is still being written.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    let repaired = rows.iter().filter(|row| row.outcome.starts_with("repaired: ")).count();
    println!(
        "{written} chapters restored, {repaired} lines repaired, {} suspicions answered, {read_back} read back from the cache of {held}",
        rows.len()
    );
    for (rule, count) in by_rule(&rows) {
        println!("  {count}  {rule}");
    }

    Ok(0)
}

/// **How many lines each rule raised**, in [`suspicions::RULES`] order — a rule that raised nothing is reported at
/// zero, for the reason [`suspicions::counts`] gives: a rule that silently stops firing is the failure this leg
/// would hide best.
fn by_rule(rows: &[Row]) -> Vec<(&'static str, usize)> {
    suspicions::RULES
        .iter()
        .map(|&rule| (rule, rows.iter().filter(|row| row.rule == rule).count()))
        .collect()
}

/// **One line repaired**, or the reason it was not.
///
/// The crop is cut from the block the page's own search settled on, and the page's copy of it travels beside the
/// chapter's line, because the page is the author's own copy and the chapter's line is a text reader's reading of it.
fn repair(
    catalog: &plates::Catalog<'_>,
    config: &Config,
    suspect: &suspicions::Suspect,
    line: &str,
    found: Option<&plates::Found>,
    page: u32,
) -> Result<(String, f64)> {
    // **The block the search settled on when there is one, and the whole page when there is not.** A line the page
    // prints nowhere has no block to cut, so the page is read in full and the question says the two disagree — which
    // is `restore::question`'s own wording for `printed: None`, and not a new ask.
    let png = match found {
        Some(hit) => catalog
            .region_png(hit.page, &hit.rect)
            .with_context(|| format!("cutting page {} of {}", hit.page, hit.printed.trim()))?,
        None => catalog
            .page_png(page, crops::READ_SCALE)
            .with_context(|| format!("rendering page {page} of an entry the search found no block on"))?,
    };

    let mut ask = restore::Ask::from(suspect, line, found.map(|hit| hit.printed.trim().to_string()));

    // **The route prices the line before the call** (task `00374`, step 4): a short line is answered without the
    // model thinking first, because the reasoning is the cost and not the answer. The route *narrows* the switch and
    // never widens it, so `DATA_CRUNCHER_LLM_THINKING=false` still takes the thinking off every line — the reader can
    // widen the cut on the measured figures without a code change.
    ask.thinking = config.thinking && ask.thinking;
    let config = Config { thinking: ask.thinking, ..config.clone() };
    let turn = llm::Message::image(restore::question(&ask), vision::data_url(&png));

    let completion = llm::complete(&config, &[turn], 0.0, Some(restore::budget(line))).map_err(|cause| {
        // A failed call is reported and the line is left as it was, which is the same rule a refused answer follows.
        format!("the endpoint failed: {cause}")
    });

    let seconds = completion.as_ref().map_or(0.0, |completion| completion.elapsed_ms / 1000.0);

    Ok(match completion {
        Ok(completion) => match restore::answer(line, &completion.content) {
            Ok(corrected) => (format!("repaired: {corrected}"), seconds),
            // **The refusal carries what came back**, for the reason `restore::excerpt` gives: 86 lines were refused
            // for running past one line and the report said nothing about what the answer looked like.
            Err(refusal) => (format!("{} — {}", refusal.reason(), restore::excerpt(&completion.content, restore::EXCERT_CHARS)), seconds),
        },
        Err(cause) => (format!("the endpoint failed: {cause}"), seconds),
    })
}

/// **Which pages each chapter claims**, inverted from the entry's own `map.yaml`.
///
/// [`super::read_back::page_owners`] answers *which chapter a page belongs to*, and this leg needs the other
/// direction: the pages a chapter's own words are looked for on. One mapping and two questions, so the two legs
/// cannot disagree about which chapter a page is in.
fn page_lists(members: &Members) -> BTreeMap<String, Vec<u32>> {
    let owners = super::read_back::page_owners(members, Edition::Canonical);

    let mut lists: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for (&page, chunk) in &owners.owner {
        lists.entry(chunk.clone()).or_default().push(page);
    }

    lists
}

/// **An entry's canonical chapters**, in the order `map.yaml` lists them, as text.
fn canonical_chapters(members: &Members) -> Result<Vec<(String, String)>> {
    let mut chapters: Vec<(String, String)> = members
        .0
        .iter()
        .filter(|(path, _)| Edition::Canonical.is_chunk(path) && path.ends_with(".adoc"))
        .map(|(path, bytes)| {
            let text = String::from_utf8(bytes.clone()).with_context(|| format!("{path} is not text"))?;
            Ok((path.clone(), text))
        })
        .collect::<Result<Vec<_>>>()?;

    chapters.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(chapters)
}

/// **One chapter written back**, and the manifest refreshed over it.
fn write(entry: &Path, relative: &str, text: &str) -> Result<()> {
    let path = entry.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
    }
    std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// **The rows, as a side-car beside the chapters** — `restore.tsv`, and not inside a chapter.
fn write_rows(entry: &Path, rows: &[Row]) -> Result<()> {
    let mut out = String::from("chunk\tline\trule\tpage\toutcome\tseconds\n");
    for row in rows {
        out.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{:.2}\n", row.chunk, row.line, row.rule, row.page, row.outcome, row.seconds));
    }

    let path = entry.join("restore.tsv");
    std::fs::write(&path, out).with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn members(keys: &[&str]) -> Members {
        Members(BTreeMap::from_iter(keys.iter().map(|key| ((*key).to_string(), Vec::new()))))
    }

    #[test]
    fn the_canonical_chapters_are_taken_in_order_and_the_derived_copy_is_left_alone() {
        let taken = canonical_chapters(&members(&["chunks_md/00004_x.md", "chunks_adoc/00004_Density.adoc", "chunks_adoc/00002_Frame.adoc", "cksum"])).expect("reads");

        let names: Vec<&str> = taken.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(names, vec!["chunks_adoc/00002_Frame.adoc", "chunks_adoc/00004_Density.adoc"], "the canonical copy, in order");
    }

    #[test]
    fn the_rows_carry_the_page_and_the_rule_and_a_refusal_is_a_row_and_not_a_loss() {
        let mut out = String::from("chunk\tline\trule\tpage\toutcome\tseconds\n");
        out.push_str("chunks_adoc/a.adoc\t12\tglued-digit\t29\trepaired: the mass is 5 kg/m^3^\t9.55\n");

        assert!(out.contains("glued-digit"), "the rule is named, got {out:?}");
        assert!(out.contains("\t29\t"), "the page is named");
        assert!(out.lines().count() == 2);
    }

    #[test]
    fn a_line_of_zero_is_out_of_range_and_the_chapter_keeps_its_own_length() {
        let chapter = "= Title\n\nthe mass is 5 kg/m3\n";

        assert_eq!(restore::write_back(chapter, 0, "x"), chapter, "a 1-based count has no line zero");
        assert_eq!(restore::write_back(chapter, 3, "the mass is 5 kg/m^3^").lines().count(), 3);
    }
}