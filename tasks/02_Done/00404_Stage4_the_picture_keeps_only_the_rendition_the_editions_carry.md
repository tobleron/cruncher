# The Picture Keeps Only the Rendition the Editions Carry

**Status:** DONE
**Created:** 2026-12-25
**Owner:** Agent

- **Stage:** chunk (4) — the citation is written by `crates/chunk`, and the rest of the work is **publish (10)** and
  **archive (6)**, named here because a task that spans stages takes the first one it changes.
- **Filed:** 2026-12-24, from the reader's ruling of the same day.

## Goal

**`figures/` holds only the rendition the published editions carry**, and the AsciiDoc, the ebook and the printed
edition all cite it — so no image is stored twice and the original extraction is not kept beside it.

## The reader's ruling, 2026-12-24

> *"The original images if they are png and converted to restored sharpened and upscaled webp, they are the ones used in
> the published books and the original extractions are lost because the original pdf will be there any time we want to
> re-do the process. However no more storing of images other than the webp that will be used for the asciidoc, epub and
> pdf."*

**The reader's understanding was checked and is right.** The webp is encoded **after** the restoration — scan for blur,
sharpen at the strength the scan asks for, realesrgan ×4, resize back to the picture's own pixel size, sharpen again —
so the rendition **is** the recovery and not a copy of the page's own bitmap (`crates/cli/src/commands/assemble.rs`,
`write_pictures`).

**The one fact added back to the ruling.** WebP is lossy, so the published edition carries a **lossy copy of the
restoration**, and the original PDF is what makes re-making it possible. That is the reader's own reason for letting the
master go, and it holds — the master is recoverable from the source at any time.

## What is measured today

| Book | `.png` masters | `.webp` renditions | `figures/` |
| --- | --- | --- | --- |
| *A Selection of Poetry by Rumi* | 1 | 1 | 352 KB |
| *Who Really Rules the World* | 57 | 57 | 6 036 KB |
| *Science of Everyday Things, Vol. 2* | 96 | 96 | 69 652 KB |

**One rendition per master, on every book** — **154** pairs, so no cited plate is missing a rendition.

**On the reference book the masters are 64 364 KB against the renditions' 5 276 KB** — **8%** of the bytes. The
published editions carry the masters today: `book.epub` **64 658 162** bytes and `book.pdf` **84 409 022** bytes, with
**92** `<img>` tags inside **32** chapters, so the pictures are cited and displayed.

**The citation names the master.** `crates/chunk/src/figures.rs` writes
`{FIGURES_DIR}/{}.png` from the plate's own name, which is why every cited file is a `.png` and every one of them
exists — measured on the reference book, **92** cited, **96** held, and **4** held by no chapter.

## Steps

1. **The citation names the rendition.** `crates/chunk/src/figures.rs`, the one place a plate's path is written, and the
   tests that assert the `.png` form.
2. **The leg stops keeping the master.** `write_pictures` in `crates/cli/src/commands/assemble.rs` writes the master and
   the copy beside it; the copy becomes the only picture, and the record the entry carries says so.
3. **The masters already on disk are removed**, and the entries re-cut, re-assembled and re-published so the editions
   cite what the folder holds.
4. **Measured on a book and re-measured** — the size of every published artefact before and after, over all three books
   that carry pictures, and the citation count against the folder count.

## Verification

`crunch --verify-archive <entry>` on all three books that carry pictures, and `unzip -l book.epub` counting the media
against the `<img>` tags inside the chapters — the two counts have to agree, because a picture the chapters cite and one
the package holds are different facts.
## The run, measured, 2026-12-24

**`figures/` holds one picture per plate, and every one is the rendition** — **0** masters and **154** renditions
(**1** + **57** + **96**) across the three books that carry pictures. Every entry verifies against its manifest.

| Book | `book.epub` before | after | `book.pdf` before | after |
| --- | --- | --- | --- | --- |
| *Science of Everyday Things, Vol. 2* | **64 658 162** | **5 085 873** | **84 409 022** | **30 786 671** |
| *Who Really Rules the World* | — | **690 809** | — | **4 833 246** |
| *A Selection of Poetry by Rumi* | — | **87 536** | — | **282 866** |

**The two counts agree inside the package**: **92** `<img>` tags in **32** chapters against **96** media files, every
one of them `.webp` — so the pictures are cited and displayed, and **4** plates are held by no chapter, which is the
defect `00368` already named and not a new one.

**The reference book's edition moved by 92 characters and that is the whole difference**: **1 239 381** characters after
the split-word fusions, **1 239 473** after the citation names the rendition — one character per cited picture, **92**
of them. The fusions survived the re-cut because `--word-splits` ran after it and re-wrote **2** chapters.

**The split-word pass answered differently on a fourth run** — *Britannica, pages 46-65* read `is + a` as **one word**
on the earlier run and as **two words** here, which is the right answer, and **0** chapters were written either way.

## What the reader's ruling cost, and what it did not

**It cost nothing that is recoverable.** The masters were derived: `figures/` is in `REBUILDABLE_ARCHIVE_FILES`, so an
entry verifies without any picture in it, and the archived original is the source the restoration is re-made from.

**It did not cost the citation.** `crates/cli/src/commands/publish.rs` filtered its media on a hard-coded `.png` and
the build stopped naming the citation — *"chapter cites figures/p00002-01.webp but no media bytes were supplied for
it"* — which is the same class of defect as the description lookup that stripped `.png` and carried **0** of **92**. Both
read the extension now, from the one constant.

## Completed, 2026-12-24

**What was done.** The citation names the rendition (`chunk::figures::PICTURE_EXTENSION`), the picture leg stops
keeping the master and takes the ones already on disk out, and the two readers that assumed a `.png` read the extension
instead. All six books are re-cut, re-assembled and re-published.

**How to verify.** `crunch --verify-archive <entry>` on all six, `unzip -l book.epub` counting the media against the
`<img>` tags in the chapters, and `ls figures/*.png` finding none. `cargo test -p chunk` **748 passed, 0 failed**,
`-p cli` **190**; clippy clean at both roots.

**Commits.** The filing is `164fc052f`; the work lands in the commit that carries it.
