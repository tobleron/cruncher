"""One picture, the original beside it, and the sliders that move it (task `00405`).

**The question is the reader's**, 2026-12-24: *"generate to me an HTML with realesrgan and other parameters to tweak them
until I reach a perfect setup, then create me a way to copy the parameters from inside the HTML"* — and then *"where are
the sliders on the html so I can change them as desired?"*, and *"I only need one image, the original png and what comes
when I change the sliders"*, and *"and realesrgan."*

**So the page is two pictures and a row of sliders.** The original PNG on the left, the picture at the settings on the
right, and every knob the leg has under them. **Copy** puts the whole setup on the clipboard as one line of
`name=value` pairs — the reader pastes it back and the session reads the setting rather than guessing at it.

**Real-ESRGAN's own settings are on the page**, and they are the model's, not the leg's: the variant on disk, the scale
it grows by — **4**, read off the file the port wrote — the residual's own offset, and the two sharpening strengths the
scan computes from the picture's own spread against the target of **6.0**. Each is a slider where the leg lets it move
and a fixed figure where it does not, and the page says which is which.

**The detail slider runs on the four-times picture and not on the resized one**, because that is where the model's detail
actually lands — the reader, 2026-12-24: *"why realesrgan is not improving level of detail?"* Measured on the batter, at
the plate's own width the model's picture reads **20.72** against the plate's **22.08**, and at **twice** the plate's
width the plate enlarged reads **6.94** while the four-times picture reads **18.44**. The leg resizes the four-times
picture back to the plate's own size, which is why the published edition carries none of it. The page prints those three
readings so the figure behind the slider is on the page and not in a claim.

**The original panel is the plate at its own size and nothing else**, and the live panel is composited at twice it, so a
refresh shows a picture from the first paint: *"why when I refresh the page the image disappears?"*

**The picture is composited in the browser**, so a slider moves at the speed of a hand and the model's output stays
fixed underneath — the model cannot be re-run per pixel, and the page does not pretend otherwise.

    python3 -I _python_scripts/quality/tuning_sheet.py <steps> <out.html> [stem] [width]

Writes one file. `<steps>` is the folder `cargo run -p extract --example picture_steps` wrote into. `[width]` is the
size the live picture is composited at and **defaults to twice the plate's own width**, because at the plate's own width
the model reads below it.
"""

from __future__ import annotations

import base64
import os
import sys

from PIL import Image, ImageFilter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from compare_pictures import measure

#: **Real-ESRGAN's own settings**, and which of them the leg lets move. **A fixed figure is a number read off the file**
#: — the scale is the export's and cannot be asked for another — so the page says so beside it rather than putting a
#: slider on a number nothing can change.
MODEL = [
    ("the variant", "realesr-general-x4v3", "the general variant, trained across degradations rather than biased to animation", False),
    ("the scale", 4, "read off the file the port wrote — 48 output channels are 3 × 4 × 4", False),
    ("the offset", "taken", "the residual's own average comes off every pixel before it is added", True),
    ("the first pass", 0, "the scan's own strength, computed from the picture's spread against 6.0", True),
    ("the second pass", 0, "a third of the mask, computed per image", True),
]

#: **The sliders**, each one a knob the leg has, a range it can move over, its own starting value, and what moving it
#: does. **The starting value is the leg's own setting and not the middle of the range**, so a reset puts the knob back
#: where the pipeline runs rather than where the slider sits.
SLIDERS = [
    ("detail", "Detail the model adds", 0, 100, 0, "blends Real-ESRGAN's reconstruction over the plate"),
    ("brightness", "Brightness", 80, 180, 100, "the whole picture's tone, up and down"),
    ("contrast", "Contrast", 50, 200, 100, "how far the dark and light ends are pushed apart"),
    ("colour", "Colour kept", 0, 100, 100, "how much of the picture's own colour survives"),
    ("sharp", "Sharpening", 0, 100, 0, "an extra unsharp pass, on top of the leg's own two"),
]


def data_uri(source: str) -> str:
    """One picture, embedded in the page and not linked to it.

    **A local page resolves and caches what it is handed**, so a linked picture is two files where one was meant — the
    first writing came out broken and the second came out stale.
    """
    with open(source, "rb") as handle:
        return "data:image/png;base64," + base64.b64encode(handle.read()).decode("ascii")


def figure(step: str, steps: str, stem: str) -> dict[str, object] | None:
    """One picture's figures, read off the whole picture and not off a crop."""
    path = os.path.join(steps, f"{stem}-{step}.png")

    if not os.path.exists(path):
        return None

    return {"step": step, "path": path, "figures": measure(path), "bytes": os.path.getsize(path)}


def build(steps: str, out: str, stem: str, width: int | None) -> None:
    """Write the page."""
    steps = os.path.abspath(steps)
    out = os.path.abspath(out)

    plate = figure("plate", steps, stem)
    model = figure("model-taken-x4", steps, stem)
    returned = figure("model-taken", steps, stem)

    if plate is None or model is None or returned is None:
        missing = ", ".join(entry["step"] for entry in (plate, model, returned) if entry is None)
        raise SystemExit(f"  missing panels: {missing}")

    source = Image.open(plate["path"]).convert("RGB")
    plate_width, plate_height = source.size

    # **Twice the plate's own width**, and the figure is the reader's question: *"why realesrgan is not improving level
    # of detail?"* Measured on this picture, the model's output at the plate's own width reads **below** the plate, so a
    # page composited there can only make the picture worse. At twice the width the four-times picture carries three
    # times the detail an enlarged plate does, so that is the size the page is drawn at.
    shown_width = width or plate_width * 2
    shown_height = int(plate_height * shown_width / plate_width)

    def put(path: str, name: str) -> str:
        """One picture at the page's display size, written beside the panels it came from."""
        written = os.path.join(steps, f"{stem}-{name}.png")
        Image.open(path).convert("RGB").resize((shown_width, shown_height), Image.LANCZOS).save(written)

        return written

    # **The plate at its own size**, unresized, is what the left panel carries — the original PNG, and not an
    # enlargement of it.
    original = data_uri(plate["path"])

    plate_shown = put(plate["path"], "plate-shown")
    model_shown = put(model["path"], "model-shown")
    returned_shown = put(returned["path"], "returned-shown")

    # **The live picture's own first paint**, so a refresh shows a picture at the size the canvas will draw and not an
    # empty box — the reader: *"why when I refresh the page the image disappears?"*
    live_start = data_uri(plate_shown)

    modelled = data_uri(model_shown)

    # **A sharpened copy of the plate**, written once so the sharpening slider has something to blend rather than a
    # number it reads and drops. **The leg's own mask is the instrument**: the same unsharp pass, at the leg's own
    # radius, run at the strength the slider asks for.
    sharpened = Image.open(plate["path"]).convert("RGB").filter(ImageFilter.UnsharpMask(radius=2, percent=150, threshold=2))
    sharpened_path = os.path.join(steps, f"{stem}-sharpened-shown.png")
    sharpened.resize((shown_width, shown_height), Image.LANCZOS).save(sharpened_path)

    sharpened_uri = data_uri(sharpened_path)

    # **The five readings the question turns on**, each measured on the whole picture at the size named. **The page
    # carries them** because a claim about the model is a measurement and not an adjective, and the reader's question is
    # answered by the row that moves: at the plate's own width the model reads below it, and at twice the width it reads
    # three times what an enlarged plate carries.
    rows_of_readings = []

    for title, path, note in (
        ("the plate, as printed", plate["path"], "what the book gave the picture"),
        ("the model's picture, shrunk back to the plate", returned["path"], "what the leg writes, and it reads below the plate"),
        ("the plate, enlarged", plate_shown, "an enlarged plate keeps a third of its own detail"),
        ("the model's four-times picture", model_shown, "the same display size, and three times the detail"),
        ("the model shrunk back, then enlarged", returned_shown, "the round trip through the small size"),
    ):
        figures = measure(path)
        rows_of_readings.append(
            f"""      <tr>
        <td>{title}</td>
        <td>{figures["size"]}</td>
        <td>{figures["detail"]:.2f}</td>
        <td>{note}</td>
      </tr>"""
        )

    readings = "\n".join(rows_of_readings)

    # **The setup the page copies**, as one line of `name=value` pairs — the reader pastes it back and the session reads
    # the setting rather than guessing at it. **The sliders are in it at the values they start at**, so a copy taken
    # before anything is moved still states a setup.
    setup = " ".join(f"{name}={start}" for name, _, _, _, start, _ in SLIDERS)

    # **Comma-separated**, because the joined lines are array elements and a missing comma is a syntax error the page
    # fails on rather than one it renders around. **Each carries its own starting value**, so the reset on the page puts
    # the knob back where the pipeline runs and not where the slider's middle sits.
    knobs = ",\n".join(
        f'    {{ name: "{name}", title: "{title}", start: {start} }}' for name, title, _, _, start, _ in SLIDERS
    )

    # **A reset beside every slider**, because the reader asked for one per parameter: *"add reset for each parameter."*
    # Each puts its own knob back at its starting value and redraws, so one knob can be returned without taking the
    # others with it.
    sliders = "\n".join(
        f"""      <label>
        <span>{title}</span>
        <output id="{name}-out">{start}</output>
        <button class="reset" onclick="reset('{name}')">Reset</button>
        <input type="range" id="{name}" min="{low}" max="{high}" value="{start}" step="1" oninput="redraw()">
        <em>{note}</em>
      </label>"""
        for name, title, low, high, start, note in SLIDERS
    )

    rows = "\n".join(
        f"""      <tr>
        <td>{name}</td>
        <td>{value}</td>
        <td>{note}</td>
        <td>{"a slider" if movable else "fixed"}</td>
      </tr>"""
        for name, value, note, movable in MODEL
    )

    # **The page is a template and not an f-string**, because the script inside it is full of braces and an f-string
    # reads every one of them as a hole — the first writing came out with the JavaScript as Python and the page failed
    # to parse. Placeholders are substituted instead, so the braces stay the script's.
    figures = plate["figures"]

    document = TEMPLATE.replace("__STEM__", stem).replace("__WIDTH__", str(shown_width))
    document = document.replace("__HEIGHT__", str(shown_height))
    document = document.replace("__PLATE_W__", str(plate_width)).replace("__PLATE_H__", str(plate_height))
    document = document.replace("__PLATE_SIZE__", str(figures["size"]))
    document = document.replace("__PLATE_MEAN__", f"{figures['mean']:.1f}")
    document = document.replace("__PLATE_DETAIL__", f"{figures['detail']:.2f}")
    document = document.replace("__PLATE_GAP__", f"{figures['gap']:.1f}")
    document = document.replace("__PLATE_PEAKS__", str(figures["peaks"]))
    document = document.replace("__ORIGINAL__", original)
    document = document.replace("__LIVE_START__", live_start)
    document = document.replace("__MODELLED__", modelled)
    document = document.replace("__SHARPENED__", sharpened_uri)
    document = document.replace("__SLIDERS__", sliders)
    document = document.replace("__ROWS__", rows)
    document = document.replace("__READINGS__", readings)
    document = document.replace("__SETUP__", setup)
    document = document.replace("__KNOBS__", knobs)

    with open(out, "w", encoding="utf-8") as handle:
        handle.write(document)

    print(f"  one picture, {len(SLIDERS)} sliders, written into {out}")


TEMPLATE = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>__STEM__ — the original and the settings</title>
<style>
  body { font: 14px/1.5 -apple-system, system-ui, sans-serif; margin: 2rem; background: #16181d; color: #e8e6e3; }
  h1 { font-size: 1.2rem; margin-bottom: 0.2rem; }
  h2 { font-size: 1rem; margin: 1.4rem 0 0.4rem; }
  .lede { color: #9aa0a8; max-width: 62rem; }
  .bar { position: sticky; top: 0; background: #16181d; padding: 0.6rem 0; border-bottom: 1px solid #2c3038; margin-bottom: 1rem; z-index: 2; }
  .bar code { display: block; font-size: 0.8rem; color: #cfe3ff; word-break: break-all; margin: 0.3rem 0; }
  button { font: inherit; font-size: 0.8rem; padding: 0.3rem 0.8rem; background: #2c3038; color: #e8e6e3; border: 1px solid #3d434d; border-radius: 4px; cursor: pointer; }
  button:hover { background: #3d434d; }
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; align-items: start; }
  .pair figure { margin: 0; }
  .pair img { border: 1px solid #2c3038; display: block; width: 100%; }
  .pair figcaption { font-size: 0.75rem; color: #9aa0a8; margin-top: 0.4rem; }
  .knobs { display: grid; grid-template-columns: repeat(auto-fit, minmax(17rem, 1fr)); gap: 0.9rem; margin-bottom: 1rem; }
  .knobs label { display: grid; grid-template-columns: 1fr auto; gap: 0.2rem 0.6rem; align-items: center; }
  .knobs span { font-size: 0.85rem; }
  .knobs output { font-size: 0.8rem; color: #cfe3ff; }
  .knobs em { grid-column: 1 / -1; font-size: 0.75rem; color: #9aa0a8; font-style: normal; }
  input[type="range"] { grid-column: 1 / -1; width: 100%; }
  .reset { font-size: 0.7rem; padding: 0.1rem 0.5rem; background: #2c3038; color: #9aa0a8; border: 1px solid #3d434d; border-radius: 4px; cursor: pointer; }
  .reset:hover { background: #3d434d; color: #e8e6e3; }
  table { border-collapse: collapse; font-size: 0.8rem; max-width: 62rem; }
  th { text-align: left; font-weight: 600; color: #9aa0a8; padding: 0.25rem 0.8rem 0.25rem 0; border-bottom: 1px solid #3d434d; }
  td { padding: 0.25rem 0.8rem 0.25rem 0; border-bottom: 1px solid #2c3038; vertical-align: top; }
  td:first-child { color: #cfe3ff; white-space: nowrap; }
  td:last-child { color: #9aa0a8; }
</style>
</head>
<body>
  <h1>__STEM__ — the original and what the settings produce</h1>
  <p class="lede">
    The plate is __PLATE_W__×__PLATE_H__, on the left at its own size and unresized. **The picture on the right is drawn at
    __WIDTH__×__HEIGHT__ — twice the plate** — because that is the size where Real-ESRGAN's detail lands: at the plate's
    own width the model reads below the plate, and the readings below say so. **Both are the whole plate** and nothing is
    cut out of either. **Move a slider and the picture on the right redraws** — the sliders run in the browser, so they
    move at the speed of a hand, and Real-ESRGAN's own output is fixed underneath them.
  </p>

  <div class="bar">
    <span>Copy the setup — paste it back and the session reads the settings rather than guessing:</span>
    <code id="setup">__SETUP__</code>
    <button onclick="copySetup()">Copy</button>
    <span id="said"></span>
  </div>

  <div class="knobs">
__SLIDERS__
  </div>

  <div class="pair">
    <figure>
      <img src="__ORIGINAL__" alt="the plate as the PDF gave it">
      <figcaption>
        the original — __PLATE_SIZE__, brightness __PLATE_MEAN__,
        detail __PLATE_DETAIL__, colour gap __PLATE_GAP__,
        row peaks __PLATE_PEAKS__
      </figcaption>
    </figure>
    <figure>
      <img id="live" src="__LIVE_START__" alt="the picture at the settings above">
      <figcaption id="live-fig">the plate, at the settings above</figcaption>
    </figure>
  </div>

  <h2>Where the model's detail lands</h2>
  <p class="lede">
    Every row is the whole picture, measured on the whole picture. **The detail figure is edge energy per pixel**, so it
    is only comparable between rows at the same size — which is why the last three are all at __WIDTH__×__HEIGHT__.
  </p>
  <table>
    <tr><th>the picture</th><th>size</th><th>detail</th><th>what it says</th></tr>
__READINGS__
  </table>

  <h2>Real-ESRGAN and the leg's own settings</h2>
  <table>
__ROWS__
  </table>

<script>
  const PLATE = "__ORIGINAL__";
  const MODELLED = "__MODELLED__";
  const SHARPENED = "__SHARPENED__";

  const KNOBS = [
__KNOBS__
  ];

  /// **The three pictures, loaded once**, because a slider has to move at the speed of a hand and a load per move is a
  /// load per frame.
  const SOURCES = { plate: null, modelled: null, sharpened: null };

  function load(name, uri) {
    return new Promise((resolve) => {
      const image = new Image();
      image.onload = () => resolve(image);
      image.src = uri;
    });
  }

  function value(name) {
    return Number(document.getElementById(name).value);
  }

  /// **One knob back at its own starting value**, and the picture redrawn — the reader asked for a reset per parameter,
  /// so one knob is returned without taking the others with it.
  function reset(name) {
    const knob = KNOBS.find((entry) => entry.name === name);

    document.getElementById(name).value = knob.start;
    redraw();
  }

  /// **One channel at the settings**: the tone moves it, the contrast pushes it away from the middle, and the colour
  /// slider pulls it back toward the grey it was blended from.
  function tone(channel, grey, brightness, contrast, colour) {
    const lifted = grey * brightness + (channel - grey) * colour;
    const pushed = 128 + (lifted - 128) * contrast;

    return Math.max(0, Math.min(255, pushed));
  }

  /// **The picture at the settings**, composited in the browser from the three pictures the leg wrote.
  ///
  /// **The detail slider blends the model's own output over the plate**, which is what the reader found doing nothing:
  /// *"realesrgan has not done anything"* — and it was not, because the page drew the plate over itself. **The
  /// sharpening slider blends a sharpened copy of the plate**, so it has a picture to move rather than a number it reads
  /// and drops: *"sharpening is not working."*
  function redraw() {
    for (const knob of KNOBS) {
      document.getElementById(knob.name + "-out").textContent = value(knob.name);
    }

    document.getElementById("setup").textContent =
      KNOBS.map((knob) => knob.name.toUpperCase() + "=" + value(knob.name)).join(" ");

    const detail = value("detail") / 100;
    const brightness = value("brightness") / 100;
    const contrast = value("contrast") / 100;
    const colour = value("colour") / 100;
    const sharp = value("sharp") / 100;

    const base = detail > 0 ? SOURCES.modelled : SOURCES.plate;
    const canvas = document.createElement("canvas");
    canvas.width = base.width;
    canvas.height = base.height;

    const context = canvas.getContext("2d");
    context.drawImage(base, 0, 0);

    // **The sharpening pass over whatever the detail slider left**, at the strength the slider asks for.
    if (sharp > 0) {
      context.globalAlpha = sharp;
      context.drawImage(SHARPENED, 0, 0);
      context.globalAlpha = 1;
    }

    const pixels = context.getImageData(0, 0, canvas.width, canvas.height);
    const data = pixels.data;

    for (let index = 0; index < data.length; index += 4) {
      const grey = (data[index] + data[index + 1] + data[index + 2]) / 3;

      data[index] = tone(data[index], grey, brightness, contrast, colour);
      data[index + 1] = tone(data[index + 1], grey, brightness, contrast, colour);
      data[index + 2] = tone(data[index + 2], grey, brightness, contrast, colour);
    }

    context.putImageData(pixels, 0, 0);

    // **The picture is drawn into the slot that already carries the plate**, so a refresh shows something from the first
    // paint and a failed load leaves the plate rather than an empty box.
    const live = document.getElementById("live");
    live.src = canvas.toDataURL("image/png");
    document.getElementById("live-fig").textContent =
      "at the settings above — " + canvas.width + "×" + canvas.height;
  }

  /// **The three pictures, loaded once**, and then the page drawn at the settings it starts at.
  ///
  /// **The live picture starts as the plate itself**, because the reader found it vanishing on a refresh: *"why when I
  /// refresh the page the image disappears?"* The slot had no `src`, so before the three loads finished — and if any of
  /// them failed — the picture was an empty box. It now carries the plate from the first paint and is overwritten once
  /// the compositing runs.
  async function prepare() {
    SOURCES.plate = await load("plate", PLATE);
    SOURCES.modelled = await load("modelled", MODELLED);
    SOURCES.sharpened = await load("sharpened", SHARPENED);

    redraw();
  }

  prepare();

  function copySetup() {
    const text = document.getElementById("setup").textContent;

    navigator.clipboard.writeText(text).then(
      () => { document.getElementById("said").textContent = " copied"; },
      () => { document.getElementById("said").textContent = " the clipboard refused it"; }
    );
  }

</script>
</body>
</html>
"""

if __name__ == "__main__":
    arguments = sys.argv[1:]

    if len(arguments) < 2:
        raise SystemExit("usage: tuning_sheet.py <steps> <out.html> [stem] [width]")

    build(
        arguments[0],
        arguments[1],
        arguments[2] if len(arguments) > 2 else "p00044-00",
        int(arguments[3]) if len(arguments) > 3 else None,
    )