<script lang="ts">
  // The read's repeated orders under the New batch file list, while the list is the one read: one
  // line for the orders whose copies print the same (the first kept, the other copies left out), and
  // a card of the orders whose copies differ, each copy with its file, page, courier and tracking
  // ID, to pick the one to save or to leave the order out and save it in a later batch; an order a
  // batch of the date saved shows that batch's label instead, to keep it so. Nothing is picked for a
  // changed order until the owner picks.
  import type { RepeatView } from "./api/batch";
  import { changed, sameLeftOut } from "./repeats";
  import SummaryCard from "./SummaryCard.svelte";
  import { texts } from "../texts";

  let {
    repeats,
    busy,
    error,
    onPick,
  }: {
    repeats: RepeatView[];
    busy: boolean;
    error: string | null;
    // A copy picked, or `null` to leave every copy of the order out.
    onPick: (orderId: string, copy: number | null) => void;
  } = $props();

  const words = texts.repeats;
  const same = $derived(sameLeftOut(repeats));
  const differing = $derived(changed(repeats));
</script>

{#if same.copies > 0}
  <p class="same">{words.sameLeftOut(same.orders, same.copies, same.byFile)}</p>
{/if}
{#if error}
  <p class="error">{error}</p>
{/if}
{#if differing.length > 0}
  <SummaryCard heading={words.changedHead}>
    <p class="help">{words.changedHelp}</p>
    {#each differing as order (order.order_id)}
      <fieldset class="order" disabled={busy}>
        <legend
          ><span class="id">{order.order_id}</span>{#if order.saved}<span class="muted">{words.savedIn(order.saved.batch)}</span
            >{/if}<span class="muted">{words.difference(order.difference)}</span></legend
        >
        {#if order.saved}
          <label>
            <input
              type="radio"
              name="pick-{order.order_id}"
              checked={order.picked && order.kept === null}
              onchange={() => onPick(order.order_id, null)}
            />
            <span>{words.keep(order.saved.batch)}</span>
            <span>{order.saved.courier ?? ""}</span>
            <span class="id">{order.saved.tracking_id ?? ""}</span>
          </label>
        {/if}
        {#each order.copies as copy (copy.copy)}
          <label>
            <input
              type="radio"
              name="pick-{order.order_id}"
              checked={order.picked && order.kept === copy.copy}
              onchange={() => onPick(order.order_id, copy.copy)}
            />
            <span>{words.copy(copy.file, copy.page_start)}</span>
            <span>{copy.courier ?? ""}</span>
            <span class="id">{copy.tracking_id ?? ""}</span>
          </label>
        {/each}
        {#if !order.saved}
          <label>
            <input
              type="radio"
              name="pick-{order.order_id}"
              checked={order.picked && order.kept === null}
              onchange={() => onPick(order.order_id, null)}
            />
            <span class="wide">{words.leaveOut}</span>
          </label>
        {/if}
      </fieldset>
    {/each}
  </SummaryCard>
{/if}

<style>
  .same {
    margin: -0.25rem 0 0.75rem;
    color: var(--warn);
  }

  .help {
    margin: 0;
    padding: 0.5rem 0.75rem;
    color: var(--text-muted);
    font-size: 0.9rem;
  }

  .order {
    margin: 0;
    padding: 0.4rem 0.75rem 0.6rem;
    border: none;
    border-top: 1px solid var(--border-soft);
  }

  legend {
    display: contents;
  }

  legend .muted {
    margin-left: 0.75rem;
    color: var(--warn);
    font-size: 0.9rem;
  }

  /* Each copy on its own row, the file, courier and tracking ID in columns. */
  label {
    display: grid;
    grid-template-columns: 1.5rem 8rem 9rem minmax(0, 1fr);
    align-items: center;
    padding: 0.15rem 0 0.15rem 0.5rem;
    cursor: pointer;
  }

  .wide {
    grid-column: 2 / -1;
  }

  .id {
    font-variant-numeric: tabular-nums;
  }
</style>
