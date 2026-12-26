"""What makes the model produce more detail, measured on one plate (task `00405`).

**The question is the reader's**, 2026-12-24: *"is there a way that realesrgan can produce more details?"* Every row
below is one reading of the same plate through the same ONNX file, so the answer is a table and not an opinion.

**The levers, and which of them cost nothing:**

- **The residual's gain.** The leg adds the model's residual with a weight of **1** — one part of the residual per part
  of the reconstruction. The residual is the model's high-frequency work, so a larger weight is the model's detail
  amplified rather than another model.
- **What is fed in.** The scan computed **0** for this plate, so the model receives the plate unsharpened. A sharpened
  input gives it high frequencies of its own to work on.
- **Feeding it an enlarged plate.** The model is fixed at **×4**, so a plate put to twice its size first comes back at
  **×8** — more detail than the plate has, bought with a second resampling.

**Nothing is downloaded**: the four checkpoints are on disk under `portable_tools/models/realesrgan/` and the general
variant is the one already exported.

    python3 -I _python_scripts/quality/model_detail.py <steps> <out> [stem] [display]

Writes one PNG per reading into `<out>` and prints the table. `<steps>` is the folder the step example wrote into.
"""

from __future__ import annotations

import os
import sys

import numpy as np
import onnxruntime as ort
from PIL import Image, ImageFilter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from compare_pictures import measure

#: **The model on disk**, and the reason it is the one: it is the export the leg reads and nothing else is ported. The
#: three other checkpoints are under the same folder but `_python_scripts/realesrgan_onnx.py` refuses all three, because
#: their block architecture is not written.
MODEL = "portable_tools/models/realesrgan/onnx/realesr-general-x4v3.onnx"

#: **The leg's own reconstruction**, `crates/extract/src/engine/upscale.rs` → `reconstruct`: the upsampled plate plus
#: the residual with the residual's own average taken off. **The gain is this script's addition**, and it is the weight
#: on the residual alone, so **1** is the leg's reading and every other figure is the same picture amplified.
GAINS = [1.0, 2.0, 3.0]

#: **The display size**, twice the plate's own width, because a detail figure is only comparable between pictures of one
#: size and at the plate's own width the model reads below the plate.
DISPLAY_FACTOR = 2

#: **The pre-sharpening sweep, in percent** — the reader's instruction of 2026-12-24: *"it needs to be sharpened less
#: before handing off to the model and try 4x upscale."* **0 is the scan's own reading**, which computed nothing on this
#: plate, and **200 is what the previous sheet fed the model**, so the sweep runs between the two and includes both
#: ends. Each is a plate sharpened that much and handed to the model, kept at the model's own four times.
PRE_SHARPENS = [0, 60, 100, 150, 200]


def run(session: ort.Session, picture: Image.Image) -> np.ndarray:
    """The model's residual over one picture, in the leg's own reading of its input."""
    array = np.asarray(picture.convert("RGB"), dtype=np.float32)[None, ...] / 255.0
    array = array.transpose(0, 3, 1, 2)

    return session.run(None, {session.get_inputs()[0].name: array})[0][0]


def reconstruct(base: Image.Image, residual: np.ndarray, gain: float) -> Image.Image:
    """**The reconstruction**, at the model's own scale: the upsampled plate plus `gain` times the residual's own detail.

    The offset is the residual's own per-channel average, measured off the output and not assumed, so a residual equal
    to its own mean adds nothing — which is the correction the edition's lift measured.
    """
    offset = residual.mean(axis=(1, 2), keepdims=True)
    wide = base.resize((base.width * 4, base.height * 4), Image.LANCZOS)

    added = np.asarray(wide, dtype=np.float32)[None, ...].transpose(0, 3, 1, 2) / 255.0
    added += gain * (residual - offset)

    pixels = (np.clip(added.transpose(0, 2, 3, 1)[0], 0.0, 1.0) * 255.0).round().astype("uint8")

    return Image.fromarray(pixels)


def report(path: str, display: int) -> tuple[float, float, int]:
    """One reading at two sizes: its own, and the display size the page is drawn at."""
    picture = Image.open(path)
    shown = os.path.join(os.path.dirname(path), "shown-" + os.path.basename(path))
    picture.resize((display, int(picture.height * display / picture.width)), Image.LANCZOS).save(shown)

    return measure(path)["detail"], measure(shown)["detail"], measure(shown)["peaks"]


def main() -> None:
    """Write every reading and print the table."""
    arguments = sys.argv[1:]

    if len(arguments) < 2:
        raise SystemExit("usage: model_detail.py <steps> <out> [stem] [display]")

    steps, out = os.path.abspath(arguments[0]), os.path.abspath(arguments[1])
    stem = arguments[2] if len(arguments) > 2 else "p00044-00"
    os.makedirs(out, exist_ok=True)

    plate = Image.open(os.path.join(steps, f"{stem}-plate.png")).convert("RGB")
    fed = Image.open(os.path.join(steps, f"{stem}-first.png")).convert("RGB")
    sharpened = plate.filter(ImageFilter.UnsharpMask(radius=2, percent=200, threshold=2))

    display = int(arguments[3]) if len(arguments) > 3 else plate.width * DISPLAY_FACTOR

    session = ort.InferenceSession(
        MODEL, providers=["CPUExecutionProvider"]
    )

    residual = run(session, plate)
    sharpened_residual = run(session, sharpened)

    # **The plate put to twice its size first**, so the model's ×4 lands as ×8 and comes back to ×4.
    twice = plate.resize((plate.width * 2, plate.height * 2), Image.LANCZOS)
    eight = reconstruct(twice, run(session, twice), 1.0).resize((plate.width * 4, plate.height * 4), Image.LANCZOS)

    rows = [(f"gain-{int(gain * 10)}", f"the plate in, the residual at ×{gain:g}", reconstruct(plate, residual, gain)) for gain in GAINS]
    rows += [
        ("sharpened-in", "a sharpened plate in, the residual at ×1", reconstruct(sharpened, sharpened_residual, 1.0)),
        ("sharpened-in-gain2", "a sharpened plate in, the residual at ×2", reconstruct(sharpened, sharpened_residual, 2.0)),
        ("enlarged-first", "the plate enlarged first, back to ×4", eight),
    ]

    # **The sweep the reader asked for**, each panel kept at the model's own four times and not resized back.
    for percent in PRE_SHARPENS:
        prepared = plate.filter(ImageFilter.UnsharpMask(radius=2, percent=percent, threshold=2))
        rows.append(
            (
                f"pre-{percent}",
                f"sharpened {percent} before the model, kept at four times",
                reconstruct(prepared, run(session, prepared), 1.0),
            )
        )

    print(f"  {'reading':42} {'size':>13} {'at own':>8} {'at display':>11} {'peaks':>6}")

    for slug, title, picture in rows:
        path = os.path.join(out, f"{stem}-{slug}.png")
        picture.save(path)
        own, shown, peaks = report(path, display)

        print(f"  {title:42} {str(picture.width) + '×' + str(picture.height):>13} {own:8.2f} {shown:11.2f} {peaks:6}")

    print(f"  the display size is {display} wide, twice the plate's own")


if __name__ == "__main__":
    main()