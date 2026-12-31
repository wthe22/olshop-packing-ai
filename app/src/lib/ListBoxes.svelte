<script lang="ts">
  // A list of one-line boxes, each with ×, and + Add for another: the courier form's *Prints* and
  // the Parse rules page's list forms. A box of a form (a regex) says *Not a valid regex* under it while it
  // is not one.
  import { startTexts } from "../startTexts";
  import { texts } from "../texts";
  import { fits } from "./courierForm";
  import Icon from "./Icon.svelte";
  import { access } from "./readOnly.svelte";

  let {
    entries = $bindable(),
    regex = false,
    quoted = false,
    label,
  }: {
    entries: string[];
    // The boxes hold forms.
    regex?: boolean;
    // Each text between quote marks that hug it, so its spaces at both ends are seen.
    quoted?: boolean;
    // Each box's name for a screen reader.
    label: string;
  } = $props();

  const words = texts.parseRules;
</script>

<div class="boxes">
  {#each entries as entry, at (at)}
    <div class="entry">
      {#if quoted}
        <label class="quoted"
          ><span aria-hidden="true">"</span><input bind:value={entries[at]} spellcheck="false" aria-label={label} /><span
            aria-hidden="true">"</span
          ></label
        >
      {:else}
        <input class:form={regex} bind:value={entries[at]} spellcheck="false" aria-label={label} />
      {/if}
      <button
        type="button"
        class="icon"
        title={access.readOnly ? startTexts.dayLine : words.remove}
        aria-label={words.remove}
        onclick={() => entries.splice(at, 1)}><Icon name="close" size={16} /></button
      >
    </div>
    {#if regex && entry.trim() !== "" && fits(entry.trim(), "") === null}
      <span class="off">{words.notRegex}</span>
    {/if}
  {/each}
  <button
    type="button"
    class="ghost add"
    title={access.readOnly ? startTexts.dayLine : undefined}
    onclick={() => entries.push("")}>{words.addEntry}</button
  >
</div>

<style>
  .boxes {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  /* A word or a heading no longer than a line is read, its × beside it, as a profile's logos. */
  .entry {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    max-width: 37rem;
  }

  input {
    flex: 1;
    min-width: 0;
  }

  input.form {
    font-family: var(--font-mono);
  }

  /* The box is the frame; the input inside is as wide as its text, tinted so its spaces are seen. */
  .quoted {
    display: flex;
    gap: 0.15rem;
    min-width: 7rem;
    padding: 0.3rem 0.5rem;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    background: var(--input-bg);
    font-family: var(--font-mono);
    cursor: text;
  }

  .quoted span {
    color: var(--text-muted);
  }

  .quoted input {
    flex: none;
    max-width: 10rem;
    min-width: 1ch;
    padding: 0;
    border: none;
    outline: none;
    border-radius: 0;
    background: var(--accent-soft);
    font-family: inherit;
    field-sizing: content;
  }

  .quoted:focus-within {
    outline: 2px solid var(--accent-border);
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
