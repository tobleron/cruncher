<script>
  // Task 00150 / 00233: the export card — one component per tool rail id.
  //
  // Both formats are built in the browser from the open conversation: the transcript is already in
  // the client, the file lands in the reader's downloads, and jspdf is imported on demand so the main
  // bundle is untouched. The frame (`Dialog.svelte`) owns the backdrop, the centring, the focus trap,
  // Escape/backdrop cancel and the focus return (§1); this card supplies its own content only.
  //
  // §1 obliges Cancel **and Apply**; this card carries Cancel and no Apply, and the reason is
  // recorded here: its contents are **actions**, not a choice, so nothing is pending and there is
  // nothing to commit — each entry writes its file when it is clicked (task 00179).
  import { toMarkdown, exportBaseName, download } from '../lib/transcript.js'
  import { buildPdf } from '../lib/pdf.js'
  import Dialog from './Dialog.svelte'

  const props = $props()

  let exporting = $state('') // '' | 'markdown' | 'pdf'
  let exported = $state('')
  let exportError = $state('')

  const exportTarget = $derived(props.conversation && (props.conversation.messages || []).length)

  async function exportChat(format) {
    const conv = props.conversation
    if (!conv || exporting) return
    exporting = format
    exported = ''
    exportError = ''
    try {
      if (format === 'markdown') {
        const name = download(
          `${exportBaseName(conv, props.ordinal)}.md`,
          toMarkdown(conv, props.ordinal),
          'text/markdown;charset=utf-8',
        )
        exported = `${name} written to your downloads.`
      } else {
        const doc = await buildPdf(conv, props.ordinal)
        const name = `${exportBaseName(conv, props.ordinal)}.pdf`
        doc.save(name)
        exported = `${name} written to your downloads.`
      }
    } catch (e) {
      exportError = `export failed — ${String(e.message || e)}`
    } finally {
      exporting = ''
    }
  }
</script>

<Dialog open title="dialog-export" trigger={props.trigger} oncancel={props.oncancel} slotClass="menu-dialog export">
  <h2 id="dialog-export">Export</h2>
  <ul class="menu-list" aria-label="Export">
    <li>
      <button class="menu-entry" title="Export the open conversation as Markdown"
              disabled={!exportTarget || !!exporting}
              onclick={() => exportChat('markdown')}>
        {exporting === 'markdown' ? 'Writing Markdown…' : 'Export as Markdown'}
      </button>
    </li>
    <li>
      <button class="menu-entry" title="Export the open conversation as PDF"
              disabled={!exportTarget || !!exporting}
              onclick={() => exportChat('pdf')}>
        {exporting === 'pdf' ? 'Writing PDF…' : 'Export as PDF'}
      </button>
    </li>
  </ul>
  <p class="menu-note" role="status">
    {#if exportError}<span class="panel-error" role="alert">{exportError}</span>
    {:else if exporting}{exporting === 'pdf' ? 'laying out the pages…' : 'collecting the transcript…'}
    {:else if exported}{exported}
    {:else if !exportTarget}Nothing to export yet — open a conversation with at least one message.
    {:else}Both files carry the same transcript.{/if}
  </p>
  <div class="panel-actions">
    <button class="panel-action ghost" type="button" onclick={props.oncancel}>Cancel</button>
  </div>
</Dialog>