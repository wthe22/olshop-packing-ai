<script lang="ts">
  // One reminder of the list: its Order ID; where the order is (`ReminderPlace`); its notes; **Edit** and
  // ×. **Edit** turns the Order ID and the notes into boxes in the line, with **Save** and **Cancel**;
  // Enter saves and Escape cancels.
  import { untrack, type Snippet } from "svelte";
  import type { Reminder } from "./api/reminders";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
  import NotesBox from "./NotesBox.svelte";
  import { access } from "./readOnly.svelte";

  let {
    row,
    place,
    editing,
    onEdit,
    onCancel,
    onSave,
    onDelete,
  }: {
    row: Reminder;
    place: Snippet;
    editing: boolean;
    onEdit: () => void;
    onCancel: () => void;
    // Resolves to why the line was refused, or `null` when it was written.
    onSave: (orderId: string, notes: string) => Promise<string | null>;
    onDelete: () => void;
  } = $props();

  const words = texts.reminders;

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
  const onKey = (event: KeyboardEvent) => {
    if (event.key !== "Escape") return;
    event.stopPropagation();
    onCancel();
  };
</script>

{#if editing}
  <tr class="editing" onkeydown={onKey}>
    <td>
      <div class="box">
        <input
          aria-label={words.orderId}
          bind:value={orderId}
          onkeydown={(event) => event.key === "Enter" && save()}
        />
      </div>
      {#if refused}<p class="refused">{refused}</p>{/if}
    </td>
    <td>{@render place()}</td>
    <td>
      <div class="box notes-box"><NotesBox bind:value={notes} focused onEnter={save} /></div>
    </td>
    <td>
      <div class="tools">
        <button class="small" disabled={!typed} title={typed ? undefined : words.needsOrderId} onclick={save}
          >{words.save}</button
        >
        <button class="small" onclick={onCancel}>{words.cancel}</button>
      </div>
    </td>
  </tr>
{:else}
  <tr>
    <td class="id">{row.order_id}</td>
    <td>{@render place()}</td>
    <td class="notes">{row.notes}</td>
    {#if !access.readOnly}
      <td>
        <div class="tools">
          <button class="small" onclick={onEdit}>{words.edit}</button>
          <button
            class="small close"
            title={words.delete(row.order_id)}
            aria-label={words.delete(row.order_id)}
            onclick={onDelete}><Icon name="close" size={14} /></button
          >
        </div>
      </td>
    {/if}
  </tr>
{/if}

<style>
  tr {
    border-top: 1px solid var(--border-soft);
  }

  tr:first-child {
    border-top-color: var(--border);
  }

  td {
    padding: 0.4rem 0.75rem 0.4rem 0;
    vertical-align: baseline;
  }

  td:first-child {
    padding-left: 0.75rem;
  }

  .id {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .notes {
    overflow-wrap: anywhere;
  }

  .tools {
    display: flex;
    justify-content: flex-end;
    gap: 0.4rem;
  }

  .small {
    padding: 0.05rem 0.6rem;
    font-size: 0.86rem;
  }

  .close {
    display: grid;
    place-items: center;
    padding-inline: 0.35rem;
  }

  .editing {
    background: var(--surface-2);
  }

  /* The words in the boxes stand where the line's words stood. */
  .box {
    margin-left: -0.5rem;
  }

  /* **Save** and **Cancel** are wider than **Edit** and ×: they run over the end of this column. */
  .notes-box {
    margin-right: 2.6rem;
  }

  input {
    width: 100%;
  }

  /* Under the Order ID's box, running on under the next column, whose words are one line. */
  .refused {
    width: 32rem;
    margin: 0.3rem 0 0;
    color: var(--danger);
  }
</style>
