//! Which pictures a page carries, and the bytes of the ones that travel (task `00287`).
//!
//! `00286` step 1 measured the library and found **88.6 % of its image objects are not pictures** — 7 476 of
//! 9 688 are whole pages stored as one image and 1 107 are rules. So this module's first concern is not
//! extraction but **exclusion**: a plate that travels has to be told apart from a page scan and from a band,
//! and the bar that does it is **coverage**, the image's placed size against the page's physical size.
//!
//! The bars are `00286`'s, measured over thirteen books with `pdfimages -list` and `pdfinfo`, and the reason
//! coverage is the first one is recorded there: classifying on area and colour alone returned `line-art` 7 110
//! as the largest class, and that was a **scanned page** — Spinoza's `6592×5120`, one component, one bit per
//! component, at 600 ppi. A scan and a plate are both large.
//!
//! **The geometry is the ink signature and not the content.** `00286` step 2 looked at the representatives:
//! the `line-art` page was a 1932 **poster** with halftone continuous tone, and the `photograph` page was a
//! book cover. So `Kind` here says what the ink is, and what the picture *means* is leg D's question
//! (`00290`), not this module's.
//!
//! Pdfium has the objects — `pdfium-render` 0.9.7 exposes `PdfPageObject::Image` and
//! `PdfPageImageObject::get_raw_bitmap()` — so no second reader is bound and the extraction is in process,
//! the same standing `00284` gave the OCR leg.
//!
//! **The objects are not all at the top level.** A book that stamps its pictures through a form XObject
//! reports **one `XObjectForm` per page and no `Image`**, so the walk descends (`images_in`, bounded by
//! [`FORM_DEPTH`]). *Science of Everyday Things - Volume 2* is the measured case: `pdfimages -list` finds
//! **145** images over 144 pages and the top-level walk found **none**.
//!
//! **`as_rgba_bytes()` is not what its name says, and the rows are not all the width.** It converts BGR, BGRx
//! and BGRA and returns a **greyscale buffer unchanged**, one byte per pixel (`src/pdf/bitmap.rs:314`), so
//! [`four_per_pixel`] does the normalisation here and [`Plate`]'s byte contract — `width × height × 4` —
//! holds for every plate. Measured over *Netter Atlas*: the four-channel plates come back at exactly
//! `width × height × 4` with the stride `width × 4`, and the greyscale ones come back at `width × height` —
//! **228 480** for a 408×560 plate — or longer than that when Pdfium pads the row, **208 320** for a
//! 370×560 plate whose stride is 372. The first encoding pass failed on both rather than writing a
//! wrong-sized PNG, which is what the measurement over a real book was for.

use pdfium_render::prelude::{
    PdfDocument, PdfPage, PdfPageImageObject, PdfPageObject, PdfPageObjects, PdfPageObjectsCommon, PdfRect,
    PdfRenderConfig,
};

use crate::engine::{crops, locate, native};
use crate::error::ExtractError;

/// An image is the page when it covers at least this much of it. `00286` step 1's bar.
pub const SCAN_COVERAGE: f64 = 0.80;

/// A side under this many pixels is a rule, a band or a spacer. `00286` step 1's bar: 1 101 of the library's
/// 1 107 rules are `330×16` indexed strips, and *Netter's* are `922×49`.
pub const RULE_SIDE: i32 = 64;

/// Under this many pixels squared there is no readable glyph in it, so an emblem is an icon and not a figure.
pub const ICON_AREA: i64 = 4_096;

/// Below this many dots per inch the plate is a blur candidate. `00286` measured *Netter's* 799 plates at
/// 109–146 ppi against a 200 dpi print target, which is what `realesrgan` is for.
pub const BLUR_PPI: f32 = 150.0;

/// **The scale a page is rendered at when it is read back** (task `00290` step 2), and it is the layout leg's own
/// number — `layout::DEFAULT_SCALE`, **2.0**, against a 72 dpi page, so **144 dpi**. The two legs look at the same
/// page and must look at it the same way: a read-back taken at another resolution would compare a page against a
/// rendering of it that the pipeline never produced. A call may pass another scale; this is the one the read-back
/// route uses.
pub const PAGE_READ_SCALE: f32 = 2.0;

/// How deep a form XObject is descended into. A form that contains itself would recurse forever, so the
/// bound turns a cyclic document into a shallow read rather than a hung run; four levels is deeper than any
/// page in the library nests (`00287` measured *Science of Everyday Things* one level down).
const FORM_DEPTH: usize = 4;

/// What an image object on a page is, by its ink and its coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The image **is** the page — coverage at or above [`SCAN_COVERAGE`]. `00287` step 5 decides whether it
    /// becomes the page render or the recognised text; this module only says which it is.
    PageScan,

    /// A picture worth carrying: a diagram, a plate, a poster, a photograph.
    Figure,

    /// An emblem, small enough that a description adds nothing (`00286` step 4 chooses leg A alone for it).
    Icon,

    /// A rule, a band or a spacer. **Not a picture**, and `00286` step 4 excludes it — leg A's floor has to
    /// drop these or the polished markdown fills with bands.
    Rule,
}

impl Kind {
    /// The name a report prints, in the register `crates/chunk`'s `Kind::name` uses.
    pub fn name(&self) -> &'static str {
        match self {
            Self::PageScan => "page_scan",
            Self::Figure => "figure",
            Self::Icon => "icon",
            Self::Rule => "rule",
        }
    }
}

/// **Which edge of a page a band is cut from** — a break falls at the foot of one page and the head of the next
/// (task `00403`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// The page's foot, where a page runs out.
    Foot,
    /// The page's head, where a page opens.
    Head,
}

/// **Where a phrase stands in a book** (task `00367`) — the page, the block it fills, and the page's own copy of it.
///
/// The three travel together because the repair needs all three: the page says which leaf the word is on, the block
/// is what the crop is cut from, and the printed text is what the model is shown beside the chapter's own line.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// The 1-based page the phrase was found on.
    pub page: u32,
    /// The block of lines it stands in, measured from the page's top-left, in points.
    pub rect: crops::Rect,
    /// The characters the page prints inside that block.
    pub printed: String,
}

/// One image object on one page, with the geometry its class was decided on.
#[derive(Debug, Clone, PartialEq)]
pub struct Plate {
    /// The physical page, 1-based, the same numbering `PageFacts::n` and `map.yaml` carry.
    pub page: u32,

    /// The object's position **among the page's image objects**, 0-based. [`extract`] takes the same index,
    /// so the two agree without a second walk.
    pub index: usize,

    pub width: i32,
    pub height: i32,

    /// The image's own horizontal resolution, which is what makes the placed size computable.
    pub dpi: f32,

    /// The placed area over the page's area. `None` when the page's size or the dpi is unavailable, and
    /// recorded as such rather than defaulted — a coverage of 0.0 would read as "covers nothing".
    pub coverage: Option<f64>,

    pub kind: Kind,

    /// **The picture's own fingerprint** — a [`FINGERPRINT_SIDE`]×[`FINGERPRINT_SIDE`] grid of box averages,
    /// every cell above or below the picture's own mean, packed as [`FINGERPRINT_WORDS`] 64-bit words
    /// ([`fingerprint`]).
    ///
    /// [`BLANK`] for a plate that carries no picture, because a rule and a page scan are never compared and the
    /// fingerprint is only read for a plate that travels. The cost stays where [`Catalog::open`] put it:
    /// **9 688 image objects over the library and 147 of them travel**, so the pixels are read for the 147
    /// and not for the 9 688.
    ///
    /// **Four words and not one**, and the measurement is why: the grid is **256** cells, so a `u64` holds a
    /// quarter of it and `1u64 << index` overflows past cell 63. It panicked in debug and **wrapped in
    /// release**, which is worse — the first run of the rule took **82** of **147** pictures as the page's
    /// design against the **55** the grid measures, because three quarters of every fingerprint were zeros.
    pub fingerprint: [u64; FINGERPRINT_WORDS],
}

/// **The fingerprint of a plate that carries no picture.** A rule and a page scan are never compared, so the
/// blank is a value and not an absent one.
pub const BLANK: [u64; FINGERPRINT_WORDS] = [0; FINGERPRINT_WORDS];

/// The side of the fingerprint grid.
///
/// **16 is the measure the book's own design was found with.** *Science of Everyday Things* prints one
/// ornament across 54 pages at four sizes, and at this grid the **147** pictures collapse to **94**
/// fingerprints of which the ornament accounts for **38 + 17 = 55** — the same **55** files an independent
/// mean-luminance reading picks (every one at **252.4**, the darkest figure at **238.9**).
pub const FINGERPRINT_SIDE: usize = 16;

/// **How many 64-bit words the grid needs** — 256 cells over 64 bits, so four and not one.
pub const FINGERPRINT_WORDS: usize = FINGERPRINT_SIDE * FINGERPRINT_SIDE / 64;

/// **A picture's own fingerprint**, scale-invariant, and the measurement is why.
///
/// The same artwork printed at four different sizes is four different byte strings, so SHA-256 finds **three**
/// repeated images and **54** pictures on this book and misses the 1200×1200 cover crop — **55** is the number
/// and **54** is what a byte hash reaches. Averaging the picture down to a fixed grid first makes the crop
/// irrelevant: the cells are the picture's own shape at any size.
///
/// **The threshold is the picture's own mean**, not a constant, so a pale ornament and a dark photograph are
/// each read against themselves and neither is mistaken for the other by exposure.
#[must_use]
pub fn fingerprint(rgba: &[u8], width: usize, height: usize) -> [u64; FINGERPRINT_WORDS] {
    let side = FINGERPRINT_SIDE;

    if width == 0 || height == 0 || rgba.len() < width * height * 4 {
        return BLANK;
    }

    let mut sums = [0u64; FINGERPRINT_SIDE * FINGERPRINT_SIDE];
    let mut counts = [0u64; FINGERPRINT_SIDE * FINGERPRINT_SIDE];

    for row in 0..height {
        let band = (row * side) / height;

        for column in 0..width {
            let at = (row * width + column) * 4;
            let grey = u64::from(rgba[at]) * 299 + u64::from(rgba[at + 1]) * 587 + u64::from(rgba[at + 2]) * 114;
            let cell = band * side + (column * side) / width;

            sums[cell] += grey / 1_000;
            counts[cell] += 1;
        }
    }

    let cells: Vec<u64> = sums
        .iter()
        .zip(counts.iter())
        .map(|(sum, count)| if *count == 0 { 255 } else { sum / count })
        .collect();

    let mean: u64 = cells.iter().sum::<u64>() / u64::try_from(side * side).unwrap_or(1);

    let mut words = BLANK;

    for (index, value) in cells.iter().enumerate() {
        if *value > mean {
            words[index / 64] |= 1u64 << (index % 64);
        }
    }

    words
}

impl Plate {
    /// Whether the plate is below a print-quality resolution, which is `realesrgan`'s case (`00286` step 4).
    pub fn blurry(&self) -> bool {
        self.dpi < BLUR_PPI
    }

    /// Whether this plate travels into the archive. `00287` step 3's question, and the one `00286` step 4
    /// answered per class: a page scan becomes a render or a recognised text, a rule is dropped, and an icon
    /// and a figure both travel.
    pub fn travels(&self) -> bool {
        matches!(self.kind, Kind::Figure | Kind::Icon)
    }

    /// The file name this plate is archived under: page first, then position. `00287` step 2 names figures
    /// "by page and position", and the zero-padded page keeps a 39 883-page collected works sortable.
    pub fn name(&self) -> String {
        format!("p{:05}-{:02}", self.page, self.index)
    }
}

/// One open document, its pages' plates, and the bytes of the ones that travel.
///
/// The seam `00287` builds on: a caller asks for a book and gets the plates, and the Pdfium document,
/// the page walk and the bitmap normalisation stay inside. `native::pdfium()` is `&'static`, so the
/// document outlives the call that opened it and a catalog can be held across a whole ingest.
pub struct Catalog<'a> {
    document: PdfDocument<'a>,
    plates: Vec<Plate>,
}

impl<'a> Catalog<'a> {
    /// Classify every image object on every page. Geometry only — `00286` step 1 measured 9 688 objects
    /// over thirteen books, and a caller that only needs the classes should not pay for their pixels.
    pub fn open(source: &std::path::Path) -> Result<Self, ExtractError> {
        let pdfium = native::pdfium()?;
        let document = pdfium
            .load_pdf_from_file(source, None)
            .map_err(|cause| ExtractError::Engine { message: format!("{} could not be loaded: {cause}", source.display()) })?;

        let pages = document.pages();
        let mut plates: Vec<Plate> = Vec::new();
        for index in pages.as_range() {
            let page = pages
                .get(index)
                .map_err(|cause| ExtractError::Engine { message: format!("page {} could not be loaded: {cause}", index + 1) })?;
            plates.extend(classify(&page, (index + 1) as u32));
        }

        Ok(Self { document, plates })
    }

    /// Every plate, in page order and then by position on the page.
    pub fn plates(&self) -> &[Plate] {
        &self.plates
    }

    /// The plates `00287` step 3 archives: a figure or an icon, and not a page scan or a rule.
    pub fn traveling(&self) -> impl Iterator<Item = &Plate> {
        self.plates.iter().filter(|plate| plate.travels())
    }

        /// The archived artefact: the plate as a PNG, which is what the chunk references and what the
    /// ebook embeds (`00287` steps 3 and 4). `00286` step 4 excludes the rules and the page scans from
    /// this set, so the encoded bytes are only ever produced for a plate that travels.
    pub fn png(&self, plate: &Plate) -> Result<Vec<u8>, ExtractError> {
        let rgba = self.bytes(plate)?;
        // The count is taken before the move: `from_raw` owns the buffer, and a closure borrowing it
        // after the move is the error the first writing of this made.
        let pixels = rgba.len() / 4;
        let picture = image::RgbaImage::from_raw(plate.width as u32, plate.height as u32, rgba)
            .ok_or_else(|| ExtractError::Engine {
                message: format!("{pixels} pixels were handed over for a {}×{} plate", plate.width, plate.height),
            })?;
        let mut out: Vec<u8> = Vec::new();
        picture
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .map_err(|cause| ExtractError::Engine { message: format!("the plate could not be encoded: {cause}") })?;
        Ok(out)
    }

/// The bytes of one plate, **RGBA — four per pixel whatever the source is**. The length is the plate's
    /// size times four and a caller can check it without decoding anything, which is what
    /// [`extract`] holds and what [`Catalog::png`] builds on.
    pub fn bytes(&self, plate: &Plate) -> Result<Vec<u8>, ExtractError> {
        let pages = self.document.pages();
        let page = pages
            .get(plate.page as i32 - 1)
            .map_err(|cause| ExtractError::Engine { message: format!("page {} could not be loaded: {cause}", plate.page) })?;
        extract(&page, plate.index)
    }

    /// **The page as a PNG, rendered** (task `00290` step 2) — the whole page at [`PAGE_READ_SCALE`], for a leg that
    /// reads the page back rather than the pictures standing on it.
    ///
    /// **The render belongs to this seam and not to a second one.** [`Catalog`]'s stated contract is that the Pdfium
    /// document, the page walk and the bitmap normalisation stay inside, and both are already here: a second module
    /// would re-load the document — `native::pdfium()` is `&'static`, but the *load* is the cost, which is why
    /// `00284` step 4 opened the reader once and not per page — and would carry its own copy of
    /// [`four_per_pixel`] and of the PNG encode.
    ///
    /// **The normalisation runs before the encoder and not after it**, because `as_rgba_bytes()` leaves a greyscale
    /// page greyscale (the measurement this file's head records: **228 480** bytes for a 408×560 plate, one byte per
    /// pixel), so a page would otherwise encode at a quarter of its own pixel count.
    pub fn page_png(&self, page: u32, scale: f32) -> Result<Vec<u8>, ExtractError> {
        let (rgba, width, height) = self.render(page, scale)?;

        // The count is taken before the move, for the same reason [`png`] takes it: `from_raw` owns the buffer.
        let pixels = width * height;
        let picture = image::RgbaImage::from_raw(width as u32, height as u32, rgba).ok_or_else(|| {
            ExtractError::Engine { message: format!("{pixels} pixels were handed over for a {width}×{height} page") }
        })?;

        let mut out: Vec<u8> = Vec::new();
        picture
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .map_err(|cause| ExtractError::Engine { message: format!("page {page} could not be encoded: {cause}") })?;

        Ok(out)
    }

    /// **The page's own size, in points** (task `00347`, the repaired scan). A text layer is placed in the page's
    /// point space, so the page the layer lands on has to answer its own width and height rather than have one
    /// assumed for the book.
    ///
    /// **The same seam and not a second reader**, for the reason [`Catalog::page_png`] gives: the document, the page
    /// walk and the normalisation stay inside `Catalog`, and `pdfium-render` reports the size off the page it already
    /// holds — [`band`] reads it the same way.
    pub fn page_size(&self, page: u32) -> Result<(f64, f64), ExtractError> {
        let pdf_page = self.page(page)?;

        Ok((f64::from(pdf_page.width().value), f64::from(pdf_page.height().value)))
    }

    /// **Every page's lines with their typography**, read with the word list the break byte is resolved against
    /// (task `00347`, the repaired scan). A text layer is placed at the line it came from, so the position travels
    /// with the text and not beside it — [`LineFacts`] carries `x` and `y` in the page's own points.
    ///
    /// **One read of one document**, for the reason `read.rs` gives: a page's words cannot differ between two
    /// readings, so the whole-book read and the narrowed ones share one list and one pass.
    pub fn evidence(&self, words: &std::collections::HashSet<String>) -> Result<crate::engine::read::Evidence, ExtractError> {
        crate::engine::read::read_with(&self.document, words)
    }

    /// **The OCR leg over pages already read**, in place, returning the pages that received recognised text
    /// (task `00347`, the repaired scan). A page with no text layer has no lines to place, and the scan is repaired by
    /// giving it the text the recognition leg reads off its picture — [`ocr::apply`] is the same call the ingest
    /// pass runs, so the two cannot drift.
    pub fn recognise(
        &self,
        pages: &mut [crate::engine::map::PageFacts],
        policy: &ocr::Policy,
    ) -> Result<Vec<u32>, ExtractError> {
        crate::engine::ocr::apply(&self.document, pages, policy)
    }

    /// **The band at a page's edge** (task `00403`) — the foot of one page and the head of the next, which is where a
    /// break falls.
    ///
    /// **The edge and not a phrase search**, and the measurement is why: `locate_on` takes the **first** page and the
    /// first block that prints the phrase, so a pair whose head half is the **last** word of the page was cropped from
    /// wherever that word first appeared — measured on the reader's own pair, page 240 prints `quick` and the search
    /// returned the block it prints in first, which is not the block the break runs out of. A break is a fact about a
    /// page's **edge**, so the band is cut from the edge and the page decides where it is.
    pub fn band(&self, page: u32, edge: Edge, share: f32) -> Result<crops::Preparation, ExtractError> {
        let pdf_page = self.page(page)?;

        let height = f64::from(pdf_page.height().value);
        let width = f64::from(pdf_page.width().value);

        let band = height * f64::from(share.clamp(0.0, 1.0));

        let rect = crops::Rect {
            x: 0.0,
            y: if edge == Edge::Head { 0.0 } else { height - band },
            width,
            height: band,
        };

        self.region(page, &rect)
    }

    /// **One region of a page, cut, measured and sharpened** (task `00403`) — the preparation a stacked picture is
    /// built from, and the one [`region_png`] encodes. **The cut is one leg and the two answers are two**, because a
    /// picture of two pages needs the preparation of each and not an encoded file of each.
    pub fn region(&self, page: u32, rect: &crops::Rect) -> Result<crops::Preparation, ExtractError> {
        let (rgba, width, height) = self.render(page, crops::READ_SCALE)?;

        crops::prepare(&rgba, width, height, rect, crops::READ_SCALE)
            .ok_or_else(|| ExtractError::Engine { message: format!("the region of page {page} fell outside the page") })
    }

    /// **One region of a page, cut and sharpened to the reading calibration** (task `00367`) — the crop the vision
    /// pass reads, at [`crops::READ_DPI`], with the mask strength taken from the crop's own measurement.
    ///
    /// **The crop is the lever and not the resolution**, which is the measurement this rests on: three images of
    /// one caption — 300 dpi plain, 300 dpi sharpened, and 150 dpi plain — were each read by a strong and a weak
    /// model and **all six reads were correct**, while reading the *whole page* at 150 dpi returned **5** for the
    /// page's **5.52**. So the region is cut before anything is measured, and [`crops::prepare`] takes the crop it
    /// is given.
    ///
    /// **The render is shared and not repeated**, for the reason [`page_png`] records: the load is the cost, so a
    /// region read runs through [`render`] and not through a second document.
    pub fn region_png(&self, page: u32, rect: &crops::Rect) -> Result<Vec<u8>, ExtractError> {
        let prepared = self.region(page, rect)?;

        let pixels = prepared.width * prepared.height;
        // `LumaImage` is behind a feature this crate does not enable, so the buffer is built from the
        // primitive and the encoder that is on.
        let picture = image::ImageBuffer::<image::Luma<u8>, Vec<u8>>::from_raw(
            prepared.width as u32,
            prepared.height as u32,
            prepared.grey,
        )
            .ok_or_else(|| {
                ExtractError::Engine {
                    message: format!("{pixels} pixels were handed over for a {}×{} region", prepared.width, prepared.height),
                }
            })?;

        let mut out: Vec<u8> = Vec::new();
        picture
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .map_err(|cause| ExtractError::Engine { message: format!("page {page}'s region could not be encoded: {cause}") })?;

        Ok(out)
    }

    /// **One phrase of a page, cut and sharpened to the reading calibration** (task `00367`) — the crop a repair
    /// pass reads, found by the page's own search and not by a coordinate a caller supplies.
    ///
    /// **The page finds its own words**, which is what makes the crop deterministic. [`locate`] asks Pdfium where
    /// the page prints a phrase and returns the box it fills, so no caller carries a rectangle across the seam and
    /// nothing here loops over guesses. A phrase the page prints nowhere answers `None`, and that is a fact worth
    /// reporting: the chapter's text and the page disagree, which is the defect the repair pass exists for.
    pub fn phrase_png(&self, page: u32, needle: &str) -> Result<Option<Vec<u8>>, ExtractError> {
        let Some(found) = self.locate_on(&[page], needle)? else { return Ok(None) };

        self.region_png(found.page, &found.rect).map(Some)
    }

    /// **The first page of a list that prints a phrase**, with the block it stands in and the characters the page
    /// prints there (task `00367`).
    ///
    /// **The chapter's page list decides where to look, and the page decides whether it is there.** A chapter carries
    /// a range off `map.yaml`, so the search is over the pages the book already claims and not over the whole
    /// document — the same list the reader's rule names, *"the page is chosen by matching the flagged words against
    /// the chapter's page list"*. The first page that prints the word answers, in the chapter's own order, which is
    /// why the result is deterministic and not a score.
    ///
    /// **The text layer is the cheap test and the search is the true one.** A page is asked whether it prints the
    /// word at all before it is searched for a box, because a search over every page of a chapter would run the
    /// Pdfium walk per page per word. The two readings are the same reading: `all()` is the text the search runs on.
    pub fn locate_on(&self, pages: &[u32], needle: &str) -> Result<Option<Found>, ExtractError> {
        let trimmed = needle.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        let wanted = trimmed.to_lowercase();

        for &page in pages {
            let pdf_page = self.page(page)?;
            let text = pdf_page
                .text()
                .map_err(|cause| ExtractError::Engine { message: format!("page {page} has no text layer: {cause}") })?;

            if !text.all().to_lowercase().contains(&wanted) {
                continue;
            }

            let height = pdf_page.height().value as f64;
            let Some(rect) = locate::block(&text, trimmed, height)? else { continue };

            // The page's own copy of the block, read back out of the box the search settled on.
            let printed = text.inside_rect(PdfRect::new_from_values(
                (height - rect.y - rect.height) as f32,
                rect.x as f32,
                (height - rect.y) as f32,
                (rect.x + rect.width) as f32,
            ));

            return Ok(Some(Found { page, rect, printed }));
        }

        Ok(None)
    }

    /// One page of the document, by its 1-based number.
    fn page(&self, page: u32) -> Result<pdfium_render::prelude::PdfPage<'_>, ExtractError> {
        let index = i32::try_from(page.saturating_sub(1)).unwrap_or(0);
        self.document
            .pages()
            .get(index)
            .map_err(|cause| ExtractError::Engine { message: format!("page {page} could not be loaded: {cause}") })
    }

    /// One page rendered at `scale`, as **four channels per pixel** with its size — the seam both readers above
    /// stand on, so the page walk and [`four_per_pixel`] stay in one place.
    fn render(&self, page: u32, scale: f32) -> Result<(Vec<u8>, usize, usize), ExtractError> {
        let index = i32::try_from(page.saturating_sub(1)).unwrap_or(0);
        let pdf_page = self
            .document
            .pages()
            .get(index)
            .map_err(|cause| ExtractError::Engine { message: format!("page {page} could not be loaded: {cause}") })?;

        let config = PdfRenderConfig::new()
            .set_target_width((pdf_page.width().value * scale) as i32)
            .set_target_height((pdf_page.height().value * scale) as i32);

        let bitmap = pdf_page
            .render_with_config(&config)
            .map_err(|cause| ExtractError::Engine { message: format!("page {page} could not be rendered: {cause}") })?;

        let width = bitmap.width().max(0) as usize;
        let height = bitmap.height().max(0) as usize;
        let rgba = four_per_pixel(bitmap.as_rgba_bytes().to_vec(), width, height);

        Ok((rgba, width, height))
    }
}

/// Every image object the page carries, **including the ones inside a form XObject**, in the order the walk
/// finds them.
///
/// Pdfium reports a page's objects as they are written, and a book that stamps its pictures through a form
/// shows **one `XObjectForm` per page and no `Image` at all** at the top level. Measured 2026-12-15 on
/// *Science of Everyday Things - Volume 2*: `pdfimages -list` reports **145 `image` and 2 `stencil`** objects
/// over 144 pages, and the top-level walk found **one object per page, classified 0** — so the first pass of
/// `00287` cited no figures on a book that is 145 pictures deep. `pdfimages` descends; `classify` did not.
///
/// [`FORM_DEPTH`] bounds the recursion; a form holding itself would otherwise never return.
///
/// Two functions and not one generic: `PdfPageObjectsCommon` is implemented **by value** (`common.rs:376`)
/// while `page.objects()` hands back `&PdfPageObjects`, and neither collection is `Copy`, so a borrow cannot
/// be moved into a generic. Both collections carry the same inherent `as_range()` / `get(index)`, which is
/// the whole interface needed.
fn images_in<'a>(objects: &PdfPageObjects<'a>, depth: usize) -> Vec<PdfPageImageObject<'a>> {
    let mut found: Vec<PdfPageImageObject<'a>> = Vec::new();
    for index in objects.as_range() {
        let Ok(object) = objects.get(index) else { continue };
        gather(object, depth, &mut found);
    }
    found
}

fn gather<'a>(object: PdfPageObject<'a>, depth: usize, found: &mut Vec<PdfPageImageObject<'a>>) {
    match object {
        PdfPageObject::Image(image) => found.push(image),
        PdfPageObject::XObjectForm(form) if depth > 0 => {
            for index in form.as_range() {
                let Ok(child) = form.get(index) else { continue };
                gather(child, depth - 1, found);
            }
        }
        _ => {}
    }
}

/// Every image object on the page, classified.
///
/// The walk is [`images_in`], so a figure stamped through a form is classified like one drawn on the page.
/// `PageFacts::images` in `read.rs` still counts the **top level only**, because it is the parity contract
/// and the parity jobs diff it byte for byte — the two counts therefore disagree on a form-wrapped book, and
/// that disagreement is recorded in `00287` rather than papered over here.
pub fn classify(page: &PdfPage<'_>, number: u32) -> Vec<Plate> {
    let objects = page.objects();
    let page_area = page_area(page);

    let mut plates: Vec<Plate> = Vec::new();
    for image in images_in(objects, FORM_DEPTH) {
        let (width, height) = match (image.width(), image.height()) {
            (Ok(width), Ok(height)) => (width, height),
            _ => continue,
        };
        let dpi = image.horizontal_dpi().unwrap_or(0.0);
        let coverage = page_area.zip(nonzero(dpi)).map(|(area, resolution)| placed(area, width, height, resolution));
        let kind = kind_of(width, height, coverage);

        // **The pixels are read for the plates that travel and for no other** (task `00339`, the reader,
        // 2026-12-18). `00286` step 1 measured 9 688 image objects over the library and 88.6 % of them as not
        // pictures, so reading every object's bytes to fingerprint it would cost 9 688 decodes to answer a
        // question about 147. A plate that does not travel carries `0` and is never compared.
        let fingerprint = match kind {
            Kind::Figure | Kind::Icon => extract(page, plates.len())
                .ok()
                .map(|rgba| fingerprint(&rgba, usize::try_from(width).unwrap_or(0), usize::try_from(height).unwrap_or(0)))
                .unwrap_or(BLANK),
            Kind::PageScan | Kind::Rule => BLANK,
        };

        plates.push(Plate {
            page: number,
            index: plates.len(),
            width,
            height,
            dpi,
            coverage,
            kind,
            fingerprint,
        });
    }
    plates
}

/// Four bytes per pixel whatever the source is, and **the padded rows stripped**.
///
/// **`as_rgba_bytes()` is not what its name says for a greyscale image.** `pdfium-render` 0.9.7's
/// `PdfBitmapFormat::Gray => bytes` (`src/pdf/bitmap.rs:314`) hands the buffer back **unchanged**, one byte
/// per pixel, and every other format goes through a conversion — and the crate's own `as_image` builds a
/// `GrayImage::from_raw(width, height, bytes)` on the same assumption, so neither of them copes with a
/// padded row.
///
/// Measured over *Netter Atlas*, two buffers and two failures. The four-channel plates are already right:
/// `925×1183 → 4 377 100 bytes`, `68×75 → 20 400`, `900×280 → 1 008 000`, each **`width × height × 4`** with
/// the stride exactly `width × 4`. The greyscale ones are not, and they fail in two different ways:
///
/// | Plate | Size | Buffer | What it is |
/// |---|---|---|---|
/// | `p02317-00` | 408×560 | 228 480 | `408 × 560` — grey, **tight** |
/// | `p02322-00` | 370×560 | 208 320 | `372 × 560` — grey, **stride 372 for width 370** |
///
/// So the row stride is not the width, and `raw.len() != width * height` — the first writing of this test's
/// fix — left the padded buffer untouched and `png` failed on it with *"52 080 pixels were handed over for a
/// 370×560 plate"*. The stride is therefore derived from the buffer itself, the padding is dropped row by
/// row, and the grey is expanded to three identical channels and an opaque alpha, so **one length holds for
/// every plate** and a caller can check `width × height × 4` without knowing what the ink was.
fn four_per_pixel(raw: Vec<u8>, width: usize, height: usize) -> Vec<u8> {
    let tight = width * height;
    if raw.len() == tight * 4 {
        return raw;
    }

    let stride = raw.len() / height;
    if height == 0 || stride * height != raw.len() || stride < width {
        // Not a rectangular one-byte-per-pixel buffer — the odd case is not guessed at, and `png`'s own
        // check is the one that reports it.
        return raw;
    }

    raw.chunks(stride)
        .take(height)
        .flat_map(|row| row[..width].iter().flat_map(|grey| [*grey, *grey, *grey, 255]))
        .collect()
}

/// The bytes of one image object, RGBA, in the order [`classify`] numbered them.
///
/// Kept apart from [`classify`] on purpose: `00286` step 1 measured 9 688 objects over thirteen books, and a
/// caller that only needs the classes should not pay for 7 476 page scans' pixels.
pub fn extract(page: &PdfPage<'_>, index: usize) -> Result<Vec<u8>, ExtractError> {
    let objects = page.objects();
    let images = images_in(objects, FORM_DEPTH);
    let image = images
        .get(index)
        .ok_or_else(|| ExtractError::Engine {
            message: format!("the page carries {} image objects and no number {index}", images.len()),
        })?;

    let bitmap = image
        .get_raw_bitmap()
        .map_err(|cause| ExtractError::Engine { message: format!("the image on page {index} could not be read: {cause}") })?;
    Ok(four_per_pixel(bitmap.as_rgba_bytes(), bitmap.width() as usize, bitmap.height() as usize))
}

/// The page's own area in square inches.
fn page_area(page: &PdfPage<'_>) -> Option<f64> {
    let width = page.width().value as f64;
    let height = page.height().value as f64;
    (width > 0.0 && height > 0.0).then(|| (width / 72.0) * (height / 72.0))
}

/// A zero dpi makes the placed size infinite, and an infinite coverage would read as "the page".
fn nonzero(dpi: f32) -> Option<f64> {
    (dpi > 0.0).then(|| f64::from(dpi))
}

/// The placed area over the page's area, in square inches over square inches.
fn placed(page_area: f64, width: i32, height: i32, dpi: f64) -> f64 {
    let placed = (f64::from(width) / dpi) * (f64::from(height) / dpi);
    (placed / page_area).clamp(0.0, 1.0)
}

/// `00286` step 1's bars, in the order that made them: coverage first, because it is the only one that
/// separates a scan from a figure.
fn kind_of(width: i32, height: i32, coverage: Option<f64>) -> Kind {
    if coverage.is_some_and(|coverage| coverage >= SCAN_COVERAGE) {
        return Kind::PageScan;
    }
    let area = i64::from(width) * i64::from(height);
    if width.min(height) < RULE_SIDE || area < ICON_AREA {
        return Kind::Rule;
    }
    Kind::Figure
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_page_is_a_page_scan_and_not_a_figure() {
        // Spinoza's `6592×5120` at 600 ppi on a letter page: the first bar, and the one the
        // area-and-colour pass got wrong (`00286` step 1).
        let kind = kind_of(6_592, 5_120, Some(1.00));
        assert_eq!(kind, Kind::PageScan);
    }

    #[test]
    fn a_large_greyscale_object_is_a_figure_and_a_small_one_is_a_rule() {
        // *The Modern Theologians* p764: 1500×2195, one component, at 300 ppi — the 1932 poster.
        assert_eq!(kind_of(1_500, 2_195, Some(0.56)), Kind::Figure);
        // *Sacred Geometry*'s 330×16 indexed strips, and *Netter*'s 922×49 bands.
        assert_eq!(kind_of(330, 16, Some(0.02)), Kind::Rule);
        assert_eq!(kind_of(922, 49, Some(0.02)), Kind::Rule);
    }

    #[test]
    fn a_missing_coverage_is_not_read_as_zero() {
        // `0.0` would read as "covers nothing", which is the opposite of unknown.
        assert_eq!(kind_of(916, 1_188, None), Kind::Figure);
        assert_eq!(nonzero(0.0), None);
        assert_eq!(nonzero(150.0), Some(150.0));
    }

    #[test]
    fn the_blur_bar_is_the_one_netter_missed() {
        // *Netter's* 799 plates measured at 109–146 ppi against a 200 dpi target.
        assert!(Plate { page: 1, index: 0, width: 924, height: 1_388, dpi: 144.0, coverage: Some(0.61), kind: Kind::Figure, fingerprint: BLANK }.blurry());
        assert!(!Plate { page: 1, index: 0, width: 2_168, height: 2_589, dpi: 288.0, coverage: Some(0.80), kind: Kind::PageScan, fingerprint: BLANK }.blurry());
    }

    #[test]
    fn a_rule_does_not_travel_and_a_page_scan_does_not_either() {
        let rule = Plate { page: 45, index: 0, width: 922, height: 49, dpi: 145.0, coverage: Some(0.02), kind: Kind::Rule, fingerprint: BLANK };
        assert!(!rule.travels());
        let scan = Plate { page: 1, index: 0, width: 6_592, height: 5_120, dpi: 600.0, coverage: Some(1.00), kind: Kind::PageScan, fingerprint: BLANK };
        assert!(!scan.travels());
        let figure = Plate { page: 184, index: 0, width: 916, height: 1_188, dpi: 144.0, coverage: Some(0.56), kind: Kind::Figure, fingerprint: BLANK };
        assert!(figure.travels());
    }

    #[test]
    fn the_name_sorts_a_page_before_a_position() {
        // `00287` step 2 names figures by page and position, and the page is zero-padded so a
        // 39 883-page collected works still sorts.
        assert_eq!(Plate { page: 39_877, index: 1, width: 384, height: 250, dpi: 96.0, coverage: Some(0.12), kind: Kind::Icon, fingerprint: BLANK }.name(), "p39877-01");
        assert_eq!(Plate { page: 1, index: 0, width: 916, height: 1_188, dpi: 144.0, coverage: Some(0.56), kind: Kind::Figure, fingerprint: BLANK }.name(), "p00001-00");
    }

    #[test]
    fn the_placed_area_is_in_inches_over_inches() {
        // *Table 2.12*: 916×1188 at 144 ppi on a letter page — (916/144)×(1188/144) over 8.5×11.
        // Measured **0.56** in `00286` step 2's representative pass; the first writing of this test
        // asserted 0.61 from arithmetic that was wrong, and the measurement is the one that stands.
        let area = placed(8.5 * 11.0, 916, 1_188, 144.0);
        assert!((area - 0.56).abs() < 0.01, "measured 0.56 in `00286` step 2, got {area}");
    }

    #[test]
    fn a_greyscale_plate_is_expanded_so_one_length_holds_for_every_plate() {
        // *Netter Atlas* p2317, measured: a 408×560 plate whose buffer came back as **228 480** bytes —
        // exactly `408 × 560`, one byte per pixel, tight rows.
        let grey: Vec<u8> = (0..(408 * 560)).map(|byte| byte as u8).collect();
        let rgba = four_per_pixel(grey, 408, 560);
        assert_eq!(rgba.len(), 408 * 560 * 4, "the contract is width × height × 4 for every plate");
        assert_eq!(&rgba[0..4], &[0, 0, 0, 255], "grey 0 becomes black, opaque");
        assert_eq!(&rgba[4..8], &[1, 1, 1, 255], "grey 1 becomes the same grey on three channels");
    }

    #[test]
    fn a_padded_greyscale_row_loses_its_padding_before_it_is_expanded() {
        // *Netter Atlas* p2322, measured: a 370×560 plate whose buffer came back as **208 320** bytes, which
        // is `372 × 560` — the stride is 372 for a width of 370, so two bytes of every row are padding.
        // The same shape at 4×2 with a stride of 6:
        let raw: Vec<u8> = (0..12).map(|byte| byte as u8).collect();
        let rgba = four_per_pixel(raw, 4, 2);

        assert_eq!(rgba.len(), 4 * 2 * 4, "the padding leaves no trace in the length");
        assert_eq!(&rgba[0..4], &[0, 0, 0, 255], "the first pixel of row 0");
        assert_eq!(&rgba[4..8], &[1, 1, 1, 255], "the second, and the row is still aligned to the pixel");
        // A row is four pixels at four bytes each, so row 1 begins at byte 16 and takes source bytes 6–9.
        assert_eq!(&rgba[16..20], &[6, 6, 6, 255], "row 1 starts past row 0's padding");
        assert!(
            rgba.windows(4).all(|pixel| pixel[0] != 5),
            "source byte 5 was padding, and no pixel carries it"
        );
    }

    #[test]
    fn a_four_channel_buffer_is_handed_through_untouched() {
        // *Netter* p184, three components: the conversion already ran and the length is already right.
        let rgba: Vec<u8> = vec![10, 20, 30, 255, 40, 50, 60, 255];
        assert_eq!(four_per_pixel(rgba, 2, 1), vec![10, 20, 30, 255, 40, 50, 60, 255]);
    }

    #[test]
    fn a_buffer_whose_rows_do_not_divide_is_left_as_it_came() {
        // Four bytes cannot be two rows of any stride — the odd case is not guessed at, and `png`'s own
        // check is the one that reports it.
        let odd: Vec<u8> = vec![1, 2, 3, 4];
        assert_eq!(four_per_pixel(odd, 2, 3), vec![1, 2, 3, 4]);
    }

    #[test]
    fn every_kind_names_itself() {
        assert_eq!(Kind::PageScan.name(), "page_scan");
        assert_eq!(Kind::Figure.name(), "figure");
        assert_eq!(Kind::Icon.name(), "icon");
        assert_eq!(Kind::Rule.name(), "rule");
    }
}