"""One plate, every reading of it, in one HTML file (task `00405`).

**The question is the reader's**, 2026-12-24, on the published ebook: *"the original image is superior to what we have
produced"*, so the plate and what the picture leg makes of it have to be on one screen at the same crop and the same
zoom — *"show me one of the original pictures … before the enhancement and after the enhancement in a single file HTML
and also show me 7 more combos of the same image enhanced so I can decide which one is the best."*

**Eleven panels, every one at the same crop and the same zoom.** The four readings are written by
`cargo run -p extract --example picture_variants` — the plate itself, the leg's two sharpening passes with no model, and
the leg with the model run under each of the two reconstructions — and each is then encoded three ways, because the
encoder is a third of the difference and not a detail of it. **Lossless is the only encoding that carries no green
edge**; quality 80 and 95 both drop it, which is why the reader's own edge was the pipeline's and not the leg's.

**Every panel carries its own figures**, taken by `compare_pictures.py` and not asserted: brightness, the darkest and
lightest pixel, edge energy, and the green count on the middle row and column.

    python3 -I _python_scripts/quality/picture_sheet.py <variants> <webp> <out.html> [stem] [zoom]

Writes one file. `<variants>` is the folder `picture_variants` wrote into, `<webp>` the folder `webp_quality` wrote into.
"""

from __future__ import annotations

import base64
import io
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from compare_pictures import measure

#: **The four readings**, in the order the reader meets them, and the folder name each is written under.
READINGS = [
    ("plate", "The plate as the PDF gave it", "what the book printed"),
    ("sharpen", "Both sharpening passes, no model", "the leg's own sharpening, alone"),
    ("taken", "The leg, the residual's offset taken off", "the correction of this task"),
    ("raw", "The leg, the residual added as it came", "what the published edition carried"),
]

#: **The three encodings**, in the order the reader meets them.
ENCODINGS = [("lossless", "Lossless", "no detail thrown away"), ("q95", "Quality 95", "a little thrown away"), ("q80", "Quality 80", "what the pipeline ships")]

#: **The crop the sheet is read at**, in the plate's own pixels — the cobbles and the doorway, where the edges are.
CROP = (120, 180, 300, 400)

#: **The zoom every panel is shown at**, one value for all of them, because a comparison at two zooms is two comparisons.
ZOOM = 3


def data_uri(source: str) -> str:
    """One crop, embedded in the sheet and not linked to it.

    **The first two writings linked**, by relative path and then by absolute path, and the reader saw nothing and then
    corrupt pictures — a browser opening a local file resolves and caches what it is handed, so a link is two files
    where one was meant. The crop is written into the HTML itself here, so the sheet is the only file there is.
    """
    with open(source, "rb") as handle:
        return "data:image/png;base64," + base64.b64encode(handle.read()).decode("ascii")


def panel(reading: str, encoding: str, variants: str, webp: str, stem: str) -> dict[str, object] | None:
    """One panel: the picture, its crop, and its four figures.

    **The crop is written as an absolute path**, because the sheet is opened from the file's own folder and not from the
    script's — a relative `src` resolves against the HTML, and the first writing of this put the crops under
    `_python_scripts/`, where they are not, so the sheet opened empty.
    """
    png = os.path.join(variants, f"{stem}-{reading}.png")
    small = os.path.join(webp, f"{stem}-{reading}-{encoding}.webp")

    if not (os.path.exists(png) and os.path.exists(small)):
        return None

    source = Image.open(png)
    crop = source.crop(CROP)
    shown = crop.resize((crop.width * ZOOM, crop.height * ZOOM), Image.NEAREST)

    shown_path = os.path.join(webp, f"{stem}-{reading}-{encoding}-crop.png")
    shown.save(shown_path)

    figures = measure(small)
    size = os.path.getsize(small)

    return {
        "reading": reading,
        "encoding": encoding,
        "crop": shown_path,
        "uri": data_uri(shown_path),
        "full": small,
        "figures": figures,
        "bytes": size,
        "png_bytes": os.path.getsize(png),
    }


def row(title: str, note: str, panels: list[dict[str, object]]) -> str:
    """One reading's three encodings, side by side, with the figures under each."""
    cells = []

    for entry in panels:
        figures = entry["figures"]
        cells.append(
            f"""      <figure>
        <img src="{entry['uri']}" alt="{title}, {entry['encoding']}">
        <figcaption>
          <b>{entry['encoding']}</b>
          <span>{entry['bytes']:,} bytes</span>
          <span>brightness {figures['mean']:.1f}</span>
          <span>range {figures['low']}–{figures['high']}</span>
          <span>detail {figures['detail']:.2f}</span>
          <span>green {figures['green']}</span>
        </figcaption>
      </figure>"""
        )

    return f"""    <section>
      <h2>{title}</h2>
      <p class="note">{note}</p>
      <div class="row">
{chr(10).join(cells)}
      </div>
    </section>"""


def build(variants: str, webp: str, stem: str, out: str) -> None:
    """Write the sheet.

    **Every folder is made absolute before anything reads it**, because the script's own folder is on the path and a
    relative argument would resolve against wherever the shell happens to be — the first writing took that silently and
    the sheet came out with twelve broken images.
    """
    variants = os.path.abspath(variants)
    webp = os.path.abspath(webp)
    out = os.path.abspath(out)

    sections = []
    missing = []

    for reading, title, note in READINGS:
        panels = [entry for entry in (panel(reading, encoding, variants, webp, stem) for encoding, _, _ in ENCODINGS) if entry]

        if not panels:
            missing.append(reading)
            continue

        sections.append(row(title, note, panels))

    if missing:
        raise SystemExit(f"  missing readings: {', '.join(missing)}")

    plate = measure(os.path.join(variants, f"{stem}-plate.png"))

    document = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{stem} — every reading, {ZOOM}×</title>
<style>
  body {{ font: 14px/1.5 -apple-system, system-ui, sans-serif; margin: 2rem; background: #16181d; color: #e8e6e3; }}
  h1 {{ font-size: 1.2rem; margin-bottom: 0.2rem; }}
  h2 {{ font-size: 1rem; margin: 1.6rem 0 0.2rem; }}
  .note {{ color: #9aa0a8; margin: 0 0 0.8rem; font-size: 0.85rem; }}
  .lede {{ color: #9aa0a8; max-width: 60rem; }}
  .row {{ display: flex; gap: 1rem; flex-wrap: wrap; }}
  figure {{ margin: 0; }}
  img {{ image-rendering: pixelated; border: 1px solid #2c3038; display: block; }}
  figcaption {{ display: flex; flex-wrap: wrap; gap: 0.5rem; font-size: 0.75rem; color: #9aa0a8; margin-top: 0.3rem; max-width: 34rem; }}
  figcaption b {{ color: #e8e6e3; flex-basis: 100%; }}
</style>
</head>
<body>
  <h1>{stem} — one plate, every reading of it</h1>
  <p class="lede">
    The plate is {plate['size']}, carried at {plate['mean']:.1f} brightness with a range of {plate['low']}–{plate['high']}.
    Every panel below is the same {CROP[2] - CROP[0]}×{CROP[3] - CROP[1]} crop at {ZOOM}×, and the figures under each
    panel are measured on the whole picture, not on the crop.
  </p>
{chr(10).join(sections)}
</body>
</html>
"""

    with open(out, "w", encoding="utf-8") as handle:
        handle.write(document)

    print(f"  {len(sections)} readings written into {out}")


if __name__ == "__main__":
    arguments = sys.argv[1:]

    if len(arguments) < 3:
        raise SystemExit("usage: picture_sheet.py <variants> <webp> <out.html> [stem] [zoom]")

    build(arguments[0], arguments[1], arguments[3] if len(arguments) > 3 else "p00011-00", arguments[2])