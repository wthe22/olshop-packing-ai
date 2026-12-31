<script lang="ts">
  // Rows of rules tried in order, each a caption, a pattern or a date format, and a description,
  // with ↑ and ↓ to move a row, × to take it out and + Add for another: a label profile's tracking
  // IDs, the Order ID and the ship-by date. A pattern box says *Not a valid regex* under it while it is
  // not one; a date format is checked when it is written. Under patterns, an example ID copied from a
  // label is tried on them, and the line says which fit it; it is the screen's only, never saved. A
  // row keeps its `origin`, so what the owner did not change stays as written.
  import { startTexts } from "../startTexts";
  import { texts } from "../texts";
  import { fits } from "./courierForm";
  import { access } from "./readOnly.svelte";
  import Icon from "./Icon.svelte";
  import type { Row } from "./ruleRows";

  let {
    rows = $bindable(),
    caption,
    value,
    regex,
  }: {
    rows: Row[];
    // The heads of the caption and value columns.
    caption: string;
    value: string;
    // The values are patterns, not date formats.
    regex: boolean;
  } = $props();

  const t = texts.parseRules;
  // Read-only: why a row's buttons are off, said on hover in place of what they do.
  const locked = $derived(access.readOnly ? startTexts.dayLine : null);
  const notRegex = (entry: string) => regex && entry.trim() !== "" && fits(entry.trim(), "") === null;

  // An ID to try the patterns on, and the rows (from 1) whose pattern it fits whole.
  let example = $state("");
  const fitting = $derived.by(() => {
    const id = example.trim();
    if (id === "") return null;
    return rows.flatMap((row, at) => (row.value.trim() !== "" && fits(row.value.trim(), id) === true ? [at + 1] : []));
  });

  function move(at: number, by: number) {
    const [row] = rows.splice(at, 1);
    rows.splice(at + by, 0, row);
  }
</script>

<div class="rows">
  {#if rows.length > 0}
    <span class="column-heads">{caption}</span>
    <span class="column-heads">{value}</span>
    <span class="column-heads">{t.description}</span>
    <span></span>
  {/if}
  {#each rows as row, at (at)}
    <input bind:value={row.caption} aria-label={caption} placeholder={regex ? t.anywhere : undefined} />
    <input
      class="form"
      class:fits={fitting?.includes(at + 1)}
      bind:value={row.value}
      spellcheck="false"
      aria-label={value}
    />
    <input bind:value={row.description} aria-label={t.description} title={row.description} />
    <span class="moves">
      <button type="button" class="icon" title={locked ?? t.up} aria-label={t.up} disabled={at === 0} onclick={() => move(at, -1)}
        ><Icon name="up" size={16} /></button
      >
      <button
        type="button"
        class="icon"
        title={locked ?? t.down}
        aria-label={t.down}
        disabled={at === rows.length - 1}
        onclick={() => move(at, 1)}><Icon name="down" size={16} /></button
      >
      <button
        type="button"
        class="icon"
        title={locked ?? t.remove}
        aria-label={t.remove}
        onclick={() => rows.splice(at, 1)}><Icon name="close" size={16} /></button
      >
    </span>
    {#if notRegex(row.value)}<span></span><span class="off">{t.notRegex}</span><span></span><span></span>{/if}
  {/each}
  <button
    type="button"
    class="ghost add"
    onclick={() => rows.push({ origin: null, caption: "", value: "", description: "" })}>{t.addEntry}</button
  >
  {#if regex}
    <span class="what" aria-hidden="true">{t.example}</span>
    <input
      class="form"
      bind:value={example}
      spellcheck="false"
      aria-label={t.example}
      onkeydown={(event) => {
        if (event.key === "Enter") event.preventDefault();
      }}
    />
    <span class="verdict" class:off={fitting !== null && fitting.length === 0} class:muted={fitting === null}
      >{fitting === null ? t.exampleHint : t.exampleFits(fitting.length)}</span
    >
  {/if}
</div>

<style>
  .rows {
    display: grid;
    grid-template-columns: minmax(7rem, 0.8fr) minmax(9rem, 1fr) minmax(9rem, 1.5fr) auto;
    align-items: center;
    gap: 0.35rem 0.5rem;
  }

  /* A value longer than its box ends in …, shown whole on hover. */
  input {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    text-overflow: ellipsis;
  }

  input.form {
    font-family: var(--font-mono);
  }

  /* A pattern the example ID fits. */
  input.fits {
    border-color: var(--ok-border);
    background: var(--ok-bg);
  }

  .moves {
    display: flex;
    gap: 0.1rem;
  }

  .off {
    color: var(--danger);
    font-size: 0.88rem;
  }

  /* The example ID after + Add, on the rows' columns: its name under Text before, its box under the
     pattern, the verdict under the description. */
  .verdict {
    grid-column: 3 / -1;
  }

  .muted {
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .what {
    color: var(--text-muted);
  }

  /* A line of its own, its words in line with the boxes' left edge. */
  .add {
    grid-column: 1 / -1;
    justify-self: start;
    margin-left: -0.5rem;
    padding-inline: 0.5rem;
  }
</style>
