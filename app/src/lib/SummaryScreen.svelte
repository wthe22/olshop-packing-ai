<script lang="ts">
  // The Summary screen (ui/summary.md): a batch's or the open date's summary read in the app, part
  // by part as its PDF prints them, without writing a file. The account list shows one account's
  // orders; the heads of the picks and order contents sort them; **Save to PDF** saves the summary
  // as shown where the owner chooses; **Back** returns to the Day screen.
  import { texts } from "../texts";
  import type { DayOverview } from "./api/day";
  import {
    PDF_ORDER,
    nextSort,
    summaryView,
    type ContentKey,
    type Count,
    type PickKey,
    type SummaryOrder,
    type SummaryView,
  } from "./api/summary";
  import { accountsOf } from "./dayAccounts";
  import DayTitle from "./DayTitle.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import SummaryContents from "./SummaryContents.svelte";
  import SummaryInputs from "./SummaryInputs.svelte";
  import SummaryPicks from "./SummaryPicks.svelte";

  let {
    day,
    today,
    overview,
    batch,
    writing,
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
  let view = $state<SummaryView | null>(null);
  let error = $state<string | null>(null);
  // The file just saved, until the summary shown changes.
  let saved = $state<string | null>(null);
  let asked = 0;

  // The summary read again on every change; a sort keeps the rows shown until the new order is in.
  $effect(() => {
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

  const save = async () => {
    const path = await onSave(account, order);
    if (path) saved = words.saved(path.split(/[\/]/).pop() ?? path);
  };

  const counted = (count: Count) => `${count.n} ${count.n === 1 ? count.one : count.many}`;
</script>

<main>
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
    <button title={words.saveTitle} disabled={writing || !view} onclick={save}>{words.save}</button>
    <button onclick={onBack}>{words.back}</button>
  </div>

  {#if error}
    <p class="error">{error}</p>
  {:else if !view}
    <p class="muted">{words.loading}</p>
  {:else}
    <p class="counts">{view.counts}</p>
    {#each view.parts as part, index (index)}
      {#if part.kind === "facts"}
        <SummaryCard heading={part.heading} right={part.right}>
          {#each part.rows as row, i (i)}
            <div class="row" class:bold={row.bold}>
              <span class="key">{row.key ?? ""}</span>
              <span class="text">{row.text}</span>
              {#each row.counts as count, c (c)}
                <span class="count">{count ? counted(count) : ""}</span>
              {/each}
            </div>
          {/each}
        </SummaryCard>
      {:else if part.kind === "inputs"}
        <SummaryInputs heading={part.heading} batches={part.batches} />
      {:else if part.kind === "contents"}
        <SummaryContents
          heading={part.heading}
          right={part.right}
          rows={part.rows}
          sort={order.contents}
          onSort={sortContents}
        />
      {:else}
        <SummaryPicks heading={part.heading} rows={part.rows} sort={order.picks} onSort={sortPicks} />
      {/if}
    {/each}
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
    margin: 0.6rem 0 0.4rem;
  }

  .bar h2 {
    margin: 0 0.4rem 0 0;
    font-size: 1.1rem;
  }

  .grow {
    flex: 1;
  }

  .muted,
  .counts,
  .saved {
    color: var(--text-muted);
  }

  .counts {
    margin: 0 0 0.9rem;
  }

  .error {
    color: var(--danger);
  }

  /* Ruled rows: the key, the text taking the room left, then the counts. */
  .row {
    display: grid;
    grid-template-columns: 3.5rem minmax(0, 1fr) 7rem 7rem;
    gap: 0.9rem;
    align-items: baseline;
    padding: 0.3rem 0.75rem;
    border-bottom: 1px solid var(--border-soft);
  }

  .row:last-child {
    border-bottom: none;
  }

  .bold,
  .key {
    font-weight: 600;
  }

  .text {
    overflow-wrap: anywhere;
  }

  .count {
    font-variant-numeric: tabular-nums;
  }
</style>
