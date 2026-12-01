<script lang="ts">
  // A part's order contents, each with its number, its items and its orders, sorted by the head
  // clicked.
  import { texts } from "../texts";
  import type { ContentKey, ContentRow, Sort } from "./api/summary";
  import SortHead from "./SortHead.svelte";
  import SummaryCard from "./SummaryCard.svelte";

  let {
    heading,
    right,
    rows,
    sort,
    onSort,
  }: {
    heading: string;
    right: string;
    rows: ContentRow[];
    sort: Sort<ContentKey>;
    onSort: (key: ContentKey) => void;
  } = $props();

  const words = texts.summary;
  const heads: [ContentKey, string][] = [
    ["number", words.columns.number],
    ["items", words.columns.items],
    ["orders", words.columns.orders],
  ];
</script>

<SummaryCard {heading} {right}>
  <table>
    <thead>
      <tr>
        {#each heads as [key, label] (key)}
          <th class:number={key === "number"} class:num={key === "orders"}>
            <SortHead {label} {key} {sort} title={words.sortBy(label)} {onSort} />
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each rows as row (row.number)}
        <tr>
          <td class="key number">{row.number}</td>
          <td>
            {#each row.items as item, i (i)}<div>{item}</div>{/each}
          </td>
          <td class="num">{row.orders}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</SummaryCard>

<style>
  .number {
    width: 4.5rem;
  }

  td.num {
    font-weight: 600;
  }
</style>
