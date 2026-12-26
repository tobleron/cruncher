<script>
  // Task 00220 (reader): *"I am considering to move the icons in the top menu bar below the
  // cruncher of the jobs side-bar with the exception of the magnifier."*
  //
  // This is that rail: the five tools that left the top chrome — Library, Settings, UI layout,
  // Theme, Export — in the order the bar already ran (collection → configuration → layout →
  // appearance → export), with the magnifier staying in `MenuBar.svelte` because it is the one
  // continuous action and the one that changes what is on screen.
  //
  // **Nothing about the behaviour changed.** Same icons, same `aria-label` and `title`, same
  // `aria-haspopup="dialog"`, same centred dialog over a blurred backdrop (§1), the same 30 × 28 hit
  // targets and the same `.menu-icon` chrome (`styles/menubar.css`). Only the placement moved, so the
  // cards moved with their buttons: a control and what it opens belong to one component.
  //
  // Task 00233: the rail keeps **one** concern — which card is open, and the two things every card
  // shares (the trigger focus returns to, and the unsaved-form guard). Each card is now its own
  // component behind the id it already enumerated (`'export' | 'library' | 'settings' | 'theme' |
  // 'uimode'`), seeding itself from props when it opens.
  import Icon from '@iconify/svelte/dist/OfflineIcon.svelte'
  // §9: a figure comes from a pack, not from a hand-drawn path (task 00173). The export glyph is
  // Iconoven's own `file-export` — a 24 × 24 stroke drawing, `fill="none"` on its group, the same
  // geometry the thirteen pair figures already carry.
  import fileExport from '@iconify-icons/iconoven/file-export'
  // Task 00250: the model self-test card takes the slot after configuration, and §9 asks for a pack
  // glyph wherever one exists — Iconoven's `beaker`, the one glyph in the set that says *test*.
  import beaker from '@iconify-icons/iconoven/beaker'
  import { uiModeOf, DEFAULT_UI_MODE } from '../lib/uiModes.js'
  import ExportDialog from './ExportDialog.svelte'
  import LibraryDialog from './LibraryDialog.svelte'
  import ProbeDialog from './ProbeDialog.svelte'
  import SettingsDialog from './SettingsDialog.svelte'
  import UiModeDialog from './UiModeDialog.svelte'
  import ThemeDialog from './ThemeDialog.svelte'

  const props = $props()

  // Six ids, plus `null` for none open — and every `open === …` test below covers them. `'probe'`
  // joined on 2026-12-14 (task 00250): the model self-tests, which measure what the configured
  // endpoint can do rather than whether it answers (that is the Settings radar, task 00203).
  // `'search'` is not one of them: the search dialog lives in `MenuBar.svelte`, so the name here was
  // unreachable (task `bfc21cdc` moved the cards; recurring 00006).
  let open = $state(null) // null | 'export' | 'library' | 'probe' | 'settings' | 'theme' | 'uimode'

  // Keyboard and unsaved-work handling for the panels (task 0142 review): Escape closes and returns
  // focus to the button that opened the panel, and a form edited but not saved is not discarded
  // silently. Only the settings card has a form, so it reports its dirty state up.
  let dirty = $state(false)
  let trigger = $state(null)

  // **The card closes when there is nothing left in it to do** (reader, 2026-12-13: *"The Save in the
  // settings dialog box should close the dialog box. All dialog boxes should have similar behavior in
  // general."*). Every affirmative action in the UI follows that one line: Save writes and closes, the
  // layout dialog's Apply closes, and opening a book from the Library closes because the reader has
  // left for the book. The three cards that stay are the three that still have something in them —
  // Search after a query holds the results it was run for, Theme holds the palette the reader is
  // still adjusting, and Export holds the *second* format, which is still to do. Escape and the
  // backdrop dismiss every card, dirty or not (with the `confirm` guard on the settings form).
  function closeMenu() {
    if (open === 'settings' && dirty && !window.confirm('Discard the unsaved settings?')) return
    dirty = false
    open = null
    const el = trigger
    trigger = null
    if (el) el.focus()
  }

  function openMenu(id, el) {
    if (open === id) { closeMenu(); return }
    if (open === 'settings' && dirty && !window.confirm('Discard the unsaved settings?')) return
    dirty = false
    trigger = el
    open = id
  }
</script>

<!-- Task 00220: the rail sits **below the wordmark** in the Jobs bar. One row of the five icons the
     top chrome gave up, in the order the bar already ran. The buttons keep `.menu-icon`, so the hit
     target, the colours and the focus ring are the bar's own — see `styles/tool-rail.css`, which
     carries the placement and nothing else. -->
<nav class="tool-rail" aria-label="Tools">
  <button
    class="menu-icon"
    class:open={open === 'library'}
    aria-label="Library"
    aria-expanded={open === 'library'}
    aria-haspopup="dialog"
    title="Library"
    onclick={(e) => openMenu('library', e.currentTarget)}
  >
    <!-- books on a shelf: three spines of different heights (task 00164) -->
    <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"
         fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
      <path d="M4 5.5h4v14H4z" />
      <path d="M9.5 8h4v11.5h-4z" />
      <path d="M15 4.5 19 5.6l-2.6 10.9-3.4-1" />
      <path d="M3 20.5h18" />
    </svg>
  </button>
  <button
    class="menu-icon"
    class:open={open === 'settings'}
    aria-label="Settings"
    aria-expanded={open === 'settings'}
    aria-haspopup="dialog"
    title="Settings"
    onclick={(e) => openMenu('settings', e.currentTarget)}
  >
    <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"
         fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z" />
    </svg>
  </button>
  <!-- Task 00250: the model self-tests, beside configuration — what the endpoint the reader chose
       can actually do. The reader's request was that the app carries its own probe suite so a
       chosen model can be checked before a job runs. -->
  <button
    class="menu-icon"
    class:open={open === 'probe'}
    aria-label="Model checks"
    aria-expanded={open === 'probe'}
    aria-haspopup="dialog"
    title="Model checks"
    onclick={(e) => openMenu('probe', e.currentTarget)}
  >
    <Icon icon={beaker} width={16} height={16} aria-hidden="true" focusable="false" />
  </button>
  <!-- Task 00172: the UI layout, between configuration and appearance — the order the bar
       already runs (lookup → collection → configuration → appearance). The dot says a
       non-default layout is in use. -->
  <button
    class="menu-icon"
    class:open={open === 'uimode'}
    class:set={uiModeOf(props.uimode).id !== DEFAULT_UI_MODE}
    aria-label="UI layout"
    aria-expanded={open === 'uimode'}
    aria-haspopup="dialog"
    title="UI layout"
    onclick={(e) => openMenu('uimode', e.currentTarget)}
  >
    <!-- a window divided into columns: the chat and the right-hand bars (task 00172) -->
    <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"
         fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
      <path d="M3 4.5h18v15H3z" />
      <path d="M13 4.5v15" />
      <path d="M17.5 4.5v15" />
    </svg>
  </button>
  <button
    class="menu-icon"
    class:open={open === 'theme'}
    aria-label="Theme"
    aria-expanded={open === 'theme'}
    aria-haspopup="dialog"
    title="Theme"
    onclick={(e) => openMenu('theme', e.currentTarget)}
  >
    <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false">
      <path d="M12 3a9 9 0 1 0 0 18c1.1 0 2-.9 2-2 0-.5-.2-1-.5-1.4-.3-.4-.5-.8-.5-1.3 0-1.1.9-2 2-2h2.3A4.7 4.7 0 0 0 21 9.6C21 5.9 16.9 3 12 3z"
            fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" />
      <circle cx="7.6" cy="11.4" r="1.25" fill="currentColor" />
      <circle cx="10.4" cy="7.6" r="1.25" fill="currentColor" />
      <circle cx="15.2" cy="8.6" r="1.25" fill="currentColor" />
    </svg>
  </button>
  <!-- Task 00179 (reader: "Replace File with export icon … and put the that icon at the very
       right"): Export takes the last slot. It is the only glyph here that comes from the pack
       rather than a hand-drawn path, because 00173 installed the pack and §9 asks for a pack glyph
       wherever one exists. -->
  <button
    class="menu-icon"
    class:open={open === 'export'}
    aria-label="Export"
    aria-expanded={open === 'export'}
    aria-haspopup="dialog"
    title="Export"
    onclick={(e) => openMenu('export', e.currentTarget)}
  >
    <Icon icon={fileExport} width={16} height={16} aria-hidden="true" focusable="false" />
  </button>
</nav>

<!-- Task 00167: the icons open centred dialogs over a blurred backdrop. The frame
     (`Dialog.svelte`) owns the backdrop, the centring, the focus trap, Escape/backdrop cancel and
     the focus return; each card is one component, and every card carries `aria-labelledby` pointing
     at its own `<h2>`, so a screen reader hears the card's name as the dialog's name. -->

{#if open === 'export'}
  <ExportDialog
    conversation={props.conversation}
    ordinal={props.ordinal}
    trigger={trigger}
    oncancel={closeMenu}
  />
{/if}

{#if open === 'library'}
  <LibraryDialog
    trigger={trigger}
    oncancel={closeMenu}
    onopen={props.onopen}
  />
{/if}

{#if open === 'settings'}
  <SettingsDialog
    model={props.model}
    settings={props.settings}
    trigger={trigger}
    oncancel={closeMenu}
    onsave={props.onsave}
    ondirty={(v) => { dirty = v }}
  />
{/if}

{#if open === 'probe'}
  <ProbeDialog trigger={trigger} oncancel={closeMenu} />
{/if}

{#if open === 'uimode'}
  <!-- Task 00172: the four right-hand layouts. The card re-seeds from the layout on screen every
       time it opens, so it always shows what the reader is looking at. -->
  <UiModeDialog
    open
    mode={props.uimode}
    trigger={trigger}
    oncancel={closeMenu}
    onapply={(patch) => { props.onuimode(patch.mode); closeMenu() }}
  />
{/if}

{#if open === 'theme'}
  <ThemeDialog
    theme={props.theme}
    darkness={props.darkness}
    trigger={trigger}
    oncancel={closeMenu}
    onsettheme={props.onsettheme}
    ondarkness={props.ondarkness}
  />
{/if}