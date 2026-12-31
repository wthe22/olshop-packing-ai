<script lang="ts">
  // The Summary screen (ui/summary.md): a batch's or the open date's summary read in the app, part
  // by part as its PDF prints them under its figures, without writing a file. The account list shows one account's
  // orders; the heads of the picks and order contents sort them; **Save to PDF** saves the summary
  // as shown where the owner chooses; **Back** returns to the Day screen.
  import { texts } from "../texts";
  import type { DayOverview } from "./api/day";
  import {
    PDF_ORDER,
    nextSort,
    summaryView,
    type ContentKey,
    type PickKey,
    type SummaryOrder,
    type SummaryView,
  } from "./api/summary";
  import { accountsOf } from "./dayAccounts";
  import DayTitle from "./DayTitle.svelte";
  import SummaryFigures from "./SummaryFigures.svelte";
  import SummaryParts from "./SummaryParts.svelte";
  import { batchFigures, dayFigures } from "./summaryFigures";

  let {
    day,
    today,
    overview,
    batch,
    writing,
    readsLabels,
    onSave,
    onBack,
  }: {
    day: string;
    today: string;
    overview: DayOverview;
    // The batch whose summary this is; `null`: the date's.
    batch: number | null;
    // A PDF the owner waits for is being written.
    writing: boolean;
    // The labels of a batch are being read, which a PDF cannot be written before the end of.
    readsLabels: boolean;
    // `null` account: every account. The path saved comes back, `null` when nothing was saved.
    onSave: (account: string | null, order: SummaryOrder) => Promise<string | null>;
    onBack: () => void;
  } = $props();

  const words = texts.summary;
  const accounts = $derived(
    batch === null
      ? accountsOf(overview.batches)
      : (overview.batches.find((view) => view.batch === batch)?.accounts ?? []).map(
          ({ account }) => account,
        ),
  );
  let account = $state<string | null>(null);
  let order = $state<SummaryOrder>(PDF_ORDER);
  let view = $state.raw<SummaryView | null>(null);
  let error = $state<string | null>(null);
  // The file just saved, until the summary shown changes.
  let saved = $state<string | null>(null);
  let asked = 0;

  // The summary read again on every change, one of the date's overview among them (Settings' separators of
  // item names); a sort keeps the rows shown until the new order is in.
  $effect(() => {
    void overview;
    const [date, of, chosen, sorted] = [day, batch, account, order];
    const mine = ++asked;
    error = null;
    saved = null;
    summaryView(date, of, chosen, sorted).then(
      (read) => mine === asked && (view = read),
      (e) => mine === asked && (error = String(e)),
    );
  });

  const sortPicks = (key: PickKey) => (order = { ...order, picks: nextSort(order.picks, key, ["units"]) });
  const sortContents = (key: ContentKey) =>
    (order = { ...order, contents: nextSort(order.contents, key, ["orders"]) });

  // The top's height, which the input PDFs' column heads stay under.
  let bar = $state(0);

  const save = async () => {
    const path = await onSave(account, order);
    if (path) saved = words.saved(path.split(/[\\/]/).pop() ?? path);
  };
</script>

<main style:--bar={bar > 0 ? `${bar}px` : null}>
  <div class="day-top" bind:offsetHeight={bar}>
    <DayTitle {day} {today} />
    <div class="bar">
      <h2>{batch === null ? words.day : words.batch(batch)}</h2>
      {#if accounts.length > 1}
        <select aria-label={words.account} bind:value={account}>
          <option value={null}>{words.allAccounts}</option>
          {#each accounts as name (name)}
            <option value={name}>{name}</option>
          {/each}
        </select>
      {/if}
      <span class="grow"></span>
      {#if saved}<span class="saved">{saved}</span>{/if}
      <button
        title={readsLabels ? words.saveWaits : undefined}
        disabled={writing || readsLabels || !view}
        onclick={save}>{words.save}</button
      >
      <button onclick={onBack}>{words.back}</button>
    </div>
  </div>

  {#if error}
    <p class="error">{error}</p>
  {:else if !view}
    <p class="muted">{words.loading}</p>
  {:else}
    <SummaryFigures figures={batch === null ? dayFigures(view.totals) : batchFigures(view.totals)} />
    <SummaryParts parts={view.parts} {order} onSortPicks={sortPicks} onSortContents={sortContents} />
  {/if}
</main>

<style>
  main {
    padding: 1rem;
  }

  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    margin: 0.6rem 0 0;
  }

  .bar h2 {
    margin: 0 0.4rem 0 0;
    font-size: 1.1rem;
  }

  .grow {
    flex: 1;
  }

  .muted,
  .saved {
    color: var(--text-muted);
  }

  .error {
    color: var(--danger);
  }
</style>
