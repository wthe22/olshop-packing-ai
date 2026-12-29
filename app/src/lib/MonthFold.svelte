<script lang="ts">
  // The month over its dates in a list of dates: ▸ and its name, ▾ while its dates are shown.
  import { formatMonth } from "../dates";

  let { month, open, onToggle }: { month: string; open: boolean; onToggle: () => void } = $props();
</script>

<button class="month" onclick={onToggle}><span class="chevron" class:open>▸</span>{formatMonth(month)}</button>

<style>
  .month {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.1rem 0.2rem;
    border: none;
    background: none;
    color: var(--text-muted);
    font-weight: 600;
  }

  .chevron {
    display: inline-block;
    font-size: 0.7rem;
    transition: transform 0.1s;
  }

  .chevron.open {
    transform: rotate(90deg);
  }
</style>
