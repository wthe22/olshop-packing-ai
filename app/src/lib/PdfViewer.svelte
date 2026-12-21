<script lang="ts">
  // The app's own viewer of a PDF, over the current screen (Search too): an output of the Day and
  // Search screens, an input PDF of New batch. The web view's PDF viewer in a frame, with its zoom,
  // pages and search, as wide as the page at its own size and a little more, and wide enough for the
  // web view's toolbar. **Open with default app** sends the file to the PC's PDF viewer. The state is
  // `pdfView.svelte.ts`.
  import type { PdfView } from "./pdfView.svelte";
  import Overlay from "./Overlay.svelte";
  import { texts } from "../texts";

  let { viewer }: { viewer: PdfView } = $props();

  // CSS pixels per PDF point: the web view's PDF viewer shows a page at 100 % when it fits.
  const PX_PER_POINT = 4 / 3;
  // The viewer's grey margins and scroll bar beside the page, and a little room more.
  const BESIDE_PAGE = "9rem";

  // Narrower than about 620 px the web view's toolbar moves **Print** into its ⋯ menu; a label page
  // alone would make the viewer that narrow.
  const NARROWEST = "44rem";

  const width = (points: number) => `max(${NARROWEST}, calc(${Math.round(points * PX_PER_POINT)}px + ${BESIDE_PAGE}))`;
</script>

{#if viewer.shown}
  {@const shown = viewer.shown}
  <Overlay
    title={shown.title}
    onClose={viewer.close}
    width={width(shown.pageWidth)}
    flush
  >
    {#snippet actions()}
      <button onclick={shown.openOutside}>{texts.day.openOutside}</button>
    {/snippet}
    {#key shown.src}
      <iframe src={shown.src} title={shown.title}></iframe>
    {/key}
  </Overlay>
{/if}

<style>
  iframe {
    display: block;
    width: 100%;
    height: 100%;
    border: 0;
  }
</style>
