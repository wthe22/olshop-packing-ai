<script lang="ts">
  // A read's Warnings card, on New batch under the file list and on the Plan screen: a line for
  // each kind of problem with its count, and *Details*, closed, with a table of each file's pages
  // and orders and what is wrong with each. Nothing is written here.
  import type { ReportView } from "./api/read";
  import { detailFiles, summaryText } from "./report";
  import Icon from "./Icon.svelte";
  import { texts } from "../texts";

  let { report }: { report: ReportView } = $props();

  const words = texts.report;
  const files = $derived(detailFiles(report));
  let open = $state(false);
</script>

<section class="report">
  {#if report.summary.length === 0}
    <span class="muted">{words.none}</span>
  {:else}
    <div class="head">
      <span class="title">{words.title}</span>
      {#if files.length > 0}
        <button class="mark" class:open aria-expanded={open} onclick={() => (open = !open)}>
          {words.details}<Icon name="chevron" size={14} />
        </button>
      {/if}
    </div>
    <ul class="summary">
      {#each report.summary as line (line.kind)}
        <li>{summaryText(line)}</li>
      {/each}
    </ul>
    {#if open}
      <div class="details">
        <table>
          <thead>
            <tr><th class="pages">{words.head.pages}</th><th>{words.head.order}</th><th>{words.head.what}</th></tr>
          </thead>
          {#each files as file (file.path)}
            <tbody>
              <tr class="file">
                <th colspan="3">
                  {file.name}{#each file.lines as line}<span class="line">{line}</span>{/each}
                </th>
              </tr>
              {#each file.rows as row}
                <tr>
                  <td class="pages">{row.pages}</td>
                  <td class="order">{row.order}</td>
                  <td>
                    {#each row.what as line}<span class="what">{line}</span>{/each}
                  </td>
                </tr>
              {/each}
            </tbody>
          {/each}
        </table>
      </div>
    {/if}
  {/if}
</section>

<style>
  .report {
    margin: var(--gap-group) 0;
    padding: 0.6rem 0.75rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  .head {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .title {
    color: var(--warn);
    font-weight: 600;
  }

  .summary {
    margin: 0.35rem 0 0;
    padding-left: 1.25rem;
    color: var(--warn);
    font-variant-numeric: tabular-nums;
  }

  .muted {
    color: var(--text-muted);
  }

  /* *Details*: words and a chevron that turns when the table is open. */
  .mark {
    display: inline-flex;
    align-items: center;
    gap: 0.15rem;
    padding: 0;
    border: none;
    background: none;
    color: var(--accent);
    font-size: 0.9rem;
    font-weight: 600;
    cursor: pointer;
  }

  .mark :global(svg) {
    transform: rotate(90deg);
    transition: transform 0.1s;
  }

  .mark.open :global(svg) {
    transform: rotate(-90deg);
  }

  /* The table scrolls inside the card, its head staying in view. */
  .details {
    max-height: 45vh;
    overflow: auto;
    margin-top: 0.6rem;
    border-top: 1px solid var(--border-soft);
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.9rem;
  }

  thead th {
    position: sticky;
    top: 0;
    z-index: 1;
    padding: 0.35rem 0.5rem;
    background: var(--surface);
    color: var(--text-muted);
    font-weight: 600;
    text-align: left;
    border-bottom: 1px solid var(--border);
  }

  tr.file th {
    padding: 0.5rem 0.5rem 0.25rem;
    font-weight: 600;
    text-align: left;
    overflow-wrap: anywhere;
  }

  .line {
    margin-left: 0.75rem;
    color: var(--warn);
    font-weight: 400;
  }

  td {
    padding: 0.2rem 0.5rem;
    border-bottom: 1px solid var(--border-soft);
    vertical-align: top;
  }

  .what {
    display: block;
  }

  .pages {
    width: 5rem;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .order {
    width: 12rem;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: 0.86rem;
  }
</style>
