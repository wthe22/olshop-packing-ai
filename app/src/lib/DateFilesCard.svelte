<script lang="ts">
  // A file of the date changed outside the program, read as it is, or missing: named, with **Read
  // only**, titled with what it does. Once the owner answered *Read only*, one line says so and no
  // button is left. `label-pages.csv`, `order-contents.csv` or `problems.toml` missing: one line says
  // nothing of the date is saved until it is back, and no button is offered.
  import { texts } from "../texts";
  import type { FilesChoice, FilesNote } from "./api/day";
  import Icon from "./Icon.svelte";
  import { access } from "./readOnly.svelte";

  let {
    note,
    onAnswer,
  }: {
    note: FilesNote;
    onAnswer: (choice: FilesChoice) => void;
  } = $props();

</script>

{#if note.files.length > 0}
  <section class="changed">
    {#each note.files as file (file.file)}
      <p class="head"><Icon name="warning" />{texts.day.fileChanged(file.file, file.missing)}</p>
    {/each}
    {#if !note.writable}
      <p class="foot">{texts.day.filesRefused}</p>
    {:else if note.read_only}
      <p class="foot">{texts.day.filesReadOnly}</p>
    {:else if !access.readOnly && !access.archived}
      <div class="foot">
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
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin: 0 0 0.3rem;
  }

  .foot {
    display: flex;
    gap: 0.5rem;
    margin: 0.5rem 0 0;
  }
</style>
