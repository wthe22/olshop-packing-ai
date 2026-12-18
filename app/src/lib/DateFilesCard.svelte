<script lang="ts">
  // A file of the date changed outside the program, read as it is, or missing: named, with **Read
  // labels again** and **Read only**, each titled with what it does. Once the owner answered *Read
  // only*, one line says so and no button is left.
  import { texts } from "../texts";
  import type { FilesChoice, FilesNote } from "./api/day";
  import { access } from "./readOnly.svelte";

  let {
    note,
    onAnswer,
    onReadAgain,
  }: {
    note: FilesNote;
    onAnswer: (choice: FilesChoice) => void;
    onReadAgain: () => void;
  } = $props();

</script>

{#if note.files.length > 0}
  <section class="changed">
    {#each note.files as file (file.file)}
      <p class="head">{texts.day.fileChanged(file.file, file.missing)}</p>
    {/each}
    {#if note.read_only}
      <p class="foot">{texts.day.filesReadOnly}</p>
    {:else if !access.readOnly && !access.archived}
      <div class="foot">
        <button title={texts.day.readAgainTitle} onclick={onReadAgain}>{texts.day.readAgain}</button>
        <button title={texts.day.readOnlyTitle} onclick={() => onAnswer("read_only")}
          >{texts.day.readOnly}</button
        >
      </div>
    {/if}
  </section>
{/if}

<style>
  .changed {
    margin: var(--gap-group) 0;
    padding: 0.6rem 0.75rem;
    border: 1px solid var(--warn-border);
    border-radius: var(--radius-lg);
    background: var(--warn-bg);
    color: var(--warn);
  }

  .head {
    margin: 0 0 0.3rem;
  }

  .foot {
    display: flex;
    gap: 0.5rem;
    margin: 0.5rem 0 0;
  }
</style>
