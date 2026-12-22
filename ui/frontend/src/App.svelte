<script>
  import { onMount } from 'svelte'
  import Sidebar from './components/Sidebar.svelte'
  import JobsPanel from './components/JobsPanel.svelte'
  import StudyNotes from './components/StudyNotes.svelte'
  import ChatPane from './components/ChatPane.svelte'
  import MenuBar from './components/MenuBar.svelte'
  import TabBar from './components/TabBar.svelte'
  import BrandMark from './components/BrandMark.svelte'
  import ToolRail from './components/ToolRail.svelte'
  // Task 00220, caveat 1: below 760 px the right pair is off-canvas and the tools moved into it, so
  // the pair needs a handle. See `components/PanelToggle.svelte`.
  import PanelToggle from './components/PanelToggle.svelte'
  import { scrollChatToBottom, reanchorChat } from './lib/stickToBottom.js'
  import { systemPrompt, migratePair } from './lib/prompts.js'
  import { openThoughtBubble, earnsTopic, topicTitle } from './lib/labelling.js'
  import { turnStats, liveReadout } from './lib/throughput.js'
  import { runTurn } from './lib/turn.js'
  import {
    applyDarkness,
    clampPercent,
    readStoredLevels,
    writeStoredLevels,
    levelOf,
  } from './lib/darkness.js'
  import { preferredPalette, storePalette, applyPalette, syncThemeColor } from './lib/palette.js'
  import { DEFAULT_UI_MODE, notesVisible } from './lib/uiModes.js'
  import { resolveAnchor } from './lib/anchors.js'
  import { windowSize, visibleIds, archivedIds, placeTab, forgetTab, refit } from './lib/tabWindow.js'
  import {
    isBlankPlaceholder,
    clearStaleMarks,
    openOrder,
    bookPromptOf,
    queuedMessage,
    unmarkQueued,
  } from './lib/conversation.js'
  // `exchanges` is read through `lib/labelling.js`'s `earnsTopic` (task 00233).
  import { readSettings, writeSettings, samplingParams } from './lib/settings.js'
  import {
    listConversations,
    createConversation,
    patchConversation,
    renameConversation,
    setTopicTitle,
    deleteConversation,
    readLibraryEntry,
    readKeypoint,
    health,
    models,
    firstModelId,
    fallbackModelId,
  } from './lib/relay.js'
  // Task 00294: a subject's heading and tab title are `lib/subjects.js`'s, the same rule the row labels
  // follow, so the conversation names what was opened the way the list named it.
  import { headingOf, subjectTabTitle } from './lib/subjects.js'
// Task 00196: the Study Notes bar names the conversation its notes belong to, so both the
// strip and the bar read one label rule.
import { conversationLabel } from './lib/labels.js'

  let conversations = $state([])
  let activeId = $state(null)
  let model = $state(localStorage.chatModel || '')
  let serverOk = $state(false)
  let busy = $state(false)
  // final, from the relay's timings chunk — the rates are computed by `lib/throughput.js`
  // on Strata's arithmetic, not inline (task 00195). `null` rate means no measurable span.
  let stats = $state(null) // { prompt, completion, tok_s, prefill_s }
  let live = $state(null) // { tokens, tokS } while streaming, estimated from first token
  let error = $state('')

  let theme = $state(preferredPalette())

  // Task 0142: `.dark` turns the dark token set on and `data-theme` picks a palette; the two
  // attributes, the darkness level and the theme-color token are `lib/palette.js`'s (task 00233).
  // App keeps which palette is on and holds no DOM.
  function applyTheme(t) {
    theme = t
    storePalette(t)
    applyPalette(document.documentElement, t, levelOf(darkness, t))
    syncThemeColor()
  }

  // ---- darkness levels, one per palette (task 00147) ----
  // The arithmetic *and* the stored levels are `lib/darkness.js` (task 00233): `level` is what the
  // reader asked for, `applied` how far that palette's own readability let it go. App keeps the map
  // and writes it back; the read, the clamp and the per-palette lookup are the module's.
  let darkness = $state(readStoredLevels())

  function setDarkness(percent) {
    const level = clampPercent(percent)
    const { applied } = applyDarkness(document.documentElement, level / 100)
    const next = { ...darkness, [theme]: { level, applied: Math.round(applied * 100) } }
    darkness = next
    writeStoredLevels(next)
    syncThemeColor()
    return { applied }
  }


  let active = $derived(conversations.find((c) => c.id === activeId) || null)
  let messages = $derived(active ? active.messages : [])

  // Task 00193: the prompting state of an opened book — its priming system message carries the
  // title (persisted with the conversation, so the prompt survives a reload until the first
  // exchange). ChatPane shows it only while no visible message exists yet. The reading itself is
  // `lib/conversation.js`'s (task 00233).
  let bookPrompt = $derived(bookPromptOf(active))

  // The composer's prompt pair (task 0131): mode × length, resolved into one
  // system prompt at send time and kept across sends and reloads. Task 00228 moved the
  // two media lengths onto the mode axis, so a stored pair naming a retired level is
  // migrated to Visual rather than falling back to Neutral.
  const storedPair = migratePair(localStorage.chatMode, localStorage.chatLevel)
  let mode = $state(storedPair.mode)
  let level = $state(storedPair.level)

  function setMode(id) {
    mode = id
    localStorage.chatMode = id
  }

  function setLevel(id) {
    level = id
    localStorage.chatLevel = id
  }

  // ---- the right-hand layout (task 00172) ----
  // Four geometries, chosen in the UI options dialog. The default is the arrangement the UI
  // has always had (`split`), and the choice survives a restart through `localStorage` — the
  // same route `chatMode` / `chatLevel` / `theme` take. Only conversations and study notes go
  // through the relay (§4); a layout is a client preference.
  let uiMode = $state(localStorage.chatUiMode || DEFAULT_UI_MODE)

  // ---- the off-canvas pair (task 00220, caveat 1) ----
  // Below 760 px `.right-pair` slides off-canvas and this class is the only thing that puts it back
  // (`styles/reduced-motion.css`). It is inert at wider widths, so it is one state and no media query
  // in the component: the handle that sets it only exists where the pair does.
  let pairOpen = $state(false)

  function setUiMode(id) {
    uiMode = id
    localStorage.chatUiMode = id
  }

  // ---- settings form (task 0142) ----
  // `/api/chat` forwards the client body to LiteLLM, so the model and the two
  // sampling parameters below are genuinely effective. The endpoint and the API key
  // are not: the relay reads them from its own environment (LLAMA_BASE_URL /
  // UPSTREAM_API_KEY), so the form shows them read-only.
  let settings = $state(readSettings())

  function saveSettings(next) {
    const patch = next || {}
    settings = { ...settings, ...patch }
    writeSettings(settings)
    if (patch.model !== undefined) {
      model = patch.model
      localStorage.chatModel = patch.model
    }
  }

  // One read of the whole list — only the boot path needs it; every mutation below
  // takes the object the relay answered with instead of re-fetching (task 0139).
  async function refreshList() {
    conversations = await listConversations()
  }

  // Put a conversation the server just answered with into the store, so a mutation
  // costs one request rather than a mutation plus a list read.
  function adopt(conv) {
    if (!conv || !conv.id) return
    const at = conversations.findIndex((c) => c.id === conv.id)
    if (at === -1) conversations.push(conv)
    else conversations[at] = conv
  }

  // The two boot probes are independent — send them together (task 0139).
  async function refreshServer() {
    try {
      const [probe, list] = await Promise.all([health(), models()])
      serverOk = probe.ok
      // a model chosen in the settings form outranks the probe's first entry
      if (!model) model = firstModelId(list)
    } catch {
      serverOk = false
    }
  }

  // ---- open-tab window (task 0140) ----
  // The arithmetic is `lib/tabWindow.js` (task 00233); App holds the three pieces of state and
  // nothing else. The transient "New chat" tab takes one of the slots while nothing is selected.
  let openIds = $state([])
  let ceiling = $state(4)
  let fit = $state(null)

  const shown = $derived(windowSize(ceiling, fit, activeId !== null))
  const stripIds = $derived(visibleIds(openIds, shown))
  const archiveIds = $derived(archivedIds(openIds, stripIds))

  function onTabMeasure(n) {
    ceiling = n
    fit = null // re-fit against the new width
  }

  function onTabOverflow() {
    fit = refit(ceiling, fit)
  }

  function trackTab(id) {
    openIds = placeTab(openIds, stripIds, id)
  }

  function newChat() {
    activeId = null
    stats = null
    error = ''
    requestAnimationFrame(reanchorChat)
  }

  // A book in the Library opens into the chat (tasks 00178 → 00193): a new conversation named
  // after the book, whose context is the book's *summaries* level as the relay hands it back
  // (`source: 'summaries'`; chunk text only when the entry has no summaries). The payload is
  // primed as a **system** message — ChatPane does not render system messages, and `reply()`
  // sends the stored history verbatim, so the model answers from the book while the pane stays
  // in its empty prompting state (the centred "What would you like to ask about?" — ChatPane's
  // book hero, keyed on `bookTitle` here). No model call is made: the reader has not asked yet.
  // The first send appends the reader's prompt to this same conversation and its answer,
  // replacing the prompt state; no second window is created.
  //
  // Task 00294 step 3 widens it: a second argument says the open is at **one subject of the book** and not
  // at the whole book, so the text comes from the subject's chapter — `source: 'keypoints'`, which
  // `lib/conversation.js` states as its own level — and the conversation is named after the subject with
  // its page range rather than after the book.
  async function openDocument(name, subject) {
    error = ''
    try {
      const doc = subject ? await readKeypoint(name, subject.index) : await readLibraryEntry(name)
      if (!doc || !doc.text) {
        error = `${doc && doc.title ? doc.title : name} has nothing to open`
        return
      }
      // `titled: true` (task 00193 step 4): the book's name is the conversation's real title, so
      // the tab carries it from the first moment instead of a generic `Topic N`, and the topic
      // labeller leaves it alone.
      const title = subject ? subjectTabTitle(subject) : doc.title || name
      const conv = await createConversation({ title: title.slice(0, 48), titled: true })
      adopt(conv)
      trackTab(conv.id)
      activeId = conv.id
      stats = null
      conv.messages.push({
        role: 'system',
        content: doc.text,
        bookTitle: subject ? headingOf(subject) : doc.title || name,
        bookSource: doc.source || 'chunks',
      })
      await persist(conv.id)
      // The book is now on screen behind the drawer, so the drawer goes away with it — below 760 px it
      // would otherwise cover the conversation the reader just opened (task 00220, caveat 1).
      pairOpen = false
      requestAnimationFrame(reanchorChat)
    } catch (e) {
      error = String(e.message || e)
    }
  }

  // Tabs stay live while a reply streams (task 0138): the stream keeps writing into
  // its own conversation, so switching only changes what is on screen.
  function selectChat(id) {
    trackTab(id)
    if (id === activeId) return
    activeId = id
    stats = null
    error = ''
    requestAnimationFrame(reanchorChat)
  }

  async function renameChat(id, title) {
    // the PUT answers with the stored conversation — patch it in place (task 0139)
    const conv = await renameConversation(id, title)
    if (conv) adopt(conv)
    else await refreshList()
  }

  async function deleteChat(id) {
    // closing the conversation a stream is writing into stops that stream —
    // there is nothing left to persist it into (task 0138)
    if (turnConvId === id && controller) stop()
    const ok = await deleteConversation(id)
    if (!ok) return
    // DELETE answers 204 with no body, so the list drops the row locally instead
    // of re-reading every conversation for one removal (task 0139)
    conversations = conversations.filter((c) => c.id !== id)
    openIds = forgetTab(openIds, id)
    if (activeId === id) newChat()
  }

  // Cut the conversation from `index` on and persist. Shared by the /rewind
  // command (task 0128) and the hover delete / edit-and-resend actions
  // (task 0129) so all three paths agree on what "from here on" means.
  //
  // Task 00199: the cut takes the reasoning with it. The two fields are written in
  // the **same** request, because the relay's PUT is patch-style
  // (`ui/src/main.rs`: `if let Some(t) = body.thoughts`) — omitting `thoughts` does
  // not clear them, it leaves the stored copy alone, which is how the bubbles used
  // to outlive the replies they came from. Bubbles carry `at`, the index of the
  // reply they were reasoned against; everything from the cut on goes with it.
  // A bubble with no `at` (stored before the stamp existed) has nothing to be
  // placed by, so it stays rather than being cut on a guess.
  async function truncateFrom(index) {
    const convId = activeId
    if (!convId || !active) return
    active.messages.splice(index)
    active.thoughts = (active.thoughts || []).filter((t) => t.at === undefined || t.at < index)
    stats = null
    error = ''
    const conv = await patchConversation(convId, { messages: active.messages, thoughts: active.thoughts })
    // the PUT answers with the truncated conversation (task 0139); it may only be
    // swapped in when no stream is writing into it, or the tokens land in a stale copy
    if (conv) adopt(conv)
    else await refreshList()
  }

  // slash commands (task 0128): rewind truncates the conversation, fork branches
  // the chosen prefix into a new chat and switches to it.
  async function runCommand(cmd, index) {
    const convId = activeId
    if (!convId || !active) return
    if (cmd === 'fork') {
      const branch = active.messages.slice(0, index + 1)
      const first = branch[0] && branch[0].content ? branch[0].content : 'Fork'
      const conv = await createConversation({ title: first.slice(0, 48), messages: branch })
      // the POST answers with the new conversation (task 0139)
      adopt(conv)
      trackTab(conv.id)
      activeId = conv.id
      stats = null
      error = ''
      return
    }
    if (cmd === 'rewind') await truncateFrom(index)
  }

  // How often the live readout is redrawn while a stream runs (Strata's cadence, task 00195).
  const LIVE_TICK_MS = 700

  let controller = null
  // Which conversation the running stream belongs to (task 0138): the reader can
  // be looking at a different one while it writes.
  let turnConvId = null
  // Prompts sent while a reply is streaming (task 0133): the user bubble lands at
  // once and the reply waits its turn, instead of the prompt being dropped.
  let pending = $state([])

  // Persist a conversation; a blank trailing assistant placeholder is dropped so
  // a stopped or queued turn leaves nothing behind. `refresh` reloads the list,
  // which replaces the store objects — only safe when no stream is writing into
  // one (task 0133). `conv` lets a background turn persist its own conversation
  // rather than whatever happens to be on screen (task 0138).
  async function persist(convId, refresh = true, conv = null) {
    const target = conv || conversations.find((c) => c.id === convId)
    if (!target) return
    // Task 00225: a blank placeholder is dropped — but not one carrying a flag, and the test is
    // `lib/conversation.js`'s so the write and the reload pass cannot disagree about it.
    if (isBlankPlaceholder(target.messages[target.messages.length - 1])) target.messages.pop()
    // The PUT answers with the stored copy, so a turn costs one request instead of a write plus a
    // whole-list read (task 0139). Take it only when no stream owns this conversation — the stream
    // writes through the object it captured, and swapping it out mid-turn would strand the tokens.
    const stored = await patchConversation(convId, {
      messages: target.messages,
      thoughts: target.thoughts || [],
    })
    if (stored && turnConvId !== convId) {
      adopt(stored)
      return
    }
    if (refresh) await refreshList()
  }

  // ---- conversation topic (task 0141) ----
  // A tab reads `Topic N` until three completed exchanges have earned a real
  // title, after which the LLM names the whole conversation. Plain set, not state:
  // the labelling must not chase its own writes.
  const titling = new Set()

  async function saveTitle(convId, title) {
    const conv = await setTopicTitle(convId, title)
    if (conv) adopt(conv)
  }

  // Off the critical path (task 0138/0139): the reply is already persisted when this
  // runs, and the tab keeps its generic label until the topic lands.
  function labelConversation(convId) {
    const conv = conversations.find((c) => c.id === convId)
    if (!conv || conv.titled || titling.has(convId) || !earnsTopic(conv)) return
    titling.add(convId)
    topicTitle(conv, model)
      .then((title) => {
        titling.delete(convId)
        if (title) return saveTitle(convId, title)
      })
      .catch(() => {
        titling.delete(convId) // stay on `Topic N` rather than half-name it
      })
  }

  // A prompt is appended to the conversation immediately. While a reply is in
  // flight it is queued rather than prevented (task 0133) and marked as waiting.
  async function send(text, fromIndex = null) {
    text = text.trim()
    if (!text) return
    error = ''

    // make sure a conversation exists; title from the first message
    let convId = activeId
    if (!convId) {
      const conv = await createConversation({ title: text.slice(0, 48) })
      // the POST answers with the new conversation, so the prompt's bubble can land
      // without a list read in between (task 0139)
      adopt(conv)
      convId = conv.id
      trackTab(convId)
      activeId = convId
    }

    // edit-and-resend (task 0129): drop the old prompt and everything under it
    // before appending the new one, so the reply replaces the old answers —
    // only when idle, since a streaming reply writes into this same tail.
    if (fromIndex != null && !busy && active) active.messages.splice(fromIndex)

    active.messages.push({ role: 'user', content: text, queued: busy })
    stats = null
    // whatever the reader had scrolled to, a prompt they just sent is in view
    requestAnimationFrame(reanchorChat)
    if (busy) {
      // The picker pair is captured *here*, not at drain time: the reader can move
      // a picker while the prompt waits behind the stream, and the turn must be
      // answered under the pair it was sent with (task 0159).
      pending.push({ text, at: active.messages.length - 1, convId, mode, level })
      await persist(convId, false, active) // no list refresh: a stream owns the tail
      return
    }
    await reply(text, convId)
  }

  // Hand the next queued prompt its turn once the current reply has settled. It is
  // answered in the conversation that owns it, even if the reader has since
  // switched tabs (task 0138).
  function drainQueue() {
    if (busy || !pending.length) return
    const item = pending.shift()
    const conv = conversations.find((c) => c.id === item.convId)
    if (!conv) return // its conversation was closed while it waited
    const msg = queuedMessage(conv, item)
    if (msg) msg.queued = false
    reply(item.text, item.convId, item.mode, item.level)
  }

  // Stream the reply for a prompt already sitting in the conversation. `sentMode`
  // and `sentLevel` are the picker pair the prompt was sent with; a direct send
  // omits them and takes whatever the pickers hold right now (task 0159).
  async function reply(text, convId, sentMode = mode, sentLevel = level) {
    busy = true
    error = ''
    stats = null

    // resolve the model at send time in case the boot probe missed it — an
    // empty model makes LiteLLM reject the whole request
    if (!model) model = await fallbackModelId()

    // The turn belongs to its conversation, not to whatever is on screen: the
    // reader may switch tabs mid-stream (task 0138) and the reply keeps writing
    // where it started.
    const conv = conversations.find((c) => c.id === convId)
    if (!conv) {
      busy = false
      return
    }
    turnConvId = convId

    // The prompt is already the last entry of the conversation (both the direct
    // and the queued path append it in `send`), so the request history is simply
    // what is there — appending `text` again would send it twice. The selected
    // mode/conciseness pair becomes the system message for this turn (task 0131),
    // resolved once per turn and never stored in `conv.messages`.
    const system = systemPrompt(sentMode, sentLevel)
    const msgs = system ? [{ role: 'system', content: system }, ...conv.messages] : [...conv.messages]
    conv.messages.push({ role: 'assistant', content: '' })
    // The reply writes into this one object for its whole life: the store can be
    // replaced by a list refresh, and `messages[length - 1]` is not necessarily
    // the placeholder once prompts have been queued behind it.
    const slot = conv.messages[conv.messages.length - 1]
    if (convId === activeId) scrollToBottom()

    controller = new AbortController()
    let acc = ''
    // Reasoning deltas accumulate into a chunk; when the chunk closes (an answer
    // delta arrives, or the stream ends) it becomes a sidebar thought bubble with
    // an LLM-generated title (task 0125).
    let reasonBuf = ''
    const labelPromises = []
    const finishThoughtChunk = () => {
      const chunk = reasonBuf.trim()
      reasonBuf = ''
      if (!chunk) return
      // `at` is the index of the reply this reasoning belongs to, and `state` is what the sidebar
      // renders — both are `lib/labelling.js`'s rules (tasks 00199, 0144).
      labelPromises.push(openThoughtBubble(conv, chunk, conv.messages.length - 1, model))
    }
    // live token/tok-s readout for the sidebar footer. LiteLLM has no
    // /tokenize, so estimate ≈ tokens from the streamed characters (÷4). The clock starts
    // at the **first token**, not at the request, and the rate is gated at 0.5 s — both are
    // Strata's rules (`inference.mjs:296`, `agent/events.mjs:319`), ported in
    // `lib/throughput.js` (task 00195), so the estimate and the final figure measure the
    // same span and can be compared.
    let firstTokAt = 0
    const timer = setInterval(() => {
      const current = slot.content
      if (!current) return
      if (!firstTokAt) firstTokAt = performance.now()
      live = liveReadout(current.length, performance.now() - firstTokAt)
    }, LIVE_TICK_MS)
    try {
      // `lib/turn.js` runs the turn and reports the deltas; the framing is `lib/stream.js`'s.
      const { finishReason, usage, timings } = await runTurn({
        model,
        messages: msgs,
        sampling: samplingParams(settings),
        signal: controller.signal,
        onReasoning: (delta) => { reasonBuf += delta },
        onAnswer: (delta) => {
          finishThoughtChunk()
          acc += delta
          slot.content = acc
          // only drag the view while this conversation is the one on screen
          if (convId === activeId) scrollToBottom()
        },
      })
      finishThoughtChunk()
      // Task 00225: a **capped** generation is labelled, not presented as whole. `finish_reason`
      // is `length` under a token cap, `stop` when the model closed the turn itself, and `null`
      // when the stream ran out — only the first is a truncation. `conv.messages` is `Vec<Value>`
      // in the relay, so the flag rides through the store and survives a reload.
      if (finishReason === 'length') slot.truncated = true
      // llama-server sends `timings` on the final chunk; `usage` only when include_usage is
      // requested — take what we can get, and print nothing when no span was measured.
      const measured = turnStats(usage, timings)
      if (measured) stats = measured
    } catch (e) {
      if (e.name === 'AbortError') {
        // stopped by the user: keep what streamed, and say it was stopped rather than
        // leaving a half answer that reads as a finished one (task 00225).
        slot.stopped = true
      } else {
        error = e.message || String(e)
      }
    } finally {
      controller = null
      turnConvId = null
      clearInterval(timer)
      live = null
      busy = false
      // Persist straight away: the LLM thought titles are a cosmetic follow-up
      // (~5 s per label) and must not gate the turn or the queue (task 0139).
      await persist(convId, true, conv)
      if (convId === activeId) scrollToBottom()
      // the next queued prompt gets its turn (task 0133)
      drainQueue()
      // save the titles over the top once they land, unless this conversation has
      // a stream running again by then — that one owns the tail
      Promise.allSettled(labelPromises).then(() => {
        if (turnConvId !== convId) persist(convId, true, conv)
      })
      // three completed exchanges earn the conversation a real topic (task 0141)
      labelConversation(convId)
    }
  }

  function stop() {
    // "stop" means stop generating: what waited behind the stream is dropped, its bubbles stay in
    // the chat unanswered and can be re-sent or deleted. Clearing the waiting mark is the rule
    // `drainQueue` runs too (`lib/conversation.js`).
    conversations = unmarkQueued(conversations, pending)
    pending = []
    if (controller) controller.abort()
  }

  // ---- Study Notes attachment (task 00165 → 00166) ----
  // The checkmark column hands over the message and the block; the conversation id
  // is added here, because only App knows which conversation is open. The anchor is
  // what makes a note attached rather than free-floating.
  let noteAnchor = $state(null)

  function takeNote({ message, block, text }) {
    noteAnchor = { conversation: activeId, message, block, quote: text }
  }

  // Task 00183: a click on an attached note's source line. `resolveAnchor` decides what a
  // click may do — scroll where the anchor points, switch to the conversation it belongs
  // to, or say why neither is possible — so the decision is one function's, not a chain of
  // conditionals in the markup.
  let chat = $state(null)
  let noteStatus = $state('')

  function openNote(anchor) {
    const resolved = resolveAnchor(anchor, active, stripIds)
    if (resolved.state === 'missing') {
      noteStatus = resolved.reason
      return
    }
    noteStatus = ''
    if (resolved.state === 'foreign') {
      selectChat(resolved.conversation)
      // `selectChat` swaps the messages, so the block is not in the DOM until Svelte has
      // flushed them; the frame is the earliest the row can be found.
      requestAnimationFrame(() => revealNote(resolved))
      return
    }
    revealNote(resolved)
  }

  function revealNote({ message, block }) {
    if (message === null || block === null) return
    if (!chat?.reveal(message, block)) {
      // the block is not on screen — a stale anchor, or a conversation whose messages
      // moved on. Say so rather than scrolling somewhere else and calling it a reveal.
      noteStatus = 'that passage is no longer in this conversation'
    }
  }

  function scrollToBottom() {
    // Svelte flushes state changes in a microtask; wait for the frame so the
    // DOM reflects the newest tokens before scrolling. Streaming chunks go
    // through the follower, so a reader who has scrolled up is left alone.
    requestAnimationFrame(scrollChatToBottom)
  }

  onMount(() => {
    applyTheme(theme)
    refreshList().then(() => {
      // a reload mid-queue leaves stale "queued" marks and a blank placeholder — the queue itself
      // is gone, and nothing was ever written into that bubble. Task 00225: a tail carrying
      // `truncated` or `stopped` is not a blank placeholder, it is the record of a cut turn.
      conversations = clearStaleMarks(conversations)
      // the store is append-ordered, so the whole list is "opened" in that order and
      // the strip shows the newest that fit (task 0140)
      openIds = openOrder(conversations)
      if (conversations.length) activeId = conversations[conversations.length - 1].id
    })
    refreshServer()
  })
</script>

<!-- Task 00172: `data-ui-mode` is the whole of the layout difference — one attribute on the
     root, and `layout.css` carries the four geometries. -->
<div class="app" data-ui-mode={uiMode}>
  <div class="main-col">
    <!-- Task 00179 (reader: "the tabs should now bleed into the menu bar given there will be a
         separator between the right icons and the tabs"): the bar and the strip are one panel.
         The tabs take the left of it and the icon group the right, and the hairline between them
         is the only separator — measured in `layout.css` (`.chrome`), 0 px of gap between the
         strip and the panel's bottom edge. -->
    <div class="chrome">
      <TabBar
        {conversations}
        {activeId}
        visibleIds={stripIds}
        archivedIds={archiveIds}
        onselect={selectChat}
        onnew={newChat}
        onclose={deleteChat}
        onmeasure={onTabMeasure}
        onoverflow={onTabOverflow}
      />
      <!-- Task 00220: the top chrome keeps the magnifier only; the other five tools are the tool
           rail in the Jobs bar, below the wordmark, and they take the props with them. -->
      <MenuBar />
      <!-- Only below 760 px, where the pair is off-canvas: `styles/panel-toggle.css`. -->
      <PanelToggle open={pairOpen} ontoggle={() => { pairOpen = !pairOpen }} />
    </div>
    <main class="main">
    <ChatPane
      bind:this={chat}
      {messages}
      {bookPrompt}
      {busy}
      queued={pending.length}
      {error}
      serverOk={serverOk}
      mode={mode}
      level={level}
      onmode={setMode}
      onlevel={setLevel}
      onsend={send}
      onstop={stop}
      oncommand={runCommand}
      ondelete={truncateFrom}
      onnote={takeNote}
    />
    </main>
  </div>
  <!-- Two side bars, split in half (task 00166): Study Notes beside the existing
       sidebar. The job board still stands alone above the sidebar inside its own
       half, so neither reads as a section of the other (task 0135). -->
  <!-- Task 00220, caveat 1: while the pair is off-canvas-open it covers the whole viewport, so the
       handle that opened it is under it. The scrim is the way back out — one tap anywhere closes the
       drawer, which is what a drawer is read to do. It exists only where the drawer does. -->
  {#if pairOpen}
    <div class="drawer-scrim" role="presentation" onclick={() => { pairOpen = false }}></div>
  {/if}
  <div class="right-pair" class:open={pairOpen}>
    <!-- Task 00172: modes 3 and 4 hide the bar. **Hidden, not deleted** — §4 keeps the notes in
         `ui/data/study_notes.json` through the relay, and `takeNote` keeps setting the anchor
         while the bar is away, so switching back finds the note and its anchor where they were. -->
    {#if notesVisible(uiMode)}
      <!-- Task 00196: the bar belongs to the conversation on screen. `conversation` is what
           makes it re-read the store on a tab switch, and the label is what makes the bar say
           whose notes they are — the same `Topic N`-until-titled rule the strip carries, read
           through `lib/labels.js` so the two surfaces cannot disagree about a name. -->
      <StudyNotes
        anchor={noteAnchor}
        conversation={activeId}
        conversationLabel={active ? conversationLabel(active, conversations.indexOf(active) + 1) : ''}
        onnavigate={openNote}
        status={noteStatus}
      />
    {/if}
    <div class="side-col">
      <!-- Task 00219 (reader): the app's wordmark heads the **Jobs bar only** — "it should not
           exist on the study notes" — above the job card rather than inside it, so the card keeps
           its own chrome and its measured 160 px. The band carries **two sizes**, keyed to the
           layout mode: the compact bar takes the small mark, an even split with the Study Notes
           bar takes the larger one, because that bar has more width to spend on it. -->
      <BrandMark />
      <!-- Task 00220 (reader): *"move the icons in the top menu bar below the cruncher of the jobs
           side-bar with the exception of the magnifier"* — five tools, one row, directly under the
           wordmark, above the job board. The magnifier stayed in the top chrome. -->
      <ToolRail
        {theme}
        {model}
        {settings}
        {darkness}
        uimode={uiMode}
        onuimode={setUiMode}
        conversation={active}
        ordinal={active ? conversations.indexOf(active) + 1 : 1}
        onsettheme={applyTheme}
        ondarkness={setDarkness}
        onsave={saveSettings}
        onopen={openDocument}
      />
      <!-- Task 00192: the first job of a batch surfaces the bar. Above 760 px the card is already on
           screen and the call is inert; below it the pair is a drawer and the job would be invisible. -->
      <JobsPanel onstart={() => { pairOpen = true }} />
      <Sidebar
        {conversations}
        {activeId}
        serverOk={serverOk}
        model={model}
        busy={busy}
        live={live}
        stats={stats}
        onnewchat={newChat}
        onselect={selectChat}
        onrename={renameChat}
        ondelete={deleteChat}
      />
    </div>
  </div>
</div>