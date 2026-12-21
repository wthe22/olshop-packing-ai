<script lang="ts">
  // Orders as cards under one line of heads, on columns all share: Search's results and the reminders. A
  // card is the caller's `.card`: its first row is `.cell`s, one for each column, and what stands under
  // them, across the card, is the caller's `.under`.
  import type { Snippet } from "svelte";

  let {
    columns,
    heads,
    children,
  }: {
    // The columns' widths, as `grid-template-columns` takes them.
    columns: string;
    heads: Snippet;
    children: Snippet;
  } = $props();
</script>

<div class="cards" style:grid-template-columns={columns}>
  <div class="heads">{@render heads()}</div>
  {@render children()}
</div>

<style>
  .cards {
    display: grid;
    gap: 0.5rem 1.2rem;
  }

  /* The heads line up with the cards' first rows: the cards' border and padding. */
  .heads {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    padding: 0.3rem calc(0.8rem + 1px);
    border-radius: var(--radius-lg);
    background: var(--surface-2);
    color: var(--text-faint);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  /* A head's words never widen its column. */
  .heads > :global(span) {
    contain: inline-size;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .heads > :global(button) {
    justify-self: start;
  }

  .cards > :global(.card) {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    padding: 0.5rem 0.8rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  .cards :global(.cell) {
    display: flex;
    grid-row: 1;
    align-items: center;
    gap: 0.55rem;
    min-width: 0;
    white-space: nowrap;
  }

  /* The label's column takes the room left: a long group name ends with dots before the page does. */
  .cards :global(.cell.label) {
    overflow: hidden;
  }

  .cards :global(.cell.tools) {
    justify-content: flex-end;
    gap: 0.4rem;
  }

  .cards :global(.group-name) {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .cards :global(.order) {
    font-size: 0.92rem;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .cards :global(.muted) {
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .cards :global(.strong) {
    font-weight: 600;
  }

  .cards :global(button.small) {
    padding: 0.05rem 0.7rem;
    font-size: 0.86rem;
  }

  .cards :global(.under) {
    grid-row: 2;
    grid-column: 1 / -1;
    margin: 0.4rem 0 0;
    padding: 0.4rem 0 0;
    border-top: 1px solid var(--border-soft);
    font-size: 0.9rem;
  }
</style>
