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

/// The page's own resolution. A PDF page is measured in points and there are 72 to the inch.
pub const PAGE_DPI: f32 = 72.0;

/// The calibration the reader asked for: the crop at 300 dpi.
pub const READ_DPI: f32 = 300.0;

/// The render scale that produces [`READ_DPI`] from a [`PAGE_DPI`] page — **4.17**.
pub const READ_SCALE: f32 = READ_DPI / PAGE_DPI;

/// The mask radius. **Measured as not the lever**: 1, 2 and 3 land within 0.2 of each other on edge energy.
pub const SHARP_RADIUS: i32 = 2;

/// The mask strength. **Measured as the knee**: the spread reaches 66.5 here and every step past it buys under 1%.
pub const SHARP_PERCENT: i32 = 100;

/// The mid-tone share above which a page carries a photograph rather than text — **10%**, set between the two
/// measured clusters at 6.34% and 14.74%.
pub const MID_TONE_BAR: f64 = 10.0;

/// The bottom and top of the mid-tone band. Both ends are the paper and the ink.
pub const MID_TONE_LOW: u8 = 40;
pub const MID_TONE_HIGH: u8 = 220;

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

/// The share of a page or a crop that is mid-tone, as a percentage.
///
/// **Typeset text has sharp transitions and few mid-tones**; a scan or a halftone carries anti-aliasing halos and
/// a large share. Measured: text pages **1.41%** – **6.34%**, photograph pages **14.74%** and **15.82%**.
pub fn mid_tone_share(gray: &[u8]) -> f64 {
    if gray.is_empty() {
        return 0.0;
    }
    let mid = gray.iter().filter(|&&value| (MID_TONE_LOW..=MID_TONE_HIGH).contains(&value)).count();
    100.0 * mid as f64 / gray.len() as f64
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

/// The unsharp mask: every pixel is pushed away from the local average by `percent` of the difference.
///
/// A strength of zero or less returns the input unchanged, so a caller can hold one code path.
pub fn unsharp(gray: &[u8], width: usize, height: usize, radius: i32, percent: i32) -> Vec<u8> {
    if percent <= 0 || gray.is_empty() || width == 0 || height == 0 {
        return gray.to_vec();
    }
    let soft = blurred(gray, width, height, radius.max(1) as usize);

    gray
        .iter()
        .zip(soft.iter())
        .map(|(&pixel, &average)| {
            let delta = (pixel as i32 - average as i32) * percent / 100;
            (pixel as i32 + delta).clamp(0, 255) as u8
        })
        .collect()
}

/// Two box-blur passes — one across each row and one down each column — with every window clamped to the page, so
/// an edge pixel blurs against the page and not against padding.
fn blurred(gray: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let mut across = vec![0u8; gray.len()];
    let mut down = vec![0u8; gray.len()];

    for y in 0..height {
        for x in 0..width {
            let lo = x.saturating_sub(radius);
            let hi = (x + radius).min(width - 1);
            let span = (hi - lo + 1) as u32;
            let start = y * width + lo;
            let sum: u32 = gray[start..=start + (hi - lo)].iter().map(|&value| value as u32).sum();
            across[y * width + x] = (sum / span) as u8;
        }
    }

    for y in 0..height {
        for x in 0..width {
            let lo = y.saturating_sub(radius);
            let hi = (y + radius).min(height - 1);
            let span = (hi - lo + 1) as u32;
            let sum: u32 = (lo..=hi).map(|row| across[row * width + x] as u32).sum();
            down[y * width + x] = (sum / span) as u8;
        }
    }

    down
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
        grey: unsharp(&grey, x1 - x0, y1 - y0, SHARP_RADIUS, strength),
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
    fn a_page_of_only_paper_and_ink_carries_almost_no_mid_tone() {
        let page: Vec<u8> = (0..1_000).map(|index| if index % 10 == 0 { 0 } else { 255 }).collect();
        assert!(mid_tone_share(&page) < MID_TONE_BAR);
    }

    #[test]
    fn a_page_of_halftone_carries_more_than_the_bar() {
        let page: Vec<u8> = (0..1_000).map(|index| (index as u32 * 7 % 256) as u8).collect();
        assert!(mid_tone_share(&page) > MID_TONE_BAR);
    }

    #[test]
    fn the_strength_drops_on_a_photograph_page_and_holds_on_a_text_page() {
        assert_eq!(strength(4.89), SHARP_PERCENT);
        assert_eq!(strength(15.82), SHARP_PERCENT / 2);
        assert_eq!(strength(MID_TONE_BAR), SHARP_PERCENT);
    }

    #[test]
    fn the_mask_raises_contrast_on_an_edge_and_leaves_a_flat_field_alone() {
        let flat = vec![128u8; 16];
        assert_eq!(unsharp(&flat, 4, 4, SHARP_RADIUS, SHARP_PERCENT), flat);

        // The two sides sit at 100 and 200 and not at 0 and 255, so neither side is already against an edge of
        // the range and the mask has somewhere to move each of them.
        let edge: Vec<u8> = (0..256).map(|index| if index < 128 { 100 } else { 200 }).collect();
        let sharpened = unsharp(&edge, 16, 16, SHARP_RADIUS, SHARP_PERCENT);

        // The split falls between row 7 and row 8, so the two sides are read at the same column and on
        // either side of that line — not at two columns of one row, which is what the first writing did.
        let dark_side = 7 * 16 + 8;
        let light_side = 8 * 16 + 8;
        assert!(
            sharpened[dark_side] < 100,
            "the dark side of the edge is pushed darker, got {}",
            sharpened[dark_side]
        );
        assert!(
            sharpened[light_side] > 200,
            "the light side of the edge is pushed lighter, got {}",
            sharpened[light_side]
        );
    }

    #[test]
    fn a_strength_of_zero_returns_the_input_unchanged() {
        let grey: Vec<u8> = vec![10, 200, 40, 255];
        assert_eq!(unsharp(&grey, 2, 2, SHARP_RADIUS, 0), grey);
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