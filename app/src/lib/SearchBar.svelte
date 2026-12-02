<script lang="ts">
  // Search's bar at the foot: the reprint just written with **Open** (the app's viewer), and how many orders are ticked
  // with **Clear** and **Reprint**. The state and the commands are `search.svelte.ts`.
  import type { Search } from "./search.svelte";
  import { texts } from "../texts";
  import { access } from "./readOnly.svelte";

  let { search, onOpen }: { search: Search; onOpen: (day: string, file: string) => void } = $props();

  const words = texts.search;
</script>

{#if search.made || (search.page && search.page.found > 0 && !access.readOnly)}
  <div class="bar">
    {#if search.made}
      <p class="made">
        {words.made(search.made.number, search.made.orders)}
        <button onclick={() => search.made && onOpen(search.made.day, search.made.file)}>{texts.day.open}</button>
      </p>
    {/if}
    {#if search.page && search.page.found > 0 && !access.readOnly}
      {@const before = search.reprintedBefore()}
      <div class="actions">
        <span>{search.selectedText()}</span>
        {#if before}
          <span class="warn">{words.reprintedBefore(before)}</span>
        {/if}
        <span class="grow"></span>
        <button class="ghost" disabled={!search.anyTicked()} onclick={search.clear}>{words.clear}</button>
        <button class="primary" disabled={search.busy || !search.anyTicked()} onclick={search.reprint}
          >{words.reprint}</button
        >
      </div>
    {/if}
  </div>
{/if}

<style>
  .grow {
    flex: 1;
  }

  /* The reprint bar stays at the foot of the overlay while the rows scroll under it: the reprint
     just written at its left, the selection and **Reprint** at its right, one line while they fit. */
  .bar {
    position: sticky;
    bottom: -1rem;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 1.25rem;
    margin: auto -1.25rem -1rem;
    padding: 0.55rem 1.25rem 0.65rem;
    border-top: 1px solid var(--border);
    background: var(--surface);
    box-shadow: 0 -6px 16px var(--bar-shadow);
  }

  .actions {
    display: flex;
    flex: 1 1 24rem;
    align-items: center;
    gap: 0.8rem;
  }

  .warn {
    color: var(--warn);
  }

  .made {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    margin: 0;
    padding: 0.2rem 0.25rem 0.2rem 0.75rem;
    border: 1px solid var(--ok-border);
    border-radius: var(--radius);
    background: var(--ok-bg);
    color: var(--ok);
  }

  .made button {
    padding: 0.05rem 0.6rem;
    font-size: 0.88rem;
  }
</style>
