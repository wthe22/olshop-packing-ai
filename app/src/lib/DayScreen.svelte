<script lang="ts">
  // The Day screen: what has been saved on the date. Batches come from the date's files, each
  // with its warnings and each group PDF with its *Sent* mark and **Printed** tick (notes); *New
  // batch* starts the batch flow; *Day summary* and a batch's *Summary* open the Summary screen, and
  // **Reprint** the pages of a group PDF that did not print properly. Under the cards, *Check* looks for
  // the date's orders on the 7 dates before and lists them there, folded, until the date or its orders
  // change; nothing is kept. A past date opens **Read only**: its switch is the last thing of the page,
  // so a long date is scrolled to reach it.
  import { texts } from "../texts";
  import { formatShortDay } from "../dates";
  import type { BatchView, DayOverview, FilesChoice, GroupPdfView } from "./api/day";
  import type { SentMark } from "./dayOutputs.svelte";
  import { checkDayBefore } from "./api/day";
  import type { EarlierView } from "./api/batch";
  import ReadSaved from "./ReadSaved.svelte";
  import DayBatchFoot from "./DayBatchFoot.svelte";
  import GroupPdfRow from "./GroupPdfRow.svelte";
  import DayTitle from "./DayTitle.svelte";
  import { access } from "./readOnly.svelte";
  import { startTexts } from "../startTexts";
  import DateFilesCard from "./DateFilesCard.svelte";
  import Icon from "./Icon.svelte";
  import ProgressLine from "./ProgressLine.svelte";
  import { printable } from "./reprint.svelte";
  import Switch from "./Switch.svelte";

  let {
    day,
    today,
    overview,
    failed,
    dataFolder,
    saved,
    amending,
    reading,
    onOpenOutput,
    onPrint,
    onOpenFolder,
    onUnsend,
    onSetPrinted,
    onNewBatch,
    onSummary,
    onReprint,
    onAmend,
    onRevert,
    onFiles,
  }: {
    // The open date, the screen's title, and today, which it is marked as.
    day: string;
    today: string;
    // `null` while the date is read, and when it does not open: the error line then says why.
    overview: DayOverview | null;
    failed: boolean;
    // The data folder, for the note about data of an older version.
    dataFolder: string | null;
    saved: string | null;
    // *Amend* reads the batch's own files: no other batch starts and none is reverted meanwhile.
    amending: boolean;
    // That read's progress (`read-progress`): its page progress is shown until
    // the Plan screen opens; `null` when nothing reads.
    reading: { page: number; pages: number } | null;
    // *Open* a group PDF of the date in the app's viewer, by its file name: one that is not there
    // any more is written again first; at the page of a reminder's order, or its first.
    onOpenOutput: (file: string, page?: number) => void;
    // **Print** a group PDF of the date, by its file name, and the group it marks *Sent*.
    onPrint: (file: string, mark: SentMark) => void;
    onOpenFolder: (path: string) => void;
    // The *Sent* mark's ✕.
    onUnsend: (batch: BatchView, pdf: GroupPdfView) => void;
    // The **Printed** tick of one group PDF: the owner ticks it to note that the file has been
    // printed; it is written to `day.toml` the moment it is clicked.
    onSetPrinted: (batch: BatchView, pdf: GroupPdfView, printed: boolean) => Promise<void> | void;
    onNewBatch: () => void;
    // The Summary screen of a batch, or of the date when `null`.
    onSummary: (batch: number | null) => void;
    // The Reprint screen of the date's group PDFs.
    onReprint: () => void;
    onAmend: (batch: BatchView) => void;
    onRevert: (batch: BatchView) => void;
    // The owner's answer to a file of the date changed outside the program.
    onFiles: (choice: FilesChoice) => void;
  } = $props();

  // *Check*'s result for the date and orders it was pressed on: shown only while they are the same.
  const checkKey = $derived(overview ? `${day} ${overview.totals.batches} ${overview.totals.orders}` : null);
  let checked = $state<{ key: string | null; found: EarlierView[] | null; error: string | null } | null>(null);
  let checking = $state(false);
  const shownCheck = $derived(checked !== null && checked.key === checkKey ? checked : null);

  const locked = $derived(access.pastLocked(day, today));
  // The switch stands where it changes something: not on a date that is read only for another reason.
  const switchable = $derived(day < today && !access.dateLocked && overview !== null);

  const canReprint = $derived(overview?.batches.some((batch) => printable(batch, locked).length > 0) ?? false);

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
</script>

<main>
<div class="page">
  <div class="day-top">
    <div class="bar">
      <DayTitle {day} {today} />
      <span class="stats">
        {#if overview}
          {@const { batches, orders } = overview.totals}
          {#each texts.day.stats(batches, orders) as stat (stat.word)}
            <span class="stat"><b>{stat.n}</b> {stat.word}</span>
          {/each}
        {/if}
      </span>
      <button disabled={!overview || overview.batches.length === 0} onclick={() => onSummary(null)}
        >{texts.day.daySummary}</button
      >
      {#if !access.dateLocked}
        {#if !access.archived}
          <button
            disabled={!canReprint}
            title={canReprint ? undefined : texts.reprint.nonePrintable}
            onclick={onReprint}>{texts.reprint.open}</button
          >
          <!-- On a date ahead of today the button is muted, and the shell asks before the batch. -->
          <button
            class={day === today ? "primary" : day > today ? "muted" : ""}
            disabled={locked || amending || !overview}
            title={locked
              ? texts.day.lockedTitle
              : day > today
                ? texts.day.newBatchNotToday(formatShortDay(day))
                : undefined}
            onclick={onNewBatch}>{texts.day.newBatch}</button
          >
        {/if}
      {/if}
    </div>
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

  {#if overview}
    <DateFilesCard note={overview.files} onAnswer={onFiles} />
    {#if overview.damage}
      <p class="line"><Icon name="warning" />{overview.damage}</p>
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
    {#if !failed}<p class="muted">{texts.day.loading}</p>{/if}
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
            <button disabled={locked || amending} title={locked ? texts.day.lockedTitle : undefined} onclick={() => onAmend(batch)}
              >{texts.day.amend}</button
            >
            <button disabled={locked || amending} title={locked ? texts.day.lockedTitle : undefined} onclick={() => onRevert(batch)}
              >{texts.day.revert}</button
            >
          {/if}
        </div>
        {#each batch.pdfs as pdf (pdf.group)}
          <GroupPdfRow
            {batch}
            {pdf}
            {locked}
            {onPrint}
            {onOpenOutput}
            {onUnsend}
            {onSetPrinted}
          />
        {/each}
        <DayBatchFoot {batch} onSummary={() => onSummary(batch.batch)} onOpenFolder={() => onOpenFolder(batch.folder)} />
      </section>
    {/each}
  {/if}

  {#if overview && overview.totals.orders > 0}
    <ReadSaved earlier={shownCheck?.found ?? null} error={shownCheck?.error ?? null} {checking} onCheck={check} />
  {/if}
</div>

  {#if switchable}
    <label class="mode" class:off={!locked}>
      <Switch on={locked} neutral label={texts.day.readOnly} onToggle={() => (access.edited = locked ? day : null)} />
      {#if !locked}<Icon name="warning" />{/if}
      <span>{locked ? texts.day.readOnly : texts.day.editMode}</span>
    </label>
  {/if}
</main>

<style>
  /* The page fills the screen's height, so the switch of a short past date stands at its foot, and that
     of a long one after everything else. */
  main {
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    min-height: 100%;
    padding: 1rem;
  }

  .page {
    flex: 1 0 auto;
  }

  .mode {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-top: var(--gap-group);
    padding-top: var(--gap);
    border-top: 1px solid var(--border);
    font-weight: 600;
  }

  .mode.off {
    color: var(--warn);
  }

  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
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

  /* A small window has no room for the pills' edges beside the buttons. */
  @media (max-width: 66rem) {
    .stats {
      gap: 0.75rem;
    }

    .stat {
      padding: 0;
      border: none;
      background: none;
    }
  }

  .stat b {
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  /* The lines over the cards, a group's gap apart. */
  p.muted,
  .line {
    margin: 0 0 var(--gap);
  }

  /* A file of the date that cannot be read. */
  .line {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    color: var(--danger);
  }

  .muted {
    color: var(--text-muted);
  }

  .read-only {
    margin: 0 0 var(--gap);
    padding: 0.4rem 0.75rem;
    border: 1px solid var(--danger-border);
    border-radius: var(--radius);
    background: var(--danger-bg);
    color: var(--danger);
  }

  .saved {
    margin: 0 0 var(--gap);
    padding: 0.4rem 0.75rem;
    border: 1px solid var(--ok-border);
    border-radius: var(--radius);
    background: var(--ok-bg);
    color: var(--ok);
  }

  /* *Amend*'s read of the batch's own files, shown with a progress bar
     until the Plan screen opens. */
  .reading {
    margin: 0 0 var(--gap);
  }

  /* A card: a group's gap over and under it. */
  .batch {
    margin: var(--gap-group) 0;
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
</style>
