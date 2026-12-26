# Third-party assets in the frontend

`frontend/node_modules/` is gitignored, so a clone has neither the code nor its licences.
The assets whose licence has to travel with the repo are listed here — the same reason
`static/fonts/OFL.txt` ships.

## Iconoven — MIT

- **Collection:** `iconoven`, 18 236 icons, by **Appic Marketing** (<https://iconoven.com/icons>).
- **Licence:** MIT. The pack's own `LICENSE.md` reads only *"Icon set license: MIT"* and names no
  copyright holder, so that notice is reproduced here rather than assumed.
- **Used for:** the thirteen glyphs of the mode × length figure (`src/lib/pairmarks.js`) and the
  `@iconify/svelte` offline renderer that draws them. Thirteen are imported per icon from
  `@iconify-icons/iconoven/*`, so the bundle carries those glyphs and not the collection.
- **Chosen 2026-12-12** (task 00173) over **Coolicons** (MIT, 28 770 icons, Kryston Schwarze) and
  **Solar** (CC BY 4.0, 10 152 icons). Solar was dropped on licence: CC BY obliges attribution at
  every render, and the reader asked for icons that are free to use.

## KaTeX — MIT

- **Collection:** `katex` 0.19.1, by **the KaTeX authors**.
- **Licence:** MIT (the package's own `LICENSE`).
- **Used for:** rendering the `$…$` / `$$…$$` TeX source stored in chunks and
  answers as typeset equations (`src/lib/math.js`, task 00299), together with
  its stylesheet and the font faces that stylesheet references.
- **Chosen 2026-12-17** (task 00299) over **MathJax** on measurement over the
  format study's four equations and a non-Latin case: ~0.09 ms per render
  against ~0.5 ms, a 273 KB bundle (77 KB gzip) against multi-MB components,
  and a synchronous `renderToString` — the shape the streaming block renderer
  (`src/lib/markdownBlocks.js`) already is, where MathJax typesetting is an
  asynchronous DOM pass.

## Base16 — MIT

- **Collection:** the Base16 scheme set, by **Chris Kempson** and the scheme authors named in each file
  (<https://github.com/chriskempson/base16>). The schemes were fetched as `base16-shell`'s scripts —
  `https://raw.githubusercontent.com/chriskempson/base16-shell/master/scripts/base16-<name>.sh` — which carry
  `color00`–`color21` plus a per-scheme author line.
- **Licence:** MIT, per scheme; each script names its own author, and the seven used here are attributed in
  `src/lib/themes.js`'s comment and in `src/themes.css`'s task-00182 header.
- **Used for:** seven palettes added by task 00182 — `tomorrowNight`, `espresso`, `material`, `rebecca`,
  `horizonDark`, `blackMetal`, `twilight` — each mapped from the scheme's own tokens by the formula in
  `src/themes.css` (page = `base00`; the panel surfaces are fixed fractions of the way from the page to the body
  text). The downloaded scripts are **not** shipped: only the derived colour tokens are, in `src/themes.css`.
- **Chosen 2026-12-12** (task 00182) because Base16 orders its tokens by luminance, so `base00` is the page and
  `base05` the body text and a palette becomes a **mapping** rather than a hand-mixed colour.
- **Downloaded and scored, not shipped** (24 scheme files parsed): `pico` fails AA on its own foreground
  (**2.96** on black); `greenscreen` is monochrome green, so every accent is the same hue; `apathy`'s best
  accent reads **5.09** with a muted text at **4.44**; `3024`, `horizon-dark`-class and `oceanicnext`/`flat`
  were dropped as more of what the catalogue already carried (warm/cool/low-irradiance), keeping the seven
  above for the gaps — a neutral grey, a warm charcoal, two cool surfaces, a deep navy, a pure black, and the
  dimmest of the lot.

## Llama Sans / Llama Mono — SIL OFL 1.1

- Copied from `llama.cpp/ui/lib/ui/src/lib/assets/fonts/`; the licence text ships as
  `static/fonts/OFL.txt`.