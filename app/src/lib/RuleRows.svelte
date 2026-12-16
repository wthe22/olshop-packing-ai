<script lang="ts">
  // Rows of rules tried in order, each a caption, a pattern or a date format, and a description,
  // with ↑ and ↓ to move a row, × to take it out and + Add for another: a label profile's tracking
  // IDs, the Order ID and the ship-by date. A pattern box says *Not a regex* under it while it is
  // not one; a date format is checked when it is written. A row keeps its `origin`, so what the
  // owner did not change stays as written.
  import { texts } from "../texts";
  import { fits } from "./courierForm";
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
  const notRegex = (entry: string) => regex && entry.trim() !== "" && fits(entry.trim(), "") === null;

  function move(at: number, by: number) {
    const [row] = rows.splice(at, 1);
    rows.splice(at + by, 0, row);
  }
</script>

<div class="rows">
  {#if rows.length > 0}
    <span class="head">{caption}</span>
    <span class="head">{value}</span>
    <span class="head">{t.description}</span>
    <span></span>
  {/if}
  {#each rows as row, at (at)}
    <input bind:value={row.caption} aria-label={caption} placeholder={regex ? t.anywhere : undefined} />
    <input class="form" bind:value={row.value} spellcheck="false" aria-label={value} />
    <input bind:value={row.description} aria-label={t.description} />
    <span class="moves">
      <button type="button" class="icon" title={t.up} aria-label={t.up} disabled={at === 0} onclick={() => move(at, -1)}
        ><Icon name="up" size={16} /></button
      >
      <button
        type="button"
        class="icon"
        title={t.down}
        aria-label={t.down}
        disabled={at === rows.length - 1}
        onclick={() => move(at, 1)}><Icon name="down" size={16} /></button
      >
      <button
        type="button"
        class="icon"
        title={t.remove}
        aria-label={t.remove}
        onclick={() => rows.splice(at, 1)}><Icon name="close" size={16} /></button
      >
    </span>
    {#if notRegex(row.value)}<span></span><span class="off">{t.notRegex}</span><span></span><span></span>{/if}
  {/each}
</div>
<button
  type="button"
  class="ghost add"
  onclick={() => rows.push({ origin: null, caption: "", value: "", description: "" })}>{t.addEntry}</button
>

<style>
  .rows {
    display: grid;
    grid-template-columns: minmax(7rem, 0.8fr) minmax(9rem, 1fr) minmax(9rem, 1.5fr) auto;
    align-items: center;
    gap: 0.35rem 0.5rem;
  }

  /* As the tables' column heads. */
  .head {
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  input {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
  }

  input.form {
    font-family: var(--font-mono);
  }

  .moves {
    display: flex;
    gap: 0.1rem;
  }

  .off {
    color: var(--danger);
    font-size: 0.88rem;
  }

  /* Its words in line with the boxes' left edge. */
  .add {
    align-self: flex-start;
    margin-left: -0.5rem;
    padding-inline: 0.5rem;
  }
</style>
