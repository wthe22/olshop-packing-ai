<script lang="ts">
  // The orders of a summary's dates as columns on one axis (`daysChart.ts`): round steps on faint
  // lines, the busiest column's number above it, the dates under every few columns. Hovering a
  // column names its dates and counts; a click on a date's column opens that date.
  import { texts } from "../texts";
  import { formatDay } from "../dates";
  import { busiest, labelEvery, niceTicks, type Column, type Step } from "./daysChart";
  import { grouped } from "./summaryFigures";

  let {
    columns,
    step,
    width,
    label,
    onOpenDate,
  }: {
    columns: Column[];
    step: Step;
    width: number;
    // What the chart shows, read out in its place.
    label: string;
    onOpenDate: (day: string) => void;
  } = $props();

  const words = texts.range;
  // The chart's height, the room above the plot for the busiest number, below it for the dates, and
  // at its right.
  const HEIGHT = 220;
  const TOP = 22;
  const BOTTOM = 24;
  const RIGHT = 6;
  const PLOT_HEIGHT = HEIGHT - TOP - BOTTOM;
  const BASE = TOP + PLOT_HEIGHT;

  const ticks = $derived(niceTicks(columns.reduce((most, column) => Math.max(most, column.orders), 0)));
  const top = $derived(ticks[ticks.length - 1]);
  // The axis numbers' room at the left, by the widest of them.
  const left = $derived(grouped(top).length * 7 + 14);
  const plot = $derived(Math.max(1, width - left - RIGHT));
  const slot = $derived(plot / Math.max(1, columns.length));
  // Columns at most 24 pixels wide, with a gap of at least a pixel.
  const bar = $derived(Math.min(24, Math.max(1, slot * 0.7)));
  // The shade behind a hovered column: a little wider than the column.
  const band = $derived(Math.min(slot, bar + 16));
  const every = $derived(labelEvery(columns.length, plot, step === "month" ? 72 : 52));
  const most = $derived(busiest(columns));
  let hovered = $state<number | null>(null);

  const y = (orders: number) => BASE - (PLOT_HEIGHT * orders) / top;
  const middle = (index: number) => left + (index + 0.5) * slot;

  // A column rounded at its top, square on the axis.
  function shape(index: number, orders: number): string {
    const x0 = middle(index) - bar / 2;
    const x1 = x0 + bar;
    const y0 = y(orders);
    const r = Math.min(4, bar / 2, BASE - y0);
    return `M${x0},${BASE}V${y0 + r}Q${x0},${y0} ${x0 + r},${y0}H${x1 - r}Q${x1},${y0} ${x1},${y0 + r}V${BASE}Z`;
  }

  // A date under its column, kept inside the chart at both ends.
  const labelX = (index: number) => Math.min(Math.max(middle(index), left + 18), width - RIGHT - 18);
  const dateLabel = (column: Column) => (step === "month" ? words.monthLabel(column.date) : words.dayLabel(column.date));
  const title = (column: Column) => (step === "day" ? formatDay(column.date) : words.span(column.date, column.last));
  const opens = (index: number | null) => index !== null && step === "day" && columns[index].orders > 0;

  const point = (event: PointerEvent) => {
    const box = (event.currentTarget as Element).getBoundingClientRect();
    const index = Math.floor((event.clientX - box.left) / slot);
    hovered = index >= 0 && index < columns.length ? index : null;
  };

  const open = () => {
    if (hovered !== null && opens(hovered)) onOpenDate(columns[hovered].date);
  };
</script>

<div class="chart">
  <svg {width} height={HEIGHT} role="img" aria-label={label}>
    {#each ticks as tick (tick)}
      <line class="grid" class:axis={tick === 0} x1={left} x2={width - RIGHT} y1={y(tick)} y2={y(tick)} />
      <text class="tick" x={left - 8} y={y(tick)} dy="0.32em" text-anchor="end">{grouped(tick)}</text>
    {/each}
    {#if hovered !== null}
      <rect class="band" x={middle(hovered) - band / 2} y={TOP} width={band} height={PLOT_HEIGHT} />
    {/if}
    {#each columns as column, index (column.date)}
      {#if column.orders > 0}
        <path class="column" class:on={index === hovered} d={shape(index, column.orders)} />
      {/if}
      {#if index % every === 0}
        <text class="date" x={labelX(index)} y={HEIGHT - 6} text-anchor="middle">{dateLabel(column)}</text>
      {/if}
    {/each}
    {#if most !== null}
      <text class="most" x={middle(most)} y={y(columns[most].orders) - 6} text-anchor="middle"
        >{grouped(columns[most].orders)}</text
      >
    {/if}
    <rect
      class="hit"
      class:opens={opens(hovered)}
      role="presentation"
      x={left}
      y={TOP}
      width={plot}
      height={PLOT_HEIGHT + BOTTOM}
      onpointermove={point}
      onpointerleave={() => (hovered = null)}
      onclick={open}
    />
  </svg>
  {#if hovered !== null}
    {@const column = columns[hovered]}
    {@const right = middle(hovered) < width / 2}
    <div class="tip" class:right style:left="{middle(hovered) + (right ? 1 : -1) * (slot / 2 + 8)}px" style:top="{TOP}px">
      <strong>{title(column)}</strong>
      <span>{words.dayTip(column.orders, column.units, column.batches)}</span>
      {#if opens(hovered)}<span class="hint">{words.openDate}</span>{/if}
    </div>
  {/if}
</div>

<style>
  .chart {
    position: relative;
  }

  svg {
    display: block;
    overflow: visible;
  }

  .grid {
    stroke: var(--border-soft);
    stroke-width: 1;
    shape-rendering: crispEdges;
  }

  .grid.axis {
    stroke: var(--border-strong);
  }

  text {
    fill: var(--text-faint);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }

  .most {
    fill: var(--text-muted);
    font-weight: 600;
  }

  .band {
    fill: var(--surface-hover);
  }

  .column {
    fill: var(--accent);
  }

  .column.on {
    fill: var(--accent-hover);
  }

  .hit {
    fill: transparent;
  }

  .hit.opens {
    cursor: pointer;
  }

  /* Beside the column, on the side with more room, never over it. */
  .tip {
    position: absolute;
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    padding: 0.4rem 0.6rem;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
    box-shadow: var(--shadow);
    font-size: 0.85rem;
    white-space: nowrap;
    pointer-events: none;
    transform: translateX(-100%);
  }

  .tip.right {
    transform: none;
  }

  .tip span {
    color: var(--text-muted);
  }

  .tip .hint {
    color: var(--text-faint);
  }
</style>
