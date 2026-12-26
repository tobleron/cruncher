//! **The picture leg's upscaler** (task `00326`, round 7).
//!
//! **The port is a Rust step and the export was a one-off.** `_python_scripts/realesrgan_onnx.py` turned the weights
//! on disk into ONNX once, because `torch.onnx.export` is a Python call and `realesrgan`, `basicsr` and `spynet` are
//! not installed; the `.onnx` then sits beside the weights the way `$OAR_HOME` holds the OCR weights, and **nothing
//! in the pipeline reaches Python**. `ort` is `crates/ocr`'s own version and features, so `2.0.0-rc.15` resolves as
//! one instance in the graph — the lock change is **1 line** and no second runtime is fetched.
//!
//! **The factor is measured off the plate and not chosen.** The reader's rule for the leg is *"the per-plate
//! upscaling factor is a measured number, not a constant"* (`00326` → *Verification*, round 7), and the number comes
//! from the plate's own resolution against the resolution the book prints at: [`PRINT_TARGET_DPI`] over the plate's
//! [`Plate::dpi`], rounded up. A plate already at or above the target needs **1**, which is no upscaling at all.
//!
//! **And every plate is run, which reverses `00286`'s gate.** The reader, 2026-12-24: *"the upscale intends to add
//! details to an already existing image whether it is small or big"* — so [`Plate::blurry`] stopped being the gate on
//! running and became the **blur scan** that sets how much each picture is sharpened before the model and after it.
//! The superseded reading is annotated in `00326`'s *Verification*, not carried here.
//!
//! **Measured over the reader's own edition, every published figure is a candidate.** Of the **96** published figures
//! of *Science of Everyday Things*, Volume 2, **95** carry at least **400** pixels on their shortest side and the
//! folder is **56.86 MiB** against the **60.17 MiB** the gate names; the largest would grow to **9 932 × 4 124** and
//! is deleted after the resize, so it never lands on disk. The blur case `00322` measured belongs to another book —
//! *Netter Atlas*'s **799** photographs at **109–146 ppi**.
//!
//! **And the model returns a residual, not a picture** — measured 2026-12-24 on one of the reader's own figures, the
//! same plate read three ways: the raw output runs **-0.040 to 0.279** with a mean of **0.044** and reads as a dark
//! photograph of the building, while the bicubic upsample of the input added to it comes back at a mean of **0.618** and
//! is the building, cobbles and brick and window panes. So [`Upscaler::upsample`] reconstructs and what it returns is
//! a picture. **The base has been grown on a Lanczos filter since** (task `00405`, [`BASE_FILTER`]) — the bicubic one
//! above is the reading the correction was measured with, and the filter is named once and not left in the call. **The port was checked before that was believed**, because a dark picture has two causes: the weights or
//! the reading — `torch` and the exported ONNX agree to **0.0000** on the same plate, **68 of 68** tensors landed.

use std::path::{Path, PathBuf};

use image::{imageops, RgbImage};
use ort::value::Tensor;

use super::plates::Plate;

/// **The resolution the book prints at.** [`BLUR_PPI`] is the floor a plate is measured against and this is the
/// target it is measured up to, so the two are one fact read from either end.
pub const PRINT_TARGET_DPI: f32 = 200.0;

/// **The model's own scale**, read off the file the port wrote and not set here: **48** output channels are
/// **3 × 4 × 4**, so the network upsamples by **4** and cannot be asked for another number. [`factor`] therefore
/// reports what the plate **needs** and what the model **applies** as two figures, because they are different ones.
pub const MODEL_SCALE: u32 = 4;

/// **The filter the four-times base is grown on**, and it is **Lanczos3 and not the bicubic one the leg ran before**
/// (task `00405`).
///
/// **Every picture the reader approved was built on this filter.** The comparison sheets grew the base with Pillow's
/// `LANCZOS` — `_python_scripts/quality/model_detail.py` → `reconstruct` — and the reader looked at those pictures and
/// approved them: *"Yes, it is working VERY well."* The leg grew its own base on `CatmullRom`, so the leg's output did
/// not reproduce the picture that was approved.
///
/// **Measured on the batter** (`p00044-00`), the same sharpened plate through both bases and back to the plate's own
/// size: **Lanczos 24.58**, **CatmullRom 22.51** — a gap of **2.07** of detail. The two four-times pictures read
/// **23.28** and **23.26**, so the difference is **which frequency band each kernel puts the detail in** and not how
/// much of it there is: a bicubic kernel leaves more of it up top, where a four-times reduction averages it away, and
/// the plate ends up softer than the one beside it.
///
/// **The resize back is not the difference** — the same four-times picture put back by the leg's own filter and by
/// Pillow's reads **22.51** and **22.53**, within **0.02**.
pub const BASE_FILTER: imageops::FilterType = imageops::FilterType::Lanczos3;

/// `DATA_CRUNCHER_UPSCALER`, the ONNX file the leg reads. Unset, it takes [`DEFAULT_MODEL`] and says so rather than
/// failing — the rule `00282` set for a PDF with no Pdfium bound, applied here rather than left to silence.
pub const MODEL_VARIABLE: &str = "DATA_CRUNCHER_UPSCALER";

/// **The general variant**, and the reason it is the default rather than the largest: the reader's own **147**
/// figures are **146** line art, and the general model is trained across degradations rather than biased to
/// animation. It is the one of the four the port reached — the other three are residual networks of **702** and
/// **192** tensors and their architecture is not written.
pub const DEFAULT_MODEL: &str = "portable_tools/models/realesrgan/onnx/realesr-general-x4v3.onnx";

/// **What the plate needs and what the model applies**, and the two are not the same number. A plate at **100 dpi**
/// needs **2** to reach [`PRINT_TARGET_DPI`] and the model applies its own **4**; a plate at **300 dpi** needs **1**,
/// which is no growth to print, and is still run — the reader's gate runs every picture either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Factor {
    /// How many times the plate would have to grow to print at [`PRINT_TARGET_DPI`], from its own resolution.
    pub needed: u32,

    /// How many times this leg actually grows it, which is [`MODEL_SCALE`] on **every** plate the reader's gate reaches.
    pub applied: u32,
}

/// **The plate's own factor**, measured and not chosen: [`Factor::needed`] comes off the plate's own resolution and
/// [`Factor::applied`] is the model's own scale, which the reader fixed at **4** and the export cannot be asked for
/// another number of.
#[must_use]
pub fn factor(plate: &Plate) -> Factor {
    let needed = if plate.dpi > 0.0 {
        (PRINT_TARGET_DPI / plate.dpi).ceil().max(1.0) as u32
    } else {
        1
    };

    // **A plate with no placement is still run**, because the reader's rule is about the picture and not about the
    // page's geometry: *"all size images are upscaled with high resolution so that more details are added"*. The
    // `dpi` is what the **sharpening** is measured from, not what decides whether the model runs.
    Factor { needed, applied: MODEL_SCALE }
}

/// **Where the model is read from** — `DATA_CRUNCHER_UPSCALER` when it is set, and [`DEFAULT_MODEL`] when it is not.
#[must_use]
pub fn model_path() -> PathBuf {
    std::env::var(MODEL_VARIABLE)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map_or_else(|| PathBuf::from(DEFAULT_MODEL), PathBuf::from)
}

/// The leg's own failure, and it names itself — the pipeline is a chain of stages and an error has to say which.
#[derive(thiserror::Error, Debug)]
pub enum UpscaleError {
    /// **The ONNX file is not on disk**, which is the state a fresh clone is in: `portable_tools/` is untracked, so
    /// neither the venv nor the weights come with a clone.
    #[error("the upscaler is not on disk: {0} — {MODEL_VARIABLE} names it, and _python_scripts/realesrgan_onnx.py writes it from the weights in portable_tools/models/realesrgan/")]
    Missing(PathBuf),

    /// **ONNX Runtime refused the file**, which is a port that did not complete rather than a missing model.
    #[error("the upscaler would not load: {0}")]
    Load(String),

    /// **The plate did not come back**, at run time.
    #[error("the plate would not upscale: {0}")]
    Run(String),
}

/// **`DATA_CRUNCHER_UPSCALER_OFFSET`, the standing name of the reconstruction** (task `00405`).
///
/// **`taken`** — the default — takes the residual's own offset off each channel before it is added, which is what the
/// edition's pictures measured as **11 levels** of lift on **89 of 96**. **`raw`** adds the residual as the model
/// returns it, which is the reading the leg ran on before the correction, and it exists so the two can be set side by
/// side on one plate rather than argued about — `cargo run -p extract --example picture_variants`, run twice.
pub const OFFSET_VARIABLE: &str = "DATA_CRUNCHER_UPSCALER_OFFSET";

/// **Whether the residual's own offset is taken off**, read once per run and not per plate.
///
/// `raw` adds the residual as the model returns it — the reading the leg ran on before the correction, kept so the two
/// reconstructions can be set side by side on one plate rather than argued about. Every other value, and the unset
/// case, takes the offset, which is the edition's own standing reading.
fn offset_taken() -> bool {
    !std::env::var(OFFSET_VARIABLE)
        .ok()
        .map(|value| value.trim().to_string())
        .is_some_and(|value| value.eq_ignore_ascii_case("raw"))
}

/// **A loaded ONNX session**, and one is held for the whole run because building it is the expensive part.
pub struct Upscaler {
    session: ort::session::Session,
    /// **Whether the residual's own offset is taken off**, read once at load and not per plate.
    offset: bool,
}

impl Upscaler {
    /// **The model at `path`, loaded once.** A missing file is [`UpscaleError::Missing`] and not a panic, because a
    /// clone without `portable_tools/` is the ordinary case and the run carries on without the leg.
    ///
    /// **The environment the OCR leg already built**, through `ocr::ort_environment()`, and not a second one — the
    /// thread pool and the logging level are one configuration across the workspace, which is why `yolo.rs` reaches
    /// it the same way.
    pub fn load(path: &Path) -> Result<Self, UpscaleError> {
        if !path.is_file() {
            return Err(UpscaleError::Missing(path.to_path_buf()));
        }

        let session = ocr::ort_session(path).map_err(UpscaleError::Load)?;

        Ok(Self { session, offset: offset_taken() })
    }

    /// **One plate, upsampled by the model's own scale and reconstructed.** The input is the picture's own pixels and
    /// the output is [`MODEL_SCALE`] times its size on both sides — the dynamic axes the export wrote, so any size goes
    /// through — and **the model's own output is added to an upsampled copy of the input**, because it returns a
    /// residual and not a picture.
    pub fn upsample(&mut self, image: &RgbImage) -> Result<RgbImage, UpscaleError> {
        let (width, height) = image.dimensions();

        // **The base is grown on a Lanczos filter and not on a bicubic one** (task `00405`), because the pictures the
        // reader approved were all built on one — see the measurement at [`BASE_FILTER`] below.
        //
        // **The picture as three planes**, because the tensor is `[1, 3, h, w]` — see [`planes`], which is where the
        // first reading went wrong and where the measurement behind the correction is.
        let values = planes(image);

        let tensor = Tensor::from_array(([1, 3, height as usize, width as usize], values))
            .map_err(|cause| UpscaleError::Run(cause.to_string()))?;

        let outputs = self
            .session
            .run(ort::inputs!["input" => tensor])
            .map_err(|cause| UpscaleError::Run(cause.to_string()))?;

        let (_, view) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|cause| UpscaleError::Run(cause.to_string()))?;

        // **The channels come out planar** — the tensor is `[1, 3, h, w]`, so red, green and blue are three separate
        // planes of `rows * columns` each, and one printed pixel is one entry in each of them.
        let plane = height as usize * MODEL_SCALE as usize * width as usize * MODEL_SCALE as usize;
        let columns = width as usize * MODEL_SCALE as usize;

        // **The model returns a residual and not a picture**, measured on one of the reader's own figures, the same
        // plate read three ways: the raw output runs **-0.040 to 0.279** with a mean of **0.044** and reads as a dark
        // photograph of the building; the bicubic upsample of the input added to it comes back at a mean of **0.618**
        // and is the building — cobbles, brick, window panes. So the reconstruction is the upsampled input plus the
        // residual, clamped, and the model's own scale is the one it grows by.
        //
        // **The port was checked before this was believed**, because a dark picture has two possible causes: the
        // weights or the reading. `torch` and the exported ONNX agree to a mean absolute difference of **0.0000** on
        // the same plate, with **68 of 68** tensors landed, so the reading is faithful and the residual is what the
        // checkpoint returns.
        // **The residual carries an offset of its own, and the offset is measured off the output and not assumed.**
        // The mean of **0.044** quoted above is not only a description of a dark reading — added to every pixel it is
        // **11 levels** of lift, and the edition measured it: **89 of 96** published pictures came out **11–12 levels**
        // lighter than the plate they were cut from, with the dark end lifting with them (`p00028-00` **3–255** →
        // **28–255**). A residual is a *difference*, so what the picture keeps is the difference and not its average,
        // and the average comes off each plane before it is added.
        let offset = if self.offset { plane_means(view, plane) } else { [0.0; 3] };
        let base = imageops::resize(image, width * MODEL_SCALE, height * MODEL_SCALE, BASE_FILTER);

        Ok(RgbImage::from_fn(width * MODEL_SCALE, height * MODEL_SCALE, |x, y| {
            let index = y as usize * columns + x as usize;

            reconstruct(
                *base.get_pixel(x, y),
                [view[index], view[plane + index], view[2 * plane + index]],
                offset,
            )
        }))
    }
}

/// **The picture as three planes and not as triples**, which is what `[1, 3, h, w]` asks for: every red pixel, then
/// every green, then every blue.
///
/// **The first writing fed it interleaved** — red, green, blue, red, green, blue — into a tensor that reads that buffer
/// as three planes, so the model was handed a scrambled picture and returned a residual that scrambled it back.
/// Measured on the batter (`p00044-00`) on 2026-12-24, the same plate through the same file both ways: interleaved comes
/// back at **colour gap 27.13** and **detail 20.98**, planar at **9.50** and **22.95**, and the leg's own output at
/// **27.17** and **21.01**. **The interleaved reading is the leg's, to within 0.04**, so the crosstalk is this line and
/// not the model, the weights or the encoder.
///
/// **The colour gap is the sum of the three differences between a pixel's own channels**, so **0** is a grey picture and
/// every plate in this book is one — the reader's own first complaint was *"a green border around the image"*.
fn planes(image: &RgbImage) -> Vec<f32> {
    (0..3usize)
        .flat_map(|channel| image.pixels().map(move |pixel| f32::from(pixel.0[channel]) / 255.0))
        .collect()
}

/// **One mean per plane, over every pixel of that plane.**
///
/// **Three means and not one**, because the reader's green edge is a per-channel fact: `p00002-01`'s bottom row comes
/// out at **(0, 101, 0)**, red and blue at nothing and green at a third of the scale. A single mean over all three
/// planes would divide that channel's bias by three and leave the edge green.
fn plane_means(view: &[f32], plane: usize) -> [f32; 3] {
    // **The slice is bounded by the plane it reads**, because the tensor's length is the model's own and a short
    // buffer would panic rather than read a mean of nothing.
    let sum = |start: usize| -> f32 {
        let slice = &view[start.min(view.len())..];
        let count = plane.min(slice.len());

        if count == 0 {
            0.0
        } else {
            slice[..count].iter().sum::<f32>() / count as f32
        }
    };

    [sum(0), sum(plane), sum(2 * plane)]
}

/// **One pixel of the reconstruction: the upsampled plate plus the residual, with the residual's own offset taken
/// off first.**
///
/// **A residual equal to its own mean adds nothing**, which is the whole correction — a picture the model has no
/// detail for comes back as the picture it was given, and a picture it does have detail for comes back with that
/// detail on top. Split out from the tensor walk so the arithmetic is proved without the model on disk.
fn reconstruct(under: image::Rgb<u8>, residual: [f32; 3], offset: [f32; 3]) -> image::Rgb<u8> {
    image::Rgb([
        to_byte(f32::from(under[0]) / 255.0 + residual[0] - offset[0]),
        to_byte(f32::from(under[1]) / 255.0 + residual[1] - offset[1]),
        to_byte(f32::from(under[2]) / 255.0 + residual[2] - offset[2]),
    ])
}

/// **One reconstructed value as a byte.** The sum is the picture's own **0…1** scale, so a value outside it is clamped
/// rather than wrapped — the round of an out-of-range float would come back as a wrong colour, not a loud one.
fn to_byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::plates::{Kind, BLUR_PPI, BLANK};

    fn plate_at(dpi: f32) -> Plate {
        Plate {
            page: 1,
            index: 0,
            width: 400,
            height: 400,
            dpi,
            coverage: Some(0.1),
            kind: Kind::Figure,
            fingerprint: BLANK,
        }
    }

    /// **Three planes and not three triples**, because the tensor is `[1, 3, h, w]` — and the first reading had them
    /// interleaved, which handed the model a scrambled picture.
    #[test]
    fn the_picture_is_three_planes_and_not_three_triples() {
        // **Every channel is a function of a different axis**, so a reading that mixes them cannot produce either
        // plane: red moves with the column, green with the row, and blue is constant.
        let picture = image::RgbImage::from_fn(2, 2, |x, y| {
            image::Rgb([if x == 0 { 10 } else { 20 }, if y == 0 { 30 } else { 40 }, 255])
        });

        let values = planes(&picture);

        assert_eq!(values.len(), 12, "three planes of four pixels each");

        // **The first four are every red pixel**, in the order the picture's rows and columns run.
        assert_eq!(
            &values[0..4],
            &[10.0 / 255.0, 20.0 / 255.0, 10.0 / 255.0, 20.0 / 255.0],
            "the first plane is red"
        );

        // **The second four are every green pixel**, and an interleaved reading would carry 255 here.
        assert_eq!(
            &values[4..8],
            &[30.0 / 255.0, 30.0 / 255.0, 40.0 / 255.0, 40.0 / 255.0],
            "the second plane is green"
        );

        assert!(values[8..].iter().all(|value| *value == 1.0), "the third plane is blue");
    }

    /// **A residual equal to its own mean adds nothing**, which is the correction the edition's lift measured.
    ///
    /// The plate is handed over unchanged when the model has no detail to add, and it is lifted **11 levels** when the
    /// residual's average is added with it — **0.044 × 255 = 11.2**, the figure measured over **89 of 96** published
    /// pictures on *Science of Everyday Things*, Volume 2.
    #[test]
    fn a_residual_equal_to_its_own_mean_leaves_the_plate_alone() {
        let plate = image::Rgb([120, 120, 120]);
        let residual = [0.044_f32; 3];

        assert_eq!(reconstruct(plate, residual, residual), plate, "the average comes off, so nothing is added");

        // The same residual with no offset taken off is the lift the edition measured.
        let lifted = reconstruct(plate, residual, [0.0; 3]);
        assert_eq!(lifted, image::Rgb([131, 131, 131]), "0.044 of the scale is 11 levels");
    }

    /// **Three means and not one**, because the reader's green edge is a fact about one channel.
    #[test]
    fn each_plane_carries_its_own_offset() {
        // One pixel per plane: red at nothing, green at a third of the scale, blue at nothing — the shape
        // `p00002-01`'s bottom row comes out as.
        let view = [0.0_f32, 0.333, 0.0];

        assert_eq!(plane_means(&view, 1), [0.0, 0.333, 0.0], "a per-channel bias stays per-channel");
        assert_eq!(plane_means(&[], 1), [0.0; 3], "an empty plane has no offset to take off");
    }

    /// **Every plate is run**, and the number it needs is measured off its own resolution and not chosen.
    #[test]
    fn the_factor_is_the_plate_s_own_resolution_against_the_target() {
        assert_eq!(factor(&plate_at(100.0)), Factor { needed: 2, applied: MODEL_SCALE }, "100 dpi is blurry");
        assert_eq!(factor(&plate_at(BLUR_PPI)), Factor { needed: 2, applied: MODEL_SCALE }, "the floor is not below itself");
        assert_eq!(factor(&plate_at(300.0)), Factor { needed: 1, applied: MODEL_SCALE }, "above the target, still run");
        assert_eq!(factor(&plate_at(0.0)), Factor { needed: 1, applied: MODEL_SCALE }, "a plate with no resolution");
    }

    /// **The reader's own figures need no growth to print**, and the number is measured on them.
    #[test]
    fn the_printed_figures_need_no_growth_of_their_own() {
        // The published figures of *Science of Everyday Things*, Volume 2 — the smallest is 169 × 85 and the largest
        // 2 483 × 1 031, and 95 of the 96 carry at least 400 pixels on their shortest side.
        assert_eq!(factor(&plate_at(200.0)).needed, 1);
        assert_eq!(factor(&plate_at(400.0)).needed, 1);
        assert_eq!(factor(&plate_at(200.0)).applied, MODEL_SCALE, "the reader's gate runs every picture");
    }

    /// **The model is looked up by name and not assumed**, and an unset variable takes the default and says so.
    #[test]
    fn the_model_is_named_by_a_variable() {
        assert_eq!(model_path(), PathBuf::from(DEFAULT_MODEL), "unset takes the default");
    }

    /// **The reconstruction is a standing name and not a per-plate question** — unset takes the correction, and only
    /// `raw` returns to the reading the leg ran on before it.
    #[test]
    fn the_reconstruction_is_chosen_by_a_variable() {
        let taken = std::env::var(OFFSET_VARIABLE).ok();

        assert_eq!(offset_taken(), taken.as_deref() != Some("raw"), "the reading is the environment's own");

        match taken {
            Some(value) => std::env::set_var(OFFSET_VARIABLE, value),
            None => std::env::remove_var(OFFSET_VARIABLE),
        }
    }

    /// **The model runs in process, on the file the port wrote** — run with `cargo test -p extract -- --ignored`,
    /// because a fresh clone has no `portable_tools/` and the test would fail there rather than prove anything.
    #[test]
    #[ignore = "needs the ported model on disk"]
    fn the_ported_model_returns_four_times_the_size() {
        let path = model_path();

        if !path.is_file() {
            eprintln!("  {} is not on disk — the port has not been run", path.display());
            return;
        }

        let upscaler = Upscaler::load(&path).unwrap_or_else(|cause| panic!("the model would not load: {cause}"));
        let small = RgbImage::from_fn(16, 16, |x, y| image::Rgb([((x * 16) % 256) as u8, ((y * 16) % 256) as u8, 128]));

        let mut session = upscaler;
        let grown = session.upsample(&small).unwrap_or_else(|cause| panic!("the plate would not upscale: {cause}"));

        assert_eq!(grown.dimensions(), (16 * MODEL_SCALE, 16 * MODEL_SCALE), "four times the size on both sides");
    }

    /// **A missing model is an error and not a panic**, because a fresh clone has no `portable_tools/`.
    #[test]
    fn a_clone_without_the_weights_is_told_what_would_have_prevented_it() {
        let cause = Upscaler::load(Path::new("portable_tools/models/realesrgan/onnx/absent.onnx"));

        assert!(matches!(cause, Err(UpscaleError::Missing(_))), "a clone without the weights is told what to do");
    }
}