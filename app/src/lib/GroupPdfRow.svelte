<script lang="ts">
  // One group PDF of a batch card: its code, name and counts, the *Sent* mark, the **Printed** tick
  // and its buttons; **▸** lists its order contents in printing order under the row, as the Sort screen
  // does: from the names' edge, their orders under the row's own, but over the whole card in a small window.
  // Right under the row, a line for each reminder of its orders: the Order ID, its page, which opens the
  // PDF there, and the notes.
  import { texts } from "../texts";
  import type { BatchView, GroupPdfView } from "./api/day";
  import type { SentMark } from "./dayOutputs.svelte";
  import Icon from "./Icon.svelte";
  import ContentRuns from "./ContentRuns.svelte";
  import Count from "./Count.svelte";
  import OutputButtons from "./OutputButtons.svelte";
  import { access } from "./readOnly.svelte";

  let {
    batch,
    pdf,
    onPrint,
    onOpenOutput,
    onUnsend,
    onSetPrinted,
  }: {
    batch: BatchView;
    pdf: GroupPdfView;
    onPrint: (file: string, mark: SentMark) => void;
    // At a page: a reminder's.
    onOpenOutput: (file: string, page?: number) => void;
    // The *Sent* mark's ✕.
    onUnsend: (batch: BatchView, pdf: GroupPdfView) => void;
    // The **Printed** tick: written to `day.toml` the moment it is clicked.
    onSetPrinted: (batch: BatchView, pdf: GroupPdfView, printed: boolean) => void;
  } = $props();

  let open = $state(false);
  // The PDF opens, or is made again first, as the row's *Open*.
  const opens = $derived(pdf.problem === null || pdf.problem === "gone");
</script>

<div class="pdf">
  <div class="row">
    <div class="lead">
      <span class="code">{batch.batch}-{pdf.group}</span>
      <span class="name">{pdf.name}</span>
      <Count n={pdf.orders} word={texts.day.orderWord(pdf.orders)} />
    </div>
    <div class="rest">
      <Count n={pdf.contents} word={texts.day.contentWord(pdf.contents)} />
      <span class="sent">
        {#if pdf.sent && !pdf.printed}
          {texts.day.sent(pdf.sent)}
        {/if}
        {#if pdf.sent && !pdf.printed && !access.dateLocked}
          <button
            class="icon"
            title={texts.day.unsend(pdf.file)}
            aria-label={texts.day.unsend(pdf.file)}
            onclick={() => onUnsend(batch, pdf)}><Icon name="close" size={16} /></button
          >
        {/if}
      </span>
      <label class="printed">
        <input
          type="checkbox"
          checked={pdf.printed}
          disabled={access.dateLocked}
          aria-label={texts.day.printedLabel(pdf.file)}
          title={texts.day.printedLabel(pdf.file)}
          onchange={(event) => onSetPrinted(batch, pdf, event.currentTarget.checked)}
        />
      </label>
      <OutputButtons
        file={pdf.file}
        problem={pdf.problem}
        mark={{ batch: batch.batch, group: pdf.group }}
        printable={true}
        {onPrint}
        {onOpenOutput}
      />
      <button
        class="icon expand"
        class:open
        title={texts.plan.expand}
        aria-label={texts.plan.expand}
        aria-expanded={open}
        onclick={() => (open = !open)}><Icon name="chevron" size={16} /></button
      >
    </div>
  </div>
  {#each pdf.reminders as one (one.order_id)}
    <div class="reminder">
      <span class="bell"><Icon name="bell" size={15} /></span>
      <span class="id">{one.order_id}</span>
      {#if opens}
        <button class="link" title={texts.search.openFile(pdf.file)} onclick={() => onOpenOutput(pdf.file, one.first_page)}
          >{texts.reminders.pages(one.first_page, one.last_page)}</button
        >
      {:else}
        <span>{texts.reminders.pages(one.first_page, one.last_page)}</span>
      {/if}
      <span class="notes">{one.notes}</span>
    </div>
  {/each}
  {#if open}
    <div class="opened"><div class="contents"><ContentRuns runs={pdf.runs} /></div></div>
  {/if}
</div>

<style>
  /* The row and the contents under it share two columns, so the contents end where the row's orders do. */
  .pdf {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    column-gap: 0.75rem;
    container-type: inline-size;
  }

  .row,
  .opened {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    padding: 0.35rem 0.75rem;
    border-bottom: 1px solid var(--border-soft);
  }

  .lead,
  .rest {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    min-width: 0;
  }

  .row,
  .reminder,
  .opened {
    --code-width: 4.7rem;
  }

  .row {
    /* The row's *Open* button and the **Printed** tick share this height, so the tick is as large
       as the button beside it. The value is the button's own box: its text line,
       its padding and its border. */
    --control-height: calc(1.45rem + 0.7rem + 2px);
  }

  /* A reminder: its bell at the end of the code's column, its Order ID from the names' edge. */
  .reminder {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: var(--code-width) 11.5rem 5rem minmax(0, 1fr);
    gap: 0.75rem;
    align-items: baseline;
    padding: 0.1rem 0.75rem 0.45rem;
    border-bottom: 1px solid var(--border-soft);
  }

  /* The row and its reminders are one block: the line stands under the last of them. */
  .row:has(+ .reminder),
  .reminder:has(+ .reminder) {
    border-bottom: none;
  }

  /* As high as the first line of the words beside it. */
  .bell {
    display: flex;
    align-items: center;
    align-self: start;
    justify-content: flex-end;
    height: 1.45rem;
    color: var(--warn);
  }

  .id {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .reminder .link {
    justify-self: start;
    white-space: nowrap;
  }

  .notes {
    overflow-wrap: anywhere;
  }

  .row :global(button),
  .printed input {
    height: var(--control-height);
  }

  /* The batch and group code (`2-SN`) on one line, in room for `10-SHN`, so the names start at one x; a
     small window keeps room for `9-SHN` only, so a name does not break. */
  .code {
    min-width: var(--code-width);
    padding: 0.05rem 0.5rem;
    border-radius: var(--radius);
    background: var(--chip);
    color: var(--chip-text);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-align: center;
    white-space: nowrap;
  }

  .name {
    flex: 1;
    font-weight: 600;
  }

  /* The **Printed** tick beside *Open*: a note only. It carries no word — the tick
     alone says the saved PDF is printed — and it is as large as the button beside it. */
  .printed {
    display: flex;
    align-items: center;
  }

  /* *Sent 09:14* and its ✕ before the tick: the preview opened, the labels not yet ticked. Every
     group row keeps its room, so the counts of a card stay under each other. */
  .sent {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    min-width: 6.5rem;
    gap: 0.2rem;
    color: var(--text-muted);
    font-size: 0.9rem;
    font-variant-numeric: tabular-nums;
  }

  .printed input {
    width: var(--control-height);
    border-radius: var(--radius);
  }

  /* As on Search: down while closed, up while open. */
  button.expand :global(svg) {
    transform: rotate(90deg);
    transition: transform 0.1s;
  }

  button.expand.open :global(svg) {
    transform: rotate(-90deg);
  }

  /* The order contents: from the names' edge to where the row's number of orders ends, its word left out. */
  .opened {
    padding-block: 0.2rem 0.35rem;
    background: var(--surface-2);
  }

  .contents {
    padding: 0 9ch 0 calc(var(--code-width) + 0.75rem);
  }

  @container (max-width: 60rem) {
    .row,
    .reminder,
    .opened {
      --code-width: 4.15rem;
    }

    .contents {
      grid-column: 1 / -1;
      padding-right: 0;
    }
  }

  .printed input:checked {
    border-color: var(--ok-solid);
    background-color: var(--ok-solid);
  }
</style>
