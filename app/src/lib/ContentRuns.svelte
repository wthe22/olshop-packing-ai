<script lang="ts">
  // A group's order contents in printing order, opened under its row on the Sort screen and on a Day
  // card: a ruled row each, its items as the summaries list them, then its orders in bold. The row it
  // stands under gives its room, so the orders line up under the group's own; in a small window the list
  // takes the whole card, and each number says *orders*. A long list is drawn in steps.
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
        <td class="orders"
          >{run.orders.toLocaleString("en-US")}<span class="word">{` ${texts.day.orderWord(run.orders)}`}</span></td
        >
      </tr>
    {/each}
  </tbody>
</table>
{#if runs.length > steps.shown}
  {#key steps.shown}<div class="more" use:nearEnd={steps.more}></div>{/key}
{/if}

<style>
  .contents {
    --item-name: minmax(0, 1.4fr);

    width: 100%;
    border-collapse: collapse;
  }

  td {
    padding: 0.25rem 0;
    border-top: 1px solid var(--border-soft);
    vertical-align: baseline;
    overflow-wrap: anywhere;
  }

  tr:first-child td {
    border-top: none;
  }

  .orders {
    width: 3.5rem;
    font-weight: 600;
    text-align: right;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .word {
    display: none;
    color: var(--text-muted);
    font-weight: normal;
  }

  @container (max-width: 60rem) {
    .orders {
      width: 6rem;
    }

    /* One width, so the numbers stand under each other. */
    .word {
      display: inline-block;
      width: 2.85rem;
      margin-left: 0.3rem;
      text-align: left;
    }
  }

  /* Under the items' names. */
  .none {
    padding-left: 2.95rem;
    color: var(--text-muted);
  }

  .more {
    height: 1px;
  }
</style>
