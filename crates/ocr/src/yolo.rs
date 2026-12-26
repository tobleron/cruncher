//! The **second** layout classifier, in process (task `00396`).
//!
//! [`crate::layout`] is the first, PP-DocLayoutV4 over `oar-ocr`'s registry, and it is the one the pipeline runs
//! today. The reader's answer of 2026-12-23 put the second in its place — *"Test padlock + yolo capability on some
//! different PDFs to see which combo performs well"* — and this module is the second: **`yolo26s_doc_layout`**, an
//! Ultralytics YOLO26 fine-tuned on DocLayNet v1.2, **56 MB** on disk at
//! `portable_tools/models/yolo26-doc-layout/`, read by no other leg.
//!
//! ## What is measured about it, and what is not
//!
//! **The contract comes off the model's own header**, not off the model card. `ort.InferenceSession` reports the
//! input as **`images [1, 3, 1024, 1024]`** and the output as **`[1, 15, 21504]`** — four box coordinates and
//! **eleven** class scores over **21 504** candidate anchors, which is 128² + 64² + 32² for a 1024 input. The card
//! says the models were **trained at 1280×1280** and that 640 loses small elements, so the exported graph here is
//! **not** at the resolution the card names; [`SIDE`] is the header's figure and not the card's.
//!
//! **The class order is alphabetical and carries no names in the graph.** The ONNX export has no metadata names, so
//! [`LABELS`] is the order the PyTorch weights report — read off the file rather than assumed, because a wrong order
//! mislabels every region and the whole measure is label-dependent. Index **6 is `Picture`**, which is the one the
//! agreement check turns on.
//!
//! **Eleven labels against the first classifier's nineteen.** [`crate::layout`] records why that is a cost and not a
//! detail: DocLayNet's eleven *"collapse exactly the distinctions the book's defects turn on"* — `paragraph_title`,
//! `figure_title`, `table_title`, `aside_text`, `vertical_text` have no counterpart here. The measurement is what
//! settles whether the loss is paid for by agreement.
//!
//! ## The same shape, so nothing downstream drifts
//!
//! [`read`] returns [`crate::Page`] over [`crate::Element`], the first classifier's own types, and the boxes are in
//! **the pixels the page was handed** — the letterbox is undone and the render scale is not, so
//! [`crate::layout`]'s point conversion applies to both without a second rule.
//!
//! **`read` takes `&mut self`** because `ort` 2.0.0-rc.15's `Session::run` does (`session/run.rs:48`); the first
//! classifier's predictor hides that behind `&self`.

use std::path::PathBuf;

use image::imageops::FilterType;
use image::RgbImage;
use oar_ocr::core::ModelSource;
use ort::session::Session;
use ort::value::Tensor;

use crate::{Element, Page};

/// **The model's own input edge**, off the ONNX header: `[1, 3, 1024, 1024]`.
///
/// The model card names **1280×1280** as the training resolution and warns that 640 costs small elements, so the
/// exported graph is at neither the card's figure nor the default. The header is the fact and the card is a claim.
pub const SIDE: usize = 1024;

/// **The class order, as the weights report it** — alphabetical, and read off `yolo26s_doc_layout.pt` rather than
/// guessed, because the ONNX graph carries no names.
pub const LABELS: [&str; 11] = [
    "Caption",
    "Footnote",
    "Formula",
    "List-item",
    "Page-footer",
    "Page-header",
    "Picture",
    "Section-header",
    "Table",
    "Text",
    "Title",
];

/// **The confidence a candidate must reach to be a region.** Ultralytics' own default (`conf=0.25`); a lower bar
/// fills the page with candidates and a higher one drops the small elements the card warns about.
pub const CONFIDENCE: f32 = 0.25;

/// **The overlap at which two candidates of one class are the same region** — the standard 0.5, applied per class
/// and not across classes, which is Ultralytics' `agnostic_nms = false`.
pub const IOU: f32 = 0.5;

/// **The letterbox's fill value.** Ultralytics pads with 114 grey, not with black, so the padding is not read as
/// ink and a region is not pulled towards it.
const PAD_VALUE: f32 = 114.0;

/// Every way this leg can fail, in the same three shapes [`crate::LayoutError`] uses, so a caller can tell a missing
/// weight file from a page the session could not read.
#[derive(Debug, thiserror::Error)]
pub enum YoloError {
    /// The weights are not where the run looks for them. The shape `00282` asked for: the failure names what would
    /// have prevented it rather than falling into another route.
    #[error("the second layout model is not installed: {path} — set DATA_CRUNCHER_YOLO_MODEL, or place yolo26s_doc_layout.onnx in portable_tools/models/yolo26-doc-layout/")]
    MissingModel { path: PathBuf },

    /// The session could not be built — a corrupt weight file, or an ONNX Runtime the host cannot load.
    #[error("the second layout session could not be built: {message}")]
    Unbuildable { message: String },

    /// A page could not be read by the session that was built for it.
    #[error("second layout detection failed on page {page}: {message}")]
    Failed { page: u32, message: String },
}

/// One document's second layout session: the model built once, the pages read through it.
pub struct Yolo {
    session: Session,
}

impl Yolo {
    /// Build the session over the weights [`weights`] names. **Once per document**, not per page — the boundary
    /// [`crate::layout`] draws, for the reason it gives: the measured pipeline build is 42.74 s.
    pub fn open(source: impl Into<ModelSource>) -> Result<Self, YoloError> {
        let source = source.into();

        // **Named, not routed around** (`00282`'s rule): an in-memory source has no path to check, and a path that
        // is not there is the one failure a caller can act on before a page is read.
        if let Some(path) = source.as_path() {
            if !path.exists() {
                return Err(YoloError::MissingModel { path: path.to_path_buf() });
            }
        }

        // **The environment `oar-ocr` already built**, so this leg does not initialise a second ONNX Runtime beside
        // the first — the thread pool and the logging level are one configuration and not two.
        let environment = oar_ocr::core::inference::initialize_ort_environment()
            .map_err(|cause| YoloError::Unbuildable { message: cause.to_string() })?;

        let session = match &source {
            ModelSource::Path(path) => Session::builder(&environment)
                .and_then(|mut builder| builder.commit_from_file(path))
                .map_err(|cause| YoloError::Unbuildable { message: cause.to_string() })?,
            ModelSource::Memory(bytes) => Session::builder(&environment)
                .and_then(|mut builder| builder.commit_from_memory(bytes))
                .map_err(|cause| YoloError::Unbuildable { message: cause.to_string() })?,
        };

        Ok(Self { session })
    }

    /// Read one page's regions. The boxes come back in **the pixels the page was handed**, with the letterbox
    /// undone and the render scale left for [`crate::layout`]'s own conversion.
    pub fn read(&mut self, width: usize, height: usize, rgb: &[u8], page: u32) -> Result<Page, YoloError> {
        let image = RgbImage::from_raw(width as u32, height as u32, rgb.to_vec()).ok_or_else(|| {
            YoloError::Failed {
                page,
                message: format!("the page's pixels are {width}×{height} and do not fill {} bytes of RGB", rgb.len()),
            }
        })?;

        let (across, down, scale, offset_x, offset_y) = letterbox(width, height);

        let resized = image::imageops::resize(&image, across as u32, down as u32, FilterType::Triangle);
        let plane = plane_of(&resized, across, offset_x, offset_y);

        let input = Tensor::from_array(([1, 3, SIDE, SIDE], plane))
            .map_err(|cause| YoloError::Failed { page, message: cause.to_string() })?;

        let outputs = self
            .session
            .run(ort::inputs!["images" => input])
            .map_err(|cause| YoloError::Failed { page, message: cause.to_string() })?;

        let (_, scores) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|cause| YoloError::Failed { page, message: cause.to_string() })?;

        let anchors = scores.len() / (4 + LABELS.len());

        Ok(Page {
            elements: regions(scores, anchors, width, height, scale, offset_x, offset_y),
            reading_order: false,
        })
    }
}

/// **The second classifier's weights**, from `DATA_CRUNCHER_YOLO_MODEL` or the project folder.
///
/// **A separate variable and not a second value of `DATA_CRUNCHER_LAYOUT_MODEL`**, because the two are compared and
/// not substituted: `00396` measures both combinations, and one variable carrying both would make the first's
/// figures unreproducible once the second is in place.
#[must_use]
pub fn weights() -> PathBuf {
    std::env::var_os("DATA_CRUNCHER_YOLO_MODEL")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            crate::layout::project_folder()
                .join("portable_tools")
                .join("models")
                .join("yolo26-doc-layout")
                .join("yolo26s_doc_layout.onnx")
        })
}

/// One surviving candidate, before it becomes an [`Element`].
#[derive(Debug, Clone, Copy, PartialEq)]
struct Candidate {
    /// The bounds in the page's own pixels, `x0, y0, x1, y1` from the top-left.
    bounds: [f32; 4],
    label: usize,
    score: f32,
}

/// **The letterbox geometry**: the two edges the page is resized to, the scale it is scaled by, and the offsets the
/// padding puts it at inside the square. **Two edges and not one**, because a page resized to a square is stretched
/// and every box comes back with the wrong proportions — the longer edge fills the square and the other is padded.
///
/// **Public because the measurement reads it** (task `00396`): the agreement measure has to hand the *same* page to
/// both readings of the graph, so the geometry is one function and not a second copy in the probe.
///
/// A square is padded rather than stretched, because a stretched page gives the model a page it was never trained
/// on and every box comes back with the wrong proportions.
pub fn letterbox(width: usize, height: usize) -> (usize, usize, f32, usize, usize) {
    if width == 0 || height == 0 {
        return (SIDE, SIDE, 1.0, 0, 0);
    }

    let scale = (SIDE as f32 / width.max(height) as f32).min(1.0);

    let across = (width as f32 * scale).round().max(1.0) as usize;
    let down = (height as f32 * scale).round().max(1.0) as usize;

    (
        across,
        down,
        scale,
        (SIDE.saturating_sub(across)) / 2,
        (SIDE.saturating_sub(down)) / 2,
    )
}

/// **The page as the model reads it**: one float plane per channel, CHW, normalised to 0–1, with the padding filled
/// at [`PAD_VALUE`] and the resized page placed at the offset.
///
/// **Public because the measurement reads it** (task `00396`): the plane is the input the two readings of the graph
/// are compared on, so it is written out once and read by the other side rather than rebuilt.
pub fn plane_of(resized: &RgbImage, across: usize, offset_x: usize, offset_y: usize) -> Vec<f32> {
    let mut plane = vec![PAD_VALUE / 255.0; SIDE * SIDE * 3];

    // `Pixels` yields the pixels in reading order and carries no coordinates, so the row and column come from the
    // position — and the resized image is already `across × down`, so no bound is needed here.
    for (position, pixel) in resized.pixels().enumerate() {
        let (x, y) = (position % across, position / across);
        let pixel_at = (offset_y + y) * SIDE + offset_x + x;

        // **Each channel has a plane of its own**, so the channel's offset is a whole plane and not three floats:
        // `(channel, row, column)` sits at `channel * SIDE * SIDE + row * SIDE + column`. Writing the pixel's three
        // values at consecutive offsets — `pixel_at * 3 + channel` — is the *interleaved* layout, and the graph reads
        // the same buffer as channel-planed, so every page arrives sheared across the three planes. Measured on page
        // 9 of the reference book before the fix: the page read as **one `Picture` region covering the whole page**,
        // where the same bytes read channel-planed answer **130 candidates**, **80** of them `Text`.
        for (channel, value) in pixel.0.iter().enumerate() {
            plane[channel * SIDE * SIDE + pixel_at] = f32::from(*value) / 255.0;
        }
    }

    plane
}

/// **The regions a page's scores decode to** — the best class per candidate above [`CONFIDENCE`], carried back out
/// of the letterbox and through non-maximum suppression.
fn regions(
    scores: &[f32],
    anchors: usize,
    width: usize,
    height: usize,
    scale: f32,
    offset_x: usize,
    offset_y: usize,
) -> Vec<Element> {
    let classes = LABELS.len();

    let mut kept: Vec<Candidate> = Vec::new();

    for anchor in 0..anchors {
        let (best, score) = best_class(scores, anchor, anchors, classes);

        if score < CONFIDENCE {
            continue;
        }

        // The graph reports the centre and the extent in the **input's** pixels, so the letterbox is undone first
        // and the page's own pixels come out. `cx - w / 2` is the top-left because the model's boxes are centred.
        let centre_x = scores[anchor];
        let centre_y = scores[anchors + anchor];
        let span_x = scores[2 * anchors + anchor];
        let span_y = scores[3 * anchors + anchor];

        let undo = |value: f32, offset: usize| (value - offset as f32) / scale;

        kept.push(Candidate {
            bounds: [
                undo(centre_x - span_x / 2.0, offset_x),
                undo(centre_y - span_y / 2.0, offset_y),
                undo(centre_x + span_x / 2.0, offset_x),
                undo(centre_y + span_y / 2.0, offset_y),
            ],
            label: best,
            score,
        });
    }

    suppress(kept)
        .into_iter()
        .map(|candidate| Element {
            label: LABELS[candidate.label].to_string(),
            score: candidate.score,
            x: candidate.bounds[0].min(candidate.bounds[2]).max(0.0),
            y: candidate.bounds[1].min(candidate.bounds[3]).max(0.0),
            right: candidate.bounds[0].max(candidate.bounds[2]).min(width as f32),
            bottom: candidate.bounds[1].max(candidate.bounds[3]).min(height as f32),
        })
        .collect()
}

/// **The strongest class a candidate carries**, and its score — the argmax over the eleven scores at one anchor.
fn best_class(scores: &[f32], anchor: usize, anchors: usize, classes: usize) -> (usize, f32) {
    let mut best = 0;
    let mut score = f32::MIN;

    for class in 0..classes {
        let value = scores[(4 + class) * anchors + anchor];

        if value > score {
            best = class;
            score = value;
        }
    }

    (best, score)
}

/// **Non-maximum suppression, per class**, greedy by score: the strongest candidate stands and every later one that
/// overlaps it past [`IOU`] is dropped.
fn suppress(mut kept: Vec<Candidate>) -> Vec<Candidate> {
    kept.sort_by(|left, right| right.score.total_cmp(&left.score));

    let mut held: Vec<Candidate> = Vec::with_capacity(kept.len());

    for candidate in kept {
        let overlapping = held
            .iter()
            .any(|held| held.label == candidate.label && overlap(held.bounds, candidate.bounds) >= IOU);

        if !overlapping {
            held.push(candidate);
        }
    }

    held
}

/// **How much of the smaller box the other covers** — the intersection over the union, which is the figure
/// non-maximum suppression compares against [`IOU`].
fn overlap(left: [f32; 4], right: [f32; 4]) -> f32 {
    let across = left[2].min(right[2]) - left[0].max(right[0]);
    let down = left[3].min(right[3]) - left[1].max(right[1]);

    if across <= 0.0 || down <= 0.0 {
        return 0.0;
    }

    let shared = across * down;
    let own = (left[2] - left[0]) * (left[3] - left[1]);
    let other = (right[2] - right[0]) * (right[3] - right[1]);

    shared / (own + other - shared).max(1.0e-6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_class_table_is_the_weights_own_order_and_not_the_card_grouping() {
        // The card lists the eleven in a semantic grouping — Text, Title, Section-header first — and the weights
        // report them alphabetically, so the two orders differ and the table follows the weights.
        assert_eq!(LABELS.len(), 11);
        assert_eq!(LABELS[6], "Picture", "index 6 is the one the agreement check turns on");
        assert_eq!(LABELS[0], "Caption");
        assert_eq!(LABELS[10], "Title");

        let mut ordered = LABELS.to_vec();
        ordered.sort_unstable();
        assert_eq!(LABELS.as_slice(), ordered.as_slice(), "the table is in the order the weights report");
    }

    #[test]
    fn the_longer_edge_fills_the_square_and_the_other_is_padded() {
        // 1241×1582 px is the render this book's pages come out at at scale 2.0 (task 00322's measurement). A page
        // resized to a square would be stretched, so the tall edge fills the square and the wide one is padded.
        let (across, down, scale, offset_x, offset_y) = letterbox(1241, 1582);

        assert_eq!(down, SIDE, "the longer edge fills the square");
        assert_eq!(across, 803, "the shorter edge keeps its proportions");
        assert!((scale - 1024.0 / 1582.0).abs() < 1.0e-4);
        assert!(offset_x > 0, "the padded axis is centred");
        assert_eq!(offset_y, 0, "the filling edge is not padded");
    }

    #[test]
    fn a_square_page_is_not_padded_at_all() {
        let (across, down, _, offset_x, offset_y) = letterbox(1024, 1024);

        assert_eq!((across, down), (SIDE, SIDE));
        assert_eq!((offset_x, offset_y), (0, 0));
    }

    #[test]
    fn an_empty_page_has_a_geometry_rather_than_a_division_by_zero() {
        let (across, down, scale, _, _) = letterbox(0, 0);

        assert_eq!((across, down), (SIDE, SIDE));
        assert_eq!(scale, 1.0);
    }

    #[test]
    fn the_plane_is_normalised_and_the_padding_is_grey_not_black() {
        // A 2×2 page placed with no padding: the first pixel is red, the next across is black, and everything
        // beyond the page is padding — three readings of the same plane, so a swapped channel or a black fill
        // cannot pass.
        let page = RgbImage::from_fn(2, 2, |x, y| image::Rgb([if x == 0 && y == 0 { 255 } else { 0 }, 0, 0]));
        let plane = plane_of(&page, 2, 0, 0);

        assert_eq!(plane.len(), SIDE * SIDE * 3);
        assert!((plane[0] - 1.0).abs() < 1.0e-4, "the placed pixel's red channel reaches 1.0");
        assert!((plane[1] - 0.0).abs() < 1.0e-4, "the pixel beside it is black and not padding");
        assert!(
            (plane[2 * SIDE] - PAD_VALUE / 255.0).abs() < 1.0e-4,
            "the row below the page is padding, at 114 grey"
        );
    }

    /// **Every channel has a plane of its own**, and the graph reads the buffer channel-planed — so a pixel's three
    /// values sit one whole plane apart and not beside each other (task `00396`).
    #[test]
    fn the_three_channels_of_one_pixel_are_one_plane_apart() {
        // A page whose three channels differ, so a red pixel is red in the first plane, green in the second and blue
        // in the third. The interleaved reading — three consecutive floats — passes none of these.
        // **The two pixels differ in red**, so the first plane's second pixel is the second pixel's own red and the
        // interleaved reading — which would put the first pixel's green there — cannot pass.
        let page = RgbImage::from_fn(2, 2, |x, _| image::Rgb([if x == 0 { 255 } else { 0 }, 128, 1]));
        let plane = plane_of(&page, 2, 0, 0);

        let plane_size = SIDE * SIDE;

        assert!((plane[0] - 1.0).abs() < 1.0e-4, "the first plane holds the red channel at full value");
        assert!((plane[plane_size] - 128.0 / 255.0).abs() < 1.0e-4, "the second plane holds the green channel");
        assert!((plane[2 * plane_size] - 1.0 / 255.0).abs() < 1.0e-4, "the third plane holds the blue channel");

        assert!((plane[1] - 0.0).abs() < 1.0e-4, "the first plane's second pixel is the second pixel's own red");
    }

    #[test]
    fn the_strongest_class_at_an_anchor_is_the_one_the_region_carries() {
        // The graph is `[1, 4 + classes, anchors]`, so every row runs over the anchors and the four coordinate rows
        // come before the class rows. Both anchors are given here so the walk cannot read past the end.
        let anchors = 2;
        let scores = vec![
            10.0, 20.0, // centre, x
            30.0, 40.0, // centre, y
            5.0, 6.0, // extent, x
            7.0, 8.0, // extent, y
            0.1, 0.9, // class 0
            0.7, 0.2, // class 1
            0.4, 0.8, // class 2
        ];

        assert_eq!(best_class(&scores, 0, anchors, 3), (1, 0.7), "class 1 is strongest on the first anchor");
        assert_eq!(best_class(&scores, 1, anchors, 3), (0, 0.9), "class 0 is strongest on the second");
    }

    #[test]
    fn a_candidate_below_the_confidence_is_not_a_region() {
        let anchors = 1;
        let scores = vec![0.0, 0.0, 100.0, 100.0, 0.01, 0.02, 0.03, 0.04, 0.05, 0.06, 0.07, 0.08, 0.09, 0.10, 0.20];

        let elements = regions(&scores, anchors, 100, 100, 1.0, 0, 0);

        assert!(elements.is_empty(), "0.20 is under the 0.25 bar");
    }

    #[test]
    fn the_box_comes_back_out_of_the_letterbox_into_the_pages_own_pixels() {
        // A square page scaled by 1.0 with no padding returns the model's own box unchanged, which is the case
        // where the undo cannot be wrong.
        let anchors = 1;
        let scores = vec![
            50.0, 60.0, // centre
            20.0, 30.0, // extent
            0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 0.2,
        ];

        let elements = regions(&scores, anchors, 1024, 1024, 1.0, 0, 0);

        assert_eq!(elements.len(), 1);
        assert_eq!(elements[0].x, 40.0);
        assert_eq!(elements[0].y, 45.0);
        assert_eq!(elements[0].right, 60.0);
        assert_eq!(elements[0].bottom, 75.0);
    }

    #[test]
    fn the_weaker_of_two_overlapping_regions_is_dropped() {
        let strong = Candidate { bounds: [0.0, 0.0, 100.0, 100.0], label: 9, score: 0.9 };
        let weaker = Candidate { bounds: [2.0, 2.0, 102.0, 102.0], label: 9, score: 0.4 };
        let apart = Candidate { bounds: [400.0, 400.0, 500.0, 500.0], label: 9, score: 0.6 };

        let held = suppress(vec![weaker, strong, apart]);

        assert_eq!(held.len(), 2);
        assert_eq!(held[0].score, 0.9, "the strongest stands");
        assert!(held.iter().any(|candidate| candidate.bounds[0] == 400.0), "a region elsewhere is kept");
    }

    #[test]
    fn two_regions_of_different_classes_are_not_suppressed_against_each_other() {
        let text = Candidate { bounds: [0.0, 0.0, 100.0, 100.0], label: 9, score: 0.9 };
        let picture = Candidate { bounds: [0.0, 0.0, 100.0, 100.0], label: 6, score: 0.8 };

        assert_eq!(suppress(vec![text, picture]).len(), 2, "suppression is per class");
    }

    #[test]
    fn boxes_that_do_not_touch_do_not_overlap() {
        assert_eq!(overlap([0.0, 0.0, 10.0, 10.0], [20.0, 20.0, 30.0, 30.0]), 0.0);
        assert!((overlap([0.0, 0.0, 10.0, 10.0], [0.0, 0.0, 10.0, 10.0]) - 1.0).abs() < 1.0e-6);
    }
}