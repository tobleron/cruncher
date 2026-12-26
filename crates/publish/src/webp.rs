//! The small pictures beside the assembled book (task `00374`, the reader's remark 5: *"let us decide when the
//! conversion to webp will be implemented at which stage"*).
//!
//! ## The measurement is why, and the route is the reader's
//!
//! The assembled book cites **92** pictures and the entry carries **147** files under `figures/`, **63 089 749**
//! bytes of PNG. Converted at quality 80 every one comes out smaller but one — **4 510 198** bytes over all
//! **147**, **7.1 %** of the PNG, over **2.8 s**. So the conversion is cheap and the saving is a factor of
//! fourteen, which is what makes it a stage rather than a note.
//!
//! **That figure belongs to libwebp, and the product never ran it** (task `00411`). It is `cwebp -q 80`; the route
//! the product runs was `image-webp`'s own lossy writer at **9.3 %**, and it carried a **green edge** on **75 of 96**
//! plates. Over the same **96** plates, measured with `cargo run -p publish --example webp_green`:
//!
//! | Route | Bytes | Share of the PNG | Green | Smaller than its PNG |
//! | --- | --- | --- | --- | --- |
//! | `image-webp` lossy, q80 | 5 518 602 | 9.3 % | 75 of 96 | 94 of 96 |
//! | `image-webp` lossless | 18 935 572 | 31.8 % | **0 of 96** | **96 of 96** |
//! | libwebp lossy, q80 | 4 391 570 | 7.4 % | 0 of 96 | — |
//!
//! **The reader chose lossless** (2026-12-26: *"Then make it lossless."*), and the cost is **3.4×** the bytes of the
//! route it replaces — which is why the published editions grow and the figure is written here rather than left to be
//! discovered. libwebp is the smallest of the three and clean, and it was offered: it is the C library, and the
//! project's Rust rule admits an external engine only where no Rust equivalent exists, and one does.
//!
//! ## Where it lands, and why at assembly
//!
//! **It lands at assembly**, because assembly is where the book's own citations are settled: `book.adoc` and
//! `book.md` name `figures/…` and nothing before that point knows the whole set. A small copy written beside the
//! book and the book pointed at it keeps every chapter's citation valid with no chapter rewritten, which is the
//! same reason the book itself is written at the entry root rather than inside a directory the paths would have to
//! be rewritten for.
//!
//! **The rendition is the only picture** (task `00404`, the reader, 2026-12-24: *"no more storing of images other
//! than the webp that will be used for the asciidoc, epub and pdf"*). The master is **not** kept beside it: the
//! archived original is the source the master can always be re-made from, and the citation names the rendition
//! (`chunk::figures::PICTURE_EXTENSION`). This paragraph used to say the opposite — that the small copy never
//! replaces the master — and it was written before that ruling landed.
//!
//! ## The engine is the workspace's own, and not a new one
//!
//! `image` 0.25.10 is already resolved in this tree — **305 116 987** downloads, and `crates/extract` carries it for
//! the PNG codec — and its `webp` feature brings `image-webp` 0.2.5, pure Rust, MIT OR Apache-2.0, **144 621 570**
//! downloads and already resolved. So the encoder is the workspace's own dependency rather than a second copy of it.
//!
//! **`image`'s own wrapper only reaches the lossless path**, and the figure that was given against it is wrong: this
//! module used to record that a lossless webp of a photographic plate is **larger than the PNG it came from**, and
//! measured over the **96** plates of the reference book it is **smaller on 96 of 96**, at **31.8 %** of the PNG. The
//! earlier figure was taken on the pictures as they were before the picture leg was corrected.
//!
//! **The crate carries two writers, and they are not the same program.** `image-webp` 0.2.5 has a lossless encoder
//! and a **pure-Rust VP8 writer** for the lossy one (`src/lossy/`, with its own `yuv.rs`, `loop_filter.rs` and
//! `arithmetic_encoder.rs`), and libwebp — the C library `cwebp` runs — is neither. The second is where the green
//! comes from: on `p00029-00`, 853 × 853, the picture leg's own output carries **0** green pixels and the lossy
//! writer's **3 408**, in a frame on the **last two rows and the last two columns** — 4 × 853 − 4 exactly, on a
//! picture whose size is not a multiple of 16 (853 % 16 = 5). `dwebp` reading the file the writer produced sees the
//! green, so the file carries it and not the reading of it. So [`encode`] reaches `image_webp` directly, on the
//! writer that does not paint it.
//!
//! **An alpha channel is carried when there is one**, and the measurement is that there is not: every one of the
//! **147** files is a colour type that admits transparency, and **0** of them carry a pixel that is not fully
//! opaque once the PNG's own filtering is undone. The opaque form is therefore the one handed over, which is the
//! smaller encoding, and the transparency branch stays for a book that does carry one.

use image_webp::{ColorType, WebPEncoder, EncoderParams};

/// **One PNG out as a small WebP, losslessly**, `None` when the bytes are not a picture the decoder can read — a
/// picture that will not encode keeps the master beside the book rather than standing in for it.
///
/// **There is no quality setting, because the lossless route has none** (task `00411`, the reader, 2026-12-26:
/// *"Then make it lossless."*). The lossy route it replaces took one and carried a green edge with it, and the
/// quality it was measured at — `cwebp -q 80`, the **7.1 %** this module used to quote — belonged to **libwebp**, a
/// different encoder from the one the product runs. The decoder is the same `image` the workspace already carries for
/// the PNG codec, and the encoder is the crate it wraps.
#[must_use]
pub fn encode(png: &[u8]) -> Option<Vec<u8>> {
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
    // expression — and the default's own setting is the one this route takes: lossless. There is no quality to set,
    // because [`EncoderParams::lossy_quality`] is read only on the lossy path.
    let mut params = EncoderParams::default();
    params.use_lossy = false;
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

    /// **A ramp with no green in it**, and its size is **not a multiple of 16** — the shape the green frame landed
    /// on. Written by the same PNG codec the encoder reads, so the test needs no fixture on disk.
    fn ramp(size: u32) -> Vec<u8> {
        use image::ImageEncoder as _;

        let width = size as usize;
        let pixels: Vec<u8> = (0..width)
            .flat_map(|row| {
                let value = (row * 255 / width.max(1)) as u8;

                // **Red and green together and blue falling**, so no pixel is green above both neighbours.
                (0..width).map(move |_| [value, value, 255 - value])
            })
            .flatten()
            .collect();

        let mut out = Vec::new();

        image::codecs::png::PngEncoder::new(&mut out)
            .write_image(&pixels, size, size, image::ExtendedColorType::Rgb8)
            .expect("the fixture writes");
        out
    }

    /// **Green above both neighbours by forty**, the reading the whole-library census takes, so the test measures the
    /// artefact with the same rule that found the defect and not with a second one.
    fn green_dominant(pixels: &[u8], stride: usize) -> usize {
        pixels
            .chunks(stride)
            .filter(|pixel| {
                pixel[1].saturating_sub(pixel[0]) >= 40 && pixel[1].saturating_sub(pixel[2]) >= 40
            })
            .count()
    }

    #[test]
    fn a_picture_encodes_to_a_webp_container_on_the_lossless_path() {
        let opaque = encode(&one_pixel(true)).expect("an opaque picture encodes");

        assert_eq!(&opaque[..4], b"RIFF", "a webp is a RIFF container: {:?}", &opaque[..4]);
        assert_eq!(&opaque[8..12], b"WEBP", "{:?}", &opaque[8..12]);
        // The frame's own mark names the encoding that ran.
        assert!(opaque.windows(4).any(|window| window == b"VP8L"), "the lossless frame ran: {:?}", &opaque[..20]);
    }

    #[test]
    fn a_picture_with_transparency_still_encodes() {
        let transparent = encode(&one_pixel(false)).expect("a transparent picture encodes");

        assert_eq!(&transparent[..4], b"RIFF");
        assert!(transparent.windows(4).any(|window| window == b"VP8L"), "{:?}", &transparent[..20]);
    }

    /// **The green frame is the artefact's, and this is where it is caught** (task `00411`). The route this test
    /// replaces put **192** green pixels on a **53 × 53** picture whose own bytes carry **0**, in a frame on its last
    /// rows and columns; the same picture read back out of the file this route writes carries **0**.
    #[test]
    fn the_encoded_picture_carries_no_green_frame() {
        let size = 53u32;
        let encoded = encode(&ramp(size)).expect("the ramp encodes");

        let mut decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(&encoded))
            .expect("what the encoder wrote decodes");

        assert_eq!(decoder.dimensions(), (size, size), "the picture comes back at its own size");

        let stride = if decoder.has_alpha() { 4 } else { 3 };
        let mut pixels = vec![0u8; decoder.output_buffer_size().expect("the buffer fits")];
        decoder.read_image(&mut pixels).expect("the frame reads");

        assert_eq!(green_dominant(&pixels, stride), 0, "the frame carries green");
    }

    #[test]
    fn bytes_that_are_not_a_picture_are_answered_with_nothing_and_not_a_panic() {
        assert!(encode(b"not a picture at all").is_none(), "the caller keeps the master");
        assert!(encode(&[]).is_none(), "an empty input is not a picture");
    }

    #[test]
    fn the_small_copy_is_named_after_its_master() {
        assert_eq!(name_of("figures/p00002-01.png"), "figures/p00002-01.webp");
        assert_eq!(name_of("p00002-01.png"), "p00002-01.webp");
        assert_eq!(name_of("no extension"), "no extension.webp");
    }
}