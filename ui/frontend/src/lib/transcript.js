// Task 00150: the chat transcript, built once and read by both exports.
//
// A conversation in the relay store carries `title`, `created_at`, `updated_at` and
// a flat `messages` array of `{ role, content }` (plus `queued` while a prompt waits
// for the reply). The reasoning bubbles are a separate array with no message index,
// so they are appended as their own section rather than interleaved.
//
// The Markdown is the source of truth for the PDF: the PDF renderer walks the same
// blocks, so a PDF and a Markdown export of one conversation always agree.

const RULE = '\n\n---\n\n'

function stamp(value) {
  if (!value) return ''
  const d = new Date(value)
  return Number.isNaN(d.getTime()) ? '' : d.toISOString().slice(0, 16).replace('T', ' ') + ' UTC'
}

// One name for the conversation, used by both the document heading and the file
// name, so an export never contradicts the tab it came from: the conversation's own
// title when it earned one, otherwise the strip's generic `Topic N`.
function displayName(conv, ordinal) {
  if (conv && conv.titled && conv.title) return conv.title
  return `Topic ${ordinal || 1}`
}

export function exportBaseName(conv, ordinal) {
  const base = displayName(conv, ordinal)
  const slug = base
    .replace(/[^\w -]+/g, '')
    .trim()
    .replace(/-+/g, '-')
    .slice(0, 60)
  return `${slug || 'chat'}-${new Date().toISOString().slice(0, 10)}`
}

// Blocks are `{ kind, heading, text }` with kind 'heading' | 'body' | 'rule'.
//
// Built by composition rather than by an accumulator (recurring `00007`, `modern-javascript-patterns`
// §1 *Array Methods* and §4 *Pure Functions and Immutability*): the previous shape declared `const
// blocks = []` and pushed into it from two loops, which is mutation inside a pure data-to-data
// function. Each section is now an array expression, and a repeating one is a `flatMap` of the blocks
// one item produces.
function blocksOf(conv, ordinal) {
  const messages = (conv && conv.messages) || []
  const pairs = messages.filter((m) => m.role === 'user' || m.role === 'assistant')

  const exchanges = pairs.filter((m) => m.role === 'assistant' && (m.content || '').trim()).length
  // the two store timestamps are labelled, not dumped side by side
  const opened = stamp(conv && conv.created_at)
  const last = stamp(conv && conv.updated_at)
  const meta = [
    `Exported ${stamp(new Date().toISOString())}`,
    opened ? `opened ${opened}` : '',
    last ? `last message ${last}` : '',
    `${pairs.length} message${pairs.length === 1 ? '' : 's'}`,
    exchanges ? `${exchanges} answer${exchanges === 1 ? '' : 's'}` : '',
  ].filter(Boolean).join(' · ')
  const thoughts = (conv && conv.thoughts) || []

  return [
    { kind: 'heading', level: 1, text: displayName(conv, ordinal) },
    { kind: 'body', text: meta },
    ...pairs.flatMap((m) => [
      { kind: 'rule' },
      { kind: 'heading', level: 2, text: m.role === 'user' ? 'You' : 'Assistant' },
      { kind: 'body', text: (m.content || '').trim() || '_(empty)_' },
    ]),
    ...(thoughts.length
      ? [
          { kind: 'rule' },
          { kind: 'heading', level: 2, text: 'Reasoning' },
          ...thoughts.flatMap((t) => [
            { kind: 'heading', level: 3, text: (t && t.title) || 'Untitled chunk' },
            { kind: 'body', text: ((t && t.text) || '').trim() || '_(empty)_' },
          ]),
        ]
      : []),
  ]
}

export function toMarkdown(conv, ordinal) {
  return blocksOf(conv, ordinal)
    .map((b) => {
      if (b.kind === 'rule') return RULE
      if (b.kind === 'heading') return `${'#'.repeat(b.level || 2)} ${b.text}`
      return b.text
    })
    .join('\n\n')
    .replace(/\n{3,}/g, '\n\n')
    .trimEnd() + '\n'
}

// The same transcript as plain lines, for the PDF renderer.
export function toLines(conv, ordinal) {
  return blocksOf(conv, ordinal).map((b) =>
    b.kind === 'rule' ? { kind: 'rule', text: '' }
    : b.kind === 'heading' ? { kind: 'heading', level: b.level || 2, text: b.text }
    : { kind: 'body', text: b.text },
  )
}

// Blob + anchor download. Returns the file name so the caller can report it.
export function download(name, text, mime) {
  const blob = new Blob([text], { type: mime })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = name
  document.body.appendChild(a)
  a.click()
  a.remove()
  // revoke on the next tick: the download has the blob by then
  setTimeout(() => URL.revokeObjectURL(url), 1000)
  return name
}