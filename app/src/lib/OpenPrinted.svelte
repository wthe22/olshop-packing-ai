<script lang="ts">
  // **Open** on an order's card: its group PDF at its page, or its input PDF there once the group PDF was
  // deleted. On a date whose PDFs were all deleted, *PDF deleted* in its place, as on the Day screen.
  import { printedPage, type PrintedAt } from "./api/search";
  import { texts } from "../texts";

  let {
    at,
    input = at.stored_input,
    greyed = false,
    onOpen,
  }: {
    at: PrintedAt;
    // The input PDF by the name to say.
    input?: string;
    // A list of buttons one under another: a greyed **Open** keeps its place, its reason on hover.
    greyed?: boolean;
    onOpen: (file: string, page: number) => void;
  } = $props();
</script>

{#if at.archived && greyed}
  <button class="small" disabled title={texts.day.deleted}>{texts.search.open}</button>
{:else if at.archived}
  <span class="deleted" title={texts.archive.archivedRow}>{texts.day.deleted}</span>
{:else}
  <button
    class="small"
    title={at.opens_input ? texts.search.openInput(input) : texts.search.openFile(at.file)}
    onclick={() => onOpen(...printedPage(at))}>{texts.search.open}</button
  >
{/if}

<style>
  .deleted {
    color: var(--text-faint);
    font-size: 0.86rem;
    white-space: nowrap;
  }
</style>
