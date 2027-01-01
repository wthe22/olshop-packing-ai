<script lang="ts">
  // One group PDF of a batch card: its code, name and counts, the *Sent* mark, the **Printed** tick
  // and its buttons; **▸** lists its order contents in printing order under the row, a table of its own
  // across the card, as on the Sort screen.
  // Right under the row, a line for each reminder of its orders: the Order ID, its page, which opens the
  // PDF there, and the notes.
  import { texts } from "../texts";
  import { startTexts } from "../startTexts";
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
    locked,
    onPrint,
    onOpenOutput,
    onUnsend,
    onSetPrinted,
  }: {
    batch: BatchView;
    pdf: GroupPdfView;
    // A past date that is read only: nothing of the row is changed.
    locked: boolean;
    onPrint: (file: string, mark: SentMark) => void;
    // At a page: a reminder's.
    onOpenOutput: (file: string, page?: number) => void;
    // The *Sent* mark's ✕.
    onUnsend: (batch: BatchView, pdf: GroupPdfView) => void;
    // The **Printed** tick: written to `day.toml` the moment it is clicked.
    onSetPrinted: (batch: BatchView, pdf: GroupPdfView, printed: boolean) => Promise<void> | void;
  } = $props();

  let open = $state(false);
  // The PDF opens, or is made again first, as the row's *Open*.
  const opens = $derived(pdf.problem === null || (pdf.problem === "gone" && !locked && !access.dateLocked));
</script>

<div class="pdf">
  <div class="row">
    <div class="lead">
      <span class="code">{batch.batch}-{pdf.group}</span>
      <span class="name">{pdf.name}</span>
      <Count n={pdf.orders} word={texts.day.labelWord(pdf.orders)} strong />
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
            disabled={locked}
            title={locked ? texts.day.lockedTitle : texts.day.unsend}
            aria-label={texts.day.unsendLabel(pdf.file)}
            onclick={() => onUnsend(batch, pdf)}><Icon name="close" size={16} /></button
          >
        {/if}
      </span>
      <label class="printed">
        <input
          type="checkbox"
          checked={pdf.printed}
          disabled={access.dateLocked || locked}
          aria-label={texts.day.printedLabel(pdf.file)}
          title={access.readOnly
            ? startTexts.dayLine
            : access.date
              ? texts.day.dateReadOnly
              : locked
                ? texts.day.lockedTitle
                : pdf.printed
                  ? texts.day.unmark
                  : texts.day.mark}
          onchange={async ({ currentTarget }) => {
            await onSetPrinted(batch, pdf, currentTarget.checked);
            // As it is saved: a tick that could not be written does not stay.
            currentTarget.checked = pdf.printed;
          }}
        />
      </label>
      <span class="buttons" class:both={!access.dateLocked}>
        <OutputButtons
          file={pdf.file}
          problem={pdf.problem}
          mark={{ batch: batch.batch, group: pdf.group }}
          printable={true}
          {locked}
          {onPrint}
          {onOpenOutput}
        />
      </span>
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
        <button class="link" title={texts.findings.openAt} onclick={() => onOpenOutput(pdf.file, one.first_page)}
          >{texts.search.pages(one.first_page, one.last_page)}</button
        >
      {:else}
        <span>{texts.search.pages(one.first_page, one.last_page)}</span>
      {/if}
      <span class="notes">{one.notes}</span>
    </div>
  {/each}
  {#if open}
    <div class="opened"><ContentRuns code={pdf.group} runs={pdf.runs} /></div>
  {/if}
</div>

<style>
  .pdf {
    container-type: inline-size;
  }

  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    column-gap: 0.75rem;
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
  .reminder {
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
    min-width: 6.85rem;
    gap: 0.2rem;
    color: var(--text-muted);
    font-size: 0.9rem;
    font-variant-numeric: tabular-nums;
  }

  /* *⚠ missing* takes the room of **Print** and **Open**, so the ticks and counts stay under each other. */
  .buttons {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 0.75rem;
  }

  .buttons.both {
    min-width: 8.95rem;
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

  .opened {
    padding: 0.1rem 0.75rem 0 calc(0.75rem + var(--contents-indent));
    border-bottom: 1px solid var(--border-soft);
  }

  @container (max-width: 60rem) {
    .row,
    .reminder {
      --code-width: 4.15rem;
    }

    /* The counts no wider than *123 orders* and *123 contents*, and all of it closer, so a name such as
       *Sepatu Hitam x3+* keeps its one line. */
    .row {
      column-gap: 0.5rem;
    }

    .lead,
    .rest,
    .buttons {
      gap: 0.5rem;
    }

    .lead {
      --count-width: 5.05rem;
    }

    .rest {
      --count-width: 6.15rem;
    }

    .sent {
      min-width: 6.4rem;
    }

    .buttons.both {
      min-width: 8.7rem;
    }
  }

  .printed input:checked {
    border-color: var(--ok-solid);
    background-color: var(--ok-solid);
  }

  /* A tick that cannot be changed is paler than one that can. */
  .printed input:checked:disabled {
    opacity: 0.6;
  }
</style>
