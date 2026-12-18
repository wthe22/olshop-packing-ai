<script lang="ts">
  // The orders *Check* found saved on the 7 dates before, a warning only: under the New batch file
  // list after a read, under the Day screen's batches, and under the Plan screen's warnings. Found
  // orders are folded into one line, an order counted once; it opens a table of them, one row an
  // order with every date and batch that saved it and what its label there differs in, the true
  // repeats (the same label) first. *none* when nothing was found. Before a check, *not checked* and
  // **Check** where the screen has one; the Plan screen has none and shows nothing until then. The
  // result is never saved.
  import type { EarlierView } from "./api/batch";
  import { earlierOrders } from "./repeats";
  import { formatShortDay } from "../dates";
  import FoldedList from "./FoldedList.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { texts } from "../texts";

  let {
    earlier: views,
    checking = false,
    error = null,
    onCheck,
  }: {
    // What *Check* found; `null` before it.
    earlier: EarlierView[] | null;
    checking?: boolean;
    error?: string | null;
    onCheck?: () => void;
  } = $props();

  const words = texts.repeats;
  const columns = words.earlierColumns;
  const orders = $derived(views === null ? null : earlierOrders(views));
  const same = $derived(orders?.filter((order) => order.same).length ?? 0);
</script>

{#if orders !== null && orders.length > 0}
  <FoldedList label={words.earlierFound(orders.length)}>
    <SummaryCard heading={words.earlierHead} right={words.earlierSplit(same, orders.length - same)}>
      <table>
        <thead>
          <tr>
            <th class="order">{columns.order}</th>
            <th class="saved">{columns.savedOn}</th>
            <th>{columns.differs}</th>
          </tr>
        </thead>
        {#each orders as order (order.order_id)}
          <tbody>
            {#each order.saved as saved, i (i)}
              <tr>
                {#if i === 0}<td class="order" rowspan={order.saved.length}>{order.order_id}</td>{/if}
                <td>{words.earlierSaved(formatShortDay(saved.day), saved.batch)}</td>
                <td>{words.earlierDiffers(saved.difference)}</td>
              </tr>
            {/each}
          </tbody>
        {/each}
      </table>
    </SummaryCard>
  </FoldedList>
{:else if orders !== null || onCheck}
  <p class="earlier">
    <span>{words.earlierHead}:</span>
    {#if orders !== null}
      <span class="muted">{words.earlierNone}</span>
    {:else}
      <span class="muted">{checking ? words.earlierChecking : words.earlierNotChecked}</span>
      <button class="small" disabled={checking} onclick={onCheck}>{words.check}</button>
    {/if}
  </p>
{/if}
{#if error}
  <p class="error">{error}</p>
{/if}

<style>
  p {
    margin: 0 0 var(--gap);
  }

  .earlier {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .muted {
    color: var(--text-muted);
  }

  button.small {
    padding: 0.05rem 0.7rem;
    font-size: 0.86rem;
  }

  /* An order's dates are lines of one row: no rule between them, and none under the table's last. */
  tbody tr:not(:last-child) td:not(.order),
  tbody:last-child td.order {
    border-bottom: none;
  }

  th.order,
  td.order {
    width: 13rem;
    font-variant-numeric: tabular-nums;
  }

  th.saved {
    width: 14rem;
  }
</style>
