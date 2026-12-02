<script lang="ts">
  // The app's own viewer of an output, over the current screen (Search too): the web view's PDF
  // viewer in a frame, with its zoom, pages and search. Its *Open* sends the file to the PC's PDF
  // viewer. The state is `pdfView.svelte.ts`, the commands `dayOutputs.svelte.ts`.
  import type { DayOutputs } from "./dayOutputs.svelte";
  import Overlay from "./Overlay.svelte";
  import { texts } from "../texts";

  let { outputs }: { outputs: DayOutputs } = $props();
</script>

{#if outputs.viewer.shown}
  {@const shown = outputs.viewer.shown}
  <Overlay title={texts.day.viewerTitle(shown.day, shown.file)} onClose={outputs.viewer.close} flush>
    {#snippet actions()}
      <button title={texts.day.openOutside} onclick={outputs.openShown}>{texts.day.open}</button>
    {/snippet}
    {#key shown.src}
      <iframe src={shown.src} title={shown.file}></iframe>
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
