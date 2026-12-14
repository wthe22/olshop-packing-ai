<script lang="ts">
  // A batch's file list: the drop hint with *Add files*, the chosen label PDFs and the foot with
  // the selection summary and *Read labels*, or *Continue to the plan* while the read's repeats
  // stand under the list. Every row keeps its name, pages, download time and *Remove* in the same
  // columns; the marks (the orders also in other files, *used in batch n*, a problem) stand after
  // the name in the room it leaves. A row's problem mark opens its pages and what to do
  // under it. After a stopped read a line under the list counts the problems; *Details* opens
  // them all. While the labels are read the screen's progress stands in the foot's place. The
  // screen keeps the list and runs the commands; nothing is read or written here.
  import type { Snippet } from "svelte";
  import type { FileCheck, ReadStop } from "../lib/api/batch";
  import { marker, problemsByFile } from "./readProblems";
  import Icon from "./Icon.svelte";
  import { texts } from "../texts";

  let {
    listed,
    totalPages,
    busy,
    error,
    note,
    alsoIn,
    stop,
    reading,
    after,
    next,
    onAdd,
    onRemove,
    onRead,
  }: {
    listed: FileCheck[];
    totalPages: number;
    busy: boolean;
    error: string | null;
    // The files just chosen that were already listed by their bytes, named with the listed one.
    note: string | null;
    // A file's line when it holds a repeat, by its path.
    alsoIn: Map<string, string>;
    stop: ReadStop | null;
    // The progress while the labels are read, in the foot's place; `null` when not reading.
    reading: Snippet | null;
    // What stands between the list and the foot: the read's repeats.
    after: Snippet | null;
    // *Continue to the plan* in place of *Read labels*, `ready` once nothing waits for a pick.
    next: { ready: boolean; onContinue: () => void } | null;
    onAdd: () => void;
    onRemove: (path: string) => void;
    onRead: () => void;
  } = $props();

  const problems = $derived(problemsByFile(listed, stop));
  const problemCount = $derived(
    [...problems.byFile.values()].reduce((sum, lines) => sum + lines.length, 0) + problems.unfiled.length,
  );
  // The files whose problems are open, by path.
  let opened = $state<string[]>([]);
  const allOpen = $derived(problems.byFile.size > 0 && [...problems.byFile.keys()].every((path) => opened.includes(path)));

  const toggle = (path: string) =>
    (opened = opened.includes(path) ? opened.filter((item) => item !== path) : [...opened, path]);
  const toggleAll = () => (opened = allOpen ? [] : [...problems.byFile.keys()]);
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
    {#each listed as file, index (file.path)}
      {@const line = alsoIn.get(file.path)}
      {@const lines = problems.byFile.get(file.path)}
      {@const open = opened.includes(file.path)}
      <li class:stopped={lines !== undefined}>
        <div class="row">
          <span class="lead">
            <span class="name"><span class="number">{index + 1}</span>{file.name}</span>
            {#if line}<span class="used">{line}</span>{/if}
            {#if file.used_in_batch !== null}
              <span class="used">{texts.newBatch.usedInBatch(file.used_in_batch)}</span>
            {/if}
            {#if lines}
              <button class="mark" class:open aria-expanded={open} onclick={() => toggle(file.path)}>
                {marker(lines)}<Icon name="chevron" size={14} />
              </button>
            {/if}
          </span>
          <span class="pages">{file.pages === null ? "" : texts.newBatch.pages(file.pages)}</span>
          <span class="time">{texts.newBatch.downloaded(file.time)}</span>
          <button
            class="remove"
            title={texts.newBatch.removeTitle}
            disabled={reading !== null}
            onclick={() => onRemove(file.path)}>{texts.newBatch.remove}</button
          >
        </div>
        {#if lines && open}
          <dl class="problems">
            {#each lines as line}
              <dt>{line.name}{#if line.pages}<span class="where">{line.pages}</span>{/if}</dt>
              <dd>{line.help}</dd>
            {/each}
          </dl>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

{#if stop}
  <div class="stopped-line">
    <span>{texts.readProblems.stopped(problemCount, problems.byFile.size)}</span>
    {#if problems.byFile.size > 0}
      <button class="mark" class:open={allOpen} aria-expanded={allOpen} onclick={toggleAll}>
        {texts.readProblems.details}<Icon name="chevron" size={14} />
      </button>
    {/if}
  </div>
  {#each problems.unfiled as line}
    <p class="unfiled">{line.name}{#if line.pages}<span class="where">{line.pages}</span>{/if}</p>
  {/each}
{/if}

{#if after && !reading}
  {@render after()}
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
    {#if next}
      {#if !next.ready}<span class="muted">{texts.repeats.pickAll}</span>{/if}
      <button class="primary" disabled={!next.ready} onclick={next.onContinue}>{texts.repeats.continue}</button>
    {:else}
      <button class="primary" disabled={listed.length === 0} onclick={onRead}>
        {texts.newBatch.read}
      </button>
    {/if}
  </div>
{/if}

<style>
  .note {
    color: var(--text-muted);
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
    border-bottom: 1px solid var(--border-soft);
  }

  .files li:last-child {
    border-bottom: none;
  }

  /* The same columns on every row, marks or not. */
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 6rem 10rem auto;
    align-items: center;
    gap: 0.75rem;
    padding: 0.45rem 0.75rem;
  }

  .lead {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    column-gap: 0.75rem;
    row-gap: 0.15rem;
    min-width: 0;
  }

  .name {
    overflow-wrap: anywhere;
  }

  /* The file's number, which the lines about repeats and problems name. */
  .number {
    display: inline-block;
    min-width: 1.5rem;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .used {
    color: var(--warn);
    font-size: 0.9rem;
  }

  .pages {
    text-align: right;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .time {
    text-align: right;
    white-space: nowrap;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .remove {
    padding: 0.1rem 0.5rem;
  }

  /* A problem's mark: red words and a chevron that turns when its lines are open. */
  .mark {
    display: inline-flex;
    align-items: center;
    gap: 0.15rem;
    padding: 0;
    border: none;
    background: none;
    color: var(--danger);
    font-size: 0.9rem;
    font-weight: 600;
    cursor: pointer;
  }

  .mark :global(svg) {
    transform: rotate(90deg);
    transition: transform 0.1s;
  }

  .mark.open :global(svg) {
    transform: rotate(-90deg);
  }

  .files li.stopped {
    box-shadow: inset 3px 0 0 var(--danger);
  }

  .problems {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 0.2rem 1rem;
    margin: 0;
    padding: 0.4rem 0.75rem 0.6rem 1.75rem;
    background: var(--danger-bg);
    font-size: 0.9rem;
  }

  .problems dt {
    color: var(--danger);
    font-weight: 600;
  }

  .problems dd {
    margin: 0;
    color: var(--text-muted);
  }

  .where {
    margin-left: 0.5rem;
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .stopped-line {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin: -0.25rem 0 0.75rem;
    color: var(--danger);
  }

  .unfiled {
    margin: 0 0 0.75rem;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--danger-border);
    border-radius: var(--radius-lg);
    background: var(--danger-bg);
    color: var(--danger);
    white-space: pre-wrap;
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

  .muted {
    color: var(--text-muted);
  }
</style>
