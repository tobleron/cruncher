import katex from 'katex'

/**
 * Math rendering for rendered markdown (task 00299).
 *
 * The stored form holds TeX source — `$ax^2 + bx + c = 0$` in CommonMark is
 * what a math engine reads — so nothing upstream moves; this module is the
 * substitution the reader's 2026-12-15 decision asked for: a renderer at the
 * `marked` seam, deterministic and independent of what the model emits.
 *
 * It runs on `marked`'s HTML, after the parser, because TeX reaches the
 * parser as prose: `_`, `^` and `*` are emphasis and superscript syntax there,
 * and the source would not survive the trip. Substituting after the parser
 * also keeps the substitution a pure string function — HTML in, HTML out —
 * which is what `markdownBlocks.js`'s synchronous per-token rendering needs.
 * (Measured 2026-12-17: KaTeX renders the format study's four equations in
 * ~0.09 ms each against MathJax's ~0.5 ms, in a 273 KB bundle against
 * multi-MB components, and its `renderToString` is the synchronous shape the
 * streaming blocks already are.)
 *
 * The escape rule (task 00299 step 3): a fenced code block and an inline
 * `code` span keep their `$` literal, or a code sample stops rendering. The
 * HTML is therefore split on `<pre>`/`<code>` segments and on tags, and only
 * the text between them is substituted — a `$` inside an attribute is never
 * touched either.
 *
 * A span that does not parse renders as its own source, dollars and all: the
 * reader sees the TeX the model wrote rather than an error colour pretending
 * to be mathematics. `trust: false` for the same reason — model output is
 * not a trusted macro author.
 */

const ENTITIES = {
  '&amp;': '&',
  '&lt;': '<',
  '&gt;': '>',
  '&quot;': '"',
  '&#39;': "'",
  '&apos;': "'",
  '&nbsp;': ' ',
}

// `marked` has already escaped the TeX: `<` in a formula arrives as `&lt;`.
// One pass, so `&amp;lt;` cannot decode twice into `<`.
const unescapeHtml = (text) =>
  text.replace(/&(?:amp|lt|gt|quot|apos|nbsp);|&#39;/g, (entity) => ENTITIES[entity] ?? entity)

const renderTeX = (tex, displayMode) => {
  try {
    return katex.renderToString(unescapeHtml(tex), {
      displayMode,
      throwOnError: true,
      strict: false,
      trust: false,
    })
  } catch {
    return null
  }
}

// Display first, so `$$…$$` is never read as two inline dollars. Inline
// follows the tex_math_dollars shape: the opening `$` is not preceded by a
// word character, a `$` or a backslash (so `\$` stays literal), the content
// neither leads nor trails with space, and the closing `$` is not followed
// by a word character — which is also what keeps a currency pair
// ("$5 and $10") from becoming an equation.
const DISPLAY = /\$\$([\s\S]+?)\$\$/g
const INLINE = /(?<![\w$\\])\$(?=[^\s$])([^$\n]+?)(?<=[^\s$])\$(?![\w$])/g

const substitute = (text) =>
  text
    .replace(DISPLAY, (match, tex) => renderTeX(tex, true) ?? match)
    .replace(INLINE, (match, tex) => renderTeX(tex, false) ?? match)

// Only text nodes are substituted: a tag (and with it, any attribute value
// carrying a `$`) passes through untouched.
const TAGS = /(<[^>]*>)/g
const substituteText = (html) =>
  html
    .split(TAGS)
    .map((part, index) => (index % 2 === 1 ? part : substitute(part)))
    .join('')

// The escape rule: `<pre>` and `<code>` segments are not text to substitute
// in, they are the sample the reader asked to see as written.
const PROTECTED = /(<pre\b[\s\S]*?<\/pre\s*>|<code\b[\s\S]*?<\/code\s*>)/gi

/**
 * Render `$…$` and `$$…$$` in already-rendered markdown HTML as equations.
 * Pure: the same HTML in, the same HTML out; unmatched or unparsable TeX is
 * left exactly as written.
 * @param {string} html
 * @returns {string}
 */
export function renderMath(html) {
  return (html || '')
    .split(PROTECTED)
    .map((part, index) => (index % 2 === 1 ? part : substituteText(part)))
    .join('')
}
