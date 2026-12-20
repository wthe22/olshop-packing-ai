<script lang="ts">
  // A part's order contents, each with its number, its items and its orders (with `shares`, their
  // share of all orders just before them, between the items and the number, as the Accounts' share
  // stands), sorted by the head clicked; a long list is drawn in steps. An item is a line as Search's: its quantity, its name and
  // its variation, each in its own column. A batch's group says the order of its labels under its
  // head, as the PDF does under its bar.
  import { texts } from "../texts";
  import type { ContentKey, ContentRow, Sort } from "./api/summary";
  import SortHead from "./SortHead.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { Steps, nearEnd } from "./steps.svelte";

  let {
    heading,
    right,
    labelOrder = null,
    rows,
    sort,
    onSort,
    shares = false,
  }: {
    heading: string;
    right: string;
    // `Labels: Read order`; none for a date's contents.
    labelOrder?: string | null;
    rows: ContentRow[];
    sort: Sort<ContentKey>;
    onSort: (key: ContentKey) => void;
    shares?: boolean;
  } = $props();

  const words = texts.summary;
  const steps = new Steps();
  const heads: [ContentKey, string][] = [
    ["number", words.columns.number],
    ["items", words.columns.items],
    ["orders", words.columns.orders],
  ];
  const total = $derived(rows.reduce((sum, row) => sum + row.orders, 0));
</script>

<SummaryCard {heading} {right}>
  {#if labelOrder}<p class="label-order">{labelOrder}</p>{/if}
  <table>
    <thead>
      <tr>
        {#each heads as [key, label] (key)}
          {#if key === "orders" && shares}<th class="share"></th>{/if}
          <th class:number={key === "number"} class:num={key === "orders"}>
            <SortHead {label} {key} {sort} title={words.sortBy(label)} {onSort} />
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each rows.slice(0, steps.shown) as row (row.number)}
        <tr>
          <td class="key number">{row.number}</td>
          <td>
            {#each row.items as item, i (i)}
              <div class="line">
                <span class="qty">×{item.quantity}</span>
                <span>{item.name}</span>
                <span class="variant">{item.variant}</span>
              </div>
            {/each}
          </td>
          {#if shares}<td class="share">{words.shareOf(row.orders, total)}</td>{/if}
          <td class="num">{row.orders.toLocaleString("en-US")}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  {#if rows.length > steps.shown}
    {#key steps.shown}<div class="more" use:nearEnd={steps.more}></div>{/key}
  {/if}
</SummaryCard>

<style>
  /* A long group code's number widens its column, whole on its line. */
  .number {
    width: 4.5rem;
    white-space: nowrap;
  }

  td.num {
    font-weight: 600;
  }

  /* The share right by its orders. */
  .share {
    width: 4.2rem;
    padding-right: 0;
  }

  .line {
    display: grid;
    grid-template-columns: 2.2rem minmax(0, 26rem) minmax(0, 1fr);
    gap: 0 0.75rem;
  }

  .qty {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .variant {
    color: var(--text-muted);
  }

  .more {
    height: 1px;
  }
</style>
