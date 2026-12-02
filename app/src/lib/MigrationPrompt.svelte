<script lang="ts">
  // The start when dates were saved by an older version (start.md, *Older dates*): the files that
  // would be written again are named, and the owner chooses **Migrate** or **Open read-only**. Nothing
  // is written, and no date opens, before the answer.
  import { startTexts } from "../startTexts";
  import type { Migration } from "./api/start";
  import StartCard from "./StartCard.svelte";

  let {
    version,
    migration,
    busy,
    progress,
    // A migration that left files: each is shown with its reason.
    attempted,
    // An answer that failed.
    error,
    onMigrate,
    onReadOnly,
  }: {
    version: string;
    migration: Migration;
    busy: boolean;
    progress: string | null;
    attempted: boolean;
    error: string | null;
    onMigrate: () => void;
    onReadOnly: () => void;
  } = $props();

  const words = startTexts.migration;
</script>

<StartCard title={words.title} {version}>
  <p class="why">{attempted ? words.left(migration.files.length) : words.why(migration.files.length)}</p>
  <ul class="files">
    {#each migration.files as item (item.file)}
      <li>
        <span class="file">{item.file}</span>
        <span class="schema">{item.schema}</span>
        {#if item.reason}<span class="reason">{item.reason}</span>{/if}
      </li>
    {/each}
  </ul>
  <p class="hint">{words.readOnlyHint}</p>
  {#if progress}
    <p class="progress">{progress}</p>
  {/if}
  {#if error}
    <p class="error">{error}</p>
  {/if}
  <div class="buttons">
    <button disabled={busy} onclick={onReadOnly}>{words.readOnly}</button>
    <button class="primary" disabled={busy} onclick={onMigrate}>{words.migrate}</button>
  </div>
</StartCard>

<style>
  .why {
    margin: 0 0 0.75rem;
  }

  .files {
    max-height: 11rem;
    margin: 0;
    padding: 0.4rem 0.75rem;
    overflow-y: auto;
    list-style: none;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface-2);
  }

  .files li {
    display: flex;
    flex-wrap: wrap;
    gap: 0.1rem 0.75rem;
    padding: 0.15rem 0;
  }

  .file {
    font-family: var(--font-mono);
    font-size: 0.9rem;
  }

  .schema {
    margin-left: auto;
    color: var(--text-faint);
    font-size: 0.85rem;
  }

  .reason {
    flex-basis: 100%;
    color: var(--danger);
    font-size: 0.85rem;
  }

  .hint {
    margin: 0.75rem 0 0;
    color: var(--text-muted);
  }

  .progress {
    margin: 0.75rem 0 0;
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
