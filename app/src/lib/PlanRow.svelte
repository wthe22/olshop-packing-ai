<script lang="ts">
  // One Sort row: the *Use* tick, the group's code and name, its counts and the name of its
  // group PDF; its contents count opens its order contents under it, a table of its own across the card.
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
    onToggleUse: (checked: boolean) => Promise<void> | void;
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
        onchange={async ({ currentTarget }) => {
          await onToggleUse(currentTarget.checked);
          // A tick the back end refused goes back.
          currentTarget.checked = !row.skipped;
        }}
      />
    {/if}
  </td>
  <td class="c-group">
    <span class="code">{row.code}</span>
    <span class="name">{row.name}</span>
    {#if row.kind !== "entry"}<span class="tag">{texts.plan.rest}</span>{/if}
    {#if row.skipped}<span class="tag">{texts.plan.skipped}</span>{/if}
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
  <tr class="opened">
    <td></td>
    <td colspan="4"><ContentRuns code={row.code} runs={row.runs} /></td>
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

  .c-orders,
  .c-runs {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .c-orders {
    font-weight: 600;
  }

  .code {
    display: inline-block;
    min-width: 3rem;
    margin-right: 0.15rem;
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
    margin-left: 0.4rem;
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

  /* A group and its contents are one block. */
  tr:has(+ tr.opened) td {
    border-bottom: none;
  }

  tr.opened td:last-child {
    padding: 0.1rem 0.75rem 0 calc(0.4rem + var(--contents-indent));
  }
</style>
