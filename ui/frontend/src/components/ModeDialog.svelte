<script>
  // Task 00164: the mode × length pair, chosen in a centred dialog instead of a box beside
  // the composer. Two pickers, one figure per combination with an ultra-concise line under
  // it, a small icon button that reveals the system prompt the pair produces, and Apply /
  // Cancel — Cancel leaves the pair exactly as it was.
  //
  // Task 00167: the modal frame now lives in `Dialog.svelte`; this component supplies only
  // the card content. The `title` prop is the card's `aria-labelledby` target id, so the
  // heading inside the slot must carry that id.
  // The offline renderer, not `@iconify/svelte`'s `Icon`: every glyph here is a local object
  // from `@iconify-icons/*`, so nothing is ever fetched, and the offline build renders
  // synchronously from `$derived` rather than waiting on a load cycle (task 00173). It also
  // drags in ~27 KB less than the loader-backed component.
  import Icon from '@iconify/svelte/dist/OfflineIcon.svelte'
  import { MODES, LEVELS, modeOf, levelOf, systemPrompt } from '../lib/prompts.js'
  import { figureFor, descriptionFor, isDisabled, firstLevelFor } from '../lib/pairmarks.js'
  import Dialog from './Dialog.svelte'

  // The size the figure is drawn at (task 00184: one glyph per combination, so one size). The
  // component needs it explicitly: the pack's own data is a 24 × 24 grid, which would render the
  // animal at a quarter size.
  const ANIMAL_PX = 64

  const props = $props()

  // The dialog works on a *copy*: the reader can move both pickers around and only Apply
  // writes back, so Cancel (and Escape, and the backdrop) leave the pair untouched.
  let draftMode = $state('neutral')
  let draftLevel = $state('neutral')
  let showPrompt = $state(false)

  // Task 00168: a pair whose two promises contradict each other is unavailable, so an
  // already-applied pair that has since become unavailable is seeded onto the first length
  // that works, and the caption says what was substituted.
  let substituted = $state(null)

  // Re-seeded every time the dialog opens, so it always reflects the pair on screen.
  // The effect reads **props only** — computing the notice from `draftLevel` would make the
  // effect depend on the draft, so every picker move would re-run it and be clobbered back
  // to the seeded pair (measured in task 00168).
  $effect(() => {
    const open = props.open
    if (!open) return
    const incoming = props.level
    const fallback = firstLevelFor(props.mode)
    const bad = isDisabled(props.mode, incoming)
    draftMode = props.mode
    draftLevel = bad ? fallback : incoming
    substituted = bad
      ? `${modeOf(props.mode).label} · ${levelOf(incoming).label} is unavailable — showing ${levelOf(fallback).label}.`
      : null
    showPrompt = false
    return open // dependency: a fresh opening resets the draft
  })

  const mode = $derived(modeOf(draftMode))
  const level = $derived(levelOf(draftLevel))
  const figure = $derived(figureFor(draftMode, draftLevel))
  const description = $derived(descriptionFor(draftMode, draftLevel))
  const prompt = $derived(systemPrompt(draftMode, draftLevel))

  function apply() {
    props.onapply({ mode: draftMode, level: draftLevel })
  }
</script>

<Dialog
  open={props.open}
  title="pair-title"
  trigger={props.trigger}
  oncancel={props.oncancel}
  slotClass="pair-dialog"
>
  <div class="pair-head">
    <h2 id="pair-title">Answer settings</h2>
    <!-- the informative gesture (task 00164): a small icon button, not a big control,
         that shows the system prompt this pair sends with the reader's own prompt -->
    <button
      class="prompt-reveal"
      aria-expanded={showPrompt}
      aria-controls="pair-prompt"
      aria-label={showPrompt ? 'Hide the resulting prompt' : 'Show the resulting prompt'}
      title={showPrompt ? 'Hide the resulting prompt' : 'Show the resulting prompt'}
      onclick={() => { showPrompt = !showPrompt }}
    >
      <svg viewBox="0 0 24 24" width="15" height="15" aria-hidden="true" focusable="false"
           fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
        <path d="M4 6h16M4 12h10M4 18h13" />
        <circle cx="18.5" cy="12" r="2.5" />
      </svg>
    </button>
  </div>

  <!-- The figure for this combination (task 00168, drawn from the icon pack in task 00173,
       reduced to **one** glyph in task 00184): a monochrome animal standing for the mode. The
       length is read from the caption beneath it, which names *mode · length* — so the figure
       is not the only place either half is stated, and dropping the second glyph drops a
       drawing, not a fact. The caption is the visible name and the figure is labelled by it, so
       a screen reader hears "Answer settings, Decisive · Detailed" rather than an unnamed
       drawing. -->
  <div class="pair-figure" role="img" aria-labelledby="pair-caption">
    <Icon class="pair-animal" icon={figure.animal.icon}
          width={ANIMAL_PX} height={ANIMAL_PX} aria-hidden="true" focusable="false" />
  </div>
  <p class="pair-desc">{description}</p>
  <p class="pair-caption" id="pair-caption">{mode.label} · {level.label}</p>
  {#if substituted}
    <p class="pair-sub" aria-live="polite">{substituted}</p>
  {/if}

  <div class="pair-fields">
    <div class="field">
      <label for="pair-mode">Answer mode</label>
      <select id="pair-mode" name="mode" autocomplete="off" bind:value={draftMode}>
        {#each MODES as m (m.id)}
          <!-- a mode whose promise cannot hold at the chosen length is unavailable -->
          <option value={m.id} title={m.tip} disabled={isDisabled(m.id, draftLevel)}>{m.label}</option>
        {/each}
      </select>
    </div>
    <div class="field">
      <label for="pair-level">Answer length</label>
      <select id="pair-level" name="level" autocomplete="off" bind:value={draftLevel}>
        {#each LEVELS as l (l.id)}
          <option value={l.id} title={l.tip} disabled={isDisabled(draftMode, l.id)}>{l.label}</option>
        {/each}
      </select>
    </div>
  </div>

  {#if showPrompt}
    <!-- `aria-expanded` on the button points at this element, so it must stay in the
         accessibility tree even when nothing is sent: the untouched pair says so
         rather than leaving the reader with an empty box. -->
    <pre class="pair-prompt" id="pair-prompt" aria-live="polite">
{prompt || 'No system prompt — this is the untouched pair, so the model answers as it otherwise would.'}</pre>
  {/if}

  <div class="pair-actions">
    <button class="panel-action ghost" onclick={props.oncancel}>Cancel</button>
    <button class="panel-action" onclick={apply}>Apply</button>
  </div>
</Dialog>