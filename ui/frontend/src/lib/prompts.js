// Pre-defined system prompts for the composer's two dropdowns (task 0131).
// One table per axis, so a new mode or length costs one entry here and nothing
// else: `systemPrompt(modeId, levelId)` turns the selected pair into the string
// sent with the chat request.
//
// Task 00228 moved the two **media** entries out of `LEVELS` and onto `MODES`: the
// reader asked that Visual ASCII and Visual HTML become *"a single option … moved to
// 'Mode' rather than length"*, so `MODES` has five entries and `LEVELS` seven, and
// each id sits on the axis its own label names. A stored pair naming a retired
// level is migrated by `migratePair()` below rather than falling back to Neutral.

export const MODES = [
  {
    id: 'neutral',
    label: 'Neutral',
    tip: 'Straight answers — describe what is asked, no editorialising.',
    prompt: 'Answer straight. Describe what is asked without editorialising or pushing a position.',
  },
  {
    id: 'decisive',
    label: 'Decisive',
    tip: 'Commits to one answer and names the trade-offs.',
    prompt:
      'Commit to an answer. Recommend one course of action, state its trade-offs in a line, and drop the hedging.',
  },
  {
    id: 'argumentative',
    label: 'Argumentative',
    tip: 'Takes a position, defends it, and answers the counter-argument.',
    prompt:
      'Take a position and defend it. Give the strongest counter-argument and why it loses, then hold the position.',
  },
  {
    id: 'paranoid',
    label: 'Paranoid',
    tip: 'Evidence for every claim — anti-hallucination: nothing invented.',
    prompt:
      'Focused on evidence for every claim made (anti-hallucination). Support each assertion with what backs it — the source, the calculation, the observation — and mark anything inferred. Say plainly when something is unknown instead of filling the gap. Never invent a fact, a citation, a number or a quotation.',
  },
  // Task 00228: the two media entries were here before, as lengths. The mode now names
  // the outcome and leaves the medium to the model — no ASCII, no HTML, no diagram and
  // no page is named in the string (the verification greps for all four).
  {
    id: 'visual',
    label: 'Visual',
    tip: 'Shown, not told — the answer laid out so it can be seen.',
    prompt:
      'Elaborate visually: choose the method you find appropriate for what is being asked, and lay the answer out so it can be seen at a glance — a structure the reader looks at rather than reads through. Whatever method is chosen, every part is labelled and the result stays readable outside this app.',
  },
]

export const LEVELS = [
  {
    id: 'neutral',
    label: 'Neutral',
    tip: 'The length the question deserves.',
    prompt: 'Match the length of the answer to the question.',
  },
  {
    id: 'detailed',
    label: 'Detailed',
    tip: 'Full walk-through, structure and caveats included.',
    prompt:
      'Answer in depth: work the problem through, show the structure, and cover the caveats a thorough answer needs.',
  },
  {
    id: 'concise',
    label: 'Concise',
    tip: 'Short and complete — no preamble, no repetition.',
    prompt: 'Be concise: answer directly, skip preamble and recap, keep only what the answer needs.',
  },
  {
    id: 'ultra',
    label: 'Ultra concise',
    tip: 'The minimum that answers — a line where a line will do.',
    prompt:
      'Ultra concise: the minimum that answers the question. Prefer a sentence, a list of terms, or a number over prose.',
  },
  // ---- task 00163: how the answer is shaped, not how long it is ----
  {
    id: 'simplify',
    label: 'Simplify',
    tip: 'Plain words — the idea before the vocabulary.',
    prompt:
      'Simplify: explain the concept in plain words a newcomer can follow. Prefer everyday vocabulary and short sentences, and give one concrete example. Define any technical term you have to use, the first time it appears.',
  },
  {
    id: 'simplify-harder',
    label: 'Simplify harder',
    tip: 'Simpler still — no jargon left standing.',
    prompt:
      'Simplify harder: explain it as if the reader has never met the idea. Everyday words only, one idea per sentence, no jargon left standing — use a technical term only where the question itself does, and explain it immediately. A short analogy is welcome where it earns its place.',
  },
  {
    id: 'casual',
    label: 'Casual',
    tip: 'Conversational prose — no bullets, no numbered lists.',
    prompt:
      'Casual: answer in conversational prose, the way it would be said out loud. No bullet points and no numbered lists — connect the points in sentences. Relaxed in tone, exact in fact.',
  },
  // `ascii` and `html` stood here until task 00228, when the reader moved both media
  // entries onto `MODES` as one Visual entry. Seven lengths remain: four about how long
  // the answer is and three about how it is shaped (task 00163).
]

const find = (table, id) => table.find((x) => x.id === id) || table[0]

export function modeOf(id) {
  return find(MODES, id)
}

export function levelOf(id) {
  return find(LEVELS, id)
}

// The two media levels task 00228 retired. A stored pair still naming one of them must
// not come back as **Neutral**: the reader chose a visual answer, so the choice survives
// the move (`00226` §4's migration, narrowed to these two ids).
const RETIRED_LEVELS = ['ascii', 'html']

/**
 * The pair a stored selection resolves to, with the retired media levels migrated
 * onto the Visual mode.
 *
 * @param {string} rawMode
 * @param {string} rawLevel
 * @returns {{ mode: string, level: string }}
 */
export function migratePair(rawMode, rawLevel) {
  const level = String(rawLevel ?? '').trim()
  if (RETIRED_LEVELS.includes(level)) return { mode: 'visual', level: 'neutral' }
  return { mode: modeOf(rawMode).id, level: levelOf(rawLevel).id }
}

// The neutral pair is the untouched default: no system message is sent for it, so
// existing chats keep behaving exactly as before (task 0131).
export function systemPrompt(modeId, levelId) {
  const mode = find(MODES, modeId)
  const level = find(LEVELS, levelId)
  if (mode.id === 'neutral' && level.id === 'neutral') return null
  return [mode.prompt, level.prompt].join('\n')
}