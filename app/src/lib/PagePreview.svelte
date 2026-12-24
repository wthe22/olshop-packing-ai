<script lang="ts">
  // One page of the group PDF picked on Reprint (ui/reprint.md), to be sure it is the right one: the box that
  // finds it by an Order ID or a tracking ID, or a part of one; the page before, the page after and **Add**;
  // its IDs as saved; and the page drawn whole, which opens the PDF there in the viewer. The state is
  // `pageFinder.svelte.ts`.
  import { onMount } from "svelte";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
  import type { PageFinder } from "./pageFinder.svelte";

  let {
    finder,
    pages,
    listed,
    onAdd,
    onOpen,
  }: {
    finder: PageFinder;
    // How many pages the PDF has.
    pages: number;
    // The page shown is in the list already.
    listed: boolean;
    onAdd: () => void;
    onOpen: () => void;
  } = $props();

  const words = texts.reprint;
  let box = $state<HTMLInputElement>();

  onMount(() => box?.focus());

  // A chip far down a long list was pressed: its page's number and IDs come back into view.
  $effect(() => {
    if (finder.page) box?.scrollIntoView?.({ block: "nearest" });
  });

  // The cursor goes back to the box, what is typed selected, for the next label.
  const again = () => {
    box?.focus();
    box?.select();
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
</script>

<div class="preview">
  <form onsubmit={next}>
    <input
      autocomplete="off"
      aria-label={words.find}
      placeholder={words.find}
      bind:value={finder.typed}
      bind:this={box}
      oninput={finder.find}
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
    <button
      class="icon before"
      title={words.before}
      aria-label={words.before}
      disabled={finder.page <= 1}
      onclick={() => finder.show(finder.page - 1)}><Icon name="chevron" /></button
    >
    <span class="number">{words.page(finder.page)}</span>
    <button
      class="icon"
      title={words.after}
      aria-label={words.after}
      disabled={finder.page >= pages}
      onclick={() => finder.show(finder.page + 1)}><Icon name="chevron" /></button
    >
    <button
      class="add"
      disabled={listed || finder.missed}
      title={listed ? words.listed(finder.page) : undefined}
      aria-label={words.addPage(finder.page)}
      onclick={add}>{words.add}</button
    >
  </div>
  <div class="ids">
    <span>{finder.order?.order_id}</span>
    <span class="tracking">{finder.order?.tracking_id}</span>
    {#if finder.order && finder.order.first_page !== finder.order.last_page}
      <span class="label-pages">{words.labelPages(finder.order.first_page, finder.order.last_page)}</span>
    {/if}
  </div>
  <button
    class="page"
    class:failed={finder.failed}
    title={words.openPage(finder.page)}
    aria-label={words.openPage(finder.page)}
    onclick={onOpen}
  >
    {#if finder.picture}<img src={finder.picture} alt="" />{:else if finder.failed}{words.notDrawn(finder.page)}{/if}
  </button>
</div>

<style>
  /* As wide as the page, which is as tall as the window has room for. What is pressed stands over it, so on a
     low window only the page's foot is scrolled to; beside a long list of chips it scrolls along. */
  .preview {
    position: sticky;
    top: 0;
    display: flex;
    flex: none;
    flex-direction: column;
    align-self: flex-start;
    gap: 0.5rem;
    width: clamp(19rem, (100vh - 26.5rem) * 0.71, 27rem);
  }

  form {
    position: relative;
  }

  input {
    width: 100%;
    padding-right: 4rem;
    scroll-margin: 1rem;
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

  /* The whole label on the white it is printed on; the same box while it is drawn, so nothing moves. */
  .page {
    aspect-ratio: 298 / 420;
    padding: 0;
    overflow: hidden;
    border: 1px solid var(--border);
    background: #ffffff;
  }

  .page.failed {
    background: var(--surface-2);
    color: var(--text-muted);
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .ids {
    display: flex;
    flex-wrap: wrap;
    gap: 0 0.75rem;
    min-height: 1.45rem;
    font-size: 0.9rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    user-select: text;
  }

  .tracking,
  .label-pages {
    color: var(--text-muted);
  }

  .label-pages {
    font-weight: 400;
  }

  .steps {
    display: flex;
    align-items: center;
    gap: 0.25rem;
  }

  /* Room for *Page 402*, so the buttons stand still. */
  .number {
    min-width: 4.5rem;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }

  .before :global(svg) {
    transform: rotate(180deg);
  }

  .add {
    margin-left: 0.5rem;
  }
</style>
