<script lang="ts">
  // The Check data page (ui/check-data.md): the sort rules and every date by month with what
  // **Check** found. A date whose orders differ from their labels, or with a batch of no label
  // order, unfolds them and has **Fix**, as the sort rules with no label order do; the foot sums
  // them with **Fix all**. A month with a date to look at, or a date fixed, opens. The state is
  // `checkDataPage.svelte.ts`.
  import { onMount } from "svelte";
  import type { Shell } from "./shell.svelte";
  import {
    CheckDataPage,
    asked,
    differencesOf,
    namedOf,
    pagesOf,
    noOrderOf,
    oldFormatOf,
    problemsOf,
    resultLine,
    toFix,
    unfolds,
    unknownOf,
  } from "./checkDataPage.svelte";
  import LogoPrompt from "./LogoPrompt.svelte";
  import { describe, legacyOrder } from "./labelOrder";
  import { Folds } from "./folds.svelte";
  import { months } from "./panel";
  import { access } from "./readOnly.svelte";
  import { texts } from "../texts";
  import { formatMonth, formatShortDay } from "../dates";
  import ProgressLine from "./ProgressLine.svelte";
  import FoldButton from "./FoldButton.svelte";

  let { shell }: { shell: Shell } = $props();

  const words = texts.check;
  // The order **Fix** writes in, in words.
  const legacy = describe(legacyOrder());
  // The key of the sort rules' row among the dates unfolded.
  // Made as the page opens; closing it stops a check, ending the date being read.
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

  // A date to look at: something to fix, the check could not read it, it was just fixed, or a logo of
  // it was named since it was checked.
  const notable = (date: string) => {
    const kind = page?.results[date]?.kind;
    if (kind === "error" || kind === "input_missing" || kind === "not_read" || page?.fixed.includes(date)) return true;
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
  {@const rules = shown.rules ?? []}
  <div class="check">
    {#if shown.rules !== null}
      <section>
        <div class="head">
          <h3>{words.rulesHead}</h3>
          {#if rules.length > 0 && !access.readOnly}
            <button disabled={shown.busy()} onclick={() => shown.fix([], true)}>{words.fix}</button>
          {/if}
        </div>
        <p class="hint">{rules.length > 0 ? words.rulesWithout(rules.length) : words.rulesFine}</p>
        {#if rules.length > 0}
          <div class="group">
            <table>
              <thead>
                <tr>
                  <th>{words.ruleHead}</th>
                  <th>{words.orderHead}</th>
                </tr>
              </thead>
              <tbody>
                {#each rules as rule (rule)}
                  <tr>
                    <td class="date">{rule}</td>
                    <td class="result wrap">{words.ruleOrder(legacy)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </section>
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
                  {@const noOrder = noOrderOf(result)}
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
                        <span class:muted={result?.kind !== "read" && !problem}>{resultLine(result)}</span>
                      {/if}
                    </td>
                    <td class="action">
                      <!-- Kept while its date is read, so the row keeps its height. -->
                      <button disabled={shown.busy()} onclick={() => shown.checkDay(row.date)}
                        >{words.check}</button
                      >
                      {#if unknown.length > 0 && !access.readOnly}
                        <button disabled={shown.busy()} onclick={() => shown.name(row.date)}>{words.name}</button>
                      {/if}
                      {#if toFix(result) && !access.readOnly}
                        <button disabled={shown.busy()} onclick={() => shown.fix([row.date])}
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
                    {#each noOrder as batch (batch)}
                      <tr class="difference">
                        <td></td>
                        <td colspan="2">{words.noOrder(words.batch(batch), legacy)}</td>
                      </tr>
                    {/each}
                  {/if}
                {/each}
              {/if}
            </tbody>
          {/each}
        </table>
        {#if dates.length + rules.length > 0 && !access.readOnly}
          <div class="foot">
            <span class="grow">{words.foot(dates.length, rules.length)}</span>
            <button class="primary" disabled={shown.busy()} onclick={() => shown.fix(dates, true)}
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
