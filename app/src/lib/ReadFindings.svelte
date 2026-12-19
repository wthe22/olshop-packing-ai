<script lang="ts">
  // What a read found, under the New batch file list and on the Sort screen: the **Problems** card and
  // the **Warnings** card, a row per kind, its count, its words and ▸, which opens the table of its
  // orders and pages (the repeated copies left out open the copies' table). On New batch a problem has
  // **Fix**, and after a fix the row says how many are fixed until the labels are read again; on the
  // Sort screen the problems left are *Problems ignored*, with no Fix. New batch shows each file's
  // warnings under it (`FileWarnings.svelte`), so there the Warnings card is left out (`withWarnings`
  // false). Nothing is written here.
  import type { RepeatView } from "./api/batch";
  import type { ReportView, SummaryKind } from "./api/read";
  import { findingRows, fixedCount, isProblem, type FindingRow, type ProblemKind } from "./findings";
  import { leftAsRepeats, leftOutRows } from "./repeats";
  import FindingTable from "./FindingTable.svelte";
  import FoldButton from "./FoldButton.svelte";
  import LeftOutTable from "./LeftOutTable.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { texts } from "../texts";

  let {
    report,
    repeats,
    names,
    latest = null,
    canFix = () => false,
    onFix = null,
    withWarnings = true,
  }: {
    // The read shown.
    report: ReportView;
    // Its repeated orders, and its input PDFs by name in reading order: the copies' table.
    repeats: RepeatView[];
    names: string[];
    // The read as the fixes since have made it, for the rows' *fixed* counts; none on the Sort screen.
    latest?: ReportView | null;
    // Whether a problem's Fix has anything left to ask.
    canFix?: (kind: ProblemKind) => boolean;
    // *Fix* on a problem's row; none on the Sort screen, where the problems are ignored.
    onFix?: ((kind: ProblemKind) => void) | null;
    // The Warnings card; New batch has the warnings under each file instead.
    withWarnings?: boolean;
  } = $props();

  const words = texts.findings;
  const rows = $derived(findingRows(report));
  const leftOut = $derived(leftOutRows(leftAsRepeats(repeats), names));
  // The rows whose tables are open, by kind.
  let opened = $state<SummaryKind[]>([]);

  const toggle = (kind: SummaryKind) =>
    (opened = opened.includes(kind) ? opened.filter((other) => other !== kind) : [...opened, kind]);
</script>

{#snippet card(heading: string, list: FindingRow[], fixing: boolean)}
  <SummaryCard {heading}>
    <div class="rows" class:fixing>
      {#each list as row (row.kind)}
        {@const open = opened.includes(row.kind)}
        {@const problem = isProblem(row.kind)}
        {@const fixed = latest && problem ? fixedCount(row.kind, report, latest) : 0}
        <div class="row">
          <span class="n" class:problem>{row.count}</span>
          <span class="what"><FoldButton label={row.words} {open} onToggle={() => toggle(row.kind)} /></span>
          {#if fixing && onFix && isProblem(row.kind)}
            {@const kind = row.kind}
            <button class="fix" disabled={!canFix(kind)} onclick={() => onFix(kind)}>{words.fix}</button>
            <span class="fixed">{fixed > 0 ? words.fixed(fixed) : ""}</span>
          {/if}
        </div>
        {#if open}
          <div class="table">
            {#if row.kind === "repeats" && leftOut.length > 0}
              <LeftOutTable copies={leftOut} bare />
            {:else}
              <FindingTable {row} />
            {/if}
            {#if words.hint[row.kind]}<p class="hint">{words.hint[row.kind]}</p>{/if}
          </div>
        {/if}
      {/each}
    </div>
  </SummaryCard>
{/snippet}

{#if rows.problems.length > 0}
  {@render card(onFix ? words.problemsHead : words.ignoredHead, rows.problems, onFix !== null)}
{/if}
{#if withWarnings && rows.warnings.length > 0}
  {@render card(words.warningsHead, rows.warnings, false)}
{/if}

<style>
  /* One grid down the card, so the words, Fix and its note stand in columns on every row. */
  .rows {
    display: grid;
    grid-template-columns: 4ch minmax(0, 1fr);
    column-gap: 0.75rem;
  }

  .rows.fixing {
    grid-template-columns: 4ch max-content max-content minmax(0, 1fr);
  }

  .row {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    min-height: 2.1rem;
    padding: 0.2rem 0.75rem;
    border-top: 1px solid var(--border-soft);
  }

  .row:first-child {
    border-top: none;
  }

  .n {
    text-align: right;
    color: var(--warn);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .n.problem {
    color: var(--danger);
  }

  .what {
    min-width: 0;
  }

  .fix {
    padding: 0.1rem 0.75rem;
  }

  .fixed {
    color: var(--text);
  }

  /* A row's table under it, across the card. */
  .table {
    grid-column: 1 / -1;
    border-top: 1px solid var(--border-soft);
  }

  /* Where a parse rule puts the row right, under its table. */
  .hint {
    margin: 0;
    padding: 0.4rem 0.75rem;
    border-top: 1px solid var(--border-soft);
    color: var(--text-muted);
  }
</style>
