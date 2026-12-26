//! **The picture leg's five steps over one picture** (task `00326`, round 7).
//!
//! The reader's gate, 2026-12-24: *"Before upscaling process an image is scanned for how much blur they contain, then
//! they are sharpened to just make it looking normal not too edgy, then they are upscaled with realesrgan to high
//! resolution then they are resized to the original size and make a one more pass for slight sharpening to make it look
//! good."* **Every step is in this function and the order is the reader's**, so the leg cannot be half-run: the scan,
//! [`sharpen::first_pass`], [`Upscaler::upsample`], the resize back to the picture's own size, and
//! [`sharpen::second_pass`].
//!
//! **The first pass's strength is the reader's own route, standardised** (task `00405`, 2026-12-24: *"Perfect. Approve
//! of it and standardize this."*): **sharpen at the figure the picture's own edge smear computes, then the model at four
//! times, then back to the plate's own size** — [`sharpen::first_pass`] is that figure, over
//! [`sharpen::SHARPEN_CONSTANT`]. The reader compared it against the plate and against a fixed figure of **40** on two
//! photographs before approving it.
//!
//! **The leg reproduces the pictures that were approved, and the figures are measured** — on the baseball player the
//! plate reads **22.08** of detail, the approved route **25.76** and the leg as standardised **26.00**, with the colour
//! gap going **0.00 → 2.28** and the row peaks **80 → 94**; on the actor Jack Buchanan **5.54**, **6.91** and **7.00**.
//! **The mean comes off by 0.2** on the first and by **0.0** on the second, so the picture is not lifted the way the
//! published edition's were — the reader's own first complaint was *"11–12 levels lighter"*.
//!
//! **Step five stays, and the reason is written down** — the reader's own gate quote above names it (*"one more pass for
//! slight sharpening to make it look good"*), and the three-step route the reader approved was the **comparison** it was
//! run against the plate with, not a removal. It is **unmeasured** against the three-step route, which is the one open
//! figure this leg carries.
//!
//! **The ×4 intermediate never leaves the function.** The reader on the **120 MB** peak of growing the largest plate:
//! *"it will be deleted just after the image resizing + sharpening is applied and then converted to webp."* It is a
//! local value here, so the peak is bounded by one plate at a time and nothing is written and removed.
//!
//! **The measure runs on grey and the mask runs on colour**, which is the reconciliation the reader asked for on the
//! two passes: the crop leg's buffer is grey because `cut` returns one byte a pixel, and a picture's colour is what the
//! mask has to keep. [`sharpen::mask`] takes the channel count, so both run through one primitive.
//!
//! **A machine with no weights is told and carries on**, and that is a deliberate difference from `00282`'s stop. Pdfium
//! is the stage that *reads* the document, so nothing works without it; the upscaler is an enhancement, and the book is
//! complete without one — so the run names `DATA_CRUNCHER_UPSCALER` and writes the picture as it came.

use image::{imageops, ImageFormat, RgbImage, RgbaImage};

use super::sharpen;
use super::upscale::{UpscaleError, Upscaler};

/// **The mask radius on a picture**, and it is **1** where the crop leg's is **2**. The crop leg's radius is sized for
/// glyphs at **300 dpi**; a picture is read at its own pixel scale, where a one-pixel neighbourhood is the transition
/// the mask itself subtracts. Measured on the crop leg: *"the radius is not the lever — 1, 2 and 3 land within **0.2**
/// of each other on edge energy."*
pub const MASK_RADIUS: i32 = 1;

/// **The radius the first pass runs at**, and it is the radius the scan itself reads at — [`sharpen::SCAN_RADIUS`] —
/// because **the reader's figure was given against that window**. Their *"the proper sharpness is around 40 for THIS
/// particular image"* was read off a picture sharpened with a radius-**2** unsharp mask, so a constant calibrated on
/// that figure and run at a narrower window is miscalibrated: the two ends of the route have to agree.
///
/// **Measured on the batter** (`p00044-00`), the leg's own arithmetic at each radius, through the model and back to the
/// plate's own size: radius **1** reads **24.58**, radius **2** reads **25.96** and radius **3** reads **25.95**, against
/// the plate's **22.08** and the approved instrument's **25.76**. **The wider window closes the whole gap**, and the two
/// wider radii agree to **0.01**, so the figure is the radius the measure reads at and not a fitted one.
pub const PRE_PASS_RADIUS: i32 = sharpen::SCAN_RADIUS;

/// **What one picture came back as**, and every figure is reported rather than assumed, because the reader's rule is
/// that the analysis is per image.
#[derive(Debug, Clone)]
pub struct Outcome {
    /// **The picture's own width**, which is what it came back at — the reader: *"they resize to the same size of the
    /// original."*
    pub width: u32,

    /// **The picture's own height.**
    pub height: u32,

    /// **The mid-tone share the scan read**, as a percentage.
    pub mid_tone: f64,

    /// **The edge spread the scan read**, in byte steps — the figure the finishing pass is computed from.
    pub spread: f64,

    /// **How wide the picture's own transitions are**, as the mean gradient over its **95th** percentile, and it is the
    /// figure the first pass is computed from. **Reported with the strength it produced**, because the reader's rule is
    /// that the analysis is per image and every figure is measured rather than assumed.
    pub edge_smear: f64,

    /// **The first pass's strength**, and it is the picture's own, not a fitted one.
    pub first_pass: i32,

    /// **The second pass's strength**, computed per image from the same scan.
    pub second_pass: i32,

    /// **The picture as PNG bytes**, at its own size.
    pub bytes: Vec<u8>,
}

/// The leg's own failure, and it names which step failed — the pipeline is a chain of stages.
#[derive(thiserror::Error, Debug)]
pub enum PictureError {
    /// **The picture would not be read**, which is a picture that is not one the decoder can read.
    #[error("the picture would not be read: {0}")]
    Read(String),

    /// **The picture would not be written**, after the steps ran.
    #[error("the picture would not be written: {0}")]
    Write(String),

    /// **The model failed on this picture**, and the picture is reported as the step's own failure.
    #[error("the picture would not be upscaled: {0}")]
    Upscale(#[from] UpscaleError),
}

/// **One picture through the reader's five steps.**
///
/// **The upscaler is handed in and not opened here**, because it is the expensive part and one session is held for the
/// whole run — the same rule [`Upscaler::load`] states.
pub fn enhance(png: &[u8], upscaler: &mut Upscaler) -> Result<Outcome, PictureError> {
    let image = image::load(std::io::Cursor::new(png), ImageFormat::Png).map_err(|cause| PictureError::Read(cause.to_string()))?;
    let rgba: RgbaImage = image.to_rgba8();
    let (width, height) = rgba.dimensions();

    if width == 0 || height == 0 {
        return Err(PictureError::Read("the picture carries no pixels".into()));
    }

    // **Step one, the scan** — one picture measured, and the reader's own words: *"scanned for how much blur they
    // contain."* Both figures come off this picture and not off a sample.
    let reading = sharpen::scan(&greyed(&rgba), width as usize, height as usize);

    // **Step two, the first pass**, at the strength the picture's own edge smear computes over the constant — *"sharpened
    // to just make it looking normal not too edgy"* — and it runs on **colour**, three channels, the alpha dropped.
    let first = sharpen::first_pass(&reading);
    let masked = sharpen::mask(
        &planes(&rgba.pixels().flat_map(|pixel| pixel.0.iter().copied()).collect::<Vec<u8>>(), 4),
        width as usize,
        height as usize,
        3,
        PRE_PASS_RADIUS,
        first,
    );

    // **Step three, the model**, at its own scale of **4** — the dynamic axes the export wrote, so any size goes through.
    let grown = RgbImage::from_raw(width, height, masked)
        .ok_or_else(|| PictureError::Read("the masked picture carries no pixels".into()))?;
    let upscaled = upscaler.upsample(&grown)?;

    // **Step four, back to the picture's own pixel size**, and the upscaled picture is dropped when this function
    // returns — the reader: *"that upscaled image will not stay on disk longer."*
    let resized = imageops::resize(&upscaled, width, height, imageops::FilterType::Lanczos3);

    // **Step five, the second pass**, computed per image and not fitted on a sample — *"one more pass for slight
    // sharpening to make it look good."*
    let second = sharpen::second_pass(&reading);
    let finished = sharpen::mask(
        &planes(&resized.pixels().flat_map(|pixel| pixel.0.iter().copied()).collect::<Vec<u8>>(), 3),
        width as usize,
        height as usize,
        3,
        MASK_RADIUS,
        second,
    );

    // **The picture out as PNG**, at the size it came in at, so the book's own citation and dimensions do not move.
    let mut cursor = std::io::Cursor::new(Vec::new());

    RgbImage::from_raw(width, height, finished)
        .ok_or_else(|| PictureError::Write("the finished picture carries no pixels".into()))?
        .write_to(&mut cursor, ImageFormat::Png)
        .map_err(|cause| PictureError::Write(cause.to_string()))?;

    Ok(Outcome {
        width,
        height,
        mid_tone: reading.mid_tone,
        spread: reading.spread,
        edge_smear: reading.edge_smear,
        first_pass: first,
        second_pass: second,
        bytes: cursor.into_inner(),
    })
}

/// **The picture as one grey byte per pixel**, and it is the crop leg's own arithmetic — `(red + green + blue) / 3` —
/// because the measure is read on grey and not on colour.
fn greyed(rgba: &RgbaImage) -> Vec<u8> {
    rgba.pixels()
        .map(|pixel| ((pixel.0[0] as u32 + pixel.0[1] as u32 + pixel.0[2] as u32) / 3) as u8)
        .collect()
}

/// **Interleaved bytes out as the planar order the tensor takes**, and `stride` says how many bytes a pixel carries —
/// **4** for one with an alpha the tensor has no channel for, and **3** for one without it.
fn planes(interleaved: &[u8], stride: usize) -> Vec<u8> {
    interleaved.chunks(stride).flat_map(|pixel| pixel.iter().take(3).copied()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::upscale;

    /// **The measure reads one grey byte per pixel**, on the crop leg's own arithmetic.
    #[test]
    fn the_measure_reads_one_grey_byte_per_pixel() {
        let one = RgbaImage::from_pixel(1, 1, image::Rgba([200, 100, 50, 255]));

        // (200 + 100 + 50) / 3 is 116 whole, and the alpha is not part of the grey.
        assert_eq!(greyed(&one), vec![116]);
    }

    /// **The planes carry three channels and no alpha**, which is what the tensor's shape asks for.
    #[test]
    fn the_planes_carry_three_channels_and_no_alpha() {
        // **A picture with an alpha, and one without it** — the second comes through whole, because the tensor has no
        // channel for the alpha and a picture that carries none is not padded with one.
        let with_alpha: Vec<u8> = vec![10, 20, 30, 255, 40, 50, 60, 255];
        let without_alpha: Vec<u8> = vec![10, 20, 30, 40, 50, 60];

        assert_eq!(planes(&with_alpha, 4), vec![10, 20, 30, 40, 50, 60], "the alpha is dropped, not carried");
        assert_eq!(planes(&without_alpha, 3), without_alpha, "a picture with no alpha comes through whole");
    }

    /// **The picture comes back at its own pixel size**, on the real model — run with `cargo test -p extract -- --ignored`,
    /// because a fresh clone has no `portable_tools/` and the test would fail there rather than prove anything.
    #[test]
    #[ignore = "needs the ported model on disk"]
    fn the_picture_comes_back_at_its_own_pixel_size() {
        let path = upscale::model_path();

        if !path.is_file() {
            eprintln!("  {} is not on disk — the port has not been run", path.display());
            return;
        }

        let small = RgbImage::from_fn(24, 16, |x, y| image::Rgb([(x * 8) as u8, (y * 8) as u8, 128]));

        let mut cursor = std::io::Cursor::new(Vec::new());
        small.write_to(&mut cursor, ImageFormat::Png).expect("the test picture encodes");

        let mut upscaler = Upscaler::load(&path).unwrap_or_else(|cause| panic!("the model would not load: {cause}"));

        let outcome = enhance(&cursor.into_inner(), &mut upscaler).unwrap_or_else(|cause| panic!("{cause}"));

        assert_eq!((outcome.width, outcome.height), (24, 16), "the picture's own size, and not the model's 4×");
        assert_eq!(&outcome.bytes[..4], b"\x89PNG", "the picture is written as a PNG: {:?}", &outcome.bytes[..4]);
        assert!(outcome.first_pass >= 0 && outcome.second_pass >= 0, "both passes are strengths, not flags");
        assert!(
            outcome.edge_smear >= 0.0,
            "the figure the first pass was computed from is reported with the strength it produced"
        );
    }
}