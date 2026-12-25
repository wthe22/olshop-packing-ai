<script lang="ts">
  // The Cleanup page (ui/archive.md): every date by month with its orders and its size by part, the
  // input and output PDFs each with its count under it (a folded month adds them up), a tick on each
  // date that holds a PDF, and a foot with the ticked dates, their PDFs' size, **Delete Output PDFs**
  // and **Delete All PDFs**. Read-only, the dates and sizes only. The state is `archivePage.svelte.ts`.
  import { onMount } from "svelte";
  import type { Archiving } from "./archiving.svelte";
  import { ArchivePage } from "./archivePage.svelte";
  import { Folds } from "./folds.svelte";
  import { months } from "./panel";
  import { access } from "./readOnly.svelte";
  import { texts } from "../texts";
  import { formatMonth, formatShortDay } from "../dates";
  import { formatSize } from "../size";
  import DayChip from "./DayChip.svelte";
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
            <tr>
              <th class="tick"></th>
              <th>{words.dateHead}</th>
              <th class="number">{words.ordersHead}</th>
              <th class="number">{words.inputsHead}</th>
              <th class="number">{words.outputsHead}</th>
              <th class="number">{words.dataHead}</th>
              <th class="number">{words.otherHead}</th>
              <th class="number">{words.totalHead}</th>
              <th class="state"></th>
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
                <td colspan={open ? 8 : 1}>
                  <button class="month" onclick={() => folds.toggle(month)}>
                    <span class="chevron" class:open>▸</span>
                    {formatMonth(month.key)}
                  </button>
                </td>
                {#if !open}
                  {@const sums = shown.sums(month.rows)}
                  <td class="number">{sums.orders}</td>
                  <td class="number"
                    >{formatSize(sums.input_bytes)}<small>{words.pdfCount(sums.input_pdfs)}</small></td
                  >
                  <td class="number"
                    >{formatSize(sums.output_bytes)}<small>{words.pdfCount(sums.output_pdfs)}</small></td
                  >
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
                      {#if shown.canTick(row) && !access.readOnly}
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
                      >{formatShortDay(row.date)}{#if row.today}<span class="today"
                          ><DayChip day={row.date} today={row.date} small /></span
                        >{/if}</td
                    >
                    <td class="number">{row.orders}</td>
                    <td class="number"
                      >{formatSize(row.input_bytes)}<small>{words.pdfCount(row.input_pdfs)}</small></td
                    >
                    <td class="number"
                      >{formatSize(row.output_bytes)}<small>{words.pdfCount(row.output_pdfs)}</small></td
                    >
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
          {@const foot = shown.foot()}
          <div class="foot">
            <span class="grow"
              >{foot.dates > 0 ? words.foot(foot.dates, foot.range, formatSize(foot.bytes)) : ""}</span
            >
            <button disabled={shown.chosen("outputs").dates.length === 0} onclick={() => shown.remove("outputs")}
              >{words.deleteOutputs}</button
            >
            <button disabled={foot.dates === 0} onclick={() => shown.remove("all")}>{words.deleteAll}</button>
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

  /* The column heads of the Plan screen. They stay in view while the dates scroll, above the overlay's
     top padding, so no row shows over them; their line is a shadow, which goes with them. */
  th {
    position: sticky;
    top: -1rem;
    z-index: 1;
    padding: 0.4rem 0.4rem;
    box-shadow: inset 0 -1px var(--border);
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

  td {
    padding: 0.35rem 0.4rem;
    border-top: 1px solid var(--border-soft);
    white-space: nowrap;
    vertical-align: top;
  }

  /* A size's count of PDFs, small under it. */
  td small {
    display: block;
    color: var(--text-faint);
    font-size: 0.75rem;
    line-height: 1.2;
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

  .foot button + button {
    margin-left: -0.5rem;
  }
</style>
