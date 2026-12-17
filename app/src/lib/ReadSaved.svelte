<script lang="ts">
  // The orders *Check* found saved on the 7 dates before, a warning only: under the New batch file
  // list after a read, under the Day screen's bar, and on the Plan screen. Found orders are folded
  // into one line that opens them; *none* when nothing was found. Before a check, *not checked*
  // and **Check** where the screen has one; the Plan screen has none and shows nothing until then.
  // The result is never saved.
  import type { EarlierView } from "./api/batch";
  import { earlierLines } from "./repeats";
  import FoldedList from "./FoldedList.svelte";
  import { texts } from "../texts";

  let {
    earlier: views,
    checking = false,
    error = null,
    onCheck,
  }: {
    // What *Check* found; `null` before it.
    earlier: EarlierView[] | null;
    checking?: boolean;
    error?: string | null;
    onCheck?: () => void;
  } = $props();

  const words = texts.repeats;
  const earlier = $derived(views === null ? null : earlierLines(views));
</script>

{#if earlier !== null && earlier.length > 0}
  <FoldedList label={words.earlierFound(earlier.length)} lines={earlier} />
{:else if earlier !== null || onCheck}
  <p class="earlier">
    <span>{words.earlierHead}:</span>
    {#if earlier !== null}
      <span class="muted">{words.earlierNone}</span>
    {:else}
      <span class="muted">{words.earlierNotChecked}</span>
      <button class="small" disabled={checking} onclick={onCheck}>{words.check}</button>
    {/if}
  </p>
{/if}
{#if error}
  <p class="error">{error}</p>
{/if}

<style>
  p {
    margin: 0 0 0.75rem;
  }

  .earlier {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .muted {
    color: var(--text-muted);
  }

  button.small {
    padding: 0.05rem 0.7rem;
    font-size: 0.86rem;
  }
</style>
