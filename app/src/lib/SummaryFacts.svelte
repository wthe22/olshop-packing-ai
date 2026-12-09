<script lang="ts">
  // A part of ruled rows as the PDF prints it: a bold key, the text, then up to two counts. A row
  // without a key starts its text at the left; one without counts runs it to the right.
  import type { Count, FactRow } from "./api/summary";
  import SummaryCard from "./SummaryCard.svelte";

  let { heading, right, rows }: { heading: string; right: string | null; rows: FactRow[] } = $props();

  // The text's columns: from the key's when there is none, up to the counts' end when there are none.
  const hasCounts = (row: FactRow) => row.counts.some((count) => count !== null);
  const span = (row: FactRow) => `${row.key === null ? 1 : 2} / ${hasCounts(row) ? 3 : -1}`;
  const counted = (count: Count) => `${count.n.toLocaleString("en-US")} ${count.n === 1 ? count.one : count.many}`;
</script>

<SummaryCard {heading} {right}>
  <div class="rows">
    {#each rows as row, i (i)}
      <div class="row" class:bold={row.bold}>
        {#if row.key !== null}<span class="key">{row.key}</span>{/if}
        <span class="text" style:grid-column={span(row)}>{row.text}</span>
        {#if hasCounts(row)}
          {#each row.counts as count, c (c)}
            <span class="count">{count ? counted(count) : ""}</span>
          {/each}
        {/if}
      </div>
    {/each}
  </div>
</SummaryCard>

<style>
  /* Ruled rows: the key, 3.5rem or as wide as the part's widest, the text taking the room left,
     then two counts of 7rem; the rows share the columns, so their texts stand in line. A row's
     side padding counts in the first and the last column, so those are 0.75rem wider. */
  .rows {
    display: grid;
    grid-template-columns: minmax(4.25rem, max-content) minmax(0, 1fr) 7rem 7.75rem;
    column-gap: 0.9rem;
  }

  .row {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: baseline;
    padding: 0.3rem 0.75rem;
    border-bottom: 1px solid var(--border-soft);
  }

  .row:last-child {
    border-bottom: none;
  }

  .bold,
  .key {
    font-weight: 600;
  }

  .key {
    white-space: nowrap;
  }

  .text {
    overflow-wrap: anywhere;
  }

  .count {
    font-variant-numeric: tabular-nums;
  }
</style>
