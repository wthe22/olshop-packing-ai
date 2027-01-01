<script lang="ts">
  // Reprint (ui/reprint.md): the pages of a group PDF that did not print properly, printed again until each
  // one did. The open date's group PDFs at the left; in the middle the page shown, over the whole height; at
  // the right a page found by its label, the box pages are typed in, the arrows that go through the list and
  // the × that takes the page shown off it, a chip for each page or range with the × that takes it off, and **Print**,
  // which gives way to **Mark as done** once the list is empty. Nothing here scrolls but a list too long for its
  // room. The state is `reprint.svelte.ts`. Leaving asks first while a page is left.
  import { untrack } from "svelte";
  import { texts } from "../texts";
  import DayChip from "./DayChip.svelte";
  import Icon from "./Icon.svelte";
  import Overlay from "./Overlay.svelte";
  import PageFind from "./PageFind.svelte";
  import PagePreview from "./PagePreview.svelte";
  import PickList from "./PickList.svelte";
  import { ReprintState } from "./reprint.svelte";
  import type { Shell } from "./shell.svelte";

  let { shell }: { shell: Shell } = $props();

  const list = untrack(() => new ReprintState(shell));
  const words = texts.reprint;
  let box = $state<HTMLInputElement>();

  // The page as wide as its height lets it be, and a column at each side of it.
  const WIDTH = "calc(45rem + (100vh - 5.7rem) * 298 / 420)";

  const add = (event: SubmitEvent) => {
    event.preventDefault();
    list.add();
    box?.focus();
  };
</script>

<Overlay title={words.title(shell.day)} width={WIDTH} flush tall onClose={list.close}>
  {#snippet mark()}
    <DayChip day={shell.day} today={shell.today} />
  {/snippet}
  <div class="room">
    <div class="split">
      <div class="pdfs">
        <PickList label={words.pdfs} groups={list.groups} open={list.file} addLabel={words.add} onPick={list.pick} />
      </div>
      {#if list.pdf}
        <PagePreview finder={list.finder} onOpen={list.openShown} />
        <div class="form-card">
          <div class="part">
            <h3>{words.search}</h3>
            {#key list.file}
              <PageFind finder={list.finder} pages={list.pdf.pages} listed={list.isListed} onAdd={list.addShown} />
            {/key}
          </div>
          <div class="part pages">
            <h3>{words.toReprint}</h3>
            <form onsubmit={add}>
              <input
                autocomplete="off"
                aria-label={words.pages}
                placeholder={words.example}
                aria-invalid={list.why !== null}
                bind:value={list.typed}
                bind:this={box}
                oninput={() => (list.why = null)}
              />
              <button type="submit" disabled={list.typed.trim() === ""}>{words.add}</button>
            </form>
            {#if list.why}<p class="why" role="alert">{list.why}</p>{/if}
            {#if list.ranges.length > 0}
              <div class="steps">
                <button
                  class="icon before"
                  title={words.previous}
                  aria-label={words.previous}
                  disabled={list.before === null}
                  onclick={() => list.before !== null && list.finder.show(list.before)}><Icon name="chevron" /></button
                >
                <button
                  class="icon"
                  title={words.next}
                  aria-label={words.next}
                  disabled={list.after === null}
                  onclick={() => list.after !== null && list.finder.show(list.after)}><Icon name="chevron" /></button
                >
                <!-- The next page comes under the same button: a double click deletes one, not two. -->
                <button
                  class="icon"
                  disabled={!list.isListed || list.finder.missed || list.finder.astray}
                  title={list.isListed ? words.removePage : words.notListed}
                  aria-label={words.removePage}
                  onclick={({ detail }) => detail < 2 && list.removeShown()}><Icon name="close" /></button
                >
              </div>
              <ul>
                {#each list.ranges as range (range.first)}
                  {@const { first, last } = range}
                  {@const text = words.range(first, last)}
                  {@const shown = first <= list.finder.page && list.finder.page <= last}
                  <li class:shown>
                    <button
                      class="link"
                      title={first === last ? words.showPage : words.showFirst}
                      aria-current={shown ? "true" : undefined}
                      onclick={() => list.finder.show(first)}>{text}</button
                    >
                    <!-- The next chip moves under the pointer: a double click takes one off, not two. -->
                    <button
                      class="icon"
                      title={words.remove}
                      aria-label={words.removeLabel(text)}
                      onclick={({ detail }) => detail < 2 && list.remove(range)}><Icon name="close" size={14} /></button
                    >
                  </li>
                {/each}
              </ul>
            {/if}
          </div>
          <div class="foot">
            {#if list.left > 0}<span>{words.left(list.left)}</span>{/if}
            <span class="grow"></span>
            {#if list.isEmpty}
              <!-- **Mark as not done** comes under the same press: a double click marks, and does not take it back. -->
              <button
                class:primary={!list.pdf.printed}
                disabled={list.isLocked}
                title={list.isLocked ? words.locked : undefined}
                onclick={({ detail }) => detail < 2 && list.mark()}>{list.pdf.printed ? texts.day.unmark : texts.day.mark}</button
              >
            {:else}
              <button class="primary" disabled={shell.writing} onclick={list.print}>{words.print}</button>
            {/if}
          </div>
        </div>
      {:else}
        <p class="pick">{words.pick}</p>
      {/if}
    </div>
  </div>
</Overlay>

<style>
  .room {
    container-type: size;
    height: 100%;
  }

  /* The page takes the height, and the width that goes with it; then the list, as wide as its names but for
     a very long one; what is typed and pressed takes the rest. On a window too narrow for that the page gives way. */
  .split {
    --edge: 0.75rem;
    --page: min((100cqh - 2 * var(--edge)) * 298 / 420, 100cqw - 39.5rem);
    display: grid;
    grid-template-columns: fit-content(20rem) var(--page) minmax(15.2rem, 1fr);
    grid-template-rows: minmax(0, 1fr);
    align-items: start;
    column-gap: 1.5rem;
    height: 100%;
    padding: var(--edge) 1.25rem;
  }

  /* No taller than the screen: what is longer scrolls inside. */
  .pdfs,
  .form-card {
    display: flex;
    flex-direction: column;
    max-height: 100%;
  }

  .part {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding: 0.7rem 0.8rem 0.8rem;
  }

  h3 {
    margin: 0;
    font-size: 1rem;
    font-weight: 600;
  }

  /* Room for four rows of chips, or three and why nothing was added, so **Print** stands still. */
  .pages {
    min-height: 17.2rem;
    border-top: 1px solid var(--border-soft);
  }

  /* The rare label of two orders takes its line from that room. */
  .part:has(:global(.several)) + .pages {
    min-height: 15.75rem;
  }

  .form-card > .foot {
    padding-inline: 0.8rem;
  }

  .part:not(.pages),
  .foot,
  h3,
  form,
  p {
    flex: none;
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

  .pick {
    padding: 0.5rem 0;
    color: var(--text-muted);
  }

  /* Over the chips, whose rows come and go: the buttons stand still while the list is gone through. */
  .steps {
    display: flex;
    flex: none;
    align-items: center;
    gap: 0.25rem;
  }

  /* Its arrow, not the room around it, starts where the box starts, as the arrows of the PDF's pages. */
  .before {
    margin-left: -0.65rem;
  }

  .before :global(svg) {
    transform: rotate(180deg);
  }

  /* A chip for each page or range: its numbers, then its ×. */
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    min-height: 0;
    margin: 0.1rem 0 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  li {
    display: inline-flex;
    align-items: center;
    /* Room between the number and the ×, so a press on one never hits the other. */
    gap: 0.6rem;
    padding: 0.05rem 0.2rem 0.05rem 0.6rem;
    border-radius: var(--radius);
    background: var(--chip);
    color: var(--chip-text);
    font-size: 0.95rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  /* The chip of the page shown, marked as the PDF picked in the list; no larger, so no chip moves. */
  .shown {
    background: var(--accent-soft);
    box-shadow: inset 0 0 0 1px var(--accent);
    color: var(--text);
  }

  li button,
  li button.link {
    color: inherit;
    font: inherit;
  }

  li button.icon {
    padding: 0.25rem;
  }
</style>
