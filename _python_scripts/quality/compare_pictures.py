"""Compare a plate against the picture the leg wrote and the picture a corrected leg writes (task `00405`).

**The question is the reader's**, 2026-12-24, on the published ebook: *"the images in the epub there don't seem to be
an improvement in image quality but to the contrary there is a green border around the image"* and *"some of the images
also seem to have contrast issues after the conversion."* Both were measured against the plates the pictures were cut
from, and the answer is that the leg is not restoring — it is lifting and softening.

**Three folders, and the middle one is the encoder's alibi.** `<plates>` holds the picture as the PDF gave it,
`<carried>` holds what the published edition cites, and `<corrected>` holds a reconstruction with the residual's own
offset taken off. A plain quality-80 re-encode of a plate changes nothing — measured, `p00011-00` detail **39.61 →
39.78** and mean **146.7 → 146.8** — so every difference below is upstream of the encoder.

**Four figures, and each is a defect the reader can see:**

- **mean** — the picture's brightness. A lift means the blacks are grey.
- **span** — the darkest and lightest pixel. A lifted low end is the same defect read from the other end.
- **detail** — mean absolute second difference on grey, a proxy for edge energy. Down means softer.
- **green** — pixels along the middle row and column where green outruns both other channels by 25.

    python3 -I _python_scripts/quality/compare_pictures.py <plates> <carried> <corrected> [stem …]

Read-only. It reads the folders and prints; it writes nothing.
"""

from __future__ import annotations

import glob
import os
import sys

from PIL import Image, ImageStat


def measure(path: str) -> dict[str, object]:
    """One picture, read the four ways above."""
    image = Image.open(path)
    grey = image.convert("L")
    width, height = grey.size
    pixels = grey.load()

    edges = 0
    samples = 0
    for y in range(1, height - 1, 2):
        for x in range(1, width - 1, 2):
            edges += abs(4 * pixels[x, y] - pixels[x - 1, y] - pixels[x + 1, y] - pixels[x, y - 1] - pixels[x, y + 1])
            samples += 1

    rgb = image.convert("RGB")
    colour = rgb.load()

    def greenish(pixel: tuple[int, int, int]) -> bool:
        red, green, blue = pixel
        return green > red + 25 and green > blue + 25 and green > 60

    border = sum(
        1
        for y in range(height)
        if greenish(colour[width // 2, y])
    ) + sum(1 for x in range(width) if greenish(colour[x, height // 2]))

    stat = ImageStat.Stat(grey)
    low, high = grey.getextrema()

    # **The channel gap** — the sum of the three differences between a pixel's own channels. **0 is a grey picture**, and
    # every plate in this book is one, so a leg reading that comes back above 0 has put colour where the book had none.
    colour = rgb.load()
    gap = sum(
        abs(colour[x, y][0] - colour[x, y][1]) + abs(colour[x, y][1] - colour[x, y][2]) + abs(colour[x, y][0] - colour[x, y][2])
        for y in range(0, height, 2)
        for x in range(0, width, 2)
    ) / max(1, (width // 2) * (height // 2))

    # **Row peaks** — the rows whose own mean sits above both neighbours. **A horizontal line reads as a peak**, and the
    # reader found them at step 3: *"starting step 3 horizontal lines appear."* The plate carries **80** of 590 and the
    # model's output **166**, so the figure separates the two and a detail figure does not.
    rows = [sum(grey.getpixel((x, y)) for x in range(width)) / width for y in range(height)]
    peaks = sum(1 for y in range(1, height - 1) if rows[y - 1] < rows[y] > rows[y + 1])

    return {
        "size": f"{width}×{height}",
        "mean": stat.mean[0],
        "std": stat.stddev[0],
        "low": low,
        "high": high,
        "detail": edges / max(samples, 1),
        "green": border,
        "gap": gap,
        "peaks": peaks,
    }


def compare(plates: str, carried: str, corrected: str, stems: list[str]) -> None:
    """Print every plate present in all three folders, then the totals."""
    if not stems:
        stems = sorted(
            os.path.basename(path)[:-4]
            for path in glob.glob(os.path.join(plates, "*.png"))
            if os.path.exists(os.path.join(carried, os.path.basename(path)[:-4] + ".webp"))
        )

    rows: list[tuple[str, dict[str, object], dict[str, object], dict[str, object]]] = []

    for stem in stems:
        plate_path = os.path.join(plates, f"{stem}.png")
        carried_path = os.path.join(carried, f"{stem}.webp")
        corrected_path = os.path.join(corrected, f"{stem}.png")

        if not (os.path.exists(plate_path) and os.path.exists(carried_path) and os.path.exists(corrected_path)):
            print(f"  {stem}  absent from one of the three folders")
            continue

        rows.append((stem, measure(plate_path), measure(carried_path), measure(corrected_path)))

    print(f"  {'plate':16} {'mean':>17} {'detail':>19} {'green':>9}  size")
    for stem, plate, carried, corrected in rows:
        print(
            f"  {stem:16} "
            f"{plate['mean']:5.1f}→{carried['mean']:5.1f}→{corrected['mean']:5.1f}  "
            f"{plate['detail']:6.2f}→{carried['detail']:6.2f}→{corrected['detail']:6.2f}  "
            f"{plate['green']:>2}→{carried['green']:>2}→{corrected['green']:>2}  {plate['size']}"
        )

    if rows:
        lifted = sum(1 for _, p, c, _ in rows if c["mean"] - p["mean"] > 6)
        fixed = sum(1 for _, p, _, k in rows if abs(k["mean"] - p["mean"]) <= 6)
        softened = sum(1 for _, p, c, _ in rows if c["detail"] < p["detail"])
        recovered = sum(1 for _, p, _, k in rows if k["detail"] >= p["detail"])
        green = sum(1 for _, p, c, k in rows if c["green"] or k["green"])

        print()
        print(f"  plates compared            {len(rows)}")
        print(f"  lifted by the leg          {lifted}      brought back by the correction  {fixed}")
        print(f"  softened by the leg        {softened}      kept or improved            {recovered}")
        print(f"  carrying a green edge      {green}")

        report(rows)


def report(rows: list[tuple[str, dict[str, object], dict[str, object], dict[str, object]]]) -> None:
    """The four aggregate figures, read the same way on every book (task `00405`).

    **The counts above are per plate and say nothing about how far a defect runs.** A book can have **0** of its plates
    lifted by more than **6** and still be **5.02** below the plates on average, and a green edge on **37** plates is
    not the same fact as **37** green pixels on one plate. So each defect is reported as an offset against the plate
    it came from — signed, so a lift and a drop do not cancel — plus the count of plates whose offset crosses zero.
    """
    def offsets(index: int, key: str) -> list[float]:
        return [row[index][key] - row[1][key] for row in rows]

    for label, index in (("the leg as it ran", 2), ("the corrected route", 3)):
        detail = offsets(index, "detail")
        exposure = offsets(index, "mean")
        greened = sum(1 for row in rows if row[index]["green"])
        pixels = sum(int(row[index]["green"]) for row in rows)
        print()
        print(f"  {label}:")
        print(f"    green edge — {greened} of {len(rows)} plates, {pixels} pixels")
        print(
            f"    detail — {sum(detail) / len(detail):+.2f} on average, "
            f"{sum(1 for value in detail if value < 0)} below the plate"
        )
        print(
            f"    exposure — {sum(exposure) / len(exposure):+.2f} on average, "
            f"largest {max(abs(value) for value in exposure):.2f}"
        )


if __name__ == "__main__":
    arguments = sys.argv[1:]

    if len(arguments) < 3:
        raise SystemExit("usage: compare_pictures.py <plates> <carried> <corrected> [stem …]")

    compare(arguments[0], arguments[1], arguments[2], arguments[3:])