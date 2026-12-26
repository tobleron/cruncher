<script>
  // The model self-test card (task 00250, reader: *"The app should have a bunch of tests to probe
  // the LLM that will be used for the app"*).
  //
  // The app takes any OpenAI-compatible endpoint, so what the endpoint can do is measured here
  // rather than assumed: the context floor, a needle-in-haystack retrieval, and the two quality
  // probes the pipeline was measured with by hand. This is **not** the Settings card's radar button
  // (task 00203), which asks whether a gateway answers and which models it reports — that is
  // reachability; this card asks whether the model can do the work.
  //
  // The card runs on open, because a reader who opened it wants the answer rather than a button to
  // press, and can run again after changing the endpoint in Settings.
  //
  // One concern: which verdicts are on screen. Every function that turns the answer into rows lives
  // in `lib/probe.js`; the state here is what a component keeps.
  import { runProbes, allPassed, summaryLine } from '../lib/probe.js'
  import Dialog from './Dialog.svelte'

  const props = $props()

  let rows = $state([])
  let running = $state(false)
  let ranAt = $state(null)

  async function run() {
    running = true
    rows = await runProbes()
    running = false
    ranAt = new Date()
  }

  // The card is mounted when it opens, so the run happens once, on mount. The effect reads **props
  // only**, the discipline `ThemeDialog` and `UiModeDialog` record, so a re-render cannot re-run it.
  $effect(() => {
    if (props.open) run()
    return props.open
  })
</script>

<Dialog open title="dialog-model-checks" trigger={props.trigger} oncancel={props.oncancel} slotClass="menu-dialog model-checks">
  <h2 id="dialog-model-checks">Model checks</h2>

  <p class="check-summary" class:pass={rows.length > 0 && allPassed(rows)} role="status">
    {running && !rows.length ? 'Running the checks against the configured endpoint…' : summaryLine(rows)}
  </p>

  {#if rows.length}
    <ul class="check-list">
      {#each rows as row (row.check)}
        <li class="check-row" class:ok={row.ok}>
          <span class="check-mark" aria-hidden="true">{row.ok ? '✓' : '✗'}</span>
          <div class="check-body">
            <span class="check-label">{row.label}</span>
            <span class="check-measured">{row.measured} <em>against</em> {row.limit}</span>
            <span class="check-detail">{row.detail}</span>
          </div>
        </li>
      {/each}
    </ul>
  {/if}

  <p class="field-hint">
    {#if ranAt}
      Run at {ranAt.toLocaleTimeString()}. The checks run one at a time — the endpoint has a single slot.
    {:else}
      No run yet.
    {/if}
  </p>

  <div class="check-actions">
    <button class="panel-action" type="button" disabled={running} onclick={run}>
      {running ? 'Running…' : 'Run again'}
    </button>
  </div>
</Dialog>