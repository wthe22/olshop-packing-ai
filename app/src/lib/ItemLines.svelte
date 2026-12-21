<script lang="ts">
  // The items of one order content, a line each: the quantity, the name, the variation and the Seller
  // SKU, each in a column of its own, on every screen that lists order contents.
  import type { ItemLine } from "./api/summary";

  let { items }: { items: ItemLine[] } = $props();
</script>

{#each items as item, i (i)}
  <div class="item-line">
    <span class="qty">×{item.quantity}</span>
    <span>{item.name}</span>
    <span class="variant">{item.variant}</span>
    {#if item.sku}<span class="sku">{item.sku}</span>{/if}
  </div>
{/each}

<style>
  .qty {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .variant {
    color: var(--text-muted);
  }
</style>
