<script lang="ts">
  // An input PDF named on a line about it: its number in the file list, then its name, cut in the middle
  // only when the line has no room. One taken off since the read is dashed, its name struck through.
  import CutName from "./CutName.svelte";
  import { texts } from "../texts";

  let {
    number,
    name,
    gone = false,
    quiet = false,
  }: {
    number: number;
    name: string;
    gone?: boolean;
    // On a line with nothing left to do.
    quiet?: boolean;
  } = $props();
</script>

<span class="tag" class:gone class:quiet title={gone ? texts.findings.takenOff(name) : name}
  ><span class="number">{number}</span><span class="name"
    ><CutName {name} end={9} title={null} /></span
  ></span
>

<style>
  .tag {
    --cut-start: 1.5em;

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

  .number {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .name {
    display: flex;
    min-width: 0;
  }

  .gone {
    border-style: dashed;
    border-color: var(--border-strong);
    background: transparent;
    color: var(--text-faint);
  }

  .gone .name {
    text-decoration: line-through;
    text-decoration-color: var(--text-muted);
  }

  .quiet {
    background: transparent;
  }

  .quiet,
  .quiet .number {
    color: var(--text-faint);
  }
</style>
