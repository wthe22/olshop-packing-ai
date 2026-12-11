<script lang="ts">
  // The Archive page (ui/archive.md): every date by month with its orders, its input and output PDFs
  // and its size by part (a folded month adds them up), a tick on each date that can be archived, and
  // a foot with what the ticked dates' PDFs take, every PDF or the outputs only, and **Archive**.
  // Read-only, the dates and sizes only. The state is
  // `archivePage.svelte.ts`.
  import { onMount } from "svelte";
  import type { Archiving } from "./archiving.svelte";
  import { ArchivePage } from "./archivePage.svelte";
  import { Folds } from "./folds.svelte";
  import { months } from "./panel";
  import { access } from "./readOnly.svelte";
  import { texts } from "../texts";
  import { formatMonth, formatShortDay } from "../dates";
  import { formatSize } from "../size";
  import Icon from "./Icon.svelte";
  import ProgressLine from "./ProgressLine.svelte";

  let { archiving, today }: { archiving: Archiving; today: string } = $props();

  const words = texts.archive;
  // Made as the page opens.
  let page = $state<ArchivePage | null>(null);
  onMount(() => {
    const opened = new ArchivePage(archiving);
    page = opened;
    opened.load();
  });

  const folds = new Folds();
  const list = $derived(months(page?.view?.dates ?? [], "", today));
</script>

{#if page}
  {@const shown = page}
  <div class="archive">
    <section>
      <div class="head">
        <h3>{words.dates}</h3>
        {#if shown.view}
          <span class="total">{words.total(formatSize(shown.view.total_bytes))}</span>
        {/if}
      </div>
      {#if shown.error}
        <p class="problem">{shown.error}</p>
      {:else if !shown.view}
        {#if shown.progress}
          <ProgressLine
            text={words.readingOf(shown.progress.done, shown.progress.all)}
            done={shown.progress.done}
            all={shown.progress.all}
          />
        {:else}
          <ProgressLine text={words.reading} />
        {/if}
      {/if}
      <div class="group">
        <table>
          <thead>
            <tr class="over">
              <th class="tick" rowspan="2"></th>
              <th rowspan="2">{words.dateHead}</th>
              <th class="number" rowspan="2">{words.ordersHead}</th>
              <th class="group-head" colspan="2">{words.pdfsHead}</th>
              <th class="group-head" colspan="5">{words.sizeHead}</th>
              <th class="state" rowspan="2"></th>
            </tr>
            <tr class="under">
              <th class="number">{words.inputsHead}</th>
              <th class="number">{words.outputsHead}</th>
              <th class="number">{words.inputsHead}</th>
              <th class="number">{words.outputsHead}</th>
              <th class="number">{words.dataHead}</th>
              <th class="number">{words.othersHead}</th>
              <th class="number">{words.totalHead}</th>
            </tr>
          </thead>
          {#each list as month (month.key)}
            {@const open = folds.isOpen(month)}
            <tbody>
              <tr class="month">
                <td class="tick">
                  {#if !access.readOnly && shown.tickable(month.rows).length > 0}
                    {@const partly = !shown.monthTicked(month.rows) && shown.tickable(month.rows).some(shown.isTicked)}
                    <input
                      type="checkbox"
                      aria-label={words.tickMonth(formatMonth(month.key))}
                      title={words.tickMonth(formatMonth(month.key))}
                      checked={shown.monthTicked(month.rows)}
                      {@attach (input) => {
                        input.indeterminate = partly;
                      }}
                      onchange={(event) => {
                        shown.tickMonth(month.rows);
                        event.currentTarget.checked = shown.monthTicked(month.rows);
                      }}
                    />
                  {/if}
                </td>
                <td colspan={open ? 10 : 1}>
                  <button class="month" onclick={() => folds.toggle(month)}>
                    <span class="chevron" class:open>▸</span>
                    {formatMonth(month.key)}
                  </button>
                </td>
                {#if !open}
                  {@const sums = shown.sums(month.rows)}
                  <td class="number">{sums.orders}</td>
                  <td class="number">{sums.input_pdfs}</td>
                  <td class="number">{sums.output_pdfs}</td>
                  <td class="number">{formatSize(sums.input_bytes)}</td>
                  <td class="number">{formatSize(sums.output_bytes)}</td>
                  <td class="number">{formatSize(sums.data_bytes)}</td>
                  <td class="number">{formatSize(sums.other_bytes)}</td>
                  <td class="number">{formatSize(sums.size_bytes)}</td>
                  <td class="state"></td>
                {/if}
              </tr>
              {#if open}
                {#each month.rows as row (row.date)}
                  <tr class:archived={row.archived}>
                    <td class="tick">
                      {#if shown.pdfsOf(row) && !access.readOnly}
                        <input
                          type="checkbox"
                          aria-label={words.tickDate(row.date)}
                          checked={shown.isTicked(row.date)}
                          onclick={(event) => {
                            shown.tick(row.date, event.shiftKey);
                            event.currentTarget.checked = shown.isTicked(row.date);
                          }}
                        />
                      {/if}
                    </td>
                    <td class="date"
                      >{formatShortDay(row.date)}{#if row.today}<span class="today">{texts.panel.today}</span
                        >{/if}</td
                    >
                    <td class="number">{row.orders}</td>
                    <td class="number">{row.input_pdfs}</td>
                    <td class="number">{row.output_pdfs}</td>
                    <td class="number">{formatSize(row.input_bytes)}</td>
                    <td class="number">{formatSize(row.output_bytes)}</td>
                    <td class="number">{formatSize(row.data_bytes)}</td>
                    <td class="number">{formatSize(row.other_bytes)}</td>
                    <td class="number">{formatSize(row.size_bytes)}</td>
                    <td class="state"
                      >{row.archived ? words.archived : row.outputs_removed ? words.outputsRemoved : ""}</td
                    >
                  </tr>
                {/each}
              {/if}
            </tbody>
          {/each}
        </table>
        {#if !access.readOnly}
          <div class="foot">
            <span class="grow"
              >{shown.ticked.length > 0
                ? words.foot(shown.ticked.length, formatSize(shown.bytes()), shown.what === "outputs")
                : ""}</span
            >
            <div class="segmented" role="radiogroup" aria-label={words.what}>
              {#each ["all", "outputs"] as const as what (what)}
                <button
                  role="radio"
                  aria-checked={shown.what === what}
                  class:chosen={shown.what === what}
                  onclick={() => shown.choose(what)}>{what === "all" ? words.allPdfs : words.outputPdfs}</button
                >
              {/each}
            </div>
            <button class="primary" disabled={shown.ticked.length === 0} onclick={shown.archive}
              ><Icon name="archive" size={16} />{words.archive}</button
            >
          </div>
        {/if}
      </div>
    </section>
  </div>
{/if}

<style>
  .archive {
    display: flex;
    flex-direction: column;
    gap: 1.6rem;
  }

  h3 {
    margin: 0 0 0.5rem;
    color: var(--text-muted);
    font-size: 0.8rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }

  .total {
    color: var(--text-muted);
    font-size: 0.9rem;
    font-variant-numeric: tabular-nums;
  }

  /* A group of rows: one box, as on Settings. */
  .group {
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }


  .grow {
    flex: 1;
  }



  .problem {
    margin: 0.5rem 0 0;
    color: var(--danger);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  /* The column heads of the Plan screen. */
  th {
    padding: 0.4rem 0.4rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-align: left;
    text-transform: uppercase;
  }

  th:first-child {
    border-top-left-radius: var(--radius-lg);
  }

  th:last-child {
    border-top-right-radius: var(--radius-lg);
  }

  /* The heads under PDFs and Size: no corner of the box is theirs. */
  tr.under th {
    border-radius: 0;
  }

  th.group-head {
    text-align: center;
  }

  /* The heads beside the two rows of heads stand on the same line as the lower row. */
  th {
    vertical-align: bottom;
  }

  td {
    padding: 0.3rem 0.4rem;
    border-top: 1px solid var(--border-soft);
    white-space: nowrap;
  }

  /* A number keeps its width whatever its month shows, so the columns never move. */
  th.number,
  td.number {
    width: 5.5rem;
    min-width: 4.75rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .tick {
    width: 2rem;
    padding-left: 1rem;
  }

  button.month {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.1rem 0.2rem;
    border: none;
    background: none;
    color: var(--text-muted);
    font-weight: 600;
  }

  .chevron {
    display: inline-block;
    font-size: 0.7rem;
    transition: transform 0.1s;
  }

  .chevron.open {
    transform: rotate(90deg);
  }

  .today {
    margin-left: 0.35rem;
    padding: 0 0.4rem;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 0.75rem;
    font-weight: 600;
  }

  td.state,
  tr.archived td.number {
    color: var(--text-faint);
  }

  /* The date takes the free width, so the numbers and the state stand at the right. */
  td.date {
    width: 100%;
  }

  th.state,
  td.state {
    min-width: 9rem;
    padding-left: 1.5rem;
    padding-right: 1rem;
  }

  /* Stays in view at the page's foot while the dates scroll; below the overlay's bottom padding,
     so no row shows under it. */
  .foot {
    position: sticky;
    bottom: -1rem;
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.6rem 1rem;
    border-top: 1px solid var(--border);
    border-radius: 0 0 var(--radius-lg) var(--radius-lg);
    background: var(--surface);
    font-variant-numeric: tabular-nums;
  }

  .foot button {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
  }
</style>
