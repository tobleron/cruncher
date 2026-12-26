<script>
  // The citation opened at the page it names (`00368`, criterion 1, from `00292`).
  //
  // The frame is `Dialog.svelte` and nothing here repeats it: the backdrop, the centring, the focus trap,
  // Escape and the backdrop both cancelling, and the focus returning to the trigger (`docs/UI_Preferences.md` §1).
  // The card is **portalled**, so it centres on the viewport and not inside the Search card it was opened from —
  // the second time that trap was measured is task 00220.
  //
  // **The card holds the page and stays open.** The reader's rule is that a card closes when there is nothing left
  // in it to do, and this one still holds the book they were sent to (`docs/UI_Preferences.md` §1).
  //
  // **A row with no page names that and opens nothing.** Measured: the search rows carry `page_range` on **0 of 4**
  // and **3 of 754** chunk files carry one in their own head, while the entry's map carries **1 604** page lines —
  // so most rows do not reach a page, and a page invented for one would send the reader somewhere the citation
  // never named (`lib/originals.js`).
  import Dialog from './Dialog.svelte'
  import { chapterName, citedPage, pageUrl } from '../lib/originals.js'

  const props = $props()

  // Props:
  //   row     — the search row the citation came from, or `null`
  //   trigger — the element that opened it; focus returns here on close
  //   oncancel — called by Escape and by a backdrop click
  const page = $derived(citedPage(props.row))
</script>

{#if props.row}
  <Dialog open title="dialog-original" trigger={props.trigger} oncancel={props.oncancel} slotClass="menu-dialog original">
    <h2 id="dialog-original">{chapterName(props.row)}</h2>

    <p class="original-page" aria-live="polite">
      {#if page !== null}
        Page {page} of the original
      {:else}
        No page recorded for this chapter
      {/if}
    </p>

    {#if page !== null}
      <!-- The reader's own file at the cited page. `title` names what the frame holds, because an
           `<iframe>` has no accessible name of its own. -->
      <iframe
        class="original-frame"
        src={pageUrl(props.row.name, page)}
        title={`${chapterName(props.row)} — page ${page} of the original`}
      ></iframe>
    {/if}
  </Dialog>
{/if}