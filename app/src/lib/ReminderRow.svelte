<script lang="ts">
  // One reminder on two lines of the list. The first: when it was made, its Order ID, **Open** as on Search.
  // The second: when its label was saved, which opens that date, its group and page, or *Not found*, or
  // nothing while it is looked for; **Delete**. Its notes stand beside both, typed in place: Enter or leaving
  // the box saves them, Escape puts the saved ones back.
  import type { Reminder } from "./api/reminders";
  import { formatDay } from "../dates";
  import { texts } from "../texts";
  import DayTime from "./DayTime.svelte";
  import NotesBox from "./NotesBox.svelte";
  import OpenPrinted from "./OpenPrinted.svelte";
  import { access } from "./readOnly.svelte";

  let {
    row,
    looking,
    listed,
    onOpenDate,
    onOpenOutput,
    onNotes,
    onDelete,
  }: {
    row: Reminder;
    looking: boolean;
    // Set when **Add** was given this order: the cursor goes to its notes, each time anew.
    listed: object | null;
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
  const at = $derived(found?.at ?? null);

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

<div class="reminder">
  <div class="cell muted">
    {#if made}<span title={formatDay(made.day)}><DayTime {...made} /></span>{/if}
  </div>
  <div class="cell order">{row.order_id}</div>
  <div class="notes" {@attach escapes}>
    {#if access.readOnly}
      {row.notes}
    {:else}
      <NotesBox
        bind:this={box}
        bind:value={notes}
        rows={2}
        onEnter={() => box?.leave()}
        onFocus={() => (typing = true)}
        onLeave={leave}
      />
    {/if}
  </div>
  <div class="cell tool">
    {#if at}<OpenPrinted {at} onOpen={(file, page) => onOpenOutput(at.day, file, page)} />{/if}
  </div>
  <div class="cell found">
    {#if found}
      <button class="link" title={words.openDate(found.day)} onclick={() => onOpenDate(found.day)}
        ><DayTime day={found.day} time={at?.batch_time} /></button
      >
    {:else if !looking}
      <span class="strong">{words.notFound}</span>
    {/if}
  </div>
  <div class="cell label">
    {#if at}
      <span class="group-code">{at.group}</span>
      <span class="group-name" title={at.group_name}>{at.group_name}</span>
      <span class="strong">{texts.search.pages(at.first_page, at.last_page)}</span>
    {/if}
  </div>
  <div class="cell tool">
    {#if !access.readOnly}
      <button class="small" aria-label={words.deleteOne(row.order_id)} onclick={onDelete}>{words.delete}</button>
    {/if}
  </div>
</div>

<style>
  /* The two lines stay together at the top beside long notes. */
  .reminder {
    grid-template-rows: 1.55rem minmax(1.55rem, 1fr);
    row-gap: 0.35rem;
    border-top: 1px solid var(--border);
  }

  .cell {
    display: flex;
    align-items: center;
    align-self: start;
    gap: 0.5rem;
    height: 1.55rem;
    min-width: 0;
    font-size: 0.92rem;
    white-space: nowrap;
  }

  .muted {
    color: var(--text-muted);
  }

  .muted,
  .found .link {
    font-size: 0.88rem;
  }

  .order {
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .notes {
    grid-row: 1 / span 2;
    grid-column: 3;
    font-size: 0.93rem;
    overflow-wrap: anywhere;
  }

  .group-name {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .strong {
    font-weight: 600;
  }

  /* **Open** over **Delete**, one width. */
  .tool :global(button) {
    width: 5rem;
    padding: 0.05rem 0;
    font-size: 0.86rem;
  }

  .tool :global(.deleted) {
    font-size: 0.8rem;
  }
</style>
