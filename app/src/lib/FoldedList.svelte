<script lang="ts">
  // A list of found items that could run long, folded: one line, its count and ▸, closed at first;
  // a press opens the items under it, one a line. `beside` stands after the line: a button that acts
  // on the list.
  import type { Snippet } from "svelte";

  let {
    label,
    lines,
    beside,
  }: {
    // The line, its count and ▸: "3 orders saved on the 7 dates before ▸".
    label: string;
    lines: string[];
    beside?: Snippet;
  } = $props();

  let open = $state(false);
</script>

<div class="fold">
  <button class="link" aria-expanded={open} onclick={() => (open = !open)}>{label}</button>
  {@render beside?.()}
</div>
{#if open}
  <ul>
    {#each lines as line}<li>{line}</li>{/each}
  </ul>
{/if}

<style>
  .fold {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin: 0 0 0.75rem;
  }

  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--link);
    cursor: pointer;
  }

  ul {
    margin: -0.5rem 0 0.75rem;
    padding-left: 1.25rem;
    font-variant-numeric: tabular-nums;
  }
</style>
