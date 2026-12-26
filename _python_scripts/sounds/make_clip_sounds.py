#!/usr/bin/env python3
"""Task 00190 — the numbered paper-clip set, synthesised.

Every sound in the set is generated here, so the set carries **no licence**: nothing is downloaded, the numbers
are reproducible from one seed, and each sound's length is a measured figure written into `manifest.json` rather
than aimed at.

Two families, and the bound each one has to stay inside (task 00190):

* **ticks** — a paper clip dropping onto a desk. Fast attack, short decay, and **under 120 ms**: above that a tick
  stops reading as a click and starts reading as a gesture.
* **bends** — paper moving. A slow rise, lower content, and **under 600 ms**.

Usage:

    portable_tools/venv_data_cruncher/bin/python _python_scripts/sounds/make_clip_sounds.py \
        --out ui/frontend/public/sounds [--only clip-01,clip-02] [--dry-run]

`--out` is where the `.wav` files and `manifest.json` are written. Nothing is written on `--dry-run`.

**Write into the frontend's `public/` directory, not into `ui/static/`.** `ui/static/` *is* the build output and
Vite's `emptyOutDir` empties it, so a file parked there is erased by the next `npm run build` — which is what
happened to this set before it was moved. `public/` is copied into the output on every build, so the set survives
and the relay still serves it from `ui/static/sounds/` with no second copy.
"""

from __future__ import annotations

import argparse
import json
import math
import random
import struct
import wave
from pathlib import Path

RATE = 44_100
SEED = 20261212
PEAK = 0.7  # ≈ −3 dBFS: loud enough to sit under a click, quiet enough not to startle

TICK_BOUND_MS = 120
BEND_BOUND_MS = 600


# ---------- the small DSP ----------

def noise(n: int, rng: random.Random) -> list[float]:
    return [rng.uniform(-1.0, 1.0) for _ in range(n)]


def lowpass(xs: list[float], cutoff: float) -> list[float]:
    """One-pole low pass. `a` is the pole; higher cutoff → more of the signal passes."""
    a = 1.0 - math.exp(-2.0 * math.pi * cutoff / RATE)
    out: list[float] = []
    y = 0.0
    for x in xs:
        y += a * (x - y)
        out.append(y)
    return out


def highpass(xs: list[float], cutoff: float) -> list[float]:
    """One-pole high pass, the DC-free companion to `lowpass`."""
    a = math.exp(-2.0 * math.pi * cutoff / RATE)
    out: list[float] = []
    y = 0.0
    prev = 0.0
    for x in xs:
        y = a * (y + x - prev)
        prev = x
        out.append(y)
    return out


def attack_decay(n: int, attack_ms: float, decay_ms: float) -> list[float]:
    """Linear attack, exponential decay — the envelope a tick needs: it arrives, then it goes."""
    atk = max(1, int(attack_ms / 1000.0 * RATE))
    dec = max(1, int(decay_ms / 1000.0 * RATE))
    tau = dec / 4.0  # four time constants ≈ −35 dB, so the tail is inaudible before it ends
    env = []
    for i in range(n):
        if i < atk:
            env.append(i / atk)
        else:
            env.append(math.exp(-(i - atk) / tau))
    return env


def swell(n: int, rise: float, hold: float, fall: float) -> list[float]:
    """Slow rise, a short hold, a slow fall — the envelope a paper bend needs."""
    r = max(1, int(rise / 1000.0 * RATE))
    h = max(1, int(hold / 1000.0 * RATE))
    f = max(1, int(fall / 1000.0 * RATE))
    env = []
    for i in range(n):
        if i < r:
            env.append(0.5 - 0.5 * math.cos(math.pi * i / r))  # eased, so no click at the start
        elif i < r + h:
            env.append(1.0)
        else:
            k = min(1.0, (i - r - h) / f)
            env.append(0.5 + 0.5 * math.cos(math.pi * k))
    return env


def crinkle_mod(n: int, rng: random.Random, rate_hz: float, depth: float) -> list[float]:
    """A slow random amplitude modulation — paper has no single grain, so a bend is many small touches."""
    step = max(1, int(RATE / rate_hz))
    targets: list[float] = []
    value = 1.0
    for i in range(0, n, step):
        value = max(1.0 - depth, min(1.0, value + rng.uniform(-depth, depth)))
        targets.append(value)
    out = []
    for i in range(n):
        idx = min(len(targets) - 1, i // step)
        out.append(targets[idx])
    return out


def normalise(xs: list[float], peak: float) -> list[float]:
    top = max((abs(x) for x in xs), default=0.0) or 1.0
    scale = peak / top
    return [x * scale for x in xs]


def to_pcm16(xs: list[float]) -> bytes:
    out = bytearray()
    for x in xs:
        v = int(round(max(-1.0, min(1.0, x)) * 32767))
        out += struct.pack('<h', v)
    return out


# ---------- the set ----------

def tick(number: int, length_ms: float, attack_ms: float, decay_ms: float,
         hp: float, lp: float, tone: float | None, rng: random.Random) -> dict:
    """A click: noise through a band, with an optional short resonant tone under it."""
    n = int(length_ms / 1000.0 * RATE)
    xs = highpass(noise(n, rng), hp)
    xs = lowpass(xs, lp)
    env = attack_decay(n, attack_ms, decay_ms)
    if tone:
        for i in range(n):
            t = i / RATE
            xs[i] += 0.35 * math.sin(2.0 * math.pi * tone * t) * env[i]
    xs = [x * e for x, e in zip(xs, env)]
    return {"number": number, "kind": "tick", "samples": normalise(xs, PEAK)}


def bend(number: int, length_ms: float, rise: float, hold: float, fall: float,
         lp: float, mod: float, rng: random.Random) -> dict:
    """A gesture: low-passed noise under a slow envelope, modulated so it crackles."""
    n = int(length_ms / 1000.0 * RATE)
    xs = lowpass(noise(n, rng), lp)
    env = swell(n, rise, hold, fall)
    if mod:
        m = crinkle_mod(n, rng, mod, 0.55)
        xs = [x * e * mm for x, e, mm in zip(xs, env, m)]
    else:
        xs = [x * e for x, e in zip(xs, env)]
    return {"number": number, "kind": "bend", "samples": normalise(xs, PEAK)}


# The set is a table, so a revision adds a row instead of editing a loop — the numbers stay stable across
# revisions, which is what lets a later choice be named (task 00190, step 2).
def build_set() -> list[dict]:
    rng = random.Random(SEED)
    return [
        # clip-01 — the plain tick: bright, very short, the shortest in the set.
        tick(1, 26, 1.5, 20, 1800, 9000, None, rng),
        # clip-02 — the metal tick: a resonant ring under the noise, so it reads as steel on glass.
        tick(2, 48, 2.0, 40, 2200, 7000, 2400, rng),
        # clip-03 — the double tick: a clip dropped, then settled. Two bursts, one envelope each.
        {
            "number": 3,
            "kind": "tick",
            "samples": _double_tick(rng),
        },
        # clip-04 — the wood tick: damped, low content, no ring. Reads as a clip on a wooden desk.
        tick(4, 62, 2.5, 50, 600, 4200, 900, rng),
        # clip-05 — the soft tick: the gentlest, filtered down and short.
        tick(5, 34, 3.0, 26, 1200, 5200, None, rng),
        # clip-06 — the short bend: a page turned. Under the tick bound's cousin, well under 600 ms.
        bend(6, 300, 60, 120, 120, 2600, 90, rng),
        # clip-07 — the crinkle: paper moving in the hand, modulated so it has grain.
        bend(7, 460, 110, 180, 170, 3200, 140, rng),
        # clip-08 — the long bend: a sheet unfolding, two swells.
        {
            "number": 8,
            "kind": "bend",
            "samples": _long_bend(rng),
        },
    ]


def _double_tick(rng: random.Random) -> list[float]:
    """Two bursts 34 ms apart, each on its own envelope, in one buffer."""
    total = int(96 / 1000.0 * RATE)
    xs = [0.0] * total
    for offset, gain in ((0, 1.0), (int(0.034 * RATE), 0.55)):
        n = int(40 / 1000.0 * RATE)
        burst = lowpass(highpass(noise(n, rng), 2000), 8000)
        env = attack_decay(n, 1.5, 30)
        for i, (x, e) in enumerate(zip(burst, env)):
            j = offset + i
            if j < total:
                xs[j] += gain * x * e
    return normalise(xs, PEAK)


def _long_bend(rng: random.Random) -> list[float]:
    """Two swells in one buffer — a rise, a pause, a second rise — the longest in the set."""
    total = int(580 / 1000.0 * RATE)
    xs = lowpass(noise(total, rng), 2200)
    env1 = swell(total, 140, 90, 110)
    shifted = [0.0] * total
    start = int(0.30 * RATE)
    env2 = swell(total - start, 120, 70, 120)
    for i, e in enumerate(env2):
        shifted[start + i] = e
    m = crinkle_mod(total, rng, 110, 0.5)
    return normalise([x * (max(a, b) * c) for x, a, b, c in zip(xs, env1, shifted, m)], PEAK)



# ---------- the test page ----------
# One file, no framework, no build step: the reader asked for a single web page they can test from. The table is
# **embedded** rather than fetched, so the page also works opened straight off disk (`file://`), where a fetch of
# a sibling JSON file is blocked.

PAGE = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Paper-clip sounds — task 00190</title>
<style>
  :root { color-scheme: light dark; --line: rgba(128,128,128,.35); }
  body { font: 14px/1.5 ui-sans-serif, system-ui, -apple-system, sans-serif; margin: 0; padding: 24px; }
  h1 { font-size: 16px; margin: 0 0 4px; }
  p.note { color: #888; font-size: 12px; margin: 0 0 18px; max-width: 62ch; }
  table { border-collapse: collapse; width: 100%; max-width: 720px; }
  th, td { text-align: left; padding: 8px 10px; border-bottom: 1px solid var(--line); font-size: 13px; }
  th { font-weight: 600; font-size: 11px; text-transform: uppercase; letter-spacing: .04em; color: #888; }
  td.num { font-variant-numeric: tabular-nums; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
  button { font: inherit; font-size: 13px; padding: 5px 12px; border: 1px solid var(--line);
           border-radius: 8px; background: transparent; color: inherit; cursor: pointer; }
  button:hover { background: rgba(128,128,128,.14); }
  button[data-playing="1"] { border-color: currentColor; }
  .foot { margin-top: 18px; font-size: 12px; color: #888; max-width: 62ch; }
  .foot code { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
</style>
</head>
<body>
<h1>Paper-clip sounds</h1>
<p class="note">Every sound is synthesised in <code>_python_scripts/sounds/make_clip_sounds.py</code>, so none carries a
licence and the numbers reproduce from one seed. Ticks are bounded at __TICK__ ms, bends at __BEND__ ms.</p>
<table>
  <thead><tr><th>#</th><th>Sound</th><th>Kind</th><th>Length</th><th>Play</th><th>Choose</th></tr></thead>
  <tbody>
__ROWS__
  </tbody>
</table>
<p class="foot">The choice is written to <code>localStorage.clipChoice</code> in this page and read back on the
next open; it is recorded in <code>ui/static/sounds/README.md</code> so it survives the session. Play uses one
shared <code>AudioContext</code>, decoded once per file.<br>
Chosen: <strong id="chosen">none yet</strong></p>
<script>
const SOUNDS = __DATA__;
const cache = new Map();
let ctx = null;

function audio() {
  if (!ctx) ctx = new (window.AudioContext || window.webkitAudioContext)();
  if (ctx.state === 'suspended') ctx.resume();
  return ctx;
}

async function play(name, btn) {
  const ac = audio();
  let buf = cache.get(name);
  if (!buf) {
    const res = await fetch(name);
    buf = await ac.decodeAudioData(await res.arrayBuffer());
    cache.set(name, buf);
  }
  const src = ac.createBufferSource();
  src.buffer = buf;
  src.connect(ac.destination);
  src.start();
  btn.dataset.playing = '1';
  src.onended = () => { delete btn.dataset.playing; };
}

function choose(name) {
  localStorage.clipChoice = name;
  document.querySelector('#chosen').textContent = name;
  for (const r of document.querySelectorAll('input[type=radio]')) r.checked = r.value === name;
}

for (const s of SOUNDS) {
  const btn = document.querySelector(`[data-play="${s.number}"]`);
  btn.addEventListener('click', () => play(s.file, btn));
  const radio = document.querySelector(`input[value="${s.number}"]`);
  radio.addEventListener('change', () => choose(s.number));
  play;
}

const saved = localStorage.clipChoice;
if (saved) choose(saved);
</script>
</body>
</html>
"""

ROW = """    <tr>
      <td class="num">{number}</td>
      <td>{kind}</td>
      <td class="num">{length} ms</td>
      <td><button type="button" data-play="{number}">Play</button></td>
      <td><label><input type="radio" name="choice" value="{number}"> take this one</label></td>
    </tr>
"""


def write_page(out: Path, manifest: dict) -> Path:
    rows = '\n'.join(
        ROW.format(number=s['number'], kind=s['kind'], length=s['lengthMs']) for s in manifest['sounds']
    )
    data = json.dumps(
        [{'number': s['number'], 'file': s['file'], 'kind': s['kind'], 'lengthMs': s['lengthMs']} for s in manifest['sounds']]
    )
    html = (PAGE
            .replace('__ROWS__', rows)
            .replace('__DATA__', data)
            .replace('__TICK__', str(manifest['tickBoundMs']))
            .replace('__BEND__', str(manifest['bendBoundMs'])))
    path = out / 'index.html'
    path.write_text(html)
    return path


# ---------- writing ----------

def write_wav(path: Path, samples: list[float]) -> float:
    with wave.open(str(path), 'wb') as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(to_pcm16(samples))
    return len(samples) / RATE * 1000.0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--out', required=True, type=Path)
    ap.add_argument('--only', default='', help='comma-separated numbers, e.g. clip-01,clip-04')
    ap.add_argument('--dry-run', action='store_true')
    args = ap.parse_args()

    only = {int(x.split('-')[1]) for x in args.only.split(',') if x.strip()} or None
    set_ = build_set()

    manifest = {'rate': RATE, 'channels': 1, 'sampleWidth': 2, 'seed': SEED,
                'tickBoundMs': TICK_BOUND_MS, 'bendBoundMs': BEND_BOUND_MS, 'sounds': []}
    problems = []

    for s in set_:
        if only and s['number'] not in only:
            continue
        name = f"clip-{s['number']:02d}"
        ms = len(s['samples']) / RATE * 1000.0
        bound = TICK_BOUND_MS if s['kind'] == 'tick' else BEND_BOUND_MS
        if ms > bound:
            problems.append(f'{name}: {ms:.1f} ms is over the {bound} ms bound')
        row = {
            'number': name,
            'kind': s['kind'],
            'route': 'synth',
            'file': f'{name}.wav',
            'lengthMs': round(ms, 1),
            'boundMs': bound,
            'samples': len(s['samples']),
        }
        if not args.dry_run:
            args.out.mkdir(parents=True, exist_ok=True)
            write_wav(args.out / row['file'], s['samples'])
            row['bytes'] = (args.out / row['file']).stat().st_size
            row['lengthMs'] = round(write_length(args.out / row['file']), 1)
        manifest['sounds'].append(row)

    if not args.dry_run:
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / 'manifest.json').write_text(json.dumps(manifest, indent=1) + '\n')
        page = write_page(args.out, manifest)
        print('page:', page)

    print(json.dumps({'out': str(args.out), 'dryRun': args.dry_run, 'sounds': manifest['sounds'],
                      'problems': problems}, indent=1))
    return 1 if problems else 0


def write_length(path: Path) -> float:
    """Read the length back off the file that was written, so the record is measured, not computed."""
    with wave.open(str(path), 'rb') as w:
        return w.getnframes() / w.getframerate() * 1000.0


if __name__ == '__main__':
    raise SystemExit(main())