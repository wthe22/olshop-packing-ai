<script lang="ts">
  // What **Check data** found on the date: every order has what its label holds; or the
  // empty cells its labels fill, each order and column, with **Read labels again**; or, when the
  // date's label PDFs are not all there, the empty cells, which cannot be filled.
  import { texts } from "../texts";
  import type { CheckData } from "./api/day";
  import { access } from "./readOnly.svelte";

  let {
    data,
    onReadAgain,
  }: {
    data: CheckData;
    onReadAgain: () => void;
  } = $props();

  let open = $state(false);
</script>

<section class="check">
  {#if data.cells.length === 0}
    <p>{texts.day.checkedNone(data.recoverable)}</p>
  {:else}
    <p>
      <button class="link" onclick={() => (open = !open)}
        >{texts.day.checkedCells(data.cells.length, data.recoverable)}</button
      >
      {#if data.recoverable && !access.dateLocked}
        <button onclick={onReadAgain}>{texts.day.readAgain}</button>
      {/if}
    </p>
    {#if open}
      <ul>
        {#each data.cells as cell (`${cell.order_id} ${cell.column}`)}
          <li>{texts.day.checkedCell(cell.order_id, cell.batch, cell.column)}</li>
        {/each}
      </ul>
    {/if}
  {/if}
</section>

<style>
  .check {
    margin: 0 0 0.9rem;
    color: var(--text-muted);
  }

  p {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    margin: 0;
  }

  ul {
    max-height: 12rem;
    margin: 0.4rem 0 0;
    overflow-y: auto;
  }
</style>
