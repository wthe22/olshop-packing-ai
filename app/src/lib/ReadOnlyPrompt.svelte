<script lang="ts">
  // The start when the data folder cannot be opened as usual (start.md, *A data folder that does not
  // open*): why, and **Open in Read-only**, or **Choose another folder** when it is not there. No date
  // opens before the answer.
  import { startTexts as words } from "../startTexts";
  import { texts } from "../texts";
  import StartCard from "./StartCard.svelte";

  let {
    version,
    problem,
    folderMissing,
    busy,
    // An answer that failed.
    error,
    onOpen,
    onChoose,
  }: {
    version: string;
    problem: string;
    folderMissing: boolean;
    busy: boolean;
    error: string | null;
    onOpen: () => void;
    onChoose: () => void;
  } = $props();
</script>

<StartCard title={words.title} {version} warning>
  <p class="problem">{problem}</p>
  {#if !folderMissing}<p class="explain">{words.explain}</p>{/if}
  {#if error}
    <p class="error">{error}</p>
  {/if}
  <div class="buttons">
    {#if folderMissing}
      <button class="primary" disabled={busy} onclick={onChoose}>{texts.start.chooseFolder}</button>
    {:else}
      <button class="primary" disabled={busy} onclick={onOpen}>{words.readOnly}</button>
    {/if}
  </div>
</StartCard>

<style>
  .problem {
    margin: 0 0 0.5rem;
  }

  .explain {
    margin: 0;
    color: var(--text-muted);
  }

  .error {
    margin: 0.75rem 0 0;
  }

  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: 0.6rem;
    margin-top: 1.5rem;
  }
</style>
