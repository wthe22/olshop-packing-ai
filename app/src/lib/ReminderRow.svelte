<script lang="ts">
  // One reminder, three lines in each column. *Order*: the shop (*Not found* in its place), the Order ID,
  // the courier's chip with the tracking ID. *Label*: when its batch was saved, which opens that date; its
  // group; its page and whether that is printed. One not found says until when it is looked for, or that
  // it stopped. *Notes*: when it was made, then the notes, typed in place (Enter or leaving the box saves
  // them, Escape puts the saved ones back). At the right, one under another: **Open** as on Search,
  // **Delete** and **Details**, which opens its items. Its tick is for deleting several at once.
  import type { Reminder } from "./api/reminders";
  import { formatDay, formatWeekdayDay } from "../dates";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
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
  <div class="lines about">
    {#if order?.shop}
      <span class="shop" title={order.shop}>{order.shop}</span>
    {:else if order}
      <span class="shop account" title={order.account}>{order.account}</span>
    {:else if !found && !looking}
      <span class="state">{words.notFound}</span>
    {:else}
      <span></span>
    {/if}
    <span class="order code">{row.order_id}</span>
    {#if order}
      <span class="carried">
        <span class="courier" class:faint={!order.courier}>{order.courier ?? words.noCourier}</span>
        <span class="tracking code" class:faint={!order.tracking_id}>{order.tracking_id ?? texts.search.noTracking}</span>
      </span>
    {/if}
  </div>
  <div class="lines place">
    {#if found}
      <span>
        <button class="link found" title={words.openDate(found.day)} onclick={() => onOpenDate(found.day)}
          >{when(found.day, order?.batch_time)}</button
        >
      </span>
      {#if order}
        <span class="label">
          <span class="group-code">{order.group}</span>
          <span class="group-name" title={order.group_name}>{order.group_name}</span>
        </span>
        <span class="paged">
          <span class="page">{words.pages(order.first_page, order.last_page)}</span>
          <span class="state chip" class:done={order.printed}>{order.printed ? words.printed : words.notPrinted}</span>
        </span>
      {/if}
    {:else if !looking && row.until}
      <span class="looked" class:todo={stopped}>{stopped ? words.stopped : words.lookingUntil}</span>
      <span class="until">{date(row.until)}</span>
    {/if}
  </div>
  <div class="lines what">
    {#if made}
      <span class="made" title={formatDay(made.day)}>{when(made.day, made.time)}</span>
    {/if}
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
  </div>
  <div class="lines tools">
    <!-- Without an order **Open**'s line stays empty, so **Delete** is never where **Open** is. -->
    {#if order}
      <OpenPrinted at={order} input={order.input} greyed onOpen={(file, page) => onOpenOutput(order.day, file, page)} />
    {:else}
      <span></span>
    {/if}
    {#if !access.readOnly}
      <button class="small" aria-label={words.deleteOne(row.order_id)} onclick={onDelete}>{words.delete}</button>
    {:else}
      <span></span>
    {/if}
    {#if order && order.items.length > 0}
      <button class="small details" class:open aria-expanded={open} onclick={() => (open = !open)}
        >{words.details}<Icon name="chevron" size={14} /></button
      >
    {/if}
  </div>
  {#if order && open}
    <div class="items-line"><OrderItems items={order.items} total={totalLine(order)} /></div>
  {/if}
</div>

<style>
  /* The columns are `RemindersScreen`'s. */
  .reminder {
    align-items: start;
    border-top: 1px solid var(--border);
    font-size: 0.93rem;
  }

  .reminder:first-child {
    border-top: none;
  }

  .ticked {
    background: var(--surface-hover);
  }

  /* Two ticked lines stay two. */
  .ticked + :global(.reminder) {
    border-top-color: var(--border-strong);
  }

  /* On the middle of the row's first line. */
  .tick {
    display: flex;
    align-items: center;
    height: 1.75rem;
  }

  /* Every column has the same three lines. */
  .lines {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-auto-rows: minmax(1.75rem, auto);
    align-content: start;
    align-items: center;
    min-width: 0;
  }

  .shop,
  .group-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .shop,
  .made,
  .until,
  .page,
  .tracking {
    color: var(--text-muted);
  }

  /* The label printed no sender: the account stands in the shop's place, as on Search. */
  .account {
    font-style: italic;
  }

  /* The Order ID and the tracking ID. */
  .code {
    font-family: var(--font-mono);
    font-size: 0.86rem;
  }

  .carried,
  .label,
  .paged {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-width: 0;
    white-space: nowrap;
  }

  .courier,
  .chip {
    padding: 0 0.5rem;
    border-radius: 999px;
    font-size: 0.8rem;
    font-weight: 600;
  }

  .courier {
    background: var(--neutral-chip);
  }

  .faint {
    color: var(--text-faint);
  }

  .chip {
    border: 1px solid var(--border-strong);
    background: var(--surface-2);
    color: var(--text-muted);
  }

  .chip.done {
    border-color: var(--ok-border);
    background: var(--ok-bg);
    color: var(--ok);
  }

  .found {
    padding: 0;
    font-variant-numeric: tabular-nums;
  }

  .looked {
    color: var(--text-muted);
  }

  .todo {
    color: var(--warn);
    font-weight: 650;
  }

  .made {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .notes {
    overflow-wrap: anywhere;
  }

  .tools :global(button) {
    padding: 0.05rem 0;
    font-size: 0.86rem;
    line-height: 1.5;
  }

  /* A fold, not an action: no edge of its own. */
  .tools button.details {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 0.15rem;
    border-color: transparent;
    background: transparent;
    color: var(--text-muted);
  }

  .details :global(svg) {
    transform: rotate(90deg);
  }

  .details.open :global(svg) {
    transform: rotate(-90deg);
  }

  /* Opened, the items take the room from the order to the buttons. */
  .items-line {
    --variant-width: 8rem;
    --sku-width: 9rem;
    grid-column: 2 / -1;
    margin-top: 0.4rem;
    padding: 0.45rem 0.7rem;
    border-radius: var(--radius);
    background: var(--surface-2);
    font-size: 0.9rem;
  }
</style>
