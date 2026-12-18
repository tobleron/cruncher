<script>
  import { marked } from 'marked'
  import CommandPalette from './CommandPalette.svelte'
  import Uploader from './Uploader.svelte'
  import ModeDialog from './ModeDialog.svelte'
  import { scrollChatToBottom, revealBlock } from '../lib/stickToBottom.js'
  import { modeOf, levelOf } from '../lib/prompts.js'
  import { blockify, snippet } from '../lib/markdownBlocks.js'
  import { wordFromSelection, pronunciationText, lookupText } from '../lib/dictionary.js'

  // NOTE: props are read via property access, never destructured — destructured
  // props in Svelte 5 are snapshots, and `messages` is reassigned by the parent.
  const props = $props()

  let draft = $state('')
  let ta = $state(null)

  marked.setOptions({ breaks: true })

  // ---- the checkmark column (task 00165, UI_Preferences.md §9) ----
  // One mark per markdown block, one for the whole prompt. The marks live in a
  // left gutter of the same width on every row, so they form a single column
  // beside the chat window, and each mark sits at the first line of its own block.
  // `marked` stays imported for the options below; the split itself lives in
  // `lib/markdownBlocks.js`, which renders block by block.

  // Highlight is a Set of `"message:block"` keys — an inverted surface, not a new
  // colour, so every palette reads it.
  let highlighted = $state(new Set())
  let copiedBlock = $state('')

  // ---- the dictionary popup (task 00313) ----
  // A double-clicked word in the chat opens its definition over the word.
  // The popup is a conversation-family pop-in, not a menu-bar dialog: it
  // carries no blurred backdrop and takes the signature entrance in
  // `styles/chat.css`, and the design entry lands in `UI_Preferences.md`
  // when the branch lands.
  let dictionaryPopup = $state(null)

  function closeDictionary() {
    dictionaryPopup = null
  }

  function onDictionaryKey(event) {
    if (event.key === 'Escape') closeDictionary()
  }

  function onWordDoubleClick(event) {
    const selection = window.getSelection()
    const word = wordFromSelection(selection?.toString() ?? '')
    if (!word) return
    if (dictionaryPopup && dictionaryPopup.word.toLowerCase() === word.toLowerCase()) {
      closeDictionary()
      return
    }
    const rect = selection?.rangeCount ? selection.getRangeAt(0).getBoundingClientRect() : null
    const width = 340
    const x = Math.max(8, Math.min(rect?.left ?? event.clientX, window.innerWidth - width - 8))
    const y = Math.max(8, Math.min((rect?.bottom ?? event.clientY) + 8, window.innerHeight - 340))
    dictionaryPopup = { word, entry: null, error: '', x, y }
    fetch(`/api/dictionary?q=${encodeURIComponent(word)}`)
      .then(async (response) => response.json().catch(() => null))
      .then((body) => {
        if (dictionaryPopup?.word !== word) return
        dictionaryPopup = {
          ...dictionaryPopup,
          entry: body?.found ? body.entry : null,
          error: lookupText(body),
        }
      })
      .catch(() => {
        if (dictionaryPopup?.word !== word) return
        dictionaryPopup = { ...dictionaryPopup, error: lookupText(null) }
      })
  }

  function blockKey(messageIndex, blockIndex) {
    return `${messageIndex}:${blockIndex}`
  }

  // Task 00183: a handle the app drives. The note's anchor names a message and a block,
  // and this component owns both the scroll container and the keys, so the scroll is a
  // function *it* exposes rather than a DOM the notes bar reaches into.
  export function reveal(messageIndex, blockIndex) {
    return revealBlock(messageIndex, blockIndex)
  }

  function toggleHighlight(messageIndex, blockIndex) {
    const key = blockKey(messageIndex, blockIndex)
    const next = new Set(highlighted)
    if (next.has(key)) next.delete(key)
    else next.add(key)
    highlighted = next
  }

  // The note hook: task 00166 hangs the Study Notes pane off this. It fires with
  // the message and the block so a note can carry an anchor, not only text.
  function takeNote(messageIndex, blockIndex, text) {
    if (props.onnote) props.onnote({ message: messageIndex, block: blockIndex, text })
  }

  function markLabel(kind, text, position, total) {
    const what = snippet(text) || 'an empty block'
    return `Mark ${what} (${kind}, ${position} of ${total})`
  }


  // ---- answer extraction (task 0127) ----

  // Persisted content can still carry <think>…</think> tags (older streams);
  // live `reasoning_content` feeds the sidebar bubbles instead (task 0125).
  const THINK_OPEN = '<think>'
  const THINK_CLOSE = '</think>'

  function splitThink(content) {
    if (!content) return content || ''
    const open = content.indexOf(THINK_OPEN)
    if (open === -1) return content
    const close = content.indexOf(THINK_CLOSE, open)
    if (close === -1) return ''
    return content.slice(close + THINK_CLOSE.length).replace(/^\s+/, '')
  }

  function isStreaming(i) {
    return (
      props.busy &&
      i === props.messages.length - 1 &&
      props.messages[i] &&
      props.messages[i].role === 'assistant'
    )
  }

  // ---- the answer settings dialog (task 00164) ----
  // The pair is no longer a box beside the prompt: a processor-icon button opens a centred
  // dialog, and the dialog writes the chosen pair back through the same `onmode` /
  // `onlevel` handlers the parent already owns. Cancel leaves both untouched.
  let dialogOpen = $state(false)
  let modeBtn = $state(null)

  function applyPair(pair) {
    if (pair) {
      props.onmode(pair.mode)
      props.onlevel(pair.level)
    }
    dialogOpen = false
  }

  function openDialog() {
    dialogOpen = true
  }

  // ---- composer ----

  function autosize() {
    const el = ta
    if (!el) return
    el.style.height = 'auto'
    el.style.height = Math.min(el.scrollHeight, 200) + 'px'
  }

  $effect(() => {
    const value = draft
    autosize()
    return value // dependency: keep the effect re-running on edits
  })

  // Sending while a reply is streaming queues the prompt rather than blocking it
  // (task 0133): the parent marks the bubble and answers it in turn.
  function submit() {
    const text = draft.trim()
    if (!text) return
    draft = ''
    // edit-and-resend (task 0129): the parent truncates the conversation from
    // this message on before appending the new prompt.
    const from = editIdx === -1 ? null : editIdx
    editIdx = -1
    props.onsend(text, from)
  }

  function onKey(e) {
    if (paletteVisible) {
      paletteKey(e)
      return
    }
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault()
      submit()
    }
  }

  // ---- slash commands (task 0128) ----

  const COMMANDS = [
    ['rewind', 'Rewind to a previous message'],
    ['fork', 'Fork from a message into a new chat'],
  ]
  let paletteCmd = $state(null) // null | 'rewind' | 'fork'
  let paletteDismissed = $state(false)
  let sel = $state(0)

  const paletteVisible = $derived(
    draft.length > 0 && /^\/[a-z]*$/.test(draft) && !paletteDismissed
  )

  const paletteItems = $derived(
    paletteCmd
      ? props.messages.map((m, i) => ({
          key: 'm' + i,
          label: (m.role === 'user' ? 'You: ' : 'Model: ') + (m.content || '').slice(0, 60),
          index: i,
        }))
      : COMMANDS.filter(([id]) => id.startsWith(draft.replace(/^\//, ''))).map(([id, label]) => ({
          key: id,
          label: `/${id} — ${label}`,
          command: id,
        }))
  )

  // keep the selection inside the list when it changes
  $effect(() => {
    const n = paletteItems.length
    if (sel > n - 1) sel = Math.max(0, n - 1)
    return n
  })

  // a fresh draft re-arms the palette after Esc
  $effect(() => {
    paletteDismissed = false
    return draft
  })

  function paletteKey(e) {
    const n = paletteItems.length
    if (!n) return
    if (e.key === 'ArrowDown') {
      e.preventDefault()
      sel = (sel + 1) % n
    } else if (e.key === 'ArrowUp') {
      e.preventDefault()
      sel = (sel - 1 + n) % n
    } else if (e.key === 'Enter') {
      e.preventDefault()
      palettePick(paletteItems[sel])
    } else if (e.key === 'Escape') {
      e.preventDefault()
      paletteDismissed = true
    }
  }

  function palettePick(item) {
    if (!item) return
    if (item.command) {
      paletteCmd = item.command
      sel = 0
    } else {
      props.oncommand(item.command ?? paletteCmd, item.index)
      paletteCmd = null
      draft = ''
    }
  }

  // ---- message actions (task 0129) ----
  // Hover a sent prompt to copy / edit / delete it. Copy swaps its icon for a
  // check for ~1.5 s; edit loads the text back into the composer so re-sending
  // truncates the conversation from that message on; delete animates the whole
  // block out, then asks the parent to truncate and persist.
  let copiedIdx = $state(-1)
  let editIdx = $state(-1)
  let leavingFrom = $state(-1)

  // One clipboard path for both sides: the tick lasts ~2.5 s (task 0134).
  function writeToClipboard(i, text) {
    navigator.clipboard
      .writeText(text)
      .then(() => {
        copiedIdx = i
        setTimeout(() => {
          if (copiedIdx === i) copiedIdx = -1
        }, 2500)
      })
      .catch(() => { /* clipboard unavailable — leave the icon as it was */ })
  }

  function copyMsg(i) {
    writeToClipboard(i, props.messages[i]?.content || '')
  }

  // A checkmarked block copies the block, on the same clipboard path and for the
  // same tick as the message-level copy above. `copiedBlock` is keyed rather than
  // indexed, because one message now has many copyable pieces.
  function copyBlock(key, text) {
    navigator.clipboard
      .writeText(text || '')
      .then(() => {
        copiedBlock = key
        setTimeout(() => {
          if (copiedBlock === key) copiedBlock = ''
        }, 2500)
      })
      .catch(() => { /* clipboard unavailable — leave the icon as it was */ })
  }

  // The model's reply copies as the answer it reads as — `splitThink` strips the
  // <think> block a persisted stream may still carry (task 0136).
  function copyAnswer(i) {
    writeToClipboard(i, splitThink(props.messages[i]?.content) || '')
  }

  function editMsg(i) {
    draft = props.messages[i]?.content || ''
    editIdx = i
    if (ta) ta.focus()
  }

  function deleteMsg(i) {
    if (leavingFrom !== -1 || props.busy) return
    leavingFrom = i
    setTimeout(() => {
      props.ondelete(i)
      leavingFrom = -1
    }, 300)
  }

  // clearing the composer by hand drops any pending edit
  $effect(() => {
    if (!draft.trim()) editIdx = -1
    return draft
  })

  function buttonClick() {
    if (props.busy) props.onstop()
    else submit()
  }

  // Task 00193: a book's summaries priming is a stored `system` message — it
  // rides every request (App's reply sends the stored history verbatim) but
  // is never rendered. Visible count drives the hero/prompting state.
  const visibleCount = $derived(props.messages.filter((m) => m.role !== 'system').length)

  $effect(() => {
    const len = props.messages.length
    // follow the newest message only while the reader is pinned to the bottom
    // (task 0137) — a growing conversation must not drag them back down
    requestAnimationFrame(scrollChatToBottom)
    return len // dependency: scroll whenever the message list grows
  })
</script>

<!-- The square **is** the chat window, and the composer sits inside it (task 00166).
     Two boxes side by side could not agree: the window's width is derived from its
     height, so a sibling composer at the column width came out wider and off-centre
     against it. One box, one width, no drift. -->
<div class="chat-window">
<div class="chat-scroll">
  <!-- empty state -->
  {#if !visibleCount}
    {#if props.bookPrompt}
      <!-- task 00193: an opened book prompts from the middle of the window —
           its title over the one question, until the first exchange lands.
           task 00215: the level the open is at, under the title — `bookPromptOf` decides it from
           the payload's `source`, so a book with no summaries says so instead of passing its
           chapters off as a summary. -->
      <div class="hero book-hero">
        <p class="book-hero-title">{props.bookPrompt.title}</p>
        <p class="book-hero-level">{props.bookPrompt.level}</p>
        <h1>What would you like to ask about?</h1>
      </div>
    {:else}
      <!-- task 00156: the heading is "Stay sharp." with no slogan under it. The removed
           line carried the backend status, which still reaches the reader through the
           settings panel (/api/health) and the sidebar's connection dot. -->
      <div class="hero">
        <h1>Stay sharp.</h1>
      </div>
    {/if}
  {:else}
    <div class="chat-column">
      {#each props.messages as m, i (i)}
        {#if m.role !== 'system'}
        <div class="msg {m.role}" class:leaving={leavingFrom !== -1 && i >= leavingFrom}>
          {#if m.role === 'user'}
            <!-- the prompt is one block: one mark for the whole bubble (task 00165) -->
            <!-- task 00183: the key is also the anchor a note carries, so the row is findable -->
            <div class="block-row" data-block-key={blockKey(i, 0)}>
              <div class="mark-col">
                <button
                  class="check-btn"
                  class:marked={highlighted.has(blockKey(i, 0))}
                  aria-pressed={highlighted.has(blockKey(i, 0))}
                  title="Highlight, copy or take a note"
                  aria-label={markLabel('prompt', m.content, 1, 1)}
                  onclick={() => toggleHighlight(i, 0)}
                >
                  <svg viewBox="0 0 16 16" width="13" height="13" aria-hidden="true" focusable="false">
                    <circle cx="8" cy="8" r="6.5" fill="none" stroke="currentColor" stroke-width="1.4" />
                    <path d="M5 8.2l2.1 2.1L11 5.9" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
                  </svg>
                </button>
              </div>
              <div class="user-stack">
                <div class="bubble-user" class:marked={highlighted.has(blockKey(i, 0))} ondblclick={onWordDoubleClick}>{m.content}</div>
                {#if m.queued}<span class="queued-chip">Queued</span>{/if}
                <!-- actions sit under the bubble (task 0134): faint at rest, solid
                     on hover or keyboard focus, so they never blink out of view -->
                <div class="msg-actions">
                  <button class="icon-btn" title="Copy" aria-label="Copy prompt" onclick={() => copyMsg(i)}>
                    {copiedIdx === i ? '✓' : '⧉'}
                  </button>
                  <button class="icon-btn" title="Edit and resend" aria-label="Edit and resend" onclick={() => editMsg(i)}>✎</button>
                  <button class="icon-btn" title="Delete from here" aria-label="Delete from here" onclick={() => deleteMsg(i)}>🗑</button>
                </div>
              </div>
            </div>
          {:else}
            {@const answer = splitThink(m.content)}
            {@const blocks = answer ? blockify(answer) : []}
            <!-- Task 00225: a cut turn renders **even with nothing answered**. A token cap can bind
                 entirely inside the reasoning phase — measured on this model: caps of 120 / 250 / 400
                 tokens all returned `content = 0` against `finish_reason: "length"`, and 460 returned
                 480 characters in one run and 117 in another — so "no answer" is a real ending, not an
                 empty one. The stack is keyed on the flag as well as on the answer, and the word is the
                 one thing a reader cannot otherwise see. -->
            {#if answer || isStreaming(i) || m.truncated || m.stopped}
              <div class="assistant-stack">
                <div class="assistant">
                  <!-- one mark per block, in document order, each at the first line
                       of its own block (task 00165 / UI_Preferences.md §9) -->
                  {#each blocks as b, bi}
                    {@const key = blockKey(i, bi)}
                    <!-- task 00183: the key is also the anchor a note carries, so the row is findable -->
                    <div class="block-row" data-block-key={key}>
                      <div class="mark-col">
                        <button
                          class="check-btn"
                          class:marked={highlighted.has(key)}
                          aria-pressed={highlighted.has(key)}
                          title="Highlight, copy or take a note"
                          aria-label={markLabel(b.kind, b.text, bi + 1, blocks.length)}
                          onclick={() => toggleHighlight(i, bi)}
                        >
                          <svg viewBox="0 0 16 16" width="13" height="13" aria-hidden="true" focusable="false">
                            <circle cx="8" cy="8" r="6.5" fill="none" stroke="currentColor" stroke-width="1.4" />
                            <path d="M5 8.2l2.1 2.1L11 5.9" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
                          </svg>
                        </button>
                      </div>
                      <div class="block-body" class:marked={highlighted.has(key)} ondblclick={onWordDoubleClick}>
                        {@html b.html}
                        <!-- the two actions a mark exists for, reached the same way
                             `.msg-actions` is: faint at rest, solid on hover or focus -->
                        <!-- Task 00176: the tooltip is two words — `Copy`, `Note it` — while the
                             `aria-label` keeps naming *which* block. The spoken name and the
                             visible hint are separate decisions, and `aria-label` overrides
                             `title`, so both can be right at once. -->
                        <span class="block-tools">
                          <button
                            class="block-tool"
                            title="Copy"
                            aria-label={`Copy block ${bi + 1} of ${blocks.length}`}
                            onclick={() => copyBlock(key, b.text)}
                          >{copiedBlock === key ? '✓' : '⧉'}</button>
                          <button
                            class="block-tool"
                            title="Note it"
                            aria-label={`Take a note about block ${bi + 1} of ${blocks.length}`}
                            onclick={() => takeNote(i, bi, b.text)}
                          >✎</button>
                        </span>
                      </div>
                    </div>
                  {/each}
                  {#if isStreaming(i) && !answer}
                    <span class="cursor"></span>
                  {/if}
                </div>
                <!-- copy on the model's reply (task 0136), placed by the same rule
                     as the prompt's actions (task 0134): below the answer, faint at
                     rest, solid on hover or focus — and never mid-stream -->
                {#if answer && !isStreaming(i)}
                  <div class="msg-actions">
                    <button class="icon-btn" title="Copy" aria-label="Copy answer" onclick={() => copyAnswer(i)}>
                      {copiedIdx === i ? '✓' : '⧉'}
                    </button>
                  </div>
                {/if}
                <!-- Task 00225: the answer says how it ended when the ending is not a clean
                     one. `truncated` is the backend's own `finish_reason: "length"` — a token cap
                     cut it — and `stopped` is the reader pressing Stop. A `stop` or `null` ending
                     needs no line, because that is the model closing the turn, and the label is
                     the one thing a reader cannot otherwise see. -->
                {#if !isStreaming(i) && (m.truncated || m.stopped)}
                  <p class="msg-truncated" role="status">
                    <!-- one whole sentence per branch: a leading space after `{:else}` is trimmed,
                         and the first probe read "token limitbefore any answer arrived." -->
                    {#if m.truncated}
                      {#if answer}Cut off at the token limit — the answer is incomplete.{:else}Cut off at the token limit before any answer arrived.{/if}
                    {:else}
                      {#if answer}Stopped by you — the answer is incomplete.{:else}Stopped by you before any answer arrived.{/if}
                    {/if}
                  </p>
                {/if}
              </div>
            {/if}
          {/if}
        </div>
        {/if}
      {/each}
      {#if props.error}
        <!-- The sheet's own error line, not a hand-picked hex: every other error in the app is
             `.panel-error` (`menubar.css`) and carries `role="alert"`, so a failed send is no
             longer silent to assistive technology (recurring 00006, from 00003). -->
        <p class="panel-error" role="alert">{props.error}</p>
      {/if}
    </div>
  {/if}
</div>

<!-- inside the square: the composer is part of the window, not a sibling of it -->
<div class="composer-wrap">
  <div class="composer-inner">
    <CommandPalette
      visible={paletteVisible}
      command={paletteCmd}
      items={paletteItems}
      sel={sel}
      onpick={palettePick}
    />
    {#if props.queued > 0}
      <p class="queue-hint" aria-live="polite">
        {props.queued} prompt{props.queued === 1 ? '' : 's'} queued — answered after the current reply
      </p>
    {/if}
    <!-- Task 00164: the pair leaves the composer entirely. The box is replaced by one
         processor-icon button that opens the centred dialog below; the prompt card holds
         only the clip, the textarea and the send button. The button carries the pair it
         would apply, so the next answer is legible before it is sent, and the row stays
         bottom-aligned (task 0143) so a long prompt grows the textarea upward. -->
    <div class="composer-row">
      <button
        class="mode-btn"
        class:set={props.mode !== 'neutral' || props.level !== 'neutral'}
        bind:this={modeBtn}
        aria-haspopup="dialog"
        aria-label={`Answer settings: ${modeOf(props.mode).label} · ${levelOf(props.level).label}`}
        title={`Answer settings — ${modeOf(props.mode).label} · ${levelOf(props.level).label}`}
        onclick={openDialog}
      >
        <!-- a processor: a die with its pins (task 00164) -->
        <svg viewBox="0 0 24 24" width="17" height="17" aria-hidden="true" focusable="false"
             fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
          <rect x="7" y="7" width="10" height="10" rx="1.5" />
          <path d="M10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4" />
        </svg>
      </button>
      <div class="composer">
        <!-- task 00149: the paper clip sits at the head of the prompt card, so the
             row reads [ ⚙ processor ] [ 📎 prompt ↑ ] -->
        <Uploader />
        <textarea
          bind:value={draft}
          bind:this={ta}
          rows="1"
          placeholder="Message the model…"
          onkeydown={onKey}
        ></textarea>
        <button
          class="send-btn"
          class:stop={props.busy}
          disabled={!props.busy && !draft.trim()}
          title={props.busy ? 'Stop' : 'Send'}
          onclick={buttonClick}
        >
          <span>{props.busy ? '■' : '↑'}</span>
        </button>
      </div>
    </div>
  </div>
</div>
</div>

<svelte:window onkeydown={onDictionaryKey} />

{#if dictionaryPopup}
  <div
    class="dictionary-popover"
    role="dialog"
    aria-label={`Dictionary definition of ${dictionaryPopup.word}`}
    style="left:{dictionaryPopup.x}px; top:{dictionaryPopup.y}px"
  >
    <div class="dictionary-head">
      <strong>{dictionaryPopup.entry?.headword ?? dictionaryPopup.word}</strong>
      {#if dictionaryPopup.entry && pronunciationText(dictionaryPopup.entry.pronunciation)}
        <span class="dictionary-pron">{pronunciationText(dictionaryPopup.entry.pronunciation)}</span>
      {/if}
      {#if dictionaryPopup.entry?.pos?.length}
        <span class="dictionary-pos">{dictionaryPopup.entry.pos.join(', ')}</span>
      {/if}
      <button class="dictionary-close" aria-label="Close definition" onclick={closeDictionary}>×</button>
    </div>
    {#if dictionaryPopup.error}
      <p class="dictionary-miss">{dictionaryPopup.error}</p>
    {:else if dictionaryPopup.entry}
      {#each dictionaryPopup.entry.blocks.filter((block) => block.kind !== 'header') as block}
        <p class="dictionary-block" data-kind={block.kind}>{block.text}</p>
      {/each}
    {:else}
      <p class="dictionary-miss">Looking up…</p>
    {/if}
  </div>
{/if}

<!-- The dialog is rendered beside the composer, not inside it, so its backdrop covers the
     whole window and the card centres on the screen (task 00164). `trigger` is the button
     that opened it: focus goes back there when the dialog closes. -->
<ModeDialog
  open={dialogOpen}
  trigger={modeBtn}
  mode={props.mode}
  level={props.level}
  onapply={applyPair}
  oncancel={() => { dialogOpen = false }}
/>