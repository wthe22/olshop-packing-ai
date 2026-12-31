<script lang="ts">
  // A switch: a pill with a knob, the accent when on. A Sort rule's card head (offered on New batch or
  // not) and a label profile's form (enabled or not) put it on top, its state in words beside it. A past
  // date's **Read only** is `neutral`: on is how the date is, not something to look at.
  let {
    on,
    label,
    title,
    disabled = false,
    neutral = false,
    onToggle,
  }: {
    on: boolean;
    // What it switches, for a screen reader.
    label: string;
    // The tooltip, only when given: every switch has its state in words beside it.
    title?: string;
    disabled?: boolean;
    neutral?: boolean;
    onToggle: () => void;
  } = $props();
</script>

<button
  type="button"
  class="switch"
  class:neutral
  role="switch"
  aria-checked={on}
  aria-label={label}
  {title}
  {disabled}
  onclick={onToggle}><span class="knob"></span></button
>

<style>
  .switch,
  .switch:hover:not(:disabled) {
    position: relative;
    flex: none;
    width: 2.4rem;
    height: 1.35rem;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--border-strong);
  }

  .switch[aria-checked="true"],
  .switch[aria-checked="true"]:hover:not(:disabled) {
    border-color: var(--accent);
    background: var(--accent);
  }

  .switch.neutral[aria-checked="true"],
  .switch.neutral[aria-checked="true"]:hover:not(:disabled) {
    border-color: var(--text-muted);
    background: var(--text-muted);
  }

  .switch.neutral .knob {
    background: var(--surface);
  }

  .switch:hover:not(:disabled) {
    filter: brightness(1.08);
  }

  .switch:disabled {
    opacity: 0.55;
    cursor: default;
  }

  .knob {
    position: absolute;
    top: 50%;
    left: 0.15rem;
    width: 1rem;
    height: 1rem;
    border-radius: 50%;
    background: var(--on-accent);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
    transform: translateY(-50%);
    transition: left 0.15s;
  }

  .switch[aria-checked="true"] .knob {
    left: calc(100% - 1.15rem);
  }
</style>
