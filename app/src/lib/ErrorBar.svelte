<script lang="ts">
  // Why the last action failed, over the title bar: in view wherever the screen is scrolled to and over the
  // screens that open over it. It goes with its ×, and with the next action.
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";

  let { error, onClose }: { error: string | null; onClose: () => void } = $props();
</script>

{#if error}
  <div class="bar" role="alert">
    <Icon name="warning" size={20} />
    <span>{error}</span>
    <button class="icon" title={texts.nav.close} aria-label={texts.nav.close} onclick={onClose}
      ><Icon name="close" /></button
    >
  </div>
{/if}

<style>
  /* As high as the title bar, and higher for a long text; under the questions. */
  .bar {
    position: fixed;
    inset: 0 0 auto;
    z-index: 19;
    display: flex;
    align-items: center;
    gap: 0.75rem;
    min-height: 3rem;
    padding: 0.4rem 0.75rem 0.4rem 1.25rem;
    border-bottom: 1px solid var(--danger-border);
    background: var(--danger-bg);
    box-shadow: var(--shadow-lg);
    color: var(--danger);
  }

  span {
    flex: 1;
    max-height: 30vh;
    overflow: auto;
    white-space: pre-wrap;
    user-select: text;
  }

  .icon {
    color: inherit;
  }
</style>
