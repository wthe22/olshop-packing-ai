<script lang="ts" generics="T extends string | boolean">
  // One of a few fixed choices, side by side, the chosen one raised: a setting's values, or with `tabs` the
  // tabs of a page. `small` in a card's head.
  import Icon, { type IconName } from "./Icon.svelte";

  let {
    label,
    choices,
    value,
    tabs = false,
    small = false,
    onChoose,
  }: {
    // What is chosen, for a screen reader.
    label: string;
    // `title`: why a greyed choice is off.
    choices: { value: T; name: string; icon?: IconName; disabled?: boolean; title?: string }[];
    value: T;
    tabs?: boolean;
    small?: boolean;
    onChoose: (value: T) => void;
  } = $props();
</script>

<div class="segmented" class:small role={tabs ? "tablist" : "radiogroup"} aria-label={label}>
  {#each choices as choice (choice.value)}
    {@const chosen = choice.value === value}
    <button
      type="button"
      role={tabs ? "tab" : "radio"}
      aria-checked={tabs ? undefined : chosen}
      aria-selected={tabs ? chosen : undefined}
      class:chosen
      disabled={choice.disabled}
      title={choice.title}
      onclick={() => onChoose(choice.value)}
      >{#if choice.icon}<Icon name={choice.icon} size={16} />{/if}{choice.name}</button
    >
  {/each}
</div>
