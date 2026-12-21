<script lang="ts">
  // Where a reminder's order is: *Found* with the date, which opens that date, the group's code and the
  // page, which opens the PDF there as Search's **Open** does; or *Not found*. An order of a date whose
  // PDFs were deleted says *PDF deleted* in the page's place.
  import type { ReminderPlace } from "./api/reminders";
  import { printedPage, type PrintedAt } from "./api/search";
  import { formatShortDay } from "../dates";
  import { texts } from "../texts";

  let {
    place,
    onOpenDate,
    onOpenPage,
  }: {
    place: ReminderPlace;
    onOpenDate: (day: string) => void;
    // The date, the file and the page to show.
    onOpenPage: (day: string, file: string, page: number) => void;
  } = $props();

  const words = texts.reminders;
</script>

{#snippet page(at: PrintedAt)}
  <span class="group-code">{at.group}</span>
  {#if at.archived}
    <span class="deleted" title={texts.archive.archivedRow}>{texts.day.deleted}</span>
  {:else}
    <button
      class="link"
      title={at.opens_input ? texts.search.openInput(at.stored_input) : texts.search.openFile(at.file)}
      onclick={() => onOpenPage(at.day, ...printedPage(at))}>{words.pages(at.first_page, at.last_page)}</button
    >
  {/if}
{/snippet}

{#if place.kind === "found"}
  {@const day = place.day}
  <div class="place">
    <span class="found">{words.found}</span>
    <button class="link" title={words.openDate(day)} onclick={() => onOpenDate(day)}>{formatShortDay(day)}</button>
    {#if place.at}{@render page(place.at)}{/if}
  </div>
{:else}
  <span class="not-found">{words.notFound}</span>
{/if}

<style>
  /* The parts stand under one another from line to line. */
  .place {
    display: grid;
    grid-template-columns: 2.9rem 5.8rem 4.4rem auto;
    gap: 0.5rem;
    align-items: baseline;
    justify-items: start;
    white-space: nowrap;
  }

  /* As wide as its column, as on the Sort and Day screens. */
  .group-code {
    justify-self: stretch;
    text-align: center;
  }

  .found {
    color: var(--ok);
  }

  .not-found {
    font-weight: 600;
  }

  .deleted {
    color: var(--text-faint);
  }
</style>
