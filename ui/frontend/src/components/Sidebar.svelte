<script>
  import { exitMs, reducedMotion } from '../lib/motion.js'

  // The bulb is drawn here, not taken from the pack (§9, task 00173) — an exception the
  // reader asked for by name (task 00200). Every pack was checked for a bulb with the
  // tungsten inside: Iconoven (18 236 icons, `lightbulb` an empty shell, `quiz-bulb` a
  // question mark, `eco-bulb` a leaf, `smart-bulb` an arc), Tabler (7 177, rays and a base),
  // Lucide (2 526, shell and base), Material Symbols (24 713, fill-based) and Heroicons
  // (1 297, a single stem down the glass). None draws a filament, and the two that came
  // closest were rejected on screen, so the drawn glyph stays — recorded in §9.

  // Right sidebar: the model's reasoning as collapsed thought bubbles (task 0125,
  // task 0132 — the stack is anchored above the footer and grows upward), then the
  // model/status footer (task 0126). The job board lives beside it, not inside
  // it: `JobsPanel` is a stand-alone card above this column (task 0135).
  // (The conversation list and theme toggle were removed in the 2026-12-11
  // design pass; App.svelte still passes its props/events.)
  const props = $props()

  const active = $derived(props.conversations.find((c) => c.id === props.activeId) || null)

  // ---- thought bubbles (task 0125, stacked bottom-up in 0132) ----

  // Reactive array of open indices — an in-place-mutated $state Set did not
  // invalidate template reads in Svelte 5.60 (see ChatPane for the same note).
  let openIdx = $state([])
  function toggle(i) {
    const at = openIdx.indexOf(i)
    if (at === -1) openIdx.push(i)
    else openIdx.splice(at, 1)
  }

  // ---- the idle bulb (task 00153) ----
  // The bulb stands in for the old "Reasoning bubbles appear here…" sentence. It is
  // shown while nothing has been reasoned yet, and while every bubble is still being
  // labelled; the first chunk that earns a title takes it away, so it marks the window
  // between "the model is thinking" and "there is something to read".
  const thoughts = $derived((active?.thoughts) || [])
  const waitingForReasoning = $derived(
    !active || !thoughts.length || thoughts.every((t) => t.state === 'labelling'),
  )

  // Task 00187: the bulb is **centred** while it is on screen (the stack's bottom anchor is
  // what parks it), and it **leaves on the signature's exit** rather than with a cut — the
  // same `depart` at `--motion-exit` a deleted message and a note bubble take (§2). The two
  // flags run together: `.leaving` drives the fade and `.idle` holds the centring, and both
  // clear once the fade has finished, so the stack re-anchors underneath an element that has
  // already gone. The length is the token's own, so the two can never disagree about how long
  // the departure takes.
  let bulbLeaving = $state(false)
  let idleLayout = $state(true)
  $effect(() => {
    if (waitingForReasoning) {
      bulbLeaving = false
      idleLayout = true
      return
    }
    bulbLeaving = true
    // The reader asked for no motion: there is nothing to fade, so the bulb simply leaves
    // and `reduced-motion.css` settles it at `opacity: 0` in the same instant.
    const ms = reducedMotion() ? 0 : exitMs()
    if (!ms) {
      bulbLeaving = false
      idleLayout = false
      return
    }
    const timer = setTimeout(() => { bulbLeaving = false; idleLayout = false }, ms)
    return () => clearTimeout(timer)
  })

  // Task 00199: a cut turn takes its bubbles with it, and they leave the way a cut
  // message does — §2's *Disappearing things*, `depart` at `--motion-exit` — instead
  // of blinking out. The removal is always a **suffix**: bubbles are appended in
  // stream order and the cut drops the ones from the cut on, so a shorter list on the
  // same conversation means the tail is on its way out. Those rows are held for the
  // exit duration and rendered with `.leaving`, after the ones that stay, so the
  // order on screen never changes underneath the reader.
  //
  // The snapshot is a plain local, not state: the effect reads only reactive sources,
  // so it cannot chase its own writes (the same note as `lastCount` below).
  let departing = $state([])
  let seenList = []
  let seenConvId = null
  let departTimer = null
  $effect(() => {
    const convId = props.activeId
    const list = active?.thoughts || []
    const prev = seenConvId === convId ? seenList : null
    seenConvId = convId
    seenList = list
    if (!prev || list.length >= prev.length) return
    departing = prev.slice(list.length)
    const ms = reducedMotion() ? 0 : exitMs()
    if (!ms) { departing = []; return }
    clearTimeout(departTimer)
    departTimer = setTimeout(() => { departing = [] }, ms)
  })

  // The stack grows upward from the bottom: when a new bubble appends, the view
  // follows it so the newest stays visible and older ones move up out of sight
  // (scroll up to reach them). Plain counter, not reactive state — the effect
  // must not chase its own writes (see ChatPane's autoManaged note).
  let lastCount = 0
  $effect(() => {
    const count = (active?.thoughts || []).length
    if (count > lastCount) {
      requestAnimationFrame(() => {
        const el = document.querySelector('.thought-stack')
        if (el) el.scrollTop = el.scrollHeight
      })
    }
    lastCount = count
  })
</script>

<aside class="sidebar">
  <!-- reasoning stack: anchored to the bottom (above the model name) so new
       bubbles push the stack upward (task 0132) -->
  <div class="thought-stack">
    <div class="thought-inner" class:idle={idleLayout}>
      <!-- task 00153: the idle placeholder is a bulb, not a sentence. The glyph is
           decorative; the wrapper carries the state for a screen reader. Task 00187:
           centred in the bar (`.thought-inner.idle`) and gone on the signature's exit
           (`.leaving`) rather than by an `{#if}` cut — the block stays until the fade has
           finished, so the element leaves the accessibility tree only once it is
           invisible. Task 00200: no blink at all, and the drawn glyph is kept — the pack
           has no bulb with a filament (see the note above), and the two that came closest
           were rejected on screen. The two layers stay: the outline carries the shape and
           `.bulb-glow` the light, both settled. -->
      {#if waitingForReasoning || bulbLeaving}
        <p class="thought-bulb" class:leaving={bulbLeaving}
           title="Reasoning appears here while the model thinks.">
          <!-- Two layers (task 00153): the outline is steady and the light inside it used
               to pulse. Fading the whole icon would take it under the 3:1 non-text floor on
               the way down (1.5:1 on `light` at the dim phase), so the blink was the glow
               and the glyph kept its contrast the whole time. Task 00200 settled the light:
               no animation on either layer. -->
          <svg class="bulb-glyph" viewBox="0 0 24 24" width="70" height="70"
               aria-hidden="true" focusable="false"
               fill="none" stroke="currentColor" stroke-width="1.6"
               stroke-linecap="round" stroke-linejoin="round">
            <path class="bulb-glow"
                  d="M12 4.4a4.4 4.4 0 0 0-2.5 8c.4.3.6.7.6 1.1v.9h3.8v-.9c0-.4.2-.8.6-1.1a4.4 4.4 0 0 0-2.5-8z"
                  fill="currentColor" stroke="none" />
            <path d="M12 3a6 6 0 0 0-3.6 10.8c.4.3.6.7.6 1.2V16h6v-1c0-.5.2-.9.6-1.2A6 6 0 0 0 12 3z" />
            <path d="M9.5 19h5" />
            <path d="M10.5 21.5h3" />
          </svg>
          <span class="sr-only">Reasoning appears here while the model thinks.</span>
        </p>
      {/if}
      {#each active?.thoughts || [] as t, i (i)}
        <!-- task 0144: a bubble whose label is still in flight says so, so the
             placeholder never reads as a finished title. `state` is 'labelling',
             'titled' or 'derived' (the local stand-in after two failed requests). -->
        <button class="thought-bar" class:open={openIdx.includes(i)} onclick={() => toggle(i)}>
          <span
            class="thought-title"
            class:pending={t.state === 'labelling'}
            title={t.state === 'labelling' ? 'Labelling this reasoning chunk…' : t.title}
          >{t.state === 'labelling' ? 'Labelling…' : t.title}</span>
          <span class="chev" aria-hidden="true">▸</span>
        </button>
        {#if openIdx.includes(i)}
          <div class="thought-body">{t.text}</div>
        {/if}
      {/each}
      <!-- task 00199: the bubbles a cut turn took with it, on their way out -->
      {#each departing as t, i}
        <button class="thought-bar leaving" aria-hidden="true" tabindex="-1">
          <span class="thought-title">{t.state === 'labelling' ? 'Labelling…' : t.title}</span>
          <span class="chev" aria-hidden="true">▸</span>
        </button>
      {/each}
    </div>
  </div>

  <!-- status readout (task 0126): connection dot + model name, and beneath it
       the generation stats — ≈ estimates while streaming, real counts after -->
  <div class="sidebar-foot">
    <div class="foot-row">
      <span class="status-dot" class:ok={props.serverOk}></span>
      <span class="model-badge" title={props.model}>{props.model || 'no model'}</span>
    </div>
    <div class="foot-row">
      {#if props.busy && props.live}
        <!-- task 00195: the estimate runs from the first token, on the same arithmetic as
             the final figures, and the unit is Strata's own — `tok/s`, not `t/s`. -->
        <span class="live-stat" title="Estimated while streaming — from the first token">≈ {props.live.tokens} tok · {props.live.tokS} tok/s</span>
      {:else if props.stats}
        <!-- two figures, labelled: the reply's own rate and the prompt's reading rate -->
        <span class="live-stat done" title="Generation tok/s · prompt reading tok/s">
          {props.stats.completion} tok · {props.stats.tok_s} tok/s
          <span class="foot-stat-sub">read {props.stats.prefill_s}</span>
        </span>
      {:else}
        <span class="foot-idle">idle</span>
      {/if}
    </div>
  </div>
</aside>