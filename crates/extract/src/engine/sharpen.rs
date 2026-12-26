//! **The sharpening concern of the two legs** (task `00326`, round 7, for the picture leg; `00286` step 4 for the
//! crop leg's).
//!
//! **The reader asked whether the two passes are one function.** *"The unsharp mask used for cropping and scanning is
//! intended for text. Are we sure that the same will work for images? … If the output we need is the same, then we use
//! the same code path. But you have to reason and tell me if that is true."* **The mask is one code path** — [`mask`]
//! takes a channel count, so the crop leg runs it on one byte a pixel and the picture leg on three — **and the two
//! strengths are not**, on three measured differences in [`crops`](super::crops):
//!
//! | | The crop leg | The picture leg |
//! | --- | --- | --- |
//! | Channel | **grey** — `cut` returns a grey buffer | **colour** — a grey pass loses the picture's colour |
//! | Strength | a **soft page takes less** — [`crops::strength`] halves above the bar | a **smear takes more** — [`first_pass`] rises as the picture's own edge smear rises |
//! | Radius | one `SHARP_RADIUS` at **300 dpi**, sized for glyphs | the picture's own scale, and the leg knows its factor |
//!
//! **The picture leg's strength is computed from a second measure and not from [`spread`]** (task `00405`). The reader
//! set the figure for one picture by eye — *"the proper sharpness is around 40 for THIS particular image"* — and asked
//! how the rest are reached: *"how do we reach the sharpness 40 for this image with MATH, or with a calculation applied
//! on the image?"*
//!
//! **The answer is [`edge_smear`] over one constant**, and the reason it replaced the spread reading is that the two
//! measures answer different questions. **The spread counts how much difference a picture carries; the edge smear
//! measures how wide a transition is.** So a photograph with plenty of texture but soft edges reads as *sharp* under the
//! first and as *smeared* under the second — which is the difference a sharpness calculation has to see. Measured on the
//! two photographs the reader compared: within **0.015** of each other on the ratio while carrying **22.08** and
//! **5.54** of detail, and the batter's own spread of **9.648** put it past the target at **zero** sharpening — the
//! model received the plate unsharpened, which is why it read as doing nothing.
//!
//! **What is genuinely shared stays shared**, which is the point of the module: the mask and the measure read the same
//! box blur, so the two passes cannot drift apart, and [`crops::SHARP_PERCENT`] is [`MASK_SCALE`] and not a second
//! figure of the same one.

/// **The mask's own scale.** At **100** a pixel is pushed a full step away from its local average; at **0** the picture
/// comes back unchanged, so a caller can hold one code path. Measured as **the knee**: the spread reaches **66.5** here
/// and every step past it buys under **1 %**. The crop leg's `SHARP_PERCENT` is this figure and not a second one.
pub const MASK_SCALE: i32 = 100;

/// **The radius the measure runs at**, and it is the crop leg's own **2**, so the figure a picture is sharpened toward
/// is read on the same instrument the **66.5** knee was taken on. A picture's own scale does not change the *measure*
/// — it changes what the mask is applied to, which is [`mask`]'s channel count and the caller's radius.
pub const SCAN_RADIUS: i32 = 2;

/// **The bottom and top of the mid-tone band**, and both ends are the paper and the ink.
pub const MID_TONE_LOW: u8 = 40;
pub const MID_TONE_HIGH: u8 = 220;

/// **The local difference the finishing pass is sharpened toward**, in byte steps, and it is **measured on the reader's
/// own figures and not taken from the crop leg's knee.** Over the **96** published figures of *Science of Everyday
/// Things*, Volume 2 the spread runs **0.19** to **22.87** with a median of **6.02** and a **p90** of **13.45**; the crop
/// leg's **66.5** was measured on grey page crops at **300 dpi**, a different instrument, and a target of **24** put
/// **96 of 96** under it — so every picture would have taken close to the whole mask. **The median is the split**: half
/// the library needs no pre-sharpen and half does, which is what *"just make it looking normal not too edgy"* asks for.
///
/// **The first pass does not read this figure any more** (task `00405`) — it is computed from [`SHARPEN_CONSTANT`] over
/// [`edge_smear`], and the measured reason is in [`first_pass`]. It governs [`second_pass`] alone.
pub const SPREAD_TARGET: f64 = 6.0;

/// **The spacing a gradient is read across**, two pixels apart, and it is the same spacing the Python estimate reads on
/// the same plates. **A scan's edge is not one pixel wide**, so a one-pixel difference reads the grain of the plate as
/// well as its outline, and the measure would then be a texture count and not an edge width.
pub const EDGE_SPACING: usize = 2;

/// **The percentile of the gradient the measure reads at**, and it is **95**: a picture's mean gradient is dominated by
/// its flat areas, so the top of the distribution is where the edges live, and the ratio of the mean to it is what says
/// how wide those edges are.
pub const EDGE_PERCENTILE: f64 = 95.0;

/// **The constant between a picture's edge smear and the sharpness it takes**, and it is **40 ÷ 0.2578 = 155.1**, read
/// off the pair the reader named: the answer is *"the proper sharpness is around 40 for THIS particular image"* and the
/// picture is the baseball player, `p00044-00` of *Science of Everyday Things*, Volume 2, whose own edge smear measures
/// **0.2578**. **One point, not a fit** — and it is the point the four candidate mappings were chosen on, over the
/// **147** plates of that book.
///
/// **`DATA_CRUNCHER_SHARPEN_CONSTANT` overrides it**, because the constant is a calibration taken on one book's scanner
/// and another book's plates would be miscalibrated by it — the same rule [`upscale::MODEL_VARIABLE`] states for the
/// model's own path.
pub const SHARPEN_CONSTANT: f64 = 155.1;

/// **The variable that carries a different constant**, for a book whose plates were scanned otherwise than the one the
/// constant was anchored on.
pub const SHARPEN_CONSTANT_VARIABLE: &str = "DATA_CRUNCHER_SHARPEN_CONSTANT";

/// **The second pass is a third of the mask**, because the reader asked for *"one more pass for slight sharpening"* on
/// a picture the model has already been through. It is a scale and not a fitted strength: what it applies is
/// [`second_pass`]'s own arithmetic on the picture in front of it.
pub const POST_PASS_SCALE: i32 = MASK_SCALE / 3;

/// **How soft a picture is**, and every figure is read off the picture itself and not off a page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scan {
    /// **The share of the picture in the mid-tone band**, as a percentage. Typeset text has sharp transitions and few
    /// mid-tones; a scan, a halftone or an anti-aliased edge carries a large share.
    pub mid_tone: f64,

    /// **How far each pixel sits from its own local average**, as a mean absolute difference in byte steps. This counts
    /// how much difference a picture carries, and [`second_pass`] is computed from it.
    pub spread: f64,

    /// **How wide the picture's own transitions are**, as the mean gradient over its **95th** percentile —
    /// [`edge_smear`]'s reading, and the figure the first pass is computed from. **It is a ratio and not a count**, so it
    /// reads the blur and not the amount of detail a picture happens to carry.
    pub edge_smear: f64,
}

/// **The scan** — one picture, measured. The reader's first step: *"Before upscaling process an image is scanned for how
/// much blur they contain."*
#[must_use]
pub fn scan(gray: &[u8], width: usize, height: usize) -> Scan {
    Scan {
        mid_tone: mid_tone_share(gray),
        spread: spread(gray, width, height),
        edge_smear: edge_smear(gray, width, height),
    }
}

/// **The share of a picture or a page that is mid-tone**, as a percentage.
///
/// **Typeset text has sharp transitions and few mid-tones**; a scan or a halftone carries anti-aliasing halos and a
/// large share. Measured: text pages **1.41 %** – **6.34 %**, photograph pages **14.74 %** and **15.82 %**.
#[must_use]
pub fn mid_tone_share(gray: &[u8]) -> f64 {
    if gray.is_empty() {
        return 0.0;
    }

    let mid = gray.iter().filter(|&&value| (MID_TONE_LOW..=MID_TONE_HIGH).contains(&value)).count();
    100.0 * mid as f64 / gray.len() as f64
}

/// **The picture's own edge spread**, and it is the same box blur the mask subtracts, so the measure and the mask
/// cannot disagree about what a sharp edge is.
#[must_use]
pub fn spread(gray: &[u8], width: usize, height: usize) -> f64 {
    if gray.is_empty() || width == 0 || height == 0 {
        return 0.0;
    }

    let soft = blurred(gray, width, height, 1, SCAN_RADIUS.max(1) as usize);

    gray.iter()
        .zip(soft.iter())
        .map(|(&pixel, &average)| (pixel as i32 - average as i32).abs() as f64)
        .sum::<f64>()
        / gray.len() as f64
}

/// **How wide the picture's own transitions are** — the mean gradient over its **95th** percentile, read
/// [`EDGE_SPACING`] pixels apart — and it is the figure [`first_pass`] is computed from.
///
/// **A sharp edge concentrates its gradient and a smeared one spreads it**, so the ratio reads the blur and not the
/// content: it does not rise because a picture happens to carry more in it. Measured over the **147** plates of *Science
/// of Everyday Things*, Volume 2 the ratio runs **0.107** to **0.405** with a median of **0.199** over the **146** that
/// carry an edge, and the two photographs the reader compared sit within **0.015** of each other — **0.2578** for the
/// baseball player against **0.2430** for the actor Jack Buchanan — while carrying **22.08** and **5.54** of detail.
///
/// **A picture whose top decile carries no gradient takes the whole mask**, and that is a rule and not a guard: **one of
/// the 147** plates is flat enough for its **95th** percentile to be **0** — **96.82 %** of its pixels carry no gradient
/// at all — and the ratio of anything to zero is not a reading, so the ceiling is returned and the plate is sharpened as
/// hard as the mask allows rather than by a figure the guard invented.
#[must_use]
pub fn edge_smear(gray: &[u8], width: usize, height: usize) -> f64 {
    if gray.is_empty() || width <= EDGE_SPACING || height <= EDGE_SPACING {
        return 0.0;
    }

    let span = EDGE_SPACING;
    let mut gradients: Vec<f64> = Vec::with_capacity((width - span) * (height - span));

    for y in 0..(height - span) {
        for x in 0..(width - span) {
            let base = y * width + x;
            let across = f64::from(gray[base + span]) - f64::from(gray[base]);
            let down = f64::from(gray[base + span * width]) - f64::from(gray[base]);

            gradients.push((across * across + down * down).sqrt());
        }
    }

    let mean = gradients.iter().sum::<f64>() / gradients.len() as f64;
    let top = percentile(&mut gradients, EDGE_PERCENTILE);

    if top <= 0.0 {
        return MASK_SCALE as f64;
    }

    mean / top
}

/// **One percentile of a set of figures**, linearly interpolated between the two samples either side of the position —
/// the reading `numpy.percentile` takes by default, and the reason the Rust figure and the Python figure agree on the
/// same plate rather than drifting apart by a rounding.
fn percentile(values: &mut [f64], share: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }

    values.sort_by(f64::total_cmp);

    let position = share / 100.0 * (values.len() - 1) as f64;
    let low = position.floor() as usize;
    let high = position.ceil() as usize;
    let weight = position - low as f64;

    values[low] * (1.0 - weight) + values[high] * weight
}

/// **The first pass's strength, computed from the picture's own edge smear over one constant** — the reader's approved
/// route's own first step (task `00405`: *"Perfect. Approve of it and standardize this."*), and the route is sharpen,
/// then the model at four times, then back to the plate's own size.
///
/// **The direction is the reader's answer and not the old arithmetic's**: a picture whose edges are smeared takes
/// **more**, and one already carrying sharp transitions takes less, because the measure reads the *width* of a
/// transition and not the amount of difference a picture carries — so two photographs of the same texture but different
/// sharpness no longer read the same.
///
/// **Measured over the 147 plates of *Science of Everyday Things*, Volume 2**, the two forms against the reader's own
/// figure of **40** on `p00044-00`:
///
/// | | The spread arithmetic | The edge smear at [`SHARPEN_CONSTANT`] |
/// | --- | --- | --- |
/// | The reader's own picture | **0** | **40** |
/// | At zero | **45** of **147** | **0** |
/// | Under **10** | **58** | **0** |
/// | Over **80** | **59** | **1** |
/// | Median | **48.4** | **30.8** |
///
/// **The old form gave the reader's own picture nothing**, which is why the model received the plate unsharpened and read
/// as doing nothing. The new form gives it **40** by construction and a typical picture **30.8**, and the one over
/// **80** is the plate whose own top decile carries no gradient at all.
///
/// **The figure is only correct at the window it was given against**, so the caller runs it at
/// [`PRE_PASS_RADIUS`](super::pictures::PRE_PASS_RADIUS) — the reader's **40** was read off a picture sharpened with a
/// radius-**2** unsharp mask, and a constant calibrated on that figure and applied at a narrower one is miscalibrated.
/// Measured on the same plate: **24.58** at radius **1** against **25.96** at radius **2**, where the approved
/// instrument reads **25.76**.
#[must_use]
pub fn first_pass(scan: &Scan) -> i32 {
    let constant = std::env::var(SHARPEN_CONSTANT_VARIABLE)
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(SHARPEN_CONSTANT);

    (constant * scan.edge_smear).clamp(0.0, MASK_SCALE as f64).round() as i32
}

/// **The second pass's strength, computed per image and not fitted on a sample.** The reader: *"the edge analysis
/// should be PER image not a standard measured on a sample because each image is different"* — and the analysis is
/// exactly [`scan`], run on the picture in front of the pass, so a picture that came back sharper takes less than one
/// that came back softer. **No library constant stands in for it**; [`POST_PASS_SCALE`] is the ceiling of the pass and
/// not its answer.
#[must_use]
pub fn second_pass(scan: &Scan) -> i32 {
    let carried = (scan.spread / SPREAD_TARGET).clamp(0.0, 1.0);

    (POST_PASS_SCALE as f64 * (1.0 - carried)).round() as i32
}

/// **The unsharp mask over any number of channels**: every pixel is pushed away from the local average by `percent` of
/// the difference.
///
/// **One code path for both legs**, because the arithmetic does not care what a pixel holds. A strength of zero or less
/// returns the input unchanged, so a caller can hold one path and let the measurement decide.
#[must_use]
pub fn mask(pixels: &[u8], width: usize, height: usize, channels: usize, radius: i32, percent: i32) -> Vec<u8> {
    if percent <= 0 || pixels.is_empty() || width == 0 || height == 0 || channels == 0 {
        return pixels.to_vec();
    }

    let soft = blurred(pixels, width, height, channels, radius.max(1) as usize);

    pixels
        .iter()
        .zip(soft.iter())
        .map(|(&pixel, &average)| {
            let delta = (pixel as i32 - average as i32) * percent / 100;
            (pixel as i32 + delta).clamp(0, 255) as u8
        })
        .collect()
}

/// **Two box-blur passes** — one across each row and one down each column — with every window clamped to the picture, so
/// an edge pixel blurs against the picture and not against padding. **Per channel**, so a colour picture is blurred
/// channel by channel and not by averaging its three channels together.
#[must_use]
pub fn blurred(pixels: &[u8], width: usize, height: usize, channels: usize, radius: usize) -> Vec<u8> {
    let mut across = vec![0u8; pixels.len()];
    let mut down = vec![0u8; pixels.len()];

    for y in 0..height {
        for x in 0..width {
            let lo = x.saturating_sub(radius);
            let hi = (x + radius).min(width - 1);
            let span = (hi - lo + 1) as u32;

            for channel in 0..channels {
                let sum: u32 = (lo..=hi)
                    .map(|column| pixels[(y * width + column) * channels + channel] as u32)
                    .sum();
                across[(y * width + x) * channels + channel] = (sum / span) as u8;
            }
        }
    }

    for y in 0..height {
        for x in 0..width {
            let lo = y.saturating_sub(radius);
            let hi = (y + radius).min(height - 1);
            let span = (hi - lo + 1) as u32;

            for channel in 0..channels {
                let sum: u32 = (lo..=hi).map(|row| across[(row * width + x) * channels + channel] as u32).sum();
                down[(y * width + x) * channels + channel] = (sum / span) as u8;
            }
        }
    }

    down
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A flat field comes back unchanged and an edge is pushed apart**, and the two sides sit at **100** and **200**
    /// and not at **0** and **255**, so neither side is already against an edge of the range.
    #[test]
    fn the_mask_raises_contrast_on_an_edge_and_leaves_a_flat_field_alone() {
        let flat = vec![128u8; 16];
        assert_eq!(mask(&flat, 4, 4, 1, SCAN_RADIUS, MASK_SCALE), flat);

        let edge: Vec<u8> = (0..256).map(|index| if index < 128 { 100 } else { 200 }).collect();
        let sharpened = mask(&edge, 16, 16, 1, SCAN_RADIUS, MASK_SCALE);

        // The split falls between row 7 and row 8, so the two sides are read at the same column and on either side of
        // that line — not at two columns of one row, which is what the first writing did.
        let dark_side = 7 * 16 + 8;
        let light_side = 8 * 16 + 8;

        assert!(sharpened[dark_side] < 100, "the dark side of the edge is pushed darker, got {}", sharpened[dark_side]);
        assert!(sharpened[light_side] > 200, "the light side of the edge is pushed lighter, got {}", sharpened[light_side]);
    }

    /// **A strength of zero returns the input unchanged**, so a caller can hold one code path.
    #[test]
    fn a_strength_of_zero_returns_the_input_unchanged() {
        let pixels: Vec<u8> = vec![10, 200, 40, 255];
        assert_eq!(mask(&pixels, 2, 2, 1, SCAN_RADIUS, 0), pixels);
    }

    /// **A colour picture is masked channel by channel**, which is the difference the crop leg's grey buffer does not
    /// have: a flat channel is left alone while the two that carry an edge are pushed apart.
    #[test]
    fn a_colour_picture_is_masked_channel_by_channel() {
        // **One flat channel and two that carry an edge**, so an averaged reading would move all three together.
        let picture: Vec<u8> = (0..64)
            .flat_map(|pixel| {
                let split = if pixel < 32 { 40 } else { 200 };
                [90u8, split, 255 - split]
            })
            .collect();

        let sharpened = mask(&picture, 8, 8, 3, SCAN_RADIUS, MASK_SCALE);

        assert_eq!(sharpened.len(), picture.len(), "three channels, one byte each, and none dropped");

        // **The flat channel is untouched**, and that is what proves the mask ran on channels and not on averages.
        let red: Vec<u8> = (0..64).step_by(3).map(|index| sharpened[index]).collect();
        assert!(red.iter().all(|&value| value == 90), "the flat channel is left alone: {red:?}");

        // **The edge is pushed apart**, not averaged into its neighbours — the split falls at pixel 32, row 4.
        let light_side = 4 * 8 * 3 + 1;
        assert!(sharpened[light_side] > 200, "the lit side of the edge is pushed lighter, got {}", sharpened[light_side]);
    }

    /// **The measure reads a sharp field as carrying more than a blurred one**, which is what the first pass is computed
    /// from — and it is the same instrument in both directions.
    #[test]
    fn a_sharp_field_measures_higher_than_a_smooth_one() {
        let sharp: Vec<u8> = (0..256).map(|index| if index < 128 { 20 } else { 235 }).collect();
        let smooth: Vec<u8> = (0..256).map(|index| (128 - (index % 8) * 2) as u8).collect();

        assert!(
            spread(&sharp, 16, 16) > spread(&smooth, 16, 16),
            "a hard edge carries more spread than a ramp: {} against {}",
            spread(&sharp, 16, 16),
            spread(&smooth, 16, 16)
        );
    }

    /// **The first pass rises with the picture's own smear**, and the reader's own figure comes back at the figure they
    /// gave it — which is what the constant is for, and not a fitted number.
    #[test]
    fn the_first_pass_rises_with_the_picture_s_own_smear() {
        let smeared = Scan { mid_tone: 0.0, spread: 0.0, edge_smear: 0.5 };
        let typical = Scan { mid_tone: 0.0, spread: 0.0, edge_smear: 0.199 };
        let sharp = Scan { mid_tone: 0.0, spread: 0.0, edge_smear: 0.107 };

        assert!(first_pass(&smeared) > first_pass(&typical), "a smeared picture takes more than a sharp one");
        assert!(first_pass(&typical) > first_pass(&sharp), "the direction holds across the library's own band");

        // **The reader's own picture at the reader's own figure**: `40 ÷ 0.2578` is the constant, so the pair comes back
        // at **40**. The same picture under the arithmetic this replaced came back at **0**, on its own spread of
        // **9.648**, which is why the model received it unsharpened.
        let answered = Scan { mid_tone: 15.1, spread: 9.648, edge_smear: 0.2578 };
        assert_eq!(first_pass(&answered), 40, "the anchor comes back at the reader's own figure");
    }

    /// **The first pass is capped at the mask's own scale**, and a picture too small to be measured takes nothing —
    /// which is a different case from a flat one, and the two are not the same figure.
    #[test]
    fn the_first_pass_is_capped_and_an_unreadable_picture_takes_nothing() {
        let smeared = Scan { mid_tone: 0.0, spread: 0.0, edge_smear: 1.0 };
        assert_eq!(first_pass(&smeared), MASK_SCALE, "the constant over a ratio of 1 is past the mask's own scale");

        let unreadable = Scan { mid_tone: 0.0, spread: 0.0, edge_smear: 0.0 };
        assert_eq!(first_pass(&unreadable), 0, "a picture narrower than the spacing carries no reading");
    }

    /// **A hard edge reads lower than a smeared one**, and that is the property the first pass needs: the measure reads
    /// how wide a transition is and not how much difference a picture carries. **The two fields below carry the same
    /// endpoints and the same mean gradient**, and differ only in whether the split is one column or six.
    #[test]
    fn a_hard_edge_reads_lower_than_a_smeared_one() {
        let hard = profile(|column| if column < 8 { 40 } else { 220 });
        let smeared = profile(|column| match column {
            6..=11 => 40 + (column - 6) as u8 * 30,
            _ if column < 6 => 40,
            _ => 220,
        });

        assert!(
            edge_smear(&smeared, 16, 16) > edge_smear(&hard, 16, 16),
            "the walked split reads wider than the hard one: {} against {}",
            edge_smear(&smeared, 16, 16),
            edge_smear(&hard, 16, 16)
        );
    }

    /// **A field with no gradient at all carries no readable top**, so the measure returns the ceiling by the rule in
    /// [`edge_smear`] and not by a guard — the one plate of the **147** this caught, `p00002-01`, whose own **96.82 %**
    /// of pixels carry no gradient.
    #[test]
    fn a_field_with_no_gradient_takes_the_ceiling() {
        let flat = vec![128u8; 256];
        assert_eq!(edge_smear(&flat, 16, 16), MASK_SCALE as f64);
    }

    /// **A picture narrower than the spacing carries no reading**, and the measure says so rather than reading off a
    /// window that does not fit.
    #[test]
    fn a_picture_narrower_than_the_spacing_carries_no_reading() {
        assert_eq!(edge_smear(&[7u8; 4], 2, 2), 0.0);
        assert_eq!(edge_smear(&[], 0, 0), 0.0);
    }

    /// **The percentile interpolates between the two samples either side of the position**, which is the reading
    /// `numpy.percentile` takes by default — so the Rust measure and the Python estimate agree on the same plate.
    #[test]
    fn the_percentile_interpolates_between_the_two_samples() {
        let mut values = vec![0.0, 10.0, 20.0, 30.0];

        assert_eq!(percentile(&mut values, 50.0), 15.0, "the middle of four samples sits between the two mid ones");
        assert_eq!(percentile(&mut values, 0.0), 0.0);
        assert_eq!(percentile(&mut values, 100.0), 30.0);
        assert_eq!(percentile(&mut [], 50.0), 0.0, "an empty set has no percentile");
    }

    /// **One grey picture, sixteen columns wide**, built from a per-column profile and repeated down every row, so two
    /// readings differ in nothing but the shape of their own transition.
    fn profile(step: impl Fn(usize) -> u8) -> Vec<u8> {
        let columns: Vec<u8> = (0..16).map(&step).collect();

        columns.iter().cycle().take(256).copied().collect()
    }

    /// **The second pass is under the ceiling it is scaled from and still per image**, which is the reader's *"one more
    /// pass for slight sharpening"*. **It reads the spread and the first pass reads the smear** (task `00405`), so the
    /// two no longer sit on one reading and the test compares each against its own arithmetic instead.
    #[test]
    fn the_second_pass_is_under_its_ceiling_and_still_per_image() {
        let sharp = Scan { mid_tone: 0.0, spread: SPREAD_TARGET, edge_smear: 0.0 };
        let soft = Scan { mid_tone: 0.0, spread: SPREAD_TARGET / 4.0, edge_smear: 0.0 };

        assert_eq!(second_pass(&sharp), 0);
        // **`33 × 0.75` is `24.75`, which rounds to `25`** — and the integer product would have read `24`, so the
        // figure is written as the rounding it is and not as a truncated product.
        assert_eq!(second_pass(&soft), 25);
        assert!(second_pass(&soft) < POST_PASS_SCALE, "the finishing pass is under its own ceiling");
    }

    /// **The mid-tone share is the same figure the crop leg measured**, and the two ends are the paper and the ink.
    #[test]
    fn a_page_of_only_paper_and_ink_carries_almost_no_mid_tone() {
        let page: Vec<u8> = (0..1_000).map(|index| if index % 10 == 0 { 0 } else { 255 }).collect();
        assert!(mid_tone_share(&page) < 10.0);

        let halftone: Vec<u8> = (0..1_000).map(|index| (index as u32 * 7 % 256) as u8).collect();
        assert!(mid_tone_share(&halftone) > 10.0);
    }
}