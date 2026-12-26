<script>
  // Task 00220, caveat 1 — the drawer this button opens.
  //
  // Below 760 px the whole right pair slides off-canvas (`styles/reduced-motion.css`, task 0135 moved
  // the rule to `.right-pair`), and **nothing ever put the class `open` back on it** — measured at
  // 420 × 800 with the pair at `x: 420` on a 420 px window and `.open` absent. That was survivable
  // while the bars only held reading material; task 00220 moved the five tools *into* one of them, so
  // the gap became a hole: at phone width the app had no Settings, no Theme, no Library, no Export and
  // no layout control at all, and the magnifier was the only tool on screen.
  //
  // So the drawer now has its own handle. It is a `.menu-icon` like the others (§1's frame is
  // untouched — this button does not open a card), it sits at the right end of the chrome beside the
  // magnifier, and it exists **only** where the drawer exists: `styles/panel-toggle.css` hides it above
  // 760 px, where the pair is on screen already and a handle for it would be a control with nothing to
  // do. The state lives in `App.svelte` because the pair is `App.svelte`'s markup.
  const props = $props()
</script>

<nav class="panel-toggle" aria-label="Panels">
  <button
    class="menu-icon"
    class:open={props.open}
    aria-label={props.open ? 'Hide the side panels' : 'Show the side panels'}
    aria-expanded={props.open}
    title={props.open ? 'Hide the side panels' : 'Show the side panels'}
    onclick={props.ontoggle}
  >
    <!-- the same window figure as the layout icon, with the right-hand column filled: the panel is
         what comes in. Stroke geometry is the layout glyph's own (task 00172), so the two read as one
         family (§9: a figure is drawn from the set already on the page). -->
    <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"
         fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
      <path d="M3 4.5h18v15H3z" />
      <path d="M13 4.5v15" />
      <path d="M17.5 4.5v15" />
      <path d="M13.4 5.2h3.7v13.6h-3.7z" fill="currentColor" stroke="none" />
    </svg>
  </button>
</nav>