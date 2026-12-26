# UI Preferences

Design decisions for the web UI (`ui/`) that **the code cannot state for itself**. `AGENTS.md` points here for
anything UI-related; read this before touching anything in `ui/`.

**What belongs here is a rule that is global across the look and feel** — a choice that several components obey
or that a new component inherits. **What does not belong here is one component's detail**: a paper clip's pixel
offset, a label's word ceiling, one card's row height. Those live in the component's own comment and in the task
record that landed them.

Every entry gives the **rule**, the **why**, and **where it is enforced** — file, token, or measurement. Numbers
in this file are measured figures, not taste (§14). The closing section, *Adding an entry*, carries the same grain
rule for whatever is appended next.

---

## 1. A tool opens a centred dialog over a blurred background

**Rule.** A control does not open a panel or a dropdown beside itself. It opens a **card in the middle of the
viewport** with the surroundings **blurred and dimmed** behind it. Escape and a backdrop click both cancel,
exactly as each other.

**Why.** Focus. The reader is mid-conversation; anything that pulls them to a corner breaks that reading.

**Where.** `components/Dialog.svelte` is the frame — `role="dialog"`, `aria-modal`, `aria-labelledby` on the
card's own `<h2>`, `tabindex="-1"`, a Tab trap, focus landing inside on open and returning to the trigger on
close (the trigger is *passed in*, because a programmatic `.click()` never moves focus). Consumers supply only
the card content and a `slotClass`. Cards are **compact** — no intro sentence, no line the controls already
carry.

**A card closes when there is nothing left in it to do** (reader, 2026-12-13: *"The Save in the settings dialog
box should close the dialog box. All dialog boxes should have similar behavior in general."*). The affirmative
action commits **and** closes: Save, Apply, and opening a book from the Library. The cards that stay are the ones
that still hold something — Search holds the results it was run for, Theme holds the palette still being
adjusted, Export holds the second format, which is still to do. A card whose contents are **actions** carries the
actions and one Cancel and no Apply: there is nothing pending to commit.

**The trap, twice.** `backdrop-filter` makes its element the **containing block for fixed-position
descendants**, and the cards are fixed. First time (task 00167): the panels carried the blur, the backdrop was
sized to the panel — 692 × 40 — and the card landed at `centredX: -283`; the blur moved to a `::before` layer.
Second time (task 00220): the same property came back on `.right-pair > *` and every card opened from the tool
rail centred **inside the bar** — *"weird and buggy"*. The panel keeps the blur because the blur is the look, so
the card moved: `Dialog.svelte` ports its backdrop to `document.body` through `lib/portal.js`, leaving a comment
node behind so Svelte's teardown still finds it. **Any surface that grows a filter must keep its modal children
out of it** — move the blur to a layer, or portal the card.

Measured for all six cards: `parent: BODY`, `centreX: 640` at 1280 × 900, `centreX: 210 / centreY: 400` at
420 × 800; after Escape `backdrops: 0`, `strayComments: 0`, `bodyChildren: 1`.

---

## 2. One motion signature, applied by family — not identically

**Rule.** The app has one motion fingerprint and every animated surface reads it. Similar forms behave
similarly; the same animation for everything would make a caret blink like a dialog.

**Why.** One signature is what makes it read as one app.

**Where.** Tokens in `styles/base.css`, named in JS by `lib/motion.js`: `--motion-ease` (the one curve,
`cubic-bezier(0.22, 1, 0.36, 1)`), `--motion-enter` **180 ms**, `--motion-exit` **140 ms** (leaving is faster
than arriving), `--motion-slide` **10 px**. Keyframes `appear`, `depart`, `fade-in` (no travel, for backdrops).

| family | behaviour |
|---|---|
| dialogs and modal cards | `appear` at `--motion-enter`; backdrop `fade-in` |
| pop-ins that belong to a conversation (thought bubbles, notes) | **slide** — they arrive from where the stream is |
| disappearing things (a cut message, a closed panel) | `depart` at `--motion-exit` |
| progress and travel | the curve, at a duration that suits the thing moving |
| **a journey the reader is taken on** (a scroll to a place they named) | **a pace, not the curve** — `--motion-scroll` (**900 ms**) spent as a *rate*, one window height of scroll per token, floored at `--motion-enter` and capped at twice it |
| signals (the streaming caret, anything that *says* something) | **their own rhythm** — they are not transitions |

**No new hard-coded duration or easing** — read a token; the only hard-coded timing left is the caret, and the
probe records it as such. `prefers-reduced-motion: reduce` (`styles/reduced-motion.css`, imported last) disables
every animation and transition on the signature, **listed by name** — a dropped animation must still settle at
its end state.

---

## 3. One panel family for every surface

**Rule.** Surfaces are the same family, not a set of styles. The top chrome, the Study Notes bar and the
Sidebar all carry **`--surface-glass` + `backdrop-filter: blur(var(--blur))` + `1px solid var(--edge-rest)` +
`--radius-lg` + `--shadow-surface`**, with `--edge-inset` (**10 px**) of air around them. The chat window carries
**no frame at all** — no background, border, shadow or radius: the square governs the geometry and a box around
it was clutter without organisation.

**Why.** The reader asked for the bar to blend with the rest of the design; a raised band with a hairline was the
one thing in the layout no other surface shared.

**Where.** `.chrome` (`styles/layout.css`, blur on a `::before` so §1's trap does not return) and
`.right-pair > *`. Air is one token, so a new panel lands on the same line as the ones beside it.

**The tab strip is part of the same rule.** The strip carries one hairline across the width of the column at the
content column's **24 px** inset; the selected tab **lands on that line with square feet** and no border of its own
crossing it; the idle tab **paints nothing** — the outline is drawn on the selected tab only, never on both; and
the selected tab takes **the window's own surface** (`--surface-page`), so the tab and the conversation below it are
one surface and the selection is where they meet. **No coloured line anywhere in the strip.** Detail:
`styles/tabs.css`, `components/TabBar.svelte`.

**A surface's descendants do not have to stay inside it — the scroller holds the air** (task `00224`, reader: *"paper
clip bigger and bleeding outward"*). A mark that hangs over a card's edge is a descendant that leaves the card, and
the box that paints it is the **scroll container**, not the card. So the air is taken out of the scroller's own
padding and is **one token shared** by that padding and by the mark's offset (`--note-clip-bleed`, **12 px**), which
puts the mark inside the scroll box instead of turning the list into horizontal scroll. The mark is bigger than the
space it used: **14 → 24 px**, and it shrinks the glyph's own box rather than reserving one, so it no longer sits
**28 px inside** the card's edge but **11 px past** it. Measured in the merged tree at 1280 × 900 and 420 × 800:
`scrollWidth == clientWidth` (**319 / 319**, **222 / 222**), `docOverflow: false`, the × corner unchanged at
**20 × 20** with `tabIndex: 0` and the hit-test returning it, and the mark a **decorative state** — `transition-duration: 0s`, no hover rule — while the control beside it keeps its affordance. Contrast over all **24** palettes: **4.62 – 9.46** against the card (dimmest `light`) and **3.44 – 7.06** against the bar (dimmest `espresso`), `belowAA: []` on both. The price is recorded with it: the air is in the scroller, so **every** note card pays it and a plain card measures **12 px narrower** (279.3 → 267.3).

**The chrome's bottom edge is open, and its two lower corners are square** (task `00229`, reader:
*"no rounded corner at the bottom right and left … no grey border at the bottom"* — measured, amended
under §14's rule). `.chrome` is `border-radius: var(--radius-lg) var(--radius-lg) 0 0` with
`border-bottom: none`: the panel meets the content below it on an edge rather than in a box. The glass layer
follows it for free — `.chrome::before` carries `border-radius: inherit`, so the fill squares with the outline in
**one declaration** and there is no second number to keep in step. `corner.json` measures the computed radius as
`["10px","10px","0px","0px"]` and `glassRadius` the same; counting the corner pixels instead of reading the
computed value, the top pair is **20 of 144** page-colour (an arc) and the bottom pair **0 of 144**. The panel's
bottom edge is **47 → 46 px** at 1280 × 900 and at 420 × 800, one pixel under the 37 px it was.

**A square lower corner is a rule about the tab, not about the strip.** Because the panel's bottom edge is open,
the tab's feet have to land on it exactly, so `.tab` is `border-radius: 14px 14px 0 0` and `border: 1px solid
transparent` — the transparent border keeps **both** states the same box (measured `.tab.active` and
`.tab:not(.active)`: **top 17, bottom 46**, **29 px** each, in every probe, split at 1280 × 900 and even at
420 × 800), while `--edge-rest` is drawn on the selected tab's top and sides only. `--edge-rest` was the palette's
own edge token and reads as a grey hairline on the light palettes, which is why the reader called it a *white*
border. The rule above it settles the fix: **the idle tab is not a surface, so it draws no hairline** — stop
drawing the token on it rather than recolour it, and leave the palette's edge alone for the panels that are.

**Task `00201`'s desk-line break is retired by this.** It painted `--surface-page` over the border row under the
selected tab, and with `border-bottom: none` there is no row to break — and had the band survived it would have
painted the page colour over the panel's **shadow** on the row below it, a lighter 1 px stripe under the tab. So
`.tabbar-wrap::after`, `--tab-break-left/right`, the measuring `$effect` and the `wrap` binding all went; the
wrapper **element** stays, because it is the box the archive dropdown escapes into (task `00140`). `TabBar.svelte`
now carries no measured style.

---

## 4. The geometry is measured, and there are four layouts

**Rule.** The layout is `[checkmark column] [square chat window] [Study Notes] [Sidebar]`. The right region takes
**45%** of the window and splits **`5fr 3fr`** inside itself as a **grid**, both bars in the same chrome (§3). The
chat window is the **largest square the area allows** — `min(100%, 100cqh)` on a `container-type: size` parent,
`aspect-ratio: 1/1`, composer inside it, one box one width.

**Why.** Pinning one bar rules a golden cascade out: with the Sidebar fixed, `notes : sidebar = φ` and
`chat : pair = φ` need **1 649 px** against 1 280 available, so a sequence stands in for two ratios that cannot
both hold. And **the pair fraction is the lever, the ratio inside it is nearly inert** — φ, 5:3 and √2 land within
a few pixels of each other at the same fraction — so the number worth tuning is **45%** (the reader moved it
38.2% → 50% → 45% across three passes).

**Where.** `.right-pair` and the mode overrides in `styles/layout.css` / `styles/ui-mode.css`; the mode is a
`data-ui-mode` attribute on `.app`, chosen in the UI layout card and persisted in `localStorage`.

| mode | bars | `.main` | window | air |
|---|---|---|---|---|
| `split` (default) | **341 / 205** | 704 | **704 × 704** | 52 / 52 |
| `even` | **273 / 273** | 704 | **704 × 704** | 52 / 52 |
| `notesNarrow` | one bar at **205** | 1055 | **853 × 853** | 0 / 0 |
| `notesWide` | one bar at **273** | 987 | **853 × 853** | 0 / 0 |

All at 1280 × 900. Freeing width **does** grow the window — `.main` is width-bound in the split modes, which is
what task 00170 recorded. Below **760 px** the whole pair is an off-canvas drawer (§13). Narrowing a bar is not
free: measure that the lists still read at the new width.

**Why the two notes-hidden windows are 853 and not the 808 an earlier measurement recorded** (§14's rule: an
amendment re-measures). Those two modes are **height**-bound, and the vertical budget grew by 45 px: `.main-col`
carries `padding-top: var(--edge-inset)` (10) and the chrome is **37 px** tall, so `.main` is `900 − 47 = 853`.
The smaller figure was taken while the tab strip was still a row of its own under the bar; task `00179` folded the
strip into the chrome and the budget has not come back down since. The `.main` widths (704 / 1055 / 987) and the
split modes' **704 × 704** are unchanged, because those are width-bound.

**The scroll lane and the air are two different numbers** (task `00204`, reader: *"the scroll bar in the chat
window is too close to the body of the content … far right closer to the wall"*). `--scroll-w` is the **lane** the
slider is drawn in — **24 px**, the content column's own inset, the number the block tools already live in, with
the thumb's inset dropped on the wall side so it sits flush to the edge. It is **not** the lever that puts air
between the text and the slider: `.chat-column` is `margin: 0 auto` with a 780 px ceiling the split window never
reaches, so it fills the container and widening the lane moves text *and* band together — the gap stayed **24 px**
at `--scroll-w: 24`. **The air is the column's right padding**, `--tool-gutter * 2` (**48 px**): the first gutter
still carries the block tools, the second is the air. Measured: text right edge **668 → 632**, gap **24 → 48** at
1280 × 900 and at 420 × 800, **32 → 50** on an 808 px window; the reading column loses **36 px** (614 → 578) and
the text's centre swings from 9 px right of the window's centre to 9 px left. Headless Chromium paints **no**
scrollbar at all, so the thumb's paint is derived from the declared box, not read from pixels.

---

## 5. Reader data goes through the relay; client preferences do not

**Rule.** Anything the reader made — conversations, study notes — is written by the **Rust relay** to a file
under `ui/data/`, read on start. Anything the reader *chose about the app* — palette, darkness, mode,
sampling defaults — is a client preference in `localStorage`.

**Why.** Notes survive a browser cache and a reload; a layout preference does not need to, and putting it
through the relay would make a cosmetic choice a write.

**Where.** `ui/data/conversations.json`, `ui/data/study_notes.json`. A persisted note may carry an **anchor**,
not only text (§11). Delete is a real delete on the store with a keyboard path, not a UI-only hide. A file like
these is **derived-by-use**: say in `.gitignore` or the README whether it ships. **For these two the answer is
no** (task `00221`, recurring 00006): `ui/data/*.json` is gitignored and `ui/README.md` → *Local data* says the
relay recreates them empty on first save, so a fresh clone starts with no conversations or notes. This section
used to say they "ship with the app", which the ignore rule and the README both contradict.

**A note belongs to the conversation it was taken in** (task `00196`, reader: *"The study notes are not changing
across different tabs.. is there some linking problem?"*). `Note.conversation` is stored, defaulted from the
anchor's own conversation on write, and `GET /api/study-notes?conversation=<id>` answers
`{ conversation, notes, unattached }`; closing a conversation takes its notes with it (§11); a note with no
conversation is listed in a **labelled group** rather than mixed into someone else's. The bar **names the
conversation whose notes it shows** under its title, so a reader never has to guess whose reading a note came
from. The reason this is per conversation and not global-with-a-label: `takeNote` already wrote
`conversation` into the anchor, so every note named a conversation while the store kept one flat list — the bar
showing all of them made a note's *position* disagree with its *attachment*, and that disagreement is the
reader's "linking problem", in the data.

---

## 6. A figure comes from a pack

**Rule.** Icons come from an icon pack — **Iconoven** (MIT), one glyph per meaning, rendered by
`@iconify/svelte`'s offline component, keyed by the same ids `prompts.js` uses.

**Why.** One glyph per meaning, and no two hand-drawn versions of the same shape drifting apart.

**Where.** `import <name> from '@iconify-icons/iconoven/<name>'`. **The exception list is real and named**: the
five chrome/rail glyphs (search, library, settings, layout, theme) and the reasoning bulb are still hand-drawn
paths in components — 13 `<svg>` in 9 files. Replacing them is pending work, not a settled claim; anything new
takes a pack glyph.

**A figure has to read as the thing it stands for, at the size it is drawn** (task `00227`, reader: *"we need more
polished icons representing in a more professional way"*). The pair figure is **one glyph per pair, keyed by the
mode** (`00198`, route A), so a replacement set needs **five** animals — one per mode, §17 — and the pack's own
coverage decides it. Measured on a sheet drawn for the task (`docs/figures/pair-candidates/`, every candidate at
128 / 64 / 30 px on the app's own `light` and `dark` palettes): the shipped `eagle` **reads as a garment** — at
128 px it is a T-shirt with sleeves, which is what `00173` recorded — while `falcon-perch`, in the same pack, the
same stroke and the same licence, reads as a bird at all three sizes. Every other set is **heavier**: relative
stroke ÷ grid is **0.0625** for Iconoven against **0.073** (iconaut) and **0.083** (coolicons, lucide, tabler,
IconPark outline), so "more polished" cannot mean heavier, and the glyphs stay in this pack. Inked area on the
24-unit grid, measured by `getBBox()`: `falcon-perch` **0.419** against `eagle` **0.578** — the replacement is the
*smaller* drawing, which is the price recorded with it. Re-measured across every pair after the swap:
`svgCount === 1`, `fixedColours: 0` (each shape against its own `<svg>`'s `color`, not against the string
`currentColor` — `00184`'s probe bug), drawn at **64 × 64**, a caption per pair, contrast **6.61 – 17.38** over
all **24** palettes with `belowAA: []`, dimmest `twilight`, `errors: []`.

---

## 7. A palette is derived, and every sweep reads the catalogue

**Rule.** Every palette is **derived from a published scheme's own tokens by formula**, never hand-mixed, and a
sweep takes its palette list **from the catalogue** (`src/lib/themes.js`), never from a literal array in the
probe.

**Why.** A hand-mixed palette drifts from the scheme it claims, and a literal array silently skips a palette the
catalogue has grown since.

**Where.** `styles/palette.css`, `themes.css` — **24 palettes**, each restating `--fg-default`, `--fg-muted`,
`--action-primary` and the surfaces. Probes read the ids from the source (the helper reads `id:` out of
`themes.js`). **Contrast is measured over all 24**, reported as `belowAA: []` with the dimmest pair named — the
wordmark measures **6.93 – 18.32** body and **5.02 – 16.56** accent, dimmest `zenburn`; the tool row and the
release number measure **4.48 – 8.78**, dimmest `espresso`. On `light` and `dark` the accent lands a hair from the
body, which is what those two monochrome palettes are.

---

## 8. One token per kind of text

**Rule.** A kind of text has one token, defined once, and every instance of that kind reads it.

- **A placeholder** is `--fg-hint` — `--fg-muted` taken down in weight, `color-mix(in srgb, var(--fg-muted) 85%,
  transparent)`. Never `--fg-muted`, and never a sentence about the reader: a hint names what the field is *for*.
- **A link in the app's own chrome** is `--fg-link` — `color-mix(in srgb, var(--action-primary) 30%,
  var(--fg-default))`, underlined, hover on `--action-primary-hover`, focus on `--line-focus`. It is the palette's
  own accent bent toward body text, not browser blue (reader: *"something in harmony with the theme"*).

- **A dimmed hint is graded, not graded out.** The dimming is **derived from `--fg-muted`, not hand-picked**, and
  its weight is **measured**: 60 / 70 / 78 / 85 / 90 / 100 % swept across the catalogue and composited through the
  field's own backdrop — 78 % put ten palettes under AA and dropped the light one to 3.22, 90 % barely dims at
  all. **85 %** is the measured middle: **3.68 – 5.90**, three palettes under 4.5, **none under the 3:1 floor**,
  which is where text stops looking washed out. A *static* hint line (`.panel-hint`, `.field-hint`) keeps
  `--fg-muted`: a label beside a control is content, a placeholder is not.
- **`::placeholder` cannot be read with `getComputedStyle` in Chromium.** Resolve the token on a probe element
  carrying the same `color` in the same subtree and composite it back-to-front; the computed value is
  `color(srgb … / α)`, not `rgba(…)`, so an `rgba`-only parser reads every ratio as empty.

**Where.** `styles/base.css`, the one place both tokens are defined; measured by the sweep scripts, which read the
palette list from the catalogue (§7).

---

## 9. A mark is on every information-bearing block

**Rule.** A checkmark sits on **every** information-bearing block, not once per message: one on the prompt, and
one on each markdown block in an answer — heading, paragraph, list, quote, table, code block, figure — in
document order. The mark is what a note or an anchor points at, so a block without one cannot be pointed at.

**Where.** The checkmark column (§4), and `lib/anchors.js` on the reading side.

---

## 10. Pipeline furniture leaves at the source

**Rule.** Text the pipeline writes for its own bookkeeping — `--- PAGE BREAK ---` above all — never reaches the
reader's screen **as text**, and the removal happens **once, where the text is assembled**, on every path that
serves it. The archive keeps it.

**Why.** Two paths that strip it independently is how one of them forgets.

**Where.** The assembly point, not the renderers — `strip_page_markers` in `ui/src/library.rs` for the served
book text, and the retrieval path in `crates/chat/` (`cross.rs` normalises it for the cross-document search).

---

## 11. Behaviour rules that reach across the app

- **An opened book prompts from the middle of the pane (task `00193`, superseding 00178).** A book
  opened from the Library becomes a new conversation **titled with the book** (the tab carries it,
  `titled: true` at creation), primed invisibly with the book's *content summaries* — the relay
  serves `summaries/summary.md` (`source: "summaries"`, chunk text only when an entry has no
  summaries) as a stored `system` message that `ChatPane` never renders but every reply sends.
  The pane shows its prompting state instead: the book's title over **"What would you like to ask
  about?"**, centred, arriving on §2's `appear`. No model call on open; the first send continues
  the same conversation and tab. Measured: a 24-chapter book's `summary.md` is 26,952 B against
  the 60,000 budget (chunk text would be ~133 KB, truncated mid-book); prompt lines measure
  `belowAA: []` over all 24 palettes (muted dimmest 4.62 on `light`, default dimmest 6.93 on
  `twilight`).
- **A cut turn takes its reasoning with it,** in the same request, and the bubbles leave on `depart` (§2). Deleting
  a response deletes its thought bubbles and its attached notes — nothing is left pointing at nothing.
- **A cut turn says how it ended** (task `00225`, reader: *"It did not complete the generation till the end and
  stopped early"*). The stream's own `finish_reason` is recorded on the message — `length` under a token cap, an
  abort is the reader's Stop — and one line under the answer names it: *"Cut off at the token limit — the answer is
  incomplete."* / *"Stopped by you — the answer is incomplete."*, each falling back to *"…before any answer
  arrived."* when nothing was answered. A `stop` or a `null` ending takes **no** line, because that is the model
  closing the turn, and the label is the one thing a reader cannot otherwise see.
  **A cap can bind entirely inside the reasoning phase**, so the empty answer is a real ending and not an empty
  one: measured on this model, caps of **120 / 250 / 400** tokens all returned **zero characters** of answer under
  `finish_reason: "length"`, and 460 returned 480 characters in one run and 117 in another. A flagged placeholder
  therefore survives the two places that pop an empty tail — `persist()` and the reload sweep — because popping it
  would take the line that says so with it. The line is **content, not metadata** (§8): `--fg-default` at 11.5 px,
  `role="status"`, under the prompt it qualifies. Measured: box **608 × 18.4**, one line, not clipped, below the
  prompt and inside the reading column, contrast **6.93 – 18.32** over all **24** palettes with `belowAA: []`
  (dimmest `twilight`, highest `dark`); at **420 × 800** on screen with `docOverflow: false`. The app was **not**
  the cause of the report: the reader's own prompt ends on `stop` three ways — raw through the relay (1 805
  tokens), with the app's system prompt (1 089 tokens, 2 751 characters) and live in the app (1 746 tokens,
  5 206 characters, 9 table rows, the last row on screen).
- **An attached note's source line is a control.** A `<button>` carrying the note's text as its `aria-label`,
  keyboard reachable, and it **un-pins** the scroll follower — landing the reader somewhere they named and then
  dragging them back to the newest content would undo the click. The click resolves against the tab strip into
  exactly three states: `reachable` (scroll), `foreign` (switch, then scroll), `missing` (say why, in the bar the
  click happened in) — the strip holds at most `ceiling` conversations, so an anchor whose conversation fell out
  cannot be scrolled to and reopening it would be a guess.
- **Throughput is Strata's arithmetic, term for term.** Generation tokens/s over the **decode** span with prompt
  reading excluded, and prompt reading as `(prompt − cached) / prompt_ms`, both labelled, unit **`tok/s`**; the
  live estimate starts at the **first token**, gated at 0.5 s. Source: `lib/throughput.js`, against Strata's
  `terminal/serve/server_parts/core.py` (the span arithmetic it mirrors).

---

## 12. The app is CRUNCHER

**Rule.** The web app's name is **CRUNCHER** — `<title>CRUNCHER</title>` in `ui/frontend/index.html`, the one
place a reader sees it. The wordmark `ui/logo2.svg` heads the **Jobs bar only**, as one component
(`components/BrandMark.svelte`), **centred** in a reserved band, in **two sizes** picked by the layout mode —
**24 px** on the compact bar (`split`, `notesNarrow`), **32 px** on the wider one (`even`, `notesWide`) — with the
release beside it, **out of the centring**.

**Why.** The reader: *"tied to the theme coloring to be homogenous with theme switching … preserve space for it
but it should be compact"*, then *"a bit larger on the right side bar … should not exist on the study notes … 2
sizes"*, then *"Center CRUNCHER to the middle"* and *"add a version number to it 0.1"*.

**Where.** `styles/brand.css` holds the two sizes, the colour binding (`--cruncher-foreground ← --fg-default`,
`--cruncher-accent ← --action-primary`) and the band; the component strips the art's document-wide `<style>` (the
page already has a `.main`, the chat column), its `id`-bearing `<title>`/`<desc>`, and moves the accessible name
onto the `<svg>`. The release is `MAJOR.MINOR` of **`VERSION`** at the repository root — the one source, with the
full number in the `title`; the manifests that carry it and the assertion are `docs/CHANGELOG.md` → *The version lives
in `VERSION`*.

**The numbers are shares, not taste.** 24 / 205 = **11.7 %** and 32 / 273 = **11.7 %**; the artwork follows the
same share, **116.7 px** in 185 px of usable width and **155.7 px** in 253 px. Reserved means reserved: the band
is taken out once, up front, the job card keeps its 160 px and the note list measures the **same 781 px** with and
without it. Centring the *pair* instead of the artwork left it 26 px off centre, which is why the release is
absolute-positioned at the band's right inset.

**The name reaches the build** (task `00230`). The app's name is not only the `<title>`: the Rust crate and the
binary it produces are **`cruncher`** (`ui/Cargo.toml`), the binary the run lines invoke is
`./target/debug/cruncher`, and the npm package is **`cruncher-ui`** (`ui/frontend/package.json`) — the frontend
of the same app, so the bare name stays with the whole product. **Provenance keeps the origin's name**: the
copied-from project is named in `ui/README.md` — the one place that records where the app came from. A name a
reader sees is one name; a name a reader never sees is history.

**Measured.** `cargo build --offline` → `target/debug/cruncher`; the startup banner is
`cruncher listening on http://0.0.0.0:<port>` — `PORT` overrides it, and the default is **8090**
(`ui/src/main.rs`, `main()`); `grep -rn 'llama-chat'` over the live tree → provenance lines only, no invocation.

---

## 13. The tools sit under the wordmark, and the drawer has a handle

**Rule.** The top chrome carries **one** icon — the magnifier, the one continuous action that changes what is on
screen. The other five (Library, Settings, UI layout, Theme, Export) form one row **under the wordmark** in the
Jobs bar, above the job card. Below **760 px**, where the pair is off-canvas, the pair has a **handle** at the
right end of the chrome and a **scrim** that closes it on any tap.

**Why.** The reader: *"the CRUNCHER … repeated in Jobs bar and study notes bar. Keep it only in Jobs bar … move
the icons in the top menu bar below the cruncher … with the exception of the magnifier."* Nothing about the
behaviour moved: same labels, same `aria-haspopup="dialog"`, same **30 × 28** targets, same `.menu-icon` chrome —
`styles/tool-rail.css` carries the placement and nothing else.

**The row is one row wherever the bar is wide enough.** Five targets at 30 px with 4 px of gap are **166 px** and
the compact bar has **185 px** usable, so it stays a single row at 1280 × 900 (`182.8 × 28`). Where the bar is
narrower the targets keep their size and the row **wraps** — the alternative was the measured **21.7 px** shrink
at 420 × 800, under the 24 px floor a pointer target wants.

**The drawer's breakpoint is one number.** `styles/reduced-motion.css` slides the pair off-canvas below 760 px;
the handle and the scrim switch on at the same 760 px and nowhere else (`styles/panel-toggle.css`), so there is no
width where the tools are unreachable and none where the handle offers a drawer that is already on screen. The
open pair covers the whole viewport, so the handle that opened it cannot be pressed again — that is what the
scrim is for. Opening a book takes the drawer with it.

**Measured.** 1280 × 900: top bar **1** icon, rail **5** in one row, `.side-col` order `brand-mark, tool-rail,
jobs-card, sidebar`, handle `display: none`. 420 × 800: handle on screen, the pair at `x: 0`, five tools at
**30 × 28** over two rows, all five cards `centreX: 210 / centreY: 400` inside the viewport, `docOverflow: false`,
`errors: []`.

---

## 14. Numbers in this file are measurements

**Rule.** Every figure here was measured on the live page, at a stated viewport, and the probe that produced it is
cited or reproducible. When a change contradicts an entry, either the change is wrong or the entry is amended in
the same commit — and an amendment that restates a figure re-measures it.

**Why.** Several entries were first written from arithmetic and were wrong: the window is width-bound, not
height-bound; centring a pair is not centring an artwork; a 433 px card ceiling would have shown an eleventh row
half-cut. Measurement is what caught each one.

---

## 15. The provider is a LiteLLM gateway the reader points the app at

**Rule.** The Settings dialog's endpoint field is editable, labelled as the
**LiteLLM gateway** address, and persists in `data/provider.json` beside the
conversations and study notes (§4's rule: it survives a restart, and the relay
re-reads it per request, so a save applies without restarting). A trailing
`/v1` is stripped once, because the relay appends `/v1/…`. A malformed address
is rejected with the endpoint field named, and the previous address stays in
force. The radar button beside the field is a **manual re-probe** (§9 pack
glyph, `sr-only` label): it applies the address in the field, re-runs the
three probes, and the status line reports what it *did* — `probed — N models
reported` — never a detection claim (00181: Save writes, it does not re-probe).

**Why.** The reader's own gateway is LiteLLM; before this the address lived
only in a startup environment variable and the dialog could not even name the
kind of service it pointed at. Route (b) (persisted file) was chosen over a
memory-only override (lost on restart) and browser `localStorage` (the relay's
own calls would keep using the environment's address and the two would
disagree) — §4's persistence rule already answered it.

**Where.** `ToolRail.svelte` (Settings dialog endpoint field, probe button,
hint), `ui/src/main.rs` (`PUT /api/config`, `load_provider_base` /
`current_base`, `normalize_provider_base`), `ui/data/provider.json`
(gitignored runtime data).

**Measured.** `PUT` with `http://127.0.0.1:4000/v1/` → stored
`http://127.0.0.1:4000`; `/api/models` then reached LiteLLM on :4000 (its 401
relayed, proving the switch). Bad scheme (no `http://`) → HTTP 400
`endpoint: address must start with http:// or https://`. The value survived a
relay restart. Dialog probe: bad address → status names the endpoint field and
the card stays open; `http://127.0.0.1:8080` → `probed — 1 model reported`.
420 × 800: dialog right edge 373 px, no horizontal overflow. `cd ui && cargo test --offline` passes the
normalisation cases (task `00235` put the count under CI: `.github/workflows/ci.yml` runs `cargo test --locked`
with `working-directory: ui`). `cargo fmt --check` is deliberately not among them — 41 diffs, every one in
`ui/src/main.rs` — recorded in the workflow itself.

---

## 16. The job board says what is happening, and the first job surfaces it

**Rule.** Two lines under the progress bars: a **status** that names the stage in the reader's words, and the
**queue** line that already sat there. A status is **a verb and an object** — no percentage (the bars carry that),
no file name (the row below carries it), no spinner words, and a count only where the count *is* the work
("Chunking 3 of 12"). **The first job of a batch surfaces the bar**, once, not per job.

**Why.** The reader (2026-12-12): *"trigger the jobs right side bar on any work that includes processing and that
job's bar should have a meaningful status ultra concise below the progress bar describing what is happening."*
The board used to print the file name and the pipeline's own stage string — machine output, and it repeated a file
the reader already sees. And a job the reader cannot see is a job they go looking for: above 760 px the card is on
screen and the call is inert, below it the pair is a drawer (§13) and the first job opens it.

**Where.** `lib/jobStages.js` is the translation and nothing else — the pipeline's stage strings in, a reader-facing
line out, an unlisted stage falling back to the pipeline's own `detail` and then to "Working". `MAX_CHARS` is
**derived, not chosen**: the job card is **182.8 px** wide with 16 px of padding a side and a 1 px outline, so
**148.8 px** is the room at the card's own 11 px, and at that face's **5.91 px per character** the ceiling is
`floor(148.8 / 5.91) = 25`. Every entry is then measured inside that box: the widest is **"Summarising the book"
at 120.2 px** (81 % of the ceiling) and the longest is **21 characters** — so the cap is a backstop the table never
reaches, and clipping happens on a word boundary before the text is rendered.

**The line is content, not metadata** (§8): `--fg-default` at weight 500, because the queue line above it is
already muted. It is a **live region** (`role="status"`, `aria-live="polite"`), so a stage change is announced
rather than silently redrawn, and it sits **below both bars**, measured against their bottom edges.

**Measured** on the live page with a job running: box **148.8 × 14** — the card's whole usable width, one line,
`scrollWidth <= clientWidth` — `belowBars: true`, `role="status"`, `aria-live="polite"`; contrast over all **24**
palettes **6.29 – 19.79**, `belowAA: []`, dimmest `twilight`. At **420 × 800** the first job put the pair at
`x: 0` (`pairOpen: true`) with the status on screen and `docOverflow: false`; `errors: []` throughout.

---

## 17. A mode names an outcome; a length names a size

**Rule.** The pair is **mode × length**, and every id sits on the axis its own label names: **five modes**
(`neutral`, `decisive`, `argumentative`, `paranoid`, `visual`) and **seven lengths** — four about how long the
answer is, three about how it is shaped (`00163`). A **medium is not an axis**: the visual entry names the outcome
and leaves the method to the model, and no entry on either axis names a drawing technology.

**Why.** The reader (2026-12-13): *"The Visual ascii and Visual HTML should be combined into a single option and
moved to 'Mode' rather than length. And in this prompt enhancer it will be written more simply to explain visually
not deciding which method the llm will choose … without identifying what methods there are."* A length axis
holding two media entries put a **how** next to a **how much**; the split the pair actually has is *what kind of
answer* and *how much of it*.

**Where.** `lib/prompts.js` holds both tables, the fallbacks and the migration — `migratePair()` resolves a stored
`chatLevel` of `ascii` or `html` to **Visual · Neutral** rather than letting it fall back to Neutral, so a reader's
choice survives the move. `lib/pairmarks.js` holds the five glyphs (§6: from the installed pack, nothing
hand-drawn) and **35** pair lines, one per pair. `components/ModeDialog.svelte` renders whatever the tables hold,
so the move cost it no markup.

**Measured.** **35** pairs over **five** glyphs, one `<svg>` per pair at **64 × 64**, caption `Visual · Neutral`;
the visual prompt names no medium (grepped for `ascii`, `html`, `diagram`, `page`, `code block`, `fenced`);
`errors: []` on the dev server and on the built bundle. The glyph's own measurements are in
`docs/figures/pair-candidates/visual-metrics.json`.

---

## 18. A card seeds itself when it opens; the opener owns the close

**Rule.** A control that opens a card passes the state it opens *from* and nothing else. The card reads its own
seed when it mounts and re-reads it on every opening; the opener keeps only what every card shares — the trigger
focus returns to, and the guard on unsaved input.

**Why.** A control and what it opens are one concern, so the seed belongs to the card: an opener cannot drift out
of step with a card it never touches, and a new card inherits the seeding and the close instead of copying either.

**Where.** `components/ToolRail.svelte` holds `open`, `trigger`, `dirty`; the five cards are `ExportDialog`,
`LibraryDialog`, `SettingsDialog`, `ThemeDialog`, `UiModeDialog`. Each seeds through an `$effect` reading **props
only** (`ModeDialog` / `UiModeDialog`'s own discipline); dirty travels up through `ondirty`, so the discard guard
runs on Escape, the backdrop, Cancel and switching tools.

**Measured** (task `00233`, frontend half): ToolRail **577 → 216** lines, four new components (63 / 79 / 89 / 188),
`lib/` **19 → 27**, `components/` **15 → 19**; the :8090 probe at 1280 × 900 and 420 × 800 `errors: []`, all five
cards centred over `blur(18px) saturate(1.2)`; `_python_scripts/check_frontend.py` clean.

**The other half's §18 was not filed.** The Rust half of the same task proposed *one handler per route group*;
`AGENTS.md` → *Engineering Awareness* already states it, and the rule below puts a fact the code can state for
itself in the code and the task record. Two proposals, one number, two answers.

---

## 19. A job the machine cannot start says what to run

**Rule.** A pipeline run is started by the `crunch` binary the workspace at the repository root builds, and the
server resolves it **before the job exists** — `DATA_CRUNCHER_BIN` when it names a file, else `target/release/crunch`,
else `target/debug/crunch`. When none is there the start is answered **`503` naming the directory it looked in and the
command that fills it**, not queued.

**Why.** A job that can only fail is worse than a refusal: it takes a row on the board (§16), prints a stage string,
and ends in an exit code the reader has to interpret. The build is a step the reader runs, so the app's whole job is
to name which one — and a row that never started is easier to read than a row that started and died.

**Where.** `ui/src/pipeline.rs` resolves and words it (one module, because finding the binary is a different reason
to change a file than starting a job); `ui/src/jobs.rs` returns the `503` on both start routes, upload and
summarising. The same order is honoured by `resolve_crunch()` in `_python_scripts/crunche.sh` and in `tests/e2e/e2e_helpers.py`,
so a relocated build is named once and three callers agree on where to look.

**Measured** (task `00244`, 2026-12-14): `cd ui && cargo test --offline` →
`pipeline::tests::a_configured_binary_is_taken_and_a_missing_one_is_reported_with_its_fix` **ok** — a configured file
is taken, a name that is not a file fails with `DATA_CRUNCHER_BIN names … which is not a file`, and with the variable
unset the fallback message carries `cargo build --release`. One test, because the environment is process-wide and the
tests run in parallel.

## 20. The app measures the model it is given, in a card of its own

**Rule.** A tool-rail icon opens a card that **runs the model's own checks on open** and shows every result —
the context window against a **128 000-token floor**, a needle-in-haystack retrieval at that window, and the two
quality probes the pipeline was measured with (a grounded summary, a cited answer). Each result is a row with the
**measured number beside the limit it is judged against**, and a check that fails is a row, not a missing one.

**Why.** The app takes any OpenAI-compatible endpoint, so what the endpoint can do is a fact about the reader's
choice and not about the app. Two of the failure modes are silent: a model below the floor **truncates** rather
than failing (the chat budget is `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS` = 120 000 and the answer call sends no
`max_tokens`), and a small model answers fluently with content that is not in the evidence — measured on
2026-12-14, Granite-4.0-H-350M answered a grounded question by inventing "a document from 2021". A probe turns
both into something the reader can see before a job runs.

**Where.** `ui/src/probe.rs` — one module, four routes (`/api/probe/context`, `/needle`, `/quality`, `/all`), each
answering a structured verdict `{ check, ok, measured, limit, detail }`; a failed check is `ok: false`, never a
500, so one unreachable check does not hide the others. `ui/frontend/src/lib/probe.js` holds every function that
turns the answer into rows; `ProbeDialog.svelte` keeps only the state. The icon is Iconoven's `beaker` (§9), and
the card sits after configuration in the rail (§13) — configuration being where the endpoint is chosen (§15).

**Distinct from the Settings radar** (task `00203`): that button asks whether a gateway **answers** and which
models it reports — reachability. This card asks whether the model can **do the work** — capability. The two
names now mean different things in the UI, which is why the card's classes are `check-*` and not `probe-*`.

**Measured** (task `00250`, 2026-12-14, all four against the resident llama-server): context **ok** —
`{"check":"context","ok":true,"measured":{"n_ctx":128000},"limit":128000}`; summary **ok** — 17 terms shared
with the evidence against a limit of 2; needle **not ok** — a fact planted at 50% of a **105 229-token** document
did not come back; citation **not ok** — **37 chunks** retrieved, `grounded_in_evidence: true`, none cited. The
window is readable from `/props` → `default_generation_settings.n_ctx`; `/v1/models` carries **names only** in
both listing shapes, so there is no cheaper source. `cd ui && cargo test --offline` → **26 passed** (17 before
this card, +9 probe tests); `cargo clippy --offline --workspace --all-targets` → zero warnings;
`_python_scripts/check_frontend.py` → **checked=19 issues=0**.

Two of the four failing is the card working, not the card broken: a model that misses a needle at half a
100 k-token prompt and cites none of the chunks retrieval returned is exactly what the reader needs to see
before a job runs, and the row says so in numbers rather than hiding behind a green tick.

## 21. Mathematics is rendered at a marked seam, not by re-parsing prose

**Rule.** TeX in a rendered block is substituted by KaTeX at the seam the markdown pass already marks, and
`<pre>`/`<code>` segments and tags are split out and passed through untouched. The renderer is a pure
`renderMath(html)` in `ui/frontend/src/lib/math.js`, and no prose parser is widened to see mathematics.

**Why.** The renderer was picked on measurement, not reputation, over the four equations the worst case names
(`docs/markup-formats.md` → *The worst case*, 2026-12-15): KaTeX **0.19.1** against MathJax (`mathjax-full`
**3.2.1**) — KaTeX's `katex.min.js` is **273 081 B**, gzip **76 622 B**, against multi-megabyte components (the
`mathjax` package is **19 MB** on disk), and KaTeX's `renderToString(tex, {displayMode})` is synchronous
string-in/string-out, which is the shape `markdownBlocks.js` already is — per-token `{@html}` inside a
synchronous pass. MathJax typesets asynchronously in the browser, so it would have to run after the block is in
the DOM. `\text{}` and Arabic-Indic digits survive in KaTeX's output — the characters are in the visual spans and
the browser falls back past the KaTeX faces, which carry no Arabic glyphs — measured, not assumed.

**Where.** `ui/frontend/src/lib/math.js` (new), `ui/frontend/src/lib/markdownBlocks.js`, `ui/frontend/src/main.js`,
`ui/frontend/LICENCES.md` (the KaTeX MIT entry). Measured 2026-12-17: `blockify()` — **12 passed, 0 failed**, the
four equations rendering with `katex` / `katex-display` present and no raw TeX left; a `vite build` to a temporary
outDir emitting **19** KaTeX `.woff2` files.

---

## 22. A definition opens on a double-click, and it is a popover and not a dialog

**Rule.** Double-clicking a word in the chat window opens its definition over the word, in the **popover** family:
an entrance with no blurred backdrop, closed by ×, by Escape, or by double-clicking the word again. The §1 dialog
family — a centred dialog over a blurred background — is **not** invoked.

**Why.** §2 applies one motion signature **by family**, and similar forms behave similarly. A definition is
attached to the word it explains and closes when the reader moves on, which is the popover's behaviour; a dialog
takes the screen and demands a decision, which is what §1 is for. Putting a definition in the dialog family would
have made every word a modal, and the conversation would have been interrupted by reading it.

**Where.** `ui/frontend/src/lib/dictionary.js` (new), `ui/frontend/src/components/ChatPane.svelte`,
`ui/frontend/src/styles/chat.css`, `ui/src/dictionary.rs` (new). Measured 2026-12-17: `cargo test` in `ui/` —
**29 passed, 0 failed** (the fold table, the lookup and the popover's own cases); clippy
`--all-targets -D warnings` clean; a Node harness over `lib/dictionary.js` — **14 passed, 0 failed**; a
`vite build` to a temporary outDir with the popover CSS in the bundle. Live: a double-click on **Running** in
*moving quickly on foot, faster than walking* opened the popover.

---

## 23. The job board lists every job's row, and the queue's order is visible

**Rule.** The jobs panel lists every job's own row — file, status, estimate, elapsed, queue position — and counts
them, rather than showing only the job in front. A short book runs beside a long one, in submission order.

**Why.** A job the machine cannot start is already said (§19), and a running job is already surfaced (§16), but a
queue the reader cannot see is a queue they cannot trust: with one model resident at a time, a long book holds the
slot and a short one waits, and the reader needs to see that it is waiting and where it is. The rows are the
evidence, and the count is what makes the wait legible.

**Where.** `ui/frontend/src/components/JobsPanel.svelte`, `ui/frontend/src/lib/jobStages.js`,
`ui/frontend/src/styles/jobs.css`, `ui/src/jobs.rs`. Measured 2026-12-17: `cargo test` in `ui/` — **29 passed,
0 failed** (the duration inverse, the ordering); a Playwright panel check rendering rows
`blur.txt · running · est 5h`, with a second job waiting mid-queue exactly as ordered.

---

## 24. A subject opens on the chapter it was read from, and names its own pages

**Rule.** The library card carries a **Subjects** trigger on the rows that have a subject set and nowhere else. It
replaces the list of books inside the same card — the frame, the title and the close stay the card's — and each
subject row opens the book at the chapter the subject was read from, with the subject's own page range in the
heading (`pp. a–b` as row meta, where the Search card already puts a page range). The conversation is named after
the subject, and its hero states the level: *"Opened at one subject of the book, with its page range."*

**Why.** The task asks for each subject to open **its page range**, and the archive holds no such slice: a chunk is
the whole outline entry and nothing is split at ingest (`AGENTS.md` → *Chunking Strategy*), so the page-level cut
does not exist to be served. Measured on the reference book: **31** chapter files against **1 236** markdown files
and **2 781** map entries. So the open lands on the coarsest thing that holds those pages and says which pages it
is — the reader sees the range either way, and a chapter is what the archive can actually hand over. A subject the
endpoint did not place is shown as `no pages` and an `unplaced` badge rather than given an invented range, because
`crates/chunk/src/keypoints.rs` counts an unplaced page as `None` and not repaired. The trigger sits on the rows
that have a set because the set is a rebuildable artefact: a book without one is normal, not a missing feature.

**Where.** `ui/frontend/src/components/Keypoints.svelte`, `ui/frontend/src/lib/subjects.js`,
`ui/frontend/src/components/LibraryDialog.svelte`, `ui/src/keypoints.rs`, `ui/src/library.rs`. Measured 2026-12-19:
`cargo test` in `ui/` — **37 passed, 0 failed**; the set on the reference book — **70 subjects**, **67 with pages**,
**3 unplaced**, over **365** pages and **31** chapters; the frontend build — **321 ms**, stylesheet check
**19 checked, 0 issues**.

---

## 25. A citation opens the reader's own original, and a row with no page says so

**Rule.** A page a retrieval reports is a **control on the row that carries it**, and it opens a card of the app's own
family holding the reader's **archived original** at that page — the file the pipeline read, not a render of it. The
chapter's name is in the card's heading and the page in one line under it. A row carrying **no** page keeps the plain
label it had and opens nothing: the card would say the same thing with less to click.

**Why.** The reader, 2026-12-15, item 11: *"show the reference of the page number accurately to the user connected to
the original ebook so if the user decides to go to that page and read it they will find the topic."* The original is
the more faithful of the two available surfaces and the cheaper: `ui/` depends on `chat` and not on `extract`, so a
render would need a second PDF route through the app, and what it would show is the pipeline's picture of a page
rather than the page. The card is portalled by the frame, so it centres on the viewport and not inside the card it
was opened from — the trap measured twice, `00167` and `00220`.

**A page is not invented for a row that carries none**, on the same reasoning §24 gives for an unplaced subject.
Measured over the six live entries: the search rows carry `page_range` on **0 of 4** and **3 of 754** chunk files carry
one in their own head, while `map.yaml` carries **1 604** page lines — so the page lives on the map and most rows do
not reach it, and the derived copy's own numbering pairs with the map on **31 of 608** files. The gap is filed rather
than papered over.

**Where.** `ui/frontend/src/lib/originals.js`, `ui/frontend/src/components/OriginalDialog.svelte`,
`ui/frontend/src/components/MenuBar.svelte`, `ui/src/originals.rs`. The original is named off the entry's own `cksum`
and not assumed, and a packed entry is resolved out of `payload.lzma` first — measured **0** of the six live entries
packed, so the loose route is the one every reader meets. The card's ceiling is raised over the frame's because the
chrome inside a card is **61 px** and an unraised card leaves **559 px** of page against **699 px** raised; the figures
are in `styles/dialog.css` beside the rule. Measured 2026-12-26: `cargo test` in `ui/` — **42 passed, 0 failed**; the
route serving the reference book's original — the same SHA-256 as the archived file and **365** pages; the frontend
build — **276 ms**, stylesheet check **19 checked, 0 issues**.

---

## Adding an entry

Append a numbered section: **Rule / Why / Where**, with the measured figures. Keep it short enough to read in one
pass — if it is only true of one component, it belongs in that component's comment and in the task record, not
here.