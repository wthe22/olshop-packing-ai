<script lang="ts">
  // What stands in the bar while a change that did not finish waits (start.md, *A change that did not
  // finish*): its name and the button of its card, **View Batch**. In the bar of the window and in the head
  // of every screen that opens over it, so nothing moves.
  import { startTexts } from "../startTexts";
  import { isTampered } from "./api/start";
  import Icon from "./Icon.svelte";
  import { access } from "./readOnly.svelte";

  const words = startTexts.unfinished;
</script>

{#if access.unfinished}
  {@const left = access.unfinished}
  <span class="note" title={isTampered(left) ? words.toCheck(left) : words.interrupted(left)}>
    <Icon name="warning" size={16} />
    <span class="name">{words.waitingShort(left)}</span>
    <button onclick={access.onView}>{words.view(left)}</button>
  </span>
{/if}

<style>
  .note {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    min-width: 0;
    color: var(--warn);
    font-size: 0.9rem;
    white-space: nowrap;
  }

  .note :global(svg) {
    flex: none;
  }

  /* A long file name is cut short; the whole is on hover. */
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  button {
    flex: none;
    margin-left: 0.2rem;
    padding: 0.1rem 0.6rem;
    border-color: var(--warn-border);
    background: var(--warn-bg);
    color: var(--warn);
    font-size: inherit;
  }
</style>
