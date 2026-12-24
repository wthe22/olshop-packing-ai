<script lang="ts">
  // Reprint (ui/reprint.md): the pages of a group PDF that did not print properly, printed again until each
  // one did. The open date's group PDFs at the left; beside them the one picked: a page of it to look at,
  // found by its label, the box pages are typed in, a chip for each page or range with the × that takes it
  // off, and **Print**. The state is `reprint.svelte.ts`. Leaving asks first while a chip is left.
  import { untrack } from "svelte";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
  import Overlay from "./Overlay.svelte";
  import PagePreview from "./PagePreview.svelte";
  import PickList from "./PickList.svelte";
  import { ReprintState } from "./reprint.svelte";
  import type { Shell } from "./shell.svelte";

  let { shell }: { shell: Shell } = $props();

  const list = untrack(() => new ReprintState(shell));
  const words = texts.reprint;
  let box = $state<HTMLInputElement>();

  const add = (event: SubmitEvent) => {
    event.preventDefault();
    list.add();
    box?.focus();
  };
</script>

<Overlay title={words.title(shell.day)} width="var(--panel-wide)" onClose={list.close}>
  <div class="split">
    <PickList label={words.pdfs} groups={list.groups} open={list.file} addLabel={words.add} onPick={list.pick} />
    {#if list.pdf}
      <div class="form-card">
        <div class="head">
          <span class="group-code">{list.pdf.code}</span>
          <b class="name">{list.pdf.name}</b>
          <span class="count">{words.pageCount(list.pdf.pages)}</span>
        </div>
        <div class="parts">
          {#key list.file}
            <PagePreview
              finder={list.finder}
              pages={list.pdf.pages}
              listed={list.isListed}
              onAdd={list.addShown}
              onOpen={list.openShown}
            />
          {/key}
          <div class="pages">
            <form onsubmit={add}>
              <label for="reprint-pages">{words.pages}</label>
              <input
                id="reprint-pages"
                autocomplete="off"
                placeholder={words.example}
                aria-invalid={list.why !== null}
                bind:value={list.typed}
                bind:this={box}
              />
              <button type="submit" disabled={list.typed.trim() === ""}>{words.add}</button>
            </form>
            {#if list.why}<p class="why" role="alert">{list.why}</p>{/if}
            {#if list.ranges.length > 0}
              <ul>
                {#each list.ranges as range (range.first)}
                  {@const { first, last } = range}
                {@const text = words.range(first, last)}
                  <li>
                    <button class="link" title={words.showPage(first)} onclick={() => list.finder.show(first)}
                      >{text}</button
                    >
                    <!-- The next chip moves under the pointer: a double click takes one off, not two. -->
                    <button
                      class="icon"
                      title={words.remove(text)}
                      aria-label={words.remove(text)}
                      onclick={({ detail }) => detail < 2 && list.remove(range)}><Icon name="close" size={16} /></button
                    >
                  </li>
                {/each}
              </ul>
              <p class="how-to">{words.howTo}</p>
            {/if}
          </div>
        </div>
        <div class="foot">
          <span>{words.left(list.left)}</span>
          <span class="grow"></span>
          <button class="primary" disabled={list.off} onclick={list.print}>{words.print}</button>
        </div>
      </div>
    {:else}
      <p class="pick">{words.pick}</p>
    {/if}
  </div>
</Overlay>

<style>
  /* The list beside what is picked in it, as the Shops page's accounts. */
  .split {
    display: grid;
    grid-template-columns: minmax(11rem, 16rem) minmax(0, 1fr);
    align-items: start;
    gap: 1rem;
  }

  .name {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .count {
    flex: none;
    margin-left: auto;
    color: var(--text-muted);
  }

  /* The page to look at, then the pages to reprint. */
  .parts {
    display: flex;
    gap: 1.25rem;
    padding: 0.9rem 1rem 1rem;
  }

  .pages {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 0.5rem;
    min-width: 0;
  }

  form {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  input {
    flex: 1;
    min-width: 0;
  }

  p {
    margin: 0;
  }

  .why {
    color: var(--danger);
    font-size: 0.9rem;
  }

  .how-to,
  .pick {
    color: var(--text-muted);
  }

  .how-to {
    font-size: 0.9rem;
  }

  .pick {
    padding: 0.5rem 0;
  }

  /* A chip for each page or range: its numbers, then its ×. */
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin: 0.4rem 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.15rem 0.25rem 0.15rem 0.7rem;
    border-radius: var(--radius);
    background: var(--chip);
    color: var(--chip-text);
    font-size: 1.05rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  li button,
  li button.link {
    color: inherit;
    font: inherit;
  }
</style>
