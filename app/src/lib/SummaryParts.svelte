<script lang="ts">
  // A summary's parts in the order its PDF prints them. Names with their counts that follow each
  // other, the accounts and the couriers, stand side by side while the page is wide enough.
  import type { ContentKey, PickKey, SummaryOrder, SummaryPart } from "./api/summary";
  import SummaryContents from "./SummaryContents.svelte";
  import SummaryCounts from "./SummaryCounts.svelte";
  import SummaryDays from "./SummaryDays.svelte";
  import SummaryFacts from "./SummaryFacts.svelte";
  import SummaryInputs from "./SummaryInputs.svelte";
  import SummaryPicks from "./SummaryPicks.svelte";
  import SummaryRule from "./SummaryRule.svelte";

  let {
    parts,
    order,
    onSortPicks,
    onSortContents,
    from = "",
    to = "",
    onOpenDate = () => {},
    shares = false,
  }: {
    parts: SummaryPart[];
    order: SummaryOrder;
    onSortPicks: (key: PickKey) => void;
    onSortContents: (key: ContentKey) => void;
    // The span of a summary of several dates, and its dates' **Open**.
    from?: string;
    to?: string;
    onOpenDate?: (day: string) => void;
    // Each item's units and each content's orders with their share of all (the summary of several
    // dates).
    shares?: boolean;
  } = $props();

  // The parts in rows: one part, or two counts beside each other.
  const rows = $derived.by(() => {
    const list: SummaryPart[][] = [];
    for (const part of parts) {
      const last = list[list.length - 1];
      if (part.kind === "counts" && last?.length === 1 && last[0].kind === "counts") last.push(part);
      else list.push([part]);
    }
    return list;
  });
</script>

{#snippet one(part: SummaryPart)}
  {#if part.kind === "facts"}
    <SummaryFacts heading={part.heading} right={part.right} rows={part.rows} />
  {:else if part.kind === "rule"}
    <SummaryRule heading={part.heading} labelOrder={part.label_order} groups={part.groups} />
  {:else if part.kind === "counts"}
    <SummaryCounts heading={part.heading} right={part.right} rows={part.rows} />
  {:else if part.kind === "days"}
    <SummaryDays heading={part.heading} rows={part.rows} {from} {to} {onOpenDate} />
  {:else if part.kind === "inputs"}
    <SummaryInputs heading={part.heading} batches={part.batches} />
  {:else if part.kind === "contents"}
    <SummaryContents
      heading={part.heading}
      right={part.right}
      labelOrder={part.label_order}
      rows={part.rows}
      sort={order.contents}
      onSort={onSortContents}
      {shares}
    />
  {:else}
    <SummaryPicks heading={part.heading} rows={part.rows} sort={order.picks} onSort={onSortPicks} {shares} />
  {/if}
{/snippet}

<div class="parts">
  {#each rows as row, index (index)}
    {#if row.length === 2}
      <div class="pair">
        {#each row as part, i (i)}{@render one(part)}{/each}
      </div>
    {:else}
      {@render one(row[0])}
    {/if}
  {/each}
</div>

<style>
  .parts {
    container: parts / inline-size;
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    column-gap: 0.9rem;
  }

  @container parts (max-width: 60rem) {
    .pair {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
