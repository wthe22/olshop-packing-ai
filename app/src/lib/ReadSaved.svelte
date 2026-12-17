<script lang="ts">
  // Under the New batch file list after a read: *Check*, which looks for the batch's orders on the 7
  // dates before and only warns. Its result stays with the open batch and is never saved. The orders
  // a batch of this date saved are in the Warnings card. The Day screen shows its own *Check*'s
  // result with it too.
  import type { EarlierView } from "./api/batch";
  import { earlierLines } from "./repeats";
  import { texts } from "../texts";

  let {
    earlier: views,
    checking,
    error,
    onCheck,
  }: {
    // What *Check* found; `null` before it.
    earlier: EarlierView[] | null;
    checking: boolean;
    error: string | null;
    onCheck: () => void;
  } = $props();

  const words = texts.repeats;
  const earlier = $derived(views === null ? null : earlierLines(views));
</script>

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
  <ul>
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
