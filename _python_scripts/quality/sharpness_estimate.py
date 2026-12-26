"""What computes the sharpness a picture needs, measured over the whole set of plates (task `00405`).

**The question is the reader's**, 2026-12-24: *"the proper sharpness is around 40 for this particular image. But I am sure
that some other images will need either higher sharpness or lower, so the important question is how do we reach the
sharpness 40 for this image with MATH, or with a calculation applied on the image? What is the closest algorithm for
that?"*

**So five measures are read off every plate and each one is anchored on the reader's own answer.** The anchor is one
point and not a fit, which is what the table says rather than hides: the measure whose implied sharpness stays inside a
usable band across the whole library is the one that can carry a per-image calculation.

**The five, and which of them the project already runs:**

- **spread** — the mean distance between a pixel and its own local average at radius **2**. This is `sharpen::spread`, the
  measure the leg's first pass is computed from, and its own arithmetic is `100 × (1 − spread / target)`.
- **laplacian** — the variance of the four-neighbour second difference. The standard blur measure: a sharp picture has a
  high one.
- **brenner** — the mean squared difference between a pixel and the one two columns away.
- **tenengrad** — the mean squared Sobel gradient.
- **edge width** — the mean gradient over its **95th** percentile. **A sharp edge concentrates its gradient and a blurred
  one spreads it**, so this reads the blur and not the content, which is the property a sharpness calculation needs.

    python3 -I _python_scripts/quality/sharpness_estimate.py <plates> [answer] [stem]

Read-only. It reads the plates and prints; it writes nothing.
"""

from __future__ import annotations

import glob
import os
import sys

import numpy as np
from PIL import Image

#: **The reader's own answer**, and the plate it was given for. Both are arguments so a later session can re-anchor on a
#: different picture without editing the file.
ANSWER = 40.0
ANSWERED = "p00044-00"


def box(pixels: np.ndarray, radius: int) -> np.ndarray:
    """**A separable box blur with the same window the leg's own uses**, `crates/extract/src/engine/sharpen.rs` →
    `blurred`: the window is clamped at both ends, which is an edge-padded average and not a mirrored one.

    **By running sums and not by convolution**, because a convolution over a padded array comes back at the wrong size —
    the first reading grew the picture by the padding on both passes.
    """
    kernel = 2 * radius + 1

    def smooth(line: np.ndarray) -> np.ndarray:
        """One axis, one window, and the running sums carry the window rather than a kernel does.

        **The window ends where it starts**, so the running sum is read one place further along and the opening term is
        zero — reading both ends off the same index gave a window one place short, which is why the first reading put
        this picture's spread at **59.4** against the **9.759** the leg's own scan measures on it.
        """
        # **Only the last axis is padded**, because a scalar pair pads every axis and the rows would grow by the same
        # amount the columns did — the picture came back four pixels larger on both sides.
        padded = np.pad(line, ((0, 0), (radius, radius)), mode="edge")
        running = np.cumsum(padded, axis=-1)

        opening = np.zeros(running.shape[:-1] + (1,), dtype=running.dtype)

        return (running[:, 2 * radius:] - np.concatenate([opening, running[:, :-2 * radius - 1]], axis=-1)) / kernel

    return smooth(smooth(pixels).T).T


def measures(pixels: np.ndarray) -> dict[str, float]:
    """**One picture, read five ways**, all on grey and all at the picture's own size."""
    grey = pixels.mean(axis=2)

    blurred = box(grey, 2)
    spread = float(np.abs(grey - blurred).mean())

    laplacian = 4 * grey[1:-1, 1:-1] - grey[:-2, 1:-1] - grey[2:, 1:-1] - grey[1:-1, :-2] - grey[1:-1, 2:]
    lap_var = float(laplacian.var())

    brenner = float(((grey[2:, :] - grey[:-2, :]) ** 2).mean())

    horizontal = grey[1:-1, 2:] - grey[1:-1, :-2]
    vertical = grey[2:, 1:-1] - grey[:-2, 1:-1]
    tenengrad = float((horizontal**2 + vertical**2).mean())

    gradient = np.hypot(horizontal, vertical)
    edge = float(gradient.mean() / max(np.percentile(gradient, 95), 1e-6))

    return {"spread": spread, "laplacian": lap_var, "brenner": brenner, "tenengrad": tenengrad, "edge width": edge}


def implied(measure: str, value: float, anchor: dict[str, float], answer: float) -> dict[str, float]:
    """**The sharpness this picture would take under each mapping**, anchored so the answered plate comes out at the
    reader's own figure.

    **Two forms**, because they answer two different questions. *Inverse* reads the measure as a scale of softness — the
    sharper a picture already is, the less it takes — and *direct* reads it as a scale of how much detail is there. The
    leg's own arithmetic is the inverse form with a target, and it is printed beside the other four.
    """
    base = anchor[measure]

    if base <= 0:
        return {"inverse": 0.0, "direct": 0.0, "leg": 0.0}

    inverse = answer * base / value
    direct = answer * value / base

    return {
        "inverse": float(np.clip(inverse, 0.0, 100.0)),
        "direct": float(np.clip(direct, 0.0, 100.0)),
        "leg": float(np.clip(100.0 * (1.0 - value / (anchor["spread"] / (1.0 - answer / 100.0))), 0.0, 100.0)),
    }


def main() -> None:
    """Read every plate and print what each measure would give it."""
    arguments = sys.argv[1:]

    if not arguments:
        raise SystemExit("usage: sharpness_estimate.py <plates> [answer] [answered]")

    plates = os.path.abspath(arguments[0])
    answer = float(arguments[1]) if len(arguments) > 1 else ANSWER
    answered = arguments[2] if len(arguments) > 2 else ANSWERED

    paths = sorted(glob.glob(os.path.join(plates, "*.png")))

    if not paths:
        raise SystemExit(f"  no plates under {plates}")

    readings = {}

    for path in paths:
        stem = os.path.basename(path)[:-4]
        pixels = np.asarray(Image.open(path).convert("RGB"), dtype=np.float64)

        readings[stem] = measures(pixels)

    if answered not in readings:
        raise SystemExit(f"  the answered plate is not under {plates}: {answered}")

    anchor = readings[answered]

    print(f"  {answered} carries spread {anchor['spread']:.3f}, so the leg's target would be "
          f"{anchor['spread'] / (1.0 - answer / 100.0):.2f} to give {answer:.0f}")
    print()
    print(f"  {'plate':14} {'spread':>8} {'laplacian':>11} {'brenner':>9} {'tenengrad':>10} {'edge':>7} "
          f"{'inv':>6} {'dir':>6} {'leg':>6} {'edge*':>6}")

    bands = {name: [] for name in ("inverse", "direct", "leg", "edge")}

    for stem, reading in readings.items():
        shares = implied("spread", reading["spread"], anchor, answer)

        # **The blur measure, anchored the same way**: the edge width rises as an edge smears, so the sharpening is
        # proportional to it and one constant carries the whole library. This is the form the reader's own answer asks
        # for — a sharper picture is not a picture that needs *less* — and it is the opposite direction to the leg's.
        edge_share = float(np.clip(answer * reading["edge width"] / max(anchor["edge width"], 1e-6), 0.0, 100.0))

        for name, value in shares.items():
            bands[name].append(value)

        bands["edge"].append(edge_share)

        mark = " ←" if stem == answered else ""

        print(
            f"  {stem:14} {reading['spread']:8.3f} {reading['laplacian']:11.1f} {reading['brenner']:9.1f} "
            f"{reading['tenengrad']:10.1f} {reading['edge width']:7.3f} "
            f"{shares['inverse']:6.1f} {shares['direct']:6.1f} {shares['leg']:6.1f} {edge_share:6.1f}{mark}"
        )

    print()
    print(f"  {'measure':10} {'lowest':>8} {'median':>8} {'highest':>8}   the band across the library")

    for name, values in bands.items():
        array = np.array(values)
        under = int((array < 10).sum())
        over = int((array > 80).sum())

        print(
            f"  {name:10} {array.min():8.1f} {np.median(array):8.1f} {array.max():8.1f}   "
            f"{under} under 10, {over} over 80, of {len(values)}"
        )


if __name__ == "__main__":
    main()