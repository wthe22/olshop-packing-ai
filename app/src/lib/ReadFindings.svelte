<script lang="ts">
  // What a read found, under the New batch file list and on the Sort screen: the **Problems** card,
  // then the **Warnings** card, a line a finding (`findings.ts`): its mark (P1, W2), its words and ▸,
  // which opens the table of its orders and pages (repeated orders open the copies' table), then, on
  // New batch, **Fix** at one place on every problem's line, then the files it names, each by its
  // number and name, those taken off last. Every line keeps set shares, so the words and the files
  // start at one x in both cards. On New batch a finding stays where it is until the next read; after
  // × its words say what is left of it, a file it names that was taken off crossed out in its tag and
  // its table; solved (nothing left, or put right by Fix) it is grey, its mark and words struck, with
  // no Fix. Hovering a line lights it and its files (`onHover`); a table's pages open the line's file in
  // the app's viewer (`onOpen`). On the Sort screen the problems left are *Problems ignored*, with no
  // Fix and no link. Nothing is written here.
  import type { Finding } from "./findings";
  import type { InputFile } from "./inputView";
  import type { FindingState } from "./findingStates";
  import { leftOutRows } from "./repeats";
  import FileTag from "./FileTag.svelte";
  import FindingMark from "./FindingMark.svelte";
  import FindingTable from "./FindingTable.svelte";
  import FoldButton from "./FoldButton.svelte";
  import LeftOutTable from "./LeftOutTable.svelte";
  import SummaryCard from "./SummaryCard.svelte";
  import { texts } from "../texts";

  let {
    findings,
    inputs,
    states = null,
    fix = null,
    lit = [],
    flash = null,
    onHover = null,
    onOpen = null,
  }: {
    // The read's findings, numbered, and its input PDFs in reading order.
    findings: Finding[];
    inputs: InputFile[];
    // What became of each finding since the read, by its mark; none on the Sort screen.
    states?: Map<string, FindingState> | null;
    // *Fix* on a problem's line, and whether it has anything left to ask; none on the Sort screen.
    fix?: { can: (finding: Finding) => boolean; onFix: (finding: Finding) => void } | null;
    // The marks of the lines lit by a hover, and the one just gone to from a file.
    lit?: string[];
    flash?: string | null;
    onHover?: ((mark: string | null) => void) | null;
    // A table's pages: the line's file in the app's viewer, at the page; none on the Sort screen.
    onOpen?: ((file: InputFile, page: number) => void) | null;
  } = $props();

  const words = texts.findings;
  const problems = $derived(findings.filter((finding) => finding.problem));
  const warnings = $derived(findings.filter((finding) => !finding.problem));
  // A place for **Fix** on every line, so both cards' files start at one x; with warnings only there is none.
  const fixes = $derived(fix !== null && problems.length > 0);
  // The lines whose tables are open: a new read's findings, numbered again, open none.
  let opened = $state.raw<Finding[]>([]);

  const toggle = (finding: Finding) =>
    (opened = opened.includes(finding) ? opened.filter((other) => other !== finding) : [...opened, finding]);
  const stateOf = (finding: Finding): FindingState =>
    states?.get(finding.mark) ?? { ...finding, solved: null, fixed: 0, gone: [] };
  const wordsOf = (finding: Finding, state: FindingState) =>
    words.finding({ ...state, kind: finding.kind, left: state.left.map((input) => input + 1) });
  // A line's files: those still listed first, so they lead, then those taken off.
  const tagOrder = (files: number[], gone: number[]) => [
    ...files.filter((input) => !gone.includes(input)),
    ...files.filter((input) => gone.includes(input)),
  ];
</script>

{#snippet line(finding: Finding)}
  {@const state = stateOf(finding)}
  {@const open = opened.includes(finding)}
  <div
    class="line"
    class:solved={state.solved}
    class:lit={lit.includes(finding.mark)}
    class:flash={flash === finding.mark}
    id="finding-{finding.mark}"
    role="group"
    onmouseenter={() => onHover?.(finding.mark)}
    onmouseleave={() => onHover?.(null)}
  >
    <FindingMark mark={finding.mark} problem={finding.problem} solved={state.solved} />
    <span class="words"><FoldButton label={wordsOf(finding, state)} {open} onToggle={() => toggle(finding)} /></span>
    {#if fixes}
      <span class="after">
        {#if fix && finding.problem && !state.solved}
          <button class="fix" disabled={!fix.can(finding)} onclick={() => fix.onFix(finding)}>{words.fix}</button>
        {/if}
        {#if state.fixed > 0}<span class="fixed">{words.fixed(state.fixed)}</span>{/if}
      </span>
    {/if}
    <span class="tags">
      {#each tagOrder(finding.files, state.gone) as input (input)}
        <FileTag
          number={input + 1}
          name={inputs[input]?.name ?? ""}
          gone={state.gone.includes(input)}
          quiet={state.solved !== null}
        />
      {/each}
    </span>
  </div>
  {#if open}
    <div class="table">
      <div class="box">
        {#if finding.kind === "repeats" || finding.kind === "same_orders"}
          {@const names = inputs.map((input) => input.name)}
          <LeftOutTable copies={leftOutRows(state.copies, names, state.gone)} bare />
        {:else}
          <FindingTable
            kind={finding.kind}
            lines={finding.lines}
            gone={state.gone}
            onOpen={onOpen && ((line) => onOpen(inputs[line.input], line.firstPage))}
          />
        {/if}
      </div>
      {#if finding.kind !== "same_orders" && words.hint[finding.kind]}
        <p class="hint">{words.hint[finding.kind]}</p>
      {/if}
    </div>
  {/if}
{/snippet}

{#snippet card(heading: string, list: Finding[], mark: "warning" | "problem")}
  <SummaryCard {heading} {mark}>
    <div class="lines" class:fixing={fixes}>
      {#each list as finding (finding.mark)}{@render line(finding)}{/each}
    </div>
  </SummaryCard>
{/snippet}

{#if problems.length > 0}
  {@render card(fix ? words.problemsHead : words.ignoredHead, problems, "problem")}
{/if}
{#if warnings.length > 0}
  {@render card(words.warningsHead, warnings, "warning")}
{/if}

<style>
  /* Set shares on every line of both cards: the mark, the words, Fix and its note, the files. On a small
     window the words give way, so a file's name can still be read. */
  .lines {
    --mark: 3.4rem;
    --words: minmax(14rem, 27.5rem);
    --after: 9rem;
  }

  /* A line's parts on its first line's baseline, so a finding whose files wrap keeps its mark and
     words at the top, by its first file. */
  .line {
    display: grid;
    grid-template-columns: var(--mark) var(--words) minmax(12rem, 1fr);
    column-gap: 0.75rem;
    align-items: baseline;
    align-content: center;
    min-height: 2.1rem;
    padding: 0.25rem 0.75rem;
    border-top: 1px solid var(--border-soft);
    transition: background 0.1s;
  }

  .fixing .line {
    grid-template-columns: var(--mark) var(--words) var(--after) minmax(12rem, 1fr);
  }

  .lines > .line:first-child {
    border-top: none;
  }

  .words {
    min-width: 0;
  }

  .after {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.25rem 0.5rem;
  }

  .fix {
    padding: 0.05rem 0.7rem;
    font-size: 0.86rem;
  }

  .fixed {
    color: var(--text-muted);
    font-size: 0.9rem;
    white-space: nowrap;
  }

  .tags {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.25rem 0.3rem;
    min-width: 0;
  }

  /* A solved finding: the whole line grey on a faint band, its words struck too. */
  .line.solved {
    background: var(--surface-2);
  }

  .line.solved :global(.fold) {
    color: var(--text-faint);
    text-decoration: line-through;
    text-decoration-color: var(--text-faint);
  }

  /* Lit by a hover on the line or on one of its files. */
  .line.lit {
    background: var(--accent-soft);
    box-shadow: inset 3px 0 0 var(--accent-border);
  }

  /* Gone to from a mark beside a file. */
  .line.flash {
    animation: flash 1.4s ease-out;
  }

  @keyframes flash {
    0%,
    40% {
      background: var(--accent-soft);
      box-shadow: inset 3px 0 0 var(--accent);
    }
    100% {
      background: transparent;
    }
  }

  /* A line's table under its words, then where a parse rule puts it right. */
  .table {
    padding: 0 0.75rem 0.55rem calc(0.75rem + var(--mark) + 0.75rem);
  }

  .box {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: clip;
  }

  .hint {
    margin: 0;
    padding: 0.4rem 0 0;
    color: var(--text-muted);
  }
</style>
