<script>
  // Task 00178 / 00233: the library card — one component per tool rail id.
  //
  // The list is read on open, and opening a book leaves the bar: the card is dismissed first so it
  // is not left sitting over the conversation that is about to appear (task 00178). The frame owns
  // the backdrop, the centring, the focus trap and the focus return (§1).
  //
  // Task 00245 adds the one thing the archive could always do and the UI could not: ask for the
  // summaries of a book it already holds. Why an upload cannot do it, and what a run costs, are
  // written once — `README.md` next to the summarising settings, and at the handler
  // (`ui/src/jobs.rs`, `summarise`) — so this is only the part the card owns: the trigger, and
  // following the run to its end.
  import { readLibrary, summariseEntry } from '../lib/relay.js'
  // The poll is `lib/jobPoll.js` (recurring `00002`): the composer's upload runs the same loop.
  import { watchJob } from '../lib/jobPoll.js'
  import Dialog from './Dialog.svelte'
  // Task 00294 step 3: the subjects of one book, which are a second concern and not more rows here.
  import Keypoints from './Keypoints.svelte'

  const props = $props()

  let entries = $state([])
  let libraryError = $state('')
  /** Entry names with a summarising run going: the row shows it instead of the trigger. */
  let started = $state([])
  /** What a start reported — a refusal is a state, not a crash. */
  let notice = $state('')
  /** The book whose subjects are on screen, `''` for the list of books (task 00294). */
  let subjectsOf = $state('')

  // Re-read on every opening: the reader may have processed another book since.
  $effect(() => {
    loadLibrary()
    return props.open
  })

  // No poll survives the component: a summarising run outlives the card, and when the card is gone
  // nothing is left polling for it — the job board polls the run on its own.
  let watcher = null
  $effect(() => () => watcher?.stop())

  async function loadLibrary() {
    libraryError = ''
    try {
      entries = ((await readLibrary()).entries) || []
    } catch (e) {
      libraryError = String(e.message || e)
    }
  }

  // `oncancel` is the rail's close, so the focus return and the discard guard are the same ones
  // every other card runs; the book then opens into the chat.
  function openBook(name) {
    props.oncancel()
    props.onopen(name)
  }

  /**
   * Open one subject of one book (task 00294 step 3). Same order as `openBook` — the card is dismissed
   * before the conversation appears — and the same `onopen`, widened: a second argument says the open is
   * at a subject and not at the whole book, so `App.svelte` reads the subject's chapter instead.
   */
  function openSubject(name, subject) {
    props.oncancel()
    props.onopen(name, subject)
  }

  /**
   * Start a summarising run for one entry and follow it to its end.
   *
   * The poll is bounded by the card: it stops when the run leaves `running` and re-reads the list,
   * which is where the `summary` badge comes from. A run that fails publishes nothing (`00217`), so
   * the row simply keeps its trigger and the job board carries the exit code — no state is invented
   * here for a failure.
   */
  async function askForSummaries(name) {
    notice = ''
    try {
      const job = await summariseEntry(name)
      if (job.conflict) {
        notice = `A run is already going for ${name}.`
        return
      }
      started = [...started, name]
      refocusRow(name)
      watcher?.stop()
      watcher = watchJob(job.id, {
        onSettled: async () => {
          started = started.filter((n) => n !== name)
          await loadLibrary()
          refocusRow(name)
        },
      })
    } catch (e) {
      notice = String(e.message || e)
    }
  }

  /**
   * Put the focus back on the row's own control after the row changes under the reader (recurring
   * `00003`). Both transitions remove the element the click landed on — the trigger becomes a badge
   * when a run starts, and the badge becomes the `summary` badge when it lands — and an element that
   * leaves the DOM drops `activeElement` to `<body>`, from which Tab walks out past the card: the
   * trap in `Dialog.svelte:54` only re-wraps at the first and the last control.
   *
   * The query runs on the next frame because Svelte flushes after the current task, so the new
   * markup is what is being looked for. Entry names carry no quote or backslash (they are archive
   * directory names), so the attribute selector needs no escaping.
   */
  function refocusRow(name) {
    requestAnimationFrame(() => {
      document.querySelector(`[data-entry="${name}"]`)?.querySelector('.panel-row')?.focus()
    })
  }
</script>

<Dialog open title="dialog-library" trigger={props.trigger} oncancel={props.oncancel} slotClass="menu-dialog library">
  <h2 id="dialog-library">Library</h2>
  <!-- Task 00294 step 3: the card shows one book's subjects in place of the list of books. The frame, the
       title and the close stay the card's (§1), so this is a drill-down inside one dialog and not a second
       one over the same blurred background. -->
  {#if subjectsOf}
    <Keypoints name={subjectsOf} onopen={openSubject} onback={() => { subjectsOf = '' }} />
  {:else}
  {#if libraryError}<p class="panel-error" role="alert">{libraryError}</p>{/if}
  {#if notice}<p class="panel-status" role="status">{notice}</p>{/if}
  {#if !entries.length && !libraryError}
    <p class="panel-empty">Nothing processed yet — attach a book with the paper clip in the composer.</p>
  {/if}
  <!-- Task 00178 (reader: "does not allow clicking on any of the books to load it"): the rows were
       `<li>` with no handler at all, so nothing was reachable — not by pointer and not by keyboard.
       Each is a real `<button>` carrying the document's own name. -->
  <!-- Task 00245: a row the reader can act on holds two buttons side by side, so the row is a `<li>`
       with the open button and the trigger as siblings — a `<button>` inside the open `<button>` is
       not valid markup and would take the click. -->
  <ul class="panel-list">
    {#each entries as e (e.name)}
      <li class="row-cell" data-entry={e.name}>
        <button
          class="panel-row"
          type="button"
          aria-label={`Open ${e.name} — ${e.chunks} chunks`}
          title={e.name}
          onclick={() => openBook(e.name)}
        >
          <span class="row-title">{e.name}</span>
          <span class="row-meta">{e.chunks} chunks</span>
          {#if e.has_summary}<span class="row-badge">summary</span>{/if}
        </button>
        <!-- Task 00294 step 3: the subjects trigger sits on the rows that carry a set and nowhere else,
             on the same shape the summary badge uses — `has_keypoints` is the entry's own artefact, and a
             book without one is normal because the file is rebuildable. -->
        {#if e.has_keypoints}
          <button
            class="panel-row-action"
            type="button"
            aria-label={`Subjects of ${e.name} — pick a topic to open`}
            title={`Open one of ${e.name}'s subjects`}
            onclick={() => { subjectsOf = e.name }}
          >
            Subjects
          </button>
        {/if}
        <!-- The trigger is on the rows that lack one and only there: a book that already has
             summaries would have them overwritten, which is a decision of its own (00245 → Notes). -->
        {#if !e.has_summary}
          {#if started.includes(e.name)}
            <!-- A live region, so the state is announced rather than silently redrawn
                 (recurring `00003`): the trigger the reader pressed is replaced by this. -->
            <span class="row-badge" role="status">summarising…</span>
          {:else}
            <button
              class="panel-row-action"
              type="button"
              aria-label={`Summarise ${e.name} — run the summariser over this entry`}
              title={`Run the summariser over ${e.chunks} chunks`}
              onclick={() => askForSummaries(e.name)}
            >
              Summaries
            </button>
          {/if}
        {/if}
      </li>
    {/each}
  </ul>
  {/if}
</Dialog>