<script lang="ts">
  // The Stats page (range-summary.md): the figures of several dates, opened from the title bar.
  // The dates and the account are chosen in the bar at the top; the dates are read one at a time
  // with their progress and **Cancel**; the figures, the orders per day and the parts of the summary
  // follow. **Save to PDF** saves it as shown where the owner chooses. The state is
  // `rangeSummary.svelte.ts`.
  import { onDestroy, onMount } from "svelte";
  import { texts } from "../texts";
  import ProgressLine from "./ProgressLine.svelte";
  import { RangeSummary } from "./rangeSummary.svelte";
  import Segmented from "./Segmented.svelte";
  import SummaryFigures from "./SummaryFigures.svelte";
  import SummaryParts from "./SummaryParts.svelte";
  import { rangeFigures } from "./summaryFigures";
  import { SUMMARY_PRESETS } from "./summaryRange";

  let {
    today,
    writing,
    readsLabels,
    waitFor,
    onOpenDate,
  }: {
    today: string;
    // A PDF the owner waits for is being written.
    writing: boolean;
    // The labels of a batch are being read, which a PDF cannot be written before the end of.
    readsLabels: boolean;
    waitFor: <T>(text: string, job: () => Promise<T>) => Promise<T | null>;
    // A date of the orders per day opens on the Day screen.
    onOpenDate: (day: string) => void;
  } = $props();

  const words = texts.range;
  const summary = new RangeSummary(
    () => today,
    (text, job) => waitFor(text, job),
  );

  onMount(() => void summary.load());
  onDestroy(summary.close);

  // A date picked in the calendar is read at once; one typed digit by digit on Enter or on leaving its box,
  // as every digit makes a date.
  let typing = false;
  function take(end: "from" | "to", box: HTMLInputElement) {
    typing = false;
    if (!box.value) box.value = summary.range[end];
    if (box.value !== summary.range[end]) summary.setRange({ ...summary.range, [end]: box.value });
  }

  const days = $derived(summary.shown?.view.parts.find((part) => part.kind === "days")?.rows ?? []);
  const empty = $derived(summary.shown !== null && summary.shown.view.parts.length === 0);
  // Why the summary cannot be saved now; a PDF being saved says so in a dialog of its own.
  const saveWaits = $derived.by(() => {
    if (summary.reading) return words.saveWaits.reading;
    if (!summary.shown) return words.saveWaits.unread;
    if (empty) return words.saveWaits.none;
    return readsLabels ? texts.summary.saveWaits : undefined;
  });
</script>

{#snippet dateBox(end: "from" | "to", label: string)}
  <input
    type="date"
    aria-label={label}
    value={summary.range[end]}
    onpointerdown={() => (typing = false)}
    onkeydown={(event) => {
      if (event.key === "Enter") take(end, event.currentTarget);
      else if (event.key !== "Tab") typing = true;
    }}
    onchange={(event) => {
      if (!typing) take(end, event.currentTarget);
    }}
    onblur={(event) => take(end, event.currentTarget)}
  />
{/snippet}

<div class="page">
  <div class="bar">
    <Segmented
      label={words.dates}
      choices={SUMMARY_PRESETS.map((value) => ({ value, name: words.presets[value] }))}
      value={summary.preset}
      onChoose={summary.choose}
    />
    {#if summary.preset === "custom"}
      <div class="range">
        {@render dateBox("from", words.rangeFrom)}
        <span class="to">{words.rangeTo}</span>
        {@render dateBox("to", words.rangeUntil)}
      </div>
    {/if}
    {#if summary.accounts().length > 1 || summary.account !== null}
      <select aria-label={words.account} bind:value={() => summary.account, summary.setAccount}>
        <option value={null}>{words.allAccounts}</option>
        {#each summary.accounts() as name (name)}
          <option value={name}>{name}</option>
        {/each}
      </select>
    {/if}
    <div class="end">
      {#if summary.saved}<span class="saved">{summary.saved}</span>{/if}
      <button title={saveWaits} disabled={writing || saveWaits !== undefined} onclick={summary.save}
        >{texts.summary.save}</button
      >
    </div>
  </div>

  {#if summary.error}
    <p class="error">{summary.error}</p>
  {/if}
  {#if summary.reading && (summary.progress || !summary.shown)}
    <div class="reading">
      <div class="line">
        {#if summary.progress}
          <ProgressLine
            text={words.reading(summary.progress.done, summary.progress.all)}
            done={summary.progress.done}
            all={summary.progress.all}
          />
        {:else}
          <ProgressLine text={words.reading(0, 0)} />
        {/if}
      </div>
      <button onclick={summary.cancel}>{words.cancel}</button>
    </div>
  {/if}

  {#if summary.shown}
    {@const shown = summary.shown}
    <div class="body" class:stale={summary.reading && summary.progress}>
      <h3>{words.span(shown.from, shown.to)}</h3>
      {#if empty}
        <p class="empty">{words.none}</p>
      {:else}
        <SummaryFigures figures={rangeFigures(shown.view.totals, days)} />
        <SummaryParts
          parts={shown.view.parts}
          order={summary.order}
          onSortPicks={summary.sortPicks}
          onSortContents={summary.sortContents}
          from={shown.from}
          to={shown.to}
          {onOpenDate}
          shares={shown.view.shares}
        />
      {/if}
    </div>
  {:else if summary.cancelled}
    <p class="empty">{words.cancelled}</p>
  {/if}
</div>

<style>
  /* The dates at the left, the account, then **Save to PDF** at the right, wrapping on a narrow
     window. */
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.6rem 0.75rem;
    padding: 0.6rem 0.75rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  .range {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .to,
  .saved {
    color: var(--text-muted);
  }

  /* At the right, of the first line or of its own when the bar wraps. */
  .end {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-left: auto;
  }

  .error {
    color: var(--danger);
  }

  .reading {
    display: flex;
    align-items: flex-end;
    gap: 0.75rem;
    margin-top: 0.9rem;
  }

  .reading .line {
    flex: 1;
  }

  /* While the dates are read again the summary shown stays, faded. */
  .body.stale {
    opacity: 0.45;
    pointer-events: none;
  }

  h3 {
    margin: 1rem 0 0.75rem;
    font-size: 1.15rem;
    font-weight: 650;
  }

  .empty {
    margin: 1.5rem 0;
    color: var(--text-muted);
    text-align: center;
  }
</style>
