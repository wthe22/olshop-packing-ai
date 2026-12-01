<script lang="ts">
  // One count of a card's row in a column of its own: the number, right-aligned in a fixed width,
  // then its word, so the numbers of a card stand under each other ("34 orders", " 1 content").
  // `digits` is the room for the number: 4 fits a day, a month's total needs more.
  let { n, word, digits = 4 }: { n: number; word: string; digits?: number } = $props();
</script>

<span class="count" style:--digits={digits}><span class="n">{n}</span> <span class="word">{word}</span></span>

<style>
  .count {
    display: inline-block;
    width: calc((var(--digits) + 9) * 1ch);
    white-space: nowrap;
  }

  .n {
    display: inline-block;
    width: calc(var(--digits) * 1ch);
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .word {
    color: var(--text-muted);
  }
</style>
