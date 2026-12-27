<script lang="ts">
  // Reminders (ui/reminders.md): the orders that need the owner's attention once their label is printed,
  // each with its order, where its label is and its notes. On top the box that adds one; under it a
  // list, sorted by the head clicked: found and not printed first until then, then not found. Lines
  // ticked are deleted together. The state and the commands are `remindersState.svelte.ts`.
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

{#snippet sort(key: ReminderKey, label: string, by: string)}
  <span><SortHead {label} {key} sort={list.sort} title={texts.summary.sortBy(by)} onSort={list.sortBy} /></span>
{/snippet}

{#if list.said}
  <p class="error">{list.said}</p>
{/if}

{#if list.rows?.length === 0}
  <p class="none">{words.none}</p>
{:else if list.rows}
  {@const stopped = list.rows.filter((row) => list.isStopped(row, shell.today)).length}
  <div class="all">
    <div class="top">
      <div class="count">
        <span>
          {words.count(
            list.rows.length,
            list.rows.filter(list.isNotPrinted).length,
            list.rows.filter(list.isNotFound).length - stopped,
            stopped,
          )}
        </span>
        <!-- Away from the lines' own Delete buttons at the right. -->
        {#if list.chosen.length > 0 && !access.readOnly}
          <span class="batch">
            {words.selected(list.chosen.length)}
            <button class="small" onclick={() => list.remove(list.chosen)}>{words.delete}</button>
          </span>
        {/if}
      </div>
      <div class="heads">
        <span>
          {#if !access.readOnly}
            <input
              type="checkbox"
              aria-label={words.tickAll}
              title={words.tickAll}
              checked={list.chosen.length === list.shown.length}
              {@attach (input) => {
                input.indeterminate = list.chosen.length > 0 && list.chosen.length < list.shown.length;
              }}
              onchange={(event) => {
                list.tickAll();
                event.currentTarget.checked = list.chosen.length === list.shown.length;
              }}
            />
          {/if}
        </span>
        {@render sort("order_id", words.orderHead, words.orderId)}
        {@render sort("found", words.label, words.label)}
        {@render sort("created", words.notes, words.created)}
      </div>
    </div>
    <div class="list">
      {#each list.shown as row (row.order_id)}
        <ReminderRow
          {row}
          looking={list.isLooking(row)}
          listed={list.listed?.orderId === row.order_id ? list.listed : null}
          today={shell.today}
          ticked={list.isTicked(row.order_id)}
          onTick={(shift) => list.tick(row.order_id, shift)}
          onOpenDate={shell.openDate}
          onOpenOutput={shell.outputs.view}
          onNotes={(notes) => list.setNotes(row.order_id, notes)}
          onDelete={() => list.remove([row.order_id])}
        />
      {/each}
    </div>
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

  /* The count and the heads stay in view as the page scrolls. */
  .top {
    position: sticky;
    top: -1rem;
    z-index: 1;
    padding-top: 0.45rem;
    background: var(--bg);
  }

  /* As Search's line over its cards. */
  .count {
    display: flex;
    align-items: center;
    gap: 1.4rem;
    min-height: 2.3rem;
    font-size: 1.05rem;
    font-weight: 650;
  }

  .batch {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding-left: 1.4rem;
    border-left: 1px solid var(--border-strong);
    color: var(--text-muted);
    font-size: 1rem;
    font-weight: 400;
    white-space: nowrap;
  }

  .batch button {
    padding: 0.05rem 0.7rem;
    font-size: 0.86rem;
  }

  .heads {
    border: 1px solid var(--border);
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .list {
    border: 1px solid var(--border);
    border-top: none;
    border-radius: 0 0 var(--radius-lg) var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  /* The columns of the heads and of every line: the tick, the order, where its label is, its notes and
     the buttons. */
  .heads,
  .list > :global(*) {
    display: grid;
    grid-template-columns: 1.1rem 15.2rem 13.2rem minmax(10rem, 1fr) 5rem;
    column-gap: 1.2rem;
    padding: 0.4rem 0.75rem;
  }

  .heads {
    align-items: center;
    min-height: 2.2rem;
  }

  /* A small window: less air between the columns, so the notes keep their room. */
  @media (max-width: 1200px) {
    .heads,
    .list > :global(*) {
      column-gap: 0.85rem;
      padding-inline: 0.6rem;
    }
  }
</style>
