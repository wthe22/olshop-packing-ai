<script lang="ts">
  // The start when a change did not finish (start.md, *A change that did not finish*): what it was doing,
  // the state its date is in, and what each button does; then *Details*, closed at first: its folder and the
  // steps it got through. The owner chooses **Resume Operation**, **Open in Read-only** or **Discard**;
  // nothing is written, and no date opens, before the answer.
  import { formatDay } from "../dates";
  import { startTexts } from "../startTexts";
  import type { UnfinishedChange } from "./api/start";
  import Icon from "./Icon.svelte";
  import StartCard from "./StartCard.svelte";

  let {
    version,
    change,
    busy,
    error,
    onResume,
    onDiscard,
    onReadOnly,
  }: {
    version: string;
    change: UnfinishedChange;
    busy: boolean;
    error: string | null;
    onResume: () => void;
    onDiscard: () => void;
    // The change is left as it is, until **Resolve Error** or the next start.
    onReadOnly: () => void;
  } = $props();

  const words = startTexts.unfinished;

  let open = $state(false);

  // The date stays on one line, by no-break spaces.
  const day = $derived(formatDay(change.date).replaceAll(" ", "\u00a0"));
  const why = $derived(words.why(words.what(change.operation, day, change.batch, change.file)));
  const canResume = $derived(change.cannot_resume === null);
  const unchanged = $derived(change.cannot_resume === "nothing_changed");
  const outside = $derived(change.cannot_resume === "date_changed");
  // Packing never causes these itself.
  const tampered = $derived(!change.can_discard || !(canResume || unchanged));
  const guide = $derived.by(() => {
    if (!change.can_discard) return canResume ? words.onlyResume : words.onlyView;
    if (canResume) return words.either;
    if (unchanged) return words.nothingChanged;
    return outside ? words.dateChanged : words.operationDamaged;
  });
</script>

<StartCard title={words.title} {version} warning>
  <p>{why}</p>
  {#if tampered}
    <p class="tampered">{words.tampered}</p>
  {:else if !unchanged}
    <p>{words.partly}</p>
  {/if}
  <p>{guide}</p>
  {#if guide === words.dateChanged}<p>{words.checkAfter}</p>{/if}
  <button class="details" class:open aria-expanded={open} onclick={() => (open = !open)}>
    {words.details}<Icon name="chevron" size={14} />
  </button>
  {#if open}
    <div class="box">
      <p class="head">{words.folder}</p>
      <p class="folder">working\{change.name}</p>
      <p class="head">{words.steps}</p>
      <ul class="steps">
        {#each change.steps as line, at (at)}
          <li>{line}</li>
        {/each}
      </ul>
    </div>
  {/if}
  {#if error}
    <p class="error">{error}</p>
  {/if}
  <div class="buttons">
    {#if change.can_discard && !outside}
      <button disabled={busy} onclick={onDiscard}>{words.discard}</button>
    {/if}
    <button disabled={busy} onclick={onReadOnly}>{words.readOnly}</button>
    {#if change.can_discard && outside}
      <button class="primary" disabled={busy} onclick={onDiscard}>{words.discardAndCheck}</button>
    {/if}
    {#if canResume}
      <button class="primary" disabled={busy} onclick={onResume}>{words.resume}</button>
    {/if}
  </div>
</StartCard>

<style>
  p {
    margin: 0.4rem 0 0;
  }

  .tampered {
    color: var(--danger);
    font-weight: 600;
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
  .box .head {
    margin: 0;
    color: var(--text-faint);
    font-size: 0.75rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .box .folder {
    margin: 0.15rem 0 0.5rem;
  }

  .steps {
    margin: 0;
    padding: 0.15rem 0 0.5rem;
    list-style: none;
    overflow-wrap: anywhere;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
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
