<script lang="ts">
  // The copies left out of a batch as a table, on New batch, the Sort screen and a Day card, by Order ID:
  // the order, the copy left out (its file and pages) and the copy kept (its file and first page, the
  // batch of the date that saved the order, or none); on a Day card the pages in no copy too, with why.
  // Pages stand in a narrow column of their own, so they line up. A long file name is cut in the middle,
  // so its end stays in view, and shown whole on hover. A copy whose file was taken off since the read is
  // struck through, its copy kept left empty: it is in the batch no more. The card has no head: the fold line over it is its head; `bare`, inside a card
  // already (a finding's line), it is the table alone.
  import type { LeftOutRow, PagesRow } from "./repeats";
  import SummaryCard from "./SummaryCard.svelte";
  import { texts } from "../texts";

  let {
    copies,
    pages = [],
    bare = false,
  }: { copies: LeftOutRow[]; pages?: PagesRow[]; bare?: boolean } = $props();

  const words = texts.repeats;
  const columns = words.leftOutColumns;
  // How much of a name's end stays in view when it is cut.
  const END = 16;

  const rows = $derived(
    [...copies].sort((a, b) => a.order_id.localeCompare(b.order_id, undefined, { numeric: true })),
  );
  const cut = (name: string) => {
    const at = Math.max(0, name.length - END);
    return [name.slice(0, at), name.slice(at)];
  };
</script>

{#snippet file(name: string)}
  {@const [start, end] = cut(name)}
  <span class="file" title={name}
    >{#if start}<span class="start">{start}</span>{/if}<span class="end">{end}</span></span
  >
{/snippet}

{#snippet tables()}
  {#if rows.length > 0}
    <table>
      <colgroup><col class="order" /><col /><col class="page" /><col /><col class="page" /></colgroup>
      <thead>
        <tr>
          <th>{columns.order}</th>
          <th>{columns.leftOut}</th>
          <th></th>
          <th>{columns.kept}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each rows as copy, i (i)}
          <tr class:gone={copy.gone}>
            <td class="id">{copy.order_id}</td>
            <td>{@render file(copy.file)}</td>
            <td class="page">{words.pages(copy.start, copy.end)}</td>
            {#if copy.gone}
              <td></td>
              <td></td>
            {:else if copy.kept === null}
              <td class="muted">{words.keptNone}</td>
              <td></td>
            {:else if "batch" in copy.kept}
              <td>{words.keptBatch(copy.kept.batch)}</td>
              <td></td>
            {:else}
              <td>{@render file(copy.kept.file)}</td>
              <td class="page">{words.pages(copy.kept.page, copy.kept.page)}</td>
            {/if}
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
  {#if pages.length > 0}
    <table>
      <colgroup><col /><col class="page" /><col class="why" /></colgroup>
      <thead>
        <tr>
          <th>{columns.pages}</th>
          <th></th>
          <th>{columns.why}</th>
        </tr>
      </thead>
      <tbody>
        {#each pages as run, i (i)}
          <tr>
            <td>{@render file(run.file)}</td>
            <td class="page">{words.pages(run.start, run.end)}</td>
            <td>{run.why}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
{/snippet}

{#if bare}
  {@render tables()}
{:else}
  <SummaryCard>{@render tables()}</SummaryCard>
{/if}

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

  col.page {
    width: 5rem;
  }

  col.why {
    width: 18rem;
  }

  .id,
  .page {
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  /* A file name cut in the middle: its start gives way with …, its end always shows. */
  .file {
    display: flex;
    min-width: 0;
  }

  .start {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: pre;
  }

  .end {
    flex: none;
    white-space: pre;
  }

  .muted {
    color: var(--text-muted);
  }

  /* A copy in a file taken off since the read: grey and struck, never colour alone. */
  tr.gone td {
    color: var(--text-faint);
    text-decoration: line-through;
  }
</style>
