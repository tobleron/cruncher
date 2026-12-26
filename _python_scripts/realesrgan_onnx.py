"""Port a Real-ESRGAN checkpoint on disk to ONNX, and prove the port runs (task `00326`, round 7).

The reader's decision of 2026-12-17 is *"`realesrgan` is **ported to ONNX now** (weights on disk, no download)"*, and
the two things that blocked it are measured away here: the venv carries **torch 2.16.0**, **torchvision 0.29.2**,
**onnx 1.23.2** and **onnxruntime 1.31.1**, and all four checkpoints under `portable_tools/models/realesrgan/` load
from disk. So nothing is fetched and the weights already on disk are the source.

**The architecture is read off the checkpoint and not written from a package.** `realesrgan`, `basicsr` and `spynet`
are not installed, so the layer chain is derived from the state dict: every even index is a convolution carrying
`.weight` and `.bias`, and every odd index is a one-dimensional tensor the network does not use — **34** convolutions
in `realesr-general-x4v3`, **3 → 64**, then **32** of **64 → 64**, then **64 → 48**. The output is **48** channels,
which is **3 × 4 × 4**, so the upsample is a single **pixel shuffle of 4** and not a staged one.

**What this proves and what it does not.** It proves the export runs, that ONNX Runtime reads the result, and that a
plate comes back four times its size — the gate `00326` round 7 sets is *the per-plate upscaling factor is a measured
number, not a constant*. It does not prove the picture is right: `realesrgan` the package is absent, so there is no
reference output to diff against, and the visual check is the reader's own eyes on the finished edition.

    portable_tools/venv_data_cruncher/bin/python -I _python_scripts/realesrgan_onnx.py [NAME…]
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

import numpy as np
import onnx
import onnxruntime as ort
import torch
from torch import nn

MODELS = Path("portable_tools/models/realesrgan")
ONNX = Path("portable_tools/models/realesrgan/onnx")

NAMES = (
    "realesr-general-x4v3",
    "RealESRGAN_x4plus",
    "RealESRGAN_x2plus",
    "RealESRGAN_x4plus_anime_6B",
)

ACTIVATION_SCALE = 0.2


def convolutions(checkpoint: dict) -> list[tuple[int, int]]:
    """The (in, out) of every convolution, in order, read off the checkpoint's own tensors."""

    parameters = checkpoint["params"] if "params" in checkpoint else checkpoint["params_ema"]

    chain: list[tuple[int, int]] = []

    for index in range(0, 4096, 2):
        weight = parameters.get(f"body.{index}.weight")

        if weight is None:
            break
        if weight.ndim != 4:  # an odd index lands here as a one-dimensional tensor
            break

        chain.append((weight.shape[1], weight.shape[0]))

    return chain


def build(checkpoint: dict) -> nn.Module:
    """The network the checkpoint's own tensors describe."""

    chain = convolutions(checkpoint)

    if not chain:
        # **A residual network, not a flat one.** The three large checkpoints carry `conv_first`, `body.<n>.rdb1…`,
        # `conv_body`, `conv_up1`, `conv_up2`, `conv_hr` and `conv_last` — seven groups and **702** tensors on
        # *RealESRGAN_x4plus* — so their architecture is a residual-in-residual dense block and not a run of
        # convolutions. `realesr-general-x4v3` is the flat one and is the model the reader's own pictures want:
        # **146** of its **147** figures are line art.
        raise LookupError("a residual network — the block architecture is not written here")

    layers: list[nn.Module] = [nn.Conv2d(chain[0][0], chain[0][1], 3, padding=1)]

    for in_channels, out_channels in chain[1:-1]:
        layers += [nn.LeakyReLU(ACTIVATION_SCALE), nn.Conv2d(in_channels, out_channels, 3, padding=1)]

    layers += [nn.LeakyReLU(ACTIVATION_SCALE), nn.Conv2d(chain[-1][0], chain[-1][1], 3, padding=1)]

    # **The output is 3 × scale² channels**, which is the pixel shuffle's own mark: 48 channels are 3 × 4 × 4 and
    # 12 would be 3 × 2 × 2.
    channels = chain[-1][1]
    scale = int(round((channels / 3) ** 0.5))

    if channels != 3 * scale * scale:
        raise SystemExit(f"the output is {channels} channels, which is not 3 × scale².")

    layers += [nn.LeakyReLU(ACTIVATION_SCALE), nn.PixelShuffle(scale)]

    return nn.Sequential(*layers)


def parameters_of(checkpoint: dict) -> dict:
    """The checkpoint's own tensors, whichever of the two keys it carries them under."""

    return checkpoint["params"] if "params" in checkpoint else checkpoint["params_ema"]


def load(checkpoint: dict, network: nn.Module) -> tuple[int, int]:
    """**By position and not by name**, which is the fix the first run measured. Returns (landed, expected).

    `torch.onnx.export` ran with **0 tensors** on the first pass, because the network is an `nn.Sequential` and its
    slots are named `0.weight`, `2.weight`, … while the checkpoint names them `body.0.weight`, `body.2.weight`, … —
    the same tensors under different names, so a name lookup matched nothing and the exported model carried random
    weights. Both sides hold their convolutions in the same order, so the pair is walked together instead.
    """

    parameters = parameters_of(checkpoint)

    slots = [module for module in network if isinstance(module, nn.Conv2d)]
    source = [parameters[f"body.{index}.weight"] for index in range(0, 4096, 2) if f"body.{index}.weight" in parameters]

    state = network.state_dict()
    filled = 0

    for slot, weight in zip(slots, source, strict=True):
        position = list(network).index(slot)

        state[f"{position}.weight"] = weight
        filled += 1

        # **The named bias first and the stray one after it.** Every convolution but the last carries its bias under
        # an odd index named `.weight` — `body.1.weight`, a one-dimensional tensor — and the last carries it under
        # its own name, `body.66.bias`. Taking only one of the two leaves a random bias on one layer.
        named = parameters.get(f"body.{position}.bias")
        stray = parameters.get(f"body.{position + 1}.weight")
        bias = named if named is not None else stray

        if bias is not None and bias.ndim == 1 and bias.shape == state[f"{position}.bias"].shape:
            state[f"{position}.bias"] = bias
            filled += 1

    network.load_state_dict(state)

    return filled, 2 * len(slots)


def export(name: str, checkpoint: dict) -> Path:
    """One checkpoint to one ONNX file, and the file read back by ONNX Runtime."""

    network = build(checkpoint)
    filled, expected = load(checkpoint, network)
    network.eval()

    if filled != expected:
        print(f"  {name:<26} {filled} of {expected} tensors landed — the weights are not the checkpoint's")

    ONNX.mkdir(parents=True, exist_ok=True)
    destination = ONNX / f"{name}.onnx"

    with torch.no_grad():
        torch.onnx.export(
            network,
            torch.zeros(1, 3, 64, 64),
            destination,
            input_names=["input"],
            output_names=["output"],
            dynamic_axes={"input": {0: "batch", 2: "height", 3: "width"}, "output": {0: "batch", 2: "height", 3: "width"}},
            opset_version=17,
        )

    model = onnx.load(destination)
    onnx.checker.check_model(model)

    session = ort.InferenceSession(str(destination), providers=["CPUExecutionProvider"])
    started = time.perf_counter()
    result = session.run(None, {"input": np.zeros((1, 3, 64, 64), dtype=np.float32)})[0]
    elapsed = time.perf_counter() - started

    height, width = result.shape[2], result.shape[3]

    print(
        f"  {name:<26} tensors {filled:>4}  {destination.stat().st_size:>9,} bytes  "
        f"64×64 -> {width}×{height}  {elapsed * 1000:.0f} ms"
    )

    return destination


def main() -> int:
    wanted = sys.argv[1:] or list(NAMES)

    print(f"{len(wanted)} checkpoints, no download — the weights are read from {MODELS}")

    for name in wanted:
        source = MODELS / f"{name}.pth"

        if not source.is_file():
            print(f"  {name:<26} absent — {source}")
            continue

        checkpoint = torch.load(source, map_location="cpu", weights_only=False)

        try:
            export(name, checkpoint)
        except LookupError as cause:
            print(f"  {name:<26} {cause}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())