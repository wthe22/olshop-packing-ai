<script lang="ts">
  // Names with their counts, the accounts or the couriers: each name's part of the orders as a bar
  // and a percentage, then its counts.
  import { texts } from "../texts";
  import type { Count, FactRow } from "./api/summary";
  import SummaryCard from "./SummaryCard.svelte";

  let { heading, right, rows }: { heading: string; right: string | null; rows: FactRow[] } = $props();

  const total = $derived(rows.reduce((sum, row) => sum + (row.counts[0]?.n ?? 0), 0));
  // The count columns some row fills: the couriers count no units.
  const columns = $derived([0, 1].filter((c) => rows.some((row) => row.counts[c] !== null)));
  const part = (row: FactRow) => (total === 0 ? 0 : (row.counts[0]?.n ?? 0) / total);
  const counted = (count: Count | null) =>
    count ? `${count.n.toLocaleString("en-US")} ${count.n === 1 ? count.one : count.many}` : "";
</script>

<SummaryCard {heading} {right}>
  <table>
    <tbody>
      {#each rows as row, i (i)}
        <tr>
          <td class="name">{row.text}</td>
          <td class="bar" aria-hidden="true"><span class="fill" style:width="{part(row) * 100}%"></span></td>
          <td class="share">{texts.summary.share(part(row))}</td>
          {#each columns as c (c)}
            <td class="num" class:first={c === 0}>{counted(row.counts[c])}</td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
</SummaryCard>

<style>
  /* A name breaks between its words only, so a narrow card never cuts it into letters. */
  .name {
    min-width: 7rem;
    font-weight: 600;
    overflow-wrap: break-word;
  }

  /* The bar's track, as wide as the room the name leaves up to a limit. */
  td.bar {
    width: 30%;
    max-width: 9rem;
    padding-right: 0;
    vertical-align: middle;
  }

  td.bar::before {
    content: "";
    display: block;
    height: 0.5rem;
    border-radius: 999px;
    background: var(--surface-2);
    box-shadow: inset 0 0 0 1px var(--border-soft);
  }

  .fill {
    display: block;
    min-width: 2px;
    height: 0.5rem;
    margin-top: -0.5rem;
    border-radius: 999px;
    background: var(--accent);
  }

  .share {
    width: 3.5rem;
    white-space: nowrap;
    color: var(--text-muted);
    font-size: 0.88rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  td.num {
    width: auto;
    white-space: nowrap;
  }

  td.first {
    font-weight: 600;
  }
</style>
