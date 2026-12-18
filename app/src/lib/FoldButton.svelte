<script lang="ts">
  // The press that opens a folded list: its count and words, then ▸ while closed and ▾ while open, in
  // the link colour, or the errors' red. The mark is not part of its name.
  let {
    label,
    open,
    danger = false,
    onToggle,
  }: {
    // The count first, then what it counts: "21 warnings", "2 copies left out".
    label: string;
    open: boolean;
    danger?: boolean;
    onToggle: () => void;
  } = $props();
</script>

<button class="fold" class:danger aria-expanded={open} onclick={onToggle}
  >{label}<span class="mark" aria-hidden="true">{open ? "▾" : "▸"}</span></button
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

  .mark {
    display: inline-block;
    width: 1em;
    margin-left: 0.3em;
  }
</style>
