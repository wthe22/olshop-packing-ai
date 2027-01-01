<script lang="ts">
  // Finding a page of the group PDF picked on Reprint (ui/reprint.md): the box for an Order ID or a tracking
  // ID, or a part of one; the first page, the page before, the page after, also by the keys ← and →, and the last, the number of the page
  // shown, a box to go to another, and **Add**; and its IDs, as saved. The page itself is drawn beside it
  // (`PagePreview`). The state is `pageFinder.svelte.ts`.
  import { onMount } from "svelte";
  import { texts } from "../texts";
  import { confirmBox } from "./confirm.svelte";
  import Icon from "./Icon.svelte";
  import { inFront } from "./Overlay.svelte";
  import type { PageFinder } from "./pageFinder.svelte";

  let {
    finder,
    pages,
    listed,
    onAdd,
  }: {
    finder: PageFinder;
    // How many pages the PDF has.
    pages: number;
    // The page shown is in the list already.
    listed: boolean;
    onAdd: () => void;
  } = $props();

  const words = texts.reprint;
  let box = $state<HTMLInputElement>();

  onMount(() => box?.focus());

  // The box last typed in, the one above or the number: the cursor goes back to it, what is typed selected, for
  // the next label.
  let last: HTMLInputElement | undefined;
  const again = () => {
    const to = last ?? box;
    to?.focus();
    to?.select();
  };

  const next = (event: SubmitEvent) => {
    event.preventDefault();
    finder.next();
    again();
  };

  const add = () => {
    onAdd();
    again();
  };

  // ← and → do what ‹ and › do. Not in a box, where they move the caret, nor under a question or another screen.
  const front = inFront();
  const turn = (event: KeyboardEvent) => {
    const step = event.key === "ArrowLeft" ? -1 : event.key === "ArrowRight" ? 1 : 0;
    const plain = !(event.altKey || event.ctrlKey || event.metaKey || event.shiftKey);
    if (step === 0 || !plain || event.defaultPrevented || event.target instanceof HTMLInputElement) return;
    const page = finder.page + step;
    if (!front() || confirmBox.question !== null || page < 1 || page > pages) return;
    event.preventDefault();
    finder.show(page);
  };
</script>

<svelte:window onkeydown={turn} />

{#snippet arrow(to: number, name: string, icon: "chevron" | "end", back: boolean)}
  <button
    class="icon"
    class:back
    title={name}
    aria-label={name}
    disabled={to === finder.page || to < 1 || to > pages}
    onclick={() => finder.show(to)}><Icon name={icon} /></button
  >
{/snippet}

<div class="find">
  <form class="search" onsubmit={next}>
    <input
      autocomplete="off"
      aria-label={words.find}
      placeholder={words.find}
      bind:value={finder.typed}
      bind:this={box}
      oninput={finder.find}
      onfocus={() => (last = box)}
    />
    <span class="said" role="status">
      {#if finder.missed}
        <span class="missed">{words.notHere}</span>
      {:else if finder.nth}
        <button class="link" title={words.nextFound}>{finder.nth}</button>
      {/if}
    </span>
  </form>
  <div class="steps">
    <span class="pair">
      {@render arrow(1, words.first, "end", true)}
      {@render arrow(finder.page - 1, words.before, "chevron", true)}
    </span>
    <form
      onsubmit={(event) => {
        event.preventDefault();
        finder.settle();
        again();
      }}
    >
      <input
        class="number"
        autocomplete="off"
        inputmode="numeric"
        aria-label={words.page}
        title={words.goTo}
        aria-invalid={finder.astray}
        value={finder.number ?? finder.page}
        oninput={({ currentTarget }) => finder.goTo(currentTarget.value, pages)}
        onblur={finder.settle}
        onfocus={({ currentTarget }) => {
          last = currentTarget;
          currentTarget.select();
        }}
      />
      {words.ofPages(pages)}
    </form>
    <span class="pair">
      {@render arrow(finder.page + 1, words.after, "chevron", false)}
      {@render arrow(pages, words.last, "end", false)}
    </span>
  </div>
  <div class="shown">
    <div class="ids" class:several={finder.order && finder.order.other_order_ids.length > 0}>
      <div>{finder.order?.order_id}</div>
      {#each finder.order?.other_order_ids ?? [] as id (id)}<div>{id}</div>{/each}
      <div class="tracking">
        <span>{finder.order?.tracking_id}</span>
        {#if finder.order && finder.order.first_page !== finder.order.last_page}
          <span class="label-pages">{words.labelPages(finder.order.first_page, finder.order.last_page)}</span>
        {/if}
      </div>
    </div>
    <button
      disabled={listed || finder.missed || finder.astray}
      title={listed ? words.isListed : undefined}
      aria-label={words.addPage(finder.page)}
      onclick={add}>{words.add}</button
    >
  </div>
</div>

<style>
  .find {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .search {
    position: relative;
  }

  .search input {
    width: 100%;
    padding-right: 4rem;
  }

  /* In the box's right end: *1 of 3*. */
  .said {
    position: absolute;
    right: 0.6rem;
    top: 50%;
    transform: translateY(-50%);
    background: var(--input-bg);
    color: var(--text-muted);
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }

  .said .link {
    color: inherit;
    font: inherit;
  }

  .missed {
    color: var(--danger);
  }

  /* The page shown: its IDs, and **Add** over the one of the pages typed. */
  .shown {
    display: flex;
    align-items: flex-start;
    gap: 0.5rem;
  }

  /* A line each, so what stands under them does not move from page to page; the rare label of two pages takes a
     third in a narrow window. */
  .ids {
    flex: 1;
    min-width: 0;
    min-height: 2.9rem;
    line-height: 1.45rem;
    font-size: 0.9rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    user-select: text;
  }

  .tracking {
    display: flex;
    flex-wrap: wrap;
    column-gap: 0.5rem;
    color: var(--text-muted);
  }

  .label-pages {
    font-weight: 400;
    white-space: nowrap;
  }

  .steps {
    display: flex;
    align-items: center;
    gap: 0.25rem;
  }

  .steps form {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .number {
    width: 2.9rem;
    padding-inline: 0.3rem;
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  .pair {
    display: inline-flex;
  }

  /* Its arrow, not the room around it, starts where the boxes start. */
  .pair:first-child {
    margin-left: -0.6rem;
  }

  .back :global(svg) {
    transform: rotate(180deg);
  }
</style>
