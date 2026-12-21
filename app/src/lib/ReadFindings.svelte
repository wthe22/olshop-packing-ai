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
  // A name cut, when it must be, in the middle: its start gives way with …, its last part stays.
  const cut = (name: string) => {
    const at = Math.max(name.lastIndexOf(" "), name.length - 9, 0);
    return [name.slice(0, at), name.slice(at)];
  };
</script>

{#snippet tag(input: number, gone: boolean)}
  {@const name = inputs[input]?.name ?? ""}
  {@const [start, end] = cut(name)}
  <span class="tag" class:gone title={gone ? words.takenOff(name) : name}
    ><span class="number">{input + 1}</span><span class="name"
      >{#if start}<span class="start">{start}</span>{/if}<span class="end">{end}</span></span
    ></span
  >
{/snippet}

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
    {#if fix}
      <span class="after">
        {#if finding.problem && !state.solved}
          <button class="fix" disabled={!fix.can(finding)} onclick={() => fix.onFix(finding)}>{words.fix}</button>
        {/if}
        {#if state.fixed > 0}<span class="fixed">{words.fixed(state.fixed)}</span>{/if}
      </span>
    {/if}
    <span class="tags">
      {#each tagOrder(finding.files, state.gone) as input (input)}{@render tag(input, state.gone.includes(input))}{/each}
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

{#snippet card(heading: string, list: Finding[])}
  <SummaryCard {heading}>
    <div class="lines" class:fixing={fix !== null}>
      {#each list as finding (finding.mark)}{@render line(finding)}{/each}
    </div>
  </SummaryCard>
{/snippet}

{#if problems.length > 0}
  {@render card(fix ? words.problemsHead : words.ignoredHead, problems)}
{/if}
{#if warnings.length > 0}
  {@render card(words.warningsHead, warnings)}
{/if}

<style>
  /* Set shares on every line of both cards: the mark, the words, Fix and its note, the files. */
  .lines {
    --mark: 3.4rem;
    --words: 27.5rem;
    --after: 9rem;
  }

  /* A line's parts on its first line's baseline, so a finding whose files wrap keeps its mark and
     words at the top, by its first file. */
  .line {
    display: grid;
    grid-template-columns: var(--mark) var(--words) minmax(0, 1fr);
    column-gap: 0.75rem;
    align-items: baseline;
    align-content: center;
    min-height: 2.1rem;
    padding: 0.25rem 0.75rem;
    border-top: 1px solid var(--border-soft);
    transition: background 0.1s;
  }

  .fixing .line {
    grid-template-columns: var(--mark) var(--words) var(--after) minmax(0, 1fr);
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

  /* A file a line names: its number, then its name, cut in the middle only when the row has no room. */
  .tags {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.25rem 0.3rem;
    min-width: 0;
  }

  .tag {
    display: inline-flex;
    align-items: baseline;
    gap: 0.35rem;
    max-width: 100%;
    min-width: 0;
    padding: 0 0.4rem;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--surface-2);
    font-size: 0.86rem;
    line-height: 1.35rem;
    white-space: nowrap;
  }

  .tag .number {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .tag .name {
    display: flex;
    min-width: 0;
  }

  .tag .start {
    min-width: 1.5em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: pre;
  }

  .tag .end {
    flex: none;
    white-space: pre;
  }

  /* A file taken off since the read: its tag dashed, its name struck through. */
  .tag.gone {
    border-style: dashed;
    border-color: var(--border-strong);
    background: transparent;
    color: var(--text-faint);
  }

  .tag.gone .name {
    text-decoration: line-through;
    text-decoration-color: var(--text-muted);
  }

  /* A solved finding: the whole line grey on a faint band, its words struck too. */
  .line.solved {
    background: var(--surface-2);
  }

  .line.solved :global(.fold),
  .line.solved .tag,
  .line.solved .tag .number {
    color: var(--text-faint);
  }

  .line.solved :global(.fold) {
    text-decoration: line-through;
    text-decoration-color: var(--text-faint);
  }

  .line.solved .tag:not(.gone) {
    background: transparent;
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
