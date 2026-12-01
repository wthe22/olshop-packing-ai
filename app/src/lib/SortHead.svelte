<script lang="ts" generics="K extends string">
  // A column head that sorts its table: the arrow of the order shows on the head in use.
  import Icon from "./Icon.svelte";
  import type { Sort } from "./api/summary";

  let {
    label,
    key,
    sort,
    title,
    onSort,
  }: {
    label: string;
    key: K;
    sort: Sort<K>;
    title: string;
    onSort: (key: K) => void;
  } = $props();
</script>

<button class="sort" class:on={sort.key === key} {title} onclick={() => onSort(key)}
  >{label}{#if sort.key === key}<Icon name={sort.direction === "descending" ? "down" : "up"} size={13} />{/if}</button
>

<style>
  /* A button that reads as a head. */
  .sort {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    padding: 0;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    cursor: pointer;
  }

  .sort:hover,
  .sort.on {
    color: var(--text);
  }
</style>
