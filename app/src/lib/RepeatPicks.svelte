<script lang="ts">
  // The pick, the Fix of the orders whose copies differ: each such order with its copies, a radio per
  // copy (its file, page, courier and tracking ID), the choice to leave it out and save it in a later
  // batch, and for an order a batch of this date saved, that batch's label to keep. A pick is sent at
  // once and kept for this batch; **Close** (and Esc, the caller's) ends the fix. Only the view lives
  // here.
  import type { RepeatView } from "./api/batch";
  import { changed } from "./repeats";
  import Dialog from "./Dialog.svelte";
  import { texts } from "../texts";

  let {
    repeats,
    fileNumber,
    busy,
    error,
    onPick,
    onClose,
  }: {
    // The read's repeated orders as they now are.
    repeats: RepeatView[];
    // The number the list gives the batch's file at a place (from 1).
    fileNumber: (file: number) => number;
    busy: boolean;
    error: string | null;
    // A copy picked, or `null` to leave every copy of the order out.
    onPick: (orderId: string, copy: number | null) => void;
    onClose: () => void;
  } = $props();

  const words = texts.repeats;
  const differing = $derived(changed(repeats));
</script>

<Dialog title={texts.findings.picksTitle(differing.length)} width="46rem">
  <p class="help">{words.changedHelp}</p>
  <!-- A pick the back end refused goes back: the choices are drawn again with its error. -->
  {#key error}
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
          <span>{words.copy(fileNumber(copy.file), copy.page_start)}</span>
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
  {/key}
  {#if error}<p class="refused">{error}</p>{/if}
  <div class="foot">
    <button disabled={busy} onclick={onClose}>{texts.findings.close}</button>
  </div>
</Dialog>

<style>
  .help {
    margin: 0 0 0.5rem;
    color: var(--text-muted);
    font-size: 0.9rem;
  }

  .order {
    margin: 0;
    padding: 0.4rem 0 0.6rem;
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
    grid-template-columns: 1.5rem 10.5rem 9rem minmax(0, 1fr);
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

  .refused {
    margin: 0.5rem 0 0;
    color: var(--danger);
  }

  .foot {
    display: flex;
    justify-content: flex-end;
    padding-top: 0.75rem;
    border-top: 1px solid var(--border-soft);
  }
</style>
