<script lang="ts">
  // A batch card's foot on the Day screen: **Summary**, then its folds, each its count and what it
  // counts (the copies and pages left out, the check's errors of a batch saved anyway, the warnings,
  // the input PDFs missing or changed), then **Open folder**. An open fold's list stands under the
  // foot under a small head, in the order of the folds; the inputs are listed under what each kind
  // means.
  import type { BatchView, LeftOutView } from "./api/day";
  import FoldButton from "./FoldButton.svelte";
  import { texts } from "../texts";

  let {
    batch,
    onSummary,
    onOpenFolder,
  }: {
    batch: BatchView;
    onSummary: () => void;
    onOpenFolder: () => void;
  } = $props();

  type Fold = "leftOut" | "errors" | "warnings" | "inputs";
  let open = $state<Fold[]>([]);
  const toggle = (fold: Fold) => (open = open.includes(fold) ? open.filter((one) => one !== fold) : [...open, fold]);

  const words = texts.day;
  const repeats = texts.repeats;
  const leftOutPages = $derived(
    batch.left_out_pages.reduce((pages, range) => pages + range.page_end - range.page_start + 1, 0),
  );
  const leftOut = $derived(batch.left_out.length + leftOutPages);
  const missing = $derived(batch.inputs_missing.length);
  const changed = $derived(batch.inputs_changed.length);

  function leftOutLine(copy: LeftOutView): string {
    const where = repeats.where(copy.input, copy.page_start, copy.page_end);
    if (copy.reason === "repeat") {
      return repeats.leftOutLine(copy.order_id, where, repeats.where(copy.kept_input, copy.kept_page, copy.kept_page));
    }
    if (copy.reason === "repeat_none_kept") return repeats.leftOutNone(copy.order_id, where);
    return repeats.leftOutKept(copy.order_id, where, copy.batch);
  }
</script>

<div class="foot">
  <button onclick={onSummary}>{words.summary}</button>
  {#if leftOut > 0}
    <FoldButton
      label={repeats.leftOut(batch.left_out.length, leftOutPages)}
      open={open.includes("leftOut")}
      onToggle={() => toggle("leftOut")}
    />
  {/if}
  {#if batch.errors.length > 0}
    <FoldButton
      label={words.savedWithErrors(batch.errors.length)}
      open={open.includes("errors")}
      danger
      onToggle={() => toggle("errors")}
    />
  {/if}
  {#if batch.warnings.length === 0}
    <span class="muted">{words.warningsNone}</span>
  {:else}
    <FoldButton
      label={words.warnings(batch.warnings.length)}
      open={open.includes("warnings")}
      onToggle={() => toggle("warnings")}
    />
  {/if}
  {#if missing + changed > 0}
    <FoldButton
      label={words.inputProblems(missing, changed)}
      open={open.includes("inputs")}
      onToggle={() => toggle("inputs")}
    />
  {/if}
  <span class="grow"></span>
  <button onclick={onOpenFolder}>{words.openFolder}</button>
</div>
{#if open.includes("leftOut")}
  <div class="list">
    <p>{words.leftOutHead}</p>
    <ul>
      {#each batch.left_out as copy}
        <li>{leftOutLine(copy)}</li>
      {/each}
      {#each batch.left_out_pages as pages}
        <li>{words.leftOutPages(repeats.where(pages.input, pages.page_start, pages.page_end), pages.reason)}</li>
      {/each}
    </ul>
  </div>
{/if}
{#if open.includes("errors")}
  <div class="list">
    <p>{words.errorsHead}</p>
    <ul class="errors">
      {#each batch.errors as error}
        <li>{error}</li>
      {/each}
    </ul>
  </div>
{/if}
{#if open.includes("warnings")}
  <div class="list">
    <p>{words.warningsHead}</p>
    <ul>
      {#each batch.warnings as warning}
        <li>{warning}</li>
      {/each}
    </ul>
  </div>
{/if}
{#if open.includes("inputs")}
  <div class="list">
    {#if missing > 0}
      <p>{words.inputsMissing(missing)}</p>
      <ul>
        {#each batch.inputs_missing as file}<li>{file}</li>{/each}
      </ul>
    {/if}
    {#if changed > 0}
      <p>{words.inputsChanged(changed)}</p>
      <ul>
        {#each batch.inputs_changed as file}<li>{file}</li>{/each}
      </ul>
    {/if}
  </div>
{/if}

<style>
  .foot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 1rem;
    padding: 0.5rem 0.75rem;
  }

  .grow {
    flex: 1;
  }

  .muted {
    color: var(--text-muted);
  }

  /* An open fold's lines, under the foot under a small head: smaller and faint, so the card's rows
     stay first. */
  .list {
    padding: 0.4rem 0.75rem 0.35rem;
    color: var(--text-muted);
    font-size: 0.9rem;
    overflow-wrap: anywhere;
  }

  .list p {
    margin: 0;
    color: var(--text);
    font-weight: 600;
  }

  .list ul {
    margin: 0;
    padding: 0 0 0.25rem 1.25rem;
  }

  /* The check before saving's errors, kept apart from the warnings. */
  ul.errors {
    color: var(--danger);
  }
</style>
