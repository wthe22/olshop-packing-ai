<script lang="ts">
  // A batch's file list: the drop hint with *Add files*, the chosen label
  // PDFs with their pages, download time and used-in-batch lines and *Remove*, and the foot with
  // the selection summary and *Read labels*. While the labels are read the list stays and the
  // screen's progress stands in the foot's place. A stop stands under the last file it is about,
  // whose rows are marked red, or under the list when it is about no one file. The screen keeps the
  // list and runs the commands; nothing is read or written here.
  import type { Snippet } from "svelte";
  import type { FileCheck, ReadStop } from "../lib/api/batch";
  import { texts } from "../texts";

  let {
    listed,
    totalPages,
    busy,
    error,
    note,
    chips,
    stop,
    reading,
    onAdd,
    onRemove,
    onRead,
  }: {
    listed: FileCheck[];
    totalPages: number;
    busy: boolean;
    error: string;
    // The files just chosen that were already listed by their bytes, named with the listed one.
    note: string;
    // A file's group chip and line when it holds a repeat, by its number in the list (from 1).
    chips: Map<number, { chip: string; line: string }>;
    stop: ReadStop | null;
    // The progress while the labels are read, in the foot's place; `null` when not reading.
    reading: Snippet | null;
    onAdd: () => void;
    onRemove: (path: string) => void;
    onRead: () => void;
  } = $props();

  const stopped = (file: FileCheck) => stop?.files.includes(file.name) ?? false;
  // The row the stop's message stands under: the last listed file it is about.
  const stopAt = $derived(stop ? listed.findLastIndex(stopped) : -1);
</script>

<div class="drop">
  <span>{texts.newBatch.dropHint}</span>
  <button disabled={busy || reading !== null} onclick={onAdd}>{texts.newBatch.addFiles}</button>
</div>

{#if error}
  <p class="error">{error}</p>
{/if}
{#if note}
  <p class="note">{note}</p>
{/if}

{#if listed.length > 0}
  <ul class="files">
    {#each listed as file, i (file.path)}
      {@const chip = chips.get(i + 1)}
      <li class:stopped={stopped(file)}>
        {#if chip}<span class="chip">▌{chip.chip}</span>{/if}
        <span class="name">{file.name}</span>
        <span class="pages">{texts.newBatch.pages(file.pages)}</span>
        <span class="time">{texts.newBatch.downloaded(file.time)}</span>
        {#if file.used_in_batch !== null}
          <span class="used">{texts.newBatch.usedInBatch(file.used_in_batch)}</span>
        {/if}
        {#if chip}<span class="used">{chip.line}</span>{/if}
        <button
          class="remove"
          title={texts.newBatch.removeTitle}
          disabled={reading !== null}
          onclick={() => onRemove(file.path)}>{texts.newBatch.remove}</button
        >
      </li>
      {#if stop && i === stopAt}
        <li class="stopped stop-line">{stop.message}</li>
      {/if}
    {/each}
  </ul>
{/if}

{#if stop && stopAt === -1}
  <p class="stop-line unfiled">{stop.message}</p>
{/if}

{#if reading}
  {@render reading()}
{:else}
  <div class="foot">
    <span class="selected">
      {#if listed.length > 0}
        {texts.newBatch.selected(listed.length, totalPages)}
      {/if}
    </span>
    <button class="primary" disabled={listed.length === 0} onclick={onRead}>
      {texts.newBatch.read}
    </button>
  </div>
{/if}

<style>
  .note {
    color: var(--text-muted);
  }

  .chip {
    color: var(--warn);
    font-weight: 600;
  }

  .drop {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    padding: 1.5rem;
    margin-bottom: 1rem;
    border: 2px dashed var(--accent-border);
    border-radius: var(--radius-lg);
    background: var(--surface-2);
    color: var(--text-muted);
  }

  .files {
    list-style: none;
    margin: 0 0 1rem;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: hidden;
  }

  .files li {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.45rem 0.75rem;
    border-bottom: 1px solid var(--border-soft);
  }

  .files li:last-child {
    border-bottom: none;
  }

  .name {
    flex: 1;
    overflow-wrap: anywhere;
  }

  .pages {
    min-width: 5rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .time {
    min-width: 7.5rem;
    text-align: right;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .used {
    color: var(--warn);
    min-width: 8rem;
  }

  .remove {
    padding: 0.1rem 0.5rem;
  }

  /* A file a stop is about: a red bar at its left; the message under it in red. */
  .files li.stopped {
    box-shadow: inset 4px 0 0 var(--danger);
  }

  .stop-line {
    color: var(--danger);
    white-space: pre-wrap;
  }

  .files li.stop-line {
    background: var(--danger-bg);
  }

  .unfiled {
    margin: 0 0 1rem;
    padding: 0.6rem 0.75rem;
    border: 1px solid var(--danger-border);
    border-radius: var(--radius-lg);
    background: var(--danger-bg);
  }

  .foot {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding-top: 0.5rem;
  }

  .selected {
    flex: 1;
    font-weight: 600;
  }
</style>
