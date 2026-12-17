<script lang="ts">
  // The Day screen: what has been saved on the date. Batches come from the date's files, each
  // with its warnings and each group PDF with its *Sent* mark and **Printed** tick (notes), then the
  // date's reprints; *New batch* starts the batch flow; *Day summary* and a batch's *Summary* open the
  // Summary screen. *Check* looks for the date's orders on the 7 dates before and lists them under the
  // bar, folded, until the date or its orders change; nothing is kept. The date's input PDFs missing
  // or changed are folded into one line too.
  import { texts } from "../texts";
  import { formatShortDay } from "../dates";
  import type {
    BatchView,
    DayOverview,
    FilesChoice,
    GroupPdfView,
    LeftOutView,
  } from "./api/day";
  import type { SentMark } from "./dayOutputs.svelte";
  import { checkDayBefore } from "./api/day";
  import type { EarlierView } from "./api/batch";
  import ReadSaved from "./ReadSaved.svelte";
  import FoldedList from "./FoldedList.svelte";
  import GroupPdfRow from "./GroupPdfRow.svelte";
  import ReprintsCard from "./ReprintsCard.svelte";
  import DayTitle from "./DayTitle.svelte";
  import { access } from "./readOnly.svelte";
  import { startTexts } from "../startTexts";
  import DateFilesCard from "./DateFilesCard.svelte";
  import ProgressLine from "./ProgressLine.svelte";

  let {
    day,
    today,
    overview,
    dataFolder,
    saved,
    reading,
    onOpenOutput,
    onPrint,
    onOpenFolder,
    onUnsend,
    onSetPrinted,
    onNewBatch,
    onSummary,
    onAmend,
    onRevert,
    onFiles,
    onReadAgain,
  }: {
    // The open date, the screen's title, and today, which it is marked as.
    day: string;
    today: string;
    overview: DayOverview | null;
    // The data folder, for the note about data of an older version.
    dataFolder: string | null;
    saved: string | null;
    // *Amend*'s read of the batch's own files (`read-progress`): its page progress is shown until
    // the Plan screen opens; `null` when nothing reads.
    reading: { page: number; pages: number } | null;
    // *Open* a group PDF, summary PDF or reprint of the date in the app's viewer, by its file name:
    // one that is not there any more is written again first.
    onOpenOutput: (file: string) => void;
    // **Print** an output of the date, by its file name; a group PDF names the group it marks
    // *Sent*.
    onPrint: (file: string, mark: SentMark | null) => void;
    onOpenFolder: (path: string) => void;
    // The *Sent* mark's ✕.
    onUnsend: (batch: BatchView, pdf: GroupPdfView) => void;
    // The **Printed** tick of one group PDF: the owner ticks it to note that the file has been
    // printed; it is written to `day.toml` the moment it is clicked.
    onSetPrinted: (batch: BatchView, pdf: GroupPdfView, printed: boolean) => void;
    onNewBatch: () => void;
    // The Summary screen of a batch, or of the date when `null`.
    onSummary: (batch: number | null) => void;
    onAmend: (batch: BatchView) => void;
    onRevert: (batch: BatchView) => void;
    // The owner's answer to a file of the date changed outside the program.
    onFiles: (choice: FilesChoice) => void;
    onReadAgain: () => void;
  } = $props();

  // The batch numbers whose *Warnings ▸*, *Saved with `<n>` errors ▸* and *Left out ▸* are
  // expanded.
  let openWarnings = $state<number[]>([]);
  let openErrors = $state<number[]>([]);
  let openLeftOut = $state<number[]>([]);

  // *Check*'s result for the date and orders it was pressed on: shown only while they are the same.
  const checkKey = $derived(overview ? `${day} ${overview.totals.batches} ${overview.totals.orders}` : null);
  let checked = $state<{ key: string | null; found: EarlierView[] | null; error: string | null } | null>(null);
  let checking = $state(false);
  const shownCheck = $derived(checked !== null && checked.key === checkKey ? checked : null);

  async function check() {
    const key = checkKey;
    checking = true;
    try {
      checked = { key, found: await checkDayBefore(day), error: null };
    } catch (e) {
      checked = { key, found: null, error: String(e) };
    }
    checking = false;
  }

  const toggled = (list: number[], batch: number) =>
    list.includes(batch) ? list.filter((item) => item !== batch) : [...list, batch];

  function leftOutLine(copy: LeftOutView): string {
    const where = texts.day.pages(copy.input, copy.page_start, copy.page_end);
    if (copy.reason === "repeat") return texts.day.leftOutRepeat(copy.order_id, where, copy.kept_input, copy.kept_page);
    if (copy.reason === "repeat_none_kept") return texts.day.leftOutNone(copy.order_id, where);
    return texts.day.leftOutSaved(copy.order_id, where, copy.batch);
  }
</script>

<main>
  <div class="bar">
    <DayTitle {day} {today} />
    <span class="stats">
      {#if overview}
        {@const { batches, orders, pdfs } = overview.totals}
        {#each texts.day.stats(batches, orders, pdfs, overview.reprints.length) as stat (stat.word)}
          <span class="stat"><b>{stat.n}</b> {stat.word}</span>
        {/each}
      {/if}
    </span>
    <button
      disabled={!overview || overview.totals.orders === 0 || checking}
      title={texts.repeats.dayCheckTitle}
      onclick={check}>{texts.repeats.check}</button
    >
    <button disabled={!overview || overview.batches.length === 0} onclick={() => onSummary(null)}
      >{texts.day.daySummary}</button
    >
    {#if !access.dateLocked}
      <!-- On a date that is not today the button is muted, and the shell asks before the batch. -->
      {#if !access.archived}
        <button
          class={day === today ? "primary" : "muted"}
          title={day === today ? undefined : texts.day.newBatchNotToday(formatShortDay(day))}
          onclick={onNewBatch}>{texts.day.newBatch}</button
        >
      {/if}
    {/if}
  </div>

  {#if access.archived}
    <p class="muted">{texts.archive.dayLine}</p>
  {/if}

  {#if access.readOnly}
    <p class="read-only">{startTexts.dayLine}</p>
  {/if}

  {#if saved}
    <p class="saved">{saved}</p>
  {/if}

  {#if checking}
    <p class="muted">{texts.repeats.checking}</p>
  {:else if shownCheck}
    <ReadSaved earlier={shownCheck.found} error={shownCheck.error} onCheck={check} />
  {/if}

  {#if overview}
    <DateFilesCard note={overview.files} onAnswer={onFiles} {onReadAgain} />
    {#if overview.damage}
      <p>{overview.damage}</p>
    {/if}
    {#if overview.input_problems.length > 0}
      <FoldedList label={texts.day.inputProblems(overview.input_problems.length)} lines={overview.input_problems} />
    {/if}
    {#each overview.older as older (older.version)}
      <p class="muted">
        {texts.day.older(older.version, older.names)}
        {#if dataFolder}
          <button onclick={() => onOpenFolder(dataFolder)}>{texts.day.openFolder}</button>
        {/if}
      </p>
    {/each}
  {/if}

  {#if reading}
    <div class="reading">
      <ProgressLine text={texts.day.amendReading(reading.page, reading.pages)} done={reading.page} all={reading.pages} />
    </div>
  {/if}

  {#if !overview}
    <p class="muted">{texts.day.loading}</p>
  {:else if overview.batches.length === 0}
    <p class="muted">{texts.day.nothing}</p>
  {:else}
    {#each overview.batches as batch, i (batch.batch)}
      <section class="batch">
        <div class="batch-head">
          <span class="head-text">
            <span class="batch-name">{texts.day.batch(batch.batch)}</span>
            <span class="facts"
              >{texts.day.batchFacts(batch.time, batch.files, batch.orders)} · {texts.day.batchAccounts(
                batch.accounts.length,
              )}</span
            >
          </span>
          {#if i === 0 && !access.dateLocked && !access.archived}
            <span class="grow"></span>
            <button onclick={() => onAmend(batch)}>{texts.day.amend}</button>
            <button onclick={() => onRevert(batch)}>{texts.day.revert}</button>
          {/if}
        </div>
        {#each batch.pdfs as pdf (pdf.group)}
          <GroupPdfRow
            {batch}
            {pdf}
            {onPrint}
            {onOpenOutput}
            {onUnsend}
            {onSetPrinted}
          />
        {/each}
        <div class="batch-foot">
          <span class="packing">
            <button onclick={() => onSummary(batch.batch)}>{texts.day.summary}</button>
          </span>
          {#if batch.left_out.length + batch.left_out_pages.length > 0}
            <button class="link" onclick={() => (openLeftOut = toggled(openLeftOut, batch.batch))}>
              {texts.day.leftOut(batch.left_out.length + batch.left_out_pages.length)}
            </button>
          {/if}
          {#if batch.errors.length > 0}
            <button
              class="link errors"
              onclick={() => (openErrors = toggled(openErrors, batch.batch))}
            >
              {texts.day.savedWithErrors(batch.errors.length)}
            </button>
          {/if}
          {#if batch.warnings.length === 0}
            <span class="muted">{texts.day.warningsNone}</span>
          {:else}
            <button class="link" onclick={() => (openWarnings = toggled(openWarnings, batch.batch))}>
              {texts.day.warnings(batch.warnings.length)}
            </button>
          {/if}
          <span class="grow"></span>
          <button onclick={() => onOpenFolder(batch.folder)}
            >{texts.day.openFolder}</button
          >
        </div>
        {#if openErrors.includes(batch.batch)}
          <ul class="warnings errors">
            {#each batch.errors as error}
              <li>{error}</li>
            {/each}
          </ul>
        {/if}
        {#if openWarnings.includes(batch.batch)}
          <ul class="warnings">
            {#each batch.warnings as warning}
              <li>{warning}</li>
            {/each}
          </ul>
        {/if}
        {#if openLeftOut.includes(batch.batch)}
          <ul class="warnings">
            {#each batch.left_out as copy}
              <li>{leftOutLine(copy)}</li>
            {/each}
            {#each batch.left_out_pages as pages}
              <li>{texts.day.leftOutPages(texts.day.pages(pages.input, pages.page_start, pages.page_end), pages.reason)}</li>
            {/each}
          </ul>
        {/if}
      </section>
    {/each}
  {/if}

  {#if overview && overview.reprints.length > 0}
    {#key overview.day}
      <ReprintsCard
        day={overview.day}
        reprints={overview.reprints}
        onOpen={onOpenOutput}
        onPrint={(file) => onPrint(file, null)}
      />
    {/key}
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
    margin-bottom: 0.9rem;
  }

  /* The day's counts as pills beside the title, each number in bold. */
  .stats {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: 0.4rem;
  }

  .stat {
    padding: 0.1rem 0.65rem;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: var(--surface);
    color: var(--text-muted);
    font-size: 0.9rem;
    white-space: nowrap;
  }

  .stat b {
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  .muted {
    color: var(--text-muted);
  }

  .read-only {
    margin: 0 0 0.75rem;
    padding: 0.4rem 0.75rem;
    border: 1px solid var(--danger-border);
    border-radius: var(--radius);
    background: var(--danger-bg);
    color: var(--danger);
  }

  .saved {
    margin: 0 0 0.75rem;
    padding: 0.4rem 0.75rem;
    border: 1px solid var(--ok-border);
    border-radius: var(--radius);
    background: var(--ok-bg);
    color: var(--ok);
  }

  /* *Amend*'s read of the batch's own files, shown with a progress bar
     until the Plan screen opens. */
  .reading {
    margin: 0 0 0.75rem;
  }

  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--link);
    cursor: pointer;
  }

  .warnings {
    margin: 0;
    padding: 0.4rem 0.75rem 0.6rem 2rem;
    color: var(--text-muted);
    font-size: 0.9rem;
  }

  /* The check before saving's errors, kept apart from the warnings. */
  .link.errors,
  .warnings.errors {
    color: var(--danger);
  }

  .batch {
    margin-bottom: 0.9rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  /* The card's head, rounded at the top. */
  .batch-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 0.75rem;
    border-bottom: 1px solid var(--border-soft);
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
    background: var(--surface-2);
  }

  .head-text {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.25rem 0.75rem;
  }

  .batch-name {
    font-size: 1.05rem;
    font-weight: 700;
  }

  .facts {
    color: var(--text-muted);
  }

  .batch-head .grow {
    flex: 1;
  }

  .batch-foot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 1rem;
    padding: 0.5rem 0.75rem;
  }

  .packing {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }

  .grow {
    flex: 1;
  }
</style>
