# The Paragraph Is Joined Across a Break, and the Picture Is Measured

**Priority:** 00405
**Status:** POSTPONED — 2026-12-26, the reader froze the restoration pipeline; criterion **4** is closed and criteria
**1-3** are open, with **40** against the bar of **31** and **133** against **109**. Previously `IN_PROGRESS`.
**Stage:** chunk
**Created:** 2026-12-24
**Owner:** Agent

## Goal

Revise the two defects the reader found by reading the finished edition — **a paragraph cut in the middle of a
sentence** and **the picture leg making every picture worse** — and re-measure both on the whole library before the
edition is handed back for reading.

## The reader's instruction, 2026-12-24

The reader, after finding three defects by eye: *"Listen, next time you ask for my revision, you have to revise first
with your normal defect detection to see if there is a regression or not, because I guess these defects are very
obvious."*

So the order is fixed: **the pipeline's own detector runs before the edition goes to the reader**, and what it reports
is checked against what the reader finds. A defect the reader can see and the detector cannot is a blind spot in the
detector, not a defect in the book alone.

## What the reader found, and what the detector says

Measured on *Science of Everyday Things*, Volume 2, 2026-12-24, after the re-cut and the published edition.

| What the reader saw | Where it is | The instrument |
| --- | --- | --- |
| A line break inside a sentence | **42** over the **31** chapter files | `paragraph_breaks.py` — the same reading over `book.adoc` |
| `A Resonance cycle of oscillation…` — a stray word inside the sentence | `chunks/00024_Resonance.adoc:24`, `book.adoc:4401` | `--assess-entry`, its class read **0** |
| `It so happens that the…` — a sentence with no end | `chunks/00023_Thermal Expansion.adoc:530` | not reported |

**The count is `_python_scripts/quality/paragraph_breaks.py`, and the first figure taken here is stale.** An inline
count over the assembled book returned **166** and over the **675** derived chapter files **169**; both are looser than
the project's own instrument, which also leaves out items, figures, anchors and line-block rows and requires the
continuation to open in lower case. The instrument reads **42**, and the same reading over `book.adoc` is **42**.

### The regression the re-cut opened

`02_Done/00387_Stage4_a_sentence_does_not_end_at_a_paragraph_break.md` closed on **31** for this book and **109** over
the six live entries. Re-run on the tree after today's re-cut:

| Entry | 00387 closed on | Now |
| --- | --- | --- |
| *A Selection of Poetry by Rumi* | **9** | **6** |
| *Encyclopedia Britannica*, first 100 pages | **41** | **30** |
| *Encyclopedia Britannica*, no text layer | **7** | **4** |
| *Encyclopedia Britannica*, pages 46–65 | **8** | **7** |
| *David Icke — Who Really Rules the World* | **21** | **19** |
| *Science of Everyday Things*, Vol. 2 | **31** | **42** |
| **Total** | **109** | **108** |

**The total is flat and one book is worse by 11.** Five fell and the reference book rose, so the re-cut reopened part of
the class it had closed — which is exactly the check the reader asked for, and it is why the number is taken per book
and not as a total.

**A second re-cut reproduces all three of the reader's findings exactly**, measured 2026-12-24 after the re-cut on the
corrected build: **42** breaks, `A Resonance cycle` in `00024` and `It so happens that the` in `00023`, all still there.
So the three are code defects and not stale artefacts, and the cut is deterministic across a re-run.

### The stray word

**The source page is read, and the reading above is wrong.** `cargo run -p extract --release --example lines -- <the
book> --show 276` prints the page's own lines with their left edges:

```
 84.6    63.7  CYCLES AND FREQUENCY. A
504.9    66.7  Resonance
 66.6    76.3  cycle of oscillation involves movement from a
 66.6    88.8  certain point in a certain direction, then a rever…
```

**`Resonance` is the page's running head**, printed at x **504.9** on a baseline **3 points** below the run-in line at
x **84.6**, and the body continues at x **66.6** on the next line. So the sentence is `CYCLES AND FREQUENCY. A cycle of
oscillation involves movement from a certain point…` and **`Resonance` is page furniture spliced into it** — not a word
the book prints inside the sentence. `find_phrase` on the same book prints the fused line as
`CYCLES AND FREQUENCY. A Resonance`, which is how the earlier reading of the page came to leave the head in.

**Where that leaves the fix.** The two are apart by **420 points** of left edge and **3 points** of baseline, so the
fact is that a line at a different left edge on the same baseline band is not the same line — and the join happens
**before** `running_head::strip` runs, so `strip` meets one line and has to take the head off its end. The bar that
rejects it is `opens_lower_case(body…next_back())`: the body `CYCLES AND FREQUENCY. A` closes on `A`, and
`carries_a_title_run(body)` is true, so both bars refuse. **Diagnosed at the page, not fixed.**

The edition reads:

```asciidoc
=== CYCLES AND FREQUENCY

A Resonance cycle of oscillation involves movement from a

certain point in a certain direction, …
```

Two defects on one line: **the chapter title is spliced into the middle of the sentence**, and **the paragraph is
broken where the sentence continues**. The label the title replaced is otherwise intact, so this is not a lost heading —
it is a heading written twice, once as the section and once inside the body.

### The sentence with no end

**The bar cannot see it, and the reason is measured.** `agreement.tsv` reads **3 542** tokens missing out of **206 464**
— **1.72 %** — and **364 of 365** pages carry at least one missing token, with **one** page complete. The page the
reader's sentence sits on is at **coverage 0.9897** with **8** tokens missing, so it passes the 0.90 bar and the
sentence is still cut. A loss spread one per cent over every page is invisible to a per-page bar, so the class needs a
figure of its own and not a lower threshold on the existing one.

The **source page breaks there itself**. Printed page at PDF index 270 ends `…Thus, the major fifth in the C Major
scale is C, D, E, F, G. It so happens that the` and carries the running head `274 SCIENCE OF EVERYDAY THINGS…` after
it; the continuation is on the next page. So the cut is the book's own and the edition has to close it — the sentence
exists in the source and nowhere in the edition. The section the sentence sits in is mapped to **no page**:
`start_page: null` at `map.yaml:21956`, while the sections either side carry **270–274**.

## The pictures, measured against the plates they came from

The pre-leg plates survive in the superseded entry, so the comparison is against the source and not against a claim:
`data/archive/_superseded/…/figures/`, **147** PNGs, no `_Picture_leg.md` beside them — the leg never ran on them.

**The webp conversion is innocent.** A plain quality-80 re-encode of the plate changes nothing: `p00011-00` detail
**39.61 → 39.78**, mean **146.7 → 146.8**. Every figure below is therefore measured upstream of the encoder.

- **Brightness.** **89 of 96** pictures are lighter in the edition, by **11–12** levels, and the dark end lifts with
  it — `p00028-00` from **3–255** to **28–255**, `p00308-00` from **2–255** to **31–255**.
- **Detail.** **30–43 %** less high-frequency energy in every picture sampled: `p00011-00` **39.61 → 24.70**,
  `p00145-00` **13.70 → 7.84**. The leg is softening, not restoring.
- **A green edge, on 37 of 96.** One or two pixels along the bottom and right — `p00002-01` at **(0, 101, 0)**. The
  plate has none and a plain re-encode has none, so the leg puts it there.
- **No picture changed size.** All **96** are carried at the plate's own pixel dimensions, so the leg's growth never
  reaches the edition.

### The cause, and why it is a number and not a guess

`crates/extract/src/engine/upscale.rs:181` adds the model's output to the upsampled plate as it stands, and the
output is a **residual whose own mean is 0.044** — measured in that file's own comment on the same plate.
**0.044 × 255 = 11 levels**, which is the lift measured on every picture. The green edge is the same add on one
channel, and the softening is the residual's low frequency added over a CatmullRom base and then resized back.

## The reader's decisions, 2026-12-24

Asked after the measurements above.

1. **Both defects, in one task** — over fixing the sentence breaks alone or the pictures alone, because one revision
   pass gives one checkpoint.
2. **The picture route is measured before it is chosen** — the corrected leg runs on a sample, the plate, the raw
   leg output and the corrected output are compared three ways, and the numbers decide.

## The three ways, measured, 2026-12-24

`cargo run -p extract --example picture_route` over **nine** plates — the ones measured above plus the two that carry
a green edge — against the plates in the superseded entry and the pictures the published edition cites. Read with
`_python_scripts/quality/compare_pictures.py`, which takes the four figures on every plate.

| | plate | the leg, as published | the corrected leg |
| --- | --- | --- | --- |
| `p00011-00` brightness | 146.7 | **157.9** | **146.6** |
| `p00011-00` detail | 39.61 | **24.70** | **31.93** |
| `p00011-00` green | 0 | **2** | **0** |
| `p00145-00` brightness | 92.3 | **103.9** | **92.3** |
| `p00145-00` detail | 13.70 | **7.84** | **12.84** |
| `p00262-00` detail | 4.18 | **2.95** | **5.78** |
| `p00002-00` detail | 0.30 | **0.26** | **0.91** |

**Over the nine:** brightness is back within six levels on **all nine** (the leg lifted **eight**), the green edge is
gone on **all nine** (the leg put it on **five**), and detail comes back **51–85 %** of what the leg lost — on **three**
plates the corrected figure lands **above** the plate (`p00262-00` **5.78** against **4.18**, `p00002-00` **0.91**
against **0.30**, `p00035-00` **11.08** against **9.88**).

**Confirmed by eye, not only by figure.** Three panels side by side, plate | published | corrected, at 3× on the same
crop: the published panel is washed and soft, the corrected panel is crisper and sits at the plate's own tone.

### The reader's choice, 2026-12-24

Asked with those figures: **the reference book first** — re-cut and re-published, then the same nine plates measured
against the published edition — over running all six books or holding until the text fix lands. The other two books
that carry pictures (**1** and **57**) follow once the reference book's figures come back.

## The four readings, on one plate and over the sample, 2026-12-24

`cargo run -p extract --example picture_variants` writes four PNGs per plate — the plate itself, the leg's two
sharpening passes with **no model**, and the leg with the model under each of the two reconstructions — so one run puts
both readings on disk and the reader is not comparing two builds. Both the model is loaded once per reading and the
standing name is restored after the load, because `std::env::set_var` is process-wide and the second session would
otherwise inherit the first one's reading.

The sheet is `_python_scripts/quality/picture_sheet.py`, **eleven panels** — four readings × three encodings, every one
at the same crop and the same zoom — and the figures under each are measured by `compare_pictures.py` and not asserted.

| Reading | `p00011-00` brightness | detail | green | lossless | q95 | q80 |
| --- | --- | --- | --- | --- | --- | --- |
| the plate | **146.7** | **39.61** | **0** | 185 562 | 155 038 | 65 774 |
| both passes, no model | **173.5** | **100.01** | **101** | 702 446 | 318 666 | 158 450 |
| the leg, offset taken off | **173.0** | **61.04** | **97** | 704 542 | 262 816 | 108 146 |
| the leg, offset taken | **183.1** | **60.16** | **96** | 703 270 | 260 126 | 106 422 |
| what the published edition carries | **146.7** | **24.75** | **0** | — | — | 58 556 |

**Over five plates** (`scan_variants.py`): **5 of 5** carry a green edge after the leg and **0 of 5** carry one on the
plate; **4 of 5** are lifted by the leg; **5 of 5** come back with more edge energy than the plate.

### What the readings disagree about

**The correction is real and it is not enough.** The offset fix takes **10** of the **36** levels the leg lifts
(`173.0` against `183.1`), and the passes account for the rest — the plate at **146.7** and both-passes-no-model at
**173.5** are the same **27** levels, so **the lift is the sharpening and not the model**.

**The detail figure is not a recovery figure on these plates.** The leg comes back with **60** of edge energy against
the plate's **40**, which reads as an improvement and is not one: a **27**-level lift and a mask applied at strength
**0** and **31** on a photograph put energy where there was none. The figure separates *what the model adds* from *what
the passes add* only where the passes are near zero, and on this plate they are not.

**The green is inside the mask and not a border.** `p00011-00` carries **52 871** green pixels after the passes and
**44 801** after the leg, spread over columns **0, 90, 94, 168, 310, 366** — the busiest column carries **275** — and
the top three rows carry **0**. It is the whole picture's colour being pushed toward green, not an edge the crop
caught. **The encoder is innocent of it**: the same readings encoded at quality 80 and 95 come back at **0**, and only
the lossless encoding keeps it, so the reader's own green edge was the leg's and the lossless route would have carried
it into the ebook.

**And the published edition's picture is not any of these four.** It measures **146.7 / 24.75 / 0** — the plate's own
brightness, less detail than the plate, no green — while every reading of the same plate here measures above the plate
in brightness and above it in detail. The two runs are not the same leg, and the figure that explains it is
`first 0, second 0` on this plate: **the scan reads a photograph as carrying more than the target**, so the leg takes
**no** sharpening on it, and the published picture is a plate that went through the model and nothing else.

## The colour noise, measured on the reader's own screen

The reader opened the sheet and sent a panel back: *"All the images are corrupt"* — and the panel is not corrupt, it is
the leg's. **Every plate in this book is grey** — the channel gap, the sum of the three differences between a pixel's own
channels, is **0.0** on all five — and every reading of the leg puts colour back on it.

| Plate | the plate | the published picture | the leg, offset taken off |
| --- | --- | --- | --- |
| `p00002-00` | **0.0** | **0.7** | **8.2** |
| `p00035-00` | **0.0** | **1.1** | **164.3** |
| `p00145-00` | **0.0** | **0.5** | **136.1** |
| `p00262-00` | **0.0** | **1.7** | **258.6** |
| `p00011-00` | **0.0** | **0.8** | **93.8** |

**The published picture is grey and the leg is not, and both came from the same plates** — so the two runs are not the
same leg. `p00011-00` reads `first 0, second 0` off its own scan, which is why the published copy carries no colour:
**the passes are what put the colour on**, and on a plate whose scan reads above the target they take no sharpening at
all and the model's residual arrives unsharpened.

**Over `p00011-00`, `73 %` of the leg's pixels carry a channel gap over 30** against **0 %** on the plate, and the green
count the sheet reports is the same fact read one way — **44 801** green pixels, spread over columns **0, 90, 94, 168,
310, 366** with **none** in the top three rows, so it is the whole picture and not an edge.

## The tree against the instructions added this week

**Seven conflicts and two instructions with no owner**, measured 2026-12-24 over every task file and every standing
document. Each is a place where two live files answer the same question differently.

1. **The eyes: inside the run or not.** The trust rule — *"a vision pass is trusted only after the reader's eyes have
   confirmed it"*, **5 of 365** pages read before publication — is quoted unmarked as standing in four live files, while
   three state the opposite: the eyes are a development instrument and *any document that puts the eyes inside a run is
   superseded*. The later line retires the **sample** and never retires the **trust rule** those files cite.
2. **Where a regression is caught.** The requirements file says success is *the count and the reader's eyes, together*,
   the reader looking at the book *"only at the end"*; this task fixes the reverse — the detector runs before the
   edition goes to the reader. Neither names the other.
3. **AsciiDoc against markdown.** Not compared at all, in three standing files; a live task keeps *"compare by title,
   not by position"* and lists the two-copy gap as an open defect. No successor named.
4. **The download threshold.** Over **200 MB** needs permission, crates and small assets exempt — applied in one task to
   **197 kB** of wheels as free — against *"download nothing without the reader's yes"*, cited as binding in another.
5. **The picture gate.** Every plate is upscaled and blur only sets the sharpening, in the task that owns it — against a
   **postponed** task stating *"no plate is upscaled that is not `blurry()`"*, with no successor named.
6. **The derived copy's size.** **1 305** in five files, **1 236** in five, **1 307** in one, and **1 305** is measured
   elsewhere as the *heading* count. None marked stale.
7. **The queue rules against the queue.** `01_In_Progress/` holds **one** file by the task system's own rule and holds
   **5**; `00_Pending/` allows one file per stage and holds **20**, with `chunk` ×4 and `extract` ×3. Two folders at the
   root hold nothing produced, against *"nothing produced sits at the top level"*, and are untracked.

**Two instructions have no owner.** The **marked word** (`[ai]#word#`) is stated in four files and closed as *"no leg
calls it yet"*, with no task carrying it. **Every published picture is upscaled** lives only inside the task that owns
it and is in no standing file.

## The route, step by step, on two plates

`cargo run -p extract --example picture_steps` writes every step out at the point the leg has it, and
`_python_scripts/quality/picture_route_sheet.py` puts them side by side at one crop and one zoom — because the leg is
one function with five steps inside it and nothing between them, so the steps cannot be seen from the code. The reader,
2026-12-24: *"show me exactly how you are processing the images."*

| Step | `p00011-00` brightness | detail | colour gap | `p00002-00` brightness | detail | colour gap |
| --- | --- | --- | --- | --- | --- | --- |
| the plate | **146.7** | **39.61** | **0.0** | **252.4** | **0.30** | **0.0** |
| step 2, the first pass | **146.7** | **39.61** | **0.0** | **252.4** | **0.34** | **0.0** |
| step 3, the model, offset taken off | **146.6** | **31.93** | **7.7** | **249.3** | **0.91** | **1.4** |
| step 3, the model, offset left on | **157.8** | **31.71** | **7.6** | **253.8** | **0.27** | **0.5** |
| steps 4 and 5 | **146.6** | **31.93** | **7.7** | **249.3** | **0.91** | **1.4** |
| what the leg writes | **146.6** | **31.93** | **7.7** | **249.3** | **0.91** | **1.4** |

### What the steps say, and what they contradict

**The two passes are not doing anything on either plate.** Step 2 comes back at the plate's own figures — **146.7 /
39.61** and **252.4 / 0.30** — because the scan reads `first 0` and `first 97`, and **97 of 100 on a plate at detail
0.30 is a mask over a picture with no edges to push**. The passes are not the damage; they are idle.

**The model is the only step that moves the picture**, and it moves it two ways at once: **11** levels of lift when the
offset is left on (`157.8` against `146.7`) and **8** levels of colour where the plate had none (`7.7` against `0.0`).
Steps 4 and 5 change nothing, so the whole of the difference is step 3.

**And the two readings disagree about which is better.** The corrected reading takes **8** levels of lift and puts **7.7**
of colour on; the uncorrected one takes **11** and puts **7.6**. **The correction buys brightness and pays in colour**,
and neither lands at the plate.

**The published edition's picture is grey and this run's is not, from the same plates.** `p00011-00` as published reads
**0.8** of colour gap and **24.75** of detail; the same plate through this leg reads **7.7** and **31.93**. So the two
runs are not the same leg, and the figure that explains it is the scan: `first 0, second 0` on this plate means the leg
took **no** sharpening on it, which is why the published copy stayed grey.

### The reader's own picture, and the model loses on it

The reader, 2026-12-24, on the plate the sheets were built on: *"you have processed the wrong picture, that is actually
some circles part of the PDF design, useless. Process the picture of the guy with baseball shooting."* — `p00044-00`, a
batter in striped uniform mid-swing, **405 × 590**.

| Step | brightness | detail | colour gap |
| --- | --- | --- | --- |
| the plate | **162.9** | **22.08** | **0.0** |
| step 2, the first pass | **162.9** | **22.08** | **0.0** |
| step 3, the model, offset taken off | **162.6** | **20.72** | **14.9** |
| step 3, the model, offset left on | **172.6** | **19.91** | **14.5** |
| steps 4 and 5, and what the leg writes | **162.6** | **20.72** | **14.9** |
| what the published edition carries | **162.4** | **15.64** | **1.6** |

**On a real photograph the model loses detail and puts colour on.** **22.08 → 20.72** with the offset taken off and
**19.91** with it left on, against **0.0** of colour on the plate and **14.9** after the model. **The published edition's
picture is the best of the four on colour** — **1.6** — and the worst on detail, **15.64**, because it took no sharpening
and no model at all.

**So the reader's own reading is right and the figure was right for the wrong reason.** The leg is not restoring on a
photograph: it takes **1.4** of detail off it and puts **14.9** of colour on a plate the book printed in grey. The
correction buys **10** levels of brightness — **162.6** against **172.6** — and nothing else.

### The model's own parameters, and the four-times picture

The reader, 2026-12-24: *"tell me about the model parameters or arguments that you use. And yes, keep the four times let
me see it."*

**Nine parameters, and none of them is a tile.** The file is `realesr-general-x4v3.onnx`, reached by
`DATA_CRUNCHER_UPSCALER` and unset it takes that one; the weights are **4.86 MB** of `.onnx.data` beside **21 KB** of
`.onnx`; the input is `[1, 3, h, w]` and the output `[1, 3, 4h, 4w]`, both dynamic axes; the scale is **4**, read off the
file because **48** output channels are **3 × 4 × 4**; the residual runs **-0.044 to 0.280** with a mean of **0.046**,
measured on this plate in Python against the same ONNX file; the offset is **taken** by default and **`raw`** on
`DATA_CRUNCHER_UPSCALER_OFFSET`; the print target is **200 dpi** against the plate's own resolution; and the factor is
**needed 1–2** against **applied 4** on every plate. **There is no tiling pass and no scale argument** — the model takes
the whole plate at once and grows it by four, and ComfyUI tiles by default where this pipeline does not, which is why a
large plate is one tensor and the peak is bounded by one plate at a time.

**The four-times picture is the model's best reading, and it is above the plate.**

| | size | brightness | detail | colour | row peaks |
| --- | --- | --- | --- | --- | --- |
| the plate | **405×590** | **162.9** | **22.08** | **0.0** | **80** |
| the model at **4×**, offset taken off | **1620×2360** | **162.3** | **22.95** | **9.5** | **850** |
| the model at **4×**, offset left on | **1620×2360** | **173.8** | **22.26** | **10.1** | **705** |
| the model back at the plate's size | **405×590** | **162.3** | **18.08** | **9.5** | — |
| what the leg writes | **405×590** | **162.6** | **20.72** | **14.9** | **166** |

**The resize back is what removes the upscaling**: **22.95** at four times against **18.08** back at the plate's own size,
and the plate is **22.08**. So the model's detail survives at four times and is **18 % below the plate** once it comes
back — which is the reader's own rule, *"they resize to the same size of the original"*, read as the cost it carries.

**And the row peaks at four times are 850 against the plate's 80**, because a four-times picture has four times the rows:
the figure does not survive a change of scale and is only comparable at one size.

## The detail question, and the size the page is drawn at

**The reader, 2026-12-24: *"why realesrgan is not improving level of detail?"*** — and the answer is a measurement at one
display size, because a detail figure is only comparable between pictures of the same size. On the batter (`p00044-00`,
405×590):

| the picture | size | detail |
| --- | --- | --- |
| the plate, as printed | 405×590 | **22.08** |
| the model's picture, shrunk back to the plate | 405×590 | **20.72** |
| the plate, enlarged | 810×1180 | **6.94** |
| the model's four-times picture | 810×1180 | **18.44** |
| the model shrunk back, then enlarged | 810×1180 | **6.41** |

**So the model does add detail, and the page was showing the wrong reading of it.** At the plate's own width its picture
reads below the plate, so a page composited there can only make the picture worse; at twice the width the four-times
picture carries **2.7 times** what an enlarged plate does. The leg resizes the four-times picture back to the plate's own
size, and that is where the improvement is lost — which is the reader's own rule, *"they resize to the same size of the
original"*, read as its cost.

**Decided without asking, and recorded here** (the reader: *"do not prompt me again, wait for my input"*): the tuning page
is drawn at **twice the plate's own width** rather than at the plate's own, and the left panel keeps the plate at its own
size and unresized. The reason is the table above — a page at the plate's own width cannot show the improvement, so the
size is the measurement's consequence and not a taste. The four-times panel is now written by the step example beside the
resized one, so both readings are on the page.

**The refresh fix is in the page and not in the script's ordering**: the live slot carries a picture from the first paint
(the plate at the display size), so a refresh shows a picture rather than an empty box, and a failed load leaves the
plate. Measured: the page is **5 770 428** bytes, every placeholder substituted, and the script parses.

## The model was handed a scrambled picture

**The reader, 2026-12-24: *"is there a way that realesrgan can produce more details?"*** — and the answer is a defect,
found by measuring the same plate through the same file two ways. The tensor is `[1, 3, h, w]`, which asks for three
planes: every red pixel, then every green, then every blue. `Upscaler::upsample` built it with
`pixels().flat_map(|pixel| pixel.0.iter())`, which is **interleaved** — red, green, blue, red, green, blue — so the
model's first plane held a repeating triple and it was handed a scrambled picture.

Measured on the batter, the same plate, the same ONNX file, both layouts:

| the reading | colour gap | detail |
| --- | --- | --- |
| interleaved in — **the leg's own layout** | **27.13** | **20.98** |
| planar in — the layout the tensor asks for | **9.50** | **22.95** |
| the leg's output, before the fix | **27.17** | **21.01** |

**The interleaved reading is the leg's, to within 0.04**, so the crosstalk is that line and not the model, the weights
or the encoder. After the fix, measured on the same plate: the leg at four times comes back at **colour gap 9.52** and
**detail 22.92**, and what the leg writes at the plate's own size at **2.04** and **18.20** — against the plate's own
**0.00** and **22.08**. `cargo test -p extract --lib` → **330 passed, 0 failed, 7 ignored**; clippy clean.

**And part of the detail figure was the crosstalk.** Colour noise counts as edge energy, so the pre-fix picture at the
display size read **18.44** where the corrected one reads **14.27** — the older figure was higher and less true. The
corrected picture is still **more than twice** an enlarged plate at the same display size (**6.94**), and the correction
removes two thirds of the colour the reader first complained about.

**The three levers that do raise detail, all measured at the display size on the correct layout**
(`_python_scripts/quality/model_detail.py`, five model runs):

| the reading | detail at 810 |
| --- | --- |
| the leg as it stands, the residual at ×1 | **14.27** |
| a sharpened plate fed in | **21.91** |
| the residual amplified to ×2 | **26.34** |
| the residual amplified to ×3 | **39.01** |
| the plate enlarged first, so the model lands at ×8 | **7.24** — the wrong move |

**The scan computed `first 0` for this plate**, so the model receives it unsharpened, and feeding it a sharpened copy is
worth **7.6** points of detail with no amplification at all. **The three other checkpoints are on disk** under
`portable_tools/models/realesrgan/` — `RealESRGAN_x4plus` (**67 040 989** bytes), `x2plus` (**67 061 725**) and
`x4plus_anime_6B` (**17 938 799**) — so a different model needs **no download**, but `_python_scripts/realesrgan_onnx.py`
refuses all three because their block architecture is not written, so exporting one is real work in torch.

**Nothing is downloaded and nothing is decided here**: the gain is not in the leg, the sharpened input is not what the
scan asks for, and the model swap is a cost the reader has not taken.

## The recommended change, drawn on one picture

**The reader, 2026-12-24: *"show me the change you want to do on the baseball picture in the HTML and let me see it."***
`_python_scripts/quality/recommendation_sheet.py` writes six panels of the batter, **every one whole and every one at
810 pixels wide**, and marks the two that are recommended. Measured on what is shown:

| the panel | detail | colour gap | row peaks |
| --- | --- | --- | --- |
| the plate, enlarged | **6.94** | **0.00** | **102** |
| what the book carries today | **5.67** | **2.18** | **88** |
| kept at twice the size | **14.27** | **3.65** | **500** |
| sharpened before the model, kept at twice | **21.91** | **4.56** | **412** |
| the model's detail turned up twice | **26.34** | **6.99** | **562** |

**Two figures the sheet puts in front of the reader rather than behind them.** *What the book carries today* reads
**below** a plain enlargement of the plate (**5.67** against **6.94**) and carries colour the plate does not — so the
picture leg is not restoring at the plate's own size, it is softening. *And the row peaks come with the enlargement*:
**500** against the plate's **102** at one display size, which is the horizontal lines the reader found at step 3 and
they are not removed by keeping the picture larger. Sharpening first carries fewer of them (**412**).

## The pre-sharpening sweep, at four times

**The reader, 2026-12-24, on the sheet: *"This one is good BUT sharpened before the model, kept at twice the size
recommended. It needs to be sharpened less before handing off to the model and try 4x upscale."*** So the model runs over
five pre-sharpening strengths and every panel is kept at **four times the plate**, 1620 pixels wide, and nothing is
resized back. Measured on the batter:

| sharpened before the model | detail | colour gap | row lines |
| --- | --- | --- | --- |
| **0** — what the blur scan computes | **22.95** | **9.50** | **842** |
| **60** | **23.23** | **9.67** | **775** |
| **100** | **23.27** | **9.73** | **739** |
| **150** | **23.30** | **9.73** | **711** |
| **200** — what the previous sheet fed it | **23.31** | **9.72** | **685** |

**The sweep runs the other way at this size from the one it ran at twice.** At twice the plate's width, more pre-sharpening
bought detail (**14.65 → 21.91**); at four times it buys **0.35** of detail and **157** fewer row lines. So the figure the
reader was shown at twice is a figure of the *display size* and not of the picture, and the two sizes answer two
different questions — which is why the page states its direction off its own two ends rather than carrying a number from
the other size.

**The row lines fall as the sharpening rises**, which is the opposite of what a sharpening pass usually does to an edge
count: the pass runs on the input the model reads, so a sharper input gives the model structure to work with and the
reconstruction comes back with fewer flat rows. The reader's instruction was for **less**, and the measurement points the
other way at this size, so the choice is put to them with both figures rather than settled here.

Committed `c5ab98941`.

## The route the reader chose, and what it buys

**The reader, 2026-12-24: *"if we sharpen 50 then 4x real esrgan then resize to original size. Then I see side by side
with the one on the PDF original, remove the rest from the HTML."*** So the page is **two pictures** and the sweep is off
it, and the three steps run in the order named.

Measured on the batter at **the plate's own size**, which is the size the book carries:

| | the plate | the chosen route |
| --- | --- | --- |
| brightness | **162.9** | **162.3** |
| detail | **22.08** | **27.27** |
| colour gap | **0.00** | **2.40** |
| green | **0** | **0** |
| row peaks | **80** | **94** |

**The route buys detail at the size the book carries**, and that is the figure the leg's own output did not reach — it
read **18.20** against the plate's **22.08** at the same size, after the layout correction. The **5.19** of detail comes
from the pre-sharpening the scan does not compute: the scan's strength on this plate is **0**, so the leg hands the model
a raw picture and takes the loss on the way back.

**And the row lines stay near the plate's** — **94** against **80** — where the four-times picture carried **842** at four
times and **500** shown at twice. So resizing back is what removes them, and the reader's route keeps the resize and the
detail together rather than trading one for the other.

**The cost is colour**: **2.40** of channel gap on a picture whose plate is **0.00**, and every plate in this book is grey.
That is the remaining defect on this route and it is small — the leg's own output carried **14.9** before the layout
correction.

Committed `f50c38dce`.

## The sharpness by calculation, and the measure that carries it

**The reader, 2026-12-24: *"the proper sharpness is around 40 for this particular image. But I am sure that some other
images will need either higher sharpness or lower, so the important question is how do we reach the sharpness 40 for this
image with MATH, or with a calculation applied on the image? What is the closest algorithm for that?"***

`_python_scripts/quality/sharpness_estimate.py` reads **five** measures off every plate in the book — **147** — and
anchors each on the reader's own **40** for this picture, whose spread the leg's scan measures at **9.759** and this
script at **9.648** (the leg truncates its grey to a byte). What each form gives across the whole library:

| the form | lowest | median | highest | under 10 | over 80 |
| --- | --- | --- | --- | --- | --- |
| inverse on spread — `40 × 9.648 / spread` | **16.9** | **100.0** | **100.0** | **0** | **82** |
| direct on spread — `40 × spread / 9.648` | **0.5** | **12.8** | **94.9** | **67** | **2** |
| the leg's own — `100 × (1 − spread / 16.08)` | **0.0** | **80.7** | **99.2** | **4** | **76** |
| **the edge smear — `40 × edge / 0.258`** | **16.6** | **30.8** | **100.0** | **0** | **1** |

**The closest algorithm is the edge smear**, and the reason is the shape of the band rather than any one figure: **0**
plates under **10** and **1** over **80**, with a median of **30.8**, so **one constant carries the whole library without
saturating at either end**. The measure is the mean gradient over its **95th** percentile — **a sharp edge concentrates
its gradient and a smeared one spreads it** — so it reads the blur and not the picture's content, which is the property a
per-image calculation needs. This picture's ratio is **0.258** and the constant it fixes is **155.1**.

**And the leg's own arithmetic points the wrong way for this standard.** `first_pass` is `100 × (1 − spread / target)`,
which reads a high spread as *detail already present* and sharpens only what is soft — so it computes **0** on this very
picture, which is why the model received it raw, and gives a median of **80.7** with **76** plates over **80** once the
target is moved to reach **40** here. Both directions are defensible; they are not the same standard, and the reader's is
the one that measures better on the picture in front of them.

**The page, at 40**, beside the PDF original: detail **22.08 → 25.76**, colour gap **0.00 → 2.34**, row peaks
**80 → 93**, brightness **162.9 → 162.4**. At **50** the same route read **27.27**, **2.40** and **94**, so the reader's
**40** sits between the two and buys **3.68** of detail at the size the book carries.

## The same route on a colour plate

**The reader, 2026-12-24: *"can you find a book where there is a colorful picture to show me what will happen with that?"***
Every plate in this book is grey — channel gap **0.00** — so the route had never been run on colour. The books were
scanned for it: **Netter Atlas** carries colour plates and **Britannica Illustrated Science Library** carries the largest,
**2614×1681** RGB images, and the plate taken is `p00056` of that book at **525×703**, chosen in the size range the
plates of this book sit in.

| | detail | colour gap | row peaks |
| --- | --- | --- | --- |
| the plate, as the PDF gave it | **12.81** | **210.10** | **101** |
| sharpened at **40**, then four times, back to the size | **15.93** | **208.43** | **110** |
| sharpened at **40.9** — the figure the algorithm computes | **15.96** | **208.42** | **108** |

**The colour survives the route**: **210.10** comes back at **208.43**, a fall of **1.67** on a picture carrying **210**,
and the detail rises **3.12**. So nothing in the three steps washes a colour plate out, which is the question the reader
asked and the answer is a measurement and not a hope.

**And the algorithm gives 40.9 on it**, within one level of the figure the reader set for the grey photograph — the same
finding as on Jack Buchanan's plate, where it gave **37.7**: the measure reads how the gradient is *distributed* and so
hands two different kinds of picture nearly the same number.

**Two facts the page depends on, measured here.** `UnsharpMask(percent=40.9)` raises **TypeError** on Pillow **13.0.0**
where `percent=40` runs, so a computed figure is rounded to a whole one and the panel says which it used; truncating
instead put **40.9** and **40** on the same picture and carried one picture twice. And the constant is carried across from
the picture it was fixed on rather than re-derived per book, because re-deriving it would set every panel of another book
to the reader's own figure.

## The route standardised, and what it lands on

**The reader, 2026-12-24: *"Perfect. Approve of it and standardize this."*** and *"Also document the specification to
exist where appropriate."* So the route went into the pipeline and the specification went into two documents.

**What the leg computes now, in `crates/extract/src/engine/`.** The first pass is `sharpen::first_pass` — the picture's
own **edge smear** (the mean gradient over its 95th percentile, two pixels apart) over **`SHARPEN_CONSTANT` = 155.1**,
which is the reader's own **40** over the anchored plate's own **0.2578**. `DATA_CRUNCHER_SHARPEN_CONSTANT` overrides the
constant, because it is a calibration taken on one book's scanner. The four-times base is grown on **`BASE_FILTER` =
Lanczos3** and not on the bicubic filter, and the pre-pass runs at **`PRE_PASS_RADIUS` = `SCAN_RADIUS` = 2** while the
finishing pass keeps **`MASK_RADIUS` = 1**.

**Why the old arithmetic had to go.** It read the **spread**, which counts how much difference a picture carries and not
how wide a transition is. Over the **147** plates it put **45** at zero, **58** under **10** and **59** over **80**, with
a median of **48.4** — and it gave the reader's own plate **0**, on its own spread of **9.648**, so the model received it
unsharpened. That is the whole of *"realesrgan is not adding detail"*: the pass never ran. The new measure puts **0** at
zero, **0** under **10**, **1** over **80** and a median of **30.8**, and returns **40** on the plate the reader named it
for — measured off the leg's own run, `smear 0.2555  first 40`.

**Two instruments moved with the route, each on a measurement and not on taste.**

| The same sharpened plate, through the two bases | the four-times picture | back to the plate's size |
| --- | --- | --- |
| Lanczos, the filter every approved picture used | **23.28** | **24.58** |
| CatmullRom, the filter the leg ran | **23.26** | **22.51** |

The two four-times pictures read within **0.02** of each other, so the difference is **which frequency band each kernel
puts the detail in** and not how much of it there is. **The resize back is not the difference at all**: the same
four-times picture put back by the leg's own filter and by Pillow's reads **22.51** and **22.53**.

| The pre-pass, the leg's own arithmetic at each radius | detail | colour gap | row peaks |
| --- | --- | --- | --- |
| the reader's approved instrument, gaussian 2 with a threshold | **25.76** | **2.34** | **93** |
| box radius **1** — what the leg ran | **24.58** | **2.30** | **89** |
| box radius **2** — the radius the scan reads at | **25.96** | **2.33** | **95** |
| box radius **3** | **25.95** | **2.35** | **92** |

**The reader's figure was given against a radius-two window**, so a constant calibrated on it and run at a narrower one
is miscalibrated — the two ends of the route have to agree. The wider window closes the whole gap and the two wider
radii agree to **0.01**, so the figure is the radius the measure reads at and not a fitted one.

**What the standardised leg lands on, measured against the plates.**

| | detail | colour gap | row peaks | mean |
| --- | --- | --- | --- | --- |
| the plate, as the PDF gave it | **22.08** | **0.00** | **80** | **162.9** |
| the leg as it stood — the first pass computed **0** | **18.20** | not re-measured | not re-measured | not re-measured |
| **the leg after the measure alone** | **22.51** | **2.26** | **86** | **162.7** |
| **the leg after the full standardisation** | **26.00** | **2.28** | **94** | **162.7** |
| the approved route, three steps at **40** | **25.76** | **2.34** | **93** | **162.4** |

On the second photograph the reader compared — the actor Jack Buchanan, `p00058-00` — the plate reads **5.54**, the
standardised leg **7.00** and the approved route **6.91**, with the colour gap **0.00 → 1.33** and the mean off by
**0.0**. **The leg reproduces the pictures that were approved**, within **0.24** and **0.09** of detail.

**The mean is the figure the reader complained about first.** The published edition came out **11–12 levels** lighter on
**89 of 96** pictures; the standardised leg comes off by **0.2** and **0.0**, so the lift is gone and the picture is not
brightened on the way through.

**The decision on the fifth step, taken unattended and recorded here.** The reader's approved route is three steps and the
leg runs five. **The finishing pass stays**, because the reader's own gate quote names it — *"then they are resized to the
original size and make a one more pass for slight sharpening to make it look good"* — and the three-step route was the
**comparison** the leg's output was measured against, not a removal. It is also the one figure this leg leaves open: the
finishing pass has never been measured against a three-step run, and its own radius was left at **1** on the reasoning
already in the code rather than on a measurement.

**Where the specification went, and where it did not.** `docs/base_book_rules.md` → *Pictures* carries the five steps, the
constant and the measured figures, in the standard's own bullet grain. `docs/GLOSSARY.md` carries three rows — **picture
leg**, **edge smear**, **sharpening constant** — each pointing at the file that implements it. **`docs/CRUNCHER_REQUIREMENTS.txt`
takes no copy**, because it carries the instructions an agent works to and the route is a pipeline behaviour, and a second
copy of a rule is the one that drifts. Nothing else in `docs/` stated the old arithmetic, so nothing else went stale.

## The word split in half, and the reader's own place, 2026-12-26

The reader, reading the assembled edition: *"29.11.2 section in adoc book / d / B a rock band.. / Does this seem
proper?"*

**No, and the page answers all three of what is wrong.** *Science of Everyday Things*, Volume 2, page 309, `book.adoc`
lines **4949** and **4951** before the fix:

| | What the edition carried | What the page prints |
| --- | --- | --- |
| The word | `…much louder than 120 d`, then `B:: a rock band…` | `120 dB: a rock band, for instance, can generate` — **one line** |
| The mark | `B::`, an AsciiDoc description entry | no term at all; `dB:` inside the sentence |
| The paragraph | two paragraphs | one |

**The cause is a split inside a word, and the mark is what the split produced.** The break landed between the `d` and
the `B`, so the fragment `B` arrived at the head of a line closed by a colon, which is the shape the page's key-terms
apparatus has — and [`headings::is_a_definition`] read it as a term and [`syntax::definition`] wrote the `::` onto it.
**The reader's tie-break, 2026-12-26**, decides the route without asking: the faithful reading of the page is one line
with `dB:` inside the sentence, and no rule already landed is regressed by it.

### What separates the place, measured over the six assembled editions

**173** lines of the library are written as a short all-caps description entry. **164** sit under a line the page closed
on a full stop, **2** under a comma, **1** under a figure citation, **1** under a closing quotation mark and **5** under
a line ending on another character. Those five are `…CONSERVATION OF ELECTRICAL` (a wrapped title), `…spinning
rapidly on`, `…destructive inter`, `…13, 2002` and `…120 d`, and **one** of the **173** has a definition body opening
in **lower case** — the reader's place.

**Three page facts carry the rule, and every one is the page's own:**

1. **The line above ends inside a word** and on a **lowercase** letter, and the continuation opens on a **capital** —
   the case change is what a split inside `dB` looks like, and it refuses a wrapped title, which is capitals on both
   sides (`…CONSERVATION OF ELECTRICAL` over `CHARGE:`).
2. **The tail is a fragment and not a word the page printed**, on `MIN_FRACTURED_CHARS`, the bound `split_word` already
   runs on: three or more letters is a word, and the fragment is below it. `d` is one character; `inter` is five.
3. **The book prints the joined token** — `dB`, twice on the same page, `120 dB` and `125 dB`. `seam::Words` is the
   book's own printing, already threaded into `classify`, so no word list is loaded for it.

**Measured: the rule fires on 1 line of the library, and it is the reader's.**

### The regression, and the bound that closed it

Run **without** the fragment bound the rule reached **2** places instead of **1**. The second was page 289's
`…subject to constructive or destructive inter` over `PERIOD: For wave motion…`, where the five letters are a word: the
key-terms entry went from `PERIOD::` to `=== PERIOD` with its explanation left under it, a stray
`[[chapter-00025-period]]` anchor appeared, and the derived files went **608 → 614**. The bound took it back to **1** —
`PERIOD::` is where it was, the stray anchor is **0**, and the derived files are **608** again. This is the circular
pattern the reader's instruction names, and it read as **two rules in conflict**: the fragment bound and the case test
disagree on a five-letter tail, and the bound is the older and measured one.

### What the fix moved, measured after the re-cut, the assemble and the publish

| | Before | After |
| --- | --- | --- |
| Short all-caps entries, reference book | **172** | **171** |
| The reader's place | `…120 d` / `B:: a rock band…` | `…120 dB: a rock band…` — the page's own line, **1** occurrence |
| `sentence-cut` on that line | flagged | **0** |
| Paragraph breaks, reference book | **42** | **42** |
| Paragraph breaks, derived chapters | not measured here | **35** over **608** |
| Orphan headings, reference book | **27** | **27** |
| Edition shapes, library | **747** | **745** |
| Derived files, reference book | **608** | **608** |
| Tests, `cargo test -q -p chunk --lib` | **775** | **780** |
| `book.epub` | 40 108 452 bytes | 40 108 437 bytes |

**The break count did not move, and the reason belongs in the record.** The pair was never a break in either reading:
before, the second half was a description entry and the instrument's `is_prose` excluded it; after, the two halves are
one paragraph. So this fix is **not** the movement criterion 2 asks for, and **42** against **31** stands.

**The instrument's own false positive at the same line.** `edition.tsv` still flags line **4949** `glued-word`, and the
token it reads is `dB` — the rule reads a lowercase word running into a capitalised one with no space, and the book's own
unit matches that shape, **12** times on that line. It is a reading of the instrument and not a defect in the book.

### Where the rule lives

`crates/chunk/src/seam.rs` → `completes_a_split_word`, read at two places: `crates/chunk/src/headings.rs` →
`classify`'s description arm, and `crates/chunk/src/prose.rs` → `join_lines`, which is the leg that takes the two halves
back together with **no space**. Neither touches `split_word`'s four guards, so the page seam keeps the readings
`00315`, `00383` and `00401` landed, and the description list keeps every entry it had.

## The reader's two further fragments, 2026-12-26

The reader, reading the edition: `A period (represented by the symbol T)` over `is the amount`, and `FREQUENCY RANGE OF`
— *"Revise these parts and see if we can prevent them intelligently."* Both are on the reference book, and **the page
answers both**.

### The first is fixed: a bracket closes a parenthetical, not a thought

Page 336 prints `A period (represented by the symbol T) is` / `the amount of time required to complete one…` as **one
paragraph**, and the edition carried the two halves apart. `seam::continues` was the only leg that could take them back
together, and `seam::ends_on_a_mark` refused the pair on the closing bracket — the block above ends `)`, which is not
in the set the test accepts.

**The block below opens lower-case and the page carries 10 paragraph starts on page 336, neither half among them**, so
the sentence runs on and the bracket was the sole thing holding two paragraphs of one sentence apart. `)` and `]` now
carry on; **the full stop still ends**, so `00015`'s reading is unchanged.

| | Before | After |
| --- | --- | --- |
| The reader's place | two paragraphs | **1** occurrence of the page's own sentence |
| `A period (represented by the symbol T)` alone on a line | **1** | **0** |
| Paragraph breaks, reference book | **42** | **40** |
| Paragraph breaks, six books | **135** | **133** |
| Short all-caps entries | **171** | **171** |
| Orphan headings, this book | **27** | **27** |
| Edition shapes, library | **745** | **745** |
| Tests, `cargo test -q -p chunk --lib` | **780** | **781** |
| `book.epub` | 40 108 437 | 40 108 398 |

**Criterion 2 moved for the first time**, and by two: **42 → 40** on the reference book and **135 → 133** over the six.
The bar is **31** and **109**, so neither end is met and the number is reported as measured.

### The second is caused, not yet fixed: the fragment is in the entry's own map

Page 337 prints the display line as **two lines** — `FREQUENCY RANGE OF THE` / `ELECTROMAGNETIC SPECTRUM.` — and the
edition carries `FREQUENCY RANGE OF` in the body with `=== The Electromagnetic Spectrum` under it. **The second half is
absent from the chapter** (`ELECTROMAGNETIC SPECTRUM.` reads **0** occurrences), so the head was left and the tail
became the heading.

**The route reads the place correctly, and the entry does not.** Measured on the same pages, both ways:

| Reading of pages 333–346 | `A period (represented…` | `FREQUENCY RANGE OF THE ELECTROMAGNETIC SPECTRUM.` |
| --- | --- | --- |
| `crates/chunk/examples/route.rs` | one paragraph | **one line** |
| the entry, after `--recut-entry` | split (fixed above) | **head left, tail taken** |

So the defect is not the reading of the page. **`map.yaml` carries no record of the display line** — the chapter's
sub-section titles run `— PARAMETERS OF WAVEMOTION`, `— A RIGHT-HAND RULE`, then `— The Radio Sub-Spectrum` at page 338,
and page 337's display line is nowhere among them. `--recut-entry` takes the entry's own map as the structure it cuts
over (task `00360`), so the page route's whole reading never reaches the edition at this place, and the fragment is
**inherited from the map**.

**The family, measured.** `defects.tsv` reads `paragraph-ends-on-a-word` **123** over the book, and **3** of them end on
`OF`, `THE` or `AND` — `…BECAUSE OF THE`, `…ILLUSTRATES THE CONCEPT OF` and this one. So the wrapped head is a small
class inside a large one, and the large one is not the same defect.

**What prevents it, and where.** A display line is taken **whole or not at all**: the head of a line the page sets apart
does not stand in the body while its tail becomes a heading. That has to happen where the structure is derived, since
the fragment is already in the map — `structure_for` and the `outline_headings` it writes — and a re-cut over an
existing map inherits what the map holds. Recorded here rather than landed, because the fix is in the structure leg and
not in the page reading, and the reader's rule is that the claim is measured and not asserted.

## Progress, against the criteria below

**The picture leg's part is finished in code and over every book, and the task is not closed**, because the other three
criteria are untouched. One checkbox per criterion, each carrying the criterion's own wording and the figure measured
today, and what is left on it.

- [ ] **1. The join** — a paragraph that ends mid-sentence and is continued by the next block is written as one paragraph,
  on the whole library, with the count re-measured after the fix. **One place landed, 2026-12-26**: a word split in half
  and then read as a defined term is rejoined with no space (`seam::completes_a_split_word`), measured above — the rule
  fires on **1** line of the library and the description list loses nothing. **The rest is not started.** A second re-cut
  reproduces all three of the reader's findings exactly, so the three are code defects and not stale artefacts.
- [ ] **2. The regression** — `paragraph_breaks.py` at or below **31** on the reference book and at or below **109** over
  the six live entries, measured per book. **Neither end met, and the number has moved:** **40** against **31** on the
  reference book and **133** over the six, both down from **42** and **135** — the first movement this criterion has had,
  by the closing bracket above.
- [ ] **3. The stray word** — a section title is not written inside the body below it, measured over every chapter.
  **Diagnosed, not fixed.** The heading is written twice, once as the section and once inside the body, and the two places
  the run-in is decided are `crates/chunk/src/running_head.rs` → `strip` and `crates/chunk/src/headings.rs` →
  `classify`.
- [x] **4. The pictures** — three ways measured on a sample, the route chosen on those figures, then re-run over every
  book. **Every book that carries pictures has been run.** The route is chosen, the leg runs it, the standardisation is
  measured on two photographs and written down in `docs/base_book_rules.md` and `docs/GLOSSARY.md`, and the leg has run
  over **every plate of all three**: **147** of *Science of Everyday Things* (**96** comparable), **64** of Icke
  (**57** comparable), **1** of Rumi (**1** comparable). The route reconstructed **212 of 212**.

**The three books, read the same way.** `_python_scripts/quality/compare_pictures.py` grew a `report` block for this,
because a per-plate count says nothing about how far a defect runs — a book can have **0** plates lifted by more than
**6** and still sit well below its plates on average. Each figure is a signed offset against the plate the picture came
from, plus the count of plates whose offset crosses zero.

| | green edge | detail | exposure |
|---|---|---|---|
| *Science of Everyday Things*, **96** plates | entry **37**, route **0** | entry **−5.02** (**82** below), route **+2.70** (**5** below) | entry largest **4.40**, route **3.43** |
| Icke, **57** plates | entry **42** of **57**, route **21** | entry **−16.19** (**56** below), route **+1.36** (**19** below) | entry largest **11.16**, route **5.72** |
| Rumi, **1** plate | entry **0**, route **0** | entry **−18.70**, route **−13.43** | entry **0.36**, route **3.63** |

**The route wins on the two books with a class of plates and is mixed on the one.** Icke is the stronger reading: the
entry is **16.19** below its plates on average with **56** of **57** below, the route is **1.36** above with **19**
below, and the green edge falls from **42** plates to **21** — so Icke's green is **not** wholly the leg's, and half of
it survives the route. That is a real difference from the first book, where the edge goes to **0**, and it is recorded
rather than smoothed over. Rumi is **one plate**, so it is a single reading and not a class: no green on either side,
detail still **13.43** below, and the route puts **3.63** of exposure dark where the leg put **0.36** light.

**What is left on this criterion is nothing.** The route has run over every book, and the two figures that argue against
it — Icke's surviving green and Rumi's exposure — are measured and written here, so a later session can decide whether
the route is the standing one without re-running anything.

**What closing this task needs, in order:** the two text defects fixed and re-measured — the join on criterion 1, the
stray word on criterion 3 — the `paragraph_breaks` regression brought back under both bars on criterion 2, and the
finishing pass measured against a three-step run before it is kept.

## Criteria

1. **The join.** A paragraph that ends mid-sentence and is continued by the next block is written as one paragraph, on
   the whole library, with the count re-measured after the fix rather than assumed.
2. **The regression.** `paragraph_breaks.py` comes back at or below **31** on the reference book and at or below
   **109** over the six live entries, measured per book and not as a total.
3. **The stray word.** A section title is not written inside the body below it, measured over every chapter.
4. **The pictures.** Three ways measured on a sample — plate, leg output, corrected leg output — and the route chosen
   on those figures, then re-run over every book.

## Blocked on

Nothing. The plates to compare against are on disk and the residual's own mean is already measured.