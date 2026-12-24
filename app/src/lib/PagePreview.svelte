<script lang="ts">
  // The page shown on Reprint (ui/reprint.md), drawn whole, to be sure it is the right one: as large as the
  // screen beside it leaves room for. A press opens the PDF there in the viewer. The state is
  // `pageFinder.svelte.ts`.
  import { texts } from "../texts";
  import type { PageFinder } from "./pageFinder.svelte";

  let { finder, onOpen }: { finder: PageFinder; onOpen: () => void } = $props();

  const words = texts.reprint;
</script>

<button
  class="page"
  class:failed={finder.failed}
  title={words.openPage(finder.page)}
  aria-label={words.openPage(finder.page)}
  onclick={onOpen}
>
  {#if finder.picture}<img src={finder.picture} alt="" />{:else if finder.failed}{words.notDrawn(finder.page)}{/if}
</button>

<style>
  /* The whole label on the white it is printed on, as wide as its column; the same box while it is drawn, so
     nothing moves. */
  .page {
    width: 100%;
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
</style>
