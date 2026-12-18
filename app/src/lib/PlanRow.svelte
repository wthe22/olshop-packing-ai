<script lang="ts">
  // One Sort row: the *Use* tick, the group's code, name and filter, its counts and the name of its
  // group PDF; its contents count opens the order contents of its group PDF in printing order.
  import type { PlanRow } from "./api/batch";
  import { texts } from "../texts";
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
    <span class="code">{row.code}</span>
    <span class="name">{row.name}</span>
    {#if row.kind !== "entry"}<span class="tag">{texts.plan.rest}</span>{/if}
    {#if row.skipped}<span class="tag">{texts.plan.skipped}</span>{/if}
    <!-- The filter in one line, cut at the end; the whole of it on hover. -->
    {#if row.condition}
      <div class="condition" title={row.condition}>{row.condition}</div>
    {/if}
  </td>
  <td class="c-orders">{row.skipped ? "" : row.orders}</td>
  <td class="c-runs">
    {#if row.runs.length > 0}
      <FoldButton label={String(row.runs.length)} {open} onToggle={onToggleOpen} />
    {/if}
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
</tr>
{#if open}
  {#each row.runs as run}
    <tr class="run">
      <td class="c-use"></td>
      <td class="c-group">{run.contents === "" ? texts.plan.noContents : run.contents}</td>
      <td class="c-orders">{run.orders}</td>
      <td class="c-runs"></td>
      <td class="c-file"></td>
    </tr>
  {/each}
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

  .c-orders,
  .c-runs {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .code {
    display: inline-block;
    min-width: 1.6rem;
    padding: 0 0.4rem;
    border-radius: var(--radius);
    background: var(--chip);
    color: var(--chip-text);
    font-weight: 700;
    text-align: center;
    white-space: nowrap;
  }

  .tag {
    margin-left: 0.4rem;
    color: var(--text-muted);
    font-size: 0.85rem;
  }

  /* The table is fixed, so a long filter is cut at the column's edge. */
  .condition {
    overflow: hidden;
    color: var(--text-muted);
    font-size: 0.85rem;
    text-overflow: ellipsis;
    white-space: nowrap;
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

  /* An order content a line under its group, set in from the group's name; the rule only under the
     last. */
  tr.run td {
    padding-top: 0.15rem;
    padding-bottom: 0.15rem;
    border-bottom: none;
    color: var(--text-muted);
    font-size: 0.9rem;
  }

  tr.run .c-group {
    padding-left: 2.4rem;
  }
</style>
