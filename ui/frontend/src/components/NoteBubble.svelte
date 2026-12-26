<script>
  import Icon from '@iconify/svelte/dist/OfflineIcon.svelte'
  import paperclip from '@iconify-icons/iconoven/paperclip'

  /**
   * One study note card (task 00196, split out of `StudyNotes.svelte`).
   *
   * The bar renders **two** lists now — the open conversation's notes and the labelled
   * group of notes with no conversation — so the card is its own component rather than
   * the same eleven lines of markup written twice (`AGENTS.md`: one component per
   * concern; prefer new small modules over growing existing ones).
   *
   * Everything on the card is unchanged from `StudyNotes.svelte`: the paper-clip mark is
   * drawn from the pack (task 00189, `docs/UI_Preferences.md` §6 — a figure comes from a pack,
   * not a hand-drawn path), the source line is a real `<button>` carrying the passage as
   * its `aria-label` (task 00183, §11), and the × is a real button so keyboard parity
   * holds (task 00166).
   */
  const props = $props()

  // Task 00224 (reader: *"can it be bigger and bleed beyond (outward) from the container?"*): 24 px,
  // swept — and **this constant is the only place the size is written**, because the `.note-clip` span
  // in `styles/study-notes.css` carries no width or height and shrink-wraps the glyph. The bleed is a
  // CSS token (`--note-clip-bleed`), the scroller's padding and the mark's offset at once; the
  // placement and the sweep are measured in that stylesheet's comment.
  const CLIP_PX = 24

  // What the source line says out loud: which block, and the block's own first words.
  function sourceTitle(n) {
    const q = n.anchor?.quote ? n.anchor.quote.slice(0, 60) : ''
    return q
      ? `Scroll to block ${n.anchor.block + 1}: ${q}`
      : `Scroll to block ${n.anchor.block + 1}`
  }
</script>

<!-- Task 00189's `class:anchored` hook is gone (task 00224): it only widened a card's gutter for a
     mark that sat inside it. The mark crosses the edge now, so every card has the same 28 px gutter
     and the presence of `.note-clip` is the state. -->
<li class="note-bubble" class:leaving={!!props.leaving}>
  <p class="note-text">{props.note.text}</p>
  {#if props.note.anchor}
    <!-- Task 00189: the attachment is visible on the card before the reader opens it.
         Decorative — `aria-hidden` — because the source line beside it already says
         *which* passage is attached, so the clip is never the only signal. -->
    <span class="note-clip" aria-hidden="true">
      <Icon icon={paperclip} width={CLIP_PX} height={CLIP_PX} focusable="false" />
    </span>
    <!-- Task 00183: the source line is a real control, not text. A non-interactive
         element carrying a click is the defect 00003 recorded on the dialog backdrop;
         `aria-label` names *which* passage, the way §9's marks do, and the visible text
         keeps saying what the note is attached to. -->
    <button
      class="note-source"
      type="button"
      title={sourceTitle(props.note)}
      aria-label={sourceTitle(props.note)}
      onclick={() => props.onnavigate(props.note.anchor)}
    >
      from block {props.note.anchor.block + 1}
      {#if props.note.anchor.quote}· {props.note.anchor.quote.slice(0, 48)}{/if}
    </button>
  {/if}
  <!-- the × is per note and small, and it is not the only way to delete: the button is a
       real button, so keyboard parity holds (task 00166 step 9) -->
  <button
    class="note-x"
    title="Delete this note"
    aria-label={`Delete note: ${props.note.text.slice(0, 40)}`}
    onclick={() => props.onremove(props.note.id)}
  >×</button>
</li>
