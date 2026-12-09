<script lang="ts">
  // The batch's sort rule as it saved it: the order of its labels under its head, as a group's,
  // then each group with its filter and the order of its own labels, faint when it has none.
  import { texts } from "../texts";
  import type { RuleGroup } from "./api/summary";
  import SummaryCard from "./SummaryCard.svelte";

  let { heading, labelOrder, groups }: { heading: string; labelOrder: string; groups: RuleGroup[] } =
    $props();

  const words = texts.summary;
</script>

<SummaryCard {heading}>
  <p class="label-order">{labelOrder}</p>
  <table>
    <thead>
      <tr>
        <th class="group">{words.columns.group}</th>
        <th>{words.columns.filter}</th>
        <th class="labels">{words.columns.labelOrder}</th>
      </tr>
    </thead>
    <tbody>
      {#each groups as group (group.code)}
        <tr>
          <td class="group"><span class="key code">{group.code}</span>{group.name}</td>
          <td class:none={group.filter === null}>{group.filter ?? words.everyOrderLeft}</td>
          <td class="labels" class:none={group.label_order === null}>{group.label_order ?? words.asRule}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</SummaryCard>

<style>
  .group {
    width: 25%;
  }

  .labels {
    width: 35%;
  }

  .code {
    display: inline-block;
    min-width: 1.6rem;
  }

  .none {
    color: var(--text-faint);
  }
</style>
