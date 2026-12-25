<script lang="ts">
  // One reminder. Left: whether its group PDF is printed, its group and page, when its batch was saved,
  // which opens that date, and when the reminder was made; or *Not found* and until when it is looked
  // for. Middle: the Order ID with what Search says of the order, the notes, typed in place (Enter or
  // leaving the box saves them, Escape puts the saved ones back), and its items, folded at first. Right:
  // **Open** as on Search and **Delete**. Its tick is for deleting several at once.
  import type { Reminder } from "./api/reminders";
  import { formatDay, formatWeekdayDay } from "../dates";
  import { texts } from "../texts";
  import FoldButton from "./FoldButton.svelte";
  import NotesBox from "./NotesBox.svelte";
  import OpenPrinted from "./OpenPrinted.svelte";
  import OrderItems from "./OrderItems.svelte";
  import { access } from "./readOnly.svelte";
  import { totalLine } from "./search.svelte";

  let {
    row,
    looking,
    listed,
    today,
    ticked,
    onTick,
    onOpenDate,
    onOpenOutput,
    onNotes,
    onDelete,
  }: {
    row: Reminder;
    looking: boolean;
    // Set when **Add** was given this order: the cursor goes to its notes, each time anew.
    listed: object | null;
    today: string;
    ticked: boolean;
    // A click on its tick, with or without Shift.
    onTick: (shift: boolean) => void;
    onOpenDate: (day: string) => void;
    // The date, the file and the page to show.
    onOpenOutput: (day: string, file: string, page: number) => void;
    onNotes: (notes: string) => void;
    onDelete: () => void;
  } = $props();

  const words = texts.reminders;
  // `2026-10-07T14:26:00+07:00`, by the clock it was made at.
  const made = $derived(row.create_time && { day: row.create_time.slice(0, 10), time: row.create_time.slice(11, 16) });
  const found = $derived(row.place.kind === "found" && !looking ? row.place : null);
  const order = $derived(found?.order ?? null);
  // Its last date has passed: no save marks it any more.
  const stopped = $derived(!found && row.until !== null && row.until < today);
  let open = $state(false);
  // *Mon 21 Dec 09:12*; no time when none is known.
  const date = (day: string) => formatWeekdayDay(day, true);
  const when = (day: string, time = "") => `${date(day)} ${time}`.trim();

  const saved = $derived(row.notes);
  let notes = $state("");
  let typing = false;
  let box = $state<NotesBox>();

  // What is typed stays while the list is read again.
  $effect.pre(() => {
    const now = saved;
    if (!typing) notes = now;
  });

  $effect(() => {
    if (listed) box?.focus();
  });

  const leave = () => {
    typing = false;
    notes = notes.trim();
    if (notes !== saved) onNotes(notes);
  };

  // Escape is the box's own, and does not close the page.
  const escapes = (cell: HTMLElement) => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.stopPropagation();
      notes = saved;
      box?.leave();
    };
    cell.addEventListener("keydown", onKey);
    return () => cell.removeEventListener("keydown", onKey);
  };
</script>

<div class="reminder" class:ticked>
  <div class="tick">
    {#if !access.readOnly}
      <input
        type="checkbox"
        aria-label={words.tickOne(row.order_id)}
        checked={ticked}
        onclick={(event) => onTick(event.shiftKey)}
      />
    {/if}
  </div>
  <div class="place">
    {#if found}
      <span class="first">
        {#if order}
          <span class="state" class:todo={!order.printed} class:done={order.printed}
            >{order.printed ? words.printed : words.notPrinted}</span
          >
        {/if}
        <button class="link found" title={words.openDate(found.day)} onclick={() => onOpenDate(found.day)}
          >{words.foundAt} {when(found.day, order?.batch_time)}</button
        >
      </span>
      {#if order}
        <span class="label">
          <span class="group-code">{order.group}</span>
          <span class="group-name" title={order.group_name}>{order.group_name}</span>
          <span class="strong">{texts.search.pages(order.first_page, order.last_page)}</span>
        </span>
      {/if}
    {:else if !looking}
      <span class="state" class:todo={stopped}>{stopped ? words.stopped : words.notFound}</span>
      {#if row.until}
        <span class="muted until"
          >{stopped ? words.notFoundBy(date(row.until)) : words.lookingUntil(date(row.until))}</span
        >
      {/if}
    {/if}
    {#if made}
      <span class="made" title={formatDay(made.day)}>{words.createdAt} {when(made.day, made.time)}</span>
    {/if}
  </div>
  <div class="what">
    <div class="about">
      <span class="order">{row.order_id}</span>
      {#if order}
        <span class="muted">{order.shop ?? order.account}</span>
        <span class="muted">{order.courier ?? words.noCourier}</span>
        <span class="muted">{order.tracking_id ?? texts.search.noTracking}</span>
        {#if order.ship_by}<span class="muted">{words.shipBy(date(order.ship_by))}</span>{/if}
      {/if}
    </div>
    <div class="notes" {@attach escapes}>
      {#if access.readOnly}
        {row.notes}
      {:else}
        <NotesBox
          bind:this={box}
          bind:value={notes}
          onEnter={() => box?.leave()}
          onFocus={() => (typing = true)}
          onLeave={leave}
        />
      {/if}
    </div>
    {#if order && order.items.length > 0}
      <span class="fold-line">
        <FoldButton label={words.items(order.items.length)} {open} onToggle={() => (open = !open)} />
      </span>
    {/if}
  </div>
  <div class="tools">
    {#if order}<OpenPrinted at={order} input={order.input} onOpen={(file, page) => onOpenOutput(order.day, file, page)} />{/if}
    {#if !access.readOnly}
      <button class="small" aria-label={words.deleteOne(row.order_id)} onclick={onDelete}>{words.delete}</button>
    {/if}
  </div>
  {#if order && open}
    <div class="items-line"><OrderItems items={order.items} total={totalLine(order)} /></div>
  {/if}
</div>

<style>
  .reminder {
    align-items: start;
    border-top: 1px solid var(--border);
  }

  .ticked {
    background: var(--surface-hover);
  }

  /* On the middle of the row's first line. */
  .tick {
    display: flex;
    align-items: center;
    height: 1.5rem;
  }

  .place,
  .what {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
    min-width: 0;
  }

  .place {
    align-items: flex-start;
    gap: 0.25rem;
  }

  .first {
    display: flex;
    align-items: baseline;
    gap: 0.6rem;
    white-space: nowrap;
  }

  .state {
    font-weight: 650;
  }

  .todo {
    color: var(--warn);
  }

  .done {
    color: var(--ok);
    font-size: 0.92rem;
  }

  /* The group and the page together, as under *Label* on Search. */
  .label {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    max-width: 100%;
    font-size: 0.92rem;
    white-space: nowrap;
  }

  .group-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .strong {
    font-weight: 600;
  }

  .found {
    padding: 0;
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }

  .muted {
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .made {
    color: var(--text-faint);
    font-size: 0.8rem;
    white-space: nowrap;
  }

  .about {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.15rem 0.9rem;
  }

  .order {
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .notes {
    font-size: 0.93rem;
    overflow-wrap: anywhere;
  }

  .fold-line {
    font-size: 0.88rem;
  }

  /* **Open** and **Delete** side by side, at the right. */
  .tools {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 0.4rem;
  }

  .tools :global(button) {
    padding: 0.05rem 0.7rem;
    font-size: 0.86rem;
  }

  .tools :global(.deleted) {
    font-size: 0.8rem;
  }

  /* Opened, the items take the room of the order and the buttons. */
  .items-line {
    --variant-width: 8rem;
    --sku-width: 9rem;
    grid-column: 3 / -1;
    margin-top: 0.4rem;
    font-size: 0.9rem;
  }
</style>
