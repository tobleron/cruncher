import { mount } from 'svelte'
import App from './App.svelte'

// One file per concern, in the order `styles.css` carried them — task 00169 step 0,
// from the recurring 00001 architecture audit. The file was 1200 lines across 11
// concerns and every task cited it by absolute line number, so the split is by
// owner: `App`, `MenuBar`, `TabBar`, `StudyNotes`, `JobsPanel`, `ChatPane`,
// `CommandPalette`, `Dialog`.
//
// **The order is the cascade.** No selector moved and no declaration was edited, so
// the import list is what preserves the rules; `reduced-motion` stays last because
// it overrides, and `themes.css` stays after the base tokens so a `[data-theme]`
// block wins (task 0142).
// KaTeX's own stylesheet first (task 00299): it is the base the app's styles
// restate around, and its font faces are the ones the math spans carry.
import 'katex/dist/katex.min.css'
import './styles/base.css'
import './styles/layout.css'
// The wordmark's own band and colour binding (task 00219). It sits after `layout.css` because it
// is panel chrome — it lands inside the two `.right-pair > *` bars — and before the palettes so
// the tokens it reads are the ones `themes.css` will restate.
import './styles/brand.css'
// The tool rail's placement (task 00220) — the five icons the top chrome gave up, under the wordmark.
// The buttons keep `.menu-icon`, so this file carries the row and nothing else.
import './styles/tool-rail.css'
// The handle for the off-canvas right pair (task 00220, caveat 1) — one rule, and the breakpoint it
// turns on at is the pair's own. It comes after `tool-rail.css` and before `menubar.css` because the
// button it wraps is `.menu-icon` and this file must not restyle it.
import './styles/panel-toggle.css'
import './styles/menubar.css'
import './styles/tabs.css'
import './styles/study-notes.css'
import './styles/jobs.css'
import './styles/thoughts.css'
import './styles/chat.css'
import './styles/motion.css'
import './styles/palette.css'
import './styles/composer.css'
import './styles/dialog.css'
// The model self-test card (task 00250) after `dialog.css`, for the same reason as the next line:
// its card chrome is a slot of the shared frame and has to land above it.
import './styles/model-checks.css'
// The UI options dialog (task 00172) comes after `dialog.css` so its card chrome wins over
// the shared frame, and after `layout.css` so the mode overrides sit above the default.
import './styles/ui-mode.css'
import './styles/reduced-motion.css'
// Palettes come after the base tokens so a `[data-theme]` block wins (task 0142).
import './themes.css'

mount(App, { target: document.querySelector('#app') })