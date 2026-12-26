<script>
  // Presentational slash-command palette (task 0128): the composer owns the
  // draft, the selection index and the key routing — this component only
  // renders the row list and reports clicks.
  const props = $props()
</script>

{#if props.visible}
  <div class="palette">
    <div class="palette-title">
      {props.command ? `/${props.command} — pick a message` : 'Commands'}
    </div>
    {#if !props.items.length}
      <div class="palette-empty">No matches.</div>
    {/if}
    {#each props.items as item, i (item.key)}
      <button class="palette-row" class:sel={i === props.sel}
              onclick={() => props.onpick(item)}>
        <span class="palette-label">{item.label}</span>
      </button>
    {/each}
  </div>
{/if}