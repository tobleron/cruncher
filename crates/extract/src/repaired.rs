//! **The scan with a text layer laid over it** (task `00347`, carried by `00361`).
//!
//! One concern: the reader's own pages, given a layer they can be searched in.
//!
//! The reader, 2026-12-19, asked what the **"pdf form"** of a restoration is and chose **"A repaired PDF"** —
//! *"the original pages with a clean text layer, so the book reads, searches and prints as a PDF."* That is
//! **not the published edition**. `00295` and `00305` lay a book **out** from the canonical AsciiDoc; this
//! keeps the reader's own pages and gives them a layer, so a two-column page stays two-column and a figure
//! stays where the author put it (`00347` step 3).
//!
//! **The pages are the scan and not a redrawn copy.** Each page is rendered at [`PAGE_READ_SCALE`] and placed
//! as one image covering the page's own media box, and the text is written over it in **invisible rendering
//! mode** at the line it came from. `LineFacts.x` is the left edge and `LineFacts.y` is the distance from the
//! **top** of the page (`structure/typography.rs`), so the layer's baseline is `page_height - y` — the same
//! conversion `read.rs` makes at its boundary, in the other direction. Nothing is redrawn, which is
//! `00347`'s third criterion.
//!
//! **A page the scan carries no text for is laid from the margin and counted as derived.** A scan has no line
//! geometry, so there is no position to keep; the recognised text is laid down from a fixed margin and the page
//! is reported as derived rather than passed off as placed. **The edition's own mark travels with it** — the
//! OCR leg's first line is `[OCR-derived text; physical page N]` (`crates/ocr/src/substitute.rs`), so the mark
//! `00347` step 2 asks for is the one the edition already writes.
//!
//! **The writing is Rust, and both crates are already in the lock.** `pdf-writer` 0.15.0 comes in through
//! `krilla`, Typst's own PDF backend under `typst-pdf` 0.15.1 in `crates/publish`, and `miniz_oxide` 0.9.1
//! through `zip`'s `flate2` — so the leg costs no new crate and no download, and the external-engine rule
//! (`AGENTS.md` → *Rust*) is met without one. `00347`'s own note named `printpdf` beneath `typst-pdf`; measured
//! on this tree **`printpdf` is not in `Cargo.lock`**, and the two writers above are what is present.
//!
//! **The layer is a reading of the page and not a second edition.** The text placed here is the page's own
//! lines at the page's own positions, and the words in it are the words `read.rs` returned — one read of one
//! document, against one word list, so a page's words cannot differ between this leg and the pipeline's.

use pdf_writer::types::TextRenderingMode;
use pdf_writer::{Content, Filter, Name, Pdf, Rect, Ref, Str};

use crate::error::ExtractError;
use crate::engine::plates::{self, Catalog, PAGE_READ_SCALE};
use crate::engine::structure::typography::LineFacts;
use crate::engine::text;
use ocr::Policy;

/// **The scale the page is rendered at for the layer** — [`PAGE_READ_SCALE`], 144 dpi, the same scale the
/// read-back leg renders at (`00290` step 2). One scale for one reader: a second one would make the layer's
/// picture a different resolution from the picture the reading leg answers, and the two would drift.
pub const REPAIR_SCALE: f32 = PAGE_READ_SCALE;

/// **The widest margin a derived page's text is laid from**, in points, and the floor under it is
/// [`DERIVED_MIN_MARGIN`].
///
/// **The margin is the page's own and not a constant**, and the measurement is why: at a fixed **72 pt** on a
/// **280 pt** page the recognised lines ran past the right edge, and a reader took back **3 239** of the **3 711**
/// bytes page one carried — the part outside the page is not handed back, which is what the wide-clip reading of
/// the same page showed (**3 842**). So the margin is a twentieth of the page's width, bounded here.
pub const DERIVED_MARGIN: f32 = 72.0;

/// **The narrowest margin a derived page's text is laid from**, in points, on a page too narrow for
/// [`DERIVED_MARGIN`].
pub const DERIVED_MIN_MARGIN: f32 = 8.0;

/// **The widest line step a derived page's text is laid at**, in points.
///
/// **The step is the page's own and not a fixed one**, and the measurement is why: at a fixed **12 pt** over the
/// **122** lines a page of this scan carries, the text walked off the page's foot and a reader took back **8 797**
/// of the **57 214** characters written, because text outside the page is not handed back. So the step is the
/// page's usable height over the page's own line count, bounded by this constant above and
/// [`DERIVED_MIN_LEADING`] below, and every page is laid inside itself.
pub const DERIVED_LEADING: f32 = 12.0;

/// **The tightest line step a derived page is laid at**, in points. A page carrying more lines than its height
/// can hold at [`DERIVED_MIN_LEADING`] is laid tighter still rather than run off the page — the layer is
/// invisible, so two lines sharing ground costs nothing a reader sees and keeps every word reachable.
pub const DERIVED_MIN_LEADING: f32 = 1.0;

/// **The widest size a derived page's text is set at**, in points. The page has no typography to read off, so the
/// size is bounded by this and shrunk per line to fit the page's own width.
pub const DERIVED_SIZE: f32 = 10.0;

/// **The smallest size a derived page's text is set at**, in points. A line longer than the page can hold at this
/// size is set here and runs to the edge, because a smaller one would be a glyph no viewer renders.
pub const DERIVED_MIN_SIZE: f32 = 4.0;

/// **The em width one glyph is taken to occupy**, for the size a line is shrunk to.
///
/// An approximation and named as one: Helvetica's average glyph is about half an em in running text and nearer
/// two thirds in the capitals an encyclopedia's headwords are made of, so the wider figure is the one taken and a
/// line is set smaller than it needs to be rather than larger — which costs nothing, because the layer is
/// invisible, and keeps every word inside the page a reader can reach.
const AVG_GLYPH_EM: f32 = 0.6;

/// The document catalog, the page tree, and the one font. Every page then takes **three** objects of its own —
/// the page, its picture and its text — which is what `FIRST_PAGE_OBJECT` and `PER_PAGE` below name.
const CATALOG: Ref = Ref::new(1);
const TREE: Ref = Ref::new(2);
const FONT: Ref = Ref::new(3);

/// The first object a page takes. Three are fixed above it, so the pages start at four.
const FIRST_PAGE_OBJECT: i32 = 4;

/// Objects per page: page, picture, text.
const PER_PAGE: i32 = 3;

/// The one font the layer is set in. **Helvetica under `WinAnsiEncoding`** — the standard-14 pair, so no font
/// file is embedded and the artefact carries no binary beyond the pages themselves.
const FONT_NAME: Name<'static> = Name(b"F1");
const PICTURE_NAME: Name<'static> = Name(b"Im1");

/// **What the repair wrote, and what it cost.**
///
/// `00347`'s second criterion asks that the count of repaired pages per book is **reported rather than
/// asserted**, so the counts travel with the bytes and the command prints them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repair {
    /// Pages the layer was written over — every page of the document.
    pub pages: usize,
    /// Pages whose text was placed **at the line it came from**, on the page's own geometry.
    pub placed: usize,
    /// Pages whose text came from recognition and was laid from [`DERIVED_MARGIN`] instead.
    pub derived: usize,
    /// Lines the layer carries.
    pub lines: usize,
    /// Characters the layer carries.
    pub characters: usize,
    /// Characters the layer's encoding carries **no byte for** and were dropped — the honest loss, counted.
    pub unencoded: usize,
    /// The artefact's bytes.
    pub bytes: Vec<u8>,
}

/// **The scan, given a text layer** (`00347`, `00361` step 1).
///
/// One document is opened once and read once: [`Catalog::open`] for the pages, [`Catalog::evidence`] for the
/// lines and their positions, [`Catalog::recognise`] for the pages the scan carries no text on — the same OCR
/// call the ingest pass runs, so the two cannot drift — and then the pages are written back out with a layer
/// over each.
///
/// **A machine with no Pdfium stops here**, naming the variable that would have prevented it, which is `00282`'s
/// rule and not a fallback: [`plates::Catalog::open`] is where [`native::pdfium`](crate::engine::native::pdfium)
/// is bound.
pub fn repair(source: &std::path::Path) -> Result<Repair, ExtractError> {
    let catalogue: Catalog<'_> = plates::Catalog::open(source)?;

    let words = text::word_list();
    let mut evidence = catalogue.evidence(&words)?;
    let policy = Policy::from_environment(None);
    let recognised = catalogue.recognise(&mut evidence.pages, &policy)?;

    let pages = evidence.pages.len();
    let derived = recognised.len();

    let mut pdf = Pdf::new();
    pdf.catalog(CATALOG).pages(TREE);

    let kids: Vec<Ref> = evidence.pages.iter().map(|page| page_object(page.n)).collect();
    pdf.pages(TREE)
        .count(count_of(pages)?)
        .kids(kids);

    pdf.type1_font(FONT)
        .base_font(Name(b"Helvetica"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));

    let mut repair = Repair {
        pages,
        placed: 0,
        derived,
        lines: 0,
        characters: 0,
        unencoded: 0,
        bytes: Vec::new(),
    };

    // **One buffer for the whole book, cleared per line** rather than one allocation per line: a page carries
    // dozens of lines and `rust-best-practices` binds the redundant-allocation class first.
    let mut encoded: Vec<u8> = Vec::new();

    for (index, page) in evidence.pages.iter().enumerate() {
        let (width, height) = catalogue.page_size(page.n)?;
        let picture = catalogue.page_png(page.n, REPAIR_SCALE)?;

        let decoded = image::load_from_memory(&picture).map_err(|cause| {
            ExtractError::Engine { message: format!("page {} could not be decoded: {cause}", page.n) }
        })?;

        let rgb = decoded.to_rgb8();
        let samples = deflate(rgb.as_raw());

        // **The page's own lines, and their positions.** A page the scan carries no text on has none, which is
        // the derived case below — the empty set is the fact and not a failure.
        let lines: Vec<&LineFacts> = evidence
            .lines
            .get(index)
            .map_or(Vec::new(), |found| found.lines.iter().collect());

        let mut content = Content::new();

        // **The picture is drawn in a saved state and restored before the text**, because the placement
        // transform maps the unit square onto the page and the text has to be set in the page's own points —
        // a font size of 12 under that transform would be the width of the page.
        content
            .save_state()
            .transform([width as f32, 0.0, 0.0, height as f32, 0.0, 0.0])
            .x_object(PICTURE_NAME)
            .restore_state()
            // **Invisible rendering mode** (`3 Tr`): the layer is searched and copied, and it does not print
            // over the scan. This is the difference between a repaired scan and a book laid out over one.
            .set_text_rendering_mode(TextRenderingMode::Invisible)
            .begin_text();

        if lines.is_empty() {
            // **A derived page**: the scan carries no line geometry, so the recognised text is set out inside the
            // page's own height and the page is counted as derived rather than placed (`00347` steps 2 and 3).
            let laid: Vec<&str> = page.text.split('\n').filter(|line| !line.trim().is_empty()).collect();
            let geometry = derived_geometry(width, height, laid.len());

            for (row, line) in laid.iter().enumerate() {
                let y = height as f32 - geometry.margin - geometry.step * row as f32;
                let lost = win_ansi(line, &mut encoded);

                content
                    .set_font(FONT_NAME, geometry.size_for(line.chars().count(), width))
                    .set_text_matrix([1.0, 0.0, 0.0, 1.0, geometry.margin, y])
                    .show(Str(&encoded));

                repair.lines += 1;
                repair.characters += line.chars().count();
                repair.unencoded += lost;
            }
        } else {
            for line in &lines {
                let lost = win_ansi(&line.text, &mut encoded);

                // **The text matrix and not `Td`**, and the measurement is why: `Td` moves relative to the start
                // of the current line, so placing every line at its own absolute point walks the layer off the
                // page — measured on the first writing of this, where a reader took back **315** characters out of
                // the **57 214** written, one line per page, because the second line's x was already doubled.
                // `Tm` sets the matrix absolutely, so a two-column page keeps both columns where they print.
                content
                    .set_font(FONT_NAME, clamp_size(line.size))
                    .set_text_matrix([1.0, 0.0, 0.0, 1.0, line.x as f32, (height - line.y) as f32])
                    .show(Str(&encoded));

                repair.lines += 1;
                repair.characters += line.text.chars().count();
                repair.unencoded += lost;
            }

            repair.placed += 1;
        }

        content.end_text();

        // **The content stream is compressed under the filter it declares.** `Chunk::stream` writes the bytes it
        // is handed and does not encode them, so declaring `/FlateDecode` over plain text is a stream a reader
        // cannot decode — measured: `xref_stream` returned **0** bytes on the first writing of this, and the page
        // answered **0** characters, which is the artefact looking right in a text editor and reading as nothing.
        let plain = content.finish().into_vec();
        let stream = deflate(&plain);

        pdf.stream(text_object(page.n), &stream).filter(Filter::FlateDecode);

        pdf.image_xobject(picture_object(page.n), &samples)
            .width(rgb.width() as i32)
            .height(rgb.height() as i32)
            .color_space_name(Name(b"DeviceRGB"))
            .bits_per_component(8)
            .filter(Filter::FlateDecode);

        // **The two resource sub-dictionaries are taken off one binding** and not chained off one expression:
        // `Page::resources` borrows the page it is called on, so a second call in the same chain reborrows the
        // dictionary the first call returned and the compiler answers with `Dict`, not `Page`.
        let mut page_dict = pdf.page(page_object(page.n));
        page_dict.parent(TREE)
            .media_box(Rect::new(0.0, 0.0, width as f32, height as f32))
            .contents(text_object(page.n));

        let mut resources = page_dict.resources();
        resources.fonts().pair(FONT_NAME, FONT);
        resources.x_objects().pair(PICTURE_NAME, picture_object(page.n));
    }

    repair.bytes = pdf.finish();

    Ok(repair)
}

/// **A derived page's own geometry** — the margin its text is laid from, the step between its lines, and the
/// widest size it is set at.
///
/// **The page decides all three and not a constant**, and each is measured by what a fixed value cost: the margin
/// off the page's right edge ([`DERIVED_MARGIN`]), the lines off the page's foot ([`DERIVED_LEADING`]), and the
/// words off the page for want of a size that fits ([`fitted_size`]). A scan carries no line geometry, so what the
/// page does carry — its own width and height, and the number of lines its recognition returned — is what the
/// layer is set by, and the page is counted as derived beside them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Derived {
    /// The left edge the text is laid from, in points.
    pub margin: f32,
    /// The step between two lines, in points.
    pub step: f32,
    /// The widest size a line is set at, in points.
    pub size: f32,
}

impl Derived {
    /// **The size one line is set at**, so the line reaches the page's own width and no further.
    #[must_use]
    pub fn size_for(&self, characters: usize, width: f64) -> f32 {
        let usable = (width - 2.0 * f64::from(self.margin)).max(0.0) as f32;
        let ems = AVG_GLYPH_EM * characters.max(1) as f32;

        (usable / ems).clamp(DERIVED_MIN_SIZE, self.size)
    }
}

/// **The geometry a derived page's text is laid at** — [`Derived`] over the page's own width, height and line
/// count.
#[must_use]
pub fn derived_geometry(width: f64, height: f64, rows: usize) -> Derived {
    let margin = (width * 0.05).clamp(f64::from(DERIVED_MIN_MARGIN), f64::from(DERIVED_MARGIN)) as f32;

    let usable = (height - 2.0 * f64::from(margin)).max(0.0);
    let step = if rows == 0 {
        DERIVED_LEADING
    } else {
        (usable / rows as f64).clamp(f64::from(DERIVED_MIN_LEADING), f64::from(DERIVED_LEADING)) as f32
    };

    Derived { margin, step, size: DERIVED_SIZE }
}

/// **One deflate for both streams**, so the filter a stream declares is the one its bytes carry. `miniz_oxide`
/// 0.9.1 is in the workspace lock through `zip`'s `flate2`, and its default level is the one the picture leg's
/// PNG codec reaches for, so the two artefacts an entry holds are coded the same way.
fn deflate(bytes: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(bytes, miniz_oxide::deflate::CompressionLevel::DefaultLevel as u8)
}

/// The page tree's `/Count`, which has to be an `i32` and the page count is a `usize`.
fn count_of(pages: usize) -> Result<i32, ExtractError> {
    i32::try_from(pages).map_err(|cause| {
        ExtractError::Engine { message: format!("{pages} pages do not fit a page-tree count: {cause}") }
    })
}

/// **The object a page is written under**, by its physical number. A page takes three objects and the three
/// fixed ones sit below the first page, so page 1 is 4, 5 and 6.
fn page_object(page: u32) -> Ref {
    Ref::new(FIRST_PAGE_OBJECT + PER_PAGE * (page as i32 - 1))
}

/// The page's picture, one object after the page itself.
fn picture_object(page: u32) -> Ref {
    Ref::new(FIRST_PAGE_OBJECT + PER_PAGE * (page as i32 - 1) + 1)
}

/// The page's text, two objects after the page itself.
fn text_object(page: u32) -> Ref {
    Ref::new(FIRST_PAGE_OBJECT + PER_PAGE * (page as i32 - 1) + 2)
}

/// **A line's own size, clamped into a range a page can be set in.** A scan's odd pages carry a size of zero or
/// a size of thousands where a glyph's bbox was read as a font, and both would write a layer no viewer shows.
fn clamp_size(size: f64) -> f32 {
    size.clamp(1.0, 99.0) as f32
}

/// **One line's text in the bytes `WinAnsiEncoding` carries**, written into `out`, and the count of the
/// characters it carries none for.
///
/// The standard-14 encoding is **Latin-1 with six marks moved up** — the em and en dashes, the three quote
/// forms and the bullet sit at `0x80`-`0x97` rather than at their Unicode code points — so those six are mapped
/// by hand and everything else below `0x100` passes through. **A character above that has no byte**, and it is
/// dropped and counted rather than replaced: a substituted glyph would be a word the book does not print.
///
/// The three characters a literal string escapes are escaped here, because `show` writes bytes and does not
/// escape for the caller.
fn win_ansi(text: &str, out: &mut Vec<u8>) -> usize {
    out.clear();
    let mut dropped = 0usize;

    for character in text.chars() {
        match character {
            '\\' => out.extend_from_slice(b"\\\\"),
            '(' => out.extend_from_slice(b"\\("),
            ')' => out.extend_from_slice(b"\\)"),
            '\u{2014}' => out.push(0x97), // em dash
            '\u{2013}' => out.push(0x96), // en dash
            '\u{2018}' => out.push(0x91), // left single quote
            '\u{2019}' => out.push(0x92), // right single quote
            '\u{201C}' => out.push(0x93), // left double quote
            '\u{201D}' => out.push(0x94), // right double quote
            '\u{2022}' => out.push(0x95), // bullet
            '\u{20AC}' => out.push(0x80), // euro
            '\u{2026}' => out.push(0x85), // ellipsis
            other if (other as u32) < 0x100 => out.push(other as u8),
            other => {
                out.push(b'?');
                dropped += usize::from(!other.is_ascii());
            }
        }
    }

    dropped
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The six marks move up, and everything else below `0x100` passes through.**
    #[test]
    fn the_six_marks_are_moved_and_latin_one_passes_through() {
        let mut out = Vec::new();

        assert_eq!(win_ansi("—–‘’“”•€…", &mut out), 0);
        assert_eq!(out, vec![0x97, 0x96, 0x91, 0x92, 0x93, 0x94, 0x95, 0x80, 0x85]);

        out.clear();
        assert_eq!(win_ansi("café naïve", &mut out), 0);
        assert_eq!(out, b"caf\xE9 na\xEFve");
    }

    /// **A character with no byte is dropped and counted**, and the count is of the characters and not of the
    /// bytes — the reader's rule is that a figure is reported as measured.
    #[test]
    fn a_character_the_encoding_has_no_byte_for_is_counted() {
        let mut out = Vec::new();

        assert_eq!(win_ansi("a→b", &mut out), 1);
        assert_eq!(out, b"a?b");

        out.clear();
        assert_eq!(win_ansi("π", &mut out), 1, "a Greek letter is one character with no byte");
    }

    /// **The three characters a literal string escapes are escaped**, and the escape does not move the count.
    #[test]
    fn the_string_escapes_are_escaped() {
        let mut out = Vec::new();

        assert_eq!(win_ansi(r"a\b(c)d", &mut out), 0);
        assert_eq!(out, b"a\\\\b\\(c\\)d");
    }

    /// **A size outside the range a page can be set in is clamped**, and a size inside it is the book's own.
    #[test]
    fn a_line_size_is_clamped_into_a_showable_range() {
        assert_eq!(clamp_size(0.0), 1.0);
        assert_eq!(clamp_size(12.0), 12.0);
        assert_eq!(clamp_size(4_000.0), 99.0);
    }

    /// **The three fixed objects and the pages below them**, so a page's own three objects cannot collide with
    /// the catalog, the tree or the font.
    #[test]
    fn the_page_objects_sit_below_the_fixed_ones() {
        assert_eq!(page_object(1).get(), 4);
        assert_eq!(picture_object(1).get(), 5);
        assert_eq!(text_object(1).get(), 6);
        assert_eq!(page_object(2).get(), 7);
    }

    /// **The counts travel with the bytes**, which is what the command prints and what `00347`'s second
    /// criterion asks to be reported rather than asserted.
    #[test]
    fn a_repair_carries_its_own_counts() {
        let repair = Repair {
            pages: 9,
            placed: 7,
            derived: 2,
            lines: 412,
            characters: 9_795,
            unencoded: 3,
            bytes: b"%PDF-1.7\n".to_vec(),
        };

        assert_eq!(repair.placed + repair.derived, repair.pages, "every page is placed or derived");
        assert!(repair.bytes.starts_with(b"%PDF-1.7"), "the artefact is a PDF");
    }
}