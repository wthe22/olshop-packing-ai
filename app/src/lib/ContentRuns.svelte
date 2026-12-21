<script lang="ts">
  // A group's order contents in printing order, opened under its row on the Sort screen and on a Day
  // card: a ruled row each, its items as the summaries list them, then its orders. The list has no
  // columns of its own: the row it stands under gives it its room, the widths of its items' columns
  // (`ItemLines`) and `--orders-width`, so the names stand under the group's and the orders under its
  // orders. A long list is drawn in steps.
  import type { ContentRun } from "./api/summary";
  import ItemLines from "./ItemLines.svelte";
  import { Steps, nearEnd } from "./steps.svelte";
  import { texts } from "../texts";

  let { runs }: { runs: ContentRun[] } = $props();

  const steps = new Steps();
</script>

<table class="contents" aria-label={texts.plan.expand}>
  <tbody>
    {#each runs.slice(0, steps.shown) as run, i (i)}
      <tr>
        <td class="items">
          {#if run.items.length === 0}<span class="none">{texts.plan.noContents}</span>{/if}
          <ItemLines items={run.items} />
        </td>
        <td class="orders">{run.orders.toLocaleString("en-US")}</td>
      </tr>
    {/each}
  </tbody>
</table>
{#if runs.length > steps.shown}
  {#key steps.shown}<div class="more" use:nearEnd={steps.more}></div>{/key}
{/if}

<style>
  .contents {
    width: 100%;
    border-collapse: collapse;
  }

  td {
    padding: 0.25rem 0;
    vertical-align: baseline;
    overflow-wrap: anywhere;
  }

  /* The line between two contents. `--rule-width`: the card's, where the list ends before it. */
  .items {
    position: relative;
  }

  tr + tr .items::before {
    position: absolute;
    top: 0;
    left: 0;
    width: var(--rule-width, calc(100% + var(--orders-width, 3rem)));
    border-top: 1px solid var(--border-soft);
    content: "";
  }

  .orders {
    width: var(--orders-width, 3rem);
    text-align: right;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  /* Under the items' names. */
  .none {
    padding-left: calc(var(--item-quantity) + 0.75rem);
    color: var(--text-muted);
  }

  .more {
    height: 1px;
  }
</style>
