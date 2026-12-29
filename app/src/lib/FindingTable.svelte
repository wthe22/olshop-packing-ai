<script lang="ts">
  // The table a finding opens: each order (or run of pages) it counts, its file and pages, and what
  // more is known of it under the kind's own head (the clues, the totals). A column every line leaves
  // empty is not drawn, but for the last, which takes the room left, so the pages stand in one place in
  // every table. A long file name is cut in the middle, so its end stays in view, and shown whole on
  // hover, as in the copies' table. A line of a file taken off since the read is struck through. On New
  // batch (`onOpen`) the pages open the line's file in the app's viewer at the first of them.
  import CutName from "./CutName.svelte";
  import type { FindingKind, FindingLine } from "./findings";
  import { Steps, nearEnd } from "./steps.svelte";
  import { texts } from "../texts";

  let {
    kind,
    lines,
    gone = [],
    onOpen = null,
  }: {
    kind: FindingKind;
    lines: FindingLine[];
    // The files taken off since the read, by their place in it.
    gone?: number[];
    onOpen?: ((line: FindingLine) => void) | null;
  } = $props();

  const words = texts.findings;
  const steps = new Steps();
  const orders = $derived(lines.some((line) => line.order !== ""));
  const pages = $derived(lines.some((line) => line.pages !== ""));
  const details = $derived(lines.some((line) => line.detail !== null));
</script>

<table>
  <colgroup>
    {#if orders}<col class="order" />{/if}
    <col class="name" />
    {#if pages}<col class="page" />{/if}
    <col />
  </colgroup>
  <thead>
    <tr>
      {#if orders}<th>{words.columns.order}</th>{/if}
      <th>{words.columns.file}</th>
      {#if pages}<th>{words.columns.pages}</th>{/if}
      <th>{details ? (kind === "same_orders" ? "" : (words.detailHead[kind] ?? "")) : ""}</th>
    </tr>
  </thead>
  <tbody>
    {#each lines.slice(0, steps.shown) as line, i (i)}
      <tr class:gone={gone.includes(line.input)}>
        {#if orders}<td class="id">{line.order}</td>{/if}
        <td><CutName name={line.file} /></td>
        {#if pages}
          <td class="page">
            {#if onOpen && line.pages}
              <button class="link" title={words.openAt(line.firstPage)} onclick={() => onOpen(line)}>{line.pages}</button>
            {:else}{line.pages}{/if}
          </td>
        {/if}
        <td>{line.detail ?? ""}</td>
      </tr>
    {/each}
  </tbody>
</table>
{#if lines.length > steps.shown}
  {#key steps.shown}<div class="more" use:nearEnd={steps.more}></div>{/key}
{/if}

<style>
  table {
    table-layout: fixed;
  }

  .more {
    height: 1px;
  }

  col.order {
    width: 11rem;
  }

  col.name {
    width: 18rem;
  }

  col.page {
    width: 5rem;
  }

  .id,
  .page {
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  /* The pages, a link to the file at the first of them. */
  /* A line of a file taken off: grey and struck, never colour alone. */
  tr.gone td,
  tr.gone .link {
    color: var(--text-faint);
    text-decoration: line-through;
  }
</style>
