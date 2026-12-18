<script lang="ts">
  // A list of found items that could run long, folded: one line, its count and ▸, closed at first; a
  // press opens the items under it, one a line, or `children` (a table). `beside` stands after the
  // line: a button that acts on the list. The line, and the list it opens, keep a group's line gap
  // under them, as the lines around them do.
  import type { Snippet } from "svelte";
  import FoldButton from "./FoldButton.svelte";

  let {
    label,
    lines = [],
    beside,
    children,
  }: {
    // The count, then what it counts: "3 orders saved on the 7 dates before".
    label: string;
    lines?: string[];
    beside?: Snippet;
    children?: Snippet;
  } = $props();

  let open = $state(false);
</script>

<div class="fold">
  <FoldButton {label} {open} onToggle={() => (open = !open)} />
  {@render beside?.()}
</div>
{#if open}
  {#if children}
    {@render children()}
  {:else}
    <ul>
      {#each lines as line}<li>{line}</li>{/each}
    </ul>
  {/if}
{/if}

<style>
  .fold {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin: 0 0 var(--gap);
  }

  ul {
    margin: 0 0 var(--gap);
    padding-left: 1.25rem;
    font-variant-numeric: tabular-nums;
  }
</style>
