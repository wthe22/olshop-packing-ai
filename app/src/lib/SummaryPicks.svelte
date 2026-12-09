<script module lang="ts">
  // One row a variation, or one row an item with its variations folded under it; the choice stays
  // while the app runs.
  const views = ["variants", "items"] as const;
  const shown = $state<{ view: (typeof views)[number] }>({ view: "variants" });
</script>

<script lang="ts">
  // The units per item, sorted by the head clicked: each item a line of its units and its name, and
  // under the name its variations side by side, each with its own units. One row an item: the lines
  // alone, an item's variations opened under it on a press. A long list is drawn in steps.
  import { SvelteSet } from "svelte/reactivity";
  import { texts } from "../texts";
  import type { Pick, PickKey, Sort } from "./api/summary";
  import Icon from "./Icon.svelte";
  import SortHead from "./SortHead.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { grouped } from "./summaryFigures";
  import { type PickGroup, pickGroups } from "./summaryPicks";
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

  const toggle = (name: string) => (open.has(name) ? open.delete(name) : open.add(name));
  // An item of one pick: its line says it all, its variation a tag beside its name.
  const lone = (group: PickGroup) => (group.variants.length === 1 ? group.variants[0] : null);
</script>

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
  <div class="item heads">
    <span class="units">
      <SortHead label={words.columns.units} key="units" {sort} title={words.sortBy(words.columns.units)} {onSort} />
    </span>
    <span>
      <SortHead label={words.columns.item} key="item" {sort} title={words.sortBy(words.columns.item)} {onSort} />
    </span>
  </div>
  <ul>
    {#each groups.slice(0, steps.shown) as group (group.name)}
      {@const many = group.variants.length > 1}
      {@const folding = shown.view === "items" && many}
      {@const opened = !folding || open.has(group.name)}
      <li class="item">
        <span class="units">{grouped(group.units)}</span>
        <span class="name" class:aligned={shown.view === "items" && !many}>
          {#if folding}
            <button
              class="disclose"
              class:open={opened}
              aria-expanded={opened}
              title={opened ? words.hideVariants : words.showVariants}
              onclick={() => toggle(group.name)}><Icon name="chevron" size={14} />{group.name}</button
            >
            <span class="aside">{words.variants(group.variants.length)}</span>
          {:else}
            <span class="label">{group.name}</span>
            {#if lone(group)?.variant}<span class="tag">{lone(group)?.variant}</span>{/if}
          {/if}
        </span>
        {#if opened && !lone(group)}
          <ul class="picks">
            {#each group.variants as pick, i (i)}
              <li class="pick">
                <span class="pick-units">{grouped(pick.units)}</span>
                <span class="variant" class:none={!pick.variant}>{pick.variant || words.noVariant}</span>
              </li>
            {/each}
          </ul>
        {/if}
      </li>
    {/each}
  </ul>
  {#if groups.length > steps.shown}
    {#key steps.shown}<div class="more" use:nearEnd={steps.more}></div>{/key}
  {/if}
</SummaryCard>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Each item: its units in a column of their own, its name, and its variations under the name. */
  .item {
    display: grid;
    grid-template-columns: 4.5rem minmax(0, 1fr);
    column-gap: 0.9rem;
    align-items: baseline;
    padding: 0.45rem 0.75rem;
    border-bottom: 1px solid var(--border-soft);
  }

  ul > .item:last-child {
    border-bottom: none;
  }

  /* The heads, small and faint, as the card's column heads. */
  .heads {
    padding-block: 0.35rem;
    border-bottom-color: var(--border);
    color: var(--text-faint);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .units {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .item:not(.heads) > .units,
  .name {
    font-weight: 600;
  }

  .name {
    overflow-wrap: anywhere;
  }

  /* The items alone: a name without a chevron stands in line with the names after one. */
  .aligned {
    padding-left: calc(14px + 0.3rem);
  }

  .aside {
    margin-left: 0.6rem;
    color: var(--text-muted);
    font-weight: 400;
  }

  /* The variations side by side, each in a box with its own units, as wide as the room lets. */
  .picks {
    grid-column: 2;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: 0.35rem;
    margin-top: 0.35rem;
  }

  .pick,
  .tag {
    border: 1px solid var(--border-soft);
    border-radius: var(--radius);
    background: var(--surface-2);
  }

  .pick {
    display: flex;
    align-items: baseline;
    gap: 0.6rem;
    padding: 0.2rem 0.6rem;
  }

  /* A tag stays whole: past the line's end it starts the next line. */
  .tag {
    display: inline-block;
    margin-block: -0.15rem;
    margin-left: 0.6rem;
    padding: 0.05rem 0.5rem;
    font-weight: 400;
  }

  .pick-units {
    min-width: 2.2rem;
    text-align: right;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .variant {
    overflow-wrap: anywhere;
  }

  .variant.none {
    color: var(--text-faint);
  }

  /* An item that opens: its name a button with the chevron before it. */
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

  .more {
    height: 1px;
  }
</style>
