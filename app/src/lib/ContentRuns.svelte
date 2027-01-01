<script lang="ts">
  // A group's order contents in printing order, opened under its row on the Sort screen and on a Day
  // card: Summary's own table of a group's contents, so it reads as a table and not as more rows of the
  // one it opens in.
  import type { ContentRun } from "./api/summary";
  import SummaryContents from "./SummaryContents.svelte";

  // `code`: the group's, which the contents' numbers start with, as on Summary (`A-1`).
  let { code, runs }: { code: string; runs: ContentRun[] } = $props();

  const rows = $derived(runs.map((run, i) => ({ number: `${code}-${i + 1}`, items: run.items, labels: run.orders })));
</script>

<div class="contents"><SummaryContents {rows} /></div>

<style>
  .contents {
    container-type: inline-size;
  }
</style>
