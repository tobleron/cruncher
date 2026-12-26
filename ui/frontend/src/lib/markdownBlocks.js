import { marked } from 'marked'
import { renderMath } from './math.js'

/**
 * Block-aware markdown (task 00165, decided in `docs/UI_Preferences.md` §3).
 *
 * The checkmark column attaches to **every markdown block**, not once per
 * message — so the block boundaries are the thing the column aligns to, and the
 * answer has to be split before it is rendered. `marked.parse` over a whole
 * answer returns one string with no seams; `marked.lexer` returns the seams, and
 * `marked.parser` renders each one back into HTML on its own.
 *
 * Splitting per token is also what keeps the marks stable while a reply streams:
 * a block that is already complete renders identically token after token, so its
 * mark does not jump. The in-flight block is the only one whose HTML changes.
 */

// A `space` token is the blank line *between* blocks. It separates content and is
// not content, so it carries no mark — otherwise every paragraph pair would grow
// two checkmarks and the column would read as decoration.
const SPACE = 'space'

// Blocks carry their own HTML; a render failure must not take the message down.
// Math is substituted on the rendered HTML (task 00299, `lib/math.js`), after
// the parser rather than in the source: TeX in the source would be read as
// prose emphasis first.
function renderOne(token) {
  try {
    return renderMath(marked.parser([token]))
  } catch {
    return ''
  }
}

// Strip the markdown a token's `raw` still carries, so an `aria-label` names what
// the mark acts on rather than the syntax around it (task 00165 step 5).
function plainText(token) {
  const source = typeof token.text === 'string' && token.text ? token.text : token.raw || ''
  return source
    .replace(/```[\s\S]*?```/g, ' ')
    .replace(/`[^`]*`/g, ' ')
    .replace(/^\s{0,3}#{1,6}\s+/gm, ' ')
    .replace(/!\[[^\]]*\]\([^)]*\)/g, ' ')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/[*_~>]+/g, ' ')
    .replace(/^\s*[-+*]\s+/gm, ' ')
    .replace(/\s+/g, ' ')
    .trim()
}

// Truncate for the label: the accessibility name must stay short enough to be
// announced, and a whole paragraph is not one.
export function snippet(text, limit = 60) {
  const clean = (text || '').trim()
  if (clean.length <= limit) return clean
  return `${clean.slice(0, limit - 1).trimEnd()}…`
}

// Streaming re-lexes the answer on every token, so the split is memoised. Keyed by
// the source text; bounded, because a long conversation would otherwise pin every
// version of every answer in memory.
const CACHE_LIMIT = 60
const cache = new Map()

/**
 * Split markdown into information-bearing blocks, in document order.
 * @returns {{ index: number, kind: string, html: string, text: string }[]}
 */
export function blockify(content) {
  const source = content || ''
  const hit = cache.get(source)
  if (hit) return hit

  let tokens = []
  try {
    tokens = marked.lexer(source)
  } catch {
    tokens = []
  }

  // **One array expression, and the index comes from `map`** (recurring `00007`, run of 2026-12-27). This was
  // `const blocks = []` with a `for` loop pushing into it, which is the same pair of classes the pass fixed in
  // `lib/transcript.js` on 2026-12-13: mutation inside a pure data-to-data function against §4, and a loop where an
  // array method belongs against §1. `blocks.length` as the running index was the loop's own bookkeeping; `map`'s
  // second argument is that index and it cannot drift.
  const blocks = tokens
    .filter((token) => token && token.type !== SPACE)
    .map((token, index) => ({ index, kind: token.type, html: renderOne(token), text: plainText(token) }))

  if (cache.size >= CACHE_LIMIT) {
    // Drop the oldest entry — insertion order is the eviction order.
    for (const oldest of cache.keys()) {
      cache.delete(oldest)
      break
    }
  }
  cache.set(source, blocks)
  return blocks
}