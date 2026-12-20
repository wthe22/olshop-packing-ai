<script lang="ts">
  // The table a finding opens: each order (or run of pages) it counts, its file and pages, and what
  // more is known of it under the kind's own head (the clues, the totals). A column every line leaves
  // empty is not drawn, but for the last, which takes the room left, so the pages stand in one place in
  // every table. A long file name is cut in the middle, so its end stays in view, and shown whole on
  // hover, as in the copies' table. A line of a file taken off since the read is struck through.
  import type { FindingKind, FindingLine } from "./findings";
  import { texts } from "../texts";

  let {
    kind,
    lines,
    gone = [],
  }: {
    kind: FindingKind;
    lines: FindingLine[];
    // The files taken off since the read, by their place in it.
    gone?: number[];
  } = $props();

  const words = texts.findings;
  // How much of a name's end stays in view when it is cut.
  const END = 16;

  const orders = $derived(lines.some((line) => line.order !== ""));
  const pages = $derived(lines.some((line) => line.pages !== ""));
  const details = $derived(lines.some((line) => line.detail !== null));
  const cut = (name: string) => {
    const at = Math.max(0, name.length - END);
    return [name.slice(0, at), name.slice(at)];
  };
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
    {#each lines as line, i (i)}
      {@const [start, end] = cut(line.file)}
      <tr class:gone={gone.includes(line.input)}>
        {#if orders}<td class="id">{line.order}</td>{/if}
        <td>
          <span class="file" title={line.file}
            >{#if start}<span class="start">{start}</span>{/if}<span class="end">{end}</span></span
          >
        </td>
        {#if pages}<td class="page">{line.pages}</td>{/if}
        <td>{line.detail ?? ""}</td>
      </tr>
    {/each}
  </tbody>
</table>

<style>
  table {
    table-layout: fixed;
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

  /* A file name cut in the middle: its start gives way with …, its end always shows. */
  .file {
    display: flex;
    min-width: 0;
  }

  .start {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: pre;
  }

  .end {
    flex: none;
    white-space: pre;
  }

  /* A line of a file taken off: grey and struck, never colour alone. */
  tr.gone td {
    color: var(--text-faint);
    text-decoration: line-through;
  }
</style>
