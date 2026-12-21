<script lang="ts">
  // A date and a time, *Mon 21 Dec 09:12*, each part at its own place, so those of a list stand under one
  // another.
  import { formatWeekdayDay } from "../dates";

  // `2026-12-21` and `09:12`; no time when none is known.
  let { day, time = "" }: { day: string; time?: string } = $props();

  const parts = $derived(formatWeekdayDay(day, true).split(" "));
</script>

<span class="when"
  ><span>{parts[0]}</span> <span class="number">{parts[1]}</span> <span>{parts[2]}</span> <span>{time}</span></span
>

<style>
  .when {
    display: inline-grid;
    grid-template-columns: 1.95rem 1.1rem 1.75rem auto;
    column-gap: 0.3rem;
    text-align: left;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .number {
    text-align: right;
  }
</style>
