# Paper-clip sounds — the set, numbered and archived

Task **00190**. A testable, numbered set of attach sounds for a study note, kept in the repo so a choice made now
can be named later.

## Where they live, and why

The set lives in the **frontend's `public/` directory** (`ui/frontend/public/sounds/`), which Vite copies into
the build output on every build, and the relay serves `ui/static/` as a directory (`ui/src/main.rs` →
`.fallback_service(ServeDir::new("static"))`) — so a sound placed here is served with **no second copy** and,
unlike a file written straight into `ui/static/`, it **survives the build**. That is the correction: `ui/static/`
*is* the build output and `emptyOutDir` empties it, so a file parked there is erased by the next `npm run build`.
The set is **derived, not source** in one respect only: the `.wav` files are regenerable from the script, and
`manifest.json` and `index.html` are written by it. The script is the source.

| | |
|---|---|
| the generator | `_python_scripts/sounds/make_clip_sounds.py` |
| the files | `clip-01.wav` … `clip-08.wav`, mono 16-bit PCM at 44 100 Hz |
| the record | `manifest.json` — number, kind, route, length in ms, the bound it was measured against, sample count, byte size |
| the test page | `index.html` — one button per sound, each numbered, each showing its length and kind |

Regenerate the whole set:

```bash
portable_tools/venv_data_cruncher/bin/python -I _python_scripts/sounds/make_clip_sounds.py --out ui/frontend/public/sounds
```

`--dry-run` prints the table without writing; `--only clip-02,clip-07` regenerates named numbers. The seed is
`20261212`, so a rerun produces the same bytes.

## The set

Every sound is **synthesised** — a few tens or hundreds of milliseconds of noise shaped by an envelope and two
one-pole filters. Nothing is downloaded, so **the set carries no licence**: there is nothing to attribute, which
is why `ui/frontend/LICENCES.md` has no entry for it. The route is recorded per sound in the manifest (`"route":
"synth"`) so a sampled replacement would be visible as a different route rather than a silent swap.

**The bounds are the task's own numbers, and every sound is measured against them** rather than aimed at: a tick
has to stay under **120 ms** (above that it stops reading as a click) and a bend under **600 ms**.

| # | kind | length | what it is |
|---|---|---|---|
| `clip-01` | tick | 26.0 ms | the plain tick — bright, very short, the shortest in the set |
| `clip-02` | tick | 48.0 ms | the metal tick — a resonant ring at 2 400 Hz under the noise |
| `clip-03` | tick | 96.0 ms | the double tick — a clip dropped, then settled; two bursts 34 ms apart |
| `clip-04` | tick | 62.0 ms | the wood tick — damped, low content, no ring |
| `clip-05` | tick | 34.0 ms | the soft tick — the gentlest, filtered down |
| `clip-06` | bend | 300.0 ms | the short bend — a page turned |
| `clip-07` | bend | 460.0 ms | the crinkle — paper moving in the hand, amplitude-modulated so it has grain |
| `clip-08` | bend | 580.0 ms | the long bend — a sheet unfolding; two swells with a pause between |

Total: **141 996 bytes** across eight files, against a set that could have been eight CC0 samples each carrying
its own attribution.

**Measured back, not written down.** `/tmp/dc_probe_sounds.mjs` → `/tmp/sounds2.json`: every file served by the
relay at **200 `audio/wav`**, and each one decoded through a real `AudioContext` and read back at **26.0 / 48.0 /
96.0 / 62.0 / 34.0 / 300.0 / 460.0 / 580.0 ms** — identical to the manifest, so the record is measured. Two facts
worth keeping: the decode runs at **48 000 Hz** because that is the `AudioContext`'s own rate, not the file's
44 100, and the decoded peaks land at **0.674 – 0.796** against the 0.7 the generator normalises to, which is what
resampling does to a peak-normalised buffer. The choice round-trips: picking `clip-04` writes
`localStorage.clipChoice`, shows it, and the radio is still checked after a reload.

## Choosing one

Open the page — from the relay at `http://127.0.0.1:8090/sounds/`, or straight off disk, since the table is
embedded and no `fetch` of a sibling file is needed. Each row plays on click and has a radio button; the choice is written to
`localStorage.clipChoice`, shown under the table, and read back on the next open.

**The chosen number is recorded here, below, so it survives the session** — `localStorage` is per browser, and the
reader asked for the set to be archivable so a choice can be made later:

> **Chosen:** _none yet — the reader has not picked one._

When a number is picked, write it in that line and note the date. Wiring it into the app is a separate change
(task 00190 step 8): the attach event is `takeNote` in `App.svelte`, the visual half is the paper-clip mark
(`components/StudyNotes.svelte`), and `docs/UI_Preferences.md` §2 decides whether the sound is a **signal** with a
rhythm of its own or a **transition** on the app's tokens.