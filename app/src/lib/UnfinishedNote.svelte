<script lang="ts">
  // The button while a change that did not finish waits (start.md, *A change that did not finish*): the
  // data of its date may be wrong, wherever that date is shown or counted. In the bar of the window and in
  // the head of every screen that opens over it, so nothing moves; pressed, it is **View** of its card.
  import { startTexts } from "../startTexts";
  import Icon from "./Icon.svelte";
  import { access } from "./readOnly.svelte";

  const words = startTexts.unfinished;
</script>

{#if access.unfinished.length > 0}
  <button title={words.waiting(access.unfinished)} onclick={access.onView}>
    <Icon name="warning" size={16} />{words.waitingShort(access.unfinished)}
  </button>
{/if}

<style>
  button {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: 0.4rem;
    padding: 0.15rem 0.7rem;
    border-color: var(--warn-border);
    background: var(--warn-bg);
    color: var(--warn);
    font-size: 0.9rem;
    white-space: nowrap;
  }
</style>
