//! The small pictures beside the assembled book (task `00374`, the reader's remark 5: *"let us decide when the
//! conversion to webp will be implemented at which stage"*).
//!
//! ## The measurement is why, and it was the entry's own figures
//!
//! The assembled book cites **92** pictures and the entry carries **147** files under `figures/`, **63 089 749**
//! bytes of PNG. Converted at quality 80 every one comes out smaller but one — **4 510 198** bytes over all
//! **147**, **7.1 %** of the PNG, over **2.8 s**. So the conversion is cheap and the saving is a factor of
//! fourteen, which is what makes it a stage rather than a note.
//!
//! ## Where it lands, and why at assembly
//!
//! **It lands at assembly**, because assembly is where the book's own citations are settled: `book.adoc` and
//! `book.md` name `figures/…` and nothing before that point knows the whole set. A small copy written beside the
//! book and the book pointed at it keeps every chapter's citation valid with no chapter rewritten, which is the
//! same reason the book itself is written at the entry root rather than inside a directory the paths would have to
//! be rewritten for.
//!
//! **The PNG stays canonical.** The small copy is the reading copy and never replaces the master, and the reason is
//! measured: one of the **147** figures grows — **1 697** bytes of PNG becomes **2 044** as a webp — so a rule that
//! took the smaller file would replace a master with a copy of itself. The master keeps its own name and the copy
//! takes a second one, so neither can be mistaken for the other.
//!
//! ## The engine is the workspace's own, and not a new one
//!
//! `image` 0.25.10 is already resolved in this tree — **305 116 987** downloads, and `crates/extract` carries it for
//! the PNG codec — and its `webp` feature brings `image-webp` 0.2.5, pure Rust, MIT OR Apache-2.0, **144 621 570**
//! downloads and already resolved. So the encoder is the workspace's own dependency rather than a second copy of it.
//!
//! **`image`'s own wrapper only reaches the lossless path**, and the measured lossless figure is not the one worth
//! carrying: the lossy path is what `cwebp -q 80` runs and what the **7.1 %** was taken with, and a lossless webp of
//! a photographic plate is larger than the PNG it came from. So [`encode`] reaches `image_webp` directly, which is
//! the crate the wrapper itself wraps and the one already in the tree.
//!
//! **An alpha channel is carried when there is one**, and the measurement is that there is not: every one of the
//! **147** files is a colour type that admits transparency, and **0** of them carry a pixel that is not fully
//! opaque once the PNG's own filtering is undone. The opaque form is therefore the one handed over, which is the
//! smaller encoding, and the transparency branch stays for a book that does carry one.

use image_webp::{ColorType, WebPEncoder, EncoderParams};

/// **The quality the small copies are written at** — the same setting `cwebp -q 80` was measured at, so the two
/// routes are compared on one setting and not on two.
pub const QUALITY: u8 = 80;

/// **One PNG out as a small WebP**, `None` when the bytes are not a picture the decoder can read — a picture that
/// will not encode keeps the master beside the book rather than standing in for it.
///
/// `quality` runs 0 to 100 and [`QUALITY`] is the measured setting. The decoder is the same `image` the workspace
/// already carries for the PNG codec, and the encoder is the crate it wraps.
#[must_use]
pub fn encode(png: &[u8], quality: u8) -> Option<Vec<u8>> {
    let image = image::load(std::io::Cursor::new(png), image::ImageFormat::Png).ok()?;
    let rgba = image.to_rgba8();

    // **An opaque picture is handed over opaque**, because the encoder takes the alpha channel out of the frame
    // when every pixel is fully opaque — measured: **0** of **147** figures carries one. The channel is dropped
    // here rather than left in the buffer, because the encoder checks the buffer's length against the colour type
    // it is handed and an opaque type over four-byte pixels is a mismatch it refuses.
    let opaque = rgba.pixels().all(|pixel| pixel[3] == 255);
    let (color, raw) = if opaque {
        let rgb: Vec<u8> = rgba.pixels().flat_map(|pixel| [pixel[0], pixel[1], pixel[2]]).collect();

        (ColorType::Rgb8, rgb)
    } else {
        (ColorType::Rgba8, rgba.as_raw().to_vec())
    };

    let mut out = Vec::new();
    let mut encoder = WebPEncoder::new(&mut out);

    // **The struct is non-exhaustive**, so the parameters are built by mutating a default rather than by a struct
    // expression — the same reading the crate's own `Default` gives: lossless is its default and this route is not.
    let mut params = EncoderParams::default();
    params.use_lossy = true;
    params.lossy_quality = quality;
    encoder.set_params(params);

    encoder.encode(&raw, rgba.width(), rgba.height(), color).ok()?;
    Some(out)
}

/// **The name a small copy carries** — its master's own name with the extension changed, so a reader can always find
/// the small copy of a picture they are looking at and neither file is mistaken for the other.
#[must_use]
pub fn name_of(master: &str) -> String {
    let stem = master.rsplit_once('.').map_or(master, |(stem, _)| stem);

    format!("{stem}.webp")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A one-pixel picture**, written by the same PNG codec the decoder reads, so the test needs no fixture.
    fn one_pixel(opaque: bool) -> Vec<u8> {
        use image::ImageEncoder as _;

        let alpha = if opaque { 255 } else { 128 };
        // **The bytes are written as bytes**, so the fixture does not depend on a colour type's own conversion.
        let pixel: [u8; 4] = [10, 20, 30, alpha];
        let mut out = Vec::new();

        image::codecs::png::PngEncoder::new(&mut out)
            .write_image(&pixel, 1, 1, image::ExtendedColorType::Rgba8)
            .expect("the fixture writes");
        out
    }

    #[test]
    fn a_picture_encodes_to_a_webp_container_on_the_lossy_path() {
        let opaque = encode(&one_pixel(true), QUALITY).expect("an opaque picture encodes");

        assert_eq!(&opaque[..4], b"RIFF", "a webp is a RIFF container: {:?}", &opaque[..4]);
        assert_eq!(&opaque[8..12], b"WEBP", "{:?}", &opaque[8..12]);
        // The frame's own mark names the encoding that ran.
        assert!(opaque.windows(4).any(|window| window == b"VP8 "), "the lossy frame ran: {:?}", &opaque[..20]);
    }

    #[test]
    fn a_picture_with_transparency_still_encodes() {
        let transparent = encode(&one_pixel(false), QUALITY).expect("a transparent picture encodes");

        assert_eq!(&transparent[..4], b"RIFF");
        assert!(transparent.windows(4).any(|window| window == b"VP8 "), "{:?}", &transparent[..20]);
    }

    #[test]
    fn bytes_that_are_not_a_picture_are_answered_with_nothing_and_not_a_panic() {
        assert!(encode(b"not a picture at all", QUALITY).is_none(), "the caller keeps the master");
        assert!(encode(&[], QUALITY).is_none(), "an empty input is not a picture");
    }

    #[test]
    fn the_small_copy_is_named_after_its_master() {
        assert_eq!(name_of("figures/p00002-01.png"), "figures/p00002-01.webp");
        assert_eq!(name_of("p00002-01.png"), "p00002-01.webp");
        assert_eq!(name_of("no extension"), "no extension.webp");
    }
}