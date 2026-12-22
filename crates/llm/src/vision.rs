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
}