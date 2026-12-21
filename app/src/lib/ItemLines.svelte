<script lang="ts">
  // The items of one order content, a line each: the quantity, the name and the variation, each in a
  // column of its own, on every screen that lists order contents.
  import type { ItemLine } from "./api/summary";

  let { items }: { items: ItemLine[] } = $props();
</script>

{#each items as item, i (i)}
  <div class="line">
    <span class="qty">×{item.quantity}</span>
    <span>{item.name}</span>
    <span class="variant">{item.variant}</span>
  </div>
{/each}

<style>
  /* `--item-name`: the names' column where the list is narrower than a summary's. */
  .line {
    display: grid;
    grid-template-columns: 2.2rem var(--item-name, minmax(0, 26rem)) minmax(0, 1fr);
    gap: 0 0.75rem;
  }

  .qty {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .variant {
    color: var(--text-muted);
  }
</style>
