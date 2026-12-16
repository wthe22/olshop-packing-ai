<script lang="ts">
  // A list of one-line boxes, each with ×, and + Add for another: the courier form's *Prints* and
  // the Parse rules page's list forms. A box of a form (a regex) says *Not a regex* under it while it
  // is not one.
  import { texts } from "../texts";
  import { fits } from "./courierForm";
  import Icon from "./Icon.svelte";

  let {
    entries = $bindable(),
    regex = false,
    label,
  }: {
    entries: string[];
    // The boxes hold forms.
    regex?: boolean;
    // Each box's name for a screen reader.
    label: string;
  } = $props();

  const words = texts.parseRules;
</script>

<div class="boxes">
  {#each entries as entry, at (at)}
    <div class="entry">
      <input class:form={regex} bind:value={entries[at]} spellcheck="false" aria-label={label} />
      <button
        type="button"
        class="icon"
        title={words.remove}
        aria-label={words.remove}
        onclick={() => entries.splice(at, 1)}><Icon name="close" size={16} /></button
      >
    </div>
    {#if regex && entry.trim() !== "" && fits(entry.trim(), "") === null}
      <span class="off">{words.notRegex}</span>
    {/if}
  {/each}
  <button type="button" class="ghost add" onclick={() => entries.push("")}>{words.addEntry}</button>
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
