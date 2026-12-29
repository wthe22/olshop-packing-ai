<script lang="ts">
  // The start when a change did not finish (start.md, *A change that did not finish*): a line on what it
  // was doing and one that the data of its date may be wrong, then *Details*, closed at first: its folder and
  // the steps it got through. The owner chooses **Resume Operation**, **Open in Read-only** or
  // **Discard**; nothing is written, and no
  // date opens, before the answer. A resume whose check found something lists it, with *Save
  // anyway* for a save, and **Discard**.
  import { formatDay } from "../dates";
  import { startTexts } from "../startTexts";
  import type { UnfinishedChange } from "./api/start";
  import type { ResumeFindings } from "./unfinished.svelte";
  import Icon from "./Icon.svelte";
  import StartCard from "./StartCard.svelte";

  let {
    version,
    change,
    more,
    busy,
    progress,
    findings,
    error,
    onResume,
    onSaveAnyway,
    onDiscard,
    onReadOnly,
    onSkip,
  }: {
    version: string;
    change: UnfinishedChange;
    // How many wait after this one.
    more: number;
    busy: boolean;
    progress: string | null;
    findings: ResumeFindings | null;
    error: string | null;
    onResume: () => void;
    onSaveAnyway: () => void;
    onDiscard: () => void;
    // The change is left as it is, and asked about again at the next start.
    onReadOnly: () => void;
    onSkip: () => void;
  } = $props();

  const words = startTexts.unfinished;

  let open = $state(false);

  // The date stays on one line, by no-break spaces.
  const day = $derived(formatDay(change.date).replaceAll(" ", "\u00a0"));
  const why = $derived(words.why(words.what(change.operation, day, change.batch, change.file)));
  const canResume = $derived(change.cannot_resume === null);
  const canDiscard = $derived(change.cannot_discard === null);
  const isSave = $derived(change.operation === "save" || change.operation === "amend");
</script>

<StartCard title={words.title} {version} warning>
  <p class="why">{why}</p>
  {#if findings}
    <p class="why">{words.findings}</p>
    <div class="box">
      {#if findings.errors.length > 0}
        <p class="head">{words.errors}</p>
        <ul class="list">
          {#each findings.errors as line, at (at)}
            <li>{line}</li>
          {/each}
        </ul>
      {/if}
      {#if findings.warnings.length > 0}
        <p class="head">{words.warnings}</p>
        <ul class="list">
          {#each findings.warnings as line, at (at)}
            <li>{line}</li>
          {/each}
        </ul>
      {/if}
    </div>
  {:else}
    <p class="why partly">{words.partly}</p>
    {#if change.cannot_resume}<p class="note">{words.cannotResume(change.cannot_resume)}</p>{/if}
    {#if change.cannot_discard}<p class="note">{words.cannotDiscard(change.cannot_discard)}</p>{/if}
    {#if !canResume && !canDiscard}<p class="note">{words.neither}</p>{/if}
  {/if}
  {#if more > 0}<p class="note">{words.more(more)}</p>{/if}
  <button class="details" class:open aria-expanded={open} onclick={() => (open = !open)}>
    {words.details}<Icon name="chevron" size={14} />
  </button>
  {#if open}
    <div class="box">
      <p class="head">{words.folder}</p>
      <p class="folder">working\{change.name}</p>
      <p class="head">{words.steps}</p>
      <ul class="list steps">
        {#each change.steps as line, at (at)}
          <li>{line}</li>
        {/each}
      </ul>
    </div>
  {/if}
  {#if progress}
    <p class="progress">{progress}</p>
  {/if}
  {#if error}
    <p class="error">{error}</p>
  {/if}
  <div class="buttons">
    {#if !canResume && !canDiscard}
      <button disabled={busy} onclick={onSkip}>{words.skip}</button>
    {/if}
    {#if canDiscard}
      <button disabled={busy} onclick={onDiscard}>{words.discard}</button>
    {/if}
    <button disabled={busy} onclick={onReadOnly}>{words.readOnly}</button>
    {#if findings && isSave}
      <button class="primary" disabled={busy} onclick={onSaveAnyway}>{words.saveAnyway}</button>
    {:else if !findings && canResume}
      <button class="primary" disabled={busy} onclick={onResume}>{words.resume}</button>
    {/if}
  </div>
</StartCard>

<style>
  .why {
    margin: 0;
  }

  .why.partly {
    margin-top: 0.4rem;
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

  .folder {
    margin: 0.15rem 0 0.5rem;
  }

  .list {
    margin: 0;
    padding: 0.15rem 0 0.5rem 1.2rem;
  }

  .steps {
    padding-left: 0;
    list-style: none;
    overflow-wrap: anywhere;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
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
