<script module lang="ts">
  // One row a variation, or one row an item with its variations folded under it; the choice stays
  // while the app runs.
  const views = ["variants", "items"] as const;
  const shown = $state<{ view: (typeof views)[number] }>({ view: "variants" });
</script>

<script lang="ts">
  // The units per item, sorted by the head clicked: the item's name, its variation, its Seller SKU, then
  // its units at the right end, as the order contents' orders under them. One row a variation, each row
  // with its item's name, so a row reads on its own in any sort. One row an item: its units over every
  // variation, which open under its name, each variation indented in the name's column. With `shares`,
  // each row's units have their share of all units just before them. A long list is drawn in steps.
  import { SvelteSet } from "svelte/reactivity";
  import { texts } from "../texts";
  import type { Pick, PickKey, Sort } from "./api/summary";
  import Icon from "./Icon.svelte";
  import SortHead from "./SortHead.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { grouped } from "./summaryFigures";
  import { pickGroups } from "./summaryPicks";
  import { Steps, nearEnd } from "./steps.svelte";

  let {
    heading,
    rows,
    sort,
    onSort,
    shares = false,
  }: {
    heading: string;
    rows: Pick[];
    sort: Sort<PickKey>;
    onSort: (key: PickKey) => void;
    shares?: boolean;
  } = $props();

  const words = texts.summary;
  const steps = new Steps();
  const groups = $derived(pickGroups(rows, sort));
  const open = new SvelteSet<string>();
  const count = $derived(shown.view === "variants" ? rows.length : groups.length);
  // The items of more than one variation: their pick of no variation says so.
  const several = $derived(new Set(groups.filter((group) => group.variants.length > 1).map((group) => group.name)));

  const total = $derived(rows.reduce((sum, pick) => sum + pick.units, 0));

  const toggle = (name: string) => (open.has(name) ? open.delete(name) : open.add(name));
</script>

<!-- A row's units at its end, their share of all before them when shown. -->
{#snippet units(n: number)}
  {#if shares}<td class="share">{words.shareOf(n, total)}</td>{/if}
  <td class="num units">{grouped(n)}</td>
{/snippet}

<!-- A pick's variation; an item's pick of no variation beside its others says so. -->
{#snippet variant(text: string, others: boolean)}
  <td class="variant" class:none={!text}>{text || (others ? words.noVariant : "")}</td>
{/snippet}

{#snippet sku(code: string | null)}
  <td class="code">{#if code}<span class="sku">{code}</span>{/if}</td>
{/snippet}

<SummaryCard {heading}>
  {#snippet tools()}
    <div class="segmented small" role="radiogroup" aria-label={words.pickView}>
      {#each views as view (view)}
        <button
          role="radio"
          aria-checked={shown.view === view}
          class:chosen={shown.view === view}
          onclick={() => (shown.view = view)}>{words.pickViews[view]}</button
        >
      {/each}
    </div>
  {/snippet}
  <table>
    <thead>
      <tr>
        <th class="name">
          <SortHead label={words.columns.item} key="item" {sort} title={words.sortBy(words.columns.item)} {onSort} />
        </th>
        <th>{words.columns.variant}</th>
        <th class="code">{words.columns.sku}</th>
        {#if shares}<th class="share"></th>{/if}
        <th class="num units">
          <SortHead label={words.columns.units} key="units" {sort} title={words.sortBy(words.columns.units)} {onSort} />
        </th>
      </tr>
    </thead>
    {#if shown.view === "variants"}
      <tbody>
        {#each rows.slice(0, steps.shown) as pick, i (i)}
          <tr>
            <td class="name">{pick.name}</td>
            {@render variant(pick.variant, several.has(pick.name))}
            {@render sku(pick.sku)}
            {@render units(pick.units)}
          </tr>
        {/each}
      </tbody>
    {:else}
      {#each groups.slice(0, steps.shown) as group (group.name)}
        {@const many = group.variants.length > 1}
        {@const opened = many && open.has(group.name)}
        <tbody class:opened>
          <tr>
            <td class="name">
              {#if many}
                <button
                  class="disclose"
                  class:open={opened}
                  aria-expanded={opened}
                  title={opened ? words.hideVariants : words.showVariants}
                  onclick={() => toggle(group.name)}><Icon name="chevron" size={14} />{group.name}</button
                >
              {:else}
                <span class="lone">{group.name}</span>
              {/if}
            </td>
            {#if many}
              <td class="variant count">{words.variants(group.variants.length)}</td>
              <td></td>
            {:else}
              {@render variant(group.variants[0].variant, false)}
              {@render sku(group.variants[0].sku)}
            {/if}
            {@render units(group.units)}
          </tr>
          {#if opened}
            {#each group.variants as pick, i (i)}
              <tr class="sub">
                <td class="variant branch" class:none={!pick.variant}>{pick.variant || words.noVariant}</td>
                <td></td>
                {@render sku(pick.sku)}
                {@render units(pick.units)}
              </tr>
            {/each}
          {/if}
        </tbody>
      {/each}
    {/if}
  </table>
  {#if count > steps.shown}
    {#key steps.shown}<div class="more" use:nearEnd={steps.more}></div>{/key}
  {/if}
</SummaryCard>

<style>
  /* As wide as the order contents' orders, so the two stand under each other. */
  .units {
    width: 5.5rem;
  }

  td.units {
    font-weight: 600;
  }

  /* The share right by its units. */
  .share {
    width: 4.2rem;
    padding-right: 0;
  }

  /* The name's share of the card: most long names and variations each stay on one line. The variation
     is muted, as on Search. */
  .name {
    width: 45%;
  }

  .variant {
    color: var(--text-muted);
  }

  /* As wide as the order contents' SKUs. */
  .code {
    width: 13rem;
  }

  /* A narrow card shares its width out, so a variation keeps its words whole. */
  @container parts (max-width: 60rem) {
    .name {
      width: 38%;
    }
  }

  .variant.none {
    color: var(--text-faint);
  }

  /* An item that opens: its name a button with the chevron before it; a name that does not open
     stands where a chevron's name starts. */
  .disclose {
    display: inline-flex;
    align-items: baseline;
    gap: 0.3rem;
    padding: 0;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }

  .disclose:hover:not(:disabled) {
    border: none;
    background: none;
    color: var(--accent-text);
  }

  .disclose :global(svg) {
    flex: none;
    /* On the middle of the name's first line, however many it takes. */
    align-self: flex-start;
    margin-top: calc((1lh - 14px) / 2);
    color: var(--text-faint);
    transition: transform 0.1s;
  }

  .disclose.open :global(svg) {
    transform: rotate(90deg);
  }

  /* An opened item's variations under its name, indented as its sub items. */
  td.branch {
    padding-left: calc(0.75rem + 14px + 0.3rem + 0.7rem);
  }

  .lone {
    display: block;
    padding-left: calc(14px + 0.3rem);
  }

  td.count {
    color: var(--text-muted);
  }

  /* An opened item's variations: their units plain, on a faint shade to the next item. */
  tbody.opened tr:not(:last-child) td {
    border-bottom-color: transparent;
  }

  tr.sub td {
    background: var(--surface-2);
  }

  /* A SKU's chip stands out from that shade. */
  tr.sub .sku {
    background: var(--surface);
  }

  tr.sub td.units {
    color: var(--text-muted);
    font-weight: 400;
  }

  .more {
    height: 1px;
  }
</style>
