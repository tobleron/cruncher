<script>
  // Task 00294 step 3: one book's subjects — the list the reader picks from.
  //
  // A separate component and not more rows in `LibraryDialog.svelte` because it is a second concern: a
  // different list, a different read. The card keeps the frame (§1 — one centred dialog over a blurred
  // background) and says which book it is showing; this says which subject, and opens it.
  //
  // **An open lands on the chapter the subject was read from**, carrying the subject's own page range in
  // the heading. That is the archive's granularity and not a shortcut: a chunk is the whole outline entry
  // and nothing is split at ingest (`AGENTS.md` → *Chunking Strategy*), so there is no page-level slice of
  // the book to serve. The set is a rebuildable artefact — `crunch --keypoints-entry <book>` writes it — so
  // a book without one is a state the card shows, not a failed request.
  import { readKeypoints } from '../lib/relay.js'
  import { headingOf, measureOf, pageLabel } from '../lib/subjects.js'

  const props = $props()

  let set = $state(null)
  let error = $state('')

  // Re-read on every book the card is pointed at: the reader may have run the keypoint pass since.
  $effect(() => {
    load()
    return props.name
  })

  async function load() {
    error = ''
    set = null
    try {
      set = await readKeypoints(props.name)
    } catch (e) {
      error = String(e.message || e)
    }
  }
</script>

{#if set}<p class="panel-status" role="status">{measureOf(set)}</p>{/if}
{#if error}<p class="panel-error" role="alert">{error}</p>{/if}
{#if !set && !error}<p class="panel-empty">No subject set for this book yet.</p>{/if}

<div class="panel-actions">
  <button class="panel-action ghost" type="button" onclick={props.onback}>Back to the books</button>
</div>

<!-- No key block: the endpoint repeats a title twice in a set of 70 (measured), and a keyed list needs
     each key to be unique, so the position is what identifies a row. -->
<ul class="panel-list">
  {#if set}
    {#each set.keypoints as k, index}
      <!-- The same row family the book list uses, so the two lists behave alike (§2). The page range sits
           where the Search card puts it — `pp. a–b` as row meta — because that is where the app already
           reads a page range from. -->
      <li class="row-cell" data-subject={index}>
        <button
          class="panel-row"
          type="button"
          aria-label={`Open ${headingOf(k)}`}
          title={k.chapter || props.name}
          onclick={() => props.onopen(props.name, { index, title: k.title, pages: k.pages })}
        >
          <span class="row-title">{k.title}</span>
          <span class="row-meta">{pageLabel(k)}</span>
          {#if !k.resolves}<span class="row-badge">unplaced</span>{/if}
        </button>
      </li>
    {/each}
  {/if}
</ul>