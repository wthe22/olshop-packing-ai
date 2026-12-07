<script lang="ts">
  // The orders per day of a summary of several dates: a chart of every date of the span, or a table
  // of the dates with an order, each opening its date. A long span's columns hold a week or a month.
  import { texts } from "../texts";
  import { formatDay } from "../dates";
  import type { DayRow } from "./api/summary";
  import { columns, stepFor } from "./daysChart";
  import DaysChart from "./DaysChart.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { Steps, nearEnd } from "./steps.svelte";
  import { grouped } from "./summaryFigures";

  let {
    heading,
    rows,
    from,
    to,
    onOpenDate,
  }: {
    heading: string;
    rows: DayRow[];
    // The span the chart covers, a column for each date with or without an order.
    from: string;
    to: string;
    onOpenDate: (day: string) => void;
  } = $props();

  const words = texts.range;
  const views = ["chart", "table"] as const;
  let view = $state<(typeof views)[number]>("chart");
  let width = $state(0);
  // The plot is the chart less its axis numbers.
  const step = $derived(stepFor(from, to, Math.max(0, width - 60)));
  const list = $derived(width > 0 ? columns(from, to, rows, step) : []);
  const steps = new Steps();
  const per = $derived(view === "table" || step === "day" ? null : step === "week" ? words.perWeek : words.perMonth);
</script>

<SummaryCard {heading} right={per}>
  {#snippet tools()}
    <div class="segmented small" role="radiogroup" aria-label={words.view}>
      {#each views as choice (choice)}
        <button role="radio" aria-checked={view === choice} class:chosen={view === choice} onclick={() => (view = choice)}
          >{words.views[choice]}</button
        >
      {/each}
    </div>
  {/snippet}
  {#if view === "chart"}
    <div class="plot">
      <div bind:clientWidth={width}>
        {#if width > 0}
          <DaysChart columns={list} {step} {width} label={heading} {onOpenDate} />
        {/if}
      </div>
    </div>
  {:else}
    <table>
      <thead>
        <tr>
          <th>{words.columns.date}</th>
          <th class="num">{words.columns.batches}</th>
          <th class="num">{words.columns.orders}</th>
          <th class="num">{words.columns.units}</th>
        </tr>
      </thead>
      <tbody>
        {#each rows.slice(0, steps.shown) as row (row.date)}
          <tr>
            <td>
              <button class="link" title={words.openTitle(row.date)} onclick={() => onOpenDate(row.date)}
                >{formatDay(row.date)}</button
              >
            </td>
            <td class="num">{grouped(row.batches)}</td>
            <td class="num orders">{grouped(row.orders)}</td>
            <td class="num">{grouped(row.units)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if rows.length > steps.shown}
      {#key steps.shown}<div class="more" use:nearEnd={steps.more}></div>{/key}
    {/if}
  {/if}
</SummaryCard>

<style>
  .plot {
    padding: 0.6rem 0.75rem 0.35rem;
  }

  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--link);
    cursor: pointer;
  }

  .link:hover {
    text-decoration: underline;
  }

  td.orders {
    font-weight: 600;
  }

  .more {
    height: 1px;
  }
</style>
