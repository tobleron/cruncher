//! A carried tail merges the chunks it crosses (task `00336`, the reader, 2026-12-18).
//!
//! One concern: **a chunk that opens mid-sentence under a title.** The reader's rule — *"Chunk 16 seems to
//! continue what Chunk 15 was talking about. So I wonder if we can aggregate such chunks into 1 chunk so as NOT
//! to leave an unfinished sentence under a title into a new chunk as a rule?"*
//!
//! **The measurement is the two chunks they named.** `00015` ends `…"…for most people, to whom Newtonian
//! physics...` and `00016` opens `were perfectly comprehensible, relativity never became more than a vague
//! source of unease.` They are **two generated entries over the same passage**, each given its own title, so the
//! seam carried a tail under a new name. The measured class is `opens-mid-sentence`, **57** over the **363**.
//!
//! **The predicate is the page join's, and it is not a second one.** `seam::continues` already answers whether a
//! block carries on into the next — the previous block ends inside a sentence and the next opens lower-case —
//! and `chunk.rs` runs it at every page break. This runs the same question one level up, at the **chunk**
//! boundary, because that is where the title lands between the two halves.
//!
//! **What the merge costs, stated rather than hidden.** The chunks are one per `map.yaml` entry, so merging
//! makes the two counts differ, and `summarise.rs` pairs `chunks/` against `map.yaml` positionally — it takes
//! `entries.get(position)` and falls back to the heading and the file stem when the pair is absent, so a merge
//! degrades the titles after the merge point rather than failing. The page range of a merged chunk spans both,
//! which is the fact the merged passage carries.

use crate::Chunk;
use crate::seam;
use crate::syntax::{self, Form};

/// **A block that is not prose**, so the seam is read off the page's prose and not off a mark.
///
/// A heading, a figure citation and a footnote are all things a chunk ends on, and none of them is a sentence:
/// `00104` ends `footnote:[…(Corbis. Reproduced by permission.)]` and the page after it opens
/// `designed his mechanical wings are.`, which is the **page's own** fragment and not a continuation of that
/// chunk. Reading the last prose block is what keeps the two apart.
fn is_prose(block: &str, form: Form) -> bool {
    // **The mark is the form's in both** — a heading is `=` or `#` and `syntax` reads either — so the question
    // is the same whichever copy this runs on, and the form is not asked.
    let _ = form;
    let trimmed = block.trim();

    !trimmed.is_empty()
        && !syntax::is_heading(trimmed)
        && !syntax::is_figure(trimmed)
        && !syntax::is_emphasis(trimmed)
        && !trimmed.starts_with("footnote:[")
        && !trimmed.starts_with("Footnote (")
}

/// The last block of a chunk that is prose.
fn last_prose(content: &str, form: Form) -> Option<&str> {
    blocks(content).into_iter().rev().find(|block| is_prose(block, form))
}

/// The first block of a chunk that is prose.
///
/// **No index is skipped, and the measurement is why.** The first version skipped the first block on the
/// assumption that every chunk opens with a title heading — true only once the title pass has named the chunk,
/// and measured on the run without it: `00016` opens on its prose, so skipping one landed the reading on the
/// block *after* it, `Fixed; not dependent on anything else.`, which opens on a capital and the merge never
/// fired. [`is_prose`] already excludes a heading, so the title is not read as prose wherever it is.
fn first_prose(content: &str, form: Form) -> Option<&str> {
    blocks(content).into_iter().find(|block| is_prose(block, form))
}

/// The chunk's blocks, the way `chunk.rs` writes them — separated by a blank line, and trimmed.
fn blocks(content: &str) -> Vec<&str> {
    content.split("\n\n").map(str::trim).filter(|block| !block.is_empty()).collect()
}

/// **Whether the second chunk picks up the sentence the first one cut.**
fn carries_on(previous: &Chunk, following: &Chunk, form: Form) -> bool {
    match (last_prose(&previous.content, form), first_prose(&following.content, form)) {
        (Some(previous), Some(following)) => seam::continues(previous, following),
        _ => false,
    }
}

/// **The title that stood between the two halves, taken out** (task `00336`, the reader's rule).
///
/// The reader: *"…so as NOT to leave an unfinished sentence under a title into a new chunk as a rule?"* — and
/// the title is the thing the sentence was left under. `00015` ends mid-sentence and `00016` opens with a
/// heading of its own between the two halves, so joining the bodies without taking that heading out leaves the
/// sentence split exactly where the rule says it must not be.
///
/// **The title is not lost from the book.** `map.yaml` carries every entry's own name, so the passage is still
/// named where the entry is recorded; what goes is the mark standing inside one sentence.
fn without_title(content: &str, form: Form) -> String {
    let mut blocks = blocks(content);

    if blocks.first().is_some_and(|block| syntax::level_of(block).is_some()) {
        blocks.remove(0);
    }

    let _ = form;
    blocks.join("\n\n")
}

/// **Two chunks over one passage are one chunk** (task `00336`, the reader's rule).
///
/// The merged chunk keeps the first one's name, its title and its opening page, and takes the second's closing
/// page, because the passage is the one the first named. The contents are the two bodies joined the way
/// `chunk.rs` joins a page's blocks, so no mark is rewritten and the two copies stay the same text.
///
/// **The names are renumbered** so the five-digit sequence stays contiguous, which is the convention the reader
/// confirmed on 2026-12-15 and the one `ui/src/library.rs` reads the title out of.
#[must_use]
pub fn merge_carried_tails(chunks: Vec<Chunk>, form: Form) -> Vec<Chunk> {
    walk(chunks, form).0
}

/// **The merged chunks and the indices that survived them** (task `00336`, leg 1).
///
/// The second half is owed because **`map.yaml` is one entry per structure entry** and a merge makes two entries
/// into one passage, so the two artefacts would disagree about how many chunks a book has. Measured on the
/// reference book: the map carried **357** entries against **356** chunks, and `archive::validity::entry_valid`
/// requires `chunks.len() == entries`, so `--verify-archive` reported the entry **incomplete or corrupt** over
/// nothing wrong with it.
///
/// **One walk answers both halves, and that is the point.** The first version of this ran a second accumulation
/// beside [`merge_carried_tails`] to recover the indices, and a chain of three merges would then have to be
/// reproduced exactly or the two answers would drift apart. The first index of a merged group is the survivor,
/// because that is the chunk the merged passage keeps its name, its title and its opening page from.
#[must_use]
pub fn merge_carried_tails_with_survivors(chunks: Vec<Chunk>, form: Form) -> (Vec<Chunk>, Vec<usize>) {
    walk(chunks, form)
}

/// The one walk. The survivors are indices into the **input**, so the caller drops the matching map records.
fn walk(chunks: Vec<Chunk>, form: Form) -> (Vec<Chunk>, Vec<usize>) {
    let mut merged: Vec<Chunk> = Vec::with_capacity(chunks.len());
    let mut survivors: Vec<usize> = Vec::with_capacity(chunks.len());

    for (index, chunk) in chunks.into_iter().enumerate() {
        match merged.last_mut() {
            Some(open) if carries_on(open, &chunk, form) => {
                open.content = format!("{}\n\n{}", open.content.trim_end(), without_title(&chunk.content, form));
                open.end_page = chunk.end_page.or(open.end_page);
            }
            _ => {
                survivors.push(index);
                merged.push(chunk);
            }
        }
    }

    (
        merged
            .into_iter()
            .enumerate()
            .map(|(position, chunk)| Chunk { name: crate::chunk::paged_name(position, &chunk.title, form), ..chunk })
            .collect(),
        survivors,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(index: usize, title: &str, content: &str, start: u32, end: u32, form: Form) -> Chunk {
        Chunk {
            name: crate::chunk::paged_name(index, title, form),
            title: title.to_string(),
            content: content.to_string(),
            start_page: Some(start),
            end_page: Some(end),
            level: 0,
        }
    }

    /// **The reader's own pair** (task `00336`): `00015` ends inside a sentence and `00016` picks it up, so the
    /// two become one chunk over the passage they were both cut from.
    #[test]
    fn two_chunks_over_one_passage_become_one() {
        let first = chunk(
            15,
            "Relativity and its implications",
            "= Relativity and its implications\n\nThe theory held, for most people, to whom Newtonian physics...",
            15,
            15,
            Form::AsciiDoc,
        );
        let second = chunk(
            16,
            "Relativity and Absolutes: Definitions and Concepts",
            "= Relativity and Absolutes: Definitions and Concepts\n\nwere perfectly comprehensible, relativity never became more than a vague source of unease.",
            16,
            16,
            Form::AsciiDoc,
        );

        let merged = merge_carried_tails(vec![first, second], Form::AsciiDoc);

        assert_eq!(merged.len(), 1, "one passage is one chunk: {merged:?}");
        assert_eq!(merged[0].name, "00000_Relativity and its implications.adoc", "the first one's name carries");
        assert_eq!(merged[0].start_page, Some(15));
        assert_eq!(merged[0].end_page, Some(16), "the merged passage spans both pages");
        assert!(
            merged[0].content.contains("Newtonian physics...\n\nwere perfectly comprehensible"),
            "the sentence is whole and nothing is invented between the halves: {}",
            merged[0].content
        );
        assert!(
            !merged[0].content.contains("Relativity and Absolutes"),
            "the title that stood between the two halves is taken out: {}",
            merged[0].content
        );
    }

    /// **A chunk that ends on a full stop stays apart**, which is the test `seam` keeps and this inherits: two
    /// thoughts are not one sentence, and joining them would run them together.
    #[test]
    fn a_chunk_ending_on_a_full_stop_is_not_merged() {
        let first = chunk(0, "Mass", "= Mass\n\nMass is conserved.", 1, 1, Form::AsciiDoc);
        let second = chunk(1, "Charge", "= Charge\n\nand charge is conserved.", 2, 2, Form::AsciiDoc);

        assert_eq!(merge_carried_tails(vec![first, second], Form::AsciiDoc).len(), 2);
    }

    /// **A chunk whose last block is a footnote is not a carried tail**, and `00104` is the measurement: the page
    /// after it opens `designed his mechanical wings are.`, which is the page's own fragment and not a
    /// continuation of the chunk that ended on a credit line.
    #[test]
    fn a_chunk_ending_on_a_footnote_is_not_merged() {
        let first = chunk(
            0,
            "Aerodynamic principles of bird flight",
            "= Aerodynamic principles of bird flight\n\n…this keeps the wing aloft.\n\nfootnote:[(Corbis. Reproduced by permission.)]",
            106,
            106,
            Form::AsciiDoc,
        );
        let second = chunk(1, "Airplanes", "= Airplanes\n\ndesigned his mechanical wings are.", 107, 107, Form::AsciiDoc);

        assert_eq!(merge_carried_tails(vec![first, second], Form::AsciiDoc).len(), 2, "the footnote is not prose");
    }

    /// **The survivors are the input indices, and a chain collapses to one** (task `00336`, leg 1).
    ///
    /// The measured reason: the map carried **357** entries against **356** chunks and
    /// `archive::validity::entry_valid` requires the two counts to be equal, so `--verify-archive` reported the
    /// entry corrupt over nothing wrong with it. Three chunks over one passage give **one** survivor, at the
    /// first index, which is the entry the merged passage keeps its name and its opening page from.
    #[test]
    fn the_survivors_name_the_input_indices_that_kept_their_own_chunk() {
        let a = chunk(0, "a", "= a\n\n…to whom Newtonian physics...", 1, 1, Form::AsciiDoc);
        let b = chunk(1, "b", "= b\n\nwere perfectly comprehensible, and relativity never became a source of unease...", 2, 2, Form::AsciiDoc);
        let c = chunk(2, "c", "= c\n\nand the rest of it followed...", 3, 3, Form::AsciiDoc);
        let d = chunk(3, "d", "= d\n\nwhich is what the page went on to say...", 4, 4, Form::AsciiDoc);
        let e = chunk(4, "e", "= e\n\nA fourth passage, complete.", 5, 5, Form::AsciiDoc);

        let (merged, survivors) =
            merge_carried_tails_with_survivors(vec![a, b, c, d, e], Form::AsciiDoc);

        assert_eq!(merged.len(), 2, "a chain of four merges into one passage, and one apart");
        assert_eq!(survivors, vec![0, 4], "the first of a merged group survives, the rest close up");
        assert_eq!(merged[0].end_page, Some(4), "the merged passage spans every page it took");
    }

    /// **Both forms give the same survivors**, which is the proof the two copies cannot drift about where a
    /// passage ends — [`is_prose`] takes the form and does not read it, so the predicate is the form's or it is
    /// neither's.
    #[test]
    fn the_two_forms_agree_about_where_the_passages_end() {
        let build = |form: Form| {
            vec![
                chunk(0, "a", "= a\n\n…to whom Newtonian physics...", 1, 1, form),
                chunk(1, "b", "= b\n\nwere perfectly comprehensible.", 2, 2, form),
                chunk(2, "c", "= c\n\nA third passage, complete.", 3, 3, form),
            ]
        };

        let (_, adoc) = merge_carried_tails_with_survivors(build(Form::AsciiDoc), Form::AsciiDoc);
        let (_, markdown) = merge_carried_tails_with_survivors(build(Form::Markdown), Form::Markdown);

        assert_eq!(adoc, markdown, "one merge is one merge, whichever copy it is written in");
    }

    /// **The sequence stays contiguous after a merge**, because the five-digit index is the convention the
    /// reader confirmed and the one the app reads the title out of.
    #[test]
    fn the_names_are_renumbered_after_a_merge() {
        let first = chunk(3, "a", "= a\n\n…to whom Newtonian physics...", 3, 3, Form::AsciiDoc);
        let second = chunk(4, "b", "= b\n\nwere perfectly comprehensible.", 4, 4, Form::AsciiDoc);
        let third = chunk(5, "c", "= c\n\nA third passage, complete.", 5, 5, Form::AsciiDoc);

        let merged = merge_carried_tails(vec![first, second, third], Form::AsciiDoc);

        assert_eq!(
            merged.iter().map(|chunk| chunk.name.as_str()).collect::<Vec<_>>(),
            vec!["00000_a.adoc", "00001_c.adoc"],
            "the merged chunk takes the first position and the rest close up"
        );
    }
}