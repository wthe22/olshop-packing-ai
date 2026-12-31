<script module lang="ts">
  import { getContext } from "svelte";

  // The overlays open, the newest last: it is drawn on top, and Escape closes only it.
  const opened: symbol[] = [];
  const FRONT = Symbol();

  // For a part of an overlay that takes a key of its own: whether its overlay is the one on top, so the key is not
  // taken under another.
  export const inFront = () => getContext<() => boolean>(FRONT);
</script>

<script lang="ts">
  // A screen that opens over the current one and closes back to it (the close button, a click beside it, or
  // Escape). The body is the screen's own content; `mark` stands right after the title; `actions` are
  // buttons in the head before the close button; a `flush` body has no margin, for a frame that fills it; a
  // `width` (a CSS length) centres a narrower panel; a `tall` one takes the window's whole height, the
  // bar's too, for a picture that needs it. A title too long for the head is cut short with an ellipsis,
  // the whole of it on hover. One that is not `noted` tells of an unfinished change in its own body. One overlay may open over another (the PDF viewer over Search).
  import { onDestroy, setContext, type Snippet } from "svelte";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
  import UnfinishedNote from "./UnfinishedNote.svelte";

  let {
    title,
    onClose,
    mark,
    actions,
    flush = false,
    tall = false,
    noted = true,
    width,
    children,
  }: {
    title: string;
    onClose: () => void;
    mark?: Snippet;
    actions?: Snippet;
    flush?: boolean;
    tall?: boolean;
    noted?: boolean;
    width?: string;
    children: Snippet;
  } = $props();

  // Whether the title is cut short, looked at when the pointer comes over it.
  let cut = $state(false);
  const look = (event: PointerEvent & { currentTarget: HTMLElement }) => {
    cut = event.currentTarget.scrollWidth > event.currentTarget.clientWidth;
  };

  const me = Symbol();
  const layer = opened.length;
  opened.push(me);
  onDestroy(() => opened.splice(opened.indexOf(me), 1));
  setContext(FRONT, () => opened.at(-1) === me);
</script>

<svelte:window onkeydown={(event) => event.key === "Escape" && opened.at(-1) === me && onClose()} />

<div class="backdrop" role="presentation" style:--layer={layer} onclick={onClose}></div>
<div
  class="panel"
  class:sized={width !== undefined}
  class:tall
  role="dialog"
  aria-label={title}
  style:--layer={layer}
  style:--width={width}
>
  <header>
    <h2 title={cut ? title : undefined} onpointerenter={look}>{title}</h2>
    {@render mark?.()}
    {#if noted}<UnfinishedNote />{/if}
    <span class="grow"></span>
    {#if actions}
      <span class="actions">{@render actions()}</span>
    {/if}
    <button class="icon" title={texts.nav.close} aria-label={texts.nav.close} onclick={onClose}
      ><Icon name="close" /></button
    >
  </header>
  <div class="body" class:flush>
    {@render children()}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: var(--backdrop);
    z-index: calc(10 + 2 * var(--layer));
  }

  /* Closer to the window's edges on a small screen, so the screen keeps its room. */
  .panel {
    --side: clamp(0.6rem, 2.5vw, 2.5rem);
    position: fixed;
    inset: 3.6rem var(--side) clamp(0.6rem, 2.5vw, 2rem);
    display: flex;
    flex-direction: column;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-lg);
    z-index: calc(11 + 2 * var(--layer));
    overflow: hidden;
  }

  header {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 0.45rem 0.75rem 0.45rem 1.25rem;
    border-bottom: 1px solid var(--border);
    background: var(--header-bg);
  }

  /* Its left and right edges stay; the margins centre it, no wider than the window allows. */
  .panel.sized {
    width: min(var(--width), calc(100vw - 2 * var(--side)));
    margin-inline: auto;
  }

  .panel.tall {
    --side: 0.6rem;
    inset-block: 0.6rem;
  }

  h2 {
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font-size: 1.1rem;
    font-weight: 700;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .grow {
    flex: 1;
  }

  .actions {
    display: flex;
    flex: none;
    gap: 0.5rem;
  }

  /* The scroll bar's room kept on both sides, so the cards stand in the middle and keep their edges whether
     the page scrolls or not; with it, the side margin is the head's. */
  .body {
    flex: 1;
    overflow: auto;
    padding: 1rem var(--overlay-side);
    scrollbar-gutter: stable both-edges;
  }

  .body.flush {
    overflow: hidden;
    padding: 0;
    scrollbar-gutter: auto;
  }
</style>
