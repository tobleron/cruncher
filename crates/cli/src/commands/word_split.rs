//! `--word-splits` (task `00403`, step 4): the batched pass over the pairs the cut left open.
//!
//! **The cut scores and this leg asks.** The reader, 2026-12-24, on the order: *"First you need a score of confidence
//! if that is 2 words or 1 word, then you check spelling, then you check sentence symantic sense … use the model
//! cropped region question as a last resort."* So the pairs arrive from the cut already ranked, and only the ones the
//! page and the dictionaries could not settle are asked. Measured on *Science of Everyday Things*, Volume 2: **331**
//! pairs scored, **10** one word, **153** two words and **4** left open.
//!
//! ## The question is the reader's and not the pipeline's
//!
//! *"when you ask the model for the cropped region of the PDF you do not ask if the word is whole or not, you ask if
//! it is cut because of a column or because they are two words."* [`llm::vision::SPLIT`] carries that instruction, and
//! the measurement behind it is why the page answers at all: the dictionaries carry the fused form for **57** pairs on
//! this book and the book prints it for **33**, and `high + school` and `quick + er` carry the **same signature** in
//! every list — so no list can say which of them is right. `quicker` is not an Oxford headword at all, it is an
//! inflection of `quick`.
//!
//! ## One pass and not one per pair
//!
//! The reader's decision, 2026-12-24: *"One batched pass after the cut, not pair by pair while the cut runs."* The
//! reading is the cost and not the answer — [`llm::vision::READING`] measures **24.6 s** per call — so every pair's
//! picture travels in one [`llm::Message::parts`] turn and the answer is one reply.
//!
//! ## The picture is two pages stacked and labelled
//!
//! *"Both pages cropped then tile vertically first page crop then below it second page crop then combined in one image
//! send to the model, but make sure you write first page and second page in small text on these crops so the model has
//! some context of what that is."* [`extract::engine::tiles`] cuts each region at the reading calibration, labels each
//! strip and stacks them; the break falls between two pages and one photograph of either shows only one side of it.
//!
//! **The answers are written into the edition**, because the reader's report is about the finished book and not about
//! the pass: *"I see this on 24.14 / er temperature readings"* — the edition printed `much quick er` where the book
//! prints `much quicker`. A pair the page answers as **two words** writes nothing, because the edition already carries
//! those two apart; only a **cut** is written, at a word boundary and with the head's own case carried onto the fused
//! form.
//!
//! Exit code: `0` when every pair ran. An entry whose cut left nothing open is an empty run and returns `0`.

use std::path::Path;

use anyhow::{Context, Result};
use serde_json::Value;

use archive::{resolve, Members};
use chunk::wording;
use extract::engine::plates::{Catalog, Edge};
use extract::engine::tiles;
use llm::{vision, Config, Message, Part};

/// **How much of a page a band takes**, in share of its height — the break falls at the edge, and a quarter of the
/// page is the room a running head, a folio and the first lines of the body occupy before the sentence the break
/// splits. Measured, not tuned: **331** breaks are scored and **4** are asked, so the band is wide enough to carry the
/// place and not so wide that the crop stops being the lever `00367` measured.
const BAND_SHARE: f32 = 0.25;

/// One pair the cut left open, as `word-splits.json` carries it.
#[derive(Debug, Clone, PartialEq)]
struct Pair {
    /// The page the second half prints on.
    page: u32,
    /// The page the first half prints on, the one before it.
    before: u32,
    head: String,
    tail: String,
    fused: String,
    /// Whether the tail is a derivational suffix — the fact that makes the pair look like one word split.
    suffix: bool,
    /// Whether the tail is a word the book prints on its own.
    tail_prints: bool,
}

/// `--word-splits`: one batched pass over an entry's open pairs.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let path = wording::splits_path();
    let pairs = read_pairs(&path).with_context(|| format!("reading {}", path.display()))?;

    if pairs.is_empty() {
        println!("  the cut left no pair open — nothing to ask");
        return Ok(0);
    }

    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    // **A crop needs the book itself**, and it is cut from the copy the pipeline read.
    let Some((original, bytes)) = super::read_back::archived_original_bytes(&entry, &members) else {
        println!("  {} carries no readable original — no crop can be cut", entry.display());
        return Ok(1);
    };

    let source = super::read_back::original_on_disk("word-splits", &original, &bytes)?;
    let catalog = Catalog::open(&source).with_context(|| format!("opening {}", source.display()))?;
    let config = Config::from_environment();
    let font = tiles::font();

    let ask = ask_every(&pairs, &catalog, &config, font.as_ref());

    std::fs::remove_file(&source).ok();

    // **The page's answer is written into the edition**, because the reader's report is about the finished book:
    // *"I see this on 24.14 / er temperature readings"* — the edition prints `much quick er` and the book prints
    // `much quicker`. A two-word answer writes nothing, because the edition already carries those two apart.
    let fused = apply(&entry, &members, &pairs, &ask.0)?;

    report(&pairs, &ask.0, &ask.1, fused);

    Ok(0)
}

/// **The pairs whose answer is written into the edition.**
///
/// **Only a cut the cut itself marked as a word ending** (the reader, 2026-12-24). The measurement is the run's own:
/// the page read `in certain` as one word and the write fused it in **5** places across **4** chapters, because
/// `in certain` is a common phrase — *in certain cases* — and the break across a page looked like a cut. The two pairs
/// the cut marked as a word ending, `reel + ing` and `quick + er`, are the two the page read right; the two it did not
/// mark are the two the book prints apart. **A half that is empty is not a pair** either, because `read_pairs`
/// defaults a missing field to the empty string and an empty half matches at the start of every chapter.
fn chosen<'a>(pairs: &'a [Pair], answers: &[Answer]) -> Vec<&'a Pair> {
    pairs
        .iter()
        .zip(answers.iter())
        .filter(|(_, answer)| matches!(answer, Answer::Cut))
        .map(|(pair, _)| pair)
        .filter(|pair| pair.suffix && !pair.head.is_empty() && !pair.tail.is_empty() && !pair.fused.is_empty())
        .collect()
}

/// **The pairs the page answered as one word, written into the edition**, and the number of chapters changed.
///
/// **The two words are replaced at a word boundary and not anywhere in a line**, because `quick er` inside `xquick
/// ery` is not the pair. The head's case is carried onto the fused form, so a sentence-opening pair keeps its capital.
fn apply(entry: &Path, members: &Members, pairs: &[Pair], answers: &[Answer]) -> Result<usize> {
    let wanted = chosen(pairs, answers);

    if wanted.is_empty() {
        return Ok(0);
    }

    let mut changed = 0usize;

    for (path, chapter) in super::check::canonical_chapters(members)? {
        let mut repaired = chapter;
        let mut hits = 0usize;

        for pair in &wanted {
            let (written, count) = fuse(&repaired, pair);

            if count > 0 {
                repaired = written;
                hits += count;
            }
        }

        if hits > 0 {
            write(entry, &path, &repaired)?;
            changed += 1;
        }
    }

    // **The manifest is refreshed once, after every write** — `integrity.json` names the files the entry holds, so a
    // route that writes without refreshing leaves the manifest describing an entry that is still being written.
    archive::writer::write_integrity_manifest(entry).context("refreshing integrity.json")?;

    Ok(changed)
}

/// **One pair fused through a chapter**, and how many places it landed in.
fn fuse(chapter: &str, pair: &Pair) -> (String, usize) {
    let from = format!("{} {}", pair.head, pair.tail);
    let upper = pair.head.starts_with(|character: char| character.is_uppercase());
    let to = if upper { capitalise(&pair.fused) } else { pair.fused.clone() };

    let mut out: Vec<char> = Vec::with_capacity(chapter.chars().count());
    let mut rest = chapter;
    let mut hits = 0usize;

    while let Some(at) = rest.find(&from) {
        let before = rest[..at].chars().next_back();
        let after = rest[at + from.len()..].chars().next();

        let bounded = before.is_none_or(|character| !character.is_alphanumeric())
            && after.is_none_or(|character| !character.is_alphanumeric());

        out.extend(rest[..at].chars());

        if bounded {
            out.extend(to.chars());
            hits += 1;
        } else {
            out.extend(from.chars());
        }

        rest = &rest[at + from.len()..];
    }

    out.extend(rest.chars());

    (out.into_iter().collect(), hits)
}

/// **A word with its first letter capital**, for a pair whose head opens a sentence.
fn capitalise(word: &str) -> String {
    let mut characters = word.chars();

    match characters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
        None => String::new(),
    }
}

/// **One chapter written back.** The manifest is refreshed over all of them by [`apply`], once, and not here.
fn write(entry: &Path, relative: &str, text: &str) -> Result<()> {
    let path = entry.join(relative);

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
    }

    std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// **Every pair, in one turn.** The question names the pairs, each crop follows the words it belongs to, and one
/// [`llm::complete`] carries them all. Returns the answers and **the reply whole**, because a `none` has to be
/// diagnosable and not a black box — the reason [`confirm`] carries the model's own words on every row.
fn ask_every(
    pairs: &[Pair],
    catalog: &Catalog<'_>,
    config: &Config,
    font: Option<&tiles::Font>,
) -> (Vec<Answer>, String) {
    let mut parts: Vec<Part> = vec![Part::text(vision::split(&named(pairs)))];

    for pair in pairs {
        match stacked(pair, catalog, font) {
            Some(picture) => {
                parts.push(Part::text(vision::pair(&pair.fused, &pair.head, &pair.tail)));
                parts.push(Part::image(vision::data_url(&picture)));
            }
            None => parts.push(Part::text(vision::pair(&pair.fused, &pair.head, &pair.tail))),
        }
    }

    let completion = llm::complete(config, &[Message::parts(parts)], 0.0, None);

    match completion {
        Ok(completion) => (Answer::lift(&completion.content, pairs), completion.content),
        Err(cause) => (vec![Answer::Failed(cause.to_string()); pairs.len()], cause.to_string()),
    }
}

/// **The pairs as the question names them**, one line each, so the reply can be read line by line.
fn named(pairs: &[Pair]) -> String {
    pairs
        .iter()
        .map(|pair| vision::pair(&pair.fused, &pair.head, &pair.tail))
        .collect::<Vec<_>>()
        .join("\n")
}

/// **The stacked picture of one pair**, both pages cut at the reading calibration and labelled. `None` where either
/// page carries no block at the place, which is reported rather than cropped from nowhere.
fn stacked(pair: &Pair, catalog: &Catalog<'_>, font: Option<&tiles::Font>) -> Option<Vec<u8>> {
    // **The edge and not a phrase search** — a break is a fact about a page's edge, and `locate_on` returns the first
    // block a phrase prints in, which is not the block the break runs out of.
    let head = catalog.band(pair.before, Edge::Foot, BAND_SHARE).ok()?;
    let tail = catalog.band(pair.page, Edge::Head, BAND_SHARE).ok()?;

    let picture = tiles::stack(
        &[
            tiles::Tile { label: &tiles::label("first page", pair.before), page: pair.before, crop: &head },
            tiles::Tile { label: &tiles::label("second page", pair.page), page: pair.page, crop: &tail },
        ],
        font,
    )?;

    tiles::encode(&picture)
}

/// **What the pass answered about one pair.**
#[derive(Debug, Clone)]
enum Answer {
    /// The break fell inside one word, so the two halves are one word.
    Cut,
    /// The two halves are two words, so the space is right.
    Words,
    /// The pass said nothing readable about this pair.
    None(String),
    /// The call failed.
    Failed(String),
}

impl Answer {
    /// **One line per pair, and the pair named** — the shape [`llm::vision::SPLIT`] asks for, so the answer is read
    /// without a second pass.
    ///
    /// **The line is found by the pair's own name and not by a substring**, and the measurement is why: the first
    /// version read any line carrying `cut`, and a reply of **5** lines came back against **4** pairs with **4** of
    /// them read as `cut` — the count and the rows disagreed, because a line explaining the answer carries the word.
    /// The answer is then read off **whole tokens**, so `certain` is not `cut` and a line that answers nothing is a
    /// `none` and not a guess.
    fn lift(reply: &str, pairs: &[Pair]) -> Vec<Self> {
        pairs
            .iter()
            .map(|pair| answer_for(reply, pair))
            .collect()
    }
}

/// **The one line that names this pair**, and the answer read off it.
///
/// **The fused form as a whole token, and not a substring of one** — the measurement is the first run's own: the pair
/// `quick + er` was read off the line answering `in + certain`, because **`er` is inside `certain`**, and the reply
/// reported the reader's pair as `cut` while naming it `WORDS`. A two-letter tail is not a name.
fn answer_for(reply: &str, pair: &Pair) -> Answer {
    let line = reply.lines().find(|line| names_pair(line, pair));

    match line {
        None => Answer::None(String::new()),
        Some(line) => match tokens(line) {
            found if found.iter().any(|word| word == "cut") => Answer::Cut,
            found if found.iter().any(|word| word == "words" || word == "word") => Answer::Words,
            _ => Answer::None(line.trim().to_string()),
        },
    }
}

/// **Whether a line names this pair** — by the fused form as a token, or by the pair as the question wrote it.
fn names_pair(line: &str, pair: &Pair) -> bool {
    let written = format!("{} + {}", pair.head, pair.tail);

    tokens(line).contains(&pair.fused) || line.to_lowercase().contains(&written)
}

/// **The whole tokens of a line**, so an answer is read as a word and not as a substring of one.
fn tokens(line: &str) -> Vec<String> {
    line.to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// **What the cut left open**, read off the document the cut wrote.
fn read_pairs(path: &Path) -> Result<Vec<Pair>> {
    let read = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let document: Value = serde_json::from_str(&read).with_context(|| format!("parsing {}", path.display()))?;

    Ok(document["open"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .map(|row| Pair {
                    page: row["page"].as_u64().unwrap_or(0) as u32,
                    before: row["before"].as_u64().unwrap_or(0) as u32,
                    head: row["head"].as_str().unwrap_or_default().to_string(),
                    tail: row["tail"].as_str().unwrap_or_default().to_string(),
                    fused: row["fused"].as_str().unwrap_or_default().to_string(),
                    suffix: row["suffix"].as_bool().unwrap_or(false),
                    tail_prints: row["tail_prints"].as_bool().unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default())
}

/// **What each pair was answered**, printed beside the evidence the cut carried, and **the reply whole** — one call,
/// so the reply is one string and the reader can read what came back. The last line is **what the edition now prints**,
/// because the reader's report is about the finished book and not about the pass.
fn report(pairs: &[Pair], answers: &[Answer], reply: &str, fused: usize) {
    let cut = answers.iter().filter(|answer| matches!(answer, Answer::Cut)).count();

    println!("{} pairs asked in one pass, {} one word, {} two words", pairs.len(), cut, answers.len() - cut);
    println!("  the reply: {}", reply.lines().collect::<Vec<_>>().join(" / "));
    println!("  {fused} chapter{} now carry the fused word", if fused == 1 { "" } else { "s" });

    for (pair, answer) in pairs.iter().zip(answers.iter()) {
        println!(
            "  p{}  {} + {}  {}  suffix={} tail-prints={}",
            pair.before,
            pair.head,
            pair.tail,
            match answer {
                Answer::Cut => "one word".to_string(),
                Answer::Words => "two words".to_string(),
                Answer::None(note) if note.is_empty() => "no answer".to_string(),
                Answer::None(note) => note.clone(),
                Answer::Failed(cause) => format!("the call failed: {cause}"),
            },
            pair.suffix,
            pair.tail_prints
        );
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn pair(head: &str, tail: &str, fused: &str, suffix: bool) -> Pair {
        Pair {
            page: 241,
            before: 240,
            head: head.to_string(),
            tail: tail.to_string(),
            fused: fused.to_string(),
            suffix,
            tail_prints: true,
        }
    }

    /// **The reader's own report**, verbatim: the edition printed `much quick er temperature readings` and the book
    /// prints `much quicker` (task `00403`, 2026-12-24).
    #[test]
    fn the_reader_s_own_pair_is_fused_in_the_sentence_that_carried_it() {
        let (written, hits) = fuse("This makes possible much quick er temperature readings.", &pair("quick", "er", "quicker", true));

        assert_eq!(hits, 1);
        assert_eq!(written, "This makes possible much quicker temperature readings.");
    }

    /// **A word boundary and not a substring** — `quick er` inside a longer run is not the pair, and fusing it would
    /// invent a word the book does not print.
    #[test]
    fn a_pair_inside_a_longer_word_is_left_alone() {
        let (written, hits) = fuse("the xquick ery of the column", &pair("quick", "er", "quicker", true));

        assert_eq!(hits, 0);
        assert_eq!(written, "the xquick ery of the column");
    }

    /// **Every place the pair prints is fused**, so a chapter carrying it twice does not keep one of the two.
    #[test]
    fn every_place_the_pair_prints_is_fused() {
        let (written, hits) = fuse("quick er, then quick er again", &pair("quick", "er", "quicker", true));

        assert_eq!(hits, 2);
        assert_eq!(written, "quicker, then quicker again");
    }

    /// **A head that opens a sentence keeps its capital**, so the fused word is not lower-case in the middle of one.
    #[test]
    fn a_sentence_opening_pair_keeps_its_capital() {
        let (written, hits) = fuse("Reel ing takes longer.", &pair("Reel", "ing", "reeling", true));

        assert_eq!(hits, 1);
        assert_eq!(written, "Reeling takes longer.");
    }

    #[test]
    fn a_pair_with_no_place_to_land_is_no_hit() {
        let (written, hits) = fuse("nothing here", &pair("quick", "er", "quicker", true));

        assert_eq!(hits, 0);
        assert_eq!(written, "nothing here");
    }

    #[test]
    fn capitalising_a_word_keeps_the_rest_of_it() {
        assert_eq!(capitalise("quicker"), "Quicker");
        assert_eq!(capitalise("Reeling"), "Reeling");
        assert_eq!(capitalise(""), "");
    }

    /// **The reader's own pair is written**, because `er` is a word ending and the cut marked it.
    #[test]
    fn a_cut_with_a_word_ending_is_taken() {
        let pairs = vec![pair("quick", "er", "quicker", true)];
        let answers = vec![Answer::Cut];

        assert_eq!(chosen(&pairs, &answers).len(), 1);
    }

    /// **The pair that damaged the book is left out** — `in certain` is a common phrase, not a word split, and the cut
    /// did not mark it as an ending.
    #[test]
    fn a_cut_with_no_word_ending_is_left_out() {
        let pairs = vec![pair("in", "certain", "incertain", false)];
        let answers = vec![Answer::Cut];

        assert!(chosen(&pairs, &answers).is_empty());
    }

    #[test]
    fn a_pair_read_as_two_words_is_left_out() {
        let pairs = vec![pair("to", "use", "touse", false)];
        let answers = vec![Answer::Words];

        assert!(chosen(&pairs, &answers).is_empty());
    }

    /// **A half the document did not carry is not a pair**, and an empty half would match every chapter.
    #[test]
    fn an_empty_half_is_left_out() {
        let pairs = vec![pair("", "ing", "reeling", true)];
        let answers = vec![Answer::Cut];

        assert!(chosen(&pairs, &answers).is_empty());
    }

    /// **The answer that named nothing is not written**, because the pass said nothing readable about the pair.
    #[test]
    fn a_pair_no_answer_named_is_left_out() {
        let pairs = vec![pair("quick", "er", "quicker", true)];
        let answers = vec![Answer::None(String::new())];

        assert!(chosen(&pairs, &answers).is_empty());
    }
}
