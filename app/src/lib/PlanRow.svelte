<script lang="ts">
  // One Sort row: the *Use* tick, the group's code and name, its counts and the name of its
  // group PDF; its contents count opens its order contents under it on the table's own columns: the
  // quantities under the code, the items' names under the group's, their variations under the file
  // name, their orders under its orders.
  import type { PlanRow } from "./api/batch";
  import { texts } from "../texts";
  import ContentRuns from "./ContentRuns.svelte";
  import FoldButton from "./FoldButton.svelte";

  let {
    row,
    open,
    onToggleUse,
    onToggleOpen,
  }: {
    row: PlanRow;
    // The row's order contents are shown.
    open: boolean;
    onToggleUse: (checked: boolean) => void;
    onToggleOpen: () => void;
  } = $props();
</script>

<tr class:skipped={row.skipped} class:empty={row.orders === 0 && !row.skipped}>
  <td class="c-use">
    {#if row.kind !== "generated"}
      <input
        type="checkbox"
        aria-label={texts.plan.use}
        checked={!row.skipped}
        onchange={(e) => onToggleUse(e.currentTarget.checked)}
      />
    {/if}
  </td>
  <td class="c-group">
    <div class="group">
      <span class="code">{row.code}</span>
      <span class="name">{row.name}</span>
      {#if row.kind !== "entry"}<span class="tag">{texts.plan.rest}</span>{/if}
      {#if row.skipped}<span class="tag">{texts.plan.skipped}</span>{/if}
    </div>
  </td>
  <td class="c-file">
    {#if row.orders === 0 && !row.skipped}
      <span class="no-pdf">{texts.plan.noPdf}</span>
    {:else}
      <span class="file">{row.file_name}</span>
      {#if row.duplicate_of !== null}
        <div class="dup">{texts.plan.duplicate(row.duplicate_of)}</div>
      {/if}
    {/if}
  </td>
  <td class="c-runs">
    {#if row.runs.length > 0}
      <FoldButton label={String(row.runs.length)} {open} onToggle={onToggleOpen} />
    {/if}
  </td>
  <td class="c-orders">{row.skipped ? "" : row.orders}</td>
</tr>
{#if open}
  <tr class="opened">
    <td colspan="5"><div class="contents"><ContentRuns runs={row.runs} /></div></td>
  </tr>
{/if}

<style>
  td {
    padding: 0.45rem 0.4rem;
    border-bottom: 1px solid var(--border-soft);
    vertical-align: top;
  }

  td:first-child {
    padding-left: 0.75rem;
  }

  td:last-child {
    padding-right: 0.75rem;
  }

  .c-orders,
  .c-runs {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .c-orders {
    font-weight: 600;
  }

  .group {
    display: flex;
    align-items: baseline;
    gap: 0.75rem;
  }

  .code {
    flex: none;
    min-width: var(--code-width);
    padding: 0 0.4rem;
    border-radius: var(--radius);
    background: var(--chip);
    color: var(--chip-text);
    font-weight: 700;
    text-align: center;
    white-space: nowrap;
  }

  .name {
    font-weight: 600;
  }

  .tag {
    flex: none;
    color: var(--text-muted);
    font-size: 0.85rem;
  }

  .file {
    overflow-wrap: anywhere;
  }

  .dup {
    color: var(--danger);
    font-size: 0.85rem;
  }

  .no-pdf {
    color: var(--text-faint);
  }

  tr.skipped td,
  tr.empty td {
    color: var(--text-faint);
  }

  /* The order contents, from the codes' edge to where the orders end. They stand on the card's own ground:
     shaded, they read as a head. */
  tr.opened td {
    padding: 0 0 0.35rem;
  }

  /* No line between a group and its contents: they are one block. */
  tr:has(+ tr.opened) td {
    border-bottom: none;
  }

  .contents {
    --item-quantity: var(--code-width);
    --item-name: minmax(0, 1fr);
    --item-variation: calc(var(--file-width) + var(--runs-width) - 0.4rem);
    --orders-width: calc(var(--orders-column) - 0.75rem);

    margin: 0 0.75rem 0 calc(var(--use-width) + 0.4rem);
  }
</style>
