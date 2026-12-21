<script lang="ts">
  // The reminders of the batch's orders on top of the Sort screen, each with the group its label goes to
  // and its notes; nothing when the batch has none.
  import type { PlanReminder } from "./api/batch";
  import { texts } from "../texts";

  let { reminders }: { reminders: PlanReminder[] } = $props();
</script>

{#if reminders.length > 0}
  <section aria-label={texts.reminders.title}>
    <h3>{texts.reminders.title}</h3>
    <ul>
      {#each reminders as one (one.order_id)}
        <li>
          <span class="id">{one.order_id}</span>
          <span class="group-code">{one.group}</span>
          <span class="notes">{one.notes}</span>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  section {
    margin: var(--gap) 0 var(--gap-group);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: hidden;
  }

  h3 {
    margin: 0;
    padding: 0.45rem 0.75rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface-2);
    font-size: 1rem;
    font-weight: 600;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 11.5rem 4.2rem minmax(0, 1fr);
    gap: 0.75rem;
    align-items: baseline;
    padding: 0.4rem 0.75rem;
  }

  li:not(:last-child) {
    border-bottom: 1px solid var(--border-soft);
  }

  .id {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  /* As wide as its column, as in the groups' table below. */
  .group-code {
    text-align: center;
  }

  .notes {
    overflow-wrap: anywhere;
  }
</style>
