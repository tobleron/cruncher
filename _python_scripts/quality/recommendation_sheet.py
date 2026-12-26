"""Three sharpenesses on one row, and a second picture on a second row (task `00405`).

**The request is the reader's**, 2026-12-24: *"show me the 3 side by side, on ONE row — PDF : 40 : 30.8 — so I can compare
and finalize this algorithm. And also apply the same in the same HTML on another row with the image of ACTOR JACK
BUCHANAN another picture in the same book."*

**So each row is one picture and three columns**: the plate as the PDF gave it, the picture sharpened at **40**, and the
picture sharpened at the figure the algorithm computes. **The route is the reader's own in every column** — sharpen, then
Real-ESRGAN at four times, then back to the plate's own size — so the only thing moving between the columns is the
sharpening.

**The second picture is the actor Jack Buchanan**, `p00058-00`, and it is found by name and not by guess: the caption
*"JACK BUCHANAN LIT THIS MATCH USING A SIMPLE DISPLAY OF FRICTION"* sits directly above `image::p00058-00.webp` in the
book's own AsciiDoc.

    python3 -I _python_scripts/quality/recommendation_sheet.py <plates> <out.html> [zoom] [stem=label[=figure] …]

Writes one file. `<plates>` is the folder the picture plates are in. `[zoom]` is how far **every** picture is enlarged and
defaults to **2** — the same factor on every panel, so the comparison stays fair. The trailing arguments name a picture,
the label it carries on the page and, optionally, **a fixed figure for the third column**; an empty figure means *the one
the algorithm computes for that picture*, which is the reading a picture from another book takes.
"""

from __future__ import annotations

import base64
import os
import sys

import numpy as np
import onnxruntime as ort
from PIL import Image, ImageFilter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from compare_pictures import measure
from model_detail import MODEL, reconstruct, run
from sharpness_estimate import measures

#: **The figure the reader set for the first picture**, 2026-12-24: *"the proper sharpness is around 40 for this
#: particular image."* It is also the anchor the algorithm is calibrated on, so the constant comes off this pair.
SHARPEN = 40

#: **The figure the algorithm gives a typical picture**, and it is the median over the **147** plates of the book —
#: `_python_scripts/quality/sharpness_estimate.py`, anchored on the same **40**. **A fixed figure on one row and not on
#: another**, because the reader named it for this comparison and the second row carries what the algorithm computes for
#: its own picture.
MEDIAN = 30.8

#: **The rows**, and `None` in the last place means *the figure this picture's own measurement computes*.
ROWS = [
    ("p00044-00", "The baseball player", MEDIAN),
    ("p00058-00", "Actor Jack Buchanan", None),
]

#: **The model's own scale**, read off the file the port wrote and not chosen here: **48** output channels are 3 × 4 × 4.
SCALE = 4


def named(row: str) -> tuple[str, str, float | None]:
    """**One row named on the command line** — `stem=label`, or `stem=label=figure` for a fixed third column.

    **An empty figure means the one the algorithm computes**, so a picture from another book carries its own measurement
    and not the figure a picture in this book was given.
    """
    stem, _, rest = row.partition("=")
    label, _, figure = rest.partition("=")

    return stem, label or stem, float(figure) if figure else None


def data_uri(source: str) -> str:
    """One picture, embedded in the page and not linked to it.

    **A local page resolves and caches what it is handed**, so a linked picture is two files where one was meant — the
    first writing came out broken and the second came out stale.
    """
    with open(source, "rb") as handle:
        return "data:image/png;base64," + base64.b64encode(handle.read()).decode("ascii")


def route(session: ort.InferenceSession, plate: Image.Image, percent: float, work: str, stem: str, tag: str) -> Image.Image:
    """**The reader's own three steps**, and the only thing that changes between them is the sharpening.

    Sharpened at `percent`, run through Real-ESRGAN at [`SCALE`] times, then resized back to the plate's own size — the
    third step is what removes the row lines and the one that costs detail.
    """
    # **The instrument takes whole numbers**, measured: `UnsharpMask(percent=40.9)` raises `TypeError` on Pillow **13.0.0**
    # where `percent=40` runs. So a computed figure is rounded to the nearest whole one and the page says which it used —
    # truncating instead put **40.9** and **40** on the same picture and carried one picture twice.
    prepared = plate.filter(ImageFilter.UnsharpMask(radius=2, percent=max(1, round(percent)), threshold=2))
    upscaled = reconstruct(prepared, run(session, prepared), 1.0)

    upscaled.save(os.path.join(work, f"{stem}-{tag}-{SCALE}x.png"))

    return upscaled.resize((plate.width, plate.height), Image.LANCZOS)


def panel(picture: Image.Image, title: str, note: str, shown: str, width: int) -> dict[str, object]:
    """One panel: measured at the picture's own size and carried at the page's, which is one factor for every panel."""
    lossless = os.path.splitext(shown)[0] + ".png"
    picture.save(lossless)

    figures = measure(lossless)

    embedded = os.path.splitext(shown)[0] + ".webp"
    picture.resize((width, int(picture.height * width / picture.width)), Image.LANCZOS).save(embedded, "WEBP", quality=80)

    return {"title": title, "note": note, "uri": data_uri(embedded), "figures": figures, "bytes": os.path.getsize(embedded)}


def anchored(arguments: list[str]) -> float | None:
    """**The constant, carried across from the picture it was fixed on**, and named `constant=<value>` on the command
    line. **It is not re-derived from the first row**, because a picture from another book is not the picture the
    reader's own figure was given for, and re-deriving it there would set every panel of that book to the same number.
    """
    for row in arguments[3:]:
        if row.startswith("constant="):
            return float(row.partition("=")[2])

    return None


def build(plates: str, out: str, zoom: int, rows_of_work: list[tuple[str, str, float | None]], constant: float | None) -> None:
    """Write the page."""
    plates, out = os.path.abspath(plates), os.path.abspath(out)
    work = os.path.dirname(out) or "."

    session = ort.InferenceSession(MODEL, providers=["CPUExecutionProvider"])

    pictures = {}

    for stem, label, _ in rows_of_work:
        path = os.path.join(plates, f"{stem}.png")

        if not os.path.exists(path):
            raise SystemExit(f"  missing plate: {path}")

        pictures[stem] = (label, Image.open(path).convert("RGB"))

    # **The constant comes off the anchored picture and not off a taste**: the reader's own figure for it, over its own
    # edge smear. Every figure the page carries is that constant times a picture's own measurement.
    anchor_edge = measures(np.asarray(pictures[rows_of_work[0][0]][1], dtype=np.float64))["edge width"]
    constant = constant or SHARPEN / max(anchor_edge, 1e-6)

    rows = []

    for stem, label, fixed in rows_of_work:
        _, plate = pictures[stem]
        computed = float(np.clip(constant * measures(np.asarray(plate, dtype=np.float64))["edge width"], 0.0, 100.0))
        third = computed if fixed is None else fixed

        why = (
            "the figure the algorithm computes for this picture, from its own edge smear"
            if fixed is None
            else "the median figure over the 147 plates of the book"
        )

        columns = [
            (plate, "The plate, as the PDF gave it", "the picture the book printed, unresized and unsharpened"),
            (
                route(session, plate, SHARPEN, work, stem, "sharpen"),
                f"Sharpened at {SHARPEN:g}",
                "sharpen, then Real-ESRGAN at four times, then back to the original size",
            ),
            (
                route(session, plate, third, work, stem, f"at-{third:g}"),
                f"Sharpened at {third:.1f}",
                why + ", then the same three steps",
            ),
        ]

        panels = [
            panel(entry[0], entry[1], entry[2], os.path.join(work, f"{stem}-{index}.png"), plate.width * zoom)
            for index, entry in enumerate(columns)
        ]

        cells = "\n".join(
            f"""      <figure>
        <h3>{entry['title']}</h3>
        <p class="note">{entry['note']}</p>
        <img src="{entry['uri']}" alt="{entry['title']}">
        <figcaption>
          <span>size {entry['figures']['size']}</span>
          <span>detail {entry['figures']['detail']:.2f}</span>
          <span>colour gap {entry['figures']['gap']:.2f}</span>
          <span>row peaks {entry['figures']['peaks']}</span>
        </figcaption>
      </figure>"""
            for entry in panels
        )

        rows.append(
            f"""    <section>
      <h2>{label} — {stem}</h2>
      <div class="row">
{cells}
      </div>
    </section>"""
        )

    document = (
        TEMPLATE.replace("__WIDTH__", str(pictures[rows_of_work[0][0]][1].width * zoom))
        .replace("__ZOOM__", str(zoom))
        .replace("__SHARPEN__", f"{SHARPEN:g}")
        .replace("__MEDIAN__", f"{MEDIAN:g}")
        .replace("__CONSTANT__", f"{constant:.1f}")
        .replace("__ANCHOR__", f"{anchor_edge:.3f}")
        .replace("__ROWS__", "\n".join(rows))
    )

    with open(out, "w", encoding="utf-8") as handle:
        handle.write(document)

    print(f"  {len(rows_of_work)} pictures, three columns each, written into {out}")


TEMPLATE = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>The algorithm, three sharpenesses on a row</title>
<style>
  body { font: 14px/1.5 -apple-system, system-ui, sans-serif; margin: 2rem; background: #16181d; color: #e8e6e3; }
  h1 { font-size: 1.2rem; margin-bottom: 0.2rem; }
  h2 { font-size: 1rem; margin: 1.8rem 0 0.4rem; }
  h3 { font-size: 0.85rem; margin: 0 0 0.2rem; color: #cfe3ff; }
  .note { color: #9aa0a8; margin: 0 0 0.5rem; font-size: 0.8rem; }
  .lede { color: #9aa0a8; max-width: 62rem; }
  .row { display: grid; grid-template-columns: repeat(3, 1fr); gap: 1.2rem; align-items: start; }
  figure { margin: 0; }
  img { border: 1px solid #2c3038; display: block; width: 100%; }
  figcaption { display: flex; flex-wrap: wrap; gap: 0.6rem; font-size: 0.72rem; color: #9aa0a8; margin-top: 0.4rem; }
</style>
</head>
<body>
  <h1>Three sharpenesses on a row, and a second picture</h1>
  <p class="lede">
    Every panel runs the same three steps — **sharpen, Real-ESRGAN at four times, then back to the plate's own size** —
    and **the only thing moving between the columns is the sharpening**. Every picture is the whole plate at __WIDTH__
    pixels wide, __ZOOM__ times it, and nothing is cropped out of any of them.
  </p>
  <p class="note">
    **The algorithm is one constant over one measurement.** The measure is the picture's own edge smear — the mean
    gradient over its **95th** percentile, and a sharp edge concentrates its gradient while a smeared one spreads it — so
    it reads the blur and not the content. The anchored picture's ratio is **__ANCHOR__** at sharpening **__SHARPEN__**,
    which fixes the constant at **__CONSTANT__**, and **__MEDIAN__** is the figure that constant gives a typical picture
    across the book's **147** plates.
  </p>
__ROWS__
</body>
</html>
"""

if __name__ == "__main__":
    arguments = sys.argv[1:]

    if len(arguments) < 2:
        raise SystemExit("usage: recommendation_sheet.py <plates> <out.html> [zoom] [stem=label[=figure] …]")

    requested = [row for row in arguments[3:] if not row.startswith("constant=")]
    rows = [named(row) for row in requested] if requested else ROWS

    build(
        arguments[0],
        arguments[1],
        int(arguments[2]) if len(arguments) > 2 else 2,
        rows,
        anchored(arguments),
    )