<script>
  import NoteBubble from './NoteBubble.svelte'
  import { emptyLine, scopeLine, unattachedHeading } from '../lib/notes.js'
  // The routes belong to `lib/relay.js` (recurring `00002`, seam 2); the bar keeps the
  // sequence guard and the two lists.
  import { listStudyNotes, saveStudyNote, deleteStudyNote } from '../lib/relay.js'

  /**
   * Study Notes (task 00166). One component per concern, kept out of `Sidebar.svelte`
   * as the task asks: the input form, the list of bubbles, and the × delete button — the
   * card itself is `NoteBubble.svelte` since two lists render it (task 00196).
   *
   * Persistence is the relay's, not the browser's (`docs/UI_Preferences.md` §5) — every
   * note is written to `ui/data/study_notes.json` by `/api/study-notes`, so a note
   * survives a restart. A delete is a real delete on the store, not a UI-only hide.
   *
   * Task 00196 (reader: *"The study notes are not changing across different tabs.. is
   * there some linking problem?"*): **the bar shows the notes of the conversation on
   * screen, and says whose they are.** The bar re-reads the store whenever `conversation`
   * changes, the filter is the relay's (§5 puts the rule in the store and the routes, not
   * in a browser-side filter), and the scope line under the title names the conversation
   * so the bar can never silently carry another conversation's notes.
   *
   * Task 00167 (reader): the form sits at the **bottom** of the bar, shaped like the
   * chat composer — one input row with a `+` button beside it — and the notes list
   * takes the remaining height. The `+` is the composer's send button with the arrow
   * swapped for a plus: same shape, same colour, same hit target.
   */
  const props = $props()

  // Task 00183: the source line hands the anchor up, and `App.svelte` decides what to do
  // with it (`resolveAnchor`). A click on a note never reaches into ChatPane from here —
  // the scroll belongs to the pane that owns the scroll container.
  const onnavigate = $derived(props.onnavigate ?? (() => {}))

  // Which conversation the bar belongs to (task 00196). `null` is a real state — the
  // "New chat" slot, where nothing is open — and the bar reads it as *no conversation*,
  // never as the last one's notes.
  let conversation = $derived(props.conversation ?? null)
  // The open conversation's label, from `App.svelte` through `lib/labels.js`, so the
  // scope line and the tab strip name the same conversation the same way.
  let label = $derived((props.conversationLabel || '').trim())

  let notes = $state([])
  let unattached = $state([])
  let draft = $state('')
  let status = $state('')
  let leavingId = $state('')
  let input = $state(null)
  let listEl = $state(null)

  // A switch during an in-flight read must not land the previous conversation's notes:
  // the sequence number drops the stale answer instead of racing it.
  let loadSeq = 0

  async function load() {
    const seq = ++loadSeq
    try {
      const r = await listStudyNotes(conversation)
      if (!r.ok) throw new Error('study notes unreadable')
      const body = await r.json()
      if (seq !== loadSeq) return
      notes = body.notes || []
      unattached = body.unattached || []
    } catch {
      if (seq === loadSeq) {
        notes = []
        unattached = []
      }
    }
  }

  // The bar follows the conversation on screen. `conversation` is the only reactive read
  // here, so the effect re-runs on a tab switch and nowhere else.
  //
  // `docs/UI_Preferences.md` §2 needs no new animation for this: the notes already arrive on
  // `appear` at `--motion-enter` (the family table puts anything arriving there), and a
  // switch re-fills the list with the same arrival — one signature, one duration, no
  // second curve invented for a state change (`lib/motion.js`).
  $effect(() => {
    const id = conversation
    load()
    return id
  })

  // When the reader takes a note from a checkmarked block, ChatPane hands over an
  // anchor: the conversation, the message, the block, and the block's own text so
  // the note still reads if the conversation moves on.
  let anchor = $state(null)
  $effect(() => {
    const a = props.anchor
    if (a) {
      anchor = a
      if (input) input.focus()
    }
    return a
  })

  async function add() {
    const text = draft.trim()
    if (!text) return
    draft = ''
    status = ''
    try {
      // The conversation is sent, so the note lands in this bar and not in a flat list
      // for the whole app (task 00196). The relay falls back to the anchor's own
      // conversation when the field is missing.
      const r = await saveStudyNote({ text, anchor: anchor ?? null, conversation: conversation })
      if (!r.ok) {
        status = 'the note was not saved'
        draft = text
        return
      }
      const note = await r.json()
      // Put the new card where the store put it: the open conversation's list, or the
      // unattached group when nothing was open.
      if ((note.conversation ?? null) === conversation) notes = [...notes, note]
      else unattached = [...unattached, note]
      anchor = null
      // the new bubble arrives at the bottom of a growing list — bring it into view
      requestAnimationFrame(() => {
        if (listEl) listEl.scrollTop = listEl.scrollHeight
      })
    } catch {
      status = 'the note was not saved'
      draft = text
    }
  }

  // The exit runs on `--motion-exit` before the store is told, so the bubble leaves
  // on the signature and then actually goes.
  async function remove(id) {
    if (leavingId) return
    leavingId = id
    setTimeout(async () => {
      try {
        await deleteStudyNote(id)
      } catch { /* the store may be unreachable — drop it locally anyway */ }
      notes = notes.filter((n) => n.id !== id)
      unattached = unattached.filter((n) => n.id !== id)
      leavingId = ''
    }, 160)
  }

  function onKey(e) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault()
      add()
    }
  }
</script>

<section class="study-col" aria-labelledby="study-notes-title">
  <h2 class="panel-title" id="study-notes-title">Study Notes</h2>
  <!-- Task 00196: the bar names whose notes it is showing. This line is the fix for the
       reader's report — a bar that does not change across tabs is honest only if it says
       so, and a bar that does change is honest only if it says *of what*. -->
  <p class="note-scope" data-testid="note-scope">{scopeLine(label)}</p>

  <div class="note-list-wrap" bind:this={listEl}>
    <ul class="note-list" data-testid="note-list">
      {#each notes as n (n.id)}
        <NoteBubble note={n} leaving={leavingId === n.id} onnavigate={onnavigate} onremove={remove} />
      {/each}
    </ul>

    {#if !notes.length}
      <p class="panel-empty" data-testid="note-empty">{emptyLine(label)}</p>
    {/if}

    <!-- Task 00196: the notes that belong to no conversation — one taken with nothing open,
         and every stored note that predates the `conversation` field. They are listed here,
         labelled, in every bar, so none of them is hidden by a tab switch and none is
         dropped. The relay is what decides which notes these are; this is not a filter the
         client invents. -->
    {#if unattached.length}
      <div class="note-group" data-testid="note-group">
        <h3 class="note-group-title" id="note-group-title">{unattachedHeading(unattached.length)}</h3>
        <p class="panel-hint">Taken with no conversation open.</p>
        <ul class="note-list" aria-labelledby="note-group-title">
          {#each unattached as n (n.id)}
            <NoteBubble note={n} leaving={leavingId === n.id} onnavigate={onnavigate} onremove={remove} />
          {/each}
        </ul>
      </div>
    {/if}
  </div>

  <!-- Task 00167: the form is pinned to the bottom, shaped like the chat composer —
       one input row with a `+` button beside it. The `+` replaces "Add note": same
       shape, same hit target, a different glyph. -->
  <form class="note-form" onsubmit={(e) => { e.preventDefault(); add() }}>
    <label class="sr-only" for="note-input">New study note</label>
    <input
      id="note-input"
      class="note-input"
      type="text"
      bind:value={draft}
      bind:this={input}
      placeholder="Thoughts on topic…"
      onkeydown={onKey}
    />
    <button
      class="note-add-btn"
      type="submit"
      disabled={!draft.trim()}
      title="Add note"
      aria-label="Add note"
    >+</button>
  </form>

  {#if anchor}
    <p class="note-anchor" aria-live="polite">
      Attached to block {anchor.block + 1} of the answer.
      <button class="note-anchor-clear" type="button" onclick={() => { anchor = null }}>Detach</button>
    </p>
  {/if}
  <!-- task 00183: a click the app could not carry out says so here, in the bar it happened
       in, rather than as a scroll somewhere else. `role="status"` so it is announced. The
       reason comes down from `App.svelte` as a prop, and the save failure is this bar's own
       — the prop wins when both are set, so the reader is told what the click did. -->
  {#if props.status}<p class="panel-status" role="status">{props.status}</p>
  {:else if status}<p class="panel-status" role="status">{status}</p>{/if}
</section>
