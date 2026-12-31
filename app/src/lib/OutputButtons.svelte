<script lang="ts">
  // The buttons of one output PDF on the Day screen, only when there is something to do: **Print**
  // and **Open**, greyed when the file is not in the folder, which they make again first. Gone with an
  // input PDF it is made from: *⚠ missing* and no button; on a date whose PDFs were deleted: *PDF
  // deleted* and no button. A date that is read only makes no file again: both are disabled then.
  import { texts } from "../texts";
  import type { FileProblem } from "./api/day";
  import type { SentMark } from "./dayOutputs.svelte";
  import { access } from "./readOnly.svelte";

  let {
    file,
    problem,
    mark,
    printable,
    locked,
    onPrint,
    onOpenOutput,
  }: {
    file: string;
    problem: FileProblem | null;
    // The group a **Print** marks *Sent*.
    mark: SentMark;
    printable: boolean;
    // A past date that is read only, its switch on.
    locked: boolean;
    onPrint: (file: string, mark: SentMark) => void;
    onOpenOutput: (file: string) => void;
  } = $props();

  const gone = $derived(problem === "gone");
  const notMade = $derived(gone && (locked || access.dateLocked));
  const goneTitle = $derived(
    access.readOnly
      ? texts.day.goneReadOnlyMode
      : access.date
        ? texts.day.goneReadOnly
        : locked
          ? texts.day.goneLocked
          : texts.day.notInFolder,
  );
</script>

{#if problem === "missing"}
  <span class="problem" title={texts.day.missingTitle}>{texts.day.missing}</span>
{:else if problem === "deleted"}
  <span class="deleted">{texts.day.deleted}</span>
{:else}
  {#if printable && !access.dateLocked}
    <button
      class:muted={gone && !notMade}
      disabled={notMade}
      title={gone ? goneTitle : undefined}
      onclick={() => onPrint(file, mark)}>{texts.day.print}</button
    >
  {/if}
  <button
    class:muted={gone && !notMade}
    disabled={notMade}
    title={gone ? goneTitle : undefined}
    onclick={() => onOpenOutput(file)}>{texts.day.open}</button
  >
{/if}

<style>
  .problem {
    color: var(--warn);
  }

  .deleted {
    color: var(--text-faint);
  }
</style>
