<script lang="ts">
  // The units to take from stock per item, sorted by the head clicked.
  import { texts } from "../texts";
  import type { Pick, PickKey, Sort } from "./api/summary";
  import SortHead from "./SortHead.svelte";
  import SummaryCard from "./SummaryCard.svelte";

  let {
    heading,
    rows,
    sort,
    onSort,
  }: {
    heading: string;
    rows: Pick[];
    sort: Sort<PickKey>;
    onSort: (key: PickKey) => void;
  } = $props();

  const words = texts.summary;
</script>

<SummaryCard {heading}>
  <table>
    <thead>
      <tr>
        <th class="num units">
          <SortHead label={words.columns.units} key="units" {sort} title={words.sortBy(words.columns.units)} {onSort} />
        </th>
        <th>
          <SortHead label={words.columns.item} key="item" {sort} title={words.sortBy(words.columns.item)} {onSort} />
        </th>
      </tr>
    </thead>
    <tbody>
      {#each rows as pick, i (i)}
        <tr>
          <td class="num units">{pick.units}</td>
          <td>{pick.item}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</SummaryCard>

<style>
  .units {
    width: 5rem;
  }

  td.units {
    font-weight: 600;
  }
</style>
