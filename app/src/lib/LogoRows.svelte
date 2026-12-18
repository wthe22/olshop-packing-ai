<script lang="ts">
  // Logos by their hash, each with a description, × to take one out and + Add for another: a label
  // profile's logos, and the images that are not couriers. A hash box that is not one says so
  // across the row under it. Shown only while editing. **Move to** gives a written logo, its note with
  // it, to another profile or to the images that are not couriers at once.
  import { texts } from "../texts";
  import type { Logo, LogoTarget } from "./api/parseRules";
  import type { LogoAnswer } from "./api/batch";
  import { isHash } from "./ruleRows";
  import Icon from "./Icon.svelte";

  let {
    rows = $bindable(),
    targets = [],
    onMove = null,
  }: {
    rows: Logo[];
    // Where **Move to** can give a logo; none: no **Move to**.
    targets?: LogoTarget[];
    onMove?: ((hash: string, to: LogoAnswer) => void) | null;
  } = $props();
  const moves = $derived(onMove !== null && targets.length > 0);

  const t = texts.parseRules;
  const notHash = (hash: string) => hash.trim() !== "" && !isHash(hash);
</script>

<div class="rows">
  {#if rows.length > 0}
    <span class="head">{t.hash}</span>
    <span class="head">{t.description}</span>
    {#if moves}<span></span>{/if}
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
    <input bind:value={row.description} aria-label={t.description} title={row.description} />
    {#if moves}
      <select
        aria-label={t.moveTo}
        title={t.moveTitle}
        disabled={!isHash(row.hash)}
        value=""
        onchange={(event) => {
          const at = Number(event.currentTarget.value);
          event.currentTarget.value = "";
          if (onMove !== null && targets[at]) onMove(row.hash.trim().toLowerCase(), targets[at].to);
        }}
      >
        <option value="" disabled>{t.moveTo}</option>
        {#each targets as target, at (target.label)}<option value={String(at)}>{target.label}</option>{/each}
      </select>
    {/if}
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
  }

  /* With **Move to**: its choice between the note and ×. */
  .rows:has(select) {
    grid-template-columns: 12rem minmax(9rem, 23rem) auto auto;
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

  /* A description longer than its box ends in …, shown whole on hover. */
  input {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    text-overflow: ellipsis;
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
