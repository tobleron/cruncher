<script>
  // Task 0142 / 00147 / 00233: the theme card — one component per tool rail id.
  //
  // The palette catalogue and the darkness slider. The slider is **per palette**: choosing another
  // palette shows *that* palette's level, and a level tuned for a palette survives restarts
  // (task 00147). `applied` is how far the palette's own readability let the request go, so a
  // palette that cannot be darkened as far as asked says so instead of lying.
  //
  // The card is mounted when it opens, so seeding from props at initialisation is the whole of the
  // seed — there is no previous opening to re-seed against (task 0172 records the same discipline
  // for `UiModeDialog`, which re-seeds because it stays mounted).
  import { THEMES, themeOf } from '../lib/themes.js'
  import { levelEntry } from '../lib/darkness.js'
  import Dialog from './Dialog.svelte'

  const props = $props()

  let themeChoice = $state('')
  let darknessLevel = $state(0)
  let darknessApplied = $state(0)

  // The card is mounted when it opens, so seeding happens once, on mount, from the palette on
  // screen — the same discipline `ModeDialog` and `UiModeDialog` record: the effect reads **props
  // only**, so moving a control cannot re-run it and clobber the reader's choice back.
  $effect(() => {
    const entry = levelEntry(props.darkness, props.theme)
    themeChoice = props.theme
    darknessLevel = entry.level
    darknessApplied = entry.applied
    return props.open
  })

  const swatches = $derived(themeOf(themeChoice).swatch)

  function applyChoice() {
    props.onsettheme(themeChoice)
    const entry = levelEntry(props.darkness, themeChoice)
    darknessLevel = entry.level
    darknessApplied = entry.applied
  }

  function onDarkness(e) {
    darknessLevel = Number(e.currentTarget.value)
    const res = props.ondarkness(darknessLevel)
    if (res && typeof res.applied === 'number') darknessApplied = Math.round(res.applied * 100)
  }
</script>

<Dialog open title="dialog-theme" trigger={props.trigger} oncancel={props.oncancel} slotClass="menu-dialog theme">
  <h2 id="dialog-theme">Theme</h2>
  <div class="field">
    <label for="set-theme">Palette</label>
    <select id="set-theme" name="theme" autocomplete="off" bind:value={themeChoice} onchange={applyChoice}>
      {#each THEMES as t (t.id)}
        <option value={t.id}>{t.label}</option>
      {/each}
    </select>
  </div>
  <div class="field">
    <label for="set-darkness">Darkness</label>
    <input
      id="set-darkness"
      name="darkness"
      type="range"
      min="0"
      max="100"
      step="1"
      value={darknessLevel}
      aria-label={`Darkness for ${themeOf(themeChoice).label}`}
      oninput={onDarkness}
    />
    <p class="field-hint darkness-hint">
      {#if darknessLevel === 0}
        This palette is at its own default darkness.
      {:else if darknessApplied < darknessLevel}
        {darknessLevel}% darker asked for — this palette's own contrast stops at
        {darknessApplied}%.
      {:else}
        {darknessLevel}% darker than this palette's default.
      {/if}
    </p>
  </div>

  <div class="theme-swatches">
    {#each swatches as c}
      <span class="swatch" style={`background: ${c}`} aria-hidden="true"></span>
    {/each}
    <span class="theme-name" title={themeOf(themeChoice).label}>{themeOf(themeChoice).label}</span>
  </div>
</Dialog>