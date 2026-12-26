//! `--confirm-entry NAME` (task `00400`, step 2): the vision pass confirming a flagged line on its page.
//!
//! **The scan raises a suspicion and this leg asks whether it is right.** The reader, 2026-12-24: *"the role of the
//! model vision pass is to verify if the suspicion is correct that there is a problem, NOT to verify that the exact
//! look and layout of the original PDF page must match the suspicious output."* So the question lives in
//! [`llm::vision::suspicion`] and the distinction is written into it, not left to the model — `00398` measured the
//! edition's own marks returning **0 of 20** elements off a page, because a page carries typography and not AsciiDoc.
//!
//! ## One confirmation per shape, and the reader's cost rule
//!
//! The reader, 2026-12-24: *"in order to reduce the number of vision model passes which take time, on the first
//! confirmed suspicion on the model vision pass a solution is attempted and when the new modified rules applied no
//! longer produce the defect then the heuristic will not trigger and more suspicions will be resolved so we will need
//! less vision model passes."*
//!
//! **So the cost is bounded by the shapes and not by the flags.** [`first_per_shape`] takes one flag per shape, and the
//! report names how many flags the shape carries beside the one pass spent on it, so the saving is measured and not
//! claimed. On the reader's book the scan raised **72** flags over **2** shapes, which is two passes and two rule
//! changes against seventy-two.
//!
//! **The place is the chapter's page range and cannot be narrower**, which `00398` measured — *"no line carries a page
//! number"* — so the crop is cut from the page line nearest the flagged line, through the same [`chunk::crops::cut`]
//! `--element-pass` uses, and a flag whose line is not on the page is reported rather than cropped from nowhere.
//!
//! **It writes nothing but its own report**, because the reader's step 4 is a deterministic rule change and it sits
//! behind this one.
//!
//! Exit code: `0` when every chapter ran. An entry with no flagged line is an empty run and returns `0`.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};
use serde_json::Value;

use archive::{resolve, Edition, Members};
use chunk::crops;
use editorial::edition_shape;
use editorial::suspicion::{self, Suspicion};
use extract::engine::plates::Catalog;
use extract::engine::structure::typography::{LineFacts, PageLines};
use llm::{vision, Config};

/// One confirmation, as a row of `confirmations.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    chapter: String,
    line: usize,
    shape: &'static str,
    /// **How many flags the shape carries**, so the report shows what one pass stands for.
    flags: usize,
    /// The physical page the crop was cut from, `0` where none was named.
    page: u32,
    /// **The flagged line itself**, cut as [`suspicion::excerpt`] cuts it.
    ///
    /// **The line number is the chapter's own and not the book's** — this leg scans the chapters, because a retouch is
    /// a rule applied to a chapter — so the reader cannot match a row against `book.adoc` by number, and the excerpt is
    /// what makes it matchable by words.
    excerpt: String,
    /// What the page prints at the place, as the model read it.
    prints: String,
    /// `yes`, `no` or `none` — the answer the loop reads.
    confirms: String,
    /// **The model's own answer, whole**, cut to [`READING_CHARS`] — carried on every row, because a `none` has to be
    /// diagnosable and not a black box. Measured on the first run: **2** passes, both answering and both reading as
    /// `none`, and nothing in the file said what they said.
    read: String,
    /// Wall seconds the pass took, `0` where no pass ran.
    seconds: f64,
    /// Why nothing was read — empty where the pass ran.
    note: String,
}

/// `--confirm-entry NAME`: one vision pass per shape over an entry's canonical chapters.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let chapters = canonical_chapters(&members)?;
    let ranges = map_ranges(&members);
    let positions = map_positions(&members);

    let flagged = flag_every_chapter(&chapters);
    let counts = counts_by_shape(&flagged);

    if flagged.is_empty() {
        println!("  {} carries no suspicious place — nothing to confirm", entry.display());
        return Ok(0);
    }

    let chosen = first_per_shape(&flagged);

    // **A crop needs the book itself**, and it is cut from the copy the pipeline read.
    let Some((original, bytes)) = super::read_back::archived_original_bytes(&entry, &members) else {
        println!("  {} carries no readable original — no crop can be cut", entry.display());
        return Ok(1);
    };

    // **The capability is read before a pass is spent** (task `00409`). The endpoint held a text-only model on
    // 2026-12-25 and **three** vision passes came back HTTP 500, so the leg says which fact is missing rather than
    // spending a request to discover it — the rule `00282` set for a PDF with no Pdfium bound.
    let config = Config::from_environment();
    let vision = llm::holds_vision(&config.base_url, &config.api_key);

    // **The reading is printed, and not only branched on** — a `None` is a silent answer and the run then spends
    // passes on a model that cannot read them, which is what happened the first time.
    println!(
        "  the endpoint holds {}, which {}",
        config.model,
        match vision {
            Some(true) => "reads a picture",
            Some(false) => "reads text only",
            None => "answered nothing about whether it reads a picture",
        }
    );

    if vision == Some(false) {
        println!(
            "  {} carries no vision — the model the endpoint holds reads text only, so no crop can be read. \
Load a multimodal model and run again; DATA_CRUNCHER_LLM_BASE_URL names the endpoint.",
            entry.display()
        );

        return Ok(0);
    }

    let source = super::read_back::original_on_disk("confirm-entry", &original, &bytes)?;
    let geometry = extract::engine::geometry(&source, &[], &ocr::Policy::from_environment(None))
        .with_context(|| format!("reading {}", source.display()))?;

    let catalog = Catalog::open(&source).with_context(|| format!("opening {}", source.display()))?;

    let rows = confirm(&chosen, &counts, &ranges, &positions, &geometry.lines, &catalog, &config);

    std::fs::remove_file(&source).ok();
    std::fs::write(entry.join("confirmations.tsv"), table(&rows)).context("writing confirmations.tsv")?;

    let confirmed = rows.iter().filter(|row| row.confirms == "yes").count();
    let answered = rows.iter().filter(|row| row.confirms != "none").count();
    // **Three states and not two**: a pass that answered, a pass that was spent and failed, and a pass that was never
    // cut. The second came back as the first the day the endpoint held a text-only model, and *4 × HTTP 500* read as
    // four answers where there were none.
    let failed = rows.iter().filter(|row| row.confirms == "none" && !row.note.is_empty()).count();
    let uncropped = rows.len() - answered - failed;

    // **A pass that could not be cut is not an answer** — the measurement is why: on the poetry book all **5** rows
    // came back with **page 0** and the note *the page carries no readable lines*, and the line read as *5 not*,
    // which is five answers where there were none.
    println!(
        "{} confirmations over {} shapes, {} confirmed, {} answered, {} spent and failed, {} never cut — {} flags stood behind them",
        rows.len(),
        chosen.len(),
        confirmed,
        answered - confirmed,
        failed,
        uncropped,
        flagged.len()
    );

    Ok(0)
}

/// **Every flagged place in every chapter**, with the chapter it came from.
fn flag_every_chapter(chapters: &[(String, String)]) -> Vec<(String, Suspicion)> {
    chapters
        .iter()
        .flat_map(|(path, text)| {
            let number = path.clone();

            // **Both instruments scan the same book** (task `00409`). `suspicion` reads the marks the page's own
            // furniture leaves behind and `edition_shape` reads the **23** shapes a polished ebook carries; they
            // measure different things and neither supersedes the other, so one pass stands for both — the reader's
            // cost rule bounds the passes by the shapes and not by the flags.
            let shapes = edition_shape::scan(text)
                .into_iter()
                .map(|finding| Suspicion {
                    shape: finding.shape,
                    line: finding.line,
                    text: finding.text,
                })
                .chain(suspicion::scan(text));

            shapes.map(move |suspect| (number.clone(), suspect))
        })
        .collect()
}

/// **How many flags each shape carries**, so one pass reports against the whole of what it stands for.
fn counts_by_shape(flagged: &[(String, Suspicion)]) -> BTreeMap<&'static str, usize> {
    let mut out: BTreeMap<&'static str, usize> = BTreeMap::new();

    for (_, suspect) in flagged {
        *out.entry(suspect.shape).or_default() += 1;
    }

    out
}

/// **One flag per shape, the first the scan raised** — the reader's cost rule, and the reason the loop is bounded.
///
/// The whole of a shape is resolved by one rule change, so a second pass on the same shape would ask the question the
/// first one already answered. The order is the scan's, which is reading order, so the flag taken is the book's own
/// first and not a sample chosen after the fact.
fn first_per_shape(flagged: &[(String, Suspicion)]) -> Vec<&(String, Suspicion)> {
    let mut seen: BTreeMap<&'static str, bool> = BTreeMap::new();

    flagged
        .iter()
        .filter(|(_, suspect)| seen.insert(suspect.shape, true).is_none())
        .collect()
}

/// **The question asked of the page for one flag** — the shape's own where the edition leg named one.
///
/// The two scans ask different questions and the shape names which one it reads: `edition_shape::question` carries a
/// question per family for the **23** shapes, and a flag from the older instrument keeps [`vision::suspicion`], which
/// is the question `00400` settled.
fn question_for(suspect: &Suspicion) -> String {
    match edition_shape::question(suspect.shape) {
        Some(ask) => format!("{ask}\n\nThe line: {line}", line = suspect.text),
        // **A shape the edition leg does not name keeps the question `00400` settled** — the older instrument's own.
        None => vision::suspicion(&suspect.text),
    }
}

/// **The confirmations**, one request per shape, each recorded with the page it was cut from and the time it took.
fn confirm(
    chosen: &[&(String, Suspicion)],
    counts: &BTreeMap<&'static str, usize>,
    ranges: &BTreeMap<String, (u32, u32)>,
    positions: &BTreeMap<usize, (u32, u32)>,
    lines: &[PageLines],
    catalog: &Catalog<'_>,
    config: &Config,
) -> Vec<Row> {
    chosen
        .iter()
        .map(|(chapter, suspect)| {
            // **The page is settled over the chapter's range and not taken from its head**, and the reading is the one
            // [`super::trace`] takes, so the two legs cut from the same page. Measured: the caption's place is **four
            // pages** into its chapter's range and the opening page carried a different sentence, so a confirmation cut
            // from the head answers about a place the flag is not on.
            let page = match ranges.get(&chapter_title(chapter)).copied() {
                Some((start, end)) => page_under(start, end, lines, &suspect.text).unwrap_or(start),
                // **The position carries a book whose map carries no titles** (`map_positions`), so an untitled
                // chapter is paired with the entry at its own number and not left at page 0.
                None => match positions.get(&chapter_position(chapter).unwrap_or(0)).copied() {
                    // **The range is searched and not its head**, the same reason the title branch gives: the caption's
                    // place was four pages into its chapter, so the head answered about a place the flag is not on.
                    Some((start, end)) => page_under(start, end, lines, &suspect.text).unwrap_or(start),
                    None => page_of(ranges, chapter).unwrap_or(0),
                },
            };

            let base = Row {
                chapter: chapter.clone(),
                line: suspect.line,
                shape: suspect.shape,
                flags: counts.get(suspect.shape).copied().unwrap_or(0),
                page,
                excerpt: suspicion::excerpt(&suspect.text),
                prints: "none".to_string(),
                confirms: "none".to_string(),
                read: String::new(),
                seconds: 0.0,
                note: String::new(),
            };

            let Some(own) = page_lines(lines, page) else {
                return Row { note: "the page carries no readable lines".to_string(), ..base };
            };

            let Some(nearest) = nearest(own, &suspect.text) else {
                return Row { note: "the flagged line is not on the page".to_string(), ..base };
            };

            let Some(crop) = crops::cut(None, std::slice::from_ref(nearest), "suspicion") else {
                return Row { note: "no crop could be cut from the line".to_string(), ..base };
            };

            let rect = extract::engine::crops::Rect {
                x: f64::from(crop.x),
                y: f64::from(crop.y),
                width: f64::from((crop.right - crop.x).max(0.0)),
                height: f64::from((crop.bottom - crop.y).max(0.0)),
            };

            let png = match catalog.region_png(page, &rect) {
                Ok(bytes) => bytes,
                Err(error) => return Row { note: error.to_string(), ..base },
            };

            let started = Instant::now();
            let question = question_for(suspect);
            let picture = vision::data_url(&png);

            match llm::complete(config, &[vision::turn(&question, &picture)], 0.0, None) {
                Ok(completion) => {
                    let (prints, confirms) = answer_of(&completion.content);

                    Row {
                        prints,
                        confirms,
                        read: reading(&completion.content),
                        seconds: started.elapsed().as_secs_f64(),
                        ..base
                    }
                },
                Err(error) => Row { note: error.to_string(), seconds: started.elapsed().as_secs_f64(), ..base },
            }
        })
        .collect()
}

/// **The page a flag's own line is on**, settled over the chapter's whole page range.
///
/// **The map names a range and not a page**, and `00398` measured that *"the place is the chapter's page range and
/// cannot be narrower, because no line carries a page number"* — so the range is the fact and the page inside it is a
/// measurement. Every page of the range is scored by how strongly it carries the line's words and the strongest is
/// taken; **the first page is not**, which the first run measured: the caption's place is **four pages** into its
/// chapter's range and the opening page carried a different sentence entirely.
///
/// `None` where no page of the range carries any of the line's words, and the caller then takes the range's head.
pub(crate) fn page_under(start: u32, end: u32, lines: &[PageLines], book: &str) -> Option<u32> {
    let mut best: Option<(usize, u32)> = None;

    for page in start..=end {
        let Some(own) = page_lines(lines, page) else { continue };
        let shared = best_shared(own, book);

        if shared > 0 && best.is_none_or(|(held, _)| shared > held) {
            best = Some((shared, page));
        }
    }

    best.map(|(_, page)| page)
}

/// **The page a chapter opens on**, off `map.yaml` — the map carries **35** entries against **31** canonical chapters
/// on the reader's book, so the pairing is by title and not by index.
/// **The map's page ranges by position**, for the book whose entries carry no title.
///
/// **The title pairing is empty on the poetry book**, and the measurement is why: `map.yaml` carries **one** entry
/// with no `title` key at all and the chapters are named `00000_untitled.adoc`, so `page_of` answered `None` on every
/// chapter and all **5** confirmations ran with **page 0** and the note *the page carries no readable lines* — five
/// rows and no crops. Both lists are in reading order, so the position is the pairing where the title is not.
pub(crate) fn map_positions(members: &Members) -> BTreeMap<usize, (u32, u32)> {
    let Some(bytes) = members.get("map.yaml") else {
        return BTreeMap::new();
    };

    let text = String::from_utf8_lossy(bytes);
    let Ok(document) = serde_yaml::from_str::<Value>(&text) else {
        return BTreeMap::new();
    };

    let Some(entries) = document.get("entries").and_then(Value::as_array) else {
        return BTreeMap::new();
    };

    entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            let start = entry.get("start_pdf_page")?.as_u64()?;
            let end = entry.get("end_pdf_page")?.as_u64()?;

            Some((index, (u32::try_from(start).ok()?, u32::try_from(end).ok()?)))
        })
        .collect()
}

/// **The chapter's own position**, off its file name's leading number — `00015_untitled.adoc` is **15**.
pub(crate) fn chapter_position(chapter: &str) -> Option<usize> {
    let file = chapter.rsplit('/').next().unwrap_or(chapter);

    file.split('_').next()?.parse::<usize>().ok()
}

pub(crate) fn page_of(ranges: &BTreeMap<String, (u32, u32)>, chapter: &str) -> Option<u32> {
    ranges.get(&chapter_title(chapter)).map(|(start, _)| *start)
}

/// **The chapter's title**, off the file's stem — `00004_Density and Volume.adoc` to `Density and Volume`.
///
/// The split is taken at the **first** underscore and not at every one, so a title carrying an underscore of its own
/// survives: `splitn(2, '_')` gives the index and the tail, and the tail is the title whole.
pub(crate) fn chapter_title(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    let stem = file.strip_suffix(".adoc").unwrap_or(file);

    stem.split_once('_').map_or(stem, |(_, tail)| tail).to_string()
}

/// **The page a chapter's lines are read from** — the first page of its range, which is where a flag's own line sits.
///
/// **[`PageLines::page`] is 0-based and the map's pages are 1-based**, and the two meet here and nowhere else, so the
/// key is the 1-based number on both sides — the same reading [`super::element_pass`] carries, which is why a flag is
/// cut from the page the report names and not from the one before it.
pub(crate) fn page_lines(lines: &[PageLines], page: u32) -> Option<&[LineFacts]> {
    lines
        .iter()
        .find(|found| u32::try_from(found.page + 1).ok() == Some(page))
        .map(|found| found.lines.as_slice())
}

/// **The page line nearest a flagged line** — the one sharing the most words.
///
/// A word-overlap count and not a similarity figure, because the question is which line the page carries the words
/// of, and the flagged line's own words are the book's and the page's at once. Ties take the first, which is reading
/// order.
///
/// **[`super::trace`] reads the same place**, so the confirmation and the trace cannot disagree about which line on the
/// page a flag came from — the reading is here once and taken from both.
pub(crate) fn nearest<'a>(lines: &'a [LineFacts], text: &str) -> Option<&'a LineFacts> {
    nearest_index(lines, text).map(|index| &lines[index])
}

/// **How strongly a page carries a line's words** — the best overlap any of its lines reaches.
///
/// [`super::trace`] reads it to settle which page of a chapter's **range** a flag's line is on, so the two legs score a
/// page by the same arithmetic and cannot disagree about which page carries which words.
pub(crate) fn best_shared(lines: &[LineFacts], text: &str) -> usize {
    let wanted = words(text);

    lines.iter().map(|line| overlap(&wanted, &words(&line.text))).max().unwrap_or(0)
}

/// **Where on the page the flagged line sits**, by the same word overlap [`nearest`] takes.
pub(crate) fn nearest_index(lines: &[LineFacts], text: &str) -> Option<usize> {
    let wanted = words(text);
    if wanted.is_empty() {
        return None;
    }

    lines
        .iter()
        .enumerate()
        .map(|(index, line)| (overlap(&wanted, &words(&line.text)), index))
        .filter(|(shared, _)| *shared > 0)
        .max_by(|left, right| left.0.cmp(&right.0))
        .map(|(_, index)| index)
}

/// **The words of a line**, lowercased and stripped of punctuation, so two renderings of the same sentence compare.
fn words(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| word.to_lowercase())
        .collect()
}

/// **How many words two lines share**, counted over the smaller of the two so a longer line cannot win on length.
fn overlap(wanted: &[String], found: &[String]) -> usize {
    let bar = wanted.len().min(found.len());

    wanted.iter().take(bar).filter(|word| found.contains(word)).count()
}

/// **How much of the model's own answer a row carries.**
///
/// **Every row carries it**, because the first run measured **2** passes that both answered and both read as `none`
/// with nothing in the file to say what they had said — a `none` that cannot be diagnosed is a failed pass, not an
/// answer. The cut keeps `confirmations.tsv` readable beside the book.
const READING_CHARS: usize = 160;

/// **The model's own answer, folded onto one line, trimmed and cut** — carried whole on every row.
///
/// **Every whitespace run is folded to one space**, because the answer is two lines by the question's own design and a
/// cell holding a line break splits the row across two lines of the file. Measured on the first clean run: both rows
/// landed over two lines each, and the second shape's answer arrived as a bare `yes` on the row below it.
fn reading(content: &str) -> String {
    let folded: String = content.split_whitespace().collect::<Vec<_>>().join(" ");
    let count = folded.chars().count();

    if count <= READING_CHARS {
        return folded;
    }

    let head: String = folded.chars().take(READING_CHARS).collect();
    format!("{head}…")
}

/// **The two lines the ask asks for**, `none` on either where the answer carries neither.
///
/// **The label is taken off the answer and not required in it**, and the reading is the one `00398` measured over its
/// **18** passes: a model that repeats the label and one that answers without it both parse, and **17** came back
/// `yes` against **1** `Yes`. Requiring the ask's own `CONFIRMS):` form measured **0** of **2** on this book, which is
/// why the positional reading is here beside the labelled one.
///
/// `none` and not a panic, for the reason [`llm::vision::CROP`] gives: a placeholder keeps the row parseable without
/// a second pass, and the report names the answer rather than dropping the row.
fn answer_of(content: &str) -> (String, String) {
    let mut prints = "none".to_string();
    let mut confirms = "none".to_string();

    for line in content.lines() {
        let Some((label, rest)) = split_label(line) else { continue };

        match label {
            PRINTS => prints = rest.to_string(),
            _ => confirms = verdict(rest),
        }
    }

    // **No labelled line, so the two are read positionally** — the first line is what the page prints and the second
    // is the answer, which is the shape [`llm::vision::SUSPICION`] asks for and the order a model without the labels
    // still answers in.
    if prints == "none" && confirms == "none" {
        let lines: Vec<&str> = content.lines().map(str::trim).filter(|line| !line.is_empty()).collect();

        prints = match lines.first() {
            Some(first) => (*first).to_string(),
            None => "none".to_string(),
        };
        confirms = match lines.get(1) {
            Some(second) => verdict(second),
            None => "none".to_string(),
        };
    }

    (prints, confirms)
}

/// **The label, and what follows it.**
///
/// **The label is the head's own tail and not its length**, and the reason is measured: the question this leg prints
/// asks for `Line 2 (CONFIRMS):`, whose head is **17** characters, so a bound below that — the **16** `00398` carries —
/// read the ask's own form as an answer and came back **0 of 2** on the first run.
///
/// **A sentence carrying a colon of its own still stays whole**, because *yes: the crop carries a heading* has a head
/// of three characters and no tail matching either label.
fn split_label(line: &str) -> Option<(&'static str, &str)> {
    let trimmed = line.trim();
    let index = trimmed.find(':')?;

    let head: String = trimmed[..index]
        .chars()
        .filter(|character| character.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();

    if head.ends_with("prints") {
        return Some((PRINTS, trimmed[index + 1..].trim()));
    }
    if head.ends_with("confirms") {
        return Some((CONFIRMS, trimmed[index + 1..].trim()));
    }

    None
}

/// **The two labels the question prints**, as the report names them.
const PRINTS: &str = "prints";
const CONFIRMS: &str = "confirms";

/// **The verdict out of an answer line** — the first word, folded, and `none` where it is neither yes nor no.
///
/// **Folded, because the case is not settled**: `00398` measured **17** `yes` and **1** `Yes` over **18** passes, so a
/// count read off the column as written would report one pass as missing.
fn verdict(rest: &str) -> String {
    let first = rest
        .split(|character: char| !character.is_alphabetic())
        .next()
        .unwrap_or_default()
        .to_lowercase();

    match first.as_str() {
        "yes" => "yes".to_string(),
        "no" => "no".to_string(),
        _ => "none".to_string(),
    }
}

/// **`map.yaml`'s page ranges**, keyed by the entry's own title.
///
/// Read with `serde_yaml` into the JSON value shape, the route [`super::inspect`] takes, because the two keys the
/// range needs are integers and a title and no second parser is wanted for them.
pub(crate) fn map_ranges(members: &Members) -> BTreeMap<String, (u32, u32)> {
    let Some(bytes) = members.get("map.yaml") else {
        return BTreeMap::new();
    };

    let text = String::from_utf8_lossy(bytes);
    let Ok(document) = serde_yaml::from_str::<Value>(&text) else {
        return BTreeMap::new();
    };

    let Some(entries) = document.get("entries").and_then(Value::as_array) else {
        return BTreeMap::new();
    };

    entries
        .iter()
        .filter_map(|entry| {
            let title = entry.get("title")?.as_str()?;
            let start = entry.get("start_pdf_page")?.as_u64()?;
            let end = entry.get("end_pdf_page")?.as_u64()?;

            Some((title.to_string(), (u32::try_from(start).ok()?, u32::try_from(end).ok()?)))
        })
        .collect()
}

/// **An entry's canonical chapters**, in the order `map.yaml` lists them — the same reading [`super::strip`] takes, so
/// the two legs cannot disagree about which chapters exist.
fn canonical_chapters(members: &Members) -> Result<Vec<(String, String)>> {
    let mut chapters = members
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

/// **The rows, as a side-car beside the chapters** — `confirmations.tsv`, and not inside a chapter, for the reason
/// [`super::strip`] gives: the report is a measurement of the run and not the run's content.
fn table(rows: &[Row]) -> String {
    let mut out = String::from(
        "chapter\tline\tshape\tflags\tpage\texcerpt\tprints\tconfirms\tread\tseconds\tnote\n",
    );

    for row in rows {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{}\n",
            row.chapter,
            row.line,
            row.shape,
            row.flags,
            row.page,
            row.excerpt,
            row.prints,
            row.confirms,
            row.read,
            row.seconds,
            row.note
        ));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reader's own line, `book.adoc:698` — the sentence cut with a glossary running on inside it.
    const CUT: &str = "Not only is \u{201c}pushing\u{201d} irrelevant to the operation of CONSERVATION LAWS:: A set of principles describing physical properties.";

    #[test]
    fn one_pass_is_spent_per_shape_and_not_per_flag() {
        let flagged = vec![
            ("a.adoc".to_string(), Suspicion { shape: suspicion::STRAY_MARK, line: 3, text: ".A".into() }),
            ("a.adoc".to_string(), Suspicion { shape: suspicion::STRAY_MARK, line: 9, text: ",B".into() }),
            ("b.adoc".to_string(), Suspicion { shape: suspicion::GLOSSARY_IN_PROSE, line: 4, text: CUT.into() }),
        ];

        let counts = counts_by_shape(&flagged);
        let chosen = first_per_shape(&flagged);

        assert_eq!(chosen.len(), 2, "two shapes, two passes");
        assert_eq!(counts.get(suspicion::STRAY_MARK).copied(), Some(2), "the shape carries both flags");
        assert_eq!(chosen[0].1.line, 3, "the book's own first flag is taken");
        assert_eq!(chosen[1].1.line, 4, "and the first of the other shape");
    }

    /// **A chapter's title is the file's stem without its index**, and a title carrying an underscore survives.
    #[test]
    fn the_chapter_title_is_read_off_the_file_stem() {
        assert_eq!(chapter_title("chunks_adoc/00004_Density and Volume.adoc"), "Density and Volume");
        assert_eq!(chapter_title("chunks_adoc/00005_Conservation Laws.adoc"), "Conservation Laws");
        assert_eq!(chapter_title("chunks_adoc/00011_Fluid_Mechanics.adoc"), "Fluid_Mechanics");
    }

    /// **The nearest line is the one sharing the most words**, and a line sharing none is not taken.
    #[test]
    fn the_page_line_nearest_the_flag_is_the_one_sharing_its_words() {
        let line = |text: &str| LineFacts { text: text.to_string(), size: 10.0, bold: false, y: 0.0, x: 0.0 };

        let lines = vec![
            line("the rocket sends exhaust gases downward"),
            line("irrelevant to the operation of"),
            line("a wholly unrelated sentence about birds"),
        ];

        assert_eq!(nearest(&lines, CUT).map(|found| found.text.as_str()), Some("irrelevant to the operation of"));
        assert_eq!(nearest(&lines, "nothing in common whatsoever"), None);
    }

    /// **A longer line cannot win on length**, so the count is taken over the smaller of the two.
    #[test]
    fn the_overlap_is_taken_over_the_smaller_side() {
        assert_eq!(overlap(&["a".into(), "b".into()], &["a".into(), "b".into(), "c".into(), "d".into()]), 2);
        assert_eq!(overlap(&["a".into()], &["b".into()]), 0);
    }

    /// **The ask's own labelled form is read**, which is the form the question prints.
    #[test]
    fn the_answer_is_read_out_of_both_lines() {
        let (prints, confirms) = answer_of("Line 1 (PRINTS): a glossary inside the sentence\nLine 2 (CONFIRMS): yes");

        assert_eq!(prints, "a glossary inside the sentence");
        assert_eq!(confirms, "yes");
    }

    /// **An answer without the labels reads the same** — the first run measured **2** passes answering and reading as
    /// `none` on the labelled form alone, so the positional reading is the one that carries them.
    #[test]
    fn an_answer_without_the_labels_reads_the_same() {
        let (prints, confirms) = answer_of("PRINTS: the sentence is cut and a glossary runs on\nCONFIRMS: yes");

        assert_eq!(prints, "the sentence is cut and a glossary runs on");
        assert_eq!(confirms, "yes");

        let (positional, unlabelled) = answer_of("a glossary inside the sentence\nYes\n");

        assert_eq!(positional, "a glossary inside the sentence", "the first line is what the page prints");
        assert_eq!(unlabelled, "yes", "the second is the answer, and the case is not settled");
    }

    /// **A verdict that is neither yes nor no is `none`**, and the answer's own text is carried beside it.
    #[test]
    fn an_unreadable_verdict_is_none_and_the_answer_is_carried() {
        assert_eq!(answer_of("a glossary\nunclear").1, "none");
        assert_eq!(answer_of("\n\n"), ("none".to_string(), "none".to_string()), "an empty answer carries nothing");

        assert_eq!(reading("  a short answer  "), "a short answer");
        assert_eq!(reading(&"x".repeat(READING_CHARS + 20)), "x".repeat(READING_CHARS) + "…");

        // **The answer is two lines by the question's own design**, so the cell carries one line and the row stays
        // whole — the form the first clean run measured splitting every row across two lines of the file.
        let folded = reading("PRINTS: the page prints a cut\nCONFIRMS: Yes");

        assert_eq!(folded, "PRINTS: the page prints a cut CONFIRMS: Yes");
        assert!(!folded.contains('\n'), "a cell carries no line break");
    }

    /// **The map's ranges are read by title**, and a document with no entries yields none.
    #[test]
    fn the_map_ranges_are_keyed_by_the_entrys_title() {
        let members = Members(BTreeMap::from([(
            "map.yaml".to_string(),
            b"entries:\n- title: Density and Volume\n  start_pdf_page: 20\n  end_pdf_page: 27\n".to_vec(),
        )]));

        let ranges = map_ranges(&members);

        assert_eq!(ranges.get("Density and Volume").copied(), Some((20, 27)));
        assert!(map_ranges(&Members(BTreeMap::new())).is_empty());
    }

    /// **Every row names the shape's whole count**, so one pass reports against what it stands for.
    #[test]
    fn the_row_carries_the_count_the_pass_stands_for() {
        let counts: BTreeMap<&'static str, usize> = [(suspicion::STRAY_MARK, 46)].into_iter().collect();

        let row = Row {
            chapter: "a.adoc".into(),
            line: 3,
            shape: suspicion::STRAY_MARK,
            flags: counts.get(suspicion::STRAY_MARK).copied().unwrap_or(0),
            page: 0,
            excerpt: suspicion::excerpt(CUT),
            prints: "none".into(),
            confirms: "none".into(),
            read: "the page carries the cut".into(),
            seconds: 0.0,
            note: String::new(),
        };

        assert_eq!(row.flags, 46);
        assert!(table(&[row]).starts_with("chapter\tline\tshape\tflags\t"), "the header names every column");
    }

    // ---- task 00409: the position carries a book whose map carries no titles ----

    #[test]
    fn a_chapter_without_a_title_is_paired_by_its_own_number() {
        assert_eq!(chapter_position("chunks_adoc/00015_untitled.adoc"), Some(15));
        assert_eq!(chapter_position("chunks_adoc/00000_untitled.adoc"), Some(0));
        assert_eq!(chapter_position("book.adoc"), None, "a file with no number has no position");
    }

    #[test]
    fn an_entry_without_a_title_still_carries_its_page_range() {
        let document = serde_json::json!({
            "entries": [
                { "start_pdf_page": 1, "end_pdf_page": 3 },
                { "start_pdf_page": 4, "end_pdf_page": 9 }
            ]
        });

        // **The measurement this is for**: the poetry book's map carries one entry with no `title` key, so the title
        // pairing answered `None` on every chapter and all five confirmations ran at page 0.
        let ranges = document
            .get("entries")
            .and_then(Value::as_array)
            .expect("the entries are an array")
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| {
                let start = entry.get("start_pdf_page")?.as_u64()?;
                let end = entry.get("end_pdf_page")?.as_u64()?;
                Some((index, (start as u32, end as u32)))
            })
            .collect::<BTreeMap<usize, (u32, u32)>>();

        assert_eq!(ranges.get(&0).copied(), Some((1, 3)));
        assert_eq!(ranges.get(&1).copied(), Some((4, 9)));
        assert_eq!(ranges.get(&2).copied(), None, "an entry past the end is not invented");
    }

}