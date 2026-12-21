<script lang="ts">
  // Reminders (ui/reminders.md): the orders that need the owner's attention once their label is printed,
  // each with its notes and where it is printed now. On top the line that adds one; under it the table, the
  // ones not found first. The state and the commands are `remindersState.svelte.ts`.
  import { onMount, untrack } from "svelte";
  import { texts } from "../texts";
  import NotesBox from "./NotesBox.svelte";
  import ReminderPlace from "./ReminderPlace.svelte";
  import ReminderRow from "./ReminderRow.svelte";
  import { RemindersState } from "./remindersState.svelte";
  import { access } from "./readOnly.svelte";
  import type { Shell } from "./shell.svelte";

  let { shell }: { shell: Shell } = $props();

  const list = untrack(() => new RemindersState(shell));
  const words = texts.reminders;
  const typed = $derived(list.orderId.trim() !== "");
  let orderIdBox = $state<HTMLInputElement>();

  onMount(list.load);

  // The cursor goes back to the Order ID box for the next one, unless a listed line was opened.
  const add = () => {
    void list.add();
    if (list.orderId === "") orderIdBox?.focus();
  };
</script>

{#if !access.readOnly}
  <div class="add">
    <input
      aria-label={words.orderId}
      placeholder={words.orderId}
      bind:value={list.orderId}
      bind:this={orderIdBox}
      onkeydown={(event) => event.key === "Enter" && add()}
    />
    <NotesBox bind:value={list.notes} onEnter={add} />
    <button class="primary" disabled={!typed} title={typed ? undefined : words.needsOrderId} onclick={add}
      >{words.add}</button
    >
  </div>
{/if}

{#if list.error}
  <p class="error">{list.error}</p>
{/if}

{#if list.rows?.length === 0}
  <p class="none">{words.none}</p>
{:else if list.rows}
  <div class="card">
    <table>
      <thead>
        <tr>
          <th class="id">{words.orderId}</th>
          <th class="place">{words.order}</th>
          <th>{words.notes}</th>
          {#if !access.readOnly}<th class="tools"></th>{/if}
        </tr>
      </thead>
      <tbody>
        {#each list.rows as row (row.order_id)}
          <ReminderRow
            {row}
            editing={list.editing.includes(row.order_id)}
            onEdit={() => list.edit(row.order_id)}
            onCancel={() => list.cancel(row.order_id)}
            onSave={(orderId, notes) => list.save(row.order_id, orderId, notes)}
            onDelete={() => list.remove(row.order_id)}
          >
            {#snippet place()}
              {#if !list.isLooking(row)}
                <ReminderPlace place={row.place} onOpenDate={shell.openDate} onOpenPage={shell.outputs.view} />
              {/if}
            {/snippet}
          </ReminderRow>
        {/each}
      </tbody>
    </table>
  </div>
{/if}

<style>
  .add,
  table {
    --id-width: 12.4rem;
  }

  .add {
    display: grid;
    grid-template-columns: var(--id-width) minmax(0, 1fr) 6rem;
    gap: 0.75rem;
    align-items: start;
    margin-bottom: var(--gap-group);
  }

  .error {
    margin: 0 0 var(--gap-group);
  }

  .none {
    margin: 0;
    color: var(--text-muted);
  }

  .card {
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: hidden;
  }

  table {
    width: 100%;
    table-layout: fixed;
    border-collapse: collapse;
  }

  thead tr {
    background: var(--surface-2);
  }

  th {
    padding: 0.4rem 0.75rem 0.4rem 0;
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-align: left;
    text-transform: uppercase;
  }

  th:first-child {
    padding-left: 0.75rem;
  }

  th.id {
    width: var(--id-width);
  }

  th.place {
    width: 21.2rem;
  }

  th.tools {
    width: 6rem;
  }
</style>
