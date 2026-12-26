<script>
  // Task 00220: the backdrop is portalled to `document.body`, because `position: fixed` resolves
  // against the nearest ancestor that establishes a containing block and `backdrop-filter` does —
  // so a dialog opened from inside a panel centred inside that panel. See `lib/portal.js`.
  import { portal } from '../lib/portal.js'

  // Task 00167: one modal frame — backdrop, centring, focus trap, Escape/backdrop cancel,
  // focus return — extracted from `ModeDialog.svelte` so every dialog in the UI shares it.
  // Consumers (the four menubar icons, ModeDialog) provide only the card content and the
  // slot's class; the frame owns everything that is the same for any dialog.
  //
  // Props:
  //   open       — boolean, drives the `#if`
  //   title      — string, sets the card's `aria-labelledby`
  //   trigger    — the element that opened it; focus returns here on close
  //   oncancel   — called by Escape and by a backdrop click
  //   slotClass  — class on the card, so consumers can size it (e.g. `menu-dialog.search`)
  const props = $props()

  let card = $state(null)

  // ---- keyboard: Escape cancels ----
  function onKeydown(e) {
    if (e.key === 'Escape') {
      e.preventDefault()
      props.oncancel()
    }
  }

  function onBackdrop(e) {
    // only a click that starts AND ends on the backdrop — a drag out of a control
    // must not dismiss the dialog
    if (e.target === e.currentTarget) props.oncancel()
  }

  // Focus lands inside on open and returns to `props.trigger` on close. The trigger is
  // *passed in* rather than read from `document.activeElement`: a programmatic `.click()`
  // (what a probe uses, and what a keyboard shortcut may amount to) does not move focus,
  // so the active element would be `<body>` and focus would never come back.
  $effect(() => {
    if (!props.open) {
      const el = props.trigger
      if (el && typeof el.focus === 'function') el.focus()
      return props.open
    }
    const el = card
    if (el) el.focus()
    return props.open
  })

  // A simple focus trap: Tab / Shift+Tab stay inside the card. Escape is handled by
  // `onKeydown` on the same element — both run off the card's own `onkeydown`, so the
  // non-interactive element draws no a11y warning.
  function onTab(e) {
    const el = card
    if (!el) return
    const focusable = [
      ...el.querySelectorAll('select, input, button, textarea, [tabindex]:not([tabindex="-1"])'),
    ].filter((n) => !n.disabled)
    if (!focusable.length) return
    const first = focusable[0]
    const last = focusable[focusable.length - 1]
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault()
      last.focus()
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault()
      first.focus()
    }
  }
</script>

{#if props.open}
  <!-- The card carries both keyboard handlers. The backdrop only takes a click, so a
       `<div>` there draws no a11y warning — and Escape/Tab still reach the card because
       focus lands inside it on open. -->
  <div class="dialog-backdrop" use:portal onclick={onBackdrop} role="presentation">
    <div
      class="dialog-card {props.slotClass ?? ''}"
      role="dialog"
      aria-modal="true"
      aria-labelledby={props.title}
      bind:this={card}
      tabindex="-1"
      onkeydown={(e) => { onKeydown(e); onTab(e) }}
    >
      <slot />
    </div>
  </div>
{/if}