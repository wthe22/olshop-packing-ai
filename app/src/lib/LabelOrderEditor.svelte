<script lang="ts">
  // A label order as numbered rows, one key a row: *Sort by*, then *Then by*, the field, its
  // direction as a switch, the key moved up or down or removed. *Then by* adds a key, *Use legacy
  // order* puts in the order of before. Every change hands the whole new order to `onChange`; the
  // Sort rules and Plan screens keep it.
  import type { Direction, SortField, SortKey } from "./api/rules";
  import { sortFields } from "../fields";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
  import {
    directionLabel,
    directionsOf,
    isLegacy,
    legacyOrder,
    withChange,
    withKey,
    withMove,
    withoutKey,
  } from "./labelOrder";

  let { keys, onChange }: { keys: SortKey[]; onChange: (keys: SortKey[]) => void } = $props();

  const t = texts.labelOrder;
  const legacy = $derived(isLegacy(keys));

  function setField(at: number, field: SortField) {
    onChange(withChange(keys, at, { ...keys[at], field }));
  }

  function setDirection(at: number, direction: Direction) {
    if (direction !== keys[at].direction) onChange(withChange(keys, at, { ...keys[at], direction }));
  }
</script>

<div class="order">
  <ol class="keys">
    {#each keys as key, at (at)}
      <li>
        <span class="number">{at + 1}</span>
        <span class="lead">{at === 0 ? t.sortBy : t.thenBy}</span>
        <select
          aria-label={t.field}
          value={key.field}
          onchange={(event) => setField(at, event.currentTarget.value as SortField)}
        >
          {#each sortFields as field (field.value)}
            <option value={field.value}>{field.label}</option>
          {/each}
        </select>
        <div class="segmented" role="radiogroup" aria-label={t.direction}>
          {#each directionsOf(key.field) as direction (direction)}
            <button
              role="radio"
              aria-checked={key.direction === direction}
              class:chosen={key.direction === direction}
              onclick={() => setDirection(at, direction)}>{directionLabel(key.field, direction)}</button
            >
          {/each}
        </div>
        <span class="tools">
          <button
            class="icon"
            title={t.moveUp}
            aria-label={t.moveUp}
            disabled={at === 0}
            onclick={() => onChange(withMove(keys, at, -1))}><Icon name="up" size={16} /></button
          >
          <button
            class="icon"
            title={t.moveDown}
            aria-label={t.moveDown}
            disabled={at === keys.length - 1}
            onclick={() => onChange(withMove(keys, at, 1))}><Icon name="down" size={16} /></button
          >
          <button
            class="icon"
            title={keys.length > 1 ? t.removeKey : t.lastKey}
            aria-label={t.removeKey}
            disabled={keys.length === 1}
            onclick={() => onChange(withoutKey(keys, at))}><Icon name="close" size={16} /></button
          >
        </span>
      </li>
    {/each}
  </ol>
  <div class="foot">
    {#if keys.length < sortFields.length}
      <button class="ghost" onclick={() => onChange(withKey(keys))}><Icon name="plus" size={14} />{t.addKey}</button>
    {/if}
    <button
      class="ghost"
      disabled={legacy}
      title={legacy ? t.isLegacy : undefined}
      onclick={() => onChange(legacyOrder())}>{t.useLegacy}</button
    >
  </div>
</div>

<style>
  /* The rows as one grid, so the fields, the switches and the tools line up from row to row. */
  .keys {
    display: grid;
    grid-template-columns: auto auto minmax(12rem, 16rem) auto auto;
    justify-content: start;
    align-items: center;
    gap: 0.4rem 0.6rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: contents;
  }

  .number {
    min-width: 1.4rem;
    padding: 0.1rem 0.35rem;
    border-radius: var(--radius);
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  .lead {
    color: var(--text-muted);
    font-size: 0.88rem;
    white-space: nowrap;
  }

  select {
    width: 100%;
  }

  .segmented {
    justify-self: start;
  }

  .segmented button {
    padding: 0.2rem 0.7rem;
    white-space: nowrap;
  }

  .tools {
    display: inline-flex;
    gap: 0.15rem;
  }

  .foot {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
    margin-top: 0.4rem;
  }

  .foot button {
    font-size: 0.88rem;
  }
</style>
