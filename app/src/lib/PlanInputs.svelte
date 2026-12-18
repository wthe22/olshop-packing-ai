<script lang="ts">
  // The Plan screen's check of what was read, before saving: the batch's orders by shop on one
  // line, so a missing download shows as a missing shop, and *4 input PDFs ▸* opening each input
  // PDF with its shops, pages and orders in the card the Summary screen's inputs use, with no head of
  // its own under the fold line; the shops' column holds two shop names on a big window.
  import type { InputView, ShopOrders } from "./api/batch";
  import SummaryCard from "./SummaryCard.svelte";
  import FoldButton from "./FoldButton.svelte";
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
  <FoldButton label={words.inputs(inputs.length)} {open} onToggle={() => (open = !open)} />
</div>

{#if open}
  <SummaryCard>
    <table>
      <thead>
        <tr>
          <th>{columns.file}</th>
          <th class="shops-column">{columns.shops}</th>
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
    margin-bottom: var(--gap);
    font-size: 0.95rem;
  }

  .list {
    color: var(--text);
  }

  .muted {
    color: var(--text-muted);
  }

  th.shops-column {
    width: min(22rem, 20vw);
  }
</style>
