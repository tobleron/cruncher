//! One region of a page, cut and sharpened to the calibration measured on 2026-12-20 (task `00367`).
//!
//! **The reader, 2026-12-20:** *"we intend to include the sharpening part of the cruncher toolset while reparing.
//! So I want the crop + 300 dpi + sharpen but the sharpen you need to prompt me of the extent of sharpening we
//! will use depending on the source."* The extent was put back as a question and answered: **radius 2 at 100%**,
//! chosen **from the page**.
//!
//! **The crop is the lever and not the resolution.** Measured on a 6-point caption of *Science of Everyday Things
//! — Volume 2*: three images — 300 dpi plain, 300 dpi sharpened, and 150 dpi plain — were each read by this
//! model's own vision and by Gemma, and **all six reads were correct** at **23.00 s**, **21.41 s** and **23.04 s**.
//! The earlier misread of **5** for the page's **5.52** came from reading a *whole page*, where the caption is a
//! small part of the frame, and not from resolution. So [`READ_DPI`] is the calibration the reader asked for, and
//! the crop is what makes it work.
//!
//! **The extent is measured and not chosen.** Across strengths at radius 2 on the same caption, the ink-to-paper
//! spread runs **59.9** unsharpened, **64.9** at 50%, **66.5** at 100%, **67.4** at 150% and **68.5** at 300%,
//! while the pixels pushed to pure black or white run **113 629 → 117 962 → 119 374 → 120 296 → 121 236**. Most of
//! the gain is taken by [`SHARP_PERCENT`], and every step past it buys under **1%** while pushing more pixels to
//! the extremes. **The radius is not the lever**: 1, 2 and 3 land within **0.2** of each other on edge energy.
//!
//! **The page picks the strength**, on the share of mid-tone pixels, measured over **ten** pages in **three**
//! books: text pages run **1.41%** – **6.34%** and pages carrying a large photograph run **14.74%** and **15.82%**,
//! so the clusters separate at [`MID_TONE_BAR`]. A photograph already carries its own detail, and a mask laid on
//! top of it adds halos. A text crop itself measures **4.89%**, which lands on the text side with room.
//!
//! **No scanned source exists in the library** — all three books carry text layers and crisp typeset text — so the
//! soft-source side of [`strength`] is written and **untested**, and the bar is set on ten pages of three books and
//! not on a corpus.
//!
//! **The geometry is in points and the pixels are in points times a scale.** [`scale_for`] is the one place the two
//! meet, and [`PAGE_DPI`] is the page's own resolution: a page is 72 points to the inch, so a 300 dpi read renders
//! at [`READ_SCALE`] — which is why [`plates::PAGE_READ_SCALE`], the standing page read at **2.0**, is a 144 dpi
//! read and not this one.
//!
//! **The mask and the measure live in one module with the picture leg's** (task `00326`, round 7): [`sharpen::mask`]
//! takes a channel count, so this leg runs it on one byte a pixel and the picture leg on three, and the two strengths
//! are two functions in that module because this leg's drops where the picture leg's rises.

use super::sharpen::{mask, mid_tone_share};

/// The page's own resolution. A PDF page is measured in points and there are 72 to the inch.
pub const PAGE_DPI: f32 = 72.0;

/// The calibration the reader asked for: the crop at 300 dpi.
pub const READ_DPI: f32 = 300.0;

/// The render scale that produces [`READ_DPI`] from a [`PAGE_DPI`] page — **4.17**.
pub const READ_SCALE: f32 = READ_DPI / PAGE_DPI;

/// The mask radius. **Measured as not the lever**: 1, 2 and 3 land within 0.2 of each other on edge energy.
pub const SHARP_RADIUS: i32 = 2;

/// The mask strength, and it is [`sharpen::MASK_SCALE`] and not a second figure of the same one — the knee the spread
/// reaches here is **66.5** and every step past it buys under 1%.
pub const SHARP_PERCENT: i32 = super::sharpen::MASK_SCALE;

/// The mid-tone share above which a page carries a photograph rather than text — **10%**, set between the two
/// measured clusters at 6.34% and 14.74%.
pub const MID_TONE_BAR: f64 = 10.0;

/// The room a cut is given around the region, in points, so a line's own edge is not shaved.
pub const PAD_POINTS: f64 = 2.0;

/// A rectangle on a page, in points, measured from the page's top-left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The render scale that produces `dpi` from a page measured in points.
pub fn scale_for(dpi: f32) -> f32 {
    dpi / PAGE_DPI
}

/// The pixel bounds of one region, padded, clamped to the page — `(left, top, right, bottom)`, `right` and
/// `bottom` exclusive. `None` when the region falls outside the page or has no area inside it.
pub fn pixels_for(rect: &Rect, padding: f64, scale: f32, width: usize, height: usize) -> Option<(usize, usize, usize, usize)> {
    if width == 0 || height == 0 {
        return None;
    }
    // The geometry is in points and the scale is a factor, so both meet here and nowhere else.
    let factor = f64::from(scale);
    let left = ((rect.x - padding) * factor).floor();
    let top = ((rect.y - padding) * factor).floor();
    let right = ((rect.x + rect.width + padding) * factor).ceil();
    let bottom = ((rect.y + rect.height + padding) * factor).ceil();

    let x0 = clamp(left, width);
    let y0 = clamp(top, height);
    let x1 = clamp(right, width);
    let y1 = clamp(bottom, height);

    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some((x0, y0, x1, y1))
}

/// A coordinate is clamped to the page's far edge, which a right or bottom bound may sit on: those bounds are
/// exclusive, so landing on the edge is the whole page and not one pixel short of it.
fn clamp(value: f64, limit: usize) -> usize {
    if value <= 0.0 {
        return 0;
    }
    (value as usize).min(limit)
}

/// One region of a rendered page as **greyscale, one byte per pixel**.
///
/// The render hands back four channels whatever the source was — [`plates::Catalog::page_png`] normalises a
/// greyscale page to four — so the grey is taken here as the mean of the three colour channels, which is the same
/// value the mid-tone share and the mask read.
pub fn crop(rgba: &[u8], width: usize, height: usize, rect: &Rect, padding: f64, scale: f32) -> Option<Vec<u8>> {
    let bounds = pixels_for(rect, padding, scale, width, height)?;
    Some(cut(rgba, width, bounds))
}

/// The pixels inside one set of bounds, as greyscale. The bounds come from [`pixels_for`], so the geometry is
/// resolved once and a caller that needs the size for a mask can hold it.
fn cut(rgba: &[u8], width: usize, bounds: (usize, usize, usize, usize)) -> Vec<u8> {
    let (x0, y0, x1, y1) = bounds;
    let mut out: Vec<u8> = Vec::with_capacity((x1 - x0) * (y1 - y0));

    for y in y0..y1 {
        for x in x0..x1 {
            let base = (y * width + x) * 4;
            let (red, green, blue) = (rgba[base] as u32, rgba[base + 1] as u32, rgba[base + 2] as u32);
            out.push(((red + green + blue) / 3) as u8);
        }
    }
    out
}

/// The mask strength the page's own measurement asks for.
///
/// A text page takes the full [`SHARP_PERCENT`]. A page carrying a photograph takes half of it, because the
/// photograph already carries its own detail and a mask laid on top adds halos.
pub fn strength(mid_tone: f64) -> i32 {
    if mid_tone > MID_TONE_BAR {
        SHARP_PERCENT / 2
    } else {
        SHARP_PERCENT
    }
}

/// Cut, measure and sharpen one region, and report what the page asked for.
///
/// The three results travel together because the strength is read off the crop and not off the page: a caption cut
/// from a photograph page measures the caption, and the mask is chosen on that.
pub struct Preparation {
    pub grey: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub mid_tone: f64,
    pub strength: i32,
}

/// The crop as it goes to the vision pass: cut, measured, sharpened.
pub fn prepare(rgba: &[u8], width: usize, height: usize, rect: &Rect, scale: f32) -> Option<Preparation> {
    let bounds = pixels_for(rect, PAD_POINTS, scale, width, height)?;
    let (x0, y0, x1, y1) = bounds;
    let grey = cut(rgba, width, bounds);

    let mid_tone = mid_tone_share(&grey);
    let strength = strength(mid_tone);

    Some(Preparation {
        grey: mask(&grey, x1 - x0, y1 - y0, 1, SHARP_RADIUS, strength),
        width: x1 - x0,
        height: y1 - y0,
        mid_tone,
        strength,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_is_the_reading_resolution_over_the_pages_own() {
        assert!((scale_for(READ_DPI) - READ_SCALE).abs() < 1e-4);
        assert!((READ_SCALE - 4.1666).abs() < 1e-3);
    }

    #[test]
    fn the_strength_drops_on_a_photograph_page_and_holds_on_a_text_page() {
        assert_eq!(strength(4.89), SHARP_PERCENT);
        assert_eq!(strength(15.82), SHARP_PERCENT / 2);
        assert_eq!(strength(MID_TONE_BAR), SHARP_PERCENT);
    }

    #[test]
    fn a_cut_is_clamped_to_the_page_and_a_region_off_it_returns_nothing() {
        let bounds = pixels_for(&Rect { x: -50.0, y: -50.0, width: 100.0, height: 100.0 }, 0.0, 1.0, 200, 200);
        assert_eq!(bounds, Some((0, 0, 50, 50)));

        let off = pixels_for(&Rect { x: 500.0, y: 500.0, width: 10.0, height: 10.0 }, 0.0, 1.0, 200, 200);
        assert_eq!(off, None);
    }

    #[test]
    fn the_crop_is_greyscale_and_one_byte_per_pixel() {
        let rgba = vec![200u8, 100, 50, 255];
        let grey = crop(&rgba, 1, 1, &Rect { x: 0.0, y: 0.0, width: 1.0, height: 1.0 }, 0.0, 1.0);
        // (200 + 100 + 50) / 3 is 116 whole, and the alpha is not part of the grey.
        assert_eq!(grey, Some(vec![116]));
    }
}