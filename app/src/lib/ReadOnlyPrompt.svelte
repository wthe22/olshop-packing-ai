<script lang="ts">
  // The start when the data folder cannot be opened as usual (start.md, *Read-only*): why, and
  // **Open in Read-only**. No date opens before the answer.
  import { startTexts as words } from "../startTexts";
  import StartCard from "./StartCard.svelte";

  let {
    version,
    problem,
    busy,
    // An answer that failed.
    error,
    onOpen,
  }: {
    version: string;
    problem: string;
    busy: boolean;
    error: string | null;
    onOpen: () => void;
  } = $props();
</script>

<StartCard title={words.title} {version} warning>
  <p class="problem">{problem}</p>
  <p class="explain">{words.explain}</p>
  {#if error}
    <p class="error">{error}</p>
  {/if}
  <div class="buttons">
    <button class="primary" disabled={busy} onclick={onOpen}>{words.readOnly}</button>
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
