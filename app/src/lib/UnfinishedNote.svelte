<script lang="ts">
  // The warning while a change that did not finish waits (start.md, *A change that did not finish*): the
  // data of its date may be wrong, wherever that date is shown or counted. Over the day's screens and in
  // every screen that opens over them.
  import { formatDay } from "../dates";
  import { startTexts } from "../startTexts";
  import Icon from "./Icon.svelte";
  import { access } from "./readOnly.svelte";
</script>

{#if access.unfinished.length > 0}
  <p><Icon name="warning" size={16} />{startTexts.unfinished.waiting(access.unfinished.map(formatDay))}</p>
{/if}

<style>
  p {
    display: flex;
    flex: none;
    align-items: center;
    gap: 0.5rem;
    margin: 0;
    padding: 0.4rem 1.25rem;
    border-bottom: 1px solid var(--warn-border);
    background: var(--warn-bg);
    color: var(--warn);
  }

  p :global(svg) {
    flex: none;
  }
</style>
