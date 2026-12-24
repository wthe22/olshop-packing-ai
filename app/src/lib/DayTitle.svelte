<script lang="ts">
  // The open date as a screen's title, "Wed, 7 Oct 2026", with how far it is from today. In the batch flow
  // (`inBatch`) it is a line of its own over the screen's bar, and a date that is not today is a warning: the
  // batch is saved into the open date.
  import { formatDay } from "../dates";
  import DayChip from "./DayChip.svelte";

  let { day, today, inBatch = false }: { day: string; today: string; inBatch?: boolean } = $props();
</script>

<div class="day-title" class:in-batch={inBatch}>
  <h1>{formatDay(day)}</h1>
  <DayChip {day} {today} warning={inBatch} />
</div>

<style>
  .day-title {
    display: flex;
    align-items: center;
    gap: 0.85rem;
    margin-right: 0.35rem;
  }

  .in-batch {
    margin: 0 0 0.6rem;
  }

  h1 {
    margin: 0;
    font-size: 1.3rem;
    font-weight: 700;
  }
</style>
