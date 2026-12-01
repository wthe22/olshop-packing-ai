<script lang="ts">
  // A long run's line and its bar: `done` of `all`, or a moving bar while `all` is not known.
  let { text, done = 0, all }: { text: string; done?: number; all?: number } = $props();
</script>

<div class="progress-line">
  <p>{text}</p>
  {#if all === undefined}
    <progress></progress>
  {:else}
    <progress max={all} value={done}></progress>
  {/if}
</div>

<style>
  .progress-line {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  p {
    margin: 0;
    color: var(--text-muted);
  }

  progress {
    width: 100%;
    height: 1.1rem;
  }
</style>
