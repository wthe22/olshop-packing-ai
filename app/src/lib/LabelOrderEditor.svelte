<script lang="ts">
  // A label order in one line: each key a field and a direction, *then by* between them, a key
  // removed with its ×, one more with *Then by*. Every change hands the whole new order to
  // `onChange`; the Sort rules and Plan screens keep it.
  import type { Direction, SortField, SortKey } from "./api/rules";
  import { sortFields } from "../fields";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
  import { directionLabel, withChange, withKey, withoutKey } from "./labelOrder";

  let { keys, onChange }: { keys: SortKey[]; onChange: (keys: SortKey[]) => void } = $props();

  const t = texts.labelOrder;
  const directions: Direction[] = ["ascending", "descending"];

  function setField(at: number, field: SortField) {
    onChange(withChange(keys, at, { ...keys[at], field }));
  }

  function setDirection(at: number, direction: Direction) {
    onChange(withChange(keys, at, { ...keys[at], direction }));
  }
</script>

<div class="order">
  {#each keys as key, at (at)}
    {#if at > 0}<span class="then">{t.thenBy}</span>{/if}
    <span class="key">
      <select
        aria-label={t.field}
        value={key.field}
        onchange={(event) => setField(at, event.currentTarget.value as SortField)}
      >
        {#each sortFields as field (field.value)}
          <option value={field.value}>{field.label}</option>
        {/each}
      </select>
      <select
        aria-label={t.direction}
        value={key.direction}
        onchange={(event) => setDirection(at, event.currentTarget.value as Direction)}
      >
        {#each directions as direction (direction)}
          <option value={direction}>{directionLabel(key.field, direction)}</option>
        {/each}
      </select>
      {#if keys.length > 1}
        <button
          class="icon"
          title={t.removeKey}
          aria-label={t.removeKey}
          onclick={() => onChange(withoutKey(keys, at))}><Icon name="close" size={14} /></button
        >
      {/if}
    </span>
  {/each}
  {#if keys.length < sortFields.length}
    <button class="ghost add" onclick={() => onChange(withKey(keys))}
      ><Icon name="plus" size={14} />{t.addKey}</button
    >
  {/if}
</div>

<style>
  .order {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.35rem 0.5rem;
  }

  .key {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
  }

  .then {
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .add {
    font-size: 0.88rem;
  }
</style>
