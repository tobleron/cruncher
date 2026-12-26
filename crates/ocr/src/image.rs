//! The picture Tesseract is handed (task 00251).
//!
//! `_python_scripts/processing/crunch.py:1008` renders the page with PyMuPDF and passes
//! `tobytes("png")` to the binary's stdin. The port has no PNG encoder — `pdfium-render` without
//! its `image` feature gives raw RGBA — and leptonica, which is what Tesseract reads through,
//! takes netpbm natively. A `P6` header over the same pixels is the smaller route and buys no
//! compression dependency for one subprocess call.

/// The page's pixels with the alpha channel dropped — three channels to the pixel.
///
/// The reference renders with `alpha=False`, and a scanned page carries nothing in it, so the fourth
/// channel is discarded rather than carried.
///
/// **One copy of the channel drop, and both readers use it.** The Tesseract leg needs it under a netpbm
/// header ([`pixmap`]) and the in-process reader needs it as `image::RgbImage`'s own layout
/// (`crates/ocr::model`, task `00284`), so the drop lives here and neither leg re-derives it.
pub fn rgb(rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgba.len().div_ceil(4) * 3);
    for pixel in rgba.chunks(4) {
        out.extend_from_slice(&pixel[..3.min(pixel.len())]);
    }
    out
}

/// A P6 netpbm image over the page's pixels, three channels to the pixel.
pub fn pixmap(width: usize, height: usize, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(header_size(width, height) + rgba.len());
    out.extend_from_slice(format!("P6\n{width} {height}\n255\n").as_bytes());
    out.extend_from_slice(&rgb(rgba));
    out
}

/// The header's own length, so a caller can size a buffer against it.
pub fn header_size(width: usize, height: usize) -> usize {
    format!("P6\n{width} {height}\n255\n").len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_is_netpbm_and_the_alpha_channel_is_dropped() {
        let image = pixmap(2, 1, &[255, 0, 0, 255, 0, 255, 0, 255]);

        assert!(image.starts_with(b"P6\n2 1\n255\n"));
        assert_eq!(image.len(), header_size(2, 1) + 6);
        assert_eq!(&image[header_size(2, 1)..], &[255, 0, 0, 0, 255, 0]);
    }

    #[test]
    fn a_truncated_row_still_encodes_what_is_there() {
        // A short buffer is a caller's bug, but the header must still describe the image.
        let image = pixmap(3, 1, &[1, 2, 3]);
        assert!(image.starts_with(b"P6\n3 1\n255\n"));
        assert_eq!(image.len(), header_size(3, 1) + 3);
    }
}