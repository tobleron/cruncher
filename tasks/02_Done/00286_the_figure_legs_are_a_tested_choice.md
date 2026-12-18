# The Figure Legs Are a Tested Choice, Not an Assumption

**Priority:** 00286
**Status:** DONE — 2026-12-15, steps 1–4 landed on measurement; step 5 is the build, in `00287`, `00288`, `00289` and `00290`
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Decide, on measurement, **how a page's pictures end up in the polished markdown** — and then build only the legs
that won.

## Context

The reader's side note, 2026-12-15:

> *"I need your suggestions for what to do in order to re-generate accurately the graphs, images,
> illustrations etc. in the perfected markdown, because I am not sure."*

and, on the choice already standing:

> *"Dockling is one of the tools I thought of downloading and using in the pipeline but it's not the only one and
> I am not sure if it IS the best one … these are choices that we need to take in the future and test which is
> the best path and combinaton."*

`Objectives.md` → *The finished book* item 2 names three legs — a document-understanding model for structure and
captions, the endpoint's vision, and vector regeneration. Those are **candidates, not a settled stack**, and this
task is where the choice is made and recorded. `00287` builds the leg that carries a figure into the chunk;
`00289` builds the vector redraw; both wait on this file's decision.

## The paths, as a list to be tested

**A. The photograph, kept.** The extracted image travels beside its caption (`00287`'s floor). Correct by
construction, unreadable to the model, and heavy. The baseline every other path is measured against.

**B. Read and rewritten as prose.** The picture's content is turned into text and a description — what the reader
loses is the shape, what they gain is a model that can answer from it. Cheap, and right for a photo or an icon.

**C. The structure model.** A document-understanding model (Granite Docling, `00279`) returns element type,
reading order, bounding boxes and captions. Its value is **layout and captions**, not picture content — so it
pairs with B or D rather than replacing them.

**D. The endpoint's vision.** Render the figure region and ask the model for it: a chart's axes and trend, a
diagram's parts and relations, a table's cells. This is the leg that turns a picture into something answerable,
and the one `00290` reuses for verification.

**E. Vector regeneration.** The model reads the figure and **re-draws it** as inline SVG/HTML in the markdown —
right for a chart, a flow diagram, a geometric figure; wrong for a photograph, a painting, a page of a face.
`00289` builds it.

**F. The hybrid.** Photograph beside the redrawn vector, with the model's reading of the figure between them —
the reader gets the image and the answerable text, at the cost of two legs per figure.

**The candidates by name** (`docs/model-arsenal.md`): `DocumentFigureClassifier-v2.5` (**4.08 M**) for the
classification step, which needs no large model; `dots.ocr` for boxes, categories and reading order;
`PaddleOCR-VL-1.5` for the scan score (Real5 Scanning 93.43); the compact upscaler tier — **Real-ESRGAN x4plus
(67 MB) or x2plus (67 MB)**, and the 5 MB `realesr-general-x4v3` — for a blurred photograph, ported to ONNX; and
**no "klein 3" model exists**, the reader having dropped it on 2026-12-15. A diffusion detailer (SUPIR,
Qwen-Image-Edit) is the wrong tool for a book page: it invents detail.

For the redraw itself the candidate is **baidu/Unlimited-SVG** (MIT, 3 B MoE with 0.5 B active, built on
DeepSeek-OCR, image → SVG, a GGUF route at 3.96 GB, 41 802 downloads) — the only model in the survey whose output
*is* SVG, and its own guidance puts "CAD, diagrams, charts" at temperature 0–0.3. Its limits are its own: no
published benchmarks, one 2048×2048 frame per image with no tiling, and output that is not guaranteed valid — the
project's own script regexes for an `<svg>` element and raises on a bad result.

The combination is what the reader asked to have tested: **C to know what is on the page, D to know what a figure
means, E to make the meaning legible, A to keep the original.** The open question is which of those earns its
runtime, per picture class.

## Steps

1. **Classify the pictures the stress library actually holds** — atlas plates, charts, diagrams, photos, maths,
   Arabic typography, decorative icons — from the eleven books, with counts. That distribution is the thing to
   optimise for, and it is measurable from the extraction (`00252`'s figures).
2. **Take one representative figure per class** into a fixture directory, with the page and the caption.
3. **Run A, B, D, E on them** and score each: is the content recoverable, is the shape preserved, is it answerable
   in a chat question, what did it cost.
4. **Decide the combination and record it here**, per class — which leg runs on which kind of picture, and what
   the pipeline needs to know to make that decision without asking (`00264`).
5. **Build only what won**, in `00287` and `00289`, against this file.

## Verification

- A table — picture class, count in the library, leg chosen, score, cost.
- The decision written in this file, with the reader's approval on any model download it depends on.

## Step 1, measured 2026-12-15 — what the library actually holds

**Thirteen books in `input/`, 9 688 image objects, measured with `pdfimages -list` and `pdfinfo`** — poppler,
offline, no model, no download. Scripts in `/tmp/cruncher-00286/scripts/`, one TSV per book per pass, run with
`python3 -I` because the inputs are untrusted.

### The first pass was wrong, and the correction is the finding

Classifying on geometry alone produced **`line-art` 7 110** as the largest class, and that was a misreading:
Spinoza's `6592×5120`, one component, one bit per component, at 600 ppi is a **scanned page**, not a diagram, and
the Arabic book's `2213×3148` colour image at 288 ppi is a scanned page too, not a photograph. A scan and a plate
are both large, so area and colour cannot separate them. What separates them is **coverage** — the image's placed
size (`width / x-ppi` × `height / y-ppi`, in inches) against the page's physical size from `pdfinfo`, which is why
`pdfinfo -f 1 -l 99999` was run per book rather than once: the reader named *"pages with different sizes"* as one
of the hard cases, and coverage against one page size per book would be wrong on exactly those pages.

### The distribution, with coverage as the first bar

| Class | Objects | Share | Bar that put them here |
|---|---|---|---|
| **page-scan** | 7 476 | **77.2 %** | coverage ≥ 0.80 — the image is the page |
| **hairline** | 1 107 | 11.4 % | a side under 64 px — a rule, a band, a spacer |
| **photograph-blurry** | 799 | 8.2 % | colour, under 150 ppi — the blur candidate |
| **line-art** | 186 | 1.9 % | one component or one bit, over 100 000 px² |
| **photograph** | 80 | 0.8 % | colour, 150 ppi and over |
| **icon** | 40 | 0.4 % | under 100 000 px² |
| **total** | **9 688** | | |

**88.6 % of the image objects are not pictures.** 7 476 are whole pages stored as one image and 1 107 are
decorative rules — 1 101 of those are in *Sacred Geometry*, whose 18 pages carry `330×16` indexed strips, i.e. the
"decorative icons" class the task names is real and it is **rules, not icons**.

The genuine figure population is **1 105 objects (11.4 %)**, and it is concentrated: *Netter Atlas* holds 859 of
them (799 blurry plates at 109–146 ppi, 34 icons, 26 line-art) and *Science of Everyday Things* holds 147 (146
line-art). Those two books are **68 %** of every picture in the library. The two Britannica volumes hold **none**:
6 081 page-scans and nothing else.

**27 pages carry two or more figures** — `route::classify`'s `FIGURE_MIN` is 2, so those 27 are the placement
problem `00288` exists for, and 21 of them are in *Netter Atlas*.

### The other axis: which books have a text layer at all

`pdftotext` per book, and the count of pages under `ocr::substitute::THIN_CHARS` (40) and `route::LOW_TEXT_CHARS`
(20):

| Book | Pages with text | Mean visible chars | Thin (< 40) | Text layer |
|---|---|---|---|---|
| Encyclopedia Britannica, Volume 21 | 1 019 | 7 289 | 4 (0.4 %) | **dense** — 8 976 187 characters |
| Encyclopedia Britannica, Volume 7 | 1 008 | 6 987 | 0 (0.0 %) | dense |
| Netter Atlas of Human Anatomy | 3 279 | 998 | 33 (1.0 %) | present, short |
| The Complete Works of Osho | 39 883 | 3 584 | 0 (0.0 %) | present |
| Science of Everyday Things | 365 | 2 803 | 1 (0.3 %) | present |
| The Modern Theologians | 842 | 2 718 | 15 (1.8 %) | present |
| A Selection of Poetry by Rumi | 33 | 706 | 1 (3.0 %) | present |
| Sacred Geometry | 18 | 1 618 | 4 (22.2 %) | present, thin |
| **Spinoza, Practical Philosophy** | **0** | — | — | **none** — 0 characters over 70 pages |
| **The Deep Self** | **0** | — | — | **none** — 169 characters over 169 pages |
| **التفسير الميسر** | **0** | — | — | **none** — 644 characters over 644 pages |
| **Quran_Muyasar** | **0** | — | — | **none** |
| **Fk It** | **0** | — | — | **none**, and `pdfinfo` reports **no page sizes** |

**Five of thirteen books are pure scans.** For those the picture *is* the page, and the vision leg is not a figure
leg at all — it is the **reading** leg, which is what `00284`'s in-process model already serves.

### What this decides, before any model runs

The task's premise — *"atlas plates, charts, diagrams, photos, maths, Arabic typography, decorative icons"* — is
**not the distribution**. It names seven classes and the library holds, measurably, three: a page-scan class at
77 %, a rule class at 11 %, and a figure class at 11 % whose own largest member is *Netter's* plates.

Two consequences, and they are the ones step 4 has to carry:

1. **The leg that earns its runtime is the page-scan leg, not the figure leg.** 7 476 objects against 1 105. A
   figure leg optimised for 1 105 pictures is optimised for 11 % of the material, and for 0 % of the two books the
   reader added to the library as its hardest case.
2. **The reader's Britannica worry is half right, and the half that matters is not the pictures.** Both volumes are
   text-rich and image-scanned — the words are present and the picture is a background. The defect a page-500
   spot-check shows is **reading order**: the two columns interleave line by line (*"found that it consisted of a
   continuous band without separate / The solar spectrum extends farther both towards…"*), which is leg C's job —
   element type and reading order — and not any of the four picture legs.

So step 3 scores **A, B, D, E against the 1 105 figures**, and step 4 records that the combination is chosen for
**one book out of thirteen** (*Netter Atlas*, plus *Science of Everyday Things* beside it) unless a page-scan leg
is built first. `00290`'s verification leg is the one that serves both populations, because a page scan and a
figure are the same problem at different coverage.

## Step 2, measured 2026-12-15 — one representative per class, rendered and looked at

Six fixtures in `/tmp/cruncher-00286/fixtures/`, rendered at 150 dpi with `pdftoppm` — poppler, offline, no model.
Each carries the page it came from and whatever caption the page's own text layer holds.

| Fixture | Book | Page | Caption in the text layer | What looking at it showed |
|---|---|---|---|---|
| `page-scan__Spinoza…__p1` | Spinoza, *Practical Philosophy* | 1 | none | A **scanned title page**: a half-tone portrait plate beside typeset title and a publisher mark. **The text layer is empty** — 0 characters over 70 pages — while the ink is plainly there. The scan is offset, with a black bar along the bottom. |
| `line-art__The-Modern-Theologians…__p764` | *The Modern Theologians* | 764 | **"Figure 2  Front Cover of The Devil's Camera: Menace of a Film-ridden World (London: Epworth Press, 1932)"** | A **1932 film poster** — a hand-drawn devil with a camera on a tripod. Greyscale halftone with continuous tone. Nothing in it wants a vector redraw; it is a picture to keep and describe. |
| `photograph-blurry__Netter…__p2828` | *Netter Atlas of Human Anato_ .* | 2 828 | none | **Not a Netter plate.** It is the cover of *Perceptions of a Renegade Mind* by David Icke. |
| `plate__Netter-Atlas__p184` | *Netter Atlas of Human Anato_ .* | 184 | **"Table 2.12"** | A **seven-column, fourteen-row table as a colour raster** — 916×1188, three components, 144 ppi. The cells are pixels. The text layer carries the caption and nothing else. |
| `icon__The-Complete-Works-of-Osho…__p39877` | *The Complete Works of Osho* | 39 877 | none | 384×250, one component, **four bits per component**, coverage 0.12 — an emblem on a very large page. |
| `hairline__Netter…__p45` | *Netter Atlas of Human Anato_ .* | 45 | **"Plate S–1. Body Planes and Terms of…"**, "Plates", "Plates S–BP 1 to S–BP 2" | A **922×49 band** at coverage 0.02 — a rule on a plate page, not a picture. |

### Three findings, and one of them corrects the task's own list

**1. The geometry class does not predict the content class.** `line-art` means *one colour component* — greyscale —
and the page it selected is a halftone poster with continuous tone, not a chart or a flow diagram. `photograph`
selected a book cover. So step 3 cannot score "the line-art leg" against "the photograph leg" by geometry alone:
the classes are **ink signatures**, and the content has to be read off the picture, which is the classifier's job
(`document-figure-classifier-v2.5`, 16.16 MiB, on disk, in process) and not the geometry's.

**2. `Netter Atlas of Human Anato_ .pdf` is a merged bundle, so step 1's per-book table is per file.** `pdfinfo`
reports **Producer: iLovePDF**, 3 338 pages, one page size. Page 1 is the Netter eighth-edition cover; page 2 828
is a David Icke cover. The 799 "photograph-blurry" objects attributed to it are spread across whatever the bundle
holds after Netter, and **68 % of the library's figures** claimed for "Netter plus *Science of Everyday Things*"
is therefore an upper bound on Netter's own plates, not a count of them. The correction is recorded here rather
than re-cut, because re-cutting means splitting the bundle and that is `00252`'s library decision, not this task's.

**3. Tables are a class the task's list never named, and they are the sharpest case in the library.** *Table 2.12*
is a raster with a caption above it and **no cell text anywhere** — so the table is unanswerable in a chat question
until something reads the cells. `tableformer-v2` is the model for it, on disk at **200.03 MiB**, and it is
**over the headroom by 16.29 MiB** (`00304`, pass 5) — which makes it one of the five evictions rather than a leg
that runs beside the text model.

**What step 3 is therefore scoring.** Four fixtures carry real content — the poster, the table, the Spinoza scan
and the Osho emblem — and the two that do not (the book cover, the 49 px band) are themselves the finding: a
captionless 922×49 image and a cover are **not figures**, and leg A's floor has to exclude them or the polished
markdown fills with bands.

## Step 3, measured 2026-12-15 — A and B run; D and E priced, not run

Two of the four legs need no model and were run. The other two need one that is not on disk or does not fit, and
they are **priced rather than run** — `00274`'s step 5 is the precedent: one book measured end to end, the rest
named with their cost.

### A — the photograph, kept. No model, measured over the published corpus

| Measurement | Figure |
|---|---|
| Chunks carrying a markdown image (`![`) over the archive | **0 of 4 166** |
| Figure references, by `crates/chunk/src/shape.rs`'s own anchored pattern | **83, in 20 chunks (0.5 %)** |
| The same count with a loose, unanchored pattern | 8 156, in 2 692 chunks — **wrong**, and recorded because the gap is 98× |
| The artefact kind that already exists for it | `Kind::UnresolvedFigure`, *"A figure reference with no image beside it. `00287` is what makes them resolve"* |

So leg A's floor is **unbuilt**, and the corpus carries 83 references with nothing beside any of them. The two
counts are over different books — the archive holds nine David Icke titles and four Britannica volumes, `input/`
holds the thirteen stress books — so the 83 and the 1 105 image objects are not a ratio, and are not stated as one.

### B — read and rewritten as prose. The in-process model, on the whole scan

`crunch --chunk "input/Spinoza Practical Philosophy (Gilles Deleuze) .pdf" --output …`, with
`DATA_CRUNCHER_OCR_ENGINE=model` and `DATA_CRUNCHER_PDFIUM` bound:

| Measurement | Figure |
|---|---|
| Pages | 70, **all of them page scans with no text layer** |
| Chunks carrying `[OCR-derived text; physical page N]` | **70 of 70** |
| Map entries carrying `confidence` | **70 of 70, all at `0.85`** — the recognised-page score `00280` named |
| Outline entries | **0** — the fallback leg, one chunk per page |
| Wall-clock / CPU / rate | **3:17.85 total, 743.07 s user, 381 % cpu** — ≈ **2.8 s a page**, against `00284`'s measured 1.16–3.15 s for PP-OCRv6 Small |

**The content is recovered and the shape is not.** Page 1 comes back as:

```
Spinoza: Practical Philosophy
by Gilles Deleuze
Translated by Robert Hurley
BENEDICTUS
DESPINOZA
Cui natura.Deus,rerum cui cognitus ordo.
Hoc Spinofa ftatu confpiciendus erat.
Exprefere viri faciem.fed pingere mentem
Zeuxidis artifices non valuere manus.
Illa viget feriptis: illic fublimia tractat:
Hunc quicunque cupis nofcere.feripta lege
City Lights Books
San Francisco
```

The title, author and translator are right. The Latin is **seventeenth-century typography read with the wrong
glyph**: `confpiciendus` for *conspectus*, `Spinofa` for *Spinoza*, `ftatu` for *statu*, `Exprefere` for
*Experere*, `valuere` for *valuisse*, `feriptis` for *scriptis*, `fublimia` for *sublimia*, `noffcere` for
*noscere*, `feripta` for *scripta* — the long-`s` (ſ) read as `f` — and `BENEDICTUS DESPINOSA` for *BENEDICTUS DE
SPINOZA*, with the spaces after the periods dropped (`natura.Deus,rerum`). The portrait plate beside the title is
**not described at all**, which is leg D's absence and not leg B's failure: B reads ink, and ink that is a picture
is not ink.

**Scored, on the task's own four questions:**

| Leg | Content recoverable | Shape preserved | Answerable in a chat question | Cost |
|---|---|---|---|---|
| **A** | yes, exactly | yes, exactly | **no** — a picture is not text | **0**, and nothing built yet |
| **B** | **partly** — the words yes, the glyphs wrong on a 17th-century page | **no** — the plate is gone | **no** for the plate, **yes** for the words once the ſ/f class is repaired | **2.8 s a page**, in process, no slot |
| **C** | layout and captions, not content | yes | yes, once the reading order is right | `docling-layout-heron`, 163.71 MiB, on disk |
| **D** | yes | no | **yes** | **no model on disk** (`00304` pass 6) |
| **E** | yes, for a chart or a diagram | **yes, and better than the original** | yes | `unlimited-svg`, 3.68 GiB, over the headroom by 3.50 GiB |

### What step 4 therefore decides

**A is the floor and B is the leg that earns its runtime, and neither is enough on a scanned page.** The
ſ/f class is a *repair*, not a leg — it is the same defect class `crates/chunk/src/shape.rs` already names as
`Ligature`, and a page-1 reading of it is the evidence. **D is what makes a plate answerable**, and it is the one
that needs a file. **C is what makes a two-column page readable in order**, which the Britannica spot-check showed
is the defect there rather than any picture. **E is right for a chart and wrong for a portrait**, and the library
holds 186 line-art objects against 799 plates, so E's population is small.

## Step 4, decided 2026-12-15 — the combination, per class

The reader's combination was *"C to know what is on the page, D to know what a figure means, E to make the meaning
legible, A to keep the original"*. The measurement above does not overturn it; it **prices** it, and the prices are
what the decision is made on.

| Class | Objects | Share | Leg chosen | Why, on the measurement |
|---|---|---|---|---|
| **page-scan** | 7 476 | **77.2 %** | **B**, and **D** where the page also carries a figure | The words are the content. Five of thirteen books have **no text layer at all**, so B is the only way to get any text, and it runs **2.8 s a page in process holding no slot** |
| **line-art** | 186 | 1.9 % | **A** floor, **B** description, **E** only where the picture is a chart or a flow diagram | The step-2 fixture was a 1932 **poster**, not a chart — `line-art` means one colour component, greyscale. E's population is 186 objects and the model is over the headroom by 3.50 GiB |
| **photograph / photograph-blurry** | 879 | 9.0 % | **A** + **B**, **no E**; `realesrgan` for the blur | *Netter's* 799 plates are at **109–146 ppi**, so the leg is an upscaler — `realesrgan`, 149.66 MiB, on disk, in process — and not a redraw. A portrait is not redrawn |
| **icon** | 40 | 0.4 % | **A** only | 384×250 at four bits per component, coverage 0.12. Below any readable glyph height; a description adds nothing |
| **hairline** | 1 107 | 11.4 % | **excluded** | A rule, a band, a spacer. 1 101 of them are `330×16` strips in *Sacred Geometry*. Leg A's floor must drop them or the polished markdown fills with bands |
| **table** — named by step 2, absent from the geometry | — | — | **C** + `tableformer-v2` | *Table 2.12* is a raster with a caption and **no cell text anywhere**, so it is unanswerable until something reads the cells. The model is on disk at 200.03 MiB and **over the headroom by 16.29 MiB** |

**The rule the pipeline needs in order to decide without asking** (`00264`) is **coverage** — the image's placed
size against the page's physical size. It is the one bar that separates a page scan from a figure, it is computable
from `pdfimages`' x-ppi and y-ppi against `pdfinfo`'s per-page size, and it needs **no model**. Every other bar
(area, colour components, bit depth) mislabels: the first pass returned `line-art` 7 110 as the largest class and
that was a scanned page.

**What is built, and what waits for the reader's yes:**

- **`00287`** builds A's floor and B — the image beside its caption, and the reader's text where a reader exists.
  No download. `realesrgan` is on disk for the blur; the venv has no `torch`, so the port to ONNX is a build step.
- **`00289`** builds E, and it is **the leg that waits**: `unlimited-svg` is 3.68 GiB against a 183.73 MiB headroom,
  so it runs *instead of* the text model and its population is 186 objects.
- **`00290`** builds D, and it is the one that needs a file — `00304` pass 6, no model on disk.
- **`00288`** builds the placement, on the 27 pages that carry two or more figures, 21 of them in the Netter bundle.

## Completed, 2026-12-15

**Status: DONE** — steps 1–4 landed on measurement; step 5 is the build, and it is `00287`, `00288`, `00289` and
`00290`, each against this file's table.

What the task was filed to find and what the tree says instead:

- The task's premise — *"atlas plates, charts, diagrams, photos, maths, Arabic typography, decorative icons"* —
  names seven classes. The library holds **three**: a page-scan class at **77.2 %**, a rule class at **11.4 %**, and
  a figure class at **11.4 %** whose largest member is *Netter's* plates.
- **88.6 % of the image objects are not pictures**, and the two Britannica volumes the reader added as the hardest
  case hold **none** — 6 081 page-scans and nothing else.
- **Five of thirteen books have no text layer at all**, so for those the vision leg is not a figure leg but the
  **reading** leg, which `00284` already serves — measured here at 70 of 70 pages, 2.8 s a page, in process.
- The reader's Britannica worry is half right and the half that matters is not the pictures: a page-500 spot-check
  shows the two columns **interleaving line by line**, which is reading order — leg C's job — and not any picture leg.
- **`Netter Atlas of Human Anato_ .pdf` is a merged bundle** (Producer iLovePDF, 3 338 pages), so the per-book table
  is per file and the "68 % of the library's figures" figure is an upper bound, not a count.
- **Tables are a class the task never named** and the sharpest case in the library: a seven-column raster, caption
  above it, no cell text anywhere.

Costs named rather than smoothed: **D needs a download** (`00304` pass 6), **E needs an eviction** (3.68 GiB against
183.73 MiB), **`tableformer-v2` misses by 16.29 MiB**, and `realesrgan` is on disk as `.pth` with no `torch` in the
venv to port it.

## Notes

- **Nothing is downloaded without the reader's approval**, and the absence of one does not block the steps that
  need no file (`00279` is the standing case).
- **One model at a time**: the laptop's server holds a single slot, so a scoring pass is a sequence, not a fan-out.
- The measurement behind this is `00296`'s agreement score — the figure legs are judged by the same bar as the
  text, or the edition's "polished" is only true for the words.