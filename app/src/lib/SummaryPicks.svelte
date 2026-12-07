<script module lang="ts">
  // One row a variation, or one row an item with its variations folded under it; the choice stays
  // while the app runs.
  const views = ["variants", "items"] as const;
  const shown = $state<{ view: (typeof views)[number] }>({ view: "variants" });
</script>

<script lang="ts">
  // The units per item, sorted by the head clicked, in columns as Search's items: the units, the
  // item's name, its variation. One row a variation: the name heads the rows of its variations. One
  // row an item: its units over every variation, which open under it. A long list is drawn in steps.
  import { SvelteSet } from "svelte/reactivity";
  import { texts } from "../texts";
  import type { Pick, PickKey, Sort } from "./api/summary";
  import Icon from "./Icon.svelte";
  import SortHead from "./SortHead.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { grouped } from "./summaryFigures";
  import { named, pickGroups } from "./summaryPicks";
  import { Steps, nearEnd } from "./steps.svelte";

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
  const steps = new Steps();
  const groups = $derived(pickGroups(rows, sort));
  const open = new SvelteSet<string>();
  const count = $derived(shown.view === "variants" ? rows.length : groups.length);
  // The items of more than one variation: their pick of no variation says so.
  const several = $derived(new Set(groups.filter((group) => group.variants.length > 1).map((group) => group.name)));

  const toggle = (name: string) => (open.has(name) ? open.delete(name) : open.add(name));
</script>

<!-- A pick's variation; an item's pick of no variation beside its others says so. -->
{#snippet variant(text: string, others: boolean)}
  <td class="variant" class:none={!text}>{text || (others ? words.noVariant : "")}</td>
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
        <th class="num units">
          <SortHead label={words.columns.units} key="units" {sort} title={words.sortBy(words.columns.units)} {onSort} />
        </th>
        <th class="name">
          <SortHead label={words.columns.item} key="item" {sort} title={words.sortBy(words.columns.item)} {onSort} />
        </th>
        <th>{words.columns.variant}</th>
      </tr>
    </thead>
    {#if shown.view === "variants"}
      <tbody>
        {#each rows.slice(0, steps.shown) as pick, i (i)}
          {@const first = named(rows, i)}
          <tr class:same={!first}>
            <td class="num units">{grouped(pick.units)}</td>
            <td class="name">{first ? pick.name : ""}</td>
            {@render variant(pick.variant, several.has(pick.name))}
          </tr>
        {/each}
      </tbody>
    {:else}
      {#each groups.slice(0, steps.shown) as group (group.name)}
        {@const many = group.variants.length > 1}
        {@const opened = many && open.has(group.name)}
        <tbody class:opened>
          <tr>
            <td class="num units">{grouped(group.units)}</td>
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
            {:else}
              {@render variant(group.variants[0].variant, false)}
            {/if}
          </tr>
          {#if opened}
            {#each group.variants as pick, i (i)}
              <tr class="sub">
                <td class="num units">{grouped(pick.units)}</td>
                <td></td>
                {@render variant(pick.variant, true)}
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
  .units {
    width: 5rem;
  }

  td.units {
    font-weight: 600;
  }

  /* The name's column as wide as a long name, so the variation follows it on a wide window; the
     variation muted, as on Search. */
  .name {
    width: 26rem;
  }

  .variant {
    color: var(--text-muted);
  }

  .variant.none {
    color: var(--text-faint);
  }

  /* The variations of one item read as one block: no rule between them. */
  tr:has(+ tr.same) td {
    border-bottom-color: transparent;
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
    align-self: center;
    color: var(--text-faint);
    transition: transform 0.1s;
  }

  .disclose.open :global(svg) {
    transform: rotate(90deg);
  }

  .lone {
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

  tr.sub td.units {
    color: var(--text-muted);
    font-weight: 400;
  }

  .more {
    height: 1px;
  }
</style>
