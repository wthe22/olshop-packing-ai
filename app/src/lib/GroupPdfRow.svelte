<script lang="ts">
  // One group PDF of a batch card: its code, name and counts, the *Sent* mark, the **Printed** tick and
  // its buttons; **▸** lists its order contents in printing order under the row, as the Sort screen does,
  // on the row's own columns. The orders stand after the contents, so the list under them has more room.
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
  <div class="block">
    <div class="row">
      <span class="code">{batch.batch}-{pdf.group}</span>
      <span class="name">{pdf.name}</span>
      <Count n={pdf.contents} word={texts.day.contentWord(pdf.contents)} />
      <Count n={pdf.orders} word={texts.day.orderWord(pdf.orders)} strong />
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
      <div class="rest">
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
            >{texts.search.pages(one.first_page, one.last_page)}</button
          >
        {:else}
          <span>{texts.search.pages(one.first_page, one.last_page)}</span>
        {/if}
        <span class="notes">{one.notes}</span>
      </div>
    {/each}
    {#if open}
      <div class="opened"><div class="contents"><ContentRuns runs={pdf.runs} /></div></div>
    {/if}
  </div>
</div>

<style>
  .pdf {
    container-type: inline-size;
  }

  /* The row and the contents under it share the columns, so the contents end where the row's orders do. */
  .block {
    --code-width: 4.7rem;

    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto auto auto;
    column-gap: 0.75rem;
  }

  .row,
  .opened {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    padding: 0.35rem 0.75rem;
    border-bottom: 1px solid var(--border-soft);
  }

  .rest {
    display: flex;
    align-items: center;
    gap: 0.75rem;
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
    grid-template-columns: var(--code-width) 11.5rem 7rem minmax(0, 1fr);
    gap: 0.75rem;
    align-items: baseline;
    padding: 0.1rem 0.75rem 0.45rem;
    border-bottom: 1px solid var(--border-soft);
  }

  /* The row, its reminders and its contents are one block: the line stands under the last of them. */
  .row:has(+ :is(.reminder, .opened)),
  .reminder:has(+ :is(.reminder, .opened)) {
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

  /* The order contents: the quantities under the code, the items' names under the group's, up to where the
     row's number of orders ends, its word left out. */
  .opened {
    padding-block: 0 0.35rem;
  }

  /* A content's own line, so the reminder does not read as the first of them. */
  .reminder + .opened::before {
    grid-column: 1 / -1;
    border-top: 1px solid var(--border-soft);
    content: "";
  }

  .contents {
    --item-quantity: var(--code-width);
    --item-name: minmax(0, 1fr);
    --item-variation: min(12rem, 28%);

    /* The lines go on under the row's buttons. */
    --rule-width: calc(100cqi - 1.5rem);

    grid-column: 1 / 5;
    padding-right: 9ch;
  }

  @container (max-width: 60rem) {
    .block {
      --code-width: 4.15rem;
    }

    /* *Sent* stands before the counts here, so the contents have its room. */
    .code,
    .name,
    .sent {
      order: -1;
    }

    .contents {
      grid-column: 1 / 6;
    }
  }

  .printed input:checked {
    border-color: var(--ok-solid);
    background-color: var(--ok-solid);
  }
</style>
