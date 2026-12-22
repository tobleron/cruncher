<script>
  // Task 0142 / 00181 / 00203 / 00233: the settings card — one component per tool rail id.
  //
  // A form, like the legacy UI. Task 00181 (reader: *"it should be Save + Cancel button, as for the
  // detection that should be automatic on dialog open"*): **Save writes; it does not re-probe.** The
  // three probes run when the card opens, so detection is not part of saving and the write does not
  // wait on a round trip it does not need. The status line still reports the state after the write,
  // from the probes already in hand.
  //
  // The card reports its dirty state to the rail, because the discard guard is the rail's: it runs
  // on Escape, on the backdrop, on Cancel and on switching to another tool.
  import Icon from '@iconify/svelte/dist/OfflineIcon.svelte'
  import radar from '@iconify-icons/iconoven/radar'
  import { readConfig, saveConfig, health, models, firstModelId } from '../lib/relay.js'
  import { draftPatch } from '../lib/settings.js'
  import Dialog from './Dialog.svelte'

  const props = $props()

  let config = $state(null)
  let endpoint = $state('') // draft LiteLLM gateway address (task 00203); saved via PUT /api/config
  let detectedModels = $state([])
  let healthState = $state(null)
  // Seeded from props by `loadSettings()` on mount — the effect below reads props only, so moving a
  // field cannot re-run it and clobber the reader's edit back (`ModeDialog`'s discipline).
  let form = $state({ model: '', temperature: 0, maxTokens: 0 })
  let status = $state('')
  // `detecting` keeps the status line honest while the probes are in flight: the line only carries
  // a verdict once they have answered. It starts true so the first paint already says so.
  let detecting = $state(true)

  // The three probes are independent — request them together so the card fills in one round trip
  // instead of three in series (task 0139). Re-run on every opening.
  $effect(() => {
    loadSettings()
    return props.open
  })

  async function loadSettings(note) {
    form = {
      model: props.model || '',
      temperature: props.settings.temperature,
      maxTokens: props.settings.maxTokens,
    }
    detecting = true
    status = note || ''
    try {
      const [cfg, hb, list] = await Promise.all([readConfig(), health(), models()])
      config = cfg
      endpoint = cfg.base_url || ''
      healthState = hb
      detectedModels = (list && (list.data || list.models)) || []
      if (!form.model && detectedModels.length) form.model = firstModelId(list)
      status = `${note ? note + ' · ' : ''}${describe()}`
    } catch (e) {
      status = `backend unreachable (${String(e.message || e)}) — check LLAMA_BASE_URL and that the relay is running`
    } finally {
      detecting = false
    }
  }

  function describe() {
    const n = detectedModels.length
    const state = healthState ? (healthState.ok ? 'backend ok' : 'backend unreachable') : 'backend unknown'
    return `${state} · ${n} model${n === 1 ? '' : 's'}${form.model ? ` · using ${form.model}` : ' · no model selected'}`
  }

  // Task 00203: persist the edited gateway address (route (b) — the relay holds it in memory and in
  // data/provider.json, so it applies to the next request and survives a restart). Errors name the
  // endpoint field.
  async function putEndpoint() {
    const data = await saveConfig(endpoint)
    config = data
    endpoint = data.base_url ?? endpoint
    return data
  }

  // The probe icon (task 00203): a manual re-probe for a gateway that came up later — the status
  // line says what it *did* ("probed — N models"). It re-runs the same three probes `loadSettings`
  // runs on open, after applying the address currently in the field.
  async function probeGateway() {
    detecting = true
    status = 'probing gateway…'
    // loadSettings re-seeds the form from props; keep the reader's unsaved edits to the other
    // fields across the re-probe (the endpoint itself was just applied, so it is no longer part of
    // the discard guard's concern — but dirty stays as-is: other edits may still be unsaved).
    const keep = { model: form.model, temperature: form.temperature, maxTokens: form.maxTokens }
    try {
      await putEndpoint()
      await loadSettings()
      form.temperature = keep.temperature
      form.maxTokens = keep.maxTokens
      if (keep.model && detectedModels.some((m) => (m.id || m.name) === keep.model)) form.model = keep.model
      status = detectedModels.length
        ? `probed — ${detectedModels.length} model${detectedModels.length === 1 ? '' : 's'} reported`
        : 'probed — no models reported; check the gateway address'
    } catch (e) {
      status = String(e.message || e)
    } finally {
      detecting = false
    }
  }

  async function save() {
    // A changed endpoint goes to the relay first; if the relay rejects it the card stays open with
    // the field named in the status line.
    if (config && endpoint !== config.base_url) {
      try {
        await putEndpoint()
      } catch (e) {
        status = String(e.message || e)
        return
      }
    }
    props.onsave(draftPatch(form))
    status = `saved · ${describe()}`
    props.ondirty(false) // written: nothing left to confirm away
    props.oncancel()
  }
</script>

<Dialog open title="dialog-settings" trigger={props.trigger} oncancel={props.oncancel} slotClass="menu-dialog settings">
  <form
    class="settings-form"
    oninput={() => { props.ondirty(true) }}
    onchange={() => { props.ondirty(true) }}
    onsubmit={(e) => { e.preventDefault(); save() }}
  >
    <h2 id="dialog-settings">Settings</h2>

    <div class="field">
      <label for="set-model">Model</label>
      <select id="set-model" name="model" autocomplete="off" bind:value={form.model}>
        {#each detectedModels as m (m.id || m.name)}
          <option value={m.id || m.name} translate="no">{m.id || m.name}</option>
        {/each}
        {#if !detectedModels.length}<option value="">no models reported</option>{/if}
      </select>
    </div>

    <div class="field-split">
      <div class="field">
        <label for="set-temp">Temperature</label>
        <input id="set-temp" name="temperature" type="number" min="0" max="2" step="0.05"
               autocomplete="off" bind:value={form.temperature} />
      </div>
      <div class="field">
        <label for="set-max">Max tokens</label>
        <input id="set-max" name="max_tokens" type="number" min="0" step="128"
               autocomplete="off" bind:value={form.maxTokens} />
      </div>
    </div>

    <div class="field">
      <label for="set-endpoint">LiteLLM gateway endpoint</label>
      <div class="endpoint-row">
        <input id="set-endpoint" name="endpoint" type="text" autocomplete="off"
               spellcheck="false" bind:value={endpoint}
               placeholder="http://127.0.0.1:4000" />
        <button class="panel-action ghost probe-btn" type="button" onclick={probeGateway}
                disabled={detecting} aria-label="Probe gateway" title="Probe gateway">
          <Icon icon={radar} width={16} height={16} aria-hidden="true" focusable="false" />
          <span class="sr-only">Probe gateway</span>
        </button>
      </div>
      <p class="field-hint">
        Address (host and port, without <code>/v1</code>) of the LiteLLM gateway the relay
        forwards to. Saved with the other settings, applies immediately, survives a restart.
        The probe button applies the address above and re-reports its models.
      </p>
    </div>

    <div class="field">
      <label for="set-key">API key</label>
      <input id="set-key" name="apikey" type="text" readonly autocomplete="off"
             value={config ? (config.authed ? 'key set' : 'no key') : 'not detected'} />
    </div>

    <!-- Task 00181: two buttons that mean what they say — `ModeDialog.svelte`'s shipped pair,
         Cancel (ghost) then the affirmative. Cancel goes through the rail's close, so it runs the
         same `dirty` guard the backdrop and Escape take. Save is not `disabled={detecting}`: a probe
         that already finished must not hold the write. -->
    <div class="panel-actions">
      <button class="panel-action ghost" type="button" onclick={props.oncancel}>Cancel</button>
      <button class="panel-action" type="submit">Save</button>
    </div>
    <p class="settings-status" role="status">{detecting ? 'detecting…' : status}</p>
  </form>
</Dialog>