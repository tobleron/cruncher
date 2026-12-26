# The Picture Is Encoded Losslessly and Carries No Green Edge

**Priority:** 00411
**Status:** DONE — 2026-12-26
**Stage:** 10 — publish (`crates/publish`, carried by `crates/cli` at assembly)
**Created:** 2026-12-26
**Owner:** Agent

## Goal

**The published picture carries no green edge, and every pixel of the restoration arrives unaltered** — the small copy
is written **losslessly**, so the reader's own complaint (*"a green border around the image"*) is fixed at the step
that produced it and not patched over afterwards.

## Context

**The reader's ruling, 2026-12-26.** Asked which route the pictures take once the green was measured to be the encoder's
and not the format's, the reader chose **lossless**: *"Then make it lossless."*

**The green is the encoder's, and it is a Rust writer's** — measured on one plate at a time, `p00029-00`, 853 × 853:

| Route | Bytes | Green pixels |
| --- | --- | --- |
| The picture leg's own output (a PNG) | 1 070 858 | **0** |
| `image-webp` lossy, q80 — the route today | 153 716 | **3 408** |
| `image-webp` lossless | 617 920 | **0** |
| libwebp lossy, q80 (`cwebp`) | 112 016 | **0** |

The leg is **not** the source of it: `cargo run -p extract --example picture_steps` writes every step's panel and all
ten carry **0** green, so the frame appears only after the leg's own output. And it is **not** lossy WebP: libwebp —
the C library `cwebp` runs — is clean on the same picture, and `dwebp` reading the file the project wrote shows the
green, so the file carries it. `image-webp` 0.2.5 has **two** writers, a lossless one and a **pure-Rust VP8** one
(`src/lossy/`, with its own `yuv.rs`, `loop_filter.rs` and `arithmetic_encoder.rs`), and the second paints the frame.

**The frame's own shape is measured, not guessed**: green on the **last two rows and the last two columns** — rows 851
and 852 carry 853 green pixels each, columns 851 and 852 likewise, and 4 × 853 − 4 = **3 408** exactly — on a picture
whose size is not a multiple of 16 (853 % 16 = 5).

**Over the 96 plates of the reference book** (`cargo run -p publish --example webp_green`, against
`.tmp/figures_before_leg`, 59 626 060 bytes of PNG):

| Route | Bytes | Share of the PNG | Carrying green | Smaller than its PNG |
| --- | --- | --- | --- | --- |
| `image-webp` lossy, q80 | 5 518 602 | 9.3 % | **75 of 96** | 94 of 96 |
| `image-webp` lossless | 18 935 572 | 31.8 % | **0 of 96** | **96 of 96** |
| libwebp lossy, q80 | 4 391 570 | 7.4 % | 0 of 96 | — |

**Two of today's pictures come out larger than the PNG they were made from** — `p00002-01` by **140 693** bytes and
`p00003-01` by **4 099** — which is the case the module's own doc names and the lossy route still hits.

**A claim in the module's doc is stale and is re-taken here.** `crates/publish/src/webp.rs` records that *"a lossless
webp of a photographic plate is larger than the PNG it came from"*; measured over these **96**, lossless is **smaller**
on **96 of 96** at **31.8 %** of the PNG. The figure was taken before the picture leg was corrected.

**The library's own 7.1 % figure was taken with libwebp, and the product never ran it.** The module doc's
**7.1 % of the PNG** is `cwebp -q 80`; the route the product runs is `image-webp`'s writer at **9.3 %**. The two were
never the same encoder, which is why the doc's number and the folder's bytes did not agree.

## Steps

1. **The route is lossless** — `crates/publish/src/webp.rs`, `encode` reaches the lossless writer and carries no
   quality setting, because the lossless path has none.
2. **The call sites and the instruments follow it** — `small_copy` in `crates/cli/src/commands/assemble.rs`, and the
   two examples in `crates/publish/examples/` that took a quality.
3. **The route's revision moves**, so an entry whose mark names the old route runs the leg again rather than keeping
   pictures the previous route encoded.
4. **A regression test on a plate-sized picture**, decoding what the encoder wrote and asserting the frame is not
   green — the defect is measured on the artefact and not on the setting.
5. **The three entries that carry pictures are re-cut, re-assembled and re-published**, and the green is re-measured
   over the whole library against **116 of 154**.

## Verification

`cargo clippy --locked -p publish -p cli --all-targets -- -D warnings` and the two crates' suites, then
`python3 -I .tmp/green_all.py` over `data/archive` — **0** plates carrying green against **116** — and
`crunch --verify-archive <entry>` on all three, with `unzip -l book.epub` counting the media against the `<img>` tags
inside the chapters.

## What Was Done, and How to Verify It

**The route.** `publish::webp::encode` takes no quality and reaches `image-webp`'s **lossless** writer
(`params.use_lossy = false`); the container the encoder writes is `VP8L`, and two tests assert it — one on a plain
encode and one on an alpha picture. A regression test decodes what the encoder wrote and counts green pixels on a
ramp whose own pixels are never green: **0** on the lossless route at every size from **17 × 17** to **853 × 853**,
and **58 … 1 706** on the lossy one at the same sizes. The defect is measured on the artefact and not on a setting.

**The measurements, re-run.** `cargo clippy --locked -p publish -p cli --all-targets -- -D warnings` — clean on both.
`cargo test -q -p cli --bins` — **202 passed, 0 failed**. `cargo test -q -p publish --lib` — **49 passed, 0 failed**
(the route added one).

**The chain, over the three entries that carry pictures** (`.tmp/lossless_chain.sh`, log in `.tmp/lossless_chain.log`):

| Entry | Re-cut | Through the leg | PNG → WebP | book.epub | book.pdf |
| --- | --- | --- | --- | --- | --- |
| Rumi *(33p)* | 1 plate, 1.08 s | 1 | 32 015 → 12 296 (38.4 %) | **35 078** | 152 729 |
| Who Really Rules the World | 64 plates | 60 | 4 974 341 → 4 136 790 (83.2 %) | **4 196 707** | 5 775 659 |
| Science of Everyday Things Vol. 2 | 147 plates | 96 | 60 586 534 → 40 031 610 (66.1 %) | **40 038 623** | 64 370 830 |

**`--replate-entry` exists because the masters were gone.** `00404` took the pre-encode PNG out of the entry, so
`--assemble-entry` on Rumi ran in **0.99 s** and reported **no picture at all** — there was nothing to encode. The
command re-cuts the plates from the archived original (Pdfium, `figures::catalogue`), writes them into `figures/` and
refreshes `integrity.json`; measured **0.99 s** and **0** masters on an entry with no picture.

**`00404`'s ruling is met — no master is stored.** The first chain run left **55** PNG masters behind (**4** Icke,
**51** Science) because `pictures()` returned the fingerprints and the caller kept what it had. Re-cut, `pictures()`
returns the **reproduction keys** and `write_pictures` takes each one's master off disk; the run then reported
**3** renditions written per entry (**228 332 → 172 124**, 75.4 % for Icke; **218 953 → 69 998**, 32.0 % for
Science) and left **0** PNG. Republishing after that: Icke **63** pictures carried, epub **4 368 849**; Science
**99**, epub **40 108 452**. `--verify-archive` passes on all three, `unzip -l book.epub` counts **1 / 63 / 99**
media against the **1 / 63 / 99** renditions, and every `image::` citation in `book.adoc` is a `.webp` that resolves
on disk — **57** and **92** cited, none missing.

**The green, re-measured over the whole library** (`.tmp/green_all.py`, `.tmp/green_frame.py`):

| | Before | After |
| --- | --- | --- |
| Plates in the library | 154 | **163** |
| Carrying green | 116 | **32** |
| Carrying green **only in the 2 px frame** | **104** | **0** |
| Green pixels | — | **38 152** |
| *Science of Everyday Things* | 75 of 96 | **0 of 99** |

**The green that remains is the book's own artwork, and two plates were looked at.** *Children of the Matrix* has a
green title, a green lizard's eye and green falling code; the dollar bill's reverse is printed in green intaglio. The
**1 497** green pixels that sit in the outer 2 px are all on plates that also carry green inside — the picture's own
artwork reaching its edge — and no plate carries green at the edge and nowhere else, which is the encoder's signature.

## Notes

- **The cost is the reader's to see, and it is written down**: lossless is **3.4×** the bytes of today's lossy route
  over the same **96** plates, so the published ebook grows — *Science of Everyday Things* ships at **5 126 324** bytes
  today with **5 332 KB** of pictures beside it. The reader was given the figure and the three routes before choosing.
- **libwebp was offered and not taken.** It is the smallest of the three and clean, but it is the C library, and the
  project's Rust rule admits an external engine only where no Rust equivalent exists — here one exists, and its
  lossless path is the one that works.
- **The picture leg cannot be re-encoded without re-running it**: `00404` took the masters out, so the pre-encode PNG
  is not on disk and the only route back to it is the model again. That is why step 3 exists.
- **The size cost, as it landed.** The reader's chosen route costs the published ebook: *Science of Everyday Things*
  ships at **40 108 452** bytes against the **5 126 324** it carried before, and *Who Really Rules the World* at
  **4 368 849** against **690 059**. The pictures grew because the lossless writer keeps every pixel, which is the
  point of the choice — and the lossy route's own share of the PNG was **9.3 %** where lossless is **31.8 %**.
- **The 7.1 % figure in the module doc belonged to a program the product never ran.** It is `cwebp`; the route the
  product runs was `image-webp`'s pure-Rust VP8 writer at **9.3 %**, and the doc and the folder's bytes disagreed
  because the two numbers came from two different encoders. Both are re-taken in `crates/publish/src/webp.rs`.