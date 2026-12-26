<script>
  // Task 00149: the paper clip in the composer. "Add a document" used to be a menu
  // entry in the bar (`MenuBar.svelte`, task 0122); it now sits where the reader
  // writes, between the prompt pickers and the textarea. Picking a file uploads it
  // and runs the pipeline, and the job is polled the way the menu polled it.
  //
  // The upload endpoint is `POST /api/library` (the relay's route, `ui/src/main.rs`).
  // The menu posted to `/api/library/upload`, which the router never had, so that
  // path answered 405 and the job board only ever showed the error body — fixed here.
  //
  // The status line floats above the row rather than sitting inside it, so a
  // document in flight never changes the composer's height (task 0143 measured the
  // row at 46 px at rest and required the pickers to stay put while a long prompt
  // grows the textarea).
  // Task 00233: the routes belong to `lib/relay.js`. The poll itself is `lib/jobPoll.js`
  // (recurring `00002`): the library card runs the same loop, and the stopping rule — a job is
  // `running` or it is not — belongs in one place rather than in two components.
  import { watchJob } from '../lib/jobPoll.js'
  import { uploadDocument } from '../lib/relay.js'

  let file = $state(null)
  let job = $state(null) // { id, file, status, exit } | { error }
  let watcher = null
  let input = $state(null)

  const running = $derived(job && (job.status === 'uploading' || job.status === 'running'))

  // no poll survives the component
  $effect(() => () => watcher?.stop())

  function choose() {
    if (input) input.click()
  }

  async function picked(e) {
    file = e.currentTarget.files[0] || null
    if (!file) return
    job = { status: 'uploading' }
    let r
    try {
      r = await uploadDocument(file)
    } catch (err) {
      job = { error: String(err.message || err) }
      return
    }
    const j = await r.json().catch(() => ({}))
    if (!r.ok) {
      job = { error: typeof j === 'string' ? j : JSON.stringify(j) }
      return
    }
    job = { id: j.id, file: j.file, status: 'running' }
    watcher?.stop()
    watcher = watchJob(j.id, { onTick: (s) => { job = { ...job, ...s } } })
  }

  function dismiss() {
    watcher?.stop()
    watcher = null
    job = null
    file = null
    if (input) input.value = ''
  }

  function describe() {
    if (!job) return ''
    if (job.error) return job.error
    const name = job.file || (file && file.name) || 'the document'
    if (job.status === 'uploading') return `uploading ${name}…`
    if (job.status === 'running') return `${name}: processing…`
    return `${name}: finished (exit ${job.exit})`
  }
</script>

<div class="uploader">
  <button
    class="clip-btn"
    aria-label="Attach a document"
    title="Attach a PDF, TXT, DOCX, HTML or EPUB and run the pipeline"
    disabled={running}
    onclick={choose}
  >
    <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"
         fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
      <path d="M20.4 11.3 11.6 20.1a5.4 5.4 0 0 1-7.6-7.6l8.6-8.6a3.6 3.6 0 0 1 5.1 5.1l-8.6 8.6a1.8 1.8 0 0 1-2.5-2.5l7.9-7.9" />
    </svg>
  </button>

  <!-- visually hidden but still in the accessibility tree: the button drives it, and
       a screen reader can reach the file picker directly -->
  <input
    id="attach-file"
    class="clip-input"
    type="file"
    accept=".pdf,.txt,.docx,.html,.htm,.epub"
    aria-label="Document to attach"
    bind:this={input}
    onchange={picked}
  />

  {#if job}
    <p class="upload-status" role="status">
      <span class:upload-error={!!job.error}>{describe()}</span>
      <button class="upload-clear" aria-label="Dismiss the upload status" onclick={dismiss}>×</button>
    </p>
  {/if}
</div>