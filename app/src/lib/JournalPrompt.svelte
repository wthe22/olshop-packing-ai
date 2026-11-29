<script lang="ts">
  // The question at start when dates of the data folder still keep a journal (start.md, *Dates with
  // a journal*): how many and the script that converts them, then **Open read-only** or **Open**,
  // which opens the folder with those dates read-only. No date opens before the answer.
  import { startTexts as words } from "../startTexts";
  import StartCard from "./StartCard.svelte";

  let {
    version,
    dates,
    busy,
    // An answer that failed.
    error,
    onOpen,
  }: {
    version: string;
    dates: string[];
    busy: boolean;
    error: string;
    onOpen: (readOnly: boolean) => void;
  } = $props();
</script>

<StartCard title={words.title} {version}>
  <p class="explain">{words.explain(dates.length)}</p>
  {#if error}
    <p class="error">{error}</p>
  {/if}
  <div class="buttons">
    <button disabled={busy} onclick={() => onOpen(true)}>{words.readOnly}</button>
    <button class="primary" disabled={busy} onclick={() => onOpen(false)}>{words.open}</button>
  </div>
</StartCard>

<style>
  .explain {
    margin: 0;
    color: var(--text-muted);
  }

  .error {
    margin: 0.75rem 0 0;
  }

  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: 0.6rem;
    margin-top: 1.5rem;
  }
</style>
