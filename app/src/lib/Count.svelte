<script lang="ts">
  // One count of a card's row in a column of its own: the number, right-aligned in a fixed width,
  // then its word, so the numbers of a card stand under each other ("34 orders", " 1 content").
  // `digits` is the room for the number, which a longer one makes wider. `strong`: the number is
  // the total of numbers listed under it. A small window may set a narrower column, `--count-width`.
  type Props = { n: number; word: string; digits?: number; strong?: boolean };
  let { n, word, digits = 3, strong = false }: Props = $props();
</script>

<span class="count" style:--digits={digits}><span class="n" class:strong>{n}</span> <span class="word">{word}</span></span>

<style>
  .count {
    display: inline-grid;
    grid-template-columns: minmax(calc(var(--digits) * 1ch), auto) 1fr;
    column-gap: 0.3rem;
    min-width: var(--count-width, calc((var(--digits) + 9) * 1ch));
    white-space: nowrap;
  }

  .n {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .strong {
    font-weight: 600;
  }

  .word {
    color: var(--text-muted);
  }
</style>
