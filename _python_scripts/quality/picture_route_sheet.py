"""How the leg processes one picture, step by step (task `00405`).

**The question is the reader's**: *"show me exactly how you are processing the images."* So the five steps are drawn, in
the order the leg runs them, with the number each step produces beside it — not described in prose and not left to be
inferred from the code.

**The steps are the reader's own**, 2026-12-24: *"before upscaling process an image is scanned for how much blur they
contain, then they are sharpened to just make it looking normal not too edgy, then they are upscaled with realesrgan to
high resolution then they are resized to the original size and make a one more pass for slight sharpening."* Every panel
below is one of those five, and the sixth is the plate the picture came from.

**Every panel is the same crop at the same zoom**, because a route read at two zooms is two routes. The figures beside
each are measured on the whole picture and not on the crop.

    python3 -I _python_scripts/quality/picture_route_sheet.py <steps> <out.html> [stem] [zoom]

Writes one file. `<steps>` is a folder of PNGs, one per step, named `<stem>-<step>.png`.
"""

from __future__ import annotations

import base64
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from compare_pictures import measure


#: **The five steps, in the order the leg runs them**, and the figure each one produces.
STEPS = [
    ("plate", "The plate as the PDF gave it", "the picture the book printed", "—"),
    ("scan", "Step 1 — the scan", "how much blur the picture carries", "spread, and the mid-tone share"),
    ("first", "Step 2 — the first sharpening pass", "sharpened to look normal, not too edgy", "the first pass's strength"),
    (
        "model-taken",
        "Step 3 — the model, offset taken off",
        "Real-ESRGAN adds detail over an upsampled copy, and the residual's own average comes off it",
        "the residual, and its own offset",
    ),
    (
        "model-raw",
        "Step 3 — the model, offset left on",
        "the same model, with the residual added as it came — the reading the published edition carried",
        "the residual, uncorrected",
    ),
    ("resize", "Step 4 — back to the plate's own size", "the four-times picture is thrown away", "—"),
    ("second", "Step 5 — the finishing pass", "one more pass for slight sharpening", "the second pass's strength"),
    ("out", "What the leg writes", "the picture, at the size it came in at", "—"),
]


def data_uri(source: str) -> str:
    """One crop, embedded in the sheet and not linked to it.

    **A local page resolves and caches what it is handed**, so a linked crop is two files where one was meant — the
    first writing came out broken and the second came out stale. The crop is written into the HTML itself.
    """
    with open(source, "rb") as handle:
        return "data:image/png;base64," + base64.b64encode(handle.read()).decode("ascii")


def panel(step: str, steps: str, stem: str, width: int, height: int) -> dict[str, object] | None:
    """One step: the whole picture, at one size, with its figures.

    **The reader, 2026-12-24: *"it is useless because it is cropped."*** So nothing is cut out — every panel is the whole
    picture, put to one common width, because the steps are not all the same size and the model's panel is four times the
    plate. **A window into a photograph is not a reading of it**, and the first writing showed one.
    """
    path = os.path.join(steps, f"{stem}-{step}.png")

    if not os.path.exists(path):
        return None

    source = Image.open(path).convert("RGB")

    # **One width for every panel**, so the eight are comparable by eye and not only by figure.
    shown = source.resize((width, int(source.height * width / source.width)), Image.LANCZOS)

    out = os.path.join(steps, f"{stem}-{step}-shown.png")
    shown.save(out)

    return {"step": step, "uri": data_uri(out), "figures": measure(path), "bytes": os.path.getsize(path)}


def build(steps: str, out: str, stem: str, zoom: int) -> None:
    """Write the sheet."""
    steps = os.path.abspath(steps)
    out = os.path.abspath(out)

    source = Image.open(os.path.join(steps, f"{stem}-plate.png"))
    width, height = source.size

    # **One width for every panel**, and it is the plate's own — so the eight are comparable by eye and nothing is cut
    # out of any of them.
    cells = []
    missing = []

    for step, title, note, figure in STEPS:
        entry = panel(step, steps, stem, width, height)

        if entry is None:
            missing.append(step)
            continue

        figures = entry["figures"]
        cells.append(
            f"""    <section>
      <h2>{title}</h2>
      <p class="note">{note}</p>
      <figure>
        <img src="{entry['uri']}" alt="{title}">
        <figcaption>
          <span>size {figures['size']}</span>
          <span>file {entry['bytes']:,} bytes</span>
          <span>brightness {figures['mean']:.1f}</span>
          <span>range {figures['low']}–{figures['high']}</span>
          <span>detail {figures['detail']:.2f}</span>
          <span>colour gap {figures['gap']:.1f}</span>
          <span>green {figures['green']}</span>
          <span>the figure this step produces: {figure}</span>
        </figcaption>
      </figure>
    </section>"""
        )

    if missing:
        raise SystemExit(f"  missing steps: {', '.join(missing)}")

    document = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{stem} — the route, step by step</title>
<style>
  body {{ font: 14px/1.5 -apple-system, system-ui, sans-serif; margin: 2rem; background: #16181d; color: #e8e6e3; }}
  h1 {{ font-size: 1.2rem; margin-bottom: 0.2rem; }}
  h2 {{ font-size: 1rem; margin: 1.6rem 0 0.2rem; }}
  .note {{ color: #9aa0a8; margin: 0 0 0.6rem; font-size: 0.85rem; }}
  .lede {{ color: #9aa0a8; max-width: 62rem; }}
  figure {{ margin: 0; }}
  img {{ image-rendering: pixelated; border: 1px solid #2c3038; display: block; max-width: 100%; }}
  figcaption {{ display: flex; flex-wrap: wrap; gap: 0.6rem; font-size: 0.75rem; color: #9aa0a8; margin-top: 0.4rem; max-width: 62rem; }}
</style>
</head>
<body>
  <h1>{stem} — how the leg processes one picture</h1>
  <p class="lede">
    The plate is {width}×{height}. **Every panel below is the whole picture**, at {width} pixels wide, and nothing is cut
    out of any of them — the reader, 2026-12-24: *"it is useless because it is cropped."* The figures are measured on the
    whole picture. **Colour gap** is the sum of the three differences between a pixel's own channels — **0** is a grey
    picture, and every plate in this book is one.
  </p>
{chr(10).join(cells)}
</body>
</html>
"""

    with open(out, "w", encoding="utf-8") as handle:
        handle.write(document)

    print(f"  {len(cells)} steps written into {out}")


if __name__ == "__main__":
    arguments = sys.argv[1:]

    if len(arguments) < 2:
        raise SystemExit("usage: picture_route_sheet.py <steps> <out.html> [stem] [zoom]")

    build(arguments[0], arguments[1], arguments[2] if len(arguments) > 2 else "p00011-00", int(arguments[3]) if len(arguments) > 3 else 2)