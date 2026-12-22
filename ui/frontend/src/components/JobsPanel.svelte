<script>
  import { onMount, onDestroy } from 'svelte'
  // Task 00192: the stage → status translation, and the ceiling it is measured against.
  import { statusFor, durationText } from '../lib/jobStages.js'
  // The route belongs to `lib/relay.js` (recurring `00002`, seam 2). The poll itself is the board's own:
  // it reads the whole list on an adaptive cadence, which `lib/jobPoll.js` does not do.
  import { listJobs } from '../lib/relay.js'

  // The job board (task 0130, made stand-alone in task 0135): book-processing
  // progress fed by the pipeline's mirrored progress file. It is its own card
  // above the sidebar, not a section inside it, so it has no parent state — it
  // polls /api/jobs itself and owns nothing the rest of the UI reads.
  let jobs = $state([])
  const activeJob = $derived(jobs.find((j) => j.status === 'running') || null)
  // The relay once wrote only `running`/`done`, so this counter was renamed from
  // `queued` when it named a state the backend did not have (recurring 00006). Since
  // task `00297` the queue is real — bounded concurrency, shortest estimate first — and
  // the two counts are shown side by side, each naming the state it counts.
  const runningCount = $derived(jobs.filter((j) => j.status === 'running').length)
  // Task 00297: jobs now queue (bounded concurrency, shortest estimate first),
  // so `queued` is a state the backend writes and the count is shown beside running.
  const queuedCount = $derived(jobs.filter((j) => j.status === 'queued').length)

  // Two bars, as asked for: the first tracks the small instruction-level items
  // the pipeline is working through (a page, a chapter, a chunk), the second the
  // whole run. Both sit empty until a job reports progress, then animate to width.
  const chunkPct = $derived(
    activeJob && activeJob.progress && activeJob.progress.total
      ? Math.min(100, Math.round((100 * (activeJob.progress.item || 0)) / activeJob.progress.total))
      : 0
  )
  const overallPct = $derived(
    activeJob && activeJob.progress
      ? Math.min(100, Math.round(100 * activeJob.progress.fraction))
      : 0
  )
  const queueText = $derived(
    runningCount
      ? `${runningCount} job${runningCount === 1 ? '' : 's'} running${queuedCount ? `, ${queuedCount} queued` : ''} — summarising books`
      : queuedCount
        ? `${queuedCount} queued — waiting for a free slot`
        : 'queue empty — add a book to process'
  )

  // Task 00192 (reader: *"a meaningful status ultra concise below the progress bar describing what is
  // happening"*). The line under the two bars names the **stage**, in the reader's words — a verb and an
  // object, no percentage (the bars carry that), no file name (the row below carries it), no spinner words.
  // It is a **live region**, so the stage change is announced rather than silently redrawn.
  const statusText = $derived(activeJob ? statusFor(activeJob.progress) : '')

  // The opening rule, decided here and reported up: **the first job of a batch surfaces the bar**, once, and
  // not per job. Where the bar is already on screen — every width at or above 760 px — the call is inert,
  // because `pairOpen` only moves the pair below that breakpoint (§13). Below it the pair is a drawer, and a
  // job the reader cannot see is a job they have to go looking for, so the first job opens it.
  const props = $props()
  let wasRunning = $state(false)
  function announceStart(running) {
    if (running && !wasRunning) props.onstart?.()
    wasRunning = running
  }

  // Self-scheduling poll: brisk while a job runs, calm when idle. A plain flag
  // rather than reactive state, so the loop never chases its own writes.
  let polling = false
  onMount(() => {
    polling = true
    ;(async () => {
      while (polling) {
        try {
          jobs = (await listJobs()).jobs || []
        } catch {
          /* backend unreachable — retry on the next beat */
        }
        const busy = jobs.some((j) => j.status === 'running' || j.status === 'queued')
        announceStart(busy)
        await new Promise((r) => setTimeout(r, busy ? 1500 : 3000))
      }
    })()
  })
  onDestroy(() => {
    polling = false
  })
</script>

<section class="jobs-card" aria-label="Processing jobs">
  <div class="jobs-head">
    <h2 class="panel-title">Jobs</h2>
    <span class="jobs-count">{runningCount} running</span>
  </div>
  <div class="jobs-bar-row">
    <span class="jobs-label" id="jobs-chunks-label">Chunks</span>
    <div
      class="pbar"
      role="progressbar"
      aria-labelledby="jobs-chunks-label"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={chunkPct}
    >
      <div class="pbar-fill" style="width: {chunkPct}%"></div>
    </div>
    <span class="jobs-pct">{chunkPct}%</span>
  </div>
  <div class="jobs-bar-row">
    <span class="jobs-label" id="jobs-overall-label">Overall</span>
    <div
      class="pbar"
      role="progressbar"
      aria-labelledby="jobs-overall-label"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={overallPct}
    >
      <div class="pbar-fill" style="width: {overallPct}%"></div>
    </div>
    <span class="jobs-pct">{overallPct}%</span>
  </div>
  <!-- Task 00192: the status, **below the progress bars** and above the queue line, inside the
       measured ceiling (`lib/jobStages.js`: 148.8 px of card at 11 px, `MAX_CHARS = 25`). -->
  <p class="jobs-status" role="status" aria-live="polite">{statusText}</p>
  <p class="jobs-queue" aria-live="polite">{queueText}</p>
  {#if activeJob}
    <p class="jobs-stage" title={activeJob.progress ? activeJob.progress.detail || '' : ''}>
      {activeJob.file}{activeJob.progress ? ` — ${activeJob.progress.stage}` : ' — starting…'}
    </p>
  {/if}
  <!-- Task 00297 step 3: every job's stated position — status, estimate, elapsed,
       and what is queued ahead of it — so the queue the backend runs is the queue shown. -->
  {#if jobs.length}
    <ul class="jobs-list" aria-label="All jobs">
      {#each jobs as job}
        <li class="jobs-row">
          <span class="jobs-row-file" title={job.file}>{job.file}</span>
          <span class="jobs-row-state">{job.status}{job.status === 'queued' ? ` — ${job.queued_ahead === 0 ? 'next' : `${job.queued_ahead} ahead`}` : ''}{job.estimate_secs != null ? ` · est ${durationText(job.estimate_secs)}` : ''}{job.elapsed_secs != null ? ` · ${durationText(job.elapsed_secs)}` : ''}</span>
        </li>
      {/each}
    </ul>
  {/if}
</section>