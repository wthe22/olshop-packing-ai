<script lang="ts">
  // A summary's inputs: each label PDF with its shops, pages and short hash, under its batch on the
  // day summary, and where the batch's pages went.
  import { texts } from "../texts";
  import type { BatchInputs } from "./api/summary";
  import SummaryCard from "./SummaryCard.svelte";

  let { heading, batches }: { heading: string; batches: BatchInputs[] } = $props();

  const words = texts.summary;
</script>

<SummaryCard {heading}>
  <table>
    <thead>
      <tr>
        <th>{words.columns.file}</th>
        <th>{words.columns.shops}</th>
        <th class="num">{words.columns.pages}</th>
        <th class="hash">{words.columns.hash}</th>
      </tr>
    </thead>
    {#each batches as inputs, b (b)}
      <tbody>
        {#if inputs.batch !== null}
          <tr class="batch">
            <td colspan="4">{words.inputsOf(inputs.batch, inputs.files.length)}</td>
          </tr>
        {/if}
        {#each inputs.files as file, f (f)}
          <tr>
            <td class:inset={inputs.batch !== null}>{file.name}</td>
            <td class="shops">{file.shops.join(", ")}</td>
            <td class="num">{file.pages}</td>
            <td class="hash">{file.hash}</td>
          </tr>
        {/each}
        <tr>
          <td class="ledger" class:inset={inputs.batch !== null} colspan="4">{words.ledger(inputs.ledger)}</td>
        </tr>
      </tbody>
    {/each}
  </table>
</SummaryCard>

<style>
  .shops {
    color: var(--text-muted);
  }

  .hash {
    width: 9rem;
    color: var(--text-faint);
    font-family: var(--font-mono);
    font-size: 0.85rem;
  }

  th.hash {
    font-family: inherit;
    font-size: 0.78rem;
  }

  .batch td {
    font-weight: 600;
  }

  tr td.inset {
    padding-left: 1.75rem;
  }

  .ledger {
    color: var(--text-muted);
  }
</style>
