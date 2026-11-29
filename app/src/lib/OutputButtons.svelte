<script lang="ts">
  // The buttons of one output file on the Day screen: **Print** and **Open**, with the open-time
  // check's warning before them; a missing file is written again first. An archived date's outputs
  // are gone: none.
  import { texts } from "../texts";
  import type { FileProblem } from "./api/day";
  import type { SentMark } from "./dayOutputs.svelte";
  import { access } from "./readOnly.svelte";

  let {
    file,
    problem,
    mark,
    printable,
    onPrint,
    onOpenOutput,
  }: {
    file: string;
    problem: FileProblem | null;
    // The group a **Print** marks *Sent*; `null` marks nothing.
    mark: SentMark | null;
    printable: boolean;
    onPrint: (file: string, mark: SentMark | null) => void;
    onOpenOutput: (file: string) => void;
  } = $props();
</script>

{#if !access.archived}
  {#if problem}
    <span class="problem">{texts.day.problem(problem)}</span>
  {/if}
  {#if printable && !access.dateLocked}
    <button title={texts.day.printTitle(file)} onclick={() => onPrint(file, mark)}
      >{texts.day.print}</button
    >
  {/if}
  <button onclick={() => onOpenOutput(file)}>{texts.day.open}</button>
{/if}
