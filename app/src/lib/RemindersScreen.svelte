<script lang="ts">
  // Reminders (ui/reminders.md): the orders that need the owner's attention once their label is printed,
  // each with its notes and where its label is now. On top the box that adds one; under it a list, each
  // reminder on two lines, sorted by the head clicked: the ones not found first until then. The state and the commands
  // are `remindersState.svelte.ts`.
  import { onMount, untrack } from "svelte";
  import { texts } from "../texts";
  import NotesBox from "./NotesBox.svelte";
  import ReminderRow from "./ReminderRow.svelte";
  import SortHead from "./SortHead.svelte";
  import type { ReminderKey } from "./reminderOrder";
  import { RemindersState } from "./remindersState.svelte";
  import { access } from "./readOnly.svelte";
  import type { Shell } from "./shell.svelte";

  let { shell }: { shell: Shell } = $props();

  const list = untrack(() => new RemindersState(shell));
  const words = texts.reminders;
  const typed = $derived(list.orderId.trim() !== "");
  let orderIdBox = $state<HTMLInputElement>();

  onMount(() => {
    void list.load();
    orderIdBox?.focus();
  });

  // The cursor goes back to the Order ID box for the next one, unless a listed line was opened.
  const add = () => {
    void list.add();
    if (list.orderId === "") orderIdBox?.focus();
  };
</script>

<div class="add">
  {#if !access.readOnly}
    <div class="boxes">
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
  <p class="hint">{words.looksFor}</p>
</div>

{#snippet sort(key: ReminderKey, label: string)}
  <span><SortHead {label} {key} sort={list.sort} title={texts.summary.sortBy(label)} onSort={list.sortBy} /></span>
{/snippet}

{#if list.said}
  <p class="error">{list.said}</p>
{/if}

{#if list.rows?.length === 0}
  <p class="none">{words.none}</p>
{:else if list.rows}
  <p class="count">{words.count(list.rows.length, list.rows.filter(list.isNotFound).length)}</p>
  <div class="list">
    <div class="heads">
      {@render sort("created", words.created)}
      {@render sort("order_id", words.orderId)}
      <span class="notes">{words.notes}</span>
      {@render sort("found", words.found)}
      <span>{words.label}</span>
    </div>
    {#each list.shown as row (row.order_id)}
      <ReminderRow
        {row}
        looking={list.isLooking(row)}
        listed={list.listed?.orderId === row.order_id ? list.listed : null}
        onOpenDate={shell.openDate}
        onOpenOutput={shell.outputs.view}
        onNotes={(notes) => list.setNotes(row.order_id, notes)}
        onDelete={() => list.remove(row.order_id)}
      />
    {/each}
  </div>
{/if}

<style>
  /* As the box on top of Search and of Stats. */
  .add {
    padding: 0.75rem 0.9rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  .boxes {
    display: grid;
    grid-template-columns: 12.4rem minmax(0, 1fr) 6rem;
    gap: 0.5rem;
    align-items: start;
    margin-bottom: 0.5rem;
  }

  .hint {
    margin: 0;
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .error {
    margin: var(--gap) 0 0;
  }

  .none {
    margin: 1.5rem 0;
    color: var(--text-muted);
    text-align: center;
  }

  /* As Search's line over its cards. */
  .count {
    margin: 0.8rem 0 0.5rem;
    font-size: 1.05rem;
    font-weight: 650;
  }

  .list {
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: hidden;
  }

  /* The columns of every line and of the heads: the times, the order and its label, the notes, the
     buttons. */
  .list > :global(*) {
    display: grid;
    grid-template-columns: 8.3rem 18.6rem minmax(0, 1fr) 5rem;
    column-gap: 1.1rem;
    padding: 0.45rem 0.75rem 0.45rem 0.9rem;
  }

  /* Two lines, as each reminder. */
  .heads {
    padding-block: 0.3rem;
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .heads .notes {
    grid-column: 3 / -1;
  }
</style>
