<script lang="ts">
  // The table a Problems or Warnings row opens: each order (or run of pages) it counts, its file and
  // pages, and what more is known of it under the kind's own head (the clues, the totals). A column
  // every line leaves empty is not drawn, but for the last, which takes the room left, so the pages
  // stand in one place in every table. A long file name is cut in the middle, so its end stays in
  // view, and shown whole on hover, as in the copies' table. Under a file on New batch every line is
  // that file's, so it has no File column (`file` false).
  import type { FindingRow } from "./findings";
  import { texts } from "../texts";

  let { row, file = true }: { row: FindingRow; file?: boolean } = $props();

  const words = texts.findings;
  // How much of a name's end stays in view when it is cut.
  const END = 16;

  const orders = $derived(row.lines.some((line) => line.order !== ""));
  const pages = $derived(row.lines.some((line) => line.pages !== ""));
  const details = $derived(row.lines.some((line) => line.detail !== null));
  const cut = (name: string) => {
    const at = Math.max(0, name.length - END);
    return [name.slice(0, at), name.slice(at)];
  };
</script>

<table>
  <colgroup>
    {#if orders}<col class="order" />{/if}
    {#if file}<col class="name" />{/if}
    {#if pages}<col class="page" />{/if}
    <col />
  </colgroup>
  <thead>
    <tr>
      {#if orders}<th>{words.columns.order}</th>{/if}
      {#if file}<th>{words.columns.file}</th>{/if}
      {#if pages}<th>{words.columns.pages}</th>{/if}
      <th>{details ? (words.detailHead[row.kind] ?? "") : ""}</th>
    </tr>
  </thead>
  <tbody>
    {#each row.lines as line, i (i)}
      {@const [start, end] = cut(line.file)}
      <tr>
        {#if orders}<td class="id">{line.order}</td>{/if}
        {#if file}
          <td>
            <span class="file" title={line.file}
              >{#if start}<span class="start">{start}</span>{/if}<span class="end">{end}</span></span
            >
          </td>
        {/if}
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
</style>
