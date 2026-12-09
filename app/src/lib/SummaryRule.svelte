<script lang="ts">
  // The batch's sort rule as it saved it: the order of its labels under its head, as a group's,
  // then each group with its filter and the order of its own labels, faint when it has none. A group's
  // code has a cell of its own, so its name stands apart from it however long the code.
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
        <th class="group" colspan="2">{words.columns.group}</th>
        <th>{words.columns.filter}</th>
        <th class="labels">{words.columns.labelOrder}</th>
      </tr>
    </thead>
    <tbody>
      {#each groups as group (group.code)}
        <tr>
          <td class="key code">{group.code}</td>
          <td>{group.name}</td>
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

  /* As narrow as the widest code; the name's own padding stands it apart. */
  .code {
    width: 1%;
    padding-right: 0;
    white-space: nowrap;
  }

  .none {
    color: var(--text-faint);
  }
</style>
