<script>
  // Task 00172: the right-hand geometry, chosen in a centred dialog beside the other icons.
  // Four options, each a radio with a 24 × 24 schematic beside it and **one line** of
  // description — the reader asked for a compact card with a visual hint and no long copy.
  //
  // The frame (`Dialog.svelte`) owns the backdrop, the centring, the focus trap, Escape and
  // the backdrop cancel, and the focus return; this component supplies only the card content.
  // Like `ModeDialog`, it works on a **copy**: only Apply writes back, so Cancel — and Escape,
  // and a backdrop click — leave the layout untouched.
  import { UI_MODES, uiModeOf, DEFAULT_UI_MODE } from '../lib/uiModes.js'
  import { layoutMarkFor } from '../lib/layoutmarks.js'
  import Dialog from './Dialog.svelte'

  const props = $props()

  let draft = $state(DEFAULT_UI_MODE)

  // Re-seeded every time the dialog opens, so the card always shows the layout on screen.
  // The effect reads **props only** — the same discipline `ModeDialog` records: depending on
  // the draft would re-run it on every picker move and clobber the selection back.
  $effect(() => {
    draft = uiModeOf(props.mode).id
    return props.open
  })

  function apply() {
    props.onapply({ mode: draft })
  }
</script>

<Dialog
  open={props.open}
  title="uimode-title"
  trigger={props.trigger}
  oncancel={props.oncancel}
  slotClass="menu-dialog uimode"
>
  <h2 id="uimode-title">UI layout</h2>

  <!-- Radios, not buttons: one selection per open card, arrow keys move between them, and
       the whole row is the hit target. `<fieldset>` carries the group's name. -->
  <fieldset class="mode-options">
    <legend class="sr-only">Right-hand layout</legend>
    {#each UI_MODES as m (m.id)}
      <label class="mode-option">
        <input type="radio" name="ui-mode" value={m.id} bind:group={draft} />
        <!-- the schematic is labelled by the option's own name, so a screen reader hears
             "Split 5 : 3, radio, selected" rather than an unnamed drawing -->
        <svg class="mode-mark" viewBox="0 0 24 24" role="img" aria-labelledby={`uimode-${m.id}`}
             aria-hidden="false" focusable="false"
             fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
          {#each layoutMarkFor(m.id) as d (d)}
            <path d={d} />
          {/each}
        </svg>
        <span class="mode-text">
          <span class="mode-name" id={`uimode-${m.id}`}>{m.label}</span>
          <span class="mode-desc">{m.desc}</span>
        </span>
      </label>
    {/each}
  </fieldset>

  <div class="pair-actions">
    <button class="panel-action ghost" onclick={props.oncancel}>Cancel</button>
    <button class="panel-action" onclick={apply}>Apply</button>
  </div>
</Dialog>