//! **The picture leg** (task `00289`): a picture on the wire, and the two readings the redraw takes.
//!
//! The reader's instruction, 2026-12-16: *"we will also use the LLM vision capabilities to re-generate some stuff
//! with vector web graphics and embed it inside the markdown."* The endpoint does the reading itself — no second
//! service, no OCR of the figure — so this module is an **encoding and two prompts** and nothing more. The call
//! is [`crate::complete`], which already carries the request, the retry rule and the failure taxonomy.
//!
//! **The picture goes as a data URL**, because that is what an OpenAI-shaped request asks for and what the
//! endpoint's own multimodal template reads: `{"type":"image_url","image_url":{"url":"data:image/png;base64,…"}}`.
//!
//! **Two readings and not one**, and the reason is measured (`00289`, 2026-12-19). A single question asked for
//! what a picture shows *and* what it plots came back for an Einstein bust with *"axes and their units: no axes
//! are explicitly shown"* and then, asked for the vector form, **invented** `Y_Axis (Height)`, `X_Axis (Width)`
//! and a `Data Plot Area` the picture does not have. So the kind is settled first, on one line, and the vector
//! pass only runs on the pictures whose reading says they are a plot.

use base64::Engine as _;

use crate::{Message, Part, Content};

/// **A picture as a data URL** — the encoded bytes and a PNG media type, and nothing else.
///
/// The entry's figures are PNGs (`crates/extract`'s plate leg writes them that way), so the media type is not
/// guessed from a byte sniff here; the caller reads a file it already named.
#[must_use]
pub fn data_url(bytes: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes))
}

/// **A turn carrying one picture**: the question first and the picture after.
///
/// The order is the endpoint's, and it is the same shape [`Message::image`] builds — this exists so a caller
/// with a picture already encoded does not rebuild the URL to ask a second question of it.
#[must_use]
pub fn turn(question: &str, picture: &str) -> Message {
    Message {
        role: "user".into(),
        content: Content::Parts(vec![Part::Text(question.to_string()), Part::Image(picture.to_string())]),
    }
}

/// **The reading** (task `00289`, step 1): what the picture *is*, in two lines.
///
/// Measured over six pictures at `temperature 0.0`, **5 photographs and 1 diagram** in **24.6 s** each — the
/// split `00289`'s step 1 asks a deterministic rule to make, made by the model instead, because the pixels cannot
/// make it: on a scanned book the flat-colour signature a chart carries is gone, **241–256 tones** after
/// resampling across nearly every picture of **147**.
pub const READING: &str = concat!(
    "Look at this picture from a physics textbook. Answer in two lines only. ",
    "Line 1: is it a PLOT or DIAGRAM (axes, a drawn figure, a table of numbers, a geometric shape) or a ",
    "PHOTOGRAPH or PORTRAIT (a picture of a real thing or person)? ",
    "Line 2: name what it shows in five words."
);

/// **The vector form** (task `00289`, step 3): the picture redrawn as one SVG document.
///
/// **The SVG only is asked for**, because a fenced block is a shape the lift can find — [`crate::vision`] hands
/// the answer to `chunk::redraw::svg_of`, which refuses anything that is not well-formed XML rather than
/// smoothing over it.
pub const VECTOR: &str = concat!(
    "Redraw what this picture shows as one SVG document: the axes, the labels and the plotted values as geometry. ",
    "Take the numbers from the picture and do not invent any. Answer with the SVG only, inside one fenced block."
);

/// **The page read back** (task `00290`, steps 2 and 3) — a whole page against the text written from it.
///
/// **One call per page and not two**, and the reason is the same measurement that split `00289`'s reading from its
/// vector pass: the reading is the cost — **24.6 s** — so a leg over **16** pages of one book asks for the three
/// comparisons `00290` step 3 wants in one answer rather than three.
///
/// **The three lines are the three measures the task names**, and they are asked of the page and not of the text:
/// agreement is what the page says, missing content is what the page has and the text omits, invented content is
/// what the text claims and the page does not show. Asking only for agreement would let a page pass by agreeing
/// with itself.
///
/// **Fifteen words, and `none` is an answer.** The line count and the placeholder keep the answer parseable
/// without a second pass — the same reason [`VECTOR`] asks for one fenced block: a shape the lift can find.
pub const READ_BACK: &str = concat!(
    "This is one page of a scanned physics textbook, rendered as the pipeline saw it. ",
    "Below is the text the pipeline wrote from it. Answer in three lines only, one line per label. ",
    "Line 1 (WHAT): what the page actually says and shows, in fifteen words. ",
    "Line 2 (MISSING): what the page has that the text omits, or none. ",
    "Line 3 (INVENTED): what the text claims that the page does not show, or none. ",
    "The text written from it:\n"
);

/// **The read-back turn's question** — the instruction above and the text the pipeline wrote, as one string, so
/// [`turn`] carries it with the page after it and the call needs no other shape.
#[must_use]
pub fn read_back(written: &str) -> String {
    format!("{READ_BACK}{written}")
}

/// **The crop read back** (task `00398`, step 3) — one crop of the exact place against the mark the pipeline read
/// there.
///
/// **One problem per request**, and the instruction is the reader's own, 2026-12-23: *"cropping the exact place where
/// the problem occured"*. A whole page asks the model to find the flagged line inside it, which is the failure
/// `00367` measured — reading a *whole page* at 150 dpi returned **5** for the page's **5.52**, while three crops of
/// one caption were read correctly by a strong and a weak model alike. So the crop carries one element and the pass
/// asks about that one and nothing else.
///
/// **`AGREES` is the answer the report reads**, and `none` is an answer on both lines, for the reason [`READ_BACK`]
/// gives: a placeholder keeps the answer parseable without a second pass.
pub const CROP: &str = concat!(
    "This is one crop of a page from a physics textbook, cut to the exact place the pipeline flagged. ",
    "Below is the mark the pipeline read at that place. Answer in two lines only. ",
    "Line 1 (MARK): what the crop actually shows there, in eight words — a heading, a definition, a picture, ",
    "an equation, a caption, body text, or none. ",
    "Line 2 (AGREES): yes or no, whether the crop carries that mark. ",
    "The mark the pipeline read:\n"
);

/// **The crop turn's question** — the instruction above and the mark the pipeline read at the place, as one string, so
/// [`turn`] carries it with the crop after it and the call needs no other shape.
#[must_use]
pub fn crop(mark: &str) -> String {
    format!("{CROP}{mark}")
}

/// **The confirmation's question** — the crop, the line the finished book carries at that place, and the reader's own
/// distinction (task `00400`, the reader, 2026-12-24): *"the role of the model vision pass is to verify if the
/// suspicion is correct that there is a problem, NOT to verify that the exact look and layout of the original PDF page
/// must match the suspicious output."*
///
/// **So `CONFIRMS` answers about the text and not about the look**, and the question says so: a difference of layout
/// between the page and the edition is the two being different by design, and an answer of *no* on that account would
/// send the loop after a defect that is not one. That is the failure this question is written against — `00398`
/// measured the edition's own marks returning **0 of 20** elements on a page, because a page carries typography and
/// not AsciiDoc.
pub const SUSPICION: &str = concat!(
    "This is one crop of a page, cut to the place the pipeline flagged in the finished book. ",
    "Below is the line the finished book carries at that place, and what was suspected about it. ",
    "Answer in two lines only. ",
    "Line 1 (PRINTS): what the page actually prints at that place, in twelve words. ",
    "Line 2 (CONFIRMS): yes or no, whether the page carries the suspected defect — text cut, fused, missing or ",
    "printed wrongly. A difference of look or layout between the page and the book is NOT the defect, because the ",
    "two are different by design. ",
    "The line the finished book carries:\n"
);

/// **The confirmation turn's question** — the instruction above and the flagged line, as one string, so [`turn`]
/// carries it with the crop after it and the call needs no other shape.
#[must_use]
pub fn suspicion(line: &str) -> String {
    format!("{SUSPICION}{line}")
}

/// **The split word's question** (task `00403`, the reader, 2026-12-24) — the two crops of the two pages a word was
/// cut across, and the reader's own instruction about what is asked: *"when you ask the model for the cropped region
/// of the PDF you do not ask if the word is whole or not, you ask if it is cut because of a column or because they are
/// two words."*
///
/// **The question is the reader's and not the pipeline's**, and the difference is the measurement behind it. The
/// dictionaries carry the fused form for **57** pairs on *Science of Everyday Things* and the book prints it for
/// **33**, and `high + school` and `quick + er` carry the **same signature** in every list — so no list can say which
/// of them is right, and the page has to answer. `quicker` is not an Oxford headword at all; it is an inflection of
/// `quick`, which is why the headword list cannot carry it either.
///
/// **`CUT` and `WORDS` are the reader's two answers**, and they are not the same thing: **CUT** is the break falling
/// **inside** one word, so the two halves are one word and the space is wrong; **WORDS** is the two halves being two
/// words, so the space is right. A third answer is not offered, because the reader asked one question and the pass
/// answers it.
///
/// **The hyphen is the reader's own case and the cut already takes it.** *"what if the page puts `-` because of a
/// column hit, this means the page is saying they are 2 words"* — a hyphen at the end of a column is the column's own
/// break, so the cut's own score reads it by the page's edges and never asks. Measured: **5** hyphenated breaks on
/// this book and **none** a column hit, so the question is never asked of one today.
///
/// **One line per pair, and the pair named**, so a batched pass over **4** pairs is one call and the answer is
/// readable without a second pass — the reason [`VECTOR`] asks for one fenced block and [`READ_BACK`] for a line
/// count.
pub const SPLIT: &str = concat!(
    "These are crops of two pages of one book, stacked: the crop labelled FIRST PAGE is the page a word was cut on, ",
    "and the crop labelled SECOND PAGE is the page below it. The sentence runs on across the break, and the two halves ",
    "listed below are the two ends of it. ",
    "Do NOT ask whether the word is whole or not. Answer one line per pair, naming the pair and then the answer. ",
    "CUT means the break fell inside one word, so the two halves are one word and the space between them is wrong. ",
    "WORDS means the two halves are two words, so the space between them is right. ",
    "The pairs:\n"
);

/// **The split turn's question** — the instruction above and the pairs, as one string, so the call carries it with the
/// stacked picture after it and needs no other shape.
#[must_use]
pub fn split(pairs: &str) -> String {
    format!("{SPLIT}{pairs}")
}

/// **One pair, as the question names it** — the fused form the reader's edition would carry if the two halves are one
/// word, and the two halves as the page prints them.
///
/// **The pair is named by its fused form**, because that is the form the question is about: the reader's own report is
/// *"I see this on 24.14 / er temperature readings"*, and the pair is `quick + er` against `quicker`.
#[must_use]
pub fn pair(fused: &str, head: &str, tail: &str) -> String {
    format!("- {fused}  ({head} + {tail})")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A picture is encoded, and the URL is the shape the endpoint reads** — the media type is the entry's own
    /// PNG and the payload is the encoded bytes, checked against a PNG's own signature.
    #[test]
    fn a_picture_goes_out_as_a_data_url() {
        // The eight bytes every PNG opens with, so the expected payload is one a real figure carries.
        let url = data_url(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

        assert!(url.starts_with("data:image/png;base64,"), "{}", url);
        assert_eq!(&url["data:image/png;base64,".len()..], "iVBORw0KGgo=", "the bytes are base64 encoded");
    }

    /// **A picture turn carries the words and the picture**, in that order, as the array the endpoint reads.
    #[test]
    fn a_turn_carries_the_question_then_the_picture() {
        let message = turn("what is this", "data:image/png;base64,AAAA");

        assert_eq!(message.role, "user");
        match &message.content {
            Content::Parts(parts) => {
                assert_eq!(parts.len(), 2, "two parts, got {:?}", parts.len());
                assert_eq!(parts[0].json()["type"], "text", "the words go first");
                assert_eq!(parts[1].json()["type"], "image_url", "the picture goes after");
                assert_eq!(parts[1].json()["image_url"]["url"], "data:image/png;base64,AAAA");
            },
            Content::Text(_) => panic!("a picture turn is not a bare string"),
        }
    }

    /// **A batched pass carries every picture in one turn**, in order, so the reader's *"one batched pass after the
    /// cut"* is one request and not one per pair — the reading is the cost and not the answer.
    #[test]
    fn a_batched_pass_carries_every_picture_in_one_turn() {
        let message = Message::parts(vec![
            Part::text("The pairs:"),
            Part::image("data:image/png;base64,AAAA"),
            Part::text("- quicker  (quick + er)"),
            Part::image("data:image/png;base64,BBBB"),
        ]);

        let parts = match message.content {
            Content::Parts(parts) => parts,
            Content::Text(text) => panic!("a batched turn carries parts and not a string: {text}"),
        };

        assert_eq!(parts.len(), 4, "the words and the pictures keep their order");
        assert_eq!(parts[0], Part::Text("The pairs:".into()));
        assert_eq!(parts[3], Part::Image("data:image/png;base64,BBBB".into()));
    }

    /// **A text-only message still goes out as a bare string**, so the picture leg changed nothing about every
    /// call the pipeline already makes.
    #[test]
    fn a_text_only_message_keeps_its_wire_shape() {
        let message = Message::user("summarise");

        assert_eq!(serde_json::to_value(message).expect("it serialises"), serde_json::json!({
            "role": "user",
            "content": "summarise",
        }));
    }

    /// **The split question asks the reader's question and not the pipeline's** — *"you do not ask if the word is
    /// whole or not"* is written into it, so a pass cannot answer about wholeliness, which is the question the
    /// dictionaries could not settle either.
    #[test]
    fn the_split_question_asks_the_reader_s_own_question() {
        let question = split("- quicker  (quick + er)");

        assert!(question.contains("CUT"), "the answer the report reads is named");
        assert!(question.contains("WORDS"), "and the other answer is named beside it");
        assert!(question.contains("Do NOT ask whether the word is whole"), "the reader's own instruction is in it");
        assert!(question.ends_with("- quicker  (quick + er)"), "the pairs close the question, so the picture follows");
    }

    /// **The pair is named by the fused form**, which is the form the reader's report is about — *"I see this on
    /// 24.14 / er temperature readings"*, and the pair is `quick + er` against `quicker`.
    #[test]
    fn the_pair_is_named_by_the_form_the_question_is_about() {
        assert_eq!(pair("quicker", "quick", "er"), "- quicker  (quick + er)");
    }

    /// **The confirmation asks about the text and not about the look** — the reader's distinction is written into the
    /// question, so a pass cannot answer *no* on an account of layout, which is the failure `00398` measured.
    #[test]
    fn the_confirmation_carries_the_distinction() {
        let question = suspicion("…irrelevant to the operation of CONSERVATION LAWS:: A set of principles");

        assert!(question.contains("CONFIRMS"), "the answer the report reads is named");
        assert!(question.contains("NOT the defect"), "a difference of look is not the defect");
        assert!(question.contains("PRINTS"), "what the page prints is asked for beside the answer");
        assert!(
            question.ends_with("CONSERVATION LAWS:: A set of principles"),
            "the flagged line closes the question, so the crop follows it"
        );
    }
}