"""The second layout classifier's own output, read off the graph and not off its card (task 00396).

The Rust leg reads the output as `[1, 15, 21504]` — four box coordinates and eleven class scores, each channel of
length `anchors`. Measured over the reference book that reading returns **299** regions of which **235** are
`Picture` and **1** is `Text`, on a book of prose, while the first classifier returns **5 956** over **19** labels with
**3 152** of them `text`. So one of the two readings of the same bytes is wrong, and this asks the graph.

    python3 -I _python_scripts/probe_yolo_output.py <model.onnx> <page.png>

Three things are printed, and each one separates a hypothesis from the bytes:

1. **The input and output names and shapes**, off the header — which fixes the layout before any number is read.
2. **One channel at a time.** A box coordinate and a class score are different kinds of number, so the mean of each
   channel says which is which: the coordinate channels average in the tens and the class channels under a hundredth.
3. **The argmax class under both layouts**, channels first and anchors first, on the same bytes.

**The page is handed to the graph at 0–1**, exactly as the Rust leg hands it (`crates/ocr/src/yolo.rs`, `plane_of`),
and the padding is 114 grey over 255. Feeding 0–255 instead saturates every page to white; measured on page 9 that
gives **92** anchors over the confidence bar, so the unnormalised reading is a defect of the probe and not of the
model.
"""

import sys

import numpy as np
import onnxruntime as ort


def main() -> int:
    if len(sys.argv) < 3:
        print("usage: probe_yolo_output.py <model.onnx> <page.png> [plane.f32]")
        return 1

    path = sys.argv[1]
    page = sys.argv[2]
    session = ort.InferenceSession(path, providers=["CPUExecutionProvider"])

    for item in session.get_inputs():
        print(f"input   {item.name} {item.shape} {item.type}")

    for item in session.get_outputs():
        print(f"output  {item.name} {item.shape} {item.type}")

    from PIL import Image

    image = Image.open(page).convert("RGB")
    width, height = image.size

    # **The letterbox the Rust leg applies** — the longer edge fills the square, the shorter is padded, centred.
    side = 1024
    scale = side / max(width, height)
    across, down = round(width * scale), round(height * scale)
    resized = image.resize((across, down), Image.BILINEAR)

    plane = np.full((3, side, side), 114.0 / 255.0, dtype=np.float32)
    offset_x, offset_y = (side - across) // 2, (side - down) // 2
    placed = np.asarray(resized, dtype=np.float32).transpose(2, 0, 1) / 255.0
    plane[:, offset_y : offset_y + down, offset_x : offset_x + across] = placed

    tensor = plane.reshape(1, 3, side, side)

    # **The plane the Rust leg built**, when one is handed over (task 00396). Running the same graph on the same
    # bytes is what separates an input difference from a session difference: if the answer changes, the input is the
    # cause, and if it does not, the two runs are reading the graph differently.
    if len(sys.argv) > 3:
        raw = np.fromfile(sys.argv[3], dtype=np.float32)
        print(f"plane from {sys.argv[3]}: {raw.size} floats, mean {raw.mean():.4f}, min {raw.min():.4f}, max {raw.max():.4f}")

        built = np.abs(raw.reshape(3, side, side) - plane).max()
        print(f"largest difference against the plane built here: {built:.6f}")

        tensor = raw.reshape(1, 3, side, side)

    name = session.get_inputs()[0].name
    out = session.run(None, {name: tensor})[0]

    print(f"page {width}x{height} -> letterboxed {across}x{down} at scale {scale:.3f}")
    print(f"output shape {out.shape}")

    labels = [
        "Caption",
        "Footnote",
        "Formula",
        "List-item",
        "Page-footer",
        "Page-header",
        "Picture",
        "Section-header",
        "Table",
        "Text",
        "Title",
    ]

    # **One channel at a time**, which is what tells a coordinate from a score.
    grid = out.reshape(out.shape[-2], out.shape[-1])

    print(f"\nper channel, over {grid.shape[1]} anchors:")

    for channel in range(grid.shape[0]):
        values = grid[channel]
        print(
            f"  {channel:<3} mean {values.mean():>10.4}  min {values.min():>10.4}  max {values.max():>10.4}"
            f"  over 0.25: {int((values > 0.25).sum()):>6}"
        )

    # **Both layouts, on the same bytes.** Channels first: `channel * anchors + anchor`. Anchors first:
    # `anchor * channels + channel`.
    for layout in ("channels-first", "anchors-first"):
        if layout == "channels-first":
            # **One anchor reads down the channels**, so the eleven scores of one anchor are `grid[4:15, a]` — the
            # transpose makes one anchor a row and the argmax runs across its classes.
            classes = grid[4 : 4 + len(labels)].T
        else:
            classes = out.reshape(-1, 4 + len(labels))[:, 4 : 4 + len(labels)]

        best = classes.argmax(axis=1)
        top = classes.max(axis=1)

        counts = {labels[index]: int((best == index).sum()) for index in range(len(labels)) if (best == index).any()}

        print(f"\n{layout}: {classes.shape[0]} anchors, {len(counts)} labels firing, mean best score {top.mean():.3f}")

        for label, seen in sorted(counts.items(), key=lambda pair: -pair[1])[:6]:
            print(f"  {label:<18} {seen:>7}")

        for bar in (0.25, 0.5):
            print(f"  anchors over {bar}: {int((top >= bar).sum())}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())