<script lang="ts">
  // One order's items as Search's cards and the reminders list them, one line each in one size: the
  // quantity, the name, the variation and the Seller SKU as a chip, with the Qty Total at their foot
  // when it says more than the one line.
  import type { SearchItem } from "./api/search";
  import { texts } from "../texts";

  let { items, total }: { items: SearchItem[]; total: number | null } = $props();
</script>

<ul class="items">
  {#each items as item, i (i)}
    <li>
      <span class="qty">×{item.quantity}</span>
      <span class="name">{item.name}</span>
      <span class="more">
        <span class="variant" class:none={!item.variant}>{item.variant}</span>
        {#if item.sku}<span class="sku">{item.sku}</span>{:else}<span></span>{/if}
      </span>
    </li>
  {/each}
  {#if total !== null}
    <li class="total">
      <span class="qty">{total}</span>
      <span class="head">{texts.search.total}</span>
    </li>
  {/if}
</ul>

<style>
  /* A table without heads: the name takes the room left, then the variation and the Seller SKU at
     widths of their own, so they line up from card to card. */
  .items {
    display: grid;
    grid-template-columns:
      2.4rem minmax(0, 1fr) minmax(0, var(--variant-width, 11rem))
      minmax(0, var(--sku-width, 9.5rem));
    align-items: baseline;
    gap: 0.15rem 0.9rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li,
  .more {
    display: contents;
  }

  .qty {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .name,
  .variant {
    overflow-wrap: anywhere;
  }

  .variant {
    color: var(--text-muted);
  }

  .head {
    align-self: center;
    color: var(--text-faint);
    font-size: 0.72rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }
</style>
