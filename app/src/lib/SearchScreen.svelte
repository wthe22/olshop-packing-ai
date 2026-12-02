<script lang="ts">
  // Search: saved orders found by a filter made with the boxes, over a range of dates or all of them.
  // Each order is a card (`SearchRow`) that opens its group PDF and its details and carries its
  // *Reprinted* mark; the *Saved* head sorts them oldest or newest first; the ticked cards are
  // reprinted into one PDF from the bar at the foot. Enter in a box searches, so a scanned tracking
  // ID finds its order at once. The cards come a page at a time as the list is scrolled; a long
  // search, export or reprint shows its progress, and **Cancel** in **Search**'s place stops it. The
  // state and the commands are `search.svelte.ts`.
  import { onDestroy, onMount } from "svelte";
  import { closeSearch } from "./api/search";
  import { Search } from "./search.svelte";
  import type { RangePreset } from "./searchRange";
  import { searchSummary, texts } from "../texts";
  import { conditionFields } from "../fields";
  import BoxesEditor from "./BoxesEditor.svelte";
  import Icon from "./Icon.svelte";
  import SearchBar from "./SearchBar.svelte";
  import SearchRow from "./SearchRow.svelte";
  import ProgressLine from "./ProgressLine.svelte";
  import { access } from "./readOnly.svelte";

  let {
    day,
    today,
    onOpenOutput,
    onReprinted,
  }: {
    // The date the Day screen shows: *Viewed day*.
    day: string;
    // The other choices of dates end today.
    today: string;
    // An output in the app's viewer: a row's group PDF at the order's first page, or the reprint
    // just written; by its date and file name.
    onOpenOutput: (day: string, file: string, page?: number) => void;
    onReprinted: () => void;
  } = $props();

  const search = new Search(
    () => day,
    () => today,
    () => onReprinted(),
  );

  let filters: HTMLDivElement;

  const words = texts.search;

  onMount(() => {
    filters.querySelector<HTMLInputElement>("input.value")?.focus();
    search.loadCouriers();
  });

  // The back end drops its search when Search closes.
  onDestroy(() => {
    if (search.running) void search.cancel();
    void closeSearch().catch(() => {});
  });

  // The line above the cards: the orders and batches found once every date is read, or how many so
  // far.
  function summary(page: NonNullable<typeof search.page>): string {
    if (page.finished) return searchSummary(page.found, page.batches);
    return search.cancelled ? words.cancelledAfter(page.found) : words.foundSoFar(page.found);
  }

  // Calls `onNear` when the node comes near the bottom of the scrolled list, to ask for more cards.
  function nearEnd(node: HTMLElement, onNear: () => void) {
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) onNear();
      },
      { rootMargin: "600px" },
    );
    observer.observe(node);
    return { destroy: () => observer.disconnect() };
  }

  function onKey(event: KeyboardEvent) {
    const target = event.target;
    if (event.key !== "Enter" || !(target instanceof HTMLInputElement)) return;
    if (!target.classList.contains("value") || !filters.contains(target) || (search.busy && search.running !== "more")) return;
    event.preventDefault();
    search.run();
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="search">
  <div class="query">
    <div class="filter" bind:this={filters}>
      <BoxesEditor
        tree={search.tree}
        fields={conditionFields}
        couriers={search.couriers}
        accounts={search.accounts}
        onEdit={search.edited}
      />
    </div>
    <div class="scope">
      <div class="dates">
        <label for="search-dates" class="label">{words.dates}</label>
        <select
          id="search-dates"
          value={search.preset}
          onchange={(event) => search.setPreset(event.currentTarget.value as RangePreset)}
        >
          {#each search.presets() as preset (preset)}
            <option value={preset}>{words.ranges[preset]}</option>
          {/each}
        </select>
      </div>
      {#if search.preset !== "all"}
        <div class="range">
          <input
            type="date"
            aria-label={words.rangeFrom}
            value={search.range.from}
            onchange={(event) => search.setRange({ ...search.range, from: event.currentTarget.value })}
          />
          <span class="to">{words.rangeTo}</span>
          <input
            type="date"
            aria-label={words.rangeUntil}
            value={search.range.to}
            onchange={(event) => search.setRange({ ...search.range, to: event.currentTarget.value })}
          />
        </div>
      {/if}
      <div class="run">
        <!-- The next page is asked for as the list is scrolled: it holds back neither button. -->
        <button title={words.resetTitle} disabled={search.busy && search.running !== "more"} onclick={search.reset}
          >{words.reset}</button
        >
        {#if search.running && search.running !== "more"}
          <button class="go" onclick={search.cancel}>{words.cancel}</button>
        {:else}
          <button class="primary go" onclick={search.run}><Icon name="search" size={16} />{words.search}</button>
        {/if}
      </div>
    </div>
  </div>

  {#if search.error}
    <p class="error">{search.error}</p>
  {/if}
  {#if search.running && search.running !== "more"}
    {#if search.progress}
      <ProgressLine
        text={words.progress(search.progress.stage, search.progress.done, search.progress.all)}
        done={search.progress.done}
        all={search.progress.all}
      />
    {:else}
      <ProgressLine text={words.working[search.running]} />
    {/if}
  {/if}

  {#if search.page}
    {#if search.page.found === 0}
      <p class="empty">{words.noMatch}</p>
    {:else}
      <div class="summary-line">
        <p class="summary">{summary(search.page)}</p>
        {#if search.exported}
          <span class="exported">{words.exported(search.exported)}</span>
        {/if}
        <button title={words.exportTitle} disabled={search.busy} onclick={search.exportCsv}>{words.export}</button>
      </div>
      <div class="results">
        <div class="cards">
          <div class="head">
            {#if access.readOnly}
              <span></span>
            {:else}
              <input
                type="checkbox"
                aria-label={words.selectAll}
                title={words.selectAll}
                checked={search.allTicked()}
                indeterminate={search.someTicked()}
                onchange={(event) => search.selectAll(event.currentTarget.checked)}
              />
            {/if}
            <span>{words.columns.order}</span>
            <span>{words.columns.tracking}</span>
            <button
              class="sort"
              title={search.newestFirst ? words.newestFirst : words.oldestFirst}
              onclick={search.toggleOrder}
              >{words.columns.saved}<Icon name={search.newestFirst ? "down" : "up"} size={13} /></button
            >
            <span>{words.columns.label}</span>
            <span></span>
          </div>
          {#each search.rows as row (row.day + row.order_id)}
            <SearchRow
              {row}
              ticked={search.isTicked(row)}
              traced={search.isTraced(row)}
              onToggle={() => search.toggle(row)}
              onTrace={() => search.toggleTrace(row)}
              onClickText={(clicks, selecting) => search.clickCard(row, clicks, selecting)}
              onOpenOutput={() => onOpenOutput(row.day, row.file, row.first_page)}
            />
          {/each}
        </div>
        {#if search.page.more}
          {#key search.rows.length}
            <p class="more" use:nearEnd={search.showMore}>
              {search.progress && search.running === "more"
                ? words.progress("more", search.progress.done, search.progress.all)
                : words.working.more}
            </p>
          {/key}
        {/if}
      </div>
      {#if search.findings.length > 0}
        <div class="error">
          <p>{words.notKept}</p>
          <ul>
            {#each search.findings as finding}
              <li>{finding}</li>
            {/each}
          </ul>
        </div>
      {/if}
    {/if}
  {/if}

  <SearchBar {search} onOpen={onOpenOutput} />
</div>

<style>
  .search {
    container: search / inline-size;
    display: flex;
    flex-direction: column;
    min-height: 100%;
  }

  /* The filter at the left, the dates and **Search** at the right. The boxes editor's outer box is
     this one. */
  .query {
    display: flex;
    gap: 0.75rem 1.25rem;
    padding: 0.75rem 0.9rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  .filter {
    flex: 1;
    min-width: 0;
  }

  .query :global(.group.root) {
    padding: 0;
    border: none;
    background: none;
  }

  .scope {
    display: flex;
    flex: 0 0 auto;
    flex-direction: column;
    gap: 0.5rem;
    padding-left: 1.25rem;
    border-left: 1px solid var(--border-soft);
  }

  .dates,
  .range {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .dates select {
    flex: 1;
  }

  .label {
    min-width: 3rem;
    font-weight: 600;
  }

  .to {
    color: var(--text-muted);
  }

  .run {
    display: flex;
    gap: 0.5rem;
    margin-top: auto;
  }

  .go {
    display: inline-flex;
    flex: 1;
    align-items: center;
    justify-content: center;
    gap: 0.4rem;
  }

  /* A narrow window: the dates and **Search** in one line under the filter, so the box stays low
     and the rows keep the height. */
  @container search (max-width: 60rem) {
    .query {
      flex-direction: column;
    }

    .scope {
      flex-flow: row wrap;
      align-items: center;
      gap: 0.5rem 0.75rem;
      padding: 0.65rem 0 0;
      border-top: 1px solid var(--border-soft);
      border-left: none;
    }

    .run {
      margin-top: 0;
    }

    .go {
      padding-inline: 1.5rem;
    }
  }

  .summary-line {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    margin: 0.8rem 0 0.5rem;
  }

  .summary-line .exported {
    margin-left: auto;
    color: var(--text-muted);
  }

  .summary-line .summary {
    margin: 0;
  }

  .summary-line button {
    margin-left: auto;
  }

  .summary-line .exported + button {
    margin-left: 0;
  }

  .summary {
    margin: 0.8rem 0 0.5rem;
    font-size: 1.05rem;
    font-weight: 650;
  }

  .empty {
    margin: 1.5rem 0;
    color: var(--text-muted);
    text-align: center;
  }

  /* Under the cards while more are to come as the list is scrolled. */
  .more {
    margin: 0.75rem 0;
    color: var(--text-muted);
    text-align: center;
  }

  /* The heads, then one card per order, on columns all share: the tick, the order, the tracking and
     the date as wide as their longest, the label taking the rest, then **Open** (`SearchRow`). */
  .results {
    container: results / inline-size;
    margin-bottom: 1rem;
  }

  .cards {
    display: grid;
    grid-template-columns: auto max-content max-content max-content minmax(0, 1fr) auto;
    gap: 0.5rem 1.2rem;
  }

  /* The heads line up with the cards' heads: the cards' border and padding. */
  .head {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    padding: 0.3rem calc(0.8rem + 1px);
    border-radius: var(--radius-lg);
    background: var(--surface-2);
    color: var(--text-faint);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  /* A head's words never widen its column. */
  .head span {
    contain: inline-size;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* The *Saved* head is a button that reads as a head, with the arrow of the order shown. */
  .head button.sort {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    justify-self: start;
    padding: 0;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    letter-spacing: inherit;
    cursor: pointer;
  }

  .head button.sort:hover {
    color: var(--text);
  }
</style>
