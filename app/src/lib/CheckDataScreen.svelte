<script lang="ts">
  // The Check data page (ui/check-data.md): every date by month with what **Check** found. A date
  // whose orders differ from their labels unfolds them and has **Fix**; the foot sums them with
  // **Fix all**. A month with a date to look at, or a date fixed, opens. The state is `checkDataPage.svelte.ts`.
  import { onMount } from "svelte";
  import type { Shell } from "./shell.svelte";
  import { CheckDataPage, differencesOf, resultLine } from "./checkDataPage.svelte";
  import { Folds } from "./folds.svelte";
  import { months } from "./panel";
  import { access } from "./readOnly.svelte";
  import { texts } from "../texts";
  import { formatMonth, formatShortDay } from "../dates";
  import ProgressLine from "./ProgressLine.svelte";

  let { shell }: { shell: Shell } = $props();

  const words = texts.check;
  // Made as the page opens; closing it stops a check after the date being read.
  let page = $state<CheckDataPage | null>(null);
  onMount(() => {
    const opened = new CheckDataPage(shell);
    page = opened;
    opened.load();
    return opened.stop;
  });

  const folds = new Folds();
  // The dates whose differences are unfolded.
  let unfolded = $state<string[]>([]);
  const toggle = (date: string) =>
    (unfolded = unfolded.includes(date) ? unfolded.filter((one) => one !== date) : [...unfolded, date]);

  // A date to look at: its orders differ, the check could not read it, or it was just fixed.
  const notable = (date: string) => {
    const kind = page?.results[date]?.kind;
    if (kind === "error" || kind === "input_missing" || page?.fixed.includes(date)) return true;
    return differencesOf(page?.results[date]).length > 0;
  };
  const list = $derived(
    months(
      (page?.dates ?? []).map((date) => ({ date })),
      "",
      shell.today,
    ).map((month) => ({ ...month, startsOpen: month.startsOpen || month.rows.some((row) => notable(row.date)) })),
  );
</script>

{#if page}
  {@const shown = page}
  {@const differing = shown.differing()}
  <div class="check">
    <section>
      <div class="head">
        <h3>{words.dates}</h3>
        {#if shown.progress}
          <button onclick={shown.stop}>{words.stop}</button>
        {:else}
          <button class="primary" disabled={!shown.dates || shown.dates.length === 0} onclick={shown.check}
            >{words.check}</button
          >
        {/if}
      </div>
      <p class="hint">{words.rowHint}</p>
      {#if shown.error}
        <p class="problem">{shown.error}</p>
      {:else if !shown.dates}
        <ProgressLine text={words.reading} />
      {:else if shown.progress}
        <ProgressLine
          text={words.checkingOf(shown.progress.done, shown.progress.all)}
          done={shown.progress.done}
          all={shown.progress.all}
        />
      {/if}
      <div class="group">
        <table>
          <thead>
            <tr>
              <th>{words.dateHead}</th>
              <th>{words.resultHead}</th>
              <th></th>
            </tr>
          </thead>
          {#each list as month (month.key)}
            {@const open = folds.isOpen(month)}
            <tbody>
              <tr class="month">
                <td colspan="3">
                  <button class="month" onclick={() => folds.toggle(month)}>
                    <span class="chevron" class:open>▸</span>
                    {formatMonth(month.key)}
                  </button>
                </td>
              </tr>
              {#if open}
                {#each month.rows as row (row.date)}
                  {@const result = shown.results[row.date]}
                  {@const differences = differencesOf(result)}
                  <tr>
                    <td class="date">{formatShortDay(row.date)}</td>
                    <td class="result" class:problem={result?.kind === "error" || result?.kind === "input_missing"}>
                      {#if differences.length > 0}
                        <button class="link" onclick={() => toggle(row.date)}>{resultLine(result)}</button>
                      {:else}
                        <span class:muted={result?.kind !== "read"}>{resultLine(result)}</span>
                      {/if}
                    </td>
                    <td class="action">
                      {#if differences.length > 0 && !access.readOnly}
                        <button disabled={shown.progress !== null} onclick={() => shown.fix([row.date])}
                          >{words.fix}</button
                        >
                      {/if}
                    </td>
                  </tr>
                  {#if unfolded.includes(row.date)}
                    {#each differences as difference, at (at)}
                      <tr class="difference">
                        <td></td>
                        <td colspan="2"
                          >{words.difference(difference.order_id, difference.field, difference.saved, difference.label)}</td
                        >
                      </tr>
                    {/each}
                  {/if}
                {/each}
              {/if}
            </tbody>
          {/each}
        </table>
        {#if differing.length > 0 && !access.readOnly}
          <div class="foot">
            <span class="grow">{words.foot(shown.ordersDiffering(), differing.length)}</span>
            <button class="primary" disabled={shown.progress !== null} onclick={() => shown.fix(differing)}
              >{words.fixAll}</button
            >
          </div>
        {/if}
      </div>
    </section>
  </div>
{/if}

<style>
  .check {
    display: flex;
    flex-direction: column;
    gap: 1.6rem;
  }

  h3 {
    margin: 0;
    color: var(--text-muted);
    font-size: 0.8rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 0.3rem;
  }

  .hint {
    margin: 0 0 0.6rem;
    color: var(--text-muted);
    font-size: 0.9rem;
  }

  section > :global(.progress-line) {
    margin-bottom: 0.8rem;
  }

  /* A group of rows: one box, as on Settings and Archive. */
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
    color: var(--danger);
  }

  p.problem {
    margin: 0.5rem 0;
  }

  .muted {
    color: var(--text-faint);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  /* The column heads of the Plan screen. */
  th {
    padding: 0.4rem 1rem;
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

  td {
    padding: 0.3rem 1rem;
    border-top: 1px solid var(--border-soft);
    white-space: nowrap;
  }

  td.date {
    width: 12rem;
  }

  /* The result takes the free width, so the button stands at the right. */
  td.result {
    width: 100%;
  }

  td.action {
    text-align: right;
  }

  tr.difference td {
    border-top: none;
    padding-top: 0.1rem;
    padding-bottom: 0.1rem;
    color: var(--text-muted);
    font-size: 0.9rem;
    white-space: normal;
  }

  button.link {
    padding: 0;
    border: none;
    background: none;
    color: var(--link);
    font: inherit;
    cursor: pointer;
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

  /* Stays in view at the page's foot while the dates scroll. */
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
</style>
