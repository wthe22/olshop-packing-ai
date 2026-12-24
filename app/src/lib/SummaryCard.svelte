<script lang="ts">
  // One part of a summary as a card under its shaded head, as the PDF's grey bars; the tables in it
  // share the column heads and ruled rows styled here. `tools` are small controls at the head's right;
  // `mark` puts the warning icon before the heading, amber, or red for what a problem is.
  // With no heading, no right and no tools, the card has no head: a table a fold line above opens.
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let {
    heading = null,
    right = null,
    mark = null,
    tools,
    children,
  }: {
    heading?: string | null;
    right?: string | null;
    mark?: "warning" | "problem" | null;
    tools?: Snippet;
    children: Snippet;
  } = $props();
</script>

<section class="part">
  {#if heading || right || tools}
    <div class="head">
      <span class="heading"
        >{#if mark}<span class="mark" class:problem={mark === "problem"}><Icon name="warning" /></span>{/if}{heading ??
          ""}</span
      >
      {#if right}<span class="right">{right}</span>{/if}
      {#if tools}{@render tools()}{/if}
    </div>
  {/if}
  {@render children()}
</section>

<style>
  .part {
    margin-bottom: var(--gap-group);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    /* Clips the rounded corners without becoming a scroll box, so a table's heads can stay in view. */
    overflow: clip;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    padding: 0.45rem 0.75rem;
    border-bottom: 1px solid var(--border-soft);
    background: var(--surface-2);
    font-weight: 600;
  }

  .heading {
    flex: 1;
    white-space: pre-wrap;
  }

  .mark {
    margin-right: 0.5rem;
    color: var(--warn);
  }

  .mark.problem {
    color: var(--danger);
  }

  .right {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .part :global(table) {
    width: 100%;
    border-collapse: collapse;
  }

  /* The column heads, small and faint, as the Plan screen's. */
  .part :global(th) {
    padding: 0.35rem 0.75rem;
    border-bottom: 1px solid var(--border);
    color: var(--text-faint);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-align: left;
    text-transform: uppercase;
    white-space: nowrap;
  }

  .part :global(td) {
    padding: 0.3rem 0.75rem;
    border-bottom: 1px solid var(--border-soft);
    vertical-align: baseline;
    overflow-wrap: anywhere;
  }

  .part :global(tbody:last-child tr:last-child td) {
    border-bottom: none;
  }

  .part :global(.num) {
    width: 6rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .part :global(.key) {
    font-weight: 600;
  }

  /* A count's share of all beside it, quieter than the count. */
  .part :global(.share) {
    color: var(--text-muted);
    font-size: 0.88rem;
    font-weight: 400;
    text-align: right;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  /* The muted line under a head that says how labels are ordered: a group's, a sort rule's. */
  .part :global(.label-order) {
    margin: 0;
    padding: 0.35rem 0.75rem;
    border-bottom: 1px solid var(--border-soft);
    color: var(--text-muted);
    font-size: 0.85rem;
  }
</style>
