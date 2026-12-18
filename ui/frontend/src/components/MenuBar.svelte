<script>
  // The top chrome's tool group (task 0122, then task 00164, then task 00179 which retired the
  // File text menu).
  //
  // **Task 00220 (reader):** five of the six icons left this bar — *"move the icons in the top menu
  // bar below the cruncher of the jobs side-bar with the exception of the magnifier"* — and are now
  // `components/ToolRail.svelte`, in the Jobs bar under the wordmark. What stays here is the
  // **magnifier**, and the reason it stays is the reason the task keeps it: it is the one continuous
  // action and the one that changes what is on screen, so it stays in the chrome a reader reaches
  // for while reading.
  //
  // The cards moved with their buttons, so this component owns the search card and nothing else:
  // a control and what it opens belong to one component. Task 00167's rule still holds for it —
  // every icon opens a **centred dialog** over a blurred backdrop (`UI_Preferences.md` §1).
  import Dialog from './Dialog.svelte'
  // The route belongs to `lib/relay.js` (recurring `00002`, seam 2): the search card keeps the state
  // and decides what a failed search means, and the URL is written once.
  import { searchDocuments } from '../lib/relay.js'

  const props = $props()

  let open = $state(null) // null | 'search'
  let trigger = $state(null)

  function closeMenu() {
    open = null
    const el = trigger
    trigger = null
    if (el) el.focus()
  }

  function openMenu(id, el) {
    if (open === id) { closeMenu(); return }
    trigger = el
    open = id
  }

  // Escape is the frame's now (task 00167 / 00179): `Dialog.svelte` owns it for every card, so
  // the bar keeps no `onkeydown` of its own.

  // ---- search (cross-document, ranked by `crates/chat`) ----
  let query = $state('')
  let results = $state(null)
  let searching = $state(false)
  async function runSearch() {
    if (!query.trim()) return
    searching = true
    results = null
    try {
      results = await searchDocuments(query.trim())
    } catch (e) {
      results = { error: String(e.message || e), results: [] }
    }
    searching = false
  }
</script>

<!-- Task 00179: the group is the right half of the chrome panel (`styles/layout.css`,
     `.chrome`); the panel's own left border is the separator between it and the tabs. -->
<nav class="menu-right" aria-label="Tools">
  <!-- Task 00164: Search first — it is the control a reader reaches for most often, and it is the
       one that changes what is on screen. Every icon carries `aria-label` and `title`, so the
       picture still names itself. -->
  <button
    class="menu-icon"
    class:open={open === 'search'}
    aria-label="Search"
    aria-expanded={open === 'search'}
    aria-haspopup="dialog"
    title="Search"
    onclick={(e) => openMenu('search', e.currentTarget)}
  >
    <!-- a magnifier: the lens and its handle (task 00164) -->
    <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"
         fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
      <circle cx="10.5" cy="10.5" r="6.5" />
      <path d="M15.4 15.4 21 21" />
    </svg>
  </button>
</nav>

<!-- Task 00167: the icon opens a centred dialog over a blurred backdrop. The frame
     (`Dialog.svelte`) owns the backdrop, the centring, the focus trap, Escape/backdrop
     cancel and the focus return; the block below is only the card content. -->

{#if open === 'search'}
  <Dialog open title="dialog-search" trigger={trigger} oncancel={closeMenu} slotClass="menu-dialog search">
    <h2 id="dialog-search">Search</h2>
    <div class="panel-search">
      <input class="panel-input" placeholder="Search all documents…"
             aria-label="Search all documents"
             bind:value={query}
             onkeydown={(e) => { if (e.key === 'Enter') runSearch() }} />
      <button class="panel-action" disabled={searching} onclick={runSearch}>
        {searching ? 'Searching…' : 'Search'}
      </button>
    </div>
    {#if results}
      {#if results.error}<p class="panel-error" role="alert">{results.error}</p>{/if}
      <ul class="panel-list">
        {#each results.results || [] as r (r.chunk + r.name)}
          <li class="panel-row">
            <span class="row-title" title={r.snippet}>{r.name} · {r.chunk}</span>
            <span class="row-meta">{r.page_range ? `pp. ${r.page_range.join('–')}` : ''}</span>
          </li>
        {/each}
      </ul>
      {#if !results.results?.length}<p class="panel-empty" aria-live="polite">No matches.</p>{/if}
    {/if}
  </Dialog>
{/if}