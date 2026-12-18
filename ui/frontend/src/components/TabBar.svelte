<script>
  // Row 2 of the top chrome: the open tabs (task 0140), the transient "New chat"
  // tab while nothing is selected (task 0123), the archive button for the tabs
  // that do not fit, and `+` for a new chat. Closing a tab deletes the
  // conversation.
  //
  // The window is fitted, not scrolled: the parent owns which ids are open and
  // which are archived, and this component reports the bar's width and whether
  // the rendered strip still overflows, so the archive button appears exactly
  // when the tabs no longer fit.
  import { conversationLabel } from '../lib/labels.js'

  const props = $props()

  const TAB_BUDGET_PX = 168 // one tab's comfortable share of the strip

  let bar = $state(null)
  let width = $state(0)
  let archiveOpen = $state(false)

  const archived = $derived(
    props.archivedIds.map((id) => props.conversations.find((c) => c.id === id)).filter(Boolean)
  )

  // Measure the strip and tell the parent how much room there is. The observer
  // is torn down with the component; `width` is a plain read of clientWidth so
  // the effect does not chase its own writes.
  $effect(() => {
    const el = bar
    if (!el) return
    const report = () => {
      const w = el.clientWidth
      if (w && w !== width) {
        width = w
        props.onmeasure(Math.max(1, Math.floor(w / TAB_BUDGET_PX)))
      }
    }
    const ro = new ResizeObserver(report)
    ro.observe(el)
    report()
    return () => ro.disconnect()
  })

  // Still overflowing after the render? Give the parent one fewer tab to place.
  $effect(() => {
    const el = bar
    const w = width
    if (!el || !w) return
    const overflowed = el.scrollWidth > el.clientWidth + 1
    const id = props.activeId
    if (overflowed) props.onoverflow()
    if (id) {
      // the active tab is scrolled into view rather than left off-strip — the
      // "new chat auto-closes" symptom (task 0140)
      requestAnimationFrame(() => {
        const active = el.querySelector('.tab.active')
        if (active) active.scrollIntoView({ block: 'nearest', inline: 'nearest' })
      })
    }
    return () => [overflowed, w, id]
  })

  // Task 00201's measured break lived here: the wrapper measured the active tab's rect into
  // `--tab-break-left/right` and `styles/tabs.css` painted the desk line's break from them.
  // **Task 00229 took the line away** (`border-bottom: none` on `.chrome`), so there is no
  // line to break and no reader of those properties — the effect and the `wrap` binding went
  // with it. The wrapper element stays: it is the box the archive dropdown escapes into.

  // A tab carries the generic `Topic N` until the conversation has earned a real
  // title (task 0141, hash dropped by task 00148): N is the conversation's ordinal,
  // so the number is stable for the life of the conversation however many tabs are
  // open around it. The `#` went because it only restated the sequence.
  //
  // Task 00196 moved the rule into `lib/labels.js`: the Study Notes bar names the
  // conversation its notes belong to, and two surfaces naming one conversation have to
  // read the same label.
  const label = (c) => conversationLabel(c, props.conversations.indexOf(c) + 1)

  function closeTab(id) {
    const conv = props.conversations.find((c) => c.id === id)
    if (window.confirm(`Close "${conv ? label(conv) : id}"?`)) props.onclose(id)
  }
</script>

<div class="tabbar-wrap">
  <nav class="tabbar" bind:this={bar}>
    {#each props.visibleIds as id (id)}
      {@const c = props.conversations.find((x) => x.id === id)}
      {#if c}
        <!-- task 00183: the conversation id is on the tab so a probe — and any future reader
             of the DOM — can tell which tab opened which conversation. `title` carries the
             *label*, which is a `Topic N` placeholder until a title lands, so it cannot key
             a conversation. -->
        <button
          class="tab"
          class:active={c.id === props.activeId}
          onclick={() => props.onselect(c.id)}
          title={label(c)}
          data-conv-id={c.id}
        >
          <span class="tab-title">{label(c)}</span>
          <span
            class="tab-close"
            role="button"
            tabindex="0"
            onclick={(e) => { e.stopPropagation(); closeTab(c.id) }}>×</span>
        </button>
      {/if}
    {/each}
    {#if props.activeId === null}
      <button class="tab active" title="New chat">
        <span class="tab-title">New chat</span>
      </button>
    {/if}
    {#if archived.length}
      <button
        class="tab-archive"
        aria-label="Archived tabs ({archived.length})"
        aria-expanded={archiveOpen}
        title="Tabs that do not fit — open one to replace the oldest"
        onclick={() => { archiveOpen = !archiveOpen }}
      >
        <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" focusable="false">
          <rect x="1.5" y="3" width="13" height="3.5" rx="1" fill="currentColor" opacity="0.55" />
          <rect x="2.5" y="7.5" width="11" height="6" rx="1" fill="none" stroke="currentColor" stroke-width="1.3" />
        </svg>
      </button>
    {/if}
    <button class="tab-new" title="New chat" onclick={props.onnew}>+</button>
  </nav>

  <!-- outside the scroll container so the strip cannot clip it (task 0140) -->
  {#if archiveOpen && archived.length}
    <div class="archive-menu" role="menu" aria-label="Archived tabs">
      <p class="archive-title">Archived — pick one to replace the oldest open tab</p>
      {#each archived as c (c.id)}
        <button
          class="archive-row"
          role="menuitem"
          onclick={() => { archiveOpen = false; props.onselect(c.id) }}
          data-conv-id={c.id}
        >
          <span class="tab-title">{label(c)}</span>
        </button>
      {/each}
    </div>
  {/if}
</div>