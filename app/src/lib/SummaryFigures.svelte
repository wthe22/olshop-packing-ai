<script lang="ts">
  // The figures at the top of a summary: a tile each, its name small, its number large and a line
  // under it (`summaryFigures.ts`).
  import type { Figure } from "./summaryFigures";

  let { figures }: { figures: Figure[] } = $props();
</script>

<div class="figures">
  {#each figures as figure (figure.label)}
    <div class="figure" role="group" aria-label={figure.label}>
      <span class="label">{figure.label}</span>
      <span class="value">{figure.value}</span>
      {#if figure.note}<span class="note" title={figure.note}>{figure.note}</span>{/if}
    </div>
  {/each}
</div>

<style>
  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
    gap: 0.75rem;
    margin-bottom: 0.9rem;
  }

  .figure {
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    min-width: 0;
    padding: 0.6rem 0.9rem 0.7rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  /* The name as the tables' column heads. */
  .label {
    color: var(--text-faint);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .value {
    font-size: 1.6rem;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
    line-height: 1.25;
  }

  .note {
    overflow: hidden;
    color: var(--text-muted);
    font-size: 0.85rem;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
