<script lang="ts">
  // One reminder as a card (`OrderCards`): its Order ID; when it was made; its label, as Search names one:
  // the date, which opens that date, the batch and group and the page, or *Not found*, or nothing while it is
  // looked for; **Open** as on Search, **Edit** and ×. Its notes stand under them. **Edit** turns the Order ID
  // and the notes into boxes in the card, with **Save** and **Cancel**; Enter saves and Escape cancels.
  import { untrack } from "svelte";
  import type { Reminder } from "./api/reminders";
  import { formatDay, formatShortDay } from "../dates";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
  import NotesBox from "./NotesBox.svelte";
  import OpenPrinted from "./OpenPrinted.svelte";
  import { access } from "./readOnly.svelte";

  let {
    row,
    looking,
    editing,
    onOpenDate,
    onOpenOutput,
    onEdit,
    onCancel,
    onSave,
    onDelete,
  }: {
    row: Reminder;
    looking: boolean;
    editing: boolean;
    onOpenDate: (day: string) => void;
    // The date, the file and the page to show.
    onOpenOutput: (day: string, file: string, page: number) => void;
    onEdit: () => void;
    onCancel: () => void;
    // Resolves to why the line was refused, or `null` when it was written.
    onSave: (orderId: string, notes: string) => Promise<string | null>;
    onDelete: () => void;
  } = $props();

  const words = texts.reminders;
  // `2026-10-07T14:26:00+07:00`, by the clock it was made at.
  const made = $derived(row.create_time && { day: row.create_time.slice(0, 10), time: row.create_time.slice(11, 16) });
  const at = $derived(row.place.kind === "found" && !looking ? row.place.at : null);

  let orderId = $state("");
  let notes = $state("");
  let refused = $state<string | null>(null);
  const typed = $derived(orderId.trim() !== "");

  // The boxes start from the line each time it opens, and keep what is typed while the list is read again.
  $effect.pre(() => {
    if (editing) untrack(() => ([orderId, notes, refused] = [row.order_id, row.notes, null]));
  });

  const save = async () => {
    if (typed) refused = await onSave(orderId, notes);
  };

  // Escape cancels the line, and does not close the page.
  const escapes = (card: HTMLElement) => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || !editing) return;
      event.stopPropagation();
      onCancel();
    };
    card.addEventListener("keydown", onKey);
    return () => card.removeEventListener("keydown", onKey);
  };
</script>

<div class="card" {@attach escapes}>
  <div class="cell">
    {#if editing}
      <input
        aria-label={words.orderId}
        bind:value={orderId}
        onkeydown={(event) => event.key === "Enter" && save()}
      />
    {:else}
      <span class="order">{row.order_id}</span>
    {/if}
  </div>
  <div class="cell muted">
    {#if made}<span title={formatDay(made.day)}>{formatShortDay(made.day)} {made.time}</span>{/if}
  </div>
  <div class="cell label">
    {#if looking}
      <!-- Nothing is said until it is looked for. -->
    {:else if row.place.kind === "found"}
      {@const day = row.place.day}
      <button class="link" title={words.openDate(day)} onclick={() => onOpenDate(day)}>{formatShortDay(day)}</button>
      {#if at}
        <span class="group-code">{at.group}</span>
        <span class="group-name" title={at.group_name}>{at.group_name}</span>
        <span class="strong">{texts.search.pages(at.first_page, at.last_page)}</span>
      {/if}
    {:else}
      <span class="strong">{words.notFound}</span>
    {/if}
  </div>
  <div class="cell tools">
    {#if editing}
      <button
        class="small primary"
        disabled={!typed}
        title={typed ? undefined : words.needsOrderId}
        onclick={save}>{words.save}</button
      >
      <button class="small" onclick={onCancel}>{words.cancel}</button>
    {:else}
      {#if at}<OpenPrinted {at} onOpen={(file, page) => onOpenOutput(at.day, file, page)} />{/if}
      {#if !access.readOnly}
        <button class="small" onclick={onEdit}>{words.edit}</button>
        <button
          class="small close"
          title={words.delete(row.order_id)}
          aria-label={words.delete(row.order_id)}
          onclick={onDelete}><Icon name="close" size={14} /></button
        >
      {/if}
    {/if}
  </div>
  {#if editing}
    <div class="under">
      {#if refused}<p class="refused">{refused}</p>{/if}
      <NotesBox bind:value={notes} focused onEnter={save} />
    </div>
  {:else if row.notes}
    <p class="under notes">{row.notes}</p>
  {/if}
</div>

<style>
  .notes {
    overflow-wrap: anywhere;
  }

  /* A square as high as **Edit** beside it. */
  .tools button.small.close {
    display: grid;
    place-items: center;
    align-self: stretch;
    width: 1.5rem;
    padding: 0;
  }

  input {
    width: 100%;
  }

  .refused {
    margin: 0 0 0.4rem;
    color: var(--danger);
  }
</style>
