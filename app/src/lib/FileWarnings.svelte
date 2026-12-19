<script lang="ts">
  // A file's warnings on New batch, under its row in the file list: a line per kind, an amber ⚠ in the
  // file number's room (so the lines never read as the problems beside the name), its count, words and ▸, which opens the table of the file's own orders and pages (the repeated copies left
  // out open the copies' table). Holding the same orders as other files is a line with no count and
  // nothing to open. Nothing is written here.
  import type { SummaryKind } from "./api/read";
  import type { FindingRow } from "./findings";
  import type { LeftOutRow } from "./repeats";
  import FindingTable from "./FindingTable.svelte";
  import FoldButton from "./FoldButton.svelte";
  import LeftOutTable from "./LeftOutTable.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { texts } from "../texts";

  let {
    rows,
    copies,
  }: {
    // The file's warning rows, from `fileWarnings`.
    rows: FindingRow[];
    // The file's copies left out as repeats, for the copies' table.
    copies: LeftOutRow[];
  } = $props();

  const words = texts.findings;
  // The lines whose tables are open, by kind.
  let opened = $state<SummaryKind[]>([]);

  const toggle = (kind: SummaryKind) =>
    (opened = opened.includes(kind) ? opened.filter((other) => other !== kind) : [...opened, kind]);
</script>

<div class="warnings">
  {#each rows as row (row.kind)}
    {@const open = opened.includes(row.kind)}
    <div class="line">
      <span class="mark" aria-hidden="true">⚠</span>
      {#if row.kind !== "same_orders"}<span class="n">{row.count}</span>{/if}
      {#if row.kind === "same_orders"}
        <span>{row.words}</span>
      {:else}
        <FoldButton label={row.words} {open} onToggle={() => toggle(row.kind)} />
      {/if}
    </div>
    {#if open}
      <div class="table">
        <SummaryCard>
          {#if row.kind === "repeats" && copies.length > 0}
            <LeftOutTable {copies} bare leftOutFile={false} />
          {:else}
            <FindingTable {row} file={false} />
          {/if}
          {#if words.hint[row.kind]}<p class="hint">{words.hint[row.kind]}</p>{/if}
        </SummaryCard>
      </div>
    {/if}
  {/each}
</div>

<style>
  /* Under the file's name: the mark hangs in the number's room, so the count lines up with the name. */
  .warnings {
    margin-top: -0.2rem;
    padding: 0 0.75rem 0.4rem;
    font-size: 0.9rem;
  }

  .line {
    display: flex;
    align-items: baseline;
    min-height: 1.5rem;
  }

  .mark {
    flex: none;
    width: 1.5rem;
    color: var(--warn);
  }

  .n {
    margin-right: 0.35rem;
    color: var(--warn);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  /* An opened line's table, a card with no head under it, from the name's edge to the row's end. */
  .table {
    margin: 0.2rem 0 0.4rem 1.5rem;
  }

  .table :global(.part) {
    margin-bottom: 0;
    box-shadow: none;
  }

  .hint {
    margin: 0;
    padding: 0.4rem 0.75rem;
    border-top: 1px solid var(--border-soft);
    color: var(--text-muted);
  }
</style>
