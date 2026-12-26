"""The four readings over every plate that has them (task `00405`).

**The question is the reader's**, 2026-12-24: *"the original image is superior to what we have produced"* — so the claim
that the leg restores detail is taken over the whole sample and not on the one plate it was measured on, and one reading
of it that came back worse than the plate is not allowed to stay unexplained.

**What it reads.** `picture_variants` writes four PNGs per plate — the plate itself, the leg's two sharpening passes
with no model, and the leg with the model under each of the two reconstructions — and this takes the four figures the
reader can see off each of them: brightness, the darkest and lightest pixel, edge energy, and the green count.

    python3 -I _python_scripts/quality/scan_variants.py <variants> [stem …]

Read-only. It reads the folder and prints; it writes nothing.
"""

from __future__ import annotations

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from compare_pictures import measure

#: **The four readings**, and the figure each is expected to move.
READINGS = [
    ("plate", "the plate as the PDF gave it"),
    ("sharpen", "both passes, no model"),
    ("taken", "the leg, offset taken off"),
    ("raw", "the leg, offset taken"),
]


def scan(variants: str, stems: list[str]) -> None:
    """Print every plate's four readings, then the totals."""
    if not stems:
        stems = sorted(
            os.path.basename(path)[: -len("-plate.png")]
            for path in os.listdir(variants)
            if path.endswith("-plate.png")
        )

    rows = []

    for stem in stems:
        readings = {}

        for name, _ in READINGS:
            path = os.path.join(variants, f"{stem}-{name}.png")

            if os.path.exists(path):
                readings[name] = measure(path)

        if len(readings) == len(READINGS):
            rows.append((stem, readings))
        else:
            print(f"  {stem}  incomplete — {len(readings)} of {len(READINGS)}")

    print(f"  {'plate':16} {'brightness':>26} {'detail':>26} {'green':>18}")
    for stem, readings in rows:
        plate = readings["plate"]

        print(
            f"  {stem:16} "
            + "  ".join(f"{readings[name]['mean']:6.1f}" for name in ("plate", "sharpen", "taken", "raw"))
            + "   "
            + "  ".join(f"{readings[name]['detail']:6.2f}" for name in ("plate", "sharpen", "taken", "raw"))
            + "   "
            + "  ".join(f"{readings[name]['green']:>5}" for name in ("plate", "sharpen", "taken", "raw"))
        )

    if rows:
        plate = [readings["plate"] for _, readings in rows]
        sharpen = [readings["sharpen"] for _, readings in rows]
        taken = [readings["taken"] for _, readings in rows]

        print()
        print(f"  plates scanned            {len(rows)}")
        print(f"  lifted by the passes      {sum(1 for p, s in zip(plate, sharpen) if s['mean'] - p['mean'] > 6)}")
        print(f"  lifted by the leg         {sum(1 for p, s in zip(plate, taken) if s['mean'] - p['mean'] > 6)}")
        print(f"  detail above the plate    {sum(1 for p, s in zip(plate, taken) if s['detail'] >= p['detail'])}")
        print(f"  green edge on the plate   {sum(1 for p in plate if p['green'])}")
        print(f"  green edge after the leg  {sum(1 for s in taken if s['green'])}")


if __name__ == "__main__":
    arguments = sys.argv[1:]

    if len(arguments) < 1:
        raise SystemExit("usage: scan_variants.py <variants> [stem …]")

    scan(arguments[0], arguments[1:])