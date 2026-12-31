<script lang="ts">
  // The Check data page (ui/check-data.md): every date by month with what **Check** found. A date
  // whose orders differ from their labels, or of an older format, unfolds them and has **Fix**; the
  // foot sums them with **Fix all**. A month with a date to look at, or a date fixed, opens. The state is
  // `checkDataPage.svelte.ts`.
  import { onMount, untrack } from "svelte";
  import type { Shell } from "./shell.svelte";
  import {
    CheckDataPage,
    asked,
    differencesOf,
    namedOf,
    pagesOf,
    oldFormatOf,
    problemsOf,
    resultLine,
    toFix,
    unfolds,
    unknownOf,
  } from "./checkDataPage.svelte";
  import LogoPrompt from "./LogoPrompt.svelte";
  import { Folds } from "./folds.svelte";
  import { months } from "./panel";
  import { access } from "./readOnly.svelte";
  import { startTexts } from "../startTexts";
  import { texts } from "../texts";
  import { formatShortDay } from "../dates";
  import MonthFold from "./MonthFold.svelte";
  import ProgressLine from "./ProgressLine.svelte";
  import FoldButton from "./FoldButton.svelte";

  let { shell }: { shell: Shell } = $props();

  const words = texts.check;
  const interrupted = startTexts.unfinished;
  // Made as the page opens; closing it stops a check, ending the date being read.
  let page = $state<CheckDataPage | null>(null);
  onMount(() => {
    const opened = new CheckDataPage(shell);
    page = opened;
    void opened.load();
    return opened.stop;
  });
  // The date the page was opened for, or is asked to check again: its month opens.
  let sent = $state<string | null>(null);
  $effect(() => {
    const date = shell.toCheck;
    if (date === null || !page?.dates || page.busy()) return;
    shell.toCheck = null;
    sent = date;
    untrack(() => void page?.checkDay(date));
  });
  const left = $derived(shell.unfinished.tampered);

  const folds = new Folds();
  // The dates whose differences are unfolded.
  let unfolded = $state<string[]>([]);
  const toggle = (date: string) =>
    (unfolded = unfolded.includes(date) ? unfolded.filter((one) => one !== date) : [...unfolded, date]);

  // A date to look at: something to fix, the check could not read it, it was just fixed, or a logo of
  // it was named since it was checked.
  const notable = (date: string) => {
    if (date === sent) return true;
    const kind = page?.results[date]?.kind;
    if (kind === "error" || kind === "changed" || kind === "input_missing" || kind === "not_read" || page?.fixed.includes(date)) return true;
    return unfolds(page?.results[date]) || namedOf(page?.results[date]) > 0;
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
  {@const dates = shown.toFix()}
  {@const waits = shown.progress ? words.notWhileChecking : undefined}
  <div class="check">
    {#if left}
      <!-- An operation Packing cannot finish: what the check finds shows below, and the answer is given here. -->
      <div class="left" class:danger={!left.can_discard}>
        <p><b>{interrupted.askDiscard(left)}</b></p>
        <p>{left.can_discard ? interrupted.discardLine(left) : interrupted.noDiscard}</p>
        {#if left.can_discard}
          <button
            disabled={shown.busy() || shell.unfinished.busy}
            title={waits}
            onclick={shell.unfinished.discardTampered}
            >{interrupted.discard}</button
          >
        {/if}
      </div>
    {/if}
    <section>
      <div class="head">
        <h3>{words.dates}</h3>
        {#if shown.progress}
          <button onclick={shown.stop}>{words.stop}</button>
        {:else}
          <button
            class="primary"
            disabled={!shown.dates || shown.dates.length === 0 || shown.busy()}
            title={shown.dates?.length === 0 ? words.noDates : undefined}
            onclick={shown.check}
            >{words.checkAll}</button
          >
        {/if}
      </div>
      <p class="hint">{words.rowHint}</p>
      {#if shown.error}
        <p class="problem">{shown.error}</p>
      {:else if !shown.dates}
        <ProgressLine text={words.readingDates} />
      {:else if shown.progress}
        {@const one = shown.progress.day}
        {@const at = shown.reading}
        {#if one === null}
          <ProgressLine
            text={words.checkingOf(shown.progress.done, shown.progress.all)}
            done={shown.progress.done}
            all={shown.progress.all}
          />
        {:else}
          <!-- One date: its PDFs, each its share of the bar, filled by its own pages. -->
          <ProgressLine
            text={words.checkingDay(
              formatShortDay(one),
              at === null ? null : words.reading(at.pdf, at.pdfs, at.page, at.pages),
            )}
            done={at === null ? 0 : at.pdf - 1 + at.page / Math.max(at.pages, 1)}
            all={at === null ? undefined : at.pdfs}
          />
        {/if}
      {/if}
      <div class="group">
        <table>
          <thead class="column-heads">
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
                  <MonthFold month={month.key} {open} onToggle={() => folds.toggle(month)} />
                </td>
              </tr>
              {#if open}
                {#each month.rows as row (row.date)}
                  {@const result = shown.results[row.date]}
                  {@const differences = differencesOf(result)}
                  {@const unknown = unknownOf(result)}
                  {@const pages = pagesOf(result)}
                  {@const problems = problemsOf(result)}
                  {@const oldFormat = oldFormatOf(result)}
                  {@const problem = result?.kind === "error" || result?.kind === "input_missing" || result?.kind === "not_read"}
                  <tr>
                    <td class="date">{formatShortDay(row.date)}</td>
                    <td class="result" class:problem>
                      {#if unfolds(result)}
                        <FoldButton
                          label={resultLine(result)}
                          open={unfolded.includes(row.date)}
                          danger={problem}
                          onToggle={() => toggle(row.date)}
                        />
                      {:else}
                        <span class:muted={result?.kind !== "read" && !problem}
                          >{left?.date === row.date && result?.kind === "changed"
                            ? words.changed(result.files)
                            : resultLine(result)}</span
                        >
                      {/if}
                    </td>
                    <td class="action">
                      <!-- Kept while its date is read, so the row keeps its height. -->
                      <button disabled={shown.busy()} title={waits} onclick={() => shown.checkDay(row.date)}
                        >{words.check}</button
                      >
                      {#if unknown.length > 0 && !access.readOnly}
                        <button disabled={shown.busy()} title={waits} onclick={() => shown.name(row.date)}
                          >{words.name}</button
                        >
                      {/if}
                      {#if toFix(result) && !access.readOnly}
                        <button disabled={shown.busy()} title={waits} onclick={() => shown.fix([row.date])}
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
                    {#each unknown as mark (mark.key)}
                      <tr class="difference">
                        <td></td>
                        <td colspan="2">{words.unknown(mark.orders)}</td>
                      </tr>
                    {/each}
                    {#each pages as page, at (at)}
                      <tr class="difference">
                        <td></td>
                        <td colspan="2">{words.page(page)}</td>
                      </tr>
                    {/each}
                    {#each problems as problem, at (at)}
                      <tr class="difference">
                        <td></td>
                        <td colspan="2"
                          >{words.problem(problem.order_id, problem.kind, problem.field, problem.value)}</td
                        >
                      </tr>
                    {/each}
                    {#if oldFormat !== null}
                      <tr class="difference">
                        <td></td>
                        <td colspan="2">{words.oldFormat(oldFormat)}</td>
                      </tr>
                    {/if}
                  {/if}
                {/each}
              {/if}
            </tbody>
          {/each}
        </table>
        {#if dates.length > 0 && !access.readOnly}
          <div class="foot">
            <span class="grow">{words.foot(dates.length)}</span>
            <button class="primary" disabled={shown.busy()} title={waits} onclick={() => shown.fix(dates)}
              >{words.fixAll}</button
            >
          </div>
        {/if}
      </div>
    </section>
  </div>
  {#if shown.naming}
    <LogoPrompt
      logo={asked(shown.naming.asking)}
      profiles={shown.profiles}
      taken={shown.codes}
      onAnswer={(answer) => shown.answer(answer)}
      onNewCourier={shown.newCourier}
      endLabel={texts.logo.skipAll}
      onEnd={() => shown.answer(null)}
    />
  {/if}
{/if}

<style>
  .left {
    padding: 0.6rem 0.85rem;
    border: 1px solid var(--warn-border);
    border-radius: var(--radius);
    background: var(--warn-bg);
  }

  /* Packing cannot repair it: the one case to be alarmed at. */
  .left.danger {
    border-color: var(--danger-border);
    background: var(--danger-bg);
    color: var(--danger);
  }

  .left p {
    margin: 0 0 0.35rem;
  }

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

  /* As tall with a button as without, so both sections line up. */
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 2.6rem;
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

  /* Wide enough for the longest date, so the column stays put while results come and go. */
  th:first-child,
  td.date {
    min-width: 9.5rem;
  }

  /* The result takes the free width, so the button stands at the right; a long reason wraps. */
  td.result {
    width: 100%;
    white-space: normal;
  }

  td.action {
    text-align: right;
  }

  td.action button + button {
    margin-left: 0.5rem;
  }

  tr.difference td {
    border-top: none;
    padding-top: 0.1rem;
    padding-bottom: 0.1rem;
    color: var(--text-muted);
    font-size: 0.9rem;
    white-space: normal;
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
