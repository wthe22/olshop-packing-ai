<script lang="ts">
  // Under the New batch file list after a read: the orders a batch of the date saved that the files
  // print the same, left out and named with their batch; and *Check*, which looks for the batch's
  // orders on the 7 dates before and only warns. Its result stays with the open batch and is never
  // saved.
  import type { ReadResult } from "./api/batch";
  import { earlierLines, savedTodayLines } from "./repeats";
  import { texts } from "../texts";

  let {
    read,
    checking,
    error,
    onCheck,
  }: {
    read: ReadResult;
    checking: boolean;
    error: string | null;
    onCheck: () => void;
  } = $props();

  // Up to this many orders are listed under their line; more stay behind *Details*.
  const SHOWN = 5;
  const words = texts.repeats;
  const saved = $derived(savedTodayLines(read));
  const earlier = $derived(read.earlier === null ? null : earlierLines(read.earlier));
</script>

{#if saved.length > 0}
  <p class="warn">{words.savedToday(saved.length)}</p>
  {#if saved.length <= SHOWN}
    <ul class="warn">
      {#each saved as line}<li>{line}</li>{/each}
    </ul>
  {:else}
    <details>
      <summary>{texts.readProblems.details}</summary>
      <ul class="warn">
        {#each saved as line}<li>{line}</li>{/each}
      </ul>
    </details>
  {/if}
{/if}
<p class="earlier">
  <span>{words.earlierHead}:</span>
  {#if earlier === null}
    <span class="muted">{words.earlierNotChecked}</span>
    <button class="small" disabled={checking} onclick={onCheck}>{words.check}</button>
  {:else if earlier.length === 0}
    <span class="muted">{words.earlierNone}</span>
  {:else}
    <span class="warn">{words.earlierFound(earlier.length)}</span>
  {/if}
</p>
{#if earlier && earlier.length > 0}
  <ul class="warn">
    {#each earlier as line}<li>{line}</li>{/each}
  </ul>
{/if}
{#if error}
  <p class="error">{error}</p>
{/if}

<style>
  p {
    margin: 0 0 0.5rem;
  }

  ul {
    margin: -0.25rem 0 0.75rem;
    padding-left: 1.25rem;
    font-variant-numeric: tabular-nums;
  }

  details {
    margin: -0.25rem 0 0.75rem;
  }

  .earlier {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .warn {
    color: var(--warn);
  }

  .muted {
    color: var(--text-muted);
  }

  button.small {
    padding: 0.05rem 0.7rem;
    font-size: 0.86rem;
  }
</style>
