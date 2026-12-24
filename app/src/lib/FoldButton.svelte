<script lang="ts">
  // The press that opens a folded list: its count and words, then ▸ while closed and ▾ while open, in
  // the link colour, or the errors' red; `warning` puts the warning icon before it. The marks are not part of
  // its name.
  import Icon from "./Icon.svelte";

  let {
    label,
    open,
    danger = false,
    warning = false,
    onToggle,
  }: {
    // The count first, then what it counts: "21 warnings", "2 copies left out".
    label: string;
    open: boolean;
    danger?: boolean;
    warning?: boolean;
    onToggle: () => void;
  } = $props();
</script>

<button class="fold" class:danger aria-expanded={open} onclick={onToggle}
  >{#if warning}<span class="icon"><Icon name="warning" size={16} /></span>{/if}{label}<span class="mark" aria-hidden="true">{open ? "▾" : "▸"}</span></button
>

<style>
  .fold {
    padding: 0;
    border: none;
    background: none;
    color: var(--link);
    cursor: pointer;
    text-align: left;
    white-space: nowrap;
  }

  .fold:hover:not(:disabled) {
    background: none;
    text-decoration: underline;
  }

  .danger {
    color: var(--danger);
  }

  .icon {
    margin-right: 0.35em;
    color: var(--warn);
  }

  .danger .icon {
    color: inherit;
  }

  .mark {
    display: inline-block;
    width: 1em;
    margin-left: 0.3em;
  }
</style>
