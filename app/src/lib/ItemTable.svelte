<script lang="ts">
  // One order's items as a framed table of their own, under the reminder that opened them: its own heads
  // and columns, not the row's, and the Qty Total at the foot when it says more than the one line. The
  // lines and the heads are those of the contents opened on the Sort and Day screens.
  import type { SearchItem } from "./api/search";
  import { texts } from "../texts";
  import ItemLines from "./ItemLines.svelte";

  let { items, total }: { items: SearchItem[]; total: number | null } = $props();

  const words = texts.summary.columns;
</script>

<div class="table">
  <div class="heads">
    <div class="item-line">
      <span></span>
      <span>{words.item}</span>
      <span>{words.variant}</span>
      <span>{words.sku}</span>
    </div>
  </div>
  <ItemLines {items} />
  {#if total !== null}
    <div class="item-line total">
      <span class="qty">{total}</span>
      <span class="name">{texts.search.total}</span>
    </div>
  {/if}
</div>

<style>
  .table {
    container-type: inline-size;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: clip;
  }

  /* The name takes the room left; the variation and the Seller SKU stand at widths of their own, so two
     tables open one above the other line up. */
  .table :global(.item-line) {
    grid-template-columns: 2.2rem minmax(0, 1fr) 10rem 10rem;
    column-gap: 1.2rem;
    padding: 0.3rem 0.75rem;
    overflow-wrap: anywhere;
  }

  @container (max-width: 60rem) {
    .table :global(.item-line) {
      grid-template-columns: 2.2rem minmax(0, 1fr) 7.5rem 9rem;
    }
  }

  .table > :global(.item-line + .item-line) {
    border-top: 1px solid var(--border-soft);
  }

  .table :global(.sku) {
    border: 1px solid var(--border-strong);
    background: transparent;
  }

  .heads {
    border-bottom: 1px solid var(--border);
    background: var(--surface-hover);
    color: var(--text-faint);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .total .qty {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .total .name {
    align-self: center;
    color: var(--text-faint);
    font-size: 0.72rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }
</style>
