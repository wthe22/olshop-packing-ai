<script lang="ts">
  // A file of the date changed outside the program or missing: named, with **Read labels
  // again**, **Accept** (a changed file only) and **Read only**, each titled with what it does. Once
  // the owner answered *Read only*, one line says so and no button is left.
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

  const missing = $derived(note.files.some((file) => file.missing));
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
        {#if !missing}
          <button title={texts.day.acceptTitle} onclick={() => onAnswer("accept")}
            >{texts.day.accept}</button
          >
        {/if}
        <button title={texts.day.readOnlyTitle} onclick={() => onAnswer("read_only")}
          >{texts.day.readOnly}</button
        >
      </div>
    {/if}
  </section>
{/if}

<style>
  .changed {
    margin: 0 0 0.9rem;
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
