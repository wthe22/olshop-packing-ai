<script lang="ts">
  // The start when dates or the rules files were saved by an older version (start.md, *Older dates*):
  // a line why and a general note, then *Details*, closed at first: what migrating changes in plain
  // words, the rules files and the dates. The owner chooses **Migrate** or **Open in Read-only**. Nothing is
  // written, and no date opens, before the answer. A migration that left something opens the details,
  // with each one's reason.
  import { formatDay } from "../dates";
  import { startTexts } from "../startTexts";
  import type { Migration } from "./api/start";
  import { migrationChanges } from "./migrationChanges";
  import Icon from "./Icon.svelte";
  import StartCard from "./StartCard.svelte";

  let {
    version,
    migration,
    busy,
    progress,
    // A migration that left dates: each is shown with its reason.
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

  let open = $state(false);
  $effect(() => {
    if (attempted) open = true;
  });

  const count = $derived(migration.files.length);
  const parser = $derived(migration.parser ?? null);
  const config = $derived(migration.config ?? null);
  const rules = $derived(words.rulesNamed(parser !== null, config !== null));
  // Each rules file of an older format: its name, how far it goes, and why it was left.
  const files = $derived([
    ...(parser === null ? [] : [{ name: words.parserFile, file: parser }]),
    ...(config === null ? [] : [{ name: words.configFile, file: config }]),
  ]);
  const changes = $derived([
    ...(parser === null ? [] : words.parserChanges(parser.backup)),
    ...(config === null ? [] : words.configChanges(config.backup, config.schema)),
    ...migrationChanges(migration),
  ]);
</script>

<StartCard title={words.title(count, rules)} {version}>
  <p class="why">{attempted ? words.left(count, rules) : words.why(count, rules)}</p>
  <p class="note">{words.note(count, rules)}</p>
  <button class="details" class:open aria-expanded={open} onclick={() => (open = !open)}>
    {words.details}<Icon name="chevron" size={14} />
  </button>
  {#if open}
    <div class="box">
      {#if changes.length > 0}
        <p class="head">{words.whatChanges}</p>
        <ul class="changes">
          {#each changes as line (line)}
            <li>{line}</li>
          {/each}
        </ul>
      {/if}
      {#if files.length > 0}
        <p class="head">{words.rules}</p>
        <ul class="dates">
          {#each files as { name, file } (name)}
            <li>
              <span>{name}</span>
              <span class="schema">{words.fromTo(file.schema, file.to)}</span>
              {#if file.reason}<span class="reason">{file.reason}</span>{/if}
            </li>
          {/each}
        </ul>
      {/if}
      {#if count > 0}
        <p class="head">{words.dates}</p>
        <ul class="dates">
          {#each migration.files as item (item.date)}
            <li>
              <span>{formatDay(item.date)}</span>
              <span class="schema">{words.fromTo(item.schema, migration.to)}</span>
              {#if item.reason}<span class="reason">{item.reason}</span>{/if}
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  {/if}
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
    margin: 0;
  }

  .note {
    margin: 0.3rem 0 0;
    color: var(--text-muted);
    font-size: 0.92rem;
  }

  /* As *Details* under a stopped read, in the muted colour. */
  .details {
    display: inline-flex;
    align-items: center;
    gap: 0.15rem;
    margin-top: 0.6rem;
    padding: 0;
    border: none;
    background: none;
    color: var(--text-muted);
    font-size: 0.9rem;
    font-weight: 600;
    cursor: pointer;
  }

  .details :global(svg) {
    transform: rotate(90deg);
    transition: transform 0.1s;
  }

  .details.open :global(svg) {
    transform: rotate(-90deg);
  }

  .box {
    max-height: 13rem;
    margin-top: 0.5rem;
    padding: 0.5rem 0.75rem;
    overflow-y: auto;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface-2);
    font-size: 0.9rem;
  }

  /* The small heads of the Plan screen's columns. */
  .head {
    margin: 0;
    color: var(--text-faint);
    font-size: 0.75rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .changes,
  .dates {
    margin: 0;
    padding: 0.15rem 0 0;
    list-style: none;
  }

  .changes {
    padding-bottom: 0.5rem;
  }

  /* A dot before each change and its wrapped line under its words, so two changes never read as three. */
  .changes li {
    position: relative;
    padding-left: 1rem;
  }

  .changes li + li {
    margin-top: 0.2rem;
  }

  .changes li::before {
    content: "•";
    position: absolute;
    left: 0.2rem;
    color: var(--text-muted);
  }

  .dates li {
    display: flex;
    flex-wrap: wrap;
    gap: 0.1rem 0.75rem;
    padding: 0.1rem 0;
  }

  .schema {
    margin-left: auto;
    color: var(--text-faint);
    font-variant-numeric: tabular-nums;
  }

  .reason {
    flex-basis: 100%;
    color: var(--danger);
    font-size: 0.85rem;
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
