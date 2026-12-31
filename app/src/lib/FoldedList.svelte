<script lang="ts">
  // A table of found items that could run long, folded: one line, its count and ▸, closed at first; a
  // press opens `children` (the table) under it. `beside` stands after the line: the counts, or a
  // button that acts on the table. The line keeps a group's line gap under it, as the lines around it do.
  import type { Snippet } from "svelte";
  import FoldButton from "./FoldButton.svelte";

  let {
    label,
    beside,
    children,
  }: {
    // The count, then what it counts: "3 orders also saved on the 7 dates before".
    label: string;
    beside?: Snippet;
    children: Snippet;
  } = $props();

  let open = $state(false);
</script>

<div class="fold">
  <FoldButton {label} {open} onToggle={() => (open = !open)} />
  {@render beside?.()}
</div>
{#if open}
  {@render children()}
{/if}

<style>
  /* The fold line: its button never wraps; what stands beside it goes under it where there is no room. */
  .fold {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.3rem 0.75rem;
    margin: 0 0 var(--gap);
  }
</style>
