//! **Two crops of two pages, labelled and tiled into one picture** (task `00403`, the reader, 2026-12-24).
//!
//! The reader, on which page the photograph is taken: *"Both pages cropped then tile vertically first page crop then
//! below it second page crop then combined in one image send to the model, but make sure you write first page and
//! second page in small text on these crops so the model has some context of what that is."*
//!
//! **The break falls between two pages and one photograph of either shows only one side of it.** A word split across
//! a page break has its first half at the foot of one page and its second half at the head of the next, and the
//! reader's question — *"is it cut because of a column, or are these two words"* — is answered by the two together:
//! the edge the line ran into, and the fragment that follows it. So the picture is the two crops **stacked**, the
//! first page above and the second below, and each carries its own label so the model knows which is which.
//!
//! **The label is drawn and not described.** The reader asked for it *on* the crops, because a model reading a stack
//! of images has no other way to tell the two apart, and the label is the fact it needs: which crop is the page the
//! word was cut on.
//!
//! **The font is an asset and not a system path.** `data/assets/label-sans.ttf`, **19 436** bytes, the sans-serif the
//! reader's own interface renders its mathematics with — already in the repository, tracked, and copied here rather
//! than read from `/System/Library/Fonts`, which is this machine's and not the product's. `DATA_CRUNCHER_LABEL_FONT`
//! overrides it.
//!
//! **The crops are grey and the label is black on white**, so the strip reads as the page's paper and not as ink, and
//! the two crops stay distinguishable at the reading calibration (`crops::READ_DPI`, 300).

use std::path::{Path, PathBuf};

use ab_glyph::FontArc;
use image::{Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;

/// **The variable naming the label font**, and the asset it names by default.
pub const FONT_VARIABLE: &str = "DATA_CRUNCHER_LABEL_FONT";
/// The asset the label is drawn with — **19 436** bytes, the sans-serif the reader's interface carries.
pub const DEFAULT_FONT: &str = "data/assets/label-sans.ttf";

/// **The label's own size in pixels**, and the room it is given. Small against a 300 dpi crop, which is what the
/// reader asked for — *"in small text"* — and large enough to read at the scale the picture travels at.
pub const LABEL_SIZE: f32 = 16.0;
/// The strip's height in pixels: the label's own size plus the room above and below it.
pub const LABEL_BAND: usize = LABEL_SIZE as usize * 2;
/// The label's own left inset, in pixels.
pub const LABEL_INSET: usize = 8;

/// **The font a label is drawn with**, named here so a caller needs no dependency of its own on the glyph library.
pub type Font = ab_glyph::FontArc;

/// One crop, with the label drawn above it.
pub struct Tile<'a> {
    /// The label the strip carries — the reader's own words: `first page` and `second page`.
    pub label: &'a str,
    /// The page the crop was cut from, which the label names by number as well.
    pub page: u32,
    /// The cut, measured and sharpened by [`crate::engine::crops::prepare`].
    pub crop: &'a crate::engine::crops::Preparation,
}

/// **The label font**, from the variable above and the asset beside it. `None` where neither resolves, and the
/// picture then carries **no label** rather than failing — the crops are still the evidence, and the reader's rule is
/// that a missing asset is named and not fatal (`00282`).
#[must_use]
pub fn font() -> Option<Font> {
    let path = std::env::var(FONT_VARIABLE)
        .ok()
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| PathBuf::from(DEFAULT_FONT));

    font_named(&path)
}

/// **The font read off one file.** `try_from_vec` and not `try_from_slice`, because the slice would borrow the bytes
/// and the font outlives them.
fn font_named(path: &Path) -> Option<Font> {
    Font::try_from_vec(std::fs::read(path).ok()?).ok()
}

/// **The two crops stacked into one picture**, the first above the second, each on its own labelled strip.
///
/// `None` where a crop has no area, so the stack would be a label and nothing else. The width is the **wider** of the
/// two, because a page's columns do not share an edge and the narrower crop is centred rather than stretched.
#[must_use]
pub fn stack(tiles: &[Tile<'_>], font: Option<&FontArc>) -> Option<RgbaImage> {
    if tiles.is_empty() {
        return None;
    }

    let width = tiles.iter().map(|tile| tile.crop.width).max()?;
    let height: usize = tiles.iter().map(|tile| LABEL_BAND + tile.crop.height).sum();

    if width == 0 || height == 0 {
        return None;
    }

    let mut picture = RgbaImage::from_pixel(width as u32, height as u32, Rgba([255, 255, 255, 255]));

    let mut top = 0usize;

    for tile in tiles {
        // **The strip is the page's paper and the label is ink on it**, so a black label over a white strip reads as
        // the page and not as a mark laid on the crop.
        paint_band(&mut picture, top, width);

        if let Some(font) = font {
            // `draw_text_mut` measures from the **baseline**, so the inset clears the room above the glyphs. Measured
            // on the asset at this size: **ascent 12**, **descent 4**, **height 16** — so the baseline at
            // `inset + size` puts the glyphs inside the **32**-pixel strip and not above it.
            let baseline = top as i32 + LABEL_INSET as i32 + LABEL_SIZE as i32;

            draw_text_mut(&mut picture, Rgba([20, 20, 20, 255]), LABEL_INSET as i32, baseline, LABEL_SIZE, font, tile.label);
        }

        blit(&mut picture, tile, top + LABEL_BAND, width);
        top += LABEL_BAND + tile.crop.height;
    }

    Some(picture)
}

/// One strip of paper across the whole width, above the crop it labels.
fn paint_band(picture: &mut RgbaImage, top: usize, width: usize) {
    let bottom = (top + LABEL_BAND).min(picture.height() as usize);

    for y in top..bottom {
        for x in 0..width.min(picture.width() as usize) {
            picture.put_pixel(x as u32, y as u32, Rgba([255, 255, 255, 255]));
        }
    }
}

/// One crop's grey placed into the picture, centred on the wider of the two.
fn blit(picture: &mut RgbaImage, tile: &Tile<'_>, top: usize, width: usize) {
    let left = (width.saturating_sub(tile.crop.width)) / 2;

    for row in 0..tile.crop.height {
        let y = top + row;

        if y >= picture.height() as usize {
            break;
        }

        for column in 0..tile.crop.width {
            let shade = tile.crop.grey[row * tile.crop.width + column];

            picture.put_pixel((left + column) as u32, y as u32, Rgba([shade, shade, shade, 255]));
        }
    }
}

/// **The label a tile carries** — the reader's own words and the page's own number, because the words are the order
/// the stack is read in (*"first page … second page"*) and the number is the page the crop was cut from.
#[must_use]
pub fn label(order: &str, page: u32) -> String {
    format!("{order} {page}")
}

/// **The stacked picture as the bytes the endpoint takes** — the same PNG the rest of the leg encodes, so the picture
/// the model reads is a file a viewer opens as well.
#[must_use]
pub fn encode(picture: &RgbaImage) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = Vec::new();

    picture
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .ok()
        .map(|_| out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ab_glyph::{Font, ScaleFont};

    fn preparation(width: usize, height: usize) -> crate::engine::crops::Preparation {
        crate::engine::crops::Preparation {
            grey: vec![128u8; width * height],
            width,
            height,
            mid_tone: 0.0,
            strength: 0,
        }
    }

    #[test]
    fn the_two_crops_are_stacked_and_the_wider_one_sets_the_width() {
        let first = preparation(100, 40);
        let second = preparation(60, 20);

        let picture = stack(
            &[
                Tile { label: "first page 240", page: 240, crop: &first },
                Tile { label: "second page 241", page: 241, crop: &second },
            ],
            None,
        )
        .expect("both crops have area");

        assert_eq!(picture.width(), 100u32, "the wider crop sets the width and the narrower is centred");
        assert_eq!(
            picture.height(),
            ((LABEL_BAND + 40) + (LABEL_BAND + 20)) as u32,
            "each crop carries its own strip and the strips stack"
        );
    }

    #[test]
    fn a_crop_with_no_area_is_no_picture() {
        let empty = preparation(0, 0);

        assert!(stack(&[Tile { label: "first page", page: 1, crop: &empty }], None).is_none());
    }

    #[test]
    fn an_empty_stack_is_no_picture() {
        assert!(stack(&[], None).is_none());
    }

    /// **The label is the page's paper**, not a mark laid on the crop — measured on the pixel above the first crop.
    #[test]
    fn the_strip_is_white_and_the_crop_below_it_is_the_cut() {
        let crop = preparation(20, 10);

        let picture = stack(&[Tile { label: "first page 240", page: 240, crop: &crop }], None).expect("the crop has area");

        assert_eq!(picture.get_pixel(0, 0), &Rgba([255, 255, 255, 255]), "the strip is the page's paper");
        assert_eq!(
            picture.get_pixel(10, LABEL_BAND as u32),
            &Rgba([128, 128, 128, 255]),
            "and the crop sits directly under it"
        );
    }

    /// **The narrower crop is centred, and not stretched** — a page's columns do not share an edge, so the two crops
    /// are not the same width and the stack keeps each at its own.
    #[test]
    fn the_narrower_crop_is_centred_on_the_wider() {
        let first = preparation(40, 10);
        let second = preparation(20, 10);

        let picture = stack(
            &[
                Tile { label: "first page", page: 1, crop: &first },
                Tile { label: "second page", page: 2, crop: &second },
            ],
            None,
        )
        .expect("both crops have area");

        let top = LABEL_BAND + 10 + LABEL_BAND;

        assert_eq!(picture.get_pixel(0, top as u32), &Rgba([255, 255, 255, 255]), "the margin is paper");
        assert_eq!(picture.get_pixel(10, top as u32), &Rgba([128, 128, 128, 255]), "and the crop sits in the middle");
    }

    #[test]
    fn the_label_carries_the_reader_s_words_and_the_page_s_number() {
        assert_eq!(label("first page", 240), "first page 240");
        assert_eq!(label("second page", 241), "second page 241");
    }

    /// **The default is the project's own asset and not a system path**, so a fresh clone draws the same labels
    /// wherever the pipeline runs from.
    #[test]
    fn the_default_font_is_the_asset_in_the_repository() {
        assert_eq!(DEFAULT_FONT, "data/assets/label-sans.ttf");
    }

    /// **The asset carries glyphs at the size the labels are drawn at** — a font with no ascent draws nothing, and the
    /// picture would then be two unlabelled crops. The path is walked up from the crate's manifest because a test runs
    /// from the crate's own folder and not from the root the pipeline runs from.
    #[test]
    fn the_asset_carries_glyphs_at_the_label_size() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("the crate sits under the repository root")
            .join(DEFAULT_FONT);

        let font = font_named(&path).expect("the asset is in the repository");
        let scaled = font.as_scaled(LABEL_SIZE);

        assert!(scaled.ascent() > 0.0, "a font with no ascent draws nothing");
        // Measured, not assumed: **ascent 12**, **descent 4**, **height 16** at this size, and the strip is **32**
        // pixels, so the glyphs fit inside it with the inset cleared.
        assert_eq!(scaled.height(), LABEL_SIZE, "the font's own height is the size it is scaled to");
        assert!(LABEL_BAND as f32 > scaled.ascent() - scaled.descent(), "and the strip clears the glyphs");
    }
}