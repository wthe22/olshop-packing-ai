<script lang="ts">
  // The orders *Check* found saved on the 7 dates before, a warning only: last on the New batch
  // screen after a read and on the Plan screen, under the Day screen's batches. Found orders are
  // folded into one line, an order counted once, with how many were saved the same on every date
  // (true repeats, which risk shipping twice) and how many differ; it opens a table of them, one row
  // an order with the input PDF that holds it now and its pages there, the dates that saved it and its
  // label there, the true repeats first with a mark. When every order has the same dates, the line says
  // them once and the table drops the column. Where the files are numbered (`numbers`), the line names
  // those that hold the orders too, so the file is known with the table closed; on New batch the pages
  // open the file in the app's viewer (`onOpen`).
  // *none* when nothing was found; before a check, *not checked*, and **Check** where the screen has
  // one (the Plan screen has none). The result is never saved.
  import type { EarlierView } from "./api/batch";
  import type { InputFile } from "./inputView";
  import { earlierOrders } from "./repeats";
  import CutName from "./CutName.svelte";
  import FileTag from "./FileTag.svelte";
  import FoldedList from "./FoldedList.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { texts } from "../texts";

  let {
    earlier: views,
    checking = false,
    error = null,
    numbers = null,
    onCheck,
    onOpen = null,
  }: {
    // What *Check* found; `null` before it.
    earlier: EarlierView[] | null;
    checking?: boolean;
    error?: string | null;
    // The input PDFs' numbers in the file list, by path; `null` on the Day screen, which has none.
    numbers?: Map<string, number> | null;
    onCheck?: () => void;
    // An order's pages: its file in the app's viewer, at the first of them.
    onOpen?: ((file: InputFile, page: number) => void) | null;
  } = $props();

  const words = texts.repeats;
  const columns = words.earlierColumns;
  const orders = $derived(views === null ? null : earlierOrders(views));
  // The files that hold the found orders, by number, each once.
  const files = $derived(
    [...new Map((orders ?? []).map((order) => [order.file.path, order.file])).values()]
      .flatMap((file) => {
        const number = numbers?.get(file.path);
        return number === undefined ? [] : [{ ...file, number }];
      })
      .sort((a, b) => a.number - b.number),
  );
  const same = $derived(orders?.filter((order) => order.same).length ?? 0);
  // The dates every order shares, said once on the line; `null` when they differ, or for one order.
  const allOn = $derived(
    orders !== null && orders.length > 1 && orders.every((order) => order.saved === orders[0].saved)
      ? orders[0].saved
      : null,
  );
  // The fold line's pieces, each kept on one line: the shared dates, the true repeats (marked), the rest.
  const pieces = $derived(
    orders === null
      ? []
      : [
          allOn === null ? null : { text: words.earlierEach(allOn), mark: false },
          same > 0 ? { text: words.earlierAllSame(same), mark: true } : null,
          orders.length > same ? { text: words.earlierSomeDiffer(orders.length - same), mark: false } : null,
        ].filter((piece) => piece !== null),
  );
</script>

{#if orders !== null && orders.length > 0}
  <FoldedList label={words.earlierFound(orders.length)}>
    {#snippet beside()}
      <span class="split"
        >{#each pieces as piece, i}{#if i > 0}{" · "}{/if}<span class="piece"
            >{#if piece.mark}<span class="mark" aria-hidden="true">⚠</span>{/if}{piece.text}</span
          >{/each}</span
      >
      {#if files.length > 0}
        <span class="tags">
          {#each files as file (file.path)}<FileTag number={file.number} name={file.name} />{/each}
        </span>
      {/if}
    {/snippet}
    <SummaryCard>
      <table class:dated={!allOn}>
        <colgroup>
          <col class="order" /><col class="name" /><col class="page" />{#if !allOn}<col class="saved" />{/if}<col />
        </colgroup>
        <thead>
          <tr>
            <th class="order">{columns.order}</th>
            <th>{columns.file}</th>
            <th>{columns.pages}</th>
            {#if !allOn}<th>{columns.savedOn}</th>{/if}
            <th>{columns.label}</th>
          </tr>
        </thead>
        <tbody>
          {#each orders as order (order.order_id)}
            <tr>
              <td class="order"
                ><span class="mark" aria-hidden="true">{order.same ? "⚠" : ""}</span>{order.order_id}</td
              >
              <td><CutName name={order.file.name} /></td>
              <td class="page">
                {#if onOpen}
                  <button
                    class="link"
                    title={texts.findings.openAt(order.firstPage)}
                    onclick={() => onOpen(order.file, order.firstPage)}>{order.pages}</button
                  >
                {:else}{order.pages}{/if}
              </td>
              {#if !allOn}<td>{order.saved}</td>{/if}
              <td>{order.label}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </SummaryCard>
  </FoldedList>
{:else}
  <p class="earlier">
    <span>{words.earlierHead}:</span>
    {#if orders !== null}
      <span class="muted">{words.earlierNone}</span>
    {:else}
      <span class="muted">{checking ? words.earlierChecking : words.earlierNotChecked}</span>
      {#if onCheck}
        <button class="small" disabled={checking} onclick={onCheck}
          >{words.check}</button
        >
      {/if}
    {/if}
  </p>
{/if}
{#if error}
  <p class="error">{error}</p>
{/if}

<style>
  p {
    margin: 0 0 var(--gap);
  }

  .earlier {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .muted,
  .split {
    color: var(--text-muted);
  }

  .split {
    font-variant-numeric: tabular-nums;
  }

  /* A count never breaks inside; the line wraps between the pieces. */
  .piece {
    white-space: nowrap;
  }

  button.small {
    padding: 0.05rem 0.7rem;
    font-size: 0.86rem;
  }

  /* A true repeat's mark before its ID, in a slot every row keeps, so the IDs line up; the same mark
     before the count of them on the fold line. */
  .mark {
    display: inline-block;
    width: 1.25rem;
    color: var(--warn);
  }

  /* The files that hold the orders, as a finding's line names its; on a line of their own where a name
     would be cut to nothing. */
  .tags {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: 0.25rem 0.3rem;
    min-width: min(100%, 12rem);
  }

  table {
    table-layout: fixed;
  }

  col.order {
    width: 13rem;
  }

  /* A download's whole name. */
  col.name {
    width: 24.5rem;
  }

  col.page {
    width: 5rem;
  }

  col.saved {
    width: 14rem;
  }

  /* A small window with the dates' column: the name gives way first. */
  @media (max-width: 1200px) {
    .dated col.name {
      width: 13.5rem;
    }

    .dated col.saved {
      width: 9.5rem;
    }
  }

  td.order,
  .page {
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  th.order {
    padding-left: 2rem;
  }

  /* The pages, a link to the file at the first of them. */
  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--link);
    font: inherit;
    cursor: pointer;
  }

  .link:hover {
    text-decoration: underline;
  }
</style>
