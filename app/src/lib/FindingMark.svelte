<script lang="ts">
  // A finding's mark, P1 or W2, beside a file on New batch and at the start of its line under the list:
  // a pill, red for a problem, amber for a warning, every mark one width so a column of them lines up.
  // A solved finding's mark is grey with its letters struck through, so the sign is never colour alone;
  // why it is solved says itself on hover. Beside a file it is a button that goes to its finding.
  import { texts } from "../texts";

  let {
    mark,
    problem,
    solved = null,
    onGo = null,
  }: {
    mark: string;
    problem: boolean;
    // Why the finding is solved: a Fix put it right, or its file was taken off; `null` while it holds.
    solved?: "fixed" | "taken_off" | null;
    onGo?: (() => void) | null;
  } = $props();

  const title = $derived(texts.findings.markTitle(mark, problem, solved));
</script>

{#if onGo}
  <button class="chip" class:problem class:solved={solved !== null} {title} onclick={onGo}
    ><span class="letters">{mark}</span></button
  >
{:else}
  <span class="chip" class:problem class:solved={solved !== null} {title}><span class="letters">{mark}</span></span>
{/if}

<style>
  .chip {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: 3.4rem;
    height: 1.3rem;
    padding: 0 0.45rem;
    border: 1px solid var(--warn-border);
    border-radius: 999px;
    background: var(--warn-bg);
    color: var(--warn);
    font-size: 0.8rem;
    font-weight: 600;
    line-height: 1;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .chip.problem {
    border-color: var(--danger-border);
    background: var(--danger-bg);
    color: var(--danger);
  }

  /* Solved: no fill, a grey outline that shows on dark too, grey letters struck by a thin fainter line,
     so the number stays readable and it never reads as a live mark. */
  .chip.solved {
    border-color: var(--text-faint);
    background: transparent;
    color: var(--text-muted);
  }

  .chip.solved .letters {
    text-decoration: line-through;
    text-decoration-thickness: 1px;
    text-decoration-color: var(--text-faint);
  }

  button.chip {
    cursor: pointer;
  }

  /* On hover the pill keeps its colours; only its edge says it can be pressed. */
  button.chip:hover:not(:disabled) {
    border-color: var(--accent-border);
    background: var(--warn-bg);
  }

  button.chip.problem:hover:not(:disabled) {
    background: var(--danger-bg);
  }

  button.chip.solved:hover:not(:disabled) {
    background: var(--surface-2);
  }
</style>
