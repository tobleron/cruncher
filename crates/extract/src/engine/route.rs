//! Which reader takes which page — the routing rule (task `00264`).
//!
//! `docs/Objectives.md` → *What "accurate" means here*, item 4: *"Which reader runs on which page is a
//! programmatic decision, made per page class and without asking the reader."* The rule is here and not in the
//! jobs panel because the decision belongs to the page, and the panel only reports what was decided.
//!
//! The evidence behind it is `00255`'s measurement, four pages against a hand transcription
//! (`tasks/02_Done/00255_vision_and_ocr_the_model_is_decided_on_measurement.md`):
//!
//! | Page | Tesseract | Vision |
//! |---|---|---|
//! | clean two-column text | 0.936 | 0.979 |
//! | 72 ppi blurred scan | **0.896** | 0.894 |
//! | diagrams, small labels | 0.848 | **0.975** |
//! | Arabic, no `ara` pack | 0 Arabic characters | 639 Arabic |
//!
//! Two readings follow, and both are in the rule. **On a clean page the text layer is enough** — a model call
//! there buys 0.043 of recall and costs ten seconds. **On a hard page the gap is structural**: Tesseract merges
//! the three figure captions of *Sacred Geometry* into one line, so a caption stops belonging to its panel, and
//! on the Arabic page there is no floor to fall back to at all.
//!
//! The blurred scan is the one page where the two legs **tie** (0.896 against 0.894, inside noise), which is why
//! a hard Latin page runs *both*: OCR gives the characters, vision gives the reading of the page's shape, and the
//! disagreement between them is the confidence signal `00280` computes.

use super::map::PageFacts;

/// The readers the pipeline has, in the order they escalate.
///
/// A reader is named by what it is, not by which model it is (`00264`'s note): the small local model and
/// qwen4 35B A3B on rubox are both [`Reader::Vision`], and the rule does not know either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reader {
    /// The page's own text layer. No model call.
    TextLayer,
    /// [`ocr`] — Tesseract over a rendered page.
    Ocr,
    /// The endpoint's vision, over the rendered page or a figure region.
    Vision,
    /// The document-understanding model, for a page's structure and every caption (`00279`, `00286`).
    Structure,
}

/// What a page is, from the facts the extraction already carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PageClass {
    /// Enough visible text, Latin script, no figures.
    CleanText,
    /// Below [`super::map::quality`]'s floor, with or without images.
    ThinText,
    /// Images and almost no text — the OCR trigger the reference already names.
    ImageOnly,
    /// Text present, but the page carries figures a caption has to survive.
    FigureHeavy,
    /// Text in a script the installed OCR packs cannot read.
    NonLatin,
    /// A text layer whose characters are wrong — replacement characters above the rate.
    Garbled,
}

/// The 20-character floor, the same one [`super::map::quality`] uses. Two copies would drift.
pub(crate) const LOW_TEXT_CHARS: usize = 20;
/// Two images or more: a page carrying more than one picture is a page whose figures have to be placed
/// (`00288`), which is a different problem from a page that is one scan of text.
pub(crate) const FIGURE_MIN: usize = 2;
/// A third replacement character, and a rate above one percent — the reference's own garbled bar.
const GARBLED_MIN: usize = 3;
const GARBLED_RATIO: f64 = 0.01;
/// Two characters in a non-Latin block before a page counts as written in one.
const SCRIPT_MIN: usize = 2;

/// What the machine can actually run, so the rule never picks a reader that is absent.
///
/// Every field is a fact about the install rather than a preference: the binary is on the PATH, the endpoint
/// carries image input, the structure model is present. A missing leg is reported, not guessed at.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Availability {
    /// `shutil.which("tesseract")` — [`ocr::policy::Policy::executable`].
    pub ocr: bool,
    /// Whether the endpoint answers an image request. The development model does not: it returns
    /// `500 image input is not supported`, and the server names the mmproj as the fix.
    pub vision: bool,
    /// Whether the document-understanding model is installed (`DATA_CRUNCHER_DOCLING_MODEL`).
    pub structure: bool,
}

/// The visible characters on a page, whitespace excluded — the count `quality.rs` already takes.
pub(crate) fn visible(text: &str) -> usize {
    text.chars().filter(|character| !character.is_whitespace()).count()
}

/// The replacement characters, and whether the rate says the layer is wrong.
pub(crate) fn garbled(text: &str) -> bool {
    let total = visible(text);
    let replaced = text.chars().filter(|character| *character == '\u{fffd}').count();
    replaced >= GARBLED_MIN && total > 0 && (replaced as f64 / total as f64) > GARBLED_RATIO
}

/// Whether the page is written in a script the `eng` OCR packs cannot read.
///
/// The blocks are the ones the stress library actually carries — Arabic, Hebrew, Cyrillic, Greek, CJK — and the
/// count is of characters, not of words, because a page of Arabic type has few word-shaped runs and many
/// characters.
pub(crate) fn non_latin(text: &str) -> bool {
    let count = text.chars().filter(|character| in_non_latin_block(*character)).count();
    count >= SCRIPT_MIN
}

pub(crate) fn in_non_latin_block(character: char) -> bool {
    matches!(character,
        '\u{0590}'..='\u{05FF}'   // Hebrew
        | '\u{0600}'..='\u{06FF}' // Arabic
        | '\u{0400}'..='\u{04FF}' // Cyrillic
        | '\u{0370}'..='\u{03FF}' // Greek
        | '\u{3000}'..='\u{9FFF}' // CJK
        | '\u{AC00}'..='\u{D7AF}')
}

/// Classify one page from its own facts. Nothing is inferred beyond what the page carries.
pub fn classify(page: &PageFacts) -> PageClass {
    let text = visible(&page.text);
    if non_latin(&page.text) {
        PageClass::NonLatin
    } else if garbled(&page.text) {
        PageClass::Garbled
    } else if text < LOW_TEXT_CHARS {
        if page.images > 0 {
            PageClass::ImageOnly
        } else {
            PageClass::ThinText
        }
    } else if page.images >= FIGURE_MIN {
        PageClass::FigureHeavy
    } else {
        PageClass::CleanText
    }
}

/// The readers that take a page, in escalation order — first is the one that runs, the rest are the
/// escalation the pipeline follows when that reader's answer is thin.
///
/// A page can carry more than one reader: a hard Latin page runs [`Reader::Ocr`] **and** [`Reader::Vision`],
/// because the measurement says neither alone is the answer there (`00255`).
pub fn route(class: PageClass, available: &Availability) -> Vec<Reader> {
    match class {
        // A clean page needs no model call; the text layer is the accurate answer and the cheapest one.
        PageClass::CleanText => vec![Reader::TextLayer],
        // A thin page with no images has nothing to render — OCR would read a blank.
        PageClass::ThinText => vec![Reader::TextLayer],
        // The OCR trigger, and the leg that beats the reference's own figure: the scan is read, and the
        // vision leg reads it back.
        PageClass::ImageOnly => readers(available, &[Reader::Ocr, Reader::Vision]),
        // Figures are the structural case: the caption has to stay with its picture (`00288`), which is
        // where Tesseract loses ground (0.848 against 0.975).
        PageClass::FigureHeavy => readers(available, &[Reader::Structure, Reader::Vision, Reader::Ocr]),
        // No `ara` pack, so there is no floor: the vision leg is the only reader that can answer.
        PageClass::NonLatin => readers(available, &[Reader::Vision]),
        // A wrong text layer is read again rather than patched.
        PageClass::Garbled => readers(available, &[Reader::Ocr, Reader::Vision]),
    }
}

/// The readers that exist, in the order given, dropping whichever the machine cannot run.
fn readers(available: &Availability, wanted: &[Reader]) -> Vec<Reader> {
    wanted
        .iter()
        .copied()
        .filter(|reader| match reader {
            Reader::TextLayer => true,
            Reader::Ocr => available.ocr,
            Reader::Vision => available.vision,
            Reader::Structure => available.structure,
        })
        .take(2)
        .collect()
}

/// The whole document's routing table: page, class, readers. The jobs panel reports from this
/// (`00264`, step 4), and `00280` computes the confidence from the same classes.
pub fn route_pages(pages: &[PageFacts], available: &Availability) -> Vec<(u32, PageClass, Vec<Reader>)> {
    pages
        .iter()
        .map(|page| (page.n, classify(page), route(classify(page), available)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(n: u32, text: &str, images: usize) -> PageFacts {
        PageFacts { baseline_columns: false, n, text: text.to_string(), ocr: false, label: None, images, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }
    }

    #[test]
    fn a_clean_text_page_costs_no_model_call() {
        assert_eq!(route(classify(&page(1, &"a".repeat(500), 0)), &Availability::default()), vec![Reader::TextLayer]);
    }

    #[test]
    fn an_image_only_page_runs_ocr_and_then_vision() {
        let available = Availability { ocr: true, vision: true, ..Availability::default() };
        let facts = page(1, " ", 4);
        assert_eq!(classify(&facts), PageClass::ImageOnly);
        assert_eq!(route(classify(&facts), &available), vec![Reader::Ocr, Reader::Vision]);
    }

    #[test]
    fn a_page_of_figures_goes_to_the_reader_that_keeps_a_caption_with_its_picture() {
        let available = Availability { ocr: true, vision: true, structure: true };
        let facts = page(1, &"body text".repeat(20), 3);
        assert_eq!(classify(&facts), PageClass::FigureHeavy);
        assert_eq!(route(classify(&facts), &available), vec![Reader::Structure, Reader::Vision]);
    }

    #[test]
    fn a_non_latin_page_has_no_floor_to_fall_back_to() {
        let available = Availability { ocr: true, vision: false, ..Availability::default() };
        let facts = page(1, &"التفسير الميسر".repeat(3), 0);
        assert_eq!(classify(&facts), PageClass::NonLatin);
        assert_eq!(route(classify(&facts), &available), Vec::new(), "no reader is available");
    }

    #[test]
    fn a_garbled_layer_is_read_again_rather_than_patched() {
        let available = Availability { ocr: true, ..Availability::default() };
        let facts = page(1, &"\u{fffd}".repeat(4), 0);
        assert_eq!(classify(&facts), PageClass::Garbled);
        assert_eq!(route(classify(&facts), &available), vec![Reader::Ocr]);
    }

    #[test]
    fn a_missing_leg_is_dropped_and_not_guessed_at() {
        let facts = page(1, " ", 4);
        assert_eq!(route(classify(&facts), &Availability::default()), Vec::new());
    }

    #[test]
    fn the_routing_table_carries_every_page_in_order() {
        let available = Availability { ocr: true, ..Availability::default() };
        let pages = [page(1, &"a".repeat(500), 0), page(2, " ", 2)];
        let table = route_pages(&pages, &available);
        assert_eq!(table.iter().map(|row| row.0).collect::<Vec<u32>>(), vec![1, 2]);
        assert_eq!(table[1].1, PageClass::ImageOnly);
    }

    #[test]
    fn the_script_test_reads_the_page_not_its_first_words() {
        let mixed = format!("{} {}", "The Deep Self, a chapter of English prose.", "التفسير");
        assert!(non_latin(&mixed));
        assert!(!non_latin(&"a".repeat(500)));
    }
}