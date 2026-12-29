<script lang="ts">
  // A write the owner waits for (a batch saved, the day summary, an output written again): its line and its
  // bar, `done` of `all` or moving while `all` is not known, over a backdrop that takes the clicks until it
  // is done.
  import Dialog from "./Dialog.svelte";

  let { text, done = 0, all }: { text: string | null; done?: number; all?: number } = $props();
</script>

{#if text}
  <Dialog title={text}>
    {#if all}<progress max={all} value={done}></progress>{:else}<progress></progress>{/if}
  </Dialog>
{/if}

<style>
  progress {
    width: 100%;
    height: 1.1rem;
  }
</style>
