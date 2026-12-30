<script lang="ts">
  // The warning while a change that did not finish waits (start.md, *A change that did not finish*): the
  // data of its date may be wrong, wherever that date is shown or counted. On top of the window and in
  // every screen that opens over it, with **Resolve Error**, which opens the change's card again.
  import { formatDay } from "../dates";
  import { startTexts } from "../startTexts";
  import Icon from "./Icon.svelte";
  import { access } from "./readOnly.svelte";

  const words = startTexts.unfinished;
</script>

{#if access.unfinished.length > 0}
  <div class="note" role="alert">
    <Icon name="warning" size={18} />
    <span>{words.waiting(access.unfinished.map(formatDay))}</span>
    <button class="primary" onclick={() => (access.unfinished = [])}>{words.resolve}</button>
  </div>
{/if}

<style>
  .note {
    display: flex;
    flex: none;
    align-items: center;
    gap: 0.5rem;
    padding: 0.35rem 1.25rem;
    border-bottom: 1px solid var(--warn-border);
    background: var(--warn-bg);
    color: var(--warn);
  }

  .note :global(svg) {
    flex: none;
  }

  button {
    flex: none;
    margin-left: 0.5rem;
    padding: 0.1rem 0.6rem;
  }
</style>
