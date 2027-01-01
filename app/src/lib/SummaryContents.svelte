<script lang="ts">
  // A part's order contents, each with its number, its items and its orders (with `shares`, their
  // share of all orders just before them, between the items and the number, as the Accounts' share
  // stands), sorted by the head clicked; a long list is drawn in steps. A batch's group says the order
  // of its labels under its head, as the PDF does under its bar. Without `sort` its heads are words: a
  // group's contents opened on the Sort and Day screens (`ContentRuns`), which count labels.
  import { texts } from "../texts";
  import type { ContentKey, ContentRow, Sort } from "./api/summary";
  import ItemLines from "./ItemLines.svelte";
  import SortHead from "./SortHead.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { Steps, nearEnd } from "./steps.svelte";

  let {
    heading = null,
    right = null,
    labelOrder = null,
    rows,
    sort = null,
    onSort = () => {},
    shares = false,
  }: {
    heading?: string | null;
    right?: string | null;
    // `Labels: Read order`; none for a date's contents.
    labelOrder?: string | null;
    rows: ContentRow[];
    sort?: Sort<ContentKey> | null;
    onSort?: (key: ContentKey) => void;
    shares?: boolean;
  } = $props();

  const words = texts.summary;
  const steps = new Steps();
  const total = $derived(rows.reduce((sum, row) => sum + row.orders, 0));
</script>

{#snippet head(key: ContentKey, label: string)}
  {#if sort}<SortHead {label} {key} {sort} title={words.sort} {onSort} />{:else}{label}{/if}
{/snippet}

<SummaryCard {heading} {right}>
  {#if labelOrder}<p class="label-order">{labelOrder}</p>{/if}
  <table>
    <thead>
      <tr>
        <th class="number">{@render head("number", words.columns.number)}</th>
        <th>
          <div class="item-line">
            <span></span>
            <span>{@render head("items", words.columns.item)}</span>
            <span>{words.columns.variant}</span>
            <span>{words.columns.sku}</span>
          </div>
        </th>
        {#if shares}<th class="share"></th>{/if}
        <th class="num">{@render head("orders", sort ? words.columns.orders : words.columns.labels)}</th>
      </tr>
    </thead>
    <tbody>
      {#each rows.slice(0, steps.shown) as row (row.number)}
        <tr>
          <td class="key number">{row.number}</td>
          <td>
            {#if row.items.length === 0}<div class="item-line"><span></span><span class="none">{texts.plan.noContents}</span></div>{/if}
            <ItemLines items={row.items} />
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

  /* As wide whatever its numbers are, so the columns of one group's contents stand under another's. */
  .num {
    width: 5.5rem;
  }

  td.num {
    font-weight: 600;
    white-space: nowrap;
  }

  .none {
    color: var(--text-muted);
  }

  /* The share right by its orders. */
  .share {
    width: 4.2rem;
    padding-right: 0;
  }

  .more {
    height: 1px;
  }
</style>
