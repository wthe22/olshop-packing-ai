<script lang="ts">
  // Logos by their hash, each with a description, × to take one out and + Add for another: a label
  // profile's logos, and the images that are not couriers. A hash box that is not one says so
  // across the row under it. Shown only while editing: the hash is how a logo is moved, typed or copied.
  import { texts } from "../texts";
  import type { Logo } from "./api/parseRules";
  import { isHash } from "./ruleRows";
  import Icon from "./Icon.svelte";

  let { rows = $bindable() }: { rows: Logo[] } = $props();

  const t = texts.parseRules;
  const notHash = (hash: string) => hash.trim() !== "" && !isHash(hash);
</script>

<div class="rows">
  {#if rows.length > 0}
    <span class="head">{t.hash}</span>
    <span class="head">{t.description}</span>
    <span></span>
  {/if}
  {#each rows as row, at (at)}
    <input
      class="hash"
      class:wrong={notHash(row.hash)}
      bind:value={row.hash}
      spellcheck="false"
      maxlength="20"
      aria-label={t.hash}
      aria-invalid={notHash(row.hash)}
    />
    <input bind:value={row.description} aria-label={t.description} />
    <button type="button" class="icon" title={t.remove} aria-label={t.remove} onclick={() => rows.splice(at, 1)}
      ><Icon name="close" size={16} /></button
    >
    {#if notHash(row.hash)}<span class="off">{t.notHash}</span>{/if}
  {/each}
</div>
<button type="button" class="ghost add" onclick={() => rows.push({ hash: "", description: "" })}>{t.addEntry}</button>

<style>
  /* The hash box as wide as a hash; the two boxes end where a keyword's box does, each × beside them. */
  .rows {
    display: grid;
    grid-template-columns: 12rem minmax(9rem, 23rem) auto;
    justify-content: start;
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

  input.hash {
    font-family: var(--font-mono);
  }

  input.wrong {
    border-color: var(--danger);
  }

  /* Under its row, across the boxes. */
  .off {
    grid-column: 1 / -1;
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
