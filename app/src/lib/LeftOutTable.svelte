<script lang="ts">
  // The copies left out of a batch as a table, on New batch, the Sort screen and a Day card: the
  // order, the copy left out (its file and pages) and the copy kept (its file and first page, the batch
  // of the date that saved the order, or none); on a Day card the pages in no copy too, with why. A long
  // file name is cut with … and shown whole on hover; the columns keep set widths. The card has no
  // head: the fold line over it is its head.
  import type { LeftOutRow, PagesRow } from "./repeats";
  import SummaryCard from "./SummaryCard.svelte";
  import { texts } from "../texts";

  let { copies, pages = [] }: { copies: LeftOutRow[]; pages?: PagesRow[] } = $props();

  const words = texts.repeats;
  const columns = words.leftOutColumns;
</script>

{#snippet where(file: string, start: number, end: number)}
  <span class="where"
    ><span class="file" title={file}>{file}</span>{" "}<span class="page">{words.pages(start, end)}</span></span
  >
{/snippet}

<SummaryCard>
  {#if copies.length > 0}
    <table>
      <colgroup><col class="order" /><col /><col /></colgroup>
      <thead>
        <tr>
          <th>{columns.order}</th>
          <th>{columns.leftOut}</th>
          <th>{columns.kept}</th>
        </tr>
      </thead>
      <tbody>
        {#each copies as copy, i (i)}
          <tr>
            <td class="id">{copy.order_id}</td>
            <td>{@render where(copy.file, copy.start, copy.end)}</td>
            <td>
              {#if copy.kept === null}
                <span class="muted">{words.keptNone}</span>
              {:else if "batch" in copy.kept}
                {words.keptBatch(copy.kept.batch)}
              {:else}
                {@render where(copy.kept.file, copy.kept.page, copy.kept.page)}
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
  {#if pages.length > 0}
    <table>
      <colgroup><col /><col class="why" /></colgroup>
      <thead>
        <tr>
          <th>{columns.pages}</th>
          <th>{columns.why}</th>
        </tr>
      </thead>
      <tbody>
        {#each pages as run, i (i)}
          <tr>
            <td>{@render where(run.file, run.start, run.end)}</td>
            <td>{run.why}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</SummaryCard>

<style>
  table {
    table-layout: fixed;
  }

  table + table {
    border-top: 1px solid var(--border);
  }

  col.order {
    width: 11rem;
  }

  col.why {
    width: 16rem;
  }

  .id {
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  /* A file name cut to its cell, its pages always shown after it. */
  .where {
    display: flex;
    min-width: 0;
  }

  .file {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .page {
    flex: none;
    margin-left: 0.35em;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .muted {
    color: var(--text-muted);
  }
</style>
