<script lang="ts">
  // The Plan screen's check of what was read, before saving: the batch's orders by shop on one
  // line, so a missing download shows as a missing shop, and *Inputs ▸* opening each input PDF
  // with its shops, pages and orders in the card the Summary screen's inputs use.
  import type { InputView, ShopOrders } from "./api/batch";
  import SummaryCard from "./SummaryCard.svelte";
  import { texts } from "../texts";

  let { shops, inputs }: { shops: ShopOrders[]; inputs: InputView[] } = $props();

  const words = texts.plan;
  const columns = texts.summary.columns;
  const named = $derived(shops.filter((shop) => shop.shop !== null).length);
  let open = $state(false);
</script>

<div class="shops">
  {#if named > 0}<span>{words.shops(named)}</span>{/if}
  <span class="list">
    {shops.map((shop) => words.shopOrders(shop.shop ?? words.noShop, shop.orders)).join(" · ")}
  </span>
  <button class="link" aria-expanded={open} onclick={() => (open = !open)}>{words.inputs}</button>
</div>

{#if open}
  <SummaryCard heading={words.inputsHead}>
    <table>
      <thead>
        <tr>
          <th>{columns.file}</th>
          <th>{columns.shops}</th>
          <th class="num">{columns.pages}</th>
          <th class="num">{columns.orders}</th>
        </tr>
      </thead>
      <tbody>
        {#each inputs as input (input.path)}
          <tr>
            <td>{input.name}</td>
            <td class="muted">{input.shops.join(", ")}</td>
            <td class="num">{input.pages}</td>
            <td class="num">{input.orders}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </SummaryCard>
{/if}

<style>
  .shops {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.25rem 0.5rem;
    margin-bottom: 0.75rem;
    font-size: 0.95rem;
  }

  .list {
    color: var(--text);
  }

  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--link);
    cursor: pointer;
  }

  .muted {
    color: var(--text-muted);
  }
</style>
