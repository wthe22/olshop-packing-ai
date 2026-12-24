<script lang="ts">
  // How far a date is from today, beside it: *today* in the accent, *2 days ago* in grey. With `warning`, a
  // date that is not today is amber with the warning icon: what is made there may belong to today. `small`
  // is for a row of a list.
  import { daysFrom } from "../dates";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";

  let {
    day,
    today,
    warning = false,
    small = false,
  }: { day: string; today: string; warning?: boolean; small?: boolean } = $props();

  const days = $derived(daysFrom(today, day));
</script>

<span class:today={days === 0} class:warning={warning && days !== 0} class:small
  >{#if warning && days !== 0}<Icon name="warning" size={14} />{/if}{texts.day.fromToday(days)}</span
>

<style>
  span {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: 0.3rem;
    padding: 0.05rem 0.55rem;
    border: 1px solid transparent;
    border-radius: 999px;
    background: var(--other-day-bg);
    color: var(--text);
    font-size: 0.8rem;
    font-weight: 600;
    white-space: nowrap;
  }

  .today {
    background: var(--accent);
    color: var(--on-accent);
  }

  .warning {
    border-color: var(--warn-border);
    background: var(--warn-bg);
    color: var(--warn);
  }

  .small {
    padding: 0 0.4rem;
    font-size: 0.75rem;
  }
</style>
